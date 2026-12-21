//! Tauri command 层（B11 §2）。
//!
//! 仅在 `desktop` feature 开启时编译。暴露的原生能力严格受限：管理本地嵌入式
//! 宿主（启动／停止／状态）、连接目标（本地／远端 Server）与 OS 安全存储里的用户
//! Token（存／读／删）。**不暴露任意 shell／文件／SQL**——平台业务调用一律由前端
//! 经 REST 客户端走宿主，不在原生侧复制业务逻辑（架构纪律：Desktop 不直接持有
//! 业务数据库）。

use std::sync::Arc;

use modlattice_local::credential_store::{CredentialError, CredentialStore, KeyringStore};
use tauri::State;

use crate::host::{ConnectionTarget, DesktopHost, HostStatus};

/// 启动受控本地宿主，返回前端连接用的 base_url。
///
/// 装配含 SQLite 打开与端口绑定（阻塞），放进阻塞池执行，避免冻结 WebView 主线程。
#[tauri::command]
pub async fn start_local_host(host: State<'_, Arc<DesktopHost>>) -> Result<String, String> {
    let host = Arc::clone(&host);
    tauri::async_runtime::spawn_blocking(move || host.start())
        .await
        .map_err(|e| format!("宿主启动任务异常: {e}"))?
}

/// 停止当前本地宿主。
#[tauri::command]
pub async fn shutdown_local_host(host: State<'_, Arc<DesktopHost>>) -> Result<(), String> {
    let host = Arc::clone(&host);
    tauri::async_runtime::spawn_blocking(move || host.shutdown())
        .await
        .map_err(|e| format!("宿主停止任务异常: {e}"))?
}

/// 查询宿主运行状态。
#[tauri::command]
pub fn host_status(host: State<'_, Arc<DesktopHost>>) -> Result<HostStatus, String> {
    host.status()
}

/// 登记远端 Server，返回生效的连接目标。
#[tauri::command]
pub fn set_remote_server(
    host: State<'_, Arc<DesktopHost>>,
    base_url: String,
) -> Result<ConnectionTarget, String> {
    host.set_remote(&base_url)
}

/// 清除远端 Server 目标。
#[tauri::command]
pub fn clear_remote_server(host: State<'_, Arc<DesktopHost>>) -> Result<(), String> {
    host.clear_remote()
}

/// 读取当前连接目标（本地宿主优先，其次已登记远端，都没有则 `None`）。
#[tauri::command]
pub fn connection_target(
    host: State<'_, Arc<DesktopHost>>,
) -> Result<Option<ConnectionTarget>, String> {
    host.target()
}

/// 把用户 Token 写入 OS 安全存储（原始秘密不落 localStorage／日志）。
#[tauri::command]
pub fn store_token(service: String, account: String, secret: String) -> Result<(), String> {
    KeyringStore::new()
        .set_token(&service, &account, &secret)
        .map_err(|e| e.to_string())
}

/// 从 OS 安全存储读取用户 Token；未命中回 `None`（不冒充空串）。
#[tauri::command]
pub fn get_token(service: String, account: String) -> Result<Option<String>, String> {
    match KeyringStore::new().get_token(&service, &account) {
        Ok(secret) => Ok(Some(secret)),
        Err(CredentialError::NotFound) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// 撤销并删除 OS 安全存储中的用户 Token。
#[tauri::command]
pub fn delete_token(service: String, account: String) -> Result<(), String> {
    match KeyringStore::new().delete_token(&service, &account) {
        Ok(()) | Err(CredentialError::NotFound) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
