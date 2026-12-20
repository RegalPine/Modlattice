//! 设计 Token 体系（MLT-10-05 §4）。
//!
//! 三层结构：
//! - **Primitive Token**：原始值（颜色、间距、字号等），不含语义。
//! - **Semantic Token**：语义化映射（如 `color-text-primary`），支持主题切换。
//! - **Component Token**：组件级覆盖（如 `button-bg-primary`）。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Primitive Token 集合。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrimitiveTokens {
    /// 颜色原语。
    pub colors: BTreeMap<String, String>,
    /// 间距原语（px/rem）。
    pub spacing: BTreeMap<String, String>,
    /// 字号原语。
    pub font_sizes: BTreeMap<String, String>,
    /// 字重原语。
    pub font_weights: BTreeMap<String, u16>,
    /// 圆角原语。
    pub radii: BTreeMap<String, String>,
    /// 阴影原语。
    pub shadows: BTreeMap<String, String>,
    /// 动效原语。
    pub durations: BTreeMap<String, String>,
}

/// Semantic Token 集合（主题感知）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticTokens {
    /// 文本颜色。
    pub text_colors: BTreeMap<String, String>,
    /// 背景颜色。
    pub bg_colors: BTreeMap<String, String>,
    /// 边框颜色。
    pub border_colors: BTreeMap<String, String>,
    /// 状态颜色。
    pub status_colors: BTreeMap<String, String>,
    /// 间距语义。
    pub spacing: BTreeMap<String, String>,
    /// 字号语义。
    pub font_sizes: BTreeMap<String, String>,
}

/// Component Token 集合。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentTokens {
    /// 按钮组件 Token。
    pub button: BTreeMap<String, String>,
    /// 输入框组件 Token。
    pub input: BTreeMap<String, String>,
    /// 卡片组件 Token。
    pub card: BTreeMap<String, String>,
    /// 导航组件 Token。
    pub nav: BTreeMap<String, String>,
}

/// 完整设计 Token 集（三层合并）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignTokenSet {
    /// 原始 Token。
    pub primitive: PrimitiveTokens,
    /// 语义 Token（亮色主题）。
    pub semantic_light: SemanticTokens,
    /// 语义 Token（暗色主题）。
    pub semantic_dark: SemanticTokens,
    /// 组件 Token。
    pub component: ComponentTokens,
}

/// 构建默认设计 Token 集。
#[must_use]
pub fn default_tokens() -> DesignTokenSet {
    DesignTokenSet {
        primitive: default_primitives(),
        semantic_light: default_semantic_light(),
        semantic_dark: default_semantic_dark(),
        component: default_component_tokens(),
    }
}

fn default_primitives() -> PrimitiveTokens {
    let mut colors = BTreeMap::new();
    // 灰阶。
    colors.insert("gray-50".to_string(), "#FAFAFA".to_string());
    colors.insert("gray-100".to_string(), "#F5F5F5".to_string());
    colors.insert("gray-200".to_string(), "#E5E5E5".to_string());
    colors.insert("gray-300".to_string(), "#D4D4D4".to_string());
    colors.insert("gray-400".to_string(), "#A3A3A3".to_string());
    colors.insert("gray-500".to_string(), "#737373".to_string());
    colors.insert("gray-600".to_string(), "#525252".to_string());
    colors.insert("gray-700".to_string(), "#404040".to_string());
    colors.insert("gray-800".to_string(), "#262626".to_string());
    colors.insert("gray-900".to_string(), "#171717".to_string());
    // 品牌色。
    colors.insert("blue-500".to_string(), "#3B82F6".to_string());
    colors.insert("blue-600".to_string(), "#2563EB".to_string());
    colors.insert("blue-700".to_string(), "#1D4ED8".to_string());
    // 状态色。
    colors.insert("green-500".to_string(), "#22C55E".to_string());
    colors.insert("red-500".to_string(), "#EF4444".to_string());
    colors.insert("yellow-500".to_string(), "#EAB308".to_string());
    colors.insert("white".to_string(), "#FFFFFF".to_string());
    colors.insert("black".to_string(), "#000000".to_string());

    let mut spacing = BTreeMap::new();
    for i in [0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24] {
        spacing.insert(format!("space-{i}"), format!("{i}px"));
    }

    let mut font_sizes = BTreeMap::new();
    font_sizes.insert("text-xs".to_string(), "0.75rem".to_string());
    font_sizes.insert("text-sm".to_string(), "0.875rem".to_string());
    font_sizes.insert("text-base".to_string(), "1rem".to_string());
    font_sizes.insert("text-lg".to_string(), "1.125rem".to_string());
    font_sizes.insert("text-xl".to_string(), "1.25rem".to_string());
    font_sizes.insert("text-2xl".to_string(), "1.5rem".to_string());
    font_sizes.insert("text-3xl".to_string(), "1.875rem".to_string());

    let mut font_weights = BTreeMap::new();
    font_weights.insert("font-normal".to_string(), 400);
    font_weights.insert("font-medium".to_string(), 500);
    font_weights.insert("font-semibold".to_string(), 600);
    font_weights.insert("font-bold".to_string(), 700);

    let mut radii = BTreeMap::new();
    radii.insert("radius-none".to_string(), "0".to_string());
    radii.insert("radius-sm".to_string(), "2px".to_string());
    radii.insert("radius-md".to_string(), "4px".to_string());
    radii.insert("radius-lg".to_string(), "8px".to_string());
    radii.insert("radius-full".to_string(), "9999px".to_string());

    let mut shadows = BTreeMap::new();
    shadows.insert(
        "shadow-sm".to_string(),
        "0 1px 2px rgba(0,0,0,0.05)".to_string(),
    );
    shadows.insert(
        "shadow-md".to_string(),
        "0 4px 6px rgba(0,0,0,0.1)".to_string(),
    );
    shadows.insert(
        "shadow-lg".to_string(),
        "0 10px 15px rgba(0,0,0,0.1)".to_string(),
    );

    let mut durations = BTreeMap::new();
    durations.insert("duration-fast".to_string(), "100ms".to_string());
    durations.insert("duration-normal".to_string(), "200ms".to_string());
    durations.insert("duration-slow".to_string(), "300ms".to_string());

    PrimitiveTokens {
        colors,
        spacing,
        font_sizes,
        font_weights,
        radii,
        shadows,
        durations,
    }
}

