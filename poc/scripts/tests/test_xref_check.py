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

    # -------------------------------------------------- FVP0-09: docs/fv 纳入
    def make_fv_repo(self):
        """最小合法 docs/fv 夹具：两份规范 + 一份含可解析 § 引用的计划。"""
        fv = self.root / "docs/fv"
        fv.mkdir(parents=True)
        plans = self.root / "docs/plans"
        plans.mkdir(parents=True)
        (fv / "MLT-FV-001：测试规范.md").write_text(
            "# MLT-FV-001\n| 规范编号 | MLT-FV-001 |\n## 7. 引擎\n### 7.3 门禁\n")
        (fv / "MLT-FV-002：第二规范.md").write_text(
            "# MLT-FV-002\n| 文档编号 | MLT-FV-002 |\n## 4. 语义\n")
        (plans / "plan.md").write_text("引用 MLT-FV-001 §7.3 与 FV-002 §4 均存在。\n")
        return fv, plans

    def test_fv_checks_are_skipped_when_no_fv_dir(self):
        # 无 docs/fv 时 FV 段整体静默 skip：即便计划里写了不存在的 FV 引用也不应报错。
        (self.root / "docs/plans").mkdir(parents=True)
        (self.root / "docs/plans/plan.md").write_text("引用 MLT-FV-999 §1 与 MLT-FV-001 §7.3。\n")
        self.assertEqual(self.run_check()[0], 0)

    def test_valid_fv_fixture_passes(self):
        self.make_fv_repo()
        code, output = self.run_check()
        self.assertEqual(code, 0, output)

    def test_fv_broken_section_ref_is_red_without_traceback(self):
        # 变异用例：把合法 § 引用改指不存在章节 → 必红（脚本不崩溃由 run_check 断言）。
        self.make_fv_repo()
        plan = self.root / "docs/plans/plan.md"
        plan.write_text(plan.read_text().replace("MLT-FV-001 §7.3", "MLT-FV-001 §7.99"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("MLT-FV-001 §7.99 章节不存在", output)

    def test_fv_duplicate_doc_id_is_red(self):
        fv, _ = self.make_fv_repo()
        (fv / "MLT-FV-001：副本.md").write_text("# 重复编号\n## 1\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("FV 文档编号 MLT-FV-001", output)

    def test_fv_metadata_mismatch_is_red(self):
        fv, _ = self.make_fv_repo()
        (fv / "MLT-FV-003：元数据不符.md").write_text(
            "# MLT-FV-003\n| 规范编号 | MLT-FV-009 |\n## 1\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("元数据编号 MLT-FV-009 与文件名 MLT-FV-003 不一致", output)

    def test_fv_duplicate_adr_fv_number_is_red(self):
        fv, _ = self.make_fv_repo()
        (fv / "MLT-FV-004：甲.md").write_text("# 甲\n| 规范编号 | MLT-FV-004 |\n## 1\n### ADR-FV-777：甲决策\n")
        (fv / "MLT-FV-005：乙.md").write_text("# 乙\n| 规范编号 | MLT-FV-005 |\n## 1\n### ADR-FV-777：乙决策\n")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("ADR-FV-777", output)

    # -------------------------------------------------- FVP1-05: 门禁解锁
    def add_probe_report(self, number, status="已结论"):
        """向 tmp 夹具追加一份 poc{NN} 报告 + POC-RESULTS 行 + README 索引，保持三向一致。"""
        name = f"poc{number:02d}-probe.md"
        (self.root / "poc/reports" / name).write_text(
            f"---\npoc: POC-{number:02d}\n结论状态: {status}\n关联规范:\n关联 ADR:\n"
            "crate: poc/fixture\n测试: poc/fixture/tests\ncommit: 待回填\n---\n"
            "## 已知限制\n探针夹具\n## 后续验证计划\nFV-P4 接线\n")
        results = self.root / "poc/POC-RESULTS.md"
        results.write_text(results.read_text() + f"\n| POC-{number:02d} | {status} | {name} | 无 |")
        readme = self.root / "poc/reports/README.md"
        readme.write_text(readme.read_text() + f"\n{name}")
        return name

    def test_poc10_two_digit_is_scanned_and_counted(self):
        # 双位数回归锁：POC-10 报告必须被扫描并纳入集合校验；未修 :207/:253/:414 则会被静默跳过（假绿）。
        for number in (7, 8, 9, 10):
            self.add_probe_report(number)
        code, output = self.run_check()
        self.assertEqual(code, 0, output)

    def test_preresearch_poc04_must_stay_pending(self):
        # 放宽限定在 4<=n<=6：POC-04 仍须「待验证」，误置「已结论」必红（证明未越界放开 POC-04~06）。
        src = self.root / "poc/reports/poc04-fixture.md"
        src.write_text(src.read_text().replace("结论状态: 待验证", "结论状态: 已结论"))
        results = self.root / "poc/POC-RESULTS.md"
        results.write_text(results.read_text().replace("| POC-04 | 待验证", "| POC-04 | 已结论"))
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("预研项应为「待验证」", output)

    def test_set_equality_orphan_row_turns_red(self):
        # 集合相等变异必红（§12 道闸③）：POC-RESULTS 多一行无对应报告 → 有行无报告。
        results = self.root / "poc/POC-RESULTS.md"
        results.write_text(results.read_text() + "\n| POC-07 | 已结论 | poc07-nonexistent.md | 无 |")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("有行无报告", output)

    def test_orphan_report_turns_red(self):
        # 集合相等变异必红（反向）：报告存在但 POC-RESULTS 无对应行 → 有报告无行。
        name = "poc07-probe.md"
        (self.root / "poc/reports" / name).write_text(
            "---\npoc: POC-07\n结论状态: 已结论\n关联规范:\n关联 ADR:\n"
            "crate: poc/fixture\n测试: poc/fixture/tests\ncommit: 待回填\n---\n"
            "## 已知限制\n探针夹具\n## 后续验证计划\nFV-P4 接线\n")
        readme = self.root / "poc/reports/README.md"
        readme.write_text(readme.read_text() + f"\n{name}")
        code, output = self.run_check()
        self.assertNotEqual(code, 0)
        self.assertIn("有报告无行", output)


if __name__ == "__main__":
    unittest.main()
