//! 序列化与规范化摘要（MLT-IMPL-05 §10、MLT-ADR-017）。
//!
//! ## 只有一个规范化实现
//!
//! §10 要求「模型与 Schema 内容可规范化序列化并产生稳定摘要」。摘要与键序规则**已经在
//! `modlattice-kernel::canonical` 冻结**（ADR-017，F2 已 VERIFIED），本模块因此不另建
//! 一套：只做「领域对象 ↔ 契约文档」的映射，规范化与摘要一律委托 kernel。
//! 重复实现会产生第二套口径，那正是 ADR-017 要避免的事。
//!
//! ## 契约文档不含生命周期状态
//!
//! [`SchemaContract`] 是 Schema 的**对外契约表达**：身份、名称、版本标签、四类定义、
//! JSON Schema 载体。它刻意**不含 `status`**——发布状态是关于资产的事实（随模型对象走、
//! 进持久化列），不是契约内容的一部分。因此：
//!
//! - 由契约重建的定义一律是 `DRAFT`（必须先重新验证才能再发布）；
//! - 摘要只覆盖契约本身，同一份定义在 `DRAFT` 与 `PUBLISHED` 下摘要相同
//!   （状态变化不应让内容摘要漂移，否则 F5 的摘要校验会把生命周期动作误报为内容变更）。

use modlattice_kernel::ContentDigest;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::definition::{JSON_SCHEMA_DIALECT, SchemaDefinition, SchemaIdentity, SchemaMetadata};
use crate::error::{SchemaFailure, SchemaResult};
use crate::types::{
    ConstraintDefinition, ExtensionDefinition, RelationshipDefinition, TypeDefinition,
};

/// Schema 的契约文档（camelCase 线格式，`deny_unknown_fields`）。
///
/// 这同形状 [`crate::SchemaLoader`] 的输入类型：读写共用一份结构定义，避免
/// 「写出的文档自己读不回来」这类漂移（`tests/canonical_serialization.rs` 锁往返）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SchemaContract {
    /// Schema 身份文本；缺省表示「由加载方新分配」。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// 适用的模型类型键。
    pub model_type: String,
    /// 显示名称。
    pub name: String,
    /// 描述（可为空串；缺省视作空串，便于最小契约文档）。
    #[serde(default)]
    pub description: String,
    /// 版本标签。
    pub version: String,
    /// 类型定义。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub type_definitions: Vec<TypeDefinition>,
    /// 关系定义。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationship_definitions: Vec<RelationshipDefinition>,
    /// 约束定义。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraint_definitions: Vec<ConstraintDefinition>,
    /// 扩展定义。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extension_definitions: Vec<ExtensionDefinition>,
    /// JSON Schema 2020-12 载体（缺省时补一个仅声明方言的空对象壳）。
    #[serde(default = "default_json_schema")]
    pub json_schema: Value,
}

/// 契约文档未写载体时的缺省值。
///
/// 它必须带 `properties`，否则 [`crate::SchemaDefinition`] 的不变式会把它当成
/// 「未声明任何结构的空壳」而拒绝——缺省值不该让一份本来合法的契约加载失败。
fn default_json_schema() -> Value {
    json!({
        "$schema": JSON_SCHEMA_DIALECT,
        "type": "object",
        "properties": {},
        "required": [],
    })
}

impl SchemaContract {
    /// 从定义投影出契约（丢弃生命周期状态）。
    pub fn of(definition: &SchemaDefinition) -> Self {
        Self {
            identity: Some(definition.identity().to_text()),
            model_type: definition.model_type().as_str().to_string(),
            name: definition.metadata.name.as_str().to_string(),
            description: definition.metadata.description.clone(),
            version: definition.metadata.version.as_str().to_string(),
            type_definitions: definition.type_definitions.clone(),
            relationship_definitions: definition.relationship_definitions.clone(),
            constraint_definitions: definition.constraint_definitions.clone(),
            extension_definitions: definition.extension_definitions.clone(),
            json_schema: definition.json_schema.clone(),
        }
    }

    /// 重建定义（身份缺失时新分配；状态一律 `DRAFT`）。
    pub fn into_definition(self) -> SchemaResult<SchemaDefinition> {
        let identity = match &self.identity {
            Some(text) => SchemaIdentity::parse(text)?,
            None => SchemaIdentity::assign(),
        };
        let metadata = SchemaMetadata::draft(&self.name, &self.description, &self.version)?;
        SchemaDefinition::new(
            identity,
            metadata,
            &self.model_type,
            self.type_definitions,
            self.relationship_definitions,
            self.constraint_definitions,
            self.extension_definitions,
            self.json_schema,
        )
    }

    /// 转 JSON 值。
    ///
    /// 契约结构是纯数据，serde 序列化通常不会失败；仍把它上抛成显式错误而不是
    /// `unwrap`——生产路径里出现 panic 会让整条验证链失去可诊断性。
    pub fn to_value(&self) -> SchemaResult<Value> {
        serde_json::to_value(self).map_err(|error| {
            SchemaFailure::InvariantViolation
                .error("SchemaContract", format!("序列化失败：{error}"))
        })
    }

    /// 从 JSON 值解析契约（不做定义级自洽校验，那是 [`Self::into_definition`] 的事）。
    pub fn parse(value: &Value) -> SchemaResult<Self> {
        serde_json::from_value(value.clone()).map_err(|error| {
            SchemaFailure::InvalidDefinition
                .error("SchemaContract", format!("契约解析失败：{error}"))
        })
    }

