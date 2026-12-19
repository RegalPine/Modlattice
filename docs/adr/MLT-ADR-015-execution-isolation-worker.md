# MLT-ADR-015：执行隔离与 Worker 技术

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-015 |
| Title | 执行隔离与 Worker 技术 |
| Status | PROPOSED（POC-06 预研 spike 只取得本地子进程一列数据，容器/远程 Worker 零实测证据，**不得推进 ACCEPTED**） |
| 决策负责人 | —（未批准，留阶段 1 选型 / 阶段 6-7 服务端） |
| 日期 | —（未批准） |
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

**本 ADR 不做隔离载体与 Worker 技术选型**，阶段 0 只固定以下三条已具备 spike 证据的机制性结论：

1. **`ExecutionStatus` 必须由真实观测得出，不得由提交动作推定**：本 spike 的 `classify(timed_out, cancelled, exit_code, signal)` 是纯函数且映射表被测试逐项锁死，配合 `process_gone` 内核级复核，直接满足 §10.4「不得将任务提交成功等同于任务执行成功」；状态词汇一律复用 ARCH-014 §8.1 十一态，**未新增任何态**。
2. **隔离强度必须逐维度量化后公布，不得以"用了容器/沙箱"这一形式描述代替能力声明**：同一形态在不同维度上强度差异极大（同一台机器上 FSIZE 内核强制 vs 内存完全不可控）。正式实现须把"哪些维度是硬上限、哪些是后手观测、哪些不可用"作为 Provider 契约的一部分上报，而不是只回一个"已隔离"布尔值。
3. **Local 与 Server 的执行差异必须可被同一上层契约吸收**：本 spike 刻意**未建** `ExecutionProvider` trait——在无远程候选数据的情况下定义抽象等于用本地形态的形状去猜测服务端形状（R-009）。待阶段 6 取得容器/Worker 实测数据后，再按两侧真实差集设计抽象。

**PROPOSED / 未裁决子项（全部留后续阶段）**：容器 vs 虚拟化 vs 平台沙箱的选择；Worker 运行时形态（常驻池 / 一次性进程）、调度与并发度；输入资产声明与输出资产校验的契约；网络访问限制方案；内存硬上限的平台对等手段（Linux cgroup / Windows Job Object / 容器）；进程组与孙进程回收；命令白名单与执行策略检查点（ARCH-013 §10.2「不允许 Agent 将任意命令作为默认执行行为」）；`pre_exec` 失败回传；租户隔离与执行资产互不可见；Worker 任务状态恢复与清理；跨平台费用基线。

## Rationale

POC-06 取得的是**六分之一方向的完整数据 + 五个方向的显式空白登记**。可以给出的机制结论：路径守卫、所有权决策、Journal 中断识别、超时取消、写盘量/CPU 配额、外部内存观测强杀——六类机制在纯 Rust + POSIX 接口上可用，且**非特权用户即可实现**（`the_spike_needs_no_privilege_to_enforce_controls`）。不可以给出的选型结论：隔离方案本身孰优——容器与网络受限两项没有任何实测证据，内存硬上限在主力桌面平台上尚未找到内核级方案。

尤其重要的一条**排除性证据**：计划 §C3 原本把「子进程 + `setrlimit`」与「容器」并列为两个待对比候选，实测表明前者在 Darwin 上内存维度**根本不成立**（`setrlimit` 被内核直接拒绝，非"设了不生效"）。这把 ADR-015 的候选空间实际压缩为「平台原生沙箱 / 容器 / 远程 Worker / 接受无内存硬上限」四选一，其中三项仍无数据 → 状态必须为 **PROPOSED**。

## Consequences

- 阶段 1 只做本地子进程形态的执行控制，且**必须**先补验证报告 §9 的前四项（Linux/Windows 平台矩阵、受限网络实测、`pre_exec` 结果回传、进程树治理）；不得对外宣称"已实现执行隔离"，只能宣称"已实现超时/取消/部分资源配额"。
- 阶段 1 前须在一台装有 Docker 的机器与一台 Linux 主机上复跑本 spike 的 rlimit 矩阵与容器探测，补齐 §5.5 第 3/5 方向数据；这是推进本 ADR 的前置条件而非可选项。
- 容器候选一旦选定，会连带决定 ARCH-013 §10.3「明确的输入资产 / 输出资产校验」的表达方式与 ADR-014 存储侧的挂载形态，故本 ADR 与 ADR-012（Local/Server 部署结构）、ADR-014（存储技术）须同批评审，不可单独冻结。
- Worker 抽象延后意味着阶段 1 的执行调用点是具体函数而非 trait；阶段 6 引入 Provider 时须做一次机械重构（已评估为可控，因为调用点集中在 Workspace Runtime 边界内）。
- **可逆性**：**难逆**（若最终选定容器或独立 Worker 形态）。该选择会同时影响部署拓扑（ARCH-013 §3）、资产挂载与传输、Execution Record 的归属、以及 Local/Server 的功能对等承诺；一旦对外公布"支持任意本地工程目录的容器化执行"，撤回成本极高。**正因如此，阶段 0 绝不允许把本 ADR 推进为 ACCEPTED**——目前的证据强度与该决策的不可逆程度严重不匹配。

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

## Related Documents

- 规范：MLT-ARCH-015 §5.5（执行隔离六候选 + 强制负面场景）、§12.2 第 9/10/11/12 项、§12.3 第 5/7/8 条；MLT-ARCH-013 §10.2（命令须由执行策略控制）、§10.3（Worker 八项 + 候选技术声明）、§10.4（异步任务与"提交≠成功"）、§15（Task Scheduling 待决策）；MLT-ARCH-012 §11.3（命令执行隔离八项）；MLT-ARCH-014 §8.1（执行状态权威）；MLT-IMPL-01 §10.2（阶段边界）。
- ADR：MLT-ADR-011（身份、安全与执行隔离——边界机制在本记录，载体选型在本记录）、MLT-ADR-009（Workspace 与增量同步，DEFERRED，执行计划的产出方）、MLT-ADR-012（Local 与 Server 部署结构，未建档）、MLT-ADR-014（存储技术，PG/对象存储同样保持 DEFERRED）。
- 风险：RISK-LEDGER R-008 / R-11（本次新增）/ R-009 / R-010 / R-9 / R-1。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 1 定本地执行形态、阶段 6/7 定服务端 Worker 时，本记录须更新状态并补录实测证据，而非另造编号）
