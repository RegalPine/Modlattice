# B10 PostgreSQL 同步存储与双租户 Server 证据（历史归档）

> **⚠ 已作废（SUPERSEDED）——存储层收敛为 SQLite-only。** 本批的 PostgreSQL 方案（`modlattice-storage-postgres` crate、`postgres`/`r2d2`/`r2d2_postgres`/`postgres-native-tls`/`native-tls` 依赖、admin + `mlt_app` 双池、`SET LOCAL`+RLS 跨租户隔离、内嵌 `0001..0016` 迁移、`PgRepositories`/`ScopedRepositories`/`PgContentDir` 及 `conformance`/`identity_ports`/`business_ports`/`pool_limits`/`migration_recovery`/`tenant_isolation`/`cas_contention` 全部真库测试）已整体从代码、workspace 成员、依赖矩阵与治理脚本移除。`modlattice-server` 的 `ServerAssembly` 改用 SQLite `RepositorySet` 后端。以下正文保留作历史记录，不再反映当前实现。决策见 ADR-014「存储收敛决策」与 RISK-LEDGER §R-2／R-9。

## 范围与当前结论（历史）

- 本文件记录 **B10 的「真实 PostgreSQL 17 运行证据」与存储基础层**，是 B10 的
  **一部分**而非整批出口。计划 §354 的 B10 验收要求「真实 PG 17 完成全 Port 同测；
  A／B 双租户经 REST／Remote MCP／受理／恢复／Evidence／内容互不可达；CAS 竞争恰一成功；
  迁移失败／池耗尽／恢复负例」——**其中「全 Port 同测／双租户 Server 装配／`pg_dump`
  备份恢复／同宿主 REST·MCP·Web」尚未交付，见下「未完成范围」，故 B10 整批保持未完成**。
- 基础 HEAD：`23566e5`（B08 出口）。本批为**未提交工作树**结果。
- **历史硬阻塞已解除**：此前 R-2／R-9 记「PG 17 连库…尚无运行证据」。本机原无
  psql／docker／bwrap；本轮以 `postgresql-binaries 17.11`（便携二进制，pip 安装，
  置于 gitignore 的 `.localtest/`）拉起**真实 PostgreSQL 17.11**，并验证 Rust 侧
  `postgres 0.19 + r2d2 + r2d2_postgres + postgres-native-tls` 经**经过证书与主机名验证的
  TLS（自签 CA 链）**连库通过。这是把「PG17 无运行证据」推进为「PG17 基础层有运行证据」。

## 环境可复现说明

- 便携 PG17 与证书均在 `.localtest/`（根 `.gitignore` 已忽略），**不进入交付产物、不提交**。
- 拉起脚本：`.localtest/start-pg17.sh`（initdb `-A trust` → `pg_ctl` 监听
  `127.0.0.1:55432` + unix socket）。TLS 证书：`.localtest/pgcert/{ca.crt,server.crt,server.key}`
  （CA 签发的 `serverAuth` 叶证书，`openssl verify` 通过；macOS `native-tls` 不接受自签叶，
  故必须走 CA 链）。
- conformance 以环境变量门控，**缺配置打印 `NOT_EXECUTED` 并直接返回、不降级为通过**：
  - `MODLATTICE_PG_DSN`：超级用户管理连接（跑迁移、种租户）。
  - `MODLATTICE_PG_APP_DSN`：非超级用户 `mlt_app`（验证 RLS）。
  - `MODLATTICE_PG_CA`：CA 证书 PEM。
- 默认（无上述环境变量）门禁：3 例 `--test-threads=1` 下均 0.00s 早退通过，`check.sh` 不受影响。
  连真实库时须 `--test-threads=1`（多例共用一个测试库，避免并行串扰）。

## 本轮实际交付（已真库验证）

1. **内嵌迁移子系统** `src/migrations.rs` + `migrations/0001_core.sql`（§340）：
   - 脚本经 `include_str!` 内嵌；每条迁移 SHA-256 落 `schema_migrations(version,applied_at,checksum)`；
   - PG 的 DDL 可事务化 → 每条迁移整体单事务，失败回滚、版本号不落账本（不留半变结构）；
   - **`pg_advisory_lock` 全流程持锁**：多 Server 实例并发启动时迁移串行化；
   - 重放：已应用版本逐条比对摘要，改写已发布脚本判 `MigrationFailure`。
2. **租户作用域与 RLS** `src/scoped.rs`（§346／§347）：
   - 迁移创建**非超级用户、不具 BYPASSRLS** 的 `mlt_app` 角色，仅授业务表 DML、不授 `tenants` 写；
   - 业务表 `ENABLE + FORCE ROW LEVEL SECURITY`，策略
     `USING/WITH CHECK (tenant_id = current_setting('app.tenant_id', true))`；
   - 作用域经事务内参数化 `set_config('app.tenant_id',$1,true)` 注入（等价 `SET LOCAL`，
     提交/回滚即复位，杜绝连接池租户泄漏；且不用字符串拼 `SET`，无注入面）。
3. **池预算**（承接 B02）：`PostgresPool` 同步、有界、可超时，业务额度与控制预留分离，
   `statement_timeout/lock_timeout/idle_in_transaction_session_timeout` 经驱动 options 下发。
4. **身份/安全端口组** `src/store.rs`（`PgRepositories`）+ `migrations/0002_security_identity.sql`（§343）：
   - 落地 [`TenantRepository`]／[`CredentialRepository`]／[`PrincipalRepository`]／[`RoleAssignmentRepository`]
     四个 Port 的 PG 实现，语义逐条对齐 SQLite 权威 `security_store`；
   - `0002` 迁移补 `tenants` 生命周期列并新建 `principals`／`credentials`／`role_assignments`；
     活动摘要用 PG 部分唯一索引 `WHERE lifecycle_status='ACTIVE'`，撤销置 `REVOKED` 释放约束；
   - 冲突翻译按 PG `SQLSTATE`：唯一冲突 `23505` → `AlreadyExists`，外键 `23503` 与其余 →
     `StorageFailure`（绝不把「缺父主体」误报成「身份已存在」）；
   - 身份表刻意不带 `tenant_id`（全局身份平面，与 Port trait 入参一致），经**控制额度连接**读写，
     属 §347 控制平面；跨租户业务隔离仍由 `projects`／`models` 的 RLS 承担（见下条测试）。
5. **业务端口组·首个落地 `ProjectRepository`** `src/business.rs`（`ScopedRepositories`）（§343／§346）：
   - 与身份端口不同，业务端口经**非超级用户 `mlt_app` 应用池**运行，令 RLS 真正生效——
     每个操作在事务内先 `set_config('app.tenant_id',$1,true)`（等价 `SET LOCAL`）注入租户再执行，
     即 §346「每请求构造 Scoped RepositorySet」的最小落地：一个 [`ScopedRepositories`] 绑定一个租户；
   - 落地 `ProjectRepository` 全部 8 方法（insert／get／update_lifecycle_status／update_workspace／
     update_model_binding／list_all／list_by_status／delete），语义逐条对齐 SQLite 权威 `project_store`
     （insert 用通用 `map_sql`，唯一冲突落 `StorageFailure` 而非特判 `AlreadyExists`；delete 为逻辑删置 `DELETED`）；
   - `0001_core.sql` 扩 `projects` 为权威表（`id`→`project_id`、全列 canonical TEXT 时间戳默认
     `to_char(now(),'...US"Z"')`），`models.project_id` 外键随之改指 `projects(project_id)`；时间戳写文本→
     读回 `Timestamp::parse_canonical` 逐字节恒等；
   - 端口级实证跨租户不可达：B `get`(A.project_id)→`None`、B 改 A 行→`NotFound`、同租户重名→唯一冲突。
6. **业务端口组第二个落地 `ProvenanceRepository`** `src/business.rs` + `migrations/0003_provenance.sql`（§343／§346）：
   - 新增迁移 `0003_provenance`：`provenance_records`（主记录）+ `provenance_sources`（多来源展开表），
     两表均含 `tenant_id` + `ENABLE/FORCE RLS` + 同一隔离策略；`provenance_sources` 随主记录 `ON DELETE CASCADE`；
   - `ScopedRepositories` 实现 `ProvenanceRepository` 全 5 方法（record／get／list_for_asset／chain_for_asset／
     check_completeness），语义逐条对齐 SQLite 权威 `provenance_store`：多来源按 `source_asset_ref` 升序回读、
     `chain_for_asset` 经 JOIN 展开表反查、`record` 重复 `provenance_id` 译 `SQLSTATE 23505`→`AlreadyExists`（与身份端口同口径）、
     完整性按目标计数判 `Untraced`/`PartiallyTraced`；分页经 `fetch_window_tx` 多取一行交 `PageOf::from_window` 判 `has_more`；
   - 端口级实证跨租户不可达：B `get`/`list_for_asset`/`chain_for_asset` 均看不到 A 的来源，`check_completeness`→`Untraced`。
7. **业务端口组第三个落地 `TraceRepository`** `src/business.rs` + `migrations/0004_trace.sql`（§343／§346）：
   - 新增迁移 `0004_trace`：`traces` 边表（`relationship_id` 主键、`status DEFAULT 'ACTIVE'`、`origin DEFAULT 'SYSTEM_GENERATED'`、
     `created_at` canonical TEXT、`tenant_id` 外键 + `ENABLE/FORCE RLS` + 同一隔离策略）；
   - `ScopedRepositories` 实现 `TraceRepository` 全 8 方法（link／trace_from_requirement／edges_from／edges_to／
     unlink／edges_from_with_status／edges_to_with_status／invalidate_relationship），语义逐条对齐 SQLite 权威 `trace_store`：
     `link` 端点先 `validate_identity_text` 后落库、同 `relationship_id` `ON CONFLICT DO NOTHING` 幂等；
     `trace_from_requirement` 两跳（DERIVED_FROM→ACTIVE 模型，再 GENERATED_BY/REFINED_FROM 展开）排序去重、只走 ACTIVE；
     一跳查询经 `edges_filtered` 动态拼 WHERE（仅枚举占位，无注入面）多取一行交 `PageOf::from_window`；
     `unlink`/`invalidate_relationship` 命中 0 行→`NotFound`（失效仅 ACTIVE→INVALIDATED 不物理删）；`map_edge` 旧存储值经 `normalized()` 归一。
   - 通用助手 `read_identity`/`read_timestamp`/`not_found` 参数化 `AssetKind` 后 Project／Provenance／Trace 三端口共用；
   - 端口级实证跨租户不可达：B 即便知端点身份/关系主键也看不到边、链为空、`unlink`/`invalidate`→`NotFound`（RLS 不可见）。
