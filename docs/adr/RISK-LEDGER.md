# 技术风险与未决项台账（Risk Ledger）

> 阶段 0 任务 P0-0.8 交付物。合并登记 `MLT-ARCH-015` §15 技术风险清单（R-001~R-010）与 `docs/plans/Modlattice 分阶段实现计划.md` §14 未决项（R-1~R-6），并关联到缓解它的 PoC 与落点 ADR。
>
> **登记原则**：阶段 0 遇到未决/多套并行口径时，只登记、只引用 interim 权威，**不擅自裁决**。执行状态一律暂引用 `MLT-ARCH-014` §8.1（11 态）。

## 一、ARCH-015 §15 技术风险清单

| 风险编号 | 风险 | 影响 | 应对措施 | 缓解 POC | 落点 ADR | 阶段 0 状态 |
|---|---|---|---|---|---|---|
| R-001 | 模型体系过度复杂 | 核心实现迟滞 | 从 Golden Project 最小模型集起步（仅 Project+Task） | POC-02 | ADR-003 | 已按最小夹具执行；大文档维度另有实测：200k 元素全量 DOM 峰值 167MiB vs 逐元素流式 9MiB（后者不随规模增长），延迟与内存风险均已量化。 |
| R-002 | Schema 语义表达不足 | 模型无法可靠验证 | 建立语义约束与类型系统 | POC-02/05 | ADR-003 | PoC 验证可扩展约束抽象。POC-05 补充两项实测：① MCP `inputSchema` 仅验证了基本约束（type/required/properties）可由领域类型稳定派生，`$defs`/`oneOf`/格式断言/Output Schema 保真度未测；② **`jsonschema 0.49` 默认 feature（`resolve-http`+`resolve-file`+`tls-aws-lc-rs`）带入整套 HTTP+TLS（探针 143 节点 / 38s / 701MiB），`default-features = false` 降至 89 节点 / 16s / 401MiB（-54）** → 已记入 poc05 报告 §4.3，作为 ADR-003 的阶段 1 待收口项（阶段 0 不擅改已结论 crate） |
| R-003 | 模型与工程映射不稳定 | 生成质量不可控 | 固定 Mapping 契约并验证 | POC-04 | ADR-008 | 预研，DEFERRED。POC-04 仅证得**引擎层确定性**（三候选各 51 次重复渲染字节+SHA-256 一致；同语义不同键序模型 → 同摘要产物），Mapping 契约未定义 → 风险**未缓解** |
| R-004 | Agent 越过领域边界 | 资产一致性受损 | Capability Executor 统一入口 | POC-01/05 | ADR-005 | PoC 验证统一入口。POC-05 进一步证明该约束**在 Rust 类型层可落地且可自动检查**：领域层零 SDK 引用、全 workspace 仅一个边缘 crate 依赖 rmcp、边缘层只持 `Box<dyn CapabilityPort>`（无 repository/DB/文件句柄可达路径），由 `poc05-agent-mcp-spike/tests/boundary.rs` 4 项断言锁死；权限上下文与高风险审批仍零证据 |
| R-005 | MCP 工具设计失控 | 工具数量膨胀 | 以业务能力组织 Tools | POC-05/06 | ADR-006 | 预研，PROPOSED。POC-05 给出可核对约束：工具名==能力名 1:1、能力清单为领域侧常量、`tools/list` 与领域投影逐项相等（SDK 无私自增补路径）；数量上限/废弃/审批治理未验 → 风险**未缓解**。POC-06 副产品：工具层的文件路径参数可直接复用 `poc06-workspace-exec-spike/src/pathguard.rs` 的 `SafePath` 守卫，无需在 MCP 侧另建一套校验 |
| R-006 | 增量生成覆盖用户代码 | 工程资产丢失 | Ownership、Diff 和 SAFE_UPDATE | POC-04/06 | ADR-009 | 预研，DEFERRED。**部分缓解（有断言）**：POC-06 `tests/ownership.rs` 证得 `Blocked` 优先于 `SkipUnchanged`（用户归属目标即内容相同也不写盘、磁盘字节不变）、写前基线摘要不一致时报 `WORKSPACE_STATE_MISMATCH` 并拒写、外部编辑后守卫拦住 Overwrite 保留现场（不无条件回滚，ARCH-010 §12.4）；POC-04 已证「Ownership 优先于渲染」可表达。Diff 粒度/OVERWRITE 策略/真实生成负载（多文件重命名与删除）仍留阶段 4/5 → 风险**未缓解** |
| R-007 | 数据库与文件不一致 | 资产损坏 | 协调写入、校验和恢复（ARCH-005 §6.2 T1/T2） | POC-03 | ADR-004 | **已缓解（有证据）**：T1/T2 + `base_revision` + 两个真实 SIGKILL 注入点幂等恢复 + `integrity_check=ok`；残留：掉电/`fsync` 失败未测 |
| R-008 | 执行环境不安全 | 文件或系统风险 | Worker 隔离和命令治理 | POC-06 | ADR-011/015 | 预研含负面用例（**39 项测试全绿，§5.5 四类负面均落实为断言**）。已缓解：路径逃逸/符号链接逃逸被拒且外部文件未被读写（`path_escape.rs` 7 项）、写盘洪水被 RLIMIT_FSIZE 内核强制（目标 40MiB、配额 2MiB → SIGXFSZ，磁盘实际 ≤3MiB）、CPU 烧机 → SIGXCPU、超时/取消可达内核层真实消失（`kill(pid,0)==ESRCH`）、stdout 洪水有界截断不锁死父进程。**缺口未闭合**：内存无内核级上限（见 R-11）、进程树/孙进程未治理、网络与环境变量过滤、命令白名单、降权运行身份均未做 → 风险**部分缓解**，ADR-011/015 保持 PROPOSED |
| R-009 | 技术抽象过早 | 开发复杂度增加 | Modular Monolith First | POC-01 | ADR-001 | 单 workspace 贯彻。POC-02/03/04/05 均采用**可替换 trait 封装候选**且不出选型结论（POC-04 三引擎 trait 若阶段 4 证明只需单引擎应删除；POC-05 的 `ToolSpec` 中立投影若阶段 3 只用单 SDK 亦应删除）。POC-06 反向案例：**刻意不建** `ExecutionProvider`/`SyncPlan` trait——在无远程候选数据时定义抽象等于用本地形状猜测服务端形状，只留 `run/run_with_cancel` 最小 API |
| R-010 | Golden Project 只停留在文档 | 架构未经验证 | 真实构建、测试和 Evidence | POC-01~03 | 全部 | POC-01~03 已完成：`cargo test --workspace` **45 项全绿** + 3 组 bench 数据 + 7 份 ADR/报告（至 POC-06 收尾，workspace 累计 **111 项全绿 / 0 失败 / 7 忽略**，14 份 ADR + 6 份报告 + `M0-EXIT-REVIEW.md`），但 POC-04~06 均为合成负载 spike，**不产出可构建工程**（POC-06 未调用过一次真实 `cargo`/构建命令），端到端仍悬空 |

