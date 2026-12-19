//! 关系类型定义（MLT-IMPL-05 §5.3）。
//!
//! §5.3 要求关系「不能只以任意字符串表达」，因此 [`RelationshipKind`] 是**封闭词表**
//! （五类语义关系），任意字符串一律被拒；关系的*显示名*（`name`）才是自由文本。
//! 端点也不再是裸字符串对：源/目标都是 [`TypeKey`]，承载引用的属性名走属性键规则，
//! 基数是结构化的 [`RelationshipCardinality`]。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{validate_display_text, validate_dotted_key, validate_property_key};
use crate::types::TypeKey;

/// 关系语义类别（§5.3 五类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RelationshipKind {
    /// 一般关联。
    Association,
    /// 组合：整体删除则部分删除。
    Composition,
    /// 聚合：可共享、可独立存在。
    Aggregation,
    /// 依赖。
    Dependency,
    /// 泛化（继承）。
    Generalization,
}

impl RelationshipKind {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RelationshipKind::Association => "ASSOCIATION",
            RelationshipKind::Composition => "COMPOSITION",
            RelationshipKind::Aggregation => "AGGREGATION",
            RelationshipKind::Dependency => "DEPENDENCY",
            RelationshipKind::Generalization => "GENERALIZATION",
        }
    }

    /// 五类词表。
    pub const ALL: [RelationshipKind; 5] = [
        RelationshipKind::Association,
        RelationshipKind::Composition,
        RelationshipKind::Aggregation,
        RelationshipKind::Dependency,
        RelationshipKind::Generalization,
    ];

    /// 是否蕴含「部分不能脱离整体存在」（组合语义，供环检测与基数校验取用）。
    pub fn implies_ownership(self) -> bool {
        matches!(self, RelationshipKind::Composition)
    }

    /// 严格解析契约文本，未知值不降级为 `Association`。
    pub fn parse(text: &str) -> SchemaResult<Self> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| {
                SchemaFailure::InvalidDefinition.error(
                    "RelationshipKind",
                    format!("`{text}` 不在 §5.3 的五类关系词表内"),
                )
            })
    }
}

impl std::fmt::Display for RelationshipKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 关系类型的稳定键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RelationshipKey(String);

impl RelationshipKey {
    /// 受控构造（点分小写键）。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_dotted_key(
            "RelationshipKey",
            "key",
            text,
            5,
            128,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RelationshipKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// 关系端点基数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelationshipCardinality {
    /// 最小重数。
    pub min: u32,
    /// 最大重数；`None` 表示无上界。
    pub max: Option<u32>,
}

impl RelationshipCardinality {
    /// 构造并校验 `min ≤ max`。
    pub fn new(min: u32, max: Option<u32>) -> SchemaResult<Self> {
        if let Some(max) = max
            && max < min
        {
            return Err(SchemaFailure::InvalidDefinition.error(
                "RelationshipCardinality",
                format!("上界 {max} 小于下界 {min}"),
            ));
        }
        Ok(Self { min, max })
    }

    /// 恰好一个。
    pub fn one() -> Self {
        Self {
            min: 1,
            max: Some(1),
        }
    }

    /// 零或一个。
    pub fn optional() -> Self {
        Self {
            min: 0,
            max: Some(1),
        }
    }

    /// 零到多个。
    pub fn many() -> Self {
        Self { min: 0, max: None }
    }

    /// 给定数量是否落在区间内。
    pub fn accepts(&self, count: u32) -> bool {
        count >= self.min && self.max.is_none_or(|max| count <= max)
    }
}

/// 关系类型定义（§4 `RelationshipDefinitions` 的元素）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelationshipDefinition {
    /// 稳定键。
    pub key: RelationshipKey,
    /// 显示名称。
    pub name: String,
    /// 语义类别（封闭词表）。
    pub kind: RelationshipKind,
    /// 源类型。
    pub source: TypeKey,
    /// 目标类型。
    pub target: TypeKey,
    /// 源端承载引用的属性键。
    pub source_field: String,
    /// 目标端基数。
    pub target_cardinality: RelationshipCardinality,
    /// 说明。
    pub description: String,
}

/// `RelationshipDefinition::new` 的参数组（避免八字位形参）。
#[derive(Debug, Clone)]
pub struct RelationshipDefinitionBuilder {
    /// 稳定键。
    pub key: String,
    /// 显示名称。
    pub name: String,
    /// 语义类别。
    pub kind: RelationshipKind,
    /// 源类型键。
    pub source: String,
    /// 目标类型键。
    pub target: String,
    /// 源端属性键。
    pub source_field: String,
    /// 目标端基数。
    pub target_cardinality: RelationshipCardinality,
    /// 说明。
    pub description: String,
}

impl RelationshipDefinitionBuilder {
    /// 最简起点：键 + 名称 + 类别 + 两端类型。
    pub fn new(key: &str, name: &str, kind: RelationshipKind, source: &str, target: &str) -> Self {
        Self {
            key: key.to_string(),
            name: name.to_string(),
            kind,
            source: source.to_string(),
            target: target.to_string(),
            source_field: String::new(),
            target_cardinality: RelationshipCardinality::many(),
            description: String::new(),
        }
    }

    /// 指定承载引用的属性键。
    pub fn source_field(mut self, key: &str) -> Self {
        self.source_field = key.to_string();
        self
    }

    /// 指定目标端基数。
    pub fn cardinality(mut self, cardinality: RelationshipCardinality) -> Self {
        self.target_cardinality = cardinality;
        self
    }

