"""B02：环境预检不能把缺工具、错版本、未执行当通过；真窗口探针也不得被写死成永不可翻绿。"""
import importlib.util
import itertools
from pathlib import Path
import subprocess
import tempfile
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
        self.assertEqual(results["linux_bwrap_namespace_mount"]["status"], "BLOCKED")
        self.assertEqual(results["tauri_native_window"]["status"], "NOT_EXECUTED")

    def test_remote_mcp_lifecycle_runs_real_test_binary(self):
        """r2：预检必须跑 B08 真实协议用例，不得再用写死的 NOT_EXECUTED 或仅编译代替。"""
        results = {item["name"]: item for item in MODULE.check_environment(self.runner, {}, "Darwin")}
        lifecycle = results["remote_mcp_lifecycle"]
        self.assertEqual(lifecycle["status"], "PASSED", "注入的用例通过时预检应如实报 PASSED")
        self.assertIn("remote_mcp_flow", lifecycle["command"])
        self.assertEqual(lifecycle["command"][:4], ["cargo", "test", "--locked", "-p"])

    def test_remote_mcp_lifecycle_failure_is_not_downgraded(self):
        """用例失败必须拖总结果为 FAILED，不能当成环境缺项 BLOCKED 后忽略。"""
        def failing(name, command):
            base = self.runner(name, command)
            if name == "remote_mcp_lifecycle":
                base.update(status="FAILED", exit_code=101)
            return base

        results = MODULE.check_environment(failing, {}, "Darwin")
        self.assertEqual(next(item for item in results if item["name"] == "remote_mcp_lifecycle")["status"], "FAILED")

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


