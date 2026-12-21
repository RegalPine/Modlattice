#!/usr/bin/env python3
"""测试证据生成器（MLT-IMPL-01 §8.3 字段 + 分阶段计划「证据机制」）。

做法：执行（或读取）`cargo test --workspace` 的原始输出，按 `Running <target>` 行切分
测试套件，逐条记录 `test <name> ... ok/FAILED`，然后生成
`docs/implementation/F{n}-evidence.md`。

之所以解析文本而不是 libtest 的 `--format json`：JSON 输出仍需 `-Z unstable-options`
（nightly），阶段 1 的工具链基线是 stable（ADR-001 / docs/decisions/toolchain.md），
不允许为出证据把 nightly 引入构建链。

字段严格对齐 MLT-IMPL-01 §8.3：
`commit_id / crate / test_suite / execution_id / test_status / timestamp / 失败详情`。

用法：
    python3 scripts/evidence.py --f F1 --title "F1 Cargo Workspace 与工程骨架"
    python3 scripts/evidence.py --f F1 --log /tmp/raw-test.log --exit-code 0
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "docs" / "implementation"
# WORKSPACE_DIR 是被测 workspace 的根（默认与 ROOT 同＝modlattice 正式工程）。
# 本仓存在第二个独立 workspace `poc/`，为 FV-P1 引擎探针出证据时需显式指向它，
# 否则 crate 归属无法解析（误报「套件归属无法确定」）。
WORKSPACE_DIR = ROOT

RUNNING = re.compile(r"^\s*(?:Running|Doc-tests)\s+(?P<target>.+?)\s*$", re.M)
TEST_LINE = re.compile(
    # libtest 行形态：`test NAME ... ok|FAILED|ignored`，后可跟 ` - KIND`（失败/过滤）
    # 或 `, REASON`（`#[ignore = "reason"]` 打印 `... ignored, reason`）；两者均需计入。
    r"^test\s+(?P<name>.+?)\s\.\.\.\s+(?P<status>ok|FAILED|ignored)(?:\s*[-,]\s*(?P<kind>.*))?$", re.M
)
# 名称必须允许空格：doc-test 行形如
# `test src/identity/mod.rs - identity (line 11) - compile fail ... ok`，只允许单 token 会把它们整个丢掉。
# lib 测试二进制名用下划线（modlattice_storage_sqlite-<hash>），包名用连字符，两者均需识别。
CRATE_RE = re.compile(r"modlattice[-_][a-zA-Z0-9_]+")
RESULT_LINE = re.compile(
    r"^test result:\s+(?P<status>ok|FAILED)\.\s+(?P<passed>\d+)\s+passed;\s+"
    r"(?P<failed>\d+)\s+failed;\s+(?P<ignored>\d+)\s+ignored",
    re.M,
)


def _workspace_targets(cwd: Path | None = None) -> tuple[set[str], dict[str, list[tuple[str, Path, list[str]]]]]:
    """由 Cargo 的真实 workspace 和 target 声明解析包归属，包含自定义 lib/bin/test。"""
    proc = subprocess.run(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
        cwd=(cwd or ROOT), capture_output=True, text=True, check=True,
    )
    metadata = json.loads(proc.stdout)
    members = set(metadata["workspace_members"])
    names: set[str] = set()
    targets: dict[str, list[tuple[str, Path, list[str]]]] = {}
    for package in metadata["packages"]:
        if package["id"] not in members:
            continue
        names.add(package["name"])
        for target in package["targets"]:
            token = target["name"].replace("-", "_")
            targets.setdefault(token, []).append(
                (package["name"], Path(target["src_path"]), target["kind"])
            )
    return names, targets


MEMBER_NAMES, WORKSPACE_TARGETS = _workspace_targets()
DEPS_BIN = re.compile(r"deps[/\\\\]([A-Za-z0-9_-]+)-[0-9a-f]{8,}")
INTEGRATION_OWNER = {
    name: {owner for owner, _, kinds in targets if "test" in kinds}
    for name, targets in WORKSPACE_TARGETS.items()
}
FAILURE_BLOCK = re.compile(r"^---- (?P<name>[^\s]+) stdout ----\n(?P<body>.*?)(?=^\n?---- |\Z)", re.M | re.S)


def run_cargo_test() -> tuple[str, int]:
    env = dict(os.environ, RUST_BACKTRACE="0")
    proc = subprocess.run(
        ["cargo", "test", "--workspace"],
        cwd=WORKSPACE_DIR,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        env=env,
    )
    return proc.stdout.decode("utf-8"), proc.returncode


def git_output(*args: str) -> str:
    proc = subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True
    )
    return proc.stdout.strip() if proc.returncode == 0 else ""


def worktree_digest() -> str:
    """按 Git 文件清单绑定已跟踪和未跟踪内容，不把读盘失败当空工作树。"""
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=ROOT,
                         capture_output=True, text=True, check=True).stdout.strip()
    root = Path(top)
    proc = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                          cwd=root, capture_output=True, check=True)
    digest = hashlib.sha256()
    for raw_name in sorted(set(proc.stdout.split(b"\0")) - {b""}):
        path = root / os.fsdecode(raw_name)
        digest.update(raw_name + b"\0")
        if path.is_symlink():
            data = b"LINK\0" + os.fsencode(os.readlink(path))
        elif path.exists():
            data = b"FILE\0" + path.read_bytes()
        else:
            data = b"DELETED\0"
        digest.update(hashlib.sha256(data).digest())
    return digest.hexdigest()


def crate_of(target: str) -> str:
    """从 `Running` 行余下部分提取 crate 名。

    三种形式都要覆盖：

    * `unittests src/lib.rs (target/debug/deps/modlattice_storage_sqlite-1a2b)`（下划线）
    * `tests/architecture-c14882d4c9c51a10`（文件名不带包名）
    * `Doc-tests modlattice_storage_sqlite`
    """
    head = target.split(" ")[0]
    normalized = head.replace("_", "-")
    if normalized in MEMBER_NAMES:
        return normalized
    bin_hit = DEPS_BIN.search(target)
    token = bin_hit.group(1).replace("-", "_") if bin_hit else Path(head).stem.replace("-", "_")
    candidates = WORKSPACE_TARGETS.get(token, [])
    owners = {owner for owner, _, _ in candidates}
    if head != "unittests" and bin_hit is None:
        owners = INTEGRATION_OWNER.get(token, owners)
    if len(owners) == 1:
        return next(iter(owners))
    # 同名套件以本次二进制的 dep-info 精确确定源文件，不用包名前缀猜测。
    binary_match = re.search(r"\(([^()]+)\)", target)
    if binary_match and bin_hit:
        binary = Path(binary_match.group(1))
        dep_infos = [binary.with_suffix(".d")] if binary.is_absolute() else [
            (ROOT / binary).with_suffix(".d"), (ROOT.parent / binary).with_suffix(".d")
        ]
        for dep_info in dep_infos:
            if not dep_info.is_file():
                continue
            source = dep_info.read_text(encoding="utf-8")
            matched = set()
            for owner, path, _ in candidates:
                if owner not in owners:
                    continue
                try:
                    relative = path.relative_to(ROOT).as_posix()
                except ValueError:
                    try:
                        relative = path.relative_to(WORKSPACE_DIR).as_posix()
                    except ValueError:
                        relative = path.as_posix()
                if str(path) in source or relative in source:
                    matched.add(owner)
            if len(matched) == 1:
                return next(iter(matched))
    return "unknown"


def suite_of(target: str) -> str:
    """测试套件名：内联单测 / 集成测试文件名 / doc-test。"""
    head = target.split(" ")[0]
    if head == "unittests":
        return "units"
    if head == "Doc-tests" or head.replace("_", "-") in MEMBER_NAMES:
        return "doc"
    return Path(head).stem.split("-")[0]


def toolchain() -> tuple[str, str, str]:
    def run(*args: str) -> str:
        return subprocess.run(
            list(args), capture_output=True, text=True, cwd=ROOT
        ).stdout.strip()

    # `rustc --print host` 不是合法项（需 host-tuple，跨版本又不稳定），改用 -vV 的 host 行。
    verbose = run("rustc", "-vV")
    host = next((line.split(":", 1)[1].strip() for line in verbose.splitlines()
                 if line.startswith("host:")), "")
    return run("cargo", "--version"), run("rustc", "--version"), host


def parse(raw: str) -> list[dict]:
    rows: list[dict] = []
    marks = [(m.start(), m.group("target")) for m in RUNNING.finditer(raw)]
    marks.append((len(raw), ""))
    for idx in range(len(marks) - 1):
        start, target = marks[idx]
        end, _ = marks[idx + 1]
        chunk = raw[start:end]
        failures = {m.group("name"): m.group("body").strip() for m in FAILURE_BLOCK.finditer(chunk)}
        for line in TEST_LINE.finditer(chunk):
            name = line.group("name")
            rows.append(
                {
                    "crate": crate_of(target),
                    "suite": suite_of(target),
                    "target": target,
                    "test": name,
                    "status": line.group("status").upper(),
                    "detail": failures.get(name, ""),
                }
            )
    return rows


def validate_log(raw: str, rows: list[dict], exit_code: int) -> list[str]:
    """完整套件汇总和命令退出码共同证明测试完成，未执行不能视为通过。"""
    problems = []
    if exit_code != 0:
        problems.append(f"测试命令退出码：{exit_code}")
    marks = list(RUNNING.finditer(raw))
    if not marks:
        problems.append("没有执行任何可识别测试套件")
    for index, mark in enumerate(marks):
        end = marks[index + 1].start() if index + 1 < len(marks) else len(raw)
        chunk = raw[mark.start():end]
        summaries = list(RESULT_LINE.finditer(chunk))
        cases = list(TEST_LINE.finditer(chunk))
        if len(summaries) != 1:
            problems.append(f"套件汇总缺失或重复：{mark.group('target')}")
            continue
        summary = summaries[0]
        counts = {key: int(summary.group(key)) for key in ("passed", "failed", "ignored")}
        actual = {"passed": 0, "failed": 0, "ignored": 0}
        for case in cases:
            actual[{"ok": "passed", "failed": "failed", "ignored": "ignored"}[case.group("status").lower()]] += 1
        if actual != counts:
            problems.append(f"套件逐条结果与汇总不符：{mark.group('target')}")
        if summary.group("status") != "ok" or counts["failed"]:
            problems.append(f"套件测试失败：{mark.group('target')}")
        if crate_of(mark.group("target")) == "unknown":
            problems.append(f"套件归属无法确定：{mark.group('target')}")
    if any(r["status"] == "FAILED" for r in rows):
        problems.append("存在失败用例")
    return problems


def main() -> int:
    global MEMBER_NAMES, WORKSPACE_TARGETS, INTEGRATION_OWNER, WORKSPACE_DIR
    ap = argparse.ArgumentParser()
    ap.add_argument("--f", required=True, help="子阶段编号，如 F1")
    ap.add_argument("--title", default="", help="子阶段标题")
    ap.add_argument("--log", help="已有的 cargo test 原始输出文件；缺省时现场执行")
    ap.add_argument("--append", help="附加说明文件（Markdown 片段），拼接在表格之后")
    ap.add_argument("--exit-code", type=int, help="捕获日志对应的原始测试命令退出码")
    ap.add_argument(
        "--workspace-dir",
        help="被测 cargo workspace 根目录（默认 modlattice）；为 poc/ 等第二 workspace 出证据时指定",
    )
    args = ap.parse_args()

    # 快照 → 若走 --workspace-dir 会重写下列模块级全局，须在 return 前恢复，避免跨调用泄漏。
    saved = (MEMBER_NAMES, WORKSPACE_TARGETS, INTEGRATION_OWNER, WORKSPACE_DIR)

    if args.workspace_dir:
        WORKSPACE_DIR = Path(args.workspace_dir).resolve()
        MEMBER_NAMES, WORKSPACE_TARGETS = _workspace_targets(WORKSPACE_DIR)
        INTEGRATION_OWNER = {
            name: {owner for owner, _, kinds in targets if "test" in kinds}
            for name, targets in WORKSPACE_TARGETS.items()
        }

    if args.log and args.exit_code is None:
        print("✗ 读取日志必须同时提供原始命令 --exit-code。", file=sys.stderr)
        return 1
    try:
        if args.log:
            raw, exit_code = Path(args.log).read_bytes().decode("utf-8"), args.exit_code
        else:
            raw, exit_code = run_cargo_test()
        log_digest = hashlib.sha256(raw.encode("utf-8")).hexdigest()
        tree_digest = worktree_digest()
    except (OSError, UnicodeError, subprocess.CalledProcessError) as error:
        print(f"✗ 无法读取或执行测试：{error}", file=sys.stderr)
        MEMBER_NAMES, WORKSPACE_TARGETS, INTEGRATION_OWNER, WORKSPACE_DIR = saved
        return 1
    raw = re.sub(r"\x1b\[[0-9;]*m", "", raw).replace("\r\n", "\n")
    rows = parse(raw)
    problems = validate_log(raw, rows, exit_code)

    commit = git_output("rev-parse", "--short", "HEAD") or "UNCOMMITTED"
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    nonce = f"{os.getpid():05d}-{datetime.now(timezone.utc).strftime('%H%M%S')}"
    execution_id = f"EXEC-{commit}-{nonce}"

    by_crate: dict[str, dict[str, int]] = {}
    for r in rows:
        agg = by_crate.setdefault(r["crate"], {"total": 0, "ok": 0, "failed": 0, "ignored": 0})
        agg["total"] += 1
        agg[{"ok": "ok", "failed": "failed", "ignored": "ignored"}[r["status"].lower()]] += 1

    results = RESULT_LINE.findall(raw)
    passed = sum(int(p) for _, p, _, _ in results)
    failed = sum(int(f) for _, _, f, _ in results)

    cargo_v, rustc_v, host = toolchain()
    # 标题里重复写子阶段号时剔掉：成文已是「F2 测试证据：<主题>」。
    title = args.title or ""
    for prefix in (f"{args.f} ", args.f):
        if title.startswith(prefix):
            title = title[len(prefix):]
            break
    lines = [
        f"# {args.f} 测试证据{('：' + title) if title else ''}",
        "",
        f"- execution_id：`{execution_id}`",
        f"- commit_id：`{commit}`",
        f"- worktree_digest：`{tree_digest}`",
        f"- 原始日志 SHA-256：`{log_digest}`",
        f"- 命令退出码：`{exit_code}`",
        f"- test_status：{'FAILED' if problems else 'PASSED'}",
        *[f"- 诊断：{problem}" for problem in problems],
        f"- timestamp：`{ts}`",
        f"- 工具链：`{cargo_v}` / `{rustc_v}` / host `{host}`",
        f"- `cargo test --workspace` 汇总：{passed} passed / {failed} failed",
        "",
        "## 按 crate 汇总",
        "",
        "| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |",
        "|---|---|---:|---:|---:|---:|---|",
    ]
    for crate, agg in sorted(by_crate.items()):
        status = "PASSED" if agg["failed"] == 0 else "FAILED"
        lines.append(
            f"| `{crate}` | 全套件合计 | {agg['total']} | {agg['ok']} | {agg['failed']} | "
            f"{agg['ignored']} | {status} |"
        )

    lines += [
        "",
        "## 逐条用例",
        "",
        "| commit_id | crate | test_suite | target | execution_id | test | test_status | timestamp | 失败详情 |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for r in rows:
        detail = r["detail"].replace("\n", " ⏎ ").replace("|", "\\|")
        if len(detail) > 300:
            detail = detail[:300] + "…"
        lines.append(
            f"| `{commit}` | `{r['crate']}` | `{r['suite']}` | `{r['target']}` | `{execution_id}` | "
            f"`{r['test']}` | {r['status']} | {ts} | {detail or '—'} |"
        )

    if args.append and Path(args.append).exists():
        lines += ["", Path(args.append).read_text(encoding="utf-8").strip()]

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out = OUT_DIR / f"{args.f}-evidence.md"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"已生成 {out}：{len(rows)} 条用例，"
          f"{passed} passed / {failed} failed，execution_id={execution_id}")
    MEMBER_NAMES, WORKSPACE_TARGETS, INTEGRATION_OWNER, WORKSPACE_DIR = saved
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
