# M8 证据（§十一 A6：GP-E01～18 全量逐项证据 ＋ SQLite `VACUUM INTO` 备份恢复）

> **状态横幅（必读）**：本文件只登记计划 §十一 **A6** 的出口判据达成情况——
> ①十八份证据**齐全且逐份验证内容、上下游引用与可回读对象**；②备份**可恢复到独立空实例并验证引用**。
> M8 的其余组成（真实多进程／多租户并发、Linux bwrap 隔离、Tauri 原生窗口、Node 22 环境项、
> 远端 CI 跨平台、A7 Prototype Registry 检索接线）**本文件不宣称**，见「未达成与残余」。
> 因此「A6 已闭合」≠「M8 已达成」≠「B12 可判 VERIFIED」。

## 范围与基础

- 基础 HEAD：`c1e73b8`（§十一 A5）。
- 规范依据：`MLT-BASE-04 §13`（GP-E01～E18 名称表，及「证据必须具有项目标识、版本、执行时间和关联执行记录」）、
  ADR-014 备份口径（本批新增 **AMEND-2026-12**，见下）、ADR-010 §决策 4（追溯与证据共享同一备份单元）。
- 取证环境：macOS 26.7.3 arm64／cargo 1.99.1／node v24.13.0／@playwright/test 1.49.1；
  取证现场全部落在**仓库根** `.verify-taskflow/`（该路径在任何 cargo workspace 之外且被根 `.gitignore` 排除）。

## 交付物

| 落点 | 作用 |
|---|---|
| `examples/taskflow/src/e2e/evidence_audit.rs`（新增） | 十八份证据的门禁层：`EVIDENCE_BASELINE` 基线（18 个 ID，**不可扩容**）、逐份必填字段表、取值自洽校验、跨证据引用比对、GP-E13 产物逐个回磁盘重算摘要、`asset_coordinates` 统一取资产坐标 |
| `examples/taskflow/tests/golden_evidence_matrix.rs`（新增，4 用例） | 默认运行审计（15/18 且**判失败**）、证据坐标逐个回仓储读回、变异反证、`MODLATTICE_TASKFLOW_REAL_BUILD=1` 门控的 18/18 真跑用例 |
| `examples/taskflow/tests/golden_backup_restore.rs`（新增，2 用例） | 快照→恢复到独立空实例→逐条解析引用→主实例退役反证→篡改内容对象负控 |
| `examples/taskflow/src/e2e/phase2_modeling.rs`（修正） | `skeleton_elements` 按平台类型 `DomainModelSkeleton` 投影，空骨架 fail-closed（**修的是真实证据缺陷**） |
| `examples/taskflow/src/e2e/incremental.rs`（修正） | 同型 bug：`mapping_skeleton_elements` 原恒为 0，改走同一投影并新增 `mapping_skeleton_kinds` 分类计数 |
| `examples/taskflow/src/e2e/phase5_verification.rs`（A6-1） | 真实分支把前端四步的前提（受控 `npm install`）也纳入受控底座，安装事实以 `frontend_dependency_install` 键登记进 GP-E14/E15 |
| `crates/modlattice-storage-sqlite/src/backup_store.rs`（A6-3） | 备份范围加入平台状态目录 `STATE_DIRS = [".modlattice"]`，快照连带 Journal 主记录 |
| 仓库根 `docs/adr/MLT-ADR-014-storage-tech.md` | 追加「修订记录 AMEND-2026-12」：最小一致备份单元由「`repo.db` + `content/`」扩为含 `.modlattice/`；历史裁决正文未回写 |

## 门禁为什么拆成三层

「证据文件齐全」在 B12 复核里被判定为**无效的验收面**（占位内容也能通过）。本批把出口判据拆成三层，逐层独立咬人：

1. **逐份内容**：必填字段存在、非 null、非占位（空对象／`TODO`／全零摘要），且取值自洽——
   GP-E04 必须 `FROZEN`、GP-E12 必须 `SUCCEEDED` 且 `errors` 为空、GP-E15 必须 `VERIFIED` 且
   `verified_scope=backend-cargo-and-frontend`、GP-E16 必须 `frozen_only_after_verified=true` 并留 4 条前端摘要、
   GP-E14 的 toolchain_probe/build/test 三步退出码全 0；空数组只在 `issues`／`errors`／`integrity_issues`
   三处按语义允许（`EMPTY_ALLOWED_FIELDS`）。