class TauriWindowProbeTests(unittest.TestCase):
    """真窗口探针必须同时满足两面：有合法 PASSED 路径，且未经许不擅自弹窗口。

    旧实现无条件 append NOT_EXECUTED → `p0-environment` 在任何宿主都翻不了绿（探针自身没有
    PASSED 分支），属「写死项」而未完成的主计划阶段 1 要求。本组用例拿桩 runner 逐层验前提，
    并用一条全组合扫描守住「PASSED 只能来自一次真实命令调用」。
    """

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.harness = Path(self.tmp.name) / "native_window_smoke.rs"
        self.patcher = patch.object(MODULE, "WINDOW_HARNESS", self.harness)
        self.patcher.start()
        self.calls = []

    def tearDown(self):
        self.patcher.stop()
        self.tmp.cleanup()

    def green(self, name, command):
        self.calls.append((name, list(command)))
        # 版本类探针拿空输出会被判「不满足基线」→ BLOCKED，这里必须给真实样式的基础输出，
        # 不然“全绿”这个前提本身就凑不齐（上一轮就是这个原因误以为真窗口还卡在总状态上）。
        outputs = {"rust": "rustc 1.99.1", "node22": "v22.16.0", "npm": "10.9.2",
                   "tauri_cli_detected": "tauri-cli 2.0.0"}
        return {"name": name, "status": "PASSED", "command": list(command),
                "output": outputs.get(name, ""), "exit_code": 0}

    def red(self, name, command):
        self.calls.append((name, list(command)))
        return {"name": name, "status": "FAILED", "command": list(command), "output": "", "exit_code": 101}

    def harness_ready(self):
        self.harness.write_text("// 仅用于验证接线路径的占位用例文件\n", encoding="utf-8")

    def test_missing_harness_blocks_execution_and_names_the_gap(self):
        result = MODULE.tauri_window_probe(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": "1"}, "Darwin")
        self.assertEqual(result["status"], "NOT_EXECUTED")
        self.assertIn("native_window_smoke.rs", result["reason"])
        self.assertEqual(self.calls, [], "harness 不存在时不得调任何外部命令")

    def test_ready_prerequisites_with_switch_run_the_real_smoke(self):
        self.harness_ready()
        result = MODULE.tauri_window_probe(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": "1"}, "Darwin")
        self.assertEqual(result["status"], "PASSED", "前提齐备且开了开关时，探针必须真跑而非继续写死未执行")
        self.assertEqual(self.calls, [("tauri_native_window", MODULE.WINDOW_SMOKE)])

    def test_real_smoke_failure_is_not_downgraded_to_blocked(self):
        self.harness_ready()
        result = MODULE.tauri_window_probe(self.red, {"MODLATTICE_GATE_TAURI_WINDOW": "1"}, "Darwin")
        self.assertEqual(result["status"], "FAILED", "真跑了但红了，不得改成「未执行」放过")
        self.assertEqual(result["exit_code"], 101)

    def test_ready_but_switch_off_does_not_open_a_window(self):
        self.harness_ready()
        result = MODULE.tauri_window_probe(self.green, {}, "Darwin")
        self.assertEqual(result["status"], "NOT_EXECUTED")
        self.assertIn("MODLATTICE_GATE_TAURI_WINDOW", result["reason"])
        self.assertEqual(self.calls, [], "预检无权在未显式开的情况下弹用户桌面窗口")

    def test_headless_linux_without_display_is_not_executed(self):
        self.harness_ready()
        env = {"MODLATTICE_GATE_TAURI_WINDOW": "1"}
        headless = MODULE.tauri_window_probe(self.green, env, "Linux")
        self.assertEqual(headless["status"], "NOT_EXECUTED")
        self.assertIn("无图形会话", headless["reason"])
        self.assertEqual(self.calls, [])
        self.assertEqual(MODULE.tauri_window_probe(self.green, dict(env, DISPLAY=":0"), "Linux")["status"], "PASSED")
        self.assertEqual(len(self.calls), 1)

    def test_missing_cli_is_not_executed_even_with_harness_and_display(self):
        self.harness_ready()
        result = MODULE.tauri_window_probe(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": "1"}, "Darwin",
                                           cli_available=False)
        self.assertEqual(result["status"], "NOT_EXECUTED")
        self.assertIn("缺 tauri CLI", result["reason"])
        self.assertEqual(self.calls, [])

    def test_passed_never_appears_without_a_real_invocation(self):
        """全组合扫描：写死 PASSED／推定 PASSED 一律被拦，只有真调用了 smoke 才允许绿。"""
        for has_harness, cli_ok, system, switch in itertools.product(
                (False, True), (False, True), ("Darwin", "Linux"), ("0", "1")):
            self.calls.clear()
            if has_harness:
                self.harness_ready()
            else:
                self.harness.unlink(missing_ok=True)
            result = MODULE.tauri_window_probe(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": switch,
                                                           "DISPLAY": ":0"}, system, cli_available=cli_ok)
            if result["status"] == "PASSED":
                self.assertEqual(self.calls, [("tauri_native_window", MODULE.WINDOW_SMOKE)],
                                 f"组合 {has_harness}/{cli_ok}/{system}/{switch} 未真跑就报了 PASSED")
                self.assertTrue(has_harness and cli_ok and switch == "1")
            else:
                self.assertIn(result["status"], {"NOT_EXECUTED", "FAILED"})

    def test_probe_command_is_the_same_one_the_gate_recorder_runs(self):
        """预检与门禁必须跑同一条用例，否则两处「窗口验过」不是同一件事。"""
        script = (Path(__file__).parents[1] / "check.sh").read_text(encoding="utf-8")
        self.assertIn(" ".join(MODULE.WINDOW_SMOKE), script)

    def test_ignored_harness_and_explicit_ignore_flag_go_together(self):
        """`#[ignore]` 与 `-- --ignored` 必须同时存在，否则两种假绿各占一头。

        去掉 `--ignored`：cargo 以「0 passed; 1 ignored」退 0，探针会报「窗口验过」而一条未跑；
        去掉 `#[ignore]`：默认 `cargo test --workspace` 与 `desktop-feature` 步就会在开发者
        桌面弹窗口。两个前提彼此制衡，以文件与命令两头各自钉住。
        """
        # 本类的 setUp 把 WINDOW_HARNESS 桩到了临时目录，故这里直接算仓库里的真路径。
        harness = Path(__file__).resolve().parents[2] / "crates/modlattice-desktop/tests/native_window_smoke.rs"
        self.assertIn("--ignored", MODULE.WINDOW_SMOKE)
        self.assertTrue(harness.is_file(), "harness 已属本批交付，不得从树上消失")
        # 这里必须锚「行首属性紧贴真窗口用例自身」，而不是子串：本文件的注释里也写
        # `#[ignore]`，子串断言会被散文满足而丢掉真正的跳屏防御（已拿变异注入实测）。
        self.assertRegex(
            harness.read_text(encoding="utf-8"),
            r"(?ms)^#\[ignore[^\n]*\n(?:#[^\n]*\n)*fn native_window_is_created_operated_and_closed_for_real\b",
            "真窗口用例必须带自身的行首 `#[ignore]` 属性，否则默认门禁会弹用户桌面窗口",
        )

    def test_overall_status_can_turn_passed_once_every_probe_is_green(self):
        """把旧缺陷钉死：写死 NOT_EXECUTED 时 total 永不可能 PASSED，补齐后必须能。"""
        self.harness_ready()
        # Linux 分支会去查 bwrap；本宿主没有它，不桩掉的话总状态因「缺 bubblewrap」而 BLOCKED，
        # 本用例要验的是「真窗口不再是死路」，故把另一个环境缺项排除在变量之外。
        with patch.object(MODULE.shutil, "which", return_value="/usr/bin/bwrap"):
            results = MODULE.check_environment(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": "1", "DISPLAY": ":0"},
                                               "Linux")
            self.assertEqual(MODULE.overall_status(results), "PASSED")
            self.harness.unlink()
            self.calls.clear()
            results = MODULE.check_environment(self.green, {"MODLATTICE_GATE_TAURI_WINDOW": "1", "DISPLAY": ":0"},
                                               "Linux")
        self.assertEqual(MODULE.overall_status(results), "BLOCKED")


if __name__ == "__main__":
    unittest.main()
