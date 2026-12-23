"""B12-T3：验收清单必须能把「必需 job／资产缺失」真的判成 BLOCKED／FAILED。

这里的关键不是「脚本能跑」，而是**它不会因为没跑就返回通过**。因此每个用例都注入一份
不完整的现场（缺记录、缺文件、内容缺字段），断言判定与退出码随之变红。
"""
import contextlib
import importlib.util
import io
import json
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "acceptance_manifest", Path(__file__).parents[1] / "acceptance-manifest.py"
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

MANIFEST = json.loads((Path(__file__).parents[1] / "acceptance-manifest.json").read_text(encoding="utf-8"))

ONE_JOB = {"jobs": [{"id": "test-workspace", "step": "test-workspace", "required": True}], "assets": []}
ONE_ASSET = {
    "jobs": [],
    "assets": [{"id": "ci-evidence", "path": "docs/implementation/CI-evidence.md",
                "min_bytes": 10, "binding": "declared", "required": True}],
}
BOUND = "- execution_id：`EXEC-x`\n- commit_id：`abc1234`\n" + "内容" * 20
BOUND_LESS_COMMIT = "- execution_id：`EXEC-x`\n" + "内容" * 20


def verdict_for(manifest, steps, files, ledger=None):
    report = MODULE.build_report(
        manifest,
        MODULE.evaluate_jobs(manifest["jobs"], MODULE.parse_steps(steps)),
        MODULE.evaluate_assets(manifest["assets"], lambda path: files.get(path), ledger),
    )
    return report["verdict"], report["exit_code"], report


class JobEvidenceTests(unittest.TestCase):
    def test_job_without_record_is_not_recorded_and_blocks_acceptance(self):
        verdict, code, report = verdict_for(ONE_JOB, "", {})
        self.assertEqual(verdict, MODULE.BLOCKED)
        self.assertEqual(code, 2)
        self.assertEqual(report["jobs"][0]["status"], MODULE.NOT_RECORDED)

    def test_recorded_failure_is_failed_not_blocked(self):
        verdict, code, _ = verdict_for(ONE_JOB, "test-workspace\tFAILED\t退出码 101\n", {})
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))

    def test_environment_blocked_record_never_counts_as_pass(self):
        verdict, code, report = verdict_for(ONE_JOB, "test-workspace\tBLOCKED\t缺 webkit2gtk\n", {})
        self.assertEqual((verdict, code), (MODULE.BLOCKED, 2))
        self.assertIn("webkit2gtk", report["jobs"][0]["reason"])

    def test_gate_explicitly_saying_not_executed_is_not_passed(self):
        _, _, report = verdict_for(ONE_JOB, "test-workspace\tNOT_EXECUTED\t需图形会话\n", {})
        self.assertEqual(report["jobs"][0]["status"], MODULE.BLOCKED)
        self.assertIn("图形会话", report["jobs"][0]["reason"])

    def test_external_job_is_blocked_with_reason_when_unrecorded(self):
        manifest = {"jobs": [{"id": "remote-ci", "required": True, "external": True, "note": "无 git remote"}],
                    "assets": []}
        verdict, _, report = verdict_for(manifest, "", {})
        self.assertEqual(verdict, MODULE.BLOCKED)
        self.assertTrue(report["open_items"])
        self.assertIn("外部阻塞", report["jobs"][0]["reason"])

    def test_external_job_with_real_passed_record_can_turn_acceptance_green(self):
        """正例（MLT-ADR-031）：补了真记录器后 PASSED 必须「可达」，否则变更单白做。

        这条与上一条是一对：未记录 ⇒ BLOCKED，有真实 PASSED 记录 ⇒ 该 job 计入通过且不再
        出现在阻塞清单。它钉住的是「记录器有合法入口」，不是「入口可以本机乱点」（后者由
        `test_gate_recorders.py` 在 bash 层卡）。
        """
        manifest = {"jobs": [{"id": "remote-ci", "required": True, "external": True, "note": "远端 CI"}],
                    "assets": []}
        steps = "remote-ci\tPASSED\t远端 CI 真实运行：run=12 repo=owner/repo head=01234567\n"
        verdict, code, report = verdict_for(manifest, steps, {})
        self.assertEqual((verdict, code), (MODULE.PASSED, 0))
        self.assertEqual(report["jobs"][0]["status"], MODULE.PASSED)
        self.assertEqual(report["open_items"], [])

    def test_single_host_passed_does_not_verify_the_whole_matrix(self):
        """负例（反「scoped/PASSED 即全平台 VERIFIED」）：一个宿主绿不能替另一个宿主说话。"""
        manifest = {"jobs": [
            {"id": "linux-sandbox", "required": True, "external": True, "note": "需 Linux"},
            {"id": "tauri-native-window", "required": True, "external": True, "note": "需图形会话"},
        ], "assets": []}
        steps = "linux-sandbox\tPASSED\tbwrap 真隔离用例退出码 0\n"
        verdict, code, report = verdict_for(manifest, steps, {})
        self.assertEqual((verdict, code), (MODULE.BLOCKED, 2))
        statuses = {item["id"]: item["status"] for item in report["jobs"]}
        self.assertEqual(statuses["linux-sandbox"], MODULE.PASSED)
        # external job 未记录按 BLOCKED（带外部阻塞理由），不同于普通 job 的 NOT_RECORDED；
        # 两者都不算通过，本例要钉的是「已绿一个平台不得把未跑的平台抹出清单」。
        self.assertEqual(statuses["tauri-native-window"], MODULE.BLOCKED)
        self.assertTrue(any("tauri-native-window" in item for item in report["open_items"]),
                        "已绿一个平台不得把未跑的平台从不通过清单里抹掉")

    def test_malformed_and_blank_step_lines_are_ignored_not_guessed(self):
        steps = MODULE.parse_steps("\n\n# 注释\nonly-one-column\nfmt\tPASSED\tok\n")
        self.assertEqual(set(steps), {"fmt"})

    def test_repeated_record_takes_the_latest(self):
        steps = MODULE.parse_steps("fmt\tFAILED\t旧一轮\nfmt\tPASSED\t重跑后\n")
        self.assertEqual(steps["fmt"]["status"], "PASSED")


