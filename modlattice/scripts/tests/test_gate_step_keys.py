"""门禁记录键必须被总验收消费：不落在 manifest job 上的键等于「跑了但不算数」。

动机（主计划阶段 1 · MLT-ADR-031 附带修正）：`check.sh` 曾把 desktop Tauri feature 的单测
记在 `desktop-feature-test` 键上，而 `acceptance-manifest.json` 没有对应 job——`evaluate_jobs`
只按 job→step 映射取值，该结果因此完全不进总验收，`steps.tsv` 里看着多一行绿，实际无人读取。
本测试把「每个记录键都要有 job」变成机器约束，并在 fixture 上自证它真能报红。
"""
import json
import re
from pathlib import Path
import unittest

SCRIPTS = Path(__file__).parents[1]
CHECK_SH = SCRIPTS / "check.sh"
MANIFEST = SCRIPTS / "acceptance-manifest.json"

# 记录键的两种来源：`run_step <key> …` 与 `record <key> <status> …`（后者常出现在
# `PASSED) record …` 这种同一行分支里，故不能只锚定行首）。注释行不参与提取。
KEY_RE = re.compile(r"(?:^|[\s;)])(?:run_step|record)[ \t]+([a-z][a-z0-9-]*)")


def recorded_keys(script_text):
    """从 check.sh 文本里提取所有写进 steps.tsv 的 job 键。"""
    keys = set()
    for line in script_text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        keys.update(KEY_RE.findall(line))
    return keys


def manifest_steps(manifest):
    return {job.get("step") or job["id"] for job in manifest["jobs"]}


def orphan_keys(script_text, manifest):
    """被记录但没有任何 job 消费的键。"""
    return recorded_keys(script_text) - manifest_steps(manifest)


class GateStepKeysTests(unittest.TestCase):
    def setUp(self):
        self.script = CHECK_SH.read_text(encoding="utf-8")
        self.manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))

    def test_every_recorded_key_is_consumed_by_a_manifest_job(self):
        self.assertEqual(
            sorted(orphan_keys(self.script, self.manifest)),
            [],
            "check.sh 记录了 manifest 里没有的 job 键：该步的真实结果不会进总验收",
        )

    def test_the_historical_orphan_key_is_gone(self):
        # `desktop-feature-test` 是这条门禁曾经真实存在过的孤儿键（合并进 desktop-feature）。
        # 保留本断言而不是只测「无孤儿」，是为了让「重新拆一个没人读的键」必然报红。
        self.assertNotIn("desktop-feature-test", recorded_keys(self.script))
        self.assertIn("desktop-feature", recorded_keys(self.script))

    def test_guard_itself_rejects_an_orphan_key(self):
        fixture = (
            "run_step fmt 'fmt' cargo fmt\n"
            "record evidence PASSED 'ok'\n"
            "record desktop-feature-test PASSED '无人消费的键'\n"
        )
        self.assertEqual(orphan_keys(fixture, self.manifest), {"desktop-feature-test"})

    def test_guard_reads_inline_record_branches(self):
        # `PASSED) record …` 形式的键同样要被抓到，否则守卫会漏掉一整类记录写法。
        fixture = "        PASSED) record p0-environment PASSED 'ok' ;;\n"
        self.assertEqual(recorded_keys(fixture), {"p0-environment"})

    def test_guard_ignores_comments(self):
        self.assertEqual(recorded_keys("# record ghost-key PASSED '注释里的键'\n"), set())


if __name__ == "__main__":
    unittest.main()
