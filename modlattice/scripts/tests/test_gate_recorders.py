"""外部证据类记录器必须 fail-closed：PASSED 只能来自真实运行环境，不能来自本机意愿。

动机（主计划阶段 1 · MLT-ADR-031）：`remote-ci` 与 `tauri-native-window` 过去在
`scripts/check.sh` 里连记录入口都没有——即便真具备环境，也没有将「确实跑过」写成结构化
记录的合法通道，总验收因此数学不可达 PASSED。补上入口后风险反向变成「本机能不能把入口
点成 PASSED」，所以本测试不去匹配脚本文本，而是**把 check.sh 里那一段 bash 抽出来交给
真实 bash 解释器执行**，用桩 `record()`／`run_step()` 收住写出的键／状态／明细逐例核对：

- 开关不开 ⇒ 一条记录都不许写（不记录 ≠ 通过，也不冒充阻塞）；
- 开关开但真实前提缺失 ⇒ 只能 BLOCKED，且明细要说清不得冒充什么；
- 开关开且真实前提齐备 ⇒ 才允许 PASSED，明细须带可回读的运行标识。

同机制再盖一个同类入口：`MODLATTICE_REQUIRE_P0_ENV` 那条 `p0-environment` 记录（主计划阶段 1
「探测非零不整体中断门禁、按真实状态记录」）。它不需要外部资源即可**逐状态验证**，因为关键风险不在
环境齐不齐，而在「预检返回非零时整条门禁被 `set -euo pipefail` 打断」与「读不到 status 就当通过」。

`fv-real-engine`（FV 真引擎端到端取证）是同一形状的第三个入口，但它的真实前提不是开关而是
「本轮是否真重写出了 z3／lean／alloy 三份台账」，所以桩 cargo 的产出集（`FAKE_ENGINES`）就是它的前提：
台账齐 → PASSED，缺任一份或只有上期残留（mtime 早于本轮标记）→ BLOCKED，用例退码非 0 → FAILED。
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK_SH = Path(__file__).resolve().parent.parent / "check.sh"
MODLATTICE_ROOT = CHECK_SH.parent

PASSED_RECORD = re.compile(
    r"^\s*record[ \t]+(remote-ci|tauri-native-window|p0-environment|fv-real-engine)[ \t]+PASSED\b"
)
# 四个键各自的真实前提：remote-ci 看 CI 运行标志，tauri 看真窗口 smoke 用例的存否判定，
# p0-environment 看预检回读的 status，fv-real-engine 看本轮台账重写差集。
PREREQUISITE = {"remote-ci": "GITHUB_ACTIONS", "tauri-native-window": "tauri_smoke",
                "p0-environment": "env_status", "fv-real-engine": "fv_missing"}


def _block_bounds(marker: str) -> tuple[int, int, list[str]]:
    lines = CHECK_SH.read_text(encoding="utf-8").splitlines()
    starts = [
        i for i, line in enumerate(lines) if line.startswith("if ") and marker in line
    ]
    if len(starts) != 1:
        raise AssertionError(
            f"check.sh 里 {marker} 的顶层分支应为 1 个，实得 {len(starts)} 个"
        )
    start = starts[0]
    for index in range(start + 1, len(lines)):
        # 内层 fi 一律缩进；顶格的裸 fi 才是本块收尾。
        if lines[index] == "fi":
            return start, index, lines
    raise AssertionError(f"{marker} 分支没有顶格闭合的 fi，抽取失败")


def recorder_section(marker: str) -> str:
    """取记录器小节：顶格 if 块本身，再加它紧邻的上文注释行。

    连同上文一起抽，是为了让「在开关判定之前就抢先 `record … PASSED`」这类变异落在被测区间
    内——只截 `if…fi` 的话，那种伪绿会绕开全部行为用例（变异注入实测过，确实能溜）。
    """
    start, end, lines = _block_bounds(marker)
    head = start
    while head > 0 and (lines[head - 1].strip() == "" or lines[head - 1].lstrip().startswith("#")):
        head -= 1
    while lines[head].strip() == "":
        head += 1
    return "\n".join(lines[head : end + 1])


def unguarded_passed_records(script: str, window: int = 12) -> list[str]:
    """列出「真实前提不在上方 window 行内」的 PASSED 记录（应恒为空）。

    行为用例只能证明「现有区间内 fail-closed」，拦不住在判定块外面补一行 PASSED。
    本函数对脚本全文扫一遍：这两个键的 `record … PASSED` 必须紧挨着自己的真实前提
    （CI 运行标志／真窗口 smoke 用例判定）出现。取文本而不是取路径：门禁自己就在跑
    这批用例，当场改写 `check.sh` 会打断正在逐行读取它的 bash。
    """
    lines = script.splitlines()
    offenders: list[str] = []
    for index, line in enumerate(lines):
        match = PASSED_RECORD.match(line)
        if match is None:
            continue
        key = match.group(1)
        above = "\n".join(lines[max(0, index - window) : index])
        if PREREQUISITE[key] not in above:
            offenders.append(f"第 {index + 1} 行：{key} 的 PASSED 记录没有 {PREREQUISITE[key]} 前提")
    return offenders


def run_block(block: str, extra_env: dict, cwd: Path | None = None) -> tuple[int, list[list[str]]]:
    """在临时目录里用真实 bash 执行该块，返回（退出码, record 写出的行）。

    `extra_env` 里值为 None 的键会被从环境里真删掉，避免宿主上残留的开关影响判定。
    `cwd` 默认仓库根；需要隔离写出产物（如 `tee target/gate/…`）的用例传临时目录。
    """
    bash = shutil.which("bash")
    if bash is None:  # pragma: no cover - 无 bash 的宿主上不给假绿
        raise unittest.SkipTest("宿主缺 bash，无法执行记录器行为用例")
    with tempfile.TemporaryDirectory() as tmp:
        record_file = Path(tmp) / "records.tsv"
        harness = Path(tmp) / "harness.sh"
        harness.write_text(
            "record() { printf '%s\\t%s\\t%s\\n' \"$1\" \"$2\" \"$3\" >> \"$REC\"; }\n"
            # run_step 的桩与真实现同构：签名 `run_step <key> <desc> <cmd>…`，真跑命令并按退码记。
            "run_step() { local key=\"$1\" desc=\"$2\"; shift 2; if \"$@\"; then "
            "record \"$key\" PASSED \"$desc\"; else record \"$key\" FAILED \"$desc\"; fi; }\n"
            + block
            + "\n",
            encoding="utf-8",
        )
        env = dict(os.environ)
        env["REC"] = str(record_file)
        for key, value in extra_env.items():
            if value is None:
                env.pop(key, None)
            else:
                env[key] = value
        proc = subprocess.run(
            [bash, str(harness)],
            capture_output=True,
            text=True,
            env=env,
            cwd=str(cwd or MODLATTICE_ROOT),
        )
        rows = (
            [
                line.split("\t")
                for line in record_file.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            if record_file.exists()
            else []  # 一条都没写时 record() 不会建文件，这本身就是「无记录」的证伪点
        )
        return proc.returncode, rows


class RecorderSectionTests(unittest.TestCase):
    def test_no_passed_record_without_its_real_prerequisite(self):
        """伪绿的另一条通道：在判定块外面补一行 `record … PASSED`。

        行为用例只覆盖已抽出的区间，所以这里对整个脚本扫一遍：remote-ci 的 PASSED 行必须
        紧挨着自己的真实前提；而 tauri 根上就不允许出现字面 `record … PASSED`——它的通过
        只能由 run_step 真实执行 smoke 用例产生。伪绿夹具只在内存里注入，不碰磁盘上的门禁脚本。
        """
        script = CHECK_SH.read_text(encoding="utf-8")
        self.assertIn("record remote-ci PASSED", script)
        # fv-real-engine 的入口必须存在（本批常规化取证的本体），且它的 PASSED 同样要贴着前提。
        self.assertIn("record fv-real-engine PASSED", script,
                      "check.sh 已不再无条件记录 fv-real-engine，真引擎取证重新退回不可见")
        self.assertNotIn(
            "record tauri-native-window PASSED", script,
            "原生窗口的 PASSED 必须来自 run_step 真实执行，不得直接写行记录",
        )
        self.assertEqual(unguarded_passed_records(script), [])
        smuggled = script.replace(
            '    if [[ "${GITHUB_ACTIONS:-false}" == "true" ]]; then',
            '    record remote-ci PASSED "本机直接记通过"\n'
            '    if [[ "${GITHUB_ACTIONS:-false}" == "true" ]]; then',
        )
        self.assertNotEqual(smuggled, script, "夹具没命中真实脚本结构，守卫自证无效")
        offenders = unguarded_passed_records(smuggled)
        self.assertTrue(offenders, "绕过前提直接记 PASSED 的写法必须被守卫抓到")
        self.assertIn("remote-ci", offenders[0])


class RemoteCiRecorderTests(unittest.TestCase):
    def setUp(self):
        self.block = recorder_section("MODLATTICE_GATE_REMOTE_CI")

    def test_switch_off_writes_no_record_at_all(self):
        # 默认不开时不得凭空补一行 BLOCKED，也不得偷偷补 PASSED。
        code, rows = run_block(self.block, {"MODLATTICE_GATE_REMOTE_CI": None})
        self.assertEqual(code, 0, "未开开关时该块必须静默通过，不得影响门禁主链")
        self.assertEqual(rows, [], "remote-ci 记录器在无开关时必须一条都不写")

    def test_host_without_ci_flag_is_blocked_never_passed(self):
        _, rows = run_block(
            self.block, {"MODLATTICE_GATE_REMOTE_CI": "1", "GITHUB_ACTIONS": "false"}
        )
        self.assertEqual([row[0] for row in rows], ["remote-ci"])
        self.assertEqual(rows[0][1], "BLOCKED", "本机冒充远端 CI 记 PASSED 是假绿红线")
        self.assertIn("GITHUB_ACTIONS", rows[0][2])

    def test_real_ci_run_is_passed_with_readback_identifiers(self):
        _, rows = run_block(
            self.block,
            {
                "MODLATTICE_GATE_REMOTE_CI": "1",
                "GITHUB_ACTIONS": "true",
                "GITHUB_RUN_ID": "12345678",
                "GITHUB_REPOSITORY": "owner/repo",
                "GITHUB_SHA": "0123456789abcdef",
            },
        )
        self.assertEqual(rows[0][:2], ["remote-ci", "PASSED"])
        detail = rows[0][2]
        for token in ("run=12345678", "repo=owner/repo", "head=0123456789abcdef"):
            self.assertIn(token, detail, f"PASSED 明细缺可回读标识 {token}")


class TauriWindowRecorderTests(unittest.TestCase):
    """真窗口记录器只认「用例真的执行了」；行为用例本身绝不弹用户桌面窗口。

    旧写法按宿主状态分支（harness 存在 + 有 cargo-tauri + 有图形会话 ⇒ 真跑 smoke），
    那意味着 harness 一旦落库，默认门禁的 `fixtures-scripts` 步就会在开发者桌面弹出真
    窗口（`desktop-feature` 步亦复如此）。现桩 `cargo`／`cargo-tauri`：四个分支由 PATH 与
    覆盖入参决定，与宿主有无 WindowServer 无关，因而可在任意宿主上确定性跑。

    钉住的假绿通道：`#[ignore]` 用漏了 `-- --ignored` 时 cargo 以「0 passed; 1 ignored」退 0
    ——退出码全绿而一条未跑，必须 FAILED。
    """

    # 注意：`MODLATTICE_ROOT` 是 `scripts/` 本身（由 `check.sh` 取父级得来），crate 路径要从
    # 它的父目录算。上一版本写的是 `MODLATTICE_ROOT / "crates/…"`，该路径从来不存在 → 旧用例
    # 的 `host_ready` 永远为假，「harness 已落库 ⇒ 必须真跑」那条分支从未被守卫覆盖过。
    HARNESS = MODLATTICE_ROOT.parent / "crates/modlattice-desktop/tests/native_window_smoke.rs"
    GREEN = (
        "running 1 test\n"
        "test native_window_is_created_operated_and_closed_for_real ... ok\n"
        "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out\n"
    )
    IGNORED_ONLY = (
        "running 0 tests\n"
        "test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 3 filtered out\n"
    )
    # 属性必须紧贴真窗口用例的 `fn`（中间允许别的属性），且必须出现在行首。
    # 只看是否含 `#[ignore` 子串是不够的：本文件的文档注释里就写着这个词，去掉真属性
    # 后守卫仍全绿（变异注入实测过），那样默认门禁会在开发者桌面弹出真窗口。
    IGNORED_ATTR = re.compile(
        r"(?ms)^#\[ignore[^\n]*\n(?:#[^\n]*\n)*fn native_window_is_created_operated_and_closed_for_real\b"
    )

    def setUp(self):
        self.block = recorder_section("MODLATTICE_GATE_TAURI_WINDOW")

    def run_smoke(self, tmp: Path, cargo_out: str, cargo_exit: str, harness: Path,
                  switch: str | None = "1") -> tuple[int, list[list[str]], Path]:
        """在临时目录里跑该记录器块，桩 cargo 并记录它被怎样调用。"""
        bin_dir = tmp / "bin"
        bin_dir.mkdir(parents=True, exist_ok=True)
        calls = tmp / "cargo.calls"
        out_file = tmp / "cargo.out"
        out_file.write_text(cargo_out, encoding="utf-8")
        stub = bin_dir / "cargo"
        stub.write_text(
            "#!/bin/sh\n"
            'printf "%s\\n" "$*" >> "$CALLS"\n'
            'cat "$FAKE_CARGO_OUT"\n'
            'exit "${FAKE_CARGO_EXIT:-0}"\n',
            encoding="utf-8",
        )
        stub.chmod(0o755)
        # `command -v cargo-tauri` 只影响前提判定；桩一个退 0 的，不让真 CLI 参与。
        tauri_stub = bin_dir / "cargo-tauri"
        tauri_stub.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
        tauri_stub.chmod(0o755)
        code, rows = run_block(
            self.block,
            {
                "MODLATTICE_GATE_TAURI_WINDOW": switch,
                "MODLATTICE_TAURI_SMOKE_PATH": str(harness),
                "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}",
                "CALLS": str(calls),
                "FAKE_CARGO_OUT": str(out_file),
                "FAKE_CARGO_EXIT": cargo_exit,
                # 非 Darwin 宿主靠 DISPLAY 满足图形前提，使本类不依赖宿主桌面会话。
                "DISPLAY": ":0",
                "WAYLAND_DISPLAY": "wayland-0",
            },
            cwd=tmp,
        )
        return code, rows, calls

    def test_switch_off_writes_no_record_at_all(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, rows, calls = self.run_smoke(Path(tmp), self.GREEN, "0", self.HARNESS, switch=None)
        self.assertEqual(code, 0)
        self.assertEqual(rows, [], "未开原生窗口开关时不得写任何 tauri 记录")
        self.assertFalse(calls.exists(), "开关不开时连 cargo 都不许调")

    def test_missing_harness_blocks_and_never_runs_the_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            absent = Path(tmp) / "absent_window_smoke.rs"
            code, rows, calls = self.run_smoke(Path(tmp), self.GREEN, "0", absent)
        self.assertEqual(code, 0, "该块本身不得把门禁点红，判定由记录状态承载")
        self.assertEqual([row[0] for row in rows], ["tauri-native-window"])
        self.assertEqual(rows[0][1], "BLOCKED", "缺真窗口前提却记 PASSED 即冒充验收")
        self.assertIn("冒充", rows[0][2])
        self.assertFalse(calls.exists(), "前提缺失时不得跑 smoke（否则会在未知宿主上弹窗口）")

    def test_harness_present_on_disk_is_a_tracked_reality(self):
        # 本节其余用例桩 cargo，但「harness 已落库」是本批的真实交付：在这里坐实，
        # 否则记录器分支长期只跑桩、真文件丢了也不会有人知道。
        self.assertTrue(self.HARNESS.is_file(), "native_window_smoke.rs 必须已入库")
        text = self.HARNESS.read_text(encoding="utf-8")
        self.assertTrue(
            self.IGNORED_ATTR.search(text),
            "真窗口用例必须带紧贴自身 `fn` 的行首 `#[ignore]` 属性，不得被 cargo test --workspace 弹出",
        )
        self.assertIn('"--native-window-smoke"', text, "用例必须跑真二进制的 smoke 旗标，而不是自建窗口")

    def test_zero_executed_green_is_not_taken_as_passed(self):
        with tempfile.TemporaryDirectory() as tmp:
            _, rows, calls = self.run_smoke(Path(tmp), self.IGNORED_ONLY, "0", self.HARNESS)
            # 临时目录一出 with 就被删，调用记录必须在里面读出来。
            invoked = calls.read_text(encoding="utf-8") if calls.exists() else ""
        self.assertEqual([row[0] for row in rows], ["tauri-native-window"])
        self.assertEqual(rows[0][1], "FAILED", "漏了 --ignored 时 cargo 退 0 但一条未跑，不得记 PASSED")
        self.assertIn("--ignored", invoked, "记录器必须显式执行 ignored 用例")

    def test_real_execution_is_the_only_passed_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, rows, _ = self.run_smoke(Path(tmp), self.GREEN, "0", self.HARNESS)
        self.assertEqual(code, 0)
        self.assertEqual(rows[0][:2], ["tauri-native-window", "PASSED"])

    def test_smoke_failure_is_recorded_failed_not_downgraded(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, rows, _ = self.run_smoke(Path(tmp), self.GREEN, "101", self.HARNESS)
        self.assertEqual(code, 0, "记录 FAILED 交由末尾总验收收敛，本块不自家点断")
        self.assertEqual(rows[0][1], "FAILED", "真跑了但红了，不得改成 BLOCKED／未执行放过")


#: 预检桩：只伪 `environment-check.py` 的输出与退出码，其余 python3 调用（门禁自己那条
#: `python3 -c` 回读）必须转给真解释器，否则连 status 回读这一步都是假的。
PROBE_STUB = """#!/bin/sh
if [ "$1" = "-c" ]; then exec "$REAL_PY" "$@"; fi
if [ "$1" = "scripts/environment-check.py" ]; then
    if [ -n "${STUB_JSON:-}" ]; then printf '%s\\n' "$STUB_JSON"; fi
    exit "${STUB_EXIT:-0}"
