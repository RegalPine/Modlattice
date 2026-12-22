# Modlattice 分阶段实现计划

> 工作执行计划文档（非冻结规范）。本文件用于编排 Modlattice 从工程实现到完整端到端验收的实施顺序、里程碑、任务分解与验收锚点。业务与技术语义以 `docs/specs/` 下的 MLT 规范、MLT-ARCH 架构细化、MLT-IMPL 工程实现为准，本计划不新增或改写规范定义，冲突时以规范为准。

## 现行完整 P0 收口进度（追加，不回写历史）

本轮保留完整 Local／Linux Server／SQLite-only 存储（阶段 7 复审：PostgreSQL 方案作废）／Web／Tauri 2／CLI／REST／Embedded 与 Remote MCP、真实生成／增量／恢复／M8 范围。原历史阶段表不作为当前产品完成证据。B01 已完成假成功止血与安全写盘负例，临时拒绝入口仍须由后续批次替换。B02 已完成：ADR 双目录唯一编号、历史分级与当前实施证据分离、完整成员依赖双锁；存储层经阶段 7 复审收敛为 **SQLite-only**（`modlattice-storage-postgres` 及双池/RLS/迁移全栈已移除，Server 装配改用 SQLite `RepositorySet`，PostgreSQL 方案作废）；Node 22／Linux 环境和原生窗口尚未获得完整运行证据。

后续顺序：B03 共享装配／可信授权／原子执行 → B04 Requirement／Revision／Baseline 与 B05 能力映射／类型全集 → B06 持久化资产与安全生成 → B07 增量／追踪／恢复 → B08 有界受理及三协议 → B09 受控 Worker → B10 存储收敛 SQLite-only（Server 装配接 `RepositorySet`，PostgreSQL 方案作废） → B11 Web／Tauri／TaskFlow 前端 → B12 全 GT／GP-E01～18／跨平台／M8。各批必须有正反测试和回读。

**批次现行状态（2026-12-21 对齐，原句「当前均未完成」已被后续交付推翻；A2～A7 逐批追写）**：

| 批次 | 状态 | 证据 |
|---|---|---|
| B01～B09 | **已交付**（B09 的 Linux 真隔离本机 `NOT_EXECUTED`，属环境而非实现缺口） | `modlattice/docs/implementation/B01-evidence.md`、`B02-evidence.md`、`B03-evidence.md`（B01／B03 为 2026-12-21 补建的汇总索引）、`B04`～`B09-evidence.md` |
| B10 | **SUPERSEDED**（整批作废，不计入完成定义）；残余转为三条可执行缺口 | `modlattice/docs/implementation/B10-evidence.md`（顶部横幅＋历史归档）；缺口见计划 r2 §十一 A3／A6——**三项已全闭合**（①② 由 A3，③ `VACUUM INTO` 备份恢复由 A6，见 `M8-evidence.md`），但 A6 另登记五项新残余（GP 证据未入 `execution_evidence` 表、同机不同目录、页损坏负控归属、词表硬耦合、默认 15/18） |
| B11 | **整批仍未完成，但 §十一 A 组列出的三项已交付**：Local 宿主端点接线／统一 `ErrorResponse`（A2）、生成工程前端接 `LocalWorker` 受控执行与 `--reuse` 摘要接 Journal（A5）、**Prototype Registry 侧包检索与获取＋权威发布升 `PUBLISHED`（A7）已落**；仍缺的是发布写侧治理端点与包正文受控内容接口（A7 残余）、§1 主流程的浏览器端到端回读与 Tauri 原生窗口（B 组） | `modlattice/docs/implementation/B11-evidence.md`（含「A7 收口」节）；前端、Journal 与 Registry 取包装载取证见 `B12-evidence.md` 追加节 |
| B12 | **未达 VERIFIED，但已不再是「未开始」**：§五 实施项 1／2／3／4／9 已闭合（3 由 A4、4 由 A6＋A7、2 的前端与 Journal 那一半由 A5），**实施项 5／6／8 中 5 与 8 的后半句已由对表后的补件闭合**（对表新暴露三处：增量后重跑原有 GT 无用例——**已由 B12-T1 承接**（门控真跑）；验收清单与「必需 job／资产缺失⇒BLOCKED」判定缺失——**已由 B12-T3 承接**（`scripts/acceptance-manifest.py`＋同名清单＋自测（现 31 例）＋`check.sh` 写 `target/gate/steps.tsv`），其残余 T3b（18 份早期证据未绑定执行身份）**已由 B12-T3b 承接**：10 份复补到只追加的 `RUN-LEDGER.md` 里真实存在的运行编号、8 份按台账编号 `B12-T3b-EX-1～EX-8` 归档豁免，清单内 `legacy-unbound` 已归零；rustdoc 断链未入门禁（T2）**已由 B12-T2 承接**（23 条断链逐条修除、无 `#[allow]` 静音，`check.sh` 第 5 步加 `RUSTDOCFLAGS="-D warnings"` 使其阻断；feature 门控文档仍属边界）），实施项 7（CI 按环境划分并真跑）属环境阻塞 | `modlattice/docs/implementation/B12-evidence.md`（逐批追加，含实施项 1～9 对表节）＋`M8-evidence.md`（A6 新建，只登记 A6 出口判据） |

当前证据索引见上表与 `docs/adr/RISK-LEDGER.md` §六／§现行实施事实。无 remote 不宣称外部 CI 已运行；编译、静态模板、测试数量与环境缺失不能替代最终验收。缓存中的交付 Spec 不作编辑。

## 1. 概述与使用方式

### 1.1 定位

本计划覆盖 **全链路端到端**，从 Implementation Foundation（IMPL-01~08）一直排到完整 TaskFlow Golden Project 验收（BASE-04），把 17-ARCH 的架构细化成果与 18-IMPL 的工程实现规范整合为可逐项跟踪的阶段化路线图。

主链贯穿始终：

`Requirement → Model → Prototype → Project`

首个也是终局的端到端验收锚点是 `MLT-BASE-04` 定义的 TaskFlow Golden Project。

### 1.2 与规范的关系

- 上游依据：`MLT-01~15`（产品与系统规范）、`MLT-BASE-01~06`（规范基线治理，已冻结）、`MLT-ARCH-000~015`（架构细化）、`MLT-IMPL-01~08`（工程实现基础阶段规范）。
- 本计划只做 **执行编排**（顺序 / 里程碑 / 任务 / 交付 / 验收映射），不定义新的领域语义。
- 每个阶段回指到具体规范章节，实施时以对应章节的验收标准为准绳。

### 1.3 阶段状态词表

沿用 `MLT-IMPL-01` §9.2，用于逐任务/逐阶段跟踪（IMPLEMENTED ≠ TESTED，TESTED ≠ VERIFIED）：

| 状态 | 含义 |
|---|---|
| NOT_STARTED | 尚未开始 |
| IN_DESIGN | 实现设计中 |
| IN_PROGRESS | 正在实现 |
| IMPLEMENTED | 已完成代码实现 |
| TESTED | 自动化测试通过 |
| VERIFIED | 验收证据完整 |
| BLOCKED | 存在阻塞 |

