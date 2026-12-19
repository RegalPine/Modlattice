---
poc: POC-06
主题: Workspace & Execution（工作区安全边界 + 执行控制与恢复）
结论状态: 待验证
关联规范: [MLT-ARCH-015 §12, MLT-ARCH-015 §5.5, MLT-ARCH-010 §12, MLT-ARCH-014 §8.1]
关联 ADR: [MLT-ADR-009, MLT-ADR-011, MLT-ADR-015]
crate: poc/poc06-workspace-exec-spike/
测试: poc/poc06-workspace-exec-spike/tests/
commit: d1d5825
---

# POC-06 验证报告：Workspace & Execution 预研 spike

> 分级属性：**预研 spike**（计划 §C3）。只回答「机制在 Rust 侧是否可用 + 候选能力面有多大」，
> 不产出选型结论；对应 ADR 一律保持 PROPOSED/DEFERRED，**不得 ACCEPTED**（ARCH-015 §4.2、ARCH-000 §7 约束8）。
> 同步治理、多租户隔离、服务端 Worker 属阶段 5/6/7，本组未实现。

## 1. 验证目标（回指 ARCH-015 §12.1/§12.2/§5.5）

目标：验证 Modlattice 能否安全操作真实工程目录，并完成可恢复的执行任务（§12.1）。§12.2 十二项覆盖情况：

| # | §12.2 验证内容 | 覆盖 | 落点 |
|---|---|---|---|
| 1 | Workspace Root 管理 | ✅ | `pathguard::WorkspaceRoot::open`（构造即 canonicalize，非目录/不存在一律拒绝） |
| 2 | 路径规范化 | ✅ | `WorkspaceRoot::resolve` 三层防护 + `SafePath` 封闭类型 |
| 3 | 符号链接处理 | ✅ | `tests/path_escape.rs`（指向外部的文件链接/目录链接/嵌套链接全部拒绝） |
| 4 | Artifact Ownership | ✅ 最小样例 | `ownership::plan_write`（Create/Overwrite/SkipUnchanged/Blocked） |
| 5 | File Scanner | ❌ 未做 | 阶段 5 主体；本组只有写前摘要核对的必要原语 |
| 6 | Diff Analyzer | ❌ 未做 | 阶段 5 |
| 7 | Synchronization Plan | ❌ 未做 | 阶段 5（同步治理明确不在阶段 0 范围） |
| 8 | SAFE_UPDATE | ◐ 部分 | `guard_external_edit`（ARCH-010 §12.4「不无条件回滚」）+ Blocked 优先于 SkipUnchanged |
| 9 | Execution Provider | ◐ 部分 | 只有本地子进程形态；Provider 抽象未建（见 §5） |
| 10 | 超时和取消 | ✅ | `exec::run_with_cancel`（墙钟超时 + 外部取消 + 进程消失校验） |
| 11 | 失败恢复 | ✅ | `journal`（JSONL + 崩溃撕裂注入 + NEEDS_RECOVERY + 阻断破坏性操作） |
| 12 | 服务端隔离 Worker | ❌ 未做 | 阶段 6/7 |

§5.5 负面场景（**必须覆盖**）全部落实为断言：恶意/异常输入、路径逃逸、任务中断、资源耗尽（见 §4.2）。

## 2. 环境与工具链指纹（可复现前提，ARCH-015 §2.3）

- OS / arch：Darwin 25.6.0 arm64，Apple M1，16 GiB（`hw.memsize=17179869184`）
- rustc / cargo：1.99.1 (58cf8f9c3 2026-10-13) / 1.99.1 (5f94df478 2026-08-27)，`edition = "2024"`
- 关键依赖实测版本：`libc 0.2.191`、`tokio 1.54.2`（features `full`）、复用 `poc01-domain-core`、`poc03-repo-port`
- 运行时前提：**非特权用户**（`euid=501`）；`docker`、`podman` **均不存在** → 容器候选不可实测

## 3. 验证内容与方法

