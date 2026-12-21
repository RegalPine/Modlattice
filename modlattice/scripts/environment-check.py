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
    results.append(runner("tauri_cli_detected", ["cargo", "tauri", "--version"]))
    # r2 更正：B11 已交付 Desktop 原生装配（main.rs／host.rs／commands.rs）与
    # `scripts/desktop-gate.py` 的真实编译门禁，因此旧原因「原生宿主尚未接入」已失真；
    # 但**启动真实窗口**需要图形会话，本机未执行 → 仍诚实 NOT_EXECUTED，不得以编译门禁替代。
    results.append({"name": "tauri_native_window", "status": "NOT_EXECUTED",
                    "reason": "CLI 存在与 desktop feature 编译（见 desktop-gate.py）均不能证明真实窗口已启动"
                              "／连接／操作／退出；需图形会话环境，本机未执行"})
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    results = check_environment()
    status = "PASSED" if all(item["status"] == "PASSED" for item in results) else (
        "FAILED" if any(item["status"] == "FAILED" for item in results) else "BLOCKED")
    print(json.dumps({"schema_version": 1, "scope": "B02_environment_not_P0_acceptance",
                      "recorded_at": datetime.now(timezone.utc).isoformat(),
                      "platform": platform.platform(), "status": status, "checks": results},
                     ensure_ascii=False, indent=2))
    return 0 if status == "PASSED" else 1


if __name__ == "__main__":
    sys.exit(main())
