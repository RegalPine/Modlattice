---
poc: POC-02
主题: Model & Schema 运行时（Schema 校验/内容寻址/跨模型引用/版本兼容/引擎可替换）
结论状态: 已结论（类型系统统一子项 DEFERRED 待裁决）
关联规范: [MLT-ARCH-015 §8, MLT-ARCH-004, MLT-IMPL-08 §3, MLT-02-04 §4.1]
关联 ADR: [MLT-ADR-003]
crate: poc/poc02-model-schema/
测试: poc/poc02-model-schema/tests/
commit: d1d5825
---

# POC-02 验证报告：Model & Schema 运行时

## 1. 验证目标（回指 ARCH-015 §8）

验证 JSON Schema 表达能力、模型实例校验（含可定位错误）、内容寻址身份、跨模型引用解析、Schema 版本兼容性判定，以及「Model 绑定 schema id+version」的运行时机制，并确认校验引擎以**可替换抽象**封装（不焊死选型，R-009）。

## 2. 环境与工具链指纹（可复现前提，ARCH-015 §2.3）

- OS / arch：macOS (darwin 25.5.0) / aarch64
- rustc / cargo：1.99.1（stable）
- edition：2024，resolver：3
- 关键依赖实测版本（`cargo tree`）：jsonschema 0.49.9、serde 1.0.230、serde_json 1.0.157、sha2 0.10.9、uuid 1.29.3、poc01-domain-core（本地）

## 3. 验证内容与方法

| ARCH-015 §8.2 项 | 实现 | 测试 |
|---|---|---|
| Schema 表达（TaskFlow 最小夹具） | `schema_def.rs`：仅 Project+Task，`oneOf` 判别（R-001 规避） | `tests/schema_validation.rs` |
| 实例校验 + 可定位错误 | `runtime.rs`：`JsonSchemaValidator`（映射 Validation + `instance_path`） | `invalid_task_missing_status_yields_locatable_path` |
| 内容寻址身份（ModelId 非名称/路径） | `instance.rs`：`canonicalize`（键排序）+ SHA-256 + `ModelId::from_content` | `tests/identity_content.rs` |
| 跨模型引用解析 | `reference.rs`：`model://<uuid>/<id>` + `ModelRegistry` | `tests/cross_reference.rs` |
| Schema 版本兼容性判定 | `compat.rs`：递归收集 required/properties 做保守最小判定 | `version_compat.rs` |
| Model 绑定 schema id+version | `binding.rs`：`ModelBinding::from_instance` | `binding_records_schema_id_and_version` |
| 引擎可替换（薄封装） | `runtime.rs`：`SchemaValidator` trait；`SchemaRuntime` 按 (id,version) 选校验器 | `engine_is_abstract_behind_trait`、`unregistered_version_is_not_found_not_guessed` |

## 4. 结果与证据

- **测试**：`cargo test -p poc02-model-schema` → **17 项全部通过，0 失败**：
  - `schema_validation`（4）：同一 Schema 校验多个合法实例；Task 缺 `status` 触发失败且 `DomainError.path` 含 `elements` 定位；未知元素类型被拒；引擎经 trait 抽象。
  - `identity_content`（4）：同内容不同键序/空白 → 规范化 JSON、内容哈希、ModelId 全一致；不同内容 → id 不同；`canonicalize` 递归排序键。
  - `cross_reference`（4）：解析并解析目标元素；悬空元素/缺失模型 → NotFound 带路径；格式错误 → Validation。
  - `version_compat`（5）：同数据绑定 v1 通过、绑定 v2（新增必填 `priority`）失败——证明版本绑定决定语义、历史不被静默改写；未注册版本 NotFound 不猜测；compat 检出新增必填为破坏性、同 schema 向后兼容；binding 记录 id+version 且 model_id 内容派生。
- **基准**（criterion，`cargo bench -p poc02-model-schema --bench schema_validation`，编译一次多次校验，mean）：

| 场景 | 元素规模 | mean |
|---|---|---|
| Schema validate | 1,000 | ≈ 208 µs |
| Schema validate | 10,000 | ≈ 2.05 ms |
| Schema validate | 50,000 | ≈ 10.5 ms |

  结论：校验延迟近似线性（10× 元素 → ~10× 耗时）。即使 50,000 元素的大模型，单次校验 ~10.5ms，**远低于** MLT-02-04 §4.1「典型模型 Schema 验证 P95 ≤ 2s」预算（余量 >190×），无 R-001 性能风险。

## 5. 选型结论

1. **运行时机制可行**：JSON Schema 表达 + `jsonschema` 引擎可完成实例校验并给出可定位 `instance_path`；内容寻址（规范化 + SHA-256）产出与名称/路径无关的稳定 ModelId；跨模型引用解析、版本兼容性判定、Model↔Schema 绑定均可在纯计算下实现（无 DB 依赖）。→ 支撑 ADR-003 运行时部分（ACCEPTED）。
2. **引擎可替换性验证**：`SchemaValidator` trait 为唯一对外抽象，`jsonschema` 仅在 `JsonSchemaValidator` 内部使用；`SchemaRuntime` 以 `Box<dyn SchemaValidator>` 承载，`register` 返回被替换引擎名，证明可按需替换校验器（呼应 R-009，不焊死 jsonschema）。
3. **类型系统三套并存（高危项，R-4 / ARCH-000 §7 约束 8）**：本 PoC **仅以 ARCH-004 运行时视角为工作假设**验证「运行时机制 + 可替换抽象」，**不裁决** MLT-04-03 规范视角 vs ARCH-004 运行时视角 vs 13-02 的统一问题。结论 ADR-003 的「类型系统统一」子项标记 **DEFERRED**，留待正式架构裁决；已同步登记 RISK-LEDGER R-4。

## 6. 已知限制（§14.1）

- `compat` 为**保守最小判定**（新增必填/删除声明属性/枚举变化的启发式），非完整 JSON Schema 兼容代数；未覆盖 `$ref` 远程、条件子schema（if/then）等复杂场景。
- 校验失败返回**首个**错误（`iter_errors().next()`）；多错误聚合与严重度排序留阶段 1。
- 大文档采用全量 `Value` 内存模型，未做流式解析；本夹具规模（50k 元素）内存可接受，流式 vs 全量的内存对比留后续（见 §9）。
- `jsonschema` 版本 0.49.9 为本地缓存实测版本，非选型冻结（ARCH-000 §8）。

## 7. 风险映射（对应 RISK-LEDGER 编号）

- R-001（模型过度复杂）：TaskFlow 夹具仅 Project+Task；基准证明 50k 元素线性可扩展。
- R-009（抽象过早/焊死）：`SchemaValidator` trait 保留替换点，不焊死引擎。
- R-4（类型系统三套并存）：显式 DEFERRED，不出唯一结论；仅登记 interim 权威（ARCH-004 运行时视角为工作假设）。

## 8. ADR 更新说明

- ADR-003（Schema 表达与运行时）：运行时机制、内容寻址、可替换抽象、版本兼容与绑定证据到位 → 主体可推进 **ACCEPTED**；「类型系统统一」子项保持 **DEFERRED**（待裁决）。

## 9. 下一阶段进入条件 / 后续验证计划

- POC-02 通过 → 可进入 POC-03（Repository 存储 poc02 产出的 model instance，依赖其 `ModelId`/内容哈希）。
- 后续验证：①流式 vs 全量解析的大文档内存峰值对比（阶段 1 承接 MLT-02-04 负载模型）；②类型系统统一裁决（由架构评审触发，非本 PoC）；③compat 判定扩展到 `$ref`/条件子schema。
