# B03 共享装配、可信身份、统一授权与原子执行事实 证据（补档索引）

> **性质**：与 B01 同样，B03 当时**没有**独立实施报告——结论登记在 `docs/adr/RISK-LEDGER.md`
> §现行实施事实（「B03 执行原子性与授权贯通已完成」），实现与用例分散在 runtime／security／repository／
> storage-sqlite 四侧。本文件是 **2026-12-21T08:41Z 在 HEAD `d905637` 上按 B12-0（计划 §十一 A1）补建的索引**：
> 逐条把计划 §五 B03 的十项实施映射到现行落点与守它的用例，并附本索引写入时的**真实复跑数字**。
> **不新增结论，不新造证据，不回写历史。**

## 范围与当前结论

- 批次目标（计划 §五 B03）：把执行事实从「可分裂、可伪造、可越权」收敛为**单一可信入口 ＋ 单次原子提交**。
- 落地提交：`361a657`。B03 的十项与后续 B04／B07／B08 的推进落在同一批文件上，
  下文对**跨界条目**明确标注「由 B08 承接落地」，不把后续批次的成果计入 B03。
- **结论**：十个面均有代码落点与被覆盖的用例，今日复跑全绿（见「今日复跑」）。
  **未闭合的部分照实登记**：跨租户隔离在 SQLite-only 收敛后只剩应用层防线，
  逐路径越权负例门禁属计划 §十一 A3；Server 生产守护循环属 A3／B12。

## 十项实施逐条落地

