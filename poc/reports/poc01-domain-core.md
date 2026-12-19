---
poc: POC-01
主题: Domain Core（领域内核 / 统一错误 / 领域事件 / 模块边界）
结论状态: 已结论
关联规范: [MLT-ARCH-015 §7, MLT-IMPL-01 §3.2/§4/§7.2, MLT-14-01 §9.3]
关联 ADR: [MLT-ADR-001, MLT-ADR-002, MLT-ADR-005]
crate: poc/poc01-domain-core/, poc/poc01-tracing-probe/
测试: poc/poc01-domain-core/tests/, poc/poc01-tracing-probe/tests/
commit: d1d5825（主体证据）/ 5dc8ee9（事件发射吞吐基准补入）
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
- **基准**（criterion，`cargo bench -p poc01-domain-core --bench domain`，mean / 中位吞吐）：

不变量校验与内容哈希（`domain_core` 组）：

| 场景 | 规模 | mean |
|---|---|---|
| validate（不变量校验） | 1,000 元素 | ≈ 72 µs |
| validate | 10,000 元素 | ≈ 657–713 µs |
| content_hash（规范化+SHA256） | 1,000 元素 | ≈ 321 µs |
| content_hash | 10,000 元素 | ≈ 3.24 ms |

  结论：校验近似线性（10× 元素 → ~9× 耗时）；即使 10,000 元素模型，校验 <1ms、内容哈希 ~3ms，远低于 MLT-02-04 §4.1「典型模型 Schema 验证 P95 ≤ 2s」预算，无 R-001「过度复杂」性能风险。

事件发射吞吐（`event_emit` 组，三档归因，`Throughput::Elements`；本小节由 commit 5dc8ee9 补入，对应计划 §B1 明列的「事件发射吞吐」证据）：

| 档位 | 规模 | mean | 吞吐 | 单位成本 |
|---|---|---|---|---|
| ① 仅发射（`EventId::new()` + 枚举构造 + `Vec::push`） | 1,000 事件 | ≈ 371.5 µs | ≈ 2.69 Melem/s | ≈ 0.37 µs/事件 |
| ① 仅发射 | 10,000 事件 | ≈ 3.64 ms | ≈ 2.75 Melem/s | ≈ 0.36 µs/事件 |
| ② 发射 + `serde_json::to_vec`（Outbox 落库前字节化） | 1,000 事件 | ≈ 570.6 µs | ≈ 1.75 Melem/s | ≈ 0.57 µs/事件 |
| ② 发射 + 序列化 | 10,000 事件 | ≈ 5.71 ms | ≈ 1.75 Melem/s | ≈ 0.57 µs/事件 |
| ③ 端到端 `ModelApplicationService::create_model` | 1,000 元素 | ≈ 522.7 µs | ≈ 1.91 Melem/s | — |
| ③ 端到端 `create_model` | 10,000 元素 | ≈ 5.32 ms | ≈ 1.88 Melem/s | — |

  事件发射结论：
  - **线性且无隐藏放大**：①②两档在 1,000→10,000 时单位成本不变（0.37→0.36 µs、0.57→0.57 µs），证明 `EventId`（uuid v7）+ 枚举构造 + 序列化均为 O(1)/事件，发射成本不随批大小劣化。
  - **序列化增量可归因**：② − ① ≈ 0.20 µs/事件（占 ② 的 35%），即 `serde_json::to_vec` 而非 ID 生成是发射路径的第二成本项；ID 生成占主导（≈ 0.37 µs/事件，即 uuid v7 时间戳+随机+格式化）。
  - **事件不是应用服务的成本中心**：③(1,000) ≈ 522.7 µs ≈ validate(72) + content_hash(321) + 入存/克隆，仅发 1 个事件的 ① 成本（0.37 µs）在其中可忽略；③(10,000) 相对 validate+hash 之和的超出部分（≈ 1.4 ms）来自 `Model` 克隆入内存桩，非事件路径。
  - **对 ARCH-005 §6.2 Outbox 的含义**：领域侧吞吐（1.75 M 事件/s）比 POC-03 实测 SQLite 并发提交（≈ 1794 TPS，`poc03-repository-traceability.md` §5）高约三个数量级——Outbox 的瓶颈确定在事务提交，不在事件构造/序列化；故阶段 1 无需为“事件发射开销”预留优化窗口，但**批量事件必须共用同一 T2 事务**，否则 DB 侧 256 µs/提交的代价会立即主导。

## 5. 选型结论

1. **Rust 领域内核方向可行**：纯计算依赖即可表达领域对象、稳定错误分类、领域事件与应用服务编排，且完全脱离 DB/协议/UI 编译与测试。事件发射作为独立能力已量化（≤ 0.6 µs/事件含序列化），不构成架构成本。→ 支撑 ADR-001 模块化单体、ADR-002 身份/错误/事件、ADR-005 能力边界（应用服务经 Port 组合领域能力）。
2. **tracing 可用作结构化日志**（IMPL-01 §4「待验证依赖」）：`tracing`+`tracing-subscriber` JSON 分层满足可观测性与证据字段要求，验证通过。
3. **工具链结论（RISK-LEDGER R-7 / IMPL-02 §324/§343）**：`stable 1.99.1` + `edition 2024` + `resolver 3` 实测可完整构建 POC-01，建议作为阶段 1 `modlattice/` 基线（最终以 ADR-001 决策段为准）。

## 6. 已知限制（§14.1）

- Port 为内存桩，真实 Repository 属 POC-03/阶段 1。
- 身份派生用内容哈希构造 UUIDv5 风格（简化版），阶段 1 需按 ARCH 资产身份正式化。
- criterion 采用缩短的 warm-up/measurement 以适配 PoC 时限，非产品级基准（绝对 SLA 属 CONS-012 实施承接）。
- 事件发射基准只覆盖领域侧（构造/序列化/内存桩入存）；真实 Outbox 表写入、事务内嵌与消费者去重属 POC-03 / 阶段 1 验证范围。
- ③ 档使用内存桩 `InMemoryModelStore`（含 `Model` 全量克隆），故其绝对值不代表真实 Repository 下的端到端延迟，仅用于事件成本归因。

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
