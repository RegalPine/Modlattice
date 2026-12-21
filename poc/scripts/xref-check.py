#!/usr/bin/env python3
"""阶段 0 出口评审：四向交叉引用校验。

校验四件事（对应分阶段计划 §D1「报告 front-matter ↔ ADR Validation Evidence ↔
规范章节 ↔ crate/测试路径四向可解析」）：

1. 每份 PoC 报告有完整 front-matter，且 crate/测试/正文提到的文件真实存在、引用的规范章节存在；
   `commit` 字段为哈希时（可多个，以「主证据哈希 / 补测哈希」记法并列）必须能在 git 历史中解析（占位「待回填」仅记为提示）。
2. 每份 ADR 记录符合 template.md 字段与 ARCH-015 §4.2 状态词表，Validation Evidence 路径可解析，
   证据里的 commit 哈希真实存在。
3. index.md 台账 ↔ ADR 记录 ↔ POC-RESULTS.md ↔ reports/README.md 四处状态一致。
4. 分级纪律：历史 POC-04~06 仍不得充当 ACCEPTED 的依据；后续实施证据独立关联。

只读检查，不改任何文件。用法：python3 poc/scripts/xref-check.py
"""

import argparse
import glob
import os
import re
import shutil
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--repo", help="待校验仓库根；默认使用脚本所在仓库")
args = parser.parse_args()
REPO = os.path.abspath(args.repo) if args.repo else os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
ROOT = os.path.join(REPO, "poc")
SPEC_DIR = os.path.join(REPO, "docs/specs/17-ARCH-架构细化")
REPORTS = os.path.join(ROOT, "reports")
ADR_DIR = os.path.join(REPO, "docs/adr")
IMPLEMENTATION_ADR_DIR = os.path.join(REPO, "modlattice/docs/adr")

STATUSES = {"PROPOSED", "ACCEPTED", "REJECTED", "DEFERRED", "SUPERSEDED"}
TEMPLATE_SECTIONS = [
    "## Context",
    "## Decision Drivers",
    "## Considered Options",
    "## Decision",
    "## Rationale",
    "## Consequences",
    "## Risks",
    "## Validation Evidence",
    "## Related Documents",
    "## Supersedes / Superseded By",
]

problems = []
notes = []
supplements = []
checked_files = 0


def exists(rel_path):
    return os.path.exists(os.path.join(REPO, rel_path))


def expand(pattern):
    """展开 shell 风格花括号与通配，返回候选路径列表。"""
    out = [pattern]
    while True:
        replaced = False
        for i, p in enumerate(out):
            m = re.search(r"\{([^{}]*)\}", p)
            if m:
                head, rest = p[: m.start()], p[m.end() :]
                opts = [head + o + rest for o in m.group(1).split(",")]
                out[i : i + 1] = opts
                replaced = True
                break
        if not replaced:
            break
    final = []
    for p in out:
        if any(ch in p for ch in "*?"):
            final.extend(sorted(glob.glob(os.path.join(REPO, p))))
        else:
            final.append(p)
    # 仅做字符串层面的仓库相对化；不得用 os.path.relpath(相对输入, REPO)——那会按
    # 当前 CWD 解析，导致从 poc/ 内调用 check.sh 时全部路径走偏。
    normalized = []
    for x in final:
        if os.path.isabs(x) and x.startswith(REPO + os.sep):
            x = x[len(REPO) + 1 :]
        normalized.append(os.path.normpath(x))
    return normalized


def split_list(value):
    return [v.strip().strip("[]") for v in value.split(",") if v.strip().strip("[]")]


def git_commits():
    """仓库内全部 commit 短/长哈希；git 不可用或不在仓库时返回空集（跳过该校验）。"""
    if not shutil.which("git"):
        return set()
    r = subprocess.run(
        ["git", "-C", REPO, "log", "--all", "--format=%h %H"],
        capture_output=True,
        text=True,
    )
    if r.returncode != 0:
        return set()
    out = set()
    for line in r.stdout.splitlines():
        out.update(line.split())
    return out


COMMITS = git_commits()


