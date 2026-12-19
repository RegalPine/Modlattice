//! sync → async 桥接层（ADR-016 允许的协议边界例外）。
//!
//! 核心 9 crate 一律同步端口（`fn` + `Send + Sync`），MCP 协议边界是 async 的。
//! 本模块提供 [`run_sync`] 将同步领域调用桥接到 async 上下文，内部使用
//! `tokio::task::spawn_blocking` 避免阻塞 async 运行时线程。
//!
//! 性能备注（ADR-016 Consequences 补充项）：P0 阶段为单用户本地场景，
//! 默认线程池配置足够。高并发调优属 CONS-012 范围。

/// 在 tokio 阻塞线程池中执行同步闭包，返回 async 可.await 的 Future。
///
/// 用途：MCP Gateway 收到 async 的 `tools/call` 请求后，经此桥接调用同步的
/// [`CapabilityExecutor`](modlattice_capability::CapabilityExecutorService)。
///
/// # Errors
///
/// 闭包返回 `Err(e)` 时透传；`spawn_blocking` 自身 panic/取消时返回 `JoinError`。
pub async fn run_sync<F, R>(f: F) -> Result<R, tokio::task::JoinError>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    tokio::task::spawn_blocking(f).await
}

/// 在 tokio 阻塞线程池中执行同步闭包的 fallible 版本。
///
/// 与 [`run_sync`] 的区别：闭包本身可返回 `Result`，本函数将其展平。
pub async fn run_sync_fallible<F, R, E>(f: F) -> Result<R, BridgeError<E>>
where
    F: FnOnce() -> Result<R, E> + Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
{
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(BridgeError::Domain(e)),
        Err(join_error) => Err(BridgeError::Join(join_error)),
    }
}

/// 桥接层错误：区分领域错误与线程池异常。
#[derive(Debug)]
pub enum BridgeError<E> {
    /// 领域层返回的错误（预期路径）。
    Domain(E),
    /// `spawn_blocking` 线程池异常（panic / 取消，非预期路径）。
    Join(tokio::task::JoinError),
}

impl<E: std::fmt::Display> std::fmt::Display for BridgeError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BridgeError::Domain(e) => write!(f, "领域错误: {e}"),
            BridgeError::Join(e) => write!(f, "桥接异常: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[tokio::test]
    async fn run_sync_returns_value() {
        let result = run_sync(|| 42).await.unwrap();
        assert_eq!(result, 42);
    }

    #[tokio::test]
    async fn run_sync_fallible_ok() {
        let result = run_sync_fallible(|| Ok::<i32, String>(42)).await;
        assert_eq!(result.unwrap(), 42);
    }

    #[tokio::test]
    async fn run_sync_fallible_domain_error() {
        let result = run_sync_fallible(|| Err::<i32, _>("domain error".to_string())).await;
        match result {
            Err(BridgeError::Domain(msg)) => assert_eq!(msg, "domain error"),
            other => panic!("预期 Domain 错误，得到 {other:?}"),
        }
    }

    #[tokio::test]
    async fn run_sync_preserves_send_sync_boundary() {
        // 验证桥接不要求闭包捕获非 Send 状态
        let value = String::from("hello");
        let result = run_sync(move || value.len()).await.unwrap();
        assert_eq!(result, 5);
    }
}
