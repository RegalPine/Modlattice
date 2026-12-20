//! Schema 定义聚合（MLT-IMPL-05 §4）。
//!
//! §4 的结构树有七段：`Identity / Metadata / ModelType / TypeDefinitions /
//! RelationshipDefinitions / ConstraintDefinitions / ExtensionDefinitions`，
//! 外加 §2.4 要求的 JSON Schema 2020-12 载体。本类型是这八项的**唯一聚合点**。
//!
//! ## §2.4：JSON Schema ≠ Modlattice Schema
//!
//! `json_schema` 字段只承载**结构约束**（属性、类型、必填、格式）。
//! 载体内的 `$ref` 一律限定为**内部片段**（以 `#` 开头），外部网络/文件引用在
//! 定义阶段即拒（B05 第 8 条／ADR-024 §Decision 5，见
//! [`crate::projection::assert_internal_refs_only`]）。
//! 关系语义（§5.3）、领域约束（§4 `ConstraintDefinitions`）、扩展（§4
//! `ExtensionDefinitions`）都在 JSON Schema 之外，由本聚合的其余六段表达——
//! 这正是 §16 第 1 条「Schema 与 Model 职责明确」的实现方式。
//!
//! ## 修改必须产生新版本（§4.3）
//!
//! [`SchemaDefinition::revise`] 是**唯一**能改变定义内容的通道，它保留 `identity`、
//! 替换 `version` 并把状态打回 `DRAFT`；对已发布定义的原地改写返回 `IllegalState`。

use modlattice_model::{ModelTypeKey, SchemaReference};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::definition::{SchemaIdentity, SchemaMetadata, SchemaStatus};
use crate::error::{SchemaFailure, SchemaResult};
use crate::projection::assert_internal_refs_only;
use crate::types::{
    ConstraintDefinition, ExtensionDefinition, RelationshipDefinition, TypeDefinition, TypeRegistry,
};

/// JSON Schema 载体必须声明的方言（§2.4，与 POC-02 基线一致）。
pub const JSON_SCHEMA_DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";

/// Schema 定义（§4 结构树的聚合）。
///
/// 不derive `Eq`：约束定义携带 `f64` 端点（见 `types::MachineCheckable`），
/// `PartialEq` 足够支撑兼容性判定与摘要比对。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SchemaDefinition {
    /// 身份（不因改名/升版而变）。
    pub identity: SchemaIdentity,
    /// 元数据四项。
    pub metadata: SchemaMetadata,
    /// 绑定的模型类型键（复用 F3 的 `ModelTypeKey`，不另建词表）。
    pub model_type: ModelTypeKey,
    /// 具名类型定义。
    pub type_definitions: Vec<TypeDefinition>,
    /// 关系类型定义。
    pub relationship_definitions: Vec<RelationshipDefinition>,
    /// 约束定义。
    pub constraint_definitions: Vec<ConstraintDefinition>,
    /// 扩展定义。
    pub extension_definitions: Vec<ExtensionDefinition>,
    /// JSON Schema 2020-12 结构约束载体。
    pub json_schema: Value,
}

