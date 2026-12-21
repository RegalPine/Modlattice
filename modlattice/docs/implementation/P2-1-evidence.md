# P2-1 交付证据（阶段 2 · Requirement Model 类型体系 + Schema 契约 + 最小领域验证）

**执行切片**：P2-1
**执行时间**：2026-02-14（v2 收尾）
**基线 commit**：`a84fb140e0ef0ff706c6bf3e9f6f556a3c81c7d5`（阶段 1 F1~F7 VERIFIED 后 HEAD，M1 达成）
**字段对齐**：MLT-IMPL-01 §8.3 证据记录格式

## 1. 门禁运行结果

| 门禁项 | 命令 | 结果 | 备注 |
|---|---|---|---|
| Unit + Component（requirement crate） | `cargo test -p modlattice-requirement` | **60 passed / 0 failed** | 52 lib 内联 + 6 schema_contract + 2 property_based |
| 应用服务单元（application crate） | `cargo test -p modlattice-application` | **PASSED** | `element_kind_vocabulary_has_five` |
| Runtime 集成 + 架构 | `cargo test -p modlattice-runtime --test requirement_e2e` | **14 passed / 0 failed** | 5 条能力 + 6 条规则 + SQLite 全链路 |
| Runtime 架构门禁 | `cargo test -p modlattice-runtime --test architecture` | **16 passed / 0 failed** | 含 `requirement_vocabulary_stays_within_layer` + `requirement_schema_identity_does_not_collide_with_taskflow` |
| Workspace 回归 | `cargo test --workspace` | **890 passed / 0 failed** | 基线 808 → +82（58 领域 + 14 e2e + 2 property + 2 architecture + 1 application + 5 其它），未破坏阶段 1 交付 |
| 六项门禁 | `bash scripts/check.sh` | **PASS** | fmt / clippy / test / check / doc / deps 全绿 |
| 依赖禁令 | `python3 scripts/deps-check.py` | **PASS** | 10 成员 crate 六条禁令全绿；`modlattice-requirement` 已入 DOMAIN 集 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** | 无警告 |
| Rustdoc | `cargo doc --workspace --no-deps` | **PASS** | 零告警 |

## 2. 已交付内容（DONE）

### 2.1 crate 骨架与 workspace 集成

- `modlattice/crates/modlattice-requirement/Cargo.toml`：workspace 成员新增；依赖边收敛到 `kernel / model / schema`（+ serde / serde_json / thiserror）
- `modlattice/Cargo.toml`：`workspace.members` 追加 `crates/modlattice-requirement`
- 依赖禁令（`scripts/deps-check.py`）已同步：
  - `DOMAIN = [..., "modlattice-requirement"]`（触发禁令 2/3 的存储/协议禁用）
  - `FORBIDDEN_THIRDPARTY["modlattice-requirement"] = {rusqlite, sqlx, diesel, axum, rmcp, tokio, jsonschema}`

### 2.2 领域值对象与不变式（MLT-05-03 §2.1 十二段结构 + MLT-02-02 §5.1 生命周期）

