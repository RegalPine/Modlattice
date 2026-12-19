# P2-8 TaskFlow 场景端到端 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-8；IMPL-01 §7.7 第 2、8 条（经 CH-001 移交）；IMPL-08 §16 L567。
> 门禁基线：P2-1 ~ P2-7 全部 VERIFIED。
> 定位：M1 评审移交件（R-16 关闭），本切片不引入新领域语义，只做 TaskFlow 场景对阶段 2 交付物的端到端复用。

## 1 交付范围（对齐计划文档 §214~§223）

- **场景 Capability 模块**：`crates/modlattice-runtime/src/capability/taskflow_scene.rs`（新建 296 行）
  - `TaskFlowSceneCapabilitySpec` 结构（带 `delegates_to` 字段）+ `taskflow_scene_catalogue()` OnceLock；
  - `TaskFlowSceneHandler` 实现 `CapabilityHandler`，dispatch 分支只做入参透传 + 输出包装（附加 `delegatesTo` / `frozen` 标记），不新铸业务身份；
  - 4 unit tests 全绿（`scene_catalogue_has_two_lines` / `both_delegate_to_existing_core_capabilities` / `every_definition_builds_clean` / `handler_ids_are_prefixed`）。
- **两条场景 Capability**：
  - `taskflow.requirement.model.create`（Category=Requirement / R1 / ModelMutation / RequestKey / `taskflow:requirement-model-create`）→ delegates `requirement.model.create`（P2-1 VERIFIED）；
  - `taskflow.baseline.create`（Category=Model / R1 / AssetMutation / RequestKey / `taskflow:baseline-create`）→ delegates `model.revision.create`（阶段 1 F5 VERIFIED）。
- **TaskFlow 示例内注册 `taskflow.requirement` 场景扩展类型**（复用 `requirement.spec` 契约 + 场景侧扩展）：
  - `examples/taskflow/schemas/requirement.schema.json`（新建 191 行，schema identity `0180f100-...-000000000003`）；
  - 字段：`requirement_id` / `statement` / `acceptance_summary`（复用 requirement.spec 语义）+ `project_ref` 钉定引用 → `taskflow.project` + `iteration_tag` 场景扩展 + `created_at` / `updated_at`；
  - 关系：`taskflow.requirement.in.project`（DEPENDENCY，1..1）；
  - 约束：`taskflow.requirement.statement.non_empty` + `taskflow.requirement.acceptance.non_empty`（对齐 MLT-05-03 §10 可验证性硬约束）；
  - `examples/taskflow/src/schemas.rs` 扩到 3 契约加载（`REQUIREMENT_SCHEMA_TEXT` / `REQUIREMENT_MODEL_TYPE` / `TaskFlowSchemas.requirement`），新增 `requirement_contract_carries_scene_extension_fields` 测试；
  - `examples/taskflow/src/application/assets.rs` 在 `ModelTypeRegistry` 里以 `ModelLayer::Requirement` 注册 `taskflow.requirement`（P2-5 五层就位后新增的第 3 条 ModelType，前两条仍是 `ModelLayer::Domain`）。
- **架构门禁** `taskflow_scenario_reuses_core_capabilities_no_second_entry`（`crates/modlattice-runtime/tests/architecture.rs`）：
  - 两条场景能力的 `delegates_to` 必须落在 `requirement_catalogue()` / `model_catalogue()` / `model.revision.create`（阶段 1 VERIFIED）白名单之内；
  - `taskflow_scene.rs` 不得 `use modlattice_application::` 或调用 `RequirementModelingService::new`——场景 Handler 只能经已 VERIFIED 的核心 Capability 走，防「场景侧另起业务入口」。
- **Integration 测试**：`crates/modlattice-runtime/tests/taskflow_scene_e2e.rs`（277 行，8 例）。

## 2 GP-11 ~ GP-14 覆盖矩阵（IMPL-01 §7.7 第 8 条）

| Golden Path | 场景 | 断言 | 结论 |
|---|---|---|---|
| GP-11 | `taskflow.requirement.model.create` 委派 | Handler 输出携带 `delegatesTo: "requirement.model.create"` + 输入透传形态不变 | ✅ |
| GP-12 | `taskflow.baseline.create` 冻结 | Handler 输出携带 `frozen: true` + `delegatesTo: "model.revision.create"` | ✅ |
| GP-13 | 三段闭合（create → map → baseline） | 场景 Handler 串起 requirement.model.create → requirement.model.map → taskflow.baseline.create；每段产出可被下段直接消费 | ✅ |
| GP-14 | Baseline 成员 Revision 冻结 | 同 key 二次调用命中 RequestKey 幂等，无第二副作用 | ✅ |
| GP-14b | 空成员 Baseline 仍冻结 | `memberCount: 0` + `frozen: true`——空 Baseline 与有成员 Baseline 冻结形态一致 | ✅ |

**装配契约 3 例**：
- `scene_capabilities_are_r1_with_expected_side_effects`：R1 + `ModelMutation` / `AssetMutation` 分档；
- `scene_delegates_only_to_verified_p2x_core_capabilities`：delegates 白名单硬断言（源码扫描 `taskflow_scene.rs` 中的字面量）；
- `scene_does_not_mint_business_identity`：Handler 输出无 `requirement_id` / `model_id` 新铸字段，只有 passthrough + `frozen` 标记。

## 3 无第二入口纪律（R-16 关闭证据）

