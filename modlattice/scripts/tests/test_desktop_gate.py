"""B11：Desktop feature 门禁探测不能把缺系统依赖当通过，也不能静默跳过。"""
import importlib.util
from pathlib import Path
import subprocess
import unittest

SPEC = importlib.util.spec_from_file_location("desktop_gate", Path(__file__).parents[1] / "desktop-gate.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


def completed(returncode):
    return subprocess.CompletedProcess(["pkg-config", "--exists", MODULE.LINUX_WEBKIT_PKG], returncode, b"", b"")


class DesktopGateTests(unittest.TestCase):
    def test_forced_on_and_off_are_explicit(self):
        self.assertEqual(MODULE.detect({MODULE.FORCE_ENV: "1"}, "Linux")["status"], "EXECUTED")
        self.assertEqual(MODULE.detect({MODULE.FORCE_ENV: "0"}, "Darwin")["status"], "BLOCKED")

    def test_macos_and_windows_are_executable(self):
        self.assertEqual(MODULE.detect({}, "Darwin")["status"], "EXECUTED")
        self.assertEqual(MODULE.detect({}, "Windows")["status"], "EXECUTED")

    def test_linux_with_webkit_is_executable(self):
        result = MODULE.detect({}, "Linux", which=lambda _: "/usr/bin/pkg-config",
                              run=lambda *a, **k: completed(0))
        self.assertEqual(result["status"], "EXECUTED")

    def test_linux_without_webkit_is_blocked_not_skipped(self):
        result = MODULE.detect({}, "Linux", which=lambda _: "/usr/bin/pkg-config",
                              run=lambda *a, **k: completed(1))
        self.assertEqual(result["status"], "BLOCKED")
        self.assertIn("webkit2gtk-4.1", result["reason"])

    def test_linux_without_pkg_config_is_blocked(self):
        result = MODULE.detect({}, "Linux", which=lambda _: None)
        self.assertEqual(result["status"], "BLOCKED")
        self.assertIn("pkg-config", result["reason"])

    def test_probe_timeout_and_os_error_are_blocked(self):
        for error in (subprocess.TimeoutExpired(["pkg-config"], 1), OSError("boom")):
            result = MODULE.detect({}, "Linux", which=lambda _: "/usr/bin/pkg-config",
                                  run=lambda *a, **k: (_ for _ in ()).throw(error))
            self.assertEqual(result["status"], "BLOCKED")

    def test_unknown_platform_is_blocked(self):
        self.assertEqual(MODULE.detect({}, "Plan9")["status"], "BLOCKED")

    def test_probe_never_uses_shell(self):
        seen = {}

        def run(command, **kwargs):
            seen["command"] = command
            seen["kwargs"] = kwargs
            return completed(0)

        MODULE.detect({}, "Linux", which=lambda _: "/usr/bin/pkg-config", run=run)
        self.assertEqual(seen["command"], ["/usr/bin/pkg-config", "--exists", MODULE.LINUX_WEBKIT_PKG])
        self.assertNotIn("shell", seen["kwargs"])

    def test_forced_off_wins_over_capable_platform(self):
        # 显式关闭优先于平台能力，避免 CI 因缓存误判为已执行。
        self.assertEqual(MODULE.detect({MODULE.FORCE_ENV: "0"}, "Darwin")["status"], "BLOCKED")


if __name__ == "__main__":
    unittest.main()
