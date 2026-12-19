//! Schema 身份（MLT-IMPL-05 §4.1）。
//!
//! ## §4.1 的正面要求与本类型的反向约束
//!
//! 原文要求「SchemaId 独立稳定，名称、版本标签与内容摘要**不得**替代 SchemaId」。
//! 因此在类型层，[`SchemaIdentity`] 与 `modlattice_model::ModelIdentity` 有一处**刻意的
//! 不对称**：Model 侧提供内容寻址入口（MLT-ADR-002 已 ACCEPTED 的「内容寻址身份」，
//! 服务于导入/复制场景），Schema 侧**不提供任何以摘要、名称或版本为输入的构造入口**。
//!
//! 理由：Schema 是**契约**而不是内容资产。若允许 `摘要 → SchemaId`，同一份定义文本
//! 在两个不同 Schema 演进线上收敛到同一身份就成了可能，而 §4.3 要求「已发布版本不可
//! 静默覆盖、修改必须产生新版本」——身份可被内容推出，就意味着新版本可以伪造旧版本的
//! 身份。§4.1 的这条禁令因此在阶段 1 被实现为**结构约束**，而不是注释里的提醒。
//!
//! ## 反例（编译失败）
//!
//! ```compile_fail
//! use modlattice_schema::{ContentDigest, SchemaIdentity};
//!
//! let digest = ContentDigest::from_hex("0000000000000000000000000000000000000000000000000000000000000000").unwrap();
//! // §4.1：内容摘要不得替代 SchemaId。
//! let _ = SchemaIdentity::from_content_digest(&digest);
//! ```
//!
//! ```compile_fail
//! use modlattice_schema::SchemaIdentity;
//!
//! // 名称与版本标签同样不是身份来源。
//! let _ = SchemaIdentity::from_name_and_version("taskflow.task", "1.0.0");
//! ```

use modlattice_kernel::{DomainResult, SchemaId};
use serde::{Deserialize, Serialize};

use crate::error::SchemaFailure;

/// Schema 资产的身份部分（MLT-IMPL-05 §4 结构树的 `Identity` 分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SchemaIdentity {
    schema_id: SchemaId,
}

impl SchemaIdentity {
    /// 创建时分配新身份（UUIDv7）。这是唯一的「造一个新 Schema」入口。
    pub fn assign() -> Self {
        Self {
            schema_id: SchemaId::generate(),
        }
    }

    /// 从已有身份包装（调用方必须已经持有正式的 `SchemaId`）。
    pub fn from_schema_id(schema_id: SchemaId) -> DomainResult<Self> {
        if schema_id.is_nil() {
            return Err(
                SchemaFailure::InvalidIdentity.error("SchemaIdentity", "nil 身份不得用于 Schema")
            );
        }
        Ok(Self { schema_id })
    }

    /// 严格解析外部输入文本（HTTP 参数、配置文件、CLI 输入走这条通道）。
    pub fn parse(text: &str) -> DomainResult<Self> {
        let schema_id = SchemaId::parse(text).map_err(|_| {
            SchemaFailure::InvalidIdentity.error("SchemaIdentity", "SchemaId 文本格式不合法")
        })?;
        Self::from_schema_id(schema_id)
    }

    /// 取回 kernel 身份 newtype。
    pub fn schema_id(&self) -> SchemaId {
        self.schema_id
    }

    /// 稳定文本表示。
    pub fn to_text(&self) -> String {
        self.schema_id.to_text()
    }
}

impl std::fmt::Display for SchemaIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_text())
    }
}

impl Serialize for SchemaIdentity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_text())
    }
}

impl<'de> Deserialize<'de> for SchemaIdentity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn id_text() -> String {
        "00000001-0000-4000-8000-000000000000".to_string()
    }

    #[test]
    fn assigned_identities_are_distinct_and_never_nil() {
        let first = SchemaIdentity::assign();
        let second = SchemaIdentity::assign();
        assert_ne!(first, second);
        assert!(!first.schema_id().is_nil());
        assert_eq!(first, SchemaIdentity::parse(&first.to_text()).unwrap());
    }

    #[test]
    fn nil_identity_is_refused_before_persistence() {
        // 不引入 uuid 依赖：nil 身份走文本通道即可构造。
        let nil = SchemaId::parse("00000000-0000-0000-0000-000000000000").unwrap();
        assert!(nil.is_nil());
        let error = SchemaIdentity::from_schema_id(nil).expect_err("nil 身份必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::INVALID_ARGUMENT);
    }

    #[test]
    fn malformed_external_text_is_not_silently_accepted() {
        for bad in ["", "not-a-uuid", "00000001000040008000000000000000", "  "] {
            let error = SchemaIdentity::parse(bad).expect_err("{bad:?} 必须被拒");
            assert_eq!(error.code, code::INVALID_ARGUMENT);
        }
        // 大写形式可接受（kernel 口径：解析后归一为小写）。
        assert!(SchemaIdentity::parse(&id_text().to_uppercase()).is_ok());
    }

    #[test]
    fn serde_round_trip_preserves_identity() {
        let identity = SchemaIdentity::parse(&id_text()).unwrap();
        let value = serde_json::to_value(identity).unwrap();
        assert_eq!(value, serde_json::json!(id_text()));
        let back: SchemaIdentity = serde_json::from_value(value).unwrap();
        assert_eq!(back, identity);
        assert!(serde_json::from_value::<SchemaIdentity>(serde_json::json!("乱写")).is_err());
    }
}
