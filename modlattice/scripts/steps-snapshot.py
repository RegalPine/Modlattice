#!/usr/bin/env python3
"""把一轮真实门禁的 steps 记录快照进 tracked 目录 `docs/implementation/acceptance/`。

动机（主计划阶段 3「聚合」）：合并规则要求每条 PASSED 都能回答「**哪个 runner·哪次运行·哪个
commit**」。此前这一步靠手工 `cp` 加记忆命名——一旦漏写 commit 或时间戳，事后就无法判定某条
记录出自哪轮运行，而 `acceptance-manifest.py` 只看 key/status，不会替你核对身份。本脚本把
命名与校验固化为代码，并且严格 fail-closed：

- 目标名固定 `steps-<host>-<UTC stamp>-<commit>.tsv`（host 由平台推导，commit 取 HEAD 短哈希）；
- 源文件缺失／空／含畸形行 ⇒ 拒绝产出（不留下「看着对」的空快照）；
- 该 commit 在 `RUN-LEDGER.md` 里查不到 execution_id ⇒ 拒绝（快照必须能反查运行身份；
  正常跑过 `check.sh` 的轮次一定会有该行）；
- 目标已存在且内容不同 ⇒ 拒绝覆盖（防静默改史），确要重写显式加 `--force`；
- 快照写入后同步维护同目录的 `INDEX.md`（一行一份快照：文件／runner／commit／execution_id／计数），
  同一文件只替换自己那一行，不改动历史行。

`--dry-run` 只打印将要写入的文件名与计数，便于取证而不改文件。
"""
from __future__ import annotations

import argparse
import platform
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STEPS_DEFAULT = ROOT / "target" / "gate" / "steps.tsv"
OUT_DIR_DEFAULT = ROOT / "docs" / "implementation" / "acceptance"
LEDGER_DEFAULT = ROOT / "docs" / "implementation" / "RUN-LEDGER.md"
INDEX_HEADER = """# 门禁 steps 快照索引（tracked）

本表把 `docs/implementation/acceptance/` 下每一份 steps 快照对到「哪个 runner·哪轮运行·
哪个 commit」：新行由 `scripts/steps-snapshot.py` 写入快照时自动维护（同文件只替换自己那行），
早于该约定的两份快照人工补登并在 commit／执行身份列写明缺什么。`scripts/tests/test_steps_snapshot.py`
断言本表与目录里的文件一一对应；跨 runner 合并（`scripts/steps-merge.py`）只接受本目录里
符合 `steps-<host>-<UTC stamp>-<commit>.tsv` 命名的快照。

| 快照文件 | runner | commit | execution_id | 计数 | 备注 |
|---|---|---|---|---|---|
"""


def index_row(name: str, host: str, commit: str, execution_id: str,
              counts: dict[str, int], note: str) -> str:
    # commit／execution_id 加反引号，与手工补登的历史行同一排版（台账是给人对表的）。
    cells = (name, host, f"`{commit}`", f"`{execution_id}`",
             ", ".join(f"{k}={v}" for k, v in sorted(counts.items())),
             (note or "—").replace("|", "\\|"))
    return "| " + " | ".join(cells) + " |"


def upsert_index(existing: str, row: str, name: str) -> str:
    """追加或替换本快照那一行；历史行原样保留（账本不能重写发生过的事）。"""
    if not existing.strip():
        return INDEX_HEADER + row + "\n"
    lines = existing.splitlines()
    marker = f"| `{name}` |"
    plain_marker = f"| {name} |"
    for index, line in enumerate(lines):
        if line.startswith(marker) or line.startswith(plain_marker):
            lines[index] = row
            return "\n".join(lines) + "\n"
    if not lines[-1].startswith("|"):
        raise RuntimeError("INDEX.md 末行不是表格行，拒绝追加（先修文件再重跑）")
    lines.append(row)
    return "\n".join(lines) + "\n"

#: 与 `acceptance-manifest.py` 认得的取值保持一致；出现别的状态说明门禁被改坏了，拒绝入档。
VALID_STATUSES = {
    "PASSED", "FAILED", "BLOCKED", "NOT_RECORDED", "EXECUTED",
    "NOT_EXECUTED", "MISSING", "OPEN_LEGACY", "EXEMPT",
}
KEY_RE = re.compile(r"^[a-z][a-z0-9-]*$")


def parse_rows(text: str) -> list[tuple[int, str, str, str]]:
    """把 steps 文本解析成 `[(行号, key, status, detail)]`，保留重复行不做覆盖。

    `parse_steps` 同键静默取末条；快照这里要的是**原始事实**，故不去重，交由
    `validate_rows` 判断同键重复是否构成畸形记录。
    """
    rows: list[tuple[int, str, str, str]] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        key = fields[0].strip()
        status = fields[1].strip().upper() if len(fields) > 1 else ""
        detail = fields[2].strip() if len(fields) > 2 else ""
        rows.append((number, key, status, detail))
    return rows


def validate_rows(text: str) -> list[str]:
    """返回畸形项清单（空即合法）：字段非法、同键状态自相矛盾都算。"""
    problems: list[str] = []
    seen: dict[str, str] = {}
    for number, key, status, _detail in parse_rows(text):
        if not KEY_RE.match(key):
            problems.append(f"第 {number} 行 job 键不合法：{key!r}")
        if status not in VALID_STATUSES:
            problems.append(f"第 {number} 行状态不合法：{status!r}（合法取值见 VALID_STATUSES）")
        if key in seen and seen[key] != status:
            problems.append(
                f"第 {number} 行与同键前值矛盾：{key} {seen[key]} → {status}"
                "（同一轮 steps 里同键必须单条，重复且异值无法判定真实结论）"
            )
        seen[key] = status
    return problems