2. **上下游引用**：跨证据同一事实必须相等（原型 ID／模板数／模型层／mapping_id／plan_id／
   `journal_ref`／产物数↔执行记录／execution_id／build 摘要／前端四步事实／verified_scope／
   E05↔E17 追踪边引用领域模型／E05↔E18 增量沿用同一领域模型／E02+E03↔E04 成员构成）。
   **断链双侧记账**——同一处不符同时落在两份证据上，避免「只有一侧知道链断了」。
3. **可回读对象**：GP-E13 的每个产物按 `base.join(path)` 真实读盘并用同一口径
   `ContentDigest::of_bytes` 重算摘要；证据里出现的 `*_model_id`／`*_revision_id` 坐标逐个回仓储读出对象。
   缺席（`missing`）与失败（`findings`）严格分开：**没跑出来的东西不许被算作通过**。

## 真跑取证（三份现场）

### 现场 A — 交付入口 bin 的 18/18

`MODLATTICE_TASKFLOW_REAL_BUILD=1 TASKFLOW_E2E_DATA_DIR=.verify-taskflow/a6-e2e-real cargo run -p taskflow --bin taskflow-golden-project-e2e` → **EXIT=0**（日志 `a6-real-bin.log`）

- Execution `EXEC-E2E-01a298ef-58d7-740a-8b8f-7248947fbea0`／Project `GP-TASKFLOW-01a298ef-58d7-740a-8b8f-724946cc5a75`／`2026-12-21T14:09:12Z`
- `Evidence: 18 条`、`Success: true`；`evidence/` 18 个 JSON、`repo.db`、`content/`、`.modlattice/generation-journal.jsonl`（26 行）同目录留存
- GP-E14：`cargo build` 退出码 0（51.2 s）、`cargo test --offline` 退出码 0（21.6 s）、前端四步
  （`tsc --noEmit`／`vitest run`／`vite build`／`playwright test`）退出码全 0，
  `frontend_dependency_install` 为受控 `npm install --no-audit --no-fund` 退出码 0（7.2 s）
- GP-E17：coverage 8/8＝100%（分母由真实需求资产计算）、`edges_registered` 10、`integrity_issues` 空
- GP-E18：`entities 2→3`、`mapping_skeleton_elements` 4（`BUSINESS_OBJECT` 2／`DOMAIN_EVENT` 1／`VERIFICATION_CONTRACT` 1）

### 现场 B — 审计矩阵（同一开关下的 18/18）

`MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_A6_EVIDENCE_DIR=.verify-taskflow/a6-evidence cargo test -p taskflow --test golden_evidence_matrix --test golden_backup_restore -- --test-threads=1`
→ **全部 passed / EXIT=0**（日志 `a6-real-tests.log`；落盘 `audit-real.json`、`backup-restore.json`）

- 审计结论：`齐全且通过 true`、`缺席 []`、18 份逐份 ✓；GP-E13 事实行「产物回读 26/26 可读，26/26 摘要相符」
- 仓储回读：66 个资产坐标（GP-E01 2／E02 18／E03 2／E04 2／E05～E07 各 2／E08 1／E17 28／E18 7）→ **66/66 可读**
- 未开真构建的默认运行：`missing` 恰为 `GP-E14／GP-E15／GP-E16`，`is_complete_ok() == false`，
  `evidence_count == 15`，golden 验收 `success == false`——**15/18 判失败是本批要固化的行为，不是缺陷**

### 现场 C — 备份恢复到独立空实例（`backup-site/restore/`，`real_build: true`）