def adrs_in(text):
    """抽取 ADR 编号，兼容 `ADR-001/002/005` 缩写写法。"""
    found = set()
    for m in re.finditer(r"ADR-(\d{3}(?:/\d{3})*)", text):
        for part in m.group(1).split("/"):
            found.add("MLT-ADR-" + part)
    return found


def load(path):
    try:
        with open(path, encoding="utf-8") as file:
            return file.read()
    except (OSError, UnicodeError) as error:
        problems.append(f"{os.path.relpath(path, REPO)}: 无法读取 → {error}")
        return ""


def section(text, title, whence, required=True):
    """章节必须存在且唯一，截断于下一同级标题，不能用 split 下标掩盖坏记录。"""
    matches = list(re.finditer(r"^## " + re.escape(title) + r"\s*$", text, re.M))
    if len(matches) != 1:
        if required or matches:
            problems.append(f"{whence}: 章节 {title} 缺失或重复（{len(matches)}）")
        return ""
    start = matches[0].end()
    following = re.search(r"^## ", text[start:], re.M)
    return text[start:start + following.start()] if following else text[start:]


def history_status(aid):
    status, filename = adr_status[aid]
    text = load(os.path.join(REPO, filename))
    historical = re.search(r"\|\s*历史 PoC 状态\s*\|\s*(PROPOSED|DEFERRED|ACCEPTED|REJECTED|SUPERSEDED)\s*\|", text)
    return historical.group(1) if historical else status


def adr_files():
    """根台账登记两目录主记录；实施补充不能成为第二份同编号主记录。"""
    files = []
    for directory in (ADR_DIR, IMPLEMENTATION_ADR_DIR):
        for path in sorted(glob.glob(os.path.join(directory, "MLT-ADR-*.md"))):
            text = load(path)
            if re.search(r"\|\s*登记角色\s*\|\s*IMPLEMENTATION_SUPPLEMENT\s*\|", text):
                parent = re.search(r"\|\s*所属 ADR\s*\|\s*(MLT-ADR-\d{3})\s*\|", text)
                if not parent or not glob.glob(os.path.join(ADR_DIR, parent.group(1) + "-*.md")):
                    problems.append(f"{os.path.relpath(path, REPO)}: 实施补充缺有效主记录")
                else:
                    supplements.append((os.path.relpath(path, REPO), parent.group(1)))
                continue
            files.append(os.path.relpath(path, REPO))
    return files


ADR_FILES = adr_files()


# 规范文件名 → 正文；ARCH-NNN → 该文件的小节号集合
SPECS = {}
for fn in sorted(os.listdir(SPEC_DIR)):
    if not fn.endswith(".md"):
        continue
    text = load(os.path.join(SPEC_DIR, fn))
    m = re.search(r"ARCH-(\d{3})", fn)
    if m:
        SPECS[m.group(1)] = set(re.findall(r"^#{2,3}\s+(\d+(?:\.\d+)?)\b", text, re.M))


def check_spec_ref(ref, whence):
    # (?<!FV-)：MLT-FV-ARCH-001 含 ARCH-001 子串，须挡在平台 ARCH 校验之外，防串味假绿。
    m = re.search(r"(?<!FV-)(?:MLT-)?ARCH-(\d{3})\s*§\s*(\d+(?:\.\d+)?)", ref)
    if not m:
        return
    num, sec = m.group(1), m.group(2).rstrip(".")
    if num not in SPECS:
        problems.append(f"{whence}: 引用了不存在的规范 ARCH-{num}")
    elif sec not in SPECS[num]:
        problems.append(f"{whence}: ARCH-{num} §{sec} 章节不存在")


# ---------------------------------------------------------------- 1. 报告
report_adr = {}  # poc 序号 → (结论状态, [ADR], 报告文件名)
adr_status = {}  # 先扫一轮 ADR，供报告侧引用校验
for fn in ADR_FILES:
    head = load(os.path.join(REPO, fn))
    aid = re.search(r"\|\s*ADR ID\s*\|\s*(MLT-ADR-\d{3})\s*\|", head)
    st = re.search(r"\|\s*Status\s*\|\s*(\w+)", head)
    if aid and st and st.group(1) in STATUSES:
        if aid.group(1) in adr_status:
            problems.append(f"{fn}: 重复 ADR 编号 {aid.group(1)}，已有 {adr_status[aid.group(1)][1]}")
        else:
            adr_status[aid.group(1)] = (st.group(1), fn)