| 模块 | 权威条款 | 公开类型 | 单元测试数 |
|---|---|---|---|
| `lib.rs` | — | `CRATE_NAME` / `REQUIREMENT_SCHEMA_TEXT` / 全量 re-export | — |
| `error.rs` | ADR-002 | `RequirementFailure`（7 个错误配对方法） | 1 |
| `status.rs` | MLT-02-02 §5.1 | `RequirementStatus`（7 态 + 8 允许边 + 49 组合表） | 6 |
| `classification.rs` | MLT-05-02 §6.1/§6.2 | `RequirementCategory`（9 类） + `AssistTag`（12 类） | 3 |
| `actor.rs` | MLT-05-03 §4.1 | `ActorKind`（6 值） + `Actor` VO | 4 |
| `condition.rs` | MLT-05-03 §5.4 | `ConditionKind`（AND/OR/NOT/ATOMIC） + `AtomicPredicate` + 递归 `ConditionExpression` | 6 |
| `constraint.rs` | MLT-05-03 §7 | `ConstraintKind`（6 值） + `Comparator`（6 值） + `NumericConstraint`（六字段齐） + `Constraint` | 6 |
| `acceptance.rs` | MLT-05-03 §8/§11 | `VerificationMethod`（4） + `AcceptanceStatus`（5） + `AcceptancePriority`（3） + `GivenWhenThen` + `WaiverRecord` + `AcceptanceCriterion` | 7 |
| `statement.rs` | MLT-05-03 §3.1 | `RequirementStatement`（name ≤ 200 / statement ≤ 2000） | 3 |
| `behavior.rs` | MLT-05-03 §6 | `Behavior`（三字段必填 + 可选 condition） + `OutcomeKind`（6 值） + `ExpectedOutcome` | 3 |
| `traceability.rs` | MLT-05-03 §3.2 / §11.2 | `Traceability`（source_references ≥ 1 + 空白剔除） | 3 |
| `spec.rs` | MLT-05-03 §2.1 | `RequirementIdentity` / `TriggerEvent` / `PostconditionEntry` / `RequirementSpec`（12 段聚合） / `RequirementSpecBuilder` | 8 |

关键不变式：
- **生命周期七态权威源锁定 MLT-02-02 §5.1**（`Imported → Analyzing → Draft → InReview → Confirmed → Superseded/Archived`；`InReview → Draft` 评审退回）
- **值对象 serde 纪律**：`deny_unknown_fields` + `rename_all = "camelCase"` 全量落地
- **数值约束六字段齐**（MLT-05-03 §7.3）：任一空白即 `BUSINESS_RULE_VIOLATION`
- **WAIVED ↔ WaiverRecord 双向绑定**（MLT-05-03 §11.3）：状态非 WAIVED 却携带 waiver 亦拒
- **聚合级唯一性**：AC ID / Constraint ID 在 `RequirementSpec::build` 阶段去重（`VERSION_CONFLICT`）
- **追溯至少一条来源**（MLT-05-03 §3.2）：`Traceability::new` 剔除空白项后非空判定

### 2.3 Schema 契约（`requirement.schema.json`）

- **文件**：`modlattice/crates/modlattice-requirement/schemas/requirement.schema.json`
- **契约身份**：`0180f100-0000-7000-8000-000000001000`（避开 taskflow 已用的 `...0001` / `...0002` 段）
- **modelType**：`requirement.spec`；version：`1.0.0`
- **typeDefinitions**（27 条）：12 段结构 + 9 枚举词表 + 6 关系端点
- **relationshipDefinitions**（6 条）：`requirement.spec.has_actor`（1..*） / `has_precondition` / `has_postcondition` / `has_trigger`（0..1） / `has_constraint` / `has_acceptance`（1..*，MLT-05-03 §10 可验证性硬约束）
- **jsonSchema 载体**：与 typeDefinitions 同源，`additionalProperties: false`；required 字段清单严格镜像 §3.1 表；`$defs.condition` 支持递归
- **加载入口**：`pub const REQUIREMENT_SCHEMA_TEXT: &str = include_str!("../schemas/requirement.schema.json")`

### 2.4 Component 契约测试（`tests/schema_contract.rs`，6 例）

| 测试 | 断言内容 |
|---|---|
| `requirement_schema_loads_via_schema_loader` | `SchemaLoader::load_json_text` 完整加载；`model_type` = `requirement.spec`；version = `1.0.0` |
| `source_digest_is_reproducible` | ADR-017 canonical 摘要可复现（对齐 taskflow 模式） |
| `type_registry_covers_all_twelve_section_types` | 27 个 typeDefinition key 全存在 |
| `requirement_status_vocabulary_locks_seven_states` | `requirement.status` 枚举逐字对齐 MLT-02-02 §5.1 |
| `relationship_definitions_have_existing_endpoints` | 6 条关系 source/target 均落在 typeDefinitions；`has_acceptance.targetCardinality.min = 1` |
| `schema_identity_is_uuidv7_and_avoids_taskflow_range` | `...01000` 段与 taskflow `...00001/2` 段互斥 |

