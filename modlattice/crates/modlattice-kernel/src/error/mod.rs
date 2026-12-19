//! 领域错误体系（MLT-IMPL-03 §7 / §14）。
//!
//! 两套口径**正交共存**，这是本模块最重要的结构约束：
//!
//! - [`ErrorCategory`]：MLT-14-01 §9.3 的 **L1 十一类**，全系统唯一对外分类权威，
//!   不得增删，不得被任何领域模块另造。
//! - [`KernelErrorKind`]：IMPL-03 §7 建议区分的**六类 Kernel 内部类型层错误**，
//!   只在领域构造与不变量检查中出现，一律经 [`KernelViolation::to_domain_error()`]
//!   显式映射为 `L1 分类 + L2 稳定码` 后才对外传播。
//! - [`code`]：MLT-ARCH-014 §8.3 的 L2 稳定错误码基线。
//!
//! IMPL-03 §236 已明确「上述类型是 Domain Kernel 的内部错误类型，不直接作为对外错误
//! 分类使用」，因此本模块不引入第五套分类，只做显式映射（RISK-LEDGER R-1 同源纪律）。

pub mod code;

mod domain_error;
mod kernel_violation;

pub use domain_error::{DomainError, DomainResult, ErrorCategory};
pub use kernel_violation::{KernelErrorKind, KernelViolation};
