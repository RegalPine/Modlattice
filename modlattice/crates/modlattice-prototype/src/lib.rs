//! # modlattice-prototype
//!
//! Prototype 资产层（MLT-ARCH-008 / MLT-08-01~02）。Prototype 的身份、分类、生命周期、
//! 资产模型、组合依赖与错误模型在此定义。
//!
//! ## 职责
//!
//! 定义 Prototype 资产的**身份、分类、生命周期、技术配置、模型兼容性、项目结构、
//! 文件模板、依赖定义、组合关系与错误模型**，并保证以下领域规则在类型层与构造期成立：
//!
//! - 身份与名称分离（ARCH-008 §4.1）。
//! - 版本不可变（ARCH-008 §6.2）。
//! - 生命周期由领域操作驱动（ARCH-008 §6.3）。
//! - UNKNOWN 兼容性不视为 COMPATIBLE（MLT-08-02 §7.5）。
//! - 循环依赖导致验证失败（MLT-08-02 §8.7）。
//! - 资产路径限制在 Prototype 边界内（MLT-08-02 §9.3）。
//!
//! ## 模块地图（对 MLT-ARCH-008 / MLT-08-01~02）
//!
//! | 模块 | 规范 | 内容 |
//! |---|---|---|
//! | [`identity`] | ARCH-008 §4、§6 | [`PrototypeDefinition`] + [`PrototypeVersion`] |
//! | [`category`] | ARCH-008 §5、MLT-08-01 §4 | 分类/架构/成熟度/适用范围受控词表 |
//! | [`lifecycle`] | ARCH-008 §6.3 | [`PrototypeLifecycleStatus`] 六态转换表 |
//! | [`assets`] | MLT-08-01 §5 | 技术配置/兼容性/结构/模板/依赖/扩展/验证 |
//! | [`composition`] | MLT-08-01 §6 | 组合类型 + 依赖图（环检测 + 拓扑排序） |
//! | [`error`] | §14 | [`PrototypeFailure`]：错误配对复用 kernel 词表 |
//! | [`manifest`] | MLT-08-02 全篇 | [`PrototypeManifest`] 解析/验证/转换 |
//!
//! ## 非职责
//!
//! 不依赖 SQLite、模板引擎、MCP；不定义 Registry
//! 端口（归 P4-2）；不定义执行状态（唯一权威 ARCH-014 §8.1 十一态）。
//!
//! ## 词表隔离纪律
//!
//! Prototype 生命周期六态 vs Model 六态 vs Execution 十一态是三个不同对象的状态词表，
//! 不得混用、不得互相扩充。交叉断言落在 `modlattice-runtime/tests/architecture.rs`。

pub mod assets;
pub mod category;
pub mod composition;
pub mod error;
pub mod identity;
pub mod lifecycle;
pub mod manifest;
pub mod services;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-prototype";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use assets::{
    CompatibilityResult, DependencyDefinition, DependencyType, DirectoryEntry, ExtensionPoint,
    FileOwnership, FileTemplate, ModelCompatibility, ProjectStructure, SchemaRequirement, Severity,
    TechnologyProfile, ValidationRule, ValidationScope, VersionConstraint,
};
pub use category::{ArchitectureType, MaturityLevel, PrototypeCategory, ScopeLevel};
pub use composition::{CompositionType, DependencyEdge, DependencyGraph};
pub use error::PrototypeFailure;
pub use identity::definition::PrototypeName;
pub use identity::{PrototypeDefinition, PrototypeVersion};
pub use lifecycle::PrototypeLifecycleStatus;
pub use manifest::{
    BuildItem, DiagnosticSeverity, ExtensionNamespace, GenerationCapability, ManifestAssets,
    ManifestCompatibility, ManifestDependency, ManifestGeneration, ManifestLifecycle,
    ManifestMetadata, ManifestParser, ManifestPrototypeSection, ManifestSchemaRequirement,
    ManifestTechnology, ManifestValidation, ManifestValidator, ManifestVersion, PrototypeManifest,
    PublisherInfo, TechnologyItem, TechnologyRole, ValidationDiagnostic, ValidationReport,
};
pub use services::{
    CandidateDescriptor, CatalogEntry, CompatibilityCheckReport, CompatibilityChecker,
    CompatibilityDimension, DimensionResult, DiscoveryQuery, LoadStep, LocalPrototypeStorage,
    PROTOTYPE_ID_NAMESPACE, PackageIntegrityChecker, PrototypeCatalog, PrototypeContext,
    PrototypeDiscoveryService, PrototypeLoader, PrototypeValidationReport, PrototypeValidator,
    PrototypeVersionManager, ValidationDiagnosticEntry, VersionRecord,
};

// kernel 身份的便利性再导出（同 modlattice-model 约定）。
pub use modlattice_kernel::PrototypeId;
