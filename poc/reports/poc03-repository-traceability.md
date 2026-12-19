---
poc: POC-03
主题: Repository & Traceability（端口+三候选适配器+共享 conformance testkit+两阶段写入/崩溃恢复）
结论状态: 已结论（本地/服务端存储的 PostgreSQL 侧子项 DEFERRED 待阶段 7）
关联规范: [MLT-ARCH-015 §9, MLT-ARCH-005 §6.2, MLT-ARCH-014 §8.1/§8.3, MLT-IMPL-01 §4, MLT-02-04 §4.1]
关联 ADR: [MLT-ADR-004, MLT-ADR-014]
crate: poc/poc03-repo-port/, poc/poc03-repo-rusqlite/, poc/poc03-repo-sqlx/, poc/poc03-repo-diesel/, poc/poc03-repo-testkit/
测试: poc/poc03-repo-*/tests/
commit: d1d5825
---

# POC-03 验证报告：Repository & Traceability

## 1. 验证目标（回指 ARCH-015 §9 / IMPL-01 §4「待 PoC」）

在不暴露 SQL/事务对象的前提下定义模型仓储端口（ARCH-005），并用**同一套 conformance 测试**驱动三个 SQLite 驱动候选（rusqlite / sqlx / diesel），产出可对比、可迁移的选型证据；同时验证 ARCH-015 §9.2 的四项必验机制：

1. 两阶段写入协议（ARCH-005 §6.2）+ 崩溃注入下的幂等恢复（R-007）；
2. 乐观并发（冲突识别率须 100%，无丢失更新）；
3. 内容哈希完整性与 DB↔文件不一致检测；
4. TraceRelationship 最小查询（Requirement→Model→Artifact）+ Execution Record + Evidence Registry + 备份/恢复。

## 2. 环境与工具链指纹（可复现前提，ARCH-015 §2.3）

- OS / arch：macOS (darwin 25.6.0) / aarch64，Apple M1，16 GiB
- rustc / cargo：1.99.1（stable，`poc/rust-toolchain.toml` 锁定），edition 2024，resolver 3
- 关键依赖实测版本（`cargo tree`）：rusqlite 0.32.1（bundled）、sqlx 0.8.6（runtime-tokio，tokio 1.54.2）、diesel 2.2.12、**libsqlite3-sys 0.30.1（三候选统一到同一份 SQLite，进程内无双副本）**、sha2 0.10、uuid 1.29.3、criterion 0.5
- 复现命令：`bash poc/scripts/check.sh`（fmt → clippy `-D warnings` → test）、`cargo bench -p poc03-repo-rusqlite --bench pragma_matrix`、`bash poc/scripts/coldbuild.sh`

## 3. 验证内容与方法

端口层 `poc03-repo-port` 只含 trait + 值对象（`ModelRepository`/`TraceRepository`/`ExecutionRepository`/`EvidenceRepository`/`BackupRepository`/`ContentStore`），**无任何 SQL、连接或事务类型出现在签名中**（ARCH-005 方言层前置条件）。

| ARCH-015 §9.2 机制 | 实现位置 | 测试 |
|---|---|---|
| 两阶段写入 T1（PREPARED + `base_revision`） | 各适配器 `prepare()` | testkit `two_phase_and_conflict` |
| 内容入不可变位置（第 3 步） | `port/content.rs`：`FsContentStore`（两位前缀目录 + tmp→rename 原子落地）、`MemContentStore` | 同上 + `inconsistency` |
| 两阶段写入 T2（CAS + COMMITTED + Outbox 同事务） | 各适配器 `commit()` | testkit `two_phase_and_conflict`、`outbox_lifecycle` |
| 崩溃注入 + 按修订 ID+摘要幂等恢复 | `recover()` 三分支；真实 SIGKILL：`src/bin/crash_prepare.rs` | `tests/crash.rs`（4 项，含 2 项真 SIGKILL） |
| 乐观并发（冲突识别率 100%） | `UPDATE ... WHERE current_revision IS ?` 影响行数 ≠1 → `ErrorCategory::Conflict` | testkit 断言 + `tests/concurrency.rs` |
| 内容哈希与完整性 | `port/hash.rs::sha256_hex`（与 POC-02 同源算法） | port 单元测试（已知向量）+ `evidence.verify` |
| DB↔文件不一致检测 | `detect_inconsistency()`（COMMITTED 但内容缺失） | testkit `inconsistency`、`tests/backup.rs` |
| TraceRelationship 最小查询 | `trace_from_requirement()`：REQ_MODEL → MODEL_ARTIFACT 两跳 | testkit `traceability` |
| Execution Record（ARCH-014 §8.1 11 态） | `ExecutionStatus` 转录，终态锁定 | testkit `execution_records` |
| Evidence Registry | `evidence` 表 + `EvidenceRepository` | testkit `evidence_registry` |
| 备份/恢复 | `BackupRepository::snapshot()`（`VACUUM INTO`）+ `PRAGMA integrity_check` | `tests/backup.rs`、diesel 快照用例 |

