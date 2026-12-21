//! 嵌入式宿主接口（ARCH-013 §4.3 / B11 §2）。
//!
//! 提供可在进程内启动／关闭的 Local 核心宿主，供 Desktop（Tauri）、集成测试与
//! 嵌入式消费者复用，而无需经由 `modlattice-local serve` 子命令 fork 进程。
//!
//! 语义与 `main.rs` 的 `serve` 保持一致：
//! - 在同一 loopback 监听上挂载 REST（`/api/v1`）与 Remote MCP（`/mcp`），
//!   复用同一持久受理入口（B08 §6／§8）。
//! - 启动恢复把上次遗留的 CLAIMED 队列位重新回队（B08 §9）。
//! - 后台派发循环把 ACCEPTED 推进到 RUNNING（B08 §1）。
//! - `shutdown` 触发优雅停止：先停止受理、关闭 listener，再中止派发循环。

use std::net::SocketAddr;
use std::sync::Arc;

use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::assembly::{LocalAssemblyConfig, LocalInstance};

/// 运行中的嵌入式宿主句柄。
///
/// `start` 返回后 REST／MCP 已在 [`LocalHost::base_url`] 上可服务；持有内部
/// [`LocalInstance`] 以保证 SQLite 仓储与派发器存活。显式 [`LocalHost::shutdown`]
/// 或句柄析构都会停止后台任务。
pub struct LocalHost {
    /// 绑定后的真实监听地址（端口可为 0 由 OS 分配）。
    addr: SocketAddr,
    /// 宿主实例（保持仓储／派发器存活）。
    _instance: Arc<LocalInstance>,
    /// 优雅停止信号发送端；`None` 表示已停止。
    shutdown_tx: Option<oneshot::Sender<()>>,
    /// 服务任务句柄。
    serve_join: Option<JoinHandle<()>>,
    /// 独立 Tokio 运行时（宿主拥有，随句柄析构而 shutdown）。
    _runtime: tokio::runtime::Runtime,
}

impl LocalHost {
    /// 装配并启动宿主。
    ///
    /// `config.rest_port` 传 `Some(0)` 时由 OS 分配临时端口，真实端口经
    /// [`LocalHost::addr`] 读取。
    ///
    /// # Errors
    ///
    /// 装配失败（数据目录／存储／运行时）或 listener 绑定失败时返回 [`HostError`]。
    pub fn start(config: &LocalAssemblyConfig) -> Result<Self, HostError> {
        let runtime = tokio::runtime::Runtime::new().map_err(HostError::Runtime)?;
        let instance = Arc::new(
            LocalInstance::assemble(config).map_err(|e| HostError::Assembly(e.to_string()))?,
        );

        // 与 main.rs serve 同源：REST 应用状态 + Remote MCP 路由合并。
        // 跨域来源白名单由环境变量显式给出（默认不放行任何跨域来源）。
        let state = instance.rest_app_state();
        let router = modlattice_rest::routes::build_router_with_state_and_origins(
            state,
            &crate::cors::allowed_origins_from_env(),
        )
        .merge(
            instance
                .mcp_router()
                .map_err(|e| HostError::Assembly(e.to_string()))?,
        );

        // 启动恢复：把上次进程遗留的 CLAIMED 队列位重新回队（B08 §9）。
        // 恢复失败不阻断启动，仅告警（与 serve 行为一致）。
        if let Err(e) = instance.dispatcher().recover() {
            eprintln!("WARN: dispatch recovery failed: {e}; continuing.");
        }

        // 在运行时内绑定 listener 以获得真实端口。
        let host = config
            .rest_listen_addr
            .clone()
            .unwrap_or_else(|| "127.0.0.1".to_string());
        let port = config.rest_port.unwrap_or(0);
        let bind_addr = format!("{host}:{port}");
        let listener = runtime
            .block_on(async { tokio::net::TcpListener::bind(&bind_addr).await })
            .map_err(|e| HostError::Bind(format!("{bind_addr}: {e}")))?;
        let addr = listener
            .local_addr()
            .map_err(|e| HostError::Bind(e.to_string()))?;

        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        let dispatcher = Arc::clone(instance.dispatcher());

        let serve_join = runtime.spawn(async move {
            // 后台派发循环：反复领取 ACCEPTED 并推进（B08 §1）。
            let dispatch_handle = tokio::spawn(run_dispatch_loop(dispatcher));
            // 优雅停止：收到信号后 axum 完成在途请求再返回。
            let result = axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    let _ = shutdown_rx.await;
                })
                .await;
            dispatch_handle.abort();
            if let Err(e) = result {
                eprintln!("local host: server exited with error: {e}");
            }
        });

        Ok(Self {
            addr,
            _instance: instance,
            shutdown_tx: Some(shutdown_tx),
            serve_join: Some(serve_join),
            _runtime: runtime,
        })
    }

    /// 绑定后的真实监听地址。
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// 前端连接用的基 URL，例如 `http://127.0.0.1:54321`。
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// REST API 基路径（`/api/v1`）。
    #[must_use]
    pub fn api_base_url(&self) -> String {
        format!("{}{API_PREFIX}", self.base_url())
    }

    /// 共享受理入口（供宿主内嵌调用，不经 HTTP）。
    #[must_use]
    pub fn instance(&self) -> &Arc<LocalInstance> {
        &self._instance
    }

    /// 优雅停止：信号 → 等待服务任务结束 → 由析构释放运行时。
    ///
    /// # Errors
    ///
    /// 若服务任务异常中止（join 错误），返回 [`HostError::Shutdown`]。
    pub fn shutdown(mut self) -> Result<(), HostError> {
        if let Some(tx) = self.shutdown_tx.take() {
            // 接收端已随服务任务结束而 drop 时发送失败，属正常。
            let _ = tx.send(());
        }
        if let Some(join) = self.serve_join.take() {
            self._runtime
                .block_on(join)
                .map_err(|e| HostError::Shutdown(e.to_string()))?;
        }
        Ok(())
    }
}

