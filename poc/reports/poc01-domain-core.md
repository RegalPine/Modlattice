---
poc: POC-01
主题: Domain Core（领域内核 / 统一错误 / 领域事件 / 模块边界）
结论状态: 已结论
关联规范: [MLT-ARCH-015 §7, MLT-IMPL-01 §3.2/§4/§7.2, MLT-14-01 §9.3]
关联 ADR: [MLT-ADR-001, MLT-ADR-002, MLT-ADR-005]
crate: poc/poc01-domain-core/, poc/poc01-tracing-probe/
测试: poc/poc01-domain-core/tests/, poc/poc01-tracing-probe/tests/
commit: d1d5825
---

# POC-01 验证报告：Domain Core

## 1. 验证目标（回指 ARCH-015 §7）

验证 Rust 领域内核能否在不依赖具体 UI、HTTP、MCP 或数据库实现的情况下提供统一领域能力：定义 Domain Kernel、核心领域对象、Application/Domain Service、统一错误模型、领域事件，并验证模块依赖边界与独立单元测试。

## 2. 环境与工具链指纹

- OS / arch：macOS (darwin 25.5.0) / aarch64
- rustc / cargo：1.99.1 (stable, 2026-10)
- edition：2024，resolver：3
- 关键依赖实测版本（`cargo tree`）：serde 1.0.230、serde_json 1.0.154、uuid 1.29.3、thiserror 1.0.69、sha2 0.10.9、tracing 0.1.45、tracing-subscriber 0.3.24、criterion 0.5.1

## 3. 验证内容与方法

| ARCH-015 §7.2 项 | 实现 | 测试 |
|---|---|---|
| 定义 Domain Kernel | `poc01-domain-core` crate（无基础设施依赖） | `tests/architecture.rs` |
| 核心领域对象 | `model.rs`：Model/ModelElement（最小 Project+Task 集） | `tests/domain_rules.rs` |
| Application/Domain Service | `service.rs`：`ModelApplicationService` 经 `ModelStore` Port 组合 ≥2 领域能力；`ModelValidator` 领域服务 | `tests/application_service.rs` |
| 统一错误模型 | `error.rs`：`ErrorCategory`(11，对齐 MLT-14-01 §9.3) + `DomainError`(分类/错误码/路径) | `tests/error_taxonomy.rs` |
| 领域事件 | `event.rs`：`DomainEvent`(serde)、`EventId` | `tests/event_serde.rs` |
| 模块依赖边界 | 依赖白名单（仅 serde/serde_json/uuid/thiserror/sha2） | `tests/architecture.rs` 双锁 |
| 领域核心独立单测 | 全部测试无 DB/网络 | 14 项（+ tracing-probe 1 项） |
| tracing 待验证依赖 | `poc01-tracing-probe` JSON 输出 | `tests/tracing_json.rs` |

## 4. 结果与证据

- **测试**：`cargo test -p poc01-domain-core -p poc01-tracing-probe` → **15 项全部通过，0 失败**（domain-core 14：`domain_rules` 5 + `application_service` 3 + `architecture` 2 + `error_taxonomy` 2 + `event_serde` 2；tracing-probe 1：`tracing_json`）。
  - 领域规则：空版本/空元素/重复元素 key 分别产出稳定分类与可定位路径；有效模型通过。
  - 应用服务：校验→身份派生→持久化→事件发射四能力组合成功；校验失败前置、不产生副作用事件。
  - 身份确定性：同 schema 下元素插入顺序不影响内容哈希与派生身份（证明身份非路径/名称驱动，ARCH-015 §8.3）。
  - 架构边界：清单段无 rusqlite/sqlx/axum/rmcp/tauri/clap；源码无相应 `use`。
  - tracing：JSON 输出可解析，`fields` 保留 model_id/category/execution_id（对齐 IMPL-01 §8.3 证据字段）。
- **基准**（criterion，`cargo bench -p poc01-domain-core --bench domain`，mean）：

| 场景 | 规模 | mean |
|---|---|---|
| validate（不变量校验） | 1,000 元素 | ≈ 72 µs |
| validate | 10,000 元素 | ≈ 657–713 µs |
| content_hash（规范化+SHA256） | 1,000 元素 | ≈ 321 µs |
| content_hash | 10,000 元素 | ≈ 3.24 ms |

  结论：校验近似线性（10× 元素 → ~9× 耗时）；即使 10,000 元素模型，校验 <1ms、内容哈希 ~3ms，远低于 MLT-02-04 §4.1「典型模型 Schema 验证 P95 ≤ 2s」预算，无 R-001「过度复杂」性能风险。

## 5. 选型结论

1. **Rust 领域内核方向可行**：纯计算依赖即可表达领域对象、稳定错误分类、领域事件与应用服务编排，且完全脱离 DB/协议/UI 编译与测试。→ 支撑 ADR-001 模块化单体、ADR-002 身份/错误/事件、ADR-005 能力边界（应用服务经 Port 组合领域能力）。
2. **tracing 可用作结构化日志**（IMPL-01 §4「待验证依赖」）：`tracing`+`tracing-subscriber` JSON 分层满足可观测性与证据字段要求，验证通过。
3. **工具链结论（RISK-LEDGER R-7 / IMPL-02 §324/§343）**：`stable 1.99.1` + `edition 2024` + `resolver 3` 实测可完整构建 POC-01，建议作为阶段 1 `modlattice/` 基线（最终以 ADR-001 决策段为准）。

## 6. 已知限制（§14.1）

- Port 为内存桩，真实 Repository 属 POC-03/阶段 1。
- 身份派生用内容哈希构造 UUIDv5 风格（简化版），阶段 1 需按 ARCH 资产身份正式化。
- criterion 采用缩短的 warm-up/measurement 以适配 PoC 时限，非产品级基准（绝对 SLA 属 CONS-012 实施承接）。

## 7. 风险映射

- R-004（Agent 越过领域边界）：应用服务统一入口 + 架构边界测试缓解。
- R-009（技术抽象过早）：单 workspace、最小对象集、不拆微服务。
- R-001（模型过度复杂）：仅 Project+Task，基准验证线性可扩展。
- R-007 无关；tracing 相关见 R-002 之外。

## 8. ADR 更新说明

- ADR-001：填充 POC-01 依赖边界证据与工具链结论（可推进 ACCEPTED）。
- ADR-002：身份/错误(11 类)/事件结构与序列化证据（可推进 ACCEPTED）。
- ADR-005：应用服务组合领域能力、统一入口证据（可推进 ACCEPTED）。

## 9. 下一阶段进入条件

- POC-01 通过 → 可进入 POC-02（依赖 poc01 的 identity/error 类型）。
- 进入阶段 1 F2（Domain Kernel 正式实现）的规范依据齐备。