8. **业务端口组第四个落地 `MappingRepository`** `src/business.rs` + `migrations/0005_mapping.sql`（§343／§346）：
   - 新增迁移 `0005_mapping`：`prototype_mappings` + `model_mappings` 两套分开表（各自 `mapping_id` 主键、`tenant_id` 外键、
     `content_digest`、`created_at` canonical TEXT、`ENABLE/FORCE RLS` + 同一隔离策略）；
   - `ScopedRepositories` 实现 `MappingRepository` 全 5 方法（save_prototype_mapping／find_prototype_mapping／
     list_prototype_mappings／save_model_mapping／find_model_mapping），语义逐条对齐 SQLite 权威 `mapping_store`：
     `save_*` 先 `require_non_empty`（`mapping_id`/`content_digest` 空→`IntegrityViolation`，`AssetKind::Schema`），再同
     `mapping_id` 同摘要幂等成功、异摘要 `AlreadyExists`（确定输入指纹不得漂移）；同名 `mapping_id` 分存两表互不冲突；
     `list_prototype_mappings` 按 `mapping_id` 升序；回读经 `read_timestamp(AssetKind::Schema, …)` 严格解 canonical 时间。
   - 端口级实证跨租户不可达：B `find_prototype_mapping`/`find_model_mapping`→`None`、`list_prototype_mappings` 为空，各租户同 `prototype_id` 只列到自己行。
9. **业务端口组第五个落地 `WorkspaceJournalRepository`** `src/business.rs` + `migrations/0006_workspace_journal.sql`（§343／§346）：
   - 新增迁移 `0006_workspace_journal`：`journal_entries` 元数据索引表（`operation_id` 主键、`tenant_id` 外键、
     `project_id`/`workspace_id` TEXT、`operation_type`/`execution_status` 列值文本、`target_paths` JSON 数组文本 DEFAULT `'[]'`、
     `recorded_at` canonical TEXT、`ix_journal_recent`/`ix_journal_unclosed` 两索引、`ENABLE/FORCE RLS` + 同一隔离策略）；
   - `ScopedRepositories` 实现 `WorkspaceJournalRepository` 全 5 方法（append／recent_for_workspace／find_by_operation_id／
     find_unclosed_operations／update_execution_status），语义逐条对齐 SQLite 权威 `journal_store`：`append` 用
     `serde_json::to_string(target_paths)`（失败→`serialization`）、主键冲突经通用 `map_sql` 落 `StorageFailure`；
     `recent_for_workspace` 按 `recorded_at DESC LIMIT`；`find_unclosed_operations` 仅 `execution_status='STARTED'` 升序；
     回读经 `read_timestamp(AssetKind::Journal, …)`、`target_paths` 反序列化失败退空表、`operation_type`/`execution_status` 未知值→`IntegrityViolation`。
   - 端口级实证跨租户不可达：B `find_by_operation_id`→`None`、`recent_for_workspace`/`find_unclosed_operations` 空、跨租户
     `update_execution_status` 命中 0 行（A 行仍 Started）；同 `workspace_id` 各租户只列到自己行。
10. **业务端口组第六/七个落地 `WorkspaceRepository` + `ArtifactRepository`** `src/business.rs` + `migrations/0007_workspace_artifact.sql`（§343／§346）：
   - 新增迁移 `0007_workspace_artifact`：`workspaces`（`workspace_id` 主键、`tenant_id`/`project_id` 外键→projects、`workspace_type` CHECK IN
     ('LOCAL','TEMPORARY')、`needs_recovery` BOOLEAN、canonical 时间戳）与 `artifacts`（`artifact_id` 主键、`tenant_id`/`workspace_id`→workspaces/`project_id`→projects
     三外键、`UNIQUE(workspace_id,file_path)`）两表均 `ENABLE/FORCE RLS` + 隔离策略；
   - `ScopedRepositories` 实现 `WorkspaceRepository` 全 6 方法（insert／get／find_by_project／update_recovery_status／list_all／delete）与
     `ArtifactRepository` 全 6 方法（insert／get／find_by_path／list_by_workspace／update_observed_hash／delete），语义逐条对齐 SQLite 权威 `workspace_store`：
     `insert` 走 `INSERT…RETURNING` 回读、`update_*` 命中 0 行→`NotFound`、列举按 `created_at` 升序；Artifact 可选身份/时间列 NULL→`None`（`read_optional_identity`/
     `read_optional_timestamp`）、回读经 `read_timestamp(AssetKind::Workspace/Artifact, …)`。
   - 端口级实证：悬空 `project_id` 建 workspace → 外键 `StorageFailure`；`UNIQUE(workspace_id,file_path)` 同路径二次 → `StorageFailure`；跨租户读 `get`/`find_by_project`/`find_by_path` 均不可达、
     `update_recovery_status`→`NotFound`（PG 外键 RI 触发器不受 RLS 约束为已知行为，读侧仍隔离）。
11. **业务端口组第八/九个落地 `SchemaRepository` + `ValidationResultRepository`** `src/business.rs` + `migrations/0008_schema_validation.sql`（§343／§346）：
   - 新增迁移 `0008_schema_validation`：`schemas`（主键 `(schema_id, schema_version)`、`tenant_id` 外键、`content_digest`/`definition` JSON blob、
     `registered_at` canonical TEXT）与 `validation_results`（`validation_id` 主键、`tenant_id` 外键、`model_id`/`revision_id` 普通 TEXT〔Model/Revision 端口未落地不建跨表外键，
     与 provenance/trace asset_ref 口径一致〕、`status`/`error_count BIGINT`/`started_at`/`completed_at`/`payload`）两表均 `ENABLE/FORCE RLS` + 隔离策略；
   - `ScopedRepositories` 实现 `SchemaRepository` 全 5 方法（save／get／versions／find_by_model_type／status_of）与 `ValidationResultRepository` 全 5 方法
     （record／get／latest_for_revision／list_for_revision／count_by_status），语义逐条对齐 SQLite 权威 `schema_store`：定义/结果整体落 JSON blob 另存 `canonical_digest`（键序无关）；
     `save` 按状态分档——DRAFT/VALIDATING 可原地覆盖、PUBLISHED 及之后经 `guards_mutation` 判定同摘要幂等成功 / 异摘要 `Conflict(SchemaPublished)`；`record` 同身份同内容幂等、异内容 `AlreadyExists`（证据不可改写）；
     回读经 `read_timestamp(AssetKind::Schema/Validation, …)`、未知 status 值→`IntegrityViolation`。
   - 端口级实证跨租户不可达：B 对 A 的 Schema `get`→`None`、`versions`/`status_of` 空、`find_by_model_type` 空；B 对 A 的验证结果 `get`/`latest_for_revision`→`None`、`list_for_revision`/`count_by_status` 空；各租户同 `model_type` 只列到自己行。

12. **业务端口组第十个落地 `GenerationRepository`** `src/business.rs` + `migrations/0009_generation.sql`（§343／§346）：
   - 新增迁移 `0009_generation`：`generation_plans`（主键 `request_id`、`tenant_id`/`project_id` 外键、`plan_hash`、`overwrite_policy`、`created_at` canonical TEXT）
     + `generation_artifacts`（复合主键 `(request_id, artifact_id)`、`ownership` CHECK(`GENERATED`/`USER_OWNED`/`HYBRID`)、`template_ref` 默认空串、`depends_on` JSON 文本）
     + `generation_records`（`record_id` BIGSERIAL 自增主键 + `SEQUENCE` 授权、`success` 原生 BOOLEAN、`written_paths`/`skipped_paths`/`errors` JSON 文本、`journal_ref` 可空）三表均 `ENABLE/FORCE RLS` + 隔离策略；
   - `ScopedRepositories` 实现 `GenerationRepository` 全 5 方法（save_plan／find_plan／save_record／latest_record_for_request／list_records_for_project），语义逐条对齐 SQLite 权威 `generation_store`：
     `save_plan` SELECT-then-branch——同 `plan_hash` 重放幂等（不改子行）、异 `plan_hash`→`AlreadyExists(Execution)`（确定输入指纹不得漂移），首次 INSERT 计划 + 循环 INSERT 产物子行；`find_plan` 按 `artifact_id` 升序回读子行；
     `save_record` 追加语义（一次请求可多次执行）；`latest_record_for_request` 按 `recorded_at DESC, record_id DESC LIMIT 1`；`list_records_for_project` 按 `recorded_at ASC, record_id ASC`；`success` 原生 BOOLEAN、`journal_ref` 空→NULL。
   - 端口级实证跨租户不可达：B 对 A 的计划 `find_plan`→`None`、`latest_record_for_request`→`None`、`list_records_for_project` 空；悬空 `project_id`→外键 `StorageFailure`（PG 外键 RI 不受被引用表 RLS 约束，跨租户 FK 写不报错，故隔离测断读不可达 + 悬空主键→FK）。

13. **业务端口组第十一个落地 `ProjectBaselineRepository`** `src/business.rs` + `migrations/0010_project_baseline.sql`（§343／§346、B07 §7）：
   - 新增迁移 `0010_project_baseline`：`project_baselines` 单表（`baseline_id` 主键、`tenant_id`/`project_id` 外键、`generation_record_id` BIGINT→`generation_records(record_id)` 可空、
     `artifact_digests`/`verification_evidence_ids` JSON 文本、`frozen_digest`、`verified` 原生 BOOLEAN、`build_execution_ref`/`test_execution_ref` 可空、`requirement_baseline_id`/`model_baseline_id` 普通 TEXT、`created_at` canonical）`ENABLE/FORCE RLS` + 隔离策略；
   - `ScopedRepositories` 实现 `ProjectBaselineRepository` 全 4 方法（save／get／list_by_project／latest_for_project），语义逐条对齐 SQLite 权威 `project_store`：
     `save` 先跑四道 integrity 护栏（`verified=false`/`frozen_digest` 非 64 位十六进制/空名称/空冻结载荷→`IntegrityViolation`，先于 DB 访问），再 SELECT-then-branch 幂等（同 `baseline_id` 已存→返回既有、不产生新行）；`list_by_project` 按 `created_at ASC, baseline_id ASC`；`latest_for_project` 按 `created_at DESC, baseline_id DESC LIMIT 1`。
   - 端口级实证跨租户不可达：B 对 A 的基线 `get`→`None`、`list_by_project`/`latest_for_project` 空；悬空 `generation_record_id`→外键 `StorageFailure`；全字段冻结事实（JSON 集合/BOOLEAN/可选 newtype/可空 ref）往返恒等。

14. **业务端口组第十二个落地 `EvidenceRepository`** `src/business.rs` + `migrations/0011_execution_evidence.sql`（§343／§346）：
   - 新增迁移 `0011_execution_evidence`：`execution_evidence` 单表（`evidence_id` 主键、`tenant_id` 外键、`evidence_type`/`execution_id`/`subject_id`/`artifact_reference`/`content_digest`/`created_by` 文本、`subject_revision_id` 可空、`created_at` canonical）+ 两索引（`tenant_id,execution_id,evidence_id`／`tenant_id,subject_id,created_at DESC`）`ENABLE/FORCE RLS` + 隔离策略；Execution／Model 端口未落地，故 `execution_id`/`subject_id` 存普通 TEXT 不建跨表外键（对齐 provenance/trace `asset_ref` 口径）。
   - `ScopedRepositories` 实现 `EvidenceRepository` 全 5 方法（register／verify／get／list_for_execution／list_for_model），语义逐条对齐 SQLite 权威 `execution_store`：
     `register` SELECT-then-branch 同内容重放幂等、异内容→`AlreadyExists(Evidence)`（既有证据不得被改写）、并发同键→`evidence_conflict`（23505→`AlreadyExists`）；`verify` 先 `get`→未登记 `NotFound`、`ContentDigest::of_bytes(bytes)==digest` 返回布尔（查询结论非错误）；`get` 按 `evidence_id`；`list_for_execution` 按 `evidence_id ASC`；`list_for_model` 按 `created_at DESC, evidence_id ASC` 分页。
   - 端口级实证跨租户不可达：B 对 A 的证据 `get`→`None`、`list_for_execution`/`list_for_model` 空、`verify`→`NotFound`（会话内不可见）；`subject_revision_id` `None`→NULL→`None`、`Some` 往返恒等；全字段（含 `content_digest` 十六进制、canonical 时间戳、`ActorId`/`ExecutionId` newtype）往返恒等。