## 二、分阶段实现计划 §14 未决项

| 编号 | 事项 | 来源 | 影响阶段 | 处置 | 阶段 0 登记 |
|---|---|---|---|---|---|
| R-1 | ARCH-011 §7.3 第四套执行状态（PARTIAL/RECOVERING/RECOVERED）是否并入 11 态待裁决 | ARCH-011 §7.3、CONS-006 | 阶段 6/8 | 裁决前统一以 ARCH-014 §8.1 为准 | **已完成登记**：POC-03 严格转录 ARCH-014 §8.1 十一态 + 终态锁定（testkit 三适配器全绿），第四套**未并入**；写入 ADR-010。POC-06 进一步以断言锁死复用纪律：`exec_control.rs::status_vocabulary_is_reused_not_invented` 断言恰为 11 态且 `classify(timed_out, cancelled, exit_code, signal)` 映射表逐项固定，超时/取消/崩溃一律映射到既有态（TIMED_OUT/CANCELLED/FAILED），**未新增任何执行态** |
| R-2 | 待 PoC 技术选型（SQLite 驱动/Repository Adapter、tracing、Tauri 桌面、PostgreSQL） | IMPL-01 §4、ARCH-015 §5 | 阶段 0/1/7 | 阶段 0 出结论 | tracing ✅（POC-01/ADR-002）；SQLite 驱动 ✅ **rusqlite 主选**（POC-03/ADR-004）；Tauri 保持候选；PostgreSQL 保持 DEFERRED（ADR-014 已列待替换点） |
| R-3 | IMPL-08 §7.1 待裁决能力 `model.revision.create`、`model.discover`（CAP 映射未定） | IMPL-08 §7.1 | 阶段 1 | 实施评审确认 | 超出阶段 0 范围，登记 |
| R-4 | 类型系统/生成前置/文件所有权/能力域/测试分层存在多套并行口径 | 设计质量审查汇总报告 | 阶段 1~5 | 落地前对齐权威源 | POC-02 以 ARCH-004 运行时视角为工作假设，不裁决；POC-04 触及「生成前置」与「文件所有权」两项口径，仅以最小 `Ownership` 枚举验证可表达性，**不裁决归属口径**；POC-05 触及「能力域」口径（`CapabilityPort` vs MLT-IMPL-07 Registry/Executor vs MLT-IMPL-03 §8 `ExecutionContext`），仅证单一入口可表达，同样**不裁决**；POC-06 再次触及「文件所有权」：沿用 POC-04 两值枚举，**未评估第三种归属**（`Hybrid`/区域式标记），且与 ARCH-012 §11.2 文件操作权限七值枚举（READ/WRITE/CREATE/MOVE/DELETE/EXECUTE/RESTORE）的对应关系**待裁决** |
| R-5 | 语义级追溯链在全库范围断裂 | 设计质量审查汇总报告 | 阶段 6/8 | Golden Project 前补齐 | POC-03 已建单库最小追溯样例（`traces` 边表 + 两跳查询，三适配器同测通过），写入 ADR-010；全库/变长深度仍 DEFERRED |
| R-6 | CONS-002 Error Catalog / CONS-009 兼容性矩阵 / CONS-012 性能基准 属实施承接项 | BASE-05/BASE-06 | 阶段 1~7 | 由对应 IMPL 阶段承接 | 阶段 0 仅出相对基准，不写死绝对 SLA |

