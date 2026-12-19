//! Model ↔ Schema 绑定（ARCH-015 §8.2「Model 记录 schema id + version」）。
//!
//! 绑定是历史语义稳定的关键：实例始终记录其产出时使用的 schema 身份与版本，运行时据此选校验器，
//! Schema 演进不追溯性改变既有模型的校验结果（见 `runtime::SchemaRuntime` 与 §8.2 验收）。

use crate::instance::ModelInstance;
use poc01_domain_core::identity::{ModelId, SchemaId};

/// 模型到 Schema 版本化的绑定记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelBinding {
    pub model_id: ModelId,
    pub schema_id: SchemaId,
    pub schema_version: u32,
}

impl ModelBinding {
    /// 从实例抽取绑定：model_id 由内容哈希派生，schema 字段取自实例。
    pub fn from_instance(instance: &ModelInstance) -> Self {
        Self {
            model_id: instance.derive_id(),
            schema_id: instance.schema_id.clone(),
            schema_version: instance.schema_version,
        }
    }

    /// 该绑定指向 `schema_id` 的哪个版本（供运行时选择对应校验器）。
    pub fn targets(&self, schema_id: &SchemaId) -> Option<u32> {
        if &self.schema_id == schema_id {
            Some(self.schema_version)
        } else {
            None
        }
    }
}
