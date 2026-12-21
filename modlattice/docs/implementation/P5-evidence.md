# P5 实施证据：Project Workspace 与增量演进

| 字段 | 值 |
|---|---|
| 阶段 | Phase 5 |
| 计划 | Phase_5_Workspace_增量演进 |
| 完成日期 | 阶段 5 实施完成 |
| 门禁状态 | fmt / clippy / test / check / doc / deps 六项全绿 |
| 测试总数 | 1215+（含 15 项 Golden Workspace 测试 + 28 项架构测试） |

## 交付物对账

### P5-Scaffold：modlattice-workspace crate 骨架

| 交付项 | 状态 | 证据 |
|---|---|---|
| modlattice-workspace crate | ✅ | `crates/modlattice-workspace/` |
| Cargo.toml workspace 注册 | ✅ | 根 `Cargo.toml` members 包含 `crates/modlattice-workspace` |
| 依赖矩阵合规 | ✅ | kernel + model + prototype + generation + repository（不依赖 schema/capability/storage-sqlite/application） |

### P5-1：Project Instance 生命周期与状态

| 交付项 | 状态 | 证据 |
|---|---|---|
| ProjectLifecycleStatus(5 态+转换表) | ✅ | `project/lifecycle.rs` |
| ProjectMetadata(11 字段) | ✅ | `project/metadata.rs` |
| ProjectService(5 用例) | ✅ | `project/mod.rs` |
| ProjectRepository trait | ✅ | `modlattice-repository/project_repository.rs` |
| ProjectRepository SQLite Adapter | ✅ | `modlattice-storage-sqlite/project_store.rs` |
| 迁移脚本 0002_workspace.sql | ✅ | `modlattice-storage-sqlite/migrations/0002_workspace.sql` |

### P5-2：Workspace 管理与 Artifact Registry

| 交付项 | 状态 | 证据 |
|---|---|---|
| WorkspaceType(LOCAL/TEMPORARY) | ✅ | `workspace/identity.rs` |
| WorkspaceDescriptor(9 字段) | ✅ | `workspace/identity.rs` |
| WorkspaceRoot(路径安全边界) | ✅ | `workspace/root.rs` |
| WorkspaceRuntime(统一文件操作入口) | ✅ | `workspace/runtime.rs` |
| WorkspaceFileOwnership(5 类+桥接) | ✅ | `artifact/ownership.rs` |
| ArtifactRegistry + ArtifactRecord(12+ 字段) | ✅ | `artifact/registry.rs` |
| WorkspaceManager | ✅ | `workspace/mod.rs` |
| WorkspaceRepository + ArtifactRepository trait | ✅ | `modlattice-repository/workspace_repository.rs` |
| SQLite Adapter | ✅ | `modlattice-storage-sqlite/workspace_store.rs` |

### P5-3：Snapshot、状态检测与变化识别

| 交付项 | 状态 | 证据 |
|---|---|---|
| ContentHasher(SHA-256) | ✅ | `scanner/hash.rs`（使用 sha2 crate） |
| FileScanner(忽略规则/符号链接/二进制) | ✅ | `scanner/scan.rs` |
| SnapshotManager(6 种快照类型) | ✅ | `snapshot/manager.rs` |
| DiffAnalyzer(5 类变化识别) | ✅ | `snapshot/diff.rs` |
| WorkspaceChangeDetector | ✅ | `sync/change.rs` |
| 用户修改保护 | ✅ | `sync/change.rs`（内容与基线不一致→标记疑似用户修改） |

### P5-4：增量同步架构与冲突处理

| 交付项 | 状态 | 证据 |
|---|---|---|
| SynchronizationPlan + 6 种操作类型 | ✅ | `sync/plan.rs` |
| SyncPlanBuilder | ✅ | `sync/plan.rs` |
| SyncConflictDetector(8 类冲突) | ✅ | `sync/conflict.rs` |
| ConflictResolver(5 种策略) | ✅ | `sync/resolver.rs` |
| SynchronizationEngine | ✅ | `sync/mod.rs` |
| DELETE_CANDIDATE 需授权 | ✅ | 默认 KEEP_USER / MANUAL_RESOLUTION |

### P5-5：模型变更与工程影响分析

| 交付项 | 状态 | 证据 |
|---|---|---|
| ChangeRequest / ChangeSet / ChangeEvent | ✅ | `sync/change.rs` |
| ImpactAnalyzer(三方向+5 级影响) | ✅ | `sync/change.rs` |
| 组合 generation 级 + workspace 级检测 | ✅ | `sync/change.rs` |

### P5-6：恢复与一致性、生命周期集成

| 交付项 | 状态 | 证据 |
|---|---|---|
| WorkspaceJournal(追加式 JSONL) | ✅ | `journal/writer.rs` |
| RecoveryManager + NEEDS_RECOVERY | ✅ | `journal/recovery.rs` |
| 恢复边界保障 | ✅ | `journal/recovery.rs`（逐文件核对摘要） |
| Runtime 与 Journal 集成 | ✅ | `workspace/runtime.rs` |
| WorkspaceJournalRepository trait | ✅ | `modlattice-repository/journal_repository.rs` |
| SQLite Adapter | ✅ | `modlattice-storage-sqlite/journal_store.rs` |