for fn in sorted(os.listdir(REPORTS)):
    # FVP1-05: 双位数纳入——旧 poc0 前缀会静默跳过 poc10-* 报告造成假绿，改用 poc\d{2} 匹配。
    if not (re.match(r"poc\d{2}", fn) and fn.endswith(".md")):
        continue
    checked_files += 1
    text = load(os.path.join(REPORTS, fn))
    fm = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not fm:
        problems.append(f"reports/{fn}: 缺 front-matter")
        continue
    fields = dict(re.findall(r"^([^:\n]+):[ \t]*(.*)$", fm.group(1), re.M))
    for key in ("poc", "结论状态", "关联规范", "关联 ADR", "crate", "测试", "commit"):
        if key not in fields:
            problems.append(f"reports/{fn}: front-matter 缺字段「{key}」")

    crates = [c.rstrip("/") for c in split_list(fields.get("crate", ""))]
    tdirst = [d.rstrip("/") for d in split_list(fields.get("测试", ""))]
    for c in crates:
        if not any(exists(x) for x in expand(c)):
            problems.append(f"reports/{fn}: crate 路径不存在 → {c}")
    for d in tdirst:
        if not any(exists(x) for x in expand(d)):
            problems.append(f"reports/{fn}: 测试目录不存在 → {d}")

    for ref in re.findall(r"MLT-ARCH-\d{3}\s*§\s*[\d.]+", fields.get("关联规范", "")):
        check_spec_ref(ref, f"reports/{fn}")

    # 正文提到的 crate 内文件必须真实存在（在任一 crate / 测试目录下）
    for sub in set(re.findall(r"`(?:src|tests|benches)/[a-z0-9_/{}.]+\.rs`", text)):
        p = sub.strip("`")
        pats = expand(p)
        cands = []
        for c in crates + tdirst:
            for real in expand(c):
                for q in pats:
                    cands.append(os.path.join(REPO, real, q))
                    cands.append(os.path.join(REPO, real, os.path.basename(q)))
        for base in set(re.findall(r"`(poc/[a-z0-9_*-]+)", text)):
            for real in expand(base):
                for q in pats:
                    cands.append(os.path.join(REPO, real, q))
                    cands.append(os.path.join(REPO, real, os.path.basename(q)))
        if not any(os.path.exists(x) for x in cands):
            problems.append(f"reports/{fn}: 正文提到的文件不存在 → {p}")

    st = fields.get("结论状态", "")
    if not any(k in st for k in ("已结论", "待验证", "候选")):
        problems.append(f"reports/{fn}: 结论状态不在三态词表 → {st}")
    m = re.search(r"POC-(\d+)", fields.get("poc", ""))
    if not m:
        problems.append(f"reports/{fn}: poc 字段未含 POC-0N")
        continue
    n = int(m.group(1))
    raw_adr_field = fields.get("关联 ADR", "")
    adrs = [f"MLT-ADR-{x}" for x in re.findall(r"MLT-ADR-(\d{3})", raw_adr_field)]
    # 若写了 `MLT-ADR-NNN（STATUS）`，该状态必须与 ADR 记录/台账一致
    for aid, claim in re.findall(r"(MLT-ADR-\d{3})\s*[（(]\s*(PROPOSED|ACCEPTED\*?|DEFERRED|REJECTED|SUPERSEDED)", raw_adr_field):
        if aid in adr_status and history_status(aid) != claim.rstrip("*"):
            problems.append(
                f"reports/{fn}: front-matter 标 {aid}（{claim}）但历史状态为 {history_status(aid)}"
            )
    report_adr[n] = (st, adrs, fn)
    # 分级纪律
    if n <= 3 and "已结论" not in st:
        problems.append(f"reports/{fn}: 出口必须项应为「已结论」→ {st}")
    # FVP1-05: 放宽限定在 4<=n<=6，放行 POC-07~10 置「已结论」，同时保留 POC-04~06 预研保护。
    if 4 <= n <= 6 and "待验证" not in st:
        problems.append(f"reports/{fn}: 预研项应为「待验证」→ {st}")
    if n >= 4 and "后续验证计划" not in text:
        problems.append(f"reports/{fn}: 预研项缺「后续验证计划」段")
    if "已知限制" not in text:
        problems.append(f"reports/{fn}: 缺「已知限制」段（§14.1）")
    commit = fields.get("commit", "").strip().strip("<>")
    # 支持「主证据哈希（说明）/ 补测哈希（说明）」多值记法：抽出字段内全部哈希逐个校验。
    hashes = re.findall(r"\b[0-9a-f]{7,40}\b", commit)
    if hashes:
        for h in hashes:
            if COMMITS and h not in COMMITS:
                problems.append(f"reports/{fn}: commit {h} 在 git 历史中不存在")
    elif "回填" not in commit:
        problems.append(f"reports/{fn}: commit 字段既非哈希也非待回填 → {commit}")
    if fn not in load(os.path.join(REPORTS, "README.md")):
        problems.append(f"reports/README.md: 未索引 {fn}")

