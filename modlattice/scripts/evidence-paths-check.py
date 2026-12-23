#!/usr/bin/env python3
"""证据路径可复现核查：tracked 证据文档里写成反引号路径的「现场／落点」，必须在**干净检出**
（只看 git tracked 文件）里可解析；确实不该可解析的，必须逐条登记豁免，且豁免本身要落到证据。

动机（两条已发生的事实）：

1. `MDP0-evidence.md` §10／§11 实测过——`MLT-ADR-027/028` 把 `modlattice/target/gate/*`（gitignore
   的运行期产物）当 Validation Evidence 路径，本地有则绿、干净检出必红，而 `xref-check.py` 只在
   那些产物存在时才发现不了。该轮的**方法学结论**是「任何 ADR／报告的证据路径一律只写已纳入版本
   控制的路径」，但至今只是散文，没有判定器。
2. 本 roadmap 的取证纪律（计划 §阶段 2 引言、B12 §14 口径）只认外部真实副作用；一条在干净检出里
   打不开的路径等于把结论绑到本机状态，与「伪造 PASSED」同源。

判定（只读，不改任何文件）：

- 扫描范围内的路径 token 若在 tracked 文件／目录里解析不到 → 记 violation，退出码 1；
- 豁免来自 `scripts/evidence-paths-exemptions.json`，逐条带 `category`／`reason`，且除
  `gitignored-artifact`（由 `git check-ignore` 现场证明）外一律必须给 `verified_by` —— 这些路径
  本身必须可在 tracked 里解析，否则豁免不成立（自宣布的豁免不算豁免，与 `acceptance-manifest.py`
  的归档豁免同一口径）；
- 豁免条目失效（对应路径已可解析／该 token 已不再出现／`verified_by` 自身解析不到）→ 退出码 2，
  逼着随仓库演进清理台账，而不是让豁免变成永久挡箭牌。

用法：`python3 scripts/evidence-paths-check.py`（从 `modlattice/` 或仓根跑都行）。
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Iterable

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_DIR = Path(__file__).resolve().parent
DEFAULT_EXEMPTIONS = SCRIPT_DIR / "evidence-paths-exemptions.json"

#: 扫描范围：证据文档 + ADR 正文 + 验收快照台账。计划正文／规范章节不算（那些是应然描述）。
DOC_PATTERNS = (
    re.compile(r"^modlattice/docs/implementation/[^/]+-evidence\.md$"),
    re.compile(r"^modlattice/docs/implementation/acceptance/INDEX\.md$"),
    re.compile(r"^docs/adr/MLT-ADR-0\d\d[^/]*\.md$"),
    re.compile(r"^modlattice/docs/adr/MLT-ADR-0\d\d[^/]*\.md$"),
)

#: 只有以这些前缀开头的 token 才当作「仓内路径」声称；`target/debug/…` 之类的口语提及不在此列。
PATH_ANCHORS = (
    "modlattice/", "docs/", "poc/", "crates/", "examples/", "apps/",
    "scripts/", "src/", "tests/", ".github/", "README",
)
#: 含这些字符的 token 是缩写式／通配式提及（如 `poc/reports/poc07~poc10`），不是具体路径声称。
NON_LITERAL = ("*", "{", "…", "～", "~", "（", "=", " ")

CODE_SUFFIXES = ("", ".rs", ".md")
MIN_REASON = 16
CATEGORIES = {
    "gitignored-artifact": "明文标注的运行期产物／本地现场（由 git check-ignore 现场证明）",
    "generated-project-output": "生成工程内的产物路径，随工程生成、不入库",
    "superseded-batch": "已作废批次遗留的历史现场，按 §16 历史不回写保留原文",
    "planned-or-normative": "应然／规划中的落点，句子本身在说它将建在哪里",
    "quoted-source-text": "引述别的文档原文（且同句已给出真实落点）",
    "historical-mention": "描述当时存在／曾误建的位置，同句已写明现址与更正",
    "stale-assertion": "成文断言与现状不符：已就地加注更正并登记债务，不静默删改",
}


def tracked_files(root: Path) -> list[str]:
    out = subprocess.run(["git", "ls-files"], cwd=root, capture_output=True, text=True, check=True)
    return [line for line in out.stdout.splitlines() if line.strip()]


def tracked_dirs(files: Iterable[str]) -> set[str]:
    dirs: set[str] = set()
    for path in files:
        parts = path.split("/")
        for i in range(1, len(parts)):
            dirs.add("/".join(parts[:i]))
    return dirs


def is_docs(path: str) -> bool:
    return any(pattern.match(path) for pattern in DOC_PATTERNS)


def path_tokens(text: str) -> list[tuple[int, str, str]]:
    """从 markdown 正文抽出「被反引号声称存在的路径」→ [(行号, 原文 token, 用于解析的 leaf)]。"""
    found: list[tuple[int, str, str]] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        for match in re.finditer(r"`([^`\n]+)`", line):
            token = match.group(1).strip()
            if not token or token.startswith("$") or any(bad in token for bad in NON_LITERAL):
                continue
            leaf = re.split(r"[:@]", token)[0].rstrip("/")
            if len(leaf) < 4 or not leaf.startswith(PATH_ANCHORS):
                continue
            if not re.search(r"[./]", leaf[1:]):
                continue
            found.append((lineno, token, leaf))
    return found


def resolve(leaf: str, files: list[str], dirs: set[str]) -> str | None:
    """干净检出里能否解析该路径；返回命中的仓库相对路径，解析不到返回 None。

    允许两种常见写法：crate 内相对（`src/e2e/…` 实为 `modlattice/examples/taskflow/src/e2e/…`）
    与模块名省略扩展名（`src/scoped` 实为 `src/scoped.rs`）。
    """
    for candidate in (leaf, *(leaf + suffix for suffix in CODE_SUFFIXES[1:])):
        for path in files:
            if path == candidate or path.endswith("/" + candidate):
                return path
        for directory in dirs:
            if directory == candidate or directory.endswith("/" + candidate):
                return directory + "/"
    return None


def git_ignored(root: Path, leaf: str) -> str | None:
    """按 `git check-ignore` 证明该路径确被忽略；返回命中的仓库相对候选路径。

    必须先试「目录内一个子项」的写法：`/docs/implementation/_raw/`、`dist/` 这类**以斜杠结尾的
    目录专用模式**，对「干净检出里根本不存在的目录」本身不命中（首轮实测就在 worktree 里因此误判
    豁免不成立）。子项探针不依赖目录是否已建出来，因而与本机状态无关。
    """
    for base in (leaf, f"modlattice/{leaf}"):
        for candidate in (f"{base}/.probe", base):
            probe = subprocess.run(
                ["git", "check-ignore", "--no-index", "-q", candidate],
                cwd=root, capture_output=True, text=True,
            )
            if probe.returncode == 0:
                return base
    return None


def load_exemptions(path: Path) -> tuple[list[dict], list[str]]:
    problems: list[str] = []
    if not path.is_file():
        return [], [f"豁免台账缺失：{path}（没有台账就等于没有豁免）"]
    entries = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(entries, list):
        return [], ["豁免台账必须是数组"]
    for index, entry in enumerate(entries):
        where = f"豁免 #{index + 1}"
        if not isinstance(entry, dict):
            problems.append(f"{where}：必须是对象")
            continue
        doc, leaf = entry.get("doc"), entry.get("path")
        category, reason = entry.get("category"), entry.get("reason")
        where = f"{doc} :: {leaf}" if doc and leaf else where
        if category not in CATEGORIES:
            problems.append(f"{where}：category 非法 {category!r}（合法集 {sorted(CATEGORIES)}）")
        if not isinstance(reason, str) or len(reason.strip()) < MIN_REASON:
            problems.append(f"{where}：reason 缺失或短于 {MIN_REASON} 字符，豁免必须可审")
        if category != "gitignored-artifact":
            verified = entry.get("verified_by")
            if not isinstance(verified, list) or not verified:
                problems.append(f"{where}：非 gitignored 类豁免必须给 verified_by（豁免要落到真实证据）")
    return [e for e in entries if isinstance(e, dict)], problems


def evaluate(
    documents: list[tuple[str, str]],
    files: list[str],
    dirs: set[str],
    exempt: dict[tuple[str, str], dict],
    ignored,
) -> tuple[list[str], list[str], dict]:
    """主判定，纯函数：`documents` 为 [(文档仓库相对路径, 正文)]，`ignored` 是 gitignored 证明回调。"""
    violations: list[str] = []
    problems: list[str] = []
    seen: set[tuple[str, str]] = set()
    stats = {"docs": len(documents), "tokens": 0, "exempted": 0}
    for doc, text in documents:
        for lineno, token, leaf in path_tokens(text):
            stats["tokens"] += 1
            if resolve(leaf, files, dirs) is not None:
                continue
            key = (doc, leaf)
            entry = exempt.get(key)
            if entry is None:
                violations.append(f"{doc}:{lineno} 反引号路径在干净检出解析不到 → {token}")
                continue
            seen.add(key)
            if entry.get("category") == "gitignored-artifact":
                if ignored(leaf) is None:
                    problems.append(
                        f"{doc} :: {leaf}：标 gitignored-artifact 但 git check-ignore 不认，豁免不成立")
                    continue
            else:
                for verified in entry.get("verified_by") or []:
                    if resolve(verified, files, dirs) is None:
                        problems.append(f"{doc} :: {leaf}：verified_by 自身解析不到 → {verified}")
            stats["exempted"] += 1
    for key in sorted(set(exempt) - seen):
        problems.append(f"失效豁免（对应路径已可解析或已不出现在文档里，请删条目）：{key[0]} :: {key[1]}")
    return violations, problems, stats


def check(root: Path, exemptions_path: Path) -> tuple[int, list[str], list[str], dict]:
    files = tracked_files(root)
    dirs = tracked_dirs(files)
    entries, ledger_problems = load_exemptions(exemptions_path)
    exempt: dict[tuple[str, str], dict] = {
        (e.get("doc", ""), e.get("path", "")): e for e in entries if e.get("doc") and e.get("path")
    }
    documents = [(path, (root / path).read_text(encoding="utf-8")) for path in files if is_docs(path)]
    violations, problems, stats = evaluate(
        documents, files, dirs, exempt, lambda leaf: git_ignored(root, leaf))
    ledger_problems.extend(problems)

    if ledger_problems:
        return 2, violations, ledger_problems, stats
    if violations:
        return 1, violations, ledger_problems, stats
    return 0, violations, ledger_problems, stats


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=str(REPO_ROOT), help="仓库根目录")
    parser.add_argument("--exemptions", default=str(DEFAULT_EXEMPTIONS), help="豁免台账 JSON 路径")
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    exemptions = Path(args.exemptions)
    if not exemptions.is_absolute():
        exemptions = Path.cwd() / exemptions

    code, violations, problems, stats = check(root, exemptions)
    for line in problems:
        print(f"✗ 台账问题：{line}", file=sys.stderr)
    for line in violations:
        print(f"✗ 不可复现的证据路径：{line}", file=sys.stderr)
    summary = (f"扫描 {stats['docs']} 份 tracked 证据文档、{stats['tokens']} 个路径声称，"
               f"豁免 {stats['exempted']} 条")
    if code == 0:
        print(f"✓ 证据路径可复现核查通过：{summary}，干净检出全部可解析")
    elif code == 1:
        print(f"✗ 存在 {len(violations)} 条不可复现且未登记豁免的证据路径（{summary}）", file=sys.stderr)
    else:
        print(f"✗ 豁免台账不成立，共 {len(problems)} 项（{summary}）", file=sys.stderr)
    return code


if __name__ == "__main__":
    sys.exit(main())
