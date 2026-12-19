//! 跨模型引用解析（ARCH-015 §8.2「跨模型引用」验收）。
//!
//! 引用形如 `model://<model_uuid>/<element_id>`，指向另一模型内的元素。解析器在
//! `ModelRegistry` 中按内容寻址 ModelId 定位目标模型，再按元素 id 取元素；缺失映射为
//! NotFound 分类并携带可定位路径。**引用靠身份而非文件路径/显示名**（呼应 §8.3）。

use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc01_domain_core::identity::ModelId;
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

/// 解析后的跨模型引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    pub target_model: ModelId,
    pub element_id: String,
}

const SCHEME: &str = "model://";

/// 解析引用字符串。格式错误映射为 Validation 分类（携带原串定位）。
pub fn parse_reference(raw: &str) -> DomainResult<Reference> {
    let rest = raw.strip_prefix(SCHEME).ok_or_else(|| {
        DomainError::new(
            ErrorCategory::Validation,
            "REFERENCE_BAD_SCHEME",
            format!("引用需以 {SCHEME} 开头: {raw}"),
        )
        .with_path(raw.to_string())
    })?;
    let (model_part, element_part) = rest.split_once('/').ok_or_else(|| {
        DomainError::new(
            ErrorCategory::Validation,
            "REFERENCE_MISSING_ELEMENT",
            format!("引用需含元素 id: {raw}"),
        )
        .with_path(raw.to_string())
    })?;
    if element_part.is_empty() {
        return Err(DomainError::new(
            ErrorCategory::Validation,
            "REFERENCE_EMPTY_ELEMENT",
            format!("引用元素 id 为空: {raw}"),
        )
        .with_path(raw.to_string()));
    }
    let uuid = Uuid::parse_str(model_part).map_err(|e| {
        DomainError::new(
            ErrorCategory::Validation,
            "REFERENCE_BAD_MODEL_ID",
            format!("目标模型身份非法: {e}"),
        )
        .with_path(raw.to_string())
    })?;
    Ok(Reference {
        target_model: ModelId::from_uuid(uuid),
        element_id: element_part.to_string(),
    })
}

/// 模型注册表：ModelId（内容寻址）→ 模型数据。
#[derive(Default)]
pub struct ModelRegistry {
    models: HashMap<ModelId, Value>,
}

impl ModelRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, id: ModelId, data: Value) {
        self.models.insert(id, data);
    }

    /// 解析引用为目标元素；模型或元素缺失映射为 NotFound（携带定位）。
    pub fn resolve(&self, reference: &Reference) -> DomainResult<Value> {
        let model = self.models.get(&reference.target_model).ok_or_else(|| {
            DomainError::new(
                ErrorCategory::NotFound,
                "REFERENCE_MODEL_NOT_FOUND",
                format!("目标模型不存在: {}", reference.target_model),
            )
            .with_path(format!("model://{}", reference.target_model))
        })?;
        let element = model
            .get("elements")
            .and_then(Value::as_array)
            .and_then(|arr| {
                arr.iter().find(|el| {
                    el.get("id").and_then(Value::as_str) == Some(reference.element_id.as_str())
                })
            })
            .ok_or_else(|| {
                DomainError::new(
                    ErrorCategory::NotFound,
                    "REFERENCE_ELEMENT_NOT_FOUND",
                    format!("目标元素不存在: {}", reference.element_id),
                )
                .with_path(format!(
                    "model://{}/{}",
                    reference.target_model, reference.element_id
                ))
            })?;
        Ok(element.clone())
    }
}