# ---------------------------------------------------------------- 2. ADR 记录
for fn in ADR_FILES:
    checked_files += 1
    text = load(os.path.join(REPO, fn))
    aid = re.search(r"\|\s*ADR ID\s*\|\s*(MLT-ADR-\d{3})\s*\|", text)
    if not aid:
        problems.append(f"adr/{fn}: 缺 ADR ID 字段")
        continue
    if not os.path.basename(fn).startswith(aid.group(1)):
        problems.append(f"adr/{fn}: ADR ID {aid.group(1)} 与文件名不一致")
    st = re.search(r"\|\s*Status\s*\|\s*(\w+)", text)
    if not st or st.group(1) not in STATUSES:
        problems.append(f"adr/{fn}: Status 不在 §4.2 五态词表")
        continue
    status = st.group(1)
    for sec in TEMPLATE_SECTIONS:
        section(text, sec.removeprefix("## "), fn)
    rev = next((l for l in text.splitlines() if "可逆性**：" in l), None)
    segment = ""
    if rev:
        segment = rev.split("可逆性**：", 1)[1].split("。", 1)[0].replace("*", "")
    if not any(w in segment for w in ("半可逆", "难逆", "可逆")):
        problems.append(f"adr/{fn}: Consequences 未用§2.4 词表标注可逆性（可逆/半可逆/难逆）")

    ev = section(text, "Validation Evidence", fn)
    for p in sorted(set(re.findall(r"`((?:poc|docs|modlattice)/[^`|]+)`", ev))):
        p = p.split("（")[0].split(" ")[0].rstrip("/.,")
        if "::" in p:  # 形如 file.rs::test_name
            p = p.split("::")[0]
        if p.endswith(")") or "`" in p:
            continue
        if not any(exists(x) for x in expand(p)):
            problems.append(f"adr/{fn}: Validation Evidence 路径不可解析 → {p}")
    if status == "ACCEPTED":
        if not re.search(r"(?:poc/reports|modlattice/docs/implementation)/[A-Za-z0-9_-]+\.md", ev):
            problems.append(f"adr/{fn}: ACCEPTED 但证据未指向验证报告")
        if "待提交后回填" in ev:
            notes.append(f"adr/{fn}: ACCEPTED 但 commit_id 待提交后回填（阶段 0 产物未入库）")
    for line in ev.splitlines():
        if "commit" not in line.lower():
            continue
        for h in re.findall(r"\b[0-9a-f]{7,40}\b", line):
            if COMMITS and h not in COMMITS:
                problems.append(f"adr/{fn}: commit_id {h} 在 git 历史中不存在")
    if status != "ACCEPTED" and "POC-0" not in text and "关联实施批次" not in text:
        problems.append(f"{fn}: 未标注关联 POC 或实施批次")
    historical = re.search(r"\|\s*历史 PoC 状态\s*\|", text)
    if historical and status == "ACCEPTED" and history_status(aid.group(1)) != "ACCEPTED":
        implementation = section(text, "Implementation Evidence", fn)
        if not re.search(r"modlattice/docs/implementation/[A-Za-z0-9_-]+\.md", implementation):
            problems.append(f"{fn}: 后续 ACCEPTED 缺独立实施报告，不能复用历史预研结论")
        for path in re.findall(r"modlattice/docs/implementation/[A-Za-z0-9_-]+\.md", implementation):
            if not exists(path):
                problems.append(f"{fn}: Implementation Evidence 路径不可解析 → {path}")
            elif not load(os.path.join(REPO, path)).strip():
                problems.append(f"{fn}: Implementation Evidence 报告为空 → {path}")

