#!/usr/bin/env python3
"""FVP3-08：把 criterion 产出的 target/criterion/**/estimates.json 聚合成
target/gate/bench.json（MLT-PLAN-FV-001 §6 FVP3-08 证据路径，供 FVP3-10 引用）。

只读、无网络、无副作用（除写 bench.json）。字段取 criterion 的 median point_estimate
与 confidence_interval，单位 ns；附 commit_id / generated_at 便于「本地 check.sh 通过 +
commit_id + execution_id」的可追溯口径（§1.5⑥，禁以 CI 名义宣称）。
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


def repo_root() -> Path:
    # 本脚本位于 modlattice/scripts/，仓根为上三级。
    return Path(__file__).resolve().parents[2]


def collect_estimates(criterion_dir: Path) -> list[dict]:
    rows: list[dict] = []
    for est in sorted(criterion_dir.glob("**/estimates.json")):
        with est.open() as fh:
            data = json.load(fh)
        # criterion 布局：criterion/<group>/<bench_id>/{base,new,change}/estimates.json。
        # base=上一轮基线、change=对比结论，本轮真实测量值取 new（首次运行时 base==new）。
        parts = est.relative_to(criterion_dir).parts
        if len(parts) < 3 or parts[-1] != "estimates.json":
            continue
        if parts[-2] != "new":
            continue
        bench_path = "/".join(parts[:-2])
        median = data.get("median", {})
        mean = data.get("mean", {})
        rows.append(
            {
                "benchmark": bench_path,
                "median_ns": median.get("point_estimate"),
                "median_ci_low_ns": (median.get("confidence_interval") or {}).get("lower_bound"),
                "median_ci_high_ns": (median.get("confidence_interval") or {}).get("upper_bound"),
                "mean_ns": mean.get("point_estimate"),
            }
        )
    return rows


def git_commit_id(root: Path) -> str:
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"],
            cwd=root,
            capture_output=True,
            text=True,
            check=True,
        )
        return out.stdout.strip()
    except (subprocess.CalledProcessError, FileNotFoundError):
        return "unknown"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    # 向后兼容：不给 --out 时仍写默认的 target/gate/bench.json（FVP3-08 语义不变）；
    # FVP5-07 用它把现测聚合成 target/gate/bench.current.json、或把基线落到 tracked 的 scripts/。
    parser.add_argument(
        "--out",
        default=None,
        help="聚合产物路径（相对当前工作目录）；缺省 = modlattice/target/gate/bench.json",
    )
    args = parser.parse_args(argv)

    root = repo_root()
    criterion_dir = root / "modlattice" / "target" / "criterion"
    if not criterion_dir.is_dir():
        print(f"✗ 未找到 criterion 目录：{criterion_dir}（先跑 cargo bench -p modlattice-formal）", file=sys.stderr)
        return 1
    rows = collect_estimates(criterion_dir)
    if not rows:
        print("✗ estimates.json 为空：基准尚未产出", file=sys.stderr)
        return 1
    payload = {
        "schema": "fv-p3-bench/1.0",
        "note": "本地 `cargo bench -p modlattice-formal` 产出；非 CI 语义（MLT-PLAN-FV-001 §1.5⑥）。",
        "commit_id": git_commit_id(root),
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "unit": "ns",
        "benchmarks": rows,
    }
    if args.out:
        out_file = Path(args.out)
        if not out_file.is_absolute():
            out_file = Path.cwd() / out_file
    else:
        out_file = root / "modlattice" / "target" / "gate" / "bench.json"
    out_file.parent.mkdir(parents=True, exist_ok=True)
    out_file.write_text(json.dumps(payload, indent=2, ensure_ascii=False) + "\n")
    try:
        shown = out_file.relative_to(root)
    except ValueError:
        shown = out_file
    print(f"✓ 聚合 {len(rows)} 条基准 → {shown}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