## 4. 结果与证据

### 4.1 测试

`cargo test --workspace` → **45 项全部通过，0 失败**；其中 **POC-03 占 13 项**：

| 目标 | 数量 | 说明 |
|---|---|---|
| `poc03-repo-port` unittest | 1 | `sha256_hex` 已知向量 + 大小写敏感 |
| `poc03-repo-rusqlite` conformance | 1 | 内存库跑 `run_conformance` 全套件 |
| `poc03-repo-rusqlite` crash | 4 | 2 项进程内模拟 + 2 项**真实 SIGKILL** |
| `poc03-repo-rusqlite` concurrency | 3 | TPS / 无丢失更新 / busy_timeout 延迟 |
| `poc03-repo-rusqlite` backup | 1 | 快照→主库丢失→恢复全状态 |
| `poc03-repo-sqlx` conformance | 1 | 同一套件（async 适配为同步端口驱动） |
| `poc03-repo-diesel` conformance | 2 | 同一套件 + PRAGMA/快照/编译期查询校验 |

**同一 `run_conformance` 在三件上全绿 = 端口契约确实可迁移**，不存在「某个适配器需要特殊语义才能通过」的情况。

关键断言（超出基本往返的部分）：
- `冲突不得改变当前指针`、`被拒绝的 PREPARED 修订必须置 FAILED`、`recover()` 后 `marked_failed == 0`（作废修订不得被复活）；
- 恢复幂等：同一悬挂修订连续两次 `recover()` → 第二次报告为全 0，Outbox 不重复；
- `PRAGMA journal_mode` 生效前置断言（避免「配了没生效」的伪证据）。

### 4.2 崩溃注入（R-007）

真实 SIGKILL（`Child::kill()`）× 2 个注入点，父进程重开 `recover()`：

| 注入点 | 内容状态 | `recover()` 结果 | 断言 |
|---|---|---|---|
| T1 之后、内容落盘之前 | 缺失 | `pending_recovery=1`，修订置 `RECOVERY_REQUIRED` | 不静默成功；二次 recover 无新增 |
| 内容落盘之后、T2 之前 | 存在 | `committed=1`，指针+COMMITTED+Outbox 一致 | 按 修订ID+内容摘要 幂等续提交 |

两种情形恢复后 `PRAGMA integrity_check` 均为 `ok`。

### 4.3 PRAGMA 矩阵与并发性能

criterion（`write_model/{journal}×{synchronous}`，单次完整两阶段写入，mean±区间）：

| journal_mode | synchronous | 单次提交 [min, mean, max] | 3s 内提交数 |
|---|---|---|---|
| WAL | OFF | [247.3, **269.2**, 292.8] µs | 23,341 |
| WAL | NORMAL | [244.4, **256.2**, 270.3] µs | 19,245 |
| WAL | FULL | [298.0, **326.9**, 364.7] µs | 14,195 |
| DELETE | OFF | [611.9, **645.9**, 692.7] µs | 7,097 |
| DELETE | NORMAL | [884.6, **944.1**, 1017.9] µs | 6,073 |
| DELETE | FULL | [887.2, **908.8**, 937.7] µs | 6,073 |
| 打开+schema 初始化（WAL/NORMAL） | — | [113.4, **115.6**, 119.6] µs | — |