for n, (st, adrs, rfn) in sorted(report_adr.items()):
    for a in adrs:
        if a not in adr_status:
            problems.append(f"reports/{rfn}: 关联 {a} 但未建档（§4.4 编号须有记录文件）")
        elif n >= 4 and history_status(a) == "ACCEPTED":
            problems.append(f"adr/{adr_status[a][1]}: 预研 POC-{n} 关联 ADR 严禁 ACCEPTED")

# ---------------------------------------------------------------- 3. 四处一致
idx = load(os.path.join(ADR_DIR, "index.md"))
idx_rows = {}
for match in re.finditer(r"^\|\s*(MLT-ADR-\d{3})\s*\|[^|]*\|\s*([A-Z*]+)\s*\|", idx, re.M):
    aid, status = match.group(1), match.group(2)
    if aid in idx_rows:
        problems.append(f"index.md: 重复登记 {aid}")
    idx_rows[aid] = status
for aid in sorted(set(adr_status) - set(idx_rows)):
    problems.append(f"index.md: 未登记主记录 {aid}")
# 台账行数期望不写死：从 ARCH-015 §4.4（ADR 编号目录）实抽，确保“新增编号必须先回写 §4.4”这条
# 治理规则（docs/adr/README.md 编号规则 / IMPL-01 §9.3）被自动拦截——只改 index.md 而不回写规范会直接失败。
def adr_catalog_ids():
    hits = sorted(glob.glob(os.path.join(SPEC_DIR, "MLT-ARCH-015*.md")))
    if not hits:
        return None
    text = load(hits[0])
    m = re.search(r"^###\s+4\.4\b.*?(?=^###\s+4\.5\b)", text, re.M | re.S)
    if not m:
        return None
    ids = re.findall(r"^\|\s*(MLT-ADR-\d{3})\s*\|", m.group(0), re.M)
    if len(ids) != len(set(ids)):
        problems.append("ARCH-015 §4.4: 重复编号登记")
    return set(ids)


CATALOG_IDS = adr_catalog_ids()
if CATALOG_IDS is None:
    problems.append("ARCH-015 §4.4 编号目录不可解析（无法校验台账编号）")
elif set(idx_rows) != CATALOG_IDS:
    problems.append(f"index.md: 编号集合与 ARCH-015 §4.4 不一致；缺少 {sorted(CATALOG_IDS - set(idx_rows))}；多出 {sorted(set(idx_rows) - CATALOG_IDS)}")
for filename, parent in supplements:
    if parent not in adr_status or parent not in idx_rows:
        problems.append(f"{filename}: 实施补充缺有效主记录或根台账登记 {parent}")
for aid, shown in sorted(idx_rows.items()):
    body_st = shown.rstrip("*")
    if aid in adr_status:
        real = adr_status[aid][0]
        if real != body_st:
            problems.append(f"index ↔ {aid}: 台账 {shown} vs 记录文件 {real}")
        filename = adr_status[aid][1]
        registered_path = os.path.basename(filename) if filename.startswith("docs/adr/") else filename
        if f"`{registered_path}`" not in idx:
            problems.append(f"index.md: 「逐条 ADR 记录文件」表缺 {aid}")
    elif shown != "PROPOSED":
        problems.append(f"index.md: {aid} 状态 {shown} 却未建档（仅 PROPOSED 允许未建档）")
    # 台账证据位置若非空必须可解析
