#!/usr/bin/env python3
"""Desktop（Tauri）feature 门禁可执行性探测。

只回答一个问题：当前环境能否**真实**编译 `modlattice-desktop --features desktop`。
缺系统依赖时必须返回 BLOCKED 并给出原因，绝不因「跳过」而伪报通过
（计划 §383：无图形环境仍能运行核心门禁；Desktop 专属 CI 必须实际构建／启动）。

环境变量 `MODLATTICE_GATE_DESKTOP=1|0` 可强制开启／关闭，用于 CI 显式声明。

本脚本不调用 shell（只用可执行文件路径 + 参数列表），探测结果可被单测注入替换。
"""
from __future__ import annotations

import argparse
import json
import os
import platform
import shutil
import subprocess
import sys
from datetime import datetime, timezone

FORCE_ENV = "MODLATTICE_GATE_DESKTOP"
LINUX_WEBKIT_PKG = "webkit2gtk-4.1"
EXECUTED = "EXECUTED"
BLOCKED = "BLOCKED"


def detect(environ=None, system=None, which=shutil.which, run=subprocess.run):
    """返回 ``{"status": EXECUTED|BLOCKED, "reason": str}``。"""
    environ = os.environ if environ is None else environ
    system = platform.system() if system is None else system

    forced = environ.get(FORCE_ENV)
    if forced == "1":
        return {"status": EXECUTED, "reason": f"{FORCE_ENV}=1 强制执行"}
    if forced == "0":
        return {"status": BLOCKED, "reason": f"{FORCE_ENV}=0 显式关闭"}

    if system == "Darwin":
        return {"status": EXECUTED, "reason": "macOS 自带 WebKit 框架"}
    if system == "Windows":
        return {"status": EXECUTED, "reason": "Windows 假定具备 WebView2 运行时"}

    if system == "Linux":
        pkg_config = which("pkg-config")
        if pkg_config is None:
            return {"status": BLOCKED, "reason": "pkg-config 不可用，无法确认 webkit2gtk-4.1"}
        command = [pkg_config, "--exists", LINUX_WEBKIT_PKG]
        try:
            completed = run(command, capture_output=True, timeout=60)
        except subprocess.TimeoutExpired:
            return {"status": BLOCKED, "reason": "pkg-config 探测超时"}
        except OSError as exc:
            return {"status": BLOCKED, "reason": f"pkg-config 无法执行: {exc}"}
        if completed.returncode == 0:
            return {"status": EXECUTED, "reason": f"pkg-config 找到 {LINUX_WEBKIT_PKG}"}
        return {
            "status": BLOCKED,
            "reason": f"缺少系统库 {LINUX_WEBKIT_PKG}（libwebkit2gtk-4.1-dev 等）",
        }

    return {"status": BLOCKED, "reason": f"未识别的平台 {system}"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--field", choices=("status", "reason"),
                        help="只输出单个字段（供 shell 捕获）；缺省输出完整 JSON")
    args = parser.parse_args()

    result = detect()
    if args.field:
        print(result[args.field])
        return 0

    print(json.dumps({
        "schema_version": 1,
        "scope": "desktop_feature_gate_not_native_window_acceptance",
        "recorded_at": datetime.now(timezone.utc).isoformat(),
        "platform": platform.platform(),
        "status": result["status"],
        "reason": result["reason"],
    }, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
