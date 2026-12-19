# MLT-ADR-004：模型仓库与版本存储（含 SQLite 驱动选型）

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-004 |
| Title | 模型仓库与版本存储（含 SQLite 驱动选型） |
| Status | ACCEPTED |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §9、MLT-ARCH-005 §6.2、MLT-ARCH-014 §8.1/§8.3、MLT-IMPL-01 §4、MLT-02-04 §4.1 |
| 关联 POC | POC-03 |

## Context

模型/修订/版本/基线需要一个可追溯、可崩溃恢复、可乐观并发的本地存储。IMPL-01 §4 把「SQLite 驱动选型」列为**待 PoC**；ARCH-005 §6.2 规定了「元数据事务 + 不可变内容文件」的两阶段写入协议；同时仓库需为将来 SQLite→PostgreSQL 迁移保留方言层（ARCH-015 §9.3），因此端口不得泄漏 SQL/事务对象。候选为 rusqlite、sqlx、diesel 三个 SQLite 驱动形态。

## Decision Drivers

两阶段写入协议可实现性、乐观并发冲突识别率、崩溃后幂等恢复、DB↔文件不一致可检测、依赖规模与构建成本、同步/异步与产品形态匹配、PRAGMA 可控性（WAL/synchronous/busy_timeout）、迁移工具链、驱动可替换性、不越权裁决服务端存储。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| rusqlite 0.32.1（bundled） | 同步 C 绑定，字符串 SQL | 依赖最小（71 传递节点）、冷编译 9 s / 170 MiB、PRAGMA 与事务完全可控、无 runtime 扩散 | 无编译期查询校验、无自带迁移工具 |
| sqlx 0.8.6（sqlite, tokio） | 异步驱动 + 迁移 | `SqliteConnectOptions` 类型化 PRAGMA、`sqlx migrate`、可选 `query!` 编译期校验 | 依赖 311 节点、冷编译 17 s / 411 MiB、把 tokio 拉入本地单机核心路径 |
| diesel 2.2.12（sqlite） | 类型安全 ORM DSL | `table!` + DSL 提供真实编译期字段/类型校验、`diesel migration` 最强 | 2.2/2.4 均无 connect options，`PRAGMA`/`VACUUM INTO` 仍须字符串 `batch_execute`；CAS/事务 DSL 表达啰嗦；需 `RefCell` 取得 `&mut` |
| 在端口内直接嵌入某驱动类型 | 最快落地 | — | ❌ 违反 ARCH-005，堵死迁移路径 |
| 阶段 0 即实跑 PostgreSQL 适配 | 提前证明可迁移 | — | ❌ 属阶段 7 交付，越界（IMPL-01 §10.2） |

## Decision

1. **端口优先**：`poc03-repo-port` 定义 `ModelRepository`（`prepare`/`write_content`/`commit`/`current_revision`/`revision_state`/`load_committed`/`detect_inconsistency`/`recover`/`outbox`/`mark_delivered`）、`TraceRepository`、`ExecutionRepository`、`EvidenceRepository`、`BackupRepository`、`ContentStore`。签名只出现领域 newtype 与值对象，**不出现 SQL、连接、事务句柄**。
2. **驱动选型 = rusqlite（bundled）为阶段 1 主选**；sqlx、diesel 的适配器作为**可替换性证据**保留在 `poc/`（不晋升产品链）。三件实现同一端口并通过**同一套 conformance 套件**，故替换成本已被证明有界。
3. **两阶段写入协议**（ARCH-005 §6.2）落地为：`prepare` 写 `PREPARED` 修订并记录 **`base_revision`**（准备时刻的当前指针）→ `write_content` 以内容寻址把正文原子落地（tmp→rename）→ `commit` 在**单事务**内做「仅 PREPARED 可提交」+ CAS `UPDATE models ... WHERE current_revision IS ?` + 写 Outbox。CAS 影响行数 ≠ 1 视为冲突，**回滚后立即把该修订置 `FAILED`**。
4. **乐观并发**：冲突必须映射为稳定分类 `ErrorCategory::Conflict` + L2 码 `REVISION_CONFLICT`；被拒绝的修订**不得被 `recover()` 复活**（恢复仅在 `base_revision == current_revision` 时续提交，否则作废并计入 `marked_failed`）。
5. **恢复语义**：`recover()` 三分支——内容缺失 → `RECOVERY_REQUIRED` + `pending_recovery`；`base != current` → `FAILED` + `marked_failed`；一致 → 按 修订ID+内容摘要 **幂等续提交**（重复执行不产生重复指针/重复 Outbox）。
6. **PRAGMA 基线**：`journal_mode=WAL` + `synchronous=NORMAL` + 显式 `busy_timeout` 为初始化不变量；施加顺序 **busy_timeout 先于 journal_mode**；`journal_mode` 已符合期望时**跳过下发**（变更模式为库级持久操作且不走 busy handler，并发下发会互相触发 SQLITE_BUSY）。`synchronous=OFF` 仅作对照，禁止作为产品默认。
7. **完整性**：内容摘要统一为 SHA-256 十六进制（与 POC-02 同源算法，端口层 `sha256_hex` 共用）；`detect_inconsistency()` 检出「元数据 COMMITTED 但内容缺失」；备份用 `VACUUM INTO` 在线一致性快照，恢复后跑 `PRAGMA integrity_check`。
8. **版本不冻结**：rusqlite 0.32.1 为实测版本，非冻结选型（ARCH-000 §8）。

