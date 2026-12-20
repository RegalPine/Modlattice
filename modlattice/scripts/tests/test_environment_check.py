"""B02：环境预检不能把缺工具、错版本、未执行当通过。"""
import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("environment_check", Path(__file__).parents[1] / "environment-check.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class EnvironmentTests(unittest.TestCase):
    def runner(self, name, command):
        outputs = {"rust": "rustc 1.99.1", "cargo": "cargo 1.99.1", "node22": "v22.16.0",
                   "npm": "10.9.2", "tauri_cli_detected": "tauri-cli 2.0.0"}
        return {"name": name, "command": command, "status": "PASSED", "output": outputs.get(name, ""), "exit_code": 0}

    def test_wrong_or_unknown_node_version_is_blocked(self):
        for version in ("v24.13.0", "unknown"):
            result = MODULE.version_probe("node22", ["node", "--version"], r"v(\d+)\.",
                                          lambda m: m[1] == "22", lambda *_: {"status": "PASSED", "output": version})
            self.assertEqual(result["status"], "BLOCKED")

    def test_missing_environment_is_not_passed(self):
        results = {item["name"]: item for item in MODULE.check_environment(self.runner, {}, "Darwin")}
        self.assertEqual(results["postgres17_tls_pool"]["status"], "BLOCKED")
        self.assertEqual(results["linux_bwrap_namespace_mount"]["status"], "BLOCKED")
        self.assertEqual(results["tauri_native_window"]["status"], "NOT_EXECUTED")
        self.assertEqual(results["remote_mcp_lifecycle"]["status"], "NOT_EXECUTED")

    def test_pg_credentials_never_appear_in_command_or_result(self):
        results = MODULE.check_environment(self.runner, {"MODLATTICE_PREFLIGHT_PG_DSN": "secret-dsn"}, "Darwin")
        self.assertNotIn("secret-dsn", str(results))
        self.assertIn("postgres17_tls_pool", [item["name"] for item in results])

    def test_missing_bwrap_on_linux_is_blocked(self):
        with patch.object(MODULE.shutil, "which", return_value=None):
            results = MODULE.check_environment(self.runner, {}, "Linux")
        self.assertEqual(next(item for item in results if item["name"] == "linux_bwrap_namespace_mount")["status"], "BLOCKED")

    def test_failed_command_retains_exit_and_raw_digest(self):
        completed = subprocess.CompletedProcess(["probe"], 7, b"raw\r\n", b"error\n")
        with patch.object(MODULE.subprocess, "run", return_value=completed) as call:
            result = MODULE.probe("fixture", ["probe"])
        self.assertEqual(result["status"], "FAILED")
        self.assertEqual(result["exit_code"], 7)
        self.assertEqual(result["output_sha256"], MODULE.hashlib.sha256(b"raw\r\nerror\n").hexdigest())
        self.assertEqual(call.call_count, 1)
        self.assertNotIn("shell", call.call_args.kwargs)

    def test_missing_tool_and_timeout_are_not_success(self):
        for error, status in ((FileNotFoundError(), "BLOCKED"), (subprocess.TimeoutExpired(["probe"], 1), "FAILED")):
            with patch.object(MODULE.subprocess, "run", side_effect=error):
                self.assertEqual(MODULE.probe("fixture", ["probe"])["status"], status)


if __name__ == "__main__":
    unittest.main()
