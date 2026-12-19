//! 模型引用与外部关联（MLT-IMPL-04 §3 `Associations`、§13）。

mod association;
mod model_reference;

pub use association::{
    AssociationKind, ModelAssociation, ModelAssociations, RequirementAssociation,
};
pub use model_reference::{ModelReference, PinnedTarget};
