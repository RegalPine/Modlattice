# MLT-ADR-018：Schema/Model 运行时执行组件归属与类型系统 interim 口径

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-018 |
| Title | Schema/Model 运行时执行组件归属与类型系统 interim 口径 |
| Status | PROPOSED |
| 决策负责人 | 阶段 1 决策负责人（待批准） |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §4.4、MLT-IMPL-02 §4.8/§5.2/§13、MLT-IMPL-05 §5/§12、MLT-ARCH-004 §5、MLT-ADR-003 |
| 关联 POC | POC-02（阶段 1 F4 复验） |

## Context

`MLT-IMPL-05` §12 给出两套目录建议：Schema **领域定义**放 `crates/modlattice-schema/`，而 Loader / Parser / Resolver / Validation / Serialization 五个**运行时执行组件**另列于 `crates/modlattice-runtime/`，并只以一句「Schema 领域定义与 Runtime 执行机制应保持分离」说明意图。这与工程骨架规范存在三处硬冲突：

1. `MLT-IMPL-02` §4.8 对 `modlattice-runtime` 的职责界定是「核心组件初始化、应用服务装配、Capability 注册与执行环境构建、运行时配置和依赖注入」，并明写「**不得成为新的业务逻辑集中地**」。把模型解析/校验/序列化这些业务语义实现放进去即与之抵触。
2. `MLT-IMPL-02` §5.2 依赖矩阵：`application` 的允许依赖为 `model、schema、repository、capability`，**不含 `runtime`**；而 `runtime` 允许依赖 `application`（装配方向）。若校验执行体在 `runtime`，则 `ValidateModel` 用例（属应用服务，ADR-005 唯一能力入口）无法调用它——只能反向依赖，形成矩阵违例。
3. `MLT-IMPL-02` §13 的 P0 crate 清单与「禁止创建只有空 `lib.rs`、没有实际职责的占位 Crate」禁令：阶段 1 若按 §12 把 runtime 建成 Schema 执行体的宿主，实际是把装配层做成第二个领域层。

同时存在**类型系统三套并行口径**（`RISK-LEDGER.md` R-4，来源为设计质量审查汇总报告裁决②）：`MLT-IMPL-05` §5.1 列十类基础类型；`MLT-ARCH-004` §5.2 Primitive 十一类并含 §5.4 Collection（List/Set/Map）、§5.6 Domain Types；`MLT-04-03` 另有 Record/Union/Optional 口径。阶段 1 的 `TypeKind` 必须取一个可实现、可测试的具体集合，而 R-4 的正式裁决属阶段 2 治理动作。

## Decision Drivers

- 依赖矩阵可机器校验（architecture 测试 + `cargo metadata` 双锁），任何归属选择都不得制造反向依赖。
- 装配层薄化：`runtime` 只做组装，业务语义留在领域 crate（ADR-001 / IMPL-02 §4.8）。
- 阶段 1 必须能端到端跑通（F7 TaskFlow 闭环），不能被类型系统统一裁决阻塞。
- 缺口必须显式登记而非静默择一（M0 评审 §5 进入条件：未裁决口径不得当作既成事实）。
- POC-02 已实测的形状（`poc/poc02-model-schema/src/runtime.rs`、`schema_def.rs`、`binding.rs`、`reference.rs`、`compat.rs`）是已验证的工作假设，继承成本最低。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A. 定义与执行组件全部落 `modlattice-schema`（采纳） | `definition/ types/ resolver/ parser/ validation/ serialization/` 六模块内部分离；`modlattice-runtime` 只做装配与 Handler 解析 | 完全符合 §5.2 矩阵；「分离」以模块边界而非 crate 边界达成；application 可直接依赖 schema 完成用例；无空壳 crate | 与 IMPL-05 §12 的目录字面建议不同，需以本 ADR 显式记录偏离 |
| B. 按 IMPL-05 §12 字面执行：执行组件落 `modlattice-runtime` | 与规范文本一致 | 无需偏离记录 | `application` 无法调用（§5.2 禁反向依赖）；runtime 成业务集中地（违 §4.8）；矩阵需为阶段 1 破例，属更难逆的架构让步 |
| C. 新建 `modlattice-schema-runtime` 独立 crate | 执行体独立、依赖可控 | crate 数从 8 增至 9；IMPL-02 §3/§13 未列该 crate，属另造骨架 | 阶段 1 规模不需要；与 §13 P0 清单冲突 |
| D. 类型系统立即统一（等 R-4 裁决后再实现） | 一次性消除三套口径 | — | 阻塞 F4/F7；把阶段 2 治理动作前置进阶段 1，违反「未裁决项只登记不裁决」纪律 |

