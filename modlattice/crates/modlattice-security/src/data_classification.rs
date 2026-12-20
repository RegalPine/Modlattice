//! 数据分类（MLT-ARCH-012 §12.1 + MLT-11-05）。
//!
//! 四级数据分类 + 敏感字段过滤器。

use serde::{Deserialize, Serialize};

/// 数据分类（ARCH-012 §12.1 四级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataClassification {
    /// 公开。
    Public,
    /// 内部。
    Internal,
    /// 机密。
    Confidential,
    /// 受限。
    Restricted,
}

impl DataClassification {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            DataClassification::Public => "PUBLIC",
            DataClassification::Internal => "INTERNAL",
            DataClassification::Confidential => "CONFIDENTIAL",
            DataClassification::Restricted => "RESTRICTED",
        }
    }

    /// 从列值还原。
    pub fn from_storage(text: &str) -> Option<Self> {
        match text {
            "PUBLIC" => Some(DataClassification::Public),
            "INTERNAL" => Some(DataClassification::Internal),
            "CONFIDENTIAL" => Some(DataClassification::Confidential),
            "RESTRICTED" => Some(DataClassification::Restricted),
            _ => None,
        }
    }

    /// 词表（4 种）。
    pub const ALL: [DataClassification; 4] = [
        DataClassification::Public,
        DataClassification::Internal,
        DataClassification::Confidential,
        DataClassification::Restricted,
    ];

    /// 是否包含敏感数据。
    pub fn is_sensitive(self) -> bool {
        matches!(
            self,
            DataClassification::Confidential | DataClassification::Restricted
        )
    }
}

/// 敏感字段过滤器（防止凭据写入日志和生成产物）。
pub struct SensitiveFieldFilter {
    /// 敏感字段名模式。
    patterns: Vec<String>,
    /// 替换文本。
    replacement: String,
}

impl SensitiveFieldFilter {
    /// 默认配置。
    pub fn new() -> Self {
        Self {
            patterns: vec![
                "password".to_string(),
                "secret".to_string(),
                "token".to_string(),
                "api_key".to_string(),
                "credential".to_string(),
                "private_key".to_string(),
                "session_id".to_string(),
            ],
            replacement: "[REDACTED]".to_string(),
        }
    }

    /// 检查字段名是否匹配敏感模式。
    pub fn is_sensitive(&self, field_name: &str) -> bool {
        let lower = field_name.to_lowercase();
        self.patterns.iter().any(|p| lower.contains(p.as_str()))
    }

    /// 过滤敏感字段值。
    pub fn filter(&self, field_name: &str, value: &str) -> String {
        if self.is_sensitive(field_name) {
            self.replacement.clone()
        } else {
            value.to_string()
        }
    }
}

impl Default for SensitiveFieldFilter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn data_classification_round_trips() {
        for dc in DataClassification::ALL {
            assert_eq!(DataClassification::from_storage(dc.as_str()), Some(dc));
        }
        assert_eq!(DataClassification::ALL.len(), 4);
    }

    #[test]
    fn sensitivity_check() {
        assert!(!DataClassification::Public.is_sensitive());
        assert!(!DataClassification::Internal.is_sensitive());
        assert!(DataClassification::Confidential.is_sensitive());
        assert!(DataClassification::Restricted.is_sensitive());
    }

    #[test]
    fn sensitive_field_filter() {
        let filter = SensitiveFieldFilter::new();
        assert!(filter.is_sensitive("password"));
        assert!(filter.is_sensitive("user_password_hash"));
        assert!(filter.is_sensitive("api_key"));
        assert!(!filter.is_sensitive("username"));
        assert_eq!(filter.filter("password", "secret123"), "[REDACTED]");
        assert_eq!(filter.filter("username", "alice"), "alice");
    }
}