fi
exec "$REAL_PY" "$@"
"""


class P0EnvironmentRecorderTests(unittest.TestCase):
    """`p0-environment` 的三态记录只能由预检真实结果决定，且不得把门禁自己点断。

    旧写法在 `set -euo pipefail` 下让非零的预检在 `record` 之前中断整条门禁 → 该键永远
    `NOT_RECORDED`。本组用例把“开了开关会怎样”逐状态实测，并拿哨兵记录证真「后续仍在跑」。
    """

    def setUp(self):
        self.block = recorder_section("MODLATTICE_REQUIRE_P0_ENV")
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "target" / "gate").mkdir(parents=True)
        bindir = self.root / "bin"
        bindir.mkdir()
        stub = bindir / "python3"
        stub.write_text(PROBE_STUB, encoding="utf-8")
        stub.chmod(0o755)
        self.bindir = bindir

    def tearDown(self):
        self.tmp.cleanup()

    def run_p0(self, switch: str | None = "1", json_text: str | None = None, exit_code: str = "0"):
        return run_block(self.block, {
            "MODLATTICE_REQUIRE_P0_ENV": switch,
            "PATH": os.pathsep.join([str(self.bindir), os.environ["PATH"]]),
            "REAL_PY": sys.executable,
            "STUB_JSON": json_text,
            "STUB_EXIT": exit_code,
        }, cwd=self.root)

    def test_switch_off_writes_no_record_at_all(self):
        code, rows = self.run_p0(switch=None)
        self.assertEqual(code, 0)
        self.assertEqual(rows, [], "未开 P0 开关时不得补写 p0-environment 记录")

    def test_blocked_probe_with_nonzero_exit_does_not_abort_the_gate(self):
        # 这是本修正的本体：预检非零退出不能中断门禁，且必须留下 BLOCKED 与来源状态。
        code, rows = self.run_p0(json_text='{"status": "BLOCKED", "checks": []}', exit_code="1")
        self.assertEqual(code, 0, "预检非零退出不得把整条门禁点断（否则该键永远 NOT_RECORDED）")
        self.assertEqual([row[0] for row in rows], ["p0-environment"])
        self.assertEqual(rows[0][1], "BLOCKED")
        self.assertIn("status=BLOCKED", rows[0][2])
        self.assertTrue((self.root / "target" / "gate" / "environment.json").is_file(),
                        "预检产物必须真实落盘，不然 status 回读无源可回")

    def test_execution_continues_after_the_probe_block(self):
        # 哨兵：把块后的下一行也跑上，确认 BLOCKED 不是以 exit 换来的“看起来没事”。
        code, rows = run_block(
            self.block + '\nrecord after-probe PASSED "哨兵"\n',
            {"MODLATTICE_REQUIRE_P0_ENV": "1",
             "PATH": os.pathsep.join([str(self.bindir), os.environ["PATH"]]),
             "REAL_PY": sys.executable,
             "STUB_JSON": '{"status": "BLOCKED"}', "STUB_EXIT": "1"},
            cwd=self.root)
        self.assertEqual(code, 0)
        self.assertEqual([row[0] for row in rows], ["p0-environment", "after-probe"])

    def test_failed_probe_is_recorded_failed_not_silently_downgraded(self):
        _, rows = self.run_p0(json_text='{"status": "FAILED", "checks": []}', exit_code="1")
        self.assertEqual([row[0] for row in rows], ["p0-environment"])
        self.assertEqual(rows[0][1], "FAILED", "真实失败不得被改成 BLOCKED 放过")

    def test_all_green_probe_is_the_only_passed_path(self):
        _, rows = self.run_p0(json_text='{"status": "PASSED", "checks": []}', exit_code="0")
        self.assertEqual(rows[0][:2], ["p0-environment", "PASSED"])

    def test_unreadable_probe_output_blocks_and_never_passes(self):
        for text, exit_code in (("", "0"), ("不是 JSON", "2")):
            with self.subTest(text=text, exit_code=exit_code):
                code, rows = self.run_p0(json_text=text, exit_code=exit_code)
                self.assertEqual(code, 0, "预检崩掉也不得把门禁点断")
                self.assertEqual([row[0] for row in rows], ["p0-environment"])
                self.assertEqual(rows[0][1], "BLOCKED", "读不到 status 就当通过是假绿")
                self.assertIn("status=UNKNOWN", rows[0][2])

    def test_self_contradictory_probe_is_not_taken_as_passed(self):
        # 自称 PASSED 却非零退出：两者相互矛盾，不能拿其中宽松的一条放行。
        _, rows = self.run_p0(json_text='{"status": "PASSED", "checks": []}', exit_code="3")
        self.assertEqual([row[0] for row in rows], ["p0-environment"])
        self.assertNotEqual(rows[0][1], "PASSED", "退出码与 status 矛盾时必须拦住 PASSED")
        self.assertIn(rows[0][1], {"FAILED", "BLOCKED"})


class FvRealEngineRecorderTests(unittest.TestCase):
    """真引擎取证记录器只认「本轮真重写出台账」，不得拿上期残留或退出码 0 冒充取证。

    风险形状（FV-REAL-ENGINE-EVIDENCE.md §3）：三个端到端用例不是 `#[ignore]`，引擎在场就真跑；
    但 `MODLATTICE_REQUIRE_*` 默认关时，没引擎的机器也是「一句跳过 ＋ 退出码 0」。所以退出码本身
    不是充分证据，本记录器的 PASSED 只能来自台账重写。这里桩 `cargo`：`FAKE_ENGINES` 决定它
    「真写出哪几份台账」，因而各分支与宿主是否装了 z3／lean／alloy 无关，可在任意宿主确定性跑。
    """

    STUB = """#!/bin/sh
