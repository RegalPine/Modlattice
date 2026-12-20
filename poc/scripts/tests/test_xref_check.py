"""B02：治理负例必须诊断失败，不能崩溃或覆盖重复编号。"""
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).parents[1] / "xref-check.py"
SECTIONS = ["Context", "Decision Drivers", "Considered Options", "Decision", "Rationale",
            "Consequences", "Risks", "Validation Evidence", "Related Documents",
            "Supersedes / Superseded By"]


class XrefTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for path in ["docs/adr", "docs/specs/17-ARCH-架构细化", "poc/reports",
                     "poc/fixture/tests", "modlattice/docs/adr", "modlattice/docs/implementation"]:
            (self.root / path).mkdir(parents=True)
        self.adr = self.root / "docs/adr/MLT-ADR-001-test.md"
        self.adr.write_text(self.adr_text())
        self.index = self.root / "docs/adr/index.md"
        self.index.write_text("| MLT-ADR-001 | 测试 | PROPOSED | POC-01 | - | - | - | - |\n"
                              "记录：`MLT-ADR-001-test.md`\n")
        (self.root / "docs/specs/17-ARCH-架构细化/MLT-ARCH-015-test.md").write_text(
            "### 4.4 编号\n| MLT-ADR-001 | 测试 |\n### 4.5 台账\n")
        report_names = []
        results = []
        for number in range(1, 7):
            name = f"poc0{number}-fixture.md"
            report_names.append(name)
            status = "已结论" if number <= 3 else "待验证"
            (self.root / "poc/reports" / name).write_text(
                f"---\npoc: POC-0{number}\n结论状态: {status}\n关联规范:\n关联 ADR:\n"
                "crate: poc/fixture\n测试: poc/fixture/tests\ncommit: 待回填\n---\n"
                "## 已知限制\n测试夹具\n## 后续验证计划\n测试夹具\n")
            results.append(f"| POC-0{number} | {status} | {name} | - |")
        (self.root / "poc/reports/README.md").write_text("\n".join(report_names))
        (self.root / "poc/POC-RESULTS.md").write_text("\n".join(results))
        risks = [f"| R-{n:03d} | 夹具 |" for n in range(1, 11)]
        risks += [f"| R-{n} | 夹具 |" for n in range(1, 12)]
        (self.root / "docs/adr/RISK-LEDGER.md").write_text("\n".join(risks))

    def adr_text(self, status="PROPOSED", historical=None):
        text = f"# MLT-ADR-001：测试\n| ADR ID | MLT-ADR-001 |\n| Status | {status} |\n"
        if historical:
            text += f"| 历史 PoC 状态 | {historical} |\n"
        text += "关联 POC-01\n"
        for section in SECTIONS:
            body = "测试夹具。"
            if section == "Consequences":
                body = "**可逆性**：可逆。"
            if section == "Validation Evidence":
                body = "`poc/reports/poc01-fixture.md`"
            text += f"## {section}\n{body}\n"
        return text

    def run_check(self):
        result = subprocess.run([sys.executable, str(SCRIPT), "--repo", str(self.root)],
                                capture_output=True, text=True)
        self.assertNotIn("Traceback", result.stderr)
        return result.returncode, result.stdout + result.stderr

    def test_valid_fixture_passes_all_existing_checks(self):
        self.assertEqual(self.run_check()[0], 0)

    def test_missing_section_is_a_diagnostic_not_an_index_error(self):
        self.adr.write_text(self.adr_text().replace("## Validation Evidence", "## 缺失章节"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("Validation Evidence 缺失或重复", output)

    def test_duplicate_ids_across_directories_cannot_overwrite(self):
        (self.root / "modlattice/docs/adr/MLT-ADR-001-other.md").write_text(self.adr_text())
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("重复 ADR 编号 MLT-ADR-001", output)

    def test_duplicate_registry_row_is_rejected(self):
        self.index.write_text(self.index.read_text() + "| MLT-ADR-001 | 重复 | PROPOSED |\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("重复登记 MLT-ADR-001", output)

    def test_invalid_evidence_path_is_rejected(self):
        self.adr.write_text(self.adr_text().replace("poc/reports/poc01-fixture.md", "modlattice/docs/implementation/missing.md"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("Validation Evidence 路径不可解析", output)

    def test_later_acceptance_requires_independent_implementation_evidence(self):
        self.adr.write_text(self.adr_text("ACCEPTED", "DEFERRED"))
        self.index.write_text(self.index.read_text().replace("PROPOSED", "ACCEPTED"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("后续 ACCEPTED 缺独立实施报告", output)
        report = self.root / "modlattice/docs/implementation/F1-evidence.md"
        report.write_text("execution_id: EXEC-fixture\ntest_status: PASSED\n")
        self.adr.write_text(self.adr.read_text() + "\n## Implementation Evidence\n"
                            "`modlattice/docs/implementation/F1-evidence.md`\n")
        source = self.root / "poc/reports/poc04-fixture.md"
        source.write_text(source.read_text().replace("关联 ADR:", "关联 ADR: MLT-ADR-001（DEFERRED）"))
        results = self.root / "poc/POC-RESULTS.md"
        results.write_text(results.read_text().replace("poc04-fixture.md | -", "poc04-fixture.md | ADR-001"))
        code, output = self.run_check()
        self.assertEqual(code, 0, output)

    def test_same_count_with_different_catalog_id_is_rejected(self):
        catalog = next((self.root / "docs/specs/17-ARCH-架构细化").glob("*.md"))
        catalog.write_text(catalog.read_text().replace("MLT-ADR-001", "MLT-ADR-002"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("编号集合与 ARCH-015 §4.4 不一致", output)

    def test_duplicate_catalog_id_is_rejected(self):
        catalog = next((self.root / "docs/specs/17-ARCH-架构细化").glob("*.md"))
        catalog.write_text(catalog.read_text().replace("### 4.5", "| MLT-ADR-001 | 重复 |\n### 4.5"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("重复编号登记", output)

    def test_duplicate_template_section_is_rejected(self):
        self.adr.write_text(self.adr_text() + "\n## Context\n重复\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("Context 缺失或重复（2）", output)

    def test_empty_independent_implementation_report_is_rejected(self):
        self.adr.write_text(self.adr_text("ACCEPTED", "PROPOSED") +
                            "\n## Implementation Evidence\n`modlattice/docs/implementation/empty.md`\n")
        self.index.write_text(self.index.read_text().replace("PROPOSED", "ACCEPTED"))
        (self.root / "modlattice/docs/implementation/empty.md").write_text(" \n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("Implementation Evidence 报告为空", output)

    def test_registry_implementation_path_is_checked(self):
        self.index.write_text(self.index.read_text().replace("| - | - | - | - |",
                              "| - | - | modlattice/docs/implementation/missing.md | - |"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("证据位置不可解析", output)

    def test_invalid_existing_supplement_parent_is_rejected(self):
        self.adr.write_text(self.adr_text().replace("| Status | PROPOSED |", "| Status | UNKNOWN |"))
        (self.root / "modlattice/docs/adr/MLT-ADR-001-supplement.md").write_text(
            "| 登记角色 | IMPLEMENTATION_SUPPLEMENT |\n| 所属 ADR | MLT-ADR-001 |\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("实施补充缺有效主记录或根台账登记", output)

    def test_valid_registered_supplement_does_not_duplicate_primary(self):
        (self.root / "modlattice/docs/adr/MLT-ADR-001-supplement.md").write_text(
            "| 登记角色 | IMPLEMENTATION_SUPPLEMENT |\n| 所属 ADR | MLT-ADR-001 |\n")
        code, output = self.run_check()
        self.assertEqual(code, 0, output)

    def test_unregistered_supplement_parent_is_rejected(self):
        (self.root / "modlattice/docs/adr/MLT-ADR-006-supplement.md").write_text(
            "| 登记角色 | IMPLEMENTATION_SUPPLEMENT |\n| 所属 ADR | MLT-ADR-006 |\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("实施补充缺有效主记录", output)


if __name__ == "__main__":
    unittest.main()
