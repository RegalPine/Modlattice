#!/usr/bin/env python3
"""运行台账 `docs/implementation/RUN-LEDGER.md`：把每轮门禁的真实运行身份累积成**只追加**的账本。

动机（计划 §五 B12 实施项 8／台账 B12-T3b）：`CI-evidence.md` 每轮被 `evidence.py` 整体重写，
只留最后一次运行；而把早期证据文档「复补」到某次真实运行时，引用的 `EXEC-…` 必须能在一个
**不会被覆盖**的账本里回读，否则复补断言会随下一轮门禁凭空失效。

本脚本只做三件事，且全部是可单测的纯函数：
- `parse_run`：从 `CI-evidence.md` 读出 execution_id／commit_id／worktree_digest／原始日志
  SHA-256／命令退出码／test_status／passed／failed／timestamp／工具链；任一必需字段缺失即返回
  `None`（宁可退出 1，也不往账本里写半成品）；
- `render_row`：渲染成一行 Markdown 表格记录；
- `upsert_ledger`：追加到账本；同一 `execution_id` 已存在则**替换**该行（同一轮重跑不重复记账），
  绝不删除或改写其它历史行。

`--dry-run` 只打印将要写入的行，便于取证而不改文件。
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Callable

ROOT = Path(__file__).resolve().parent.parent
SOURCE_DEFAULT = ROOT / "docs" / "implementation" / "CI-evidence.md"
LEDGER_DEFAULT = ROOT / "docs" / "implementation" / "RUN-LEDGER.md"

HEADER = """# 门禁运行台账（RUN-LEDGER）

本文件由 `scripts/run-ledger.py` **只追加**维护：每一行对应一次真实执行过的门禁运行，
`execution_id`／`commit_id`／`worktree_digest` 均取自该轮 `scripts/evidence.py` 写出的
`CI-evidence.md`。早期证据文档的执行身份复补（台账 B12-T3b）必须引用本表里真实存在的编号，
`scripts/acceptance-manifest.py` 会交叉核对；引用不存在的编号判 FAILED。

本表不构成通过结论：`test_status=FAILED` 的行同样会被记入，因为失败运行同样是发生过的事实。

| execution_id | commit_id | worktree_digest | 原始日志 SHA-256 | 退出码 | test_status | passed | failed | timestamp | 工具链 |
|---|---|---|---|---|---|---:|---:|---|---|
"""

#: 必需字段：缺任何一个都不写入账本。
REQUIRED_FIELDS = ("execution_id", "commit_id", "worktree_digest", "test_status", "timestamp")


def _field(text: str, label: str) -> str | None:
    """读取 `- <label>：` 后面被反引号包裹或裸写的值。"""
    match = re.search(rf"^- {re.escape(label)}：`?([^`\n]+?)`?$", text, re.MULTILINE)
    return match.group(1).strip() if match else None


def _rest_of_line(text: str, label: str) -> str:
    """读取 `- <label>：` 到行尾的原文（适用于含多个反引号段的工具链行）。"""
    match = re.search(rf"^- {re.escape(label)}：(.*)$", text, re.MULTILINE)
    return match.group(1).strip().replace("|", "\\|") if match else ""


def parse_run(text: str) -> dict[str, str] | None:
    """从一轮 `CI-evidence.md` 文本解析运行身份；必需字段缺失 ⇒ None。"""
    run: dict[str, str] = {
        "execution_id": _field(text, "execution_id") or "",
        "commit_id": _field(text, "commit_id") or "",
        "worktree_digest": _field(text, "worktree_digest") or "",
        "log_sha256": _field(text, "原始日志 SHA-256") or "",
        "exit_code": _field(text, "命令退出码") or "",
        "test_status": _field(text, "test_status") or "",
        "timestamp": _field(text, "timestamp") or "",
        "toolchain": _rest_of_line(text, "工具链"),
    }
    summary = re.search(r"汇总：(\d+) passed / (\d+) failed", text)
    run["passed"] = summary.group(1) if summary else ""
    run["failed"] = summary.group(2) if summary else ""
    if any(not run[field] for field in REQUIRED_FIELDS):
        return None
    if not summary:
        return None
    return run


def render_row(run: dict[str, str]) -> str:
    return (
        f"| `{run['execution_id']}` | `{run['commit_id']}` | `{run['worktree_digest'][:16]}…` | "
        f"`{run['log_sha256'][:16]}…` | {run['exit_code'] or '—'} | {run['test_status']} | "
        f"{run['passed']} | {run['failed']} | {run['timestamp']} | {run['toolchain']} |"
    )


def upsert_ledger(existing: str, run: dict[str, str]) -> str:
    """追加或替换历史行：同 execution_id 替换，其余行原样保留。"""
    row = render_row(run)
    if not existing.strip():
        return HEADER + row + "\n"
    marker = f"| `{run['execution_id']}` |"
    lines = existing.splitlines()
    for index, line in enumerate(lines):
        if line.startswith(marker):
            lines[index] = row
            return "\n".join(lines) + "\n"
    # 末行必须是表格行才允许直接追加，否则宁可报错也不写出畸形表格。
    if not lines or not lines[-1].startswith("|"):
        raise ValueError("RUN-LEDGER 末行不是表格行，拒绝追加（先修文件再重跑）")
    lines.append(row)
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None, read: Callable[[Path], str | None] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--source", default=str(SOURCE_DEFAULT), help="本轮 CI-evidence.md 路径")
    parser.add_argument("--ledger", default=str(LEDGER_DEFAULT), help="运行台账路径")
    parser.add_argument("--dry-run", action="store_true", help="只打印将写入的行，不改文件")
    args = parser.parse_args(argv)

    reader = read or (lambda path: path.read_text(encoding="utf-8") if path.is_file() else None)
    source = reader(Path(args.source))
    if source is None:
        print(f"✗ 运行记录不可读：{args.source}", file=sys.stderr)
        return 1
    run = parse_run(source)
    if run is None:
        print(f"✗ {args.source} 缺少必需字段（{'、'.join(REQUIRED_FIELDS)} 与 passed/failed 汇总），"
              "拒绝写入运行台账", file=sys.stderr)
        return 1
    if args.dry_run:
        print(render_row(run))
        return 0
    ledger = Path(args.ledger)
    try:
        ledger.write_text(upsert_ledger(reader(ledger) or "", run), encoding="utf-8")
    except ValueError as error:
        print(f"✗ {error}", file=sys.stderr)
        return 1
    print(f"已记录运行 {run['execution_id']}（commit {run['commit_id']}，"
          f"{run['passed']} passed / {run['failed']} failed）→ {ledger.name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