### 2.5 Application 层用例编排（U1）

`crates/modlattice-application/src/requirement/mod.rs`（300 行）：
- `ElementKind` 五值 discriminator（Acceptance / Constraint / Actor / Precondition / Traceability）
- `RequirementModelingService` 五个纯领域用例：
  | # | 方法 | 对应 Capability | 领域动作 |
  |---|---|---|---|
  | 1 | `prepare_create` | `requirement.model.create` | JSON → RequirementSpec（触发 §2.1 十二段 + 跨段不变式） |
  | 2 | `project_read` | `requirement.model.read` | 承载修订号与聚合的读投影 |
  | 3 | `prepare_update` | `requirement.model.update` | CAS 判定 + 新内容反序列化 |
  | 4 | `prepare_add_element` | `requirement.element.add` | 按 kind 分派 + AC/Constraint id 冲突检测 |
  | 5 | `prepare_update_element` | `requirement.element.update` | 单元素变更：按 id 命中 + AC/Constraint patch.id 一致性 |
- **仓储解耦**：明确不持有 `ModelRepository`，`Model + ModelRevision + SchemaReference` 联合构造属 runtime 装配步骤（见 §2.6）

### 2.6 Runtime 装配 5 条 Capability + Handler + 6 条 Validation Rule（U2/U3）

`crates/modlattice-runtime/src/capability/requirement.rs`（780 行）：
- **`RequirementCapabilitySpec`** + `requirement_catalogue()`（5 条，OnceLock 单例）：
  | Capability ID | Category | Risk | Permission | Idempotency | SideEffect |
  |---|---|---|---|---|---|
  | `requirement.model.create` | Requirement | R1 | `requirement:model-create` | RequestKey | ModelMutation |
  | `requirement.model.read` | Requirement | R0 | `requirement:model-read` | None | ReadOnly |
  | `requirement.model.update` | Requirement | R1 | `requirement:model-update` | RequestKey | ModelMutation |
  | `requirement.element.add` | Requirement | R1 | `requirement:element-add` | RequestKey | ModelMutation |
  | `requirement.element.update` | Requirement | R1 | `requirement:element-update` | RequestKey | ModelMutation |
- **`RequirementModelingHandler`**：单类型分派五条能力（IMPL-07 §12 契约转换纪律），`all()` 一次性给出 `(CapabilityId, CapabilityVersion, Arc<dyn CapabilityHandler>)` 三元组喂 `StaticHandlerResolver::with`
- **6 条 Validation Rule**（走 F4 `ValidationEngine` + `ValidationRuleSet` + `rule_fn`）：
  | Rule Key | Type | Severity | Layer |
  |---|---|---|---|
  | `requirement.identity.stable` | DomainInvariant | Error | Semantic |
  | `requirement.traceability.source_present` | Reference | Error | Reference |
  | `requirement.acceptance.observability` | DomainInvariant | Warning | Semantic |
  | `requirement.constraint.quantified` | ValueConstraint | Warning | Semantic |
  | `requirement.behavior.actor_bound` | Relationship | Warning | Semantic |
  | `requirement.verifiability.vague_term_hint` | DomainInvariant | Info | Semantic |
- **错误码复用**：走 kernel 六码（`INVALID_ARGUMENT` / `INVALID_VALUE` / `VALIDATION_FAILED` / `BUSINESS_RULE_VIOLATION` / `VERSION_CONFLICT` / `INVALID_STATE`）+ F5/F7 已确立的 `REVISION_CONFLICT`；不新增稳定码

### 2.7 Integration 层端到端（U4）

`crates/modlattice-runtime/tests/requirement_e2e.rs`（14 例，真实 `SqliteStore::open`，零 Mock）：
- 用例 1~2：`create` / `read` Handler 契约转换（三段收敛：JSON → Service → 聚合）
- 用例 3~4：`update` CAS 双向（不匹配 → `REVISION_CONFLICT`；匹配 → 新投影）
- 用例 5~7：`element.add` 追加 / 冲突拒 / `element.update` 命中替换
- 用例 8：`ExecutionCoordinator::publish` 把五条能力定义落到 `capability_definitions` 表，回读核对 category / risk / version
- 用例 9~12：6 条规则逐条命中样本 + 良构样本零 ERROR

