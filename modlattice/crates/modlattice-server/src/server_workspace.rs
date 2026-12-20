//! 服务端 Workspace 隔离（ARCH-013 §5）。
//!
//! 不同用户/项目的文件访问与执行权限隔离。

use std::path::{Path, PathBuf};

/// 服务端 Workspace 隔离管理器。
#[derive(Debug)]
pub struct ServerWorkspace {
    /// Workspace 根目录。
    root: PathBuf,
    /// 租户 ID。
    tenant_id: String,
    /// 项目 ID。
    project_id: String,
}

impl ServerWorkspace {
    /// 创建服务端 Workspace。
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, tenant_id: String, project_id: String) -> Self {
        Self {
            root: root.into(),
            tenant_id,
            project_id,
        }
    }

    /// 获取此 Workspace 的隔离路径。
    #[must_use]
    pub fn isolated_path(&self) -> PathBuf {
        self.root.join(&self.tenant_id).join(&self.project_id)
    }

    /// 验证给定路径是否在此 Workspace 范围内。
    #[must_use]
    pub fn contains(&self, path: &Path) -> bool {
        path.starts_with(self.isolated_path())
    }

    /// 获取租户 ID。
    #[must_use]
    pub fn tenant_id(&self) -> &str {
        &self.tenant_id
    }

    /// 获取项目 ID。
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn isolated_path_structure() {
        let ws = ServerWorkspace::new(
            "/data/workspaces",
            "tenant-1".to_string(),
            "proj-a".to_string(),
        );
        assert_eq!(
            ws.isolated_path(),
            PathBuf::from("/data/workspaces/tenant-1/proj-a")
        );
    }

    #[test]
    fn contains_check() {
        let ws = ServerWorkspace::new("/data/workspaces", "t1".to_string(), "p1".to_string());
        assert!(ws.contains(Path::new("/data/workspaces/t1/p1/src/main.rs")));
        assert!(!ws.contains(Path::new("/data/workspaces/t1/p2/src/main.rs")));
        assert!(!ws.contains(Path::new("/data/workspaces/t2/p1/src/main.rs")));
    }
}