1. **接口层不可绕过**：文件操作只接受 `SafePath`，而 `SafePath` 无公开构造函数、无 `From<PathBuf>`（`pathguard.rs:13-41`）——「先校验后写」在类型上不可跳过，比运行时检查更强。
2. **三层路径防护**：词法层（绝对路径/`..`/空路径/盘符前缀一律拒收）→ 内核层（已存在路径 `canonicalize`；不存在路径上溯最近已存在祖先再校验后回拼）→ 归一化层（只返回真实路径）。
3. **崩溃注入取真实证据**：`src/bin/poc06_hog.rs` 的 `torn` 模式写完半行 JSON 后 `abort()`，父进程继续追加——验证残片被计数且不吞掉后续记录。
4. **资源配额取实测矩阵**：`rlprobe` 模式让子进程自己调 `setrlimit` 并回读，把「pre_exec 管道是否生效」与「内核是否接受该配额」两个变量分离。
5. **候选对比含能力面与费用**：`tests/isolation_candidates.rs` 探测容器运行时可用性并实测 macOS 沙箱策略；`tests/perf_probe.rs` 测启动开销与守卫吞吐。

## 4. 结果与证据

### 4.1 测试运行
- `cargo test -p poc06-workspace-exec-spike` → **39 通过 / 0 失败 / 4 忽略**（7 个测试文件 + 2 个 0 测试的单元测试目标）
  - `path_escape.rs` 7、`ownership.rs` 5、`exec_control.rs` 7、`journal_recovery.rs` 7、`resource_exhaustion.rs` 10、`isolation_candidates.rs` 3、`perf_probe.rs` 4（全部 `#[ignore]`）
- `bash poc/scripts/check.sh` → 门禁通过（fmt + `clippy -D warnings` + 全 workspace 测试）
- `cargo test --workspace` → **111 通过 / 0 失败 / 7 忽略**

### 4.2 负面用例结果（§5.5 强制项）

| 负面场景 | 用例 | 实测结果 |
|---|---|---|
| 路径逃逸（`..`、绝对路径、空路径） | `dot_dot_traversal_is_rejected_before_touching_the_filesystem` 等 | 全部 `AUTHORIZATION_ERROR / WORKSPACE_PATH_ESCAPE`，错误携带原始输入可定位 |
| 符号链接逃逸 | `symlink_pointing_outside_the_workspace_is_rejected` | 文件链接、目录链接、嵌套目录链接三种写法全部拒收；外部文件未被读取或改动 |
| 磁盘快照不一致 | `stale_disk_snapshot_is_refused_instead_of_guessing` | `CONFLICT_ERROR / WORKSPACE_STATE_MISMATCH`，拒绝写入 |
| 用户文件被覆盖 | `user_owned_targets_are_blocked_even_when_content_is_identical` | `Blocked` 优先于 `SkipUnchanged`；磁盘字节不变 |
| 外部编辑后回滚 | `external_edit_guard_keeps_the_scene_instead_of_rolling_back` | 检出 `WORKSPACE_EXTERNAL_EDIT`；Generated 归属下计划虽是 Overwrite，守卫仍拦住覆盖，现场保留 |
| 任务中断（超时/取消） | `wall_clock_timeout_*`、`external_cancel_goes_through_*` | `TIMED_OUT`/`CANCELLED`，且 `process_gone=true`（`kill(pid,0)==ESRCH` 校验），状态轨迹可审计 |
| 崩溃撕裂审计链 | `a_real_crash_leaves_a_countable_torn_record_and_later_appends_survive_it` | `torn_lines=1` 被计数；后续记录仍可解析（残片未被覆写掩盖） |
| 恶意 Journal 注入 | `untrusted_text_in_paths_cannot_forge_journal_lines` | 换行 + JSON 片段被 serde 转义，仍只有 1 条记录 |
| 资源耗尽（写盘） | `unbounded_writer_is_stopped_by_the_kernel_not_by_trust` | 目标 40MiB、配额 2MiB → SIGXFSZ 终止，磁盘实际 ≤3MiB |
| 资源耗尽（CPU） | `cpu_burner_hits_rlimit_cpu_*` | SIGXCPU 触发，归类 `TIMED_OUT` |
| 资源耗尽（内存） | `darwin_rlimit_support_matrix_*`、`memory_watchdog_contains_a_runaway_allocator` | **rlimit 不可用**（见 §4.4），看门狗可拦但有 overshoot |
| 异常输出（恶意进程） | `stdout_flood_*`、`invalid_utf8_output_is_lossy_not_fatal` | 4MiB 输出被截到 64KiB 上限并显式回报 `stdout_truncated`；非法 UTF-8 lossy 处理不 panic |

