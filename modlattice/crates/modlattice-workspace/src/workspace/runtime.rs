//! Workspace Runtime：统一文件操作入口（MLT-ARCH-010 §11.1~§11.2）。
//!
//! 所有文件操作必须经过 `WorkspaceRuntime`，领域服务不得直接散布文件系统操作逻辑。
//! 每次操作前执行路径安全检查和权限验证。

use std::path::{Path, PathBuf};

use super::root::WorkspaceRoot;
use crate::error::WorkspaceFailure;

/// 文件操作结果。
#[derive(Debug, Clone)]
pub struct FileOperationResult {
    /// 操作的目标路径（规范化后）。
    pub path: PathBuf,
    /// 操作是否成功。
    pub success: bool,
    /// 操作后文件的内容哈希（如果适用）。
    pub content_hash: Option<String>,
}

/// Workspace Runtime：所有工程文件操作的统一入口（ARCH-010 §11.1）。
///
/// 职责：路径解析、文件读写删除移动、目录创建、文件哈希、权限检查。
pub struct WorkspaceRuntime {
    /// 安全边界。
    root: WorkspaceRoot,
}

impl WorkspaceRuntime {
    /// 创建新的 Runtime，绑定到指定根目录。
    pub fn new(root_path: &Path) -> Result<Self, WorkspaceFailure> {
        let root = WorkspaceRoot::new(root_path)?;
        Ok(Self { root })
    }

    /// 获取根路径。
    pub fn root_path(&self) -> &Path {
        self.root.root_path()
    }

    /// 获取底层安全边界引用。
    pub fn workspace_root(&self) -> &WorkspaceRoot {
        &self.root
    }

    /// 解析相对路径为规范化绝对路径。
    pub fn resolve_path(&self, relative: &Path) -> Result<PathBuf, WorkspaceFailure> {
        self.root.resolve_path(relative)
    }

