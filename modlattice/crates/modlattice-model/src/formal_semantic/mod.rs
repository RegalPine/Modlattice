//! FSIR：形式语义中间表示（Formal Semantic IR）（MLT-MODEL-POC-13 / MDP6-01、MDP6-02）。
//!
//! 本模块承载「模型侧统一形式化语义对象 + 形式化映射 + 覆盖/保真 + 后端能力边界 +
//! 信任评估 + 失败诊断」的**领域类型与纯函数**。它是 MLT-MODEL-POC-13 所述 FSIR 的 Rust
//! 类型载体，落在 `modlattice-model` 层（仅依赖 `modlattice-kernel`）。
//!
//! ## 落点与单向衔接（计划 §9 / MC-09 / ADR-029 第 5 条）
//!
//! - **语义对象**住本模块（model 层）；**映射入口 + 义务产出**住
//!   `modlattice-runtime::capability::formal_fsir`（新增 `fsir_catalogue()`，复刻 P5
//!   `consistency_catalogue()` 的 OCP 先例）。
//! - 衔接方向**单向**：FSIR 产出 `obligations[]` → 汇入既有 `model.verify.formal` 能力 →
//!   FV 内核消费。**本模块绝不新增对 `modlattice-formal` 的依赖边，绝不新建第二套引擎路径。**
//! - 定量口径（覆盖率比率、可信度分数）复用 `modlattice-formal::metrics`，在 runtime 侧计算；
//!   本模块只承载定性类别，避免第二套度量。
//!
//! ## 三条贯穿本模块的纪律
//!
//! 1. **身份稳定**（§3.2/§3.5）：一律用 kernel `EntityId`/`ModelId`/`RevisionId`，不以名称/
//!    路径/显示名作身份来源。
//! 2. **摘要单一口径**（ADR-017）：`to_value()` → `modlattice_kernel::canonical` +
//!    `ContentDigest`，不实现第二套序列化。
//! 3. **零静默丢弃**（§14）：任何未表达的语义必须显式登记为 [`SemanticGap`]，
//!    不以默认值/推测补全。
//!
//! ## 词表隔离（计划 §9 门禁红线）
//!
//! [`MappingStatus`]、[`SemanticCoverage`]、
//! [`TrustLevel`] 三套新枚举的稳定文本一律避让执行十一态与 FV 结论词
//! （如映射 `REJECTED→MAP_REJECTED`、信任等级带 `TRUST_` 前缀）。由 `architecture.rs` 既有断言
//! 与本模块词表锁测试双重锁定。MDP7 追加的 [`ReproductionGrade`]
//! （带 `REPRO_` 前缀）/ [`ChangeClass`] /
//! [`InvalidationDecision`]（不含 `INVALIDATED`）同样避让，
//! 由 `architecture.rs` 的 `evidence_incremental_and_consistency_vocabularies_stay_disjoint` 锁定。
//!
//! ## 首期范围（MDP6，计划 §9 不做清单）
//!
//! 只做核心语义对象、映射/覆盖/保真词表、后端能力边界声明、信任评估与失败诊断纯函数。
//! **不做**：新建后端 crate、扩 FV Schema、第二套执行路径、`MODLATTICE_REQUIRE_TLC` 假开关。

pub mod assumption;
pub mod backend;
pub mod consistency_cache;
pub mod coverage;
pub mod diagnostics;
pub mod evidence;
pub mod gap;
pub mod incremental;
pub mod mapping;
pub mod model;
pub mod trust;

pub use assumption::{Abstraction, Assumption, AssumptionStatus};
pub use backend::{BackendCapabilityMatrix, BackendSupport, FsirBackend, semantic_category};
pub use consistency_cache::{
    ConsistencyCacheKey, ConsistencyCacheKeyError, ConsistencyCacheKeyInput,
};
pub use coverage::{CategoryCoverage, CoverageAssessment, FormalizationFidelity, SemanticCoverage};
pub use diagnostics::{
    DiagnosticVerdict, FailureFacts, FormalizationDiagnosis, FormalizationFailureClass,
    MAX_RELATIONS_CHECK, classify, locate_source_element,
};
pub use evidence::{EvidenceAssessment, ReproductionGrade, assess_reproduction};
pub use gap::{GapCause, SemanticGap};
pub use incremental::{
    ChangeClass, InvalidationDecision, MAX_IMPACT_REFS, impact_refs_truncated, invalidation_rule,
};
pub use mapping::{CoveragePolicy, FormalizationMapping, MappingStatus};
pub use model::{
    FormalSemanticModel, FsirBuildStatus, LogicalConstraint, SemanticContext, SemanticEntity,
    SemanticRelation, SemanticRelationKind, SemanticType, SemanticTypeKind, SourceModelReference,
};
pub use trust::{EngineVerdict, ProofStatus, TrustAssessment, TrustEvidence, TrustLevel, assess};
