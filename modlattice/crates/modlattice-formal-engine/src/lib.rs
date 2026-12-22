//! # modlattice-formal-engine
//!
//! FV 引擎适配 crate（FV-P4，落点见 MLT-ADR-028）。把「一次形式化验证如何交给一个真
//! 引擎（首个：Z3）执行、如何把引擎原始输出归一为 §5.2 逻辑结论」收敛为**可复用、可机器
//! 证明为零 FFI/零异步/零 DB 的叶子**：定义高层适配契约 [`crate::adapter::VerificationEngineAdapter`]
//! 与低层进程端口 [`crate::process_port::EngineProcess`]，并提供纯函数分类器
//! [`crate::z3::classify`] 与 [`crate::z3::Z3Adapter`]。
//!
//! ## 依赖倒置（破除编译环，最关键）
//!
//! 已核实 `modlattice-runtime → modlattice-application`。故**绝不可**让本 crate 依赖
//! runtime/application（会成 `application → formal-engine → runtime → application` 编译环）。
//! 采用「消费者拥有底层端口 + runtime 实现」：本 crate 只**定义** [`crate::process_port::EngineProcess`]，
//! 真正的 `std::process` + 进程组回收 + 受控策略仍在 runtime 侧实现并反向注入
//! （见 FV-P4 计划 D1）。本 crate 因此是叶子：仅依赖 kernel + formal + serde/serde_json。
//!
//! ## 结论映射不自带真源（MLT-FV-005 §8.1/§10.3）
//!
//! [`crate::adapter::VerificationEngineAdapter::normalize`] 只把 Z3 原始 verdict 转成 raw_result 词表项，
//! **委托** [`modlattice_formal::result_semantics::ResultSemanticEngine::map`] 做数据驱动映射，
//! 复用 FV-P3 已入库的 `SAT→PROVED` / `TIMEOUT→DISPROVED` 等冲突禁令，适配器**不自带映射表**
//! （单一真源，MLT-PLAN-FV-001 §1 原则）。
//!
//! ## 同步形态的非职责（FVP5-01 已给出结论，不写空壳方法）
//!
//! MLT-FV-005 §6.2 契约含 `poll` / `cancel` 等**异步**槽位。本 crate 为全同步执行栈
//! （MLT-ADR-016/027），二者在同步形态下无对应物（异步续跑/中途挂起需非阻塞事件循环，
//! 与全同步栈相悖），故 [`crate::adapter::VerificationEngineAdapter`] 只实现同步 P0 子集：
//! `describe` / `check_compatibility` / `translate` / `execute` / `normalize` / `health_check`。
//! 中途取消由 [`crate::process_port::ProcessOutcome::cancelled`] 表达（同步等待中的取消）；
//! 异步续跑在同步栈下**无对应物、不预留空壳**（FVP5-01 结论，见计划已否决替代 6）。
//!
//! ## FVP5-01 语言中立化（行为逐字节不变）
//!
//! 适配契约已从 SMT2 专用泛化为 [`crate::adapter::EngineLanguage`] / [`crate::adapter::EngineGoal`] /
//! [`crate::adapter::EngineProgram`] / [`crate::probe::EngineFingerprint`]（多引擎共用一套契约与
//! [`crate::adapter::VerificationEngineAdapter`] 编排，单一真源）；旧名 `Smt2Goal` / `Smt2Script` /
//! `Z3Fingerprint` 以类型别名保留，既有 Z3 路径逐字节不变（计划 D1）。
//!
//! ## 非职责
//!
//! 1. **不做子进程执行本体**：进程树回收、命令白名单、环境变量约束属 runtime worker（ADR-015），
//!    本 crate 只声明端口签名。
//! 2. **不引入任何求解器 crate**：Z3 以外部受控子进程调用，禁止 `z3-solver`/`smtparse`/`lean4` FFI。
//! 3. **不做服务编排/落盘/能力注册**：属 [`crate`] 之上层（application 服务层、runtime 能力 handler）。

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-formal-engine";

/// 高层引擎适配契约 + 归一前后的数据形状（MLT-FV-005 §6.2 同步 P0 子集，FVP5-01 语言中立化）。
pub mod adapter;

/// 低层受控进程端口（消费者拥有、runtime 实现），本 crate 零 `std::process`。
pub mod process_port;

/// Z3 适配器：纯函数 stdout 分类 + [`crate::adapter::VerificationEngineAdapter`] 实现 + 缺位替身。
pub mod z3;

/// Alloy 适配器（FVP5-01b）：`check`/`run` 裁决行分类 + [`crate::adapter::VerificationEngineAdapter`] 实现。
pub mod alloy;

/// Lean 适配器（FVP5-01b）：`#print axioms` 公理审计分类 + [`crate::adapter::VerificationEngineAdapter`] 实现。
pub mod lean;

/// TLA+/TLC 适配器（FVP5-01c）：诚实不可用形制（POC-09 No-Go）+ 实现 `classify_tlc` 分类器。
pub mod tlaplus;

/// 装配期引擎探测：版本查询命令指纹（语言中立），缺环境 → None → 触发 [`crate::z3::UnavailableEngine`]。
pub mod probe;