## Rationale

功能维度三件**打平**（同一 conformance 套件全绿），差异集中在工程成本：rusqlite 依赖面 71 节点（sqlx 的 23%）、冷编译 9 s（sqlx 的 53%）、同步语义与「模块化单体 + 本地单机」形态一致，避免 async 扩散进领域端口；而两阶段协议所需的精细 PRAGMA/事务控制恰是 rusqlite 最强项。diesel 的编译期校验是真实收益，但 PoC 实测其对 SQLite 特有能力（`PRAGMA`、`VACUUM INTO`）仍需回落字符串 SQL，收益不完整；且引入手写 `table!` 与迁移工具链属阶段 1 工程决策，不构成阶段 0 必选证据。

性能证据：单次完整两阶段写入 WAL/NORMAL ≈ 256 µs、WAL/FULL ≈ 327 µs，DELETE 模式 646–944 µs（WAL 快 2.4–3.7×）；对齐 MLT-02-04 §4.1「模型写入 P95 ≤ 1s」余量约 3000×。并发 4 写者 × 25 提交达 ~1794 TPS 且 `SQLITE_BUSY` 上抛 0；确定性对照（裸连接 `BEGIN IMMEDIATE` 占锁）显示 `busy_timeout=0` → 39 µs 立即上抛、`=300` → 328 ms 后上抛，证明 0 上抛来自 busy_timeout 吸收。6 线程同期望争用 → `committed=1 conflicts=5`，**冲突识别率 100%**。真实 SIGKILL 两个注入点均可幂等恢复且 `integrity_check=ok`。

## Consequences

- 阶段 1 直接沿用 `poc03-repo-port` 的 trait 形状与状态机；适配器以 rusqlite 实现，SQL 与 PRAGMA 细节留在适配器内部。
- 方言层（SQLite→PostgreSQL）在端口不变的前提下于阶段 7 承接；`VACUUM INTO`、`IS` 运算符、`AUTOINCREMENT` 等 SQLite 专有项已登记为待替换点。
- `base_revision` 成为修订表的必备列：协议正确性依赖它，后续不得为省字段而删除。
- 三适配器与 testkit 留在 `poc/`，属可弃证据，不进入 `modlattice/`。
- **可逆性**：驱动选择**半可逆**（端口+同一 conformance 套件使替换成本有界且已验证）；两阶段写入协议与 `base_revision` 语义、修订状态机为**难逆**（影响资产落盘格式与恢复语义，变更须走迁移治理）。

## Risks

- 崩溃注入只覆盖 SIGKILL，未覆盖掉电/文件系统写重排/`fsync` 失败（`synchronous=OFF` 的丢页风险仅登记）。
- `detect_inconsistency()` 为全表扫描，大库开销未测量。
- 多进程（非多线程）并发建库与 `SQLITE_BUSY` 分布未测量。
- 同进程混用三个驱动（虽 libsqlite3-sys 已统一 0.30.1）的锁语义未验证。
- 映射 RISK-LEDGER：R-007（DB↔文件不一致，已缓解有证据）、R-2（待 PoC 选型，已结论）、R-1（执行状态第四套口径，仅登记不裁决）、R-009（抽象过早，端口不预置方言空壳）、R-010（性能基线，相对证据 + 可复现方法）。

## Validation Evidence

- 端口代码：`poc/poc03-repo-port/src/{lib.rs,hash.rs,content.rs}`
- 适配器代码：`poc/poc03-repo-rusqlite/src/lib.rs`、`poc/poc03-repo-sqlx/src/lib.rs`、`poc/poc03-repo-diesel/src/{lib.rs,schema.rs}`
- 共享套件：`poc/poc03-repo-testkit/src/lib.rs`（`two_phase_and_conflict`/`recovery`/`inconsistency`/`outbox_lifecycle`/`traceability`/`execution_records`/`evidence_registry`）
- 测试：`cargo test --workspace` → **45 项通过，0 失败**（POC-03 占 13 项：`tests/{conformance,crash,concurrency,backup}.rs` ×3 适配器 + port 单测）
- 基准：`poc/poc03-repo-rusqlite/benches/pragma_matrix.rs`（2×3 PRAGMA 矩阵 + open/init 成本）、`poc/scripts/coldbuild.sh`（冷编译/依赖体积）
- 报告：`poc/reports/poc03-repository-traceability.md`
- commit：d1d5825

## Related Documents

ADR-002（身份/错误分类）、ADR-003（被存储的模型实例与内容哈希）、ADR-010（Traceability 与 Evidence）、ADR-014（本地/服务端存储边界）；ARCH-005 §6.2、ARCH-014 §8.1/§8.3、ARCH-015 §9、IMPL-01 §4。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（服务端存储部分由 ADR-014 承接，阶段 7 复审）
