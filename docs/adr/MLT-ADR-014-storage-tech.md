# MLT-ADR-014：本地与服务端存储技术（SQLite / PostgreSQL）

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-014 |
| Title | 本地与服务端存储技术 |
| Status | ACCEPTED（服务端存储子项 DEFERRED） |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §9、MLT-ARCH-005 §6.2、MLT-IMPL-01 §4/§10.2 |
| 关联 POC | POC-03 |

## Context

产品形态同时存在本地单机（阶段 1~6 主战场）与多人服务端（阶段 7）两套部署。需在阶段 0 明确本地侧存储技术与其不可逆边界，同时**不得**提前裁决服务端存储。ARCH-015 §9.3 要求为 SQLite→PostgreSQL 迁移保留可插拔方言层。

## Decision Drivers

本地零部署自包含、崩溃一致性与可备份、资产身份（内容寻址）与 DB 选型解耦、迁移成本可控、不越权裁决阶段 7 交付（IMPL-01 §10.2）、避免过早抽象（R-009）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| 本地：SQLite 单文件 + 内容寻址目录 | 元数据入 SQLite，正文按 SHA-256 落文件 | 零部署、单文件可备份、正文天然可校验/去重 | 库级写并发有限（靠 WAL + busy_timeout） |
| 本地：嵌入式 KV / 纯文件系统 | 全部状态入文件 | 依赖更少 | ❌ 事务、CAS、Outbox、追溯查询都得自造，违背 ARCH-005 §6.2 |
| 本地：PostgreSQL（含嵌入方案） | 与服务端统一 | 方言一致 | ❌ 破坏单机零部署；阶段 0 无证据 |
| 服务端：PostgreSQL（候选） | 阶段 7 承接 | 多用户并发、集中治理 | 未验证；本轮**不实跑** |

## Decision

### B02 现行 Server 决策（实施验收未完成）

- 用户已确认同步 Repository Port＋同步 PostgreSQL 驱动＋有界连接池；采用 `postgres 0.19`、`r2d2 0.8`、`r2d2_postgres 0.18`、`postgres-native-tls 0.5`、`native-tls 0.2`，具体 patch 由 Cargo.lock 固定。TLS 必须验证证书与主机名，禁止不安全跳过。
- PostgreSQL 17 为验收基线；默认池上限 16、获取连接 2 秒、SQL statement timeout 5 秒；至少 2 个额度保留控制操作。短事务内 `SET LOCAL` 设置租户，作用域查询与 RLS 双重隔离；文件内容和 Workspace JSONL 不改由数据库作为主记录。
- B02 验证驱动连库、TLS 与池耗尽；B10 完成全部现有及新增 Port、双租户、迁移与独立空实例恢复。没有这些运行证据，服务端子项保持 DEFERRED；已选择实现路线不等于已验证选型。对象存储仍属扩展点。

### 阶段 0 历史裁决

1. **本地侧 ACCEPTED**：元数据（models/revisions/outbox/traces/executions/evidence）存 SQLite 单文件库；模型正文与产出物按 **SHA-256 内容寻址**存独立目录（两位前缀 + tmp→rename 原子落地）。二者由 ADR-004 的两阶段协议绑定，指针与正文分离保证「DB 丢失可用正文重建、正文丢失可检出」。
2. **备份/恢复**：以 `VACUUM INTO` 产出在线一致性快照，恢复后必须跑 `PRAGMA integrity_check` 并复跑 `detect_inconsistency()`（PoC 已验证「主库丢失 → 从快照重开 → 检出缺失 → 正文回填后全状态恢复」）。
3. **服务端侧 DEFERRED**：PostgreSQL 仅登记为候选，**阶段 0 不实跑、不建档为既定事实**。本 ADR 明确记录已识别的待替换点，供阶段 7 复审：`VACUUM INTO`（PG 无等价，须改为 `pg_basebackup`/逻辑备份）、`PRAGMA journal_mode/synchronous/integrity_check`（须替换为 PG 的 WAL/`checksums`/`amcheck`）、`current_revision IS ?` 的 NULL 安全比较（PG 用 `IS NOT DISTINCT FROM`）、`INSERT ... ON CONFLICT`（语义相近可保留）、`INTEGER PRIMARY KEY AUTOINCREMENT`（改 `GENERATED ... AS IDENTITY`）、`busy_timeout`（改为 PG 锁超时/重试策略）。
4. **迁移前置条件已由 PoC 满足**：仓储端口不暴露 SQL/事务对象，三个不同驱动适配器可在同一 conformance 套件下互换——即「换引擎不换领域层」已被证明可行，因此阶段 7 的方言层无需重新设计端口。
5. **不预建方言层空壳**：阶段 0 不写 PG 适配代码（避免 R-009 抽象过早与 IMPL-01 §5.1 目录完整性倾向）。

## Rationale

本地侧全部结论均有可运行证据：`poc03-repo-rusqlite/tests/backup.rs` 通过（快照→丢失→恢复→追溯链/Outbox/执行记录/Evidence 全部可用），`PRAGMA integrity_check` 为 `ok`，且内容寻址使 DB 与文件可互相校验。服务端侧缺乏任何运行证据，ARCH-000 §7 约束 8 与 ARCH-015 §4.2 要求保持 DEFERRED；把已识别差异点写清楚，正是为了让阶段 7 的决策不必重新踩坑。

## Consequences

- 阶段 1 落地形态：用户数据目录 = `repo.db` + `content/`（+ WAL 伴生文件），备份策略以「快照 + 内容目录」为最小一致单元。
- 阶段 7 启动时须新建/更新本 ADR 的服务端子项（或另立 ADR 承接并置本子项 SUPERSEDED）。
- 内容寻址目录格式属资产格式，后续变更须走兼容性与迁移治理。
- **可逆性**：本地存储技术**半可逆**（端口隔离 + 内容寻址与 DB 解耦，元数据可导出重建）；内容寻址目录布局与「指针/正文分离」为**难逆**（影响已落盘资产）。

## Risks

- SQLite 单写者在多进程真实并发下的表现未测量（PoC 只测多线程 + busy_timeout 吸收）。
- 快照与内容目录是两个独立单元，跨单元时间点的原子性未保证（需阶段 1 设计清单/校验和）。
- PG 侧差异点基于文档与已识别 API 面，未经运行验证。
- 映射 RISK-LEDGER：R-007（已缓解）、R-2（驱动选型已结论）、R-4/R-1（不涉及，继续登记）。

## Validation Evidence

- 端口：`poc/poc03-repo-port/src/lib.rs`（`BackupRepository`、`ContentStore`）、`poc/poc03-repo-port/src/content.rs`（`FsContentStore`/`MemContentStore`）
- 测试：`poc/poc03-repo-rusqlite/tests/backup.rs`（1 项）、`poc/poc03-repo-diesel/tests/conformance.rs::diesel_applies_pragmas_via_typed_options`（快照+重开）、`tests/crash.rs`（4 项，含 SIGKILL）
- 报告：`poc/reports/poc03-repository-traceability.md` §4.2/§4.3、§5.5
- commit：d1d5825

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 记录当前同步驱动预检、实际锁定版本和未验证环境；不把本地 SQLite 历史证据扩为 PostgreSQL 成功。

## Related Documents

ADR-004（Repository Adapter 与两阶段协议）、ADR-010（Traceability 与 Evidence）、ADR-012（Local 与 Server 部署结构，阶段 7）；ARCH-015 §9、ARCH-005 §6.2。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（服务端存储子项待阶段 7 复审，可能由新 ADR 承接）
