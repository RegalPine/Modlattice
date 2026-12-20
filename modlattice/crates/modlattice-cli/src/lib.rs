//! # modlattice-cli
//!
//! CLI 适配器（MLT-ARCH-014 §5 / MLT-14-03）。
//!
//! ## 职责
//!
//! - 统一根命令 `modlattice`，命令分组体现领域能力。
//! - Embedded Mode：直连本地 Core Runtime 经 Capability Executor 执行。
//! - `--output human|json|markdown` 三模式输出。
//! - 14 种退出码反映真实执行结果。
//!
//! ## 非职责
//!
//! 不实现领域业务规则（经 `CapabilityExecutor` 统一执行）；不引入 async 运行时
//! （ADR-016）；不直连存储（由 runtime 装配注入）。

pub mod commands;
pub mod exit_codes;
pub mod output;
pub mod rest_client;

/// 稳定 crate 标识。
pub const CRATE_NAME: &str = "modlattice-cli";
