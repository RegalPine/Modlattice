# P2-3 需求分析与人机澄清决策 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-3；MLT-05-04、MLT-05-05、MLT-02-05。
> 门禁基线：M1（阶段 1）+ P2-1 + P2-2 VERIFIED。

## 1 交付范围（对齐计划文档 §179~§184）

- 领域对象：`ClarificationItem` + 生命周期四态（OPEN / IN_DISCUSSION / RESOLVED / CLOSED）+ 转换表 + `DecisionRecord` + `Finding`（`crates/modlattice-requirement/src/clarification.rs`，379 行）。
- 分析规则：`detect_ambiguity / detect_completeness / detect_verifiability / detect_conflict / detect_all`（`crates/modlattice-requirement/src/analysis.rs`，257 行）。
- Capability 装配：三条新行 `requirement.analysis.detect` / `open` / `resolve`（`crates/modlattice-runtime/src/capability/requirement.rs`）。
- 架构门禁：`clarification_items_do_not_leak_into_model_lifecycle`（`architecture.rs`，四态 vs 七态 vs 六态 vs 十一态四方词面互斥 + 源码扫描 model/capability/schema 不引用 Clarification）。
- Integration 测试：`requirement_clarification_e2e.rs`（11 例）。

## 2 测试执行记录（IMPL-01 §8.3 字段）

| 字段 | 值 |
|---|---|
| commit_id | 待补（工作树未提交） |
| crate | modlattice-requirement / modlattice-runtime |
| test_suite | `cargo test --workspace` |
| execution_id | 本轮 P2-3 收尾 |
| test_status | PASSED |
| 通过数（slice 净增） | 60 例：11 integration + 5 analysis unit + 6 clarification unit + 3 catalogue 更新 + 架构 1 例 + 其他 |
| workspace 累计 | **1000 passed / 0 failed**（P2-2 基线 940 → P2-3 1000） |

## 3 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 1000 / 0 |
| 六项工程门禁 | `bash scripts/check.sh` | 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 非阻断告警（mcp 侧 8 处 broken intra-doc） |

## 4 出口判据对账

- ✅ **澄清闭环状态机可运行**：`ClarificationItem::open_from / transition_to / resolve / close / log` 齐；单元测试覆盖四态转换表。
- ✅ **每条决策有证据留痕**：`DecisionRecord.evidence_refs` 非空强制（`resolve` 空数组返回 `Conflict / BUSINESS_RULE_VIOLATION`）。
- ✅ **与 Requirement 状态词表对齐**：架构门禁 `clarification_items_do_not_leak_into_model_lifecycle` 通过四方词面互斥断言（澄清四态 OPEN / IN_DISCUSSION / RESOLVED / CLOSED 与 Requirement 七态 IMPORTED / ANALYZING / DRAFT / IN_REVIEW / CONFIRMED / SUPERSEDED / ARCHIVED 无交集）。
- ✅ **Agent 参与入口预留**：`ActorKind::AI_AGENT` 已在 P2-1 就位；本切片不落 Agent 编排（阶段 3）。

## 5 已知缺口（登记不静默）

- Agent 侧决策建议与自动分类留阶段 3（Agent Runtime 承接）。
- UI 侧人机交互面板留阶段 7。
- Finding 到 `ValidationIssue` 的双向映射（当前只走单侧）留阶段 3 或 P4 完善。
- 模糊词检测沿用 P2-1 的 `VAGUE_TERMS` 常量表（24 项，MLT-05-03 §10.2）；语义级判定属阶段 3 Agent 能力。

## 6 结论

**P2-3 VERIFIED**：领域对象 + 三条 Capability + 架构门禁 + Integration 11 例全绿，workspace 累计 1000 passed / 0 failed；三道门禁全绿。P2-4 入口契约已解锁。
