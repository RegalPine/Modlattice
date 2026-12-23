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
| R-2 | 待 PoC 技术选型（SQLite 驱动/Repository Adapter、tracing、Tauri 桌面、PostgreSQL） | IMPL-01 §4、ARCH-015 §5 | 阶段 0/1/7 | 阶段 0 出结论 | tracing ✅（POC-01/ADR-002）；SQLite 驱动 ✅ **rusqlite 主选**（POC-03/ADR-004）；Tauri 保持候选；PostgreSQL 保持 DEFERRED（ADR-014 已列待替换点）；**阶段 7 复审改判：存储收敛 SQLite-only，PostgreSQL 方案作废（见 ADR-014「存储收敛决策」与本表 §R-2／R-9 现行处置）** |
| R-3 | IMPL-08 §7.1 待裁决能力 `model.revision.create`、`model.discover`（CAP 映射未定） | IMPL-08 §7.1 | 阶段 1 | 实施评审确认 | 超出阶段 0 范围，登记 |
| R-4 | 类型系统/生成前置/文件所有权/能力域/测试分层存在多套并行口径 | 设计质量审查汇总报告 | 阶段 1~5 | 落地前对齐权威源 | POC-02 以 ARCH-004 运行时视角为工作假设，不裁决；POC-04 触及「生成前置」与「文件所有权」两项口径，仅以最小 `Ownership` 枚举验证可表达性，**不裁决归属口径**；POC-05 触及「能力域」口径（`CapabilityPort` vs MLT-IMPL-07 Registry/Executor vs MLT-IMPL-03 §8 `ExecutionContext`），仅证单一入口可表达，同样**不裁决**；POC-06 再次触及「文件所有权」：沿用 POC-04 两值枚举，**未评估第三种归属**（`Hybrid`/区域式标记），且与 ARCH-012 §11.2 文件操作权限七值枚举（READ/WRITE/CREATE/MOVE/DELETE/EXECUTE/RESTORE）的对应关系**待裁决** |
| R-5 | 语义级追溯链在全库范围断裂 | 设计质量审查汇总报告 | 阶段 6/8 | Golden Project 前补齐 | POC-03 已建单库最小追溯样例（`traces` 边表 + 两跳查询，三适配器同测通过），写入 ADR-010；全库/变长深度仍 DEFERRED |
| R-6 | CONS-002 Error Catalog / CONS-009 兼容性矩阵 / CONS-012 性能基准 属实施承接项 | BASE-05/BASE-06 | 阶段 1~7 | 由对应 IMPL 阶段承接 | 阶段 0 仅出相对基准，不写死绝对 SLA |

## 三、阶段 0 新增登记项

| 编号 | 事项 | 来源 | 处置 |
|---|---|---|---|
| R-7 | Rust 工具链版本 / Edition / resolver 须经 PoC 最终确认，不以未验证版本猜测为正式决策 | IMPL-02 §324/§343 | 在 POC-01 记录实测工具链，纳入 ADR-001 决策段 |
| R-8 | SQLite 驱动三选一（rusqlite/sqlx/diesel）尚无结论 | IMPL-01 §4「待 PoC」 | **已结论（ADR-004 ACCEPTED）**：三件同过 `run_conformance`；主选 rusqlite（依赖 71 vs 311/80 节点，冷编译 9s vs 17s/16s，同步不扩散 async） |
| R-9 | PostgreSQL / 对象存储 / Tauri 桌面 / 容器 Worker 隔离属后续阶段候选 | ARCH-015 §5.2/§5.5 | 保持 DEFERRED。PG 差异点已在 ADR-014 逐条登记（`VACUUM INTO`/`PRAGMA`/`IS`/`ON CONFLICT`/`AUTOINCREMENT`/`busy_timeout`）；**容器 Worker 已于 POC-06 登记为“零实测”而非“已排除”**：本机 `docker`/`podman` 均不存在，因此仅能确认“不可实测”，不能推论“不可行”（`container_candidate_is_unavailable_on_this_fingerprint` 是环境指纹断言，换机即失败——刻意设计）；Tauri 保持候选；PG 实跑留阶段 7；**PostgreSQL 已随存储收敛 SQLite-only 作废（阶段 7 复审），不再是候选** |
| R-10 | MCP Rust SDK 候选**实际只有一个**：计划 §C2 所述「`rmcp`/`rust-sdk` 择一」不成立（`rust-sdk` 是 GitHub 仓库名，发布 crate 即 `rmcp`）；真正的对比面是「rmcp vs 手写 JSON-RPC 基线」 | POC-05 实测（本地 registry 仅 `rmcp`/`rmcp-macros`；ARCH-015 与 IMPL-01/02/03/07 全文未点名任何候选 crate） | 已按真实候选集重写 ADR-006 的 Considered Options（rmcp 三档 feature 组合 + 手写基线，均量化）；属**文档口径纠正**而非新选型，不需变更治理；锁定面集中已由「SDK 类型限在单一边缘模块」缓解，阶段 3 需重评替换成本 |
| R-11 | **本地执行的内存隔离能力**：Darwin 25.6.0/arm64 上 `setrlimit` 的 RLIMIT_AS / RLIMIT_DATA / RLIMIT_RSS **均返回 `rc=-1 errno=22(EINVAL)`**（内核直接拒收，非“设了不生效”）；唯一可用替代是父进程侧 `proc_pid_rusage` 轮询 + 越限 SIGKILL，但实测 overshoot 显著（阈值 64MiB 时峰值中位数 **211MiB**、最大 **228MiB**）→ **无内核级内存硬上限可用** | POC-06 实测（`tests/resource_exhaustion.rs::darwin_rlimit_support_matrix_is_measured_not_assumed` + `rlprobe` 矩阵 7 行原文）；推翻计划 §C3 「子进程 + `setrlimit`」候选在内存维度的原设 | 已登记。阶段 1 **禁止**直接采纳以 `RLIMIT_AS` 为前提的内存隔离设计；需在 Linux（`RLIMIT_AS`/cgroup）与 Windows（Job Object）上复跑矩阵，并在一台有容器运行时的机器上实测容器候选，才能推 ADR-011/ADR-015（详见 poc06 报告 §4.4/§5/§9） |

## 四、阶段 1（Implementation Foundation）承接登记

> 本节由阶段 1 前置治理动作 G0 建立，只登记「阶段 1 如何处置」与对应约束落点，**不构成对未裁决项的裁决**。本节行与上方 §一/§二 的同编号行为同一风险。

