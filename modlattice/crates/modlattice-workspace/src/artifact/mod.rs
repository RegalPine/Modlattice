//! Artifact 管理（MLT-ARCH-010 §6）。

pub mod ownership;
pub mod registry;

pub use ownership::WorkspaceFileOwnership;
pub use registry::{
    ArtifactRecord, ArtifactRecordBuilder, ArtifactRegistry, ArtifactType, GenerationStatus,
};
