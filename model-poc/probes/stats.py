#!/usr/bin/env python3
"""最近秩分位数 + 四分位汇总（MDP2-04 统计口径实现）。

复刻 `poc/poc-probe-common/src/lib.rs::quantile` 的定义（`ceil(q*n)` 1-based,
clamp 到 [1,n], 空样本->0.0），保证与既有 `poc/reports/poc07~poc10` 同口径可比。
产品侧 `latency_summary_ms` 只出 (min,p50,p95,max)，本模块扩出 P50/P90/P95/P99 并
对样本量不足的分位显式打「退化」标记（见 METRICS.md 第 2 节最小样本量表）。
"""
from __future__ import annotations

import json
import math
import sys

# 最小样本量：低于则该分位不可作有效宣称（METRICS.md §2）
MIN_N = {"P50": 5, "P90": 10, "P95": 20, "P99": 100}
_QUANTS = (("P50", 0.50), ("P90", 0.90), ("P95", 0.95), ("P99", 0.99))


def quantile(samples, q):
    """最近秩（ceiling）分位数；空样本返回 0.0（与 poc-probe-common 逐字对齐）。"""
    if not samples:
        return 0.0
    s = sorted(samples)
    n = len(s)
    idx = min(max(math.ceil(q * n), 1), n) - 1  # 1-based rank -> 0-based index
    return float(s[idx])


def summary(samples):
    """返回结构化四分位汇总：n/min/max + 每分位的 {value, ok, note}。"""
    n = len(samples)
    out = {"n": n, "min": float(min(samples)) if samples else None,
           "max": float(max(samples)) if samples else None,
           "algorithm": "nearest-rank(ceil)"}
    for label, q in _QUANTS:
        if n == 0:
            out[label] = {"value": None, "ok": False, "note": "empty"}
        elif n < MIN_N[label]:
            # n 不足：仍算但标退化（P99 在 n<100 时恒等于 max，属退化非分位）
            out[label] = {"value": quantile(samples, q), "ok": False,
                          "note": f"degraded:n={n}<{MIN_N[label]}"}
        else:
            out[label] = {"value": quantile(samples, q), "ok": True, "note": ""}
    return out


def fmt(summary_dict):
    """人读单行；退化分位显式印出 (=max, n=.., 退化)。"""
    n = summary_dict["n"]
    parts = [f"n={n}", f"min={_f(summary_dict['min'])}", f"max={_f(summary_dict['max'])}"]
    for label, _ in _QUANTS:
        cell = summary_dict[label]
        if cell["ok"]:
            parts.append(f"{label}={_f(cell['value'])}")
        elif cell["value"] is not None:
            parts.append(f"{label}={_f(cell['value'])}(退化:{cell['note']})")
        else:
            parts.append(f"{label}=NA")
    return " ".join(parts)


def _f(v):
    return "None" if v is None else f"{v:.3f}"


def _selftest():
    # 已知 order-statistic 断言（仿 poc-probe-common lib.rs 的 quantile_matches_order_statistics）
    s = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]  # n=10
    assert quantile(s, 0.5) == 5.0, quantile(s, 0.5)   # ceil(5)=5 -> idx4 -> 5
    assert quantile(s, 0.9) == 9.0, quantile(s, 0.9)   # ceil(9)=9 -> idx8 -> 9
    assert quantile(s, 1.0) == 10.0                    # ceil(10)=10 -> idx9 -> 10
    assert quantile([], 0.5) == 0.0                    # 空样本
    assert quantile([42], 0.99) == 42.0                # 单样本 clamp
    # 退化标记：n=21 -> P99 不可宣称；n=121 -> P99 有效
    d21 = summary(list(range(1, 22)))
    assert d21["P99"]["ok"] is False and "degraded" in d21["P99"]["note"]
    assert d21["P95"]["ok"] is True                    # n=21>=20
    d121 = summary(list(range(1, 122)))
    assert d121["P99"]["ok"] is True                   # n=121>=100
    assert d121["P99"]["value"] == quantile(list(range(1, 122)), 0.99)
    print(json.dumps({"selftest": "PASS", "cases": 8}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        raise SystemExit(_selftest())
    # 否则从 stdin 读一行数字，打印汇总（供 timing 复算复用）
    nums = [float(x) for x in sys.stdin.read().split()]
    print(fmt(summary(nums)))