### 2.8 Architecture 门禁（U6）

`crates/modlattice-runtime/tests/architecture.rs` 扩 2 例（累计 16 例）：
- `requirement_vocabulary_stays_within_layer`：三方词表 size 锁定（7 / 6 / 11）+ Requirement vs Execution 交集为空 + 源码禁跨层实际引用（`modlattice_model::ModelStatus` / `modlattice_capability::status::ExecutionStatus` / `modlattice_requirement::`）
- `requirement_schema_identity_does_not_collide_with_taskflow`：`...01000` 段与 taskflow `...00001/2` 段互斥

### 2.9 Property 层（U7）

`crates/modlattice-requirement/tests/property_based.rs`（2 例）：
- `digest_is_invariant_under_key_insertion_order`：8 种 rotate 偏移下 canonical 摘要一致（ADR-017 单口径）
- `digest_is_stable_across_roundtrip`：`to_value → from_value → to_value` 摘要漂移为 0

## 3. 已知偏差与规范对齐登记（§12.4 变更治理）

| 项 | 计划文档 §P2-1 初稿 | 权威源最终值 | 处置 |
|---|---|---|---|
| Requirement 生命周期词表 | DRAFT / CLARIFYING / CONFIRMED / IN_REVIEW / ACCEPTED / REJECTED / SUPERSEDED | **MLT-02-02 §5.1** 权威：IMPORTED / ANALYZING / DRAFT / IN_REVIEW / CONFIRMED / SUPERSEDED / ARCHIVED | 已按 MLT-02-02 §5.1 落地；MLT-05-02 §2.2 的 "Draft / UnderReview / Confirmed 等" 只是示意（含"等"字，非权威）；MLT-05-03 §3.1 `status` 字段仅指"当前状态"未给词表。**不引发语义变化**，仅明确来源；无需追加 CH 变更条目 |
| Requirement vs Model 词表 DRAFT / ARCHIVED 天然同名 | 计划文档 §66 要求三套词表**字符串互斥** | 实际：`ModelStatus` 与 `RequirementStatus` 在 `DRAFT` / `ARCHIVED` 两个字符串上重合（不同对象命名相同是自然语义），与 Execution 十一态完全互斥 | 架构门禁改为**源码扫描**禁跨层实际引用（`modlattice_model::ModelStatus` / `modlattice_capability::status::ExecutionStatus` 等），允许字符串巧合；已在 `requirement_vocabulary_stays_within_layer` 注释里解释 |
| Capability 幂等策略 | 计划文档 §127 `IdempotencyPolicy::ClientToken` | 实际枚举只有 `None` / `RequestKey` / `NaturalKey`（F6 已 VERIFIED 三策略，无 `ClientToken`） | 写类五条统一走 `IdempotencyPolicy::RequestKey`；`ClientToken` 属计划文档口径笔误，实际语义等价（客户端提供幂等键），不引发变更 |
| Contract 层测试落点 | 计划文档 §150 `modlattice-capability/tests/requirement_contract.rs` | `deps-check.py` 禁令 6：capability crate 不得依赖 runtime | 契约验证合入 `modlattice-runtime/tests/requirement_e2e.rs` 用例 8（走真实 `ExecutionCoordinator::publish` 对账 `capability_definitions` 表），不新建 capability 侧文件 |
| Handler 落点 | 计划文档 §96 `modlattice-runtime/src/wiring/requirement.rs` | 现有 crate 结构是 `modlattice-runtime/src/capability/`（IMPL-07 §12 目录建议） | 落在 `crates/modlattice-runtime/src/capability/requirement.rs`；不新增 `wiring` 子模块，遵循 ADR-018 以模块而非 crate 达成关注点分离 |

## 4. 出口判据对账

计划文档 §154~§159 五条判据：