### 4.3 §12.3 验收标准达成情况（预研判定）

- 无法访问未授权 Workspace：✅ 达成（类型 + 构造校验双重）
- 路径逃逸能够被阻止：✅ 达成
- 用户修改文件不会被无条件覆盖：✅ 达成
- 任务执行过程能够审计：✅ 达成（Journal 追加式 + 状态轨迹 + 残片计数）
- 超时和取消能够反映真实状态：✅ 达成（不是只写标记，而是确认内核层进程消失）
- 执行中断后可以识别和恢复：◐ 识别与阻断达成，**自动恢复策略未做**（按 ARCH-010 §12.4 刻意不回滚）
- 服务端不同租户的执行资产互不可见：❌ 不在阶段 0 范围
- 不可信工程代码不会获得无约束宿主机访问权限：◐ **部分达成，存在硬缺口**（§4.4）

### 4.4 关键非预期发现：Darwin 上 rlimit 内存维度整体不可用

`rlprobe` 矩阵（每项独立进程，macOS 25.6.0 / aarch64 / 非特权）：

```text
RLPROBE RLIMIT_AS   hard=equal  rc=-1 errno=22 cur=9223372036854775807
RLPROBE RLIMIT_AS   hard=double rc=-1 errno=22 cur=9223372036854775807
RLPROBE RLIMIT_AS   hard=inf    rc=-1 errno=22 cur=9223372036854775807
RLPROBE RLIMIT_DATA hard=equal  rc=-1 errno=22 cur=9223372036854775807
RLPROBE RLIMIT_RSS  hard=equal  rc=-1 errno=22 cur=9223372036854775807
RLPROBE RLIMIT_FSIZE hard=equal rc=0  errno=0  cur=67108864 max=67108864
RLPROBE RLIMIT_CPU  hard=equal  rc=0  errno=0  cur=64 max=64
```

三个推论（构成 ADR-011/ADR-015 的阶段 1 必验前提）：

1. **不是「设了不生效」，而是 `setrlimit` 直接被内核拒绝**（`EINVAL`）——AS/DATA/RSS 三个内存维度在 Darwin 上全不可用。计划 §C3 原设「子进程 + `setrlimit`」候选在内存维度上**不成立**。
2. `tokio::process::Command::pre_exec` 在 fork/exec 之间无法把失败回传父进程：本实现把 `EINVAL` 视为「平台不支持」跳过，因此 `limits_applied` 只代表「已尝试」，不代表「已生效」。正式实现必须用 pipe 回传子进程内的 setrlimit 结果（已登记 §6 第 5 条）。
3. 内存只能靠**父进程侧轮询观测**兜底：`proc_pid_rusage` + 越限 `SIGKILL` 实测有效（`watchdog_fired=true`，`signal=9`，并用 `ri_proc_start_abstime` 复核进程身份防 PID 复用误杀），但 release 下 overshoot 显著——阈值 64MiB 时峰值中位数 **211MiB**、最大 **228MiB**（20ms 采样 × 高速分配），调试构建下仅 68MiB。即**看门狗是后手保护，不是硬上限**。

### 4.5 粗测数据（`--release`，非 SLA，仅相对参考）

```text
POC06 PERF resolve: 次数=10240 命中=10240 总耗时=197ms 单次=19.2µs
POC06 PERF cancel:  N=10 中位数=0ms 最大=20ms（含启动与输出收集）
POC06 PERF watchdog: 阈值=64MiB 采样=20ms 峰值中位数=211MiB 峰值最大=228MiB overshoot=164MiB
POC06 PERF 启动成本: 裸子进程 3041µs，sandbox-exec 包裹 11898µs，差额≈8.9ms/次
```

