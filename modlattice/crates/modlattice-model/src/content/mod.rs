//! 模型内容（MLT-IMPL-04 §7）。
//!
//! Content 是「模型真正承载的语义数据」，与 Metadata（管理属性）、Revision（修订记录）
//! 分属三段，§11 要求三者语义不得合并。

mod content_digest;
mod model_content;
mod native;
mod schema_reference;

pub use content_digest::ContentDigest;
pub use model_content::ModelContent;
pub use native::{MediaType, NativeContentReference};
pub use schema_reference::{SchemaReference, SchemaVersion};
