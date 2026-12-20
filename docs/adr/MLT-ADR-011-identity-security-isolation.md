# MLT-ADR-011：身份、安全与执行隔离

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-011 |
| Title | 身份、安全与执行隔离 |
| Status | PROPOSED（POC-06 预研 spike 仅证得边界与部分执行控制机制，ARCH-012 §11.3 八项隔离要求中 4 项零证据，**不得推进 ACCEPTED**） |
| 决策负责人 | —（未批准，留阶段 1/5） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §12/§5.5、MLT-ARCH-012 §11、MLT-ARCH-010 §12、MLT-ARCH-014 §8.1/§8.3、MLT-IMPL-01 §10.2 |
| 关联 POC | POC-06（预研 spike，非出口必须项） |

## Context

ARCH-015 §12.3 的验收标准要求「无法访问未授权 Workspace」「路径逃逸能够被阻止」「不可信工程代码不会获得无约束宿主机访问权限」；§5.5 把执行隔离列为六个候选方向（本地受控子进程、服务端独立 Worker、容器执行、受限文件系统、受限网络、资源配额与超时控制），并**强制** PoC 覆盖恶意或异常输入、路径逃逸、任务中断、资源耗尽，「不能只验证正常构建成功」。

ARCH-012 §11.1 给出更强的措辞：「任何模块**不得通过拼接路径**绕过 Workspace Root 限制」。这不是运行时检查问题而是类型设计问题。§11.3 进一步列出受控执行环境**建议具备**的 8 项：独立工作目录、最小权限运行身份、命令白名单或策略检查、环境变量过滤、网络访问限制、超时控制、资源限制、执行日志，并明确「Local Edition 不应把『本机运行』当作无限制执行的理由」。

本 ADR 承载安全边界与隔离方案选型。阶段 0 按分级原则只做**轻量 spike**：证明机制可用 + 量化候选能力面，**不选隔离方案**，不实现多租户隔离（阶段 6/7）。

## Decision Drivers

不可信代码/输入的宿主机影响面（R-008）、边界必须在类型层不可绕过而非依赖调用方自觉、跨平台内核能力差异（Darwin/Linux/Windows 对同一 POSIX 接口支持度不同）、非特权可用性（不能要求 root 才能生效）、负面场景必须真实注入而非纸面推演、不过早固化 Provider 抽象（R-009）、不越权裁决阶段 1/5/6 事项。

## Considered Options

| 选项 | 说明 | 本机实测 | 劣势 / 未闭合项 |
|---|---|---|---|
| 类型层路径守卫（spike 采用） | `SafePath` 为**封闭类型**：无公开构造函数、无 `From<PathBuf>`，唯一产生路径是 `WorkspaceRoot::resolve`；三层防护＝词法拒收（绝对路径/`..`/空路径/盘符前缀）→ 内核 `canonicalize`（不存在路径上溯最近已存在祖先再校验后回拼）→ 只返回真实路径 | ✅ 7 项测试全绿；单次 resolve 19.2µs（`--release`，10240 次） | 未覆盖硬链接、bind mount、`/proc` 类伪文件系统；Windows 仅拒收 `Component::Prefix`，未做盘符/UNC 语义测试 |
| 本地受控子进程 + `setrlimit`（计划 §C3 原设候选） | `tokio::process::Command::pre_exec` 内 get/setrlimit，soft＝配额、hard＝min(2×soft, 既有硬限) 以便先收 SIGXCPU/SIGXFSZ | ◐ **能力面按维度分裂**：RLIMIT_FSIZE / RLIMIT_CPU 实测 `rc=0` 且内核强制（40MiB 写手在 2MiB 配额下被 SIGXFSZ 杀死，磁盘实际 ≤3MiB；spin 触发 SIGXCPU → 归类 `TIMED_OUT`）；RLIMIT_AS / RLIMIT_DATA / RLIMIT_RSS 实测 **`rc=-1 errno=22(EINVAL)`** | 内存维度在 Darwin 上**内核直接拒收**，不是"设了不生效"；`pre_exec` 失败无法回传父进程，`limits_applied` 只代表"已尝试" |
| 父进程侧内存看门狗（补位方案） | `libc::proc_pid_rusage(... RUSAGE_INFO_V0)` 读 `max(ri_resident_size, ri_phys_footprint)`，越限 `SIGKILL`，并用 `ri_proc_start_abstime` 复核进程身份防 PID 复用误杀 | ✅ 有效：`watchdog_fired=true`、`signal=9`；release 下阈值 64MiB 时峰值中位数 211MiB、最大 228MiB（20ms 采样 × 高速分配） | **是后手保护不是硬上限**（overshoot 与分配速率正相关）；`resident_bytes()` 在非 macOS 返回 `None` → Linux 侧待复验 |
| 受限文件系统（macOS `sandbox-exec`） | profile `(version 1)(allow default)(deny file-write*)(allow file-write* (subpath "<canonical>"))` | ✅ 越界写报 `Operation not permitted` 且**不落盘**；`status=Failed exit=Some(1)` | **必须传 canonicalize 后的真实路径**（`/var` 是 `/private/var` 的符号链接别名，用别名 profile 会连合法路径一起拒——已实测踩坑）；Apple 已标记该工具 deprecated，长期性存疑；额外启动成本 +8.9ms/次（裸 3041µs → 11898µs） |
| 容器执行 | `docker` / `podman` | ❌ **不可实测**：本机两者均不存在（环境指纹断言 `container_candidate_is_unavailable_on_this_fingerprint`） | 无任何能力/费用数据；**不可据此判其不可行** |
| 受限网络 / 服务端独立 Worker / 多租户隔离 | — | ❌ 未做 | §12.3 第 7 条（租户执行资产互不可见）**零证据**，属阶段 6/7 |