printf 'argv: %s\\n' "$*" >> "$CALLS"
for v in Z3 LEAN ALLOY; do
    eval "value=\\${MODLATTICE_REQUIRE_$v:-}"
    [ -n "$value" ] && printf 'require: %s\\n' "$v" >> "$CALLS"
done
for name in $FAKE_ENGINES; do printf '{"engine":"%s"}\\n' "$name" > "target/gate/fv-$name.json"; done
exit "${FAKE_CARGO_EXIT:-0}"
"""

    def setUp(self):
        self.block = recorder_section("MODLATTICE_GATE_FV_ENGINES")
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "target" / "gate").mkdir(parents=True)
        bindir = self.root / "bin"
        bindir.mkdir()
        stub = bindir / "cargo"
        stub.write_text(self.STUB, encoding="utf-8")
        stub.chmod(0o755)
        self.bindir = bindir
        self.calls = self.root / "cargo.calls"

    def tearDown(self):
        self.tmp.cleanup()

    def run_recorder(self, engines: str, switch: str | None = None, exit_code: str = "0",
                     previous: tuple[str, ...] = ()) -> tuple[int, list[list[str]], str]:
        for name in previous:
            # 先写上一份「上期台账」（带内容，不是空文件）再跑块：记录器应当先清空再判，
            # 否则删掉那行 `: > …` 后的伪绿（拿旧产物冒充本轮取证）本用例根本抓不到。
            ledger = self.root / "target" / "gate" / f"fv-{name}.json"
            ledger.write_text('{"engine": "上一轮残留"}\n', encoding="utf-8")
        code, rows = run_block(self.block, {
            "MODLATTICE_GATE_FV_ENGINES": switch,
            "PATH": os.pathsep.join([str(self.bindir), os.environ["PATH"]]),
            "CALLS": str(self.calls),
            "FAKE_ENGINES": engines,
            "FAKE_CARGO_EXIT": exit_code,
            # 别让宿主上残留的断言位影射到桩里（run_block 会真删掉值为 None 的键）。
            "MODLATTICE_REQUIRE_Z3": None,
            "MODLATTICE_REQUIRE_LEAN": None,
            "MODLATTICE_REQUIRE_ALLOY": None,
        }, cwd=self.root)
        invoked = self.calls.read_text(encoding="utf-8") if self.calls.exists() else ""
        return code, rows, invoked

    def test_three_fresh_ledgers_are_the_only_passed_path(self):
        code, rows, invoked = self.run_recorder("z3 lean alloy")
        self.assertEqual(code, 0, "本块红了就该记状态，不得靠异常打断整条门禁")
        self.assertEqual([row[0] for row in rows], ["fv-real-engine"])
        self.assertEqual(rows[0][1], "PASSED", f"三引擎本轮均重写台账才能算通过：{rows}")
        for engine in ("z3", "lean", "alloy"):
            self.assertIn(engine, rows[0][2], "PASSED 明细要写清是哪几份台账")
        self.assertIn("fv_engine_wiring", invoked)
        self.assertIn("fv_multi_engine_wiring", invoked)

    def test_missing_engine_ledger_is_blocked_never_passed(self):
        # lean 没装：用例自报「未探测到」后返回，跳过不是取证。
        _code, rows, _ = self.run_recorder("z3 alloy")
        self.assertEqual([row[0] for row in rows], ["fv-real-engine"])
        self.assertEqual(rows[0][1], "BLOCKED", "缺引擎却记 PASSED 即把跳过当验收")
        self.assertIn("lean", rows[0][2])
        self.assertIn("z3", rows[0][2], "明细还需列出已取证的引擎，否则无法分辨缺哪个")

    def test_previous_run_ledgers_are_truncated_not_reused(self):
        # 三份上期台账都在且非空，但本轮一份也没重写：不能拿旧产物算本轮取证。
        _code, rows, _ = self.run_recorder("", previous=("z3", "lean", "alloy"))
        self.assertEqual([row[0] for row in rows], ["fv-real-engine"])
        self.assertEqual(rows[0][1], "BLOCKED", "复用上期台账等于拿旧证据冒充本轮")
        self.assertIn("无", rows[0][2])

    def test_engine_failure_is_recorded_failed_and_aborts_the_gate(self):
        # 引擎在场却跑挂：必须 FAILED 并退 1（由门禁收敛），不得降级成 BLOCKED 放过。
        code, rows, _ = self.run_recorder("z3", exit_code="101")
        self.assertEqual(code, 1, "真跑失败就是门禁红，不能被「看起来没事」吞掉")
        self.assertEqual([row[0] for row in rows], ["fv-real-engine"])
        self.assertEqual(rows[0][1], "FAILED")
        self.assertIn("101", rows[0][2])

    def test_default_run_does_not_inject_require_bits(self):
        # 默认不开断言位：否则没装引擎的普通开发机跑门禁会直接报红（环境缺失应 BLOCKED）。
        _code, _rows, invoked = self.run_recorder("z3 lean alloy")
        self.assertNotIn("require:", invoked, "未开开关时不得注入 MODLATTICE_REQUIRE_*")

    def test_switch_on_injects_three_require_bits(self):
        # 开关开⇒注入三个断言位，用例自己把「声称有引擎却没有」报红（与 linux-sandbox 同构）。
        _code, _rows, invoked = self.run_recorder("z3 lean alloy", switch="1")
        for bit in ("Z3", "LEAN", "ALLOY"):
            self.assertIn(f"require: {bit}", invoked, f"开关开时未注入 {bit}")


if __name__ == "__main__":
    unittest.main()