| # | 计划 §五 B03 实施条目 | 现行落点 | 守它的用例 |
|---|---|---|---|
| 1 | 提取 TaskFlow 通用装配为 runtime 服务集合，宿主共用同一集合装配 SQLite，不复制业务规则 | `crates/modlattice-runtime/src/assembly.rs`：`RepositorySet`（`:60`）＋ `RepositorySet::open_local(data_dir)`（`:70`）。`modlattice-server::server_assembly` 现直接走该入口（r2：存储收敛 SQLite-only 后 `ScopedRepositories`／`control()` 已删） | `crates/modlattice-runtime/tests/architecture.rs`（装配边界与依赖方向，今日复跑 **34 passed / 0 failed**）；Local／Server 各宿主集成套件 |
| 2 | 身份只能由已校验 Token 构造，请求里的 actor／roles／tenant 不构成信任 | `crates/modlattice-security/src/authentication.rs`：`VerifiedIdentity`（`:112`，字段不对外开放）＋ Token 签发／校验入口 `issue`（`:292`） | `authentication.rs` 内联 **8 例**（含 `issued_token_verifies_and_carries_trusted_roles`）；`modlattice-security` 合计 **47 passed** |
| 3 | `PermissionCheckPort` 桥接真实 `AuthorizationService` ＋ `PolicyGate`，R0／R1 仍查资源权限，外部执行不得提前绕过 R3 | `crates/modlattice-runtime/src/security_integration.rs`：组合两道闸——先 `PolicyGate` 结构约束（委托主体须带 Delegation、外部副作用与 R2/R3 须有显式授权记录），再 `AuthorizationService` 按已认证主体的角色／分配判 RBAC+ABAC（`:101–118`）。capability 不反向依赖 security | `crates/modlattice-runtime/tests/security_execution_integration.rs` **4 例**：`unauthenticated_actor_is_rejected_before_handler`、`forged_role_cannot_override_trusted_viewer_denial`、`editor_scope_does_not_leak_across_workspaces`、`expired_assignment_is_denied` |
| 4 | ApprovalRecord 绑定 principal／delegation／操作／目标／输入摘要／有效期／决定，禁止跨输入或跨操作复用；旧未绑定记录保留但不算有效批准 | `crates/modlattice-security/src/approval.rs`；迁移 `crates/modlattice-storage-sqlite/migrations/0009_identity_and_approval_binding.sql` | `approval.rs` 内联 2 例；`crates/modlattice-storage-sqlite/tests/*` 与 `B10-evidence.md` 记录的 `approval_legacy_unbound_null_roundtrip`（旧未绑定记录 `is_bound` 恒假，只有兼容读取不冒认） |
| 5 | 授权先于任何既有执行详情返回；幂等重复同时核对能力版本、输入摘要与访问范围；并发 claim 靠唯一约束 | `crates/modlattice-runtime/src/capability/execution_coordinator.rs`：`is_replay`（`:61–74`）把 capability／version／actor／correlation／status／input_digest／idempotency_key／**execution_type／parent_execution_id** 九项一起比对，不符即按冲突上浮 | `crates/modlattice-runtime/tests/idempotency_races.rs` **4 例**：`unauthorized_replay_cannot_read_prior_execution_details`（越权不得借重放读取他人执行）、`authorized_replay_reuses_without_second_side_effect`、`concurrent_same_key_side_effect_exactly_once`、`policy_gate_path_reuses_by_key_too` |
| 6 | ExecutionDraft 接真实 execution_type／parent_execution_id／租户记录，去除固定 Generation；未知持久值报完整性错误而不静默回退 | `execution_coordinator.rs:100–101`（draft → record 透传） | `crates/modlattice-storage-sqlite/tests/execution_atomicity.rs`：`unknown_persisted_execution_type_is_an_integrity_error` |
| 7 | 贯通 `expected_from`；终态／输出／Evidence 在**同一事务**内原子提交，写前 `ensure_coherent`，禁止 finalize 成功后另行 attach／record | `crates/modlattice-repository/src/execution_repository.rs`：`update_status_cas(expected_from,…)`（`:111–115`）与 `commit_finalization(update, output, evidence)`（`:122`）；SQLite 侧 `execution_store.rs:333` 单事务落全部。中间态 CAS 遇终态直接拒绝——`"终态必须使用原子提交"`（`execution_store.rs:305–310`）。一致性守卫 `CapabilityExecutionResult::ensure_coherent`（`crates/modlattice-capability/src/execution.rs:310`） | `crates/modlattice-runtime/tests/execution_atomicity.rs` **2 例**（`successful_execution_is_atomically_readable_as_execution_plus_evidence`、`replay_reuses_terminal_without_new_record`）＋ SQLite 同语义 conformance **5 例**：`evidence_failure_rolls_back_status_output_handler_and_all_evidence`、`successful_commit_survives_reopen_and_terminal_output_is_immutable`、`stale_expected_state_and_bad_output_leave_no_terminal_fact`、`concurrent_finalizers_on_distinct_connections_have_exactly_one_winner`、`unknown_persisted_execution_type_is_an_integrity_error` |
| 8 | 输出正文先入内容寻址存储、确认摘要可回读后才提交数据库；允许孤立内容，不允许「SUCCEEDED 但证据缺失」 | 原则在 `execution_store.rs:333` 的提交顺序上生效；**durable 受理侧的「判定合格后才产生持久副作用：先落不可变内容，再落 ACCEPTED 执行，最后入队」由 B08 承接落地**（`crates/modlattice-runtime/src/dispatch.rs:207–211`，`ContentDigest::of_bytes` ＋ `content.put` 先于 `executions.insert`） | `crates/modlattice-storage-sqlite/tests/execution_atomicity.rs`（Evidence 登记失败整体回滚）；`crates/modlattice-runtime/tests/durable_dispatch.rs`（B08） |
| 9 | `CapabilityExecutionResult::new` 不冒称构造期校验：文档修正 ＋ 可信路径显式调用 guard；保留 SUCCEEDED＋业务 FAILED 的合法组合但工程门禁判其不通过 | `crates/modlattice-capability/src/execution.rs:216`（「构造结果；可信调用路径必须另外调用 `ensure_coherent`」） | `execution.rs` 内联反例 `:761`、`:775`（裸结果与 error/status 不配对均 `is_err()`） |
| 10 | TenantId 归 kernel 而非数据库 adapter | `crates/modlattice-kernel/src/identity/tenant_id.rs:25`，由 `crates/modlattice-kernel/src/lib.rs:38` 公共导出（计划原文写的是 `src/tenant_id.rs`，实际落在 `identity/` 子模块——形状不同，归属一致） | `crates/modlattice-runtime/tests/architecture.rs` 依赖方向门禁；`dispatch.rs:202–204` 按 `command.tenant_id` 取用量并判受理 |