### 1.4 核心工程原则（源自 IMPL-01 §3）

Specification First / Domain First / Modular Monolith First（P0 用模块化单体）/ Testable by Design / Vertical Slice Delivery / Evidence-Based Implementation。不得以"文件已创建"等同"功能已完成"。

---

## 2. 路线图总览

| 阶段 | 名称 | 主要规范来源 | 核心成果 | 出口判据（摘要） | 前置 |
|---|---|---|---|---|---|
| 阶段 0 | 工程准备与技术 PoC | ARCH-015 §5~§14、IMPL-01 §4 | 关键选型 PoC 结论 + ADR 机制 | 关键选型有 PoC 依据或明确待验证状态 | BASE 冻结 |
| 阶段 1 | Implementation Foundation | IMPL-02~08、ARCH-003~006 | 可运行的模型驱动基础闭环 | IMPL-01 §11 十条完成标准 | 阶段 0 |
| 阶段 2 | 需求理解与完整模型工程 | ARCH-003~006、MLT-05、MLT-07 | Requirement Model + 完整验证体系 | 需求到模型闭环可运行、验证分层齐备 | 阶段 1 |
| 阶段 3 | Agent Runtime 与 MCP 集成 | ARCH-007、ARCH-014、MLT-06、MLT-13-04 | Agent 经统一能力访问领域服务 | Tool→应用服务映射打通、执行受控 | 阶段 2 |
| 阶段 4 | Prototype Registry 与生成引擎 | ARCH-008、ARCH-009、MLT-08 | 原型注册/选择 + 确定性生成 | 从模型基线可复现生成工程产物 | 阶段 3 |
| 阶段 5 | Project Workspace 与增量演进 | ARCH-010、MLT-09、MLT-08-05 | 工程生命周期 + 增量同步 | 变更→影响→差异→同步闭环 | 阶段 4 |
| 阶段 6 | 追踪、安全与治理 | ARCH-011、ARCH-012、MLT-11 | 全链路追踪 + 身份/授权/审计 | 端到端可追踪、权限与审计生效 | 阶段 3~5 |
| 阶段 7 | 部署形态与工作台交互 | ARCH-013、MLT-10、MLT-14-02/03 | 本地/服务端形态 + 核心工作台 | 部署验收通过、核心交互可用 | 阶段 4~6 |
| 阶段 8 | 完整 TaskFlow Golden Project | BASE-04、ARCH-015 §13 | 需求到工程真实端到端闭环 | 全链证据齐备，核心主张初步验证 | 阶段 1~7 |

> 阶段 2~7 在依赖允许范围内可部分并行，但阶段 8 的端到端验收要求前序阶段全部 VERIFIED。ARCH-007~013 各文档的「P0 / P1 实施范围」章节给出该域内的分级落地范围，实施时按该分级切分本阶段内的优先级。

---

## 3. 阶段 0：工程准备与技术 PoC

对应规范：`MLT-ARCH-015` §5 技术选型候选矩阵、§6 PoC 总体计划、§7~§12（POC-01~06）、§14 PoC 执行优先级、§15 技术风险清单；`MLT-IMPL-01` §4 技术基础方向。

目标：把 IMPL-01 §4 中标注"待 PoC / 待验证 / 架构基线候选"的技术方向（Rust SQLite 驱动及 Repository Adapter、结构化日志与 tracing、Tauri 桌面等）转化为有证据的选型结论，并建立 ADR 治理机制。

| 任务 | 说明 | 对应规范 | 交付物 | 状态 |
|---|---|---|---|---|
| P0-0.1 | 建立 ADR 机制与决策登记流程 | ARCH-015 §4 | ADR 模板 + 决策记录目录 | NOT_STARTED |
| P0-0.2 | POC-01 Domain Core 选型验证 | ARCH-015 §7 | PoC 报告 + 选型结论 | NOT_STARTED |
| P0-0.3 | POC-02 Model & Schema Runtime 验证 | ARCH-015 §8 | PoC 报告 | NOT_STARTED |
| P0-0.4 | POC-03 Repository & Traceability 验证（含 SQLite 驱动/数据访问） | ARCH-015 §9、IMPL-01 §4 | PoC 报告 | NOT_STARTED |
| P0-0.5 | POC-04 Prototype & Generation 预研 | ARCH-015 §10 | 预研结论 | NOT_STARTED |
| P0-0.6 | POC-05 Agent & MCP 预研 | ARCH-015 §11 | 预研结论 | NOT_STARTED |
| P0-0.7 | POC-06 Workspace & Execution 预研 | ARCH-015 §12 | 预研结论 | NOT_STARTED |
| P0-0.8 | 技术风险清单登记与跟踪 | ARCH-015 §15 | 风险台账 | NOT_STARTED |

出口判据：POC-01~03（Foundation 直接依赖项）已有结论；POC-04~06 至少给出明确"待验证/候选"状态与后续验证计划；未验证方案不得写成既成事实（ARCH-000 §7 约束 8）。

---

## 4. 阶段 1：Implementation Foundation

对应规范：`MLT-IMPL-01~08`（IMPL-01 为总纲，IMPL-02~08 为七个实施系列），配合 `MLT-ARCH-003`（领域内核/统一模型运行时）、`ARCH-004`（元模型/Schema/类型系统）、`ARCH-005`（模型仓库/版本/基线存储）、`ARCH-006`（应用服务/Capability Registry）。

目标：建立第一个可运行工程版本——真实领域内核 + 模型运行时 + SQLite 仓库 + 统一能力执行，并通过 TaskFlow 最小模型闭环验证。

实施顺序（源自 IMPL-08 §13 与 IMPL-01 §13）：

`Rust Workspace → Domain Kernel → Model Identity → Schema Runtime → Model Repository → Capability Executor → TaskFlow Model Closure`

### 4.1 任务分解（逐系列对应）

