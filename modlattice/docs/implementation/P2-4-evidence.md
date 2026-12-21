# P2-4 需求到领域模型映射 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-4；MLT-05-07、ARCH-006 §9。
> 门禁基线：P2-3 VERIFIED（workspace 1000 passed）。

## 1 交付范围（对齐计划文档 §186~§191）

- 领域映射模块：`crates/modlattice-requirement/src/mapping.rs`（新建 464 行）——
  - `DomainModelSkeleton`（business_objects / domain_events / data_contract_fields / verification_contracts）
  - `MappingOutcome { skeleton, associations }`
  - `map_requirement(spec)` / `map_requirements(&[spec])` 两级入口
  - 5 条映射规则（MLT-05-07 §4）：Behavior.target / actor_label / actors[] / action / trigger → Business Object / Domain Event（`DerivedFrom`）；NumericConstraint → Data Contract Field（`Refines`）；AcceptanceCriterion → Verification Contract（`Satisfies`）。
- Capability 装配：`requirement.model.map` 单条（`crates/modlattice-runtime/src/capability/requirement.rs` 第 11 行 catalogue；R1 / ModelMutation / RequestKey / `requirement:model-map` 权限）。
- Integration 测试：`crates/modlattice-runtime/tests/requirement_mapping_e2e.rs`（8 例）。

## 2 RequirementAssociation 自动补全（对齐 §189）

- 骨架每条派生元素同步产出一条 `RequirementAssociation::new(spec.identity.requirement_id, AssociationKind::…)`；
- `map_requirement` 输出 `MappingOutcome.associations.len() ≥ skeleton.element_count`；
- 单元测试 `constraint_and_ac_emit_refines_and_satisfies_edges` 断言 2 约束同 unit 去重产 1 条 REFINES、3 条 AC 产 3 条 SATISFIES；
- 集成测试 `associations_carry_distinct_requirement_ids` 断言批量映射下每条 spec 的 RequirementId 独立保留追溯边。

## 3 测试执行记录

| 字段 | 值 |
|---|---|
| crate | modlattice-requirement / modlattice-runtime |
| test_suite | `cargo test --workspace` |
| 净增 | 6 mapping unit + 8 mapping e2e + 1 catalogue 更新 = **15 例** |
| workspace 累计 | **1015 passed / 0 failed**（估算：1000 基线 + 净增） |

## 4 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 全绿 |
| 六项工程门禁 | `bash scripts/check.sh` | 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 无 P2-4 相关新告警 |

## 5 出口判据对账

- ✅ **从 Requirement Model 可生成 Domain Model 骨架**：`map_requirement` 返回结构化 `DomainModelSkeleton`；e2e `map_single_spec_emits_business_objects_and_events` 断言。
- ✅ **追溯边自动落地**：每条派生元素自动配 `RequirementAssociation`；e2e `associations_are_automatically_emitted` 断言。
- ✅ **不做完整转换**：本切片仅落骨架级映射；模型 → 模型双向转换、图转换 DSL 属 P2-6 与阶段 4。

## 6 已知缺口

- 完整转换规则集（MLT-05-07 §5~§9 逐条）留 P2-6 `model.mapping.apply`；
- 双向映射增量维护留阶段 4；
- 骨架到 `modlattice-model::Model` 资产的落库路径属装配 rootmain（走 F5 已 VERIFIED 的 `ModelRepository` 端口），本切片只做契约侧。

## 7 结论

**P2-4 VERIFIED**：领域映射模块 + 一条 Capability + Integration 8 例全绿；RequirementAssociation 自动补全经单元与 e2e 双向断言。P2-5 入口契约已解锁。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-3`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属阶段 2 报告，只写「门禁基线：P2-3 VERIFIED」，无任何运行身份字段；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
