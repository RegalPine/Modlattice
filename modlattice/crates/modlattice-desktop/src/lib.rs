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
//! 本 crate 的默认部分定义设计系统的 Rust 类型与 Token 值，可序列化为 JSON 供
//! 前端框架消费，不依赖任何原生窗口。
//!
//! Tauri 2 原生装配（嵌入式宿主桥接、连接目标、受限 command、主窗口）位于
//! `host`／`commands` 模块与 `main.rs`，全部由 `desktop` feature 门控：默认构建
//! 不拉取 Tauri 树，使无图形／无前端产物环境仍能运行核心门禁（B11 §8）。开启
//! `desktop` 且备齐前端产物后，`run` 创建主窗口、注册原生命令，并在退出时回收
//! 本地宿主。

pub mod agent_panel;
pub mod design_tokens;
pub mod model_editor;
pub mod navigation;
pub mod page_state;
pub mod page_type;

#[cfg(feature = "desktop")]
pub mod commands;
#[cfg(feature = "desktop")]
pub mod host;
#[cfg(feature = "desktop")]
pub mod smoke;

/// 启动 Tauri 应用：托管嵌入式宿主、注册受限原生命令并运行主窗口。
///
/// 仅 `desktop` feature 开启时可用。
///
/// 应用退出（[`tauri::RunEvent::Exit`]）时回收本地宿主：停止受理、关闭 listener
/// 并中止派发循环（B11 实施 2「退出时关闭 listener、停止受理和回收任务」）。
///
/// 带 [`smoke::FLAG`] 启动时额外起一条观测线程跑真窗口 smoke 链（MLT-ADR-031）：
/// 事件循环仍须在主线程跑，故不能把这套装配搬进 `#[test]`。
#[cfg(feature = "desktop")]
pub fn run() {
    use tauri::Manager as _;

    let observing = smoke::requested();
    let mut builder = tauri::Builder::default()
        .manage(std::sync::Arc::new(host::DesktopHost::new()))
        .invoke_handler(tauri::generate_handler![
            commands::start_local_host,
            commands::shutdown_local_host,
            commands::host_status,
            commands::set_remote_server,
            commands::clear_remote_server,
            commands::connection_target,
            commands::store_token,
            commands::get_token,
            commands::delete_token
        ]);
    if observing {
        builder = builder.setup(|app| {
            smoke::observe(app.handle().clone());
            Ok(())
        });
    }

    let app = builder
        .build(tauri::generate_context!())
        .expect("构建 Modlattice Desktop 失败");

    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            let host = handle.state::<std::sync::Arc<host::DesktopHost>>();
            // 回收失败不能静默：退出阶段仍有资源未释放，需可见。
            if let Err(e) = host.shutdown_if_running() {
                eprintln!("desktop: 退出时回收本地宿主失败: {e}");
            }
        }
    });
}
