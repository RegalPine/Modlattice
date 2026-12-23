# MDP5 证据：MODEL-P5 跨模型映射与一致性（MDP5-01~06）

- execution_id：`EXEC-6fd9cab-37450-P5`（沿用 MDP0~MDP4 形制：HEAD + 生成进程号 + 批次合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-23`
- 基线 commit：`6fd9cab`（`git remote -v` 为空 → **禁以 CI 名义宣称通过**；本文件所有「绿」均为本机实测读数）
- 范围：MODEL-P5 六卡（MDP5-01~06）
- 落点：领域类型落 `modlattice/crates/modlattice-model/src/{mapping,consistency}/`；执行落 `modlattice-runtime/src/capability/{model.rs,consistency.rs}`；追溯复用 `modlattice-repository::TraceRepository`；**零新建 crate**（依计划 §落点表 + MC-07）
- 扫描面声明：本文件不在 `poc/scripts/xref-check.py` 的引用扫描面内（该脚本只扫 `docs/plans/*.md` + ADR-025/026 的 `MLT-FV…§` 面）。故本文件的 `MLT-*`/§ 号引用**不宣称「门禁已校验」**，有效性靠计划附录 B B1 本地自检兜底。

## 0. 诚实门槛（最高优先）

> **本轮不宣称 G3/G4 已开闸。** 承接 `MDP4-evidence.md §0`：P4 系用户在「无视硬闸」裁决下推进的治理例外，G3 仍 BLOCKED（用户裁决）。P5 同在此例外窗口内推进。
> 因此：本文件把 MDP5-01~06 判为「卡内正向判据正面达成」，**不等于**阶段 VERIFIED、不等于主计划 §14 验收 VERIFIED。`architecture 37 绿`／`deps-check 绿`／`xref EXIT=0` 均**不构成** G3/G4 证据。
> C4 形式一致性首期只占位（`NOT_EXECUTED`），属 P6 + G4 硬闸，本批**不做** Hoare/Lean/SMT（计划 §8 不做清单）。

## 1. 环境指纹

| 项 | 值 |
|---|---|
| os / arch | Darwin / arm64 |
| HEAD | `6fd9cab`（工作区含本轮改动，未提交） |
| python | 3.14.3 |
| remote | 空（本机实测） |

## 2. 交付物清单

**新增（modlattice-model 领域类型，共 9 文件）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `src/mapping/mod.rs` | 32 | MDP5-01（模块出口 + re-export + 映射≠生成边界文档） |
| `src/mapping/kind.rs` | 131 | MDP5-01（MappingKind 8 值 + MappingDirection 5 值，§4.2/§4.3） |
| `src/mapping/rule.rs` | 70 | MDP5-01（MappingRule + RuleStatus，§5） |
| `src/mapping/definition.rs` | 88 | MDP5-01（MappingDefinition，身份用 kernel EntityId） |
| `src/mapping/conflict.rs` | 164 | MDP5-01/05（MappingConflictKind 9 + AdjudicationOption 6 + DecisionRecord） |
| `src/consistency/mod.rs` | 23 | MDP5-03 |
| `src/consistency/layer.rs` | 59 | MDP5-03（ConsistencyLayer C0~C4，§6.1~§6.5） |
| `src/consistency/rule.rs` | 117 | MDP5-03（ConsistencyRuleKind 11 + Severity 4 + Scope） |
| `src/consistency/report.rs` | 118 | MDP5-03（ConsistencyReport/Finding/Status 四态） |

**新增（runtime 执行层）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `src/capability/consistency.rs` | 598 | MDP5-03/04/05（consistency_catalogue 独立登记表 + ConsistencyHandler + C0~C4 + adjudicate） |

**新增（测试，共 3 文件）**

| 文件 | 行 | 用例数 | 承接卡 |
|---|---|---|---|
| `modlattice-model/tests/mapping_definition.rs` | 161 | 7 | MDP5-01 |
| `modlattice-runtime/tests/model_mapping_p5_e2e.rs` | 364 | 8 | MDP5-02/04/05 |
| `modlattice-runtime/tests/model_consistency_e2e.rs` | 456 | 14 | MDP5-03/04/05 |

**修改（4 文件，+225 −17）**

| 文件 | 性质 |
|---|---|
| `modlattice-model/src/lib.rs` | +12（注册 mapping/consistency 模块 + 模块地图行 + pub use） |
| `modlattice-runtime/src/capability/model.rs` | +203（dispatch 扩 mappingDefinition/relations/conflicts/追溯写边 + link_trace + with_baselines_and_traces/with_traces） |
| `modlattice-runtime/src/capability/mod.rs` | +2（`pub mod consistency;` + re-export） |
| `modlattice-runtime/src/assembly.rs` | +25（model_catalogue 循环注入 traces；consistency 注册循环注入 traces） |

## 3. 零改动核验（复刻 MDP4-evidence L61 双锁纪律）

| 目标 | git diff 行数 | 结论 |
|---|---|---|
| `modlattice-runtime/tests/architecture.rs` | **0** | 未新增/未改门禁，靠既有 `mapping_is_capability_entry_only` + `catalogue_has_two_lines` 覆盖 |
| `modlattice/scripts/deps-check.py` | **0** | 未新建 crate、未新增跨层依赖边 |
| 全部 `Cargo.toml` | **0** | 未增依赖（复用 runtime 既有 modlattice-repository/kernel/model 依赖） |
| `modlattice-traceability` crate | **0** | 追溯本体零改 |
| `modlattice-repository` crate | **0** | 无新表、无新 TraceKind 变体、无加列 |
| `modlattice-storage-sqlite` crate | **0** | 无迁移 |

## 4. 逐卡判据 → 测试 → 实跑读数

### MDP5-01 映射定义与规则（A05）

- 判据：映射种类与方向可区分；映射与生成边界不混淆。
- 测试：`mapping_definition.rs`
  - `mapping_kind_has_eight_distinct_labels`（8 值 + as_str 双射）
  - `mapping_direction_has_five_distinct_labels`（5 值）
  - `mapping_kind_is_disjoint_from_generation_vocabulary`（§2.4 与生成词面无交集）
  - `conflict_and_adjudication_vocabularies_are_locked`（9 冲突 / 6 裁决）
  - `decision_record_requires_rationale_and_owner`（rationale/decided_by 非空）
  - `mapping_kind_serde_round_trips` / `bidirectional_has_both_forward_and_backward`
- 实跑：`cargo test -p modlattice-model --test mapping_definition` → **7 passed; 0 failed**。

### MDP5-02 映射执行经既有 capability 入口

- 判据：旁路入口存在即红（既有 architecture 门禁覆盖）；1.0.0 入参回归安全。
- 实现：`model.mapping.apply` 分支保持函数名 `apply_mapping_rules`（门禁锁定），新增可选 `mappingDefinition` 透传 + 输出追加 `conflicts[]`/`relations[]`；新私有函数命名 `mapping_relation`/`link_trace` 避开禁用名。
- 测试：`model_mapping_p5_e2e.rs`
  - `legacy_input_behaves_unchanged`（P2 入参回归）
  - `mapping_definition_metadata_passthrough`（kind/direction）
- 门禁：`cargo test -p modlattice-runtime --test architecture` → **37 passed**（含 `mapping_is_capability_entry_only` + `catalogue_has_two_lines` len==5）。

### MDP5-03 一致性规则体系与 C0~C4 层次（A06）

- 判据：五层各自可单独触发；注入冲突 100% 检出且定位到元素身份；异常返回 BLOCKED 不假报 INCONSISTENT；C4 占位不报错。
- 实现：独立 `consistency_catalogue()`（OnceLock），不回填 `model_catalogue`（5）/`modeling_catalogue`（3）。
- 测试：`model_consistency_e2e.rs`
  - `each_layer_can_be_triggered_independently`（C0~C4 逐层回显）
  - `c0_detects_dangling_reference_with_element_identity`（finding.involvedElements 非空且含 ghost 元素身份）
  - `c1_detects_invalid_relationship_endpoint` / `c2_flags_missing_relation_kind` / `c3_flags_self_mapping_as_info`
  - `c3_over_bound_returns_blocked_not_inconsistent`（>1000 → BLOCKED）
  - `c4_returns_pending_placeholder`（NOT_EXECUTED）
  - `c0_clean_relations_are_consistent`
- 实跑：`cargo test -p modlattice-runtime --test model_consistency_e2e` → **14 passed; 0 failed**。

### MDP5-04 追溯落既有 crate

- 判据：不新建第二套关系存储。
- 实现：复用 `TraceRepository::link()` + 既有 `TraceKind::{MapsTo, DerivedFrom, ValidatedBy}`（record.rs 已存在，本批未改）；`link_trace` 统一写边；只对携带元素级 UUID 身份的关系写边（满足端点校验，字段级关系不写）。
- 测试（回读断言）：
  - `mapping_apply_links_maps_to_edges`（MAPS_TO 边存在 + status=Proposed）
  - `derive_links_derived_from_edge`（DERIVED_FROM 边存在）
  - `field_only_relations_write_no_trace_edges`（无元素身份 → 不写）
  - `consistent_check_links_validated_by_edge` / `inconsistent_check_writes_no_validated_by_edge`
- 证据：repository / sqlite crate git diff = 0（§3）。

### MDP5-05 映射冲突与裁决

- 判据：冲突不被静默覆盖；裁决含来源与责任；双向同步可复现。
- 实现：`apply_mapping_rules` 目标键碰撞时记 `conflicts[]` 并恢复原值（不覆盖）；`model.mapping.adjudicate`（R1/AssetMutation/RequestKey）产出 canonical + ContentDigest 确定性摘要。
- 测试：
  - `target_collision_is_recorded_not_overwritten`（冲突非空 + 保留首值）
  - `collision_is_reproducible_across_two_runs`（两次同输入 → 同冲突集 deep-equal）
  - `derive_is_reproducible_and_carries_stable_identity`
  - `adjudicate_records_source_and_responsibility`（decidedBy/rationale/evidenceRefs 非空 + provenanceType=MAPPED）
  - `adjudicate_digest_is_reproducible`（同输入 → 同 decisionDigest）
  - `adjudicate_rejects_missing_responsibility` / `adjudicate_rejects_unknown_option`

### MDP5-06 门禁判据

- `cargo test -p modlattice-runtime --test architecture` → **37 passed**（双锁零改动仍绿）。
- `python3 modlattice/scripts/deps-check.py` → ✓ 全通过。
- `python3 poc/scripts/xref-check.py` → ✓ 四向交叉引用可解析，`EXIT=0`。
- `cargo fmt --check -p modlattice-model -p modlattice-runtime` → 0 diff。
- `cargo clippy -p modlattice-model -p modlattice-runtime --all-targets -- -D warnings` → 0 警告。

## 5. 连带回归（既有测试未被破坏）

| 套件 | 结果 |
|---|---|
| `modlattice-runtime --test model_mapping_e2e`（P2 已验收，未改） | 9 passed |
| `modlattice-runtime --test installed_platform_capabilities`（装配全链含新能力） | 2 passed |
| `modlattice-runtime` 全量 | 全绿（含 lib 70 + 各集成套件） |
| `modlattice-model` 全量（含 doc-tests） | 全绿 |
| `modlattice-mcp / -rest / -server / -cli / -local` | 全绿（能力自动从 catalogue 构建，新增 2 条不破坏计数） |

## 6. 已知边界与后续

- 追溯写边取「元素级 UUID 身份」：骨架级字段名（无 UUID）不写边，符合 TraceRepository 端点校验；图转换 DSL / 双向增量维护（P4-2/P4-3）不在本批。
- C1 结构 / C3 行为为 P0 浅层检查（基数/可达性用有界内存索引绕过，未改 TraceQueryEngine 分页）；深度语义/形式化留 P6。
- MDP5-05 裁决留痕以确定性摘要（ADR-017 canonical + ContentDigest）作为可复现锚点，`provenanceType=MAPPED`；未额外建 ProvenanceRepository 写库路径（避免第二套存储 + 端口注入扩散），如后续需入库可在装配层单点接线。
