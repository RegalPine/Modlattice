//! # modlattice-desktop
//!
//! Desktop 工作台骨架（MLT-10-01~05）。
//!
//! ## 职责
//!
//! - 设计 Token 体系：Primitive → Semantic → Component 三层（MLT-10-05 §4）。
//! - 10 个一级导航框架（MLT-10-01 §3）。
//! - 9 种页面类型骨架（MLT-10-02 §3）。
//! - 10 种页面状态渲染（MLT-10-02 §4）。
//! - WCAG 2.2 AA 基础约束（MLT-10-05 §8）。
//!
//! ## 实现说明
//!
//! 本 crate 定义设计系统的 Rust 类型与 Token 值，可序列化为 JSON 供前端框架消费。
//! 实际的 Tauri + WebView 集成需在前端工程（TypeScript/CSS）中完成。

pub mod design_tokens;
pub mod model_editor;
pub mod agent_panel;
pub mod navigation;
pub mod page_state;
pub mod page_type;
