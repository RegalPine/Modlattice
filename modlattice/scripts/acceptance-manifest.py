#!/usr/bin/env python3
"""总验收清单与「必需 job／资产缺失 ⇒ 总验收 BLOCKED／FAILED」判定（计划 §五 B12 实施项 8）。

`evidence.py` 只能证明**已经跑过的那次** `cargo test --workspace` 内部自洽；它无法回答
「该跑的 job 有没有跑、该产的证据资产有没有产」。历史上「check.sh 六步全绿」被当作总验收同义词，
而必需 job（Linux 真隔离、Tauri 原生窗口、远端 CI）与必需资产（逐批证据文档）缺失时没有任何机制
把结论压成 BLOCKED。本脚本把这件事变成可证伪的判定：

- 清单在 `scripts/acceptance-manifest.json` 里显式列出必需 job 与必需资产；
- job 结论只来自 `target/gate/steps.tsv` 的**真实记录**：没有记录就是 `NOT_RECORDED`，
  绝不因「没跑」而算通过，也不因「环境不具备」而算通过（记 `BLOCKED` 并给出原因）；
- steps 来源分两种：默认路径读不到是「门禁还没跑」（job 全 `NOT_RECORDED`）；而**显式** `--steps`
  指向读不到的文件是用法错误，直接退出 1 且不输出计数——否则打错一个快照名就能得出一份
  jobs 全空、assets 仍大片 `PASSED` 的误导性结果；
- 资产结论只来自文件真实内容：缺文件 `MISSING`，内容不含声明的绑定/清单 ⇒ `FAILED`；
- 早期批次未绑定 Git 身份的文档显式标注 `legacy-unbound`，判定为 `OPEN_LEGACY`——
  它不让总验收变绿，只让它保持 BLOCKED（承认缺口而不是掩盖）；
- 已按台账登记归档豁免的早期阶段报告标 `archived-exempt`，判定为 `EXEMPT`：文档里必须有
  豁免标记与编号、台账里必须能查到同一编号，否则判 FAILED（自宣布的豁免不算豁免）；
  `EXEMPT` 既不计入通过也不阻断，但会从完成定义里除去，因此必须在台账可追溯；
- `execution_ref` 把文档声称的执行编号与只追加的 `docs/implementation/RUN-LEDGER.md` 交叉核对：
  编号在运行台账里查不到 ⇒ FAILED（复补不能靠手写一个看起来很真的 `EXEC-…`）。

退出码：`0` 总验收 PASSED；`1` 存在 FAILED（跑过但结论不成立）；`2` 存在 BLOCKED
（缺记录、缺资产、环境不可用、历史绑定缺口）。`--strict` 下任何非 PASSED 均为 `1`。

清单自身的结构校验（编号唯一、路径相对仓库根、必需项不得为空集）在
`scripts/tests/test_acceptance_manifest.py` 里做，且该测试会用临时夹具注入
「缺 job / 缺资产 / 记录为 BLOCKED」三种现场，证明判定真的会变红。
"""
from __future__ import annotations

import argparse
import json
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable, Iterable

ROOT = Path(__file__).resolve().parent.parent
MANIFEST_PATH = ROOT / "scripts" / "acceptance-manifest.json"

PASSED = "PASSED"
FAILED = "FAILED"
BLOCKED = "BLOCKED"
NOT_RECORDED = "NOT_RECORDED"
MISSING = "MISSING"
OPEN_LEGACY = "OPEN_LEGACY"
#: 归档豁免（B12-T3b）：原始运行不可复原的早期阶段报告，经台账登记后从完成定义里除去。
#: 它**不是** PASSED：豁免只说明「这项不再要求证据」，不得被当作已验收。
EXEMPT = "EXEMPT"

#: 文档侧必须出现的豁免字样（只在 JSON 里宣布豁免不算豁免）。
EXEMPT_MARKER = "归档豁免"
#: 豁免编号必须同时可在台账里查到，否则判 FAILED——防止脚本自己造豁免。
LEDGER_DEFAULT = "../docs/adr/RISK-LEDGER.md"
#: 执行编号的核对账本（复补的 `EXEC-…` 必须在这里真实存在）。`CI-evidence.md` 每轮会被重写，
#: 所以交叉核对只能指向只追加的 `RUN-LEDGER.md`。
RUN_LEDGER_DEFAULT = "docs/implementation/RUN-LEDGER.md"
VALID_BINDINGS = (None, "declared", "legacy-unbound", "archived-exempt")

