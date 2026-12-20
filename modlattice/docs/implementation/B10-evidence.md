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

## 测试汇总（真实 PG17.11，本机 Darwin）

`cargo test -p modlattice-storage-postgres --test conformance -- --test-threads=1`（连真库）：**3 passed / 0 failed**

`cargo test -p modlattice-storage-postgres --test identity_ports -- --test-threads=1`（连真库）：**8 passed / 0 failed**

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

- **剩余 24 个 Repository Port 的 PG 实现**（§343：Model／Schema／ValidationResult／Version／Baseline／
  Trace／Execution／Evidence／Backup／ContentStore／CapabilityRegistry／WorkspaceJournal／Workspace／
  Artifact／Approval／Audit／PrototypeRegistry／Provenance／Delegation／SecurityEvent ＋
  Generation／ProjectBaseline／Dispatch）——**尚未实现**；本轮已交付身份/安全端口组
  （Tenant／Credential／Principal／RoleAssignment），业务端口的 PG 版本与 SQLite conformance 同测待补。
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
