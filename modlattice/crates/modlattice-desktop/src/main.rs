//! Modlattice Desktop 原生入口（B11 §2）。
//!
//! 仅在 `desktop` feature 开启时作为二进制编译（见 `Cargo.toml` 的
//! `required-features`）。创建主窗口、托管嵌入式宿主状态并注册受限的原生命令。
//! 前端（与 Web 工作台共享）经 `invoke` 启停本地宿主并管理凭据，业务调用走 REST。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    modlattice_desktop::run();
}