- **journal_mode 是主导因子**：WAL 相对 DELETE 快 **2.4–3.7×**（且 DELETE 无并发读者）。
- **synchronous 代价在 WAL 下很小**：NORMAL→FULL 仅 +27.6%（256→327 µs），故崩溃安全无需靠牺牲吞吐换取。
- 对齐 MLT-02-04 §4.1「模型写入 P95 ≤ 1s」：单次两阶段写入 ~0.26–0.33 ms，**余量约 3000×**（相对选型证据，不写绝对 SLA 结论）。
- 并发写入：4 写者 × 25 提交 = 100 次，**~1794 TPS**，`SQLITE_BUSY` 上抛 **0**（WAL + `busy_timeout=10000`）。
- busy_timeout 因果对照（确定性用例：裸连接 `BEGIN IMMEDIATE` 占锁）：`busy_timeout=0` → **39 µs** 立即上抛 `database is locked`；`busy_timeout=300` → **328 ms** 后上抛。证明上一行的 0 上抛来自 busy_timeout **吸收**，而非争用不存在。
- 乐观并发争用：6 线程对同一 `model_id` 同一 `expected` 提交 → `committed=1 conflicts=5`，**冲突识别率 100%，无丢失更新**。

### 4.4 三候选适配器可对比矩阵

| 维度 | rusqlite 0.32.1 | sqlx 0.8.6 | diesel 2.2.12 |
|---|---|---|---|
| 同步性 | 同步（`&Connection` 即满足并发） | 异步（需 tokio；本 PoC 内 `block_on` 桥接同步端口） | 同步（需 `RefCell<SqliteConnection>` 取得 `&mut`） |
| 端口对齐成本 | 最低，直接实现 | 中：需 runtime 依赖 + 全链路 `await` | 中：`RefCell` + DSL 表达事务/CAS |
| 编译期查询校验 | 无（字符串 SQL + `params!`） | 可选（`query!` 宏需 `sqlx prepare` 离线/在线元数据，本 PoC 未启用） | **有**（`table!` + DSL，列名/`Text` vs `Nullable<Text>` 编译期失败） |
| SQL 表达力 | 原生 SQL，最贴近 ARCH-005 §6.2 协议 | 原生 SQL | DSL 为主；`VACUUM INTO`/`PRAGMA` 仍需 `batch_execute` 字符串 |
| PRAGMA 施加方式 | `busy_timeout()` + `pragma_update()`（**类型外 API**） | `SqliteConnectOptions::journal_mode()/synchronous()`（**类型化**） | 无 connect options（2.2/2.4 均无）→ `batch_execute("PRAGMA …")` |
| 迁移工具 | 无（需自带 DDL/外部迁移） | `sqlx migrate`（含校验和/离线） | `diesel migration`（最强，双向 + schema 生成） |
| 依赖传递节点数（`cargo tree -e no-dev`） | **71** | 311 | 80 |
| 冷编译耗时 / target 体积 | **9 s / 170 MiB** | 17 s / 411 MiB | 16 s / 174 MiB |
| 两阶段+崩溃恢复可实现性 | ✅ 已实现并通过 | ✅ 已实现并通过 | ✅ 已实现并通过 |
| 主要风险 | 无异步；SQLite 版本随 bundled 升级 | 依赖面最大、构建最慢；把 async runtime 拉进本地单机产品核心路径 | `establish("sqlite://…")` 需先建文件；DSL 表达 CAS 较啰嗦；`QueryableByName` derive 与 clippy 摩擦 |

## 5. 选型结论

1. **SQLite 驱动 = rusqlite（bundled）作为阶段 1 主选**：三件均能满足 ARCH-005 §6.2 全部协议要求（功能维度平手），差异集中在**工程成本**——rusqlite 依赖面最小（71 节点，sqlx 的 23%）、冷编译最快（9 s，sqlx 的 53%）、**同步**语义与「模块化单体 + 本地单机部署」的产品形态一致（不因引入 tokio 而把 async 扩散到领域端口），且 PRAGMA/事务可精细控制（两阶段协议的硬要求）。diesel 的编译期查询校验是真实收益，但 PoC 显示其对 `PRAGMA`/`VACUUM INTO` 等 SQLite 特有能力仍须回落字符串 SQL，收益不完整。
2. **保留 `poc03-repo-port` 作为永久边界**：三适配器可在同一 conformance 套件下互换，即「驱动可替换」不是纸面承诺。diesel 与 sqlx 的适配器代码作为**迁移路径证据**保留（非产品件）。
3. **PRAGMA 基线**：`journal_mode=WAL` + `synchronous=NORMAL` + `busy_timeout` 必设（并作为**初始化不变量**）。同时记录两条工程约束：① `busy_timeout` **必须先于** `journal_mode` 施加（改模式时 SQLite 不调用 busy handler）；② `journal_mode` 变更是**库级持久且有损**操作，多连接并发下发会互相触发 `SQLITE_BUSY`，故适配器应「已符合则跳过」，并由单点初始化器负责建库。
4. **执行状态口径**：统一引用 **MLT-ARCH-014 §8.1 的 11 态**（本 PoC 已按 `Accepted/Pending/Authorized/Rejected/Running/CancelRequested/Cancelled/TimedOut/NeedsRecovery/Succeeded/Failed` 转录并实现终态锁定）；ARCH-011 §7.3 的第四套口径**仅登记不并入**（RISK-LEDGER R-1）。
5. **本地/服务端存储（ADR-014）**：本轮只结论「本地 SQLite + 内容寻址文件存储」一侧；PostgreSQL 侧仅登记测量维度（端口已不暴露 SQL/事务对象、CAS 用 `IS`/NULL 安全比较、`VACUUM INTO` 为 SQLite 专有须替换），**保持 DEFERRED 待阶段 7**，不实跑 PG。

