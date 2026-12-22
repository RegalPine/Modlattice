"""跨 runner steps 合并守卫：每 key 单条、同键异状态必须人工裁决并留双方原文。

主计划阶段 3「聚合」的真实陷阱：`acceptance-manifest.py::parse_steps` 对同一 key **静默取末条**。
把三台 runner 的 steps 直接 `cat` 在一起时，一台的 FAILED 会被另一台的 PASSED 悄悄盖掉，
而总验收看不出发生过什么。本测试固化合并器的拒绝路径与溯源要求：合并结果必须单键单条、
detail 必须带 host/commit，冲突未裁决就不落盘。
"""
import importlib.util
from pathlib import Path
import tempfile
import unittest

SCRIPTS = Path(__file__).parents[1]
SPEC = importlib.util.spec_from_file_location("steps_merge", SCRIPTS / "steps-merge.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
# 合并产物要能被判定器原样消费：直接复用 acceptance-manifest.py 的解析函数做闭环校验。
MANIFEST_SPEC = importlib.util.spec_from_file_location("acceptance_manifest",
                                                      SCRIPTS / "acceptance-manifest.py")
MANIFEST = importlib.util.module_from_spec(MANIFEST_SPEC)
MANIFEST_SPEC.loader.exec_module(MANIFEST)

LEDGER = """| `EXEC-aaaaaaa-1-101010` | `aaaaaaa` | x | y | 0 | PASSED | 1 | 0 | t | z |
"""


def entry(host, commit, key, status, detail="ok"):
    return {"host": host, "stamp": "20261223T010203Z", "commit": commit, "file": f"f-{host}.tsv",
            "key": key, "status": status, "detail": detail}


class IdentityTest(unittest.TestCase):
    def test_parses_snapshot_convention(self):
        self.assertEqual({"host": "macos-arm64", "stamp": "20261222T212241Z", "commit": "446218f"},
                         MODULE.identity_from_name("steps-macos-arm64-20261222T212241Z-446218f.tsv"))
        # 真实 runner 标识带下划线（host_id() 产 x86_64），不得被当成非法命名。
        self.assertEqual("linux-x86_64",
                         MODULE.identity_from_name("steps-linux-x86_64-20261223T010203Z-abcdfff.tsv")["host"])

    def test_names_emitted_by_snapshot_script_are_parseable(self):
        """两个脚本对命名的理解必须一致，否则快照能入库却永不可合并。"""
        snapshot_spec = importlib.util.spec_from_file_location(
            "steps_snapshot", SCRIPTS / "steps-snapshot.py"
        )
        snapshot = importlib.util.module_from_spec(snapshot_spec)
        snapshot_spec.loader.exec_module(snapshot)
        for system, machine in (("Darwin", "arm64"), ("Linux", "x86_64"), ("Windows", "AMD64")):
            host = snapshot.host_id(system, machine)
            name = snapshot.snapshot_name(host, "20261223T010203Z", "abcdfff")
            self.assertEqual(host, MODULE.identity_from_name(name)["host"], name)

    def test_rejects_unknown_identity(self):
        for name in ("steps.tsv", "steps-446218f.tsv", "steps-macos-arm64-446218f.tsv"):
            with self.assertRaises(MODULE.MergeError, msg=name):
                MODULE.identity_from_name(name)


class ReadRecordsTest(unittest.TestCase):
    def test_rejects_malformed_rows(self):
        with self.assertRaises(MODULE.MergeError):
            MODULE.read_records("fmt PASSED\n", "x.tsv")
        with self.assertRaises(MODULE.MergeError):
            MODULE.read_records("fmt\tGREEN\td\n", "x.tsv")
        with self.assertRaises(MODULE.MergeError):
            MODULE.read_records("", "x.tsv")

    def test_rejects_intra_file_conflict(self):
        """同一份快照里同键互斥状态说明门禁自身记录矛盾，不能靠「取末条」蒙过去。"""
        with self.assertRaises(MODULE.MergeError):
            MODULE.read_records("fmt\tPASSED\ta\nfmt\tFAILED\tb\n", "x.tsv")


class MergeTest(unittest.TestCase):
    def test_same_status_across_runners_merges_into_one_traced_row(self):
        log = [entry("macos-arm64", "aaaaaaa", "fmt", "PASSED", "cargo fmt 退出码 0"),
               entry("linux-x86_64", "bbbbbbb", "fmt", "PASSED", "cargo fmt 退出码 0")]
        merged, conflicts = MODULE.merge(log, {}, {})
        self.assertEqual([], conflicts)
        self.assertEqual(1, len(merged))
        key, status, detail = merged[0]
        self.assertEqual(("fmt", "PASSED"), (key, status))
        for marker in ("host=macos-arm64", "commit=aaaaaaa", "host=linux-x86_64", "commit=bbbbbbb"):
            self.assertIn(marker, detail)

    def test_conflicting_status_is_not_merged(self):
        log = [entry("macos-arm64", "aaaaaaa", "linux-sandbox", "PASSED", "真隔离用例过"),
               entry("linux-x86_64", "bbbbbbb", "linux-sandbox", "FAILED", "退出码 101")]
        merged, conflicts = MODULE.merge(log, {}, {})
        self.assertEqual([], [row for row in merged if row[0] == "linux-sandbox"])
        self.assertEqual(1, len(conflicts))
        for fragment in ("PASSED", "FAILED", "macos-arm64", "linux-x86_64", "退出码 101", "真隔离用例过"):
            self.assertIn(fragment, conflicts[0], "冲突报告必须留双方原文")

    def test_resolution_requires_note_and_keeps_candidates(self):
        log = [entry("macos-arm64", "aaaaaaa", "fv-bench", "BLOCKED", "默认不跑"),
               entry("linux-x86_64", "bbbbbbb", "fv-bench", "PASSED", "基准在预算内")]
        with self.assertRaises(MODULE.MergeError):
            MODULE.merge(log, {"fv-bench": "BLOCKED"}, {})
        with self.assertRaises(MODULE.MergeError):
            MODULE.merge(log, {"fv-bench": "FAILED"}, {"fv-bench": "依据"})  # 裁决状态不在候选集里
        merged, conflicts = MODULE.merge(log, {"fv-bench": "BLOCKED"}, {"fv-bench": "以 macos 轮为准"})
        self.assertEqual([], conflicts)
        self.assertEqual("BLOCKED", merged[0][1])
        self.assertIn("以 macos 轮为准", merged[0][2])
        self.assertIn("BLOCKED@macos-arm64/aaaaaaa", merged[0][2])
        self.assertIn("PASSED@linux-x86_64/bbbbbbb", merged[0][2])


class MainTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def snapshot(self, host, commit, text):
        path = self.root / f"steps-{host}-20261223T010203Z-{commit}.tsv"
        path.write_text(text, encoding="utf-8")
        return str(path)

    def test_writes_merged_file_that_manifest_can_consume(self):
        a = self.snapshot("macos-arm64", "aaaaaaa", "fmt\tPASSED\tcargo fmt 退出码 0\n")
        b = self.snapshot("linux-x86_64", "aaaaaaa", "fmt\tPASSED\tcargo fmt 退出码 0\n"
                                                     "linux-sandbox\tBLOCKED\t缺 bwrap\n")
        out = self.root / "merged.tsv"
        code = MODULE.main(["--input", a, "--input", b, "--out", str(out),
                           "--ledger", str(self.root / "ledger.md")])
        # 台账缺文件也不该编造 execution_id：溯源写成 `exec=?`，判定仍照旧。
        self.assertEqual(0, code)
        text = out.read_text(encoding="utf-8")
        self.assertIn("# inputs=2 份快照 / keys=2", text)
        steps = MANIFEST.parse_steps(text)
        self.assertEqual({"fmt", "linux-sandbox"}, set(steps))
        self.assertEqual("PASSED", steps["fmt"]["status"])
        self.assertEqual("BLOCKED", steps["linux-sandbox"]["status"])
        self.assertIn("commit=aaaaaaa", steps["fmt"]["detail"])

    def test_conflict_exits_two_and_writes_nothing(self):
        a = self.snapshot("macos-arm64", "aaaaaaa", "doc\tPASSED\tdoc 绿\n")
        b = self.snapshot("windows-x86_64", "aaaaaaa", "doc\tFAILED\trustdoc 报错\n")
        out = self.root / "merged.tsv"
        self.assertEqual(2, MODULE.main(["--input", a, "--input", b, "--out", str(out)]))
        self.assertFalse(out.exists())
        self.assertEqual(0, MODULE.main(["--input", a, "--input", b, "--out", str(out),
                                        "--resolve", "doc=PASSED",
                                        "--note", "doc=windows 轮缺 WebKit 系统依赖，见 B12 项 6"]))
        self.assertIn("裁决：", out.read_text(encoding="utf-8"))

    def test_rejects_unnamed_input_and_missing_keys(self):
        stray = self.root / "steps.tsv"
        stray.write_text("fmt\tPASSED\tx\n", encoding="utf-8")
        self.assertEqual(1, MODULE.main(["--input", str(stray)]))
        self.assertEqual(1, MODULE.main(["--input", str(self.root / "nope.tsv")]))
        self.assertEqual(1, MODULE.main([]))

    def test_execution_id_lookup_is_honest(self):
        log = [entry("macos-arm64", "aaaaaaa", "fmt", "PASSED"), entry("linux-x86_64", "zzzzzzz", "fmt", "PASSED")]
        execs = MODULE.execution_ids(log, LEDGER)
        self.assertEqual("EXEC-aaaaaaa-1-101010", execs["aaaaaaa"])
        self.assertEqual("?", execs["zzzzzzz"], "查不到编号时留 `?`，不得凭空造一个 EXEC-…")


if __name__ == "__main__":
    unittest.main()
