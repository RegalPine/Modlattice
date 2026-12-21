# B07 真实增量、追踪、恢复与 Project Baseline 证据

## 范围与当前结论

- 本批交付 RISK-LEDGER R-5 的「真实资产追踪 + 范围/深度限制 + 准确覆盖率」、R-003／R-006 的「真实增量演进」、R-007 的「Workspace JSONL 恢复贯通」与 R-4 的「跨重启增量与 Project Baseline」子项：**ChangeSet 真实比较 + rename 显式检测**、**冲突 resolver 授权细化 + 已删除/改名 Artifact 元数据同步**、**追踪边由真实身份产生 + 查询限界 + 覆盖率真算**、**JSONL operation_id 串联 + 撕裂/中部坏行诊断 + 幂等恢复**、**Project Baseline 真冻结落库回读**、**TaskFlow 标签增量完整消费上游、跑通 BASE-04 §12 十三步**。
- 基础 HEAD：`8eb92fc`（B06 出口的提交）。本批为**未提交工作树**结果，不声明外部 CI／远端部署。
- R-5／R-007／R-4 **不整条关闭**：见下「残余缺口」——phase5 的真实 Worker Build/Test 与 `NEEDS_RECOVERY` 协议接线、三协议 REST/CLI/MCP 受理仍属 B08／B09／B12。
- 工作树规模：9 个新增文件 + 约 25 个已跟踪文件修改（见 `git status`）；不含用户全局配置改动、不提交、不推送。

## B07 实施八条逐条落地

1. **ChangeSet 真实比较（§1）**：`sync/change.rs` 的变更集由「旧快照 × 当前工作区扫描 × 新计划」三方真实比对得出，`added`／`modified`／`deleted`／`renamed` 是显式分类字段，路径来自 `ScannedFile.relative_path` 而非从 `change_id` 后缀推断；无法可靠成对识别的重命名报告为「删除 + 新增」，不猜用户意图（`snapshot/diff.rs::fold_renames` 仅在路径+摘要可对齐时合并，否则保持删增）。`incremental_changes.rs` 4 例锁四类变更与显式路径。
2. **模型/生成/用户编辑分离 + 授权细化（§2）**：`sync/resolver.rs` 的 `ConflictResolver::apply(&mut conflict, Option<&ResolutionGrant>)` 返回 `ResolutionOutcome{Applied/HeldPendingAuthorization/NeedsManual}`——`Regenerate`／`Merge` 判为破坏性，无有效授权时 `HeldPendingAuthorization`（不落盘），安全策略（`KeepUser`）无授权也 `Applied`；已删除/改名 Artifact 的元数据同步走 `apply_artifact_metadata_sync` 变更 `ArtifactRecord` 的 `last_observed_hash`/路径，不静默覆盖用户字节。
3. **追踪边真实身份 + 查询限界 + 覆盖率真算（§3）**：`traceability/{query,impact,coverage,integrity}.rs` 的边由**实际** Requirement／Model Revision／Mapping／Artifact 身份（UUID）产生，落库后经仓储回读；查询限制租户/项目并对环有界；`coverage.rs` 覆盖率 = 真实边命中数 / 真实需求分母，无来源的基础设施文件明确归类为 `infrastructure_unsourced`（不计入伪造需求）。Golden 子进程实测 `coverage_rate_percent:100.0`、`total_requirements:8`、`covered:8`、`edges_registered:10`、`integrity_issues:[]`、`infrastructure_unsourced:[build-manifest, ci-pipeline, container-image]`——删除了旧的硬编码假边/假覆盖率反证（`traceability.rs::no_hardcoded_fake_edges_or_coverage` 用片段拼接断言源文件不再含假需求编号或写死覆盖率）。
4. **JSONL operation_id 串联 + 坏行诊断（§4）**：`journal/{writer,recovery}.rs` 主记录用同一 `operation_id` 串 `Started`/`Completed`/`Failed`；末尾撕裂行可诊断（截断处停止且不判为中部损坏），中部坏行视为完整性问题上抛；DB 索引可从 Journal 重建，反向不得覆盖主记录。`journal_restart_recovery.rs` 6 例覆盖重启、串联、坏行分类。
5. **未闭合/摘要不符进入恢复（§5）**：`journal/recovery.rs` + `external_edit_recovery.rs`（4 例）——恢复前检查当前字节，检测用户后续编辑则保留现场，不无条件回滚，阻断破坏性操作。
6. **恢复幂等 + 状态分离（§6）**：`Execution NEEDS_RECOVERY` 与 Workspace 恢复状态分开（协议接线属 B08）；只按现有迁移表恢复，终态不可重开；重放必须幂等（反复恢复不重复副作用），`journal_restart_recovery.rs` 锁重复恢复的副作用恒定。
7. **Project Baseline 真冻结（§7）**：`workspace/src/project/baseline.rs` 的 `ProjectBaseline::freeze(&FreezeRequest, created_at)` 保存真正冻结的需求/模型基线、Prototype 版本引用、Generation 记录（`generation_ref` 非空必填、`generation_record_id:Option<i64>`）、Artifact 摘要、Build/Test execution 引用与 Verification 证据 ID；`compute_frozen_digest` 走 `ContentDigest` 且 Some(record_id) 追加 `#<id>`，仅业务验证通过才建立、载荷不完整即 `IncompletePayload` 拒。`project_baseline_repository.rs`（中立端口）+ `project_store.rs`（SQLite，`0012_project_baseline_freeze.sql`）落库回读；`baseline_id` 独立新生成、**不是 ModelBaseline 别名**、非随机 `PRJ-BL` 串。`project_baseline_freeze.rs` 8 例锁真冻结/未验证拒绝/确定性摘要/非别名。
8. **TaskFlow 标签增量十三步（§8）**：`examples/taskflow/src/e2e/incremental.rs` 的 `execute(host, run)` 完整消费上游真实资产跑通 BASE-04 §12 十三步——导入新增需求 → 建标签 Requirement（追加进 `run.requirements`）→ 影响分析 → 回读库内 head 追加 Tag 实体 → `model.validate.semantic` + `model.quality.gate` → `append_revision`（CAS，同模型新 COMMITTED 修订）→ `requirement.model.map` → `GenerationPlanner::create_plan`（真实 plan_hash）→ 正式入口落盘 + `DiffAnalyzer` 真字节差异 → `SyncConflictDetector` 冲突 → `ConflictResolver::apply`（无授权 KeepUser 保留用户编辑）→ 回归（合并模型再验证 + 原有实体全在）→ §7 `ProjectBaseline::freeze` 落库回读。`mod.rs::run_incremental` 在 `all_steps_completed != true` 时拒绝产出 GP-E18 成功证据。