| 子阶段 | 内容 | 对应规范 | 交付物 | 出口 | 状态（IMPL-01 §9.2） |
|---|---|---|---|---|---|
| F1 | Cargo Workspace、工具链、Crate 结构、依赖管理、fmt/clippy/test 约定、CI 基础、架构依赖检查 | IMPL-02 | 可构建工程骨架 | Workspace 完整构建、各初始 Crate 独立编译、fmt/clippy/test 通过、CI 可重复（IMPL-01 §7.1） | TESTED — 门禁六步全绿、34 passed / 0 failed，证据见 `modlattice/docs/implementation/F1-evidence.md`（IMPL-01 §7.1 六条 + IMPL-02 §15 十二条逐条对账）；未推 VERIFIED：`.github/workflows/ci.yml` 已就位但仓库无远端、从未激活 |
| F2 | DomainError/DomainResult、AssetId/ModelId/SchemaId/ProjectId/RevisionId/VersionId/BaselineId、DomainEvent、Domain Validation Result | IMPL-03、ARCH-003 | 领域内核 | 核心身份类型语义明确、错误可分类传播、事件结构稳定、不依赖 DB/协议、可序列化可测试（IMPL-01 §7.2） | VERIFIED — 证据见 `modlattice/docs/implementation/F2-evidence.md`（`commit_id=3c4dcd7`、`execution_id=EXEC-3c4dcd7-11552-062544`、134 passed / 0 failed，kernel 103 例）；IMPL-01 §7.2 五条 + IMPL-03 §14 十一条逐条对账全通过，IMPL-03 §12 十项测试要求逐一对应到文件；ADR-017 凭该证据推进 **ACCEPTED**。**显式保留的出口内差异**：内容列的「Domain Validation Result」仅落 `ValidationId` newtype，`ValidationResult` 结构由 IMPL-05 §9.2 定义、落 F4（IMPL-01 与 IMPL-03/IMPL-05 的口径重叠，已在证据文档「已知缺口」小节登记，不静默视为已完） |
| F3 | Model Identity、Model Type/Element/Relationship/Document/Metadata/Reference/Revision Metadata | IMPL-04、ARCH-003 | 模型资产基础 | 身份稳定、名称路径不参与身份、元素身份稳定、关系引用正式元素、内容可规范化序列化（IMPL-01 §7.3） | VERIFIED — 证据见 `modlattice/docs/implementation/F3-evidence.md`（`commit_id=413f82a`、`execution_id=EXEC-413f82a-73283-085856`、**290 passed / 0 failed**，`modlattice-model` 合计 157 例 = 88 内联 + 64 集成（9 文件）+ 5 compile_fail 文档测试）；IMPL-01 §7.3 五条 + IMPL-04 §16 十三条逐条对账，计划 F3 测试清单八项（身份稳定性/元素身份/关系引用正式元素/规范化序列化确定性/Revision 不可原地改/Version→Revision 引用完整性/Baseline 成员固定/生命周期转换矩阵）逐一对应到文件，另补 `type_registry_extensibility` 9 例兑现 IMPL-04 §6 尾句「新增模型类型不改核心运行时」；架构门禁新增 `lifecycle_and_execution_vocabularies_stay_disjoint`，把「Model 六态 vs ARCH-014 执行十一态」从注释升级为断言（词表交集为空 + 双向禁引用源码扫描）。**显式保留的出口内差异**：§16 第 11 条判「部分通过」——Model ↔ Project 关联契约属 IMPL-04 §15 P1 未建（模型侧三段边集与五类关系已就位）；IMPL-04 §7.2 内容边界的语义级四类（绝对路径/UI 临时态/Agent 推理痕迹/生成器日志）留 F4 Validation Engine 带 Rule ID 表达；Version/Baseline 发布门槛仅两条（来源修订存在 + 摘要一致），发布审批与历史状态查询留 P1。三条均已在证据文档「已知缺口」登记，不静默视为已完成 |
| F4 | Meta-Model/Schema/Type/Constraint Definition、Schema Registry/Resolver、Model Parser、Type Checker、Validation Engine、Model Serializer | IMPL-05、ARCH-004 | Schema/Model Runtime | Schema 可加载解析、模型依 Schema 校验、类型/引用错误可定位、语义约束可扩展、Schema 版本可被引用（IMPL-01 §7.4） | VERIFIED — 证据见 `modlattice/docs/implementation/F4-evidence.md`（`commit_id=60c4faf`、`execution_id=EXEC-60c4faf-44702-103607`、**539 passed / 0 failed**，`modlattice-schema` 合计 250 例 = 153 内联 + 95 集成（11 文件）+ 2 compile_fail 文档测试）；IMPL-01 §7.4 六条 + IMPL-05 §16 十二条逐条对账（§16 第 10 条判部分通过），计划 §F4 交付清单 14 行逐项对应到模块与文件；ADR-018 凭该证据推进 **ACCEPTED**（新增 §Decision 6~11 六条实施后才可固定的口径），同时 `architecture.rs` 新增 `runtime_does_not_host_schema_execution_components` 与 `schema_vocabularies_stay_separate_from_model_and_execution`，把「执行组件归 schema」与「三词表隔离」从文字升级为双向门禁。**显式保留的出口内差异**：类型系统仅 §5.1 十类，ARCH-004 §5.2/§5.4/§5.6 与 MLT-04-03 的 Record/Union/Optional 均未覆盖（R-4 interim，ADR-018 §Decision 3/7）；§2.1 元模型六构造只落五个，**`Operation` 未建**（行为语义归 F6 Capability，避免造第二个能力入口）；Schema Registry 只有 `InMemorySchemaResolver`，`schemas` 表与两阶段写入归 F5；Migration 只在领域侧产新 Revision、不落库；阶段 1 不引入流式校验（ADR-003 前置未满足）。五条均已在证据文档「已知缺口」登记，不静默视为已完成 |
| F5 | ModelRepository Port、SQLite Adapter、Document Storage、Revision/Version/Baseline、Optimistic Concurrency、Content Hash、Recovery | IMPL-06、ARCH-005 | 模型仓库与版本机制 | CRUD 可用、更新产 Revision、Version 引用 Revision、Baseline 固定模型及依赖、并发冲突可检测、DB 与文件不一致可发现（IMPL-01 §7.5） | VERIFIED — 证据见 `modlattice/docs/implementation/F5-evidence.md`（`commit_id=5da6ef7`、`execution_id=EXEC-5da6ef7-58576-115318`、**616 passed / 0 failed**，其中 `modlattice-storage-sqlite` 46 例 = 17 内联 + 12 §15 主链 + 7 恢复与备份 + 10 端口一致性 conformance，**全部跑真实 SQLite 文件库、零 Mock**；`modlattice-repository` 34 内联）；IMPL-01 §7.5 六条 + IMPL-06 §17 十三条逐条对账全通过，IMPL-06 §15 十二项（含此前无真实执行体的第 12 项「接口一致性」）逐一对应到用例，计划 §F5 交付清单 11 行（十 Port / 14 张表 / 两阶段写入 / `base_revision` CAS / 回滚即置 FAILED / `recover()` 三分支 / PRAGMA 基线 / 存储布局 / `VACUUM INTO` 快照 / Migration 账本 / 结构版本与业务版本分离）逐项落到模块与测试名。**显式保留的出口内差异**：内容按 ADR-014 落**文件对象**而非 IMPL-06 §9.3 建议的库内 BLOB；`ExecutionRecord` 落 16 字段（计划文字写「十五字段」，多出 `trace_context`）；唯一索引 7 条 = §5.2 六条 + `ux_executions_idempotency`；十个 trait 分 8 个文件（Version+Baseline、Schema+ValidationResult、Execution+Evidence 同居）；§15 第 11 项的「缺失」半边必须用「正常提交后删对象」构造（`detect_inconsistency()` 照 ADR-004 §7 只判已提交修订，在途 `PREPARED` 内容缺失属 `recover()` 范畴而非损坏），第 3 分支 BaseMismatch 窗口在合法调用序列下不可复现（`prepare` 强制基线一致 + `(model_id, revision_number)` 唯一索引），用例改为直接 `UPDATE model_revisions SET base_revision` 模拟崩溃落盘现场；conformance 用例经 `#[path]` 源码级复用（禁令 6 不允许 repository→adapter 依赖），故 `cargo test -p modlattice-repository --test conformance` 显示 0 例、执行体在 adapter 侧（10 例）。七条已知缺口（多进程真实并发与掉电/`fsync`、巡检全表扫描开销、内容目录无 GC、Repository 尚无应用服务接线、Validation 规则内容归 F7、Outbox 无投递器、快照未做整库重开演练）均已在证据文档登记，不静默视为已完成 |
| F6 | Capability Definition/Registry、Input/Output Schema、Executor、ExecutionContext、ExecutionRecord、Permission Check Port、Idempotency、统一错误映射 | IMPL-07、ARCH-006 | 能力执行机制 | 能力可注册发现、入参依 Schema 校验、调用产 Execution Record、结果统一结构、错误稳定分类、适配器不能绕过统一入口（IMPL-01 §7.6） | VERIFIED — 证据见 `modlattice/docs/implementation/F6-evidence.md`（`commit_id=ec85794`、`execution_id=EXEC-ec85794-07783-134958`、**755 passed / 0 failed**，F6 新增 139 例（616→755）= `modlattice-capability` 内联 4→94 + `registry_conformance.rs` 12（§16 Registry 六项 × 内存/目录两后端共用同一批断言体）+ `cap_executor_authorization.rs` 9、`modlattice-repository` 34→37（第 11 端口 `CapabilityRegistryRepository`）、`storage-sqlite/sqlite_capability_registry.rs` 9、`runtime/{integration,contract_validation}.rs` 12+4、`execution_status_contract.rs` 2；**跨 crate 的 25 例全部 `SqliteStore::open` 真实文件库、零 Mock**（IMPL-07 §17 验收 8））；IMPL-01 §7.6 六条 + IMPL-07 §16 四组（Registry 六项 / Executor 九项含并发执行保护 / 安全五项 / 集成四项）+ §17 验收八条逐条对账，计划 §F6 交付清单 13 行（九模块 / runtime 装配三文件 / application 三服务 / 同步 trait / 十一态流水线 / 授权失败不得伪装 Handler 失败 / 十一态终态锁定 / `PermissionCheckPort`+`PolicyGate` / 幂等三策略 / 上下文不可伪造 / ExecutionRecord 落库 / 第 11 端口 / R-3 处置）逐项落到模块与测试名；ADR-016 凭该证据推进 **ACCEPTED**（声明侧无 async + 同步端口 `Send + Sync` 可跨线程移动 + 流水线同步串行；§18 第二项并发调度仍留 P1）。**显式保留的出口内差异**：§17 验收 1 判**部分通过**——`model.revision.create` 的契约/注册/发现/执行/记账五段链路已打通，但 Handler 仍是测试替身 `CountingHandler`，**真实业务 Handler 与七个应用服务用例落 F7**；契约判定依赖未冻结引擎（R-13 影响面扩大，已用 `validator=json-schema-contract` detail 与结构不回退用例缓解）；协作式取消与强制中断未落地（阶段 1 只做「未开始可取消」+ 预算前置判定 + Handler 自报超时）；`capability_definitions/registrations` 用 JSON payload 列而非第二套 Schema 表；幂等并发仅覆盖同进程 6 线程 Barrier。七条已知缺口（真实业务 Handler、异步执行、真实 RBAC+ABAC 与 Delegation 签发、Outbox 无投递器、契约历史版本差异比较、跨进程键争用、超时不可强中断）均已在证据文档登记，不静默视为已完成 |
| F7 | TaskFlow 最小模型闭环（导入→Requirement/Domain Model→加载 Schema→验证→保存→Revision→Baseline→经 Capability 调用→输出执行记录） | IMPL-08 | TaskFlow Golden Project + 执行报告 | GP-01~GP-10 全部执行并出报告、未通过项/待 PoC 项明确记录（IMPL-08 §11.3/§14） | VERIFIED — 证据见 `modlattice/docs/implementation/F7-evidence.md`（`commit_id=b99378a`、`execution_id=EXEC-b99378a-68707-153426`、**808 passed / 0 failed**，755→808 净增 53 = `taskflow` 52（28 内联 + 14 GP + 10 差分）+ `modlattice-model` 保留键回归护栏 1；`bash scripts/check.sh` 六项全绿且 `cargo doc --workspace --no-deps` 零告警）与 `modlattice/docs/implementation/GOLDEN-PROJECT-REPORT.md`（§11.4 要求的已执行场景、BASE-04 未覆盖完整案例项、延期项、未通过项、待 PoC 项五段齐备）；**真实运行证据** = `cargo run -p taskflow --bin taskflow-golden-project <dir>` **退出码 0**（`_raw/f7-golden-run.log` 126 行：13 次能力调度、13 条 Execution Record 逐字段回读、28 条 Evidence 落库、§10 五类证据覆盖 **5/5**、§11.3 场景对照 **14 条全 PASS**）——即计划要求的「非仅测试断言」；IMPL-08 §14 十二条逐条对账全通过，§11.3 GP-01~GP-10 十条逐条有断言并另加三条边界补强（GP-02b NotFound 不塌缩成空视图、GP-03b 一个项目承载多任务即 BASE-04 REQ-018、GP-09b 同键不同输入不静默复用）与一条六段主链完整性；计划 §F7 交付清单逐项落到模块与测试名（两 Schema 契约、七条领域规则带 Rule ID+Severity+Version、七个应用服务用例、十项能力注册、`expected_revision` 并发冲突、五类 Evidence 八字段、`main.rs` 可执行入口），并把三条纪律升级为门禁：`deps-check.py` 反向断言任何核心 crate 不得依赖 `taskflow`（IMPL-08 §505）、`taskflow` 必须在 workspace members 内（防测试与门禁脱钩）、「领域规则不能仅靠 JSON Schema 表达」由 `tests/domain_rules_beyond_schema.rs` 10 例出差分证据（含反空转对照，防差分本身空转）。**显式保留的出口内差异**：MLT-IMPL-01 §7.7「首期范围」第 2 项（创建 Requirement Model）与第 8 项（创建 Baseline）**未被 Golden Project 场景触达** —— 本行交付内容一栏写了该闭环，但计划 F7 段原文以 IMPL-08 为出口依据（「出口 = M1：IMPL-08 §14 十二条」）并明令「领域对象仅 Project + Task」，二者构成口径差；按事实记为**缺口**而非通过（Baseline 的可用性由 F3 领域层与 F5 `sqlite_repository.rs::baseline_freezes_member_revisions` 承载，不在示例闭环内），已登记 **R-16** 供 M1 评审裁决是否补进阶段 1 或正式移交阶段 2。**M1 评审已裁决（2026-12-19）：正式移交阶段 2** —— 走变更治理回写 MLT-IMPL-01（§7.7 第 2、8 两条标注为阶段 2 承接 + 新增 §14 变更记录 CH-001，版本 1.0→1.1，类型 Compatible），IMPL-08 文本未改（仅回指其 §16 L567 既有口径），承接项已列入本文 §5 阶段 2 任务表 P2-8；Baseline **机制**仍按 §11 第 6 项属阶段 1 已交付内容（F3 领域层 + F5 `sqlite_repository.rs::baseline_freezes_member_revisions` 持有证据），裁决只是不再把「示例内的 Baseline 场景」计为阶段 1 缺项，因此 §11 第 10 条的条件已消解、改为通过（对账表同步于 `F7-evidence.md`）。另有五项端口/口径缺口（`ReferenceResolver` 无法表达解析器自身故障、跨 Workspace 一问不参与判定、幂等冲突复用 `REVISION_CONFLICT` 稳定码、§3.3-5 归档项目仅能在差分夹具合成、缺 `taskflow.project.update` 能力）与 BASE-04 未覆盖案例项、`Doc-tests taskflow` 0 例均写入报告 §3~§7 与本行证据文档，不静默视为已完成 |

