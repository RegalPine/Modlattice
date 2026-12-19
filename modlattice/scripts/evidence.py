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
    python3 scripts/evidence.py --f F1 --log /tmp/raw-test.log   # 复用已捕获的输出
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "docs" / "implementation"

RUNNING = re.compile(r"^\s*(?:Running|Doc-tests)\s+(?P<target>.+?)\s*$", re.M)
TEST_LINE = re.compile(
    r"^test\s+(?P<name>.+?)\s\.\.\.\s+(?P<status>ok|FAILED|ignored)(?:\s*\-\s*(?P<kind>.*))?$", re.M
)
# 名称必须允许空格：doc-test 行形如
# `test src/identity/mod.rs - identity (line 11) - compile fail ... ok`，只允许单 token 会把它们整个丢掉。
# lib 测试二进制名用下划线（modlattice_storage_sqlite-<hash>），包名用连字符，两者均需识别。
CRATE_RE = re.compile(
    r"modlattice[-_](kernel|model|schema|repository|storage[-_]sqlite|capability|application|runtime)"
)
RESULT_LINE = re.compile(
    r"^test result:\s+(?P<status>ok|FAILED)\.\s+(?P<passed>\d+)\s+passed;\s+"
    r"(?P<failed>\d+)\s+failed;\s+(?P<ignored>\d+)\s+ignored",
    re.M,
)


def _integration_owner() -> dict[str, str]:
    """集成测试文件干 → 归属 crate（`Running tests/architecture-<hash>` 不带包名）。"""
    mapping: dict[str, str] = {}
    for path in list((ROOT / "crates").glob("*/tests/**/*.rs")) + list(
        (ROOT / "examples").glob("*/tests/**/*.rs")
    ):
        # 两种路径形状一致：[crates|examples]/<member>/tests/<file>.rs，parts[1] 即成员目录名
        parts = path.relative_to(ROOT).parts
        if len(parts) >= 2:
            mapping.setdefault(path.stem, parts[1])
    return mapping


def _member_names() -> set[str]:
    """workspace 成员包名（含示例 crate）：`Running unittests` 行不带包名，只能靠表子集反推。"""
    names: set[str] = set()
    for manifest in list((ROOT / "crates").glob("*/Cargo.toml")) + list(
        (ROOT / "examples").glob("*/Cargo.toml")
    ):
        for line in manifest.read_text(encoding="utf-8").splitlines():
            if line.strip().startswith("name ="):
                names.add(line.split("=", 1)[1].strip().strip('"'))
                break
    return names


MEMBER_NAMES = _member_names()
DEPS_BIN = re.compile(r"deps/([A-Za-z0-9_]+)-[0-9a-f]{8,}")


INTEGRATION_OWNER = _integration_owner()
FAILURE_BLOCK = re.compile(r"^---- (?P<name>[^\s]+) stdout ----\n(?P<body>.*?)(?=^\n?---- |\Z)", re.M | re.S)


def run_cargo_test() -> str:
    env = dict(os.environ, RUST_BACKTRACE="0")
    proc = subprocess.run(
        ["cargo", "test", "--workspace"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env=env,
    )
    return proc.stdout + proc.stderr


def git_output(*args: str) -> str:
    proc = subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True
    )
    return proc.stdout.strip() if proc.returncode == 0 else ""


def crate_of(target: str) -> str:
    """从 `Running` 行余下部分提取 crate 名。

    三种形式都要覆盖：

    * `unittests src/lib.rs (target/debug/deps/modlattice_storage_sqlite-1a2b)`（下划线）
    * `tests/architecture-c14882d4c9c51a10`（文件名不带包名）
    * `Doc-tests modlattice_storage_sqlite`
    """
    hit = CRATE_RE.search(target)
    if hit:
        return hit.group(0).replace("_", "-")
    # 非 modlattice_* 的 workspace 成员（如示例 crate taskflow）：从 deps 二进制名
    # 反推表子集。`taskflow-<hash>` 与 `taskflow_golden_project-<hash>` 都归 taskflow。
    bin_hit = DEPS_BIN.search(target)
    if bin_hit:
        token = bin_hit.group(1)
        candidates = [
            name for name in MEMBER_NAMES if token.replace("-", "_").startswith(name.replace("-", "_"))
        ]
        if candidates:
            return max(candidates, key=len)
    stem = Path(target.split(" ")[0]).stem.split("-")[0]
    return INTEGRATION_OWNER.get(stem, stem) or "unknown"


def suite_of(target: str) -> str:
    """测试套件名：内联单测 / 集成测试文件名 / doc-test。"""
    head = target.split(" ")[0]
    if head == "unittests":
        return "units"
    if head == "Doc-tests" or CRATE_RE.fullmatch(head) or head.startswith("modlattice"):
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
                    "test": name,
                    "status": line.group("status").upper(),
                    "detail": failures.get(name, ""),
                }
            )
    return rows


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--f", required=True, help="子阶段编号，如 F1")
    ap.add_argument("--title", default="", help="子阶段标题")
    ap.add_argument("--log", help="已有的 cargo test 原始输出文件；缺省时现场执行")
    ap.add_argument("--append", help="附加说明文件（Markdown 片段），拼接在表格之后")
    args = ap.parse_args()

    raw = Path(args.log).read_text(encoding="utf-8") if args.log else run_cargo_test()
    rows = parse(raw)
    if not rows:
        print("✗ 未解析到任何测试条目，拒绝生成空证据。", file=sys.stderr)
        return 1

    commit = git_output("rev-parse", "--short", "HEAD") or "UNCOMMITTED"
    ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    nonce = f"{os.getpid():05d}-{datetime.now(timezone.utc).strftime('%H%M%S')}"
    execution_id = f"EXEC-{commit}-{nonce}"

    by_crate: dict[str, dict[str, int]] = {}
    for r in rows:
        agg = by_crate.setdefault(r["crate"], {"total": 0, "ok": 0, "failed": 0, "ignored": 0})
        agg["total"] += 1
        agg[{"ok": "ok", "FAILED": "failed", "ignored": "ignored"}[r["status"].lower()]] += 1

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
        "| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for r in rows:
        detail = r["detail"].replace("\n", " ⏎ ").replace("|", "\\|")
        if len(detail) > 300:
            detail = detail[:300] + "…"
        lines.append(
            f"| `{commit}` | `{r['crate']}` | `{r['suite']}` | `{execution_id}` | "
            f"`{r['test']}` | {r['status']} | {ts} | {detail or '—'} |"
        )

    if args.append and Path(args.append).exists():
        lines += ["", Path(args.append).read_text(encoding="utf-8").strip()]

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out = OUT_DIR / f"{args.f}-evidence.md"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"✓ 已生成 {out.relative_to(ROOT.parent.parent)}：{len(rows)} 条用例，"
          f"{passed} passed / {failed} failed，execution_id={execution_id}")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
