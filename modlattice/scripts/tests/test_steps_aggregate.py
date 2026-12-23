"""跨 runner 聚合入口的行为守卫：合并与终判必须真跑，退出码与溯源不得美化。

动机（主计划阶段 3「聚合」/ 阶段 4 第一合取支）：`steps-merge.py` 与
`acceptance-manifest.py` 早已存在，却**全仓没有调用点**——聚合规则只活在散文里，谁都能
手 cat 三份 steps 再自称「多环境已验」。本文件不匹配脚本文本，而是**用真实子进程跑
`scripts/steps-aggregate.py`**，逐条核对真实退出码与落盘产物：

- 一份快照都没收到 ⇒ 必须报错，不得产出一个可被误读的 verdict；
- 同 host 多轮 ⇒ 只取最新，历史 PASSED 不得掩盖今天没跑；
- 同键互斥状态 ⇒ 透传 merge 的退出码 2，且**不写任何结果**（不拿「取末条」代替人工裁决）；
- 总验收 BLOCKED／FAILED ⇒ 原样带出非零退出码，不因「聚合成功」而洗绿；
- 相对路径、跨 commit 混合、身份不明的文件名 ⇒ 各自按事实拒绝或点名。

夹具里的资产指向仓库内真实存在的大文件（`declared` 绑定），这样 verdict 只随 jobs 记录变化，
本守卫测的是聚合链而不是资产台账。
"""
from __future__ import annotations

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
AGGREGATE = SCRIPTS / "steps-aggregate.py"

#: 清单夹具：一个必需 job ＋ 一个必需资产（真实存在，binding=declared）。
MANIFEST = {
    "jobs": [{"id": "gate-a", "step": "gate-a", "required": True}],
    "assets": [{"id": "ci-evidence", "path": "docs/implementation/CI-evidence.md",
                "min_bytes": 10, "binding": "declared", "required": True}],
}


def run(argv: list[str]) -> tuple[int, str, str]:
    """真跑聚合脚本（cwd 与脚本内部一致，用仓库根）。"""
    proc = subprocess.run([sys.executable, str(AGGREGATE), *argv],
                          capture_output=True, text=True, cwd=str(SCRIPTS.parent))
    return proc.returncode, proc.stdout, proc.stderr


def snapshot(directory: Path, host: str, stamp: str, commit: str,
             rows: list[tuple[str, str]]) -> Path:
    """按 `steps-<host>-<stamp>-<commit>.tsv` 命名写一份快照。"""
    path = directory / f"steps-{host}-{stamp}-{commit}.tsv"
    body = "\n".join(f"{key}\t{status}\tdetail-{host}" for key, status in rows)
    path.write_text(body + "\n", encoding="utf-8")
    return path


