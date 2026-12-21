# B10 PostgreSQL 同步存储与双租户 Server 证据（进行中·基础已交付）

## 范围与当前结论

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

## 测试汇总（真实 PG17.11，本机 Darwin）

`cargo test -p modlattice-storage-postgres --test conformance -- --test-threads=1`（连真库）：**3 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --test identity_ports -- --test-threads=1`（连真库）：**8 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --test business_ports -- --test-threads=1`（连真库，以 `mlt_app` 走 RLS）：**20 passed / 0 failed**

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

- `tenant_lifecycle_roundtrip`：建租户、重名 `AlreadyExists`、`update_status`、`get` 回读、`list` 计数、缺身份返回 `None`。
- `credential_*`（四例）：摘要往返与按摘要命中、撤销后不再命中（二次撤销 0 行）、重复活动摘要 `AlreadyExists`、
  轮换后旧摘要失效新摘要带 `rotated_at`、缺主体触发外键 `StorageFailure`（非唯一冲突）。
- `principal_crud_and_find_by_type`：建 USER/SERVICE 主体、`get`、`find_by_type`、`update_status`、`list`。
- `role_assignment_lifecycle`：分配、重复 `AlreadyExists`、按主体/按范围列举、撤销删除 1 行后为空、二次撤销 0 行。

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
`cargo fmt`：通过。`python3 modlattice/scripts/deps-check.py`：通过（postgres 仅依赖 kernel/repository
＋ postgres 家族＋sha2；属存储层，非 CORE 反向依赖）。全工作区 `cargo build --workspace --all-targets`
在此改动后仍绿。

## 未完成范围（不得据此批次宣称 B10 出口）

- **剩余 15 个 Repository Port 的 PG 实现**（§343：Model／Version／Baseline／
  Execution／Evidence／Backup／CapabilityRegistry／
  Approval／Audit／PrototypeRegistry／Delegation／SecurityEvent ＋
  Generation／ProjectBaseline／Dispatch）——**尚未实现**；本轮已交付身份/安全端口组
  （Tenant／Credential／Principal／RoleAssignment）与业务端口组 `Project`／`Provenance`／`Trace`／`Mapping`／`WorkspaceJournal`／`Workspace`／`Artifact`／`Schema`／`ValidationResult`
  （经 `ScopedRepositories` + RLS，`business_ports` 20 例真库验证），其余业务端口的 PG 版本与 SQLite conformance 同测待补。
  （说明：全仓共 28 个 `*Repository` trait，已交付 13 → 剩余 15；`ContentStore` 为独立非 `*Repository` 端口，不计入此计数。）
- **双租户 Server 装配**（§349：`server_assembly/server_identity/server_workspace` 去掉硬编码 viewer、
  User/Service/Agent 真实身份、REST/Remote MCP/Web 同宿主）——未做；`server_two_tenant_flow.rs` 未写。
- **`pg_dump` 受控备份＋一致性快照与恢复**（§350）——未做；`backup_store.rs`／`backup_restore.rs` 未写。
- **计划 §352 单列的 `tenant_isolation.rs`／`pool_limits.rs`／`migration_recovery.rs` 独立测试文件**：
  其覆盖点已并入 `conformance.rs`，独立分文件与更多负例（迁移中断可恢复、跨租户外键复合约束）待补。
- **Linux 敌对多租户 OS 隔离**仍属 B09 的 `NOT_EXECUTED`（本机 macOS 无 bwrap）；Server 生产 worker
  后台守护循环仍属 B10/B12。

## 与计划纪律的一致性

- 未把缺环境降级为通过：无 `MODLATTICE_PG_*` 时 conformance 显式 `NOT_EXECUTED` 早退，
  全工作区默认门禁不受影响（对齐 §94）。
- 未以连接池骨架冒充完整存储：lib.rs 文档与台账明示「完整 23 Port 与双租户 Server 装配仍在推进」。
- 未凭空宣称版本组合：证据绑定本机实测 `server_version_num=170011`（PG 17.11）与本次 `Cargo.lock`。
