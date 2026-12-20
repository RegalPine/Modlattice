//! Workspace 路径安全边界（MLT-ARCH-010 §5.3）。
//!
//! 所有文件操作必须经过 `WorkspaceRoot` 的路径安全检查：
//! - 路径规范化
//! - 路径穿越拒绝
//! - 符号链接安全检查
//! - 权限验证

use std::path::{Path, PathBuf};

use crate::error::WorkspaceFailure;

/// Workspace 根目录安全边界。
///
/// 确保所有文件操作不超出 Workspace 根目录范围。
#[derive(Debug, Clone)]
pub struct WorkspaceRoot {
    /// 规范化后的根路径。
    root: PathBuf,
}

impl WorkspaceRoot {
    /// 创建新的 Workspace 根。
    ///
    /// 根路径会被规范化（消除 `.`、`..`、符号链接）。
    pub fn new(root_path: &Path) -> Result<Self, WorkspaceFailure> {
        let root = Self::canonicalize_safe(root_path)?;
        Ok(Self { root })
    }

    /// 获取根路径。
    pub fn root_path(&self) -> &Path {
        &self.root
    }

    /// 解析并验证相对路径，确保不穿越根目录。
    ///
    /// 返回规范化后的绝对路径。
    pub fn resolve_path(&self, relative: &Path) -> Result<PathBuf, WorkspaceFailure> {
        // 拒绝绝对路径。
        if relative.is_absolute() {
            return Err(WorkspaceFailure::PathSecurityViolation {
                reason: "absolute paths are not allowed; use relative paths".into(),
            });
        }

        // 拒绝包含 .. 组件的路径（在规范化之前检查，防止 TOCTOU）。
        for component in relative.components() {
            if let std::path::Component::ParentDir = component {
                return Err(WorkspaceFailure::PathSecurityViolation {
                    reason: format!(
                        "path traversal detected: '{}' contains '..'",
                        relative.display()
                    ),
                });
            }
        }

        let resolved = self.root.join(relative);

        // 规范化后再次检查是否在根目录内（防御符号链接逃逸）。
        let canonical = Self::canonicalize_existing(&resolved)?;
        if !canonical.starts_with(&self.root) {
            return Err(WorkspaceFailure::PathSecurityViolation {
                reason: format!(
                    "resolved path '{}' escapes workspace root '{}'",
                    canonical.display(),
                    self.root.display()
                ),
            });
        }

        Ok(canonical)
    }

    /// 解析路径，允许目标不存在（用于写入操作）。
    ///
    /// 对父目录执行规范化检查，确保父目录在根目录内。
    pub fn resolve_path_for_write(&self, relative: &Path) -> Result<PathBuf, WorkspaceFailure> {
        if relative.is_absolute() {
            return Err(WorkspaceFailure::PathSecurityViolation {
                reason: "absolute paths are not allowed; use relative paths".into(),
            });
        }

        for component in relative.components() {
            if let std::path::Component::ParentDir = component {
                return Err(WorkspaceFailure::PathSecurityViolation {
                    reason: format!(
                        "path traversal detected: '{}' contains '..'",
                        relative.display()
                    ),
                });
            }
        }

        let resolved = self.root.join(relative);

        // 对父目录做规范化检查（目标可能不存在）。
        let parent = resolved
            .parent()
            .ok_or_else(|| WorkspaceFailure::PathSecurityViolation {
                reason: "path has no parent directory".into(),
            })?;

        if parent.exists() {
            let canonical_parent = Self::canonicalize_safe(parent)?;
            if !canonical_parent.starts_with(&self.root) {
                return Err(WorkspaceFailure::PathSecurityViolation {
                    reason: format!(
                        "parent path '{}' escapes workspace root",
                        canonical_parent.display()
                    ),
                });
            }
        }

        Ok(resolved)
    }

    /// 检查路径是否指向符号链接。
    pub fn check_symlink(&self, path: &Path) -> Result<SymlinkStatus, WorkspaceFailure> {
        let resolved = self.resolve_path(path)?;
        let metadata =
            std::fs::symlink_metadata(&resolved).map_err(|e| WorkspaceFailure::FileOperation {
                operation: "symlink_metadata",
                path: resolved.display().to_string(),
                source: e,
            })?;
        if metadata.file_type().is_symlink() {
            Ok(SymlinkStatus::IsSymlink)
        } else {
            Ok(SymlinkStatus::Regular)
        }
    }

    /// 安全规范化路径（路径必须存在）。
    fn canonicalize_safe(path: &Path) -> Result<PathBuf, WorkspaceFailure> {
        std::fs::canonicalize(path).map_err(|e| WorkspaceFailure::FileOperation {
            operation: "canonicalize",
            path: path.display().to_string(),
            source: e,
        })
    }

    /// 规范化路径（路径必须存在，同 `canonicalize_safe`）。
    fn canonicalize_existing(path: &Path) -> Result<PathBuf, WorkspaceFailure> {
        Self::canonicalize_safe(path)
    }
}

/// 符号链接状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymlinkStatus {
    /// 常规文件/目录。
    Regular,
    /// 符号链接。
    IsSymlink,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;

    /// 序列号：同一进程的并行线程可能拿到相同的时钟读数，同名目录会被
    /// 另一个用例的 `cleanup` 删掉。
    fn temp_root() -> (PathBuf, WorkspaceRoot) {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "modlattice-ws-root-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        ));
        fs::create_dir_all(&dir).unwrap();
        let root = WorkspaceRoot::new(&dir).unwrap();
        (dir, root)
    }

    fn cleanup(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn resolve_relative_path_within_root() {
        let (dir, root) = temp_root();
        fs::create_dir(root.root_path().join("src")).unwrap();
        let resolved = root.resolve_path(Path::new("src")).unwrap();
        assert!(resolved.starts_with(root.root_path()));
        cleanup(&dir);
    }

    #[test]
    fn reject_absolute_path() {
        let (dir, root) = temp_root();
        let err = root.resolve_path(Path::new("/etc/passwd")).unwrap_err();
        assert!(matches!(
            err,
            WorkspaceFailure::PathSecurityViolation { .. }
        ));
        cleanup(&dir);
    }

    #[test]
    fn reject_path_traversal() {
        let (dir, root) = temp_root();
        let err = root.resolve_path(Path::new("../etc/passwd")).unwrap_err();
        assert!(matches!(
            err,
            WorkspaceFailure::PathSecurityViolation { .. }
        ));
        cleanup(&dir);
    }

    #[test]
    fn reject_nested_traversal() {
        let (dir, root) = temp_root();
        let err = root
            .resolve_path(Path::new("src/../../etc/passwd"))
            .unwrap_err();
        assert!(matches!(
            err,
            WorkspaceFailure::PathSecurityViolation { .. }
        ));
        cleanup(&dir);
    }

    #[test]
    fn resolve_path_for_write_allows_nonexistent_target() {
        let (dir, root) = temp_root();
        let resolved = root
            .resolve_path_for_write(Path::new("new_file.txt"))
            .unwrap();
        assert!(resolved.starts_with(root.root_path()));
        cleanup(&dir);
    }
}