15. **业务端口组第十三个落地 `DispatchRepository`** `src/business.rs` + `migrations/0012_dispatch_queue.sql`（§343／§346、B08 §2／§4 受理队列、§354「重启受理任务可恢复」「CAS 竞争恰一成功」）：
   - 新增迁移 `0012_dispatch_queue`：`dispatch_queue` 单表（`execution_id` 主键、`tenant_id` 外键、`capability_id`/`capability_version`/`input_ref`/`input_digest` 文本、`enqueued_at` canonical、`state` 原生 `CHECK IN ('QUEUED','CLAIMED','COMPLETED','CANCELLED')`）+ 两索引（`tenant_id,state,enqueued_at,execution_id` 供 FIFO claim、`tenant_id,state` 供计数）`ENABLE/FORCE RLS` + 隔离策略；`execution_id` 是主键、无 BIGSERIAL 故无需 SEQUENCE 授权。Dispatch 自包含（仅依赖 `modlattice_kernel::{ExecutionId,TenantId,Timestamp}`，`DispatchState`/`DispatchTask` 定义在 repository 内）。
   - `ScopedRepositories` 实现 `DispatchRepository` 全 8 方法（enqueue／claim_next／list_queued／count_queued／count_in_flight_for_tenant／mark_completed／requeue_claimed／cancel），语义逐条对齐 SQLite 权威 `dispatch_store`：`enqueue` 写 `task.tenant_id`（RLS `WITH CHECK` 强制==会话租户）、SELECT-then-branch 同身份（input_digest+tenant_id+capability_id 全一致）幂等返回既有、异致→`AlreadyExists(Execution,...拒绝静默覆盖)`、并发抢先→`dispatch_conflict`（23505→`AlreadyExists`）；`claim_next` 用 `FOR UPDATE SKIP LOCKED` 取队首 + `UPDATE ... WHERE state='QUEUED'` changed!=1 兜底（CAS，令并发派发各拿不同行或让位）；`mark_completed` 未先 claim→`Conflict(ExecutionState)`、重复 Completed 幂等 `Ok`、无记录→`NotFound`；`cancel` 仅 QUEUED→`true`、已 CLAIMED→`false`、无记录→`NotFound`；`requeue_claimed` 将 CLAIMED 复位 QUEUED 返回行数（重启恢复受理任务）。
   - 端口级实证跨租户不可达：B `claim_next`→`None`、`list_queued` 空、`count_queued`/`count_in_flight_for_tenant` 各 0、`requeue_claimed`→0、`cancel`→`NotFound`；`DispatchState` 词表往返、FIFO（`enqueued_at ASC, execution_id ASC`）稳定序、状态机 QUEUED→CLAIMED→COMPLETED 全链验证。

16. **全局平台目录端口落地 `CapabilityRegistryRepository`** `src/store.rs`（`PgRepositories`）+ `migrations/0013_capability_registry.sql`（§343）：
   - 与身份/安全端口同属**控制平面**——SQLite 权威 `registry_store` 的能力表刻意无 `tenant_id`（全平台共享目录），故 PG 侧同样**无 `tenant_id`／无 RLS**，经**控制额度连接**（admin）读写，测于 `identity_ports.rs` 而非 `business_ports.rs`；`0013` 新建 `capability_definitions`（复合主键 `(capability_id, version)`、`risk_level`、原生 `enabled BOOLEAN`、`definition` JSON blob、canonical `registered_at`）+ `capability_registrations`（同复合主键、`handler_id`、`state` 五态 `CHECK IN ('DRAFT','REGISTERED','ACTIVE','DEPRECATED','DISABLED')`、`registered_at`/`updated_at` canonical）两表，无 BIGSERIAL 故无需 SEQUENCE 授权，仅授 `mlt_app` SELECT（写经 admin）；
   - `PgRepositories` 实现 `CapabilityRegistryRepository` 全 5 方法（save／find／list_versions／list／update_status），语义逐条对齐 SQLite 权威 `registry_store`：`save` JOIN 读既有行做**重放三条件判定**（`stored_body==definition` 且 `stored_handler==handler_id` 且 `stored_state==status` 全一致→幂等 `Ok`，任一漂移→`AlreadyExists(Capability)`），两 INSERT 同事务（`registrations` inserted!=1→`IntegrityViolation`）；`find`/`list` 回读定义行＋登记行并做**三投影对账**（`risk_level`/`enabled`/`state` 与 `CapabilityDefinition` 派生值不符→`IntegrityViolation` 投影漂移）、`HandlerId::parse` 复原；`list_versions` semver 降序（Rust 侧 `VersionKey` 解析排序，非字典序）；`list` 按 `capability_id ASC, registered_at DESC, version ASC` 分页 + 每行 `capability_fetch_entry`；`update_status` 未登记→`NotFound`、`ensure_transition` 非法跃迁→`Conflict(CapabilityState)`（自迁移/非法态间）、改 `definition["status"]` 后两 UPDATE 同事务（`definitions` 改 blob+risk+enabled、`registrations` 改 state+updated_at），changed!=1‖stamped!=1→`IntegrityViolation`。时间戳是 kernel `Timestamp`（`to_canonical_text`/`parse_canonical` 往返恒等）。

17. **全局平台目录端口落地 `PrototypeRegistryRepository`** `src/store.rs`（`PgRepositories`）+ `migrations/0014_prototype_registry.sql`（§343、ARCH-008 §6~§7）：
   - 与能力目录同为**控制平面全局目录**——SQLite 权威 `prototype_store` 的 `prototype_definitions`/`prototype_versions` 刻意无 `tenant_id`，故 PG 侧同样**无 `tenant_id`／无 RLS**，经控制额度连接（admin）读写，测于 `identity_ports.rs`；`0014` 新建 `prototype_definitions`（主键 `prototype_id`、`definition` JSON blob、`status`/`category`/`latest_version` 查询投影、`status` 六态 CHECK、canonical `created_at`/`updated_at`、`status` 索引）+ `prototype_versions`（复合主键 `(prototype_id, version)`、`prototype_id` 外键→definitions、`release_status` 六态 CHECK、`published_at` 可空、`package_hash`/`manifest_ref`/`package_ref`）两表，无 BIGSERIAL 故无需 SEQUENCE 授权，仅授 `mlt_app` SELECT（写经 admin）；
   - `PgRepositories` 实现 `PrototypeRegistryRepository` 全 8 方法（save_definition／find_definition／list_definitions／save_version／find_version／list_versions／resolve_latest_published／update_lifecycle_status，`discover` 走端口默认实现），语义逐条对齐 SQLite 权威 `prototype_store`：定义体直接 `serde_json::to_string`/`from_str`（区别 Capability 的 `to_value`/`from_value`）；`save_definition` 先读现状——已非 Draft→`Conflict(PrototypeState)`（§6.2 规则 1不可原位改写）、Draft/新行走 `ON CONFLICT(prototype_id) DO UPDATE` UPSERT；`find_definition`/`list_definitions` 回读后与定义体做 **status/latest_version 两投影对账**（不符→`IntegrityViolation`，绝不以投影为准）；`save_version` 主键拦住覆盖（先 SELECT，已存在→`AlreadyExists(Prototype)`），缺父定义行→外键（23503）`StorageFailure`；`list_versions` semver 降序（`PrototypeVersion` 已实现 `Ord`，Rust 侧 `sort_by_key(Reverse)`）；`resolve_latest_published` 取 `list_versions` 首个 `is_published`（跳过未发布高版）；`update_lifecycle_status` 未登记→`NotFound`、`transition_to`（同时改 status+updated_at）非法跃迁→`Conflict(PrototypeState)`、单 UPDATE。

18. **全局治理端口组落地 `AuditRepository`／`SecurityEventRepository`／`ApprovalRepository`／`DelegationRepository`** `src/store.rs`（`PgRepositories`）+ `migrations/0015_governance.sql`（§343、ARCH-012 §7/§9/§13/§13.4）：
   - 与身份/安全端口、平台目录同属**控制平面**——治理账本（谁批准了什么、谁委托给哪个 Agent、审计与安全事件时间线）刻意**无 `tenant_id`／无 RLS**（按租户切分会割裂全局可追溯链），经控制额度连接（admin）读写，测于 `identity_ports.rs`；`0015` 新建 `audit_events`（主键 `event_id`、17 列含 `event_time` canonical TEXT、14 个可空要素 NULL↔None、`event_type`／`principal_id` 两索引）+ `security_events`（主键 `event_id`、`severity`／`event_time`、`description` NOT NULL、`severity` 索引、不建跨表外键以允许先于审计落库）+ `approvals`（主键 `approval_id`、`decision`/`created_at` NOT NULL、`decided_at` 与绑定六要素 `subject`/`operation`/`input_digest`/`expires_at`… 全可空、`approver_id` 索引）+ `delegations`（主键 `delegation_id`、`capability_scope`/`resource_scope`/`risk_limit`/`expires_at`/`revocation_status`/`created_at` NOT NULL、`project_scope` 可空、`agent_id` 索引）四表，无 BIGSERIAL 故无需 SEQUENCE 授权，仅授 `mlt_app` SELECT（写经 admin）；口径无 SQLite 权威，直接以 `*Repository` trait + 记录体 + ARCH-012 表定义为唯一事实来源；
   - `PgRepositories` 实现四端口全 15 方法（Audit：record／get／query_by_type／query_by_principal；SecurityEvent：record／get／query_by_severity；Approval：create／get／list_for_approver／decide；Delegation：create／get／list_for_agent／revoke），语义逐条对齐端口契约：审计与安全事件**只追加**（`record` 撞 `event_id` 主键→`AlreadyExists`，不提供 UPDATE/DELETE 路径）；`query_*`/`list_*` 走通用 `fetch_window_bound`（多取一行交 `PageOf::from_window` 判 `has_more`）按时间线 `event_time`/`created_at DESC, id ASC` 稳定序；`approvals.decide` 与 `delegations.revoke` 返回 `usize` 影响行数（命中 0 行→`Ok(0)` 非错误）；`revoke` 幂等（`WHERE revocation_status <> 'REVOKED'`，二次撤销 0 行）；时间戳为记录自带的 canonical TEXT `String`（非 kernel `Timestamp`，与身份端口同处理），Option 列 None↔NULL↔None 逐字段往返。

