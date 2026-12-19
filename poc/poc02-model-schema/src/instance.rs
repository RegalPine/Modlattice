//! 模型实例：serde_json 解析 + 规范化序列化 + 内容哈希身份（ARCH-015 §8.3）。
//!
//! 关键不变量（ARCH-015 §8.3 验收）：**ModelId 由规范化内容哈希派生，与名称/文件路径无关**。

use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc01_domain_core::identity::{ModelId, SchemaId};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// 递归规范化：对象键排序（数组保序），产出稳定字节序列。
///
/// serde_json 默认 `Map` 为 BTreeMap（键有序），此处显式重建以保证与 `preserve_order`
/// 等特性开关解耦，使规范化语义可预测。
pub fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut out = serde_json::Map::new();
            // BTreeMap 保证按键排序；若底层为 IndexMap 也显式排序。
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for k in keys {
                out.insert(k.clone(), canonicalize(&map[k]));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonicalize).collect()),
        other => other.clone(),
    }
}

/// 一个模型实例：绑定 schema id + version，持有原始 JSON 数据。
#[derive(Debug, Clone)]
pub struct ModelInstance {
    pub schema_id: SchemaId,
    pub schema_version: u32,
    pub data: Value,
}

impl ModelInstance {
    /// 从 JSON 文本解析；语法错误映射为 Validation 分类（可定位）。
    pub fn parse(schema_id: SchemaId, schema_version: u32, raw: &str) -> DomainResult<Self> {
        let data: Value = serde_json::from_str(raw).map_err(|e| {
            DomainError::new(
                ErrorCategory::Validation,
                "MODEL_PARSE_FAILED",
                e.to_string(),
            )
        })?;
        Ok(Self {
            schema_id,
            schema_version,
            data,
        })
    }

    /// 规范化后的 JSON 字符串（键排序）。
    pub fn canonical_json(&self) -> String {
        // 规范化 Value 的键有序，`to_string` 输出稳定。
        canonicalize(&self.data).to_string()
    }

    /// 规范化内容的 SHA-256 十六进制摘要（内容寻址）。
    pub fn content_hash(&self) -> String {
        let mut hasher = Sha256::new();
        hasher.update(self.canonical_json().as_bytes());
        let digest = hasher.finalize();
        let mut s = String::with_capacity(digest.len() * 2);
        for b in digest {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    /// 由内容哈希派生稳定 ModelId（非名称/路径驱动，ARCH-015 §8.3）。
    pub fn derive_id(&self) -> ModelId {
        ModelId::from_content("modlattice/model", self.canonical_json().as_bytes())
    }
}
