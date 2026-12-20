//! 本地 Workspace 根目录限制（ARCH-013 §2.5）。
//!
//! 确保工程操作不得超出指定的 Workspace 根目录，
//! 防止路径遍历攻击和意外的跨项目文件访问。

use std::path::{Path, PathBuf};

/// Workspace 边界守卫。
///
/// 所有文件操作必须通过此守卫验证路径合法性。
#[derive(Debug, Clone)]
pub struct WorkspaceBoundary {
    /// 允许的根目录（规范化后）。
    root: PathBuf,
}

/// Workspace 边界违规错误。
#[derive(Debug, Clone)]
pub struct BoundaryViolation {
    /// 尝试访问的路径。
    pub attempted: PathBuf,
    /// 允许的根目录。
    pub root: PathBuf,
    /// 违规描述。
    pub message: String,
}

impl std::fmt::Display for BoundaryViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Workspace boundary violation: '{}' is outside root '{}': {}",
            self.attempted.display(),
            self.root.display(),
            self.message
        )
    }
}

impl std::error::Error for BoundaryViolation {}

impl WorkspaceBoundary {
    /// 创建新的 Workspace 边界守卫。
    ///
    /// `root` 会被规范化（canonicalize）以消除符号链接和 `..` 组件。
    ///
    /// # Errors
    ///
    /// 如果根目录不存在或无法规范化，返回 `std::io::Error`。
    pub fn new(root: impl AsRef<Path>) -> std::io::Result<Self> {
        let canonical = root.as_ref().canonicalize()?;
        Ok(Self { root: canonical })
    }

    /// 从已规范化的路径创建（跳过 canonicalize，用于测试或已知路径）。
    #[must_use]
    pub fn from_canonical(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// 获取根目录路径。
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 验证给定路径是否在 Workspace 边界内。
    ///
    /// # Errors
    ///
    /// 如果路径超出边界，返回 `BoundaryViolation`。
    pub fn validate(&self, path: impl AsRef<Path>) -> Result<PathBuf, BoundaryViolation> {
        let resolved = self.resolve(path)?;
        Ok(resolved)
    }

    /// 解析路径（相对于 Workspace 根目录），并验证结果在边界内。
    ///
    /// - 绝对路径：检查是否在根目录下。
    /// - 相对路径：先相对于根目录解析，再检查。
    ///
    /// # Errors
    ///
    /// 如果解析后的路径超出边界，返回 `BoundaryViolation`。
    pub fn resolve(&self, path: impl AsRef<Path>) -> Result<PathBuf, BoundaryViolation> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };

        // 规范化路径中的 `..` 和 `.` 组件（不要求文件存在）。
        let normalized = normalize_path(&resolved);

        if normalized.starts_with(&self.root) {
            Ok(normalized)
        } else {
            Err(BoundaryViolation {
                attempted: normalized,
                root: self.root.clone(),
                message: "Path escapes workspace root".to_string(),
            })
        }
    }

    /// 检查路径是否在边界内（布尔值版本）。
    #[must_use]
    pub fn contains(&self, path: impl AsRef<Path>) -> bool {
        self.resolve(path).is_ok()
    }
}

/// 规范化路径（消除 `.` 和 `..` 组件，不要求文件存在）。
fn normalize_path(path: &Path) -> PathBuf {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::CurDir => {
                // 跳过 `.`
            }
            other => {
                components.push(other);
            }
        }
    }
    components.iter().collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn absolute_path_inside_boundary() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        let result = boundary.resolve("/workspace/project/src/main.rs");
        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            PathBuf::from("/workspace/project/src/main.rs")
        );
    }

    #[test]
    fn absolute_path_outside_boundary() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        let result = boundary.resolve("/etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn relative_path_resolved_inside() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        let result = boundary.resolve("src/main.rs");
        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            PathBuf::from("/workspace/project/src/main.rs")
        );
    }

    #[test]
    fn parent_dir_traversal_blocked() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        let result = boundary.resolve("../../etc/passwd");
        assert!(result.is_err());
    }

    #[test]
    fn parent_dir_within_boundary() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        let result = boundary.resolve("src/../README.md");
        assert!(result.is_ok());
        assert_eq!(
            result.unwrap(),
            PathBuf::from("/workspace/project/README.md")
        );
    }

    #[test]
    fn contains_returns_boolean() {
        let boundary = WorkspaceBoundary::from_canonical("/workspace/project");
        assert!(boundary.contains("src/main.rs"));
        assert!(boundary.contains("/workspace/project/data/file.txt"));
        assert!(!boundary.contains("/etc/passwd"));
        assert!(!boundary.contains("../../etc/passwd"));
    }

    #[test]
    fn normalize_path_removes_dots() {
        let p = normalize_path(Path::new("/a/b/./c/../d"));
        assert_eq!(p, PathBuf::from("/a/b/d"));
    }
}