复现命令：

```bash
cd poc && cargo test -p poc06-workspace-exec-spike --offline
cd poc && cargo test -p poc06-workspace-exec-spike --release --test perf_probe -- --ignored --nocapture
```

## 5. 候选对比（ARCH-015 §5.5 六个方向）

| 候选方向 | 本机实测 | 能力面 | 费用 | 状态 |
|---|---|---|---|---|
| 本地受控子进程（`tokio::process` + rlimit） | ✅ 已跑通 | 超时/取消/写盘量/CPU 时间可控；**内存不可控**；输出有界 | 基线（3.0ms/次启动） | 候选，内存维度证据为否定 |
| 受限文件系统（macOS `sandbox-exec` 策略） | ✅ 已跑通 | `deny file-write*` + 按 `subpath` 放行，越界写报 EPERM 且不落盘 | +8.9ms/次 | 候选；Apple 已标记 deprecated，长期性存疑 |
| 容器执行 | ❌ **不可实测** | 本机 `docker`/`podman` 均不存在 | — | 待验证（阶段 1 需在有容器运行时上复跑） |
| 服务端独立 Worker | ❌ 未做 | — | — | 阶段 6/7 |
| 受限网络 | ❌ 未做 | 已知 `sandbox-exec` 有 `network*` 类，但未跑用例 | — | 待验证 |
| 资源配额与超时控制 | ◐ 部分 | FSIZE/CPU 生效、AS/DATA/RSS 被拒；超时/取消可靠 | 已含在第一行 | 候选，按维度分裂 |

**可以给出的机制结论**：路径守卫、所有权决策、Journal 中断识别、超时取消、写盘量/CPU 配额、外部内存观测强杀——这六类机制在纯 Rust + POSIX 接口上可用，且**非特权用户即可实现**。
**不可以给出的选型结论**：隔离方案本身（子进程 / 容器 / 沙箱策略 / 远程 Worker）孰优——容器与网络受限两项没有实测证据，内存硬上限在主力桌面平台上尚未找到内核级方案。

## 6. 已知限制（§14.1）

1. File Scanner / Diff Analyzer / Synchronization Plan / SAFE_UPDATE 完整策略、Execution Provider 抽象、服务端 Worker 与多租户隔离均**未触碰**（阶段 5/6/7）。
2. 全部结论仅在 macOS 25.6.0 / aarch64 / 非特权 / 无容器运行时环境下取得；Linux 侧 `RLIMIT_AS` 预期可用但**未实测**，`resident_bytes()` 在非 macOS 上直接返回 `None`（看门狗不可用）。
3. 看门狗 overshoot 与被观测进程的分配速率正相关，不能当硬上限使用；亦未实现进程组/子子进程回收（孙进程逃逸风险未处理）。
4. `pathguard` 未覆盖硬链接、bind mount、`/proc` 类伪文件系统、Windows 盘符与 UNC 路径（`Component::Prefix` 仅拒收，未做 Windows 语义测试）。
5. `pre_exec` 内的 setrlimit 失败对父进程不可见（`limits_applied` 语义为「已尝试」）。
6. Journal 无 fsync、无并发写锁、无容量轮转；`classify_recovery` 的「最后一条为准」口径是本 spike 自定的，正式口径需阶段 5 与 ARCH-010 对齐后确认。
7. 所有权口径沿用 POC-04 的 `Generated/UserOwned` 两值，**未裁决**文件归属多套并行口径（计划 §14 R-4），第三种归属（如 `Hybrid`/区域式标记）未评估。
8. 未做真实的构建/测试任务执行（如调用 `cargo`），因此「执行真实工程任务」这一目标只覆盖了机制层，未覆盖真实负载。
9. `container_candidate_is_unavailable_on_this_fingerprint` 是环境指纹断言：换到有容器的机器会失败，这是刻意设计（防止把「没验」误读成「不可行」）。

