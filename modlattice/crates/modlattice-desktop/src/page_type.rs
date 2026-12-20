//! 9 种页面类型骨架（MLT-10-02 §3）。
//!
//! Overview / List / Detail / Editor / Review / Execution / Monitor / Comparison / Settings。

use serde::{Deserialize, Serialize};

/// 页面类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageType {
    /// 概览页（Dashboard 风格）。
    Overview,
    /// 列表页（表格/卡片列表）。
    List,
    /// 详情页（单资源详情展示）。
    Detail,
    /// 编辑页（表单/编辑器）。
    Editor,
    /// 审查页（Review/Diff 视图）。
    Review,
    /// 执行页（能力调用与进度）。
    Execution,
    /// 监控页（实时状态面板）。
    Monitor,
    /// 对比页（多资源比较）。
    Comparison,
    /// 设置页（配置表单）。
    Settings,
}

/// 页面定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageDefinition {
    /// 页面类型。
    pub page_type: PageType,
    /// 页面标题。
    pub title: String,
    /// 路由路径。
    pub path: String,
    /// 描述。
    pub description: String,
}

/// 构建所有页面类型骨架。
#[must_use]
pub fn all_page_types() -> Vec<PageDefinition> {
    vec![
        PageDefinition {
            page_type: PageType::Overview,
            title: "Overview".to_string(),
            path: "/".to_string(),
            description: "Dashboard with project summary, recent activity, and quick actions."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::List,
            title: "List".to_string(),
            path: "/list".to_string(),
            description: "Paginated table/card list with filtering, sorting, and search."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Detail,
            title: "Detail".to_string(),
            path: "/detail".to_string(),
            description: "Single resource detail view with metadata, relationships, and actions."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Editor,
            title: "Editor".to_string(),
            path: "/editor".to_string(),
            description: "Model editor with Tree View + Property View + JSON View."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Review,
            title: "Review".to_string(),
            path: "/review".to_string(),
            description: "Side-by-side diff view for model/schema review and approval."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Execution,
            title: "Execution".to_string(),
            path: "/execution".to_string(),
            description: "Capability execution with input form, progress, and result display."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Monitor,
            title: "Monitor".to_string(),
            path: "/monitor".to_string(),
            description: "Real-time execution status monitoring (11-state machine visualization)."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Comparison,
            title: "Comparison".to_string(),
            path: "/comparison".to_string(),
            description: "Multi-resource comparison view (models, prototypes, schemas)."
                .to_string(),
        },
        PageDefinition {
            page_type: PageType::Settings,
            title: "Settings".to_string(),
            path: "/settings".to_string(),
            description: "Application configuration and user preferences."
                .to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn nine_page_types_defined() {
        let pages = all_page_types();
        assert_eq!(pages.len(), 9);
    }

    #[test]
    fn all_page_types_have_unique_types() {
        let pages = all_page_types();
        let types: Vec<PageType> = pages.iter().map(|p| p.page_type).collect();
        let mut unique = types.clone();
        unique.sort_by_key(|t| format!("{t:?}"));
        unique.dedup();
        assert_eq!(types.len(), unique.len());
    }

    #[test]
    fn all_pages_have_paths() {
        let pages = all_page_types();
        for page in &pages {
            assert!(!page.path.is_empty());
            assert!(!page.title.is_empty());
            assert!(!page.description.is_empty());
        }
    }
}