19. **业务端口组第十四个落地 `ExecutionRepository`** `src/business.rs`（`ScopedRepositories`）+ `migrations/0016_execution.sql`（§343／§346、MLT-IMPL-07 §11.1、ADR-010 终态锁定、§354「CAS 竞争恰一成功」）：
   - 新增迁移 `0016_execution`：`executions` 单表（`execution_id` 主键、`tenant_id` 外键、19 列对齐 SQLite `EXECUTION_COLUMNS`、`started_at` canonical、`project_id`/`completed_at`/`error_code`/`input_digest`/`output_digest`/`idempotency_key`/`trace_context`/`parent_execution_id`/`handler_id` 可空）+ `idempotency_key` **部分唯一索引**（`WHERE idempotency_key IS NOT NULL`，IMPL-07 §9.1）+ 五索引（correlation/capability/status_started/parent/type）`ENABLE/FORCE RLS` + 隔离策略；**`status` 刻意不建 `CHECK` 枚举**——对齐 `execution_repository.rs`「状态词表只引用、不复制」与 RISK-LEDGER R-1 禁止第四套词表，读取经 `ExecutionStatus::parse` 守卫、写入经 `ensure_transition` 状态机。`ExecutionRecord` 无 `tenant_id` 字段但与已交付 `Evidence` 同域，故归**业务池**（`ScopedRepositories` 用 `self.tenant` 写入 `tenant_id` 列）。
   - `ScopedRepositories` 实现 `ExecutionRepository` 全 12 方法（insert／update_status／advance_status／commit_finalization／attach_output／get／find_by_idempotency_key／list_by_correlation／list_by_capability／list_unfinished／list_children／list_by_type），语义逐条对齐 SQLite 权威 `execution_store`：`insert` 先判失败类终态缺 `error_code`→`IntegrityViolation`、幂等键 SELECT-then-branch 占用→`AlreadyExists(Execution)`、PK 撞→`execution_conflict`（23505→`AlreadyExists`）；`update_status` **`ensure_transition` 判定早于 `completed_at` 完整性检查**（终态改写判 `Conflict(ExecutionState)`、终态缺 `completed_at` 判 `IntegrityViolation`）、`WHERE status=前值` 乐观并发（changed!=1→`Conflict`）；`advance_status` 目标终态→`IntegrityViolation`、`require_transition_tx` 原子核对 `expected_from`；`commit_finalization` 单事务内 CAS 终态 + 写 `completed_at/error_code/output_digest/handler_id` + 复用 `insert_evidence_tx` 登记全部证据（任一失败回滚），成功须有输出/摘要/Handler/证据、失败须有错误码不带成功输出，输出摘要与 canonical 正文一致性核对；`list_unfinished` 终态集合由 `ExecutionStatus::ALL` 过滤生成 `NOT IN(...)`（不在 SQL 硬编码状态串）；`list_*` 走 `fetch_window_tx` 按 `started_at` 升降序稳定分页；可空列 NULL↔None↔NULL 逐字段往返。证据登记逻辑由 `EvidenceRepository::register` 抽为共享助手 `insert_evidence_tx` 供 `commit_finalization` 复用（SELECT-then-branch 同内容幂等/异内容 `AlreadyExists`）。本 crate 无 PG `ContentStore`，与已交付 `Evidence` 端口同口径只落 `content_digest`/`output_digest` 摘要，正文落地/回读属执行器前置，不降级为假实现。
   - 端口级实证跨租户不可达：B 对 A 的执行 `get`→`None`、`list_unfinished` 空、`update_status`→`NotFound`（RLS 下 SELECT 命中 0 行）；`ensure_transition` 十一态全链（Accepted→Pending→Authorized→Running→Succeeded）、非法跳态/终态改写→`Conflict`、CAS 重放→`Conflict`、幂等键同键异身→`AlreadyExists`、终态与证据同事务原子落库全验证。

20. **§349 双租户 Server 装配落地** `modlattice-server/src/server_assembly.rs`＋`src/server_identity.rs`＋`tests/server_two_tenant_flow.rs`（§346「每请求构造 Scoped RepositorySet」／§349「User/Service/Agent 真实身份、server_identity 不再硬编码 viewer」／§354「A／B 两租户经任意入口不能交叉」）：
   - `server_identity.rs`：`SubjectType` 由三类增至四类（新增 `Agent`，§343 执行受理方），**删除 `user()` 对 `["viewer"]` 的硬编码**——所有主体构造函数（`user`/`service`/`agent`）一律零角色（最小权限），真实角色须由身份端口解析后经 `with_role` 显式注入（幂等）；新增 `has_any_role`／`can_access_tenant`／`can_perform` 身份层资源权限原语，跨租户资源访问在身份层即判否。
   - `server_assembly.rs`：`ServerAssembly` 由骨架改为**真实控制／业务双池装配**——`assemble(config)` 依序连控制池（admin）→ `PgStore::migrate()`（建 `mlt_app` 角色与全部 RLS 结构）→ 连业务池（非超级用户 `mlt_app`），任一环节失败即返回 `ServerAssemblyError`（新增 `Migration` 变体）不产半成品实例；`control()` 暴露控制平面 `PgRepositories`；**`scoped_for(&ServerIdentity)` 即 §346 每请求 Scoped RepositorySet 工厂**——按身份 `tenant_id` 解析 `TenantId` 后构造绑定该租户的 `ScopedRepositories`（RLS 生效），身份租户 ID 非法（含空白）在连库前判 `Config` 错误，装配本身不做任何角色授予或越权放行。`main.rs` `migrate` 子命令去「(Skeleton: no real PostgreSQL connection yet)」谎言接真实装配；`serve` 的 REST/MCP 逐端点接线仍属未完成范围，代码注释明示不隐瞒。
   - `tests/server_two_tenant_flow.rs`（真库 `mlt_app` RLS）：经 **ServerAssembly 路径**（`ServerIdentity → scoped_for → ScopedRepositories`）实证双租户互不可达——A 的 Agent 身份（显式 `editor`）与 B 的 Service 身份各得作用域 RepositorySet，`insert` 后 `scoped_b.get(A.id)`→`None`、`scoped_a.get(B.id)`→`None`、`list_all` 各只见本租户事实；身份层 `can_perform("tenant_b", ...)`→false；`scoped_for` 对非法租户 ID 身份返回 `Err`。缺 `MODLATTICE_PG_DSN`／`MODLATTICE_PG_APP_DSN` 打印 `NOT_EXECUTED` 诚实跳过；env 已配却连不上真库则显式 `panic`（杜绝验收盲区）。

21. **§343 ContentStore 端口落地 + §349 实现项 6** `modlattice-server/src/server_content.rs`（ADR-014 内容寻址；计划实现项 6「文件内容位于 tenant／project 隔离根，Server 可用本机文件存储」；§354「内容与文件访问不交叉」）：
   - 新增 `ServerContentStore` 实现 `modlattice_repository::ContentStore` trait（put／get／exists），口径与 SQLite 权威 `ContentDir` 一致：键为 `ContentDigest`（SHA-256 十六进制）、两位前缀分桶、写前校验 `of_bytes(bytes)==digest`（不符→`IntegrityViolation`不落盘）、同目录临时文件→`flush`→`rename` 原子落地、同摘要异内容→`IntegrityViolation`、缺失→`None`。**与数据库 RLS 同构的内容隔离**：每个 store 绑定 `<content_root>/<tenant>/<project>/content` 隔离根（经 `ServerWorkspace::isolated_path` 派生），A 租户的摘要键无法解析到 B 租户目录——无 GC（阶段 1 已登记为缺口）。
   - `ServerAssembly` 新增 `content_root: PathBuf` 配置（`from_env` 读 `MODLATTICE_CONTENT_ROOT`）与 `content_store_for(&ServerIdentity, project_id) -> ServerContentStore`，将内容存储接入真实装配链（按身份租户 + 目标项目派生隔离根）。`modlattice-repository` 因 src 侧需 `ContentStore` 从 dev-dep 提升为正式依赖（server 属 HOSTS，deps-check／architecture.rs 均不禁 host→repository）。
   - 测试：`server_content.rs` 4 例纯文件系统单测（分桶回读与幂等、摘要不符拒写且不留对象、同摘要异内容 `IntegrityViolation`、**tenant 隔离根不共享对象**）全绿（无需 PG）；`server_two_tenant_flow.rs` 新增经 `content_store_for` 的内容跨租户断言（A 写入摘要在 B 作用域 `exists`→false／`get`→`None`）真库绿。

22. **§343 `ContentStore` 端口的生产存储层落地（storage-postgres 侧）** `modlattice-storage-postgres/src/content.rs`＋`src/business.rs`＋`src/server_assembly`（§343「实现当前全部已声明 Port…ContentStore」／§348「文件内容位于 tenant／project 隔离根」）：
   - item 21 的 `ServerContentStore` 位于 host（`modlattice-server`），但 `storage-postgres` 不能反向依赖 host，故后续 PG `ModelRepository`／`VersionRepository` 所需的内容存储必须由存储 crate 自带。新增 **`PgContentDir`** 实现 `ContentStore` trait，口径与 SQLite 权威 `ContentDir` 完全一致（键 `ContentDigest`、两位前缀分桶、写前校验 `of_bytes==digest` 不符即拒不落盘、tmp→`flush`→`rename` 原子、同摘要异内容 `IntegrityViolation`、缺失 `None`、无 GC），并加 `for_tenant(base, &TenantId)` 令内容根落在 `<base>/<tenant>/content`（`TenantId` 内核仅容 ASCII 字母数字／`_`／`-`，无路径穿越面）。
   - `ScopedRepositories` 新增 `with_content(app, tenant, content_base)` 构造与 `content_store() -> Option<PgContentDir>` 访问器（`new` 保持无内容根的旧签名，向后兼容）；`server_assembly.scoped_for` 改用 `with_content` 注入 `content_root`，使 PG 存储层自带的内容寻址存储经**真实装配路径**生效。
   - 测试：`content.rs` 5 例纯文件系统单测（分桶回读幂等、摘要不符拒写、缺失 `None`、篡改 `IntegrityViolation`、**`for_tenant` 跨租不共享对象**）全绿（`cargo test -p modlattice-storage-postgres --lib content`，无需 PG）；`server_two_tenant_flow.rs` 新增经 `ScopedRepositories::content_store()`（即 `PgContentDir`）的 A→B 内容跨租户不可达断言真库绿。

