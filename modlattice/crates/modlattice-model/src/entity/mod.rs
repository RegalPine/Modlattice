//! 模型对象与管理属性（MLT-IMPL-04 §3、§5）。
//!
//! §3 的 `Model` 四段里，`Identity` 在 [`crate::identity`]、`Content` 在 [`crate::content`]、
//! `Associations` 在 [`crate::reference`]，本模块承载 `Metadata` 与把四段绑在一起的聚合。

mod audit_stamp;
mod model;
mod model_metadata;

pub use audit_stamp::AuditStamp;
pub use model::Model;
pub use model_metadata::{ModelMetadata, ModelMetadataBuilder, ModelName, Slug};