### 4.1.1 状态列填写规则

- 取值只能是 `MLT-IMPL-01` §9.2 七态：`NOT_STARTED` / `IN_DESIGN` / `IN_PROGRESS` / `IMPLEMENTED` / `TESTED` / `VERIFIED` / `BLOCKED`。
- 铁律（IMPL-01 §9.2）：`IMPLEMENTED` 不等于 `TESTED`，`TESTED` 不自动等于 `VERIFIED`；**文件已创建 ≠ 功能完成**，未拿到可重复测试证据前不得推过 `IMPLEMENTED`。
- 推进到 `TESTED`/`VERIFIED` 时，状单元格后必须附对应子阶段的证据文档路径：`modlattice/docs/implementation/F{n}-evidence.md`（字段对齐 IMPL-01 §8.3）。
- 本列由阶段 1 交付过程逐子阶段回写，不批量预填。
- 出口项全通过但交付内容存在已登记的口径差异时，允许推 `VERIFIED`，但必须在状态单元格内写出差异本身与登记位置，不得只写全绿（参 F2）。

### 4.2 F7 关键点

- 首期领域对象仅 Project + Task（IMPL-08 §3），验证主链 `Model Definition → Schema Resolution → Model Validation → Repository Persistence → Capability Execution → Evidence Recording`。
- 明确不纳入范围（IMPL-08 §2.2）：完整前端、完整 Agent Runtime、MCP 产品化、Prototype Registry、代码生成器、多租户服务端、分布式调度、生产级权限控制台。不得为凑闭环提前引入。
- 执行状态机统一引用 `MLT-ARCH-014` §8.1（11 态），不自造枚举（见 §11）。