23. **§352 单列真库测试文件落地（`pool_limits.rs`／`migration_recovery.rs`）** —— 计划 §352 显式命名的独立测试文件此前仅覆盖点并入了 `conformance.rs`，本轮补齐为两个**独立真库测试二进制**，直接满足 §345／§346／§354 中此前未单列验证的负例：
   - `tests/pool_limits.rs`（2 例，真库）：`business_capacity_is_bounded_and_control_stays_reserved`——`max_connections=3`／`reserved_control_connections=2` ⇒ `business_limit=1`，第二条 `get_business()` 必须返 `PostgresError::BusinessCapacity`（池耗尽负例），同时 `get_control()` 仍可获取（控制额度预留隔离），`drop` 首条租约后可再取（证 `Drop` 正确归还计数）；`set_local_tenant_context_does_not_leak_across_pooled_connections`——以 `mlt_app` 真库走 `with_tenant`（`SET LOCAL`）注入租户事务内可见，提交＋归还后循环 8 次取池连接 `current_setting('app.tenant_id')` 均断言复位为 `None`（§354 池连接复用不泄漏租户）。
   - `tests/migration_recovery.rs`（4 例，真库）：`migrate_is_idempotent_and_records_one_row_per_version`（全量应用后二次 `migrate` 为空操作、账本每版本恰一行）；`tampered_published_script_is_rejected`（改写已发布脚本账本摘要后重放判 `MigrationFailure`）；`missing_ledger_row_is_rejected`（删除已应用版本账本行后重放判 `MigrationFailure`）；`concurrent_migrations_are_serialized_by_advisory_lock`（真库全复位为空库后两线程并发首次 `migrate` 经 `pg_advisory_lock` 串行化，均成功收敛至最新版且账本无重复）。
   - **跨二进制基线隔离修复**：各测试二进制共享同一真库，`migration_recovery` 的改写／账本缺失负例会在库上留下被篡改的账本行；若 `pool_limits` 直接裸 `migrate()` 会命中 `MigrationFailure`。按 crate 内其余真库套件「每用例起始处自建确定基线」的既有约定，`set_local_tenant_context...` 改为先整库复位（DROP 全部业务表与 `schema_migrations` CASCADE）再全量迁移，杜绝跨二进制污染。**本轮以单次 `cargo test -p modlattice-storage-postgres -- --test-threads=1` 一次性跑完全部 5 个测试二进制＋lib 均绿**（合并 94 例）验证隔离修复真实有效，非仅逐文件单独跑绿。

24. **§352 第三个单列真库测试文件 `tenant_isolation.rs`** —— 补齐 §352 显式命名的最后一个独立测试文件（3 例真库，`mlt_app` + RLS），与 `business_ports`（逐端口正向）互补而非重复，直接证 §354「A/B 双租户经各端口不能交叉」：
   - `composite_unique_key_scopes_same_name_across_tenants`：同名项目 `shared-name` 在 A／B 各自插入均成功（证唯一键 `(tenant_id, name)` 作域含租户而非全局），随后 `list_all` 各自只见一行、按对方主键 `get` 均 `None`。
   - `multi_port_interleaved_writes_keep_each_view_scoped`：project 与 provenance 交替写入 A／B 后，两端口的 `list_all` 与按主键/资产引用读取都完全作用域隔离（B 读不到 A 的来源主表与 `list_for_asset` 展开，反之亦然）。
   - `cross_tenant_mutation_is_not_applied_and_owner_intact`：B 对 A 的行 `update_lifecycle_status` 判 `RepositoryError::NotFound`，且 A 侧该行仍为 `Created`（杜绝“不可见但可改”的旁路副作用）。
   - 本文件同样遵循「每用例起始处自建确定基线」（整库复位 + 全量迁移 + 种 A／B 租户），与其他真库二进制无跨基线污染。§352 三个单列文件（`pool_limits`／`migration_recovery`／`tenant_isolation`）至此**全部交付**。

25. **§354「CAS 竞争恰一成功」专用并发真库测试 `cas_contention.rs`** —— `business_ports` 对各端口 CAS 均为**单连接顺序**验证（先 claim 再 claim→None），未在两条真实并发连接上竞态同一目标，不能证「恰一」。本套件用两个各持独立池连接的线程同时争用同一行（§354／§345）：
   - `dispatch_concurrent_claim_hands_task_to_exactly_one_worker`：单条 QUEUED 任务，两线程同时 `claim_next`；`FOR UPDATE SKIP LOCKED` + `WHERE state='QUEUED'` 令恰一 worker 领到（一个 Some、一个 None，XOR 断言），且随后再 `claim_next` 为空（防双重投递）；
   - `execution_cas_contention_admits_exactly_one_transition`：同一执行（ACCEPTED），两线程同时 `update_status`→PENDING（合法跃迁）；乐观并发 `WHERE status = 前值` 令恰一 Ok、另一命中 0 行判 `RepositoryError::Conflict { kind: ExecutionState }`，终态唯一为 PENDING。
   - **重要发现（端口语义）**：`DispatchRepository::count_queued` 与 `list_queued` 均统计 `state IN ('QUEUED', 'CLAIMED')`（在途而非严格排队），故不能用作「已排空」的空判定；正确的「恰一领取」不变式是后续 `claim_next` 返回 None（本测试采用）。另外直接 ACCEPTED→RUNNING 非法（状态机需经 PENDING／AUTHORIZED），CAS 竞争测试必须选合法同目标跃迁才能区分「恰一成功 vs 均失败」。

## 测试汇总（真实 PG17.11，本机 Darwin）

