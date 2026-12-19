//! Schema 层内部使用的文本规则（MLT-IMPL-05 §4/§5.2/§5.3）。
//!
//! ## 为什么不复用 `modlattice-model` 的同名规则
//!
//! `modlattice-model` 的文本规则模块（`naming`）是 `pub(crate)` 的 crate 内部纪律，
//! 不对外暴露；而 `modlattice-kernel` 按 MLT-IMPL-03 §4 只承载**身份与值对象**，
//! 不承载文本规则（F2 已 VERIFIED，不在 F4 里擅自扩展 kernel）。因此本模块是
//! **第二份实现**，规则逐条对齐，并由集成测试
//! `tests/text_rules_do_not_drift_between_model_and_schema.rs` 用 model 侧公开的
//! `SchemaVersion::new` 作对照语料锁定不漂移。「正式把文本规则上移到 kernel」已登记为
//! 阶段 2 的收口项（见 F4 证据文档的已知缺口）。
//!
//! ## 本模块不公开
//!
//! 它是 crate 内部纪律，不是领域 API；对外只通过各类型的受控构造函数体现。

use modlattice_kernel::DomainResult;

use crate::error::SchemaFailure;

/// 校验人类可读文本（Schema 名、字段名、类型名、关系名）。
///
/// 规则：去空白后非空、长度 ≤ `max_chars`（按字符计，中文按 1）、不得含首尾空白、
/// 不得含控制字符。与 `modlattice-model` 侧同名规则逐条一致。
pub(crate) fn validate_display_text(
    subject: &str,
    field: &str,
    text: &str,
    max_chars: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        SchemaFailure::InvalidDefinition.error_at(subject, reason, &format!("$.{field}"))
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

/// 长文本上限（Schema 说明、约束描述、扩展说明共用）。
pub(crate) const LONG_TEXT_MAX_CHARS: usize = 2_000;

/// 校验可多行的长文本（Schema 说明、规则描述）。
///
/// 与 [`validate_display_text`] 的唯一差别是允许 `\n` 与 `\t`。
pub(crate) fn validate_multiline_text(
    subject: &str,
    field: &str,
    text: &str,
    max_chars: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        SchemaFailure::InvalidDefinition.error_at(subject, reason, &format!("$.{field}"))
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

/// 校验稳定键（类型名、字段键、关系类别键、约束键、规则 ID）。
///
/// 规则：ASCII 小写点分形式 `a.b.c`，段首为字母、段内允许小写字母/数字/下划线，
/// 段数 ≤ `max_segments`，总长 ≤ `max_len`。这类键进持久化列值、契约文本与摘要输入，
/// 因此比显示名严格得多——大小写、空格与非 ASCII 一律拒绝。
pub(crate) fn validate_dotted_key(
    subject: &str,
    field: &str,
    text: &str,
    max_segments: usize,
    max_len: usize,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        SchemaFailure::InvalidDefinition.error_at(subject, reason, &format!("$.{field}"))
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

/// 属性键长度上限（与 `FieldKey` / 列值共用）。
pub(crate) const PROPERTY_KEY_MAX_LEN: usize = 64;

/// 校验 JSON 属性键（字段的结构坐标，见 `types::FieldKey`）。
///
/// 规则与 [`validate_dotted_key`] 不同：属性键是**单个 ASCII 标识符**（允许 camelCase，
/// 因为它要与实例文档的属性名逐字对齐），而点分键是跨模块的稳定标识。
/// 两者的差异是刻意的——把属性键也按点分段规则校验会让 `dueDate` 这样的实例字段无法表达。
pub(crate) fn validate_property_key(
    subject: &str,
    field: &str,
    text: &str,
) -> DomainResult<String> {
    let invalid = |reason: &str| {
        SchemaFailure::InvalidDefinition.error_at(subject, reason, &format!("$.{field}"))
    };
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(invalid("属性键不得为空"));
    }
    if bytes.len() > PROPERTY_KEY_MAX_LEN {
        return Err(invalid(&format!(
            "属性键长度 {} 超过上限 {PROPERTY_KEY_MAX_LEN}",
            bytes.len()
        )));
    }
    if !bytes[0].is_ascii_alphabetic() {
        return Err(invalid("属性键必须以 ASCII 字母开头"));
    }
    if !bytes
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
    {
        return Err(invalid(
            "属性键只允许字母、数字与下划线（不得含点、空格或非 ASCII）",
        ));
    }
    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::SchemaFailure;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn display_text_rules_are_the_documented_four() {
        assert_eq!(
            validate_display_text("SchemaName", "name", "任务流模型 Schema", 200)
                .unwrap()
                .as_str(),
            "任务流模型 Schema"
        );
        for bad in ["", " 左侧空格", "右侧空格 ", "含\n换行", "含\t制表"] {
            let error = validate_display_text("SchemaName", "name", bad, 200).unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.name"), "{bad:?}");
        }
        assert!(validate_display_text("SchemaName", "name", &"汉".repeat(200), 200).is_ok());
        assert!(validate_display_text("SchemaName", "name", &"汉".repeat(201), 200).is_err());
    }

    #[test]
    fn key_rules_reject_every_form_that_cannot_be_compared() {
        assert_eq!(
            validate_dotted_key("K", "key", "a.b_c1", 5, 128).unwrap(),
            "a.b_c1"
        );
        for bad in ["", ".a", "a.", "a..b", "A", "a-b", "a b", "1a", "日本"] {
            assert!(
                validate_dotted_key("K", "key", bad, 5, 128).is_err(),
                "{bad:?} 必须被拒"
            );
        }
        assert!(validate_dotted_key("K", "key", &"a".repeat(129), 5, 128).is_err());
        assert!(validate_dotted_key("K", "key", "a.b.c.d.e.f", 5, 128).is_err());
    }

    #[test]
    fn long_text_allows_line_breaks_but_not_other_controls() {
        let text = validate_multiline_text(
            "SchemaMetadata",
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
                validate_multiline_text("SchemaMetadata", "description", bad, LONG_TEXT_MAX_CHARS)
                    .unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT)
            );
            assert_eq!(error.path.as_deref(), Some("$.description"), "{bad:?}");
        }
    }

    #[test]
    fn property_keys_are_single_ascii_identifiers_not_dotted_keys() {
        // camelCase 属性名合法（要与实例文档属性名逐字对齐），点分与中文非法。
        for good in ["priority", "dueDate", "assignee_id", "a1"] {
            assert_eq!(
                validate_property_key("FieldKey", "key", good).unwrap(),
                good
            );
        }
        for bad in ["", "1st", "due.date", "due date", "标题", &"k".repeat(65)] {
            assert!(
                validate_property_key("FieldKey", "key", bad).is_err(),
                "{bad:?} 必须被拒"
            );
        }
        // 与点分键规则的差异是刻意的：同一个串在两套规则下结论相反。
        assert!(validate_property_key("FieldKey", "key", "a.b").is_err());
        assert!(validate_dotted_key("TypeKey", "key", "a.b", 5, 128).is_ok());
        assert!(validate_property_key("FieldKey", "key", "dueDate").is_ok());
        assert!(validate_dotted_key("TypeKey", "key", "dueDate", 5, 128).is_err());
    }

    #[test]
    fn text_failures_stay_inside_the_schema_failure_vocabulary() {
        // 文本规则不得带来新的错误配对：一律走 InvalidDefinition。
        let error = validate_display_text("S", "name", "", 10).unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (
                SchemaFailure::InvalidDefinition.category(),
                SchemaFailure::InvalidDefinition.code()
            )
        );
    }
}
