//! Desktop 侧嵌入式宿主桥接（B11 §2）。
//!
//! 仅在 `desktop` feature 开启时编译。用一个进程内句柄管理受控 Local 宿主的
//! 生命周期：`start` 启动宿主并返回其 base_url 供 WebView 连接；`shutdown` 优雅
//! 停止（停受理、关 listener、回收派发任务）。同一时刻至多一个运行中的宿主。
//!
//! 同时承载**连接目标**（B11 实施 2「支持连接远端 Server」）：前端要么连本进程
//! 启动的 Local 宿主，要么连一个远端 Server base_url。原生侧只保存远端地址，
//! 真正的业务调用仍由前端 REST 客户端发出；远端所需的用户 Token 由 OS 安全存储
//! 保管（见 `commands`），不落 localStorage／日志。

use std::sync::Mutex;

use modlattice_local::assembly::LocalAssemblyConfig;
use modlattice_local::host::LocalHost;
use serde::Serialize;

/// 当前连接目标（供前端选择 REST 客户端的 base_url）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ConnectionTarget {
    /// 本进程启动的 Local 宿主。
    Local {
        /// 宿主 base_url，例如 `http://127.0.0.1:54321`。
        base_url: String,
    },
    /// 远端 Server。
    Remote {
        /// 远端 base_url，例如 `https://modlattice.example.com`。
        base_url: String,
    },
}

/// 宿主运行状态（供前端只读展示，不泄露内部结构）。
#[derive(Debug, Clone, Serialize)]
pub struct HostStatus {
    /// 是否正在运行。
    pub running: bool,
    /// 运行中的基 URL，例如 `http://127.0.0.1:54321`。
    pub base_url: Option<String>,
}

/// Desktop 管理的嵌入式 Local 宿主与远端连接目标。
pub struct DesktopHost {
    inner: Mutex<Option<LocalHost>>,
    remote: Mutex<Option<String>>,
}

impl DesktopHost {
    /// 创建未启动的宿主管理器。
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
            remote: Mutex::new(None),
        }
    }

    /// 启动嵌入式宿主，返回前端连接用的 base_url。
    ///
    /// 端口交由 OS 分配（`rest_port = 0`），避免与已占用的 3847 冲突；真实地址
    /// 经返回值暴露给 WebView。
    ///
    /// # Errors
    ///
    /// 已有宿主在运行、锁中毒或装配／绑定失败时返回错误说明。
    pub fn start(&self) -> Result<String, String> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| "宿主状态锁中毒，无法启动".to_string())?;
        if guard.is_some() {
            return Err("本地宿主已在运行，请先停止".to_string());
        }
        let config = LocalAssemblyConfig {
            data_dir: default_data_dir(),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        };
        let host = LocalHost::start(&config).map_err(|e| e.to_string())?;
        let url = host.base_url();
        *guard = Some(host);
        Ok(url)
    }

    /// 优雅停止当前宿主。
    ///
    /// # Errors
    ///
    /// 无运行中的宿主或停止异常时返回错误说明。
    pub fn shutdown(&self) -> Result<(), String> {
        let host = self
            .inner
            .lock()
            .map_err(|_| "宿主状态锁中毒，无法停止".to_string())?
            .take()
            .ok_or_else(|| NO_RUNNING_HOST.to_string())?;
        host.shutdown().map_err(|e| e.to_string())
    }

    /// 读取当前状态（不改变生命周期）。
    ///
    /// # Errors
    ///
    /// 锁中毒时返回错误说明。
    pub fn status(&self) -> Result<HostStatus, String> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| "宿主状态锁中毒，无法读取状态".to_string())?;
        Ok(match guard.as_ref() {
            Some(host) => HostStatus {
                running: true,
                base_url: Some(host.base_url()),
            },
            None => HostStatus {
                running: false,
                base_url: None,
            },
        })
    }

    /// 退出时回收：没有运行中的宿主视为成功（幂等），供应用退出钩子调用。
    ///
    /// # Errors
    ///
    /// 锁中毒或停止异常时返回错误说明。
    pub fn shutdown_if_running(&self) -> Result<(), String> {
        match self.shutdown() {
            Ok(()) => Ok(()),
            Err(msg) if msg == NO_RUNNING_HOST => Ok(()),
            Err(msg) => Err(msg),
        }
    }

    /// 登记远端 Server base_url，返回生效的连接目标。
    ///
    /// 本地宿主运行中时拒绝：同一时刻只有一个连接目标，避免前端连错端点。
    ///
    /// # Errors
    ///
    /// URL 形态非法、本地宿主在运行或锁中毒时返回错误说明。
    pub fn set_remote(&self, base_url: &str) -> Result<ConnectionTarget, String> {
        let normalized = validate_remote_base_url(base_url)?;
        if self
            .inner
            .lock()
            .map_err(|_| "宿主状态锁中毒，无法登记远端".to_string())?
            .is_some()
        {
            return Err("本地宿主正在运行，请先停止再切换到远端 Server".to_string());
        }
        let mut guard = self
            .remote
            .lock()
            .map_err(|_| "远端目标锁中毒，无法登记远端".to_string())?;
        *guard = Some(normalized.clone());
        Ok(ConnectionTarget::Remote {
            base_url: normalized,
        })
    }

    /// 清除远端 Server 目标。
    ///
    /// # Errors
    ///
    /// 锁中毒时返回错误说明。
    pub fn clear_remote(&self) -> Result<(), String> {
        let mut guard = self
            .remote
            .lock()
            .map_err(|_| "远端目标锁中毒，无法清除远端".to_string())?;
        *guard = None;
        Ok(())
    }

    /// 当前连接目标：本地宿主运行中优先，否则为已登记的远端；都没有则 `None`。
    ///
    /// # Errors
    ///
    /// 锁中毒时返回错误说明。
    pub fn target(&self) -> Result<Option<ConnectionTarget>, String> {
        if let Some(host) = self
            .inner
            .lock()
            .map_err(|_| "宿主状态锁中毒，无法读取连接目标".to_string())?
            .as_ref()
        {
            return Ok(Some(ConnectionTarget::Local {
                base_url: host.base_url(),
            }));
        }
        let remote = self
            .remote
            .lock()
            .map_err(|_| "远端目标锁中毒，无法读取连接目标".to_string())?
            .clone();
        Ok(remote.map(|base_url| ConnectionTarget::Remote { base_url }))
    }
}

