//! 本地数据目录结构（ARCH-013 §4.2）。
//!
//! 定义 Local Edition 的标准目录布局：
//!
//! ```text
//! <data_dir>/
//! ├── repo.db              — SQLite 主数据库（模型、Schema、执行记录等）
//! ├── repo.db-wal          — WAL 伴生文件
//! ├── content/             — 内容寻址存储（两位前缀分片）
//! ├── prototypes/          — Prototype 资产包
//! ├── executions/          — 执行日志与 Evidence
//! └── logs/                — 运行日志（与执行 ID 关联）
//! ```

use std::path::{Path, PathBuf};

/// 本地数据目录管理器。
#[derive(Debug, Clone)]
pub struct DataDirectory {
    /// 根目录路径。
    root: PathBuf,
}

/// 数据目录内的子目录名称常量。
pub const CONTENT_DIR: &str = "content";
pub const PROTOTYPES_DIR: &str = "prototypes";
pub const EXECUTIONS_DIR: &str = "executions";
pub const LOGS_DIR: &str = "logs";
pub const DB_FILE: &str = "repo.db";

impl DataDirectory {
    /// 从根路径创建数据目录管理器。
    ///
    /// 不会自动创建目录；调用 [`ensure_structure`](Self::ensure_structure) 来初始化。
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// 获取根目录路径。
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 获取数据库文件路径。
    #[must_use]
    pub fn db_path(&self) -> PathBuf {
        self.root.join(DB_FILE)
    }

    /// 获取内容寻址目录路径。
    #[must_use]
    pub fn content_dir(&self) -> PathBuf {
        self.root.join(CONTENT_DIR)
    }

    /// 获取 Prototype 资产目录路径。
    #[must_use]
    pub fn prototypes_dir(&self) -> PathBuf {
        self.root.join(PROTOTYPES_DIR)
    }

    /// 获取执行记录目录路径。
    #[must_use]
    pub fn executions_dir(&self) -> PathBuf {
        self.root.join(EXECUTIONS_DIR)
    }

    /// 获取日志目录路径。
    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.root.join(LOGS_DIR)
    }

    /// 确保数据目录结构存在（创建缺失的子目录）。
    ///
    /// # Errors
    ///
    /// 如果目录创建失败（权限不足等），返回 `std::io::Error`。
    pub fn ensure_structure(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.root)?;
        std::fs::create_dir_all(self.content_dir())?;
        std::fs::create_dir_all(self.prototypes_dir())?;
        std::fs::create_dir_all(self.executions_dir())?;
        std::fs::create_dir_all(self.logs_dir())?;
        Ok(())
    }

    /// 验证数据目录结构是否完整。
    #[must_use]
    pub fn validate_structure(&self) -> Vec<String> {
        let mut missing = Vec::new();
        if !self.root.exists() {
            missing.push(format!("Root directory: {}", self.root.display()));
        }
        if !self.content_dir().exists() {
            missing.push(format!(
                "Content directory: {}",
                self.content_dir().display()
            ));
        }
        if !self.prototypes_dir().exists() {
            missing.push(format!(
                "Prototypes directory: {}",
                self.prototypes_dir().display()
            ));
        }
        if !self.executions_dir().exists() {
            missing.push(format!(
                "Executions directory: {}",
                self.executions_dir().display()
            ));
        }
        if !self.logs_dir().exists() {
            missing.push(format!("Logs directory: {}", self.logs_dir().display()));
        }
        missing
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::fs;

    #[test]
    fn data_directory_paths() {
        let dir = DataDirectory::new("/tmp/test-modlattice");
        assert_eq!(dir.db_path(), PathBuf::from("/tmp/test-modlattice/repo.db"));
        assert_eq!(
            dir.content_dir(),
            PathBuf::from("/tmp/test-modlattice/content")
        );
        assert_eq!(
            dir.prototypes_dir(),
            PathBuf::from("/tmp/test-modlattice/prototypes")
        );
        assert_eq!(
            dir.executions_dir(),
            PathBuf::from("/tmp/test-modlattice/executions")
        );
        assert_eq!(dir.logs_dir(), PathBuf::from("/tmp/test-modlattice/logs"));
    }

    #[test]
    fn ensure_and_validate_structure() {
        let tmp = std::env::temp_dir().join("modlattice-local-test-ensure");
        let _ = fs::remove_dir_all(&tmp);

        let dir = DataDirectory::new(&tmp);
        dir.ensure_structure().unwrap();

        let missing = dir.validate_structure();
        assert!(
            missing.is_empty(),
            "Expected no missing items, got: {missing:?}"
        );

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn validate_detects_missing_dirs() {
        let dir = DataDirectory::new("/tmp/nonexistent-modlattice-test");
        let missing = dir.validate_structure();
        assert!(!missing.is_empty());
    }
}
