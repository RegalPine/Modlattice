//! Schema 加载器（MLT-IMPL-05 §6.1）。
//!
//! 职责边界（§6.1 三不职责）：
//! - 从 JSON 文本或 Value 得到 [`SchemaDefinition`]；
//! - **不做发布审批**：加载结果始终是 `DRAFT`，需上层显式走
//!   `begin_validation → publish` 通道；
//! - **不触发持久化事务**：本 crate 没有仓库依赖（MLT-IMPL-02 §5.2）；
//! - **不涉及外部协议**：输入是已取回的文档，不是文件路径 / URL / HTTP 对象。
//!
//! 线格式不在此重复定义：加载与导出共用 [`crate::SchemaContract`]（同一形状、同一个
//! `deny_unknown_fields`），避免「写出的文档自己读不回来」这类漂移。
//!
//! 设计选择：
//! - **不接受 `status` 字段**：契约结构里没有该字段，`deny_unknown_fields` 会拒绝它，
//!   因此外部输入无法绕过生命周期管理直接伪造 `PUBLISHED`；
//! - 加载文本长度有上限（[`MAX_SOURCE_BYTES`]），防止无界内存占用（R-11 阶段 1 无
//!   内存隔离，只能在此处做硬截断）；
//! - 加载完成后附带来源摘要（`ContentDigest`）用于审计与 Evidence 关联。

use modlattice_kernel::ContentDigest;
use serde_json::Value;

use crate::definition::SchemaDefinition;
use crate::error::{SchemaFailure, SchemaResult};
use crate::serialization::SchemaContract;

/// 加载时允许的最大 JSON 源字节数（2 MiB，超过即拒绝）。
pub const MAX_SOURCE_BYTES: usize = 2 * 1024 * 1024;

/// 加载结果：定义 + 来源摘要（用于 Evidence 关联）。
#[derive(Debug, Clone)]
pub struct LoadedSchema {
    /// 加载出的 Schema 定义（始终 DRAFT 状态）。
    pub definition: SchemaDefinition,
    /// 来源文档的规范化 SHA-256 摘要（ADR-017 口径）。
    pub source_digest: ContentDigest,
    /// 规范化文本字节数（诊断与审计）。
    pub byte_len: usize,
}

/// Schema 加载器（无状态，可重复使用）。
#[derive(Debug, Clone, Copy, Default)]
pub struct SchemaLoader;

impl SchemaLoader {
    /// 新建加载器。
    pub fn new() -> Self {
        Self
    }

    /// 从 JSON 文本加载。
    ///
    /// 拒绝条件：空文本 / 超过 [`MAX_SOURCE_BYTES`] / JSON 语法错 / 必需字段缺失 /
    /// 含 `status` 等未知字段（由 `deny_unknown_fields` 保证）。
    pub fn load_json_text(&self, text: &str) -> SchemaResult<LoadedSchema> {
        let bytes = text.len();
        if bytes == 0 {
            return Err(SchemaFailure::InvalidDefinition.error("SchemaLoader", "源文本为空"));
        }
        if bytes > MAX_SOURCE_BYTES {
            return Err(SchemaFailure::InvalidDefinition.error(
                "SchemaLoader",
                format!("源文本 {bytes} 字节超过上限 {MAX_SOURCE_BYTES}"),
            ));
        }
        let value: Value = serde_json::from_str(text).map_err(|e| {
            SchemaFailure::InvalidDefinition.error("SchemaLoader", format!("JSON 语法错误：{e}"))
        })?;
        self.load_value(&value)
    }

    /// 从已解析的 JSON Value 加载。
    pub fn load_value(&self, value: &Value) -> SchemaResult<LoadedSchema> {
        // 摘要走 kernel 的规范化口径（ADR-017），不在此另建键序规则。
        let canonical = modlattice_kernel::canonical::serialize(value).map_err(|e| {
            SchemaFailure::InvalidDefinition
                .error("SchemaLoader", format!("规范化失败：{}", e.message))
        })?;
        let source_digest = modlattice_kernel::canonical::digest(value).map_err(|e| {
            SchemaFailure::InvalidDefinition
                .error("SchemaLoader", format!("摘要失败：{}", e.message))
        })?;
        let byte_len = canonical.len();
        let definition = SchemaContract::parse(value)?.into_definition()?;
        Ok(LoadedSchema {
            definition,
            source_digest,
            byte_len,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn minimal_json() -> &'static str {
        r#"{"modelType":"taskflow.task","name":"任务结构","version":"1.0.0"}"#
    }

    #[test]
    fn loads_a_minimal_definition() {
        let loader = SchemaLoader::new();
        let loaded = loader.load_json_text(minimal_json()).unwrap();
        assert_eq!(loaded.definition.model_type().as_str(), "taskflow.task");
        // `byte_len` 是规范化文本长度（不是源文本字节数），因此只能断言非零。
        assert!(loaded.byte_len > 0);
        // 缺省载体必须是可用的空对象壳，而不是一片空白（§6.1 不得静默造出无效定义）。
        assert_eq!(
            loaded.definition.json_schema["$schema"],
            serde_json::json!(crate::definition::JSON_SCHEMA_DIALECT)
        );
        // 加载结果始终是 DRAFT。
        assert_eq!(
            loaded.definition.status(),
            crate::definition::SchemaStatus::Draft
        );
    }

    #[test]
    fn rejects_empty_text() {
        let loader = SchemaLoader::new();
        let error = loader.load_json_text("").expect_err("空文本必须被拒");
        assert!(error.message.contains("空"));
    }

    #[test]
    fn rejects_unknown_fields_including_status() {
        // 含 status 字段的输入必须被拒（生命周期只能由引擎转换，不接受外部伪造）。
        let text = r#"{"modelType":"x","name":"n","version":"1.0.0","status":"PUBLISHED"}"#;
        let loader = SchemaLoader::new();
        assert!(loader.load_json_text(text).is_err());
    }

    #[test]
    fn rejects_oversized_source() {
        let huge = format!(
            r#"{{"modelType":"x","name":"n","version":"1.0.0","description":"{}"}}"#,
            "x".repeat(MAX_SOURCE_BYTES + 1)
        );
        let loader = SchemaLoader::new();
        let error = loader.load_json_text(&huge).expect_err("超限必须被拒");
        assert!(error.message.contains("超过上限"));
    }

    #[test]
    fn source_digest_is_deterministic() {
        let loader = SchemaLoader::new();
        let a = loader.load_json_text(minimal_json()).unwrap();
        let b = loader.load_json_text(minimal_json()).unwrap();
        assert_eq!(a.source_digest, b.source_digest);
    }

    #[test]
    fn loaded_definition_projects_back_to_the_same_wire_shape() {
        // 加载与导出共用 SchemaContract 形状：契约文本再加载一次摘要不变。
        let loader = SchemaLoader::new();
        let loaded = loader.load_json_text(minimal_json()).unwrap();
        let contract = crate::serialization::SchemaContract::of(&loaded.definition);
        let value = contract.to_value().unwrap();
        let again = loader.load_value(&value).unwrap();
        assert_eq!(again.source_digest, contract.digest().unwrap());
        assert_eq!(again.definition.identity(), loaded.definition.identity());
    }
}
