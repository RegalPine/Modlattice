//! 输出格式处理（ARCH-014 §5.4：`--output human|json|markdown` 三模式）。

use serde::Serialize;

/// 输出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// 人类可读格式（默认）。
    #[default]
    Human,
    /// JSON 结构化输出。
    Json,
    /// Markdown 格式。
    Markdown,
}

impl OutputFormat {
    /// 从字符串解析。
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "human" => Some(Self::Human),
            "json" => Some(Self::Json),
            "markdown" | "md" => Some(Self::Markdown),
            _ => None,
        }
    }

    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Json => "json",
            Self::Markdown => "markdown",
        }
    }
}

/// 将可序列化值按指定格式渲染到字符串。
pub fn render<T: Serialize>(value: &T, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json => {
            serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string())
        }
        OutputFormat::Human => serde_json::to_string_pretty(value)
            .unwrap_or_else(|_| "(serialization failed)".to_string()),
        OutputFormat::Markdown => render_markdown(value),
    }
}

/// 渲染为 Markdown 格式（简化版：JSON 代码块）。
fn render_markdown<T: Serialize>(value: &T) -> String {
    let json = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
    format!("```json\n{json}\n```")
}

/// 将纯文本消息按格式输出。
pub fn render_message(message: &str, format: OutputFormat) -> String {
    match format {
        OutputFormat::Human => message.to_string(),
        OutputFormat::Json => serde_json::to_string(&serde_json::json!({"message": message}))
            .unwrap_or_else(|_| format!("{{\"message\":\"{message}\"}}")),
        OutputFormat::Markdown => message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn output_format_parse_round_trip() {
        for fmt in [
            OutputFormat::Human,
            OutputFormat::Json,
            OutputFormat::Markdown,
        ] {
            assert_eq!(OutputFormat::parse(fmt.as_str()), Some(fmt));
        }
        assert_eq!(OutputFormat::parse("md"), Some(OutputFormat::Markdown));
        assert_eq!(OutputFormat::parse("unknown"), None);
    }

    #[test]
    fn json_output_is_valid_json() {
        let data = serde_json::json!({"name": "test", "count": 42});
        let output = render(&data, OutputFormat::Json);
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["name"], "test");
    }

    #[test]
    fn markdown_output_wraps_in_code_block() {
        let data = serde_json::json!({"key": "value"});
        let output = render(&data, OutputFormat::Markdown);
        assert!(output.starts_with("```json"));
        assert!(output.ends_with("```"));
    }

    #[test]
    fn render_message_in_json_format() {
        let output = render_message("操作成功", OutputFormat::Json);
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["message"], "操作成功");
    }
}
