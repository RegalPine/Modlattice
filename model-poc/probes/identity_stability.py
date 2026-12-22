#!/usr/bin/env python3
"""身份稳定性 + 零静默丢弃探针（MDP2-02 / MPOC-02~04 判据落地）。

三条硬判据（全部跨进程、可证伪）：
1. 双进程身份逐字节相等：对同一输入起**两个独立 python3 进程**各解析一次，
   比较各自落盘的 identities_digest —— 禁同进程自等（防「两次一致」永真）。
2. 改名不改身份：解析 renamed 变体（同 native_id、仅改显示名），断言 digest 与 base 相等。
3. 注入未知等值：detected_unknown_count == manifest 注入确切条数，且每条带定位可回源。

写原始输出到 evidence/running-log/identity-<lang>-proc{1,2}.json（gitignored），
关键读数打印到 stdout 供报告摘录。任一条不满足 -> 退出码非 0。
"""
from __future__ import annotations

import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
LOGDIR = os.path.join(ROOT, "evidence", "running-log")
GEN = os.path.join(ROOT, "fixtures", "generated", "probe")
MANIFEST = os.path.join(ROOT, "fixtures", "manifest.json")

FILES = {"uml": "uml.xmi", "bpmn": "bpmn.xml", "c4": "c4.json"}
RENAMED = {"uml": "uml_renamed.xmi", "bpmn": "bpmn_renamed.xml", "c4": "c4_renamed.json"}


def parse_in_new_process(lang, path):
    """起一个**独立** python3 进程跑 parse_common.py，回传解析 dict。"""
    proc = subprocess.run(
        [sys.executable, os.path.join(HERE, "parse_common.py"), lang, path],
        capture_output=True, text=True, check=True,
    )
    return json.loads(proc.stdout)


def main():
    os.makedirs(LOGDIR, exist_ok=True)
    manifest = json.load(open(MANIFEST, encoding="utf-8"))
    injected = manifest["unknown_counts"]["probe"]  # {uml:5,bpmn:5,c4:5}
    injected_ids = manifest["unknown_ids"]["probe"]
    results, ok = {}, True

    for lang in ("uml", "bpmn", "c4"):
        base = os.path.join(GEN, FILES[lang])
        # 判据 1：两个独立进程
        p1 = parse_in_new_process(lang, base)
        p2 = parse_in_new_process(lang, base)
        open(os.path.join(LOGDIR, f"identity-{lang}-proc1.json"), "w").write(json.dumps(p1, sort_keys=True))
        open(os.path.join(LOGDIR, f"identity-{lang}-proc2.json"), "w").write(json.dumps(p2, sort_keys=True))
        dual_eq = p1["identities_digest"] == p2["identities_digest"]
        # 判据 2：改名不改身份
        r = parse_in_new_process(lang, os.path.join(GEN, RENAMED[lang]))
        rename_eq = r["identities_digest"] == p1["identities_digest"]
        # 判据 3：注入未知等值 + 可定位
        det = p1["unknown_count"]
        inj = injected[lang]
        unknown_eq = det == inj
        located = all(u.get("locator") and u.get("native_id") for u in p1["unknowns"])
        ids_eq = sorted(p1["unknown_ids"]) == sorted(injected_ids[lang])

        passed = dual_eq and rename_eq and unknown_eq and located and ids_eq
        ok = ok and passed
        results[lang] = {
            "digest": p1["identities_digest"][:16],
            "dual_process_equal": dual_eq,
            "rename_invariant": rename_eq,
            "unknown_detected": det, "unknown_injected": inj,
            "unknown_count_equal": unknown_eq,
            "unknown_ids_match_manifest": ids_eq,
            "every_unknown_locatable": located,
            "PASS": passed,
        }

    print(json.dumps({"selftest": "PASS" if ok else "FAIL", "languages": results},
                     ensure_ascii=False, indent=1))
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