### 4.3 阶段出口

直接采用 `MLT-IMPL-01` §11 十条完成标准与 `MLT-IMPL-08` §14 十二条验收标准，二者一致，均要求依据实际构建日志、测试报告和执行证据验收，不接受仅凭设计文档宣布完成。

---

## 5. 阶段 2：需求理解与完整模型工程

对应规范：`MLT-ARCH-003~006` 深化、`MLT-05-01~07`（需求采集/识别/原子化/属性/歧义/澄清/优先级/到模型映射）、`MLT-07-01~05`（验证体系/结构/语义/转换映射/报告与质量门禁）、`MLT-04`（统一模型体系）。

目标：把 Foundation 的最小模型基础扩展为完整的模型工程能力与需求到模型链路。

| 任务 | 内容 | 对应规范 | 交付物 |
|---|---|---|---|
| P2-1 | Requirement Model 扩展与需求属性/条件/验收标准建模 | MLT-05-03、MLT-04-02 | 需求模型类型与 Schema |
| P2-2 | 需求采集与文档解析、识别/原子化/分类 | MLT-05-01、MLT-05-02 | 需求导入流水线 |
| P2-3 | 需求歧义/冲突/完整性分析与人机澄清决策 | MLT-05-04、MLT-05-05、MLT-02-05 | 澄清与确认闭环 |
| P2-4 | 需求到模型映射与建模准备 | MLT-05-07、ARCH-006 §9 | 映射能力 |
| P2-5 | 完整 Model Engineering 与五层模型体系 | MLT-04 系列、ARCH-003 | 模型工程服务 |
| P2-6 | Model Mapping 基础能力 | MLT-07-04、ARCH-006 | 映射/派生机制 |
| P2-7 | 语义验证与一致性检查体系完善、验证报告与质量门禁 | MLT-07-03、MLT-07-05、ARCH-004 | 验证报告与门禁 |
| P2-8 | **自阶段 1 移交**：TaskFlow 示例内注册 `taskflow.requirement` 类型并跑通 Requirement Model 创建用例；补 Baseline 的端到端场景（含新增 GP 断言与验收表重跑） | IMPL-01 §7.7 第 2、8 条（经 §14 CH-001 回写）、IMPL-08 §16 L567 | 阶段 1 F7 出口对账暴露的口径差处置件 |

依赖：阶段 1（Schema/Model Runtime、Repository、Capability 执行入口）。出口：需求到模型闭环可运行，验证分层（Syntax/Structural/Semantic/Reference）齐备且能产出结构化 ValidationResult。

---

## 6. 阶段 3：Agent Runtime 与 MCP 集成

对应规范：`MLT-ARCH-007` §2~§14（Agent Runtime、Session/Task Context、执行工作流、MCP Gateway、Tools/Resources/Prompts、安全约束、执行治理、本地/远程部署、可观测性）、`ARCH-014`（统一 API/CLI/MCP 适配）、`MLT-06-01~06`、`MLT-13-04`。

目标：Agent 通过标准化 MCP 能力接口受控访问统一应用服务，不绕过领域内核。

| 任务 | 内容 | 对应规范 | 交付物 |
|---|---|---|---|
| P3-1 | Agent Runtime 职责与会话/任务上下文 | ARCH-007 §3~§4、MLT-06-04 | Agent Runtime 骨架 |
| P3-2 | Agent 执行工作流与任务规划编排 | ARCH-007 §5、MLT-06-02 | 工作流编排 |
| P3-3 | MCP Gateway 与 Tool/Resource/Prompt 到应用服务映射 | ARCH-007 §6~§8、ARCH-014、MLT-06-03、MLT-14-04 | MCP Server 接入 |
| P3-4 | Agent 权限、授权与委派安全执行 | ARCH-007 §9~§10、MLT-06-05、ARCH-012 §7 | 受控执行通道 |
| P3-5 | Agent 评估、可观测性与执行诊断 | ARCH-007 §12、MLT-06-06、ARCH-011 §7 | 执行诊断与记录 |

依赖：阶段 2（统一能力服务与完整模型）。出口：Tool→领域应用服务存在清晰映射（ARCH-000 §9），Agent 只能经受控能力访问领域服务，MCP Server 不实现独立领域逻辑（ARCH-000 §2.3）。落地范围按 ARCH-007 §13 的 P0/P1 切分。

---

## 7. 阶段 4：Prototype Registry 与工程生成引擎

对应规范：`MLT-ARCH-008` §4~§15（Prototype 资产模型/分类/Registry/发现选择/Runtime/契约兼容性/依赖/验证/与 Generator 协作/本地远程存储）、`ARCH-009` §4~§15（Generation 输入契约、Prototype Mapping、Generation Planner、Generation Engine、文件生成与冲突、增量生成、Generation Traceability、可复现生成）、`MLT-08-01~05`。

