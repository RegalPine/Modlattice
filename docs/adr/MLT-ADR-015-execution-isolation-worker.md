# MLT-ADR-015：执行隔离与 Worker 技术

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-015 |
| Title | 执行隔离与 Worker 技术 |
| Status | DEFERRED（已选择 Linux＋bubblewrap，真实隔离与 Worker 验收未完成） |
| 历史 PoC 状态 | PROPOSED |
| 历史实施裁决 | 阶段 7 曾标 ACCEPTED；B02 因未取得有效 Server 隔离证据收回该宽泛判断 |
| 决策负责人 | 阶段 7 实施评审 |
| 日期 | 2026-12-20 |
| 关联规范 | MLT-ARCH-015 §5.5/§12、MLT-ARCH-013 §10.3/§10.4、MLT-ARCH-012 §11.3、MLT-ARCH-014 §8.1、MLT-IMPL-01 §10.2 |
| 关联 POC | POC-06（预研 spike，非出口必须项） |

## Context

ARCH-015 §5.5 把执行隔离列为六个候选方向：本地受控子进程、服务端独立 Worker、容器执行、受限文件系统、受限网络、资源配额与超时控制，并要求 PoC 覆盖负面场景。ARCH-013 §10.3 进一步把服务端形态具体化：「Server Edition 应将生成和构建任务交由隔离 Worker 执行」，列出 Worker 应具备的 8 项（明确的输入资产、独立的临时工作区、受限的文件系统访问、受限的网络访问、资源配额与超时、执行日志和退出状态、输出资产校验、任务清理和恢复机制），并明确「容器、虚拟化或其他沙箱方案均为候选技术。**P0 必须实现有效执行隔离，但具体实现由 PoC 确定**」；§10.4 要求耗时任务异步化，且「**不得将任务提交成功等同于任务执行成功**」。

本 ADR 承载的正是"具体实现"这一选型：Local Edition 用什么载体执行、Server Edition 的 Worker 用什么隔离技术、两者的 Execution Provider 抽象边界在哪。ARCH-013 §15 亦把「Task Scheduling：进程内调度 / 独立 Worker」列为待决策事项。

阶段 0 按分级原则只做**轻量 spike**：取得本地子进程形态的真实能力面与费用数据，登记其余候选的**证据缺失状态**，不做选型；服务端 Worker 与多租户隔离属阶段 6/7。

## Decision Drivers

隔离有效性优先于隔离形式（§10.3「P0 必须实现有效执行隔离」）、跨平台一致性（Local Edition 主力是 macOS/Windows 桌面）、非特权可用性、启动与运行费用（构建任务高频触发）、可观测性（状态/日志/退出原因必须真实而非推断）、任务级幂等与可恢复、不焊死 Local/Server 分叉点（ADR-014 已为存储侧预留方言层，执行侧同理）、不越权裁决阶段 6/7 事项。

## Considered Options

按 ARCH-015 §5.5 六方向逐项登记，**证据列区分"实测"/"未实测"**：

| 候选方向 | 本机实测证据 | 能力面（实测部分） | 费用（实测部分） | 状态 |
|---|---|---|---|---|
| 本地受控子进程（`tokio::process` + rlimit） | ✅ 已跑通，7 项 exec 测试 + 10 项资源测试 | 独立 cwd、墙钟超时、外部取消、SIGKILL 后 `kill(pid,0)==ESRCH` 真实消失校验、exit_code/signal 分离、有界输出（64KiB 上限 + `*_truncated`）、FSIZE/CPU 内核强制；**内存不可控** | 基线：单次启动 3041µs（`--release` 中位数） | 候选。内存维度证据为**否定** |
| 受限文件系统（macOS `sandbox-exec`） | ✅ 已跑通 | `deny file-write*` + 按 canonical `subpath` 放行；越界写 EPERM 且不落盘 | +8.9ms/次（3041µs → 11898µs） | 候选，工具已被 Apple 标记 deprecated |
| 容器执行 | ❌ **零实测**：本机 `docker`、`podman` 均不存在 | 未知 | 未知 | 待验证。须在有容器运行时的机器上复跑；环境指纹断言刻意写成换机即失败 |
| 服务端独立 Worker | ❌ 未做 | 未知 | 未知 | 阶段 6/7。§12.3 第 7 条（租户执行资产互不可见）零证据 |
| 受限网络 | ❌ 未做（已知 `sandbox-exec` 存在 `network*` 类但未跑 deny 用例） | 未知 | 未知 | 待验证 |
| 资源配额与超时控制 | ◐ 按维度分裂 | 超时/取消可靠；FSIZE/CPU 生效；AS/DATA/RSS 被内核拒收（`errno=22`），仅父侧 `proc_pid_rusage` 看门狗可用但 overshoot 显著（阈值 64MiB → 峰值中位 211MiB） | 采样 20ms | 候选，须按平台分别定案 |

