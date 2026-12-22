#!/usr/bin/env python3
"""把多个 runner 的 steps 快照合并成一份供总验收复算的 steps 文件（主计划阶段 3「聚合」）。

要解决的真实陷阱：`acceptance-manifest.py::parse_steps` 对同一 key **静默取末条**。若把
linux/macos/windows 三份 steps 直接 `cat` 到一起，一台机器上的 FAILED 会被另一台的 PASSED
悄悄盖掉——这正是「跑了但不算数」的反面：「算了但看不出是谁算的」。本脚本把合并规则固化：

- **每 key 单条**：同键同状态才允许合并，detail 里带上各方 `host=`／`commit=`／`exec=` 溯源；
- **冲突必须人工裁决**：同键不同状态 ⇒ 退出码 2，打印双方原文，不落盘任何结果；
  确要裁决用 `--resolve KEY=STATUS --note "依据"`，输出行保留全部候选原文，裁决依据可 grep；
- **文件名即身份**：输入必须叫 `steps-<host>-<UTC stamp>-<commit>.tsv`（`scripts/steps-snapshot.py`
  的产出格式），不符合命名直接拒绝，不接收身份不明的记录；
- 输出顶部写 `#` 溯源注释块（`parse_steps` 会忽略 `#` 行，仍可被总验收复算直接消费）。

判定语义完全沿用 `acceptance-manifest.py`，本脚本不新增 job、不改任何状态含义。
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from typing import Callable, Iterable

ROOT = Path(__file__).resolve().parent.parent
LEDGER_DEFAULT = ROOT / "docs" / "implementation" / "RUN-LEDGER.md"

#: `steps-snapshot.py` 的产出命名；host 段允许连字符与下划线（macos-arm64／linux-x86_64），
#: 时间戳与 commit 各有固定形状，故 host 不会贪婪吞掉后两段（stamp 含大写 T/Z，不在字符类里）。
NAME_RE = re.compile(r"^steps-(?P<host>[a-z0-9]+(?:-[a-z0-9_]+)*)-"
                    r"(?P<stamp>\d{8}T\d{6}Z)-(?P<commit>[0-9a-f]{7,40})\.tsv$")
KEY_RE = re.compile(r"^[a-z][a-z0-9-]*$")
VALID_STATUSES = {
    "PASSED", "FAILED", "BLOCKED", "NOT_RECORDED", "EXECUTED",
    "NOT_EXECUTED", "MISSING", "OPEN_LEGACY", "EXEMPT",
}


class MergeError(Exception):
    """用法/格式错误（退出码 1）：与「需人工裁决的冲突」（退出码 2）区分开。"""


class Conflict(Exception):
    """同键状态冲突，必须人工裁决（退出码 2）。"""


def identity_from_name(name: str) -> dict[str, str]:
    """从快照文件名解析 host/stamp/commit；不符合命名约定即报错，不接收身份不明的记录。"""
    match = NAME_RE.match(name)
    if not match:
        raise MergeError(
            f"输入文件名不符合 steps-<host>-<UTC stamp>-<commit>.tsv：{name}"
            "（请用 scripts/steps-snapshot.py 产出快照，先能回答「哪台机器·哪轮运行·哪个 commit」）"
        )
    return match.groupdict()


def read_records(text: str, origin: str) -> list[dict[str, str]]:
    """解析一份 steps 快照为记录列表；畸形行与同键自相矛盾都在这里拦下。"""
    records: list[dict[str, str]] = []
    seen: dict[str, str] = {}
    for number, line in enumerate(text.splitlines(), start=1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) < 2:
            raise MergeError(f"{origin} 第 {number} 行不是 <key>\\t<status>[\\t<detail>]：{line!r}")
        key, status = fields[0].strip(), fields[1].strip().upper()
        detail = fields[2].strip() if len(fields) > 2 else ""
        if not KEY_RE.match(key):
            raise MergeError(f"{origin} 第 {number} 行 job 键不合法：{key!r}")
        if status not in VALID_STATUSES:
            raise MergeError(f"{origin} 第 {number} 行状态不合法：{status!r}")
        if key in seen and seen[key] != status:
            raise MergeError(f"{origin} 同一份快照里 {key} 出现互斥状态（{seen[key]} 与 {status}）："
                            "该轮门禁自身的记录就有矛盾，先查 check.sh 的写入路径")
        seen[key] = status
        records.append({"key": key, "status": status, "detail": detail})
    if not records:
        raise MergeError(f"{origin} 没有任何记录（空快照不能参与合并）")
    return records


def load_inputs(paths: Iterable[Path],
                read: Callable[[Path], str | None] = lambda p: p.read_text(encoding="utf-8")
                if p.is_file() else None) -> list[dict[str, str]]:
    """读入每份快照，产出带身份的扁平日志（每条记录一行 dict）。"""
    flat: list[dict[str, str]] = []
    for path in paths:
        text = read(path)
        if text is None:
            raise MergeError(f"快照不可读：{path}")
        identity = identity_from_name(path.name)
        for record in read_records(text, path.name):
            flat.append({**identity, "file": path.name, **record})
    if not flat:
        raise MergeError("没有输入快照：至少需要一份 steps-<host>-<stamp>-<commit>.tsv")
    return flat


def execution_ids(log: list[dict[str, str]], ledger_text: str) -> dict[str, str]:
    """按 commit 反查 execution_id；查不到写 `?`（合并照做，但溯源留痕，不编造编号）。"""
    found: dict[str, str] = {}
    for commit in {entry["commit"] for entry in log}:
        matches = re.findall(rf"^\| `(EXEC-[^`]+)` \| `{re.escape(commit)}` \|",
                             ledger_text, re.MULTILINE)
        found[commit] = matches[-1] if matches else "?"
    return found


def merge(log: list[dict[str, str]], resolves: dict[str, str],
          notes: dict[str, str]) -> tuple[list[tuple[str, str, str]], list[str]]:
    """合并成 `[(key, status, detail)]`，返回（合并结果，冲突报告）。

    同键同状态：合并为一条，detail 逐方带 `host= commit= exec=`；
    同键不同状态：未被 `--resolve` 覆盖则进冲突报告（含双方原文），不落盘。
    """
    grouped: dict[str, list[dict[str, str]]] = {}
    order: list[str] = []
    for entry in log:
        if entry["key"] not in grouped:
            grouped[entry["key"]] = []
            order.append(entry["key"])
        grouped[entry["key"]].append(entry)

    merged: list[tuple[str, str, str]] = []
    conflicts: list[str] = []
    for key in order:
        entries = grouped[key]
        statuses = sorted({entry["status"] for entry in entries})
        if len(statuses) > 1:
            if key not in resolves:
                report = [f"{key}：同键出现互斥状态 {'／'.join(statuses)}，必须人工裁决（留双方原文）"]
                for entry in entries:
                    report.append(f"  {entry['status']:6s} host={entry['host']} "
                                  f"commit={entry['commit']} file={entry['file']} "
                                  f"detail={entry['detail'] or '（空）'}")
                conflicts.append("\n".join(report))
                continue
            status = resolves[key]
            if status not in statuses:
                raise MergeError(f"--resolve {key}={status} 与快照里的实际取值"
                                 f"（{'／'.join(statuses)}）都不符：拒绝凭空写状态")
            note = notes.get(key, "")
            if not note:
                raise MergeError(f"--resolve {key} 缺 --note：冲突裁决必须留可 grep 的依据")
            candidates = "；".join(f"{e['status']}@{e['host']}/{e['commit']}" for e in entries)
            merged.append((key, status, f"裁决：{note}｜候选：{candidates}"))
            continue
        status = statuses[0]
        details = []
        for entry in entries:
            suffix = f"host={entry['host']} commit={entry['commit']}"
            body = entry["detail"] or "（无 detail）"
            details.append(f"{body}［{suffix}］")
        merged.append((key, status, " / ".join(sorted(set(details)))))
    return merged, conflicts


def render(merged: list[tuple[str, str, str]], log: list[dict[str, str]],
           execs: dict[str, str]) -> str:
    """渲染合并结果：`#` 溯源注释块 ＋ 每 key 单条记录。"""
    sources = sorted({entry["file"]: entry for entry in log}.values(), key=lambda e: e["file"])
    lines = [
        "# 由 scripts/steps-merge.py 合并产出：每 key 单条，detail 带 host/commit 溯源。",
        f"# inputs={len(sources)} 份快照 / keys={len(merged)}",
    ]
    lines += [f"# input={entry['file']} host={entry['host']} commit={entry['commit']} "
              f"exec={execs.get(entry['commit'], '?')}" for entry in sources]
    lines += [f"{key}\t{status}\t{detail}" for key, status, detail in merged]
    return "\n".join(lines) + "\n"


def parse_resolves(pairs: list[str], notes: list[str]) -> tuple[dict[str, str], dict[str, str]]:
    resolves: dict[str, str] = {}
    note_map: dict[str, str] = {}
    for pair in pairs:
        if "=" not in pair:
            raise MergeError(f"--resolve 形如 KEY=STATUS：{pair!r}")
        key, status = pair.split("=", 1)
        resolves[key.strip()] = status.strip().upper()
    for pair in notes:
        if "=" not in pair:
            raise MergeError(f"--note 形如 KEY=依据：{pair!r}")
        key, note = pair.split("=", 1)
        note_map[key.strip()] = note.strip()
    return resolves, note_map


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--input", action="append", default=[],
                        help="steps-<host>-<stamp>-<commit>.tsv，可重复")
    parser.add_argument("--out", default=None, help="合并结果落盘路径（缺省打印到 stdout）")
    parser.add_argument("--ledger", default=str(LEDGER_DEFAULT), help="运行台账（反查 execution_id）")
    parser.add_argument("--resolve", action="append", default=[],
                        help="人工裁决冲突：KEY=STATUS（必须同时给 --note KEY=依据）")
    parser.add_argument("--note", action="append", default=[], help="裁决依据：KEY=文本")
    args = parser.parse_args(argv)
    try:
        log = load_inputs([Path(item) for item in args.input])
        resolves, notes = parse_resolves(args.resolve, args.note)
        merged, conflicts = merge(log, resolves, notes)
        if conflicts:
            print("✗ 合并冲突，需人工裁决（未写出任何结果）：", file=sys.stderr)
            for block in conflicts:
                print(block, file=sys.stderr)
            print("→ 处置：核对两台 runner 的真实日志后，用 --resolve KEY=STATUS --note KEY=\"依据\" "
                  "显式裁决；不得手改快照其中一份来「对齐」。", file=sys.stderr)
            return 2
        ledger_text = Path(args.ledger).read_text(encoding="utf-8") \
            if Path(args.ledger).is_file() else ""
        output = render(merged, log, execution_ids(log, ledger_text))
    except MergeError as error:
        print(f"✗ {error}", file=sys.stderr)
        return 1
    if args.out:
        Path(args.out).write_text(output, encoding="utf-8")
        print(f"已合并 {len(merged)} 个 key → {args.out}")
    else:
        sys.stdout.write(output)
    return 0


if __name__ == "__main__":
    sys.exit(main())
