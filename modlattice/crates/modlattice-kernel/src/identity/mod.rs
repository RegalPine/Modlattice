//! 领域身份体系（MLT-IMPL-03 §4）。
//!
//! - [`EntityId`]：通用实体身份基础（§5 值对象表第一行）。
//! - 领域专属 newtype：`ModelId`、`SchemaId`、`ProjectId`、`WorkspaceId`、`ActorId`、
//!   `CorrelationId`、`ExecutionId` 等，全部上浮到 crate 根供上层直接使用。
//!
//! ## 混用不可能（§12 第 1 项）
//!
//! 以下写法**不通过编译**：把一种领域身份当作另一种使用。
//!
//! ```compile_fail
//! use modlattice_kernel::{ModelId, SchemaId};
//!
//! fn takes_schema(id: SchemaId) -> SchemaId {
//!     id
//! }
//!
//! let model = ModelId::generate();
//! takes_schema(model);
//! ```
//!
//! 同样不通过编译的是「从文本隐式得到身份」与「身份之间自动转换」：
//!
//! ```compile_fail
//! use modlattice_kernel::{ModelId, RevisionId};
//!
//! let revision = RevisionId::generate();
//! let model = ModelId::from(revision);
//! ```
//!
//! ## 运行时负例
//!
//! 反序列化是外部输入的唯一入口，格式不符即在运行期失败而不是静默生成错误身份，
//! 见 `tests/identity_format.rs` 与 `tests/identity_isolation.rs`。

mod entity_id;
mod newtypes;
mod tenant_id;

pub use entity_id::EntityId;
pub use newtypes::{
    ActorId, ArtifactId, AssetId, BaselineId, CorrelationId, EventId, ExecutionId, ModelId,
    PrincipalId, ProjectId, PrototypeId, RequirementId, RevisionId, SchemaId, ValidationId,
    VersionId, WorkflowId, WorkspaceId,
};
pub use tenant_id::TenantId;
