//! 需求分类（MLT-05-02 §6）。
//!
//! ## 主分类九类
//!
//! MLT-05-02 §6.1 定义了九类主分类（BR / UR / FR / QR / CR / DR / IR / SR / OR），
//! 一个需求恰好一个主分类。稳定串使用**全称 SCREAMING_SNAKE_CASE**（如 `FUNCTIONAL`），
//! 二字母代码（`FR`）只出现在描述文本里，避免 JSON 契约里出现两义缩写。
//!
//! ## 辅助标签
//!
//! MLT-05-02 §6.2 定义 12 类辅助标签（Performance / Reliability / Availability /
//! Scalability / Maintainability / Usability / Interoperability / Portability / Privacy /
//! Compliance / Accessibility / Observability）。§6.4 明确「主分类一个 + 多个辅助标签」；
//! 辅助标签**不替代**主分类（§6.2 末句）。

use serde::{Deserialize, Serialize};

/// 主分类九类，顺序对齐 MLT-05-02 §6.1 表格。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RequirementCategory {
    /// Business Requirement (BR)。
    Business,
    /// User Requirement (UR)。
    User,
    /// Functional Requirement (FR)。
    Functional,
    /// Quality Requirement (QR)。
    Quality,
    /// Constraint Requirement (CR)。
    Constraint,
    /// Data Requirement (DR)。
    Data,
    /// Interface Requirement (IR)。
    Interface,
    /// Security Requirement (SR)。
    Security,
    /// Operational Requirement (OR)。
    Operational,
}

impl RequirementCategory {
    pub fn as_str(self) -> &'static str {
        match self {
            RequirementCategory::Business => "BUSINESS",
            RequirementCategory::User => "USER",
            RequirementCategory::Functional => "FUNCTIONAL",
            RequirementCategory::Quality => "QUALITY",
            RequirementCategory::Constraint => "CONSTRAINT",
            RequirementCategory::Data => "DATA",
            RequirementCategory::Interface => "INTERFACE",
            RequirementCategory::Security => "SECURITY",
            RequirementCategory::Operational => "OPERATIONAL",
        }
    }
    /// 二字母代码（MLT-05-02 §6.1 表首列），供报告文本使用。
    pub fn code(self) -> &'static str {
        match self {
            RequirementCategory::Business => "BR",
            RequirementCategory::User => "UR",
            RequirementCategory::Functional => "FR",
            RequirementCategory::Quality => "QR",
            RequirementCategory::Constraint => "CR",
            RequirementCategory::Data => "DR",
            RequirementCategory::Interface => "IR",
            RequirementCategory::Security => "SR",
            RequirementCategory::Operational => "OR",
        }
    }
    pub const ALL: [RequirementCategory; 9] = [
        RequirementCategory::Business,
        RequirementCategory::User,
        RequirementCategory::Functional,
        RequirementCategory::Quality,
        RequirementCategory::Constraint,
        RequirementCategory::Data,
        RequirementCategory::Interface,
        RequirementCategory::Security,
        RequirementCategory::Operational,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

impl std::fmt::Display for RequirementCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 辅助标签十二类，顺序对齐 MLT-05-02 §6.2。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AssistTag {
    Performance,
    Reliability,
    Availability,
    Scalability,
    Maintainability,
    Usability,
    Interoperability,
    Portability,
    Privacy,
    Compliance,
    Accessibility,
    Observability,
}

impl AssistTag {
    pub fn as_str(self) -> &'static str {
        match self {
            AssistTag::Performance => "PERFORMANCE",
            AssistTag::Reliability => "RELIABILITY",
            AssistTag::Availability => "AVAILABILITY",
            AssistTag::Scalability => "SCALABILITY",
            AssistTag::Maintainability => "MAINTAINABILITY",
            AssistTag::Usability => "USABILITY",
            AssistTag::Interoperability => "INTEROPERABILITY",
            AssistTag::Portability => "PORTABILITY",
            AssistTag::Privacy => "PRIVACY",
            AssistTag::Compliance => "COMPLIANCE",
            AssistTag::Accessibility => "ACCESSIBILITY",
            AssistTag::Observability => "OBSERVABILITY",
        }
    }
    pub const ALL: [AssistTag; 12] = [
        AssistTag::Performance,
        AssistTag::Reliability,
        AssistTag::Availability,
        AssistTag::Scalability,
        AssistTag::Maintainability,
        AssistTag::Usability,
        AssistTag::Interoperability,
        AssistTag::Portability,
        AssistTag::Privacy,
        AssistTag::Compliance,
        AssistTag::Accessibility,
        AssistTag::Observability,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn main_categories_are_nine() {
        assert_eq!(RequirementCategory::ALL.len(), 9);
        // 二字母代码唯一（避免契约文本里出现两义缩写）。
        let mut codes: Vec<&str> = RequirementCategory::ALL.iter().map(|c| c.code()).collect();
        codes.sort_unstable();
        let unique_len = codes.len();
        codes.dedup();
        assert_eq!(codes.len(), unique_len);
    }

    #[test]
    fn assist_tags_are_twelve() {
        assert_eq!(AssistTag::ALL.len(), 12);
        let rendered: Vec<&str> = AssistTag::ALL
            .iter()
            .copied()
            .map(AssistTag::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "PERFORMANCE",
                "RELIABILITY",
                "AVAILABILITY",
                "SCALABILITY",
                "MAINTAINABILITY",
                "USABILITY",
                "INTEROPERABILITY",
                "PORTABILITY",
                "PRIVACY",
                "COMPLIANCE",
                "ACCESSIBILITY",
                "OBSERVABILITY"
            ]
        );
    }

    #[test]
    fn parse_is_inverse_and_rejects_unknown() {
        for c in RequirementCategory::ALL {
            assert_eq!(RequirementCategory::parse(c.as_str()), Some(c));
        }
        assert_eq!(RequirementCategory::parse("FR"), None); // 缩写不被 parse 接受
        assert_eq!(AssistTag::parse("performance"), None);
    }
}