| 编号 | 阶段 1 处置 | 约束落点 |
|---|---|---|
| R-2 | **已结论项直接继承**：SQLite 驱动 = rusqlite(bundled) 主选（ADR-004 ACCEPTED）、tracing 口径继承 ADR-002；**Tauri 保持候选、PostgreSQL 保持 DEFERRED**（后经阶段 7 复审改判为存储收敛 SQLite-only、PostgreSQL 作废），阶段 1 不引入也不宣称已排除。阶段 1 F1 的 `[workspace.dependencies]` 仅新增已审查项（`serde`/`serde_json`/`uuid`/`thiserror 2`/`sha2`/`time`/`unicode-normalization`/`jsonschema`/`rusqlite`/`criterion`） | ADR-016（不引入 async runtime）、ADR-017 §Decision 8（Kernel 依赖审查结论）、`modlattice/scripts/deps-check.py` 白名单 |
| R-3 | **不映射、不扩展 BASE-03 能力矩阵**：`model.revision.create`、`model.discover` 在阶段 1 登记为**实施专用能力**（与 `taskflow.*` 同路径注册），避免为跑通闭环而静默改写权威能力目录；待评审映射表单独建档 | `modlattice/docs/decisions/capability-mapping.md`（**F6 已建档**，`ec85794`，回指 IMPL-08 §7.1）、`CapabilityProvenance::ImplementationOnly`（专用能力与矩阵能力在类型上可区分，内联断言钉住）、ADR-016 |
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
| F6 | `ec85794` | 门禁六步全绿，**755 passed / 0 failed**（F6 新增 139 例 = 616→755：`modlattice-capability` 内联 4→**94** + `registry_conformance.rs` **12**（§16 Registry 六项 × 内存/目录两后端共用同一批断言体）+ `cap_executor_authorization.rs` **9**、`modlattice-repository` 34→**37**（第 11 端口）、`storage-sqlite/sqlite_capability_registry.rs` **9**、`runtime/{integration,contract_validation}.rs` **12+4**、`execution_status_contract.rs` **2**（F1 建、F6 沿用）。跨 crate 的 25 例**全部 `SqliteStore::open` 真实文件库、零 Mock**（§17 验收 8）。**R-3 由「待裁决」转为「已处置 + 待评审清单」**：`model.revision.create`、`model.discover` 以 `CapabilityProvenance::ImplementationOnly` 登记为实施专用能力，BASE-03 能力矩阵本体未被映射也未被扩写，待评审清单建档 `modlattice/docs/decisions/capability-mapping.md`；**ADR-016 同步推进 ACCEPTED**（三项证据：声明侧 `deps-check.py` 逐 crate 扫 `tokio`/`async-trait` 0 命中、六个端口 trait 全同步且 `Send + Sync`、`std::thread` 6 线程共享 `Arc<dyn CapabilityRegistryRepository>` 的并发用例可运行即证明同步端口能跨线程移动；§18 第二项「并发调度与取消」仍留 P1，不在 ACCEPTED 范围内） | R-004（领域边界）取得第五个核心 crate（`modlattice-capability`）的证据，且**首次落在「执行入口唯一性」维度**：`bypassing_the_executor_leaves_no_audit_trace` 直调 Handler 得 0 执行记录 / 0 证据 / `list_unfinished` 空，配合 `architecture.rs` 12 例与 `deps-check.py` 禁令，把 ADR-005「应用服务是唯一能力入口」从文字变为可断言；**R-1 的影响面进一步收窄**——执行状态严格转录 ARCH-014 §8.1 十一态，`status.rs::status_vocabulary_is_reused_not_invented` 与 `execution_status_contract::public_vocabulary_exposes_exactly_eleven_states` 把「不得引入 ARCH-011 §7.3 第四套」钉成断言（词表恰为 11、越界即失败），但 R-1 **仍未裁决**，只是已无新增扩散渠道；R-4 **不变**（能力契约用 JSON Schema 表达输入输出，未借此扩展类型系统，未覆盖词表仍被拒）；R-11 **不变**（Executor 无内存配额、无沙箱、无 `RLIMIT_AS`；超时只做「预算前置判定」与 Handler 自报上抛，见 F6-evidence 取舍 8）。**R-13 的影响面扩大**：能力输入契约判定自 F6 起也交给同一未冻结引擎（`SchemaContractValidator` 委托 `modlattice-schema::JsonSchemaValidator`），故登记方的契约缺陷现在同样会改变执行结论——已用两点缓解：拒绝行落库时追加 `validator=json-schema-contract` detail 使分歧可归因，`contract_validation.rs::engine_and_structural_validator_agree_on_declared_structure` 保证换引擎不回退已声明结构。新增 **R-15**（唯一冲突判定依赖硬编码的 SQLite 扩展错误码）。不另立登记项：「异步能力可发现但不可执行」（`asynchronous_capabilities_are_discoverable_but_not_executable_in_phase_one`）是 ADR-016 分层的既定结果，属处置而非风险 |
| F7 | `b04709b` / `b99378a` | 门禁六步全绿（`cargo doc --workspace --no-deps` 零告警），**808 passed / 0 failed**（755→808，净增 53 = `taskflow` 52（28 内联 + 14 GP + 10 差分）+ `modlattice-model` 保留键回归护栏 1）。**首次同时具备测试证据与真实运行证据**：`cargo run -p taskflow --bin taskflow-golden-project <dir>` 退出码 0，13 次能力调度全部经 `TaskFlowRuntime::execute` → `ExecutionCoordinator`，开真实文件库 `repo.db` + `content/`，13 条 Execution Record 逐字段回读、28 条 Evidence 落库、IMPL-08 §10 五类证据覆盖 5/5、§11.3 场景对照 14 条全 PASS（日志仅本机保留，`_raw/` 已列入 `.gitignore`，入库的是解析后的 808 条逐用例表 + 出口对账）。**三条纪律首次升级为门禁**：`deps-check.py` 反向断言任何核心 crate 不得依赖 `taskflow`（IMPL-08 §505）、`taskflow` 必须在 workspace members 内（防 GP 测试与门禁脱钩）、十项能力契约与七条领域规则均有差分层断言 | R-010（**Golden Project 只停留在文档**）**首次从“仅 spike”转为“可运行工程 + 真实执行留痕”**：TaskFlow 主链六段 Definition→Resolution→Validation→Persistence→Execution→Evidence 已可跑、可断言、可回读；但 BASE-04 §4.1 的 25 条原子需求仅覆盖 16 条（部分 2、未覆盖 7），§14.1 十一维中的 Prototype/Generation/Build/Verification/Traceability/Incremental 六维未触达 → R-010 属**部分缓解**，不得关闭（阶段 0 登记的「不产出可构建工程」仅部分推翻，M8 才是端到端验收）。R-004（领域边界）取得**示例侧**证据：`examples/taskflow` 外部依赖仅 `serde`/`serde_json`/`thiserror`、内部仅八个核心 crate，且反向禁令进门禁——这是 R-004 首次能断言「业务不得反向污染核心」而不只是「核心不依赖基础设施」；**R-13 影响面第三次扩大**：十项能力的输入/输出契约判定同样交给未冻结的 `jsonschema` 引擎（沿用 F6 的 `validator=json-schema-contract` 归因与不回退用例），且 `gp_04`/`gp_05` 的失败结论直接依赖它；R-14 未新增暴露面（Project/Task 走 `ModelContent` 既有 `to_value`/`from_value` 配对），但 F7 发现并修正了该配对上的一个真实语义污染——`RESERVED_KEYS` 曾把业务词表的 `status` 当资产键，已 10→9 收敛并加回归护栏，F3 证据表述同步更正；R-15 **不变**（未换 SQLite 来源，示例未自判约束错误码，全走 `is_unique_violation`）；R-4 **不变**（契约用 JSON Schema 表达，未借示例扩展类型系统）；R-1 **不变**（十一态未新增，GP 全部落在既有终态）；R-11 **不变**（无内存配额/沙箱）。新增 **R-16**（IMPL-01 §7.7 首期范围与 IMPL-08 出口范围的口径差），**已于 M1 评审 2026-12-19 裁决为「正式移交阶段 2」**（见本表 R-16 行处置与 IMPL-01 §14 CH-001）。不另立登记项：「`Doc-tests taskflow` 为 0 例」与「无 `taskflow.project.update` 能力」均已写入报告 §5/§7，属已声明缺口而非新风险 |

## 五、阶段 1 新增登记项

| 编号 | 事项 | 来源 | 处置 |
|---|---|---|---|
| R-12 | **规范化摘要对 `unicode-normalization` 内置 Unicode 版本的弱依赖**：ADR-017 规则 3 的 NFC 归一是内容寻址身份的输入前置步骤，若该依赖升级改变了罕见组合序列的归一结果，则同一逻辑内容会得到不同摘要 → 历史资产身份漂移（属难逆影响，非普通 bug） | F2 实现时的口径推导（`kernel/tests/canonical_digest.rs::nfc_equivalent_strings_cannot_be_distinguished_after_normalization` 固定了组合/分解形式与键重名拒绝两个侧面） | 已登记。升级该依赖时**必须重跑** `golden_corpus_locks_the_v1_wording` 与 `golden_content_identity_is_reproducible`（四条摘要 + 四条派生身份均为外部实现算出的绝对值，漂移即断言失败）；出现漂移只能走 `CANONICAL_VERSION` 递增（域分隔已预留）而不是就地改期望值。详见 ADR-017 §Risks |
| R-13 | **结构层判定依赖未冻结的 `jsonschema` 引擎版本**：ADR-003 明确不冻结引擎，而结构层结论会进入 `ValidationResult` → Evidence 与摘要链路。引擎升级改变判定（如关键字支持集、`format` 策略）时，同一实例可能从 PASSED 变 FAILED，历史验证结论因此不可复现 | F4 实施时的依赖审查 + `tests/validator_engine_substitution.rs::the_same_instance_can_pass_one_engine_and_fail_another`（已证结论确实是引擎依赖事实，而非纯领域事实） | 已登记且**部分缓解**：`tests/validation_engine_layers.rs::the_engine_records_which_engine_decided_the_structural_layer` 要求结构层结论携带引擎标识，因此分歧可归因；但**未做跨版本引擎一致性回归测试**（阶段 1 不做，F4-evidence 缺口 6 已声明）。阶段 2 需决定：冻结引擎版本 vs 把引擎标识纳入 Evidence 必填字段 vs 引入双引擎对照基线。与 R-12 同类：靠纪律而非一次性测试收敛 |
| R-14 | **内容类资产的落盘 canonical 形态与 serde 线形态是两套键名**：ADR-017 的摘要/落盘口径由 `ModelContent::to_value()` 产出 camelCase（`schemaReference`/`schemaId`），而 `impl Serialize` 的线形态是 snake_case。仓储写 camelCase、读回若误用 `serde_json::from_str::<ModelContent>` 则**每条已提交修订都读不出来**（F5 实施时逼出的真实缺陷），且失败表现是 `Validation` + `BUSINESS_RULE_VIOLATION` 而非「格式不符」提示，易被误读为数据损坏 | F5 适配器开发过程 + `modlattice-model/src/content/{schema_reference,model_content}.rs::canonical_form_round_trips_and_refuses_the_wire_form`（canonical → `from_value` 无损且 `digest()` 没有变、线形态与非文本值均被拒） | 已登记并已加断言。**后续任何新增内容类持久化（Prototype / Document / Agent 产物 / 生成结果）必须实现 `to_value`/`from_value` 配对并补同名对称单测**，不得直接把 serde derive 当作存储契约。阶段 2 需裁决：统一两套键名（会使已落盘资产失效，需 `CANONICAL_VERSION` 递增 + 迁移，与 R-12 联动）vs 保留双形态并把配对检查纳入 conformance 用例集。与 R-12/R-13 同类：靠纪律 + 配对测试收敛 |
| R-15 | **唯一冲突与引用完整性冲突的细分判定依赖硬编码的 SQLite 扩展结果码**：`storage-sqlite/src/store.rs::is_unique_violation` 只放行 `SQLITE_CONSTRAINT(19)` 的 `PRIMARYKEY \| (6<<8)` / `UNIQUE \| (8<<8)` / `ROWID \| (10<<8)` 三个扩展码（F6 实施时逼出的真实缺陷：只看基础码会把「外键找不到父行」误报成「身份已存在」）。若日后改用 system SQLite（`buildtime_link_sqlite_lib`）、降级 bundled 版本或链接到的构建未启用扩展结果码，扩展码会退化为 19 而与三个常量都不匹配 → **重复写入不再被识别为 `AlreadyExists`**，幂等回放与能力重复注册的冲突结论退化为通用存储错误（错方向与 R-14 相反：这里是把「可幂等」误成「不可用」） | F6 实施过程 + `sqlite_capability_registry.rs::duplicate_registration_is_idempotent_only_when_identical`（正向：重复登记必须报 `AlreadyExists`）与 `evidence_links_execution_and_subject`（负向：`assert!(!matches!(&error, RepositoryError::AlreadyExists { .. }))`，外键违反不得伪装成重复登记）——两条正反例在当前 bundled `rusqlite 0.32.1` / `libsqlite3-sys 0.30.1` 上实测均通过，即扩展码细分事实上成立 | 已登记。纪律：任何新增 adapter **必须复用 `is_unique_violation` 而非自行判断约束错误**，且必须同时保留「正向唯一冲突识别」与「负向外键不误判」两个断言；切换 SQLite 来源（bundled → system）或升级 `rusqlite`/`libsqlite3-sys` 时**必须重跑这两个用例**，若正向失败则需在连接初始化处显式启用扩展结果码而非放宽判定为「任何 ConstraintViolation 都算重复」。与 R-12/R-13 同类：靠纪律而非一次性测试收敛 |
| R-16 | **MLT-IMPL-01 §7.7「首期范围」十条与 MLT-IMPL-08 出口范围的口径差**：§7.7 第 2 项（创建 Requirement Model）与第 8 项（创建 Baseline）未被 TaskFlow Golden Project 场景触达，而计划 F7 段的出口依据是 IMPL-08 §14 十二条并明令「领域对象仅 Project + Task」；同时 §11「阶段完成标准」第 6 项只要求 Revision/Version/Baseline 机制「可以实际运行」（已由 F3 领域层 + F5 `sqlite_repository.rs::baseline_freezes_member_revisions` 满足）。三个口径对同一段范围给了不同要求，若不登记会被后续轮次用其中一条去否定另一条 | F7 出口对账（`modlattice/docs/implementation/F7-evidence.md` 的 §7.7 表与 §11 表）+ 分阶段计划 §4.1 F7 行「显式保留的出口内差异」 | **已裁决（M1 评审 2026-12-19）→ 处置 = 正式移交阶段 2**。裁决前事实照此保留、不回溯改写：两条当时均记为缺口而非通过，IMPL-01 文本当时未被静默删改，Baseline 能力未被伪称已在示例里跑过。两个候选处置中选了 ② 而非 ① —— 未把 Requirement/Baseline 场景塞进阶段 1（那会与计划 F7 段「领域对象仅 Project + Task」和 IMPL-08 §6/§7/§11.3 的场景集正面冲突），而是走变更治理回写 MLT-IMPL-01：§7.7 第 2、8 两条标注为阶段 2 承接 + 新增 §14 变更记录 CH-001（类型 **Compatible**，版本 1.0→1.1），IMPL-08 文本未改（仅回指其 §16 L567 既有口径），承接项列入《Modlattice 分阶段实现计划》§5 **P2-8**。**边界未被放宽（三条硬约束）**：Baseline **机制**仍属阶段 1 必须交付且已验证（§11 第 6 项不变，证据 F3 领域层 + F5 `sqlite_repository.rs::baseline_freezes_member_revisions`），故 §11 第 10 项的条件已消解、改为通过；但**不得据此声称 Requirement Model 或 Baseline 的产品能力已在真实场景中端到端验证过**——`taskflow.requirement` 类型未注册、示例内无 Baseline 场景、无对应 GP 断言，P2-8 完成前 §7.7 首期范围仍不得宣布「已全部达成」；亦不得拿本次裁决反过来否定 §11 第 6 项原有的通过结论（两条判定对象不同：机制可用性 vs 示例场景覆盖） |

