"""CI 开关消费矩阵守卫：check.sh 的每个门禁开关都要有真实消费入口，且不得留死开关。

动机（主计划阶段 1 · MLT-ADR-031 的残余缺口）：阶段 1 给 `check.sh` 补了
`remote-ci`／`tauri-native-window` 两个记录器，但 `.github/workflows/ci.yml` **从不设这两个开关**——
于是即便真 runner 具备条件，job 也永远是 NOT_RECORDED→BLOCKED，总验收仍数学不可达。这与
「跑了但不算数」是同一形状的反面：**「能算但没人触发」**。本守卫把 workflow 里的「开关消费矩阵」
注释块变成机器对表对象：少登记、多设开关、注释与 env 漂移、忘接快照步骤，全部报红。
"""
import re
from pathlib import Path
import unittest

import yaml

MODLATTICE = Path(__file__).resolve().parents[2]
REPO = Path(__file__).resolve().parents[3]
CHECK_SH = MODLATTICE / "scripts" / "check.sh"
SCRIPTS_DIR = MODLATTICE / "scripts"
WORKFLOW = REPO / ".github" / "workflows" / "ci.yml"

SWITCH_RE = re.compile(r"MODLATTICE_(?:GATE|REQUIRE)_[A-Z0-9_]+")
MATRIX_RE = re.compile(r"^#\s+(MODLATTICE_[A-Z0-9_]+)\s*→\s*(job|no-runner|internal)\s*[:：]\s*(.*)$")


def consumed_switches(script_text, scripts_python=None):
    """check.sh 与 scripts/*.py 里真实读取的门禁开关名。"""
    found = set(SWITCH_RE.findall(script_text))
    for text in (scripts_python or []):
        found.update(SWITCH_RE.findall(text))
    return found


def matrix_entries(workflow_text):
    """解析 workflow 头部的「开关消费矩阵」注释块 ⇒ {switch: (kind, rest)}。"""
    entries = {}
    for line in workflow_text.splitlines():
        match = MATRIX_RE.match(line)
        if match:
            entries[match.group(1)] = (match.group(2), match.group(3).strip())
    return entries


def job_env_switches(workflow):
    """workflow 里每个 job 的 env 设置的开关 ⇒ {switch: {job 名}}。"""
    mapping = {}
    for job_id, job in (workflow.get("jobs") or {}).items():
        for name in (job.get("env") or {}):
            if SWITCH_RE.fullmatch(name):
                mapping.setdefault(name, set()).add(job_id)
    return mapping


def declared_jobs(matrix, switch):
    """矩阵里为该开关声明的 job 名集合（kind≠job 时为空集）。"""
    kind, rest = matrix[switch]
    if kind != "job":
        return set()
    head = re.split(r"[（(]", rest, 1)[0].strip()
    return {item.strip() for item in head.split(",") if item.strip()}


def gate_jobs(workflow):
    """跑了 `bash scripts/check.sh` 的 job ⇒ {job: {"snapshot": bool, "upload_tracked": bool}}。"""
    result = {}
    for job_id, job in (workflow.get("jobs") or {}).items():
        ran_gate = any("scripts/check.sh" in str(step.get("run", "")) for step in job.get("steps") or [])
        if not ran_gate:
            continue
        runs = [str(step.get("run", "")) for step in job.get("steps") or []]
        upload_paths = "\n".join(str(step.get("with", {}).get("path", ""))
                                 for step in job.get("steps") or [] if "upload-artifact" in str(step.get("uses", "")))
        result[job_id] = {
            "snapshot": any("steps-snapshot.py" in run for run in runs),
            "upload_tracked": "docs/implementation/acceptance/" in upload_paths,
        }
    return result


