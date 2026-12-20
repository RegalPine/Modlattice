//! 一级导航框架（MLT-10-01 §3）。
//!
//! 10 个一级导航项：Home / Projects / Requirements / Models / Prototypes /
//! Engineering / Verification / Agents / Governance / Settings。

use serde::{Deserialize, Serialize};

/// 导航项。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationItem {
    /// 唯一标识。
    pub id: NavigationId,
    /// 显示名称。
    pub label: String,
    /// 图标名称（供前端图标库映射）。
    pub icon: String,
    /// 路由路径。
    pub path: String,
    /// 是否为默认首页。
    pub is_home: bool,
    /// 子导航项。
    pub children: Vec<NavigationItem>,
}

/// 导航标识符。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavigationId {
    Home,
    Projects,
    Requirements,
    Models,
    Prototypes,
    Engineering,
    Verification,
    Agents,
    Governance,
    Settings,
}

/// 构建完整的一级导航结构。
#[must_use]
pub fn build_navigation() -> Vec<NavigationItem> {
    vec![
        NavigationItem {
            id: NavigationId::Home,
            label: "Home".to_string(),
            icon: "home".to_string(),
            path: "/".to_string(),
            is_home: true,
            children: vec![],
        },
        NavigationItem {
            id: NavigationId::Projects,
            label: "Projects".to_string(),
            icon: "folder".to_string(),
            path: "/projects".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Project List", "list", "/projects"),
                nav_leaf("Create Project", "plus", "/projects/new"),
            ],
        },
        NavigationItem {
            id: NavigationId::Requirements,
            label: "Requirements".to_string(),
            icon: "clipboard".to_string(),
            path: "/requirements".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Requirement List", "list", "/requirements"),
                nav_leaf("Analysis", "search", "/requirements/analysis"),
            ],
        },
        NavigationItem {
            id: NavigationId::Models,
            label: "Models".to_string(),
            icon: "box".to_string(),
            path: "/models".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Model List", "list", "/models"),
                nav_leaf("Schema Catalog", "database", "/models/schemas"),
            ],
        },
        NavigationItem {
            id: NavigationId::Prototypes,
            label: "Prototypes".to_string(),
            icon: "layers".to_string(),
            path: "/prototypes".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Prototype Registry", "list", "/prototypes"),
                nav_leaf("Compare", "git-compare", "/prototypes/compare"),
            ],
        },
        NavigationItem {
            id: NavigationId::Engineering,
            label: "Engineering".to_string(),
            icon: "code".to_string(),
            path: "/engineering".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Generation Plan", "file-text", "/engineering/plan"),
                nav_leaf("Generation History", "clock", "/engineering/history"),
            ],
        },
        NavigationItem {
            id: NavigationId::Verification,
            label: "Verification".to_string(),
            icon: "check-circle".to_string(),
            path: "/verification".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Verification Runs", "list", "/verification"),
                nav_leaf("Reports", "file", "/verification/reports"),
            ],
        },
        NavigationItem {
            id: NavigationId::Agents,
            label: "Agents".to_string(),
            icon: "bot".to_string(),
            path: "/agents".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Agent Panel", "message-square", "/agents/panel"),
                nav_leaf("Execution Monitor", "activity", "/agents/monitor"),
            ],
        },
        NavigationItem {
            id: NavigationId::Governance,
            label: "Governance".to_string(),
            icon: "shield".to_string(),
            path: "/governance".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("Audit Log", "file-text", "/governance/audit"),
                nav_leaf("Traceability", "git-branch", "/governance/traceability"),
            ],
        },
        NavigationItem {
            id: NavigationId::Settings,
            label: "Settings".to_string(),
            icon: "settings".to_string(),
            path: "/settings".to_string(),
            is_home: false,
            children: vec![
                nav_leaf("General", "sliders", "/settings/general"),
                nav_leaf("Security", "lock", "/settings/security"),
            ],
        },
    ]
}

fn nav_leaf(label: &str, icon: &str, path: &str) -> NavigationItem {
    NavigationItem {
        id: NavigationId::Home, // 叶子节点复用标识（前端按 path 区分）。
        label: label.to_string(),
        icon: icon.to_string(),
        path: path.to_string(),
        is_home: false,
        children: vec![],
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn navigation_has_ten_top_level_items() {
        let nav = build_navigation();
        assert_eq!(nav.len(), 10);
    }

    #[test]
    fn home_is_first_and_is_home() {
        let nav = build_navigation();
        assert_eq!(nav[0].id, NavigationId::Home);
        assert!(nav[0].is_home);
    }

    #[test]
    fn all_items_have_paths() {
        let nav = build_navigation();
        for item in &nav {
            assert!(
                !item.path.is_empty(),
                "Nav item '{}' has empty path",
                item.label
            );
            for child in &item.children {
                assert!(
                    !child.path.is_empty(),
                    "Child '{}' has empty path",
                    child.label
                );
            }
        }
    }

    #[test]
    fn all_items_have_icons() {
        let nav = build_navigation();
        for item in &nav {
            assert!(
                !item.icon.is_empty(),
                "Nav item '{}' has empty icon",
                item.label
            );
        }
    }

    #[test]
    fn navigation_serializes() {
        let nav = build_navigation();
        let json = serde_json::to_string(&nav).unwrap();
        assert!(json.contains("Home"));
        assert!(json.contains("Projects"));
        assert!(json.contains("Settings"));
    }
}
