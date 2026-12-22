# REPORTS —— MODEL-P2 探针独立台账（≠ `poc/POC-RESULTS.md`）

> 本台账只登记 `model-poc/reports/MPOC-*.md` 探针报告，**与平台 `poc/POC-RESULTS.md` 完全隔离**。
> 不得把 `MPOC-*` 行加进 `poc/POC-RESULTS.md`（会破坏 `xref-check.py` 的「报告集 ↔ POC-RESULTS 行集」双向相等，令门禁变红）。
> 状态词只用计划 §1.3 三套的 `task_tracking` 七态子集；探针结论用 `PASS / FAIL / NEEDS_MORE_EVIDENCE / BLOCKED`。

| MPOC | 主题 | 报告路径 | 对应卡 | 结论 | 备注 |
|---|---|---|---|---|---|
| MPOC-01 | PoC 编号空间归并 | `reports/MPOC-01-naming-merge.md` | MDP2-01 | PASS | xref 39 文件不变 + 四处不变 |
| MPOC-02 | UML 解析保真 / 身份稳定 | `reports/MPOC-02-uml-parse.md` | MDP2-02 | PASS | 双进程身份一致 + 未知==注入 |
| MPOC-03 | BPMN 解析保真 / 身份稳定 | `reports/MPOC-03-bpmn-parse.md` | MDP2-02 | PASS | 同上 |
| MPOC-04 | C4 解析保真 / 身份稳定 | `reports/MPOC-04-c4-parse.md` | MDP2-02 | PASS | 同上 |
| MPOC-05 | 跨模型映射探针 | `reports/MPOC-05-mapping.md` | MDP2-03 | PASS | 保真度 vs 语义损失分列 |
| MPOC-06 | 跨模型一致性探针 | `reports/MPOC-06-consistency.md` | MDP2-03 | PASS | 冲突召回 == 注入 |
| MPOC-07 | S0~S2 成本基线与统计口径 | `reports/MPOC-07-cost-baseline.md` | MDP2-04 | PASS | 最近秩四分位 + 冷热分池 |
| MPOC-18 | 多维资源预算与有界队列骨架 | `reports/MPOC-18-budget.md` | MDP2-05 | PASS | 超额 BLOCKED 不排队 + 12→3 映射 |
| MPOC-ENG | 引擎复用（转引 poc07~10） | `reports/MPOC-eng-reuse.md` | MDP2-06 | PASS | 无新增求解器探针 |
| MPOC-BLIND | 门禁盲区自检 | `reports/MPOC-blindspot-selfcheck.md` | MDP2-07 | PASS | 三断言 canary + 防假绿 |
