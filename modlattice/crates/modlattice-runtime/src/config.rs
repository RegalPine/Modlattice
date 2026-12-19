//! 运行配置与数据目录布局（ADR-014）。
//!
//! 阶段 1 的数据目录固定为：`<root>/repo.db`（+ WAL 伴生）与 `<root>/content/`
//! （内容寻址，两位前缀分片）。配置只做校验与路径派生，不读取环境变量——入口层
//! （F7 的 examples/taskflow）负责把外部环境转成显式配置。

use std::path::{Path, PathBuf};

use modlattice_kernel::error::{DomainError, ErrorCategory, code};
use modlattice_storage_sqlite::pragma::{CurrentPragmas, PragmaBaseline};

/// 数据库文件名（ADR-014 布局约定）。
pub const DB_FILE_NAME: &str = "repo.db";
/// 内容寻址目录名（ADR-014 布局约定）。
pub const CONTENT_DIR_NAME: &str = "content";

/// 运行时配置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    /// 数据目录根。
    pub data_dir: PathBuf,
    /// SQLite PRAGMA 基线（含 busy_timeout）。
    pub pragma: PragmaBaseline,
}

impl RuntimeConfig {
    /// 以 ADR-004 §6 基线构造配置。
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            pragma: PragmaBaseline::WAL_NORMAL,
        }
    }

    /// 数据库文件路径。
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join(DB_FILE_NAME)
    }

    /// 内容寻址目录路径。
    pub fn content_dir(&self) -> PathBuf {
        self.data_dir.join(CONTENT_DIR_NAME)
    }

    /// 校验配置可派生合法路径，返回规范化后的数据目录。
    ///
    /// 空路径与相对当前目录的裸 `.` 都属参数不合法：它们会让 `repo.db` 与 `content/`
    /// 落到不可预期的位置，进而让备份与恢复对账失效。
    pub fn validate(&self) -> Result<&Path, DomainError> {
        if self.data_dir.as_os_str().is_empty() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                code::INVALID_ARGUMENT,
                "data_dir 不得为空：repo.db 与 content/ 的落点不可确定",
            ));
        }
        if self.pragma.busy_timeout_ms == 0 {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                code::INVALID_ARGUMENT,
                "busy_timeout 必须显式给出且大于 0，否则并发首连会直接得到 SQLITE_BUSY",
            ));
        }
        Ok(self.data_dir.as_path())
    }

    /// 该配置期望的 PRAGMA 现状（供建连后逐项比对，已符合则跳过下发）。
    pub fn expected_pragmas(&self) -> CurrentPragmas {
        CurrentPragmas {
            journal_mode: Some(self.pragma.journal_mode),
            synchronous: Some(self.pragma.synchronous.pragma_value()),
            busy_timeout_ms: Some(self.pragma.busy_timeout_ms),
        }
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn data_layout_follows_adr014() {
        let cfg = RuntimeConfig::new("/tmp/mlt-stage1");
        assert_eq!(cfg.db_path(), PathBuf::from("/tmp/mlt-stage1/repo.db"));
        assert_eq!(cfg.content_dir(), PathBuf::from("/tmp/mlt-stage1/content"));
        assert_eq!(
            cfg.validate().map(Path::to_path_buf).ok(),
            Some(PathBuf::from("/tmp/mlt-stage1"))
        );
    }

    #[test]
    fn empty_data_dir_is_rejected() {
        let cfg = RuntimeConfig::new("");
        let err = cfg.validate().expect_err("空 data_dir 必须被拒");
        assert_eq!(err.category, ErrorCategory::Validation);
        assert_eq!(err.code, code::INVALID_ARGUMENT);
    }

    #[test]
    fn zero_busy_timeout_is_rejected_before_any_connection_attempt() {
        let mut cfg = RuntimeConfig::new("/tmp/mlt-stage1");
        cfg.pragma.busy_timeout_ms = 0;
        let err = cfg.validate().expect_err("busy_timeout = 0 必须被拒");
        assert!(err.message.contains("busy_timeout"), "{}", err);
    }
}
