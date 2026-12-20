//! # modlattice-schema
//!
//! Schema 定义与模型运行时（MLT-IMPL-05 / MLT-ARCH-004，组件归属见 MLT-ADR-018）。
//!
//! ## 职责
//!
//! 定义 Schema 契约的**结构、类型、解析、验证、序列化与兼容性判定**，并保证六条
//! 纪律在类型层与构造期成立：定义五态生命周期且发布必经 VALIDATING（§4.2/§4.3）、
//! 类型系统以 IMPL-05 §5.1 十类为 P0 且表外类型显式拒绝（§5.1 + ADR-018）、
//! 解析五阶段逐一留痕且「解析成功 ≠ 验证通过」（§7.1）、四层验证齐备且
//! 「未执行的检查不得记为通过」（§9）、Schema 引用解析确定性且禁止默认回退
//! （§6.2）、兼容性四值中 UNKNOWN 不视为兼容且迁移只产新修订（§11）。
//!
//! ## 模块地图（ADR-018：以模块而非 crate 达成关注点分离）
//!
//! | 模块 | 权威条款 | 职责 |
//! |---|---|---|
//! | [`definition`] | §4 | Schema 定义聚合与五态生命周期 |
//! | [`types`] | §5 | 十类类型、字段、关系、约束、扩展与类型注册表 |
//! | [`loader`] | §6.1 | 文档 → 定义（三不职责，结果恒 `DRAFT`） |
//! | [`resolver`] | §6.2 / §7.2 / §8 | Schema 引用解析、六类类型识别、引用五问 |
//! | [`parser`] | §7.1 | 模型解析五阶段（解析成功 ≠ 验证通过） |
//! | [`validation`] | §9 | 四层验证引擎、结构化结果、规则要素、引擎端口 |
//! | [`serialization`] | §10 | 契约文档与规范化摘要（复用 kernel，ADR-017） |
//! | [`compatibility`] | §11 | 兼容性四值判定与迁移（产新修订，不覆盖原修订） |
//! | [`error`] | §13 | 失败分类与稳定码（对齐 MLT-14-01 §9.3） |
//!
//! ## 非职责
//!
//! - **不做持久化**：本 crate 无 SQLite/仓库依赖（MLT-IMPL-02 §5.2 禁项），加载器与
//!   解析器都不触发事务；存取归 `modlattice-repository`（F5）。
//! - **不做装配**：`modlattice-runtime` 只承载装配与 Handler 解析，任何验证/解析/
//!   序列化语义都留在本 crate（ADR-018 §Decision 2，由
//!   `modlattice-runtime/tests/architecture.rs` 断言锁定）。
//! - **不做权限判定**：引用解析只区分「不存在」与「无权访问」两种结论，授权事实由
//!   上层提供（F6 的授权钩子）。
//!
//! ## 词表口径（阶段 1 决策，随 ADR-018 归档）
//!
//! - **契约 JSON 键名一律 camelCase**，并用 `deny_unknown_fields` 关闭未知字段。
//!   IMPL-05 未给出任何 JSON 样例，而错误定位路径已全线使用 camelCase
//!   （`$.typeDefinitions` / `$.jsonSchema` / `$.extensionDefinitions`）；
//!   再让文档键名走 snake_case 会让「同一条路径的两种写法」并存。枚举值沿用
//!   `camelCase`（类型键等）与 `SCREAMING_SNAKE_CASE`（状态、结论、阶段）。
//! - **不建第二套引用词表**：`SchemaId` / `SchemaReference` / `SchemaVersion` /
//!   `ModelTypeKey` / `ModelReference` 全部复用 `modlattice-model`（F3 已 VERIFIED），
//!   这是 MLT-IMPL-02 §5.2 允许 `schema → model` 边的唯一语义理由。
//! - **文本规则是第二份实现**（见 `text.rs` 的模块文档）：model 侧同名规则为
//!   `pub(crate)`，kernel 不承载文本规则；一致性由
//!   `tests/text_rules_do_not_drift_between_model_and_schema.rs` 锁定，
//!   「正式上移到 kernel」登记为阶段 2 收口项。
//!
//! ## 类型系统口径（B05／ADR-024 收口）
//!
//! P0 类型集合 = MLT-IMPL-05 §5.1 十类基础类型（[`PrimitiveType`]）**加上**
//! MLT-ARCH-004 §5.2 的 Number/Duration/Identifier/URI、§5.4 的 List/Set/Map、
//! §5.6 的 Domain Type，以及 MLT-04-03 的 Record/Union/Optional。这些组合形态不再是
//! “未覆盖缺口”：[`ExtendedType`] 八类与 [`TypeRef`] 的 13 个变体都由 [`TypeResolver`]
//! 给出**可验证语义**（完整 ISO-8601 时段、RFC 3986 URI-reference、按规则的
//! UUID/ULID/业务编码、canonical 值去重的 Set、声明期关闭不可表示键的 Map、
//! 两轴区分的 Optional、至少命中一个分支的 Union），并受深度/问题上限约束。
//! [`crate::projection`] 提供 [`TypeRef`] → JSON Schema 2020-12 的投影与外部
//! `$ref` 闸门；判定结论由 [`EngineStamp`] 归因到具体引擎与规则版本。
//! 旧 `Base`/`Array`/`Named` 线形态与历史内容摘要不变（兼容性口径见 ADR-024、
//! 锁定于 `tests/type_semantics_complete.rs` 与 `tests/canonical_serialization.rs`）。
//! 运行时粗筛已迁回本 crate：Capability Handler 只委托 [`TypeResolver`]，不再自写判定。

