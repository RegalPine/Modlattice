# MLT-ADR-028：FV 引擎适配落点与进程端口倒置

> 承接 `MLT-PLAN-FV-001` §7 FVP4-04/05/06 与 `MLT-FV-005` §6.2/§8.1/§10.3。本 ADR 记录 FV 首个真引擎（Z3）适配器的**物理落点与依赖方向**决策：它落在 `MLT-ADR-026` 确立的「双叶子 crate + SQLite-only」工程形态之上，并受 `MLT-ADR-027` 冻结的「Rust 全同步栈 + 单一摘要口径」约束。取值一律指向规范正文与本仓门禁事实，本文不复述定义。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-028 |
| Title | FV 引擎适配落点与进程端口倒置 |
| Status | ACCEPTED |
| 决策负责人 | FV 轨道 |
| 日期 | 2026-12-22 |
| 关联规范 | MLT-FV-005 §4/§6.2/§8.1/§9.1/§10.3、MLT-FV-001 §4.2/§6.1/§9.4、MLT-ARCH-014 §8.1~§8.3、MLT-ADR-016、MLT-ADR-017、MLT-ADR-026、MLT-ADR-027 |
| 关联 POC | poc/reports/poc07-z3-spike.md |
| 关联实施批次 | FV-P4（FVP4-04/05/06） |

## Context

FVP4 要零 FFI 复用 runtime 受控子进程跑通首个真引擎 Z3（`MLT-FV-001 §6.1/§6.2`）。已核实依赖方向 `modlattice-runtime → modlattice-application`（`crates/modlattice-runtime/Cargo.toml`），故若把引擎适配 crate 写成 `formal-engine → runtime`（想直接用 worker），或写成 `application → formal-engine → runtime → application`，cargo 直接判编译环。同时 `MLT-FV-005 §6.2` 要求引擎适配器是**同步 P0 子集**、`§8.1` 要求结论映射委托 `formal::result_semantics`（适配器不自带映射表）、`§10.3` 要求缺环境诚实 `NOT_EVALUATED` 保留义务行；`MLT-ADR-015`/计划 R9 又要求进程纪律（独立进程组、环境清空、超时 SIGKILL）集中在 runtime，绝不在适配 crate 复制一份 `std::process` + `command-group`。落点与依赖方向因此必须先决策再实现。

## Decision Drivers

- 破编译环：适配 crate 不得依赖 runtime/application；复用 worker 只能经**依赖倒置**（端口在被依赖方声明、由 runtime 实现并反向注入）。
- 叶子可证：`formal-engine` 必须保持叶子（仅 kernel+formal+serde+serde_json），零 FFI、零异步、零 DB，可被 `deps-check.py` 机器锁死。
- 进程纪律单点：真正 spawn/进程组回收/环境白名单留在 runtime `worker`，适配 crate 只声明抽象 [`EngineProcess`] 端口。
- 安全不可逆边界：Z3 走**独立** [`CommandPolicy`] 实例，绝不进 [`CommandPolicy::default_for`]（避免污染 cargo/npm 工程执行白名单，计划 R9）。
- 单一摘要口径：证据/决策摘要只复用 `kernel::canonical` + `ContentDigest`（`MLT-ADR-017`）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A `formal-engine → runtime` | 适配 crate 直接依赖 runtime 用 worker | 少一层抽象 | 编译环（`runtime→application`+`formal-engine→runtime→?`）且适配 crate 不再是叶子，FFI/async 隔离不可机器证明 |
| B application 拥有全部端口 | 高层+低层端口都放 application，formal-engine 依赖 application | 无环 | 适配 crate 依赖整个 application，破坏「叶子、可独立复用、零 FFI」；application 被迫承载进程端口 |
| C 叶子 crate + 端口倒置（选用） | `formal-engine` 声明高层 [`VerificationEngineAdapter`] 与低层 [`EngineProcess`] 端口，runtime 实现后者并反向注入 | 叶子可证、进程纪律单点、无环、复用 worker 零复制 | 需新增一处 runtime 侧端口实现（薄封装 `run_approved_capturing`） |

