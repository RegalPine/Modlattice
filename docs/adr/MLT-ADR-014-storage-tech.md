# MLT-ADR-014：本地与服务端存储技术（SQLite / PostgreSQL）

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-014 |
| Title | 本地与服务端存储技术 |
| Status | ACCEPTED（服务端存储子项已改判为 SQLite-only，原 PostgreSQL 候选方案 SUPERSEDED） |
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

### 存储收敛决策（SQLite-only，取代原 PostgreSQL 服务端方案）

- **服务端存储改判为 SQLite-only**：Server Edition 与 Local Edition 共用 `modlattice-storage-sqlite` 的单一 `RepositorySet`（`repo.db` + `content/` + WAL 伴生）。`modlattice-server` 的 `ServerAssembly::assemble` 在 SQLite 数据目录上打开仓储集合，内嵌迁移随打开施加，全部持久端口同源于同一个 store；REST／MCP／执行 Worker 共享同一 `RepositorySet`。
- **原同步 PostgreSQL 方案作废（SUPERSEDED）**：`modlattice-storage-postgres` crate 及其 `postgres 0.19`、`r2d2 0.8`、`r2d2_postgres 0.18`、`postgres-native-tls 0.5`、`native-tls 0.2` 依赖、双池（admin 控制池 + `mlt_app` 业务池）与按租户 `SET LOCAL` + RLS 隔离模型已全部从代码、workspace 成员、依赖矩阵与治理脚本中移除。
- **隔离模型变化**：租户内容仍按 `<content_root>/<tenant>/<project>` 隔离根落本机文件，实现内容级目录隔离；数据库层按租户 RLS 的强制隔离随 PostgreSQL 方案一并移除，SQLite 单库不再提供跨租户的数据库级强制隔离。
- 对象存储仍属扩展点。如未来需要多用户服务端并发与集中治理，须另立 ADR 重新评估存储引擎，不得沿用本 ADR 已作废的 PostgreSQL 结论。

### 阶段 0 历史裁决

1. **本地侧 ACCEPTED**：元数据（models/revisions/outbox/traces/executions/evidence）存 SQLite 单文件库；模型正文与产出物按 **SHA-256 内容寻址**存独立目录（两位前缀 + tmp→rename 原子落地）。二者由 ADR-004 的两阶段协议绑定，指针与正文分离保证「DB 丢失可用正文重建、正文丢失可检出」。
2. **备份/恢复**：以 `VACUUM INTO` 产出在线一致性快照，恢复后必须跑 `PRAGMA integrity_check` 并复跑 `detect_inconsistency()`（PoC 已验证「主库丢失 → 从快照重开 → 检出缺失 → 正文回填后全状态恢复」）。
3. **服务端侧 DEFERRED**：PostgreSQL 仅登记为候选，**阶段 0 不实跑、不建档为既定事实**。本 ADR 明确记录已识别的待替换点，供阶段 7 复审：`VACUUM INTO`（PG 无等价，须改为 `pg_basebackup`/逻辑备份）、`PRAGMA journal_mode/synchronous/integrity_check`（须替换为 PG 的 WAL/`checksums`/`amcheck`）、`current_revision IS ?` 的 NULL 安全比较（PG 用 `IS NOT DISTINCT FROM`）、`INSERT ... ON CONFLICT`（语义相近可保留）、`INTEGER PRIMARY KEY AUTOINCREMENT`（改 `GENERATED ... AS IDENTITY`）、`busy_timeout`（改为 PG 锁超时/重试策略）。
4. **迁移前置条件已由 PoC 满足**：仓储端口不暴露 SQL/事务对象，三个不同驱动适配器可在同一 conformance 套件下互换——即「换引擎不换领域层」已被证明可行，因此阶段 7 的方言层无需重新设计端口。
5. **不预建方言层空壳**：阶段 0 不写 PG 适配代码（避免 R-009 抽象过早与 IMPL-01 §5.1 目录完整性倾向）。

## Rationale