## 三、阶段 0 新增登记项

| 编号 | 事项 | 来源 | 处置 |
|---|---|---|---|
| R-7 | Rust 工具链版本 / Edition / resolver 须经 PoC 最终确认，不以未验证版本猜测为正式决策 | IMPL-02 §324/§343 | 在 POC-01 记录实测工具链，纳入 ADR-001 决策段 |
| R-8 | SQLite 驱动三选一（rusqlite/sqlx/diesel）尚无结论 | IMPL-01 §4「待 PoC」 | **已结论（ADR-004 ACCEPTED）**：三件同过 `run_conformance`；主选 rusqlite（依赖 71 vs 311/80 节点，冷编译 9s vs 17s/16s，同步不扩散 async） |
| R-9 | PostgreSQL / 对象存储 / Tauri 桌面 / 容器 Worker 隔离属后续阶段候选 | ARCH-015 §5.2/§5.5 | 保持 DEFERRED。PG 差异点已在 ADR-014 逐条登记（`VACUUM INTO`/`PRAGMA`/`IS`/`ON CONFLICT`/`AUTOINCREMENT`/`busy_timeout`）；**容器 Worker 已于 POC-06 登记为“零实测”而非“已排除”**：本机 `docker`/`podman` 均不存在，因此仅能确认“不可实测”，不能推论“不可行”（`container_candidate_is_unavailable_on_this_fingerprint` 是环境指纹断言，换机即失败——刻意设计）；Tauri 保持候选；PG 实跑留阶段 7 |
| R-10 | MCP Rust SDK 候选**实际只有一个**：计划 §C2 所述「`rmcp`/`rust-sdk` 择一」不成立（`rust-sdk` 是 GitHub 仓库名，发布 crate 即 `rmcp`）；真正的对比面是「rmcp vs 手写 JSON-RPC 基线」 | POC-05 实测（本地 registry 仅 `rmcp`/`rmcp-macros`；ARCH-015 与 IMPL-01/02/03/07 全文未点名任何候选 crate） | 已按真实候选集重写 ADR-006 的 Considered Options（rmcp 三档 feature 组合 + 手写基线，均量化）；属**文档口径纠正**而非新选型，不需变更治理；锁定面集中已由「SDK 类型限在单一边缘模块」缓解，阶段 3 需重评替换成本 |
| R-11 | **本地执行的内存隔离能力**：Darwin 25.6.0/arm64 上 `setrlimit` 的 RLIMIT_AS / RLIMIT_DATA / RLIMIT_RSS **均返回 `rc=-1 errno=22(EINVAL)`**（内核直接拒收，非“设了不生效”）；唯一可用替代是父进程侧 `proc_pid_rusage` 轮询 + 越限 SIGKILL，但实测 overshoot 显著（阈值 64MiB 时峰值中位数 **211MiB**、最大 **228MiB**）→ **无内核级内存硬上限可用** | POC-06 实测（`tests/resource_exhaustion.rs::darwin_rlimit_support_matrix_is_measured_not_assumed` + `rlprobe` 矩阵 7 行原文）；推翻计划 §C3 「子进程 + `setrlimit`」候选在内存维度的原设 | 已登记。阶段 1 **禁止**直接采纳以 `RLIMIT_AS` 为前提的内存隔离设计；需在 Linux（`RLIMIT_AS`/cgroup）与 Windows（Job Object）上复跑矩阵，并在一台有容器运行时的机器上实测容器候选，才能推 ADR-011/ADR-015（详见 poc06 报告 §4.4/§5/§9） |

