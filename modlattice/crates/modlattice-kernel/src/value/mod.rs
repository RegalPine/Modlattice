//! 核心值对象（MLT-IMPL-03 §5、§9）。
//!
//! | 类型 | 语义 |
//! |---|---|
//! | [`Timestamp`] | 统一时间表达（UTC 归一 + 微秒精度文本） |
//! | [`ContentDigest`] | 内容完整性摘要（SHA-256 小写十六进制） |
//! | [`RevisionNumber`] | 修订序号基础类型 |
//! | [`canonical`] | 规范化序列化口径 v1（ADR-017） |
//!
//! 值对象共同特征：不可变、由值判等、序列化稳定、构造与验证可测。

pub mod canonical;

mod content_digest;
mod revision_number;
mod timestamp;

pub use canonical::CANONICAL_VERSION;
pub use content_digest::ContentDigest;
pub use revision_number::RevisionNumber;
pub use timestamp::Timestamp;