## 今日复跑（本索引写入时真实执行）

工作目录 `modlattice/`，rustc／cargo 1.99.1：

| 命令 | 实际结果 |
|---|---|
| `cargo test --locked -p modlattice-runtime --test security_execution_integration --test execution_atomicity --test idempotency_races` | **10 passed / 0 failed**（4＋2＋4，三个二进制分别 4／2／4） |
| `cargo test --locked -p modlattice-storage-sqlite --test execution_atomicity` | **5 passed / 0 failed / 0 ignored**，退出 0 |
| `cargo test --locked -p modlattice-security` | **47 passed / 0 failed**（lib 内联，含 authentication 8／approval 2／delegation 4） |

## 计划 §五 B03 验收条款的逐条状态

| 验收条款 | 状态 |
|---|---|
| 无凭据／伪造角色／越权查询／过期越域委派／过期或错输入审批 有负例 | **已满足**（上表 3／4／5 行用例） |
| 跨租户幂等碰撞只返回不泄露既有信息的 Conflict | **部分**：同租户与越权重放有负例；**跨租户键碰撞的逐路径门禁尚未成体系**，随 RLS 一并移除后属计划 §十一 A3 |
| 同键并发实际副作用恰一次 | **已满足**（`concurrent_same_key_side_effect_exactly_once`、SQLite 侧 `concurrent_finalizers_…_one_winner`） |
| 成功结果可回读 execution／摘要／Evidence；历史终态不可覆盖 | **已满足**（`…_survives_reopen_and_terminal_output_is_immutable`） |
| Evidence 登记失败、终态并发竞争有负例且整体回滚 | **已满足**（`evidence_failure_rolls_back_status_output_handler_and_all_evidence`） |
| SQLite 端相同语义 conformance | **已满足**（独立 `tests/execution_atomicity.rs` 5 例，非 Mock） |

## 诚实边界

- 本索引不声称 B03 当时做过独立门禁取证；上述数字是**今天在同一工作树上重跑**的结果，
  与 `CI-evidence.md` 记录的完整 `check.sh` 结果（全 workspace 2079 passed / 0 failed @ `d905637`）可相互对账。
- B03 只固定「提交／身份／作用域」接口；业务资产真实性由 B04／B06／B07 承接，
  三协议一致投影由 B08 承接，进程边界由 B09 承接——**不计入 B03 交付**。
- **单库跨租户隔离的逐查询路径越权负例是 B03 验收中被 PostgreSQL 裁决削掉的那一半**，
  现作为计划 §十一 A3 的独立缺口跟踪；不得因本文件其余条目全绿而宣称多租户隔离已达成。

## 相关证据

- `docs/adr/RISK-LEDGER.md` §现行实施事实（R-007「B03 原子终态／输出／Evidence」）
- `modlattice/docs/implementation/B02-evidence.md`（B03 的前置治理与双锁）
- `modlattice/docs/implementation/B08-evidence.md`（`dispatch.rs` 受理侧对本批端口的消费）
- `modlattice/docs/implementation/B10-evidence.md`（r2：SQLite-only 收敛后的批准绑定与兼容用例）

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：是 2026-12-21T08:41Z 在 HEAD `d905637` 上补建的索引，写明「不新增结论、不新造证据、不回写历史」，附的是当时的复跑数字而非运行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `d905637` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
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
