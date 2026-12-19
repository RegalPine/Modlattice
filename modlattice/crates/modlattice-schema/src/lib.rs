//! # modlattice-schema
//!
//! Schema 与模型运行时（MLT-IMPL-05 / MLT-ARCH-004）。
//!
//! ## 职责
//!
//! 按 ADR-018 的裁决，Schema **定义**与 Loader/Parser/Resolver/Validation/Serialization
//! 五类**运行时执行组件**全部落在本 crate，以模块而非 crate 达成「定义与执行机制分离」：
//!
//! - `validation`：验证结果词表（已落地）。
//! - `definition` / `types` / `resolver` / `parser` / `serialization`：F4 落地。
//!   `serialization` 复用 `modlattice-kernel` 的 canonical 口径，不另建摘要实现（ADR-017）。
//!
//! ## 非职责
//!
//! `modlattice-runtime` 只做装配，不承载本 crate 的任何业务语义（ADR-018 §Decision 2）；
//! 本 crate 不依赖 SQLite、CLI（MLT-IMPL-02 §5.2）。
//!
//! ## 类型系统 interim 口径
//!
//! 阶段 1 的 P0 类型集合为 MLT-IMPL-05 §5.1 十类；MLT-ARCH-004 §5.2/§5.4/§5.6 与
//! MLT-04-03 的其余口径**显式登记为未覆盖缺口**，不得写成已具备（ADR-018 §Decision 3、
//! RISK-LEDGER R-4）。

pub mod validation;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-schema";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use validation::{Severity, ValidationStatus};