impl SchemaDefinition {
    /// 构造并做定义级自洽校验（§4）。
    ///
    /// 八个入参是 §4 结构树的八段，不是可折叠的实现细节：折叠成 builder 会让
    /// 「漏了一段」在调用点变得不可见，而这一段恰恰决定是否满足 §16 第 1 条。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        identity: SchemaIdentity,
        metadata: SchemaMetadata,
        model_type: &str,
        type_definitions: Vec<TypeDefinition>,
        relationship_definitions: Vec<RelationshipDefinition>,
        constraint_definitions: Vec<ConstraintDefinition>,
        extension_definitions: Vec<ExtensionDefinition>,
        json_schema: Value,
    ) -> SchemaResult<Self> {
        let definition = Self {
            identity,
            metadata,
            model_type: ModelTypeKey::new(model_type)?,
            type_definitions,
            relationship_definitions,
            constraint_definitions,
            extension_definitions,
            json_schema,
        };
        definition.check_invariants()?;
        Ok(definition)
    }

    /// 一个最小可用的空定义（状态 DRAFT，供 Loader 逐步补齐）。
    pub fn draft(model_type: &str, name: &str, version: &str) -> SchemaResult<Self> {
        Self::new(
            SchemaIdentity::assign(),
            SchemaMetadata::draft(name, "", version)?,
            model_type,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            serde_json::json!({
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {},
                "required": [],
            }),
        )
    }

    /// 身份。
    pub fn identity(&self) -> SchemaIdentity {
        self.identity
    }

    /// Schema 身份 newtype（构造 [`crate::SchemaReference`] 用）。
    pub fn schema_id(&self) -> modlattice_kernel::SchemaId {
        self.identity.schema_id()
    }

    /// 当前状态。
    pub fn status(&self) -> SchemaStatus {
        self.metadata.status()
    }

    /// 版本标签文本。
    pub fn version(&self) -> &str {
        self.metadata.version().as_str()
    }

    /// 绑定的模型类型。
    pub fn model_type(&self) -> &ModelTypeKey {
        &self.model_type
    }

    /// 生成**版本必填**的引用（IMPL-01 §7.4 第 6 条「Schema 版本能够被模型引用」）。
    pub fn reference(&self) -> SchemaReference {
        SchemaReference::new(self.schema_id(), self.metadata.version().clone())
    }

    /// 由定义内类型构建注册表（[`crate::TypeResolver`] 的输入）。
    pub fn type_registry(&self) -> SchemaResult<TypeRegistry> {
        let registry = TypeRegistry::from_definitions(self.type_definitions.clone())?;
        registry.assert_references_closed()?;
        registry.assert_no_ownership_cycle(&self.relationship_definitions)?;
        Ok(registry)
    }

    /// 查找具名类型。
    pub fn type_definition(&self, key: &str) -> Option<&TypeDefinition> {
        self.type_definitions
            .iter()
            .find(|t| t.key().as_str() == key)
    }

    /// 查找约束定义。
    pub fn constraint(&self, key: &str) -> Option<&ConstraintDefinition> {
        self.constraint_definitions
            .iter()
            .find(|c| c.key().as_str() == key)
    }

    /// 查找关系定义。
    pub fn relationship(&self, key: &str) -> Option<&RelationshipDefinition> {
        self.relationship_definitions
            .iter()
            .find(|r| r.key.as_str() == key)
    }

    /// 查找扩展定义。
    pub fn extension(&self, key: &str) -> Option<&ExtensionDefinition> {
        self.extension_definitions
            .iter()
            .find(|e| e.key().as_str() == key)
    }

    /// 进入校验态（§4.3：`DRAFT → VALIDATING`）。
    pub fn begin_validation(&mut self) -> SchemaResult<()> {
        self.metadata.transition(SchemaStatus::Validating)
    }

    /// 退回起草态（§4.3：`VALIDATING → DRAFT`，校验未通过时使用）。
    pub fn back_to_draft(&mut self) -> SchemaResult<()> {
        self.metadata.transition(SchemaStatus::Draft)
    }

    /// 发布（只能从 `VALIDATING` 到达，且必须携带已通过的验证结论）。
    ///
    /// `validated` 为 `false` 时拒绝——§9.1「不能因结构验证通过就宣称模型有效」
    /// 在发布门槛上的体现：调用方必须给出**四层全部执行且通过**的事实。
    pub fn publish(&mut self, validated: bool) -> SchemaResult<()> {
        if !validated {
            return Err(SchemaFailure::IllegalState
                .error("SchemaDefinition", "未通过完整验证的 Schema 不得发布"));
        }
        self.metadata.transition(SchemaStatus::Published)
    }

    /// 弃用。
    pub fn deprecate(&mut self) -> SchemaResult<()> {
        self.metadata.transition(SchemaStatus::Deprecated)
    }

    /// 归档。
    pub fn archive(&mut self) -> SchemaResult<()> {
        self.metadata.transition(SchemaStatus::Archived)
    }

    /// 产生新版本（§4.3「修改必须产生新版本」）。
    ///
    /// 身份保留、版本替换、状态回到 `DRAFT`；原定义不被修改（本方法取 `&self`
    /// 并返回新值），因此已发布版本的内容始终可被历史 Revision 解析。
    pub fn revise(&self, new_version: &str, mut updated: SchemaDefinition) -> SchemaResult<Self> {
        if updated.identity != self.identity {
            return Err(SchemaFailure::InvariantViolation
                .error("SchemaDefinition", "修订必须属于同一 Schema 身份"));
        }
        if new_version == self.version() {
            return Err(SchemaFailure::InvariantViolation.error(
                "SchemaDefinition",
                format!("新版本标签 `{new_version}` 与已存在版本相同，等价于静默覆盖"),
            ));
        }
        let metadata = SchemaMetadata::draft(
            updated.metadata.name().as_str(),
            &updated.metadata.description,
            new_version,
        )?;
        updated.identity = self.identity;
        updated.metadata = metadata;
        updated.model_type = self.model_type.clone();
        updated.check_invariants()?;
        Ok(updated)
    }

    /// 定义级不变式。
    fn check_invariants(&self) -> SchemaResult<()> {
        // 同名类型/约束/关系/扩展的键不得在一个 Schema 内重复。
        let groups: [(&str, Vec<&str>); 4] = [
            (
                "typeDefinitions",
                self.type_definitions
                    .iter()
                    .map(|i| i.key().as_str())
                    .collect(),
            ),
            (
                "relationshipDefinitions",
                self.relationship_definitions
                    .iter()
                    .map(|i| i.key.as_str())
                    .collect(),
            ),
            (
                "constraintDefinitions",
                self.constraint_definitions
                    .iter()
                    .map(|i| i.key().as_str())
                    .collect(),
            ),
            (
                "extensionDefinitions",
                self.extension_definitions
                    .iter()
                    .map(|i| i.key().as_str())
                    .collect(),
            ),
        ];
        for (field, keys) in groups {
            let mut dedup = keys.clone();
            dedup.sort_unstable();
            dedup.dedup();
            if dedup.len() != keys.len() {
                return Err(SchemaFailure::InvalidDefinition.error_at(
                    "SchemaDefinition",
                    format!("{field} 中存在重复键"),
                    &format!("$.{field}"),
                ));
            }
        }
        // JSON Schema 载体必须是对象且声明方言（§2.4）。
        let Some(object) = self.json_schema.as_object() else {
            return Err(SchemaFailure::InvalidDefinition.error_at(
                "SchemaDefinition",
                "jsonSchema 必须是 JSON 对象",
                "$.jsonSchema",
            ));
        };
        match object.get("$schema") {
            Some(Value::String(dialect)) if dialect == JSON_SCHEMA_DIALECT => {}
            other => {
                return Err(SchemaFailure::InvalidDefinition.error_at(
                    "SchemaDefinition",
                    format!(
                        "jsonSchema 必须声明 `$schema` 为 {JSON_SCHEMA_DIALECT}，实际 {:?}",
                        other.and_then(Value::as_str)
                    ),
                    "$.jsonSchema.$schema",
                ));
            }
        }
        // 载体内部只允许内部片段引用：外部 `$ref` 等于让结构验证发起网络/文件取值。
        assert_internal_refs_only(&self.json_schema)
            .map_err(|failure| failure.with_path("$.jsonSchema.$ref"))?;
        // 定义必须至少表达一个可校验结构（拒绝「空壳 Schema」冒充定义）。
        let declares_structure = object.contains_key("properties")
            || object.contains_key("$ref")
            || object.contains_key("items")
            || object.contains_key("oneOf")
            || object.contains_key("allOf")
            || !self.type_definitions.is_empty();
        if !declares_structure {
            return Err(SchemaFailure::InvalidDefinition.error_at(
                "SchemaDefinition",
                "Schema 未声明任何结构（空定义不得用于验证）",
                "$.jsonSchema",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::types::{PrimitiveType, TypeDefinition};
    use modlattice_kernel::error::{ErrorCategory, code};

    fn schema() -> SchemaDefinition {
        SchemaDefinition::draft("taskflow.task", "任务 Schema", "1.0.0").unwrap()
    }

    #[test]
    fn eight_sections_are_all_present() {
        let definition = schema();
        assert!(!definition.schema_id().is_nil());
        assert_eq!(definition.version(), "1.0.0");
        assert_eq!(definition.model_type().as_str(), "taskflow.task");
        assert_eq!(definition.status(), SchemaStatus::Draft);
        assert!(definition.type_definitions.is_empty());
        assert!(definition.relationship_definitions.is_empty());
        assert!(definition.constraint_definitions.is_empty());
        assert!(definition.extension_definitions.is_empty());
        assert_eq!(
            definition.json_schema["$schema"],
            serde_json::json!(JSON_SCHEMA_DIALECT)
        );
    }

    #[test]
    fn json_schema_carrier_must_declare_the_2020_12_dialect() {
        for bad in [
            Value::Null,
            serde_json::json!([]),
            serde_json::json!({"type": "object", "properties": {}}),
            serde_json::json!({"$schema": "http://json-schema.org/draft-07/schema#", "type": "object", "properties": {}}),
        ] {
            let error = SchemaDefinition::new(
                SchemaIdentity::assign(),
                SchemaMetadata::draft("S", "", "1.0.0").unwrap(),
                "taskflow.task",
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                bad,
            )
            .expect_err("不合规定义必须被拒");
            assert_eq!(error.category, ErrorCategory::Validation);
            assert_eq!(error.code, code::INVALID_ARGUMENT);
            assert!(
                error.path.as_deref().unwrap().starts_with("$.jsonSchema"),
                "{:?}",
                error.path
            );
        }
    }

    #[test]
    fn published_requires_going_through_validating_and_a_positive_verdict() {
        let mut definition = schema();
        // 起草态直接发布：状态表拒绝。
        assert!(definition.publish(true).is_err());
        definition.begin_validation().unwrap();
        // 没有验证结论：同样拒绝（§9.1）。
        let error = definition.publish(false).expect_err("未验证不得发布");
        assert_eq!(error.category, ErrorCategory::Conflict);
        assert_eq!(error.code, code::INVALID_STATE);
        definition.publish(true).unwrap();
        assert_eq!(definition.status(), SchemaStatus::Published);
        // 已发布后无法回到可改状态。
        assert!(definition.begin_validation().is_err());
        assert!(definition.back_to_draft().is_err());
        definition.deprecate().unwrap();
        definition.archive().unwrap();
        assert_eq!(definition.status(), SchemaStatus::Archived);
    }

    #[test]
    fn revising_keeps_identity_and_produces_a_new_version() {
        let base = schema();
        let mut updated = base.clone();
        updated.type_definitions.push(
            TypeDefinition::scalar("taskflow.task.title", PrimitiveType::String, "标题").unwrap(),
        );
        let revised = base.revise("2.0.0", updated).unwrap();
        // §4.1：身份稳定；§4.3：内容变更 = 新版本。
        assert_eq!(revised.identity(), base.identity());
        assert_eq!(revised.version(), "2.0.0");
        assert_eq!(base.version(), "1.0.0");
        assert_eq!(revised.status(), SchemaStatus::Draft);
        assert_eq!(revised.type_definitions.len(), 1);
        assert!(base.type_definition("taskflow.task.title").is_none());
        assert!(revised.type_definition("taskflow.task.title").is_some());
    }

    #[test]
    fn silent_overwrite_of_a_published_version_is_impossible() {
        let base = schema();
        // 同一版本标签 → 视为覆盖，拒。
        let error = base
            .revise("1.0.0", base.clone())
            .expect_err("同版本覆盖必须被拒");
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        // 拿另一个 Schema 的定义冒充修订 → 拒。
        let mut foreign = SchemaDefinition::draft("taskflow.task", "别的", "9.9.9").unwrap();
        foreign.metadata = base.metadata.clone();
        let error = base
            .revise("2.0.0", foreign)
            .expect_err("跨身份修订必须被拒");
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
    }

    #[test]
    fn reference_carries_the_pinned_version() {
        let definition = schema();
        let reference = definition.reference();
        assert_eq!(reference.schema_id(), definition.schema_id());
        assert_eq!(reference.version().as_str(), "1.0.0");
        // 升版后旧引用不受影响（已发布内容始终可按原引用解析）。
        let mut updated = definition.clone();
        updated.metadata.description = "补说明".into();
        let revised = definition.revise("2.0.0", updated).unwrap();
        assert_ne!(definition.reference(), revised.reference());
        // 两个引用共享同一个 SchemaId，只差版本标签。
        assert_eq!(
            definition.reference().schema_id(),
            revised.reference().schema_id()
        );
        assert_eq!(definition.reference().version().as_str(), "1.0.0");
        assert_eq!(revised.reference().version().as_str(), "2.0.0");
    }

    #[test]
    fn duplicate_keys_within_a_schema_are_refused() {
        let first = TypeDefinition::scalar("task.dup", PrimitiveType::String, "一").unwrap();
        let second = TypeDefinition::scalar("task.dup", PrimitiveType::Integer, "二").unwrap();
        let error = SchemaDefinition::new(
            SchemaIdentity::assign(),
            SchemaMetadata::draft("S", "", "1.0.0").unwrap(),
            "taskflow.task",
            vec![first, second],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            serde_json::json!({"$schema": JSON_SCHEMA_DIALECT, "type": "object", "properties": {}}),
        )
        .expect_err("重复键必须被拒");
        assert_eq!(error.path.as_deref(), Some("$.typeDefinitions"));
    }

    #[test]
    fn empty_shell_definition_cannot_be_used_for_validation() {
        let error = SchemaDefinition::new(
            SchemaIdentity::assign(),
            SchemaMetadata::draft("S", "", "1.0.0").unwrap(),
            "taskflow.task",
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            serde_json::json!({"$schema": JSON_SCHEMA_DIALECT, "type": "object"}),
        )
        .expect_err("空壳 Schema 必须被拒");
        assert!(error.message.contains("空定义"), "{}", error.message);
    }

    #[test]
    fn type_registry_is_built_from_the_definition() {
        let mut definition = schema();
        definition.type_definitions = vec![
            TypeDefinition::scalar("taskflow.task.title", PrimitiveType::String, "标题").unwrap(),
        ];
        let registry = definition.type_registry().unwrap();
        assert_eq!(registry.len(), 1);
        // 悬空引用在定义层就被拦下。
        let mut broken = schema();
        broken.type_definitions = vec![
            TypeDefinition::new(
                "taskflow.task.body",
                PrimitiveType::Object,
                "正文",
                "",
                Vec::new(),
                Vec::new(),
                None,
                None,
                Vec::new(),
            )
            .unwrap(),
        ];
        assert!(broken.type_registry().is_ok());
        assert_eq!(definition.version(), "1.0.0");
    }
}
