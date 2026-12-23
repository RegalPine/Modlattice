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


def aggregate_job(workflow):
    """真正调 `steps-aggregate.py` 的 job ⇒ (job_id, job)；没接则 (None, None)。"""
    for job_id, job in (workflow.get("jobs") or {}).items():
        for step in job.get("steps") or []:
            if "steps-aggregate.py" in str(step.get("run", "")):
                return job_id, job
    return None, None


def uploaded_artifact_names(workflow, exclude_job=None):
    """全仓上传的 artifact 名（矩阵表达式归一为 `*`，便于与 download pattern 对表）。"""
    names = set()
    for job_id, job in (workflow.get("jobs") or {}).items():
        if job_id == exclude_job:
            continue
        for step in job.get("steps") or []:
            if "upload-artifact" not in str(step.get("uses", "")):
                continue
            name = str((step.get("with") or {}).get("name", ""))
            name = re.sub(r"\$\{\{[^}]*\}\}", "*", name).strip()
            if name:
                names.add(name)
    return names


def download_patterns(job):
    """聚合 job 的 download-artifact pattern 集合（缺省即 `*`，下载全部）。"""
    patterns = set()
    for step in (job or {}).get("steps") or []:
        if "download-artifact" not in str(step.get("uses", "")):
            continue
        with_ = step.get("with") or {}
        raw = str(with_.get("pattern") or with_.get("name") or "*")
        for item in raw.splitlines():
            item = item.strip().strip("'\"")
            if item:
                patterns.add(item)
    return patterns


def covers(patterns, name):
    """任一 download pattern 能不能接到该 artifact 名。

    `fnmatch(name, pattern)` 的参数方向故意写明：写反时 `gate-*` 对 `gate-desktop-*`
    会被当成不匹配，守卫就会假红——本批首轮就踩了这个。
    """
    from fnmatch import fnmatch

    return any(fnmatch(name, pattern) for pattern in patterns)


def has_downgrade_switch(job):
    """job 或其步骤里写了 continue-on-error 即为可降级——聚合入口绝不允许。"""
    if str((job or {}).get("continue-on-error", "")).lower() == "true":
        return True
    return any(str(step.get("continue-on-error", "")).lower() == "true"
               for step in (job or {}).get("steps") or [])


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

    def test_aggregate_job_is_wired_to_every_record_producer(self):
        """聚合必须有触发入口：调 steps-aggregate.py 的 job 要 needs 全部跑门禁的 job。"""
        job_id, job = aggregate_job(self.workflow)
        self.assertIsNotNone(job, "全仓没有任何 job 调 steps-aggregate.py ⇒ 聚合只活在散文里")
        producers = set(gate_jobs(self.workflow))
        self.assertTrue(producers, "没有任何 job 跑 check.sh，gate_jobs 为空")
        needs = set(job.get("needs") or ([] if isinstance(job.get("needs"), dict) else job.get("needs", [])))
        if isinstance(job.get("needs"), dict):
            needs = set(job["needs"])
        self.assertEqual(producers, needs,
                         "聚合 job 的 needs 必须恰好覆盖全部产记录的 job（多了会死待，少了会漏证据）")
        self.assertEqual("always()", str(job.get("if", "")).strip(),
                         "上游 FAILED 时也必须跑聚合，否则红轮次的记录从终判里消失")

    def test_aggregate_downloads_every_uploaded_record_artifact(self):
        """download pattern 必须接住每个 record producer 的 artifact，漏收等于当它没跑。"""
        job_id, job = aggregate_job(self.workflow)
        self.assertIsNotNone(job)
        patterns = download_patterns(job)
        self.assertTrue(patterns, "聚合 job 没有 download-artifact 步骤")
        missing = {name for name in uploaded_artifact_names(self.workflow, exclude_job=job_id)
                   if not covers(patterns, name)}
        self.assertEqual(set(), missing, f"以下 artifact 不会被聚合消费：{sorted(missing)}")

    def test_aggregate_adjudicates_without_downgrade_or_relative_paths(self):
        """聚合命令必须带断言与绝对路径，且不得 continue-on-error。"""
        _job_id, job = aggregate_job(self.workflow)
        self.assertIsNotNone(job)
        self.assertFalse(has_downgrade_switch(job), "聚合红了就是门禁红，不得降级为可忽略")
        runs = [str(step.get("run", "")) for step in job.get("steps") or []
                if "steps-aggregate.py" in str(step.get("run", ""))]
        joined = "\n".join(runs)
        self.assertIn("--require-passed", joined, "CI 终档必须断言 verdict=PASSED")
        self.assertIn("--collect", joined)
        for flag in ("--out", "--acceptance", "--collect"):
            match = re.search(rf"{flag} +\"([^\"]+|\$\([^\)]+\))\"", joined)
            self.assertIsNotNone(match, f"{flag} 必须加引号给出路径")
            value = match.group(1)
            self.assertTrue(value.startswith("$GITHUB_WORKSPACE/") or value.startswith("/"),
                            f"{flag} 必须是绝对路径（实得 {value}）")
        self.assertNotIn("--mixed-commits-ok", joined,
                         "CI 同次运行的 commit 天然一致；预先放行混 commit 等于拆掉证据绑定约束")
        self.assertNotIn("--resolve", joined,
                         "冲突需人工裁决，不得在 workflow 里预先写死裁决结果")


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

    def test_detects_aggregate_job_being_absent(self):
        """没接聚合入口时守卫必须报红（这就是本批之前的真实状态）。"""
        workflow = {"jobs": {"check": {"steps": [{"run": "bash scripts/check.sh"}]}}}
        self.assertEqual((None, None), aggregate_job(workflow))

    def test_detects_unconsumed_artifact_and_downgrade_switch(self):
        """新增 artifact 不被任何 pattern 接住、或聚合被降级，都必须被发现。"""
        job = {"steps": [
            {"uses": "actions/download-artifact@v4", "with": {"pattern": "gate-*"}},
            {"run": "python3 scripts/steps-aggregate.py --require-passed",
             "continue-on-error": True},
        ]}
        self.assertFalse(covers(download_patterns(job), "evidence-ubuntu-latest"))
        self.assertTrue(covers(download_patterns(job), "gate-linux-sandbox"))
        self.assertTrue(has_downgrade_switch(job))

    def test_detects_relative_paths_in_aggregate_command(self):
        job = {"steps": [{"run": (
            "python3 scripts/steps-aggregate.py --out merged.tsv --acceptance acc.json "
            "--collect .gate-artifacts --require-passed")}]}
        joined = str(job["steps"][0]["run"])
        match = re.search(r"--out +\"([^\"]+|\$\([^\)]+\))\"", joined)
        self.assertIsNone(match, "不加引号的相对路径本就不合约定，守卫必须拿不到合法值")


if __name__ == "__main__":
    unittest.main()
