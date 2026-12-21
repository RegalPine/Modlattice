"""B01：同次日志、退出码和套件归属不能制造假通过。"""
import hashlib
import importlib.util
import subprocess
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("evidence", Path(__file__).parents[1] / "evidence.py")
evidence = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(evidence)


def suite(package="modlattice_kernel", name="same", status="ok"):
    failed = int(status.lower() == "failed")
    return (f"Running unittests src/lib.rs (target/debug/deps/{package}-123456789abcdef0)\n"
            f"test {name} ... {status}\n"
            f"test result: {'FAILED' if failed else 'ok'}. {1-failed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out\n")


class EvidenceTests(unittest.TestCase):
    def invoke(self, raw, exit_code=0):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            log = root / "test.log"
            log.write_text(raw, encoding="utf-8")
            with patch.object(evidence, "OUT_DIR", root), patch.object(evidence, "toolchain", return_value=("cargo", "rustc", "host")), patch.object(evidence, "worktree_digest", return_value="tree"), patch.object(evidence, "git_output", return_value="commit"), patch("sys.argv", ["evidence", "--f", "TEST", "--log", str(log), "--exit-code", str(exit_code)]):
                code = evidence.main()
                report = root / "TEST-evidence.md"
                return code, report.read_text() if report.exists() else ""

    def test_failed_case_is_reported_without_key_error(self):
        code, report = self.invoke(suite(status="FAILED"), 101)
        self.assertNotEqual(code, 0)
        self.assertIn("FAILED", report)
        self.assertIn("101", report)

    def test_command_failure_overrides_passing_cases(self):
        code, report = self.invoke(suite() + "error: could not compile other package\n", 101)
        self.assertNotEqual(code, 0)
        self.assertIn("FAILED", report)

    def test_empty_and_truncated_logs_fail(self):
        for raw in ["", "error: compilation failed", suite().split("test result:")[0]]:
            self.assertNotEqual(self.invoke(raw)[0], 0)

    def test_ignored_with_reason_is_counted(self):
        # libtest 对 `#[ignore = "reason"]` 打印 `... ignored, reason`；
        # 不计入会造成「逐条结果与汇总不符」假红（poc/ 预研粗测正是此形态）。
        raw = ("Running unittests src/lib.rs (target/debug/deps/modlattice_kernel-123456789abcdef0)\n"
               "test rough ... ignored, 预研粗测：不进门禁\n"
               "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n")
        self.assertEqual(self.invoke(raw)[0], 0)
        rows = evidence.parse(raw)
        self.assertEqual([r["status"] for r in rows], ["IGNORED"])

    def test_same_case_names_keep_package_and_target(self):
        rows = evidence.parse(suite() + suite("modlattice_storage_sqlite"))
        self.assertEqual([r["crate"] for r in rows], ["modlattice-kernel", "modlattice-storage-sqlite"])
        self.assertNotEqual(rows[0]["target"], rows[1]["target"])

    def test_ambiguous_integration_owner_is_not_guessed(self):
        with patch.object(evidence, "INTEGRATION_OWNER", {"conformance": {"a", "b"}}):
            self.assertEqual(evidence.crate_of("tests/conformance.rs (target/debug/deps/conformance-123456789abcdef0)"), "unknown")

    def test_log_requires_explicit_command_exit_code(self):
        with patch("sys.argv", ["evidence", "--f", "TEST", "--log", "unused"]):
            self.assertNotEqual(evidence.main(), 0)

    def test_success_requires_complete_suites(self):
        self.assertEqual(self.invoke(suite())[0], 0)
        self.assertNotEqual(self.invoke(suite() + suite().split("test result:")[0])[0], 0)

    def test_unknown_owner_fails_gate(self):
        raw = suite("unregistered")
        self.assertNotEqual(self.invoke(raw)[0], 0)

    def test_explicit_binary_targets_belong_to_the_package(self):
        for target, owner in [("modlattice", "modlattice-cli"),
                              ("taskflow_golden_project", "taskflow"),
                              ("taskflow_golden_project_e2e", "taskflow")]:
            self.assertEqual(evidence.crate_of(
                f"unittests src/main.rs (target/debug/deps/{target}-123456789abcdef0)"), owner)
        self.assertEqual(evidence.suite_of("taskflow"), "doc")

    def test_duplicate_targets_use_exact_dep_info_source(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            dep = root / "target/debug/deps/same-123456789abcdef0.d"
            dep.parent.mkdir(parents=True)
            source_a = root / "crates/a/tests/same.rs"
            source_b = root / "crates/b/tests/same.rs"
            with patch.object(evidence, "ROOT", root), patch.object(evidence, "WORKSPACE_TARGETS", {
                "same": [("a", source_a, ["test"]), ("b", source_b, ["test"])]
            }), patch.object(evidence, "INTEGRATION_OWNER", {"same": {"a", "b"}}):
                target = "tests/same.rs (target/debug/deps/same-123456789abcdef0)"
                self.assertEqual(evidence.crate_of(target), "unknown")
                dep.write_text("binary: crates/b/tests/same.rs\n")
                self.assertEqual(evidence.crate_of(target), "b")

    def test_raw_log_digest_preserves_ansi_and_crlf(self):
        raw = "\x1b[32m" + suite().replace("\n", "\r\n") + "\x1b[0m"
        code, report = self.invoke(raw)
        self.assertEqual(code, 0)
        self.assertIn(hashlib.sha256(raw.encode()).hexdigest(), report)

    def test_worktree_fingerprint_includes_untracked_bytes(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            path = root / "new.rs"
            path.write_bytes(b"first")
            responses = [subprocess.CompletedProcess([], 0, stdout=str(root)),
                         subprocess.CompletedProcess([], 0, stdout=b"new.rs\0")]
            with patch.object(evidence.subprocess, "run", side_effect=responses):
                first = evidence.worktree_digest()
            path.write_bytes(b"second")
            with patch.object(evidence.subprocess, "run", side_effect=responses):
                second = evidence.worktree_digest()
            self.assertNotEqual(first, second)

    def test_zero_case_suite_is_valid_only_with_summary(self):
        raw = "Running unittests src/main.rs (target/debug/deps/modlattice_cli-123456789abcdef0)\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
        self.assertEqual(self.invoke(raw)[0], 0)

    def test_workspace_dir_attributes_second_workspace_crates(self):
        # FV-P1：为 poc/ 第二 workspace 出证据时，--workspace-dir 须让 poc crate 可归属，
        # 否则全部误判「套件归属无法确定」⇒ test_status=FAILED（假红）。
        poc_suite = ("Running unittests src/lib.rs (poc/target/debug/deps/poc07_z3_spike-123456789abcdef0)\n"
                     "test classify_maps_words ... ok\n"
                     "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n")
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            log = root / "poc.log"
            log.write_text(poc_suite, encoding="utf-8")
            members = {"poc07-z3-spike"}
            targets = {"poc07_z3_spike": [("poc07-z3-spike", root / "poc07/src/lib.rs", ["lib"])]}
            with patch.object(evidence, "OUT_DIR", root), \
                patch.object(evidence, "toolchain", return_value=("cargo", "rustc", "host")), \
                patch.object(evidence, "worktree_digest", return_value="tree"), \
                patch.object(evidence, "git_output", return_value="commit"), \
                patch.object(evidence, "_workspace_targets", return_value=(members, targets)), \
                patch("sys.argv", ["evidence", "--f", "POCW", "--log", str(log),
                                      "--exit-code", "0", "--workspace-dir", str(root)]):
                code = evidence.main()
                report = (root / "POCW-evidence.md").read_text()
            self.assertEqual(code, 0, report)
            self.assertIn("poc07-z3-spike", report)
            self.assertNotIn("套件归属无法确定", report)


if __name__ == "__main__":
    unittest.main()
