"""证据路径可复现核查的自校验（把 MDP0 §11 的方法学结论从散文变成门禁判定）。

锁三件事：

1. **抽取口径**：哪些反引号 token 算「声称存在的路径」，哪些是缩写／通配／参数式提及；
   `:行号`、`@commit` 后缀必须剥掉，crate 内相对写法与省略扩展名的模块名必须能解析。
2. **豁免必须可审**：非法 category、reason 过短、非 gitignored 类缺 `verified_by`、
   `verified_by` 自身解析不到、标 gitignored 却被 `git check-ignore` 否认、条目失效 —— 全部报错。
3. **跑在真仓库上**：当前 HEAD 的 tracked 证据文档必须判 0（该文件本身就在 check.sh 的
   `scripts/tests 自测` 步里被真跑，不是旁路日志）。
"""
from __future__ import annotations

import importlib.util
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location(
    "evidence_paths_check", Path(__file__).parents[1] / "evidence-paths-check.py"
)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)

REPO_ROOT = Path(__file__).resolve().parents[3]
LEDGER = Path(__file__).parents[1] / "evidence-paths-exemptions.json"

FILES = [
    "modlattice/examples/taskflow/src/e2e/phase4_generation.rs",
    "modlattice/examples/taskflow/prototype/templates/tests/functional_test.rs.j2",
    "modlattice/docs/implementation/B12-evidence.md",
    "modlattice/crates/modlattice-kernel/src/scoped.rs",
    "docs/fv/MLT-FV-001.md",
    ".gitignore",
]
DIRS = MODULE.tracked_dirs(FILES)


def entry(path: str, category: str = "generated-project-output",
          reason: str = "生成工程内的产物路径，随工程生成、不入库", **extra) -> dict:
    payload = {"doc": "modlattice/docs/implementation/B12-evidence.md", "path": path,
               "category": category, "reason": reason}
    if category != "gitignored-artifact":
        payload["verified_by"] = ["modlattice/examples/taskflow/prototype/templates/tests/functional_test.rs.j2"]
    payload.update(extra)
    return payload


class ExtractTests(unittest.TestCase):
    def test_line_and_commit_suffixes_are_stripped(self):
        tokens = MODULE.path_tokens("见 `src/e2e/incremental.rs:231-250` 与 `docs/gate/fv-z3.json@fd44539`。")
        self.assertEqual([leaf for _, _, leaf in tokens],
                         ["src/e2e/incremental.rs", "docs/gate/fv-z3.json"])

    def test_non_literal_mentions_are_not_claims(self):
        text = ("`poc/reports/poc07~poc10`、`docs/model/MLT-MODEL-IMPL-02…`、`docs/fv/*.md`、"
                "`crates/modlattice-{a,b}/src`、`MODLATTICE_GATE_REMOTE_CI=1`、`bash scripts/check.sh`、"
                "`见下（B12 节）`")
        self.assertEqual(MODULE.path_tokens(text), [])

    def test_bare_words_and_env_names_are_not_paths(self):
        self.assertEqual(MODULE.path_tokens("`scripts` 与 `$HOME/docs/x.rs` 与 `target/debug`"), [])

    def test_only_anchored_prefixes_count(self):
        self.assertEqual(MODULE.path_tokens("`node_modules/.bin/tsc`"), [])


class ResolveTests(unittest.TestCase):
    def test_exact_and_crate_relative_suffix_match(self):
        self.assertEqual(MODULE.resolve("modlattice/docs/implementation/B12-evidence.md", FILES, DIRS),
                         "modlattice/docs/implementation/B12-evidence.md")
        self.assertEqual(MODULE.resolve("src/e2e/phase4_generation.rs", FILES, DIRS),
                         "modlattice/examples/taskflow/src/e2e/phase4_generation.rs")

    def test_module_mention_without_extension_resolves(self):
        self.assertEqual(MODULE.resolve("src/scoped", FILES, DIRS),
                         "modlattice/crates/modlattice-kernel/src/scoped.rs")

    def test_directory_mention_resolves(self):
        self.assertEqual(MODULE.resolve("docs/fv", FILES, DIRS), "docs/fv/")

    def test_dangling_path_returns_none(self):
        self.assertIsNone(MODULE.resolve("tests/tri_contract_consistency.rs", FILES, DIRS))


