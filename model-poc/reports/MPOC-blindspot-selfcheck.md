# MPOC-BLIND · 门禁盲区自检（MDP2-07）

- 对应卡：MDP2-07 · 结论：**PASS（三断言全对偶成立）** · 探针：`probes/selfcheck_blindspot.py`
- 机制：`xref-check.py --repo <mktemp 副本>`（真实树零写入；副本非 git 仓库 → 哈希校验自动跳过）。
- 基线：纯净副本 xref → EXIT=0 / **检查 39 个文件**（先 assert 基线绿，否则 canary 无效）。

## 三断言红绿对偶

| 断言 | 操作 | 期望 | 实测 |
|---|---|---|---|
| **C1 盲区** | 副本放**合法** `MPOC-99-decoy.md`（POC-99） | EXIT=0 且计数不变（39→39） | ✅ rc=0, files=39 |
| **C2 开关唯一** | **逐字节相同**内容改名 `poc99-decoy.md`（不补行） | EXIT≠0 且报「有报告无行」 | ✅ rc=1, msg=True |
| **C3 集合仍活** | 另起副本，仅给 `POC-RESULTS.md` 加 `\| POC-98 \|` 行 | EXIT≠0 且报「有行无报告」 | ✅ rc=1, msg=True |

C1 与 C2 用**同一份字节**（`sha256(decoy)==sha256(poc99)`），唯一差异是文件名前缀 → 证 C1 的绿纯粹是 `poc\d{2}` 大小写敏感谓词的**静默盲区**，而非内容合规。

## 防假绿

每断言前 `assert` 注入确实改变副本：C1/C2 断言 reports 目录文件数 +1 且 decoy 文件存在；C2 额外断言与 C1 逐字节同哈希；C3 断言 `POC-RESULTS.md` 的 sha256 与行数**确实变化**（避 MDP0-evidence L60 多字节替换未落盘却报 EXIT=0 的假绿）。

## 关键结论（写进 MDP2-evidence）

> **xref EXIT=0 不构成 P2 验收**。P2 验收 = 各 probe 断言（identity/consistency/mapping/budget）+ jsonl 重算一致。本 canary 仅证明「探针报告前缀被门禁静默跳过」是已知盲区且集合校验仍活，绝不以门禁绿反推探针通过。

## 已知限制

- 自检**不入** `poc/scripts/tests/`（否则 `modlattice/scripts/check.sh:36` 会把 `test_*.py` 纳入门禁＝门禁变更，触 D7）。
- 依赖 `git ls-files` 复制受版本控制文件；副本不含 `.git`，故 commit 哈希类校验被跳过（不影响本次针对的集合/前缀断言）。