#: 判定 ⇒ 进程退出码。BLOCKED 与 FAILED 都是非零：未执行不等于通过。
EXIT_BY_VERDICT = {PASSED: 0, FAILED: 1, BLOCKED: 2}

#: `binding: "declared"` 的资产必须能读到的身份字段（计划 §五 B12 实施项 8 前半句）。
BINDING_TOKENS = ("execution_id", "commit_id")


def load_manifest(path: Path = MANIFEST_PATH) -> dict:
    """读取清单。读不到或不是合法 JSON 时报错而不是返回空集——空清单会被判「全过」。"""
    return json.loads(path.read_text(encoding="utf-8"))


def validate_manifest(manifest: dict) -> list[str]:
    """清单结构自检：编号唯一、必需项非空、路径不得越出仓库根。"""
    problems: list[str] = []
    jobs = manifest.get("jobs") or []
    assets = manifest.get("assets") or []
    if not jobs or not assets:
        problems.append("清单的必需 job 或必需资产集合为空：空清单等于放弃判定")
    for kind, items in (("job", jobs), ("asset", assets)):
        seen: set[str] = set()
        for item in items:
            item_id = item.get("id", "")
            if not item_id:
                problems.append(f"{kind} 缺 id：{item}")
                continue
            if item_id in seen:
                problems.append(f"{kind} 编号重复：{item_id}")
            seen.add(item_id)
            if kind == "asset":
                path = item.get("path", "")
                if not path or path.startswith("/") or ".." in Path(path).parts:
                    problems.append(f"资产路径必须是仓库根下的相对路径：{item_id} → {path!r}")
                if item.get("binding") not in VALID_BINDINGS:
                    problems.append(f"资产 {item_id} 的 binding 取值非法：{item.get('binding')!r}")
                if item.get("binding") == "archived-exempt" and not item.get("exempt_id"):
                    problems.append(f"资产 {item_id} 标 archived-exempt 却无 exempt_id：豁免必须可追溯")
    return problems


def parse_steps(text: str) -> dict[str, dict[str, str]]:
    """把 `target/gate/steps.tsv` 解析成 `{step: {"status", "detail"}}`。

    同一 job 被记录多次时以**最后一条**为准（门禁重跑覆盖旧结论），但会拒绝既 PASSED
    又 FAILED 的相互矛盾记录由上层判定；这里保留末条，矛盾由 `--explain` 打印全部。
    """
    steps: dict[str, dict[str, str]] = {}
    for line in text.splitlines():
        row = line.split("\t")
        if len(row) < 2 or not row[0].strip():
            continue
        detail = row[2].strip() if len(row) > 2 else ""
        steps[row[0].strip()] = {"status": row[1].strip().upper(), "detail": detail}
    return steps


def evaluate_jobs(jobs: Iterable[dict], steps: dict[str, dict[str, str]]) -> list[dict]:
    """必需 job 逐项判定：无记录 ⇒ NOT_RECORDED，环境不可用 ⇒ BLOCKED，退出码非 0 ⇒ FAILED。"""
    items: list[dict] = []
    for job in jobs:
        step = job.get("step") or job["id"]
        record = steps.get(step)
        if record is None:
            reason = job.get("note", "门禁没有该 job 的执行记录")
            status = BLOCKED if job.get("external") or job.get("conditional") else NOT_RECORDED
            items.append({"id": job["id"], "kind": "job", "status": status,
                          "reason": ("环境/外部阻塞：" if job.get("external") else "") + reason,
                          "required": bool(job.get("required", True))})
            continue
        status = record["status"]
        if status in {PASSED, "EXECUTED"}:
            verdict, reason = PASSED, record.get("detail", "")
        elif status in {BLOCKED, "NOT_EXECUTED"}:
            verdict, reason = BLOCKED, record.get("detail", "") or "门禁记录为环境阻塞"
        elif status in {NOT_RECORDED, MISSING, OPEN_LEGACY}:
            # 门禁自己声称没跑：与「没有记录」同义，不得当成通过。
            verdict, reason = NOT_RECORDED, record.get("detail", "") or "门禁显式记录为未执行"
        else:
            verdict, reason = FAILED, record.get("detail", "") or f"门禁记录状态 {status}"
        items.append({"id": job["id"], "kind": "job", "status": verdict, "reason": reason,
                      "required": bool(job.get("required", True))})
    return items


