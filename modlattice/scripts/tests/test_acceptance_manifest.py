"""B12-T3：验收清单必须能把「必需 job／资产缺失」真的判成 BLOCKED／FAILED。

这里的关键不是「脚本能跑」，而是**它不会因为没跑就返回通过**。因此每个用例都注入一份
不完整的现场（缺记录、缺文件、内容缺字段），断言判定与退出码随之变红。
"""
import importlib.util
import json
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


def verdict_for(manifest, steps, files):
    report = MODULE.build_report(
        manifest,
        MODULE.evaluate_jobs(manifest["jobs"], MODULE.parse_steps(steps)),
        MODULE.evaluate_assets(manifest["assets"], lambda path: files.get(path)),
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
        self.assertTrue(legacy, "早期未绑定清单不应为空，否则应改判 declared")
        for asset_id in legacy:
            asset = next(a for a in MANIFEST["assets"] if a["id"] == asset_id)
            text = (MODULE.ROOT / asset["path"]).read_text(encoding="utf-8")
            if all(token in text for token in MODULE.BINDING_TOKENS):
                self.fail(f"{asset_id} 已具备执行绑定，仍标 legacy-unbound 是在低估自己的证据")

    def test_with_nothing_recorded_acceptance_is_blocked_not_green(self):
        """门禁一步没跑、一份资产没读到时，判定必须是 BLOCKED（退出码 2），绝不能是 PASSED。"""
        _, _, report = verdict_for(MANIFEST, "", {})
        self.assertEqual(report["verdict"], MODULE.BLOCKED)
        self.assertEqual(report["exit_code"], 2)
        self.assertTrue(any("remote-ci" in item for item in report["open_items"]),
                        "无 git remote 必须出现在阻塞清单里")

    def test_manifest_covers_the_six_documented_gate_steps(self):
        recorded = {job["step"] for job in MANIFEST["jobs"]}
        for step in ("fmt", "clippy-core", "test-workspace", "check", "doc", "deps"):
            self.assertIn(step, recorded, f"核心门禁第 {step} 步不在必需 job 清单里")


if __name__ == "__main__":
    unittest.main()