## 6. 已知限制（§14.1）

- 三适配器**未在同进程内混用**（虽 libsqlite3-sys 已统一到 0.30.1，混用时的锁语义/PRAGMA 相互影响未测量）。
- `detect_inconsistency()` 为**全表扫描 COMMITTED 修订**，未做增量/分页校验；大库下开销未测量。
- 两阶段协议在第 3 步（内容落地）与 T2 之间**存在窗口**，恢复依赖 `base_revision == current_revision` 判定；未覆盖「内容存在但摘要被篡改」的自愈路径（仅能检测）。
- Outbox 仅实现「投递标记」，未实现真实投递器/重试退避（属阶段 1 交付）。
- `trace_from_requirement` 为**两跳定长**（REQ→MODEL→ARTIFACT），未做变长图遍历/环检测。
- 崩溃注入只覆盖 SIGKILL（进程级），**未覆盖掉电/文件系统写重排/`fsync` 失败**；`synchronous=OFF` 的丢页风险仅作对照，不作产品默认。
- 迁移工具仅横向登记能力，未实跑 `sqlx migrate` / `diesel migration` 的升级回滚流程。
- 版本为本地缓存实测值（rusqlite 0.32.1 / sqlx 0.8.6 / diesel 2.2.12），**不构成冻结**（ARCH-000 §8）。

## 7. 风险映射（对应 RISK-LEDGER 编号）

- **R-007（DB↔文件不一致）**：T1/T2 + 内容摘要 + 真实 SIGKILL 双注入点 + 幂等恢复 + `integrity_check` 全通过 → **已缓解（有证据）**。
- **R-2 / IMPL-01 §4「SQLite 驱动待 PoC」**：三候选同套件对比完成，驱动选型证据齐备 → **已结论**。
- **R-1（ARCH-011 §7.3 第四套执行状态）**：本 PoC 仅采用 ARCH-014 §8.1，**未裁决**第四套；继续登记。
- **R-009（抽象过早）**：端口层只暴露值对象与 trait，未预置方言层空壳；PostgreSQL 适配仅在 ADR-014 登记维度，不写代码。
- **R-010（性能基线）**：给出相对选型数据（可复现 bench + 指纹），绝对 SLA 留 CONS-012。

## 8. ADR 更新说明

- **MLT-ADR-004**（持久化与 Repository Adapter）：驱动选型、两阶段协议、乐观并发、恢复与备份证据到位 → **ACCEPTED**。
- **MLT-ADR-014**（本地/服务端存储边界）：本地侧 ACCEPTED；PostgreSQL/服务端侧**DEFERRED**（待阶段 7），整体状态记为「ACCEPTED（服务端存储子项 DEFERRED）」。

## 9. 下一阶段进入条件 / 后续验证计划

进入条件（阶段 1 可直接沿用）：端口契约冻结为 `poc03-repo-port` 的形状；`WAL/NORMAL/busy_timeout` 作为初始化不变量；恢复流程以 `base_revision` 判定为准。

后续验证：①真实多进程（非多线程）并发建库与 `SQLITE_BUSY` 分布；②掉电/`fsync` 失败注入；③增量一致性校验（哈希清单 vs 表扫描）；④`sqlx migrate`/`diesel migration` 升级回滚实跑；⑤PostgreSQL 方言层实跑（阶段 7 触发 ADR-014 子项复审）。
