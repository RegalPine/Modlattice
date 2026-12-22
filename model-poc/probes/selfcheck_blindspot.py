#!/usr/bin/env python3
"""门禁盲区自检（MDP2-07 / MPOC-BLIND）。

对 `xref-check.py --repo <mktemp 副本>`（真实树零写入）跑三断言红绿对偶，证明
「xref 对 MPOC-* 前缀的绿」是**静默盲区**而非「合规」，且报告↔行集合校验仍活着：

- C1 盲区：副本 `poc/reports/` 放**合法** `MPOC-99-decoy.md`（POC-99）→ xref 仍 EXIT=0
  且「检查 N 个文件」计数**不变**（谓词 re.match 以 `poc` + 双数字 行首锁定时大小写敏感 → MPOC 被跳过）。
- C2 开关唯一：**逐字节相同**内容改名 `poc99-decoy.md`（仍不补 POC-RESULTS 行）→ EXIT≠0
  且报「有报告无行」（证 C1 的绿纯粹是前缀盲区，非内容合规）。
- C3 集合仍活：另起一份副本，仅给 `POC-RESULTS.md` 追加 `| POC-98 |` 行（不建报告）→
  EXIT≠0 且报「有行无报告」。

防假绿：每断言前 `assert` 注入确实改变副本内容（文件数 / 目标文件 sha256 变了）——
避 MDP0-evidence L60「多字节替换未落盘却报 EXIT=0」的假绿。原始 stdout 落 `_raw/mdp2-blindspot-*.log`。
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)                 # model-poc/
REPO = os.path.dirname(ROOT)                 # 仓库根
RAW = os.path.join(ROOT, "evidence", "_raw")
XREF = os.path.join(REPO, "poc", "scripts", "xref-check.py")

# 合法 POC-99 报告（能穿过 front-matter 检查、注册进 report_adr，触发「有报告无行」）
DECOY = """---
poc: POC-99
结论状态: 已结论
关联规范: 无
关联 ADR: 无
crate: poc/poc-probe-common
测试: poc/poc-probe-common/tests
commit: 待回填
---

# POC-99 盲区诱饵

## 已知限制
本文件是门禁盲区自检诱饵，非真实探针。

## 后续验证计划
无，自检用后即删。
"""


def make_copy(dst):
    """把仓库**受版本控制**的文件复制到 dst（不含 .git/target 等 gitignore 物）。"""
    files = subprocess.run(["git", "-C", REPO, "ls-files", "-z"],
                           capture_output=True, text=True, check=True).stdout.split("\0")
    for rel in files:
        if not rel:
            continue
        s = os.path.join(REPO, rel)
        d = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(d), exist_ok=True)
        shutil.copy2(s, d)
    # xref 需以 --repo 指向此目录；非 git 仓库 -> COMMITS 空 -> 跳过哈希校验（副本无 .git）
    return dst


def run_xref(repo):
    p = subprocess.run([sys.executable, XREF, "--repo", repo],
                       capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


def file_count_reports(repo):
    d = os.path.join(repo, "poc", "reports")
    return len([f for f in os.listdir(d) if f.endswith(".md")])


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()[:16] if os.path.exists(path) else "ABSENT"


def save_log(name, text):
    os.makedirs(RAW, exist_ok=True)
    open(os.path.join(RAW, name), "w", encoding="utf-8").write(text)


def main():
    results, ok = {}, True

    # 基线：纯净副本应 EXIT=0，取「检查 N 个文件」
    base = tempfile.mkdtemp(prefix="mdp2-blind-base-")
    make_copy(base)
    rc0, out0 = run_xref(base)
    baseline_files = _count_phrase(out0)
    assert rc0 == 0, f"pristine copy unexpectedly RED:\n{out0[-800:]}"
    save_log("mdp2-blindspot-green.log", f"[baseline rc={rc0}]\n{out0}")

    # C1 盲区：放合法 MPOC-99-decoy.md -> 仍绿 + 计数不变
    c1 = tempfile.mkdtemp(prefix="mdp2-blind-c1-")
    make_copy(c1)
    before = file_count_reports(c1)
    c1_path = os.path.join(c1, "poc", "reports", "MPOC-99-decoy.md")
    open(c1_path, "w", encoding="utf-8").write(DECOY)
    assert file_count_reports(c1) == before + 1, "C1 注入未落盘（防假绿）"   # 防假绿
    assert sha(c1_path) != "ABSENT", "C1 decoy 文件缺失（防假绿）"
    rc1, out1 = run_xref(c1)
    c1_files = _count_phrase(out1)
    c1_pass = (rc1 == 0 and c1_files == baseline_files)
    results["C1_blindspot"] = {"rc": rc1, "files": c1_files, "baseline": baseline_files,
                               "PASS": c1_pass}
    ok = ok and c1_pass

    # C2 开关唯一：逐字节相同内容改名 poc99-decoy.md -> 红 +「有报告无行」
    c2 = tempfile.mkdtemp(prefix="mdp2-blind-c2-")
    make_copy(c2)
    before2 = file_count_reports(c2)
    poc_path = os.path.join(c2, "poc", "reports", "poc99-decoy.md")
    open(poc_path, "w", encoding="utf-8").write(DECOY)               # 与 C1 同一份字节
    assert file_count_reports(c2) == before2 + 1, "C2 注入未落盘（防假绿）"
    assert sha(poc_path) == sha(c1_path), "C1/C2 内容非逐字节相同（盲区对照失效）"
    rc2, out2 = run_xref(c2)
    c2_pass = (rc2 != 0 and "有报告无行" in out2)
    results["C2_prefix_switch"] = {"rc": rc2, "has_msg": "有报告无行" in out2, "PASS": c2_pass}
    ok = ok and c2_pass

    # C3 集合仍活：仅加 POC-RESULTS 行 -> 红 +「有行无报告」
    c3 = tempfile.mkdtemp(prefix="mdp2-blind-c3-")
    make_copy(c3)
    pres = os.path.join(c3, "poc", "POC-RESULTS.md")
    before_sha, before_lines = sha(pres), _lines(pres)
    with open(pres, "a", encoding="utf-8") as fh:
        fh.write("\n| POC-98 | 假行 | 自检 | 无 | 已结论 |\n")
    assert sha(pres) != before_sha and _lines(pres) > before_lines, "C3 注入未生效（防假绿）"
    rc3, out3 = run_xref(c3)
    c3_pass = (rc3 != 0 and "有行无报告" in out3)
    results["C3_set_live"] = {"rc": rc3, "has_msg": "有行无报告" in out3, "PASS": c3_pass}
    save_log("mdp2-blindspot-red.log",
             f"[C1 rc={rc1} files={c1_files}]\n[C2 rc={rc2}]\n{out2[-600:]}\n"
             f"[C3 rc={rc3}]\n{out3[-600:]}")

    for d in (base, c1, c2, c3):
        shutil.rmtree(d, ignore_errors=True)

    print(json.dumps({"selftest": "PASS" if ok else "FAIL",
                      "baseline_files": baseline_files, "checks": results,
                      "note": "xref EXIT=0 不构成 P2 验收；本 canary 证明 MPOC 前缀是盲区且集合校验仍活"},
                     ensure_ascii=False, indent=1))
    return 0 if ok else 1


def _count_phrase(out):
    m = re.search(r"检查\s*(\d+)\s*个文件", out)
    return int(m.group(1)) if m else None


def _lines(p):
    return len(open(p, encoding="utf-8").read().splitlines())


if __name__ == "__main__":
    raise SystemExit(main())