本地侧全部结论均有可运行证据：`poc03-repo-rusqlite/tests/backup.rs` 通过（快照→丢失→恢复→追溯链/Outbox/执行记录/Evidence 全部可用），`PRAGMA integrity_check` 为 `ok`，且内容寻址使 DB 与文件可互相校验。服务端侧缺乏任何运行证据，ARCH-000 §7 约束 8 与 ARCH-015 §4.2 要求保持 DEFERRED；把已识别差异点写清楚，正是为了让阶段 7 的决策不必重新踩坑。

## Consequences

- 阶段 1 落地形态：用户数据目录 = `repo.db` + `content/`（+ WAL 伴生文件），备份策略以「快照 + 内容目录」为最小一致单元。**该单元已由「修订记录」扩为含平台状态目录 `.modlattice/`**：生成 Journal 主记录（JSONL）落在数据目录下的 `.modlattice/`，不在 `content/` 内，也不可由 DB 索引重算。
- 阶段 7 服务端存储经复审后**改判为 SQLite-only**（见上「存储收敛决策」）：`modlattice-storage-postgres` 及 PostgreSQL 双池 + 按租户 RLS 方案已移除，Server 与 Local 共用 `RepositorySet`。原 PG 候选差异点清单保留作历史参考。
- 内容寻址目录格式属资产格式，后续变更须走兼容性与迁移治理。
- **可逆性**：本地存储技术**半可逆**（端口隔离 + 内容寻址与 DB 解耦，元数据可导出重建）；内容寻址目录布局与「指针/正文分离」为**难逆**（影响已落盘资产）。

## Risks

- SQLite 单写者在多进程真实并发下的表现未测量（PoC 只测多线程 + busy_timeout 吸收）。
- 快照与内容目录是两个独立单元，跨单元时间点的原子性未保证（需阶段 1 设计清单/校验和）。
- 上述风险在 A6 备份恢复取证中暴露为真实缺口（见「修订记录」）：除跨单元原子性外，还包括「哪些目录属于备份范围」本身未被枚举——遗漏 `.modlattice/` 时快照侧 `integrity_check` 与 `detect_inconsistency()` 全部给出「干净」结论，而恢复后生成摘要的唯一权威记录已丢失。
- PG 侧差异点基于文档与已识别 API 面，未经运行验证。
- 映射 RISK-LEDGER：R-007（已缓解）、R-2（驱动选型已结论）、R-4/R-1（不涉及，继续登记）。

## Validation Evidence

- 端口：`poc/poc03-repo-port/src/lib.rs`（`BackupRepository`、`ContentStore`）、`poc/poc03-repo-port/src/content.rs`（`FsContentStore`/`MemContentStore`）
- 测试：`poc/poc03-repo-rusqlite/tests/backup.rs`（1 项）、`poc/poc03-repo-diesel/tests/conformance.rs::diesel_applies_pragmas_via_typed_options`（快照+重开）、`tests/crash.rs`（4 项，含 SIGKILL）
- 报告：`poc/reports/poc03-repository-traceability.md` §4.2/§4.3、§5.5
- commit：d1d5825

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 记录当前同步驱动预检、实际锁定版本和未验证环境；不把本地 SQLite 历史证据扩为 PostgreSQL 成功。

## 修订记录

### AMEND-2026-12（§十一 A6 备份恢复取证）

- **结论**：`BackupRepository::snapshot` 的备份范围由「`repo.db` + `content/`」扩为「`repo.db` + `content/` + 平台状态目录 `.modlattice/`」（实现：`modlattice/crates/modlattice-storage-sqlite/src/backup_store.rs` 的 `STATE_DIRS`）。
- **诱因**：ADR-010 §决策把「`VACUUM INTO` 快照即可连带恢复追溯与证据」当作既定事实，而 B06 §10 定的 Journal 分工是「JSONL 为主记录、`generation_records` 仅是索引」。取证发现主记录位于 `<数据目录>/.modlattice/generation-journal.jsonl`，既不在 `repo.db` 也不在 `content/`——按原范围备份的快照恢复后「索引查得到、主记录读不出」，生成摘要的唯一权威来源不可恢复。
- **验证**：`examples/taskflow/tests/golden_backup_restore.rs`——主实例退役后仅用快照恢复到空实例，逐条回读证据链坐标（47 个模型 + 19 条修订，均过 `verify_digest()`）、生成记录指向的 Journal 主记录（行数覆盖全部写入路径）、Project Baseline 冻结摘要、10 条追溯边，并以篡改内容对象作负控（报 `DIGEST_MISMATCH` 且读路径拒绝）。
- **边界**：示例侧 `EvidenceCollector` 落的 `evidence/*.json` 属交付件，不在平台备份范围内；平台侧证据表 `execution_evidence` 随 `repo.db` 一同恢复。