class AssetEvidenceTests(unittest.TestCase):
    def test_missing_required_asset_is_not_silently_passed(self):
        verdict, code, report = verdict_for(ONE_ASSET, "", {})
        self.assertEqual(report["assets"][0]["status"], MODULE.MISSING)
        self.assertEqual((verdict, code), (MODULE.BLOCKED, 2))

    def test_declared_binding_without_identity_fields_fails(self):
        verdict, code, _ = verdict_for(ONE_ASSET, "", {"docs/implementation/CI-evidence.md": BOUND_LESS_COMMIT})
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))

    def test_skeleton_document_is_caught_by_min_bytes(self):
        manifest = {"jobs": [], "assets": [{"id": "thin", "path": "a.md", "min_bytes": 5000, "required": True}]}
        verdict, code, _ = verdict_for(manifest, "", {"a.md": "很短"})
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))

    def test_missing_declared_content_is_failed(self):
        manifest = {"jobs": [], "assets": [{"id": "gp", "path": "a.rs", "must_contain": ["GP-E18"], "required": True}]}
        verdict, code, report = verdict_for(manifest, "", {"a.rs": "GP-E01"})
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))
        self.assertIn("GP-E18", report["assets"][0]["reason"])

    def test_legacy_unbound_keeps_blocked_but_is_not_a_failure(self):
        manifest = {"jobs": [], "assets": [{"id": "old", "path": "a.md", "binding": "legacy-unbound",
                                           "min_bytes": 10, "required": True}]}
        verdict, code, report = verdict_for(manifest, "", {"a.md": "早期文档没有执行身份" * 10})
        self.assertEqual(report["assets"][0]["status"], MODULE.OPEN_LEGACY)
        self.assertEqual((verdict, code), (MODULE.BLOCKED, 2))

    def test_legacy_unbound_upgrades_once_it_is_bound(self):
        manifest = {"jobs": [], "assets": [{"id": "old", "path": "a.md", "binding": "legacy-unbound",
                                           "min_bytes": 10, "required": True}]}
        _, _, report = verdict_for(manifest, "", {"a.md": BOUND})
        self.assertEqual(report["assets"][0]["status"], MODULE.PASSED)

    def test_optional_items_do_not_change_the_verdict(self):
        manifest = {"jobs": [], "assets": [{"id": "extra", "path": "nope.md", "required": False}]}
        verdict, code, _ = verdict_for(manifest, "", {})
        self.assertEqual((verdict, code), (MODULE.PASSED, 0))


