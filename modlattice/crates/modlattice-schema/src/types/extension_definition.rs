//! 扩展定义（MLT-IMPL-05 §4 `ExtensionDefinitions` / §7.2「不支持的类型扩展」）。
//!
//! 扩展是**已声明的能力清单**：Schema 作者在此登记「本 Schema 允许哪些额外语义」，
//! 运行时据此判定一个扩展标记是被支持还是不被支持。§7.2 要求识别
//! 「不支持的类型扩展」，其判定依据只能是这张清单——没有清单，任何扩展名都只能一律拒绝，
//! 那就退化成「类型系统不可扩展」。
//!
//! 阶段 1 只支持清单内的两类载荷（`Attributes` 与 `ValidationHint`）；
//! 表达式/推理型扩展留 P1（§14），此处保留登记位但不实现求值。

use serde::{Deserialize, Serialize};

use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{
    LONG_TEXT_MAX_CHARS, validate_display_text, validate_dotted_key, validate_multiline_text,
};
use crate::types::TypeKey;

/// 扩展的稳定键。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ExtensionKey(String);

impl ExtensionKey {
    /// 受控构造（点分小写键）。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_dotted_key(
            "ExtensionKey",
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

impl std::fmt::Display for ExtensionKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// 扩展载荷类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExtensionPayload {
    /// 附加属性（键值对，进实例的结构但不进基础类型判定）。
    Attributes,
    /// 验证提示（把实例引导到某条已登记规则）。
    ValidationHint,
    /// 表达式型扩展：阶段 1 登记但不求值（判定为 `NOT_EXECUTED`）。
    Expression,
}

impl ExtensionPayload {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ExtensionPayload::Attributes => "ATTRIBUTES",
            ExtensionPayload::ValidationHint => "VALIDATION_HINT",
            ExtensionPayload::Expression => "EXPRESSION",
        }
    }

    /// 三类词表。
    pub const ALL: [ExtensionPayload; 3] = [
        ExtensionPayload::Attributes,
        ExtensionPayload::ValidationHint,
        ExtensionPayload::Expression,
    ];

    /// 阶段 1 是否具备求值能力（`Expression` 不具备 → 相关检查必须 `NOT_EXECUTED`）。
    pub fn is_evaluable_in_stage_one(self) -> bool {
        !matches!(self, ExtensionPayload::Expression)
    }
}

/// 扩展定义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExtensionDefinition {
    /// 稳定键。
    pub key: ExtensionKey,
    /// 显示名称。
    pub name: String,
    /// 挂载到哪个具名类型（`None` 表示 Schema 级扩展）。
    pub applies_to: Option<TypeKey>,
    /// 载荷类别。
    pub payload: ExtensionPayload,
    /// 载荷内容（原样保留，供规则实现读取）。
    pub body: serde_json::Value,
    /// 说明。
    pub description: String,
}

impl ExtensionDefinition {
    /// 构造并校验形态。
    pub fn new(
        key: &str,
        name: &str,
        applies_to: Option<TypeKey>,
        payload: ExtensionPayload,
        body: serde_json::Value,
        description: &str,
    ) -> SchemaResult<Self> {
        Ok(Self {
            key: ExtensionKey::new(key)?,
            name: validate_display_text("ExtensionDefinition", "name", name, 200)?,
            applies_to,
            payload,
            body,
            description: validate_multiline_text(
                "ExtensionDefinition",
                "description",
                description,
                LONG_TEXT_MAX_CHARS,
            )?,
        })
    }

    /// 扩展键文本。
    pub fn key(&self) -> &ExtensionKey {
        &self.key
    }

    /// 该扩展在本阶段是否可被执行（不可执行不等于不支持，见 [`Self::requires_support`]）。
    pub fn is_executable(&self) -> bool {
        self.payload.is_evaluable_in_stage_one()
    }

    /// 校验一个使用点是否声明了受支持的扩展。
    pub fn requires_support(key: &str, declared: &[ExtensionDefinition]) -> SchemaResult<()> {
        if declared.iter().any(|e| e.key.as_str() == key) {
            Ok(())
        } else {
            Err(SchemaFailure::Incompatible.error_at(
                "ExtensionDefinition",
                format!("扩展 `{key}` 未在 extensionDefinitions 中声明"),
                "$.extensionDefinitions",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};
    use serde_json::json;

    fn extension(payload: ExtensionPayload) -> ExtensionDefinition {
        ExtensionDefinition::new(
            "ui.presentation",
            "界面呈现",
            Some(TypeKey::new("taskflow.task").unwrap()),
            payload,
            json!({"column": 2}),
            "把类型挂载到呈现提示",
        )
        .unwrap()
    }

    #[test]
    fn payload_vocabulary_is_three_and_only_two_are_executable() {
        assert_eq!(ExtensionPayload::ALL.len(), 3);
        assert!(extension(ExtensionPayload::Attributes).is_executable());
        assert!(extension(ExtensionPayload::ValidationHint).is_executable());
        // 表达式扩展登记但不求值：调用方必须把它算作未执行而非通过。
        assert!(!extension(ExtensionPayload::Expression).is_executable());
    }

    #[test]
    fn undeclared_extension_use_is_incompatible_not_ignored() {
        // §7.2「不支持的类型扩展」：未声明的扩展名一律拒，分类是 Compatibility。
        let declared = [extension(ExtensionPayload::Attributes)];
        assert!(ExtensionDefinition::requires_support("ui.presentation", &declared).is_ok());
        let error =
            ExtensionDefinition::requires_support("ai.reasoning", &declared).expect_err("必须被拒");
        assert_eq!(error.category, ErrorCategory::Compatibility);
        assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
        assert_eq!(error.path.as_deref(), Some("$.extensionDefinitions"));
    }

    #[test]
    fn keys_and_names_follow_the_two_text_grammars() {
        assert!(ExtensionKey::new("ui.presentation").unwrap().as_str() == "ui.presentation");
        assert!(ExtensionKey::new("UI.Presentation").is_err());
        assert!(
            ExtensionDefinition::new(
                "ok.key",
                "",
                None,
                ExtensionPayload::Attributes,
                json!({}),
                "无显示名"
            )
            .is_err()
        );
        // Schema 级扩展（applies_to 为 None）合法。
        assert!(
            ExtensionDefinition::new(
                "doc.anchor",
                "文档锚点",
                None,
                ExtensionPayload::Attributes,
                json!([]),
                "整体级扩展"
            )
            .is_ok()
        );
    }

    #[test]
    fn serde_round_trip_and_unknown_field_rejection() {
        let definition = extension(ExtensionPayload::ValidationHint);
        let value = serde_json::to_value(&definition).unwrap();
        let back: ExtensionDefinition = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, definition);
        assert_eq!(value["payload"], json!("VALIDATION_HINT"));
        let mut object = value.as_object().unwrap().clone();
        object.insert("extra".into(), json!(1));
        assert!(serde_json::from_value::<ExtensionDefinition>(json!(object)).is_err());
    }
}