## 四、阶段 1（Implementation Foundation）承接登记

> 本节由阶段 1 前置治理动作 G0 建立，只登记「阶段 1 如何处置」与对应约束落点，**不构成对未裁决项的裁决**。本节行与上方 §一/§二 的同编号行为同一风险。

| 编号 | 阶段 1 处置 | 约束落点 |
|---|---|---|
| R-2 | **已结论项直接继承**：SQLite 驱动 = rusqlite(bundled) 主选（ADR-004 ACCEPTED）、tracing 口径继承 ADR-002；**Tauri 保持候选、PostgreSQL 保持 DEFERRED**，阶段 1 不引入也不宣称已排除。阶段 1 F1 的 `[workspace.dependencies]` 仅新增已审查项（`serde`/`serde_json`/`uuid`/`thiserror 2`/`sha2`/`time`/`unicode-normalization`/`jsonschema`/`rusqlite`/`criterion`） | ADR-016（不引入 async runtime）、ADR-017 §Decision 8（Kernel 依赖审查结论）、`modlattice/scripts/deps-check.py` 白名单 |
| R-3 | **不映射、不扩展 BASE-03 能力矩阵**：`model.revision.create`、`model.discover` 在阶段 1 登记为**实施专用能力**（与 `taskflow.*` 同路径注册），避免为跑通闭环而静默改写权威能力目录；待评审映射表单独建档 | `modlattice/docs/decisions/capability-mapping.md`（F6 产出，回指 IMPL-08 §7.1）、ADR-016 |
| R-4 | **interim 口径，不裁决**：阶段 1 类型系统 P0 = `MLT-IMPL-05` §5.1 十类，F4 实际落地形状为 `PrimitiveType`（十类**封闭**枚举）+ `TypeRef::Named` + `TypeRegistry`（ADR-018 §Decision 7 已把实现名从初稿的 `TypeKind` 改定为此三元，不再引不存在的 `TypeDefinition::extension`）；`MLT-ARCH-004` §5.2 Number/Duration/Identifier/URI、§5.4 List/Set/Map、§5.6 Domain Types 与 `MLT-04-03` Record/Union/Optional **显式列为未覆盖缺口**，不实现、不得写入已具备能力清单（`the_uncovered_type_vocabularies_are_rejected_not_approximated` 保证它们出现时被拒而非近似顶替）；正式统一裁决留阶段 2（审查汇总报告 §5 裁决②） | ADR-018 §Decision 3/4/7、`modlattice/docs/implementation/F4-evidence.md` 缺口小节 |
| R-11 | **阶段 1 硬约束**：禁止任何以 `RLIMIT_AS` 为前提的内存隔离设计进入阶段 1，Capability Executor 不实现内存配额、不实现依赖内核资源上限的隔离层；超时/取消只做「未开始可取消」+ 超时上抛留痕（协作式取消属 P1） | ADR-016 §Consequences、`modlattice/docs/implementation/F6-evidence.md`（声明未触碰资源配额）、后续 Linux/Windows 矩阵复跑后推 ADR-011/015 |

