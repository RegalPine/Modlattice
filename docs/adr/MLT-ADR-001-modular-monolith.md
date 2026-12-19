# MLT-ADR-001：系统总体架构与模块化单体

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-001 |
| Title | 系统总体架构与模块化单体 |
| Status | ACCEPTED |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §3.1(A-016)/§4.4/§7、MLT-IMPL-01 §3.3/§5.3 |
| 关联 POC | POC-01 |

## Context

架构基线（ARCH-015 §3.1 A-016）已确定 P0 采用模块化单体（Modular Monolith First）。需要 PoC 验证领域内核可脱离 UI/HTTP/MCP/DB 独立编译与测试，并确认依赖方向可被测试强制。同时 IMPL-02 §324/§343 要求工具链（Edition/MSRV/resolver）须经技术 PoC 最终确认。

## Decision Drivers

可测试性（Domain First）、依赖边界可被自动化检查、实现复杂度可控、避免过早微服务化（R-009）。

## Considered Options

- 模块化单体（P0）：✅ 采纳。
- 提前微服务拆分：❌ 违反 ARCH-015 §3.1 A-016 与 R-009。
- 单一扁平 crate：❌ 边界不可测试。

## Decision

P0 采用模块化单体，依赖方向：cli/server → runtime → application → capability → domain(model/schema/kernel)，storage adapter 实现 repository port，禁止循环依赖。领域核心不依赖基础设施。工具链基线采用 `stable 1.99.1` + `edition 2024` + `resolver = "3"`。

## Rationale

POC-01 以纯计算依赖（serde/uuid/thiserror/sha2）编译出完整领域内核，`tests/architecture.rs` 双锁证明边界可自动化维持。

## Consequences

- 阶段 1 F1 按此结构建 `modlattice/` workspace；PoC 依赖隔离不直接晋升。
- **可逆性**：半可逆（单体→服务拆分成本高，但内部边界保留演进空间）。

## Risks

映射 RISK-LEDGER：R-009（抽象过早）、R-004（越界）。由依赖边界测试与单 workspace 缓解。

## Validation Evidence

- 代码：`poc/poc01-domain-core/`、`poc/poc01-tracing-probe/`
- 测试：`cargo test -p poc01-domain-core`（14 项全过，含 architecture 边界测试）
- 报告：`poc/reports/poc01-domain-core.md`（含 criterion 基准与工具链结论）
- commit：d1d5825

## Related Documents

ARCH-015、IMPL-01 §5、IMPL-02；ADR-002、ADR-005。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
