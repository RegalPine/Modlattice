#!/usr/bin/env python3
"""B02 环境预检：输出可对账 JSON；缺环境／未执行均非成功，绝不调用 shell。"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parent.parent
# cargo 探测在冷缓存下需要真实编译时间；超时仍判 FAILED（不因慢而降级为跳过）。
CARGO_TIMEOUT = 900
# 真窗口 smoke 的唯一合法命令，与 `check.sh` 的 `MODLATTICE_GATE_TAURI_WINDOW` 记录器逐字对齐
# （`test_environment_check.py` 拦住两处的漂移）：预检与门禁必须跑同一条用例，不得各有标准。
# `-- --ignored` 不是可选项：harness 带 `#[ignore]`（默认门禁不许弹用户窗口），少了它
# cargo 会以「0 passed; 1 ignored」退 0，把「一条没跑」报成「窗口验过」。
WINDOW_SMOKE = ["cargo", "test", "-p", "modlattice-desktop", "--features", "desktop",
                "--test", "native_window_smoke", "--", "--ignored"]
WINDOW_HARNESS = ROOT / "crates" / "modlattice-desktop" / "tests" / "native_window_smoke.rs"


def probe(name, command, timeout=CARGO_TIMEOUT):
    """保存同一次命令的退出码与原始字节摘要，不重新运行制造证据。"""
    try:
        result = subprocess.run(command, cwd=ROOT, capture_output=True, timeout=timeout)
    except FileNotFoundError:
        return {"name": name, "status": "BLOCKED", "reason": "工具不可用", "command": command}
    except subprocess.TimeoutExpired:
        return {"name": name, "status": "FAILED", "reason": "命令超时", "command": command}
    raw = result.stdout + result.stderr
    return {"name": name, "status": "PASSED" if result.returncode == 0 else "FAILED",
            "command": command, "exit_code": result.returncode,
            "output_sha256": hashlib.sha256(raw).hexdigest(),
            "output": raw[:1048576].decode("utf-8", errors="replace"),
            "truncated": len(raw) > 1048576}


def version_probe(name, command, pattern, expected, runner=probe):
    result = runner(name, command)
    if result["status"] == "PASSED":
        match = re.search(pattern, result["output"])
        if not match or not expected(match):
            result.update(status="BLOCKED", reason="当前版本不满足验收基线")
    return result


def has_graphical_session(environ, system):
    """图形会话判定：macOS 看平台，Linux/其他必须有 DISPLAY／WAYLAND_DISPLAY。

    托管 macOS runner 名义上是 Darwin，但它没有可交互 WindowServer 会话时 smoke 会真失败——
    那是真实结果（FAILED），不由本函数代为降级。
    """
    return system == "Darwin" or bool(environ.get("DISPLAY") or environ.get("WAYLAND_DISPLAY"))


def tauri_window_probe(runner=probe, environ=None, system=None, cli_available=True):
    """`tauri_native_window` 只能由真实执行决定，但也不得在未获许可时弹用户窗口。

    旧写法无条件写死 NOT_EXECUTED → 该探针永无 PASSED 路径，`p0-environment` 因此在任何
    机器上（哪怕 harness 已落、图形会话齐备）都翻不了绿。现按四层前提逐级判定：前三层缺任意
    一项诚实记 NOT_EXECUTED 并写明缺什么（不以 CLI 存在／feature 编译冒充）；前提齐备但未显式
    开开关时仍 NOT_EXECUTED（预检无权擅自开窗口）；开关开了才真跑用例并按退出码报告。
    """
    environ = os.environ if environ is None else environ
    system = platform.system() if system is None else system
    missing = []
    if not WINDOW_HARNESS.is_file():
        missing.append("缺真窗口 smoke 用例 native_window_smoke.rs")
    if not cli_available:
        missing.append("缺 tauri CLI")
    if not has_graphical_session(environ, system):
        missing.append("无图形会话（非 Darwin 且 DISPLAY／WAYLAND_DISPLAY 为空）")
    if missing:
        return {"name": "tauri_native_window", "status": "NOT_EXECUTED",
                "reason": "；".join(missing) + "——CLI 存在与 desktop feature 编译均不能证明真实窗口已启动／连接／操作／退出"}
    if environ.get("MODLATTICE_GATE_TAURI_WINDOW") != "1":
        return {"name": "tauri_native_window", "status": "NOT_EXECUTED",
                "reason": "真窗口前提已齐但未开 MODLATTICE_GATE_TAURI_WINDOW：预检不擅自弹出用户桌面窗口，"
                          "也不拿编译门禁冒充已执行"}
    return runner("tauri_native_window", WINDOW_SMOKE)


def overall_status(results):
    """总状态：全 PASSED 才 PASSED；任一 FAILED 即 FAILED；否则 BLOCKED（含未执行）。"""
    return "PASSED" if all(item["status"] == "PASSED" for item in results) else (
        "FAILED" if any(item["status"] == "FAILED" for item in results) else "BLOCKED")


def check_environment(runner=probe, environ=None, system=None):
    environ = os.environ if environ is None else environ
    system = platform.system() if system is None else system
    results = [
        version_probe("rust", ["rustc", "--version"], r"rustc (\d+)\.(\d+)\.(\d+)",
                      lambda m: tuple(map(int, m.groups())) >= (1, 99, 1), runner),
        runner("cargo", ["cargo", "--version"]),
        version_probe("node22", ["node", "--version"], r"v(\d+)\.", lambda m: m[1] == "22", runner),
        runner("npm", ["npm", "--version"]),
        runner("rmcp_features_compile", ["cargo", "check", "--locked", "-p", "modlattice-mcp"]),
    ]
    # B08 已交付 Remote MCP 的真实协议用例：预检直接跑该测试二进制，按退出码报告，
    # 不再用「feature 编译」冒充握手／会话／生命周期证据，也不写死 NOT_EXECUTED。
    results.append(
        runner(
            "remote_mcp_lifecycle",
            ["cargo", "test", "--locked", "-p", "modlattice-mcp", "--test", "remote_mcp_flow"],
        )
    )
    if system != "Linux":
        results.append({"name": "linux_bwrap_namespace_mount", "status": "BLOCKED",
                        "reason": "当前不是 Linux；不能以 Local 受控进程替代 Server 隔离"})
    elif not shutil.which("bwrap"):
        results.append({"name": "linux_bwrap_namespace_mount", "status": "BLOCKED",
                        "reason": "bubblewrap 不可用"})
    else:
        command = ["bwrap", "--unshare-all", "--die-with-parent", "--new-session",
                   "--ro-bind", "/usr", "/usr", "--proc", "/proc", "--dev", "/dev",
                   "--tmpfs", "/tmp"]
        for path in ("/bin", "/lib", "/lib64"):
            if Path(path).exists():
                command.extend(["--ro-bind", path, path])
        command.extend(["/usr/bin/true"])
        results.append(runner("linux_bwrap_namespace_mount", command))
    cli = runner("tauri_cli_detected", ["cargo", "tauri", "--version"])
    results.append(cli)
    # r2 更正：B11 已交付 Desktop 原生装配（main.rs／host.rs／commands.rs）与 `scripts/desktop-gate.py`
    # 的真实编译门禁，因此旧原因「原生宿主尚未接入」已失真；但 CLI 存在与 feature 编译都不能证明
    # 真实窗口已启动。本轮把此处原本写死的 NOT_EXECUTED 改为 `tauri_window_probe` 的真实判定，
    # 使「补齐 harness ＋图形会话＋显式开关」后 `p0-environment` 存在合法的 PASSED 路径。
    results.append(tauri_window_probe(runner, environ, system, cli["status"] == "PASSED"))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    results = check_environment()
    status = overall_status(results)
    print(json.dumps({"schema_version": 1, "scope": "B02_environment_not_P0_acceptance",
                      "recorded_at": datetime.now(timezone.utc).isoformat(),
                      "platform": platform.platform(), "status": status, "checks": results},
                     ensure_ascii=False, indent=2))
    return 0 if status == "PASSED" else 1


if __name__ == "__main__":
    sys.exit(main())