fn default_semantic_light() -> SemanticTokens {
    let mut text_colors = BTreeMap::new();
    text_colors.insert("text-primary".to_string(), "gray-900".to_string());
    text_colors.insert("text-secondary".to_string(), "gray-600".to_string());
    text_colors.insert("text-tertiary".to_string(), "gray-400".to_string());
    text_colors.insert("text-disabled".to_string(), "gray-300".to_string());
    text_colors.insert("text-link".to_string(), "blue-600".to_string());
    text_colors.insert("text-inverse".to_string(), "white".to_string());

    let mut bg_colors = BTreeMap::new();
    bg_colors.insert("bg-primary".to_string(), "white".to_string());
    bg_colors.insert("bg-secondary".to_string(), "gray-50".to_string());
    bg_colors.insert("bg-tertiary".to_string(), "gray-100".to_string());
    bg_colors.insert("bg-inverse".to_string(), "gray-900".to_string());
    bg_colors.insert("bg-overlay".to_string(), "rgba(0,0,0,0.5)".to_string());

    let mut border_colors = BTreeMap::new();
    border_colors.insert("border-default".to_string(), "gray-200".to_string());
    border_colors.insert("border-strong".to_string(), "gray-400".to_string());
    border_colors.insert("border-focus".to_string(), "blue-500".to_string());

    let mut status_colors = BTreeMap::new();
    status_colors.insert("status-success".to_string(), "green-500".to_string());
    status_colors.insert("status-error".to_string(), "red-500".to_string());
    status_colors.insert("status-warning".to_string(), "yellow-500".to_string());
    status_colors.insert("status-info".to_string(), "blue-500".to_string());

    SemanticTokens {
        text_colors,
        bg_colors,
        border_colors,
        status_colors,
        spacing: BTreeMap::new(),
        font_sizes: BTreeMap::new(),
    }
}

fn default_semantic_dark() -> SemanticTokens {
    let mut text_colors = BTreeMap::new();
    text_colors.insert("text-primary".to_string(), "gray-50".to_string());
    text_colors.insert("text-secondary".to_string(), "gray-300".to_string());
    text_colors.insert("text-tertiary".to_string(), "gray-500".to_string());
    text_colors.insert("text-disabled".to_string(), "gray-600".to_string());
    text_colors.insert("text-link".to_string(), "blue-500".to_string());
    text_colors.insert("text-inverse".to_string(), "gray-900".to_string());

    let mut bg_colors = BTreeMap::new();
    bg_colors.insert("bg-primary".to_string(), "gray-900".to_string());
    bg_colors.insert("bg-secondary".to_string(), "gray-800".to_string());
    bg_colors.insert("bg-tertiary".to_string(), "gray-700".to_string());
    bg_colors.insert("bg-inverse".to_string(), "white".to_string());
    bg_colors.insert("bg-overlay".to_string(), "rgba(0,0,0,0.7)".to_string());

    let mut border_colors = BTreeMap::new();
    border_colors.insert("border-default".to_string(), "gray-700".to_string());
    border_colors.insert("border-strong".to_string(), "gray-500".to_string());
    border_colors.insert("border-focus".to_string(), "blue-500".to_string());

    let mut status_colors = BTreeMap::new();
    status_colors.insert("status-success".to_string(), "green-500".to_string());
    status_colors.insert("status-error".to_string(), "red-500".to_string());
    status_colors.insert("status-warning".to_string(), "yellow-500".to_string());
    status_colors.insert("status-info".to_string(), "blue-500".to_string());

    SemanticTokens {
        text_colors,
        bg_colors,
        border_colors,
        status_colors,
        spacing: BTreeMap::new(),
        font_sizes: BTreeMap::new(),
    }
}