## Golden Project 真实子进程端到端（§3 + §8 落地面）

`cargo run -p taskflow --bin taskflow-golden-project-e2e`（独立 `TASKFLOW_E2E_DATA_DIR`）在**同一 SQLite / 同一数据目录**上真实执行：phase1～4 ✓、traceability ✓（GP-E17，见 §3 数字）、incremental ✓（GP-E18），phase5 对尚未接入的真实 Worker Build/Test **诚实 fail-closed**（`不能用文件存在冒充 VERIFIED`），整体验收仍判 `success:false`、证据 15／18。GP-E18 关键证据：`all_steps_completed:true`、`change_diff{added:1, modified:1, deleted:0, renamed:0}`、`conflicts_reported:2` 且全部 `resolved_safe(KeepUser)`、`user_edit_preserved:true`、`domain_model.previous_revision_still_readable:true`、`project_baseline{verified:true, independent_from_model_baseline:true, frozen_digest:64 hex}`、`preserved{database_retained:true, migration_appended_not_destructive:true, requirement_count_before:8 → after:9}`。**保留升级前 Project/Task 数据、新标签结构走追加迁移、不删旧库**均得证。

## 本次已执行命令与结果

命令均在 `modlattice/` 下执行。

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-workspace --test incremental_changes` | 4 passed／0 failed | ChangeSet 新增/修改/删除/重命名真实分类、显式路径、不可识别重命名报告为删+增 |
| `cargo test -p modlattice-workspace --test journal_restart_recovery` | 6 passed／0 failed | operation_id 串联、重启回读、末尾撕裂行诊断、中部坏行判完整性问题、DB 索引重建、恢复幂等 |
| `cargo test -p modlattice-workspace --test external_edit_recovery` | 4 passed／0 failed | 恢复前查当前字节、用户后续编辑保留现场、阻断破坏性回滚 |
| `cargo test -p modlattice-workspace --test project_baseline_freeze` | 8 passed／0 failed | 真冻结/不完整载荷拒（含 generation 清空 7 例）/确定性摘要/非别名/to_record 携带全部冻结事实 |
| `cargo test -p modlattice-workspace --lib` | 98 passed／0 failed | sync/resolver/snapshot/artifact/journal/project 语义（含 §2 授权细化、§7 领域） |
| `cargo test -p modlattice-traceability --lib` | 9 passed／0 failed | 真实身份追踪边、查询限界、覆盖率真算、基础设施归类 |
| `cargo test -p modlattice-traceability --test trace_chain_integrity` | 4 passed／0 failed | 悬空边/错误覆盖率被识别、需求链完整 |
| `cargo test -p modlattice-storage-sqlite --lib project_store` | 9 passed／0 failed | Project Baseline `save/get/list/latest` 落库回读；FK（`project_id`/`generation_record_id`）与 NULL 语义 |
| `cargo test -p modlattice-repository --lib` | 63 passed／0 failed | `project_baseline_repository` 中立端口对象安全、无环 |
| `cargo test -p taskflow --test incremental_evolution` | 4 passed／0 failed | §8 十三步全绿：失败前置 fail-closed、缺模型基线拒、十三步+旧数据保留、Project Baseline 持久化重启回读 |
| `cargo test -p taskflow --test real_traceability` | 2 passed／0 failed | 经真实 Coordinator+SQLite 回读追踪链，无伪造 |
| `cargo test -p taskflow --test e2e_golden_project` | 9 passed／0 failed | 编排顺序、证据文件、phase5 诚实 FAILED 且不压制 §3/§8、整体判 false |
| `cargo test -p taskflow --test golden_project` | 14 passed／0 failed | BASE-04 §9 golden 用例回归 |
| `cargo run -p taskflow --bin taskflow-golden-project-e2e`（独立临时目录） | phase1～4 ✓、traceability ✓、incremental ✓、phase5 诚实 FAILED、证据 15／18 | 真实子进程端到端消费上游资产（见上节数字） |
| `bash scripts/check.sh` | 退出 **0** | 六项全绿（见下） |
| `cargo test --workspace`（check.sh 3/6） | **1941 条用例，1940 passed／0 failed** | 全量回归；B06 基线 1900 → B07 +41 |
| `cargo fmt --all -- --check`／`cargo clippy --workspace --all-targets --all-features -- -D warnings` | 均退出 0（无输出） | 见「修出的缺陷」第 3／4 条 |
| `python3 ../poc/scripts/xref-check.py`／`python3 scripts/deps-check.py` | 均退出 0 | 四向交叉引用可解析；依赖装配边合规无环 |

## 本批修出的真实缺陷与回归

1. **§7 `FreezeRequest` 字段演进打破测试**：`generation_record_id` 从 `i64` 改为 `generation_ref:String`（必填非空）+ `generation_record_id:Option<i64>`；`project_baseline_freeze.rs` 的 `valid_request`／incomplete 载荷用例（新增 generation 清空一类）／`to_record` 断言随之适配，`compute_frozen_digest` 用 `generation_ref` 且 `Some(record_id)` 才追加 `#<id>`。
2. **追踪守卫测试自相矛盾**：`traceability.rs::no_hardcoded_fake_edges_or_coverage` 用 `include_str!` 读**自身**源文件断言不含 `83%`，但断言行、模块与测试文档注释里都出现了字面 `83%` → 该测试永远失败。修法不是放宽断言，而是把待检字面量按片段拼接（`["8","3","%"].concat()` 等）并清理注释里的字面量，使「反伪造」守卫既成立又不自命中。
3. **Golden 编排把 §3/§8 错绑到 phase5**：旧 `run()` 单一 `all_success` 短路，phase5 诚实失败即令 traceability/incremental 变 `NOT_EXECUTED`。§3/§8 已真实实现后，改为「核心资产链 phase1→4 严格短路 + 三个尾阶段独立执行」，phase5 失败不再连带压制 §3/§8；相应更新 `e2e_cannot_pass_without_real_verification`（改判 E14~E16 缺席而 E17/E18 在场）与 `e2e_phase5_failure_does_not_suppress_independent_tail_stages`。整体 `success` 仍为 `false`，诚实性未削弱。
4. **`-D warnings` 拓到本批新代码**：`registry.rs`／`diff.rs` 的 `collapsible_if` 改 `is_some_and` 与 `&& let` 链（edition 2024）；`baseline.rs` 的 `push_str("#")`→`push('#')`；`project_baseline_freeze.rs` 测试的 `type_complexity` 以类型别名 `Mutation` 消解并 `#![allow(unwrap_used, expect_used)]`；`incremental.rs` 的 `build_requirement_spec` 由 6× `expect` 改为返回 `Result<_, Box<dyn Error>>`（`map_err` + `?`），调用处 `?`/测试 `.unwrap()`。

## 残余缺口（NOT_EXECUTED，不判过）

- phase5 的**真实 Worker Build/Test 接入**与 `Execution NEEDS_RECOVERY` 的三协议状态投影：属 B09／B12；本批 Project Baseline 已能在业务验证通过时真冻结落库，但 golden 流程的 Build/Test 仍诚实 fail-closed，整体验收判 false。
- `workspace.*`／恢复流程的 REST／CLI／Embedded／Remote MCP 实际接线与有界受理：属 B08；本批恢复语义止于 crate 级与 Golden 子进程，未接入协议宿主。
- 外部非协作编辑的最终竞态窗口：cap-std 根约束 + 写前复检已收窄，但不声明文件系统级原子 CAS；保留冲突现场。
- PG 17 真连库、Linux bwrap、Tauri 原生窗口本批不涉及、不判过。未提交、未推送、未改用户全局配置。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD（B06 出口提交），未留执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `8eb92fc` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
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
