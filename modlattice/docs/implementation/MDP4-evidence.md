# MDP4 证据：MODEL-P4 语言 Adapter 与原生语义保留（MDP4-01~07）

- execution_id：`EXEC-8bbbbcb-37450-035249`（沿用 MDP0~MDP3 形制：HEAD + 生成进程号 + UTC 时刻合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-23`
- 基线 commit：`8bbbbcb`（`git remote -v` 为空 → **禁以 CI 名义宣称通过**；本文件所有「绿」均为本机实测读数）
- 范围：MODEL-P4 七卡（计划 §7）+ 连带 MODEL-P3 前置五卡（§6，取证见 `MDP3-evidence.md §10`）
- 落点：全部落 `modlattice/crates/modlattice-model/src/language/`（含 `{uml,bpmn,c4}` 子模块）与 `modlattice-runtime/src/capability/model.rs`；**零新建 crate**（依 MDP1-evidence §2/§3 + D4）
- 扫描面声明：本文件不在 `poc/scripts/xref-check.py` 的引用扫描面内（该脚本只扫 `docs/plans/*.md` + ADR-025/026 的 `MLT-FV…§` 面）。故本文件的 `MLT-*`/§ 号引用**不宣称「门禁已校验」**，有效性靠计划附录 B B1 本地自检兜底。

## 0. 诚实门槛（最高优先）

> **本轮不宣称 G3 已开闸。** 计划 §6 表 `MDP3-01` 依赖列写 `G3`，而 `acceptance-manifest.py` 实测仍判 **BLOCKED**（4 个 `external:true` job 无真实 runner 记录 → 阶段 8 未 VERIFIED → 条件(a) FALSE，见 `MDP3-evidence.md §2/§9`）。P4 是在**用户明确裁决「无视硬闸，直接排 P4」**下推进的，属已登记的治理例外，风险由用户承担。
> 因此：本文件把 MDP4-01~07 判为 VERIFIED 的语义**严格限于「卡内正向判据正面达成」**，不等于阶段 VERIFIED、不等于 G3 开闸、不等于主计划 §14 的验收 VERIFIED。`xref EXIT=0`／`check.sh` 全绿也**不构成** G3 证据。

## 1. 环境指纹

| 项 | 值 |
|---|---|
| os / arch | Darwin 25.6.0 / arm64 |
| ncpu / mem | 8 / 17179869184 B |
| python | 3.14.3 |
| HEAD | 8bbbbcb（工作区含本轮改动，未提交） |
| 计划文档 sha256（开工基线） | `30648aa9…`（与 `MDP3-evidence.md §9` 记录的推进后基线一致） |
| 门禁快照备份 | `target/gate/steps.tsv` 开工前备份至 `/tmp/steps-pre-p4.tsv.bak` |

## 2. 交付物清单（可 ls 验证；行数实测 `wc -l`）

**新增（modlattice-model）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `src/language/mod.rs` | 80 | MDP4-01（模块出口 + 内置 kind 集中助手） |
| `src/language/adapter.rs` | 263 | MDP4-01 |
| `src/language/registry.rs` | 440 | MDP4-01 |
| `src/language/identity.rs` | 313 | MDP3-04 |
| `src/language/metamodel.rs` | 239 | MDP3-04 |
| `src/language/uml/mod.rs` | 422 | MDP4-02 |
| `src/language/bpmn/mod.rs` | 456 | MDP4-03 |
| `src/language/c4/mod.rs` | 714 | MDP4-04 |
| `src/language/diagnostics.rs` | 276 | MDP4-05 |
| `src/language/fidelity.rs` | 178 | MDP4-05 |
| `src/language/roundtrip.rs` | 243 | MDP4-06 |
| `src/content/native.rs` | 152 | MDP3-02 |
| `src/element/identity_mapping.rs` | 243 | MDP3-03 |
| `tests/a01_identity_stability.rs` | 141 | MDP3-01 |
| `tests/language_adapters.rs` | 201 | MDP4-02~06（三语言联合闸） |

**改动（均为加法）**：`src/lib.rs`（`pub mod language;` + crate 根 `pub use`）、`src/content/mod.rs`、`src/element/mod.rs`、`crates/modlattice-model/Cargo.toml`（+`quick-xml`）、`modlattice/Cargo.toml`（workspace deps +4 行）、`Cargo.lock`。
**改动（modlattice-runtime）**：`src/capability/model.rs`（`modeling_catalogue()` + `LanguageAdapterHandler` + 6 单测）、`src/capability/mod.rs`（re-export）、`src/assembly.rs`（注册循环）、新增 `tests/language_adapter_e2e.rs`（263 行 / 4 tests）。

## 3. 逐卡判据实测（计划 §7 判据列逐条对表）

| 卡 | 判据（计划原文要点） | 实测取证 | 判定 |
|---|---|---|---|
| MDP4-01 | 注册与解析经 `MLT-14-05` §9 入口；不自建第二套插件体系（MC-05）；无匹配必须显式报错 | 同步 `LanguageAdapter` trait（`adapter.rs:246` 实四方法：`descriptor` / `detect` / `parse` / `project_digest`，即计划 §6 所述 P0 必需子集）+ `AdapterDescriptor` + `AdapterContext` + `AdapterError`；`AdapterRegistry` 为数据驱动 `BTreeMap<(LanguageId, FormatTag), _>`，注册即 `register`、解析即 `resolve`；**挂载走既有 capability 链**：`modeling_catalogue()` 三条 `model.adapter.{catalogue,detect,parse}` → `CoreRuntime::ensure_active` + `persistent_registry`（`assembly.rs`），零新建插件体系；无匹配显式 `UNSUPPORTED_LANGUAGE/UNSUPPORTED_VERSION/UNSUPPORTED_FORMAT`（`registry.rs` 单测 `unregistered_language_reports_unsupported_language`、`known_language_unknown_format_reports_unsupported_format`、`version_mismatch_reports_unsupported_version`；重复注册 `duplicate_language_format_is_rejected_not_overwritten`） | VERIFIED |
| MDP4-02 | XMI 解析后原生语义保留；结构提取可核对；身份跨两次解析稳定 | `uml/mod.rs` 用 `quick-xml` **pull 事件流单遍**解析（IMPL-06 §365，不做 DOM 全量）；保留 `xmi:id` / namespace / profile / stereotype / extension / source location；单测 `detect_accepts_xmi_and_rejects_foreign_bytes`、`known_metaclasses_are_projected_with_semantic_key_identity`、`identity_is_stable_across_two_parses_of_same_input`、`unknown_element_is_diagnosed_not_dropped`、`profile_stereotype_is_marked_unsupported_but_native_preserved` | VERIFIED |
| MDP4-03 | 流程图构建与控制流分析可核对；未知元素零静默丢弃 | `bpmn/mod.rs` 解析 BPMN 2.0 XML：Flow Node / SequenceFlow / MessageFlow / Gateway / Event；`control_flow_is_reconstructable` 从 SequenceFlow 重建可达路径；`unknown_element_diagnosed_di_loss_recorded` 同时断言诊断与损失记录；`detect_matches_bpmn_only`、`identity_stable_across_parses` | VERIFIED |
| MDP4-04 | 架构元素解析、层级与依赖关系可核对；身份跨两次解析稳定 | `c4/mod.rs` **手写最小递归下降**解析 Structurizr DSL（零新增重依赖）；`elements_relations_and_hierarchy_are_preserved`（层级 contains 关系）、`tags_and_direction_recorded_and_dsl_key_not_raw_identity`（DSL Key 只作映射输入，永久身份走 `ElementId::from_semantic_key`，IMPL-08 §572）、`views_block_is_unsupported_not_silent`（首期范围外显式 `UNSUPPORTED`）、`detect_matches_dsl`、`identity_stable_across_parses` | VERIFIED |
| MDP4-05 | 未知元素逐条进诊断而非丢弃；语义损失可枚举且带来源追踪 | `diagnostics.rs`：`DiagnosticCode::{UnknownElement, UnsupportedFeature, IdentityConflict, MalformedInput, …}` + `SourceLocation{native_tag, native_id, path_hint}` + Parse Completeness；**投影写回被拒也留痕**（`AdapterDiagnostic::projection_rejected`，覆盖三语言 6 处 `add_element`/`add_relationship` 失败面）；`fidelity.rs`：六级 `EXACT/LOSSLESS_WITH_EXTENSIONS/PARTIAL/LOSSY/UNSUPPORTED/UNKNOWN` 与损失逐项并列；单测 `unknown_elements_are_counted_and_never_dropped`、`clean_parse_reports_complete`、`malformed_input_marks_unknown_completeness`、`fidelity_wordlist_matches_the_six_documented_levels`、`report_keeps_level_and_itemized_losses_together` | VERIFIED |
| MDP4-06 | Round-trip 差异可枚举；隔离形态明确为同进程内置 | `roundtrip.rs`：`RoundTripKind{Syntactic,Structural,Semantic}` + `DiffItem{kind, element: Option<ElementId>, detail}` + `count_of/worst`；未修改内容原样保留原生字节（`NativeContentReference` 摘要恒等）；单测 `identical_documents_yield_clean_diff`、`rename_same_identity_is_semantic_not_structural`、`removed_element_is_structural`；隔离形态 = 同进程内置，**本模块零 IPC/FFI/WASM**（IMPL-05 §12.1） | VERIFIED |
| MDP4-07 | architecture 绿；deps-check 绿；check.sh 全绿；只记 commit_id + execution_id | 见 §5 全部实跑读数；`deps-check.py` 与 `architecture.rs` **本轮零改动**（`git diff` = 0 行），双锁本身不变仍绿 | VERIFIED |

## 4. Test Plan 六项可证伪证据

| Test Plan 项 | 取证位置（测试名） | 实测 |
|---|---|---|
| 身份稳定性（§14-1） | `tests/language_adapters.rs::identity_is_stable_across_two_parses_for_all_three_languages` + 各语言 `identity_stable_across_parses`×3 | 同一输入两次解析逐元素 `ElementId` 完全相等（三语言） |
| 零静默丢弃（§14-2） | `injected_unknown_elements_are_never_silently_dropped`；`unknown_element_is_diagnosed_not_dropped`（uml）、`unknown_element_diagnosed_di_loss_recorded`（bpmn）、`views_block_is_unsupported_not_silent`（c4） | 注入未知元素的三份样本未知计数非零且逐条落 `UNKNOWN_ELEMENT`，带 `SourceLocation` 可定位 |
| 注入冲突可定位 | `conflicting_native_mapping_is_rejected_not_overwritten`、`duplicate_language_format_is_rejected_not_overwritten`、`same_key_reregistration_is_conflict_not_silent_overwrite` | 报错非静默覆盖 |
| Round-trip 可枚举 | `native_bytes_are_preserved_so_round_trip_loss_is_enumerable` + roundtrip 3 单测 | 差异分级 `SYNTACTIC/STRUCTURAL/SEMANTIC`，未修改内容原样保留 |
| 无匹配显式报错 | `unregistered_language_reports_explicit_unsupported`（model）、`adapter_entry_refuses_unmatched_language_and_format_explicitly`（runtime 单测）、`unmatched_language_fails_with_a_stable_code_instead_of_guessing`（e2e） | 返回 `UNSUPPORTED_*` 且对外稳定码 `INCOMPATIBLE_ASSET`（未新增码表） |
| 门禁双锁 + 计划回填 | §5 全部读数；§7 预算 | 见下 |

补充：`fidelity_reports_partial_when_unknown_present_but_native_kept`（保真度与损失分离）、`cross_revision_identity_alignment_via_semantic_key`（跨修订对齐）、`adapter_entry_keeps_identity_scoped_by_model_id`（身份按 model_id 界定）、`adapter_entry_carries_the_three_gates_in_its_output`（入口回显三硬闸）、`adapter_entry_requires_model_id_and_content`（入参不缺省猜测）、`adapter_capabilities_are_installed_and_discoverable` / `parse_through_the_shared_runtime_exposes_all_three_gates` / `repeated_parse_yields_the_same_projection_through_the_entry`（真实 `CoreRuntime` 装配链端到端）。

## 5. 门禁实跑读数

### 5.1 定点项（读数均取自 §5.3 第 3 跑的 `check.sh` 同源日志）

- `cargo test -p modlattice-model`：**138** lib 单测 passed；集成套件 `a01_identity_stability` **4 passed**、`language_adapters` **6 passed**（日志逐条 `... ok`，含 §4 六项可证伪测试全名）。
- workspace 测试总量：第 3 跑日志内 `… ok` 计 **2,503** 条，`test-workspace` 步骤 PASSED（既有套件无回归）。
- `cargo test -p modlattice-runtime --test architecture`：**37 passed**（含 `mapping_is_capability_entry_only`、`type_registry_extension_is_backward_compatible`、`model_layer_purity_preserved`、`full_workspace_is_covered_by_source_gate`）。
- `cargo test -p modlattice-runtime --test language_adapter_e2e`：**4 passed**（经真实 `CoreRuntime::install_platform_capabilities` + `execution().execute` 链路）。
- `python3 scripts/deps-check.py`：绿（`quick-xml` 合法，不触 DB/async/协议禁令）；随 `check.sh` 的 `deps` 步再证一次 PASSED。
- `python3 scripts/evidence-paths-check.py`：**EXIT=0**（74 份 tracked 证据文档 / 979 个路径声称 / 豁免 45 条，干净检出全部可解析）。
- `cargo doc --workspace --no-deps`（`RUSTDOCFLAGS=-D warnings`）：绿（修复三处断链后）。
- `cargo clippy -p modlattice-model -p modlattice-runtime --all-targets -- -D warnings`：干净。

### 5.2 xref（落盘前后各一次）

- 落盘前：`python3 ../poc/scripts/xref-check.py` → **EXIT=0 / 检查 40 个文件**。
- 落盘后：复跑 → **EXIT=0 / 40 文件**（见 §7 漂移登记）。

### 5.3 check.sh 三轮实跑现场（不得洗绿，失败如实入档）

| 轮 | 结果 | 现场 |
|---|---|---|
| 第 1 跑 | **FAILED** 于 `doc` | `cargo doc --workspace --no-deps`（`RUSTDOCFLAGS=-D warnings`）退码 101，`could not document modlattice-model`——本轮新增代码的三处 rustdoc 断链：`language/mod.rs:24` 链到不存在的 `AdapterDiagnostic::UnknownElement`、`language/identity.rs:13` 公开文档链到私有项 `crate::naming::validate_dotted_key`、`language/uml/mod.rs:13` 的 `IdentityOrigin::Uncertain` 不在作用域。**未改脚本/未加 `#[allow]` 绕过**，而是逐处改对链接目标（`DiagnosticCode::UnknownElement` / 去链成文本 / `crate::IdentityOrigin::Uncertain`） |
| 第 2 跑 | **FAILED** 于 `fixtures-scripts` | `evidence-paths-check.py` 报 5 条 violation：本文件与 `MDP3-evidence.md §10` 里写的路径声称在**干净检出**解不到——根因是本轮新增源码/文档尚未入索引（该门禁只扫 `git ls-files`）。正当处置 = 将新文件 `git add`（**仅暂存，未 commit**）；无一条走豁免台账 |
| 第 3 跑（最终） | **核心 15 项全 PASSED** | `fixtures-scripts` / `fixtures-poc` / `xref` / `fmt` / `clippy-core` / `clippy-desktop` / `desktop-feature` / `test-workspace` / `evidence` / `run-ledger` / `check` / `doc` / `deps` / `fv-contract` / `fv-gate`；`fv-bench` = BLOCKED（需 `MODLATTICE_GATE_FV_BENCH=1`，环境门控，默认不跑） |

**总验收判定不变**：`acceptance-manifest.py` 计 `合计 {PASSED: 41, BLOCKED: 7, EXEMPT: 8}` → **总判定 BLOCKED**。7 项 BLOCKED = 4 个 `external:true` job（linux-sandbox / tauri-native-window / node22-browser-baseline / remote-ci）+ fv-bench + taskflow-real-run + p0-environment。→ **G3 仍关**，与 §0 一致。

**一处计数漂移登记**：`MDP3-evidence.md §3(b2)` 当时记 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`；本轮为 `41/7/8`。逐行比对开工前快照 `/tmp/steps-pre-p4.tsv.bak`（18 行）与本轮 `steps.tsv`（16 行）定位：差异 = `taskflow-real-run`（快照内 PASSED，本轮未记录→计 BLOCKED）与 `p0-environment`（快照内 BLOCKED，本轮未记录）。两项均属**环境门控可选运行**（需 `MODLATTICE_TASKFLOW_REAL_BUILD`/`_UI` 与 `MODLATTICE_REQUIRE_P0_ENV=1`），本轮未触发它们→非代码退化，也不影响核心 15 项绿。**未手改 `steps.tsv` 去凑数**（快照仅作比对参考）。

## 6. 红线遵守核查

| 红线 | 核查方式 | 结论 |
|---|---|---|
| 零第二套（§13.2 / MC-05） | 无新建 crate；`AdapterRegistry` 仅薄解析层（无生命周期框架）；元模型复用 `ModelTypeRegistry` 语义；序列化复用 `content_digest.rs` | 遵守 |
| 身份稳定性（§14-1） | 三语言身份一律 `ElementId::from_semantic_key(model_id, kind, native_id)`；C4 的 DSL Key 不作永久身份 | 遵守（§4 第 1 行证伪） |
| 零静默丢弃（§14-2） | 未知元素 + **写回被拒** + 关系端点未定义 + 身份获取失败四类全部落诊断 | 遵守 |
| 全同步（ADR-016 / MC-16） | 零 `async fn`；无 `tokio`/`futures`；`quick-xml` 同步 pull | 遵守（deps-check 绿） |
| 摘要口径（ADR-017 / MC-18） | 入口输出 `documentDigest` 走 `document().digest()` → canonical；无第二套序列化 | 遵守 |
| 门禁词表 | `PrimitiveType::ALL`(10) / `ExtendedType::ALL`(8) / `ModelLayer` 零改动；architecture 37 passed | 遵守 |
| 旁路入口名 | 新入口命名 `modeling_catalogue` / `LanguageAdapterHandler`，未新增 `apply_mapping_rules`/`derive_element` 同名；`mapping_is_capability_entry_only` 保持绿；`model_catalogue()` 仍 5 行未动（`catalogue_has_two_lines` 断言 `len()==5` 未改） | 遵守 |
| **clippy 窄豁免（主动披露）** | 实测 5 处 `#[allow(clippy::expect_used)]`：`language/mod.rs` 两个集中助手（`internal_element_kind` / `internal_relationship_kind`）+ 三语言 `new()` 各 1 处。理由：只对**源码常量字面量**构造 `ElementKind`/`RelationshipKind`，且三语言各配 `every_internal_kind_literal_is_valid` 证伪测试（实测 3 个）把所有内置字面量跑一遍合法性——故 allow 是「已证明不可达」而非掩盖风险。未调低任何全局 lint 阈值，`clippy-core`（workspace `-D warnings`）仍 PASSED | 已披露，非绕过 |

## 7. 预算、纪律与偏差登记

- **计划文档字节账（实测）**：回填前 `585 行 / 56,308 B`（cap ≤700 行 / ≤56,320 B）→ **仅余 12 B**。回填后实测 **`586 行 / 56,272 B`（余 48 B）**。收支明细：
  - 收入：12 处 `NOT_STARTED→VERIFIED` 省 36 B + §11.1 四行「待 MODEL-P3/P4→VERIFIED」省 16 B = **52 B**；支出：附录 A 新增 `CH-MODEL-007` 行 +271 B → 一度净超 23 B。
  - 对冲（按 Test Plan「证据明细外移」，只压叙述与重复句、**不删任何验收判据与引用锚点**）：`CH-MODEL-007` 改写短版（−133 B）、§6 MDP3-01 判据删与前半句重复的括号明细（−45 B，操作化现场已入 `MDP3-evidence.md §10.1` 含具体测试名）、§7 MDP4-06 判据删「，外部 Adapter 不在本阶段」（−33 B，§7 不做清单已覆盖）、§7 目标句删「首期隔离形态为**同进程内置**」（−36 B，信息仍在 MDP4-06 行）、§6 不做清单括号内 `deps-check.py` 禁项明细（−61 B，已在「关键约束」与本文 §6）、§6 回滚点「；无外部数据迁移」（−24 B）。
- **门禁链自动产物登记**：`check.sh` 的 `evidence` / `run-ledger` 两步会改写 `modlattice/docs/implementation/CI-evidence.md` 与 `RUN-LEDGER.md`。本轮 `git status` 可见两者为 ` M`——**非人工编辑**，且本文的合成 execution_id 与 RUN-LEDGER 里的真实运行身份是两回事（前者沿用 MDP0~MDP3 形制，后者由 `check.sh` 第 3 跑写入）。
- **偏差登记（不改判定）**：`xref-check.py` 文件计数为 **40**，而计划 §Test Plan 与 `MDP3-evidence.md` 文首记「39」。计数由脚本按 glob 实抽、非文档手写常量 → 属基线推进而非门禁退化；后续以 40 为准。
- **B4 编号 defined==used**：`CH-MODEL-007` 定义于计划附录 A，定义行即计入 used（先例 MDP1/MDP3-evidence）。
- **回滚面**：`language` 模块 + `lib.rs` 两行 + `content/native.rs` + `element/identity_mapping.rs` + 三个测试文件 + runtime 三处改动；单语言子模块可独立摘除；整体净退 = revert 上述文件，对既有链零影响（`model_catalogue()` 与既有 capability 未改语义）。

## 8. 遗留（首期不做，须后续轨道承接）

| 项 | 依据 | 处置 |
|---|---|---|
| Serializer 全量（BYTE_EXACT） | IMPL-05 §15 属 P1 | 首期只保证差异可枚举 + 原生字节保留（MLT-MODEL-03 §553） |
| Adapter 生命周期 / 外部进程 / WASM / 插件市场 | IMPL-05 §12.2 属 P2 | 明确隔离形态为同进程内置，本阶段零 IPC/FFI |
| UML Profile / SysML 高级特性 | IMPL-06 首期范围外 | 显式 `UNSUPPORTED_FEATURE` 诊断（`profile_stereotype_is_marked_unsupported_but_native_preserved`） |
| Structurizr JSON 输入 | IMPL-08 首期输入为 DSL | 需要时再评估（`serde_json` 已在 deps） |
| G3 开闸 / 阶段 8 VERIFIED | 主计划轨道（`MDP3-evidence.md §5` T7） | MODEL 轨道不得单方面开闸；本文件不代主计划标 VERIFIED |