### Repository Port + SQLite Adapter

| 交付项 | 状态 | 证据 |
|---|---|---|
| ProjectRepository Port | ✅ | `modlattice-repository/project_repository.rs` |
| WorkspaceRepository + ArtifactRepository Port | ✅ | `modlattice-repository/workspace_repository.rs` |
| WorkspaceJournalRepository Port | ✅ | `modlattice-repository/journal_repository.rs` |
| AssetKind 扩展(13→17) | ✅ | +Project/Workspace/Artifact/Journal |
| 迁移脚本 | ✅ | `0002_workspace.sql`（4 张表 + 索引 + CHECK 约束） |
| 3 个 SQLite Adapter | ✅ | `project_store.rs` / `workspace_store.rs` / `journal_store.rs` |

### 架构测试增补

| 交付项 | 状态 | 证据 |
|---|---|---|
| CRATES 数组扩展(10→13) | ✅ | +workspace +prototype +generation |
| DOMAIN 数组扩展(4→7) | ✅ | +workspace +prototype +generation |
| 禁令 7：workspace 不依赖 storage-sqlite | ✅ | `workspace_port_does_not_reference_the_sqlite_adapter` |
| 禁令 8：workspace 不依赖 mcp | ✅ | `workspace_does_not_depend_on_mcp` |
| 禁令 9：文件操作收敛 | ✅ | `workspace_file_operations_are_converged` |
| 词表隔离测试 | ✅ | `workspace_vocabulary_isolation_project_vs_execution_states` |
| NEEDS_RECOVERY 区分测试 | ✅ | `needs_recovery_states_are_distinct_types` |
| Phase 4 领域禁令补全 | ✅ | `phase4_domain_crates_do_not_depend_on_infrastructure` |
| deps-check.py 更新 | ✅ | DOMAIN + FORBIDDEN_THIRDPARTY 加入 workspace |

### Generation 模块类型迁移（计划 §5）

| 交付项 | 状态 | 证据 |
|---|---|---|
| 阶段 A：新增 `project_id_typed: Option<ProjectId>` | ✅ | `trace/mod.rs` `ArtifactGenerationTrace` + `ArtifactRecord` |
| 阶段 A：旧 `project_id: String` 标 `#[deprecated]` | ✅ | `trace/mod.rs` |
| 阶段 B：破坏性重定义 | ⏳ | 留后续 |
| 阶段 C：其他 String 身份字段评估 | ⏳ | 留后续 |

### Golden Workspace 测试

| 交付项 | 状态 | 证据 |
|---|---|---|
| ARCH-010 §16 的 15 项验收 | ✅ | `examples/taskflow/tests/golden_workspace.rs` |

## 关键约束验证

| 约束 | 来源 | 验证方式 |
|---|---|---|
| NEEDS_RECOVERY 区分 | ARCH-010 vs ARCH-014 | 架构测试 `needs_recovery_states_are_distinct_types` |
| 文件操作唯一入口 | ARCH-010 §11 | 架构测试 `workspace_file_operations_are_converged` |
| Port/Adapter 分离 | ADR-004 | 架构测试 `workspace_port_does_not_reference_the_sqlite_adapter` |
| 词表隔离 | ARCH-010 vs ARCH-014 vs ARCH-008 | 架构测试 `workspace_vocabulary_isolation_project_vs_execution_states` |
| DELETE_CANDIDATE 需授权 | ARCH-010 §10 | ConflictResolver 默认 KEEP_USER / MANUAL_RESOLUTION |
| 同步方向限定 | 计划 §10.3 | 首期仅 Model → Project |
| POC-06 不晋升 | 计划 §10.2 | 留在 `poc/`，P5 重新实现 |

## ADR 推进

| ADR | 状态变更 |
|---|---|
| ADR-009 | DEFERRED → ACCEPTED（6/8 子项已解决，2 项留 Phase 6-7） |

## 依赖方向验证

```
kernel → model → schema
              → prototype → generation
              → repository → storage-sqlite
              → workspace（消费 prototype + generation + repository）
```

workspace 依赖矩阵：kernel(必须) / model(必须) / prototype(必须) / generation(必须) / repository(必须) / schema(不依赖) / capability(不依赖) / storage-sqlite(不依赖) / application(不依赖)。

架构测试 28 项全通过，deps-check.py 门禁通过。

## 已知缺口

- Generation 模块类型迁移：阶段 A（非破坏性）已完成——`project_id_typed: Option<ProjectId>` 已添加，旧 `project_id: String` 已标 `#[deprecated]`。阶段 B（破坏性：删除旧字段）和阶段 C（其他 String 身份字段评估）留后续。
- Execution Provider 抽象：属 Phase 6-7 范围。
- 服务端隔离 Worker：属 Phase 7 范围。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-8`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属 Phase 5 汇总报告，同上；其「测试总数 1215+」是当时的笼统口径；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
