//! 引擎预算档位与并发许可（MLT-FV-005 §9.1）。
//!
//! 档位取值**显式覆盖** `ResourceLimits::default()` 的 300s/1MiB（计划 C4）：轻档 `LIGHT=15s`、
//! 标准档 `STANDARD=120s`。并发许可上界 `cap≤2`，超额**快速 BLOCKED 不排队**（同步 120s 子进程
//! 不得占满 worker 线程，见计划 R8；异步化留 FVP5）。许可用 `Mutex` 计数 + `Drop` 归还，不新造
//! dispatcher。

use std::sync::{Arc, Mutex, MutexGuard};

use modlattice_formal_engine::process_port::ResourceBudget;

/// 单次引擎调用的资源预算档位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineBudget {
    /// 墙钟超时（毫秒）。
    pub timeout_ms: u64,
    /// stdout 保留前缀字节上界。
    pub max_stdout_bytes: u64,
    /// stderr 保留前缀字节上界。
    pub max_stderr_bytes: u64,
}

impl EngineBudget {
    /// 轻档：15s（快速可满足性 / 版本探测类）。
    pub const LIGHT: EngineBudget = EngineBudget {
        timeout_ms: 15_000,
        max_stdout_bytes: 64 * 1024,
        max_stderr_bytes: 64 * 1024,
    };
    /// 标准档：120s（完整 SMT2 判定）。
    pub const STANDARD: EngineBudget = EngineBudget {
        timeout_ms: 120_000,
        max_stdout_bytes: 256 * 1024,
        max_stderr_bytes: 256 * 1024,
    };

    /// 转成 formal-engine 侧端口签名所需的 `ResourceBudget`。
    #[must_use]
    pub fn to_resource_budget(self) -> ResourceBudget {
        ResourceBudget {
            timeout_ms: self.timeout_ms,
            max_stdout_bytes: self.max_stdout_bytes,
            max_stderr_bytes: self.max_stderr_bytes,
        }
    }
}

/// 并发许可闸门：`try_acquire` 失败即视为 BLOCKED（不排队、不阻塞等待）。
#[derive(Debug, Clone)]
pub struct EngineGate {
    inner: Arc<GateInner>,
}

#[derive(Debug)]
struct GateInner {
    running: Mutex<usize>,
    max: usize,
}

/// 已取得的许可；`Drop` 时归还槽位。
#[derive(Debug)]
pub struct EnginePermit {
    inner: Arc<GateInner>,
}

impl Drop for EnginePermit {
    fn drop(&mut self) {
        *lock(&self.inner.running) -= 1;
    }
}

impl EngineGate {
    /// 新建上界为 `max` 的闸门（`max` 至少 1）。
    #[must_use]
    pub fn new(max: usize) -> Self {
        Self {
            inner: Arc::new(GateInner {
                running: Mutex::new(0),
                max: max.max(1),
            }),
        }
    }

    /// 尝试占用一个槽位；超额立即返回 `None`（调用方据此快速记 BLOCKED，不排队）。
    #[must_use]
    pub fn try_acquire(&self) -> Option<EnginePermit> {
        let mut guard = lock(&self.inner.running);
        if *guard >= self.inner.max {
            return None;
        }
        *guard += 1;
        Some(EnginePermit {
            inner: Arc::clone(&self.inner),
        })
    }
}

/// 锁定计数，中毒时取内部值（不 panic，避免 `-D clippy::unwrap_used`）。
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