/// 「当前没有运行中的本地宿主」错误文本（退出回收据此判幂等）。
const NO_RUNNING_HOST: &str = "当前没有运行中的本地宿主";

/// 校验并规范化远端 base_url：只接受 `http`／`https`，且必须带非空 host。
///
/// 这是最小形态校验（不引入 URL 解析依赖）；可达性与鉴权由前端 REST 调用真实暴露。
fn validate_remote_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| "远端地址必须以 http:// 或 https:// 开头".to_string())?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.starts_with(':') {
        return Err("远端地址缺少主机名".to_string());
    }
    Ok(trimmed.trim_end_matches('/').to_string())
}

impl Default for DesktopHost {
    fn default() -> Self {
        Self::new()
    }
}

/// 本地数据目录：优先 `MODLATTICE_DATA_DIR`，否则当前目录下 `.modlattice`。
fn default_data_dir() -> std::path::PathBuf {
    std::env::var_os("MODLATTICE_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from(".modlattice"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn remote_url_must_be_http_or_https_with_host() {
        assert_eq!(
            validate_remote_base_url(" https://example.com/ ").unwrap(),
            "https://example.com"
        );
        assert_eq!(
            validate_remote_base_url("http://10.0.0.5:3847").unwrap(),
            "http://10.0.0.5:3847"
        );
        assert!(validate_remote_base_url("ftp://example.com").is_err());
        assert!(validate_remote_base_url("example.com").is_err());
        assert!(validate_remote_base_url("http:///path").is_err());
        assert!(validate_remote_base_url("http://:3847").is_err());
    }

    #[test]
    fn target_follows_remote_registration_and_clear() {
        let host = DesktopHost::new();
        assert_eq!(host.target().unwrap(), None);

        let target = host.set_remote("https://remote.example.com").unwrap();
        assert_eq!(
            target,
            ConnectionTarget::Remote {
                base_url: "https://remote.example.com".to_string()
            }
        );
        assert_eq!(host.target().unwrap(), Some(target));

        host.clear_remote().unwrap();
        assert_eq!(host.target().unwrap(), None);
    }

    #[test]
    fn invalid_remote_url_does_not_overwrite_existing_target() {
        let host = DesktopHost::new();
        host.set_remote("https://good.example.com").unwrap();
        assert!(host.set_remote("not-a-url").is_err());
        assert_eq!(
            host.target().unwrap(),
            Some(ConnectionTarget::Remote {
                base_url: "https://good.example.com".to_string()
            })
        );
    }

    #[test]
    fn shutdown_if_running_is_idempotent_without_host() {
        let host = DesktopHost::new();
        // 无宿主时退出回收不应报错（退出钩子每次都会调用）。
        host.shutdown_if_running().unwrap();
    }
}
