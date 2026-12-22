#!/usr/bin/env python3
"""确定性合成夹具生成器（MDP2-02/03/04 共用）。

产出（写入 gitignored `fixtures/generated/`）：
- probe/      : 小夹具，含**确切条数**的未知元素 + 注入冲突，供保真/身份/一致性判据；
- S0/S1/S2/   : 大夹具（100/200, 1000/3000, 10000/30000），供计时；
- 每语言再产 `renamed_*`（同 native id、仅改显示名）验证身份不依赖名称。

committed 侧只落 `fixtures/manifest.json`（注入项 ID 清单 + seed + 规模表），生成物不入库。
无任何 time/随机依赖：全部 id 由 range 确定派生。
"""
from __future__ import annotations

import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
GEN = os.path.join(ROOT, "fixtures", "generated")
SEED = 20261222  # 固定；写入 manifest，供复现

# 规模表（依 MLT-MODEL-POC-18 §4.1）：S0~S2 用于计时
SIZES = {"S0": (100, 200), "S1": (1000, 3000), "S2": (10000, 30000)}
# 探针小夹具（保真/身份/一致性）
PROBE_ELEMENTS = 30
PROBE_RELS = 40
PROBE_UNKNOWN = 5  # 每语言注入未知元素的确切条数

# 各语言「已知种类」集——不在集内即判为未知（零静默丢弃的可判定基础）
KNOWN_UML = {"uml:Class", "uml:Interface", "uml:DataType", "uml:Enumeration",
             "uml:Association", "uml:Package"}
KNOWN_BPMN = {"startEvent", "endEvent", "task", "userTask", "serviceTask",
              "exclusiveGateway", "parallelGateway", "sequenceFlow"}
KNOWN_C4 = {"Person", "System", "Container", "Component", "Relationship"}


def _ids(n, pfx):
    return [f"{pfx}{i}" for i in range(1, n + 1)]


