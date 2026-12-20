# MLT-ADR-018：Schema/Model 运行时执行组件归属与类型系统 interim 口径

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-018 |
| Title | Schema/Model 运行时执行组件归属与类型系统 interim 口径 |
| Status | ACCEPTED |
| 决策负责人 | 阶段 1 决策负责人（凭 F4 证据批准） |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §4.4、MLT-IMPL-02 §4.8/§5.2/§13、MLT-IMPL-05 §5/§9/§11/§12、MLT-ARCH-004 §5、MLT-ADR-003、MLT-ADR-017 |
| 关联 POC | POC-02（阶段 1 F4 已复验） |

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

### B02 现行承接（类型全集尚待 B05）

组件归属与十类 `PrimitiveType`／canonical V1 保持不变。B05 将通过 ADR-024 正式统一八类 ExtendedType、Record／Union／Optional／集合参数、领域引用、JSON Schema 投影与有界递归；ADR-023 单独承接 revision／实例 discover／类型 discover 映射。根 index 已预留 023／024，但尚未建档，不表示语义或产品能力已完成。

完整 P0 不沿用阶段 1“未覆盖类型不实现”的范围排除；旧资产 Base／Array／Named 形状及空新增字段跳过保持兼容，任何摘要漂移必须停止并走 canonical 版本迁移。类型引擎仍属 schema，runtime Handler 只委托 application／领域引擎，禁止以粗筛或新增枚举冒充完整校验。

### 阶段 1 历史裁决

1. **组件归属**：Schema Definition 与 Loader/Parser/Resolver/Validation/Serialization 五类运行时执行组件**全部落在 `modlattice-schema`**，以模块（而非 crate）达成 IMPL-05 §12 所要求的「领域定义与执行机制分离」：
   `src/definition/`（`SchemaDefinition`、`SchemaMetadata`、生命周期状态）、`src/types/`（`TypeDefinition`、`FieldDefinition`、`TypeKind`）、`src/resolver/`（`SchemaResolver`、`TypeResolver`、Reference Resolver）、`src/parser/`（模型实例解析）、`src/validation/`（`SchemaValidator` trait + 四层规则引擎 + `ValidationResult`/`ValidationIssue`）、`src/serialization/`（复用 ADR-017 的 canonical 口径，不另建摘要实现）。
2. **`modlattice-runtime` 职责收缩为纯装配层**：只做依赖装配（`ModelApplicationService`、`CapabilityExecutor` 的构造与注入）、SQLite adapter 的接线、以及 Capability Handler 解析注册；不承载任何 Schema/Model 业务语义与校验算法。`MLT-IMPL-07` §12 建议的 `runtime/capability/{handler_resolver, execution_coordinator}` 中，`execution_coordinator` 的**语义逻辑属 `modlattice-capability` 的 Executor**，runtime 仅保留装配入口。
3. **类型系统 interim 口径**：阶段 1 的 P0 类型集合 = `MLT-IMPL-05` §5.1 **十类**（String / Integer / Decimal / Boolean / Date / DateTime / Object / Array / Enum / Reference），实现为**可扩展 `TypeKind` 枚举**（新增类型不改核心运行时，呼应 IMPL-04 §6 的注册表纪律）。以下口径**显式登记为未覆盖缺口，不实现、不写成已具备**：`MLT-ARCH-004` §5.2 的 Number / Duration / Identifier / URI、§5.4 的 List / Set / Map 集合分型、§5.6 的 Domain Types，以及 `MLT-04-03` 的 Record / Union / Optional。
4. **缺口的落点**：第 3 条缺口写入 `docs/adr/RISK-LEDGER.md` R-4 的阶段 1 承接行，正式统一裁决留阶段 2（对应设计质量审查汇总报告 §5 裁决②）。任何阶段 1 交付文档若提及类型能力，必须同时引用本 ADR 的 interim 边界。
5. **JSON Schema 的定位不变**：沿用 ADR-003（已 ACCEPTED）——JSON Schema 2020-12 承载结构约束，但不等于 Modlattice Schema；语义/引用类约束由 `validation/` 的四层规则引擎（Syntax / Structural / Semantic / Reference）承担。

