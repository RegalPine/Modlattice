"""B12-T3b：运行台账必须只追加、字段缺失拒绝写入，且能被判定器交叉核对。

用例的意义不在于「脚本能跑」，而在于三件容易被糊过去的事：
1. 缺必需身份字段时**拒绝写入**（否则账本会出现没有 execution_id 的空行）；
2. 同一轮重跑**替换而不是重复追加**，也不得改动历史行（历史运行不能被改写）；
3. 台账末行畸形时报错退出，而不是把表格写坏。
"""
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "run_ledger", Path(__file__).parents[1] / "run-ledger.py"
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

FULL = """# CI 测试证据：workspace gate

- execution_id：`EXEC-aaaaaaa-1-2`
- commit_id：`aaaaaaa`
- worktree_digest：`0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef`
- 原始日志 SHA-256：`fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210`
- 命令退出码：`0`
- test_status：PASSED
- timestamp：`2026-12-22T01:02:03Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：2167 passed / 0 failed
"""


def sample(execution_id: str = "EXEC-aaaaaaa-1-2", **overrides) -> dict:
    run = {
        "execution_id": execution_id,
        "commit_id": execution_id.split("-")[1],
        "worktree_digest": "0" * 64,
        "log_sha256": "1" * 64,
        "exit_code": "0",
        "test_status": "PASSED",
        "timestamp": "2026-12-22T01:02:03Z",
        "toolchain": "cargo 1.99.1",
        "passed": "2167",
        "failed": "0",
    }
    run.update(overrides)
    return run


class ParseRunTests(unittest.TestCase):
    def test_parses_a_real_ci_evidence_run(self):
        run = MODULE.parse_run(FULL)
        self.assertIsNotNone(run)
        self.assertEqual(run["execution_id"], "EXEC-aaaaaaa-1-2")
        self.assertEqual(run["commit_id"], "aaaaaaa")
        self.assertEqual((run["passed"], run["failed"]), ("2167", "0"))

    def test_toolchain_line_with_several_backticked_segments_is_kept(self):
        run = MODULE.parse_run(FULL)
        self.assertIn("rustc", run["toolchain"])
        self.assertIn("aarch64-apple-darwin", run["toolchain"])

    def test_missing_commit_id_refuses_to_parse(self):
        self.assertIsNone(MODULE.parse_run(FULL.replace("- commit_id：`aaaaaaa`\n", "")))

    def test_missing_test_summary_refuses_to_parse(self):
        self.assertIsNone(MODULE.parse_run(FULL.replace("汇总：2167 passed / 0 failed", "汇总：")))


class UpsertLedgerTests(unittest.TestCase):
    def test_creates_header_when_ledger_absent(self):
        text = MODULE.upsert_ledger("", sample())
        self.assertIn("# 门禁运行台账", text)
        self.assertEqual(text.count("| `EXEC-aaaaaaa-1-2` |"), 1)

    def test_rerun_of_same_execution_replaces_instead_of_duplicating(self):
        first = MODULE.upsert_ledger("", sample(passed="2167"))
        second = MODULE.upsert_ledger(first, sample(passed="2168"))
        self.assertEqual(second.count("| `EXEC-aaaaaaa-1-2` |"), 1)
        self.assertIn("2168", second)
        self.assertNotIn("2167 |", second)

    def test_history_rows_are_never_dropped(self):
        ledger = MODULE.upsert_ledger("", sample("EXEC-aaaaaaa-1-2"))
        ledger = MODULE.upsert_ledger(ledger, sample("EXEC-bbbbbbb-3-4", commit_id="bbbbbbb"))
        self.assertEqual(ledger.count("\n| `EXEC-"), 2)

    def test_malformed_tail_is_refused(self):
        with self.assertRaises(ValueError):
            MODULE.upsert_ledger("# 台账\n\n自由文本结尾。\n", sample())


class MainTests(unittest.TestCase):
    def test_unreadable_source_exits_nonzero(self):
        code = MODULE.main(["--source", "nowhere.md", "--ledger", "out.md"],
                           read=lambda path: None)
        self.assertEqual(code, 1)

    def test_half_baked_run_is_not_written(self):
        seen: list[str] = []
        broken = FULL.replace(
            "- worktree_digest：`0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef`\n", ""
        )

        def read(path: Path):
            seen.append(str(path))
            return broken if str(path) == "src.md" else ""

        code = MODULE.main(["--source", "src.md", "--ledger", "out.md"], read=read)
        self.assertEqual(code, 1)
        self.assertNotIn("out.md", seen, "缺字段的运行不得触碰台账文件")


if __name__ == "__main__":
    unittest.main()