def evaluate_assets(
    assets: Iterable[dict],
    read: Callable[[str], str | None],
    ledger_text: str | None = None,
) -> list[dict]:
    """必需资产逐项判定：缺文件 ⇒ MISSING；有文件但内容与声明不符 ⇒ FAILED。

    四种 binding 语义：`declared`（必须有完整身份字段）、`legacy-unbound`（缺字段只记
    `OPEN_LEGACY`，已补齐则自动升级为 PASSED）、`archived-exempt`（按台账登记的豁免编号处理）、
    未声明（只校内容）。另外 `execution_ref` 无论哪种 binding 都会交叉核对运行台账。
    """
    items: list[dict] = []
    for asset in assets:
        path = asset["path"]
        content = read(path)
        if content is None:
            items.append({"id": asset["id"], "kind": "asset", "status": MISSING,
                          "reason": f"必需资产不存在：{path}",
                          "required": bool(asset.get("required", True))})
            continue
        problems: list[str] = []
        minimum = int(asset.get("min_bytes", 0))
        if len(content.encode("utf-8")) < minimum:
            problems.append(f"内容过小（{len(content.encode('utf-8'))} < {minimum} 字节），疑为骨架文档")
        for needle in asset.get("must_contain", []):
            if needle not in content:
                problems.append(f"缺少声明内容：{needle!r}")
        binding = asset.get("binding")
        absent = [token for token in BINDING_TOKENS if token not in content]
        if binding == "archived-exempt":
            exempt_id = str(asset.get("exempt_id", ""))
            gaps: list[str] = []
            if EXEMPT_MARKER not in content or (exempt_id and exempt_id not in content):
                gaps.append(f"文档内未登记豁免标记（{EXEMPT_MARKER}／{exempt_id or '无编号'}）")
            if not exempt_id or not ledger_text or exempt_id not in ledger_text:
                gaps.append(f"台账里查不到豁免编号 {exempt_id or '(空)'}：自宣布的豁免不算豁免")
            items.append({"id": asset["id"], "kind": "asset",
                          "status": FAILED if gaps else EXEMPT,
                          "reason": "；".join(gaps)
                          or f"按 {exempt_id} 归档豁免：不计入完成定义，也不作为通过证据",
                          "required": bool(asset.get("required", True))})
            continue
        if binding == "declared" and absent:
            problems.append(f"声明应有执行绑定却缺字段：{'、'.join(absent)}")
        if binding == "legacy-unbound" and absent:
            items.append({"id": asset["id"], "kind": "asset", "status": OPEN_LEGACY,
                          "reason": f"早期批次文档未绑定执行身份（缺 {'、'.join(absent)}）：{path}",
                          "required": bool(asset.get("required", True))})
            continue
        ref = asset.get("execution_ref")
        if ref:
            if ref not in content:
                problems.append(f"复补引用的执行编号未出现在本文：{ref}")
            run_ledger_path = asset.get("run_ledger", RUN_LEDGER_DEFAULT)
            run_ledger = read(run_ledger_path)
            if run_ledger is None:
                problems.append(f"运行台账不可读（{run_ledger_path}），无法核对执行编号")
            elif ref not in run_ledger:
                problems.append(f"{ref} 在 {run_ledger_path} 里查不到 ⇒ 该绑定不是真实运行记录")
        status = FAILED if problems else PASSED
        items.append({"id": asset["id"], "kind": "asset", "status": status,
                      "reason": "；".join(problems) or f"{path} 内容核对通过",
                      "required": bool(asset.get("required", True))})
    return items