目标：建立正式 Prototype 驱动的确定性工程生成能力。

| 任务 | 内容 | 对应规范 | 交付物 |
|---|---|---|---|
| P4-1 | Prototype 资产模型与分类体系 | ARCH-008 §4~§5、MLT-08-01 | 原型资产模型 |
| P4-2 | Prototype Registry 与发现/选择 | ARCH-008 §6~§7 | 注册与选择机制 |
| P4-3 | Prototype Manifest 与技术配置 | ARCH-008 §9、MLT-08-02 | Manifest 规范实现 |
| P4-4 | Prototype Mapping 架构 | ARCH-009 §5、MLT-08-03 | 模型→工程结构映射 |
| P4-5 | Generation Planner 与 Generation Engine | ARCH-009 §6~§7、MLT-08-04 | 生成计划与执行引擎 |
| P4-6 | 确定性/可复现生成与 Generation Traceability | ARCH-009 §10~§11、MLT-08-05 | 可复现生成记录 |
| P4-7 | 文件生成与冲突管理 | ARCH-009 §8 | 冲突处理 |

依赖：阶段 3（Agent 协调与能力入口）。出口：相同模型基线 + Prototype 版本 + 生成配置 + 工具链版本产生可解释、可复现结果（ARCH-000 §2.5），生成过程可追踪非黑盒（ARCH-000 §7 约束 6）。落地范围按 ARCH-008 §14 / ARCH-009 §13 的 P0/P1 切分。

---

## 8. 阶段 5：Project Workspace 与增量演进

对应规范：`MLT-ARCH-010` §4~§15（Project 生命周期、Workspace 管理、Artifact Registry、Snapshot 与状态检测、工程变化识别、增量同步、冲突处理、Workspace Runtime、恢复与一致性）、`MLT-09-01~05`、`MLT-08-05`。

目标：让工程生成从一次性输出演进为支持模型变更、影响分析、差异识别、冲突处理与增量同步的持续演进。

| 任务 | 内容 | 对应规范 | 交付物 |
|---|---|---|---|
| P5-1 | Project Instance 生命周期与状态 | ARCH-010 §4、MLT-09-01/02 | 工程生命周期管理 |
| P5-2 | Workspace 管理与 Artifact Registry | ARCH-010 §5~§6 | Workspace 运行时 |
| P5-3 | Snapshot、状态检测与工程变化识别 | ARCH-010 §7~§8 | 变化识别机制 |
| P5-4 | 增量同步架构与冲突处理 | ARCH-010 §9~§10、MLT-09-04 | 增量同步 |
| P5-5 | 模型变更与工程影响分析 | MLT-09-03、ARCH-011 §11 | 影响分析 |
| P5-6 | 恢复与一致性、与工程生命周期集成 | ARCH-010 §12~§13、MLT-09-05 | 一致性保障 |

依赖：阶段 4（生成引擎）。注意 `NEEDS_RECOVERY` 在 ARCH-010 是 Workspace 状态、在 ARCH-014 是 Execution 状态，属不同对象，勿混用。落地范围按 ARCH-010 §15 的 P0/P1 切分。

---

## 9. 阶段 6：追踪、安全与治理

对应规范：`MLT-ARCH-011`（追踪对象模型、Trace Relationship、端到端追踪、Execution Association、Provenance、Evidence Registry、Trace Query、Impact/Coverage Analysis）、`ARCH-012`（主体身份、认证、Authorization、Agent 委托、MCP 安全、风险分级与审批、数据保护、审计）、`MLT-11-01~05`。

目标：补齐工程运行保障，实现需求→模型→原型→生成记录→工程资产的全链路可追踪与安全治理。

| 任务 | 内容 | 对应规范 | 交付物 |
|---|---|---|---|
| P6-1 | 追踪对象模型与 Trace Relationship | ARCH-011 §4~§5 | 追踪数据模型 |
| P6-2 | 端到端追踪与 Provenance 模型 | ARCH-011 §6、§8 | 全链路追踪 |
| P6-3 | Evidence Registry 与执行关联模型 | ARCH-011 §7、§9 | 证据登记 |
| P6-4 | Trace Query / Impact / Coverage Analysis | ARCH-011 §10~§12 | 查询与分析 |
| P6-5 | 身份、认证与访问控制 | ARCH-012 §4~§6、MLT-11-02 | 认证与授权 |
| P6-6 | Agent 委托、MCP 安全与风险分级审批 | ARCH-012 §7~§9、MLT-11-03/04 | 委派与审批 |
| P6-7 | 数据保护、审计与合规 | ARCH-012 §12~§13、MLT-11-05 | 审计与保护 |

依赖：阶段 3~5（执行、生成、Workspace 已产生可追踪对象）。

> 待裁决：`MLT-ARCH-011` §7.3 存在第四套 Execution 状态定义（含 ARCH-014 未定义的 PARTIAL / RECOVERING / RECOVERED），且 ARCH-011 是 CONS-006 主归属并定义父子执行关系（§7.4）。是否并入统一态待裁决（此前评估倾向仅将 PARTIAL 提为正式态），裁决前不得据 ARCH-011 另立执行状态机。详见 §12。

---

## 10. 阶段 7：部署形态与工作台交互

对应规范：`MLT-ARCH-013`（Local Edition / Server Edition 部署拓扑、共享核心与部署差异、数据与资产存储、Workspace 隔离、Agent 与 MCP 部署、生成执行架构、身份安全部署、配置可观测运维）、`MLT-10-01~05`（信息架构/核心工作区/模型编辑器/Agent 协作界面/设计系统）、`MLT-14-02/03`（领域 API/资产访问/CLI 命令体系）。

目标：交付本地版与服务端版两种运行形态，以及支撑人机协作的核心工作台。

| 任务 | 内容 | 对应规范 | 交付物 | 状态 |
|---|---|---|---|---|
| P7-1 | Local Edition 部署架构 | ARCH-013 §4、MLT-13 | 可独立运行的本地版 | NOT_STARTED（ADR-015 ACCEPTED 已确定进程隔离方案，待 7.4 实施） |
| P7-2 | Server Edition 部署架构（存储收敛 SQLite-only，PostgreSQL 候选作废） | ARCH-013 §5、ARCH-000 §8 | 服务端形态 | Server 装配已改用 SQLite `RepositorySet`；PostgreSQL 方案作废（阶段 7 复审） |
| P7-3 | 统一 API 与 CLI 适配层 | ARCH-014、MLT-14-02/03 | API/CLI 入口 | IN_PROGRESS — ADR-013 ACCEPTED（9 条冻结决策）；`modlattice-adapter-common` 23 测试通过（错误码映射/统一响应/身份上下文/请求结果模型）；`modlattice-cli` 11 测试通过（11 命令组 + 三格式输出 + 14 退出码） |
| P7-4 | 信息架构与核心工作区 | MLT-10-01/02 | 工作台主框架 | NOT_STARTED（Desktop 框架 PoC 待执行） |
| P7-5 | 模型编辑器与可视化交互 | MLT-10-03 | 模型编辑能力 | NOT_STARTED |
| P7-6 | Agent 协作界面与任务交互 | MLT-10-04 | 任务交互 | NOT_STARTED |
| P7-7 | 设计系统与可访问性 | MLT-10-05 | 设计系统 | NOT_STARTED |