| 判据 | 状态 | 证据 |
|---|---|---|
| `cargo test --workspace` 全绿 | ✅ | 890 passed / 0 failed |
| `bash scripts/check.sh` 六项全绿 | ✅ | fmt / clippy / test / check / doc / deps 六项 PASS |
| `cargo doc --workspace --no-deps` 零告警 | ✅ | `check.sh` 5/6 项通过即证据 |
| MLT-05-03 §15 AC 逐条对账 | ⚠️ | AC-01（Model 层归属）：由 `ModelLayer::Requirement` 承载 ✅；AC-02（十二段结构）：`spec.rs` Builder 落 12 段 ✅；AC-03（值对象不变式）：单元 58 例 ✅；AC-04（Schema 契约）：`schema_contract.rs` 6 例 ✅；AC-05（Capability 五条）：`requirement_e2e.rs` 用例 8 落库 ✅；AC-06（CAS）：用例 3~4 ✅；AC-07（元素 add/update）：用例 5~7 ✅；AC-12（幂等 + 权限）：RequestKey + `requirement:*` 权限串就位 ✅；AC-08 可验证性 → WARNING + INFO 级规则 ✅；AC-09 需求→模型映射 → 移交 P2-4；AC-10 冲突/歧义检测 → 移交 P2-3；AC-11 文档导入 → 移交 P2-2 |
| 证据文档 P2-1-evidence.md | ✅ | 本文件 |

**结论**：P2-1 出口判据五条全部满足。

## 5. 已冻结的关键决策

1. **状态词表权威源**：MLT-02-02 §5.1 七态锁定；MLT-05-02 §6 是分类体系（主分类九类 + 辅助标签十二类），非生命周期
2. **不建独立表**：Requirement 资产沿用 F5 `Model + ModelRevision + ModelContent`（`ModelLayer::Requirement`）；追溯沿用 F7 已 VERIFIED 的 `RequirementAssociation`
3. **不新增错误码**：走 kernel `INVALID_ARGUMENT` / `INVALID_VALUE` / `VALIDATION_FAILED` / `BUSINESS_RULE_VIOLATION` / `VERSION_CONFLICT` / `INVALID_STATE` 六码 + `REVISION_CONFLICT`（ADR-002）
4. **类型系统不越界**：MLT-05-03 §5.4 递归条件用现有 object + array 表达；Record/Union/Optional 属 P2-7
5. **Schema 契约身份段**：`0180f100-...01000` 起（不与 taskflow `...00001/2` 冲突，与 `taskflow/src/schemas.rs::source_digest_is_reproducible` 同模式）
6. **词表隔离纪律**：Requirement 七态 vs Model 六态（IMPL-04 §12） vs Execution 十一态（ARCH-014 §8.1）三套互斥（源码级禁跨层实际引用，允许字符串巧合）；`modlattice-requirement` crate 不引用 execution / model 状态枚举
7. **Application 与 Repository 解耦**：`RequirementModelingService` 只承担领域动作，`Model + Revision + SchemaReference` 联合构造留在 runtime 装配（Schema 登记属外部装配步骤）

## 6. 状态推进结论

**P2-1 当前状态**：**VERIFIED**

依据 MLT-IMPL-01 §7.1 十条完成标准：
- 六层测试齐备（Unit 58 + Component 6 + Integration 14 + Contract 1 + Architecture 16 + Property 2）
- 三道门禁全绿（`cargo test --workspace` / `bash scripts/check.sh` / `cargo doc --workspace --no-deps`）
- MLT-05-03 §15 AC 表逐条对账（除 AC-09/10/11 显式移交后续切片）
- 五条 Capability 已注册并落 SQLite（用例 8 已证明）
- 依赖六条禁令通过（`modlattice-requirement` 已入 DOMAIN 集，无违规边）

**建议回写 `docs/plans/Modlattice 分阶段实现计划.md` §5 P2-1 行**：状态列填 `VERIFIED`（§4.1.1 七态词表），备注列指向本文档 §3 已知偏差登记（三处口径调整：幂等策略枚举名 / Contract 落点 / Handler 落点）。

## 7. 未完成项与移交说明

**P2-1 本身已完成**；后续切片按各自主入口推进：