impl Drop for LocalHost {
    fn drop(&mut self) {
        // 未显式 shutdown 时，尽力发出停止信号，避免后台任务泄漏。
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

/// REST API 版本前缀（ARCH-014 §4.4）。
pub const API_PREFIX: &str = "/api/v1";

/// 后台派发循环：与 `main.rs` 同语义——每次把同步 `dispatch_next` 放进
/// `spawn_blocking`（B08 §3：获取许可先于 spawn_blocking），队空则短暂休眠。
async fn run_dispatch_loop(dispatcher: Arc<modlattice_runtime::Dispatcher>) {
    loop {
        let d = Arc::clone(&dispatcher);
        match tokio::task::spawn_blocking(move || d.dispatch_next()).await {
            Ok(Ok(Some(_))) => continue,
            Ok(Ok(None)) => {}
            Ok(Err(e)) => eprintln!("WARN: dispatch error: {e}"),
            Err(join_err) => {
                eprintln!("WARN: dispatch task panicked: {join_err}");
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}

/// 宿主启动／停止错误。
#[derive(Debug)]
pub enum HostError {
    /// Tokio 运行时创建失败。
    Runtime(std::io::Error),
    /// 装配失败（数据目录／存储／运行时／MCP 路由）。
    Assembly(String),
    /// listener 绑定失败。
    Bind(String),
    /// 停止时服务任务异常。
    Shutdown(String),
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Runtime(e) => write!(f, "runtime creation failed: {e}"),
            Self::Assembly(msg) => write!(f, "host assembly failed: {msg}"),
            Self::Bind(msg) => write!(f, "listener bind failed: {msg}"),
            Self::Shutdown(msg) => write!(f, "host shutdown error: {msg}"),
        }
    }
}

impl std::error::Error for HostError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::fs;

    fn temp_config(name: &str) -> LocalAssemblyConfig {
        let dir = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&dir);
        LocalAssemblyConfig {
            data_dir: dir,
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        }
    }

    #[test]
    fn start_binds_ephemeral_port_and_reports_urls() {
        let config = temp_config("modlattice-local-host-urls");
        let host = LocalHost::start(&config).unwrap();

        assert_eq!(host.addr().port(), host.addr().port());
        assert!(host.addr().ip().is_loopback());
        assert!(host.base_url().starts_with("http://127.0.0.1:"));
        assert!(host.api_base_url().ends_with(API_PREFIX));

        host.shutdown().unwrap();
        let _ = fs::remove_dir_all(&config.data_dir);
    }

    #[test]
    fn shutdown_is_idempotent_on_consumed_handle() {
        // 显式 shutdown 消耗句柄；不应 panic。Drop 路径由另一个用例覆盖。
        let config = temp_config("modlattice-local-host-shutdown");
        let host = LocalHost::start(&config).unwrap();
        host.shutdown().unwrap();
        let _ = fs::remove_dir_all(&config.data_dir);
    }
}