### 4.1 逐子阶段执行进展（回写，不等于风险关闭）

| 子阶段 | 代码 commit | 实测结论 | 对台账的影响 |
|---|---|---|---|
| F1 | `44a52b6` / `9a501be` | 门禁六步全绿，`cargo test --workspace` 34 passed / 0 failed；8 个成员 crate + `examples/taskflow` 依赖边已受 `architecture.rs`（源码侧）+ `deps-check.py`（声明侧）双锁 | 不关闭任何风险。R-2 所列依赖项仅入白名单声明，尚未逐项实跑 |
| F2 | `3c4dcd7` | 门禁六步全绿，**134 passed / 0 failed**（kernel 103：42 内联 + 59 集成 + 2 compile_fail 文档测试）。**R-2 的 Kernel 依赖子项已实测闭合**：kernel 外部依赖 = `serde`/`serde_json`/`sha2`/`thiserror`/`time`/`unicode-normalization`/`uuid` 七项，全部落在 ADR-017 §Decision 8 批准集内，无 async/DB/协议痕迹（10 个被禁标识 0 命中）；**ADR-017 同步推进 ACCEPTED** | R-001（模型过度复杂）在摘要口径维度得到收敛；R-004（领域边界）获得声明侧证据（kernel 零基础设施依赖）；R-4 **不变**（F2 未触及类型系统）；新增 **R-12** |
| F3 | `413f82a` | 门禁六步全绿，**290 passed / 0 failed**（`modlattice-model` 157 例 = 88 内联 + 64 集成（9 文件）+ 5 compile_fail 文档测试）。**R-2 的 Model 层依赖子项实测闭合**：`modlattice-model` 内部依赖仅 `modlattice-kernel`、外部仅 `serde`/`serde_json`，无 rusqlite、无 async（`deps-check.py` 第 6 步 + `architecture.rs` 源码侧双锁）；跨词表纪律首次获得门禁 —— `lifecycle_and_execution_vocabularies_stay_disjoint` 断言 Model 六态 ∩ ARCH-014 执行十一态 = ∅，并禁止 model 源码出现执行态字面量、capability 源码引用 `ModelStatus` | R-001（模型过度复杂）在「Revision/Version/Baseline 三表语义独立」维度收敛；R-004（领域边界）取得第二个核心 crate 的声明侧证据；**R-1 的影响面被门禁收窄**（执行状态词表仍待裁决，但已与 Model 生命周期物理隔离，不再只靠注释约束）；R-4 **不变**（F3 的 `ModelTypeRegistry` 只登记「类型→层级」，不定义类型系统，IMPL-05 §5.1 十类待 F4）；R-11 **不变**（F3 无执行/沙箱代码）。不新增登记项：F3 发现的「同内容重复修订 → `content_digest` 相同而 `revision_id` 不同」已由计划 F5 的 `(revision_id, content_digest)` 幂等口径覆盖，无需另立风险 |
| F4 | `60c4faf` | 门禁六步全绿，**539 passed / 0 failed**（`modlattice-schema` 250 例 = 153 内联 + 95 集成（11 文件）+ 2 compile_fail 文档测试）。**R-2 的 Schema 层依赖子项实测闭合**：`modlattice-schema` 内部依赖 = `kernel`+`model`、外部 = `jsonschema`/`serde`/`serde_json`，无 rusqlite、无 async；**ADR-018 同步推进 ACCEPTED**（归属选择首次获得双向门禁：`runtime_does_not_host_schema_execution_components` 一面禁止八个执行模块出现在 runtime，一面要求它们确实存在于 schema） | R-004（领域边界）取得第三个核心 crate 的声明侧证据，且首次把「装配层不得膨胀为业务集中地」（IMPL-02 §4.8）从文字变为可断言；**R-4 由「待 F4」转为「interim 已落地 + 缺口可断言」**（十类封闭 + 未覆盖词表被拒），但仍未裁决；R-001 在「JSON Schema ≠ Modlattice Schema」维度收敛（四层引擎 + 规则六要素）；R-1 **不变**（F4 不碰执行状态）；R-11 **不变**（无沙箱/配额代码）。新增 **R-13**（结构层判定依赖未冻结的 jsonschema 引擎）。不另立登记项：阶段 1 不引入流式校验的约束已写进 ADR-018 §Decision 10，属既定处置而非新风险 |
| F5 | `5da6ef7` | 门禁六步全绿，**616 passed / 0 failed**（`modlattice-storage-sqlite` 46 例 = 17 内联 + 12 §15 主链 + 7 恢复与备份 + 10 端口语义一致性 conformance，**全跑真实 SQLite 文件库、零 Mock**；`modlattice-repository` 34 例）。**R-2 的 Repository/Adapter 层依赖子项实测闭合**：`rusqlite` 声明侧全 workspace 仅 `crates/modlattice-storage-sqlite/Cargo.toml` 一处（连装配根 `modlattice-runtime` 也不直接依赖，只经端口装箱持有 adapter），`modlattice-repository` 仅依赖 kernel/model/schema/capability，禁令 6「repository 不得依赖任何 adapter」由 `deps-check.py` 强制；ADR-004 的难逆语义（两阶段写入、`base_revision` CAS、回滚即置 FAILED、被拒修订不得复活）首次获得可复跑证据（6 线程 Barrier 同刻竞争：成功恰 1 / 冲突恰 5 / 残留 PREPARED 行数 0） | R-004（领域边界）取得第四个核心 crate 的证据，且是**首次落在「基础设施隔离」维度**——端口签名不含 Connection/SQL/自增主键（`port_never_returns_sql_shapes`）；R-001（模型过度复杂）在「Revision/Version/Baseline 三表语义独立」维度由可查事实收束为存储约束；R-1 **不变**（F5 只落执行记录表与终态锁定，未引入 ARCH-011 §7.3 第四套状态词表，`ConflictKind::ExecutionState` 走既有错误分类）；R-4 **不变**（`capability_definitions/registrations` 用 JSON payload 列，未提前自行定义类型系统）；R-11 **不变**（无内存配额/沙箱代码）。新增 **R-14**（内容类资产的落盘 canonical 形态与 serde 线形态双键名）——属难逆身份口径，F5 已加配对断言但需纪律长期收敛。不另立登记项：「同基线两次 revise 产同序号 → 被 `(model_id, revision_number)` 唯一索引拒」是 §15 第 6 项要证的语义本身，非缺陷 |
| F6 | 待执行 | — | — |
| F7 | 待执行 | — | — |

