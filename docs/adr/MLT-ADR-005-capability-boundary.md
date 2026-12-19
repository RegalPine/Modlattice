# MLT-ADR-005：Capability 与应用服务边界

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-005 |
| Title | Capability 与应用服务边界 |
| Status | ACCEPTED |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §3.1(A-007)/§4.4/§7、MLT-IMPL-01 §5.3/§7.6、MLT-ARCH-006 |
| 关联 POC | POC-01 |

## Context

需确定应用服务如何组合领域能力、外部访问（Capability/REST/CLI/MCP）如何统一收敛到领域入口而不绕过领域内核（R-004）。

## Decision Drivers

单一能力入口、适配器不可绕过、依赖方向清晰、可测试。

## Considered Options

- 应用服务经 Port 组合领域能力，外部适配器统一经应用服务：✅ 采纳。
- 适配器直接访问领域对象/DB：❌ 违反 R-004 / ARCH-000 约束。

## Decision

应用服务层（`ModelApplicationService`）通过 `ModelStore` Port 组合不变量校验、身份派生、持久化与事件发射等领域能力；领域核心不感知协议与存储。Capability Registry/Executor 与 REST/CLI/MCP 适配器在后续阶段必须收敛到该应用服务入口，不得绕过。

## Rationale

POC-01 `application_service.rs` 证明四能力组合用例可运行、校验失败前置、无 DB 依赖；架构测试锁定领域核心零基础设施依赖。

## Consequences

- 阶段 1 F6 的 Capability Executor 作为适配器→应用服务的唯一通道。
- **可逆性**：半可逆。

## Risks

映射 R-004（越界）、R-005（工具膨胀）：以业务能力组织 Capability，统一入口。

## Validation Evidence

- 代码：`poc/poc01-domain-core/src/service.rs`
- 测试：`tests/application_service.rs`、`tests/architecture.rs`
- 报告：`poc/reports/poc01-domain-core.md`
- commit：d1d5825

## Related Documents

ADR-001、ADR-002；ARCH-006、IMPL-07。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