## Decision

### B02 现行安全边界（待 B03／B09 实施验收）
平台认证采用可撤销／轮换的高熵 opaque Bearer：只保存摘要和元数据，短期会话与长期 API 凭据分离；本地原始凭据进入 OS 安全存储（keyring 3）。VerifiedIdentity 私有构造，只能来自已校验凭据；请求角色、主体或租户字段不构成信任。RBAC／ABAC／Delegation 与绑定输入、资源、操作、主体和有效期的 Approval 统一注入执行入口。R0／R1 仍验资源权限，ExternalExecution 不提前绕过 R3 审批。PG Scoped RepositorySet＋事务 SET LOCAL＋RLS，文件和任务同样隔离。Server 执行基线由 ADR-015 固定 Linux＋bubblewrap。以上为实施选择，不是已通过安全验收，当前保持 PROPOSED。

### 阶段 0 历史裁决
**本 ADR 不选隔离方案**，阶段 0 只固定以下四条已具备 spike 证据的机制性结论：

1. **「不得通过拼接路径绕过 Root」必须在类型层成立**：把校验结果编码为封闭类型，使"未校验的路径值"在编译期不可表达，从而让绕过成为类型错误而非评审疏漏。实测证明该设计与 `canonicalize` 语义（含不存在路径、符号链接）可共存，成本 19.2µs/次。
2. **符号链接一律以内核解析后的真实路径为准，不做词法推断**：指向工作区外的文件链接、目录链接、嵌套链接三种写法全部拒收，且外部文件未被读取或改动。
3. **超时与取消必须校验内核层进程真实消失**：`start_kill()` + `child.wait()` + `kill(pid, 0) == ESRCH` 三重确认，`process_gone` 作为独立字段上报，状态轨迹（RUNNING → CANCEL_REQUESTED/TIMED_OUT → 终态）可审计；取消中位收尾 0ms、最大 20ms。**不接受"只写标记就宣布已终止"**。
4. **资源限制必须按维度实测，不能按 POSIX 标准接口名假定可用**：Darwin 上内存类 rlimit 三项（AS/DATA/RSS）整体被内核拒收，故任何依赖 `RLIMIT_AS` 的内存隔离设计在主力桌面平台上**不成立**，必须另有内核级或观测级替代并显式声明其强度。

**PROPOSED / 未裁决子项（全部留后续阶段）**：隔离方案本体选型（子进程 / 容器 / 沙箱策略 / 远程 Worker）；Execution Provider 抽象与契约；命令白名单与策略检查；环境变量过滤；网络访问限制的落地形态与验证；进程组与孙进程回收（当前只强杀单 PID）；`pre_exec` 失败回传机制；降权运行身份（独立用户 / `setuid`）；服务端多租户执行资产隔离；Windows Job Object 与 Linux cgroup 的平台对等手段。

## Rationale