def host_id(system: str | None = None, machine: str | None = None) -> str:
    """推导 runner 标识：`macos-arm64` / `linux-x86_64` / `windows-x86_64`。"""
    sys_name = (system or platform.system()).lower()
    arch = (machine or platform.machine()).lower()
    alias = {"darwin": "macos", "linux": "linux", "windows": "windows"}.get(sys_name, sys_name)
    arch = {"amd64": "x86_64", "i386": "x86"}.get(arch, arch)
    return f"{alias}-{arch}"


def utc_stamp(now: datetime | None = None) -> str:
    moment = now or datetime.now(timezone.utc)
    return moment.astimezone(timezone.utc).strftime("%Y%m%dT%H%M%SZ")


def snapshot_name(host: str, stamp: str, commit: str) -> str:
    return f"steps-{host}-{stamp}-{commit}.tsv"


def exec_for_commit(ledger_text: str, commit: str) -> str | None:
    """在运行台账里找该 commit 最后一条 execution_id（同一 commit 重跑取末条）。"""
    found = re.findall(rf"^\| `(EXEC-[^`]+)` \| `{re.escape(commit)}` \|", ledger_text, re.MULTILINE)
    return found[-1] if found else None


def current_commit(root: Path = ROOT) -> str:
    result = subprocess.run(["git", "-C", str(root), "rev-parse", "--short", "HEAD"],
                            capture_output=True, text=True)
    if result.returncode != 0:
        raise RuntimeError(f"git rev-parse 失败（退出码 {result.returncode}）：{result.stderr.strip()}")
    return result.stdout.strip()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--steps", default=str(STEPS_DEFAULT), help="本轮 target/gate/steps.tsv")
    parser.add_argument("--out-dir", default=str(OUT_DIR_DEFAULT), help="tracked 快照目录")
    parser.add_argument("--ledger", default=str(LEDGER_DEFAULT), help="运行台账（核对 execution_id）")
    parser.add_argument("--host", default=None, help="runner 标识，缺省由平台推导")
    parser.add_argument("--commit", default=None, help="commit 短哈希，缺省取 HEAD")
    parser.add_argument("--stamp", default=None, help="UTC 时间戳，缺省取当前时刻")
    parser.add_argument("--force", action="store_true", help="允许覆盖同名但内容不同的快照")
    parser.add_argument("--note", default="", help="写进 INDEX 备注列，如本轮开了哪些门禁开关")
    parser.add_argument("--dry-run", action="store_true", help="只打印目标名与计数，不写文件")
    args = parser.parse_args(argv)

    source = Path(args.steps)
    if not source.is_file():
        print(f"✗ steps 记录不存在：{source}（先跑 bash scripts/check.sh）", file=sys.stderr)
        return 1
    text = source.read_text(encoding="utf-8")
    if not text.strip():
        print(f"✗ steps 记录为空：{source}（空快照不能作为任何 job 的证据）", file=sys.stderr)
        return 1
    problems = validate_rows(text)
    if problems:
        print("✗ steps 记录畸形，拒绝入档：", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1

    try:
        commit = args.commit or current_commit()
    except RuntimeError as error:
        print(f"✗ {error}", file=sys.stderr)
        return 1
    host = args.host or host_id()
    stamp = args.stamp or utc_stamp()

    ledger = Path(args.ledger)
    ledger_text = ledger.read_text(encoding="utf-8") if ledger.is_file() else ""
    execution_id = exec_for_commit(ledger_text, commit)
    if execution_id is None:
        print(f"✗ commit {commit} 在 {ledger.name} 里没有运行记录，快照无法反查运行身份；"
              "该轮门禁没有走完 run-ledger 步（或 commit 与运行时的不一致），拒绝入档。",
              file=sys.stderr)
        return 1

    out_dir = Path(args.out_dir)
    target = out_dir / snapshot_name(host, stamp, commit)
    if target.exists() and target.read_text(encoding="utf-8") != text and not args.force:
        print(f"✗ {target} 已存在且内容不同：不静默覆盖历史快照（确要重写加 --force）", file=sys.stderr)
        return 1

    counts: dict[str, int] = {}
    for _number, _key, status, _detail in parse_rows(text):
        counts[status] = counts.get(status, 0) + 1
    if args.dry_run:
        print(f"{target.name} 执行身份={execution_id} 计数={counts}（dry-run，未写入）")
        return 0
    out_dir.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8")
    index = out_dir / "INDEX.md"
    try:
        index.write_text(upsert_index(index.read_text(encoding="utf-8") if index.is_file() else "",
                                      index_row(target.name, host, commit, execution_id, counts,
                                                args.note),
                                      target.name), encoding="utf-8")
    except RuntimeError as error:
        print(f"✗ {error}", file=sys.stderr)
        return 1
    try:
        shown = target.relative_to(ROOT)
    except ValueError:  # --out-dir 指向仓库外（CI 缓存目录等）时只打印绝对路径
        shown = target
    print(f"已快照 {len(parse_rows(text))} 行 steps → {shown}")
    print(f"  runner={host} commit={commit} execution_id={execution_id} 计数={counts}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
