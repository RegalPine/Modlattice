# B09 真实受控进程与 Linux Worker 文件隔离 证据

## 范围与当前结论

- 本批交付 RISK-LEDGER **R-4 的「前置闸门链贯通到真实 Worker Build/Test」机制**、
  **R-007 的「`Execution NEEDS_RECOVERY` 进程树侧确认与 RUNNING 取消落 CANCELLED」**、
  **R-008／R-11 的「Local 受控进程树真实回收 + 命令策略 + 环境过滤 + Linux 隔离 fail-closed 探测」**，
  以及计划 §310～328 的六条实施与四条验收（路径／symlink 逃逸、缺 bwrap 拒绝、孙进程真消失、
  日志洪水不越界、真实 cargo 失败不产 VERIFIED）。
- 基础 HEAD：`23566e5`（B08 出口的提交）。本批为**未提交工作树**结果，不声明外部 CI／远端部署。
- **不整条关闭 R-4／R-007／R-008／R-11**：见下「诚实边界」——
  Linux 敌对多租户 OS 隔离在 macOS 宿主无运行证据（`NOT_EXECUTED`，不降级为通过）；
  Server 侧生产 worker 后台守护循环与真实带网络依赖的 cargo 构建属 B10／B12；
  内存硬限、细粒度网络、容器、宿主崩溃/断电的父死子随联动**均不宣称已交付**。
- 工作树规模：新增 `worker/` 5 文件 + 3 集成测试 + 1 Linux 测试；修改 `dispatch.rs`、
  `lib.rs`、`Cargo.toml`（workspace+runtime）、`modlattice-local/src/assembly.rs`、
  `examples/taskflow/src/e2e/phase5_verification.rs`（`git status`）。

## 依赖与安全约束

- 计划 §316 明令「使用同步 `std::process` 与安全封装 `command-group 5`，禁止在项目代码中
  新增 unsafe 系统调用绕过 lint」。全 workspace `unsafe_code=forbid`，故进程组／Windows Job 的
  unsafe 全部封装在 **`command-group 5.0.1`** 内部（`GroupChild::kill()` 对**整个进程组**发
  SIGKILL，含孙进程），本项目 worker 代码零 unsafe。
- `command-group` 解析仅带入 `nix`／`libc`／`winapi`，**不引入 tokio**（`cargo tree -i tokio` 在
  runtime 侧为空）；不在 `scripts/deps-check.py` 的 `infrastructure_sdks`、runtime ∉ CORE → 合规。

## B09 实施六条逐条落地

1. **命令参数结构化、白名单、禁 shell 拼接、env 白名单清除密钥（§319）**：
   `worker/command_policy.rs` 的 `CommandPolicy::validate` 顺序即策略——空/绝对可执行路径/白名单
   → shell 元字符（`; & | \` $ > < \n \r`，纵深防御我们从不 exec shell）→ 子命令白名单
   （首参必须是允许子命令）→ `constrain_cwd`（词法去 `../..` 后必须仍在根内，已存在再
   `canonicalize` 复核拦符号链接逃逸）→ `EnvPolicy::filter`（`SECRET_MARKERS` 命中即剥离，
   仅保留 PATH/HOME/LANG/LC_ALL/CARGO_HOME/RUSTUP_HOME）。
   证据：`worker_command_policy.rs` 6 例 + 内联 `command_policy::tests` 7 例
   （拒绝对路径可执行／非白名单程序／越根 cwd／disallowed 子命令／shell 元字符／剥离密钥 env 保留白名单）。
2. **Linux 探测 bwrap，强制 namespace/受限挂载/只读工具链/任务专属可写区，不挂宿主根/他人目录/凭据（§320）**：
   `worker/linux_sandbox.rs` 的 `LinuxSandbox::detect()`（非 linux→`NotLinux`；缺 bwrap→`MissingBubblewrap`；
   `unprivileged_userns_clone=0`→`UserNamespaceDisabled`）；`bwrap_argv` 组 `--unshare-all`／
   `--die-with-parent`／`--clearenv`／`--dev`／`--proc`／`--tmpfs`／多 `--ro-bind`＋**唯一** `--bind`
   可写工作区／`--chdir`，**不 `--ro-bind / /`**（不挂宿主根）。`execute()` 非 Ready 直接 `Err(IsolationUnavailable)`
   —— **fail-closed**，绝不退回无隔离直跑。