    /// 规范化文本（键序稳定，ADR-017）。
    pub fn canonical_text(&self) -> SchemaResult<String> {
        let value = self.to_value()?;
        modlattice_kernel::canonical::serialize(&value).map_err(|error| {
            SchemaFailure::InvariantViolation.error("SchemaContract", error.message)
        })
    }

    /// 契约摘要（进 Evidence 与 F5 的 `content_digest` 列）。
    pub fn digest(&self) -> SchemaResult<ContentDigest> {
        let value = self.to_value()?;
        modlattice_kernel::canonical::digest(&value).map_err(|error| {
            SchemaFailure::InvariantViolation.error("SchemaContract", error.message)
        })
    }
}

/// 定义 → 契约（读起来比 `SchemaContract::of` 顺的入口）。
pub fn contract_of(definition: &SchemaDefinition) -> SchemaContract {
    SchemaContract::of(definition)
}

/// 定义的规范化契约文本。
pub fn canonical_contract_text(definition: &SchemaDefinition) -> SchemaResult<String> {
    SchemaContract::of(definition).canonical_text()
}

/// 定义的契约摘要。
pub fn contract_digest(definition: &SchemaDefinition) -> SchemaResult<ContentDigest> {
    SchemaContract::of(definition).digest()
}

/// 实例内容的规范化摘要（§10 同样适用于模型实例；复用 kernel 口径）。
pub fn instance_digest(instance: &Value) -> SchemaResult<ContentDigest> {
    modlattice_kernel::canonical::digest(instance)
        .map_err(|error| SchemaFailure::InvalidDefinition.error("InstanceDigest", error.message))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::JSON_SCHEMA_DIALECT;
    use crate::types::{PrimitiveType, TypeDefinition};
    use serde_json::json;

    fn definition() -> SchemaDefinition {
        let mut schema = SchemaDefinition::draft("taskflow.task", "任务结构", "1.0.0").unwrap();
        schema.type_definitions.push(
            TypeDefinition::scalar("task.priority", PrimitiveType::Integer, "优先级").unwrap(),
        );
        schema
    }

    #[test]
    fn contract_round_trips_through_the_loader_shape() {
        let source = definition();
        let contract = SchemaContract::of(&source);
        let rebuilt = contract.clone().into_definition().unwrap();
        assert_eq!(rebuilt.identity(), source.identity());
        assert_eq!(rebuilt.model_type(), source.model_type());
        assert_eq!(rebuilt.version(), source.version());
        assert_eq!(rebuilt.type_definitions, source.type_definitions);
        assert_eq!(rebuilt.json_schema, source.json_schema);
        // 契约重建一律回到 DRAFT（§4.3：发布必须重新验证）。
        assert_eq!(
            rebuilt.status(),
            crate::definition::SchemaStatus::Draft,
            "契约不得携带发布状态"
        );
    }

    #[test]
    fn contract_carries_no_status_field_in_the_wire_document() {
        let value = SchemaContract::of(&definition()).to_value().unwrap();
        assert!(value.get("status").is_none(), "{value}");
        // 反向：带 status 的文档必须被拒（与 `SchemaLoader` 同一形状）。
        let mut polluted = value.as_object().unwrap().clone();
        polluted.insert("status".into(), json!("PUBLISHED"));
        assert!(SchemaContract::parse(&Value::Object(polluted)).is_err());
    }

    #[test]
    fn digest_is_stable_and_changes_only_with_content() {
        let left = definition();
        // 克隆体携带同一身份与同一内容：摘要必须逐位相同（可复现性的底线）。
        assert_eq!(
            SchemaContract::of(&left).digest().unwrap(),
            SchemaContract::of(&left.clone()).digest().unwrap(),
            "同一内容的摘要必须一致"
        );
        // 只改一个字段，摘要必须变——用克隆体保证差异是唯一的。
        let mut renamed = left.clone();
        renamed.metadata.name = crate::definition::SchemaName::new("另一个名字").unwrap();
        assert_ne!(
            SchemaContract::of(&renamed).digest().unwrap(),
            SchemaContract::of(&left).digest().unwrap(),
            "名称属于契约内容"
        );
    }

    #[test]
    fn canonical_text_is_key_order_independent() {
        // 手写两份键序不同但内容等价的契约文档，摘要必须一致（ADR-017 的键序规则）。
        let one = json!({
            "modelType": "taskflow.task",
            "name": "n",
            "description": "",
            "version": "1.0.0",
            "jsonSchema": {
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {"a": {"type": "string"}}
            }
        });
        let other = json!({
            "jsonSchema": {
                "properties": {"a": {"type": "string"}},
                "type": "object",
                "$schema": JSON_SCHEMA_DIALECT
            },
            "version": "1.0.0",
            "description": "",
            "name": "n",
            "modelType": "taskflow.task"
        });
        let left = SchemaContract::parse(&one).unwrap();
        let right = SchemaContract::parse(&other).unwrap();
        assert_eq!(left.digest().unwrap(), right.digest().unwrap());
        assert_eq!(
            left.canonical_text().unwrap(),
            right.canonical_text().unwrap()
        );
        // 未写 identity 的契约文档重建时各自分配身份，但契约摘要不受影响（摘要看的是文档）。
        assert!(left.identity.is_none());
        assert_ne!(
            left.clone().into_definition().unwrap().identity(),
            right.into_definition().unwrap().identity()
        );
    }

    #[test]
    fn instance_digest_matches_the_kernel_canonical_rule() {
        // 不另建口径：与 kernel::canonical::digest 逐字节相等。
        let instance = json!({"b": 2, "a": [1, {"d": null, "c": "x"}]});
        let expected = modlattice_kernel::canonical::digest(&instance).unwrap();
        assert_eq!(instance_digest(&instance).unwrap(), expected);
    }
}
