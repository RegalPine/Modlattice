//! # modlattice-application
//!
//! 应用服务层（ADR-005 / MLT-ARCH-006）。**应用服务是唯一能力入口**：Capability
//! Registry/Executor 与后续 REST/CLI/MCP 适配器都必须经本层收敛，不得直连领域对象
//! 或存储（R-004 的机器化落点）。
//!
//! ## 职责
//!
//! - `error`：应用层错误包络，保留领域分类并附加用例上下文（已落地）。
//! - `capability`：能力注册/发现/执行三服务（MLT-IMPL-07 §12，已落地）。
//! - `model`：模型资产用例（Schema 固定 + 修订写入 + 回读核对，B04 §1/§4）。
//! - `baseline`：Model Baseline 与 Requirement Baseline 冻结（B04 §3/§4）。
//! - `requirement`：需求建模纯领域用例 + 仓储注入完整用例（B04 §1/§2）。
//! - `service`：F7 按 ADR-005 落地 TaskFlow 用例编排。
//!
//! ## 非职责
//!
//! 不依赖 `modlattice-storage-sqlite`（SQLite Adapter 由 runtime 装配注入，
//! MLT-IMPL-02 §5.2）；不依赖 `modlattice-runtime`（装配层方向相反，ADR-018）；
//! Handler 只做契约转换，用例逻辑不得写进 Handler。

pub mod baseline;
pub mod capability;
pub mod clarification;
pub mod engineering;
pub mod error;
pub mod mapping;
pub mod model;
pub mod requirement;
pub mod verification;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-application";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use baseline::{
    BaselineMemberInput, BaselineService, CreateModelBaseline, ENTRY_DECISION, ENTRY_REQUIREMENT,
    FreezeRequirementBaseline, ModelBaselineReceipt, REQUIREMENT_BASELINE_MODEL_TYPE,
    REQUIREMENT_BASELINE_SCHEMA_VERSION, RequirementBaselineMember, RequirementBaselineReceipt,
    RequirementBaselineService,
};
pub use capability::{
    CapabilityDiscoveryService, CapabilityExecutionService, CapabilityRegistrationService,
};
pub use error::{ApplicationError, ApplicationResult};
pub use model::{AppendRevision, AssetWrite, CreateAsset, ModelAssetService};
// 六类需求内容的类型键与契约版本：唯一权威在 `requirement::store`（计划 B04 第 2 条）。
pub use requirement::store::{
    REQUIREMENT_ASSET_SCHEMA_VERSION, REQUIREMENT_CLARIFICATION_MODEL_TYPE,
    REQUIREMENT_DECISION_MODEL_TYPE, REQUIREMENT_EXTRACTION_MODEL_TYPE,
    REQUIREMENT_FINDING_MODEL_TYPE, REQUIREMENT_SOURCE_MODEL_TYPE, REQUIREMENT_SPEC_MODEL_TYPE,
    RequirementAssetWrite, RequirementStore,
};
pub use requirement::{ElementKind, RequirementModelingService};
pub use verification::{
    ModelBaselineSummary, ObligationInput, ObligationOutcome, VerificationBaselineSource,
    VerificationCommand, VerificationFiveTuple, VerificationReceipt, VerificationService,
    budget::{EngineBudget, EngineGate, EnginePermit},
};
