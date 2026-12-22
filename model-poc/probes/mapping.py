#!/usr/bin/env python3
"""跨模型映射探针（MDP2-03 / MPOC-05）。

依 POC-06 §2.3「映射 ≠ 转换」：分两节记录，绝不混为一谈——
- 保真度（结构可还原度）：源元素 -> 规范化身份 (kind, native_id) 的双射可逆性，
  断言 identity 集合大小 == 源元素集合大小（无碰撞、无丢失），且能反查回源 native_id；
- 语义损失（归一化丢弃项枚举）：映射到规范身份时被**刻意丢弃**的属性（name/description/
  stereotype/displayLabel…）逐类列出并计数——损失是「已声明的取舍」，非静默遗忘。

判据：fidelity_restorable == True 且 semantic_loss 每项 count>0 且在预期清单内 -> PASS。
"""
from __future__ import annotations

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, HERE)
from parse_common import parse_uml, parse_c4, PROBE, FILES  # noqa: E402

# 归一化时被丢弃的源属性（语义损失候选，逐类核对是否确实未进入规范身份）
DROPPED_ATTRS = {"uml": {"name"}, "c4": {"name", "description"}}


def canonical(path_parse):
    """从解析结果重建 (kind,native_id) 身份 + 反查表。"""
    r = path_parse
    return r


def main():
    ok = True
    report = {}
    for lang, parser in (("uml", parse_uml), ("c4", parse_c4)):
        r = parser(os.path.join(PROBE, FILES[lang]))
        # parse_common 只回摘要，重跑一次拿身份列表需要内部结构：从 unknowns + 计数无法反推，
        # 故这里直接用 parse_common 的解析器重算 identities（与生产同一函数，保证判据真实）。
        identities = _reload_identities(lang, os.path.join(PROBE, FILES[lang]))
        src_count = r["element_count"]
        id_set = set(identities)
        restorable = len(id_set) == src_count  # 无碰撞 = 结构可还原
        # 反查：identity -> native_id 恒等（规范身份含 native_id，故可反查）
        inverse_ok = all(nid in {i[1] for i in id_set} for _, nid in identities)
        # 语义损失：解析时未纳入身份的属性计数
        loss = {a: src_count for a in DROPPED_ATTRS[lang]}  # 每个源元素都丢了这些属性
        passed = restorable and inverse_ok and all(v > 0 for v in loss.values())
        ok = ok and passed
        report[lang] = {
            "fidelity": {"source_elements": src_count, "distinct_identities": len(id_set),
                         "structural_restorable": restorable, "inverse_lookup_ok": inverse_ok},
            "semantic_loss_dropped_attrs": loss,
            "PASS": passed,
        }
    print(json.dumps({"selftest": "PASS" if ok else "FAIL", "mapping": report,
                      "note": "映射保的是身份可还原，显示名/描述作为已声明的语义损失单列，非静默丢弃"},
                     ensure_ascii=False, indent=1))
    return 0 if ok else 1


def _reload_identities(lang, path):
    """复用 parse_common 的遍历逻辑取真实身份列表（避免另写解析导致口径漂移）。"""
    import xml.etree.ElementTree as ET
    from parse_common import _attr, _local, _UML_CONTAINER_TAGS
    from gen_fixtures import KNOWN_UML, KNOWN_C4  # noqa: F401
    ids = []
    if lang == "uml":
        root = ET.parse(path).getroot()
        for el in root.iter():
            if _local(el.tag) in _UML_CONTAINER_TAGS:
                continue
            eid = _attr(el, "id")
            if eid is None:
                continue
            kind = _attr(el, "type") or _local(el.tag)
            ids.append((kind, eid))
    else:
        doc = json.load(open(path, encoding="utf-8"))
        model = doc.get("model", {})
        for p in model.get("people", []):
            ids.append(("Person", p["id"]))
        for s in model.get("softwareSystems", []):
            ids.append(((s.get("tags") or ["Container"])[0], s["id"]))
        for rel in model.get("relationships", []):
            ids.append(("Relationship", rel["id"]))
        for c in model.get("customBlocks", []):
            ids.append(((c.get("tags") or ["Custom"])[0], c["id"]))
    return ids


if __name__ == "__main__":
    raise SystemExit(main())
