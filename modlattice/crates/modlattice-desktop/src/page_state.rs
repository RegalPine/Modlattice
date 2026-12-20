//! 10 种页面状态渲染（MLT-10-02 §4）。
//!
//! Loading / Empty / Ready / Editing / Saving / Executing /
//! Success / Failed / ReadOnly / PermissionDenied。

use serde::{Deserialize, Serialize};

/// 页面状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageState {
    /// 加载中。
    Loading,
    /// 空状态（无数据）。
    Empty,
    /// 就绪（数据已加载，可交互）。
    Ready,
    /// 编辑中（表单/编辑器有未保存修改）。
    Editing,
    /// 保存中（正在提交）。
    Saving,
    /// 执行中（能力调用进行中）。
    Executing,
    /// 成功（操作完成）。
    Success,
    /// 失败（操作出错）。
    Failed,
    /// 只读（无编辑权限或模式）。
    ReadOnly,
    /// 权限拒绝。
    PermissionDenied,
}

/// 页面状态渲染描述（供前端消费）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageStateDescriptor {
    /// 状态。
    pub state: PageState,
    /// 显示文本。
    pub label: String,
    /// 图标名称。
    pub icon: String,
    /// 是否显示加载指示器。
    pub show_spinner: bool,
    /// 是否可交互。
    pub interactive: bool,
    /// 状态颜色语义 Token。
    pub color_token: String,
}

/// 获取所有页面状态的渲染描述。
#[must_use]
pub fn all_page_states() -> Vec<PageStateDescriptor> {
    vec![
        PageStateDescriptor {
            state: PageState::Loading,
            label: "Loading...".to_string(),
            icon: "loader".to_string(),
            show_spinner: true,
            interactive: false,
            color_token: "text-secondary".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Empty,
            label: "No data available".to_string(),
            icon: "inbox".to_string(),
            show_spinner: false,
            interactive: false,
            color_token: "text-tertiary".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Ready,
            label: "Ready".to_string(),
            icon: "check".to_string(),
            show_spinner: false,
            interactive: true,
            color_token: "text-primary".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Editing,
            label: "Editing (unsaved changes)".to_string(),
            icon: "edit".to_string(),
            show_spinner: false,
            interactive: true,
            color_token: "status-warning".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Saving,
            label: "Saving...".to_string(),
            icon: "save".to_string(),
            show_spinner: true,
            interactive: false,
            color_token: "text-secondary".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Executing,
            label: "Executing...".to_string(),
            icon: "play".to_string(),
            show_spinner: true,
            interactive: false,
            color_token: "status-info".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Success,
            label: "Operation completed".to_string(),
            icon: "check-circle".to_string(),
            show_spinner: false,
            interactive: true,
            color_token: "status-success".to_string(),
        },
        PageStateDescriptor {
            state: PageState::Failed,
            label: "Operation failed".to_string(),
            icon: "x-circle".to_string(),
            show_spinner: false,
            interactive: true,
            color_token: "status-error".to_string(),
        },
        PageStateDescriptor {
            state: PageState::ReadOnly,
            label: "Read only".to_string(),
            icon: "eye".to_string(),
            show_spinner: false,
            interactive: false,
            color_token: "text-secondary".to_string(),
        },
        PageStateDescriptor {
            state: PageState::PermissionDenied,
            label: "Permission denied".to_string(),
            icon: "lock".to_string(),
            show_spinner: false,
            interactive: false,
            color_token: "status-error".to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn ten_page_states_defined() {
        let states = all_page_states();
        assert_eq!(states.len(), 10);
    }

    #[test]
    fn all_states_have_unique_types() {
        let states = all_page_states();
        let types: Vec<PageState> = states.iter().map(|s| s.state).collect();
        let mut unique = types.clone();
        unique.sort_by_key(|s| format!("{s:?}"));
        unique.dedup();
        assert_eq!(types.len(), unique.len());
    }

    #[test]
    fn loading_has_spinner() {
        let states = all_page_states();
        let loading = states
            .iter()
            .find(|s| s.state == PageState::Loading)
            .unwrap();
        assert!(loading.show_spinner);
        assert!(!loading.interactive);
    }

    #[test]
    fn ready_is_interactive() {
        let states = all_page_states();
        let ready = states.iter().find(|s| s.state == PageState::Ready).unwrap();
        assert!(ready.interactive);
        assert!(!ready.show_spinner);
    }

    #[test]
    fn permission_denied_is_not_interactive() {
        let states = all_page_states();
        let denied = states
            .iter()
            .find(|s| s.state == PageState::PermissionDenied)
            .unwrap();
        assert!(!denied.interactive);
    }
}