class AggregateInputsTest(unittest.TestCase):
    def test_empty_collection_is_refused_and_writes_no_merged_file(self):
        """没收到任何快照时必须报错退出，且不得产出可被误读的合并结果。"""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            empty = root / "artifacts"
            empty.mkdir()
            out = root / "merged.tsv"
            code, _stdout, err = run(["--collect", str(empty), "--out", str(out),
                                      "--acceptance", str(root / "acc.json")])
            self.assertEqual(code, 1, "空输入不得当成通过")
            self.assertIn("没有收集到任何 steps 快照", err)
            self.assertFalse(out.exists(), "空输入时连合并文件都不该出现")

    def test_relative_out_and_acceptance_are_refused(self):
        """计划 line 55 点名要规避 relpath/CWD 陷阱：路径类参数一律要求绝对。

        用法错误必须先报「路径不合法」，不能被「没收到快照」这类下游现象掩盖成另一个错。
        """
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            code, _stdout, err = run(["--collect", str(root), "--out", "merged.tsv",
                                      "--acceptance", str(root / "acc.json")])
            self.assertEqual(code, 1)
            self.assertIn("--out 必须是绝对路径", err)
            self.assertNotIn("没有收集到任何", err, "路径违规不得被下游报错掩盖")

            code, _stdout, err = run(["--collect", "docs/implementation/acceptance",
                                      "--out", str(root / "m.tsv"),
                                      "--acceptance", str(root / "acc.json")])
            self.assertEqual(code, 1, "相对 --collect 会被脚本内部 cwd 重新解释，必须拒")
            self.assertIn("--collect 必须是绝对路径", err)

    def test_nonconforming_names_are_excluded_by_name_not_merged(self):
        """命名不合规的早期快照（缺 commit 段）必须点名弃用，且不阻断合规记录的聚合。

        本仓 tracked 目录里真有这种规则建立之前的文件；一律报错会让聚合在真数据上
        跑不起来，静默跳过又等于悄悄缩小证据集，所以取「可见地排除」。
        """
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            collected = root / "snaps"
            collected.mkdir()
            snapshot(collected, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
            stray = collected / "steps-macos-arm64-20261222T143434Z.tsv"
            stray.write_text("gate-a\tFAILED\t早期记录\n", encoding="utf-8")
            code, stdout, _err = run(["--collect", str(collected), "--out", str(root / "m.tsv"),
                                      "--acceptance", str(root / "acc.json"),
                                      "--manifest", self.manifest(root)])
            self.assertEqual(code, 0, f"合规记录应能聚合，实得：{stdout}")
            self.assertIn(stray.name, stdout, "被排除的文件必须点名")
            merged = (root / "m.tsv").read_text(encoding="utf-8")
            self.assertNotIn("gate-a\tFAILED", merged, "身份不明的记录不得进合并")
            self.assertNotIn("早期记录", merged, "被排除快照的原文不得出现在合并产物里")

    @staticmethod
    def manifest(directory: Path) -> str:
        path = directory / "manifest.json"
        path.write_text(json.dumps(MANIFEST, ensure_ascii=False), encoding="utf-8")
        return str(path)


class StalenessAndProvenanceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.snaps = self.root / "snaps"
        self.snaps.mkdir()
        self.out = self.root / "merged.tsv"
        self.acc = self.root / "acc.json"
        self.base = ["--out", str(self.out), "--acceptance", str(self.acc),
                     "--manifest", self.manifest()]

    def tearDown(self):
        self.tmp.cleanup()

    def manifest(self) -> str:
        path = self.root / "manifest.json"
        path.write_text(json.dumps(MANIFEST, ensure_ascii=False), encoding="utf-8")
        return str(path)

    def test_stale_snapshot_cannot_mask_the_newer_verdict(self):
        """同 host 两轮：旧轮 PASSED 不得掩盖新轮 FAILED（历史证据不能顶今天的结论）。"""
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        snapshot(self.snaps, "macos-arm64", "20261223T120000Z", "def5678", [("gate-a", "FAILED")])
        # 两轮 commit 不同，需显式允许混合，才能把「取新不取旧」单独隔离出来验证。
        code, stdout, _err = run([*self.base, "--collect", str(self.snaps),
                                  "--mixed-commits-ok", "同 host 连续两轮，取最新"])
        self.assertEqual(code, 1, "FAILED 必须让聚合以非零退出")
        self.assertIn("FAILED", self.out.read_text(encoding="utf-8"))
        self.assertIn("20261223T120000Z", stdout)
        self.assertIn("弃用", stdout, "被弃用的陈旧快照必须点名")

    def test_merged_output_keeps_per_input_provenance(self):
        """合并结果必须能回答「哪台机器·哪轮运行·哪个 commit」，否则等于没聚合。"""
        snapshot(self.snaps, "linux-x86_64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        code, _stdout, _err = run([*self.base, "--collect", str(self.snaps)])
        self.assertEqual(code, 0)
        merged = self.out.read_text(encoding="utf-8")
        self.assertIn("# input=steps-linux-x86_64-20261223T000000Z-abc1234.tsv", merged)
        self.assertIn("host=linux-x86_64", merged)

    def test_mixed_commits_need_a_written_reason(self):
        """跨 commit 混合默认拒绝（证据须绑定同次运行）；给了理由才继续并把理由写进输出。"""
        snapshot(self.snaps, "linux-x86_64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "def5678", [("gate-a", "PASSED")])
        code, _stdout, err = run([*self.base, "--collect", str(self.snaps)])
        self.assertEqual(code, 1, "跨 commit 混合没给理由时必须拒绝聚合")
        self.assertIn("证据未绑定同次运行", err)
        self.assertFalse(self.out.exists())

        code, stdout, _err = run([*self.base, "--collect", str(self.snaps),
                                  "--mixed-commits-ok", "同一次 workflow 的 checkout SHA 差异已核对"])
        self.assertEqual(code, 0)
        self.assertIn("混合 commit", stdout)


class AdjudicationAndVerdictTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.snaps = self.root / "snaps"
        self.snaps.mkdir()
        self.out = self.root / "merged.tsv"
        self.acc = self.root / "acc.json"
        manifest = self.root / "manifest.json"
        manifest.write_text(json.dumps(MANIFEST, ensure_ascii=False), encoding="utf-8")
        self.base = ["--out", str(self.out), "--acceptance", str(self.acc),
                     "--manifest", str(manifest), "--collect", str(self.snaps)]

    def tearDown(self):
        self.tmp.cleanup()

    def test_conflict_exits_two_and_writes_no_result(self):
        """同键互斥状态：透传 merge 的 2，且不落盘任何合并结果——不许「取末条」蒙过去。"""
        snapshot(self.snaps, "linux-x86_64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "FAILED")])
        code, _stdout, err = run(self.base)
        self.assertEqual(code, 2, "冲突必须保留 merge 的裁决退出码")
        self.assertIn("必须人工裁决", err)
        self.assertIn("PASSED", err)
        self.assertIn("FAILED", err)
        self.assertFalse(self.out.exists(), "冲突未裁决时不得写出可被终判消费的文件")
        self.assertFalse(self.acc.exists())

    def test_resolve_and_note_pass_through_to_merge(self):
        """显式裁决后聚合必须继续，且裁决依据留在合并行里可 grep。"""
        snapshot(self.snaps, "linux-x86_64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "FAILED")])
        code, _stdout, _err = run([*self.base, "--resolve", "gate-a=FAILED",
                                   "--note", "gate-a=linux 那台缺 bwrap，按 macos 真跑结果定"])
        self.assertEqual(code, 1, "裁决为 FAILED 时仍须非零退出，裁决不是放行")
        merged = self.out.read_text(encoding="utf-8")
        self.assertIn("裁决：", merged)
        self.assertIn("缺 bwrap", merged)

    def test_blocked_acceptance_propagates_real_exit_code(self):
        """清单里有必需 job 未记录 ⇒ 终判 BLOCKED，聚合必须原样带出 2 而不是 0。"""
        manifest = self.root / "two-jobs.json"
        payload = json.loads(json.dumps(MANIFEST))
        payload["jobs"].append({"id": "gate-b", "step": "gate-b", "required": True})
        manifest.write_text(json.dumps(payload, ensure_ascii=False), encoding="utf-8")
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        code, stdout, _err = run(["--out", str(self.out), "--acceptance", str(self.acc),
                                  "--manifest", str(manifest), "--collect", str(self.snaps)])
        self.assertEqual(code, 2)
        self.assertIn("verdict=BLOCKED", stdout)
        self.assertEqual(json.loads(self.acc.read_text(encoding="utf-8"))["verdict"], "BLOCKED")

    def test_all_green_returns_zero_with_readback(self):
        """全绿夹具：退出 0，且写出 acceptance.json 供回读（不是只打印一句好看的话）。"""
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        code, stdout, _err = run(self.base)
        self.assertEqual(code, 0)
        self.assertIn("verdict=PASSED", stdout)
        payload = json.loads(self.acc.read_text(encoding="utf-8"))
        self.assertEqual(payload["verdict"], "PASSED")
        self.assertIn("AGGREGATE_EXIT=0", stdout)


class MultiJobSameHostTest(unittest.TestCase):
    """CI 下载区的真实布局：一个 artifact 一个子目录，多个 job 可以共用同一个 host。

    这一组直接盯住刚才发现的设计缺陷：若按全局 host 取新，同一台 ubuntu 上的
    `check` 与 `linux-sandbox` 两个 job 会只剩一份，另一个 job 开关下的专项步骤直接消失，
    终判就会拿着「缺记录的清单」给出错结论。
    """

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.artifacts = self.root / "artifacts"
        self.out = self.root / "merged.tsv"
        self.acc = self.root / "acc.json"
        manifest = self.root / "manifest.json"
        payload = json.loads(json.dumps(MANIFEST))
        payload["jobs"].append({"id": "gate-b", "step": "gate-b", "required": True})
        manifest.write_text(json.dumps(payload, ensure_ascii=False), encoding="utf-8")
        self.manifest = manifest

    def tearDown(self):
        self.tmp.cleanup()

    def test_same_host_from_two_artifact_dirs_both_contribute(self):
        for name, rows in (("gate-a-check", [("gate-a", "PASSED")]),
                           ("gate-b-sandbox", [("gate-a", "PASSED"), ("gate-b", "PASSED")])):
            directory = self.artifacts / name
            directory.mkdir(parents=True)
            snapshot(directory, "linux-x86_64", "20261223T000000Z", "abc1234", rows)
        code, stdout, _err = run(["--out", str(self.out), "--acceptance", str(self.acc),
                                  "--manifest", str(self.manifest), "--collect", str(self.artifacts)])
        self.assertEqual(code, 0, f"两份同 host 证据应合并后通过，实得：{stdout}")
        self.assertNotIn("弃用", stdout, "不同 job 的同名 host 不是陈旧关系，不得丢证据")
        merged = self.out.read_text(encoding="utf-8")
        self.assertIn("# input=steps-linux-x86_64-20261223T000000Z-abc1234.tsv", merged)
        self.assertEqual(merged.count("gate-a\tPASSED"), 1, "同键同状态只并成一条记录")
        self.assertIn("linux-x86_64", merged)
        self.assertEqual(json.loads(self.acc.read_text(encoding="utf-8"))["verdict"], "PASSED")

    def test_conflicting_status_across_jobs_on_same_host_still_needs_adjudication(self):
        """同 host 不同 job 给出互斥状态时不得默默选一个，必须透传需人工裁决。"""
        for name, status in (("gate-a-check", "PASSED"), ("gate-b-sandbox", "FAILED")):
            directory = self.artifacts / name
            directory.mkdir(parents=True)
            snapshot(directory, "linux-x86_64", "20261223T000000Z", "abc1234",
                     [("gate-a", status), ("gate-b", "PASSED")])
        code, _stdout, err = run(["--out", str(self.out), "--acceptance", str(self.acc),
                                  "--manifest", str(self.manifest), "--collect", str(self.artifacts)])
        self.assertEqual(code, 2)
        self.assertIn("必须人工裁决", err)
        self.assertFalse(self.out.exists())

    def test_collect_recurses_into_artifact_subdirectories(self):
        """不递归就接不住 download-artifact 的默认布局：子目录里的快照必须被看到。"""
        directory = self.artifacts / "gate-only"
        directory.mkdir(parents=True)
        snapshot(directory, "macos-arm64", "20261223T000000Z", "abc1234",
                 [("gate-a", "PASSED"), ("gate-b", "PASSED")])
        code, stdout, _err = run(["--out", str(self.out), "--acceptance", str(self.acc),
                                  "--manifest", str(self.manifest), "--collect", str(self.root)])
        self.assertEqual(code, 0, f"子目录里的快照应被递归收集，实得：{stdout}")
        self.assertIn("hosts=macos-arm64", stdout)


class RequirePassedAssertionTest(unittest.TestCase):
    """`--require-passed` 是 CI 终档的断言入口：必须真能拦下，不能只打印一句提醒。"""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.snaps = self.root / "snaps"
        self.snaps.mkdir()
        self.out = self.root / "merged.tsv"
        self.acc = self.root / "acc.json"
        manifest = self.root / "two-jobs.json"
        payload = json.loads(json.dumps(MANIFEST))
        payload["jobs"].append({"id": "gate-b", "step": "gate-b", "required": True})
        manifest.write_text(json.dumps(payload, ensure_ascii=False), encoding="utf-8")
        self.manifest = manifest

    def tearDown(self):
        self.tmp.cleanup()

    def test_require_passed_keeps_blocked_code_and_states_the_assertion(self):
        """BLOCKED 夹具上加 --require-passed：仍带出退出码 2，并把断言未成立写进输出。"""
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])
        code, stdout, _err = run(["--out", str(self.out), "--acceptance", str(self.acc),
                                  "--manifest", str(self.manifest), "--collect", str(self.snaps),
                                  "--require-passed"])
        self.assertEqual(code, 2, "断言不得把终判自己的退出码揉平")
        self.assertIn("--require-passed 断言 verdict=PASSED 且 exit_code=0，实测 verdict=BLOCKED／exit_code=2",
                      stdout)

    def test_exit_code_contradicting_verdict_is_not_silently_passed(self):
        """“退了 0 但 verdict 不是 PASSED”这种矛盾必须被断言抬成非零。

        真实的 `acceptance-manifest.py` 不会自己矛盾，所以这一支只能在子进程边界上桩测：
        这里桩掉的是“外部命令的返回”，而不是我们要验的那条判定本身。
        """
        spec = importlib.util.spec_from_file_location("steps_aggregate", AGGREGATE)
        assert spec is not None and spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])

        def fake_run(argv: list[str]) -> subprocess.CompletedProcess[str]:
            if "steps-merge.py" in argv[1]:
                self.out.write_text("gate-a\tPASSED\t桩\n", encoding="utf-8")
                return subprocess.CompletedProcess(argv, 0, "", "")
            if "--write" in argv:
                self.acc.write_text(json.dumps({"verdict": "PASSED", "exit_code": 0}),
                                    encoding="utf-8")
                return subprocess.CompletedProcess(argv, 0, "", "")
            if "--field" in argv:
                wanted = argv[argv.index("--field") + 1]
                value = "NOT_RECORDED" if wanted == "verdict" else "0"
                return subprocess.CompletedProcess(argv, 0, value + "\n", "")
            return subprocess.CompletedProcess(argv, 0, "", "")

        original = module.run
        module.run = fake_run
        try:
            args = module.build_parser().parse_args(
                ["--out", str(self.out), "--acceptance", str(self.acc),
                 "--manifest", str(self.manifest),
                 "--collect", str(self.snaps), "--require-passed"])
            code, summary = module.aggregate(args)
        finally:
            module.run = original
        self.assertEqual(code, 1, "退出码与 verdict 矛盾时不得退 0 放行")
        self.assertTrue(any("矛盾" in line for line in summary), f"摘要需点名矛盾：{summary}")

    def test_passed_verdict_with_nonzero_exit_code_is_also_refused(self):
        """计划 line 55 的第二个合取支：哪怕回读 verdict=PASSED，`exit_code` 不是 0 也不算过。

        同样只能在子进程边界上桩测：真实的 `EXIT_BY_VERDICT` 不会给 PASSED 配非零退出码。
        """
        spec = importlib.util.spec_from_file_location("steps_aggregate", AGGREGATE)
        assert spec is not None and spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        snapshot(self.snaps, "macos-arm64", "20261223T000000Z", "abc1234", [("gate-a", "PASSED")])

        def fake_run(argv: list[str]) -> subprocess.CompletedProcess[str]:
            if "steps-merge.py" in argv[1]:
                self.out.write_text("gate-a\tPASSED\t桩\n", encoding="utf-8")
                return subprocess.CompletedProcess(argv, 0, "", "")
            if "--write" in argv:
                self.acc.write_text(json.dumps({"verdict": "PASSED", "exit_code": 2}),
                                    encoding="utf-8")
                return subprocess.CompletedProcess(argv, 0, "", "")
            if "--field" in argv:
                wanted = argv[argv.index("--field") + 1]
                value = "PASSED" if wanted == "verdict" else "2"
                return subprocess.CompletedProcess(argv, 0, value + "\n", "")
            return subprocess.CompletedProcess(argv, 0, "", "")

        original = module.run
        module.run = fake_run
        try:
            args = module.build_parser().parse_args(
                ["--out", str(self.out), "--acceptance", str(self.acc),
                 "--manifest", str(self.manifest),
                 "--collect", str(self.snaps), "--require-passed"])
            code, summary = module.aggregate(args)
        finally:
            module.run = original
        self.assertEqual(code, 1, "exit_code 不是 0 时不得退 0")
        self.assertTrue(any(line.startswith("--require-passed") and "exit_code=2" in line
                            for line in summary),
                        f"断言行需点名是哪个合取支没成立：{summary}")


if __name__ == "__main__":
    unittest.main()
