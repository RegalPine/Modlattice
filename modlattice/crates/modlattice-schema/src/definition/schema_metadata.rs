//! Schema 元数据（MLT-IMPL-05 §4 结构树的 `Metadata` 分支）。
//!
//! §4 给出的四项是 `Name / Description / Version / Status`。版本标签复用
//! `modlattice_model::SchemaVersion`——**不另建第二套版本词表**，这正是
//! MLT-IMPL-02 §5.2 允许 `schema → model` 边的语义理由（MLT-ADR-018）。
//!
//! §4.1 的「名称与版本标签不得替代 SchemaId」在这里体现为：[`SchemaMetadata`] 可以
//! 整体替换（改名、升版），替换动作不接触 [`crate::SchemaIdentity`]。

use modlattice_model::SchemaVersion;
use serde::{Deserialize, Serialize};

use crate::definition::SchemaStatus;
use crate::error::{SchemaFailure, SchemaResult};
use crate::text::{LONG_TEXT_MAX_CHARS, validate_display_text, validate_multiline_text};

/// Schema 显示名称（人读、可变，不参与身份）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SchemaName(String);

impl SchemaName {
    /// 长度上限。
    pub const MAX_CHARS: usize = 200;

    /// 受控构造：非空、无首尾空白、无控制字符。
    pub fn new(text: &str) -> SchemaResult<Self> {
        Ok(Self(validate_display_text(
            "SchemaName",
            "name",
            text,
            Self::MAX_CHARS,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SchemaName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for SchemaName {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for SchemaName {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// Schema 元数据四项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SchemaMetadata {
    /// 显示名称。
    pub name: SchemaName,
    /// 说明（可多行，允许空串）。
    pub description: String,
    /// 版本标签。
    pub version: SchemaVersion,
    /// 生命周期状态。
    pub status: SchemaStatus,
}

impl SchemaMetadata {
    /// 构造元数据；`status` 一律从 `DRAFT` 起步，不接受外部指定为 `PUBLISHED`。
    ///
    /// 理由：把状态当作可输入的元数据字段，等于允许「凭空声明已发布」，
    /// 绕过 §4.3 的发布路径。
    pub fn draft(name: &str, description: &str, version: &str) -> SchemaResult<Self> {
        // 空串是合法的「未填写」（不进多行校验，也不会被占位串污染摘要输入）。
        let description = if description.is_empty() {
            String::new()
        } else {
            validate_multiline_text(
                "SchemaMetadata",
                "description",
                description,
                LONG_TEXT_MAX_CHARS,
            )?
        };
        Ok(Self {
            name: SchemaName::new(name)?,
            description,
            version: SchemaVersion::new(version)?,
            status: SchemaStatus::Draft,
        })
    }

    /// 显式带状态的构造入口：**持久化读回专用**通道。
    ///
    /// 它是公开的，因为 `modlattice-repository`（F5）从数据库重建已发布定义时必须
    /// 落回原状态；但它仍然要求「`PUBLISHED` 只能从 `VALIDATING` 得到」，因此
    /// 加载链（[`crate::SchemaContract`] / [`crate::SchemaLoader`]）无法借它伪造发布状态——
    /// 那条链的输入结构里根本没有 `status` 字段。
    pub fn with_status(mut self, status: SchemaStatus) -> SchemaResult<Self> {
        if matches!(status, SchemaStatus::Published)
            && !matches!(self.status, SchemaStatus::Validating)
        {
            return Err(SchemaFailure::IllegalState
                .error("SchemaMetadata", "已发布状态只能由 VALIDATING 转换得到"));
        }
        self.status = status;
        Ok(self)
    }

    /// 状态迁移（唯一改变状态的通道）。
    pub fn transition(&mut self, target: SchemaStatus) -> SchemaResult<()> {
        self.status = self.status.transition(target)?;
        Ok(())
    }

    /// 当前状态。
    pub fn status(&self) -> SchemaStatus {
        self.status
    }

    /// 版本标签。
    pub fn version(&self) -> &SchemaVersion {
        &self.version
    }

    /// 显示名称。
    pub fn name(&self) -> &SchemaName {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn metadata_starts_as_draft_only() {
        let metadata = SchemaMetadata::draft("任务流 Schema", "描述", "1.0.0").unwrap();
        assert_eq!(metadata.status(), SchemaStatus::Draft);
        assert_eq!(metadata.name().as_str(), "任务流 Schema");
        assert_eq!(metadata.version().as_str(), "1.0.0");
    }

    #[test]
    fn empty_description_is_stored_as_empty_not_placeholder() {
        // 说明允许缺省，但不得被替换成占位串污染摘要输入。
        let metadata = SchemaMetadata::draft("S", "", "1.0.0").unwrap();
        assert_eq!(metadata.description, "");
    }

    #[test]
    fn published_cannot_be_claimed_directly() {
        let error = SchemaMetadata::draft("S", "", "1.0.0")
            .unwrap()
            .with_status(SchemaStatus::Published)
            .expect_err("凭空声明已发布必须被拒");
        assert_eq!(error.category, ErrorCategory::Conflict);
        assert_eq!(error.code, code::INVALID_STATE);
        // 从 VALIDATING 读回则可以（持久化恢复路径）。
        let mut metadata = SchemaMetadata::draft("S", "", "1.0.0").unwrap();
        metadata.transition(SchemaStatus::Validating).unwrap();
        assert!(
            metadata
                .clone()
                .with_status(SchemaStatus::Published)
                .is_ok()
        );
    }

    #[test]
    fn bad_text_is_located_by_field_path() {
        for (name, description, path) in [
            ("", "x", "$.name"),
            ("  头空格", "x", "$.name"),
            ("ok", "尾空白 ", "$.description"),
        ] {
            let error = SchemaMetadata::draft(name, description, "1.0.0")
                .expect_err("{name:?}/{description:?} 应被拒");
            assert_eq!(
                error.path.as_deref(),
                Some(path),
                "{name:?} {description:?}"
            );
        }
        // 版本标签走 model 侧同一套规则。
        assert!(SchemaMetadata::draft("ok", "", "").is_err());
        assert!(SchemaMetadata::draft("ok", "", "含\n换行").is_err());
    }

    #[test]
    fn transition_delegates_to_the_state_table() {
        let mut metadata = SchemaMetadata::draft("S", "", "1.0.0").unwrap();
        assert!(metadata.transition(SchemaStatus::Published).is_err());
        metadata.transition(SchemaStatus::Validating).unwrap();
        metadata.transition(SchemaStatus::Published).unwrap();
        assert_eq!(metadata.status(), SchemaStatus::Published);
        assert!(metadata.transition(SchemaStatus::Draft).is_err());
    }
}