3. **P0 证明文件/进程边界有效、网络默认关、不注入网络凭据、锁定缓存构建（§321）**：
   `bwrap_argv_enforces_isolation_and_no_host_root` 锁 argv 特征；细粒度网络策略与内存硬限**不作为已交付**
   （诚实标注，见下）。
4. **管理完整进程树；超时/取消/宿主异常终止组及孙进程、`wait` 回收，再持久化最终状态（§322）**：
   `worker/process.rs` 的 `run_approved` 用 `group_spawn()` 起独立进程组，`pgid=child.id()`，
   轮询 `cancel?→kill组 / try_wait? / elapsed>=timeout?→kill组`，退出后 `wait` 回收；
   stdout/stderr 两线程并行有界排空（截断但读到 EOF 防死锁）。
   `dispatch.rs` 新增：`confirm_cancelled(execution_id)`（进程树确认消失后 CAS
   `CANCEL_REQUESTED→CANCELLED` + `CANCELLED_WHILE_RUNNING_CODE`，非取消链路被拒、已 CANCELLED 幂等）、
   `mark_needs_recovery(execution_id)`（`RUNNING→NEEDS_RECOVERY` 非终态，completed_at 不写，供恢复重放/判 FAILED）；
   `Dispatcher::cancel` 对 RUNNING 执行若绑定 `RunningProcesses` 登记表则 `signal` 打断真正跑着的进程组。
   `worker/mod.rs` 的 `RunningProcesses`（`Mutex<HashMap<execution_id,CancelToken>>`）把「取消链路」与
   「在飞进程组」按 execution_id 关联。`modlattice-local/src/assembly.rs` 让宿主 Dispatcher 与 Worker
   循环共享同一登记表实例。
   证据：`worker_process_tree.rs` 3 例——`sh` 造两层树，超时/取消后**组长与孙进程 `ps -p` 均查不到**；
   `running_cancel_signals_live_process_group`（dispatch 内联）实证 RUNNING 取消真打断在飞 sleep；
   `confirm_cancelled_finalizes_only_after_process_tree_gone`／`_rejects_non_cancel_chain`／
   `running_execution_marks_needs_recovery_as_non_terminal`（dispatch 内联）锁状态机与 CAS。
5. **Local 三平台白名单/根约束/日志上限/超时/树回收，但不冒充 Linux 敌对多租户沙箱；Darwin 不依赖已失败的 RLIMIT_AS（§323）**：
   `worker/local_process.rs` 的 `LocalWorker::execute` 先过 `CommandPolicy`（不过即 `WorkerError::Policy`，
   绝不 spawn），再 `run_approved` 真跑并回收；`BuildTestEvidence::succeeded()` 以真实退出码为准。
   模块文档明示 Local 单可信用户、不宣称抵御同机恶意租户、内存硬限不在本模块范围。
6. **真实 Build/Test 由 Worker 执行，保存命令/工具版本/退出码/时间/截断标记/日志摘要/execution_id；文件存在不代替构建（§324）**：
   `examples/taskflow/src/e2e/phase5_verification.rs` 重写：**始终**用 `LocalWorker` 真跑一次
   `cargo --version` 工具链探针（真实进程、真实退出码判定），再据 `BuildTestEvidence::succeeded()`
   （退出码 0 且未超时/未取消）产出 VERIFIED；序列化命令、退出码、`elapsed_ms`、stdout/stderr 摘要与
   `truncated`、`execution_id` 为证据。构建/测试**失败绝不**产出 VERIFIED 或 Project Baseline。
   证据：`phase5_real_hermetic_build_produces_verified_evidence`（零依赖工程 `cargo build --offline`
   真实退出码 0 → VERIFIED，含 digest/elapsed/execution_id）；
   `phase5_real_build_failure_does_not_fabricate_verified`（坏源码真实 cargo 非零退出 → Err，不产 VERIFIED）；
   `phase5_rejects_files_without_real_build_enabled`／`phase5_does_not_fabricate_baseline_after_build_failure`
   （默认未开真实构建时诚实 fail-closed，文件存在不冒充 VERIFIED，无 GP-E16）。

