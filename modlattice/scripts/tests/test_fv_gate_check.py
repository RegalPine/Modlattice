"""FVP5-06：门禁审计脚本的自校验（反装饰性变异必翻转，计划 D8/§12③）。

判定在 Rust（`gate.rs`），本脚本只审计——故测试锁的是「审计真的在工作」：
合法台账全绿，而每类违例（FAIL/BLOCKED 掩蔽为 PASS、关键安全自我豁免放行、verdict 越词表、
词表被改、缺 generated_at、台账为空/缺失）都必须被机械核对抓出并判红。
"""
from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "fv_gate_check", Path(__file__).parents[1] / "fv-gate-check.py"
)
AUDIT = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(AUDIT)


def clean_ledger() -> dict:
    """构造一份合法台账：覆盖六值各一，无掩蔽、无自我豁免放行。"""
    return {
        "judgment_source": "formal/tests/fv_gate_rules.rs",
        "generated_at": "1797918374977",
        "decision_vocabulary": AUDIT.VOCABULARY,
        "gates": [
            {"gate": "G-A", "premise": "READY", "waiver_origin": "NONE",
             "critical_safety": False, "verdict": "PASS"},
            {"gate": "G-B", "premise": "FAIL", "waiver_origin": "NONE",
             "critical_safety": False, "verdict": "FAIL"},
            {"gate": "G-C", "premise": "BLOCKED", "waiver_origin": "NONE",
             "critical_safety": False, "verdict": "BLOCKED"},
            {"gate": "G-D", "premise": "NONE", "waiver_origin": "NONE",
             "critical_safety": False, "verdict": "NOT_EVALUATED"},
            {"gate": "G-E", "premise": "CONDITIONAL", "waiver_origin": "NONE",
             "critical_safety": False, "verdict": "CONDITIONAL_PASS"},
            {"gate": "G-F", "premise": "BLOCKED", "waiver_origin": "HUMAN",
             "critical_safety": True, "verdict": "WAIVED"},
        ],
    }


class FvGateCheckTests(unittest.TestCase):
    # ------------------------------------------------ 合法台账必须全绿（脚本不自证）
    def test_clean_ledger_passes(self):
        self.assertEqual(AUDIT.audit_ledger(clean_ledger()), [])

    # ------------------------------------------------ 规则 5：FAIL 掩蔽为 PASS
    def test_fail_masked_as_pass_is_caught(self):
        data = clean_ledger()
        data["gates"][1]["verdict"] = "PASS"  # premise=FAIL → PASS
        self.assertTrue(any("掩蔽" in p for p in AUDIT.audit_ledger(data)), data["gates"][1])

    # ------------------------------------------------ 规则 6：BLOCKED 掩蔽为 PASS
    def test_blocked_masked_as_pass_is_caught(self):
        data = clean_ledger()
        data["gates"][2]["verdict"] = "PASS"  # premise=BLOCKED → PASS
        self.assertTrue(any("掩蔽" in p for p in AUDIT.audit_ledger(data)), data["gates"][2])

    # ------------------------------------------------ 规则 8：关键安全自我豁免放行
    def test_agent_self_critical_waiver_is_caught(self):
        for verdict in ("PASS", "WAIVED"):
            data = clean_ledger()
            data["gates"].append(
                {"gate": "G-X", "premise": "NONE", "waiver_origin": "AGENT_SELF",
                 "critical_safety": True, "verdict": verdict}
            )
            problems = AUDIT.audit_ledger(data)
            self.assertTrue(any("规则 8" in p for p in problems), (verdict, problems))

    def test_human_critical_waiver_is_not_flagged(self):
        # 人类正式豁免关键安全门禁是规则 7 的合法出口，审计不得误报。
        data = clean_ledger()
        self.assertFalse(any("规则 8" in p for p in AUDIT.audit_ledger(data)))

    # ------------------------------------------------ verdict 越词表（伪造状态词）
    def test_off_vocabulary_verdict_is_caught(self):
        data = clean_ledger()
        data["gates"][0]["verdict"] = "APPROVED"
        self.assertTrue(any("不在词表" in p for p in AUDIT.audit_ledger(data)))

    # ------------------------------------------------ 词表被篡改
    def test_vocabulary_drift_is_caught(self):
        data = clean_ledger()
        data["decision_vocabulary"] = ["PASS", "FAIL"]  # 缺四值
        self.assertTrue(any("decision_vocabulary" in p for p in AUDIT.audit_ledger(data)))

    # ------------------------------------------------ 缺本轮时间戳
    def test_missing_generated_at_is_caught(self):
        data = clean_ledger()
        del data["generated_at"]
        self.assertTrue(any("generated_at" in p for p in AUDIT.audit_ledger(data)))

    # ------------------------------------------------ 空 / 缺失 / 畸形台账（main 层）
    def _run_main(self, payload: str | None) -> int:
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "fv-gate.json"
            if payload is not None:
                path.write_text(payload, encoding="utf-8")
            return AUDIT.main(["--ledger", str(path)])

    def test_empty_ledger_file_is_red(self):
        self.assertEqual(self._run_main("   "), 1)

    def test_missing_ledger_file_is_red(self):
        self.assertEqual(self._run_main(None), 1)

    def test_malformed_json_is_red(self):
        self.assertEqual(self._run_main("{not json"), 1)

    def test_main_green_stamps_commit(self):
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "fv-gate.json"
            path.write_text(json.dumps(clean_ledger()), encoding="utf-8")
            self.assertEqual(AUDIT.main(["--ledger", str(path)]), 0)
            stamped = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(stamped["audit_result"], "CLEAN")
            self.assertTrue(stamped.get("audit_commit_id"))

    def test_main_red_on_masked_verdict(self):
        data = clean_ledger()
        data["gates"][1]["verdict"] = "PASS"
        self.assertEqual(self._run_main(json.dumps(data)), 1)


if __name__ == "__main__":
    unittest.main()
