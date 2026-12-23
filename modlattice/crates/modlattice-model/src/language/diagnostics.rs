//! Adapter 诊断与零静默丢弃治理（MLT-MODEL-IMPL-05 §13 / MLT-MODEL-03 §8.2 / MDP4-05）。
//!
//! ## 零静默丢弃闸（§14-2）的类型层落点
//!
//! 外部模型里总会出现 Adapter 不认识的东西：未知 XMI 元类、BPMN 扩展元素、Structurizr 未支持
//! 的关键字。**绝不丢弃**——每一条都落成一项 [`AdapterDiagnostic`]，其 [`DiagnosticCode::UnknownElement`]
//! 变体带来源定位，使「有多少未知、未知在哪」可核对。一次解析的全部诊断聚合在
//! [`DiagnosticSet`]，配套 [`ParseCompleteness`] 给出整体完整度标记。
//!
//! ## 定位不等于身份
//!
//! [`SourceLocation`] 是给**人/诊断**用的 provenance（原生标签、原生 id、片段路径），它
//! **不参与**元素身份派生——元素永久身份一律走 [`crate::NativeElementIdentity`] 的语义键
//! （§14-1 禁位置/行号作永久身份）。二者刻意分离：诊断可含易变位置，身份绝不含。

use serde::{Deserialize, Serialize};

/// 诊断严重度（对齐 MLT-MODEL-03 §8.2 的分级口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    /// 提示：解析正常，仅记录值得注意的事实（如原样保留的原生字节）。
    Info,
    /// 警告：已尽量保留但保真度下降（未知元素、降级特性）。
    Warning,
    /// 错误：该元素/构造无法纳入统一表示，必须显式暴露而非静默跳过。
    Error,
}

/// 诊断码：Adapter 治理词表（**非** kernel 错误码，不进对外错误契约，仅用于解析结果自描述）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DiagnosticCode {
    /// 未知元素：Adapter 不认识的外部构造，已逐条记录（零静默丢弃闸 §14-2）。
    UnknownElement,
    /// 不支持特性：已识别但首期（P0）明确不实现的语言高级特性（如 UML Profile/SysML）。
    UnsupportedFeature,
    /// 身份冲突：原生标识映射到不同元素身份，已报错不静默覆盖（§14-1 / IMPL-04 §5.6）。
    IdentityConflict,
    /// 身份不确定：无稳定原生标识，元素身份不保证跨解析稳定（MLT-MODEL-03 §10.5）。
    IdentityUncertain,
    /// 输入畸形：结构无法按该语言语法解析到此处。
    MalformedInput,
    /// 保真降级：为纳入统一表示而损失的语义，已枚举（与 [`crate::language::fidelity::Fidelity`] 配合）。
    FidelityDegraded,
}

/// 来源定位（provenance）：指向原生输入里出问题的位置，供诊断可读与回溯。
///
/// 全部字段可选——不同语言能给出的定位不同（XML 有标签与 native id，DSL 有关键字与行标签）。
/// 这些值**只进诊断文本，绝不进元素身份**（见模块头「定位不等于身份」）。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SourceLocation {
    /// 原生元素标签 / 类型名（如 `bpmn:IntermediateThrowEvent`、`SoftwareSystem`）。
    pub native_tag: Option<String>,
    /// 原生标识（若外部输入带有，如 `xmi:id`、BPMN `id`、DSL 名称）。
    pub native_id: Option<String>,
    /// 人类可读的片段路径提示（如 `/Model/Package[2]`、`workspace.systems`），仅辅助定位。
    pub path_hint: Option<String>,
}

/// 单条解析诊断。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterDiagnostic {
    severity: DiagnosticSeverity,
    code: DiagnosticCode,
    message: String,
    location: Option<SourceLocation>,
}

impl AdapterDiagnostic {
    /// 构造诊断。
    pub fn new(
        severity: DiagnosticSeverity,
        code: DiagnosticCode,
        message: impl Into<String>,
        location: Option<SourceLocation>,
    ) -> Self {
        Self {
            severity,
            code,
            message: message.into(),
            location,
        }
    }

    /// 未知元素诊断（§14-2 零静默丢弃：每一处未知都走这里，绝不丢）。
    pub fn unknown_element(location: SourceLocation) -> Self {
        let describe = location
            .native_tag
            .as_deref()
            .or(location.native_id.as_deref())
            .unwrap_or("(未命名构造)");
        Self::new(
            DiagnosticSeverity::Warning,
            DiagnosticCode::UnknownElement,
            format!("未知元素 `{describe}` 已保留但未纳入统一表示"),
            Some(location),
        )
    }

