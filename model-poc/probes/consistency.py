#!/usr/bin/env python3
"""一致性冲突召回探针（MDP2-03 / MPOC-06）。

对 `fixtures/generated/probe/conflicts.json`（gen_fixtures 注入 类型/基数/方向/悬空 各 1 条）
运行四类检测器，断言 `detected[k] == expected[k]`（100% = 对清单的召回）。
漏检（detected < expected）计假阴性 -> FAIL；误报（detected > expected）同样使等式破裂 -> FAIL。
每条反例带可定位的**元素身份对**（native_id 级，非仅报错；依 POC-07 冲突追踪到原始元素）。

manifest 提供 expected[k]（injected_conflicts），本探针独立重算 detected 并对比。
"""
from __future__ import annotations

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
FIX = os.path.join(ROOT, "fixtures", "generated", "probe", "conflicts.json")
MANIFEST = os.path.join(ROOT, "fixtures", "manifest.json")

# generalization 要求两端皆 Class；dependency 允许 Class 端点
ALLOWED = {"generalization": {"Class"}, "dependency": {"Class"}}


def detect(model):
    kind_of = {e["id"]: e["kind"] for e in model["elements"]}
    ids = set(kind_of)
    out = {"type": [], "direction": [], "dangling": [], "cardinality": []}

    for ln in model["links"]:
        s, d, k = ln["src"], ln["dst"], ln["kind"]
        # 悬空：任一端不在元素集
        if s not in ids or d not in ids:
            miss = [x for x in (s, d) if x not in ids]
            out["dangling"].append({"link": ln["id"], "missing": miss, "pair": (s, d)})
            continue
        # 方向：自环
        if s == d:
            out["direction"].append({"link": ln["id"], "pair": (s, d)})
            continue
        # 类型：端点 kind 不在允许集
        allowed = ALLOWED.get(k, set())
        bad = [(eid, kind_of[eid]) for eid in (s, d) if kind_of[eid] not in allowed]
        if bad:
            out["type"].append({"link": ln["id"], "pair": (s, d), "offending": bad})

    for c in model["cardinality"]:
        if len(c["endpoints"]) > c["max"]:
            out["cardinality"].append({"assoc": c["assoc_id"], "actual": len(c["endpoints"]),
                                        "max": c["max"], "pair": (c["assoc_id"], c["endpoints"])})
    return out


def main():
    model = json.load(open(FIX, encoding="utf-8"))
    expected = json.load(open(MANIFEST, encoding="utf-8"))["injected_conflicts"]
    detected = detect(model)

    matrix, ok = {}, True
    for k in ("type", "cardinality", "direction", "dangling"):
        exp = expected.get(k, 0)
        det = len(detected[k])
        hit = det == exp
        ok = ok and hit
        matrix[k] = {"expected": exp, "detected": det, "recall_ok": hit,
                     "counterexamples": detected[k]}

    print(json.dumps({"selftest": "PASS" if ok else "FAIL", "matrix": matrix},
                     ensure_ascii=False, indent=1))
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
