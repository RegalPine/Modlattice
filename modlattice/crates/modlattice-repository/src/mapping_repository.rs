//! Model / Prototype Mapping 分开持久化端口（B06 §3，MLT-08-03、ARCH-009 §5）。
//!
//! ## 为什么分两类 Mapping
//!
//! Model Mapping（模型 → 模型的骨架转换规则）与 Prototype Mapping（模型 → 工程产物
//! 的生成规则）是两套独立契约：来源不同、校验规则不同、生命周期不同。B06 §3 要求
//! 「Model Mapping 与 Prototype Mapping 分开持久化、校验」，因此本端口提供两组独立的
//! 存取方法，各自落独立表（见 `0011_prototype_and_mapping.sql`）。
//!
//! ## 端口形状纪律（MLT-IMPL-06 §3.3 / ADR-004）
//!
//! - 入参/出参只出现中立记录与领域契约类型，**不出现** SQL / Connection / 自增主键。
//! - 本 crate 不依赖 `modlattice-generation`（`repository→generation` 会成环，deps-check 拦下），
//!   因此 Mapping 主体以**已序列化的 JSON 文本**（`mapping` 字段）承载，`content_digest`
//!   为调用方按 `ContentDigest::of_bytes` 计算的 canonical 摘要，端口只存不解释。
//! - 语义校验（目标路径重复、依赖环、包路径逃逸）在应用/生成侧完成；端口只守住
//!   身份非空与「同 mapping_id 内容漂移即冲突」这一可复现性底线。

use modlattice_kernel::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::RepositoryResult;

/// Prototype Mapping 的中立持久化投影（对应 generation 侧 `PrototypeMapping`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrototypeMappingRecord {
    /// Mapping 身份。
    pub mapping_id: String,
    /// 关联 Prototype ID。
    pub prototype_id: String,
    /// Mapping 版本。
    pub version: String,
    /// `PrototypeMapping` 的 canonical JSON 文本（单一事实来源）。
    pub mapping: String,
    /// `mapping` 的 `ContentDigest::of_bytes` 摘要。
    pub content_digest: String,
    /// 记录创建时间。
    pub created_at: Timestamp,
}

/// Model Mapping 的中立持久化投影（模型 → 模型骨架转换规则）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMappingRecord {
    /// Mapping 身份。
    pub mapping_id: String,
    /// 源模型 ID。
    pub source_model_id: String,
    /// 目标模型 ID。
    pub target_model_id: String,
    /// Mapping 主体的 canonical JSON 文本。
    pub mapping: String,
    /// `mapping` 的 `ContentDigest::of_bytes` 摘要。
    pub content_digest: String,
    /// 记录创建时间。
    pub created_at: Timestamp,
}

/// Mapping 持久化端口：Model 与 Prototype 两套 Mapping 分开存、分开查。
pub trait MappingRepository: Send + Sync {
    /// 保存 Prototype Mapping。
    ///
    /// - 新 `mapping_id` → 插入。
    /// - 同 `mapping_id` 且 `content_digest` 相同 → 幂等成功（重放）。
    /// - 同 `mapping_id` 但 `content_digest` 不同 → `AlreadyExists`（确定输入指纹不得漂移）。
    fn save_prototype_mapping(&self, record: &PrototypeMappingRecord) -> RepositoryResult<()>;

    /// 按 ID 精确读取 Prototype Mapping。
    fn find_prototype_mapping(
        &self,
        mapping_id: &str,
    ) -> RepositoryResult<Option<PrototypeMappingRecord>>;

    /// 某 Prototype 的全部 Mapping，按 `mapping_id` 稳定升序。
    fn list_prototype_mappings(
        &self,
        prototype_id: &str,
    ) -> RepositoryResult<Vec<PrototypeMappingRecord>>;

    /// 保存 Model Mapping，幂等口径同 [`MappingRepository::save_prototype_mapping`]。
    fn save_model_mapping(&self, record: &ModelMappingRecord) -> RepositoryResult<()>;

    /// 按 ID 精确读取 Model Mapping。
    fn find_model_mapping(&self, mapping_id: &str) -> RepositoryResult<Option<ModelMappingRecord>>;
}

// `MappingRepository` 的身份非空与漂移校验落点在存储适配器（storage-sqlite `mapping_store`），
// 端口本身不持有实现。

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn port_is_object_safe() {
        struct Probe;
        impl MappingRepository for Probe {
            fn save_prototype_mapping(&self, _r: &PrototypeMappingRecord) -> RepositoryResult<()> {
                Ok(())
            }
            fn find_prototype_mapping(
                &self,
                _id: &str,
            ) -> RepositoryResult<Option<PrototypeMappingRecord>> {
                Ok(None)
            }
            fn list_prototype_mappings(
                &self,
                _p: &str,
            ) -> RepositoryResult<Vec<PrototypeMappingRecord>> {
                Ok(Vec::new())
            }
            fn save_model_mapping(&self, _r: &ModelMappingRecord) -> RepositoryResult<()> {
                Ok(())
            }
            fn find_model_mapping(
                &self,
                _id: &str,
            ) -> RepositoryResult<Option<ModelMappingRecord>> {
                Ok(None)
            }
        }
        let repo: &dyn MappingRepository = &Probe;
        assert!(repo.find_prototype_mapping("m-1").unwrap().is_none());
        assert!(repo.find_model_mapping("m-1").unwrap().is_none());
    }
}
