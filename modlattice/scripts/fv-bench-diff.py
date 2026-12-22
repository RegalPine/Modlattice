#!/usr/bin/env python3
"""FVP5-07 基准 diff 门禁（计划 D8）：现测 vs **tracked** 基线的确定性平台成本回退判定。

比对 `fv-bench-aggregate.py` 聚合出的现测（默认 `target/gate/bench.current.json`）与随仓库
提交的基线 `scripts/fv-bench-baseline.json`（因 `/target` 被 gitignore，基线必须落在 tracked 路径）。
判据（R10 反抖动）：

- **缺项即红**：基线里的每条基准本轮必须产出，否则 exit 1（防止基准被悄悄删空假绿）；
- **中位回退 > 阈值（默认 10%）即红**，但仅在**低方差确认**下判红——本轮中位置信下界仍高于
  基线中位才算真实回退，避免单轮抖动误红（median/CI 二次判据，§10 R10）；
- 新增基准（基线里没有）只提示、不判红（回填基线与加基准同一 commit 完成，见 §8 C9）。

只测确定性平台成本（`registry_compile`／`validate_cached`／`result_map`／`aggregate`），
**排除引擎墙钟**（JVM／Lean 冷编译噪声，D9/R12）。退出码 0／1。
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
BASELINE_DEFAULT = Path(__file__).resolve().parent / "fv-bench-baseline.json"
CURRENT_DEFAULT = REPO_ROOT / "modlattice" / "target" / "gate" / "bench.current.json"
THRESHOLD_PCT_DEFAULT = 10.0


def index_by_name(benchmarks: list[dict]) -> dict[str, dict[str, Any]]:
    return {row["benchmark"]: row for row in benchmarks if isinstance(row, dict) and "benchmark" in row}


def diff_metrics(
    current: list[dict],
    baseline: list[dict],
    threshold_pct: float = THRESHOLD_PCT_DEFAULT,
) -> tuple[list[str], list[str]]:
    """纯函数：返回 (判红问题清单, 新增基准提示)。空问题清单 = 全绿。"""
    cur = index_by_name(current)
    base = index_by_name(baseline)
    problems: list[str] = []
    for name, brow in base.items():
        if name not in cur:
            problems.append(f"缺项：基线基准 {name} 本轮未产出（不得删空冒充通过）")
            continue
        bmed = brow.get("median_ns")
        cmed = cur[name].get("median_ns")
        if not isinstance(bmed, (int, float)) or not isinstance(cmed, (int, float)) or bmed <= 0:
            problems.append(f"数据缺失：{name} 基线/现测 median_ns 非法（base={bmed!r} cur={cmed!r}）")
            continue
        regression_pct = (cmed - bmed) / bmed * 100.0
        if regression_pct > threshold_pct:
            # 低方差确认：本轮 CI 下界仍高于基线中位才判真实回退，否则视为抖动不判红。
            ci_low = cur[name].get("median_ci_low_ns")
            confirmed = ci_low is None or (isinstance(ci_low, (int, float)) and ci_low > bmed)
            if confirmed:
                problems.append(
                    f"回退：{name} 中位 {bmed:.1f}ns → {cmed:.1f}ns（+{regression_pct:.1f}% > {threshold_pct:.0f}%）"
                )
    new_items = [name for name in cur if name not in base]
    return problems, new_items


def _load(path: Path) -> list[dict] | None:
    if not path.is_file():
        return None
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        print(f"✗ {path.name} JSON 解析失败：{error}", file=sys.stderr)
        return []
    rows = data.get("benchmarks") if isinstance(data, dict) else None
    if not isinstance(rows, list) or not rows:
        print(f"✗ {path.name} 无有效 benchmarks 列表", file=sys.stderr)
        return []
    return rows


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--baseline", default=str(BASELINE_DEFAULT), help="tracked 基线 JSON 路径")
    parser.add_argument("--current", default=str(CURRENT_DEFAULT), help="本轮聚合现测 JSON 路径")
    parser.add_argument(
        "--threshold", type=float, default=THRESHOLD_PCT_DEFAULT, help="中位回退判红阈值（%%，默认 10）"
    )
    args = parser.parse_args(argv)

    def resolve(raw: str) -> Path:
        p = Path(raw)
        return p if p.is_absolute() else Path.cwd() / p

    baseline = _load(resolve(args.baseline))
    if baseline is None:
        print(f"✗ 基线不可读：{args.baseline}（先跑 fv-bench-aggregate.py --out 生成并入库）", file=sys.stderr)
        return 1
    if not baseline:
        return 1
    current = _load(resolve(args.current))
    if current is None:
        print(f"✗ 现测不可读：{args.current}（先跑 cargo bench + fv-bench-aggregate.py --out）", file=sys.stderr)
        return 1
    if not current:
        return 1

    problems, new_items = diff_metrics(current, baseline, args.threshold)
    for name in new_items:
        print(f"提示：本轮新增基准 {name} 不在基线内（应与加基准同一 commit 回填基线）")
    if problems:
        for problem in problems:
            print(f"✗ 基准 diff：{problem}", file=sys.stderr)
        return 1
    print(f"✓ 基准 diff 通过：{len(baseline)} 条基线基准全部产出，中位回退 ≤ {args.threshold:.0f}%")
    return 0


if __name__ == "__main__":
    sys.exit(main())
