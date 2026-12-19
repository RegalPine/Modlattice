# MLT-ADR-010：Traceability 与 Evidence

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-010 |
| Title | 追溯关系与证据登记 |
| Status | ACCEPTED（图遍历深度、证据分级与归档子项 DEFERRED） |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §9、MLT-ARCH-014 §8.1/§8.3、MLT-IMPL-01 §8.3 |
| 关联 POC | POC-03 |

## Context

产品核心承诺是「需求→模型→产出物→执行→证据」的闭环可追溯（IMPL-01 §8.3 要求测试证据关联 commit_id / crate / test_suite / execution_id / timestamp / 失败详情）。阶段 0 需验证：追溯关系能否以最小存储模型承载并查询、执行记录状态口径从何而来、证据登记能否做到可校验完整性。

## Decision Drivers

追溯链可查询且不需要递归图引擎、执行状态口径唯一（不自造）、证据可按内容摘要复核、与两阶段写入共享事务边界、不越界实现阶段 4+ 的证据治理。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| 边表（from/to/kind）+ 定长两跳查询 | `traces(from_id,to_id,kind)`，`REQ_MODEL` → `MODEL_ARTIFACT` | 极简、无图依赖、可在单事务内写入 | 深度固定，变长路径需后续扩展 |
| 递归 CTE / 图数据库 | 任意深度遍历 | 表达力强 | ❌ 阶段 0 无需求证据；引入引擎属过早抽象（R-009） |
| 把追溯信息塞进模型正文 | 无额外表 | ❌ 破坏内容寻址稳定性，且无法按执行/证据维度检索 |
| 自造执行状态枚举 | 贴合本地实现 | ❌ 违反 ARCH-014 §8.1 权威口径，制造第五套状态 |

## Decision

1. **追溯关系 = 带类型的边表**：`TraceEdge { from: AssetId, to: AssetId, kind: TraceKind }`，`TraceKind ∈ {REQ_MODEL, MODEL_ARTIFACT, MODEL_MODEL}`（端口层字符串口径与存储一致）。`TraceRepository::trace_from_requirement()` 返回 `TraceChain { models, artifacts }`，即**两跳定长**（Requirement→Model→Artifact）。阶段 0 不引入递归遍历、环检测与图引擎（DEFERRED）。
2. **执行记录状态口径唯一**：`ExecutionStatus` 严格转录 **MLT-ARCH-014 §8.1 的 11 态**（`ACCEPTED/PENDING/AUTHORIZED/REJECTED/RUNNING/CANCEL_REQUESTED/CANCELLED/TIMED_OUT/NEEDS_RECOVERY/SUCCEEDED/FAILED`），并实现**终态锁定**——进入终态后 `update_status` 必须以 `Conflict` + `EXECUTION_TERMINAL_LOCKED` 拒绝改写。ARCH-011 §7.3 的第四套口径**仅登记不并入**（RISK-LEDGER R-1，裁决留对应阶段）。
3. **Evidence Registry 独立于执行记录**：`EvidenceRecord { evidence_id, execution_id, content_hash, uri }`，`register/verify/list_for_execution`；`verify` 以 SHA-256 复核正文，摘要不符即判假证据，未登记返回 `NotFound`。证据正文本身走 `ContentStore` 内容寻址，DB 只存指针与摘要。
4. **同事务/同边界原则**：追溯边与证据登记与模型提交共享同一存储与备份单元（`VACUUM INTO` 快照即可连带恢复追溯与证据，PoC 已验证）。
5. **DEFERRED 子项**：变长/任意深度追溯查询、证据分级与可信度、长期归档与保留策略、跨工程/服务端追溯聚合——均留阶段 4+（生成与执行证据真正产生后）裁决，本 ADR 不预设。

## Rationale

`poc03-repo-testkit` 的 `traceability`、`execution_records`、`evidence_registry` 三组用例在 **rusqlite / sqlx / diesel 三个适配器上同时通过**，说明该最小口径不绑定任何驱动特性，可随存储迁移。`poc03-repo-rusqlite/tests/backup.rs` 进一步证明：从快照恢复后，追溯链（1 条）、执行记录（`Succeeded` 可读且终态锁定）、证据登记（1 条可 `verify`）全部保持可用——追溯与证据确实与主库同生命周期。

## Consequences

- 阶段 1 直接沿用边表与 `TraceKind` 口径；新增关系类型须扩展 `TraceKind` 并保持存储字符串一致。
- 执行状态不得再出现新枚举来源；若 ARCH-011 §7.3 口径最终胜出，本 ADR 需更新并触发台账复审。
- 证据格式（`content_hash` 为 SHA-256 十六进制）属长期资产格式，变更须走迁移治理。
- **可逆性**：边表结构**半可逆**（可加索引/扩展 kind，不改既有边语义）；执行状态口径与证据摘要算法为**难逆**（跨阶段引用、影响已生成证据的可复核性）。

## Risks

- 两跳定长无法覆盖未来更深链路（如 Requirement→Model→Artifact→TestRun），须在阶段 4 复审，届时可能扩展为递归查询——本 ADR 的 DEFERRED 子项即为此预留。
- 证据 `uri` 未定义 scheme 与鉴权语义（阶段 0 只保证可登记可校验）。
- 映射 RISK-LEDGER：**R-5**（语义级追溯链全库断裂，本 PoC 仅建立单库最小样例）、R-006（增量生成覆盖用户代码，Ownership 由 POC-06 预研）、R-010（Golden Project 必须留真实 Evidence）、R-1（执行状态第四套口径，仅登记不裁决）、R-009（不做图引擎过早抽象）。

## Validation Evidence

- 端口：`poc/poc03-repo-port/src/lib.rs`（`TraceEdge`/`TraceKind`/`TraceChain`/`TraceRepository`、`ExecutionRecord`/`ExecutionStatus`/`ExecutionRepository`、`EvidenceRecord`/`EvidenceRepository`）
- 测试：`poc/poc03-repo-testkit/src/lib.rs` 的 `traceability` / `execution_records` / `evidence_registry`，经 `run_conformance` 在 `poc03-repo-rusqlite`、`poc03-repo-sqlx`、`poc03-repo-diesel` 三件上全绿；`poc03-repo-rusqlite/tests/backup.rs` 验证恢复后可用
- 报告：`poc/reports/poc03-repository-traceability.md` §3、§4.1
- commit：d1d5825

## Related Documents

ADR-004（Repository Adapter 与两阶段协议）、ADR-014（存储技术与备份单元）、ADR-002（`AssetId` 身份与错误分类）；ARCH-014 §8.1/§8.3、ARCH-015 §9、IMPL-01 §8.3。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（追溯深度与证据治理子项待阶段 4+ 复审）