## 六、完整 P0 现行收口（B01～B12）

> 本节追加现行实施事实；上方 PoC／阶段 1 表格保留当时状态，不回写为当时已覆盖。当前 B01 已完成止血，B02 治理／双锁／环境预检已落地（环境维度 BLOCKED），B03 执行原子性与授权贯通已完成，B04 已完成并关闭 R-16；B05 已交付类型全集判定与能力映射治理（ADR-023／ADR-024 均 ACCEPTED，R-3／R-4 按下面的关闭条件判仍为 OPEN）；B06 已交付 Prototype Registry／Mapping／Generation 的 SQLite 权威持久化、Ownership 三类、`engineering.*`／`prototype.*` 薄适配与发布、删除 TaskFlow 生成旁路（R-4 的 Ownership 三类与能力入口子项落地、R-003／R-006 推进，仍不整条关闭）；B07 已交付真实增量（BASE-04 §12 十三步）、真实资产追踪与准确覆盖率、JSONL 跨重启恢复与 Project Baseline 真冻结（R-5 交付、R-007 的 Workspace 恢复与 R-003／R-006 的增量维度落地、R-4 的跨重启增量与 Project Baseline 子项落地；三协议接线与真实 Worker Build/Test 仍属 B08／B09／B12）；B08 已交付持久有界受理（异步入口 ACCEPTED＋202 回执、Dispatcher 复用同一 execution_id 走 ACCEPTED→…→RUNNING、业务／租户／载荷／排队四类预算、执行前/中取消、跨重启可回读）与 REST／CLI／stdio／Remote MCP 四路真实接线——三协议复用同一 `ExecutionAdmission` 可信入口并回读同一执行事实（`cli_rest_parity`／`rest_genuine_flow`／`api_contract_flow`／`stdio_process_flow`／`remote_mcp_flow`），关闭 R-3（三协议一致）与 R-003／R-006、将 R-007 协议状态投影推进（NEEDS_RECOVERY 进程树侧待 B09），R-4 因跨端口前置闸门链尚未贯通真实 Worker Build/Test 保持 OPEN；**B09 已交付真实受控进程与 Linux Worker 文件隔离机制**（`worker/` 子系统 command_policy/process/local_process/linux_sandbox：命令白名单、禁 shell 拼接、env 剔离密钥、根约束+`canonicalize` 拦符号链逃逸、经 `command-group` 独立进程组真实执行与超时/取消整组树回收、有界日志防死锁、bwrap 探测 fail-closed；`dispatch.rs` `confirm_cancelled`/`mark_needs_recovery` + `RunningProcesses` 登记表与宿主共享使 RUNNING 取消真打断进程组并落终态；`examples/taskflow` phase5 用 `LocalWorker` 真跑 cargo 并据真实退出码判 VERIFIED——文件存在不冒充构建、cargo 失败不产 VERIFIED；推进 R-4 的 Build/Test 机制、R-007 的进程树取消确认/NEEDS_RECOVERY 状态机、R-008/R-11 的 Local 受控进程树与隔离探测；Linux 真隔离本机 `NOT_EXECUTED`、Server 生产守护循环与重工程全量构建属 B10／B12）；B10～B12 未完成。证据：`modlattice/docs/implementation/B02-evidence.md`、`modlattice/docs/implementation/B04-evidence.md`、`modlattice/docs/implementation/B05-evidence.md`、`modlattice/docs/implementation/B06-evidence.md`、`modlattice/docs/implementation/B07-evidence.md`、`modlattice/docs/implementation/B08-evidence.md`、`modlattice/docs/implementation/B09-evidence.md`。