## Decision —— F4 实施后的补充口径（2026-12-19 回填）

以下六条在写 ADR 时未定，由 F4 实施过程中取得证据后固定下来，属于本决策的一部分：

6. **模块清单实际为 8 个 + 2 个单文件**（第 1 条的六模块是最小集）：`definition/ types/ loader/ parser/ resolver/ validation/ serialization/ compatibility/` 八目录另加 `error/`、`text.rs`。`loader`（字节上限 + 输入摘要 + 方言钉定）与 `compatibility`（§11 判定 + Migration）不并入其余模块，否则「未执行的检查不得记为通过」在代码层无处落。**这不改变第 2 条的结论**：`modlattice-runtime` 仍不得存在这八个模块目录。
7. **可扩展点的实现名不是 `TypeKind`**：第 3 条原文写的 `TypeKind` 枚举在 F4 落地为 `PrimitiveType`（十类**封闭**枚举，不靠特殊分支扩它）+ `TypeRef::Named { key }` + `TypeRegistry::register`。「新增类型不改核心运行时」由注册表满足；因此文档与代码引用一律用 `TypeRegistry` / `TypeRef::Named`，不得再引 `TypeDefinition::extension`（该字段不存在）。`ext.*` 首段的具名类型额外要求 `extensionDefinitions` 同名登记，否则判 `INCOMPATIBLE_ASSET`——这是 §7.2「不支持的类型扩展」的可执行入点。
8. **兼容性词表描述「哪个方向仍成立」**：`BACKWARD` = 新读旧仍成立，`FORWARD` = 旧读新仍成立，因此变更性质到 level 的映射不是直觉上的「改名即破坏」：`breaks_backward = {Removing, Tightening, Replacement}`、`breaks_forward = {Additive, Loosening, Replacement}`，二元组 `(true,false) → FORWARD`、`(false,true) → BACKWARD`、`(true,true) → BREAKING`，含不可判定项 → `UNKNOWN`。典型后果：**「可选转必填」= `FORWARD`**（只破坏向后读）而不是 BREAKING；BREAKING 与 UNKNOWN 均 `is_compatible() == false`。
9. **三个生命周期词表不是字符串全互斥**：`SchemaStatus` 五态是 `ModelStatus` 六态的**子集**（刻意复用，禁止自造第六个状态名），且 `FAILED` 同时是 `ExecutionStatus` / `ValidationStatus` / `StageOutcome` 三个**不同类型**的名。本 ADR 要求的隔离是**类型级 + 源码级**：Schema 五态不含 `VALID`；验证结论四值不入任何生命周期词表；执行十一态与两个生命周期词表交集恰为 `{FAILED}`；schema 源码不出现执行态字面量、model 源码不出现 Schema 专有态。
10. **阶段 1 不引入流式校验**：ADR-003 §Consequences 把「跨元素约束扫描 + 回退机制」列为采用流式的前置条件，该扫描未实现 → F4 统一走全量 DOM，规模上限以基准测试与 POC-02 实测为据；流式列入 P1 待办，不得在第 3/5 条的验收描述中被当作已具备能力。
11. **契约投影不含生命周期态**：`serialization/` 的对外契约文本删除 `status` 字段（状态是资产事实、由仓储列承载）。否则发布/归档动作会改变内容摘要，与第 5 条与 ADR-017 的内容寻址口径相冲突。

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
- 阶段 1 复验（F4 已完成，commit `60c4faf`，execution_id `EXEC-60c4faf-44702-103607`，
  逐条用例见 `modlattice/docs/implementation/F4-evidence.md`）：
  - **第 1/2 条（归属）双向锁定**：`modlattice-runtime/tests/architecture.rs::runtime_does_not_host_schema_execution_components`
    → ok：一面断言 `modlattice-runtime/src/{definition,types,loader,parser,resolver,validation,serialization,compatibility}`
    均不存在，一面要求这八个模块**确实存在**于 `modlattice-schema`，并要求 runtime 的
    `lib.rs` 声明自身为「纯装配层」。仅文档建议而不落门禁的归属不作为证据。
  - **依赖矩阵无违例**：`scripts/deps-check.py` 输出 `modlattice-schema: 内部 ['modlattice-kernel', 'modlattice-model']
    / 外部 ['jsonschema', 'serde', 'serde_json']`、runtime 内部依赖 7 个 crate 但无一直连 DB 驱动，六条禁令 ✓；
    `architecture.rs::application_depends_on_neither_runtime_nor_sqlite` 与
    `dependency_graph_is_acyclic` → ok，证明 `ValidateModel` 用例（F7）可沿
    `application → schema` 调用执行体，不需反向依赖 runtime。
  - **第 3/7 条（interim 口径 + 可扩展点）**：`modlattice-schema/tests/type_system_p0.rs::the_vocabulary_is_exactly_the_ten_p0_types`（十类封闭）与
    `the_uncovered_type_vocabularies_are_rejected_not_approximated`（ARCH-004/MLT-04-03 词表出现时被拒，
    不近似顶替）；`tests/type_extensibility.rs::a_domain_type_never_seen_in_the_core_passes_resolution_and_validation`
    与 `core_code_holds_no_branch_on_business_type_keys`（扫描生产源码无按类型键的 `match`）→ ok。
  - **第 8 条（兼容性词表）**：`tests/compatibility_and_migration.rs::making_an_optional_field_required_breaks_backward_readers_only`、
    `dropping_an_enum_candidate_is_a_tightening_not_a_neutral_edit`、`a_type_replacement_breaks_both_directions`、
    `an_unjudgeable_change_accumulates_into_unknown`、`the_level_vocabulary_is_exactly_the_four_documented_values` → ok。
  - **第 9 条（词表隔离）**：`architecture.rs::schema_vocabularies_stay_separate_from_model_and_execution` → ok；
    本条是 F4 对原断言的**修正**：初稿写的「三词表字符串全互斥」经实测不成立（Schema 五态 ⊂ Model 六态，
    `FAILED` 三类型共用），按可成立口径改写后才是证据。
  - **第 10 条（全量 DOM 规模）**：`tests/canonical_serialization.rs::digesting_a_fifty_thousand_element_document_stays_well_inside_the_budget`
    （50_000 元素、断言 < 5_000 ms）→ ok；参考基线 `poc/reports/poc02-model-schema.md`（50k 元素 ≈ 10.5 ms）。
  - **第 11 条（契约不含状态）**：`tests/canonical_serialization.rs::the_contract_deliberately_omits_the_lifecycle_status` → ok。
  - **第 5 条（引擎可替）**：`tests/validator_engine_substitution.rs` 全 5 例 → ok，尤其
    `the_engine_type_never_leaks_into_the_domain_vocabulary` 与
    `a_second_implementation_can_be_injected_without_touching_the_crate`。
  - 门禁：`bash modlattice/scripts/check.sh` → fmt / clippy / test / check / doc / deps 六项全绿；
    `cargo test --workspace` = 539 passed / 0 failed（其中 `modlattice-schema` 250 例）。
- commit：`60c4faf`（feat(f4): Schema 与 Model Runtime）；本 ADR 的 ACCEPTED 推进在后续 docs commit。

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 记录依赖／编号承接与未完成项；F4 的 ACCEPTED 不等于 R-4 关闭。完整类型语义、负例、兼容金标与投影保真须由 B05 另行取得证据。

## Related Documents

ADR-001（模块化单体与依赖方向）、ADR-003（Schema 表达与运行时）、ADR-005（应用服务唯一入口）、ADR-016（同步端口，决定 Executor 归属）、ADR-017（canonical 口径，`serialization/` 复用其实现）；MLT-IMPL-02、MLT-IMPL-05、MLT-ARCH-004、MLT-ARCH-003。

## Supersedes / Superseded By

- Supersedes: 无（对 MLT-IMPL-05 §12 目录建议的实施层偏离记录，不替代 ADR-003 结论）
- Superseded By: 无