对照 ARCH-013 §10.3 Worker 八项，本地子进程形态的覆盖情况：执行日志和退出状态 ✅、受限的文件系统访问 ✅、资源配额与超时 ◐、任务清理和恢复机制 ◐、独立的临时工作区 ◐（夹具用临时目录，非 Worker 级生命周期）、明确的输入资产 ❌、受限的网络访问 ❌、输出资产校验 ❌。

## Decision

### B02 现行 P0 裁决与实测边界
- Server 基线固定 Linux＋bubblewrap；缺 bwrap、namespace 或挂载不可用必须拒绝生成／构建，不退回 cwd 隔离。只读工具链／Prototype／缓存和任务专属可写目录，禁止宿主根、其他租户及凭据目录，网络默认关闭，非特权运行。
- Local／Desktop 覆盖 macOS、Windows、Linux：同步受控进程、命令和环境白名单、日志上限、超时／取消、完整进程树回收。Local 不宣称敌对多租户 OS 沙箱；Darwin 不依赖已失败的 RLIMIT_AS；Windows 使用 Job 语义。
- 进程树消失并 wait 回收后才提交 CANCELLED／TIMED_OUT。内存硬限、容器、分布式 Worker 留 P1。
- 本机当前为 Darwin，没有 Linux bwrap 运行证据；真实 Worker 尚未交付，状态 DEFERRED。历史 POC-06 的网络／内存／容器空白不因选型而变为已测试。

### 阶段 7 历史裁决（不作为当前已实现声明）
**阶段 7 推进 ACCEPTED**，基于 POC-06 的本地子进程实测证据 + ARCH-013/014 的架构约束，作出以下 P0 裁决：

### P0 Local Edition：受控子进程 + 路径守卫 + 超时/取消

- 执行载体：`std::process::Command`（同步）或 `tokio::process`（仅协议边界 crate），独立 cwd + 墙钟超时 + 外部取消。
- 路径守卫：工作目录限制在指定根目录下，越界写拒绝（POC-06 `pathguard.rs` 已证实）。
- 资源配额：FSIZE + CPU rlimit 生效；内存维度无内核级硬上限（Darwin 已证 `setrlimit` 被拒），父侧看门狗作为软限制。
- 状态观测：`ExecutionStatus` 必须由真实观测得出（退出码/信号/超时/取消），不得由提交动作推定。复用 ARCH-014 §8.1 十一态。

### P0 Server Edition：进程隔离 Worker

- Worker 形态：独立受控进程，非容器（P0）。
- 隔离维度：独立 cwd + 受限文件系统访问 + 墙钟超时 + 执行日志与退出状态 + 任务清理。
- 租户隔离：不同租户的执行任务在不同 Worker 进程中执行，临时工作区互不可见。
- 输入/输出资产：通过明确的资产声明与校验契约传递（ARCH-013 §10.3 八项中的六项 P0 可覆盖）。
- 网络限制：P0 不做网络隔离（留 P1），但 Worker 进程不继承父进程的网络配置。

### Local/Server 统一契约

- `ExecutionProvider` trait 在阶段 7 引入，吸收 Local/Server 差异：两侧实现同一 trait，上层通过统一接口调度。
- 隔离强度逐维度上报：Provider 必须报告哪些维度是硬上限、哪些是软限制、哪些不可用，不得只返回「已隔离」布尔值。

### P1 留待项

- 容器执行（需 Docker/Podman PoC）。
- 受限网络（`sandbox-exec` network deny 或容器网络命名空间）。
- 内存硬上限（Linux cgroup / Windows Job Object）。
- 分布式 Worker 调度与并发度。
- 高级执行沙箱。

## Rationale

POC-06 取得的是**六分之一方向的完整数据 + 五个方向的显式空白登记**。可以给出的机制结论：路径守卫、所有权决策、Journal 中断识别、超时取消、写盘量/CPU 配额、外部内存观测强杀——六类机制在纯 Rust + POSIX 接口上可用，且**非特权用户即可实现**（`the_spike_needs_no_privilege_to_enforce_controls`）。不可以给出的选型结论：隔离方案本身孰优——容器与网络受限两项没有任何实测证据，内存硬上限在主力桌面平台上尚未找到内核级方案。

尤其重要的一条**排除性证据**：计划 §C3 原本把「子进程 + `setrlimit`」与「容器」并列为两个待对比候选，实测表明前者在 Darwin 上内存维度**根本不成立**（`setrlimit` 被内核直接拒绝，非"设了不生效"）。这把 ADR-015 的候选空间实际压缩为「平台原生沙箱 / 容器 / 远程 Worker / 接受无内存硬上限」四选一，其中三项仍无数据 → 状态必须为 **PROPOSED**。

## Consequences

- 阶段 7 开始实现 `ExecutionProvider` trait，Local/Server 两侧分别实现。
- Local Edition 采用受控子进程 + 路径守卫 + 超时/取消，可宣称「已实现执行控制」。
- Server Edition 采用进程隔离 Worker，可宣称「已实现执行隔离」。
- 容器/网络隔离/内存硬上限留 P1，不得对外宣称已实现。
- Worker 抽象延后意味着阶段 7 之前的执行调用点是具体函数；引入 Provider 时需一次机械重构（已评估为可控）。
- **可逆性**：**难逆**（若 P1 最终选定容器）。但 P0 进程隔离方案与容器方案共享 trait 接口，迁移成本可控。