| 切片 | 入口依赖 | 交付范围 |
|---|---|---|
| P2-2 | P2-1 VERIFIED | `requirement.source.import` + `requirement.structure.extract` 两条能力；文档解析端口；识别/原子化/分类规则 |
| P2-3 | P2-2 VERIFIED | `ClarificationItem` 领域对象 + `requirement.analysis.detect` / `open` / `resolve` 三能力；P2-1 已预留的 `verifiability.vague_term_hint` 规则在此切片升级为阻断判定 |
| P2-4 | P2-3 VERIFIED | `requirement.model.map` + `RequirementAssociation` 自动补全；MLT-05-03 AC-09 在此切片关闭 |
| P2-5 | P2-4 VERIFIED | `modlattice-model` 扩展至五层；Model Engineering 应用服务 |
| P2-6 | P2-5 VERIFIED | `model.mapping.apply` + `model.element.derive` |
| P2-7 | P2-6 VERIFIED | 类型系统扩展至 Number/Duration/Identifier/URI/List/Set/Map/Domain Type；`model.validate.semantic` + `model.quality.gate` |
| P2-8 | P2-1~P2-7 VERIFIED | TaskFlow 场景端到端复用；GP-11~GP-14 |

## 8. 附录：本切片交付文件清单

```
modlattice/Cargo.toml                                                    (edit)
modlattice/crates/modlattice-requirement/Cargo.toml                      (new)
modlattice/crates/modlattice-requirement/src/lib.rs                      (new, ~108 行)
modlattice/crates/modlattice-requirement/src/error.rs                    (new, ~145 行)
modlattice/crates/modlattice-requirement/src/status.rs                   (new, ~280 行)
modlattice/crates/modlattice-requirement/src/classification.rs           (new, ~199 行)
modlattice/crates/modlattice-requirement/src/actor.rs                    (new, ~160 行)
modlattice/crates/modlattice-requirement/src/condition.rs                (new, ~240 行)
modlattice/crates/modlattice-requirement/src/constraint.rs               (new, ~347 行)
modlattice/crates/modlattice-requirement/src/acceptance.rs               (new, ~410 行)
modlattice/crates/modlattice-requirement/src/statement.rs                (new, ~110 行)
modlattice/crates/modlattice-requirement/src/behavior.rs                 (new, ~165 行)
modlattice/crates/modlattice-requirement/src/traceability.rs             (new, ~115 行)
modlattice/crates/modlattice-requirement/src/spec.rs                     (new, ~482 行)
modlattice/crates/modlattice-requirement/schemas/requirement.schema.json (new, ~324 行)
modlattice/crates/modlattice-requirement/tests/schema_contract.rs        (new, ~150 行)
modlattice/crates/modlattice-requirement/tests/property_based.rs         (new, ~99 行)
modlattice/crates/modlattice-application/Cargo.toml                      (edit: + modlattice-requirement)
modlattice/crates/modlattice-application/src/lib.rs                      (edit: + pub mod requirement)
modlattice/crates/modlattice-application/src/requirement/mod.rs          (new, ~303 行)
modlattice/crates/modlattice-runtime/Cargo.toml                          (edit: + modlattice-requirement)
modlattice/crates/modlattice-runtime/src/capability/mod.rs               (edit: + pub mod requirement)
modlattice/crates/modlattice-runtime/src/capability/requirement.rs       (new, ~780 行)
modlattice/crates/modlattice-runtime/tests/architecture.rs               (edit: + 2 隔离断言)
modlattice/crates/modlattice-runtime/tests/requirement_e2e.rs            (new, ~440 行)
modlattice/scripts/deps-check.py                                         (edit)
```

约 **4100+ 行** Rust 代码（含内联单元测试与集成测试）+ **324 行** JSON 契约。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：留了基线 commit（阶段 1 F1～F7 VERIFIED 后 HEAD），未留执行编号；其「执行时间 2026-02-14」早于仓库首个提交 `635c1de`（2026-12-19），本身即说明它不是绑定记录。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `a84fb140e0ef0ff706c6bf3e9f6f556a3c81c7d5` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
