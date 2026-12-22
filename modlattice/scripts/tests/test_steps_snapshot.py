"""steps 快照脚本守卫：命名、身份反查、畸形记录与覆盖保护都必须 fail-closed。

主计划阶段 3「聚合」的第一环是**每轮运行的记录要能落到 tracked 目录并回答「哪台机器·哪轮运行·
哪个 commit」**。靠手工 cp 时这三件事全靠记忆，事后无法复核；本测试固化脚本的拒绝路径——
「拒绝产出」比「产出」更重要，因为一份身份不明的 steps 会被下游当成合法证据。
"""
import importlib.util
from pathlib import Path
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location(
    "steps_snapshot", Path(__file__).parents[1] / "steps-snapshot.py"
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

LEDGER = """| execution_id | commit_id | worktree_digest | 原始日志 SHA-256 | 退出码 | test_status | passed | failed | timestamp | 工具链 |
|---|---|---|---|---|---|---:|---:|---|---|
| `EXEC-aaaaaaa-1-101010` | `aaaaaaa` | `1111111111111111…` | `2222222222222222…` | 0 | PASSED | 10 | 0 | 2026-12-23T01:00:00Z | x |
| `EXEC-aaaaaaa-2-101011` | `aaaaaaa` | `3333333333333333…` | `4444444444444444…` | 0 | PASSED | 11 | 0 | 2026-12-23T01:01:00Z | x |
"""
STEPS = "fmt\tPASSED\tcargo fmt --all -- --check\ndeps\tBLOCKED\t默认不跑\n"


def run(module_main, argv):
    return module_main(argv)


class PureFunctionTest(unittest.TestCase):
    def test_host_id_normalizes_platform_names(self):
        self.assertEqual("macos-arm64", MODULE.host_id("Darwin", "arm64"))
        self.assertEqual("linux-x86_64", MODULE.host_id("Linux", "x86_64"))
        self.assertEqual("windows-x86_64", MODULE.host_id("Windows", "AMD64"))

    def test_snapshot_name_shape(self):
        self.assertEqual("steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv",
                         MODULE.snapshot_name("macos-arm64", "20261223T010203Z", "aaaaaaa"))

    def test_exec_for_commit_takes_latest_row(self):
        self.assertEqual("EXEC-aaaaaaa-2-101011", MODULE.exec_for_commit(LEDGER, "aaaaaaa"))
        self.assertIsNone(MODULE.exec_for_commit(LEDGER, "bbbbbbb"))

    def test_validate_rows_accepts_wellformed_records(self):
        self.assertEqual([], MODULE.validate_rows(STEPS))

    def test_validate_rows_rejects_bad_status_key_and_self_contradiction(self):
        self.assertIn("状态不合法", MODULE.validate_rows("fmt\tGREEN\tok\n")[0])
        self.assertIn("job 键不合法", MODULE.validate_rows("FMT\tPASSED\tok\n")[0])
        contradictions = MODULE.validate_rows("fmt\tPASSED\ta\nfmt\tFAILED\tb\n")
        self.assertTrue(any("矛盾" in problem for problem in contradictions), contradictions)


class MainTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.steps = self.root / "steps.tsv"
        self.steps.write_text(STEPS, encoding="utf-8")
        self.ledger = self.root / "RUN-LEDGER.md"
        self.ledger.write_text(LEDGER, encoding="utf-8")
        self.out = self.root / "acceptance"

    def tearDown(self):
        self.tmp.cleanup()

    def argv(self, *extra):
        return ["--steps", str(self.steps), "--out-dir", str(self.out), "--ledger", str(self.ledger),
                "--host", "macos-arm64", "--commit", "aaaaaaa", "--stamp", "20261223T010203Z", *extra]

    def test_writes_snapshot_with_identity_in_name(self):
        self.assertEqual(0, run(MODULE.main, self.argv()))
        target = self.out / "steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv"
        self.assertTrue(target.is_file())
        self.assertEqual(STEPS, target.read_text(encoding="utf-8"))

    def test_dry_run_does_not_write(self):
        self.assertEqual(0, run(MODULE.main, self.argv("--dry-run")))
        self.assertFalse(self.out.exists())

    def test_refuses_commit_without_ledger_row(self):
        self.assertEqual(1, run(MODULE.main, self.argv("--commit", "bbbbbbb")))
        self.assertFalse(self.out.exists())

    def test_refuses_empty_and_malformed_records(self):
        self.steps.write_text("", encoding="utf-8")
        self.assertEqual(1, run(MODULE.main, self.argv()))
        self.steps.write_text("fmt\tPASSED\nfmt\tFAILED\t改判\n", encoding="utf-8")
        self.assertEqual(1, run(MODULE.main, self.argv()))
        self.assertFalse((self.out / "steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv").exists())

    def test_refuses_missing_steps_file(self):
        self.assertEqual(1, run(MODULE.main, self.argv("--steps", str(self.root / "nope.tsv"))))

    def test_refuses_silent_overwrite_unless_force(self):
        target = self.out / "steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv"
        self.assertEqual(0, run(MODULE.main, self.argv()))
        target.write_text("其它内容\n", encoding="utf-8")
        self.assertEqual(1, run(MODULE.main, self.argv()))
        self.assertEqual("其它内容\n", target.read_text(encoding="utf-8"))
        self.assertEqual(0, run(MODULE.main, self.argv("--force")))
        self.assertEqual(STEPS, target.read_text(encoding="utf-8"))

    def test_same_content_replay_is_allowed(self):
        self.assertEqual(0, run(MODULE.main, self.argv()))
        self.assertEqual(0, run(MODULE.main, self.argv()), "同一轮重跑产物相同，不该报覆盖冲突")


class IndexTest(unittest.TestCase):
    """INDEX.md 是「快照 ↔ 运行身份」的台账：写快照时自动维行，不得重复也不得漏。"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.steps = self.root / "steps.tsv"
        self.steps.write_text(STEPS, encoding="utf-8")
        self.ledger = self.root / "RUN-LEDGER.md"
        self.ledger.write_text(LEDGER, encoding="utf-8")
        self.out = self.root / "acceptance"

    def tearDown(self):
        self.tmp.cleanup()

    def argv(self, *extra):
        return ["--steps", str(self.steps), "--out-dir", str(self.out), "--ledger", str(self.ledger),
                "--host", "macos-arm64", "--commit", "aaaaaaa", "--stamp", "20261223T010203Z", *extra]

    def test_index_row_is_appended_then_upserted(self):
        self.assertEqual(0, run(MODULE.main, self.argv("--note", "开 TASKFLOW_REAL_RUN")))
        index = self.out / "INDEX.md"
        text = index.read_text(encoding="utf-8")
        self.assertEqual(1, text.count("steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv"))
        self.assertIn("EXEC-aaaaaaa-2-101011", text)
        self.assertIn("开 TASKFLOW_REAL_RUN", text)
        self.assertIn("| `aaaaaaa` | `EXEC-aaaaaaa-2-101011` |", text,
                      "commit／execution_id 要与手工补登的历史行同排版，否则台账两样写法")
        self.steps.write_text(STEPS + "xref\tPASSED\t四向交叉引用校验\n", encoding="utf-8")
        self.assertEqual(0, run(MODULE.main, self.argv("--force", "--note", "补一行")))
        text = index.read_text(encoding="utf-8")
        self.assertEqual(1, text.count("steps-macos-arm64-20261223T010203Z-aaaaaaa.tsv"),
                         "同文件只允许占一行，不得越跑越多")
        self.assertIn("PASSED=2", text)

    def test_index_escapes_pipe_in_note(self):
        self.assertEqual(0, run(MODULE.main, self.argv("--note", "a|b")))
        self.assertIn("a\\|b", (self.out / "INDEX.md").read_text(encoding="utf-8"))

    def test_upsert_index_rejects_malformed_tail(self):
        with self.assertRaises(RuntimeError):
            MODULE.upsert_index("# 标题\n正文不是表格行\n", "| x |", "x.tsv")


class TrackedRepoTest(unittest.TestCase):
    """仓库现场的 tracked 快照与 INDEX 必须一一对应（不只 fixture 自证）。"""

    ACCEPTANCE = Path(__file__).resolve().parents[2] / "docs" / "implementation" / "acceptance"

    def test_index_matches_snapshots_on_disk(self):
        index = (self.ACCEPTANCE / "INDEX.md").read_text(encoding="utf-8")
        files = sorted(path.name for path in self.ACCEPTANCE.glob("steps-*.tsv"))
        self.assertTrue(files, "tracked 快照目录不应为空")
        for name in files:
            self.assertIn(f"| {name} |", index, f"{name} 未在 INDEX.md 登记，无人知道它出自哪轮运行")
        for row in index.splitlines():
            if row.startswith("| steps-"):
                name = row.split("|")[1].strip()
                self.assertIn(name, files, f"INDEX.md 登了不存在的快照：{name}")


if __name__ == "__main__":
    unittest.main()
