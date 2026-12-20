//! Prototype 身份与版本（MLT-ARCH-008 §4.1、§6.2、MLT-08-01 §3）。
//!
//! ## 身份来源
//!
//! `PrototypeId` 定义在 `modlattice-kernel`（ADR-002 身份体系单点定义），本模块不重复
//! 定义 newtype，只负责 Prototype 层面的**身份规则**与**版本语义**。
//!
//! ## 版本不可变性（ARCH-008 §6.2）
//!
//! `PrototypeVersion` 是 SemVer 三字段（major/minor/patch），一旦发布**不可原位修改**。
//! 修改已发布资产必须发布新版本——本 crate 不提供版本字段的 setter。

pub mod definition;
pub mod version;

pub use definition::PrototypeDefinition;
pub use version::PrototypeVersion;