## 测试汇总（本机 Darwin 全绿）

- `cargo test -p modlattice-runtime --lib`：**64 passed / 0 failed**（含 worker 内联 14 + dispatch 8）。
- `cargo test -p modlattice-runtime --test worker_process_tree --test worker_output_limits
  --test worker_command_policy --test linux_sandbox_isolation`：**3+3+6+2 = 14 passed**。
  孙进程在超时/取消后 `ps -p` 查不到（真进程树回收）；跨线程取消打掉整组；日志洪水不突破上界且不死锁；
  Linux 隔离套件在本机诚实 `NOT_EXECUTED`（非 Linux/缺 bwrap → fail-closed 正例绿）。
- `cargo test -p taskflow --lib phase5`：**4 passed**（真实 cargo hermetic 构建/失败判定）。
- `cargo clippy -p modlattice-runtime -p modlattice-local -p taskflow --all-targets -- -D warnings`：通过；
  `cargo fmt --all -- --check`：通过。

## 验收对照（计划 §328）

- 路径与 symlink 逃逸拒绝：`rejects_cwd_escape`／`rejects_absolute_executable_path` +
  `constrain_cwd` canonicalize 复核 → **绿**。
- 缺 bwrap／namespace 被禁／挂载失败均拒绝任务：`fails_closed_when_not_ready`／
  `non_linux_probe_reports_not_ready` → **绿（fail-closed 证明「环境不满足=拒绝」非假绿）**。
- 孙进程在取消/超时后真正不存在：`worker_process_tree` 3 例 `ps -p` 验证 → **绿**。
- 日志洪水不突破预算：`worker_output_limits` 3 例（有界截断 + 继续排空防死锁）→ **绿**。
- 真实 cargo 失败不能产生 VERIFIED/Project Baseline：`phase5_real_build_failure_does_not_fabricate_verified`
  + `phase5_does_not_fabricate_baseline_after_build_failure` → **绿**。
- 租户 A 读不到/写不到 B 或宿主秘密：env 白名单剥离密钥 + cwd 根约束 → **绿**；
  Linux 侧跨租户 OS 隔离 → 见「诚实边界」，本机 `NOT_EXECUTED`。

## 诚实边界（不得据此批次宣称已交付）

- **Linux 敌对多租户 OS 文件/进程隔离**：需 bwrap + 非特权 namespace 的 Linux 宿主；本机 macOS
  上 `LinuxSandbox::detect()` 判 `NotLinux`、`execute()` fail-closed，真实隔离证据 `NOT_EXECUTED`，
  **不降级为通过**（R-008/R-11 不因本批整条关闭）。
- **内存硬限、细粒度网络策略、容器（docker/podman）、宿主被强杀/断电的父死子随联动**：均未交付；
  `--die-with-parent` 是 Linux bwrap 侧能力，Local 仅保证超时/取消两条主动路径终止进程组。
- **带网络依赖的重型生成工程全量 `cargo build`**：需要网络且耗时数分钟，不塞进本地核心门禁；
  phase5 以零依赖 hermetic 工程真实验证「按退出码判 VERIFIED」机制，重工程真实构建走
  `MODLATTICE_TASKFLOW_REAL_BUILD=1` 显式开启（M8／B12 环境）。
- **Server 生产 worker 后台守护循环**（持续 `dispatch_next` + 按 execution 注册令牌 + 启动扫描
  无存活进程的 RUNNING → `mark_needs_recovery`）：状态机与登记表能力已备并测试，完整守护与
  PostgreSQL 双租户装配属 B10／B12。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD（B08 出口提交），未留可与运行台账对账的执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `23566e5` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