for m in re.finditer(
    r"^\|\s*(MLT-ADR-\d{3})\s*\|[^|]*\|[^|]*\|[^|]*\|[^|]*\|[^|]*\|\s*([^|]*?)\s*\|", idx, re.M
):
    aid, ev = m.group(1), m.group(2)
    for p in re.findall(r"(?:poc|docs|modlattice)/[^\s`|；（）]+\.md", ev):
        if not exists(p):
            problems.append(f"index.md {aid}: 证据位置不可解析 → {p}")
    for h in re.findall(r"\.md@([0-9a-f]{7,40})", ev):
        if COMMITS and h not in COMMITS:
            problems.append(f"index.md {aid}: 证据 commit {h} 在 git 历史中不存在")

res = load(os.path.join(ROOT, "POC-RESULTS.md"))
# FVP1-05: 去硬编码 !=6，改为报告集合 ↔ POC-RESULTS 行集合双向相等（有行无报告 / 有报告无行皆红）。
declared = {int(x) for x in re.findall(r"^\|\s*POC-(\d+)\s", res, re.M)}
missing_reports = sorted(declared - set(report_adr))
extra_reports = sorted(set(report_adr) - declared)
if missing_reports or extra_reports:
    problems.append(
        f"报告集与 POC-RESULTS 行集不一致：有行无报告 {missing_reports}；有报告无行 {extra_reports}"
    )
for n, (st, adrs, rfn) in sorted(report_adr.items()):
    row = next((l for l in res.splitlines() if l.startswith(f"| POC-{n:02d} ")), None)
    if row is None:
        problems.append(f"POC-RESULTS.md: 缺 POC-{n:02d} 行")
        continue
    want = next((kind for kind in ("已结论", "待验证", "候选") if kind in st), None)
    if want is None:
        problems.append(f"reports/{rfn}: 无法映射结论状态 → {st}")
        continue
    cols = [c.strip() for c in row.split("|")]
    if want not in row:
        problems.append(f"POC-RESULTS.md POC-{n:02d}: 结论状态与报告不一致（报告={want}）")
    if rfn not in row:
        problems.append(f"POC-RESULTS.md POC-{n:02d}: 未指向 {rfn}")
    for a in adrs:
        if a not in adrs_in(row):
            problems.append(f"POC-RESULTS.md POC-{n:02d}: 未列 {a}")
        if a not in idx_rows:
            problems.append(f"index.md: 未出现 {a}（POC-{n:02d} 声明关联）")
        else:
            mapped = {"已结论": "ACCEPTED", "待验证": "DEFERRED", "候选": "PROPOSED"}[want]
            shown = history_status(a) if a in adr_status else idx_rows[a].rstrip("*")
            if shown == "ACCEPTED" and mapped != "ACCEPTED":
                problems.append(f"三态映射冲突: {a} 台账 {shown} vs PoC 结论 {want}")
            if mapped == "ACCEPTED" and shown not in ("ACCEPTED",):
                problems.append(f"三态映射冲突: {a} 台账 {shown} vs PoC 结论 {want}")

# ---------------------------------------------------------------- 4. 风险台账
rl = load(os.path.join(ADR_DIR, "RISK-LEDGER.md"))
ledger = set(re.findall(r"^\|\s*(R-\d+)\s*\|", rl, re.M))
expect = {f"R-{i:03d}" for i in range(1, 11)} | {f"R-{i}" for i in range(1, 12)}
missing = sorted(expect - ledger)
if missing:
    problems.append(f"RISK-LEDGER: 缺编号 {missing}（§15 R-001~R-010 + 计划 §14 R-1~R-6）")
for aid, (status, fn) in sorted(adr_status.items()):
    text = load(os.path.join(REPO, fn))
    if "## Risks" not in text:
        continue
    risks = section(text, "Risks", fn)
    for rid in sorted(set(re.findall(r"\*\*(R-[\d]+)\*\*", risks))):
        if rid not in ledger:
            problems.append(f"adr/{fn}: Risks 引用 {rid} 未在 RISK-LEDGER 登记")