class WorkflowSwitchMatrixTest(unittest.TestCase):
    def setUp(self):
        self.script = CHECK_SH.read_text(encoding="utf-8")
        # scripts/*.py 也读开关（如 desktop-gate.py 消费 MODLATTICE_GATE_DESKTOP），一并纳入消费集；
        # 只扫顶层脚本目录，tests/ 里的 fixture 文本不算消费点。
        self.others = []
        for path in SCRIPTS_DIR.glob("*.py"):
            text = path.read_text(encoding="utf-8")
            if SWITCH_RE.search(text):
                self.others.append(text)
        self.workflow_text = WORKFLOW.read_text(encoding="utf-8")
        self.workflow = yaml.safe_load(self.workflow_text)
        self.consumed = consumed_switches(self.script, self.others)
        self.matrix = matrix_entries(self.workflow_text)

    def test_matrix_and_scripts_cover_each_other_exactly(self):
        """每个被脚本读取的开关都要登记；登记了的开关都要真有人读（杜绝拼写错的死开关）。"""
        self.assertEqual(set(), set(self.consumed) - set(self.matrix),
                         "check.sh／scripts 里的门禁开关未在 workflow 矩阵登记")
        self.assertEqual(set(), set(self.matrix) - self.consumed,
                         "workflow 矩阵登记了脚本里不存在的开关（拼写漂移或已删消费点）")

    def test_job_declared_switches_are_actually_set_in_that_job(self):
        """矩阵写 `job: X` 的开关必须真出现在 X 的 env 里，且没有被别的 job 偷偷设置。"""
        actual = job_env_switches(self.workflow)
        for switch, (kind, _rest) in self.matrix.items():
            if kind != "job":
                continue
            declared = declared_jobs(self.matrix, switch)
            self.assertTrue(declared, f"{switch} 声明 kind=job 却没写 job 名")
            self.assertEqual(declared, actual.get(switch, set()),
                             f"{switch} 的矩阵声明与实际 job env 不一致")
            for job_id in declared:
                self.assertIn(job_id, self.workflow["jobs"], f"{switch} 指向不存在的 job：{job_id}")

    def test_no_runner_switches_are_not_set_anywhere(self):
        """标 no-runner／internal 的开关不得出现在任何 job env，且必须留下可读的理由。"""
        actual = job_env_switches(self.workflow)
        for switch, (kind, rest) in self.matrix.items():
            if kind == "job":
                continue
            self.assertNotIn(switch, actual, f"{switch} 标注 {kind} 却被 job env 设置了")
            self.assertGreaterEqual(len(rest), 20, f"{switch} 的 {kind} 理由过短，无法据以复核")

    def test_every_gate_job_snapshots_and_uploads_tracked_records(self):
        """跑 check.sh 的 job 必须把 steps 快照进 tracked 目录并随 artifact 上传（阶段 3 聚合前置）。"""
        for job_id, facts in gate_jobs(self.workflow).items():
            self.assertTrue(facts["snapshot"], f"job {job_id} 跑门禁却没有 steps-snapshot.py 步骤")
            self.assertTrue(facts["upload_tracked"],
                            f"job {job_id} 的 artifact 未包含 docs/implementation/acceptance/ 快照目录")

    def test_new_recorders_have_real_entry_points(self):
        """MLT-ADR-031 两个记录器必须有真实消费入口（本批修的就是这一点）。"""
        actual = job_env_switches(self.workflow)
        self.assertIn("MODLATTICE_GATE_REMOTE_CI", actual)
        self.assertIn("MODLATTICE_GATE_TAURI_WINDOW", actual)


class GuardBitesTest(unittest.TestCase):
    """守卫必须能报红：否则它只是文档，不是门禁。"""

    def test_detects_unregistered_switch(self):
        script = 'if [[ ${MODLATTICE_GATE_BRAND_NEW:-0} == 1 ]]; then record x PASSED ""; fi\n'
        matrix = matrix_entries("#   MODLATTICE_GATE_DESKTOP → job: desktop-native（说明）\n")
        self.assertEqual({"MODLATTICE_GATE_BRAND_NEW"},
                         consumed_switches(script) - set(matrix))

    def test_detects_phantom_registration(self):
        """矩阵登记了脚本里不存在的开关（拼写漂移）时，集合差必须报出来。"""
        workflow_text = "#   MODLATTICE_GATE_TYPO → no-runner: 理由理由理由理由理由理由理由理由\n"
        matrix = matrix_entries(workflow_text)
        consumed = consumed_switches('if [[ ${MODLATTICE_GATE_DESKTOP:-0} == 1 ]]; then :; fi')
        self.assertEqual({"MODLATTICE_GATE_TYPO"}, set(matrix) - consumed)
        self.assertEqual({"MODLATTICE_GATE_DESKTOP"}, consumed - set(matrix))

    def test_detects_declaration_env_drift(self):
        workflow_text = "#   MODLATTICE_GATE_REMOTE_CI → job: check（声明在 check job）\n"
        workflow = {"jobs": {"governance": {"env": {"MODLATTICE_GATE_REMOTE_CI": "1"}, "steps": []}}}
        matrix = matrix_entries(workflow_text)
        self.assertNotEqual(declared_jobs(matrix, "MODLATTICE_GATE_REMOTE_CI"),
                            job_env_switches(workflow).get("MODLATTICE_GATE_REMOTE_CI", set()))

    def test_detects_missing_snapshot_step(self):
        workflow = {"jobs": {"check": {"steps": [
            {"run": "bash scripts/check.sh", "name": "gate"},
            {"uses": "actions/upload-artifact@v4", "with": {"path": "modlattice/target/gate/"}},
        ]}}}
        facts = gate_jobs(workflow)["check"]
        self.assertFalse(facts["snapshot"])
        self.assertFalse(facts["upload_tracked"])

    def test_snapshot_step_is_recognized_when_present(self):
        workflow = {"jobs": {"check": {"steps": [
            {"run": "bash scripts/check.sh"},
            {"run": "python3 scripts/steps-snapshot.py"},
            {"uses": "actions/upload-artifact@v4",
             "with": {"path": "modlattice/docs/implementation/acceptance/\nmodlattice/target/gate/"}},
        ]}}}
        self.assertEqual(gate_jobs(workflow)["check"], {"snapshot": True, "upload_tracked": True})


if __name__ == "__main__":
    unittest.main()
