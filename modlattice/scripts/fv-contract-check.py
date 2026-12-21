#!/usr/bin/env python3
"""FVP3-09 · 契约门禁（MLT-PLAN-FV-001 §6 FVP3-09）。

对 FV-P2 入库、FVP3-01 起进 `src/` 的机器契约资产做**确定性、零网络**的结构完整性检查，
作为 check.sh 的第 7 步。检查项（全部可被变异证伪，见 scripts/tests/test_fv_contract_check.py）：

1. **$ref 闭包**：19 份 Schema 里每条 `$ref` 的目标 IRI（去 fragment）必须是集合内某 Schema 的 `$id`；
   悬空引用即红（口径对齐 jsonschema 预编译，MLT-FV-CORE-IMPL-001 §11.1）。
2. **YAML 可解析**：5 台状态机 + 规则 YAML 必须能被 safe_load。
3. **正负例成对**：`examples/<name>/{valid,invalid}` 两份都存在且非空，且每个夹具是合法 JSON
   （MLT-FV-CORE-IMPL-001 §11.1 双向判据；缺任一侧即红）。
4. **状态词 ⊆ state-registry**：状态机里出现的每个状态词（states / initial_state / transitions.from|to）
   必须落在 `docs/fv/registries/state-registry.yaml` 登记的 FV namespace 词表内（§1.3 只用三套划域态；
   混入平台外/自造状态词即红）。
5. **审计对象分类矩阵动态实抽**：从 ARCH-002 §2.1 表格实抽行集（禁手写常量），校验单元格无空、
   行 ID 唯一且形如单字母分类；矩阵解析失效或空单元格即红（仿 poc/scripts/xref-check.py 动态派生纪律）。

本脚本是**唯一契约门禁入口**（除 check.sh 外不产生第二门禁），只读、不写文件、不联网。
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

import yaml

REPO_ROOT = Path(__file__).resolve().parents[2]
CONTRACTS_DIR = REPO_ROOT / "modlattice" / "crates" / "modlattice-formal" / "contracts"
STATE_REGISTRY = REPO_ROOT / "docs" / "fv" / "registries" / "state-registry.yaml"


def _arch002_path() -> Path:
    hits = sorted((REPO_ROOT / "docs" / "fv").glob("MLT-FV-ARCH-002*.md"))
    if not hits:
        raise FileNotFoundError("未找到 MLT-FV-ARCH-002 规范文件（§2.1 矩阵无法实抽）")
    return hits[0]


# --------------------------------------------------------------------- 1. $ref 闭包
def ref_closure_problems(schemas: list[tuple[str, dict]]) -> list[str]:
    """schemas = [(name, parsed_json)]；返回悬空 $ref / 缺 $id 的问题清单。"""
    problems: list[str] = []
    declared: set[str] = set()
    for name, doc in schemas:
        sid = doc.get("$id")
        if not isinstance(sid, str) or not sid:
            problems.append(f"{name}: Schema 缺 $id")
        else:
            declared.add(sid)

    def walk(node):
        if isinstance(node, dict):
            ref = node.get("$ref")
            if isinstance(ref, str):
                yield ref
            for value in node.values():
                yield from walk(value)
        elif isinstance(node, list):
            for item in node:
                yield from walk(item)

    for name, doc in schemas:
        for ref in walk(doc):
            base = ref.split("#", 1)[0]
            # 允许纯指针（#...）与空 base 指向自身；外部 http 非本域 IRI 视为未登记依赖。
            if base and base not in declared:
                problems.append(f"{name}: $ref 目标未在集合中声明 {base}")
    return problems


# --------------------------------------------------------------------- 2. YAML 可解析
def yaml_parse_problems(files: list[tuple[str, str]]) -> list[str]:
    problems: list[str] = []
    for name, text in files:
        try:
            loaded = yaml.safe_load(text)
        except yaml.YAMLError as exc:
            problems.append(f"{name}: YAML 解析失败 {exc}")
            continue
        if loaded is None:
            problems.append(f"{name}: YAML 解析为空文档")
    return problems


# --------------------------------------------------------------------- 3. 正负例成对
def example_pair_problems(examples_dir: Path, contract_names: list[str]) -> list[str]:
    problems: list[str] = []
    for name in contract_names:
        for side in ("valid", "invalid"):
            sub = examples_dir / name / side
            if not sub.is_dir():
                problems.append(f"examples/{name}: 缺 {side}/ 目录")
                continue
            fixtures = sorted(sub.glob("*.json"))
            if not fixtures:
                problems.append(f"examples/{name}/{side}: 无 JSON 夹具")
            for fixture in fixtures:
                try:
                    json.loads(fixture.read_text())
                except json.JSONDecodeError as exc:
                    problems.append(f"{fixture.name}: 非法 JSON {exc}")
    return problems


# --------------------------------------------------------------------- 4. 状态词 ⊆ registry
def registry_state_words(registry_text: str) -> set[str]:
    """返回**FV 侧**可容许状态词集：state-registry 全部 namespace 值，但排除平台执行态。

    平台 Execution 11 态（`platform_execution`）属另一划域词表（MLT-FV-CORE-001 §1.3）；
    FV 机器契约的状态词只应来自 FV namespace。故把 `platform_execution` 排除后，将平台专有态
    （如 `TIMED_OUT`）注入某台 FV 机器即会被判越界——与 FVP3-07 architecture.rs 的分层隔离形成双保险。
    """
    data = yaml.safe_load(registry_text) or {}
    words: set[str] = set()
    for ns_key, ns in (data.get("namespaces") or {}).items():
        if ns_key == "platform_execution":
            continue
        for value in ns.get("values") or []:
            words.add(str(value))
    return words


def machine_state_words(files: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """返回 [(machine_name, state_word)]，含 states / initial_state / transitions.from|to。"""
    out: list[tuple[str, str]] = []
    for name, text in files:
        doc = yaml.safe_load(text) or {}
        machine = doc.get("state_machine") or {}
        for state in machine.get("states") or []:
            out.append((name, str(state)))
        if machine.get("initial_state"):
            out.append((name, str(machine["initial_state"])))
        for tr in machine.get("transitions") or []:
            for key in ("from", "to"):
                if key in tr:
                    out.append((name, str(tr[key])))
    return out


def state_word_problems(machine_files: list[tuple[str, str]], registry_words: set[str]) -> list[str]:
    problems: list[str] = []
    if not registry_words:
        return ["state-registry 词表为空（解析失效？）"]
    for name, word in machine_state_words(machine_files):
        if word not in registry_words:
            problems.append(f"{name}: 状态词 {word} 不在 state-registry FV 词表内（词表越界/自造）")
    return problems


# --------------------------------------------------------------------- 5. §2.1 审计对象矩阵
def audit_matrix_rows(text: str) -> list[tuple[str, list[str]]]:
    """从 ARCH-002 §2.1 动态实抽矩阵行：返回 [(行 ID, [单元格...])]，剔除表头与分隔行。"""
    section = re.search(r"^###\s+2\.1\b.*?(?=^###\s+2\.2\b)", text, re.M | re.S)
    if not section:
        return []
    rows: list[tuple[str, list[str]]] = []
    for line in section.group(0).splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if not cells:
            continue
        first = cells[0]
        # 分隔行（---）与表头（分类）跳过；只认「单个大写字母」作为分类行 ID。
        if set(first) <= {"-", " "} or first in ("分类", ""):
            continue
        if re.fullmatch(r"[A-Z]", first):
            rows.append((first, cells[1:]))
    return rows


def matrix_problems(text: str) -> list[str]:
    rows = audit_matrix_rows(text)
    if not rows:
        return ["ARCH-002 §2.1 审计对象分类矩阵不可解析（行集为空）"]
    problems: list[str] = []
    seen: set[str] = set()
    for rid, cells in rows:
        if rid in seen:
            problems.append(f"§2.1: 分类行 ID {rid} 重复")
        seen.add(rid)
        if not cells or any(not cell for cell in cells):
            problems.append(f"§2.1: 分类 {rid} 存在空单元格")
    return problems


# --------------------------------------------------------------------- 编排
def collect_problems(
    contracts_dir: Path = CONTRACTS_DIR,
    registry_path: Path = STATE_REGISTRY,
    arch002_path: Path | None = None,
) -> list[str]:
    problems: list[str] = []
    schemas_dir = contracts_dir / "schemas"
    machines_dir = contracts_dir / "state-machines"
    rules_dir = contracts_dir / "rules"
    examples_dir = contracts_dir / "examples"

    schema_files = sorted(schemas_dir.glob("*.json"))
    schemas: list[tuple[str, dict]] = []
    for path in schema_files:
        try:
            schemas.append((path.stem, json.loads(path.read_text())))
        except json.JSONDecodeError as exc:
            problems.append(f"{path.name}: 非法 JSON {exc}")
    if len(schema_files) != 19:
        problems.append(f"Schema 份数应为 19，实得 {len(schema_files)}")

    problems += ref_closure_problems(schemas)

    machine_files = [(p.stem, p.read_text()) for p in sorted(machines_dir.glob("*.yaml"))]
    rule_files = [(p.stem, p.read_text()) for p in sorted(rules_dir.glob("*.yaml"))]
    problems += yaml_parse_problems(machine_files + rule_files)

    problems += example_pair_problems(examples_dir, [p.stem for p in sorted(examples_dir.iterdir()) if p.is_dir()])

    registry_words = registry_state_words(registry_path.read_text())
    problems += state_word_problems(machine_files, registry_words)

    arch = arch002_path or _arch002_path()
    problems += matrix_problems(arch.read_text())
    return problems


def main() -> int:
    problems = collect_problems()
    if problems:
        print("✗ 契约门禁未通过：", file=sys.stderr)
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        return 1
    print("✓ 契约门禁通过：$ref 闭包 / YAML 可解析 / 正负例成对 / 状态词 ⊆ registry / §2.1 矩阵单元格非空。")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
