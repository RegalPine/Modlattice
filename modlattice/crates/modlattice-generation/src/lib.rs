//! # modlattice-generation
//!
//! Prototype Mapping、模板引擎、Generation Planner/Engine、文件写入、冲突管理与追踪
//! （MLT-ARCH-009 / MLT-08-03~05）。
//!
//! ## 职责
//!
//! - [`mapping`]：Mapping 定义、规则、解析与验证。
//! - [`template`]：模板引擎抽象（ADR-008 Decision 2）+ MiniJinja 适配器。
//! - [`error`]：Generation 层错误模型（复用 kernel 词表）。
//!
//! ## 关键约束
//!
//! - **确定性渲染**（ADR-008 Decision 1）：同输入字节一致。
//! - **引擎可替换**（ADR-008 Decision 2）：经 [`template::TemplateEngine`] trait。
//! - **Dry Run 强制前置**（ADR-008 Decision 3）：零副作用。
//! - **首期≥R1 复现级别**（MLT-08-05 §12.5）。
//!
//! ## 非职责
//!
//! 不依赖 SQLite、MCP；不定义 Prototype 领域模型（归 modlattice-prototype）。

pub mod conflict;
pub mod engine;
pub mod error;
pub mod io;
pub mod mapping;
pub mod planner;
pub mod template;
pub mod trace;
pub mod writer;

/// 稳定 crate 标识。
pub const CRATE_NAME: &str = "modlattice-generation";

// 公共 API 显式收口。
pub use conflict::{
    ConflictDetector, ConflictReport, ConflictType, GenerationJournal, JournalEntry, JournalResult,
};
pub use engine::{
    ExecutionScheduler, GenerationEngine, GenerationOutput, GenerationResult, GenerationTask,
    MappingEngine, RuleExecutionResult, TaskStatus, WrittenFile,
};
pub use error::GenerationFailure;
pub use io::{RootedFs, RootedOps, TargetKind};
pub use mapping::{
    InputSelector, MappingCheck, MappingParser, MappingResolution, MappingResolver, MappingRule,
    MappingValidator, MappingVersion, PrototypeMapping, TargetType, Transformation,
};
pub use planner::{
    BaselineRef, BaselineResolver, DryRunExecutor, DryRunResult, GenerationPlan, GenerationPlanner,
    GenerationRequest, PlannedArtifact, PreconditionCheck, PreconditionChecker,
    PreconditionContext, PreconditionResult, PrototypeResolver, ResolvedPrototype,
};
pub use template::{
    MiniJinjaEngine, NamingStrategy, PathResolver, TemplateContext, TemplateEngine,
    TemplateReference, TemplateRegistry, TemplateValidator, ctx_str, ctx_value, empty_context,
};
pub use trace::{
    ArtifactGenerationTrace, ArtifactOwnership, ArtifactRecord, ChangeDetector, ChangeRecord,
    ChangeType, ContentDigestManager, GenerationBaseline, GenerationFingerprint, GenerationHistory,
    GenerationReport, ReproducibilityChecker, ReproducibilityResult,
};
pub use writer::{
    ArtifactWriter, FileStateDetector, FileStatus, HybridRegion, OverwritePolicy, WriteGrant,
    WriteOwnership, WriteResult,
};