    /// 不支持特性诊断。
    pub fn unsupported_feature(feature: &str, location: Option<SourceLocation>) -> Self {
        Self::new(
            DiagnosticSeverity::Warning,
            DiagnosticCode::UnsupportedFeature,
            format!("首期不支持的特性：{feature}"),
            location,
        )
    }

    /// 纳入统一表示被拒（同身份重复 / 跨模型串写）的诊断。
    ///
    /// 零静默丢弃闸同样覆盖“写回失败”：条目没进文档就必须留痕，否则解析结果与
    /// 原生输入会无声错位（§14-2）。
    pub fn projection_rejected(
        native_tag: Option<String>,
        native_id: Option<String>,
        detail: &str,
    ) -> Self {
        let describe = native_id
            .as_deref()
            .or(native_tag.as_deref())
            .unwrap_or("(未命名构造)");
        Self::new(
            DiagnosticSeverity::Error,
            DiagnosticCode::IdentityConflict,
            format!("`{describe}` 未能纳入统一表示：{detail}"),
            Some(SourceLocation {
                native_tag,
                native_id,
                path_hint: None,
            }),
        )
    }

    /// 严重度。
    pub fn severity(&self) -> DiagnosticSeverity {
        self.severity
    }

    /// 诊断码。
    pub fn code(&self) -> DiagnosticCode {
        self.code
    }

    /// 人读消息。
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 来源定位。
    pub fn location(&self) -> Option<&SourceLocation> {
        self.location.as_ref()
    }
}

/// 一次解析的整体完整度（MLT-MODEL-03 §8.2 Parse Completeness）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParseCompleteness {
    /// 全部构造均已识别并纳入（或被明确记录为原样保留）。
    Complete,
    /// 存在未知/不支持构造，已逐条诊断但整体可用。
    Partial,
    /// 输入畸形到无法可靠判断完整度。
    Unknown,
}

/// 一次解析产出的诊断集合（未知元素计数是零静默丢弃闸的可核对证据）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagnosticSet {
    items: Vec<AdapterDiagnostic>,
}

impl DiagnosticSet {
    /// 空集合。
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一条诊断（永不覆盖、永不丢弃）。
    pub fn push(&mut self, diagnostic: AdapterDiagnostic) {
        self.items.push(diagnostic);
    }

    /// 全部诊断（保持插入顺序，逐条可核对）。
    pub fn items(&self) -> &[AdapterDiagnostic] {
        &self.items
    }

    /// 未知元素计数（Test Plan「零静默丢弃：注入未知元素样本，未知计数非零」的直接证据）。
    pub fn unknown_count(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.code == DiagnosticCode::UnknownElement)
            .count()
    }

    /// 是否存在 Error 级诊断。
    pub fn has_error(&self) -> bool {
        self.items
            .iter()
            .any(|item| item.severity == DiagnosticSeverity::Error)
    }

    /// 条目总数。
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 由未知计数推导整体完整度：无诊断即 Complete，含畸形则 Unknown，其余 Partial。
    pub fn completeness(&self) -> ParseCompleteness {
        if self
            .items
            .iter()
            .any(|item| item.code == DiagnosticCode::MalformedInput)
        {
            return ParseCompleteness::Unknown;
        }
        if self.items.is_empty() {
            ParseCompleteness::Complete
        } else {
            ParseCompleteness::Partial
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn unknown_elements_are_counted_and_never_dropped() {
        let mut set = DiagnosticSet::new();
        for tag in ["Foo", "Bar", "Baz"] {
            set.push(AdapterDiagnostic::unknown_element(SourceLocation {
                native_tag: Some(tag.to_string()),
                ..Default::default()
            }));
        }
        assert_eq!(set.unknown_count(), 3, "注入三处未知，计数必须为 3");
        assert_eq!(set.completeness(), ParseCompleteness::Partial);
        // 逐条保留顺序与内容。
        let tags: Vec<&str> = set
            .items()
            .iter()
            .map(|item| item.location().unwrap().native_tag.as_deref().unwrap())
            .collect();
        assert_eq!(tags, vec!["Foo", "Bar", "Baz"]);
    }

    #[test]
    fn clean_parse_reports_complete() {
        let set = DiagnosticSet::new();
        assert_eq!(set.completeness(), ParseCompleteness::Complete);
        assert!(!set.has_error());
    }

    #[test]
    fn malformed_input_marks_unknown_completeness() {
        let mut set = DiagnosticSet::new();
        set.push(AdapterDiagnostic::new(
            DiagnosticSeverity::Error,
            DiagnosticCode::MalformedInput,
            "标签未闭合",
            None,
        ));
        assert_eq!(set.completeness(), ParseCompleteness::Unknown);
        assert!(set.has_error());
    }
}
