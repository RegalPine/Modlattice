//! 模型编辑器骨架（MLT-10-03）。
//!
//! 三视图模式：Tree View + Property View + JSON View。
//! Schema-Aware 编辑与 Validation-Integrated 实时验证。

use serde::{Deserialize, Serialize};

/// 编辑器视图模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditorViewMode {
    /// 树形视图（层级结构展示）。
    Tree,
    /// 属性视图（键值对编辑）。
    Property,
    /// JSON 原始视图。
    Json,
}

/// 编辑器面板布局。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorLayout {
    /// 主视图模式。
    pub primary_view: EditorViewMode,
    /// 是否显示属性面板。
    pub show_property_panel: bool,
    /// 是否显示验证面板。
    pub show_validation_panel: bool,
    /// 是否显示大纲面板。
    pub show_outline: bool,
}

impl EditorLayout {
    /// 默认布局。
    #[must_use]
    pub fn default_layout() -> Self {
        Self {
            primary_view: EditorViewMode::Tree,
            show_property_panel: true,
            show_validation_panel: true,
            show_outline: false,
        }
    }
}

/// 树节点。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNode {
    /// 节点 ID。
    pub id: String,
    /// 显示标签。
    pub label: String,
    /// 节点类型（entity/field/relation 等）。
    pub node_type: String,
    /// 子节点。
    pub children: Vec<TreeNode>,
    /// 是否展开。
    pub expanded: bool,
    /// 是否有验证错误。
    pub has_error: bool,
}

/// 属性条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyEntry {
    /// 属性名。
    pub name: String,
    /// 属性类型。
    pub prop_type: String,
    /// 当前值（JSON）。
    pub value: serde_json::Value,
    /// 是否可编辑。
    pub editable: bool,
    /// 是否已被修改（未保存）。
    pub dirty: bool,
    /// Schema 约束描述。
    pub constraint: Option<String>,
}

/// 验证诊断条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationEntry {
    /// 严重级别。
    pub severity: ValidationSeverity,
    /// 消息。
    pub message: String,
    /// 关联的树节点 ID（如有）。
    pub node_id: Option<String>,
    /// 路径（JSON Pointer）。
    pub path: Option<String>,
}

/// 验证严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ValidationSeverity {
    Error,
    Warning,
    Info,
}

/// 编辑器状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorState {
    /// 模型 ID。
    pub model_id: String,
    /// 模型名称。
    pub model_name: String,
    /// Schema ID（驱动编辑约束）。
    pub schema_id: String,
    /// 是否有未保存修改。
    pub dirty: bool,
    /// 验证诊断列表。
    pub diagnostics: Vec<ValidationEntry>,
    /// 撤销栈深度。
    pub undo_depth: usize,
    /// 重做栈深度。
    pub redo_depth: usize,
}

impl EditorState {
    /// 创建新的编辑器状态。
    #[must_use]
    pub fn new(model_id: String, model_name: String, schema_id: String) -> Self {
        Self {
            model_id,
            model_name,
            schema_id,
            dirty: false,
            diagnostics: vec![],
            undo_depth: 0,
            redo_depth: 0,
        }
    }

    /// 是否有验证错误。
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == ValidationSeverity::Error)
    }

    /// 是否有警告。
    #[must_use]
    pub fn has_warnings(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == ValidationSeverity::Warning)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn default_editor_layout() {
        let layout = EditorLayout::default_layout();
        assert_eq!(layout.primary_view, EditorViewMode::Tree);
        assert!(layout.show_property_panel);
        assert!(layout.show_validation_panel);
    }

    #[test]
    fn editor_state_new_is_clean() {
        let state = EditorState::new("m1".to_string(), "Test".to_string(), "s1".to_string());
        assert!(!state.dirty);
        assert!(!state.has_errors());
        assert!(!state.has_warnings());
        assert_eq!(state.diagnostics.len(), 0);
    }

    #[test]
    fn editor_state_with_errors() {
        let mut state = EditorState::new("m1".to_string(), "Test".to_string(), "s1".to_string());
        state.diagnostics.push(ValidationEntry {
            severity: ValidationSeverity::Error,
            message: "Missing required field".to_string(),
            node_id: Some("node-1".to_string()),
            path: Some("/name".to_string()),
        });
        assert!(state.has_errors());
        assert!(!state.has_warnings());
    }

    #[test]
    fn editor_view_mode_serializes() {
        let mode = EditorViewMode::Property;
        let json = serde_json::to_string(&mode).unwrap();
        assert_eq!(json, "\"property\"");
    }
}
