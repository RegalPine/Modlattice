#!/usr/bin/env python3
"""计时探针（MDP2-04 / MPOC-07）：S0~S2 解析耗时，冷/热严格分池。

- 冷池（cold）：每个样本起**独立 python3 进程**解析一次（无进程内缓存，含解释器/import 冷启动）；
- 热池（hot）：**同进程**内第 2..n 次解析（第 1 次作 warmup 丢弃，不计入）。
- 两池永不合并（依 poc10 冷编译长尾 / poc08 JVM 冷启动教训）。

逐样本原始值落 `evidence/running-log/timing-<lang>-<size>-<mode>.jsonl`（每行含 pid+ms）。
分位汇总由本脚本调 `stats.py`（最近秩）**从 jsonl 重算**写入 `timing-summary.json`——人不手写数字。
样本量不足的分位（如 cold n=21 的 P99）由 stats 显式标退化。
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
LOGDIR = os.path.join(ROOT, "evidence", "running-log")
GEN = os.path.join(ROOT, "fixtures", "generated")

sys.path.insert(0, HERE)
from stats import summary, fmt  # noqa: E402

FILES = {"uml": "uml.xmi", "bpmn": "bpmn.xml", "c4": "c4.json"}
LANGS = ("uml", "bpmn", "c4")
SIZES = ("S0", "S1", "S2")
COLD_SAMPLES = 21   # 与既有 poc07~10 的 n=21 档对齐；P99 在此退化（显式标注）
HOT_SAMPLES = 50    # 热池同进程重复；仍 <100，P99 退化

# 子进程内只计解析耗时（排除解释器自身启动）；进程启动成本另由 parent_wall_ms 观测
CHILD = (
    "import time,sys,json,os;"
    "sys.path.insert(0,%r);"
    "import parse_common as pc;"
    "t=time.perf_counter();"
    "r=pc.run(sys.argv[1],sys.argv[2]);"
    "d=(time.perf_counter()-t)*1000;"
    "print(json.dumps({'ms':d,'pid':os.getpid(),'ec':r['element_count']}))" % HERE
)


def cold_sample(lang, path):
    t0 = time.perf_counter()
    out = subprocess.run([sys.executable, "-c", CHILD, lang, path],
                         capture_output=True, text=True, check=True).stdout.strip()
    wall = (time.perf_counter() - t0) * 1000
    d = json.loads(out)
    d["parent_wall_ms"] = wall
    return d


def hot_samples(lang, path, n):
    import parse_common as pc
    pc.run(lang, path)  # warmup，丢弃
    vals = []
    for _ in range(n):
        t = time.perf_counter()
        pc.run(lang, path)
        vals.append((time.perf_counter() - t) * 1000)
    return vals


def recompute():
    """只从已落盘 jsonl 重算，并与 timing-summary.json 逐分位对比（证明绝对值可复算）。"""
    spath = os.path.join(LOGDIR, "timing-summary.json")
    prior = json.load(open(spath, encoding="utf-8"))["pools"]
    drift = []
    for key in prior:
        vals = _read_jsonl(f"timing-{key.replace('/', '-')}.jsonl")
        now = summary(vals)
        for lab in ("P50", "P90", "P95", "P99"):
            if prior[key][lab]["value"] != now[lab]["value"]:
                drift.append((key, lab, prior[key][lab]["value"], now[lab]["value"]))
    print(json.dumps({"recompute": "PASS" if not drift else "DRIFT", "drift": drift},
                     ensure_ascii=False))
    return 0 if not drift else 1


def main():
    if "--recompute" in sys.argv:
        return recompute()
    os.makedirs(LOGDIR, exist_ok=True)
    # 阶段 1：采集原始逐样本值并落盘 jsonl（冷/热分池）
    for lang in LANGS:
        for size in SIZES:
            path = os.path.join(GEN, size, FILES[lang])
            # 冷池：每样本独立进程
            cold_records = [cold_sample(lang, path) for _ in range(COLD_SAMPLES)]
            _dump(f"timing-{lang}-{size}-cold.jsonl", cold_records)
            # 热池：同进程第 2..n 次
            hot = hot_samples(lang, path, HOT_SAMPLES)
            _dump(f"timing-{lang}-{size}-hot.jsonl",
                  [{"ms": v, "pid": os.getpid()} for v in hot])

    # 分位一律**从落盘 jsonl 重算**（人不手写数字）：读回逐样本原始值再喂 stats
    collected = {}
    for lang in LANGS:
        for size in SIZES:
            for mode in ("cold", "hot"):
                collected[f"{lang}/{size}/{mode}"] = _read_jsonl(
                    f"timing-{lang}-{size}-{mode}.jsonl")

    out = {"unit": "ms", "algorithm": "nearest-rank(ceil)", "pools": {}}
    for key, vals in collected.items():
        assert len(vals) > 0, f"empty jsonl for {key}"
        s = summary(vals)
        out["pools"][key] = s
        print(f"{key:24s} {fmt(s)}")
    opath = os.path.join(LOGDIR, "timing-summary.json")
    json.dump(out, open(opath, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(json.dumps({"recomputed_from": "evidence/running-log/timing-*.jsonl",
                      "summary": os.path.relpath(opath, ROOT)}, ensure_ascii=False))
    return 0


def _read_jsonl(name):
    with open(os.path.join(LOGDIR, name), encoding="utf-8") as fh:
        return [json.loads(line)["ms"] for line in fh if line.strip()]


def _dump(name, records):
    with open(os.path.join(LOGDIR, name), "w", encoding="utf-8") as fh:
        for r in records:
            fh.write(json.dumps(r) + "\n")


if __name__ == "__main__":
    raise SystemExit(main())