| 项目 | 现行处置／未完成范围 | 状态 |
|---|---|---|
| R-2／R-9 | 存储技术经复审**收敛为 SQLite-only**：`modlattice-storage-postgres` crate 及 PostgreSQL 全栈（`postgres`/`r2d2`/`r2d2_postgres`/`postgres-native-tls`/`native-tls` 依赖、admin 控制池 + `mlt_app` 业务双池、`SET LOCAL`+RLS 跨租户隔离、内嵌 `0001..0016` 迁移与 `PgRepositories`/`ScopedRepositories`/`PgContentDir`、以及 `conformance`/`identity_ports`/`business_ports`/`pool_limits`/`migration_recovery`/`tenant_isolation`/`cas_contention` 全部真库测试）已整体从代码、workspace 成员、依赖矩阵与治理脚本（`architecture.rs`/`deps-check.py`/`environment-check.py`）移除。**Server Edition 装配改用 SQLite `RepositorySet` 后端**（`modlattice-server::server_assembly` 在数据目录上打开共享仓储集合，REST/MCP/执行 Worker 同源；内容仍按 `<content_root>/<tenant>/<project>` 目录根隔离；数据库层按租户 RLS 强制隔离随 PostgreSQL 方案一并移除）。全部 `*Repository` Port 由 `modlattice-storage-sqlite` 单库实现（见 B02/B06/B07/B08 各端口交付）。Tauri 原生窗口／Linux bwrap 隔离仍属后续候选、无运行证据；对象存储／容器／内存硬限留 P1 | 存储选型 CLOSED（SQLite-only，PostgreSQL 方案作废）；BLOCKED 环境维度（Tauri/Linux） |
| R-3 | MLT-ADR-023 已 ACCEPTED（B05）：`model.revision.create` 独立为 CAP-MOD-13、`model.discover` 仅为模型实例搜索（CAP-MOD-03）、`schema.types.discover` 为独立入口（CAP-SCH-05）；BASE-03 §5.1／§6.1／§18.8 显式映射、命名空间分离与拒绝 `latest` 已入矩阵，`model.validate.semantic` 契约 1.0.0→1.1.0 按登记表解析具体版本，MCP Tool 名集合与能力登记表 1:1 已由 `mcp_golden_project` 锁定。**B08 已交付 REST／CLI／MCP 三协议的实际接线与一致性回读**：REST `rest_genuine_flow` 经共享同步入口真实写库＋`RequirementStore` 回读；CLI `cli_rest_parity` 子进程 `execution run`→202＋真实 `execution_id`，同一进程内宿主 REST `GET /executions/{id}` 回读同一 `execution_id`／能力／状态、cancel 后 REST 回读同一 `REJECTED`；MCP `stdio_process_flow`／`remote_mcp_flow` 复用**同一** `ExecutionAdmission` 可信入口；三协议投影同一 `AdmissionStatus` 字段集（11 态、correlation、父子、输入/输出摘要、错误码） | CLOSED（B08，2026-12-20；指「矩阵／契约／注册／三协议一致，历史映射留痕」这一 R-3 关闭条件已满足；`model.revision.create`/`model.discover` 的 BASE-03 正式归并评审仍属阶段 2，不因此改判；phase5 真实 Worker Build/Test 属 B09／B12，不在本次关闭范围） |
| R-4 | MLT-ADR-024 已 ACCEPTED（B05）：`PrimitiveType` 十类封闭保留，`TypeRef` 13 变体的**判定唯一归属 `TypeResolver`**（runtime 侧 `check_extended_shape` 粗筛已删除并改为委托），Set 去重复用 ADR-017 canonical 口径，定义期不变式（Record／Union／Optional／Map 键／Number 边界）入 `check_declaration`，JSON Schema 投影保真与外部 `$ref` 闸门落地，旧三形态线字节与 canonical 摘要不变（绝对值金标）。类型子项的正反回归：`type_semantics_complete` 21＋`type_compatibility_corpus` 12＋`schema_projection_fidelity` 13＋`canonical_serialization` 12＋`validator_engine_substitution` 7 ＋ runtime 委托侧 12。**B06 已交付 Ownership 三类与能力入口子项**（`writer` 的 `WriteOwnership{Generated,UserOwned,Hybrid}` + `safe_update_ownership`/`writer_faults`/`artifact_ordering` 正反例；`engineering.*`/`prototype.*` 经 Coordinator+SQLite 端到端 `prototype_engineering_e2e` 3 例）。**B07 已交付真实增量与跨重启恢复**（BASE-04 §12 十三步端到端 `incremental_evolution` 4 例 + Golden 子进程 GP-E18 `all_steps_completed:true`；`journal_restart_recovery` 6＋`external_edit_recovery` 4 锁跨重启恢复与幂等；Project Baseline 真冻结 `project_baseline_freeze` 8＋`project_store` 9 落库回读）。**B08 已交付三协议接线**（REST／CLI／MCP 复用同一 `ExecutionAdmission`、投影同一 `AdmissionStatus` 字段集，`cli_rest_parity` 实证 CLI↔REST 同一 execution 事实）。**B09 已交付前置闸门链贯通到真实 Worker Build/Test 的机制**（`worker/command_policy.rs` 白名单/禁 shell/env 过滤/根约束、`worker/process.rs` 经 `command-group` 独立进程组真实执行与树回收、`worker/local_process.rs` 先策略后 spawn、`examples/taskflow/src/e2e/phase5_verification.rs` 用 `LocalWorker` 真跑 cargo 并**据真实退出码**判 VERIFIED——文件存在不冒充构建、真实 cargo 失败不产 VERIFIED／Project Baseline，`worker_process_tree`/`worker_command_policy`/`worker_output_limits`/`phase5_*` 正反例绿）。**仍缺：带网络依赖的重型生成工程全量构建与 Server 生产 worker 后台守护循环（属 B10／B12）** | OPEN（类型子项 + Ownership 三类 + 能力入口 + 真实增量/跨重启恢复/Project Baseline + 三协议接线 + 真实 Worker Build/Test 机制已交付；重工程全量构建与生产守护循环待 B10／B12） |
| R-5 | **B07 已交付其登记范围**：追踪边由实际 Requirement／Model Revision／Mapping／Artifact 身份产生并经 SQLite 回读（`trace_chain_integrity` 4＋`real_traceability` 2），查询限制租户／项目且环有界，覆盖率由真实边与真实需求分母计算（Golden 子进程 `coverage_rate_percent:100.0`／`total:8`／`covered:8`／`edges:10`／`integrity_issues:[]`，无来源基础设施归类 `infrastructure_unsourced`），旧的硬编码假边／假覆盖率反证守卫已修好并生效 | CLOSED（B07，2026-12-20；仅指「真实资产追踪 + 范围/深度限制 + 准确覆盖率」这一登记范围，REST/CLI/MCP 协议暴露属 B08、phase5 真实构建验证属 B12，不在本次关闭范围） |
| R-6 | 继续使用既有 Error Catalog／兼容矩阵，真实性能与完整 M8 证据待 B12；不以历史数字作为当前 SLA | OPEN |
| R-16 | **已按 B04 三项出口关闭，关闭范围仅限「Requirement Model 与 Baseline 的产品能力未在真实场景端到端验证」这一条**：①类型注册——`examples/taskflow/src/schemas.rs:50` 的 `taskflow.requirement` 经 `examples/taskflow/src/application/assets.rs:91-106` 按 `ModelLayer::Requirement` 注册进 `ModelTypeRegistry` 并持久化契约，单测 `requirement_contract_carries_scene_extension_fields` 核对字段／必填／引用落点；②真实场景——`crates/modlattice-runtime/tests/taskflow_scene_e2e.rs` 15 passed（GP-11～14 回读＋空成员／错摘要／非 COMMITTED／跨模型／未确认五类负例整体回滚）与 `examples/taskflow/tests/requirement_baseline_flow.rs` 2 passed（重开数据库读回需求资产、独立内容类型与两组基线成员），场景能力经 `scene_invoker` → 核心 Handler → Executor，不返回自造 JSON；③GP 回归——`bash scripts/check.sh` 退出 0（1785 passed／0 failed）、`cargo run -p taskflow --bin taskflow-golden-project-e2e` phase1～4 ✓ 且 `requirement.baseline` 成员 9／`model.baseline` 成员 3 为真实 `BaselineId` | CLOSED（B04，2026-12-20；不回写历史 F7 为当时已覆盖，F3／F5 机制证据照旧有效；phase5 工程验证、真实构建／测试与 Project Baseline 仍属 B06／B07／B12，不在本次关闭范围内） |
| R-003／R-006 | B01 已拒绝缺可信旧摘要的 SAFE_UPDATE／创建冲突；**B06 已交付**真实 Mapping（Model／Prototype 分表持久化 `mapping_store`+`0011`）、安全根目录（cap-std `RootedFs` 拒符号链接/根外/`create_new`）、Generated／UserOwned／Hybrid 三类 Ownership 与 `ContentDigest::of_bytes` 统一摘要、Prototype Registry 以 SQLite 为权威（`prototype_store`+重启回读）、删除 TaskFlow MiniJinja+`fs::write` 旁路走正式入口；**B07 已交付真实增量演进与跨重启恢复**（§12 十三步端到端 + ChangeSet 真实分类/rename + 冲突 resolver 授权细化不覆盖用户编辑 + 追加迁移不删旧库）。**B08 已交付三协议受理接线**（REST／CLI／MCP 复用同一 `ExecutionAdmission`，详见 R-3 CLOSED） | CLOSED（B08，2026-12-20；计划 §七 R-003／R-006 关闭条件「B06／B07 实盘和冲突负例通过」已由 B06／B07 满足（Mapping／RootedFs 安全生成／Ownership 三类／真实增量与跨重启恢复＋冲突负例），当时额外登记的「协议接线」子缺口由 B08 关闭；Linux Worker 真实进程隔离与 phase5 真实构建仍属 B09／B12，不在本条范围） |
| R-007 | B03 原子终态／输出／Evidence；**B06 已接通 Generation JSONL 主记录（`GenerationJournal`）+ 可重建 DB 索引（`generation_store`/`0010`）**；**B07 已交付 Workspace JSONL 恢复主记录与故障恢复贯通**（`operation_id` 串 Started/Completed/Failed、末尾撕裂行诊断、中部坏行判完整性问题、DB 索引可从 Journal 重建不反向覆盖、恢复前查当前字节保留用户后续编辑、重放幂等——`journal_restart_recovery` 6＋`external_edit_recovery` 4）。**B08 已交付三协议状态投影接线**（REST／CLI／MCP 投影同一 `AdmissionStatus`，含恢复语义）；**B09 已交付进程树侧确认的状态机能力**（`dispatch.rs` `confirm_cancelled` CAS `CANCEL_REQUESTED→CANCELLED` + `CANCELLED_WHILE_RUNNING_CODE`、`mark_needs_recovery` `RUNNING→NEEDS_RECOVERY` 非终态，`RunningProcesses` 登记表让 RUNNING 取消真打断进程组，`modlattice-local` 宿主共享该登记表；`worker_process_tree` 证孙进程真消失、`running_cancel_signals_live_process_group` 证取消打掉在飞进程）。**仍缺：启动扫描无存活进程的 RUNNING→NEEDS_RECOVERY 的生产守护循环（属 B10／B12）** | MITIGATED（生成与 Workspace 侧落库＋跨重启恢复已通；协议状态投影 B08、进程树取消确认与 NEEDS_RECOVERY 状态机 B09 已交付；硬件掉电／`fsync` 边界单列不关闭） |
| R-008／R-11 | **B09 已按平台报告真实进程树和文件隔离**：`worker/process.rs` 经 `command-group`（unsafe 全封装库内、项目零 unsafe）在独立进程组真跑，超时/取消对**整组** SIGKILL + `wait` 回收——`worker_process_tree` 3 例用 `sh` 造两层树、**组长与孙进程 `ps -p` 均查不到**；`command_policy` 白名单/禁 shell 拼接/绝对路径拒绝/根约束+`canonicalize` 拦符号链逃逸/env 白名单剔离宿主秘密（`worker_command_policy` 6+内联 7）；`worker_output_limits` 3 例日志洪水不突破上界且两线程并行排空防死锁；`linux_sandbox.rs` 探测 bwrap/namespace 且**缺则 fail-closed 拒任务**（`fails_closed_when_not_ready`/`non_linux_probe_reports_not_ready`）。Local 受控进程不冒充 Server 沙箱（`local_process.rs` 模块文档明示） | OPEN；Linux 环境 BLOCKED（macOS 上 `LinuxSandbox::detect`=NotLinux、execute fail-closed→真实跨租户 OS 隔离 `NOT_EXECUTED`，不降级为通过；内存硬限/细粒度网络/容器/宿主崩溃断电父死子随均未宣称） |
| R-010 | B01 去除固定验证成功、合成 Project Baseline／证据计数通过；完整 GT／GP-E01～18／真实前后端构建、浏览器和增量待 B12 | MITIGATED 止血，不等于 M8 |
| R-12～R-15 | 继续升级／新增内容触发金标、引擎及往返／错误分类正反回归；不得一次测试后永久关闭 | 持续纪律 |

