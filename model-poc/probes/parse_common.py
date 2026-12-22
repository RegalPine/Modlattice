#!/usr/bin/env python3
"""解析核心（UML/BPMN/C4 共用）：身份抽取 + 未知检测 + 规范化摘要。

设计要点（服务 MDP2-02 判据）：
- 元素身份 = (kind, native_id)，**不含显示名/name** -> 改名不改身份（POC-03/05 身份规范）；
- 未知元素 = kind 不在该语言「已知种类」集内 -> 逐条带定位收集，绝不静默丢弃（POC-04）；
- 摘要 = sha256(规范化后的 sorted[(kind,native_id)])，供跨进程两次解析逐字节比对。
"""
from __future__ import annotations

import hashlib
import json
import os
import sys
import xml.etree.ElementTree as ET

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_fixtures import KNOWN_UML, KNOWN_BPMN, KNOWN_C4  # noqa: E402

_HERE = os.path.dirname(os.path.abspath(__file__))
_ROOT = os.path.dirname(_HERE)
PROBE = os.path.join(_ROOT, "fixtures", "generated", "probe")


def _local(tag):
    return tag.rsplit("}", 1)[-1]


def _attr(el, name):
    for k, v in el.attrib.items():
        if _local(k) == name:
            return v
    return None


def _digest(identities):
    canon = json.dumps(sorted(identities), ensure_ascii=False, separators=(",", ":"))
    return hashlib.sha256(canon.encode("utf-8")).hexdigest()


# 结构性容器：承载元素的外壳（按 local tag 识别），本身不是「被建模元素」，不参与身份/未知计数
_UML_CONTAINER_TAGS = {"Model", "XMI"}


def parse_uml(path):
    root = ET.parse(path).getroot()
    identities, unknowns, ids = [], [], set()
    for el in root.iter():
        if _local(el.tag) in _UML_CONTAINER_TAGS:  # 跳过 Model/XMI 外壳
            continue
        eid = _attr(el, "id")  # xmi:id
        if eid is None:
            continue
        kind = _attr(el, "type") or _local(el.tag)  # xmi:type 优先
        ids.add(eid)
        identities.append((kind, eid))
        if kind not in KNOWN_UML:
            unknowns.append({"native_id": eid, "kind": kind, "locator": f"tag=<{_local(el.tag)}> id={eid}"})
    return _finalize(identities, unknowns, ids, path)


def parse_bpmn(path):
    root = ET.parse(path).getroot()
    identities, unknowns, ids = [], [], set()
    for el in root.iter():
        tag = _local(el.tag)
        if tag == "definitions":
            continue
        eid = _attr(el, "id")
        if eid is None:
            continue
        ids.add(eid)
        identities.append((tag, eid))
        if tag not in KNOWN_BPMN:
            unknowns.append({"native_id": eid, "kind": tag, "locator": f"tag=<{tag}> id={eid}"})
    return _finalize(identities, unknowns, ids, path)


def parse_c4(path):
    doc = json.load(open(path, encoding="utf-8"))
    model = doc.get("model", {})
    identities, unknowns, ids = [], [], set()

    def add(kind, eid, bucket):
        ids.add(eid)
        identities.append((kind, eid))
        if kind not in KNOWN_C4:
            unknowns.append({"native_id": eid, "kind": kind, "locator": f"c4:{bucket}/{eid}"})

    for p in model.get("people", []):
        add("Person", p["id"], "people")
    for s in model.get("softwareSystems", []):
        kind = (s.get("tags") or ["Container"])[0]
        add(kind, s["id"], "softwareSystems")
    for r in model.get("relationships", []):
        add("Relationship", r["id"], "relationships")
    for c in model.get("customBlocks", []):  # 未知块
        add((c.get("tags") or ["Custom"])[0], c["id"], "customBlocks")
    return _finalize(identities, unknowns, ids, path, dangling_c4=model.get("relationships", []))


def _finalize(identities, unknowns, ids, path, dangling_c4=None):
    seen, dup = set(), []
    for _, eid in identities:
        if eid in seen:
            dup.append(eid)
        seen.add(eid)
    return {
        "fixture": os.path.relpath(path, _ROOT),
        "element_count": len(identities),
        "identities_digest": _digest(identities),
        "unknown_count": len(unknowns),
        "unknown_ids": sorted(u["native_id"] for u in unknowns),
        "unknowns": unknowns,
        "native_id_set_size": len(ids),
        "duplicate_ids": dup,
    }


PARSERS = {"uml": parse_uml, "bpmn": parse_bpmn, "c4": parse_c4}
FILES = {"uml": "uml.xmi", "bpmn": "bpmn.xml", "c4": "c4.json"}


def run(lang, path=None):
    if lang not in PARSERS:
        raise SystemExit(f"unknown lang: {lang}")
    path = path or os.path.join(PROBE, FILES[lang])
    return PARSERS[lang](path)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit("usage: parse_common.py <uml|bpmn|c4> [fixture_path]")
    lang = sys.argv[1]
    path = sys.argv[2] if len(sys.argv) > 2 else None
    print(json.dumps(run(lang, path), ensure_ascii=False, indent=1))