## Decision

1. **组件归属**：Schema Definition 与 Loader/Parser/Resolver/Validation/Serialization 五类运行时执行组件**全部落在 `modlattice-schema`**，以模块（而非 crate）达成 IMPL-05 §12 所要求的「领域定义与执行机制分离」：
   `src/definition/`（`SchemaDefinition`、`SchemaMetadata`、生命周期状态）、`src/types/`（`TypeDefinition`、`FieldDefinition`、`TypeKind`）、`src/resolver/`（`SchemaResolver`、`TypeResolver`、Reference Resolver）、`src/parser/`（模型实例解析）、`src/validation/`（`SchemaValidator` trait + 四层规则引擎 + `ValidationResult`/`ValidationIssue`）、`src/serialization/`（复用 ADR-017 的 canonical 口径，不另建摘要实现）。
2. **`modlattice-runtime` 职责收缩为纯装配层**：只做依赖装配（`ModelApplicationService`、`CapabilityExecutor` 的构造与注入）、SQLite adapter 的接线、以及 Capability Handler 解析注册；不承载任何 Schema/Model 业务语义与校验算法。`MLT-IMPL-07` §12 建议的 `runtime/capability/{handler_resolver, execution_coordinator}` 中，`execution_coordinator` 的**语义逻辑属 `modlattice-capability` 的 Executor**，runtime 仅保留装配入口。
3. **类型系统 interim 口径**：阶段 1 的 P0 类型集合 = `MLT-IMPL-05` §5.1 **十类**（String / Integer / Decimal / Boolean / Date / DateTime / Object / Array / Enum / Reference），实现为**可扩展 `TypeKind` 枚举**（新增类型不改核心运行时，呼应 IMPL-04 §6 的注册表纪律）。以下口径**显式登记为未覆盖缺口，不实现、不写成已具备**：`MLT-ARCH-004` §5.2 的 Number / Duration / Identifier / URI、§5.4 的 List / Set / Map 集合分型、§5.6 的 Domain Types，以及 `MLT-04-03` 的 Record / Union / Optional。
4. **缺口的落点**：第 3 条缺口写入 `docs/adr/RISK-LEDGER.md` R-4 的阶段 1 承接行，正式统一裁决留阶段 2（对应设计质量审查汇总报告 §5 裁决②）。任何阶段 1 交付文档若提及类型能力，必须同时引用本 ADR 的 interim 边界。
5. **JSON Schema 的定位不变**：沿用 ADR-003（已 ACCEPTED）——JSON Schema 2020-12 承载结构约束，但不等于 Modlattice Schema；语义/引用类约束由 `validation/` 的四层规则引擎（Syntax / Structural / Semantic / Reference）承担。

## Rationale

选项 A 是唯一同时满足 §5.2 依赖矩阵与 §4.8 装配层约束的形状：IMPL-05 §12 想要的是「定义与执行机制分离」这一**关注点分离**，而非必须是**crate 分离**；在 `application → schema` 为合法边、`application → runtime` 为非法边的既定矩阵下，把执行体放进 schema 才让 `ValidateModel` 用例可写。选择十类而非全集，是因为 F7 闭环只需十类即可表达 Project/Task 的字段与引用（POC-02 实测已覆盖），而提前引入 Set/Map/Union 会把 R-4 的未裁决语义固化进可执行代码——那是比目录归属更难逆的动作。`TypeKind` 采用可扩展枚举使第 3 条缺口的后续补齐不需重写校验主干。

