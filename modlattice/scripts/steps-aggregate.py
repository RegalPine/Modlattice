#!/usr/bin/env python3
"""跨 runner 门禁记录的聚合与终判入口（主计划阶段 3「聚合」，阶段 4 的第一合取支）。

动机：`steps-merge.py`（合并规则）与 `acceptance-manifest.py`（终判）早就存在，但全仓
**没有任何调用点**——计划 line 55 要求的「各 runner 快照 → 合并 → 终判断言 verdict=PASSED」
从来没有触发入口。这与 MLT-ADR-031 第二轮登记的「记录器有实现但无触发入口」同型：工具在，
没人跑，于是聚合语义只存在于散文里。本脚本把它变成一条可执行、可失败、可复核的链。

固化的规则（每条都是本脚本的判定，不是注释）：

- **绝对路径**：合并结果与 `acceptance.json` 一律落绝对路径，相对路径直接拒（计划 line 55
  点名要规避 relpath/CWD 陷阱——历史上 `--steps` 相对路径会让终判读到另一份文件）。
- **同一产出方的陈旧快照不参与**：同一目录里同一 host 有多份快照时只取最新 stamp，其余在输出
  里点名弃用；否则一次历史 PASSED 会永久掩盖今天没跑的事实。这里故意以「目录＋host」为一组
  而不是全局 host：CI 里同一个 OS 会跑多个 job（check／linux-sandbox／desktop-native…），
  它们的 `host` 同名但记录的是各自开关下的专项步骤，全局取新会把别的 job 刚产出的证据丢掉。
  因此 `--collect` 递归子目录，一个 artifact 一个子目录的布局下每个产出方各贡献一份。
- **跨 commit 混合需理由**：各 runner 的 `commit=` 不一致时默认拒绝聚合（B12 实施项 8
  要求证据绑定同次运行），确要混合必须给 `--mixed-commits-ok "理由"`，理由写进输出可 grep。
- **不吞退出码**：`steps-merge.py` 退 2（同键互斥状态需人工裁决）时原样退出 2 且不落盘，
  绝不拿「取末条」代替裁决；终判 verdict 非 PASSED 时按 `acceptance-manifest.py` 的真实
  退出码退出（BLOCKED=2／FAILED=1），不把红洗成绿。`--require-passed` 同时断言
  `verdict=PASSED` 与 `exit_code=0`（主计划阶段 3 写明的两个合取支）。
- **空集合不是通过**：一份快照都没收集到即退出 1，不产出可被误读的 verdict。

退出码：0 = 聚合完成且总验收 PASSED；1 = 用法/输入错误，或总验收 FAILED；2 = 需人工裁决的
冲突，或总验收 BLOCKED。
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS = ROOT / "scripts"
MERGE = SCRIPTS / "steps-merge.py"
MANIFEST_SCRIPT = SCRIPTS / "acceptance-manifest.py"
DEFAULT_MANIFEST = SCRIPTS / "acceptance-manifest.json"
LEDGER_DEFAULT = ROOT / "docs" / "implementation" / "RUN-LEDGER.md"
ACCEPTANCE_DIR = ROOT / "docs" / "implementation" / "acceptance"

# 复用 merge 的命名规则作为唯一真源，避免两处对「什么算合法快照」各写一套。
_spec = importlib.util.spec_from_file_location("steps_merge", MERGE)
MERGE_MODULE = importlib.util.module_from_spec(_spec)
assert _spec.loader is not None
_spec.loader.exec_module(MERGE_MODULE)
NAME_RE = MERGE_MODULE.NAME_RE


class AggregateError(Exception):
    """输入/用法问题（退出码 1）：与「需人工裁决」（2）和「总验收未过」（透传）区分。"""


def _absolute(path: Path, flag: str) -> Path:
    """强制绝对路径：相对路径在 CI 里会静默指向另一个目录，是终判最容易失真的地方。

    本脚本给子进程固定 `cwd=ROOT`，因此调用方的相对路径与真正被读的绝对路径可能不是
    同一个文件（历史教训见 `--steps` 相对路径让终判读到另一份快照）。宁可报错也不猜。
    """
    if not path.is_absolute():
        raise AggregateError(f"{flag} 必须是绝对路径（当前 {path}）：相对路径会让终判读到别的文件")
    return path


def discover(collect_dirs: list[Path], explicit: list[Path]) -> tuple[list[Path], list[str]]:
    """收集快照：显式文件 ＋ 各目录（含子目录）里的 `steps-*.tsv`。

    递归是为了接住 `actions/download-artifact` 的默认布局（每个 artifact 一个同名子目录），
    同时保留「按目录分组取新」所需的产出方信息。

    返回目录里命名不合规的文件为「已排除」清单，而不是直接拒绝整次聚合：本仓
    `docs/implementation/acceptance/` 里有命名规则建立之前的早期快照，一律报错会让聚合
    在真数据上跑不起来。不合规记录绝不进合并（不能拿身份不明的行当证据），但必须
    逐条点名弃用，否则等于悄悄缩小证据集。
    """
    found: list[Path] = []
    excluded: list[str] = []
    for path in explicit:
        if not path.is_file():
            raise AggregateError(f"--input 指定的快照读不到：{path}")
        found.append(path)
    for directory in collect_dirs:
        if not directory.is_dir():
            raise AggregateError(f"--collect 目录不存在：{directory}（artifact 是否已下载？）")
        candidates = sorted(item for item in directory.rglob("*.tsv") if item.is_file())
        for stray in candidates:
            if not stray.name.startswith("steps-"):
                continue
            if NAME_RE.match(stray.name):
                found.append(stray)
            else:
                excluded.append(f"排除 {stray.name}：命名不合 steps-<host>-<stamp>-<commit>.tsv，"
                                "身份不明的记录不进合并")
    return found, excluded


def newest_per_host(paths: list[Path]) -> tuple[list[Path], list[str]]:
    """同一产出目录（＝一个 job/artifact）同一 host 只留最新一轮，返回（入选, 弃用说明）。

    分组故意带上父目录：CI 下载区里每个 artifact 占一个子目录，同名 host 的不同 job
    贡献的是各自开关下的专项步骤，归为一组会谎报「这一轮没跑」。只有同一目录里的
    多轮才真的是陈旧关系。
    """
    best: dict[tuple[Path, str], Path] = {}
    notes: list[str] = []
    for path in paths:
        identity = MERGE_MODULE.identity_from_name(path.name)
        group = (path.parent, identity["host"])
        current = best.get(group)
        if current is None:
            best[group] = path
            continue
        current_stamp = MERGE_MODULE.identity_from_name(current.name)["stamp"]
        if identity["stamp"] > current_stamp:
            best[group] = path
            notes.append(f"弃用 {current.name}：{group[0].name}/{identity['host']} 有更新一轮 {path.name}")
        else:
            notes.append(f"弃用 {path.name}：{group[0].name}/{identity['host']} 已取更新的一轮 {current.name}")
    return sorted(best.values(), key=lambda item: (str(item.parent), item.name)), notes


def check_commits(chosen: list[Path], reason: str | None) -> list[str]:
    """跨 runner 的 commit 必须一致，否则证据不属同次运行；混合需显式理由。"""
    by_commit: dict[str, list[str]] = {}
    for path in chosen:
        identity = MERGE_MODULE.identity_from_name(path.name)
        by_commit.setdefault(identity["commit"], []).append(identity["host"])
    if len(by_commit) == 1:
        return [f"commit={next(iter(by_commit))} hosts={'／'.join(sorted(next(iter(by_commit.values()))))}"]
    if not reason or not reason.strip():
        detail = "；".join(f"{commit}←{'／'.join(sorted(hosts))}" for commit, hosts in sorted(by_commit.items()))
        raise AggregateError(
            f"收集到的快照跨 {len(by_commit)} 个 commit（{detail}）：证据未绑定同次运行，"
            "拒绝聚合。确需混合用 --mixed-commits-ok \"理由\"（理由会写进输出供复核）"
        )
    detail = "；".join(f"{commit}←{'／'.join(sorted(hosts))}" for commit, hosts in sorted(by_commit.items()))
    return [f"混合 commit（已给理由：{reason.strip()}）：{detail}"]


def run(argv: list[str]) -> subprocess.CompletedProcess[str]:
    """真跑子进程并回显，退出码一律原样透传（自测靠的就是这个真实退码）。"""
    proc = subprocess.run(argv, capture_output=True, text=True, cwd=str(ROOT))
    if proc.stdout:
        sys.stdout.write(proc.stdout)
    if proc.stderr:
        sys.stderr.write(proc.stderr)
    return proc


def aggregate(args: argparse.Namespace) -> tuple[int, list[str]]:
    """主流程，返回（退出码, 摘要行）。"""
    summary: list[str] = []
    # 先把用法校完：路径不合法时必须先报路径错，不能被「没收到快照」这种次要现象掩盖。
    out = _absolute(Path(args.out), "--out")
    acceptance = _absolute(Path(args.acceptance), "--acceptance")
    manifest = _absolute(Path(args.manifest), "--manifest")
    ledger = _absolute(Path(args.ledger), "--ledger")
    for item in args.collect:
        _absolute(Path(item), "--collect")
    for item in args.input:
        _absolute(Path(item), "--input")

    explicit = [Path(item) for item in args.input]
    collected, excluded = discover([Path(item) for item in args.collect], explicit)
    summary.extend(excluded)
    if not collected:
        raise AggregateError(
            "没有收集到任何 steps 快照（--collect/--input 都为空或未命中）："
            "空集合不能当作通过，先确认各 runner 是否真产出了 tracked 快照"
        )
    chosen, dropped = newest_per_host(collected)
    summary.extend(dropped)
    summary.extend(check_commits(chosen, args.mixed_commits_ok))

    out.parent.mkdir(parents=True, exist_ok=True)

    merge_argv = [sys.executable, str(MERGE), "--out", str(out), "--ledger", str(ledger)]
    for path in chosen:
        merge_argv += ["--input", str(path)]
    merge_argv += [f"--resolve={item}" for item in args.resolve]
    merge_argv += [f"--note={item}" for item in args.note]
    proc = run(merge_argv)
    if proc.returncode != 0:
        # 冲突（2）与用法错（1）都由 merge 打印了双方原文，这里只补一句处置方向。
        if proc.returncode == 2:
            summary.append("合并冲突未裁决：已按退出码 2 退出，未产出终判（不得手改快照来「对齐」）")
        else:
            summary.append("合并失败：未产出终判")
        for line in summary:
            print(f"· {line}")
        return proc.returncode, summary
    if not out.is_file():
        raise AggregateError(f"合并声称成功却没写出文件：{out}")

    manifest_argv = [sys.executable, str(MANIFEST_SCRIPT), "--manifest", str(manifest),
                     "--steps", str(out), "--write", str(acceptance)]
    verdict = run(manifest_argv)
    code = verdict.returncode
    fields = run([sys.executable, str(MANIFEST_SCRIPT), "--manifest", str(manifest),
                  "--steps", str(out), "--field", "verdict"])
    exit_field = run([sys.executable, str(MANIFEST_SCRIPT), "--manifest", str(manifest),
                      "--steps", str(out), "--field", "exit_code"])
    reported = fields.stdout.strip()
    recorded_exit = exit_field.stdout.strip()
    summary.append(f"merged={out}（keys={sum(1 for line in out.read_text(encoding='utf-8').splitlines() if line and not line.startswith('#'))}）")
    summary.append(f"acceptance={acceptance} verdict={reported or '未回读'} exit_code={recorded_exit or '未回读'}")
    if args.require_passed:
        # 计划 line 55 的终判断言有两个合取支：`--field verdict`=PASSED 且 `--field exit_code`=0。
        # 只断一个会漏掉「verdict 与 exit_code 不一致」这类工具自身退化。两个值都是从写出的
        # acceptance.json 旁边回读的真数据，不是本脚本自己推的。
        failures = []
        if reported != "PASSED":
            failures.append(f"verdict={reported or '（未回读）'}")
        if recorded_exit != "0":
            failures.append(f"exit_code={recorded_exit or '（未回读）'}")
        if failures:
            summary.append("--require-passed 断言 verdict=PASSED 且 exit_code=0，实测 "
                           + '／'.join(failures) + "：总验收未过")
            # 保留终判自己的退出码（BLOCKED=2／FAILED=1）以便区分成因；但断言不成立时
            # 必须非零退出——否则「退了 0 但断言不满足」会把红洗成绿。
            if code == 0:
                code = 1
                summary.append("终判退了 0 但断言不成立（矛盾）：按断言抬为 1，不沉默放行")
    for line in summary:
        print(f"· {line}")
    if not acceptance.is_file():
        raise AggregateError(f"终判声称完成却没写出 {acceptance}")
    payload = json.loads(acceptance.read_text(encoding="utf-8"))
    summary.append(f"回读 acceptance.verdict={payload.get('verdict')} exit_code={payload.get('exit_code')}")
    return code, summary


def build_parser() -> argparse.ArgumentParser:
    """参数定义单独抽出，让行为守卫能走同一套 argparse 配置而不是手拼 Namespace。"""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--collect", action="append", default=[],
                        help=f"存放 steps 快照的目录（可重复；默认建议 {ACCEPTANCE_DIR.relative_to(ROOT)}）")
    parser.add_argument("--input", action="append", default=[], help="显式快照文件（可重复）")
    parser.add_argument("--out", default=str(ROOT / "target" / "gate" / "steps-merged.tsv"),
                        help="合并结果落盘路径（必须绝对）")
    parser.add_argument("--acceptance", default=str(ROOT / "target" / "gate" / "acceptance.json"),
                        help="终判结果落盘路径（必须绝对）")
    parser.add_argument("--manifest", default=str(DEFAULT_MANIFEST), help="验收清单（默认仓库清单）")
    parser.add_argument("--ledger", default=str(LEDGER_DEFAULT), help="运行台账（透传 steps-merge.py）")
    parser.add_argument("--resolve", action="append", default=[], help="透传 steps-merge.py：KEY=STATUS")
    parser.add_argument("--note", action="append", default=[], help="透传 steps-merge.py：KEY=依据")
    parser.add_argument("--mixed-commits-ok", default=None,
                        help="允许跨 commit 混合的书面理由（不给即拒绝聚合）")
    parser.add_argument("--require-passed", action="store_true",
                        help="CI 终档：断言 verdict=PASSED，非 PASSED 一律非零退出，不降级")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        code, _ = aggregate(args)
    except AggregateError as error:
        print(f"✗ {error}", file=sys.stderr)
        return 1
    print(f"AGGREGATE_EXIT={code}")
    return code


if __name__ == "__main__":
    sys.exit(main())