| 步骤 | 事实 |
|---|---|
| 快照 | `integrity_check = ok`、快照内 `inconsistencies = 0`、`is_recoverable() == true`；快照目录含 `repo.db` + `content/` + `.modlattice/generation-journal.jsonl` |
| 恢复 | 快照复制到**事先为空**的目录（`read_dir` 断言为空后才复制），不共享 inode |
| 退役主实例 | `repo.db`／`-wal`／`-shm`／`content` 整体移入 `primary/retired/`，此后读取不可能回落原库 |
| 引用解析 | 仅用恢复实例：66 坐标全解析（47 模型 head 指向的修订 + 19 条修订，逐个过 `verify_digest()`）；生成记录 `journal_ref` 指向的 JSONL 26 行覆盖 `written_paths` 全部 26 条；`plan_hash` 与 GP-E12 `plan_id` 同值；Project Baseline `frozen_digest` 与 GP-E18 同值；10/10 追溯边按 `from_model_id → to_model_id`＋`kind` 查得；`detect_inconsistency()` 为空 |
| 独立反证 | 同一批模型坐标在退役位置新开的全空实例（`primary/blank-instance`）里逐个读不到（5 个抽样坐标） |
| 篡改负控 | 另开现场 `backup-site/tamper-negative-control/`，改写恢复实例中 GP-E05 修订的内容对象一个字节 → 巡检报出该修订 `DIGEST_MISMATCH`，且 `load_revision` 返回 Err 而非静默给出内容 |
| 恢复实例库内行数 | models 20／model_revisions 30／traces 10／generation_records 1／project_baselines 1 |

## A6-2 首轮咬出的 10 条 finding：5 条是门禁口径错，1 类是真实缺陷

先定性再改，**没有为了变绿删掉任何一条校验**。

| finding | 定性 | 处置 |
|---|---|---|
| GP-E05／E06／E07 的 `skeleton_elements` 恒为 `[]`，GP-E18 的 `mapping_skeleton_elements` 恒为 0 | **真实缺陷**：`phase2_modeling` 读 `skeleton["elements"]`／`["entities"]`，而平台 `DomainModelSkeleton` 序列化为 `businessObjects/domainEvents/dataContractFields/verificationContracts`——键名不存在，`.as_array().unwrap_or_default()` 静默给空清单，三层模型证据退化成空壳 | 新增 `skeleton_elements()` 按平台类型反序列化（`deny_unknown_fields` 使形状漂移 fail-closed），零元素直接报错；`incremental.rs` 复用同一投影。修后现场：`entities 2→3`、`mapping_skeleton_elements 4` |
| `issues`／`errors`／`integrity_issues` 为空数组被判占位 | 门禁过严：这三处的空数组恰是「无问题」的正确表达 | 引入 `EMPTY_ALLOWED_FIELDS`，并把 null 与占位分开判 |
| GP-E10 `overall: COMPATIBLE` 不匹配取值表 | 门禁猜错词表 | 改按 `phase3_prototype::compatibility_label` 的真实词表（`COMPATIBLE`／`COMPATIBLE_WITH_WARNINGS`／`INCOMPATIBLE`／`UNKNOWN`） |
| 「基线成员数 9 与需求资产数 8 不符」 | 公式错：澄清决策资产也是基线成员 | 改为 `member_count == draft_count + decision_count` |
| 「Journal 主记录文件不存在」 | 解析基准错：`GenerationRecord.journal_ref` 是**相对平台数据目录**，不在生成工程目录内 | 审计按两个候选根解析（数据目录优先），并把 `entries_total == readback_paths == 产物数`、`db_indexed` 一并校验 |

另有一处**取证方法错误**（非产品缺陷）：A6 首轮只设 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 时 phase5 因缺
`frontend/node_modules` 诚实拒绝，产出 15/18（日志 `a6-evidence-run1.log`）。修法不是放宽判定，而是把前提
纳入受控底座（A6-1），保留「装不上就拒绝 `VERIFIED`」的语义。

## 未达成与残余

- **18/18 只在 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 下成立**：默认（核心门禁）运行仍是 15/18 且判失败；
  真跑用例需要网络与 Node 工具链，未跑时打印「不产出结论」直接 return，**不记通过**。