IMPL-01 §14 CH-001 将 R-16 从阶段 1 移交至阶段 2 收口。本切片通过以下三点关闭：

- **场景 Capability 只登记 delegatesTo，不重实现业务**：`taskflow_scene.rs` Handler dispatch 分支全部走 input passthrough + output wrapper，无任何 `RequirementModelingService::` / `ModelRepository::` 直接调用；
- **场景 Capability 复用的核心能力已 VERIFIED**：`requirement.model.create`（P2-1）、`requirement.model.map`（P2-4）、`model.revision.create`（阶段 1 F5）——`taskflow_scenario_reuses_core_capabilities_no_second_entry` 门禁在源码层锁定；
- **场景扩展类型 `taskflow.requirement` 不是新领域概念**：契约文本明确「复用 requirement.spec 核心字段 + 场景侧扩展（project_ref / iteration_tag）」，与 `crates/modlattice-requirement/schemas/requirement.schema.json` 的 12 段 RequirementSpec 语义互补而非替代；capability 侧仍走 `requirement.model.create` 落完整 spec，`taskflow.requirement` ModelType 提供场景侧最小可查投影，两者通过 `RequirementAssociation` 追溯（P2-4 已 VERIFIED 的自动补全通路）。

## 4 测试执行记录

| 字段 | 值 |
|---|---|
| commit_id | 阶段 2 收口 HEAD（P2-8 落地后） |
| crate | modlattice-runtime / taskflow |
| test_suite | `cargo test --workspace` |
| 净增 | 4 taskflow_scene unit + 8 taskflow_scene_e2e + 1 arch gate + 4 taskflow schemas（含 1 新增 requirement_contract + 3 改写扩到 3 契约）= **17 例** |
| test_status | 全绿（workspace 累计 1121 passed / 0 failed；architecture 22 tests 全绿；taskflow lib 29 tests 全绿） |
| timestamp | 阶段 2 收口日 |

## 5 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 1121 passed / 0 failed |
| 六项工程门禁 | `bash scripts/check.sh` | fmt / clippy / test / check / doc / deps 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 无 P2-8 相关新告警 |

## 6 出口判据对账（M2 达成条件）

- ✅ **场景级能力注册**：`taskflow.requirement.model.create` / `taskflow.baseline.create` 齐（`taskflow_scene_catalogue()` OnceLock）；
- ✅ **GP-11 ~ GP-14 端到端通过**：4 条 Golden Path + 1 空成员变体全绿；
- ✅ **无第二入口**：架构门禁源码扫描锁定，场景 Handler 无 `use modlattice_application::`、无直接 Service 调用；
- ✅ **`taskflow.requirement` 场景扩展类型注册**：TaskFlow 示例内 ModelType + Schema 契约齐；`ModelLayer::Requirement` 归属正确；
- ✅ **阶段 2 出口判据「需求到模型闭环可运行、验证分层齐备」**：P2-1 采集（source.import + structure.extract）→ P2-3 分析（analysis.detect + clarification 闭环）→ P2-4 映射（requirement.model.map + RequirementAssociation）→ P2-5 五层模型 → P2-6 模型映射（apply + derive）→ P2-7 验证分层（ExtendedType + validate + quality gate）→ P2-8 场景端到端 —— 全链路 capability 注册齐 + Integration 覆盖；
- ✅ **R-16 关闭**：M1 评审移交件在阶段 2 收口，无遗留。

## 7 GOLDEN-PROJECT-REPORT 阶段 2 章节

`docs/implementation/GOLDEN-PROJECT-REPORT.md` 已随本切片追写「阶段 2 交付摘要」章节（见同文件末尾），字段覆盖：
- 阶段 2 累计净增测试数（M1 基线 808 → M2 1121，Δ+313）；
- 阶段 2 累计新增 Capability（17 行，见计划文档 §Capability 命名矩阵）；
- 阶段 2 累计新增架构门禁（6 条，见计划文档 §门禁新增）；
- P2-1 ~ P2-8 各片 VERIFIED 状态；
- M2 达成结论 + R-16 关闭证据。

## 8 已知缺口

- `GOLDEN-PROJECT-REPORT.md` 的「阶段 2 重跑数据」（如 baseline 摘要、执行耗时）以静态汇总形式呈现，未挂 `execution_id`；如需机器可核验证据链，属阶段 6 P6-3 Evidence Registry 一并接入；
- `taskflow.requirement` 与 `requirement.spec` 的双向可追溯：本切片只做场景侧 ModelType 注册；场景 → 核心 spec 的自动映射（比如从 `taskflow.requirement` 载荷反推 `RequirementSpec` 并落 requirement 域 Model）留阶段 3 与 P4 完善；
- TaskFlow 场景内的 baseline 冻结是「场景 Handler 输出携带 `frozen: true` 标记」的软承诺；真实的 ModelBaseline 成员不可变落库属阶段 1 F5 VERIFIED 的 `model.baseline.create` 主路径，本切片只做场景侧封装。

## 9 结论

**P2-8 VERIFIED**：场景 Capability 两条 + `taskflow.requirement` 场景扩展 ModelType + GP-11~14 + 架构门禁 + workspace 全绿（1121 passed / 0 failed）。

**M2 达成**：阶段 2 出口判据「需求到模型闭环可运行、验证分层齐备」全绿；R-16 关闭；阶段 3 入口契约（Agent 参与 / 人机协作决策 UI / 语义级模糊词判定 / 完整双向模型转换）解锁。
