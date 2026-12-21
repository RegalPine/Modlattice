//! # modlattice-formal
//!
//! FV 机器契约资产 crate（FV-P2）。把 `docs/fv/` 下的 MLT-FV-CORE-IMPL-002~005
//! 自然语言契约条款固化为可被机器校验、可被门禁拒绝的资产：JSON Schema 结构契约、
//! YAML 状态机与规则、正负例夹具，以及统一契约注册表 `registry.yaml`。
//!
//! ## 职责
//!
//! - 契约资产本体位于 `contracts/`（与 crate 同生命周期），落点依据见 MLT-ADR-026；
//!   经 `src/contracts.rs` 以 `include_str!` 编译期嵌入并暴露清单访问入口。
//!
//! ## 非职责
//!
//! 1. **不做契约执行**：状态机执行器、结果语义引擎、聚合器、审计事件属 FV-P3
//!    （FVP3-01~05），本 crate 只提供可被它们消费的静态契约资产。
//! 2. **不做引擎适配**：Z3/Alloy/TLA+/Lean 子进程适配器属 FV-P4/P5，禁止引入任何
//!    求解器 crate（`z3-solver`/`smtparse`/`lean4` 等，禁令见 deps-check）。
//! 3. **不建生产级校验器**：FV-P2 阶段 `$ref` 闭包与正负例判定以集成测试实现；
//!    正式 Registry + Schema Validator 进 `src/` 属 FVP3-01。
//!
//! ## 依赖纪律
//!
//! 本 crate 是叶子 crate：生产仅依赖 `modlattice-kernel`（摘要口径复用
//! [`modlattice_kernel::ContentDigest`]，ADR-017 禁止第二套摘要）。校验栈
//! `jsonschema` / `serde_yaml` 仅作为 dev-dependency 供 `tests/` 使用，
//! 不进入生产依赖面。禁止 tokio / 网络 / 进程 / DB 驱动 / 求解器绑定。

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-formal";

/// 编译期嵌入的 `contracts/` 契约资产清单（19 schema + 5 状态机 + 5 规则 + registry），
/// 供 `tests/` 断言 `$ref` 闭包、正负例判定、状态词一致性与 registry 索引完整性。
pub mod contracts;