def gen_uml(path, n_el, n_rel, n_unknown, renamed=False):
    base = _ids(n_el, "CL_")
    lines = ['<?xml version="1.0" encoding="UTF-8"?>',
             '<xmi:XMI xmlns:xmi="http://www.omg.org/XMI" xmlns:uml="http://www.omg.org/uml2/5.0.0/UML">',
             '  <uml:Model xmi:id="MO_1" name="ProbeModel">']
    unknown_ids = []
    for i in range(n_el):
        eid = base[i]
        nm = (f"Class{i}v2" if renamed else f"Class{i}")  # 改名不改 id
        kind = "uml:Class" if i % 6 else "uml:Interface"
        lines.append(f'    <packagedElement xmi:id="{eid}" xmi:type="{kind}" name="{nm}"/>')
    for j in range(n_unknown):
        uid = f"UNK_{j}"
        unknown_ids.append(uid)
        lines.append(f'    <packagedElement xmi:id="{uid}" xmi:type="uml:CustomStereotype{j}" '
                     f'name="Unknown{j}"/>')
    for k in range(n_rel):
        s, t = base[k % n_el], base[(k + 1) % n_el]
        lines.append(f'    <ownedConnector xmi:id="CN_{k}" xmi:type="uml:Association" '
                     f'ownedEnd_type="{s},{t}"/>')
    lines += ['  </uml:Model>', '</xmi:XMI>']
    open(path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    return unknown_ids


def gen_bpmn(path, n_el, n_rel, n_unknown, renamed=False):
    base = _ids(n_el, "TK_")
    lines = ['<?xml version="1.0" encoding="UTF-8"?>',
             '<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL">']
    unknown_ids = []
    for i in range(n_el):
        eid = base[i]
        nm = f"Task{i}v2" if renamed else f"Task{i}"
        tag = "task" if i % 3 else "serviceTask"
        lines.append(f'  <{tag} id="{eid}" name="{nm}"/>')
    for j in range(n_unknown):
        uid = f"BUNK_{j}"
        unknown_ids.append(uid)
        lines.append(f'  <customExtension id="{uid}" name="Unknown{j}"/>')
    for k in range(n_rel):
        s, t = base[k % n_el], base[(k + 1) % n_el]
        lines.append(f'  <sequenceFlow id="SF_{k}" sourceRef="{s}" targetRef="{t}"/>')
    lines.append('</definitions>')
    open(path, "w", encoding="utf-8").write("\n".join(lines) + "\n")
    return unknown_ids


def gen_c4(path, n_el, n_rel, n_unknown, renamed=False):
    base = _ids(n_el, "e")
    model = {"people": [], "softwareSystems": [], "relationships": []}
    unknown_ids = []
    for i in range(n_el):
        if i % 2:
            model["softwareSystems"].append({"id": base[i], "name": f"S{i}v2" if renamed else f"S{i}",
                                             "description": "", "tags": ["Container"]})
        else:
            model["people"].append({"id": base[i], "name": f"P{i}v2" if renamed else f"P{i}",
                                    "description": "", "tags": ["Person"]})
    for j in range(n_unknown):
        uid = f"u{j}"
        unknown_ids.append(uid)
        model.setdefault("customBlocks", []).append({"id": uid, "name": f"Unknown{j}", "tags": ["Custom"]})
    for k in range(n_rel):
        model["relationships"].append({"id": f"r{k}", "relatedFrom": base[k % n_el],
                                       "to": base[(k + 1) % n_el], "description": "", "tags": ["Relationship"]})
    doc = {"id": 1, "name": "C4Probe", "description": "", "lastModifiedDate": "",
           "lastModified": "", "provider": "", "version": "", "model": model}
    open(path, "w", encoding="utf-8").write(json.dumps(doc, ensure_ascii=False, indent=1))
    return unknown_ids


def gen_conflicts(lang, out_path, n_el):
    """产一份含**已知注入冲突**的跨模型小夹具（供 consistency.py）。

    严格对齐计划 MDP2-03 四类冲突：类型/基数/方向/悬空，各注入 1 条，
    每条可被对应检测器唯一命中并追踪到原始元素身份对（native_id 级）。
    """
    base = _ids(n_el, f"c_{lang}_")
    # 元素声明 kind；link 带 src/dst/kind；card 带 assoc/max/actual
    elements = [
        {"id": base[0], "kind": "Class"},
        {"id": base[1], "kind": "Class"},
        {"id": base[2], "kind": "Class"},
        {"id": base[3], "kind": "Package"},
        {"id": base[4], "kind": "Class"},
        {"id": base[5], "kind": "Association"},
    ]
    links = [
        # 类型冲突：generalization 要求两端皆 Class，但 dst=base[3] 是 Package
        {"id": "L_type", "kind": "generalization", "src": base[0], "dst": base[3]},
        # 方向冲突：self-loop（generalization 不应指向自身）
        {"id": "L_dir", "kind": "dependency", "src": base[2], "dst": base[2]},
        # 悬空引用：src 指向不存在的 id
        {"id": "L_dangling", "kind": "dependency", "src": "MISSING_X", "dst": base[4]},
    ]
    # 基数冲突：Association 端点多于声明 max=1
    cardinality = [{"assoc_id": base[5], "max": 1, "endpoints": [base[0], base[1], base[4]]}]
    conflicts = {
        "type": [f"{base[0]}~Package({base[3]})"],
        "direction": [f"{base[2]}->{base[2]}"],
        "dangling": [f"MISSING_X->{base[4]}"],
        "cardinality": [f"{base[5]}:3>1"],
    }
    model = {"elements": elements, "links": links, "cardinality": cardinality}
    open(out_path, "w", encoding="utf-8").write(json.dumps(model, ensure_ascii=False, indent=1))
    return conflicts


def main():
    os.makedirs(GEN, exist_ok=True)
    for d in ("probe", "S0", "S1", "S2"):
        os.makedirs(os.path.join(GEN, d), exist_ok=True)

    gen = {"probe": (PROBE_ELEMENTS, PROBE_RELS), **SIZES}
    unknown_registry = {}
    for size, (ne, nr) in gen.items():
        nu = PROBE_UNKNOWN if size == "probe" else 0
        unknown_registry[size] = {
            "uml": gen_uml(os.path.join(GEN, size, "uml.xmi"), ne, nr, nu),
            "bpmn": gen_bpmn(os.path.join(GEN, size, "bpmn.xml"), ne, nr, nu),
            "c4": gen_c4(os.path.join(GEN, size, "c4.json"), ne, nr, nu),
            "counts": {"elements": ne, "relationships": nr, "unknown": nu},
        }
        if size == "probe":
            # renamed 变体（同 id、改名）
            gen_uml(os.path.join(GEN, "probe", "uml_renamed.xmi"), ne, nr, nu, renamed=True)
            gen_bpmn(os.path.join(GEN, "probe", "bpmn_renamed.xml"), ne, nr, nu, renamed=True)
            gen_c4(os.path.join(GEN, "probe", "c4_renamed.json"), ne, nr, nu, renamed=True)

    conf = gen_conflicts("probe", os.path.join(GEN, "probe", "conflicts.json"), 8)
    manifest = {
        "seed": SEED,
        "sizes": {k: {"elements": v[0], "relationships": v[1]} for k, v in gen.items()},
        "unknown_counts": {s: {lang: len(ids) for lang, ids in u.items() if lang != "counts"}
                           for s, u in unknown_registry.items()},
        "unknown_ids": {s: {lang: ids for lang, ids in u.items() if lang != "counts"}
                        for s, u in unknown_registry.items()},
        "injected_conflicts": {k: len(v) for k, v in conf.items()},
        "conflict_detail": conf,
    }
    mpath = os.path.join(ROOT, "fixtures", "manifest.json")
    open(mpath, "w", encoding="utf-8").write(json.dumps(manifest, ensure_ascii=False, indent=1) + "\n")
    print(json.dumps({"generated": True, "dir": os.path.relpath(GEN, ROOT),
                      "manifest": os.path.relpath(mpath, ROOT)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
