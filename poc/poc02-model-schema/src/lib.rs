//! POC-02 Model & Schema 运行时（ARCH-015 §8）。
//!
//! 验证目标（ARCH-015 §8.2）：Schema 表达、实例校验、内容寻址身份、跨模型引用、
//! Schema 版本兼容性、以及「Model 绑定 Schema id+version」的运行时机制可行性。
//!
//! **高危项处理（RISK-LEDGER R-4 / ARCH-000 §7 约束 8）**：本 PoC **不裁决**类型系统三套
//! 并存口径（MLT-04-03 规范视角 vs ARCH-004 运行时视角 vs 13-02），仅以 **ARCH-004 运行时
//! 视角为工作假设**验证机制，且校验引擎经可替换 `SchemaValidator` trait 封装（呼应 R-009，
//! 不焊死 jsonschema 选型）。任何"类型系统统一"结论一律留待正式裁决。

pub mod binding;
pub mod compat;
pub mod instance;
pub mod reference;
pub mod runtime;
pub mod schema_def;

pub use binding::ModelBinding;
pub use compat::{CompatVerdict, assess_compatibility};
pub use instance::{ModelInstance, canonicalize};
pub use reference::{ModelRegistry, Reference, parse_reference};
pub use runtime::{JsonSchemaValidator, SchemaRuntime, SchemaValidator};
pub use schema_def::SchemaDef;