    /// 指定说明。
    pub fn description(mut self, text: &str) -> Self {
        self.description = text.to_string();
        self
    }

    /// 收敛为定义并校验全部形态。
    pub fn build(self) -> SchemaResult<RelationshipDefinition> {
        let source_field = if self.source_field.is_empty() {
            // 默认属性键由关系键尾段派生（camelCase），避免出现空属性键。
            let tail = self.key.split('.').next_back().unwrap_or(self.key.as_str());
            format!("targetOf{tail}")
        } else {
            self.source_field
        };
        Ok(RelationshipDefinition {
            key: RelationshipKey::new(&self.key)?,
            name: validate_display_text("RelationshipDefinition", "name", &self.name, 200)?,
            kind: self.kind,
            source: TypeKey::new(&self.source)?,
            target: TypeKey::new(&self.target)?,
            source_field: validate_property_key(
                "RelationshipDefinition",
                "sourceField",
                &source_field,
            )?,
            target_cardinality: self.target_cardinality,
            description: self.description,
        })
    }
}

impl RelationshipDefinition {
    /// 构造入口（推荐用 [`RelationshipDefinitionBuilder`]）。
    pub fn builder(
        key: &str,
        name: &str,
        kind: RelationshipKind,
        source: &str,
        target: &str,
    ) -> RelationshipDefinitionBuilder {
        RelationshipDefinitionBuilder::new(key, name, kind, source, target)
    }

    /// 关系键文本。
    pub fn key(&self) -> &RelationshipKey {
        &self.key
    }

    /// 该关系的实例载体：源对象里此属性键的值应是引用数组或引用值。
    pub fn carrier_field(&self) -> &str {
        &self.source_field
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn builder() -> RelationshipDefinitionBuilder {
        RelationshipDefinition::builder(
            "task.belongs.to.project",
            "所属项目",
            RelationshipKind::Composition,
            "taskflow.task",
            "taskflow.project",
        )
    }

    #[test]
    fn relationship_kind_vocabulary_is_closed() {
        let rendered: Vec<&str> = RelationshipKind::ALL
            .iter()
            .copied()
            .map(RelationshipKind::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "ASSOCIATION",
                "COMPOSITION",
                "AGGREGATION",
                "DEPENDENCY",
                "GENERALIZATION"
            ]
        );
        // 任意字符串不得被降级成 Association（§5.3）。
        for bad in ["", "has_a", "association", "contains", "UNKNOWN"] {
            let error = RelationshipKind::parse(bad).expect_err("{bad:?} 必须被拒");
            assert_eq!(error.category, ErrorCategory::Validation);
            assert_eq!(error.code, code::INVALID_ARGUMENT);
        }
        assert_eq!(
            RelationshipKind::parse("COMPOSITION").unwrap(),
            RelationshipKind::Composition
        );
        assert!(RelationshipKind::Composition.implies_ownership());
        assert!(!RelationshipKind::Dependency.implies_ownership());
    }

    #[test]
    fn cardinality_is_a_range_not_a_string() {
        assert!(RelationshipCardinality::one().accepts(1));
        assert!(!RelationshipCardinality::one().accepts(2));
        assert!(RelationshipCardinality::optional().accepts(0));
        assert!(RelationshipCardinality::many().accepts(10_000));
        // 下界同样生效：`one()` 不接受 0 个。
        assert!(!RelationshipCardinality::one().accepts(0));
        let error = RelationshipCardinality::new(3, Some(2)).expect_err("上界小于下界必须被拒");
        assert_eq!(error.code, code::INVALID_ARGUMENT);
    }

    #[test]
    fn every_endpoint_and_carrier_must_be_well_formed() {
        // 承载属性键：非法形态被拒并定位到 $.sourceField。
        let error = builder()
            .source_field("project!id")
            .build()
            .expect_err("非法属性键必须被拒");
        assert_eq!(error.path.as_deref(), Some("$.sourceField"));
        // 端点类型键：非法形态被拒。
        let error = builder()
            .source_field("projectId")
            .build()
            .expect("默认构造应成功");
        assert_eq!(error.source, TypeKey::new("taskflow.task").unwrap());
        assert!(
            RelationshipDefinition::builder(
                "ok",
                "名",
                RelationshipKind::Association,
                "Taskflow-Task",
                "taskflow.project",
            )
            .build()
            .is_err()
        );
        // 关系键非法同样被拒。
        assert!(
            RelationshipDefinition::builder(
                "Bad.Key",
                "名",
                RelationshipKind::Association,
                "taskflow.task",
                "taskflow.project",
            )
            .build()
            .is_err()
        );
    }

    #[test]
    fn well_formed_relationship_round_trips() {
        let definition = builder()
            .source_field("projectId")
            .cardinality(RelationshipCardinality::new(1, Some(1)).unwrap())
            .description("任务从属于一个项目")
            .build()
            .unwrap();
        assert_eq!(definition.key().as_str(), "task.belongs.to.project");
        assert_eq!(definition.carrier_field(), "projectId");
        let value = serde_json::to_value(&definition).unwrap();
        let back: RelationshipDefinition = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, definition);
        // 未知字段一律拒：关系定义不接受词表外的自由键。
        let mut object = back_to_object(&value);
        object.insert("freeText".into(), serde_json::json!("ASSOCIATION"));
        assert!(
            serde_json::from_value::<RelationshipDefinition>(serde_json::Value::Object(object))
                .is_err()
        );
    }

    fn back_to_object(value: &serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
        value.as_object().expect("应是对象").clone()
    }
}