class EvaluateTests(unittest.TestCase):
    def documents(self, text: str) -> list[tuple[str, str]]:
        return [("modlattice/docs/implementation/B12-evidence.md", text)]

    def test_unexempted_dangling_path_is_a_violation(self):
        violations, problems, stats = MODULE.evaluate(
            self.documents("现场见 `tests/tag_incremental.rs`。"), FILES, DIRS, {}, lambda leaf: None)
        self.assertEqual([v.split(" → ")[1] for v in violations], ["tests/tag_incremental.rs"])
        self.assertEqual(problems, [])
        self.assertEqual(stats, {"docs": 1, "tokens": 1, "exempted": 0})

    def test_resolvable_path_needs_no_exemption(self):
        violations, problems, stats = MODULE.evaluate(
            self.documents("入口在 `scripts/check.sh`。"), FILES + ["modlattice/scripts/check.sh"],
            MODULE.tracked_dirs(FILES + ["modlattice/scripts/check.sh"]), {}, lambda leaf: None)
        self.assertEqual((violations, problems, stats["exempted"]), ([], [], 0))

    def test_valid_exemption_clears_the_violation(self):
        violations, problems, stats = MODULE.evaluate(
            self.documents("产物 `tests/tag_incremental.rs` 不入库。"), FILES, DIRS,
            {("modlattice/docs/implementation/B12-evidence.md", "tests/tag_incremental.rs"): entry("tests/tag_incremental.rs")},
            lambda leaf: None)
        self.assertEqual((violations, problems), ([], []))
        self.assertEqual(stats["exempted"], 1)

    def test_exemption_pointing_at_unresolvable_evidence_is_rejected(self):
        _, problems, _ = MODULE.evaluate(
            self.documents("产物 `tests/tag_incremental.rs` 不入库。"), FILES, DIRS,
            {("modlattice/docs/implementation/B12-evidence.md", "tests/tag_incremental.rs"):
                 entry("tests/tag_incremental.rs", verified_by=["modlattice/nope/gone.rs"])},
            lambda leaf: None)
        self.assertEqual(len(problems), 1)
        self.assertIn("verified_by 自身解析不到", problems[0])

    def test_gitignored_claim_must_be_proved_by_git(self):
        key = ("modlattice/docs/implementation/B12-evidence.md", "modlattice/target/gate/bench.json")
        ledger = {key: entry("modlattice/target/gate/bench.json", category="gitignored-artifact",
                             reason="运行期产物目录被 gitignore，句中不作为可核对证据路径")}
        _, problems, _ = MODULE.evaluate(
            self.documents("见 `modlattice/target/gate/bench.json`。"), FILES, DIRS, ledger, lambda leaf: None)
        self.assertIn("git check-ignore 不认", problems[0])
        _, problems, _ = MODULE.evaluate(
            self.documents("见 `modlattice/target/gate/bench.json`。"), FILES, DIRS, ledger,
            lambda leaf: leaf)
        self.assertEqual(problems, [])

    def test_stale_exemption_must_be_pruned(self):
        ledger = {("modlattice/docs/implementation/B12-evidence.md", "tests/gone.rs"): entry("tests/gone.rs")}
        _, problems, _ = MODULE.evaluate(self.documents("没有这条路径了。"), FILES, DIRS, ledger, lambda leaf: None)
        self.assertIn("失效豁免", problems[0])


class GitIgnoredProofTests(unittest.TestCase):
    """锁住首轮实测抓到的真缺陷：目录专用 gitignore 模式对「尚不存在的目录」不命中。"""

    def make_repo(self, tmp: str, ignore: str) -> Path:
        root = Path(tmp)
        subprocess.run(["git", "init", "-q"], cwd=root, check=True)
        (root / ".gitignore").write_text(ignore + "\n", encoding="utf-8")
        return root

    def test_dir_only_pattern_proves_even_when_directory_absent(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.make_repo(tmp, "/build/")
            self.assertFalse((root / "build").exists())
            self.assertEqual(MODULE.git_ignored(root, "build"), "build")

    def test_unignored_path_is_not_proved(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = self.make_repo(tmp, "/build/")
            self.assertIsNone(MODULE.git_ignored(root, "src"))


class LedgerSchemaTests(unittest.TestCase):
    def test_ledger_exists_and_every_entry_is_auditable(self):
        self.assertTrue(LEDGER.is_file(), "豁免台账必须 tracked，否则等于没有豁免")
        entries, problems = MODULE.load_exemptions(LEDGER)
        self.assertEqual(problems, [], f"豁免台账自身不合规：{problems}")
        self.assertTrue(entries, "台账为空却声称有豁免不合理")
        for item in entries:
            self.assertIn(item["category"], MODULE.CATEGORIES)
            self.assertGreaterEqual(len(item["reason"].strip()), MODULE.MIN_REASON)

    def test_every_verified_by_is_resolvable_in_the_real_tree(self):
        files = MODULE.tracked_files(REPO_ROOT)
        dirs = MODULE.tracked_dirs(files)
        entries, _ = MODULE.load_exemptions(LEDGER)
        for item in entries:
            if item["category"] == "gitignored-artifact":
                continue
            for verified in item.get("verified_by") or []:
                self.assertIsNotNone(
                    MODULE.resolve(verified, files, dirs),
                    f"{item['doc']} :: {item['path']} 的豁免证据不可解析 → {verified}")

    def test_missing_ledger_is_not_silently_treated_as_no_exemptions(self):
        with tempfile.TemporaryDirectory() as tmp:
            entries, problems = MODULE.load_exemptions(Path(tmp) / "absent.json")
        self.assertEqual(entries, [])
        self.assertEqual(len(problems), 1)
        self.assertIn("豁免台账缺失", problems[0])


class RealRepoTests(unittest.TestCase):
    def test_current_head_evidence_docs_pass_the_check(self):
        """真跑判定器本身：当前 HEAD 的 tracked 证据文档必须干净检出可复现。"""
        git = subprocess.run(["git", "-C", str(REPO_ROOT), "rev-parse", "--git-dir"],
                             capture_output=True, text=True)
        if git.returncode != 0:  # 无 git 元数据的打包树里跳过，与 xref-check 同一前提
            self.skipTest("无 git 仓库元数据")
        code, violations, problems, stats = MODULE.check(REPO_ROOT, LEDGER)
        self.assertEqual(code, 0, f"违规 {violations} 台账问题 {problems}")
        self.assertGreater(stats["docs"], 50)
        self.assertGreater(stats["tokens"], 500)
        json.loads(LEDGER.read_text(encoding="utf-8"))  # 台账必须是合法 JSON（供 CI 端解析）


if __name__ == "__main__":
    unittest.main()