EXEMPT_ASSET = {"jobs": [], "assets": [{"id": "p4", "path": "p4.md", "required": True,
                                        "binding": "archived-exempt", "exempt_id": "B12-T3b-EX-1",
                                        "min_bytes": 10}]}
EXEMPT_DOC = "P4 实施证据：已按 `B12-T3b-EX-1` 归档豁免登记。" * 3


class ArchivedExemptTests(unittest.TestCase):
    """归档豁免必须是「文档里有标记＋台账里有编号」，否则自宣布豁免就能清空缺口。"""

    def test_document_without_marker_is_failed(self):
        verdict, code, report = verdict_for(EXEMPT_ASSET, "", {"p4.md": "没有任何豁免字样" * 5},
                                            ledger="B12-T3b-EX-1")
        self.assertEqual(report["assets"][0]["status"], MODULE.FAILED)
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))

    def test_ledger_without_registration_is_failed(self):
        verdict, _, report = verdict_for(EXEMPT_ASSET, "", {"p4.md": EXEMPT_DOC}, ledger="其它条目")
        self.assertEqual(report["assets"][0]["status"], MODULE.FAILED)
        self.assertIn("台账里查不到豁免编号", report["assets"][0]["reason"])

    def test_registered_exemption_is_exempt_not_passed_and_does_not_block(self):
        verdict, code, report = verdict_for(EXEMPT_ASSET, "", {"p4.md": EXEMPT_DOC},
                                           ledger="登记于 B12-T3b-EX-1")
        self.assertEqual(report["assets"][0]["status"], MODULE.EXEMPT)
        self.assertEqual(report["exempted"], ["p4"])
        # 豁免不从完成定义里「算作通过」，也不再把总验收扣在 BLOCKED。
        self.assertNotEqual(report["assets"][0]["status"], MODULE.PASSED)
        self.assertEqual((verdict, code), (MODULE.PASSED, 0))


RUN_FILES = {
    "a.md": "本文复补引用 EXEC-real-1-2。" * 5 + "\n- execution_id\n- commit_id\n",
    "docs/implementation/RUN-LEDGER.md": "| `EXEC-real-1-2` | `aaaaaaa` |\n",
}
REF_ASSET = {"jobs": [], "assets": [{"id": "a", "path": "a.md", "required": True,
                                    "binding": "declared", "execution_ref": "EXEC-real-1-2"}]}


class ExecutionRefTests(unittest.TestCase):
    """复补引用的执行编号必须能在只追加的运行台账里回读。"""

    def test_ref_present_in_both_is_passed(self):
        verdict, code, report = verdict_for(REF_ASSET, "", RUN_FILES)
        self.assertEqual(report["assets"][0]["status"], MODULE.PASSED)
        self.assertEqual((verdict, code), (MODULE.PASSED, 0))

    def test_ref_absent_from_run_ledger_is_failed(self):
        files = dict(RUN_FILES, **{"docs/implementation/RUN-LEDGER.md": "| `EXEC-other-9-9` |\n"})
        verdict, code, report = verdict_for(REF_ASSET, "", files)
        self.assertEqual(report["assets"][0]["status"], MODULE.FAILED)
        self.assertIn("查不到", report["assets"][0]["reason"])
        self.assertEqual((verdict, code), (MODULE.FAILED, 1))

    def test_unreadable_run_ledger_is_failed_not_ignored(self):
        files = {k: v for k, v in RUN_FILES.items() if k != "docs/implementation/RUN-LEDGER.md"}
        _, _, report = verdict_for(REF_ASSET, "", files)
        self.assertEqual(report["assets"][0]["status"], MODULE.FAILED)
        self.assertIn("运行台账不可读", report["assets"][0]["reason"])