> **2026-12-21 追加更正（B12-0 治理对齐，计划 r2 §十一 A1）**：上方 §现行实施事实尾句「B10～B12 未完成」需按 r2 口径重读——
> **B10 整批 SUPERSEDED**（存储收敛 SQLite-only，PostgreSQL 方案作废，不计入完成定义；残余转为三条可执行缺口：
> 单库跨租户逐路径越权负例门禁、业务饱和下的控制路径可用性、SQLite `VACUUM INTO` 备份恢复取证）；
> **B11 三切片已交付但整批未完成**（Local 宿主端点接线、统一 `ErrorResponse`、生成工程前端接 `LocalWorker`、
> Prototype Registry 侧检索获取、`--reuse` 摘要接 GP-E13 Journal）；**B12 未开始**。
> 另 `modlattice/docs/implementation/B01-evidence.md`／`B03-evidence.md` 已于 2026-12-21 补建为**汇总索引**
> （结论原本散在 F1～F7／CI-evidence 与本节，不新造证据）；预检侧 `remote_mcp_lifecycle` 已改指 B08 真实用例。
>
> **2026-12-21 再追加（计划 §十一 A2）**：B11 剩余中的「Local 宿主端点接线」与「统一 `ErrorResponse`」两项
> 已闭合（八个读侧端点接 `modlattice-runtime/src/queries.rs` 的真实端口、非法查询参数回契约体，
> 取证见 `B11-evidence.md` §1），但**出口判据里的浏览器端到端回读仍未做**，故 B11 仍记为整批未完成；
> 本批不涉及风险关闭：上方列举的三项 B10 残余缺口（尤其**单库跨租户逐路径越权负例门禁**，属 R-2／R-9
> 存储收敛后的唯一隔离防线）**仍全部未闭合**，继续由计划 §十一 A3 跟踪；盘点结果还需更正一处口径：
> **除 `tenants` 与 `dispatch_queue` 外，单库业务表均无 `tenant_id` 列**，仓储端口也不带 `TenantId`，
> 故 §一 所述「显式 `tenant_id` ＋ 应用层强制作用域」在仓储层尚未成立（仅内容目录根作隔离）；
> A2 的用例只证到**主体级**可见性（审批按 approver 过滤），不构成本节所指的租户隔离证据。
>
> **2026-12-21 再追加（计划 §十一 A3）**：上方「三项 B10 残余缺口……仍全部未闭合」需按分项重读——
> ① **单库跨租户逐路径越权负例门禁**、② **业务饱和下的控制路径可用性** 两项**已闭合**
> （取证见 `modlattice/docs/implementation/B10-evidence.md` 追加节：`tenant_scope_gate` 7 例 +
> `control_path_under_saturation` 5 例 + `rest_read_side_flow::execution_reads_stop_at_the_tenant_boundary`
> 真实 HTTP + 禁令 13 源码门禁 + **4 次反向变异**证明门禁会咬人）；
> ③ `VACUUM INTO` 备份恢复取证**仍未闭合**，改由计划 §十一 A6 跟踪。
> 落库事实同步更正：自 `0015_tenant_scope` 起 **`executions` 表带 `tenant_id` 列**（配
> `ix_executions_tenant`／`ix_dispatch_tenant` 两条下推索引），协议读侧只经 `get_scoped`／`list_scoped`，
> REST 租户权威只来自已验证会话或宿主配置（客户端自报 `x-tenant` 不再参与判定）——
> 故上方「仓储端口也不带 `TenantId`」对**执行读路径已不再成立**，但对
> `projects`／`models`／`approvals` 等根表**仍然成立**（本批刻意不给无权威来源的表挂空列，属装饰性隔离）。
> 新增四条残余（均 OPEN，共同构成 R-2／R-9 存储收敛后的应用层单层防线）：
> **① 幂等键全局唯一且 `Reuse/Conflict` 只过主体级授权** → 跨租户同键存在可观察信道（已由
> `idempotency_key_namespace_currently_spans_tenants` 钉住现状而非宣称合规，真正的键命名空间隔离待 B13）；
> **② 根表无租户列亦无租户来源**（kernel `ExecutionContext` 不携带 `TenantId`），当前唯一隔离是
> 内容目录根 tenant／project；**③ MCP 的 `tenant` 来自工具参数（缺省 `local`）而非会话绑定**
> → 多租户 Server 上不构成隔离，契约描述已如实标注；**④ `ServerAssembly` 未声明 `tenant_authority`**
> → Server 同步执行记账落 NULL（无主行，作用域读一律不可见）且 REST 逐端点仍为骨架，
> 故 A3 的读作用域闭环目前**只在 Local 宿主 + REST 会话上成立**。
>
> **2026-12-21 再追加（计划 §十一 A4）**：B12 实施项 3「GT 真实化」**已闭合**——
> `examples/taskflow/tests/functional_tests_gt.rs` 不再断言模板字符串是否 `contains`，而是经
> `modlattice-runtime` Worker 的受控执行真跑生成工程，消费其落盘的运行事实（生成工程自己按 GT 逐条写
> JSONL 观测报告 ＋ Playwright JSON 报告），由平台侧 `examples/taskflow/src/e2e/gt_report.rs` 的矩阵
> （期望值逐条取自计划 §六，不从报告反推）判定；13 条 GT 的 API／DB 维度与其中 11 条的浏览器回读维度
> 取得逐条运行证据，平台生成链与生成工程业务测试**分开记录**（见 `B12-evidence.md` 追加节）。
> 上方 A2 所述「出口判据里的浏览器端到端回读仍未做」现由本批闭合（GT-002／005／006／007 的 UI 口径
> 已补齐生成侧用例）。
> **但 B12 整批仍为部分完成**：实施项 1（全链路＋REST/CLI/MCP 端到端＋OpenAPI）、2（用户文档六类）、
> 4（多租户强制＋审批门＋审计回读）、5（恢复用例）、6（P0 验收结论）均未完成，故**不推进 B12 VERIFIED、
> 不宣告 P0 阶段验收成立**。
> 本批新增三条残余（均 OPEN，不改变 R-3／R-4／R-5／R-003／R-006 现状）：
> **① GT 真跑是环境开关驱动而非常驻门禁**——默认 `scripts/check.sh` 只跑结构对口与「未执行＝NOT_EXECUTED」
> 口径，13 条通过结论只在 `MODLATTICE_TASKFLOW_REAL_BUILD`／`_REAL_UI` 打开且取证目录存在时成立，
> 该目录（`.verify-taskflow/`）已 gitignore，属本机证据而非可交接产物；
> **② 浏览器真跑依赖预装 `node_modules` ＋ Chromium ＋ `reuseExistingServer`**，且 `environment-check.py`
> 的 Node 版本项仍因本机 Node 24 非 22 判 BLOCKED，故此维度**不是零配置可复现**；
> **③ Playwright 虽经 Worker 受控执行，但仍未接入 GP-E14～E16 的 Build/Test 证据链与 GT 事件链**
> （执行事实落 JSON 取证件，不落平台事件表）。另记一次复跑自证：A4-6 期间真跑连续 RED，分别由
> 「`GEN_DIR` 指向非本轮渲染输出目录」被漂移门禁拦下、以及生成用例 `toHaveCount(await rows.count())`
> 自比竞态被浏览器真跑抓出——两者都说明**旧的字面量断言此前无法发现这类缺陷**；模板已修，修后的全绿复跑
> 一度因**本机磁盘写满**（`df` 可用 238 MiB、panic `Os { code: 28, StorageFull }`）而 RED（属环境阻塞，
> 不是假通过：平台将空报告判为 13 条 NOT_EXECUTED），经授权清理可再生 `target` 后已取到
> **7 passed／EXIT=0 ＋ 双维度 13/13 PASSED**（见 `B12-evidence.md` §A4-7）。
>
> **2026-12-21 再追加（计划 §十一 A5）**：生成工程**前端四步已接 `LocalWorker` 受控执行**，且 VERIFIED
> 改为**全维度判定**（`verified_scope=backend-cargo-and-frontend`，后端 build／test ＋ 前端
> typecheck／vitest／build／playwright 六类真实退出码全 0，缺任一步即不产 VERIFIED 也不产 Project Baseline）；
> **旧摘要的权威来源换成平台持久 `GenerationJournal`**（JSONL 主记录 ＋ `generation_records` DB 索引），
> 驱动侧 `.render-record.json` 摘要通道退役并由结构门禁守住（18 类证据基线未扩容，Journal 事实并入 GP-E13）。
> 取证为实跑：Journal 侧 26→52 行（26 `CREATED` ＋ 26 `UPDATED`）与三类拒绝现场（外部编辑／删主记录／回填后
> 仍拦，且**失败轮次不登记**）；前端侧四步全 0 ＋ Playwright `stats.expected=9` ＋ 注入类型错误后
> `frontend-typecheck` 退 2 拉低全维度判定（见 `B12-evidence.md` 追加节）。
> **本批新增四条残余（均 OPEN）**：① 前端真跑仍靠环境开关驱动，默认核心门禁只产「不产出结论」；
> ② **Worker 放行面按首参而非语义**，`npx` 已收窄为四个子命令但子命令参数仍自由，且 Playwright 自提的
> `cargo run`／`npm run dev` 属策略外**孙进程**，不受 `LocalWorker` 白名单约束；
> ③ Journal 主记录与产物同处一个数据目录，防的是驱动侧旁路而非已持有仓库写权限的实体；
> ④ `generation_records` 仅为索引，备份恢复与跨实例回读属 A6。另记两次现场修正：取证目录一度误建在
> `modlattice/.verify-taskflow/`（cargo workspace 之内），导致生成工程 `cargo` 报「believes it's in a
> workspace when it's not」与 Playwright `webServer … Exit code: 101`；以及三个门控用例共用同一份磁盘工程
> 并发跑时被变异注入互相污染——两者都按真实成因修正（移出 workspace ／ 加串行锁＋RAII 清理）而非改判定口径。
>
> **2026-12-21 再追加（计划 §十一 A6）**：上方 A3 节登记的「③ `VACUUM INTO` 备份恢复取证仍未闭合」
> **本批闭合**（残余范围见下），且 R-010／B12 的「GP-E01～18 逐项内容验证」一面同时落地：
> 十八份证据由 `examples/taskflow/src/e2e/evidence_audit.rs` 做**三层独立门禁**（逐份内容必填／非占位／取值自洽、
> 跨证据同一事实相等且断链**双侧记账**、GP-E13 产物逐个回磁盘重算 `ContentDigest::of_bytes` ＋ 证据里的资产坐标逐个回仓储读回），
> `missing`（缺席）与 `findings`（失败）严格分离——**没跑出来的东西不计入通过**；
> 备份侧 `tests/golden_backup_restore.rs` 证到「快照 → 复制到事先为空的独立实例 → 主实例四个存储对象整体移入
> `primary/retired/` → 仅靠恢复实例解析全部引用（66 坐标＝47 模型＋19 修订、Journal 26/26、`plan_hash`、
> Project Baseline `frozen_digest`、10/10 追溯边）＋ 全空实例反证 ＋ 篡改内容对象报 `DIGEST_MISMATCH` 且
> `load_revision` 拒绝」。取证见 `modlattice/docs/implementation/M8-evidence.md` 与 `B12-evidence.md` 追加节。
> **本批修出的一处真实缺陷（非门禁口径问题）**：`phase2_modeling`／`incremental` 按
> `skeleton["elements"]`／`["entities"]` 取骨架，而平台 `DomainModelSkeleton` 实际序列化为
> `businessObjects/domainEvents/dataContractFields/verificationContracts`——键名不存在时被
> `.as_array().unwrap_or_default()` 静默吞成空清单，GP-E05／E06／E07／E18 的骨架字段因此长期是**空壳却判通过**。
> 现改为按平台类型反序列化（`deny_unknown_fields` 使形状漂移 fail-closed）＋ 零元素直接报错。
> **结构性缺口按事实修在实现**：备份范围原为「`repo.db` + `content/`」，不含 Journal 主记录所在的状态目录
> ⇒ `backup_store.rs` 加 `STATE_DIRS = [".modlattice"]`，并在 **ADR-014 追加「修订记录 AMEND-2026-12」**
> （历史裁决正文未回写）。
> **本批新增残余（均 OPEN，不得由「A6 已闭合」推断 M8／B12 达成）**：① 十八份 GP 证据**未写入平台
> `execution_evidence` 表**（`EvidenceRepository::register` 未被 E2E 链调用），故 REST 执行日志端点看不到这批交付证据；
> ② 备份恢复是**同机不同目录**，跨主机搬运／跨 SQLite 版本／跨结构版本（旧快照前滚）三类场景未验，
> WAL 伴生文件本身不入快照（依赖 `snapshot()` 内先行 `wal_checkpoint(TRUNCATE)`）；
> ③ `repo.db` 页损坏的负控由 `sqlite_recovery.rs` 负责，本批只注入内容侧篡改；
> ④ 审计取值词表（`compatibility_label`／`verified_scope`／骨架类型名）硬编在 `evidence_audit.rs` 内，属**刻意耦合**
> （上游改名应打红审计而非被兼容掉）；⑤ 18/18 只在 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 下成立，
> 默认核心门禁仍是 **15/18 且判失败**（GP-E14／E15／E16 需真实 cargo ＋ Node 工具链）。
>
> **2026-12-21 再追加（计划 §十一 A7）**：上方 A1 节登记的 B11 剩余项中，「Prototype Registry 侧检索获取」
> **已闭合**——且不是只补字段：新增 `PrototypeRegistryRepository::publish_version` 作为进入 `PUBLISHED`
> 的唯一入口（`save_version` 只能插入，重复键 `AlreadyExists`；定义行权威状态未达 `VALIDATED` 一律
> `Conflict(PrototypeState)`，未登记坐标 `NotFound`），SQLite 侧用条件 `UPDATE` ＋ 影响行数校验使重放发布
> 也被拒；读侧新增 `AssetQueryPort::prototype_package` 与 `GET /api/v1/prototypes/:id/versions/:version/package`
> （只回描述符不回包正文，MLT-14-02 §7.5）；taskflow phase3 不再从源码 `prototype/` 取资产，而是包正文入库后
> 由 `package_ref` 解析资产根、拿**登记摘要**做比对基线（旧缺口正是「装载方自算再自己对照」）。
> 取证：`modlattice/docs/implementation/B12-evidence.md` 与 `B11-evidence.md` 的 A7 追加节（两现场 18/18 ＋
> 只读连接回读库内 `prototype_definitions.status`／`prototype_versions.release_status` 均为 `PUBLISHED`，
> 且两侧包摘要跨运行相等）。
> **本批新增残余（均 OPEN，不得由「A7 已闭合」推断 B11 整批完成或 B12 可判 VERIFIED）**：
> ① **发布无写侧治理端点**——只有仓库端口能发布，REST 缺 `POST /prototypes/{id}/publications`，
> 因此“谁在什么授权下发布”没有可验链路（属 R-4 能力边界与 A2 写侧收口范围）；
> ② **包正文不在平台内容寻址存储内**——`package_ref` 仍是本地存储根下的相对路径，无受控内容接口／
> 远程拉取，跨主机搬运原型包未验；
> ③ **新增持久对象落入备份范围之外**：A6 的快照集是 `repo.db` ＋ `content/` ＋ `.modlattice`
> （`backup_store.rs` 的 `DATABASE_FILE`／`CONTENT_DIR`／`STATE_DIRS`），而 A7 把包正文写在
> `prototype-packages/` 下 ⇒ 仅有库行而无该目录的快照，恢复后 `package_ref` 能解析但取不到正文
> （**尚未因此改代码**，按事实登记，需与 A6 残余②合并裁决是否入快照）；
> ④ 包内容完整性只在装载时比对，登记后包目录被外部改动的定期巡检未做（A6 的 `DIGEST_MISMATCH`
> 只覆盖 `content/` 下的模型对象）；⑤ `PrototypeLoader` 仍从本地文件系统包根取资产，未接 URL ／注册中心拉取；
> ⑥ **测试一次性目录的唯一性仍是各测试自实现的约定而非共享基设**：A7-6 修掉的 `taskflow::support::DataDir`
> 缺 `std::process::id()` 即是一例（并行测试二进制算出同名目录 ⇒ 共库跑迁移）；
> `modlattice-runtime/tests/contract_validation.rs` 的 `modlattice-f6-contract-` 同样不带 pid（当前前缀全仓唯一
> 且仅单个测试二进制使用，故属潜在而非现实冲突）；未收敛为共享夹具前，`cargo test --workspace` 并行下仍可能重演。