`cargo test -p modlattice-storage-postgres --test conformance -- --test-threads=1`（连真库）：**3 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --test identity_ports -- --test-threads=1`（连真库，仅需 `MODLATTICE_PG_DSN`）：**25 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --test business_ports -- --test-threads=1`（连真库，以 `mlt_app` 走 RLS）：**46 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --lib content`（§343 `ContentStore` PG 侧 fs 单测）：**5 passed / 0 failed**（分桶回读幂等／摘要不符拒写／缺失 `None`／篡改 `IntegrityViolation`／`for_tenant` 跨租不共享）

`cargo test -p modlattice-storage-postgres -- --test-threads=1`（§352／§354 全仓真库一次性合并跑）：**14 lib + 46 business_ports + 2 cas_contention + 3 conformance + 25 identity_ports + 4 migration_recovery + 2 pool_limits + 3 tenant_isolation = 99 passed / 0 failed**（含 `cas_contention` 2 例并发 CAS 恰一成功：Dispatch 并发领取互斥／Execution 状态乐观并发；§354「CAS 竞争恰一成功」专用真库并发负例已落地）

`cargo test -p modlattice-server --test server_two_tenant_flow -- --test-threads=1`（§349 双租户装配真库 RLS，另 `--lib` 13 passed含 4 内容存储 fs 例）：**2 passed / 0 failed**（`finished in 0.67s`，非早退：A/B 经 `ServerAssembly::scoped_for` 互不可达、经 `content_store_for`（Server）与 `ScopedRepositories::content_store`（`PgContentDir`）双重内容跨租户不可达、身份层跨租户拒绝、非法租户 ID 身份被拒全验证）

- `project_crud_roundtrip_within_tenant`：insert 回读恒等（含 `created_at` canonical 一致）、`get`、
  `update_lifecycle_status`→ACTIVE、`update_model_binding`(Some)→回读 Some、`list_all`／`list_by_status` 计数、
  `delete` 后 `get` 见 DELETED（逻辑删不丢数据）。
- `cross_tenant_isolation_enforced_by_rls`：A 插 only-a、B 插 only-b；B `get`(A.id)→`None`；各 `list_all` 只见自己 1 行；
  B 跨租户改 A 行 → `RepositoryError::NotFound`（作用域内不可见）。
- `same_tenant_duplicate_name_violates_unique`：同租户重名 `(tenant_id,name)` 触发唯一约束 → `StorageFailure`（对齐 SQLite）。
- `provenance_record_get_list_chain_and_duplicate`：多来源按升序往返、`list_for_asset`、`chain_for_asset` 反查、
  重复 `provenance_id`→`AlreadyExists`、完整性 `PartiallyTraced`/`Untraced`。
- `provenance_cross_tenant_isolation`：B 对 A 的来源 `get`→`None`、`list_for_asset`/`chain_for_asset` 为空、
  `check_completeness`→`Untraced`（主表与展开表均受 RLS）。
- `trace_link_query_unlink_and_invalidate`：link 幂等（同 `relationship_id` 二次登记不新增行）、正向/反向一跳回读默认元数据
  （`status`=Active／`origin`=SystemGenerated／canonical 时间戳恒等）、两跳链 `models` 排序去重 + `artifacts`、
  `unlink`→1 后重复 `unlink`→`NotFound`、`invalidate_relationship`→1 后 ACTIVE 过滤不可见而 INVALIDATED 可见、
  链仅剩直接模型、重复失效→`NotFound`。
- `trace_endpoint_identity_rejects_non_uuid`：非法端点构造期（helper）与端口 `link`/查询侧均报 `IntegrityViolation`。
- `trace_cross_tenant_isolation`：B 看不到 A 的边、`trace_from_requirement` 空、`unlink`/`invalidate`→`NotFound`；A 仍见自己 1 条。
- `mapping_prototype_and_model_roundtrip_idempotent_drift`：Prototype/Model Mapping 全字段往返（canonical 时间戳恒等）、同名
  `mapping_id` 分存两表互不冲突、`list_prototype_mappings` 计数、同摘要重放幂等、改摘要→`AlreadyExists`、空身份→`IntegrityViolation`。
- `mapping_cross_tenant_isolation`：B 对 A 的 mapping `find_*`→`None`、`list` 空；B 用自己的身份存自己行、同 `prototype_id` 各租户只列到自己。
- `journal_append_recent_unclosed_close_and_roundtrip`：三条 Journal 追加→`find_by_operation_id` 全字段往返（`target_paths` JSON
  往返、canonical 时间戳恒等）、`recent_for_workspace` 按 `recorded_at DESC` 截断、`find_unclosed_operations` 仅 STARTED 升序、
  `update_execution_status` 闭合后未闭合减一、空 `target_paths` 往返空表、重复 `operation_id`→`StorageFailure`。
- `journal_cross_tenant_isolation`：B 对 A 的 `find_by_operation_id`→`None`、`recent_for_workspace`/`find_unclosed_operations` 空、
  跨租户 `update_execution_status` 无副作用（A 行仍 Started）；同 `workspace_id` 各租户只列到自己 1 行。
- `workspace_and_artifact_roundtrip_find_by_path_and_recovery`：Workspace insert 回读恒等（canonical 时间戳）、`get`/`find_by_project` 计数、
  `update_recovery_status`→true；Artifact 全字段往返（含可选来源身份/时间）、`find_by_path`、`list_by_workspace`、`update_observed_hash`、
  同 `(workspace_id,file_path)` 二次→`StorageFailure`、`delete` 后不可见。
- `workspace_requires_existing_project`：悬空 `project_id` 建 workspace 触发外键→`StorageFailure`。
- `workspace_and_artifact_cross_tenant_isolation`：B 对 A 的 workspace/artifact `get`/`find_by_project`/`find_by_path` 均不可达、跨租户
  `update_recovery_status`→`NotFound`；B 建自己 project+workspace 后各租户 `list_all` 只见自己 1 行。
- `schema_roundtrip_versions_status_and_draft_overwrite`：DRAFT Schema 定义 blob 往返恒等、`versions` 升序、`status_of`→Draft、`find_by_model_type` 计数；
  DRAFT 同键改内容（`json_schema` 变）→允许原地覆盖、回读为新内容；同定义重放幂等；版本不存在→`get`/`status_of` 均 `None`。
- `schema_published_guard_rejects_rewrite`：`begin_validation`+`publish(true)` 后存为 PUBLISHED；同摘要重放幂等成功；异内容改写已发布→`Conflict(SchemaPublished)`（不退化为 NotFound/StorageFailure）。
- `schema_cross_tenant_isolation`：B 对 A 的 Schema `get`→`None`、`versions`/`status_of` 空、`find_by_model_type` 空；B 存自己 Schema 后同 `model_type` 各租户只列自己 1 行。
- `validation_record_get_latest_list_and_rewrite_guard`：ValidationResult 全字段往返恒等、`latest_for_revision`、`list_for_revision`、`count_by_status`→PASSED=1；
  同身份同内容重放幂等；同身份异内容（executed_checks 不同）→`AlreadyExists`（证据不可改写）。
- `validation_cross_tenant_isolation`：B 对 A 的验证结果 `get`/`latest_for_revision`→`None`、`list_for_revision`/`count_by_status` 空。

- `generation_plan_roundtrip_and_record_append`：计划含 2 子产物按 `artifact_id` 升序回读（`depends_on` JSON 往返、`ownership`）、`created_at` canonical 恒等、未知 request→`None`；
  追加两条执行记录（success 布尔往返、`journal_ref` None→NULL→None）、`latest_record_for_request`取末条、`list_records_for_project` 升序。
- `generation_save_plan_idempotent_same_hash_conflict_on_drift`：同 `plan_hash` 重放幂等（子行仍 2）；异 `plan_hash`→`AlreadyExists`。
- `generation_dangling_project_fk_storage_failure`：未创建的 `project_id`→外键 `StorageFailure`。
- `generation_cross_tenant_isolation`：B 对 A 的计划 `find_plan`→`None`、`latest_record_for_request`→`None`、`list_records_for_project` 空；A 自身可见。

- `project_baseline_save_get_list_latest_and_idempotent`：全量冻结事实往返（`artifact_digests`/`evidence` JSON、`frozen_digest`、`verified` BOOLEAN、`requirement`/`model_baseline` 可选 newtype Some→Some、`build` Some/`test` None、`generation_record_id` None→NULL）、`created_at` canonical 恒等、同 `baseline_id` 重放幂等（list 仍 1）、`latest_for_project`、get 未知→`None`。
- `project_baseline_integrity_guards_reject_bypass`：`verified=false`/非 hex64 摘要/空产物集合均→`IntegrityViolation`（先于 DB 访问）。
- `project_baseline_dangling_generation_record_fk`：不存在的 `generation_record_id`→外键 `StorageFailure`。
- `project_baseline_cross_tenant_isolation`：B 对 A 基线 `get`→`None`、`list_by_project`/`latest_for_project` 空；A 自身可见。

- `evidence_register_roundtrip_idempotent_and_drift`：全字段往返恒等（`content_digest` 十六进制、canonical `created_at`、`ActorId`/`ExecutionId` newtype、`subject_revision_id` Some→Some）、同内容重放幂等、改内容→`AlreadyExists(Evidence)`、get 未知→`None`、`subject_revision_id` None→NULL→None。
- `evidence_verify_match_mismatch_and_missing`：字节摘要匹配→`true`、不符→`false`（查询结论）、未登记→`NotFound`。
- `evidence_list_for_execution_and_model_ordering`：`list_for_execution` 按 `evidence_id ASC` 仅本执行、`list_for_model` 按 `created_at DESC`（新在前）+ `limit=1` 分页 `has_more`、干扰项隔离。
- `evidence_cross_tenant_isolation`：B 对 A 证据 `get`→`None`、`list_for_execution`/`list_for_model` 空、`verify`→`NotFound`；A 自身可见可校验。

- `dispatch_enqueue_and_claim_roundtrip`：入队回读恒等（`DispatchState`/canonical `enqueued_at`/newtype）、`claim_next` 置 CLAIMED 且返回体 state=Claimed。
- `dispatch_enqueue_idempotent_and_drift_rejected`：同 `execution_id` 同 input_digest/tenant/capability 重放→幂等返回既有、改 input_digest→`AlreadyExists(Execution)`。
- `dispatch_claim_reserves_fifo_order`：多任务按 `enqueued_at ASC, execution_id ASC` FIFO 依次 claim、空队→`None`。
- `dispatch_mark_completed_requires_prior_claim`：未 claim 直接 complete→`Conflict(ExecutionState)`、claim 后 complete→`Ok`、重复 complete 幂等。
- `dispatch_cancel_retires_queued_not_claimed`：QUEUED cancel→`true`、CLAIMED cancel→`false`、未知→`NotFound`。
- `dispatch_requeue_recovers_and_counts_by_tenant`：CLAIMED `requeue_claimed`→复位 QUEUED 返回行数、`count_queued`/`count_in_flight_for_tenant` 按租户计。
- `dispatch_cross_tenant_isolation`：B 对 A 受理队列 `claim_next`→`None`、`list_queued` 空、count 各 0、`requeue_claimed`→0、`cancel`→`NotFound`；A 自身可 claim。

- `execution_insert_get_roundtrip_and_identity_unique`：19 字段（含 `project_id`/两 `digest`/`idempotency_key`/`trace_context`/`parent_execution_id`/`handler_id` 全 Some）往返恒等、同 `execution_id` 重写→`AlreadyExists`、失败类终态缺 `error_code`→`IntegrityViolation`、未知 get→`None`。
- `execution_update_status_state_machine_and_terminal_lock`：非法跳态 Accepted→Running→`Conflict`、终态缺 `completed_at`→`IntegrityViolation`（判定在状态机之后）、Accepted→Pending→Authorized→Running→Succeeded 全链合法、终态改写→`Conflict`、未知→`NotFound`。
- `execution_advance_status_cas_and_terminal_guard`：目标终态→`IntegrityViolation`、CAS Accepted→Pending 成功、同前提重放（库已 Pending≠expected）→`Conflict`。
- `execution_idempotency_key_lookup_and_reuse`：`find_by_idempotency_key` 命中、同键异身 INSERT→`AlreadyExists`（部分唯一索引）、未知键→`None`。
- `execution_commit_finalization_writes_terminal_and_evidence`：成功无证据→`IntegrityViolation` 且不改库（状态仍 Running）、正常提交终态+`output_digest`+`handler_id`+`completed_at`+证据同事务落库、`list_for_execution` 回读证据、终态重放→`Conflict`（CAS expected_from 失效）。
- `execution_lists_by_correlation_capability_type_and_children`：`list_by_correlation` 按 `started_at ASC` 稳定序、`list_children` 仅子执行、`list_by_capability`/`list_by_type`/`list_unfinished` 计数、`attach_output` 非终态补摘要成功且未知→`NotFound`。
- `execution_cross_tenant_isolation`：B 对 A 执行 `get`→`None`、`list_unfinished` 空、`update_status`→`NotFound`（RLS）；A 自身可见。

- `tenant_lifecycle_roundtrip`：建租户、重名 `AlreadyExists`、`update_status`、`get` 回读、`list` 计数、缺身份返回 `None`。
- `credential_*`（四例）：摘要往返与按摘要命中、撤销后不再命中（二次撤销 0 行）、重复活动摘要 `AlreadyExists`、
  轮换后旧摘要失效新摘要带 `rotated_at`、缺主体触发外键 `StorageFailure`（非唯一冲突）。
- `principal_crud_and_find_by_type`：建 USER/SERVICE 主体、`get`、`find_by_type`、`update_status`、`list`。
- `role_assignment_lifecycle`：分配、重复 `AlreadyExists`、按主体/按范围列举、撤销删除 1 行后为空、二次撤销 0 行。
- `capability_save_find_roundtrip`：save 后 find `to_value` 恒等（含 canonical `registered_at`/`updated_at` 时间戳往返）、`handler_id` 复原、未登记版本 `9.9.9`→`None`、`list` 计数 1。
- `capability_save_idempotent_and_conflict_on_drift`：同身份同内容重放→幂等 `Ok`（`list` 仍 1）、改 `handler_id`→`AlreadyExists(Capability)`。
- `capability_update_status_transition_and_illegal`：ACTIVE→DEPRECATED `Ok` 且 `is_enabled` 仍 true、DEPRECATED→ACTIVE 非法→`Conflict(CapabilityState)`、未登记→`NotFound`。
- `capability_projection_drift_rejected`：raw `UPDATE capability_definitions SET risk_level='R4'` 制造与登记行不一致→ find 报 `IntegrityViolation`（三投影对账）。
- `capability_list_versions_semver_desc`：`(1,0,0)/(1,9,0)/(1,10,0)` 三版本→ `list_versions` 返回 `['1.10.0','1.9.0','1.0.0']`（semver 非字典序）。
- `prototype_save_find_definition_roundtrip`：save_definition 后 find_definition 回读（`prototype_id`/`name`/status=Draft、canonical `created_at` 恒等）、未登记→`None`、`list_definitions` 计数 1。
- `prototype_draft_update_and_published_immutable`：Draft 下改名走 UPSERT 可更新；`update_lifecycle_status` Draft→Validating→Validated→Published 后 save_definition → `Conflict(PrototypeState)`。
- `prototype_illegal_transition_and_not_found`：Draft→Published 非法→`Conflict`；未登记 id→`NotFound`。
- `prototype_projection_drift_rejected`：raw `UPDATE prototype_definitions SET status='PUBLISHED'` 与定义体不符→ find_definition 报 `IntegrityViolation`。
- `prototype_version_immutable_and_resolve_latest_published`：存 1.0.0/1.2.0 已发布 + 1.10.0 VALIDATED；重存同版本→`AlreadyExists`；`list_versions` semver 降序 `[1.10.0,1.2.0,1.0.0]`；`resolve_latest_published` 跳过未发 1.10.0 → 1.2.0；`published_at` None→NULL→None/Some 往返。
- `prototype_version_requires_existing_definition`：无父定义行存版本→外键 `StorageFailure`（非 AlreadyExists）。

- `audit_record_get_and_append_only`：record 后 get 全 17 字段恒等（含 14 可空要素 Some/None 往返）、只追加同 `event_id` 重写→`AlreadyExists`、未登记→`None`。
- `audit_query_by_type_and_principal`：三条事件按 `event_type` 命中 2 条、按 `principal_id` 命中 `[a1,a3]`（时间线稳定序）、不存在维度→空窗口。
- `security_event_record_get_and_query_by_severity`：record/get 全字段恒等（`response_action`/`audit_event_id` None→NULL）、`query_by_severity` 过滤、重复 record→`AlreadyExists`。
- `approval_create_get_decide_and_list`：create/get 六绑定要素全字段恒等、PENDING 时 `is_bound` 为假、`decide`→APPROVED 落 `decided_at` 返 1 行且 `is_bound` 转真、未知审批 `decide`→0 行、`list_for_approver` 过滤、重复 create→`AlreadyExists`。
- `approval_legacy_unbound_null_roundtrip`：旧未绑定记录（绑定列全 None）create/get 恒等、`is_bound` 恒假、None→NULL→None 往返（B03 第 4 项兼容旧记录）。
- `delegation_create_get_revoke_and_list`：create/get 全字段恒等（`project_scope` None→NULL）、`revoke`→1 行置 REVOKED、二次 `revoke`→0 行（幂等）、未知→0 行、`list_for_agent` 过滤、重复 create→`AlreadyExists`。

- `migration_applies_idempotent_and_detects_tamper`：空库按序应用 `0001_core`+`0002_security_identity`
  →`applied:[1,2]`；二次应用全跳过幂等；账本逐条摘要==`checksum(脚本)`；手改版本 1 账本摘要后
  `apply` 返 `MigrationFailure`（含「被改写」）。
- `concurrent_migrations_are_serialized_by_advisory_lock`：先应用一次，再并发 4 线程 `migrate()`
  → 无重复应用（`applied` 合计 0）、无竞争失败、账本 `version=1` 恰 1 行。
- `tenant_isolation_rls_and_cas`（以 `mlt_app` 连）：无 `app.tenant_id` 会话读 `projects` 得 0 行
  （fail-closed）；租户 A 只见 `pA`、B 只见 `pB`；A 读 B 主键 `pb` 得 `None`；A 把行改到 B 的
  `tenant_id` 被 `WITH CHECK` 拒；同租户重名触发唯一冲突；模型摘要 CAS 首次匹配更新 1 行、
  过期再更新 0 行。

`cargo test -p modlattice-storage-postgres --lib`：9 passed（池 5 + 租户 4）。
`cargo clippy -p modlattice-storage-postgres --all-targets -- -D warnings`：退出 0。
`cargo fmt`：通过。`python3 modlattice/scripts/deps-check.py`：通过（postgres 依赖 kernel/repository/schema
＋平台目录端口所需之 capability/prototype（均∈CORE/DOMAIN，非 ADAPTERS/HOSTS/application/runtime）
＋ postgres 家族＋sha2；治理端口组的 `AuditEventRecord`/`SecurityEventRecord`/`ApprovalRecord`/`DelegationRecord`
均在 `modlattice-repository` 内，未引入新 crate 依赖；执行端口的 `ExecutionRecord`/`ExecutionRepository`/`ExecutionType` 在 `modlattice-repository`、
`ExecutionStatus`/`ExecutionFinalization`/`ensure_transition`/`HandlerId` 在已依赖的 `modlattice-capability`，亦未引入新 crate；属存储层，非 CORE 反向依赖）。全工作区 `cargo build --workspace --all-targets`
在此改动后仍绿。

## 未完成范围（不得据此批次宣称 B10 出口）

- **剩余 4 个 Repository Port 的 PG 实现**（§343：Model／Version／Baseline／
  Backup）——**尚未实现**：§343 命名的 **`ContentStore` 端口已在 storage-postgres 侧交付**（item 22 `PgContentDir`），原「本 crate 无 PG 内容存储」硬阻塞已解除；Model／Version／Baseline 仍需将 SQLite 权威 `model_store`（两阶段写协议／CAS／recover／outbox／内容回读，~875 行）与 `version_store` 完整移植到 PG driver并配真库 conformance，属跨轮体量，**不降级为部分实现**（`impl Trait` 需全方法才可编译，无原子完成前不入树）；
  Backup 需 `pg_dump`/`VACUUM INTO` 受控环境（§350）；本轮已交付身份/安全端口组
  （Tenant／Credential／Principal／RoleAssignment）+ 全局平台目录端口 `CapabilityRegistry`／`PrototypeRegistry` + **全局治理端口组 `Audit`／`SecurityEvent`／`Approval`／`Delegation`**（均经 `PgRepositories` 控制额度、无 RLS，`identity_ports` 25 例真库验证）与业务端口组 `Project`／`Provenance`／`Trace`／`Mapping`／`WorkspaceJournal`／`Workspace`／`Artifact`／`Schema`／`ValidationResult`／`Generation`／`ProjectBaseline`／`Evidence`／`Dispatch`／`Execution`
  （经 `ScopedRepositories` + RLS，`business_ports` 46 例真库验证），其余业务端口的 PG 版本与 SQLite conformance 同测待补。
  （说明：全仓共 28 个 `*Repository` trait，已交付 24 → 剩余 4；`ContentStore` 为独立非 `*Repository` 端口，不计入此计数，**已在本 crate交付（item 22 `PgContentDir`）**。剩余 4 端口中 Model／Version／Baseline 的内容寻址依赖已由 `PgContentDir` 就绪。
- **双租户 Server 装配**（§349）——**已交付装配核心**：`server_identity` 去硬编码 viewer＋`Agent` 主体＋身份层跨租户拒绝；`server_assembly` 真实控制／业务双池 + `scoped_for(&ServerIdentity)` 每请求 Scoped RepositorySet 工厂；`server_two_tenant_flow.rs` 2 例真库 RLS 绿（A/B 项目与内容互不可达）。**仍缺**：`serve` 将 Scoped RepositorySet 逐端点接线进 REST/Remote MCP/Web 同宿主（现仍为内存 router 骨架）；`server_workspace` 已接入装配（内容根隔离）。
- **`pg_dump` 受控备份＋一致性快照与恢复**（§350）——未做；`backup_store.rs`／`backup_restore.rs` 未写。
- **计划 §352 单列的 `pool_limits.rs`／`migration_recovery.rs`／`tenant_isolation.rs` 独立测试文件**：**已全部交付**（item 23／24，共 9 例真库，直接覆盖 §354 「池耗尽负例／池复用不泄漏租户／迁移幂等／改写与账本缺失拦截／并发 advisory lock 串行化／跨租复合唯一与多端口作用域视图／跨租改写不落库」）；其余更多负例（迁移中断可恢复等）可继续补充。
- **Linux 敌对多租户 OS 隔离**仍属 B09 的 `NOT_EXECUTED`（本机 macOS 无 bwrap）；Server 生产 worker
  后台守护循环仍属 B10/B12。

## 与计划纪律的一致性

- 未把缺环境降级为通过：无 `MODLATTICE_PG_*` 时 conformance 显式 `NOT_EXECUTED` 早退，
  全工作区默认门禁不受影响（对齐 §94）。
- 未以连接池骨架冒充完整存储：lib.rs 文档与台账明示「全仓 28 个 `*Repository` trait（已交付 24）与双租户 Server 装配仍在推进」。
- 未凭空宣称版本组合：证据绑定本机实测 `server_version_num=170011`（PG 17.11）与本次 `Cargo.lock`。

---

## 追加（2026-12-21，计划 §十一 A3）：SQLite 单库跨租户越权门禁 + 控制路径饱和取证

### 本批结论

- 本节只闭合 B10 作废后转出的**两条**可执行缺口（RISK-LEDGER §六原文列举）：
  1. **单库跨租户逐路径越权负例门禁** —— 已闭合（行为门禁 + 源码门禁双侧，且做过 4 次反向变异）；
  2. **业务饱和下的控制路径可用性** —— 已闭合（真实 SQLite + 真实 `Dispatcher`，5 例）。
- 第三条残余 **SQLite `VACUUM INTO` 备份恢复取证** 不属本批，仍由计划 §十一 A6 跟踪，本文件不宣称。
- **本节不复活 B10**：PostgreSQL 方案仍作废（计划 §一），上述门禁全部在 SQLite 单库上取证；
  上方历史章节（含真库 PG17 数据）按「历史归档」口径阅读，不回写不删改。

### 环境

- macOS（darwin 26.7.3），host `aarch64-apple-darwin`；`cargo 1.99.1 (5f94df478 2026-08-27)` /
  `rustc 1.99.1 (58cf8f9c3 2026-10-13)`（按 `rust-toolchain.toml`）。
- 存储：`rusqlite`（bundled）单库，无 PostgreSQL、无 `MODLATTICE_PG_DSN`；工作树未提交，HEAD `d905637`。
- 门禁运行：`bash scripts/check.sh` → **exit=0**（六步全绿），证据登记
  `EXEC-d905637-78213-115723`（`CI-evidence.md`，`cargo test --workspace` 汇总 **2110 passed / 0 failed**）。

### A3-1：先盘后改——执行读路径的租户过滤现状

盘点对象是 `modlattice-repository/src/execution_repository.rs` 声明的 10 条读路径，调用者分布用
跨 crate 源码扫描得出（不是按端口名推测）：

| 读路径 | 生产 `src/` 真实调用者 | A3 前是否有租户作用域 | 处置 |
|---|---|---|---|
| `get` | `runtime/dispatch.rs:335/398/486`、`runtime/capability/execution_coordinator.rs:136` | 无 | 保留为控制面原语，进禁令 13 白名单 |
| `find_by_idempotency_key` | `execution_coordinator.rs:212` | 无 | 保留，但**登记为残余信道**（见诚实边界 ①） |
| `list_by_correlation` / `list_by_capability` / `list_unfinished` / `list_children` / `list_by_type` | **零调用者** | 无 | 不给无调用者的端口凭空加 `TenantId` 参数；改由禁令 13 禁止协议层引用 + `control_plane_listers_are_cross_tenant_by_design` 如实记录其跨租语义 |
| `list` | 宿主管理台／统计 | 无 | 同上 |
| `get_scoped` / `list_scoped` | **A3 新增**，协议读侧唯一入口 | 有 | REST／CLI／MCP／Worker 回读一律走这两条 |

一处必须更正的口径（也是 A2 追加段已预告的）：**除 `tenants`（0001 主键）与 `dispatch_queue`（0013）外，
单库业务表均无 `tenant_id` 列**，`executions` 也没有——B03 §6 的「`ExecutionDraft` 接入真实租户」只活在内存里，
从未落库。所以 A3 前「按租户强制作用域读」在 SQL 层**无从下推**，不是「过滤写漏了」而是「列不存在」。

### A3-2：落点（写侧归属 → 读侧强制 → 解码 fail-closed）

1. **落库前提**：新建 `crates/modlattice-storage-sqlite/migrations/0015_tenant_scope.sql`
   （已在 `migrations.rs` 注册）——`ALTER TABLE executions ADD COLUMN tenant_id TEXT`，
   外加两条下推索引：`ix_executions_tenant (tenant_id, started_at)`（列表页形状）、
   `ix_dispatch_tenant (tenant_id, state)`（每次受理都要跑 `count_in_flight_for_tenant`，
   业务饱和时它落在**控制路径**上，全表扫不可接受）。NULL **刻意不回填**：0015 之前的历史行按无主处理。
2. **写侧三层兜底**：`AcceptCommand.tenant_id`（必填权威，`dispatch.rs:223` 填进 `ExecutionDraft`）
   → 宿主声明的 `SqliteExecutionJournal.tenant_authority`（`execution_coordinator.rs:122-124`
   以 `draft.tenant_id.or(authority)` 兜底，同步执行路径因此不再恒为无主）→ 二者皆无则写 NULL。
   注入链：`RepositorySet::with_tenant_authority` → `CoreRuntime::assemble`（`runtime/assembly.rs:286-287`）
   → Local 宿主 `local_tenant_authority()`（`local/assembly.rs:87`，同时喂 REST 读作用域 `assembly.rs:210-211`）。
3. **读侧强制**：`get_scoped` SQL 为 `WHERE execution_id = ?1 AND tenant_id = ?2`
   （`execution_store.rs:637`），`list_scoped` 把 **`tenant_id = ?1` 恒置为首个条件**
   （`execution_store.rs:658/680`），不存在「忘记 AND」的分支形状；归属不符与不存在**同为 `None`**，
   对外一律 404／`AdmissionErrorKind::NotFound`，不回 403／Conflict 泄露存在性。
   端口签名同步收紧：`ExecutionAdmission::status／cancel` 增带 `tenant: &TenantId`
   （`adapter-common/src/execution_bridge.rs`），runtime 查询侧列表走 `list_scoped`、
   日志走 `get_scoped` + `list_for_execution`（`runtime/src/queries.rs`）。
4. **REST 可信租户来源**：`resolve_tenant()`（`rest/src/controllers/executions.rs:118-132`）
   只认两条——已验证会话（`AuthPort::verify → IdentityView.tenant`）优先，其次宿主权威，
   都拿不到就 **503**（不开无作用域旁路）；客户端自报的 `x-tenant` **不参与判定**，
   它仍留在 CORS allowlist 只为不破坏既有工作台预检（`rest/src/routes.rs:306-308` 就地注明）。
5. **解码 fail-closed**：`read_tenant()`（`execution_store.rs:36-60`）把空/NULL 读作无主遗留行；
   非空但不合 `TenantId` 形状（`[A-Za-z0-9_-]`、1..=64）时报 `RepositoryError::IntegrityViolation`
   （稳定码 `RECOVERY_REQUIRED`），**不得降级成「谁都能读」**。
6. **MCP 契约补齐**：`admission_tools()` 里 status/cancel 的 `id_schema` 原先**参数存在但契约未声明**，
   现补 `tenant` 属性并把工具描述改为「限定在租户作用域内」（`mcp/src/gateway.rs:417-430`）；
   描述里如实写明「缺省 local」——**不声称**它是可信隔离（见诚实边界 ③）。

### A3-3：门禁清单（行为侧逐路径 + 源码侧防旁路）

| 套件 | 用例 | 判据 |
|---|---|---|
| **新建** `storage-sqlite/tests/tenant_scope_gate.rs`（7 例） | `an_owned_row_is_invisible_to_every_other_tenant`、`every_filter_dimension_still_carries_the_tenant_clause`、`paging_window_and_total_shrink_with_the_tenant`、`a_malformed_owner_column_fails_closed`、`ownerless_rows_stay_out_of_scoped_lists_but_remain_recoverable`、`idempotency_key_namespace_currently_spans_tenants`、`control_plane_listers_are_cross_tenant_by_design` | 逐条 `ExecutionFilter` 维度（capability_id／status／workspace_id／project_id／unfinished_only）**以及全 None 过滤器**都要先证「无作用域确实命中」再断 `scoped_ids ⊆ acme_ids`、`hidden ⊆ foreign_ids`、`total` 同步收缩；`a_malformed_owner_column_fails_closed` 经 `rusqlite::Connection::open(store.database_path())` 直改列值为 `'bad tenant'`，断 `get`／`list` 报 `IntegrityViolation` 且作用域读一律不命中、`total == Some(0)` |
| **新建** `local/tests/rest_read_side_flow.rs::execution_reads_stop_at_the_tenant_boundary` | 真实 HTTP，同一库上再起一个 `globex` 权威宿主（`serve_state`） | 先证宿主权威读得到（否则拒绝是假阳性）→ 他租权威列表 `items == 0` 且 `pagination.total_count == Some(0)`、详情／日志／取消全 404 + `error_code == RESOURCE_NOT_FOUND` → `local` 会话 200／`globex` 会话 404／`globex` 会话带 `x-tenant: local` 仍 404／无会话带 `x-tenant: globex` 仍 200（头被忽略） |
| `rest/tests/api_contract_flow.rs`（6 例中新增 2 例） | `forged_tenant_header_does_not_move_the_execution`、`scoped_reads_are_unavailable_without_a_tenant_authority` | 伪造头不得移动执行行；既无会话又无宿主权威时回 503 而非放行全库 |
| `runtime/tests/durable_dispatch.rs::shared_admission_entry_returns_same_facts_across_reopen` | 库重开后 intruder 租户 status／cancel | 跨租户与不存在同为 `NotFound`，且原租户回读事实不变 |
| **新建** `runtime/tests/architecture.rs::protocol_read_paths_use_scoped_execution_ports`（禁令 13） | 扫 6 个协议／宿主 crate（rest／mcp／cli／local／server／desktop）的 `src/` | 禁 6 个 `list_by_*` 名 + 4 个无作用域调用形状；runtime 侧白名单只有 `dispatch.rs`／`execution_coordinator.rs`，并断 `allowlist_hits > 0` 防空转。之所以还要扫源码：`*_scoped` 存在 ≠ 协议层在用它——一旦有人改回 `executions.get(id)`，越权只是 SQL 少了一个条件，而所有行为用例仍然绿 |

假阳性防护（本批刻意做的两件事）：

- `twin_of()` 造一条与基准行**共享全部可过滤维度、只归属不同**的记录——若两条行的工作区／能力／状态都不一样，
  「读不到对方」可能只是因为过滤器本来就不命中；
- 禁令 13 用 `strip_comments()` 只判**调用点**不判注释措辞，并配正控断言（真实调用必须被判出、
  散文注释不得被误判）。

### 变异证据：每条门禁都临时拆掉被测约束验证「会咬人」

| 变异 | 拆掉的约束 | 报红结果 | 还原 |
|---|---|---|---|
| A | `execution_store.rs` 的 `query_executions(..., Some(tenant))` → `None`（`list_scoped` 失去作用域） | `tenant_scope_gate` **5 例 FAILED**（paging 报「总数按本租户计」、filters 报「无过滤条件时也必须只返回本租户的行」…） | `cp /tmp/es.bak` + `diff -q` 一致 |
| B | 仅删 `AND tenant_id = ?2`（A 的替换串带前引号，匹配不到跨行续写的 SQL 字面量，故单独拆 WHERE） | `an_owned_row_is_invisible_to_every_other_tenant`、`a_malformed_owner_column_fails_closed`、`idempotency_key_namespace_currently_spans_tenants` **3 例 FAILED** | 同上 |
| C | REST `if let Some(token) = bearer(headers)` → `if false { … }`（会话租户不参与判定） | local HTTP 用例 FAILED：「会话租户与归属不符时必须拒读」left 200 / right 404 | `diff -q` 一致 |
| D | `state.tenant_authority().cloned()` → `TenantId::parse("local")`（宿主权威写死） | local HTTP 用例 FAILED：「他租权威不得看到本地宿主写入的执行」left 1 / right 0 | `diff -q` 一致 |

### A3-4：业务饱和下控制路径仍可用

**新建** `runtime/tests/control_path_under_saturation.rs`（5 例，真实 SQLite + 真实 `Dispatcher`）。
B08 的 `admission_limits.rs` 只在**纯函数** `admit()` 上锁「控制请求有独立保留容量」这一判定，
判定绿灯不等于真实派发器在饱和态下还能落库一次状态回读和一次取消，因此本套件端到端跑：
`BudgetLimits { max_in_flight_business: 4, max_in_flight_per_tenant: 2, reserved_control_slots: 2,
max_queue_depth: 2, max_payload_bytes: 1024 }`（注意 `admit()` 只给 `business_headroom = 4 − 2 = 2`
的余量，额度取 2 才能**真的**形成饱和，写成「2 − 2」会让「满了」根本没发生）——
先用真实受理占满业务额度并**断言快照确实饱和**，再验：
`control_reads_and_cancel_succeed_while_business_is_saturated`（饱和态下状态／列表／单条回读全部成功
且不占业务额度）、`control_reads_do_not_consume_business_slots_under_concurrency`（`Barrier` 并发下不吞槽位）、
`running_cancel_stops_at_cancel_requested_and_does_not_claim_process_death`（运行中取消**只到**
`CANCEL_REQUESTED`，无 B09 进程树确认时不得谎称 `CANCELLED`）、`cancel_records_the_stable_before_start_code`
（执行前取消落 `REJECTED` + 稳定码）、`overloaded_admissions_leave_no_fake_accepted_rows`（被拒的过载请求
不留队列位、不伪造 `ACCEPTED`）。

### 验证表（同一次门禁运行）

| 命令 | 结果 |
|---|---|
| `bash scripts/check.sh`（六步：fmt／clippy／test／check／doc／deps + fixtures／xref／desktop-gate） | **exit=0**；`target/gate/test.exit-code` = 0 |
| `cargo test --workspace`（`target/gate/test.log`） | 155 套件 / **2110 passed / 0 failed / 1 ignored**；唯一 ignored 是既有 `modlattice-mcp/src/protocol/transport.rs` doc-test（环境门控），非本批引入 |
| 含 `--features desktop` 的 Tauri 侧单测（`target/gate/gate.log`） | 158 套件 / **2143 passed** |
| 本批新增用例是否真被计入全量门禁 | 是：`gate.log` L2418 `Running tests/tenant_scope_gate.rs` → 7 passed；L722 `execution_reads_stop_at_the_tenant_boundary ... ok`；L1524 `protocol_read_paths_use_scoped_execution_ports ... ok`；L1555 `control_path_under_saturation` 5 passed；L1415-1416 两条 rest 越权/无权威用例 ok |
| `cargo clippy --workspace --exclude modlattice-desktop --all-targets --all-features -- -D warnings` | 无 error（desktop 默认部分与 `desktop` feature 部分各自通过，Tauri 门禁状态 `EXECUTED`） |

### 诚实边界（不构成本批关闭的部分，逐条回写 RISK-LEDGER）

- **① 幂等键仍是跨租户可观察信道**：`idempotency_key` 在库层**全局唯一**，
  `find_prior → IdempotencyDecision::Reuse/Conflict` 只过**能力／主体级**授权（`capability/src/executor.rs:195-300`），
  不是租户归属级。本批用 `idempotency_key_namespace_currently_spans_tenants` **钉住现状**（不是宣称合规），
  真正的键命名空间隔离留待 B13。
- **② 只有 `executions` 被作用域化**：`projects`／`models`／`approvals` 等根表**至今没有租户列也没有租户来源**
  （kernel `ExecutionContext` 不携带 `TenantId`，`IdentityContextBuilder` 也不设租户），给它们加列只能填常量，
  属装饰性隔离，故本批刻意不做；这些表当前的唯一隔离仍是**内容目录根**（tenant／project 路径）。
- **③ MCP 侧不构成租户隔离**：`tenant` 仍来自**工具参数**（缺省 `local`，`gateway.rs:122-125/162`），
  不是会话绑定；多租户 Server 上任何持有连接的 Agent 都能传任意 `tenant`。契约描述已如实写明这一点。
- **④ Server 路径尚未闭环**：`ServerAssembly::assemble` 走 `RepositorySet::open_local()`
  **不带** `with_tenant_authority`，其同步执行记账因此落 NULL（无主行，作用域读一律不可见），
  且 Server 的 REST 逐端点接线本身仍是骨架。故 A3 的读作用域闭环目前只在 **Local 宿主 + REST 会话**上成立。
- **⑤ 防线只剩一层**：无 RLS／无分库（计划 §一 明确接受的缺口），越权隔离完全依赖应用层 SQL 条件——
  这正是本批同时上行为门禁与源码门禁的原因，也是它仍比数据库级隔离弱的原因。
- **⑥ 未做**：`VACUUM INTO` 备份恢复取证（A6）、真实多进程／多租户并发压测（本机单库串行），
  均未宣称。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-1`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文所属批次已判 **SUPERSEDED**（PG 路线作废，见计划 §五 B10 与台账），不再计入完成定义；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
