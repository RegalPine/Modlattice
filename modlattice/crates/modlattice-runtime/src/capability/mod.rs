//! 能力侧装配（MLT-IMPL-07 §12 目录建议：`modlattice-runtime/capability/*`）。
//!
//! ## 为什么装配层需要存在
//!
//! `modlattice-capability` 只定义端口（`CapabilityRegistry` / `HandlerResolver` /
//! `ExecutionJournal` / `EvidenceLedger` / `CapabilityCatalog`），它**不能**依赖
//! `modlattice-repository`（后者已依赖 capability，反向依赖会成环）。因此
//! 「端口 ↔ SQLite 适配器」的桥接只能落在本 crate（MLT-IMPL-02 §5.2 依赖矩阵）。
//!
//! ## 三个文件的分工
//!
//! | 文件 | 承载 |
//! |---|---|
//! | [`handler_resolver`] | 实现侧解析：静态 Handler 绑定 + 能力契约的持久化目录桥接 |
//! | [`execution_coordinator`] | 执行侧记账：执行记录/证据端口桥接 + 执行器装配自检 |
//! | [`contract_validator`] | 契约侧判定：把 `modlattice-schema` 的 JSON Schema 引擎接进 `ContractValidator` 端口（ADR-018） |
//!
//! ## 装配层不是业务层（IMPL-02 §4.8）
//!
//! 本模块**只做类型之间的转换与接线**：不判定状态迁移（交给
//! [`modlattice_capability::ensure_transition`]）、不判定授权（交给
//! [`modlattice_capability::PermissionCheckPort`]）、不实现 Schema 判定（委托给
//! [`modlattice_schema::JsonSchemaValidator`]，见 [`contract_validator`]）、不复制错误词表
//! （仓储错误经 `to_domain_error()` 单点上浮）。任何需要写 `if status == ...`
//! 的冲动都应下沉到 capability 或 repository。

pub mod consistency;
pub mod contract_validator;
pub mod engineering;
pub mod execution_coordinator;
pub mod formal;
pub mod formal_fsir;
pub mod handler_resolver;
pub mod incremental;
pub mod model;
pub mod prototype;
pub mod requirement;
pub mod taskflow_scene;

pub use consistency::{CONSISTENCY_CAPABILITY_VERSION, ConsistencyHandler, consistency_catalogue};
pub use contract_validator::SchemaContractValidator;
pub use engineering::{
    ENGINEERING_CAPABILITY_VERSION, EngineeringCapabilityHandler, EngineeringCapabilitySpec,
    engineering_catalogue,
};
pub use formal::{
    FORMAL_CAPABILITY_VERSION, FormalCapabilitySpec, FormalVerificationHandler,
    build_formal_handlers, formal_catalogue,
};
pub use formal_fsir::{FSIR_CAPABILITY_VERSION, FsirHandler, fsir_catalogue};
pub use incremental::{INCREMENTAL_CAPABILITY_VERSION, IncrementalHandler, incremental_catalogue};

pub use execution_coordinator::{
    ExecutionCoordinator, ExecutionCoordinatorBuilder, SqliteEvidenceLedger, SqliteExecutionJournal,
};
pub use handler_resolver::{
    PersistentCapabilityCatalog, StaticHandlerResolver, persistent_registry,
};
pub use model::{
    LanguageAdapterHandler, MODEL_CAPABILITY_VERSION, ModelCapabilitySpec, ModelMappingHandler,
    model_catalogue, modeling_catalogue,
};
pub use prototype::{
    PROTOTYPE_CAPABILITY_VERSION, PrototypeCapabilityHandler, PrototypeCapabilitySpec,
    prototype_catalogue,
};
pub use requirement::{
    REQUIREMENT_CAPABILITY_VERSION, REQUIREMENT_RULE_VERSION, RULE_ACCEPTANCE_OBSERVABILITY,
    RULE_BEHAVIOR_ACTOR_BOUND, RULE_CONSTRAINT_QUANTIFIED, RULE_IDENTITY_STABLE,
    RULE_TRACEABILITY_SOURCE_PRESENT, RULE_VERIFIABILITY_VAGUE_TERM_HINT,
    RequirementCapabilitySpec, RequirementModelingHandler, VAGUE_TERMS, requirement_catalogue,
    requirement_rules,
};
pub use taskflow_scene::{
    TASKFLOW_SCENE_CAPABILITY_VERSION, TaskFlowSceneCapabilitySpec, TaskFlowSceneHandler,
    taskflow_scene_catalogue,
};