> **2026-12-22 追加（主计划阶段 8 · C9，部分承接 ⑥）**：`contract_validation.rs` 的 `Sandbox::new` 目录名已补
> `std::process::id()`（形如 `modlattice-f6-contract-<pid>-<tag>-<seq>`），与同 crate 其余夹具（`integration.rs`
> 等均已带 pid）同源收敛；`cargo test -p modlattice-runtime --test contract_validation` → **4 passed**。
> 至此 ⑥ 点名的两处具体碰撞信道（taskflow `DataDir` A7-6 已修、runtime `contract_validation` 本批已修）均已消除。
> **但「各测试自实现临时目录、未收敛为共享基设」这一结构性关切仍未闭合**——全仓仍有十余处测试/内联夹具
> 各写各的 `temp_dir`，本批未抽公共夹具，故 ⑥ 保持 OPEN（由「潜在冲突」降级为「已点名信道已封堵，基设统一待续」）。

> **2026-12-21 再追加（计划 §五 B12 实施项 1～9 逐条对表）**：§十一 A 组七片已全部闭合，
> 但 A 组是按出口判据列的切片，**不等于 §五 B12 九个实施项的逐条状态**。本轮把九项逐条对到
> 已存在的真实用例（落点见 `modlattice/docs/implementation/B12-evidence.md` 对表节）：
> 1／2／3／4／9 已闭合，7 属 B 组环境阻塞，5／6／8 **仅部分闭合**，新暴露三处本机可闭合缺口
> （登记当时均为 OPEN，下列逐条标注当日进展）：
> **B12-T1 标签增量后未重跑原有 GT**——`incremental_evolution.rs` 全文不引用 `GT-`／`functional_tests`，
> 而 §五 B12 实施项 5 后半句明确要求「增量后重跑原有 GT 并确认旧数据仍存在」；现只有
> `tag_incremental_runs_thirteen_steps_and_preserves_prior_data` 守住了后半句的旧数据部分；
> ——**本日已承接**（转 MITIGATED，门控下成立）：新增
> `examples/taskflow/tests/functional_tests_gt.rs::gt_suite_is_rerun_after_the_real_tag_incremental`，
> 真跑现场为增量前后各一轮、两轮退出码均 0 且 13／13 `PASSED`、两轮 `stdout_digest` 不同
> （`EXEC-GT-T1-BEFORE／AFTER`，取证 `a8-evidence/gt-verdict-rerun.json`）；保留边界：该重跑属
> `MODLATTICE_TASKFLOW_REAL_BUILD` 门控（默认核心门禁不产出结论），且增量跑在独立宿主上、
> 生成工程不因而重建，故证的是「平台增量与既有 GT 不相互破坏」而非「带标签的新工程仍跑对旧 GT」
> ——后者需先把增量接到 phase4 渲染链，仍 OPEN；
> **B12-T2 rustdoc 断链未入门禁**——`scripts/check.sh` 的 `cargo doc --workspace --no-deps` 未加
> `-D warnings`，本轮实测仍有 7 个目标共 **23 条警告**（`modlattice-mcp` 14、`taskflow` 4、
> desktop／security／schema／repository／cli 各 1）不阻断，所以历史上「六步全绿」的说法
> **不包含** rustdoc 断链已收口；
> ——**本日已承接**（转 MITIGATED）：23 条警告逐条修除（19 条补全真实可达链接路径、
> 4 条因目标本就不可达（feature 门控的 `run`、两处链到私有项、一处 rustdoc 不支持的
> glob 链接）改为纯代码文本），**无一处 `#[allow]` 静音**，且 20 个源文件 22 行全为文档注释；
> `scripts/check.sh` 第 5 步现为
> `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`，断链自此阻断而非仅记录；重文档化现场
> 为零警告（见 `B12-evidence.md` T-2 节）。保留边界：`cargo doc` 只跑默认 features，
> `modlattice-desktop --features desktop` 的 Tauri 树文档未进 `-D warnings` 范围（属 B 组 Desktop job）；
> **B12-T3 验收清单与必需项判定缺失**——计划点名的新增件 `scripts/tests/test_acceptance_manifest.py`
> 不存在，`evidence.py` 无「必需 job／资产缺失 ⇒ 总验收 BLOCKED／FAILED」机制（只能逐份人工对表）。
> ——**本日已承接**（转 MITIGATED）：新增 `modlattice/scripts/acceptance-manifest.py`＋同名 JSON 清单
> （18 个必需 job／34 项必需资产）＋23 例自测，`scripts/check.sh` 逐步写 `target/gate/steps.tsv` 并在
> 末尾出判定；本机实测「无记录⇒BLOCKED、退出码 2」（现场 `NOT_RECORDED 12／BLOCKED 6／OPEN_LEGACY 18／
> PASSED 16`）；判定 BLOCKED 不让核心六步变红，但也不再声称总验收已过；
> **新登记残余（OPEN，B12-T3b）**：`B02`～`B11`（除 `B12`）、`P2-1`／`2`／`4`／`5`／`6`／`7`、`P4`、`P5` 共
> **18 份早期证据文档缺 `execution_id`／`commit_id` 绑定**，需逐批回补或明确归档豁免（伪造绑定不算闭合）。
> 三者不得由「A 组已清」推断已覆盖；T-1／T-2／T-3 已于本日承接，仍 OPEN 的是 **T-3b**，B12 整批仍不达 VERIFIED。

