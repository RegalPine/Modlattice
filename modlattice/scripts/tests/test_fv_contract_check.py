"""FVP3-09：契约门禁脚本的自校验（含反装饰性变异必翻转，§12③）。

覆盖 collect_problems 的真实绿判据，以及每道检查「故意写坏 → 必红」：删一份 invalid 夹具 /
混入平台外状态词 / 写坏一个 §2.1 矩阵单元格 / 造悬空 $ref / 灌非法 YAML。
"""
from __future__ import annotations

import importlib.util
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "fv_contract_check", Path(__file__).parents[1] / "fv-contract-check.py"
)
GATE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(GATE)


class FvContractCheckTests(unittest.TestCase):
    def setUp(self):
        self.registry_words = GATE.registry_state_words(GATE.STATE_REGISTRY.read_text())

    # ------------------------------------------------ 真实资产必须全绿（唯一真源不自证）
    def test_real_contracts_pass(self):
        self.assertEqual(GATE.collect_problems(), [], "真实契约资产应全绿")

    # ------------------------------------------------ 1. $ref 闭包
    def test_dangling_ref_is_caught(self):
        schemas = [("a", {"$id": "https://x/a", "$ref": "https://x/missing"})]
        problems = GATE.ref_closure_problems(schemas)
        self.assertTrue(any("missing" in p for p in problems), problems)

    def test_closed_ref_passes(self):
        schemas = [
            ("a", {"$id": "https://x/a", "$ref": "https://x/b"}),
            ("b", {"$id": "https://x/b"}),
        ]
        self.assertEqual(GATE.ref_closure_problems(schemas), [])

    # ------------------------------------------------ 2. YAML 可解析
    def test_unparseable_yaml_is_caught(self):
        files = [("m", "a: [1, 2\n  b: 3")]  # 缺闭合括号 → 语法错误
        self.assertTrue(GATE.yaml_parse_problems(files))

    # ------------------------------------------------ 3. 正负例成对
    def test_missing_invalid_fixture_is_caught(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            (root / "demo" / "valid").mkdir(parents=True)
            (root / "demo" / "valid" / "a.json").write_text("{}")
            (root / "demo" / "invalid").mkdir()  # 空 invalid 目录
            problems = GATE.example_pair_problems(root, ["demo"])
            self.assertTrue(any("invalid" in p for p in problems), problems)

    def test_nonempty_pair_passes(self):
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            (root / "demo" / "valid").mkdir(parents=True)
            (root / "demo" / "valid" / "a.json").write_text("{}")
            (root / "demo" / "invalid").mkdir()
            (root / "demo" / "invalid" / "b.json").write_text("{}")
            self.assertEqual(GATE.example_pair_problems(root, ["demo"]), [])

    # ------------------------------------------------ 4. 状态词 ⊆ registry（FV 划域）
    def test_platform_state_word_injection_is_caught(self):
        # 变异：把平台专有态 TIMED_OUT 注入 FV 机器（FV 侧应为 TIMEOUT）。
        machines = [("x", "state_machine:\n  initial_state: CREATED\n  states: [CREATED, TIMED_OUT]\n")]
        problems = GATE.state_word_problems(machines, self.registry_words)
        self.assertTrue(any("TIMED_OUT" in p for p in problems), problems)

    def test_fabricated_state_word_is_caught(self):
        machines = [("x", "state_machine:\n  states: [CREATED, NOT_A_REGISTERED_WORD]\n")]
        self.assertTrue(GATE.state_word_problems(machines, self.registry_words))

    def test_valid_fv_words_pass(self):
        # FV 引擎尝试态用的是 TIMEOUT（非平台 TIMED_OUT），应放行。
        machines = [("x", "state_machine:\n  states: [CREATED, RUNNING, TIMEOUT]\n")]
        self.assertEqual(GATE.state_word_problems(machines, self.registry_words), [])

    # ------------------------------------------------ 5. §2.1 矩阵动态实抽
    def test_matrix_rows_are_derived_dynamically(self):
        rows = GATE.audit_matrix_rows(GATE._arch002_path().read_text())
        ids = [r[0] for r in rows]
        # 不写死「恰好 9 行」的常量断言；只锁「至少覆盖到示例分类 I 且每行有单元格」，证明解析真在工作。
        self.assertGreaterEqual(len(rows), 8, ids)
        self.assertIn("I", ids)
        for rid, cells in rows:
            self.assertTrue(cells and all(cells), f"分类 {rid} 单元格意外为空")

    def test_empty_matrix_cell_is_caught(self):
        text = GATE._arch002_path().read_text()
        mutated = text.replace(
            "| I | 示例与测试 | 正例、反例、边界值和异常场景 |",
            "| I | 示例与测试 |  |",
            1,
        )
        self.assertNotEqual(mutated, text, "变异锚点未命中，测试将失去意义")
        self.assertTrue(any("空单元格" in p for p in GATE.matrix_problems(mutated)))


if __name__ == "__main__":
    unittest.main()