依赖：阶段 4~6（生成、Workspace、追踪/安全）。本地独立运行与服务端协作空间是硬性约束（ARCH-000 §7 约束 9）。落地范围按 ARCH-013 §13 的 P0/P1 切分，部署验收按 ARCH-013 §14。

---

## 11. 阶段 8：完整 TaskFlow Golden Project 端到端验收

对应规范：`MLT-BASE-04`（端到端 Golden Project 基线案例）、`MLT-ARCH-015` §13（Golden Project 端到端验证）。

目标：以真实 TaskFlow 工程贯通全链路，形成核心产品主张的初步工程验证。

| 场景 | 内容 | 对应阶段 | 证据要求 |
|---|---|---|---|
| E2E-1 | 需求导入与理解 | 阶段 2 | Requirement Model + 解析记录 |
| E2E-2 | Agent 驱动建模 | 阶段 3 | 执行记录 + Tool 调用链 |
| E2E-3 | 模型验证（结构/语义/引用） | 阶段 1~2 | ValidationResult 绑定 Revision |
| E2E-4 | Prototype 选择与绑定 | 阶段 4 | Prototype 版本引用 |
| E2E-5 | 工程生成 | 阶段 4 | Generation 记录 + 可复现指纹 |
| E2E-6 | 构建与测试 | 阶段 5~7 | 构建日志 + 测试结果 |
| E2E-7 | 增量演进（变更→影响→同步） | 阶段 5 | 影响分析与同步证据 |
| E2E-8 | 全链路追踪与交付验收 | 阶段 6~7 | 端到端 Traceability 报告 |

出口判据：只有当 TaskFlow 能通过"需求导入 → Agent 建模 → 模型验证 → Prototype 选择 → 工程生成 → 构建 → 测试"形成真实闭环（ARCH-000 §10），才能认定核心产品主张得到初步工程验证。Foundation 阶段（阶段 1 F7）仅覆盖需求到模型的基础闭环，本阶段补全原型/生成/交付部分并分别留存证据。

---

## 12. 跨阶段治理

### 12.1 规范追踪关系（IMPL-01 §9.1）

每个重要实现模块必须关联：MLT 领域规范 / MLT-ARCH 架构规范 / 对应 ADR / 测试用例 / 实现状态。建议以 BASE-03 的 API-MCP 映射矩阵和 CAP 编号作为能力登记入口。

### 12.2 测试分层（IMPL-01 §8.1）

| 层级 | 目标 |
|---|---|
| Unit Test | 领域规则和算法 |
| Component Test | 单个模块行为 |
| Integration Test | 模块协作和存储 |
| Contract Test | Schema 与 Capability 契约 |
| Architecture Test | 模块依赖和边界 |
| Golden Project Test | 端到端行为 |

### 12.3 统一契约引用

- 执行状态机唯一权威：`MLT-ARCH-014` §8.1（11 态：ACCEPTED / PENDING / AUTHORIZED / REJECTED / RUNNING / CANCEL_REQUESTED / CANCELLED / TIMED_OUT / NEEDS_RECOVERY / SUCCEEDED / FAILED）。各阶段不得另立执行状态枚举。
- 错误模型两层：L1 语义分类权威 = `MLT-14-01` §9.3（11 类）；L2 稳定错误码基线 = `MLT-ARCH-014` §8.3。

### 12.4 变更治理（IMPL-01 §9.3）

实现中发现架构问题：记录问题 → 分析受影响规范 → 判断是否新增/更新 ADR → 评估资产与接口兼容性 → 决策后再调整实现 → 同步更新追踪关系与测试。禁止通过代码悄悄改变已冻结语义。

### 12.5 质量门禁（IMPL-01 §8.2）

合入主分支至少满足：可编译 / 格式检查通过 / 静态检查通过 / 对应自动化测试通过 / 关键领域规则有测试覆盖 / 无未批准的依赖边界破坏。测试证据须关联 commit_id / crate / test_suite / execution_id / test_status / timestamp / 失败详情。

---

## 13. 里程碑与依赖序列

### 13.1 阶段依赖（源自 ARCH-000 §5 与 §10 阶段出口顺序）

```text
ARCH Baseline (阶段 0)
      |
      v
Repository / Domain Kernel / Model Runtime / Capability Services  (阶段 1)
      |
      v
Requirement & Full Model Engineering  (阶段 2)
      |
      v
Agent & MCP  (阶段 3)
      |
      v
Prototype Runtime & Generator  (阶段 4)
      |
      v
Project Workspace & Incremental Sync  (阶段 5)
      |
      +--> Traceability & Security & Governance  (阶段 6, 依赖 3~5)
      |
      +--> Deployment Editions & Workbench  (阶段 7, 依赖 4~6)
      |
      v
Golden Project Verification  (阶段 8, 端到端)
```

`ARCH-000` §5 的文档级依赖链映射到实现阶段：ARCH-001~005→阶段 0~1；ARCH-006~007→阶段 2~3；ARCH-008~010→阶段 4~5；ARCH-011~012→阶段 6；ARCH-013~014→阶段 7；ARCH-015→阶段 0 与阶段 8。

### 13.2 里程碑

| 里程碑 | 达成标志 |
|---|---|
| M0 选型就绪 | POC-01~03 有结论，ADR 机制建立 |
| M1 基础闭环 VERIFIED | IMPL-01 §11 / IMPL-08 §14 全满足，GP-01~GP-10 出报告。**已达成（2026-12-19）**：`cargo test --workspace` 808 passed / 0 failed（62 套件）、`scripts/check.sh` 六项全绿、Golden Project 真实进程退出码 0；证据 `modlattice/docs/implementation/F7-evidence.md`（`EXEC-b99378a-68707-153426`，含 §11 十条与 §14 十二条逐条对账）+ `GOLDEN-PROJECT-REPORT.md`；§7.7 两条口径差已经 IMPL-01 §14 CH-001 裁决移交阶段 2（R-16 已处置） |
| M2 需求到模型贯通 | 完整 Model Engineering + 验证体系可用 |
| M3 Agent 受控接入 | MCP Tool→应用服务映射打通 |
| M4 可复现生成 | 确定性工程生成产出可追踪产物 |
| M5 增量演进 | 变更→影响→差异→同步闭环 |
| M6 全链可追踪且受治理 | 端到端 Traceability + 安全审计生效 |
| M7 双形态可交付 | Local/Server 部署验收通过 + 工作台可用 |
| M8 端到端验收 | TaskFlow 完整闭环全链证据齐备 |

---

## 14. 风险与未决项