# ---------------------------------------------------------------- 5. FV 轨道纳入（FVP0-09）
# docs/fv 用「完整文档 ID」独立键空间：MLT-FV-ARCH-001 含 ARCH-001 子串，若复用
# :177 的 ARCH-(\d{3}) 会与平台 MLT-ARCH-* 串味造成假绿，故 FV 单列 FVSPECS，
# 并在 check_spec_ref 用 (?<!FV-) 负向前缀把 FV 引用挡在平台校验之外。
# docs/fv 不存在时整段静默 skip（不加 problem），保护无 FV 的 tmp 夹具仓库。
FV_DIR = os.path.join(REPO, "docs/fv")
if os.path.isdir(FV_DIR):
    FVSPECS = {}  # 完整文档 ID → (小节号集合, 文件名)
    adr_fv_seen = {}  # ADR-FV-* 权威决策段：全局唯一（FV-ARCH-ADR-* 为各文档内独立编号，不并入）
    for fn in sorted(os.listdir(FV_DIR)):
        if not fn.endswith(".md"):
            continue
        m = re.match(r"^(MLT-FV(?:-[A-Z]+)*-\d{3})", fn)
        if not m:
            problems.append(f"docs/fv/{fn}: 文件名未以 MLT-FV 完整文档编号开头")
            continue
        doc_id = m.group(1)
        text = load(os.path.join(FV_DIR, fn))
        if doc_id in FVSPECS:
            problems.append(f"docs/fv/{fn}: FV 文档编号 {doc_id} 与 {FVSPECS[doc_id][1]} 重复")
            continue
        FVSPECS[doc_id] = (set(re.findall(r"^#{2,3}\s+(\d+(?:\.\d+)?)\b", text, re.M)), fn)
        meta = re.search(r"\|\s*(?:规范编号|文档编号)\s*\|\s*(MLT-FV[A-Z0-9-]*?\d{3})\s*\|", text)
        if meta and meta.group(1) != doc_id:
            problems.append(f"docs/fv/{fn}: 元数据编号 {meta.group(1)} 与文件名 {doc_id} 不一致")
        for am in re.finditer(r"^#{2,4}\s+(?:MLT-)?ADR-FV-(\d+)\b", text, re.M):
            if am.group(1) in adr_fv_seen:
                problems.append(f"docs/fv/{fn}: ADR-FV-{am.group(1)} 与 {adr_fv_seen[am.group(1)]} 重号")
            else:
                adr_fv_seen[am.group(1)] = fn

    # FV § 引用可解析：扫描面 = docs/plans/*.md + 新 ADR-025/026 全文
    # （docs/fv 本体几乎无带前缀的跨文档 § 引用，真正的 § 引用落在计划与新 ADR）。
    fv_full = re.compile(r"(MLT-FV(?:-[A-Z]+)*-\d{3})\s*§\s*(\d+(?:\.\d+)?)")
    fv_short = re.compile(r"(?<![A-Za-z-])(FV-\d{3})\s*§\s*(\d+(?:\.\d+)?)")
    fv_faces = sorted(glob.glob(os.path.join(REPO, "docs/plans/*.md")))
    fv_faces += sorted(glob.glob(os.path.join(ADR_DIR, "MLT-ADR-025*.md")))
    fv_faces += sorted(glob.glob(os.path.join(ADR_DIR, "MLT-ADR-026*.md")))
    for path in fv_faces:
        whence = os.path.relpath(path, REPO)
        text = load(path)
        refs = list(fv_full.findall(text)) + [("MLT-" + b, s) for b, s in fv_short.findall(text)]
        for doc_id, sec in refs:
            if doc_id not in FVSPECS:
                problems.append(f"{whence}: 引用了不存在的 FV 规范 {doc_id}")
            elif sec not in FVSPECS[doc_id][0]:
                problems.append(f"{whence}: {doc_id} §{sec} 章节不存在")

# ---------------------------------------------------------------- 输出
print(f"交叉引用校验：检查 {checked_files} 个文件（{len(report_adr)} 份报告 + {len(adr_status)} 份 ADR 记录 + 台账）")
print(
    "ADR 状态："
    + ", ".join(f"{a}={adr_status[a][0]}" for a in sorted(adr_status))
)
if notes:
    print("\n提示（不阻断）：")
    for x in notes:
        print("  ·", x)
if problems:
    print(f"\n✗ 发现 {len(problems)} 项问题：")
    for p in problems:
        print("  ✗", p)
    sys.exit(1)
print("\n✓ 四向交叉引用全部可解析；状态四处一致；分级纪律未被违反。")