class ManifestStructureTests(unittest.TestCase):
    def test_empty_required_sets_are_rejected(self):
        self.assertTrue(MODULE.validate_manifest({"jobs": [], "assets": []}))

    def test_duplicate_ids_and_absolute_paths_are_rejected(self):
        problems = MODULE.validate_manifest({
            "jobs": [{"id": "a"}, {"id": "a"}],
            "assets": [{"id": "x", "path": "/etc/passwd"}, {"id": "y", "path": "../../outside"},
                       {"id": "z", "path": "ok.md", "binding": "maybe"}],
        })
        self.assertTrue(any("重复" in p for p in problems))
        self.assertEqual(sum(1 for p in problems if "相对路径" in p), 2)
        self.assertTrue(any("binding" in p for p in problems))

    def test_archived_exempt_without_id_is_rejected(self):
        problems = MODULE.validate_manifest({
            "jobs": [{"id": "a", "step": "a"}],
            "assets": [{"id": "x", "path": "a.md", "binding": "archived-exempt"}],
        })
        self.assertTrue(any("exempt_id" in p for p in problems), problems)

    def test_unreadable_manifest_is_not_treated_as_empty(self):
        with self.assertRaises(Exception):
            MODULE.load_manifest(Path(__file__).parents[3] / "definitely-missing-manifest.json")


class RealManifestTests(unittest.TestCase):
    """清单一旦与仓库现实脱节就必须变红：路径不存在、声明有绑定却查不到，都在这儿被抓。"""

    def test_real_manifest_is_structurally_valid(self):
        self.assertEqual(MODULE.validate_manifest(MANIFEST), [])

    def test_every_declared_asset_exists_under_repository_root(self):
        missing = [a["id"] for a in MANIFEST["assets"] if not (MODULE.ROOT / a["path"]).is_file()]
        self.assertEqual(missing, [], "清单点名了不存在的证据资产")

    def test_declared_assets_carry_execution_identity(self):
        unbound = []
        for asset in MANIFEST["assets"]:
            if asset.get("binding") != "declared":
                continue
            text = (MODULE.ROOT / asset["path"]).read_text(encoding="utf-8")
            unbound += [f"{asset['id']}: {token}" for token in MODULE.BINDING_TOKENS if token not in text]
        self.assertEqual(unbound, [], "声明已绑定的文档其实查不到执行身份")

    def test_legacy_unbound_list_is_an_explicit_known_gap(self):
        legacy = [a["id"] for a in MANIFEST["assets"] if a.get("binding") == "legacy-unbound"]
        # B12-T3b 已把 18 份早期文档逐个处置（复补或台账豁免），legacy 缺口归零；
        # 再出现该标记说明有人绕过处置把文档退回“已知缺口”，必须同步改台账才允许。
        self.assertEqual(legacy, [], f"仍有未处置的早期文档：{legacy}；重新开口需先回写 RISK-LEDGER.md")
        for asset_id in legacy:
            asset = next(a for a in MANIFEST["assets"] if a["id"] == asset_id)
            text = (MODULE.ROOT / asset["path"]).read_text(encoding="utf-8")
            if all(token in text for token in MODULE.BINDING_TOKENS):
                self.fail(f"{asset_id} 已具备执行绑定，仍标 legacy-unbound 是在低估自己的证据")

    def test_early_documents_are_neither_dropped_nor_self_exempted(self):
        """B12-T3b 的底线：早期文档要么真的复补了可回读的执行身份，要么按台账编号归档豁免。

        把条目从清单里删掉也算作弊，所以这里逐份硬校，并拿只追加的运行台账回读编号。
        """
        ledger_text = (MODULE.ROOT / "docs" / "implementation" / "RUN-LEDGER.md").read_text(encoding="utf-8")
        risk_ledger = (MODULE.ROOT.parent / "docs" / "adr" / "RISK-LEDGER.md").read_text(encoding="utf-8")
        early = [a for a in MANIFEST["assets"] if a.get("early")]
        self.assertEqual(len(early), 18, "早期证据文档数量与台账 B12-T3b 登记不符")
        for asset in early:
            text = (MODULE.ROOT / asset["path"]).read_text(encoding="utf-8")
            binding = asset.get("binding")
            if binding == "archived-exempt":
                self.assertIn(asset["exempt_id"], text, f"{asset['id']} 文档里没有豁免标记")
                self.assertIn(asset["exempt_id"], risk_ledger, f"{asset['id']} 的豁免未入台账")
                continue
            self.assertEqual(binding, "declared", f"{asset['id']} 仍留在 legacy-unbound，复补未完成")
            ref = asset.get("execution_ref")
            self.assertTrue(ref, f"{asset['id']} 标 declared 却没写 execution_ref")
            self.assertIn(ref, ledger_text, f"{asset['id']} 引用的 {ref} 不在运行台账里")
            self.assertIn(ref, text, f"{asset['id']} 正文里查不到 {ref}")

    def test_with_nothing_recorded_acceptance_is_blocked_not_green(self):
        """门禁一步没跑、一份资产没读到时，判定必须是 BLOCKED（退出码 2），绝不能是 PASSED。"""
        _, _, report = verdict_for(MANIFEST, "", {})
        self.assertEqual(report["verdict"], MODULE.BLOCKED)
        self.assertEqual(report["exit_code"], 2)
        self.assertTrue(any("remote-ci" in item for item in report["open_items"]),
                        "无 git remote 必须出现在阻塞清单里")

    def test_manifest_covers_the_documented_gate_steps(self):
        recorded = {job["step"] for job in MANIFEST["jobs"]}
        # FVP3-09 起 fv-contract、FVP5-06 起 fv-gate 相继成为必需步；包含式断言，禁集合相等脆弱耦合。
        for step in ("fmt", "clippy-core", "test-workspace", "check", "doc", "deps", "fv-contract", "fv-gate"):
            self.assertIn(step, recorded, f"核心门禁第 {step} 步不在必需 job 清单里")