## 7. 风险映射（对应 RISK-LEDGER 编号）

| 风险 | 关系 | 本组证据 |
|---|---|---|
| R-008 执行环境不安全 | 主缓解对象 | 路径/符号链接逃逸被拒（§4.2）；FSIZE/CPU 配额生效；**内存维度无内核级上限 → 缺口未闭合** |
| R-006 增量生成覆盖用户代码 | 缓解 | `Blocked` 优先于 `SkipUnchanged` + 写前摘要核对，磁盘字节不变 |
| R-007 数据库与文件不一致 | 相邻 | Journal 记录 `intended_hash/previous_hash` 与操作轨迹，但两阶段协议本体在 POC-03 |
| R-009 技术抽象过早 | 遵守 | 未建 Execution Provider trait、未定隔离方案，只留 `run/run_with_cancel` 最小 API |
| R-005 MCP 工具设计失控 | 相邻 | 路径守卫与所有权决策可被 POC-05 的 Tool 层直接复用（`edge.rs` 的 path 字段） |
| R-010 Golden Project 停留文档 | 后续 | 本组只验机制，未跑真实 TaskFlow 生成/构建任务 |
| R-1 第四套执行状态 | 遵守 | 一律使用 `poc03_repo_port::ExecutionStatus`（ARCH-014 §8.1 十一态），`status_vocabulary_is_reused_not_invented` 断言恰为 11 态 |
| R-4 文件所有权多套口径 | 仅登记不裁决 | `ownership.rs` 头注释与本节 |
| R-11（本组新增）本地执行内存隔离能力 | 新增登记 | Darwin 上 rlimit 内存维度不可用 + 看门狗有 overshoot → 需要阶段 1 平台矩阵与容器/沙箱复验 |

## 8. ADR 更新说明

- `MLT-ADR-011`（身份、安全与隔离边界）：保持 **PROPOSED**。补入本组证据：路径守卫机制可用、rlimit 能力矩阵、内存缺口。**不得 ACCEPTED**（隔离方案未选）。
- `MLT-ADR-015`（执行隔离与 Worker 形态）：保持 **PROPOSED**。本组只排除性说明「本地子进程 + rlimit 不足以覆盖内存」，容器与远程 Worker 无实测证据。
- `MLT-ADR-009`（工作区、增量生成与同步）：保持 **DEFERRED**。File Scanner / Sync Plan / SAFE_UPDATE 全部未验，只有 Ownership 与 Journal 原语。
- 三者均已在 `docs/adr/index.md` 与 `poc/POC-RESULTS.md` 登记，证据位置指向本文件与 `poc06-workspace-exec-spike/tests/`。

## 9. 下一阶段进入条件 / 后续验证计划（§14.1）

POC-06 作为预研项**不构成阶段 1 出口必须项**（出口必须项为 POC-01~03）。阶段 5 承接前需完成：

1. **平台矩阵复验**：在 Linux（有 `RLIMIT_AS`）与 Windows（有 Job Object）上重跑 §4.4 矩阵，确定内存维度是否存在内核级方案；同时在一台装有 Docker 的机器上实测容器候选（对应 §5 第 3 行）。
2. **受限网络实测**：补 `sandbox-exec` / 容器网络策略的 deny 用例，闭合 §5.5「受限网络」方向。
3. **pre_exec 失败回传**：用 pipe 把子进程内 setrlimit 结果回传，替换 `limits_applied` 的「已尝试」语义。
4. **进程树治理**：实现进程组（`setsid`/`killpg`）+ 孙进程回收，替换单 PID 强杀。
5. **File Scanner / Diff / Sync Plan 原型**：在阶段 5 用真实 TaskFlow 工程跑 §12.2 第 5/6/7 项，并把 `classify_recovery` 的「最后一条为准」口径与 ARCH-010 §12.3 对齐后固定。
6. **所有权口径裁决承接**：R-4 归属定义裁决后，替换 `Ownership` 两值枚举并补契约测试。
