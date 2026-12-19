//! 版本标签（MLT-IMPL-04 §9 末段）。
//!
//! §9 明确：「首期版本标签可以采用语义化版本风格，但是否强制 SemVer 由后续版本治理规范
//! 决定」。因此本类型**只做文本纪律，不做语义化版本解析**：非空、无首尾空白、无控制字符、
//! 无内部空格（空格会让标签在 CLI 与 URI 里需要转义，且两个仅空格不同的标签在评审记录里
//! 无法区分）、长度 ≤ 64。
//!
//! 这条口径与 [`crate::SchemaVersion`] 一致——同一个 crate 里两套标签规则必然产生「Schema
//! 版本能写而模型版本不能写」这类无意义差异。是否收紧为 SemVer 属 RISK-LEDGER 的版本治理
//! 议题，阶段 1 不裁决。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;
use crate::naming::validate_display_text;

/// 发布版本标签。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VersionLabel(String);

impl VersionLabel {
    /// 长度上限。
    pub const MAX_CHARS: usize = 64;

    /// 受控构造。
    pub fn new(text: &str) -> DomainResult<Self> {
        let base = validate_display_text("VersionLabel", "label", text, Self::MAX_CHARS)?;
        if base.chars().any(char::is_whitespace) {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "VersionLabel",
                "版本标签不得含空白（含空格的两个标签在审计记录里无法区分）",
                "$.label",
            ));
        }
        Ok(Self(base))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for VersionLabel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for VersionLabel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for VersionLabel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn semver_is_accepted_but_not_required() {
        for ok in ["1.0.0", "2.0.0-rc.1", "2026.12", "v7", "里程碑一"] {
            let label = VersionLabel::new(ok)
                .unwrap_or_else(|error| panic!("{ok:?} 应可用: {}", error.message));
            assert_eq!(label.as_str(), ok);
        }
        assert_eq!(
            serde_json::to_value(VersionLabel::new("1.0.0").unwrap()).unwrap(),
            serde_json::json!("1.0.0")
        );
    }

    #[test]
    fn blank_and_oversized_labels_are_refused() {
        for bad in ["", " 1.0.0", "1.0.0 ", "1.0 0", "含\n换行", &"9".repeat(65)] {
            let error = VersionLabel::new(bad).unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.label"), "{bad:?}");
        }
    }
}