    /// 读取文件内容。
    pub fn read_file(&self, relative: &Path) -> Result<Vec<u8>, WorkspaceFailure> {
        let resolved = self.root.resolve_path(relative)?;
        std::fs::read(&resolved).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "read",
            path: resolved.display().to_string(),
            source: e,
        })
    }

    /// 读取文件为 UTF-8 文本。
    pub fn read_file_text(&self, relative: &Path) -> Result<String, WorkspaceFailure> {
        let resolved = self.root.resolve_path(relative)?;
        std::fs::read_to_string(&resolved).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "read_to_string",
            path: resolved.display().to_string(),
            source: e,
        })
    }

    /// 写入文件（自动创建父目录）。
    pub fn write_file(
        &self,
        relative: &Path,
        content: &[u8],
    ) -> Result<FileOperationResult, WorkspaceFailure> {
        let resolved = self.root.resolve_path_for_write(relative)?;

        // 确保父目录存在。
        if let Some(parent) = resolved.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| WorkspaceFailure::FileOperation {
                operation: "create_dir_all",
                path: parent.display().to_string(),
                source: e,
            })?;
        }

        std::fs::write(&resolved, content).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "write",
            path: resolved.display().to_string(),
            source: e,
        })?;

        let hash = crate::scanner::hash::ContentHasher::hash_bytes(content);
        Ok(FileOperationResult {
            path: resolved,
            success: true,
            content_hash: Some(hash),
        })
    }

    /// 删除文件。
    pub fn delete_file(&self, relative: &Path) -> Result<FileOperationResult, WorkspaceFailure> {
        let resolved = self.root.resolve_path(relative)?;
        std::fs::remove_file(&resolved).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "remove_file",
            path: resolved.display().to_string(),
            source: e,
        })?;
        Ok(FileOperationResult {
            path: resolved,
            success: true,
            content_hash: None,
        })
    }

    /// 移动/重命名文件。
    pub fn move_file(
        &self,
        from: &Path,
        to: &Path,
    ) -> Result<FileOperationResult, WorkspaceFailure> {
        let resolved_from = self.root.resolve_path(from)?;
        let resolved_to = self.root.resolve_path_for_write(to)?;

        // 确保目标父目录存在。
        if let Some(parent) = resolved_to.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(|e| WorkspaceFailure::FileOperation {
                operation: "create_dir_all",
                path: parent.display().to_string(),
                source: e,
            })?;
        }

        std::fs::rename(&resolved_from, &resolved_to).map_err(|e| {
            WorkspaceFailure::FileOperation {
                operation: "rename",
                path: format!("{} -> {}", resolved_from.display(), resolved_to.display()),
                source: e,
            }
        })?;

        Ok(FileOperationResult {
            path: resolved_to,
            success: true,
            content_hash: None,
        })
    }

    /// 创建目录（递归）。
    pub fn create_directory(&self, relative: &Path) -> Result<PathBuf, WorkspaceFailure> {
        let resolved = self.root.resolve_path_for_write(relative)?;
        std::fs::create_dir_all(&resolved).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "create_directory",
            path: resolved.display().to_string(),
            source: e,
        })?;
        Ok(resolved)
    }

    /// 计算文件内容哈希（SHA-256）。
    pub fn calculate_hash(&self, relative: &Path) -> Result<String, WorkspaceFailure> {
        let content = self.read_file(relative)?;
        Ok(crate::scanner::hash::ContentHasher::hash_bytes(&content))
    }

    /// 检查文件是否存在。
    pub fn file_exists(&self, relative: &Path) -> Result<bool, WorkspaceFailure> {
        match self.root.resolve_path(relative) {
            Ok(resolved) => Ok(resolved.exists()),
            Err(WorkspaceFailure::FileOperation { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// 列出目录内容。
    pub fn list_directory(&self, relative: &Path) -> Result<Vec<PathBuf>, WorkspaceFailure> {
        let resolved = self.root.resolve_path(relative)?;
        let entries: Vec<PathBuf> = std::fs::read_dir(&resolved)
            .map_err(|e| WorkspaceFailure::FileOperation {
                operation: "read_dir",
                path: resolved.display().to_string(),
                source: e,
            })?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .collect();
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 同一进程内并行跑的线程可能拿到相同的时钟读数（macOS 上
    /// `SystemTime` 粒度可达微秒级），仅靠 pid+时间戳会得到同名目录，随后某个
    /// 用例的 `cleanup` 会把另一个用例正在读的目录删掉。序列号把这种碰撞消除。
    static WS_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_workspace() -> (PathBuf, WorkspaceRuntime) {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-ws-runtime-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            WS_SEQ.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let runtime = WorkspaceRuntime::new(&dir).unwrap();
        (dir, runtime)
    }

    fn cleanup(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn write_and_read_file() {
        let (dir, runtime) = temp_workspace();
        let content = b"hello world";
        let result = runtime.write_file(Path::new("test.txt"), content).unwrap();
        assert!(result.success);
        assert!(result.content_hash.is_some());

        let read_back = runtime.read_file(Path::new("test.txt")).unwrap();
        assert_eq!(read_back, content);
        cleanup(&dir);
    }

    #[test]
    fn write_creates_parent_directories() {
        let (dir, runtime) = temp_workspace();
        runtime
            .write_file(Path::new("a/b/c/file.txt"), b"nested")
            .unwrap();
        let content = runtime.read_file(Path::new("a/b/c/file.txt")).unwrap();
        assert_eq!(content, b"nested");
        cleanup(&dir);
    }

    #[test]
    fn delete_file_works() {
        let (dir, runtime) = temp_workspace();
        runtime
            .write_file(Path::new("to_delete.txt"), b"data")
            .unwrap();
        assert!(runtime.file_exists(Path::new("to_delete.txt")).unwrap());

        runtime.delete_file(Path::new("to_delete.txt")).unwrap();
        assert!(!runtime.file_exists(Path::new("to_delete.txt")).unwrap());
        cleanup(&dir);
    }

    #[test]
    fn move_file_works() {
        let (dir, runtime) = temp_workspace();
        runtime.write_file(Path::new("old.txt"), b"data").unwrap();
        runtime
            .move_file(Path::new("old.txt"), Path::new("new.txt"))
            .unwrap();

        assert!(!runtime.file_exists(Path::new("old.txt")).unwrap());
        assert!(runtime.file_exists(Path::new("new.txt")).unwrap());
        let content = runtime.read_file(Path::new("new.txt")).unwrap();
        assert_eq!(content, b"data");
        cleanup(&dir);
    }

    #[test]
    fn calculate_hash_is_deterministic() {
        let (dir, runtime) = temp_workspace();
        runtime
            .write_file(Path::new("hash_me.txt"), b"content")
            .unwrap();
        let h1 = runtime.calculate_hash(Path::new("hash_me.txt")).unwrap();
        let h2 = runtime.calculate_hash(Path::new("hash_me.txt")).unwrap();
        assert_eq!(h1, h2);
        assert!(!h1.is_empty());
        cleanup(&dir);
    }

    #[test]
    fn reject_path_outside_root() {
        let (dir, runtime) = temp_workspace();
        let err = runtime
            .read_file(Path::new("../../etc/passwd"))
            .unwrap_err();
        assert!(matches!(
            err,
            WorkspaceFailure::PathSecurityViolation { .. }
        ));
        cleanup(&dir);
    }
}