- **证据文件不在平台备份范围内**：十八份 JSON 由示例侧 `EvidenceCollector` 落 `<数据目录>/evidence/`，
  快照只承载平台状态（`repo.db` + `content/` + `.modlattice/`）。恢复用例证明的是「引用可解析」，
  不是「证据文件也一起搬回来了」。平台侧证据表 `execution_evidence` 随 `repo.db` 恢复，但**十八份 GP 证据未入库**
  （`EvidenceRepository::register` 未被 E2E 链调用），故 REST 执行日志端点看不到这批交付证据。
- **备份恢复是「同机不同目录」**：未验证跨主机搬运、跨 SQLite 版本、跨结构版本（旧快照前滚）三类场景；
  快照依赖 `snapshot()` 内的 `wal_checkpoint(TRUNCATE)` 先行，WAL 伴生文件本身不入快照。
- **篡改负控只覆盖内容侧**：`repo.db` 页损坏由 `sqlite_recovery.rs` 的快照自洽／拒绝覆盖用例负责，本批未重复注入。
- **审计的取值词表随实现演进**：`compatibility_label`／`verified_scope`／骨架类型名等词表写在 `evidence_audit.rs` 内，
  上游改名会同时打红审计——这是刻意的耦合（漂移应当被发现，而不是被兼容掉）。
- **B 组环境阻塞项未闭合**：Linux bwrap／Tauri 原生窗口／Node 22／远端 CI 跨平台仍按「不具备条件时不得降级为通过」登记在
  `docs/adr/RISK-LEDGER.md`，本批未推进。
- **A7 未开始**：Prototype Registry 检索／获取接线与 `package_hash` 校验、`lifecycle.status` 升 `PUBLISHED` 属下一批。

## 门禁复跑（2026-12-21 真实执行，日志 `.verify-taskflow/a6-check.log`）

| 命令 | 结果 |
|---|---|
| `bash scripts/check.sh` | **CHECK_EXIT=0**：六步全绿（fixtures／xref → fmt → clippy `-D warnings` → test → check → doc → deps，desktop feature 编译／lint／单测 EXECUTED）；Python fixtures **Ran 40 tests / OK** ＋ **Ran 14 tests / OK**；日志里 **161** 行 `test result: ok`（含 desktop 门禁重跑） |
| 同次 `cargo test --workspace` 经 `scripts/evidence.py --f CI` | **2156 passed / 0 failed / 1 ignored**（`taskflow` 227 passed），`execution_id=EXEC-c1e73b8-34481-142224`，`commit_id=c1e73b8`，`worktree_digest=af52294391169818…`，已写入 `CI-evidence.md` |
| `python3 ../poc/scripts/xref-check.py` | **XREF_EXIT=0**：检查 29 个文件，四向交叉引用全部可解析、状态四处一致（仅 ADR-023／024 的 `commit_id` 待回填提示，不阻断） |
| `cargo test -p taskflow --test golden_evidence_matrix --test golden_backup_restore`（**不开**开关） | **2 passed ＋ 4 passed / 0 failed / RC=0**（1.49 s ＋ 1.17 s）——备份恢复两个用例**在默认核心门禁里也真跑**，只是面对的是 15/18 现场；真跑用例打印「不产出结论」 |
| 同文件＋`MODLATTICE_TASKFLOW_REAL_BUILD=1 --test-threads=1` | **6 passed / 0 failed / EXIT=0**（120.89 s ＋ 112.35 s，日志 `a6-real-tests.log`）：现场 B ／ 现场 C |
| `cargo run -p taskflow --bin taskflow-golden-project-e2e`（同开关） | **EXIT=0**，18/18，`Success: true`（日志 `a6-real-bin.log`）：现场 A |
| `cargo test -p taskflow --lib` | **108 passed / 0 failed** |

注：两个计数口径不混用——上面表格里的 **161 行**是对本轮日志 `test result: ok` 行直接求和
（含 desktop feature 门禁重复执行的套件，故用例总和 2189 大于 workspace 汇总），
而 **2156** 是 `scripts/evidence.py` 按 crate 汇总的 `cargo test --workspace` 口径。
对比 HEAD（A5 期）的 `CI-evidence.md`：workspace 汇总 2144 → **2156**，`taskflow` 215 → **227**
（新增矩阵 4 例＋备份恢复 2 例＋证据层内联单测）。