## Consequences

- F1 的 workspace 成员为 8 个 crate + `examples/taskflow`，**不含** `modlattice-schema-runtime`、**不含** `modlattice-common`（IMPL-02 §13 空壳禁令）。
- F4 的交付位置调整为 `modlattice/crates/modlattice-schema/{definition,types,resolver,parser,validation,serialization}/`，对应测试挂 `modlattice-schema/tests/`（Contract 层）而非 runtime。
- `architecture.rs` / `deps-check.py` 需断言：`modlattice-runtime` 不含 `validation`/`parser`/`serialization` 语义实现（以「runtime 不得被 application 依赖」+「runtime 仅导出装配入口」两条禁令表达）。
- 类型系统缺口进入 RISK-LEDGER R-4 与 `modlattice/docs/implementation/` 的 F4 证据文档，验收时按「已实现十类 + 明确未覆盖清单」判定，不按 ARCH-004 全集判定。
- 这是对 `MLT-IMPL-05` §12 的**实施层偏离记录**，不改写该规范正文；若阶段 2 类型系统裁决后需要 crate 级拆分，须以新 ADR 处理并提供迁移影响分析（ARCH-015 §4.3 第 4 条）。
- **可逆性**：半可逆。归属选择是编译期依赖边，改动需搬移模块与调整 `Cargo.toml`，但不影响资产格式与领域语义（区别于 ADR-017 的难逆口径）。

## Risks

- 映射 `RISK-LEDGER.md` **R-002**（Schema 语义表达不足）：十类之外的类型缺口意味着部分领域建模需求（集合语义、联合类型）阶段 1 无法表达，仅以 JSON Schema 结构约束 + Semantic 规则层兜底。
- 映射 **R-4**（多套并行口径）：本 ADR 只给 interim 边界与登记落点，**不声称已裁决**。
- 映射 **R-001**（过度复杂）：选项 C 被拒即为此；阶段 1 不预建第二个 Schema crate。
- runtime 若后续承接更多装配逻辑，可能再次膨胀为业务集中地 → 由 `deps-check.py` 与「runtime 不得被 application 依赖」的矩阵断言持续拦截。

## Validation Evidence

- 基线代码：`poc/poc02-model-schema/src/runtime.rs`、`poc/poc02-model-schema/src/schema_def.rs`、`poc/poc02-model-schema/src/binding.rs`、`poc/poc02-model-schema/src/reference.rs`、`poc/poc02-model-schema/src/compat.rs`（类型/约束/引用/兼容性的已验证形状，POC-02 以 ARCH-004 运行时视角为工作假设）
- 基线报告：`poc/reports/poc02-model-schema.md`
- 骨架规范出处：`docs/specs/18-IMPL-工程实现/` 下的 MLT-IMPL-02（§4.8/§5.2/§13）与 MLT-IMPL-05（§5.1/§12）两份规范
- 台账：`docs/adr/index.md`
- 阶段 1 复验（待 F1/F4 完成后回填 commit_id）：`modlattice/scripts/deps-check.py` 的六条禁令输出、`modlattice/crates/modlattice-runtime/tests/architecture.rs`
- commit：待提交后回填

## Related Documents

ADR-001（模块化单体与依赖方向）、ADR-003（Schema 表达与运行时）、ADR-005（应用服务唯一入口）、ADR-016（同步端口，决定 Executor 归属）、ADR-017（canonical 口径，`serialization/` 复用其实现）；MLT-IMPL-02、MLT-IMPL-05、MLT-ARCH-004、MLT-ARCH-003。

## Supersedes / Superseded By

- Supersedes: 无（对 MLT-IMPL-05 §12 目录建议的实施层偏离记录，不替代 ADR-003 结论）
- Superseded By: 无
