//! 文本与键的校验口径（模型层共用）。
//!
//! 抽出来只为一件事：**同一类文本在八个模块里必须走同一套规则**。名称（人类可读、可变）、
//! 说明（可多行的长文本）与键（契约引用、稳定）是三类不同的文本，规则分别由
//! [`validate_display_text`]、[`validate_multiline_text`] 与 [`validate_dotted_key`] 给出，
//! 三者都返回 kernel 的 `Validation / INVALID_ARGUMENT` 对（配对来源见
//! [`crate::error::ModelFailure`]）。
//!
//! 本模块不公开：它是 crate 内部纪律，不是领域 API。

use modlattice_kernel::DomainResult;

use crate::error::ModelFailure;

/// 校验人类可读文本（模型名、元素名、变更摘要、发布说明）。
///
/// 规则：去空白后非空、长度 ≤ `max_chars`（按字符计，中文按 1）、不得含首尾空白、
/// 不得含控制字符（换行会让名称进入日志与表格时产生歧义）。
pub(crate) fn validate_display_text(
    subject: &str,
    field: &str,
    text: &str,
    max_chars: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        ModelFailure::InvalidIdentity.error_at(subject, reason, &format!("$.{field}"))
    };
    if text.trim() != text {
        return Err(invalid("文本不得含首尾空白"));
    }
    if text.is_empty() {
        return Err(invalid("文本不得为空"));
    }
    let count = text.chars().count();
    if count > max_chars {
        return Err(invalid(&format!("长度 {count} 个字符超过上限 {max_chars}")));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid("文本不得含控制字符或换行"));
    }
    Ok(text.to_string())
}

/// 长文本上限（模型说明、发布说明共用）。
pub(crate) const LONG_TEXT_MAX_CHARS: usize = 2_000;

/// 校验可多行的长文本（说明、发布说明）。
///
/// 与 [`validate_display_text`] 的唯一差别是允许 `\n` 与 `\t`：说明文本天然分段，
/// 强迫它单行只会让人把分段写进内容字段。其余规则（不得首尾空白、不得含其它控制字符、
/// 非空、长度上限）一致，错误配对也一致。
pub(crate) fn validate_multiline_text(
    subject: &str,
    field: &str,
    text: &str,
    max_chars: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        ModelFailure::InvalidIdentity.error_at(subject, reason, &format!("$.{field}"))
    };
    if text.trim() != text {
        return Err(invalid("文本不得含首尾空白"));
    }
    if text.trim().is_empty() {
        return Err(invalid("文本不得为空"));
    }
    let count = text.chars().count();
    if count > max_chars {
        return Err(invalid(&format!("长度 {count} 个字符超过上限 {max_chars}")));
    }
    if text
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
    {
        return Err(invalid("只允许换行与制表符作为控制字符"));
    }
    Ok(text.to_string())
}

/// 校验稳定键（模型类型键、元素类别键、关系类别键）。
///
/// 规则：ASCII 小写点分形式 `a.b.c`，段首为字母、段内允许小写字母/数字/下划线，
/// 段数 ≤ `max_segments`，总长 ≤ `max_len`。这类键要进持久化列值、契约文本与摘要输入，
/// 因此比显示名严格得多——大小写、空格与非 ASCII 一律拒绝。
pub(crate) fn validate_dotted_key(
    subject: &str,
    field: &str,
    text: &str,
    max_segments: usize,
    max_len: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        ModelFailure::InvalidIdentity.error_at(subject, reason, &format!("$.{field}"))
    };
    if text.is_empty() {
        return Err(invalid("键不得为空"));
    }
    if text.len() > max_len {
        return Err(invalid(&format!(
            "键长度 {} 超过上限 {max_len}",
            text.len()
        )));
    }
    let segments: Vec<&str> = text.split('.').collect();
    if segments.len() > max_segments {
        return Err(invalid(&format!("键的分段数超过 {max_segments} 段")));
    }
    for segment in &segments {
        let bytes = segment.as_bytes();
        if bytes.is_empty() {
            return Err(invalid("键含空分段（连续的点或首尾的点）"));
        }
        if !bytes[0].is_ascii_alphabetic() {
            return Err(invalid("键分段必须以 ASCII 字母开头"));
        }
        if !bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'_')
        {
            return Err(invalid("键分段只允许小写字母、数字与下划线"));
        }
    }
    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn display_text_rules_are_the_documented_four() {
        assert_eq!(
            validate_display_text("ModelName", "name", "订单模型", 200)
                .unwrap()
                .as_str(),
            "订单模型"
        );
        for bad in ["", "  左侧空格", "右侧空格 ", "含\n换行", "含\t制表"] {
            let error = validate_display_text("ModelName", "name", bad, 200).unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.name"));
        }
        // 上限按字符计：200 个汉字合法，201 个不合法。
        assert!(validate_display_text("ModelName", "name", &"汉".repeat(200), 200).is_ok());
        assert!(validate_display_text("ModelName", "name", &"汉".repeat(201), 200).is_err());
    }

    #[test]
    fn key_rules_reject_every_form_that_cannot_be_compared() {
        assert_eq!(
            validate_dotted_key("K", "key", "a.b_c1", 5, 128).unwrap(),
            "a.b_c1"
        );
        for bad in [
            "",
            ".a",
            "a.",
            "a..b",
            "A",
            "a-b",
            "a b",
            "1a",
            "日本",
            &"a".repeat(129),
        ] {
            assert!(
                validate_dotted_key("K", "key", bad, 5, 128).is_err(),
                "{bad:?} 必须被拒"
            );
        }
        // 段数上限独立生效。
        assert!(validate_dotted_key("K", "key", "a.b.c.d.e.f", 5, 128).is_err());
    }

    #[test]
    fn long_text_allows_line_breaks_but_not_other_controls() {
        let text = validate_multiline_text(
            "ModelMetadata",
            "description",
            "第一行\n第二行\t含制表",
            LONG_TEXT_MAX_CHARS,
        )
        .unwrap();
        assert_eq!(text, "第一行\n第二行\t含制表");
        for bad in [
            "",
            "   \n ",
            "\u{1}控制",
            &"字".repeat(LONG_TEXT_MAX_CHARS + 1),
        ] {
            let error =
                validate_multiline_text("ModelMetadata", "description", bad, LONG_TEXT_MAX_CHARS)
                    .unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.description"), "{bad:?}");
        }
    }
}
