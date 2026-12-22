#!/usr/bin/env python3
"""FVP5-06 门禁台账审计（计划 D8）：只审计 formal 测试写出的 `target/gate/fv-gate.json`。

**不重跑 `VerificationGate::evaluate`**——判定本体在 Rust 单一真源
（`crates/modlattice-formal/src/gate.rs`），本脚本只做机械不变量核对，仿 `evidence.py`
的「读产物校验自洽」审计先例，故非第二套门禁（MLT-FV-014 §7.4）。核对项：

- 台账本轮存在且非空、可解析（哨兵 `: > fv-gate.json` 后由 `cargo test` 重写）；
- `generated_at` 存在（无法确认本轮产出即判红）；
- `decision_vocabulary` 逐字等于 `GateDecision::ALL` 六值（不增删状态词，MLT-PLAN-FV-001 §1.3）；
- 每行 `verdict ∈` 词表；
- 反掩蔽（规则 5/6，FV-014:573/574）：`premise ∈ {FAIL, BLOCKED}` 却写 `verdict=PASS` → 违规；
- 规则 8（FV-014:576）：`critical_safety` 且 `waiver_origin=AGENT_SELF` 且
  `verdict ∈ {PASS, WAIVED}` → 关键安全门禁被自我豁免放行，违规。

退出码 0（全绿）／1（任一违例或缺失），与其它门禁脚本一致。
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
LEDGER_DEFAULT = ROOT / "target" / "gate" / "fv-gate.json"

#: 与 `crates/modlattice-formal/src/gate.rs` 的 `GateDecision::ALL` 逐字对应（六值不可增删）。
VOCABULARY: list[str] = [
    "PASS",
    "CONDITIONAL_PASS",
    "FAIL",
    "BLOCKED",
    "NOT_EVALUATED",
    "WAIVED",
]

#: 规则 8 视这些裁决为「放行」——关键安全门禁的自我豁免不得落入其中。
WAIVER_GRANTING: frozenset[str] = frozenset({"PASS", "WAIVED"})

#: 反掩蔽：这些前提代表存在阻断/缺依赖，绝不得写成 PASS。
BLOCKING_PREMISES: frozenset[str] = frozenset({"FAIL", "BLOCKED"})


def git_output(*args: str) -> str:
    proc = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)
    return proc.stdout.strip() if proc.returncode == 0 else ""


def audit_ledger(data: Any) -> list[str]:
    """纯函数：核对台账不变量 → 违规清单（空 = 全绿）。不重判，只读校验。"""
    if not isinstance(data, dict):
        return ["台账顶层不是 JSON 对象"]
    problems: list[str] = []
    if not str(data.get("generated_at", "")).strip():
        problems.append("缺 generated_at（无法确认本轮产出）")

    vocabulary = data.get("decision_vocabulary")
    if vocabulary != VOCABULARY:
        problems.append(f"decision_vocabulary 与 gate.rs GateDecision::ALL 不符：{vocabulary!r}")

    gates = data.get("gates")
    if not isinstance(gates, list) or not gates:
        problems.append("gates 缺失或为空（无门禁裁决记录）")
        return problems

    for row in gates:
        if not isinstance(row, dict):
            problems.append(f"门禁行不是对象：{row!r}")
            continue
        name = row.get("gate", "?")
        verdict = row.get("verdict")
        premise = row.get("premise")
        if verdict not in VOCABULARY:
            problems.append(f"{name}：verdict={verdict!r} 不在词表内")
        # 规则 5/6：阻断/缺依赖前提不得被写成 PASS。
        if premise in BLOCKING_PREMISES and verdict == "PASS":
            problems.append(f"{name}：掩蔽违例（premise={premise} → verdict=PASS，违反 FV-014:573/574）")
        # 规则 8：关键安全门禁不得由 Agent 自我豁免放行。
        if (
            row.get("critical_safety") is True
            and row.get("waiver_origin") == "AGENT_SELF"
            and verdict in WAIVER_GRANTING
        ):
            problems.append(
                f"{name}：规则 8 违例（关键安全门禁被 Agent 自我豁免放行 verdict={verdict}，FV-014:576）"
            )
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ledger", default=str(LEDGER_DEFAULT), help="门禁台账 JSON 路径")
    args = parser.parse_args(argv)

    path = Path(args.ledger)
    if not path.is_file():
        print(f"✗ 门禁台账不存在：{path}（fv-gate 判定测试未运行？）", file=sys.stderr)
        return 1
    raw = path.read_text(encoding="utf-8").strip()
    if not raw:
        print(f"✗ 门禁台账为空：{path}（哨兵已清、本轮测试未重新写入，不得复用上期）", file=sys.stderr)
        return 1
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        print(f"✗ 门禁台账 JSON 解析失败：{error}", file=sys.stderr)
        return 1

    problems = audit_ledger(data)
    if problems:
        for problem in problems:
            print(f"✗ 门禁审计：{problem}", file=sys.stderr)
        return 1

    commit = git_output("rev-parse", "--short", "HEAD") or "UNCOMMITTED"
    data["audit_commit_id"] = commit
    data["audit_result"] = "CLEAN"
    path.write_text(
        json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    print(f"✓ 门禁审计通过：{len(data['gates'])} 道门，词表一致、无掩蔽、无自我豁免放行（commit {commit}）")
    return 0


if __name__ == "__main__":
    sys.exit(main())