def overall_verdict(items: Iterable[dict]) -> tuple[str, list[str]]:
    """必需项里取最坏的判定：FAILED 优先于 BLOCKED/NOT_RECORDED/MISSING/OPEN_LEGACY。"""
    blockers: list[str] = []
    failures: list[str] = []
    for item in items:
        if not item.get("required", True):
            continue
        if item["status"] == FAILED:
            failures.append(f"{item['kind']} {item['id']}：{item['reason']}")
        elif item["status"] == EXEMPT:
            # 归档豁免：已从完成定义里除去，但不等于通过，也不参与总判定。
            continue
        elif item["status"] != PASSED:
            blockers.append(f"{item['kind']} {item['id']}（{item['status']}）：{item['reason']}")
    if failures:
        return FAILED, failures + blockers
    if blockers:
        return BLOCKED, blockers
    return PASSED, []


def build_report(manifest: dict, jobs: list[dict], assets: list[dict]) -> dict:
    items = jobs + assets
    verdict, reasons = overall_verdict(items)
    counts: dict[str, int] = {}
    for item in items:
        counts[item["status"]] = counts.get(item["status"], 0) + 1
    return {
        "schema_version": manifest.get("schema_version", 1),
        "scope": "acceptance_manifest_required_jobs_and_assets",
        "recorded_at": datetime.now(timezone.utc).isoformat(),
        "verdict": verdict,
        "exit_code": EXIT_BY_VERDICT[verdict],
        "counts": counts,
        "exempted": [item["id"] for item in items if item["status"] == EXEMPT],
        "open_items": reasons,
        "jobs": jobs,
        "assets": assets,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--manifest", default=str(MANIFEST_PATH), help="清单路径（默认 scripts/acceptance-manifest.json）")
    parser.add_argument("--steps", help="门禁步骤记录（默认取清单里的 steps_file）")
    parser.add_argument("--write", help="把判定结果写入该 JSON 文件")
    parser.add_argument("--field", choices=("verdict", "exit_code"), help="只输出单个字段")
    parser.add_argument("--strict", action="store_true", help="任何非 PASSED 一律按退出码 1（供总验收入口使用）")
    args = parser.parse_args(argv)

    try:
        manifest = load_manifest(Path(args.manifest))
    except (OSError, json.JSONDecodeError) as error:
        print(f"✗ 验收清单不可读：{error}", file=sys.stderr)
        return 1
    problems = validate_manifest(manifest)
    if problems:
        for problem in problems:
            print(f"✗ 清单不合法：{problem}", file=sys.stderr)
        return 1

    steps_path = Path(args.steps) if args.steps else ROOT / manifest.get("steps_file", "target/gate/steps.tsv")
    try:
        steps_text = steps_path.read_text(encoding="utf-8")
    except OSError:
        if args.steps:
            # 显式传 `--steps` 却读不到文件是用法错误，不是「本轮没有记录」：静默按空记录跑下去，
            # 会把 jobs 全判成 NOT_RECORDED 而 assets 仍大片 PASSED，打印出一份看着成立的假绿计数。
            print(f"✗ --steps 指定的记录文件读不到：{steps_path}", file=sys.stderr)
            print("  多 runner 合并终判请传已存在的绝对路径；打错路径不得退化成「无记录」。", file=sys.stderr)
            return 1
        # 门禁还没跑过（或门禁版本尚不记录步骤）：全部必需 job 都是 NOT_RECORDED。
        steps_text = ""

    def read(relative: str) -> str | None:
        candidate = ROOT / relative
        if not candidate.is_file():
            return None
        return candidate.read_text(encoding="utf-8")

    report = build_report(
        manifest,
        evaluate_jobs(manifest["jobs"], parse_steps(steps_text)),
        evaluate_assets(manifest["assets"], read, read(manifest.get("exempt_ledger", LEDGER_DEFAULT))),
    )
    if args.write:
        out = Path(args.write)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    if args.field:
        print(report[args.field])
        return int(report["exit_code"])

    print(f"总验收判定：{report['verdict']}（steps 记录来源 {steps_path}）")
    for item in report["jobs"] + report["assets"]:
        if item["status"] != PASSED:
            print(f"  - [{item['status']}] {item['id']}：{item['reason']}")
    print(f"合计：{report['counts']}")
    if report["exempted"]:
        print(f"  注：{len(report['exempted'])} 项资产按台账登记归档豁免（{', '.join(report['exempted'])}）"
              "——它们不计入完成定义，也不得被当作已通过。")
    if args.strict and report["verdict"] != PASSED:
        return 1
    return int(report["exit_code"])


if __name__ == "__main__":
    sys.exit(main())