class StepsInputTests(unittest.TestCase):
    """`--steps` 是把门禁记录接进总验收的唯一入口：路径读不到必须报错，不能静默当「本轮无记录」。

    实测踩到的陷阱：多 runner 合并终判要把 `--steps` 指到快照文件，一旦名字写错（快照名含 UTC
    时间戳，靠记忆极易错），旧行为是当空记录继续跑——jobs 全变 NOT_RECORDED、assets 仍大片
    PASSED，打印出一份看着成立的计数，而只有最终 verdict 行能看出不对。
    """

    def manifest(self, tmp: Path) -> Path:
        payload = {
            "jobs": [{"id": "fmt", "step": "fmt", "required": True}],
            "assets": [{"id": "ci-evidence", "path": "docs/implementation/CI-evidence.md",
                        "min_bytes": 10, "required": True}],
            "steps_file": "target/gate/definitely-absent-steps.tsv",
        }
        path = tmp / "manifest.json"
        path.write_text(json.dumps(payload, ensure_ascii=False), encoding="utf-8")
        return path

    def run_main(self, argv: list[str]) -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = MODULE.main(argv)
        return code, out.getvalue(), err.getvalue()

    def test_explicit_missing_steps_is_a_usage_error_with_no_tally(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, out, err = self.run_main(
                ["--manifest", str(self.manifest(Path(tmp))), "--steps", str(Path(tmp) / "nope.tsv")])
        self.assertEqual(code, 1)
        self.assertIn("--steps 指定的记录文件读不到", err)
        self.assertNotIn("合计", out, "读不到记录时不得再输出一份可被误读的计数")

    def test_default_steps_absent_is_blocked_not_a_usage_error(self):
        """门禁一步都没跑过（默认路径无文件）仍走「无记录 ⇒ BLOCKED」，本项修复不得改成硬报错。"""
        with tempfile.TemporaryDirectory() as tmp:
            code, _, err = self.run_main(["--manifest", str(self.manifest(Path(tmp)))])
        self.assertEqual(code, 2)
        self.assertNotIn("--steps", err)

    def test_explicit_existing_but_empty_steps_is_no_records_not_usage_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            empty = Path(tmp) / "steps.tsv"
            empty.write_text("", encoding="utf-8")
            code, _, err = self.run_main(
                ["--manifest", str(self.manifest(Path(tmp))), "--steps", str(empty)])
        self.assertEqual(code, 2)
        self.assertNotIn("读不到", err)


if __name__ == "__main__":
    unittest.main()
