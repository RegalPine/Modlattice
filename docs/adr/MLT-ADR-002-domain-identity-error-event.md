# MLT-ADR-002：核心领域模型与资产身份

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-002 |
| Title | 核心领域模型与资产身份（含统一错误与领域事件） |
| Status | ACCEPTED |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §7/§8.3、MLT-IMPL-03、MLT-14-01 §9.3、MLT-ARCH-014 §8.3 |
| 关联 POC | POC-01 |

## Context

需确定核心领域身份类型（AssetId/ModelId/SchemaId/ProjectId/RevisionId/VersionId/BaselineId）的稳定语义、统一错误分类与领域事件结构，且身份不得依赖文件路径/显示名称（ARCH-015 §8.3）。

## Decision Drivers

身份稳定性、可序列化、可测试、错误可分类传播、与契约权威一致。

## Considered Options

- 内容哈希 / UUID 驱动身份：✅ 采纳（路径与名称无关）。
- 文件路径或显示名驱动身份：❌ 违反 ARCH-015 §8.3。
- 自造错误分类：❌ 违反 MLT-14-01 §9.3 唯一权威。

## Decision

- 身份：newtype 包装 UUID，`from_content()` 由规范化内容确定性派生（UUIDv5 风格）；`now_v7()` 用于时间有序随机身份。
- 错误：`ErrorCategory` 严格对齐 MLT-14-01 §9.3 的 11 类 L1；L2 稳定错误码对齐 MLT-ARCH-014 §8.3；错误携带可选定位 path。
- 事件：`DomainEvent` 为纯数据、serde 序列化、含 `EventId` 供 Outbox 去重。

## Rationale

POC-01 `identity_independent_of_element_insertion_order`、`error_taxonomy`（11 类稳定）、`event_serde`（往返）三组测试验证语义。事件结构另经基准量化选型代价：`event_emit` 三档基准显示纯发射 ≈ 0.37 µs/事件（≈ 2.7 M 事件/s）、含 `serde_json` 序列化 ≈ 0.57 µs/事件，且 1,000→10,000 单位成本持平（线性），即本 ADR 采纳的「纯数据 + `EventId` 去重」事件形态不构成 ARCH-005 §6.2 Outbox 的性能瓶颈（瓶颈在事务提交侧，见 ADR-004）。

## Consequences

- 阶段 1 F2 正式实现领域内核时沿用此结构与权威引用；资产身份格式属难逆基础决策，须做历史资产兼容性治理。
- **可逆性**：难逆（影响资产身份格式）。

## Risks

映射 R-004；错误分类不得偏离 MLT-14-01 权威（若未来改由机器可读契约承载枚举，本 ADR 权威源随之转移，见项目记忆决策）。

## Validation Evidence

- 代码：`poc/poc01-domain-core/src/{identity,error,event}.rs`
- 测试：`tests/{domain_rules,error_taxonomy,event_serde}.rs`
- 基准：`benches/domain.rs` 的 `event_emit` 组（仅发射 / 发射+序列化 / 端到端 `create_model` 三档归因）
- 报告：`poc/reports/poc01-domain-core.md`
- commit：d1d5825（身份/错误/事件主体证据）/ 5dc8ee9（事件发射吞吐基准补入）

## Related Documents

ADR-001、ADR-005；MLT-14-01 §9.3、MLT-ARCH-014 §8.3。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
