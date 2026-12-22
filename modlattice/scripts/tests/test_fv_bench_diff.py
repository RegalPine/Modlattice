"""FVP5-07：基准 diff 脚本的自校验（反装饰性变异必翻转，计划 D8/§12③）。

零环境依赖——全部走 `diff_metrics` 纯函数注入合成数据，锁三态：
+20% 中位回退（低方差确认）→ 红；+9% 在阈内 → 绿；基线项本轮缺失 → 红。
另锁「高方差 30% 不判红」（median/CI 二次判据防伪红）与「新增基准只提示不判红」。
"""
from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "fv_bench_diff", Path(__file__).parents[1] / "fv-bench-diff.py"
)
DIFF = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(DIFF)


def row(name: str, median: float, ci_low: float | None = None) -> dict:
    return {
        "benchmark": name,
        "median_ns": median,
        "median_ci_low_ns": ci_low if ci_low is not None else median * 0.99,
        "median_ci_high_ns": median * 1.01,
        "mean_ns": median,
    }


BASELINE = [row("registry_compile", 1000.0), row("aggregate/n100", 2000.0), row("result_map", 500.0)]


class FvBenchDiffTests(unittest.TestCase):
    def test_identical_is_green(self):
        problems, new_items = DIFF.diff_metrics(list(BASELINE), list(BASELINE))
        self.assertEqual(problems, [])
        self.assertEqual(new_items, [])

    # ------------------------------------------------ +20% 中位回退（低方差确认）→ 红
    def test_plus20_regression_is_red(self):
        current = [row("registry_compile", 1200.0, ci_low=1150.0),
                   row("aggregate/n100", 2000.0), row("result_map", 500.0)]
        problems, _ = DIFF.diff_metrics(current, list(BASELINE))
        self.assertTrue(any("回退" in p and "registry_compile" in p for p in problems), problems)

    # ------------------------------------------------ +9% 在阈内 → 绿
    def test_plus9_within_threshold_is_green(self):
        current = [row("registry_compile", 1090.0, ci_low=1080.0),
                   row("aggregate/n100", 2180.0), row("result_map", 545.0)]
        problems, _ = DIFF.diff_metrics(current, list(BASELINE))
        self.assertEqual(problems, [])

    # ------------------------------------------------ 缺项 → 红
    def test_missing_benchmark_is_red(self):
        current = [row("registry_compile", 1000.0), row("result_map", 500.0)]  # 缺 aggregate/n100
        problems, _ = DIFF.diff_metrics(current, list(BASELINE))
        self.assertTrue(any("缺项" in p and "aggregate/n100" in p for p in problems), problems)

    # ------------------------------------------------ 高方差 30% 不判红（median/CI 二次判据）
    def test_high_variance_spike_is_not_flagged(self):
        current = [row("registry_compile", 1300.0, ci_low=950.0),  # 中位 +30% 但 CI 下界低于基线
                   row("aggregate/n100", 2000.0), row("result_map", 500.0)]
        problems, _ = DIFF.diff_metrics(current, list(BASELINE))
        self.assertEqual(problems, [], "单轮抖动（CI 与基线重叠）不得误红")

    # ------------------------------------------------ 新增基准只提示不判红
    def test_new_benchmark_is_note_not_problem(self):
        current = list(BASELINE) + [row("fingerprint", 300.0)]
        problems, new_items = DIFF.diff_metrics(current, list(BASELINE))
        self.assertEqual(problems, [])
        self.assertIn("fingerprint", new_items)

    # ------------------------------------------------ main 层：现测缺失 / 全绿
    def _write(self, directory: Path, name: str, rows: list[dict]) -> Path:
        path = directory / name
        path.write_text(json.dumps({"schema": "fv-p3-bench/1.0", "benchmarks": rows}), encoding="utf-8")
        return path

    def test_main_missing_current_is_red(self):
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            baseline = self._write(d, "base.json", BASELINE)
            rc = DIFF.main(["--baseline", str(baseline), "--current", str(d / "nope.json")])
            self.assertEqual(rc, 1)

    def test_main_green_on_clean_pair(self):
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            baseline = self._write(d, "base.json", BASELINE)
            current = self._write(d, "cur.json", list(BASELINE))
            self.assertEqual(DIFF.main(["--baseline", str(baseline), "--current", str(current)]), 0)

    def test_main_red_on_regression(self):
        with tempfile.TemporaryDirectory() as td:
            d = Path(td)
            baseline = self._write(d, "base.json", BASELINE)
            current = self._write(d, "cur.json", [row("registry_compile", 1200.0, ci_low=1150.0),
                                                   row("aggregate/n100", 2000.0), row("result_map", 500.0)])
            self.assertEqual(DIFF.main(["--baseline", str(baseline), "--current", str(current)]), 1)


if __name__ == "__main__":
    unittest.main()