fn default_component_tokens() -> ComponentTokens {
    let mut button = BTreeMap::new();
    button.insert("bg-primary".to_string(), "blue-600".to_string());
    button.insert("bg-primary-hover".to_string(), "blue-700".to_string());
    button.insert("text-primary".to_string(), "white".to_string());
    button.insert("radius".to_string(), "radius-md".to_string());
    button.insert("padding-x".to_string(), "space-4".to_string());
    button.insert("padding-y".to_string(), "space-2".to_string());

    let mut input = BTreeMap::new();
    input.insert("bg".to_string(), "bg-primary".to_string());
    input.insert("border".to_string(), "border-default".to_string());
    input.insert("border-focus".to_string(), "border-focus".to_string());
    input.insert("radius".to_string(), "radius-md".to_string());
    input.insert("padding-x".to_string(), "space-3".to_string());
    input.insert("padding-y".to_string(), "space-2".to_string());

    let mut card = BTreeMap::new();
    card.insert("bg".to_string(), "bg-primary".to_string());
    card.insert("border".to_string(), "border-default".to_string());
    card.insert("radius".to_string(), "radius-lg".to_string());
    card.insert("shadow".to_string(), "shadow-sm".to_string());
    card.insert("padding".to_string(), "space-4".to_string());

    let mut nav = BTreeMap::new();
    nav.insert("bg".to_string(), "bg-secondary".to_string());
    nav.insert("text-active".to_string(), "text-primary".to_string());
    nav.insert("text-inactive".to_string(), "text-secondary".to_string());
    nav.insert("indicator".to_string(), "blue-600".to_string());
    nav.insert("width".to_string(), "240px".to_string());

    ComponentTokens {
        button,
        input,
        card,
        nav,
    }
}

/// WCAG 2.2 AA 对比度检查（简化版）。
///
/// 计算两个颜色的相对亮度比。AA 标准要求普通文本 ≥ 4.5:1，大文本 ≥ 3:1。
#[must_use]
pub fn contrast_ratio(hex_fg: &str, hex_bg: &str) -> f64 {
    let fg_lum = relative_luminance(hex_fg);
    let bg_lum = relative_luminance(hex_bg);
    let (lighter, darker) = if fg_lum > bg_lum {
        (fg_lum, bg_lum)
    } else {
        (bg_lum, fg_lum)
    };
    (lighter + 0.05) / (darker + 0.05)
}

/// 计算颜色的相对亮度（WCAG 2.2 定义）。
fn relative_luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 {
        return 0.0;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f64 / 255.0;

    let r_lin = linearize(r);
    let g_lin = linearize(g);
    let b_lin = linearize(b);

    0.2126 * r_lin + 0.7152 * g_lin + 0.0722 * b_lin
}

fn linearize(channel: f64) -> f64 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn default_tokens_serialize() {
        let tokens = default_tokens();
        let json = serde_json::to_string_pretty(&tokens).unwrap();
        assert!(json.contains("gray-500"));
        assert!(json.contains("text-primary"));
        assert!(json.contains("bg-primary"));
    }

    #[test]
    fn primitives_have_expected_colors() {
        let tokens = default_tokens();
        assert!(tokens.primitive.colors.contains_key("gray-900"));
        assert!(tokens.primitive.colors.contains_key("blue-600"));
        assert!(tokens.primitive.colors.contains_key("white"));
        assert!(tokens.primitive.colors.contains_key("black"));
    }

    #[test]
    fn contrast_ratio_black_on_white() {
        let ratio = contrast_ratio("#000000", "#FFFFFF");
        assert!(
            ratio > 20.0,
            "Black on white should have very high contrast, got {ratio}"
        );
    }

    #[test]
    fn contrast_ratio_same_color() {
        let ratio = contrast_ratio("#808080", "#808080");
        assert!(
            (ratio - 1.0).abs() < 0.01,
            "Same color should have ratio ~1.0, got {ratio}"
        );
    }

    #[test]
    fn component_tokens_have_button() {
        let tokens = default_tokens();
        assert!(tokens.component.button.contains_key("bg-primary"));
        assert!(tokens.component.button.contains_key("radius"));
    }

    #[test]
    fn light_and_dark_differ() {
        let tokens = default_tokens();
        let light_text = &tokens.semantic_light.text_colors["text-primary"];
        let dark_text = &tokens.semantic_dark.text_colors["text-primary"];
        assert_ne!(light_text, dark_text);
    }
}
