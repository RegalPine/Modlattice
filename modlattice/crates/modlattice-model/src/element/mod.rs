//! 模型元素、关系与文档（MLT-IMPL-01 §7.3 的 Element / Relationship / Document）。

mod element_id;
mod identity_mapping;
mod model_document;
mod model_element;
mod model_relationship;

pub use element_id::ELEMENT_NAMESPACE;
pub use element_id::ElementId;
pub use identity_mapping::{IdentityMapping, IdentityOrigin, NativeElementIdentity};
pub use model_document::ModelDocument;
pub use model_element::{ElementKind, ModelElement};
pub use model_relationship::{ModelRelationship, RelationshipKind};