## Decision

采 C，落点冻结如下：

1. **新 crate `modlattice-formal-engine` = FV 分组叶子**：依赖仅 `modlattice-kernel` + `modlattice-formal` + `serde` + `serde_json`；**不声明** `command-group`/`tokio`/任何求解器绑定 crate（`z3-solver`/`smtparse`/`lean4`/`alloy`）。`scripts/deps-check.py` 以 FV 组登记，并加「formal-engine 只依赖 kernel/formal」叶子禁令 + 第三方黑名单；`tests/architecture.rs` 成员数 +1、`scripts/tests/test_deps_check.py` 加自变异用例（给 formal-engine 加 tokio/command-group/依赖 runtime 必红）。因入 FV 组（非 INFRA），`application → formal-engine` 不被「application 不得依赖 INFRA」禁令拦截。
2. **双端口 + 依赖倒置**：`adapter.rs` 定义高层 [`VerificationEngineAdapter`]（`MLT-FV-005 §6.2` 同步 P0 子集：describe/check_compatibility/translate/execute/normalize/health_check；poll/cancel 槽位属异步形态无对应物，登记留 FVP5，不写空壳方法）；`process_port.rs` 定义低层 [`EngineProcess`]（消费者拥有底层端口）。`z3.rs::Z3Adapter` 只 `#[inject] dyn EngineProcess`。
3. **runtime 实现端口**：`modlattice-runtime/src/worker/engine_process.rs` 的 `WorkerEngineProcess` 实现 [`EngineProcess`]，内部调 `run_approved_capturing`（FVP4-04 前置，取回原始 stdout/stderr 字节）复用全套受控进程纪律，零复制、零环。
4. **Z3 安全边界**：`WorkerEngineProcess::z3_policy` 用**独立** [`CommandPolicy`]（仅裸名 `z3` 的 `-smt2`/`--version`/`-version` + 只透传 `PATH`），SMT2 内容走文件（`fv-model.smt2`）规避 shell 元字符，**绝不**改写 [`CommandPolicy::default_for`]（R9）。
5. **结论映射委托**：`classify` 只认 stdout 独占行 `sat/unsat/unknown`（照 `poc07-z3-spike.md`）；归一化委托 `formal::result_semantics::ResultSemanticEngine::map`，适配器不自带映射表（`MLT-FV-005 §8.1`：SAT 永不产 PROVED、TIMEOUT 不产 DISPROVED、UNSAT≠原始属性已证明）。缺 Z3 → 装配期 `probe()` 返回 None → 注入 `UnavailableEngine` → `Gate=BLOCKED`/`Result=NOT_EVALUATED`，类型层保留全部义务行。
6. **三入口同源**：runtime 注册唯一能力 `model.verify.formal`（R0/Model/Synchronous/契约 `1.0.0`），REST/CLI/MCP 经既有 `CapabilityExecutionService` 自动同源，不新增 AppState 字段、不新建第二条服务链、不新建 `check.sh` 步骤。摘要口径唯一走 `kernel::canonical` + `ContentDigest`（`MLT-ADR-017`）。

## Rationale

端口倒置把「复用 runtime worker」与「适配 crate 保持叶子」这两个看似冲突的约束同时满足：抽象端口让依赖箭头指向 formal-engine（叶子），具体实现让进程纪律沉淀在 runtime 单点。落点入 FV 分组而非 INFRA，使 application→formal-engine 在既有依赖矩阵下天然合法，无需新开禁令。

## Consequences