### AMEND-2026-12（§十一 阶段 2 · C4：Prototype 包正文入内容寻址存储）

- **结论**：Prototype 版本记录的包正文寻址由「仅 `package_ref` 指向的本地目录副本」升级为「`package_ref`（本地副本，装载热路径不变）＋ `content_ref`（`cas:<64-hex>`，指向 `content/` 里『relpath → 逐文件摘要』的 canonical 索引对象）」。逐文件正文与索引均按 SHA-256 内容寻址落 `content/`。实现：`crates/modlattice-prototype/src/services/mod.rs` 的 `PrototypeLoader::{stage_content_package, resolve_content_package, is_content_ref}`（内容接口以闭包注入，领域层不认识存储介质）；落库列 `content_ref` 见 `crates/modlattice-storage-sqlite/migrations/0016_prototype_content_ref.sql`（可空、向后兼容）；接线 `examples/taskflow/src/e2e/phase3_registry.rs`。
- **诱因**：本 ADR 阶段 0 已裁决「产出物按内容寻址存独立目录」，但 Prototype **包正文**长期只以 `prototype-packages/` 目录整体复制存在，与该口径不一致——把该目录搬走即无从复原整包，且包正文未纳入 `content/` 的备份一致单元。
- **与 C5（A6 快照/恢复）的关系**：包正文既落 `content/`，即自动落入本 ADR「快照范围＝`repo.db` + `content/` + `.modlattice/`」的一致单元（见 `backup_store.rs` 的 `copy_tree(content_dir().root(), …)`）；因此 A6 快照/恢复天然携带整包正文，无需再为包正文另立备份路径。该论断已由现场真跑取证升级为显式结论（见下条验证）：主实例退役后，恢复实例仅凭自身 `repo.db` 的 `content_ref` 行 + 恢复出的 `content/` 即可复原整包（篡改即报 `DIGEST_MISMATCH`、缺正文即报 `内容对象缺失`）。
- **验证**：`examples/taskflow/tests/golden_content_package.rs` 四例——【C4】正例把 `prototype-packages/` 整树移走后仅凭库行 `content_ref` + `content/` 复原整包（模板数 26、整包文件数 29），复原包按 Registry 登记摘要 `PrototypeLoader::load` 阶段 3 记「比对通过」；负例篡改 `content/` 里一个包正文对象一字节，复原复验摘要不符即报 `DIGEST_MISMATCH`，拒绝产出被污染的半成品包。【C5】正例走 `VACUUM INTO` 快照→恢复到事先为空的新实例→删主实例 `repo.db`/`content/`→仅凭恢复实例 `repo.db` 读回的 `content_ref` + 恢复的 `content/` 复原整包（29 文件、模板 26、按恢复行登记摘要比对通过）；负例删恢复实例 `content/` 里一个模板正文对象，复原即报 `内容对象缺失` 而 fail（与 `golden_backup_restore.rs` 同一「快照→空实例→退役主实例→仅凭恢复实例回读」口径）。
- **可逆性/边界**：`content_ref` 可空，历史行与未走 CAS 入库的登记为 `NULL`（回落 `package_ref` 本地副本），`package_ref` 语义不变；内容寻址目录格式变更仍须走兼容性与迁移治理（承本 ADR 既有约束）。

## Related Documents

ADR-004（Repository Adapter 与两阶段协议）、ADR-010（Traceability 与 Evidence）、ADR-012（Local 与 Server 部署结构，阶段 7）；ARCH-015 §9、ARCH-005 §6.2。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（本 ADR 内「存储收敛决策」已将服务端存储子项由 PostgreSQL 候选改判为 SQLite-only，原 PostgreSQL 服务端方案在本 ADR 内标记 SUPERSEDED）