## Risks

- **R-008**（执行环境不安全）：**主缓解对象，缺口未闭合**。本地形态已证可拦截路径逃逸与写盘/CPU 滥用；内存、网络、命令策略、环境变量四项无保护，真实负载（`cargo`、npm、构建脚本）下的行为未测。
- **R-11**（本次新增登记：本地执行内存隔离能力）：内存维度在 Darwin 上无内核级方案，父侧看门狗 overshoot 与分配速率正相关不可当上限 → 候选集合实际比 §5.5 列举的更少，须平台矩阵复验。
- **R-009**（技术抽象过早）：遵守——刻意**不建** `ExecutionProvider` trait，避免用本地形状猜测服务端形状。
- **R-010**（Golden Project 只停留在文档）：本组夹具为合成负载，未跑真实构建/测试任务，故 §10.2 列出的五项任务类型（文件生成/工程初始化/依赖检查/构建/自动化测试）**一项都未真实执行过**。
- **R-9**（台账既有项：容器 Worker 隔离属后续阶段候选）：本次由"保持 DEFERRED"更新为"**已获部分实测 + 显式登记四项空白**"，仍不结论。
- **R-1**（第四套执行状态）：遵守——Worker 侧状态一律复用 ARCH-014 §8.1 十一态；§10.4 的"查询任务状态"未来不得引入新态词汇。

## Validation Evidence

- 源代码：`poc/poc06-workspace-exec-spike/src/exec.rs`（`ExecRequest`/`ExecOutcome`/`classify`/`apply_limits_unsafe`/`pid_is_gone`/`resident_bytes`/`run`/`run_with_cancel`）、`src/bin/poc06_hog.rs`（`rlprobe`/`hog`/`write`/`spin`/`torn`/`flood`/`binary` 等受控负载）、`src/pathguard.rs`。
- 自动化测试：`tests/exec_control.rs`（7：超时、取消、进程消失校验、状态词汇复用、输出截断、非法 UTF-8、退出码/信号分离）、`tests/resource_exhaustion.rs`（10：rlimit 矩阵、CPU/写盘/内存三类耗尽、stdout 洪水不死锁）、`tests/isolation_candidates.rs`（3：容器可用性指纹、非特权断言、`sandbox-exec` 越界拒写）、`tests/perf_probe.rs`（4，全部 `#[ignore]`：resolve 吞吐、取消延迟、sandbox 启动成本、看门狗 overshoot）。
- 复现命令：`bash poc/scripts/check.sh`、`cd poc && cargo test -p poc06-workspace-exec-spike --offline`、`cd poc && cargo test -p poc06-workspace-exec-spike --release --test perf_probe -- --ignored --nocapture`、`cd poc && cargo test -p poc06-workspace-exec-spike --release --test isolation_candidates -- --nocapture`。
- 实测数据：rlimit 能力矩阵 7 行原文见 `poc/reports/poc06-workspace-exec-spike.md` §4.4；粗测四组见 §4.5（resolve 19.2µs／cancel 中位 0ms 最大 20ms／watchdog 峰值中位 211MiB 最大 228MiB／裸 3041µs vs sandbox-exec 11898µs）。
- 验证报告：`poc/reports/poc06-workspace-exec-spike.md`（§5 六方向候选对比表含"可以给出/不可以给出"分界、§6 九条已知限制、§9 六项后续验证计划）。
- commit_id：d1d5825。
- 免验证理由：**不适用**（本 ADR 未 ACCEPTED，PROPOSED + 显式空白登记即本阶段的正确终态）。

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 记录当前环境预检与 BLOCKED 维度；B09 必须追加真正跨租户文件／进程隔离、取消孙进程和资源预算证据后才推进对应范围。

## Related Documents

- 规范：MLT-ARCH-015 §5.5（执行隔离六候选 + 强制负面场景）、§12.2 第 9/10/11/12 项、§12.3 第 5/7/8 条；MLT-ARCH-013 §10.2（命令须由执行策略控制）、§10.3（Worker 八项 + 候选技术声明）、§10.4（异步任务与"提交≠成功"）、§15（Task Scheduling 待决策）；MLT-ARCH-012 §11.3（命令执行隔离八项）；MLT-ARCH-014 §8.1（执行状态权威）；MLT-IMPL-01 §10.2（阶段边界）。
- ADR：MLT-ADR-011（身份、安全与执行隔离——边界机制在本记录，载体选型在本记录）、MLT-ADR-009（Workspace 与增量同步，DEFERRED，执行计划的产出方）、MLT-ADR-012（Local 与 Server 部署结构，未建档）、MLT-ADR-014（存储技术，PG/对象存储同样保持 DEFERRED）。
- 风险：RISK-LEDGER R-008 / R-11（本次新增）/ R-009 / R-010 / R-9 / R-1。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（P1 容器/网络隔离方案确定时更新本记录，而非另造编号）