POC-06 `poc/poc06-workspace-exec-spike` 39 项测试全绿（4 项 `#[ignore]` 粗测另计），`bash poc/scripts/check.sh` 门禁通过。§5.5 强制的负面场景**全部落实为断言**：恶意/异常输入（非法 UTF-8 lossy 不 panic、Journal 注入不可伪造记录行、未知模式 exit 2）、路径逃逸（含符号链接）、任务中断（超时/取消/真实 abort 撕裂）、资源耗尽（写盘 40MiB→SIGXFSZ、CPU→SIGXCPU、内存→看门狗、stdout 洪水→64KiB 截断且不阻塞父进程）。非特权可用性由 `the_spike_needs_no_privilege_to_enforce_controls` 断言（`geteuid() != 0` 下全部控制仍生效）。

按 ARCH-012 §11.3 八项逐条对照：独立工作目录 ✅（`ExecRequest.cwd` 只接受 `SafePath`）、超时控制 ✅、执行日志 ✅（Journal + 状态轨迹 + 有界输出）、资源限制 ◐（FSIZE/CPU 生效、内存被拒）、最小权限运行身份 ◐（非特权即可生效但未降权）、命令白名单 ❌、环境变量过滤 ❌、网络访问限制 ❌。**4 项零证据 + 内存硬缺口 → 状态只能停留 PROPOSED**。

## Consequences

- 阶段 1 起即以**架构测试**形式固化「文件操作 API 只接受 `SafePath`」这条边界（与 POC-01/POC-05 的源码+清单断言同法），并把「新增路径入参即需过守卫」纳入评审清单。
- 任何以 `RLIMIT_AS` 为前提的内存隔离设计**禁止**直接进入阶段 1；须先完成 Linux（`RLIMIT_AS` 预期可用）与 Windows（Job Object）平台矩阵复验，再定平台分叉策略。
- `sandbox-exec` 可作短期缓解但不得作为长期契约（Apple 已标记 deprecated）；容器候选因本机无运行时**未获任何数据**，其评估须在一台装有 Docker 的机器上复跑，不得以"没验"误读为"不可行"（该环境指纹断言刻意写成换机即失败）。
- 阶段 1 必须补：`pre_exec` 内 setrlimit 结果用 pipe 回传父进程（替换"已尝试"语义）、进程组 `setsid`/`killpg` 与孙进程回收、环境变量白名单过滤、命令策略检查点。
- 本 ADR 与 MLT-ADR-015（执行隔离与 Worker 技术）耦合：边界机制在本 ADR，隔离载体在 ADR-015；亦与 MLT-ADR-006 相邻——POC-05 的 Tool 层 `path` 字段应直接复用本组路径守卫，避免 MCP 侧另建一套校验。
- **可逆性**：**半可逆**。路径守卫与 `SafePath` 是接口层设计，一旦阶段 1 大量模块开始消费，改造面会扩散（但改造本身是机械替换，不涉及数据迁移）；隔离载体尚未选定，替换成本仍低。

## Risks

- **R-008**（执行环境不安全 / 文件或系统风险）：**主缓解对象，缺口未闭合**。路径与符号链接逃逸被拒、FSIZE/CPU 配额生效、超时取消可靠、写盘洪水被内核截断——均由测试锁死；但**内存维度无内核级上限**，只有带 overshoot 的父侧观测，且进程树、网络、环境变量、命令白名单四项完全未做 → 风险**部分缓解**。
- **R-11**（本次新增登记：本地执行内存隔离能力）：Darwin 上 rlimit 内存三项被内核拒收 + 看门狗 overshoot 显著（阈值 64MiB 实测峰值中位 211MiB）→ 现有候选无法给出内存硬上限，需阶段 1 平台矩阵与容器/沙箱复验。
- **R-007**（数据库与文件不一致）：相邻——执行侧状态轨迹与 Journal 可支撑事后检测；本体协议在 POC-03/ADR-004。
- **R-009**（技术抽象过早）：遵守——**未建** `ExecutionProvider` trait、未定隔离方案，只留 `run`/`run_with_cancel` 最小 API 与 `ExecRequest` 值对象。
- **R-005**（MCP 工具设计失控）：相邻收益——工具层文件路径参数可直接复用本组守卫，不需在 MCP 侧重复实现校验。
- **R-010**（Golden Project 只停留在文档）：本组夹具是合成负载（自写 hog 二进制），未跑真实 `cargo`/构建任务，故真实负载下的资源剖面与逃逸面**未测**。
- **R-1**（第四套执行状态）：遵守——一律复用 `poc03_repo_port::ExecutionStatus`（ARCH-014 §8.1 十一态），`status_vocabulary_is_reused_not_invented` 断言恰为 11 态且 `classify` 映射表逐项固定；ARCH-011 §7.3 第四套仅登记不并入。
- **R-4**（安全/所有权口径多套并存）：仅登记不裁决——本 spike 的 `Ownership` 与 ARCH-012 §11.2 文件操作权限枚举（READ/WRITE/CREATE/MOVE/DELETE/EXECUTE/RESTORE 七值）的对应关系**未裁决**。