pub mod compatibility;
pub mod definition;
pub mod error;
pub mod loader;
pub mod parser;
pub mod projection;
pub mod resolver;
pub mod serialization;
pub mod types;
pub mod validation;

pub(crate) mod text;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-schema";

// ---------------------------------------------------------------------------
// 公共 API 显式收口（MLT-IMPL-02 §15）：按模块分组，只导出上层真正需要的名字。
// ---------------------------------------------------------------------------

// —— 跨层复用的身份与引用（复用 model 词表，见模块文档「词表口径」）——
pub use modlattice_kernel::{ContentDigest, ModelId, RevisionId, SchemaId, Timestamp};
pub use modlattice_model::{ModelReference, SchemaReference, SchemaVersion};

// —— 定义与生命周期 ——
pub use definition::{
    JSON_SCHEMA_DIALECT, SchemaDefinition, SchemaIdentity, SchemaMetadata, SchemaName, SchemaStatus,
};

// —— 类型系统 ——
pub use types::{
    ConstraintDefinition, ConstraintKey, ConstraintKind, ConstraintTarget, ExtendedType,
    ExtensionDefinition, ExtensionKey, ExtensionPayload, FIELD_NAMESPACE, FieldDefinition,
    FieldIdentity, FieldKey, IdentifierRule, MachineCheckable, NumberBound, PrimitiveType,
    RecordField, RelationshipCardinality, RelationshipDefinition, RelationshipDefinitionBuilder,
    RelationshipKey, RelationshipKind, RuleIdentity, TypeDefinition, TypeKey, TypeRef,
    TypeRegistry, UnknownFieldPolicy,
};

// —— 加载 ——
pub use loader::{LoadedSchema, MAX_SOURCE_BYTES, SchemaLoader};

// —— 解析与解析器 ——
pub use parser::{ModelParser, ParseBinding, ParseStage, ParsedModel, StageOutcome, StageRecord};
pub use resolver::{
    DirectoryEntry, DirectoryReferenceResolver, FORBIDDEN_LATEST, InMemorySchemaResolver,
    ParsedReference, ReferenceKind, ReferenceOutcome, ReferenceProblem, ReferenceRequest,
    ReferenceResolver, ResolvedTarget, SchemaResolver, TypeResolver, TypeRule, TypeRules,
    collect_reference_candidates, is_reference_text, parse_reference,
};

// —— 验证 ——
pub use validation::{
    EngineStamp, EvaluationStrategy, IssueLocation, JsonSchemaValidator, LayerResult, RuleType,
    SchemaValidator, Severity, StructuralFailure, ValidationEngine, ValidationIssue,
    ValidationLayer, ValidationRequest, ValidationResult, ValidationResultBuilder, ValidationRule,
    ValidationRuleImplementation, ValidationRuleSet, ValidationStatus, normalize_instance_path,
    rule_fn,
};

// —— JSON Schema 投影（B05 第 8 条）——
pub use projection::{
    JsonSchemaProjector, PROJECTION_ENGINE, PROJECTION_VERSION, TYPE_RULE_ENGINE_VERSION,
    assert_internal_refs_only, extended_hint,
};

// —— 序列化与契约 ——
pub use serialization::{
    SchemaContract, canonical_contract_text, contract_digest, contract_of, instance_digest,
};

// —— 兼容性与迁移 ——
pub use compatibility::{
    ChangeAspect, ChangeEffect, CompatibilityAssessment, CompatibilityLevel, MigrationOutcome,
    MigrationPlan, SchemaChange, assess,
};

// —— 错误 ——
pub use error::{SchemaFailure, SchemaResult};