> **2026-12-22 追加（B12-T3b 承接，转 MITIGATED）**：先逐份勘察 18 份早期证据文档的真实身份记录
> （取证脚本 `.verify-taskflow/b1-probe.py`，该目录被 `.gitignore` 排除，故本节同时写明可复核动作：
> 每个十六进制串都过 `git cat-file -e <sha>^{commit}`，并排除工具链横幅哈希），
> 其中 **10 份（B02～B09、B11、P2-1）确实记了可验证的基础 HEAD**，只是未用 `commit_id` 字段名也
> 没有可与运行台账对账的 `execution_id`；另外 **8 份（B10、P2-2／4／5／6／7、P4、P5）无任何可验证身份**
> （P2-2 甚至只有早于仓库首提交 `635c1de`（2026-12-19）的 `2026-02-14` 日期占位）。
> 处置分两路，**均以不伪造历史运行的前提执行**：
> ① 新增只追加的运行台账 `modlattice/docs/implementation/RUN-LEDGER.md`＋`scripts/run-ledger.py`
> （从每轮 `CI-evidence.md` 抽取 `execution_id`／`commit_id`／`worktree_digest`／汇总数字，必需字段缺
> 即拒绝写盘；`check.sh` 在 evidence 步后记 `run-ledger` 步），`scripts/acceptance-manifest.py` 新增
> `execution_ref` 交叉核对——文档声称的编号必须在运行台账里查得到，否则判 FAILED；
> ② 10 份复补到该机制下的真实运行 `EXEC-b7a8ef8-70077-162722`（`commit_id b7a8ef8`，
> 2167 passed／0 failed），并明写「不追溯当年那次运行的日志，只证明本文所述内容在该轮覆盖下
> 仍成立且可回读」；
> ③ 8 份原始工作树不可复原的早期阶段报告按下列编号**归档豁免**（判 `EXEMPT`，不计入通过也不阻断，
> 而是从 M8 必需资产集里除去）：`B12-T3b-EX-1`＝B10-evidence.md（整批 SUPERSEDED）、
> `B12-T3b-EX-2`＝P2-2、`B12-T3b-EX-3`＝P2-4、`B12-T3b-EX-4`＝P2-5、`B12-T3b-EX-5`＝P2-6、
> `B12-T3b-EX-6`＝P2-7、`B12-T3b-EX-7`＝P4、`B12-T3b-EX-8`＝P5（均为阶段 2～5 时期的实施报告）。
> 豁免不是“过关”：这 8 份的当时结论已不再作为验收依据，需该时期细节时以绑定完整的
> B01～B12／F1～F7 与每轮 `CI-evidence.md`／`RUN-LEDGER.md` 为准；而判定器会校验文档内的豁免标记
> 与本台账的编号两处齐全，缺任一处直接判 FAILED（自宣布的豁免不算豁免）。
> 承接现场：本轮 `bash scripts/check.sh`（`.verify-taskflow/a11-check.log`）退出码 0，
> `target/gate/steps.tsv` 13 行全 PASSED（含新增的 `run-ledger` 步）；总验收合计由
> `{PASSED 28, BLOCKED 6, OPEN_LEGACY 18}` 变为 `{PASSED 39, BLOCKED 6, EXEMPT 8}`——
> **`OPEN_LEGACY` 归零**（+10 复补转 PASSED、+1 `run-ledger` job），剩余 6 项全是环境／外部阻塞；
> 负控在真实文件上做了三次临时扰动（改文档内编号、改台账编号、把运行台账里的编号改名）均判退 1，
> 逐字节还原后复判回到基线（`.verify-taskflow/b1-negative.log`）。
> 边界：复补只把早期结论重新锚定到一次可回读的新运行，**当年那批运行的原始日志永久不可取证**；
> 8 份豁免是永久性的，阶段 2～5 时期的实施细节自此不再拥有验收级证据。B12 整批仍不达 VERIFIED
> （实施项 7＝CI 按环境划分并真跑，属 B 组环境阻塞）。

无 git remote／外部 CI、当前 Node 24 非 Node 22、无 Linux 环境属于未取得证据，不降级为 ignored 后判通过。
Tauri 原生窗口仍 `NOT_EXECUTED`（需图形会话，CLI 存在与 feature 编译门禁均不能替代）；
**2026-12-21 更正**：原句把「原生窗口与 Remote MCP 生命周期」并列为尚未实现已失真——
Remote MCP 生命周期由 B08 的 `modlattice-mcp/tests/remote_mcp_flow` 真实覆盖，预检已改为直接跑该用例并实测
**PASSED（2 passed／0 failed）**；「未配置 PG 17 只读预检 DSN」一项随存储收敛作废，不再列为未取得证据。

> **2026-12-22 追加（B12-T7b，MLT-ADR-031，OPEN→MITIGATING）**：实测确认总验收 `PASSED` 在当前门禁代码下
> 不可达的根因**不只是环境**，还有**记录入口缺失**——`acceptance-manifest.json:30-33` 把 `tauri-native-window`、
> `remote-ci` 列为 `required:true, external:true`，但 `scripts/check.sh` 对二者**无任何 `record` 分支**
> （仅 `linux-sandbox:148-156`、`node22-browser-baseline:158-167`、`taskflow-real-run:169-173` 有门控入口）；
> 且 `p0-environment:39-42` 在 `set -euo pipefail` 下会因 `environment-check.py:85-87` 的 `tauri_native_window`
> 恒 `NOT_EXECUTED` 使预检非零退出而在 `record` 前**中断整条门禁**。MLT-ADR-031 采「补真实记录器」而非降级：
> 为 remote-ci 增 `MODLATTICE_GATE_REMOTE_CI`（仅 `GITHUB_ACTIONS=true` 记 PASSED）、为 tauri 增
> `MODLATTICE_GATE_TAURI_WINDOW`（仅真窗口 smoke 用例存在且通过才 PASSED，否则 BLOCKED），并把 p0-environment
> 改为捕获退出码按 `status` 三态记录。**边界**：本项仅移除「任何环境都无法翻绿」的死锁，不改变本机结论——
> 无 remote/CI、无图形会话、非 Linux、Node 24 仍使这四项真实判 BLOCKED，`acceptance-manifest` 本机仍 BLOCKED；
> 建 tauri native_window smoke harness、接入真实 remote、备 Linux runner 与 Node 22 仍是未取得证据的实施项。

> **2026-12-23 追加（B12-T7b 跟进，逐句实测后只改一项措词）**：上面末句的四个实施项里，
> 「建 tauri native_window smoke harness」**已完成**：`crates/modlattice-desktop/tests/native_window_smoke.rs`
> 与其 `src/smoke.rs` 装配已入库（`f85c264`），记录器只认「用例真执行」且对 0 executed 判红（`066ee7e`）。
> 同时纠正一项早期措词：本机实测 `cargo tauri --version` 退 **0**（`tauri-cli 2.12.3`）、预检输出
> `tauri_cli_detected PASSED` → 真窗口卡住的原因从来不是 CLI，而是 harness 未写，现已写。**仍成立的阻塞**只剩
> 「真跑需用户图形会话许可」：默认门禁不弹窗口（真窗口用例带 `#[ignore]`，仅经显式 `-- --ignored` ＋
> `MODLATTICE_GATE_TAURI_WINDOW=1` 执行），本批**未跑**、`tauri-native-window` 仍 NOT_RECORDED；
> 接入真实 remote、备 Linux runner 与 Node 22 三项依旧未取得证据。

> **2026-12-23 追加（B12-T7b 第二项跟进，阶段 3「聚合」的触发入口）**：上面两个跟进都没覆盖同一形状的
> 最后一块：`modlattice/scripts/steps-merge.py` 全仓无调用点，多 runner 那一份合并结果从来不会被产生
> （`acceptance-manifest.py` 只在 `check.sh:251` 对单宿主跑一次）。本批已补 `scripts/steps-aggregate.py`
> 与 `ci.yml` 的 `gate-aggregate` job（`6c5fb05`／`749ee40`）：`if: always()` 保证 FAILED 轮次也被合并、
> download pattern 覆盖全部 record producer、断言同时要 `verdict=PASSED` 与 `exit_code=0`。
> 本机真数据实跑仍是 `AGGREGATE_EXIT=2`／`verdict=BLOCKED`，**不改变任何计数**；本批只是把「等真
> runner 就位时还得先补聚合」这一项从台账里摘掉。