| 编号 | 事项 | 来源 | 影响阶段 | 处置 |
|---|---|---|---|---|
| R-1 | ARCH-011 §7.3 第四套执行状态（PARTIAL/RECOVERING/RECOVERED）是否并入 11 态待裁决 | ARCH-011 §7.3、CONS-006 | 阶段 6/8 | 裁决前统一以 ARCH-014 §8.1 为准，登记项 |
| R-2 | 待 PoC 技术选型（SQLite 驱动/Repository Adapter、tracing、Tauri 桌面、PostgreSQL；存储经阶段 7 复审收敛 SQLite-only、PostgreSQL 作废） | IMPL-01 §4、ARCH-015 §5 | 阶段 0/1/7 | 阶段 0 出结论，未验证项不得写成事实 |
| R-3 | IMPL-08 §7.1 待裁决能力：`model.revision.create`、`model.discover`（CAP 映射未定） | IMPL-08 §7.1 | 阶段 1 | 实施评审确认，单独登记实施专用能力 |
| R-4 | 类型系统/生成前置条件/文件所有权/能力域划分/测试分层存在多套并行口径 | 设计质量审查汇总报告 | 阶段 1~5 | 落地前对齐权威源，纳入变更治理 |
| R-5 | 语义级追溯链在全库范围断裂（大量文档对 CAP-/DOM-/GP-E/REQ- 零引用） | 设计质量审查汇总报告 | 阶段 6/8 | Golden Project 验收前补齐端到端追踪引用 |
| R-6 | CONS-002 Error Catalog / CONS-009 兼容性矩阵 / CONS-012 性能基准 属实施承接项 | BASE-05/BASE-06 | 阶段 1~7 | 由对应 IMPL 阶段承接并留证据 |

---

## 15. 建模语言分层策略与接入路线

Modlattice 不绑定单一现成建模语言，而是采用 **自有统一建模基座 + 外部建模语言经扩展接入** 的分层策略。本节把该策略落到阶段编排上；语义权威仍归 `MLT-04` 系列、`MLT-ARCH-004`、`MLT-14-05`、`MLT-13-01`、`MLT-01-03`。

### 15.1 三层建模语言体系

| 层级 | 内容 | 权威规范 | 归属阶段 |
|---|---|---|---|
| L1 原生统一建模基座 | Meta-Model（元模型）+ Model Schema + 类型系统 + 领域约束 DSL；Schema Driven 实例化，模型必须引用明确 Schema 版本 | ARCH-004、IMPL-05、MLT-04-02/03/04 | 阶段 1（F4）建立，阶段 2 扩展 |
| L2 TaskFlow 等内置领域模型 | 首期仅 Project + Task 的最小领域对象，验证主链而非语言完备性 | IMPL-08 §3 | 阶段 1（F7） |
| L3 外部建模语言（扩展接入） | UML、SysML、BPMN、ER、C4 等，经 Modeling Extension 入口接入 | MLT-14-05 §9、MLT-13-01、MLT-07-04 | 核心闭环达成后（见 15.3） |

> 首期明确 **不追求一次性实现完整的通用建模语言编译器**（IMPL-05），**首期不引入通用图转换语言或复杂规则 DSL**（ARCH-009 §）。L3 属于演进期能力，不进入阶段 0~8 的交付范围。

### 15.2 建模基座的落地锚点（L1/L2）

L1/L2 已内嵌于阶段 1，不新增独立阶段，实施时以下列锚点为准并回指验收：

| 能力 | 承载子阶段 | 交付 | 出口 |
|---|---|---|---|
| 元模型 / Schema / 类型 / 约束定义 | F4（IMPL-05、ARCH-004） | Meta-Model / Schema / Type / Constraint Definition | Schema 可加载解析、类型/引用错误可定位、Schema 版本可被引用 |
| Schema Registry / Resolver / Parser / Type Checker / Validation / Serializer | F4 | Schema 与 Model Runtime | 模型依 Schema 校验、可扩展语义约束 |
| 领域模型建模（五层模型体系） | 阶段 2（P2-5，MLT-04 系列） | 完整 Model Engineering | 需求到模型闭环可运行 |
| 领域约束 DSL（高级） | 阶段 2（P2-7，ARCH-004） | 约束与验证体系 | 验证分层齐备，产出 ValidationResult |

### 15.3 外部建模语言接入路线（Phase 3 起）

外部建模语言的接入定位为 **核心工程闭环达成之后的演进能力**，遵循 `MLT-01-03-D14`「扩展建模语言不应先于核心工程闭环」，对应产品演进 **Phase 3（模型体系扩展）**。工程触发点为：阶段 8 TaskFlow Golden Project 端到端 VERIFIED 之后启动。

| 建模语言 | 典型用途 | 接入方式 | 对应规范 |
|---|---|---|---|
| UML | 结构/行为类建模表达 | Modeling Extension + 模型转换/映射 | MLT-14-05 §9.2、MLT-07-04、MLT-13-01 |
| SysML | 系统/嵌入式工程建模 | Modeling Extension + Model Mapping | MLT-14-05 §9.2、MLT-07-04 |
| BPMN | 流程与工作流建模 | Modeling Extension | MLT-14-05 §9.2、MLT-13-01 |
| ER | 数据/信息结构建模 | Modeling Extension | MLT-14-05 §9.2、MLT-13-01 |
| C4 | 软件架构视图表达 | Modeling Extension + 视图能力 | MLT-14-05 §9.2、MLT-13-01 |

接入约束：

- 统一通过 `MLT-14-05` 定义的 **Modeling Extension** 扩展入口，不侵入领域内核；扩展可提供特定建模语言的视图与编辑能力（MLT-14-05 §9）。
- 外部语言模型须映射回 L1 统一建模基座（经 `MLT-07-04` 转换/映射/派生），保持 `Requirement → Model → Prototype → Project` 主链与追踪连续性。
- 不改变产品定位：Modlattice 不是单纯的 UML/绘图工具（MLT-BASE-06、MLT-10-01/03、MLT-13-03）。
- 每项语言接入前应补充 ADR 与 PoC（复用阶段 0 机制），登记为独立演进项而非本计划阶段 0~8 的验收项。
- 多建模语言集成（L3）的阶段编排、硬闸与冲突裁决另见 MLT-PLAN-MODEL-001（docs/plans/ 下《Modlattice 多建模语言集成分阶段执行计划》），属上条所述独立演进项；本计划 §15.1 三层表与阶段 0~8 交付范围不因该轨道改动。

### 15.4 演进期依赖

外部建模语言接入依赖已就绪的：L1 Schema/类型/约束体系（阶段 1~2）、Model Mapping/转换（阶段 2 P2-6）、Modeling Extension 插件机制（`MLT-14-05`，随阶段 7 扩展体系落地）。因此在依赖允许范围内，可与阶段 8 之后的增量演进并行排布。

---

## 16. 使用说明

- 逐阶段推进时，把每个任务行的状态从 NOT_STARTED 更新到 VERIFIED，并附证据链接（构建日志 / 测试报告 / Execution Record）。
- 阶段内的 P0/P1 落地范围以对应 ARCH 文档的「P0 / P1 实施范围」章节为准，本计划不重复展开。
- 本文件是执行编排文档，随实施进展持续更新；发现与规范冲突时，回到规范修订流程（见 §12.4），不在本计划内私自改写语义。