## 五、阶段 1 新增登记项

| 编号 | 事项 | 来源 | 处置 |
|---|---|---|---|
| R-12 | **规范化摘要对 `unicode-normalization` 内置 Unicode 版本的弱依赖**：ADR-017 规则 3 的 NFC 归一是内容寻址身份的输入前置步骤，若该依赖升级改变了罕见组合序列的归一结果，则同一逻辑内容会得到不同摘要 → 历史资产身份漂移（属难逆影响，非普通 bug） | F2 实现时的口径推导（`kernel/tests/canonical_digest.rs::nfc_equivalent_strings_cannot_be_distinguished_after_normalization` 固定了组合/分解形式与键重名拒绝两个侧面） | 已登记。升级该依赖时**必须重跑** `golden_corpus_locks_the_v1_wording` 与 `golden_content_identity_is_reproducible`（四条摘要 + 四条派生身份均为外部实现算出的绝对值，漂移即断言失败）；出现漂移只能走 `CANONICAL_VERSION` 递增（域分隔已预留）而不是就地改期望值。详见 ADR-017 §Risks |
| R-13 | **结构层判定依赖未冻结的 `jsonschema` 引擎版本**：ADR-003 明确不冻结引擎，而结构层结论会进入 `ValidationResult` → Evidence 与摘要链路。引擎升级改变判定（如关键字支持集、`format` 策略）时，同一实例可能从 PASSED 变 FAILED，历史验证结论因此不可复现 | F4 实施时的依赖审查 + `tests/validator_engine_substitution.rs::the_same_instance_can_pass_one_engine_and_fail_another`（已证结论确实是引擎依赖事实，而非纯领域事实） | 已登记且**部分缓解**：`tests/validation_engine_layers.rs::the_engine_records_which_engine_decided_the_structural_layer` 要求结构层结论携带引擎标识，因此分歧可归因；但**未做跨版本引擎一致性回归测试**（阶段 1 不做，F4-evidence 缺口 6 已声明）。阶段 2 需决定：冻结引擎版本 vs 把引擎标识纳入 Evidence 必填字段 vs 引入双引擎对照基线。与 R-12 同类：靠纪律而非一次性测试收敛 |
| R-14 | **内容类资产的落盘 canonical 形态与 serde 线形态是两套键名**：ADR-017 的摘要/落盘口径由 `ModelContent::to_value()` 产出 camelCase（`schemaReference`/`schemaId`），而 `impl Serialize` 的线形态是 snake_case。仓储写 camelCase、读回若误用 `serde_json::from_str::<ModelContent>` 则**每条已提交修订都读不出来**（F5 实施时逼出的真实缺陷），且失败表现是 `Validation` + `BUSINESS_RULE_VIOLATION` 而非「格式不符」提示，易被误读为数据损坏 | F5 适配器开发过程 + `modlattice-model/src/content/{schema_reference,model_content}.rs::canonical_form_round_trips_and_refuses_the_wire_form`（canonical → `from_value` 无损且 `digest()` 没有变、线形态与非文本值均被拒） | 已登记并已加断言。**后续任何新增内容类持久化（Prototype / Document / Agent 产物 / 生成结果）必须实现 `to_value`/`from_value` 配对并补同名对称单测**，不得直接把 serde derive 当作存储契约。阶段 2 需裁决：统一两套键名（会使已落盘资产失效，需 `CANONICAL_VERSION` 递增 + 迁移，与 R-12 联动）vs 保留双形态并把配对检查纳入 conformance 用例集。与 R-12/R-13 同类：靠纪律 + 配对测试收敛 |

## 状态说明

- 「已按最小夹具执行 / PoC 验证 / 预研」等表示阶段 0 内的处置进度，非风险关闭。
- 风险关闭需对应 ADR 推进至 ACCEPTED 且证据齐备；未决项关闭需走变更治理裁决。
- §四 的「阶段 1 处置」与 §4.1 的「执行进展」同样不等于风险关闭：R-3/R-4 仍待阶段 2 裁决，R-11 仍待跨平台矩阵实测；**风险关闭需对应 ADR 推进至 ACCEPTED 且证据齐备**（当前 ADR-017 于 F2、ADR-018 于 F4 已达此条件，但 ADR-018 的 ACCEPTED 只覆盖「组件归属 + 类型系统 interim 边界」，**不等于 R-4 已关闭**——R-4 的正式统一裁决仍属阶段 2）。
- R-12 属**升级触发型**风险，无法靠一次测试关闭，只能靠“升级即重跑金标”的纪律持续缓解；R-13 同类（引擎升级即需重跑结构层基线）；R-14 则属**新增即需重跑**的纪律型风险——每加一个内容类持久化实体都要验一遍 `to_value`/`from_value` 往返，否则历史资产不可读。
