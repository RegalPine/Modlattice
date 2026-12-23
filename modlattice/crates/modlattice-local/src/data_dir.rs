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

use modlattice_kernel::ActorId;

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

/// 本地稳定 MCP agent 身份文件名（落在数据目录根下）。
///
/// §8.2 委托通道需要跨进程稳定的 Agent 身份：`delegate` CLI 按此 id 签发委托，
/// stdio 会话用同一 id 作为执行主体，两者才能匹配。写入失败时回退到临时生成
/// （仅影响本次进程，不阻断启动）。
pub const AGENT_ID_FILE: &str = "mcp_agent_id";

/// 环境变量：显式指定本地数据目录（绝对或相对路径均可）。
pub const DATA_DIR_ENV: &str = "MODLATTICE_DATA_DIR";

/// 解析本地数据目录的默认根路径。
///
/// 优先级：
/// 1. 环境变量 [`DATA_DIR_ENV`]（`MODLATTICE_DATA_DIR`）；
/// 2. `$HOME/.modlattice`（绝对路径，不依赖进程工作目录）；
/// 3. 回退到相对路径 `.modlattice`。
///
/// 之所以不再直接用相对路径 `.modlattice`：stdio／MCP 场景下进程的当前工作目录
/// 可能是只读位置（如 macOS 上受 SIP 保护的 `/`），`create_dir_all` 会报
/// `Read-only file system (os error 30)`。落到可写的用户目录才能稳定启动。
#[must_use]
pub fn default_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var(DATA_DIR_ENV)
        && !dir.trim().is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".modlattice");
    }
    PathBuf::from(".modlattice")
}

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

    /// 获取稳定 MCP agent 身份文件路径。
    #[must_use]
    pub fn agent_id_path(&self) -> PathBuf {
        self.root.join(AGENT_ID_FILE)
    }

    /// 读取或首次生成并落盘本地稳定的 MCP agent 身份（§8.2 委托通道）。
    ///
    /// 幂等：文件存在且内容可解析为合法 [`ActorId`] 则直接返回；否则生成新 id 并写入。
    /// 写入失败不阻断（返回新生成的 id，仅影响跨进程稳定性）。
    pub fn mcp_agent_id(&self) -> ActorId {
        let path = self.agent_id_path();
        if let Ok(text) = std::fs::read_to_string(&path)
            && let Ok(actor) = ActorId::parse(text.trim())
        {
            return actor;
        }
        let actor = ActorId::generate();
        // 先保证目录存在，再落盘；任何 I/O 失败都降级为“仅本次进程使用”。
        let _ = std::fs::create_dir_all(&self.root);
        let _ = std::fs::write(&path, actor.to_text());
        actor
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
