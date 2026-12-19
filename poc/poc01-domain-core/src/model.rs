//! 核心领域对象与不变量（POC-01 §7.2 目标 2/3）。
//!
//! 最小模型集：仅 Model 与 Project（对齐 IMPL-08 §3 / R-001）。
//! 领域规则在此表达，**不依赖数据库**（通过 Port trait 与外部协作，见 service.rs）。

use crate::error::{DomainError, DomainResult, ErrorCategory};
use crate::identity::{ModelId, SchemaId};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// 模型元素身份：由元素在模型内的稳定 key 派生，与显示名称解耦。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelElement {
    pub element_key: String,
    pub kind: String,
}

/// 统一模型（最小形态）：绑定 Schema 版本，含元素集合。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub id: ModelId,
    pub schema_id: SchemaId,
    pub schema_version: String,
    pub elements: Vec<ModelElement>,
}

impl Model {
    /// 规范化字节：键有序 + 稳定字段顺序，供内容哈希（POC-02/POC-03 复用同一语义）。
    pub fn canonical_bytes(&self) -> Vec<u8> {
        // 使用 BTreeMap 保证 map 键稳定；serde_json::Value 的 Map 默认保序。
        let mut obj = serde_json::Map::new();
        obj.insert(
            "schema_id".into(),
            serde_json::json!(self.schema_id.to_string()),
        );
        obj.insert("schema_version".into(), self.schema_version.clone().into());
        let elems: Vec<_> = {
            let mut v: Vec<_> = self
                .elements
                .iter()
                .map(|e| serde_json::json!({ "key": e.element_key, "kind": e.kind }))
                .collect();
            // 元素按 key 排序，消除插入顺序对身份的影响。
            v.sort_by(|a, b| {
                a["key"]
                    .as_str()
                    .unwrap_or_default()
                    .cmp(b["key"].as_str().unwrap_or_default())
            });
            v
        };
        obj.insert("elements".into(), serde_json::Value::Array(elems));
        serde_json::to_vec(&obj).unwrap_or_default()
    }

    pub fn content_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.canonical_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// 身份与显示名称/路径无关：由内容哈希确定性派生。
    pub fn derive_id(elements_namespace: &str, content: &[u8]) -> ModelId {
        ModelId::from_content(elements_namespace, content)
    }
}

/// 领域服务：校验模型不变量。规则不直接依赖数据库（ARCH-015 §7.3 验收）。
pub struct ModelValidator;

impl ModelValidator {
    pub fn validate(model: &Model) -> DomainResult<()> {
        if model.schema_version.trim().is_empty() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                "MODEL_SCHEMA_VERSION_REQUIRED",
                "模型必须引用非空 Schema 版本",
            ));
        }
        if model.elements.is_empty() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                "MODEL_ELEMENTS_EMPTY",
                "模型至少包含一个元素",
            )
            .with_path("elements"));
        }
        // 元素 key 唯一性不变量。
        let mut seen = std::collections::HashSet::new();
        for e in &model.elements {
            if !seen.insert(&e.element_key) {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "MODEL_DUPLICATE_ELEMENT",
                    format!("元素 key 重复: {}", e.element_key),
                )
                .with_path(e.element_key.clone()));
            }
        }
        Ok(())
    }
}