## Validation Evidence

- 源代码：`poc/poc06-workspace-exec-spike/src/pathguard.rs`（`WorkspaceRoot`/`SafePath`/三层防护）、`src/exec.rs`（`ExecRequest`/`ExecOutcome`/`classify`/`apply_limits_unsafe`/`read_capped`/`run`/`run_with_cancel` + `proc_pid_rusage` 看门狗）、`src/bin/poc06_hog.rs`（负面用例夹具，含 `rlprobe` 自探测模式与 `torn` 崩溃注入）。
- 自动化测试：`tests/path_escape.rs`（7）、`tests/exec_control.rs`（7，含 11 态词汇复用断言）、`tests/resource_exhaustion.rs`（10，含 `darwin_rlimit_support_matrix_is_measured_not_assumed`）、`tests/isolation_candidates.rs`（3，含容器可用性指纹、非特权断言、macOS 沙箱拒写）、`tests/perf_probe.rs`（4，全部 `#[ignore]`）。
- 复现命令：`bash poc/scripts/check.sh`、`cd poc && cargo test -p poc06-workspace-exec-spike --offline`、`cd poc && cargo test -p poc06-workspace-exec-spike --release --test perf_probe -- --ignored --nocapture`、`cd poc && cargo run -p poc06-workspace-exec-spike --release --bin poc06_hog -- rlprobe as equal 64`。
- rlimit 能力矩阵原文（Darwin 25.6.0 / arm64 / euid=501，每项独立进程）：见 `poc/reports/poc06-workspace-exec-spike.md` §4.4 代码块（`RLIMIT_AS/DATA/RSS hard=… rc=-1 errno=22`；`RLIMIT_FSIZE rc=0 cur=67108864`；`RLIMIT_CPU rc=0 cur=64`）。
- 粗测数据：`POC06 PERF resolve: 单次=19.2µs`、`cancel: 中位数=0ms 最大=20ms`、`watchdog: 阈值=64MiB 峰值中位数=211MiB 峰值最大=228MiB overshoot=164MiB`、`启动成本: 裸 3041µs vs sandbox-exec 11898µs`。
- 验证报告：`poc/reports/poc06-workspace-exec-spike.md`（§4.2 十二条负面用例表、§4.4 rlimit 矩阵与三条推论、§5 六方向候选对比 +「可以/不可以给出的结论」分界、§6 九条已知限制）。
- commit_id：d1d5825。
- 免验证理由：**不适用**（本 ADR 未 ACCEPTED，PROPOSED 本身即为"证据不足以裁决"的显式记录）。

## Related Documents

- 规范：MLT-ARCH-015 §12（POC-06 目标/内容/验收）与 §5.5（执行隔离候选 + 强制负面场景）、MLT-ARCH-012 §11.1（禁止拼接路径绕过 Root）/§11.2（文件操作权限）/§11.3（命令执行隔离八项）、MLT-ARCH-010 §12（Journal 与恢复边界）、MLT-ARCH-014 §8.1（执行状态权威）/§8.3（错误码）、MLT-IMPL-01 §10.2（阶段边界）。
- ADR：MLT-ADR-002（身份/错误/事件，本 ADR 的错误分类上游）、MLT-ADR-009（Workspace 与增量同步，DEFERRED）、MLT-ADR-015（执行隔离与 Worker 技术，PROPOSED）、MLT-ADR-006（Agent 与 MCP 接入，路径守卫复用点）、MLT-ADR-012（Local/Server 部署结构，未建档）。
- 风险：RISK-LEDGER R-008 / R-11（本次新增）/ R-007 / R-009 / R-005 / R-010 / R-1 / R-4。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 1 安全基线与阶段 5/6 隔离方案落地时，本记录须更新状态并补录证据，而非另造编号）