- FV-P4 三处门禁随之演进：`deps-check.py`（ENGINE 组 + 叶子禁令 + 第三方黑名单）、`tests/architecture.rs`（22→23 成员）、`scripts/tests/test_deps_check.py`（摘除集 + 自变异用例），严格同 commit（FVP4-04）。
- 后续引入第二引擎（AC1/Lean4/Alloy）复用同一 [`VerificationEngineAdapter`]/[`EngineProcess`] 端口面，新增求解器绑定须另立 ADR 并同步 deps-check 禁令；多引擎选择、五元组缓存、异步化（`poll/cancel`）留 FVP5。
- 本 ADR 只冻结「适配落点 + 依赖方向 + Z3 安全边界」，**不等于** FV-P4 端到端证据链已交付（证据属 FVP4-07）；也不回写 `MLT-PLAN-FV-001` 正文（计划 §12⑥「零抄录/不回写」纪律）。
- 三处同 commit 登记：本文件 + `docs/adr/index.md`（台账行 + 逐条记录文件表）+ `docs/specs/17-ARCH-架构细化/MLT-ARCH-015…md §4.4`（编号目录），由 `poc/scripts/xref-check.py` 集合相等门禁锁定。
- **可逆性**：半可逆。撤本 ADR 即移除 `formal-engine` crate + 四处双锁 + runtime 端口实现 + 能力注册（回滚链见计划 §7，逐级 revert C6→C5→C3 各步 `check.sh` 全绿）；但 `run_approved_capturing`（FVP4-04 前置，append-only）与依赖倒置骨架需一并回退。

## Risks

映射 `docs/adr/RISK-LEDGER.md` FV 承接登记：FV-R-03（异步/进程绑定破坏全同步——本 ADR 以「叶子零异步/零 FFI + 端口倒置」正面约束）、FV-R-04（引擎结论红线漂移——以委托 `result_semantics` + 类型层保留义务行约束）、FV-R-08（FV 与主链争抢提交序列）。

## Validation Evidence

落点决策建立在 FV-P4 真实门禁与真跑证据之上（本地 `scripts/check.sh` 七步全绿）：
- `poc/reports/poc07-z3-spike.md`：Z3 子进程 spike 已证「stdout 独占一行 sat/unsat/unknown」口径（本 ADR D5 classify 红线来源）与零 FFI 命令行调用可行。
- `crates/modlattice-runtime/tests/fv_engine_wiring.rs`（真 Z3 端到端 env 门控 `MODLATTICE_REQUIRE_Z3=1` + 缺引擎诚实 NOT_EXECUTED 保留义务行 + SAT→SATISFIABLE 绝不 PROVED + 变异翻转 + 两次调用摘要一致；本机 Z3 版本 `5.5.0` 实跑自报）。
- `modlattice/docs/implementation/FVP4-evidence.md`（FVP4-07 完整证据链：子进程 `exit_code=0` + stdout 原文 + `ContentDigest` + 版本指纹 `5.5.0` + 逐义务一行映射结论，由上述门控测试产出并回读校验后逐项固化。运行期原始产物 target/gate/fv-z3.json 不入版本库，故不作门禁路径）。
- `python3 scripts/deps-check.py`（formal-engine 叶子 + 第三方黑名单，RC=0）；`cargo test -p modlattice-runtime --test architecture`（23 成员无环）。
- commit_id：`910ab07`（FVP4-04 formal-engine crate + 四处双锁）、`fd44539`（FVP4-04b runtime 端口实现 + 能力注册）；execution_id 见 `fv-z3.json`。

## Related Documents

MLT-ADR-026（FV 工程落点双叶子 crate）、MLT-ADR-027（FV 实现语言冻结）、MLT-ADR-016（全同步执行模型）、MLT-ADR-017（单一摘要口径）、MLT-ADR-015（Linux+bwrap Worker 进程纪律）、MLT-FV-005 §6.2/§8.1/§10.3、MLT-FV-001 §6.1/§6.2/§9.4、poc07-z3-spike.md。

## Supersedes / Superseded By

- Supersedes: 无（细化 `MLT-ADR-026` 的「双叶子 crate」在引擎适配维度的落点，不推翻其结论）
- Superseded By: 无