## 七、MCP 工具面验证轮新增登记（2026-12-23）

> 本轮为纯测试/文档轮（不改生产代码），在验证 33 个 MCP 工具面时逼出一条真实缺口。
> 编号续 §五 的 `R-nn` 序列（R-12～R-16 已占用，故取 **R-17**）；§一 的 `R-006` 是
> 「增量生成覆盖用户代码」且已于 B08 CLOSED，与本条无关，不得混用编号。

| ID | 风险 | 现状 | 缓解/前置 | 触发条件 |
|---|---|---|---|---|
| R-17 | `execution.*` 受理路径以 `ActorType::System` 落库，accept 期不做 §8.2 授权：MCP 网关把真实 `McpClient` 的 `actor_id` 交进 `AdmissionCommand`，但 `AdmissionCommand` 无 `actor_type` 字段，`DispatcherAdmission::to_accept_command`（`modlattice-runtime/src/dispatch.rs:703`）硬编码 `ActorType::System`，`Dispatcher::accept`（:192-259）只做载荷/预算准入即落库入队。任何按 `actor_type` 判定「是否受委托主体」的下游一律看不见委托约束 | **受理期已绕过、执行期无越权后果**（本轮实测）：① 真实 stdio 帧 + 零委托数据目录下 `execution.accept` 照样 `ACCEPTED`，独立连接读回该行 `actor_type=System`／`actor_id=` 真实稳定 MCP 身份／`handler_id=NULL`／无输出摘要（`modlattice-local/tests/mcp_admission_inert.rs` 2 例）；② 同一实例同一 agent 同一时刻，同步路径 `requirement.source.import` 被 §8.2 拒（`mcp_delegation_flow.rs` 同口径），证不对称是路径级而非输入级；③ 无真实越权执行的原因：`generation.run` 等被受理能力**未在 runtime 能力目录注册**（30 项中无它）、`WorkerManager` 仅有 `_config` 骨架（`modlattice-server/src/execution_worker.rs:60-70`）、REST `run_generation` 恒 `unavailable`（`controllers/generations.rs:108/116`）；**但须更正一处早期假设**：`mcp-stdio` 子命令确实不启派发循环（`main.rs:195-206`）故行停在 `ACCEPTED`，而 `serve`（`main.rs:182`）与 `LocalHost::start`（`host.rs:92`）**已在跑 `run_dispatch_loop`** → `dispatch_next()`，它会把同一行无经授权地推到 `AUTHORIZED→RUNNING` 后丢弃任务（`main.rs:180-181` 自陈「真正的进程级执行和终态收尾属 B09」）。本轮已用反事实例把它钉住：零委托下行能到 `RUNNING` 且委托表始终为空 | 共享切点修复（不得只在 `gateway.rs` 加检查，否则破三协议同一 `DispatcherAdmission` 不变量且 REST 同洞未修）：`AdmissionCommand` 增 `actor_type` 由协议层权威注入 → `Dispatcher::accept` 注入 `Option<Arc<dyn PermissionCheckPort>>`，当 `is_delegated_subject` 时做 accept 期 §8.2 预检 → `modlattice-local/src/assembly.rs` 装配时传入 `delegation_resolver` + `PolicyGate`（四 crate 联动的被否决方案与取舍理由见 `modlattice/docs/implementation/B08-evidence.md` §MCP 工具面验证轮取证） | worker 侧按 `capability_id` 真正派发执行的那个提交（B09/B10/B12 的 WorkerManager 接线）必须**同一提交**补上 accept 期授权断言；否则 `mcp_admission_inert.rs` 锁定的 `System` 标签即为可用的 §8.2 绕过路径。本条为**看守型**：测试绿只说明当前语义未漂移，不代表风险已缓解 |

## 状态说明

- 「已按最小夹具执行 / PoC 验证 / 预研」等表示阶段 0 内的处置进度，非风险关闭。
- 风险关闭需对应 ADR 推进至 ACCEPTED 且证据齐备；未决项关闭需走变更治理裁决。
- §四 的「阶段 1 处置」与 §4.1 的「执行进展」同样不等于风险关闭：R-4 仍待阶段 2 裁决，R-11 仍待跨平台矩阵实测，**R-3 已于 F6 按既定处置落地**（不映射、不扩写矩阵 + 专用能力登记 + 待评审清单建档），但**矩阵本身的正式归并仍属阶段 2**；**风险关闭需对应 ADR 推进至 ACCEPTED 且证据齐备**（ADR-017 于 F2、ADR-018 于 F4、ADR-016 于 F6 已达此条件，但三者的 ACCEPTED 各自只覆盖自己的裁决范围：ADR-017 = 规范化摘要口径、ADR-018 = 组件归属 + 类型系统 interim 边界（**不等于 R-4 已关闭**）、ADR-016 = 全同步执行模型与阶段 3 引入 async 的分层（**不等于 IMPL-07 §18 的并发调度与取消已解决**））。
- R-12 属**升级触发型**风险，无法靠一次测试关闭，只能靠“升级即重跑金标”的纪律持续缓解；R-13 同类（引擎升级即需重跑结构层基线）；R-14 则属**新增即需重跑**的纪律型风险——每加一个内容类持久化实体都要验一遍 `to_value`/`from_value` 往返，否则历史资产不可读；R-15 与 R-13/R-14 同属**依赖形态型**纪律风险（判定基准锁在第三方库的具体错误码/键名/版本行为上，换实现即需重跑正反例）。
- **阶段 1 的 F2~F7 六个子阶段 VERIFIED，F1 停在 TESTED**（收口于 F7：`cargo test --workspace` 808 passed / 0 failed，62 套件，`bash modlattice/scripts/check.sh` 六项全绿 + TaskFlow Golden Project 真实进程退出码 0；逐阶段证据 `modlattice/docs/implementation/F1~F7-evidence.md`。**F1 未推 VERIFIED 是主动保留而非遗漏**：`.github/workflows/ci.yml` 已就位但仓库无 git remote、从未激活，按计划 §F1 的纪律不得谎报 CI 通过，可重复性由本地 `scripts/check.sh` 保证（见计划 §4.1 F1 行与 `F1-evidence.md`）。M1 出口的判定依据是 MLT-IMPL-01 §11 十条与 MLT-IMPL-08 §14 十二条，两者均不要求 §4.1 状态列取值必须为 VERIFIED，故此差异不影响 M1 达成结论）。但**这不等于上述任何一项风险关闭**：R-16 已于 **M1 评审（2026-12-19）裁决**：选「正式移交阶段 2」而非补进阶段 1，处置件为 IMPL-01 §14 **CH-001**（版本 1.0→1.1）+ 计划 §5 **P2-8**，`F7-evidence.md` 的 §7.7 表与 §11 第 10 项同步更新；但该口径差的**彻底关闭要等到阶段 2 完成 P2-8**（Requirement 类型注册 + 示例 Baseline 场景 + GP 断言重跑），届时才可宣布 IMPL-01 §7.7 十条全部达成；R-010 仅取得**部分缓解**（Golden Project 覆盖 BASE-04 的 16 条、部分 2 条、未触达 7 条，十一维中六维无证据）不得关闭；R-1 / R-4 / R-11 / R-15 本轮未新增证据也不影响其现状，R-13 的影响面因 F7 的十项能力契约而第三次扩大（契约判定仍锁在未冻结的引擎上）。

## FV 承接登记（MLT-FV 轨道）

> 权威定义在 `MLT-PLAN-FV-001` §14；本节仅登记编号与承接落点，**不复述风险正文**（§1.5 零抄录）。编号一律 `FV-R-nn`，前缀隔离使其不被本台账 §441 的 `R-\d+` 抽取与期望集校验捕获，与平台 `R-nn`/`R-0nn` 命名空间不串味；`MLT-ADR-025`/`MLT-ADR-026` 的 Risks 段引用这些编号。

| 编号 | 权威定义指针 | 承接落点 | 状态 |
|---|---|---|---|
| FV-R-01 | MLT-PLAN-FV-001 §14 | FVP0-01 入库 + FVP0-09 xref 扩根（同 commit） | 已承接（本批） |
| FV-R-02 | MLT-PLAN-FV-001 §14 | FVP1-05（报告数动态派生） | OPEN（FV-P1） |
| FV-R-03 | MLT-PLAN-FV-001 §14 | FVP4-04（求解器子进程接入 + deps-check 禁令） | OPEN（FV-P4） |
| FV-R-04 | MLT-PLAN-FV-001 §14 | FVP2-07 / FVP3-07（前置硬闸 + disjoint 断言） | OPEN（FV-P2/P3） |
| FV-R-05 | MLT-PLAN-FV-001 §14 | FVP5-05 四维指标（空实现返 NOT_EXECUTED） | OPEN（FV-P5） |
| FV-R-06 | MLT-PLAN-FV-001 §14 | FVP5 五元组缓存键（FV-010 §9.5） | OPEN（FV-P5） |
| FV-R-07 | MLT-PLAN-FV-001 §14 | FVP1 探针定位措辞 + ADR-025 C12 时序声明 | 已承接（本批口径） |
| FV-R-08 | MLT-PLAN-FV-001 §14 | FVP0 分批 commit + ADR-026 落点隔离 | 部分承接（FV-P0 分组） |
| FV-R-09 | MLT-PLAN-FV-001 §14 | ADR-025 C13 合并裁决（FV-010 为主，FV-013 降为细化章节） | 已承接（本批） |
| FV-R-10 | MLT-PLAN-FV-001 §14 | FVP5 VerificationGate 等级判定（UNKNOWN 不冒充） | OPEN（FV-P5） |
| FV-R-11 | MLT-PLAN-FV-001 §14 | `MLT-FV-008` 状态空间预算要素正文核验 | OPEN（待核验） |
