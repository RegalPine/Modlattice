//! 隔离执行 Worker（ARCH-013 §6, ADR-015）。
//!
//! P0 采用进程隔离：每个执行任务在独立子进程中运行，
//! 防止恶意或失控的代码影响主进程。

/// Worker 配置。
#[derive(Debug, Clone)]
pub struct WorkerConfig {
    /// 最大并发 Worker 数。
    pub max_concurrent: usize,
    /// 单个 Worker 超时时间（秒）。
    pub timeout_secs: u64,
    /// Worker 工作目录。
    pub work_dir: std::path::PathBuf,
}

impl WorkerConfig {
    /// 默认配置。
    #[must_use]
    pub fn default_server() -> Self {
        Self {
            max_concurrent: 4,
            timeout_secs: 300,
            work_dir: std::path::PathBuf::from("/tmp/modlattice-workers"),
        }
    }
}

/// Worker 状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerStatus {
    /// 空闲等待。
    Idle,
    /// 正在执行。
    Running,
    /// 已完成。
    Completed,
    /// 已失败。
    Failed,
    /// 已超时终止。
    TimedOut,
}

/// Worker 执行结果。
#[derive(Debug)]
pub struct WorkerResult {
    /// Worker ID。
    pub worker_id: String,
    /// 最终状态。
    pub status: WorkerStatus,
    /// 退出码（如有）。
    pub exit_code: Option<i32>,
    /// 错误信息（如有）。
    pub error: Option<String>,
}

/// Worker 管理器（骨架）。
///
/// 后续迭代将实现真实的进程隔离执行。
pub struct WorkerManager {
    _config: WorkerConfig,
}

impl WorkerManager {
    /// 创建 Worker 管理器。
    #[must_use]
    pub fn new(config: WorkerConfig) -> Self {
        Self { _config: config }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn default_worker_config() {
        let config = WorkerConfig::default_server();
        assert_eq!(config.max_concurrent, 4);
        assert_eq!(config.timeout_secs, 300);
    }

    #[test]
    fn worker_status_equality() {
        assert_eq!(WorkerStatus::Idle, WorkerStatus::Idle);
        assert_ne!(WorkerStatus::Idle, WorkerStatus::Running);
    }
}
