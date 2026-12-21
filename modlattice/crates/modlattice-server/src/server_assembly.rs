//! 服务端装配（ARCH-013 §5.3、B10 §346／§349）。
//!
//! REST Gateway + Remote MCP + SQLite 存储 + 隔离执行，同宿主服务不建微服务。
//!
//! §346／§349：装配在单一 SQLite 数据目录上打开 [`RepositorySet`]（内嵌迁移随打开施加，
//! 全部持久端口同源于同一个 store）。REST／MCP／执行 Worker 共享同一仓储集合取用各端口，
//! 保证三协议对同一能力产生同一事实。内容寻址存储按 `<content_root>/<tenant>/<project>`
//! 隔离根落本机文件，实现内容级租户目录隔离。原 PostgreSQL 双池 + 按租户 RLS 的数据库层
//! 隔离方案已随存储层收敛为 SQLite-only 一并移除，跨租户可达性不再由数据库强制。

use std::path::PathBuf;

use modlattice_runtime::RepositorySet;

use crate::server_content::ServerContentStore;
use crate::server_identity::ServerIdentity;
use crate::server_workspace::ServerWorkspace;

/// Server Edition 装配配置。
#[derive(Debug)]
pub struct ServerAssemblyConfig {
    /// SQLite 数据目录（`repo.db` + WAL 伴生 + `content/`）。
    pub data_dir: PathBuf,
    /// 内容寻址存储根目录（§349 实现项 6：内容落 tenant／project 隔离根，本机文件存储）。
    pub content_root: PathBuf,
    /// REST API 监听地址。
    pub rest_listen_addr: String,
    /// REST API 监听端口。
    pub rest_port: u16,
    /// 是否启用 CORS。
    pub enable_cors: bool,
}

impl ServerAssemblyConfig {
    /// 从环境变量创建配置。
    ///
    /// - `MODLATTICE_DATA_DIR`：SQLite 数据目录（缺省 `./var/data`）；
    /// - `MODLATTICE_CONTENT_ROOT`：内容寻址存储根目录（缺省 `./var/content`）。
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            data_dir: PathBuf::from(
                std::env::var("MODLATTICE_DATA_DIR").unwrap_or_else(|_| "./var/data".to_string()),
            ),
            content_root: PathBuf::from(
                std::env::var("MODLATTICE_CONTENT_ROOT")
                    .unwrap_or_else(|_| "./var/content".to_string()),
            ),
            rest_listen_addr: std::env::var("MODLATTICE_LISTEN_ADDR")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            rest_port: std::env::var("MODLATTICE_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            enable_cors: std::env::var("MODLATTICE_CORS")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
        }
    }
}

/// Server Edition 运行时装配：SQLite 仓储集合，迁移已就绪。
pub struct ServerAssembly {
    repositories: RepositorySet,
    config: ServerAssemblyConfig,
}

impl ServerAssembly {
    /// 装配服务端实例：在 SQLite 数据目录上打开仓储集合（内嵌迁移随打开施加）。
    ///
    /// # Errors
    ///
    /// 数据目录不可创建、SQLite 打开或迁移失败时返回对应错误，绝不返回半成品实例。
    pub fn assemble(config: ServerAssemblyConfig) -> Result<Self, ServerAssemblyError> {
        let repositories = RepositorySet::open_local(&config.data_dir)
            .map_err(|e| ServerAssemblyError::Storage(e.to_string()))?;
        Ok(Self {
            repositories,
            config,
        })
    }

    /// 共享 SQLite 仓储集合（REST／MCP／执行 Worker 同源取用各端口）。
    #[must_use]
    pub fn repositories(&self) -> &RepositorySet {
        &self.repositories
    }

    /// 监听地址（REST Gateway 绑定用）。
    #[must_use]
    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.config.rest_listen_addr, self.config.rest_port)
    }

    /// §349 实现项 6：为身份所属租户 + 目标项目派生 tenant／project 隔离根下的
    /// 内容寻址存储（本机文件存储）。不同租户的内容对象路径天然分开。
    #[must_use]
    pub fn content_store_for(
        &self,
        identity: &ServerIdentity,
        project_id: &str,
    ) -> ServerContentStore {
        let workspace = ServerWorkspace::new(
            self.config.content_root.clone(),
            identity.tenant_id.clone(),
            project_id.to_string(),
        );
        ServerContentStore::for_workspace(&workspace)
    }
}

/// 服务端装配错误。
#[derive(Debug)]
pub enum ServerAssemblyError {
    /// 存储打开或迁移失败。
    Storage(String),
    /// 配置或身份验证失败。
    Config(String),
}

impl std::fmt::Display for ServerAssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Storage(msg) => write!(f, "Storage error: {msg}"),
            Self::Config(msg) => write!(f, "Configuration error: {msg}"),
        }
    }
}

impl std::error::Error for ServerAssemblyError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn assemble_opens_sqlite_and_preserves_rest_fields() {
        // 真实装配：在临时 SQLite 数据目录上打开仓储集合（迁移就绪），保留 REST 监听字段。
        let tmp =
            std::env::temp_dir().join(format!("modlattice-server-assembly-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let config = ServerAssemblyConfig {
            data_dir: tmp.clone(),
            content_root: tmp.join("content"),
            rest_listen_addr: "127.0.0.1".to_string(),
            rest_port: 0,
            enable_cors: false,
        };
        let assembly = ServerAssembly::assemble(config).unwrap();
        assert_eq!(assembly.listen_addr(), "127.0.0.1:0");
        assert!(
            tmp.join("repo.db").exists(),
            "装配须在数据目录建立 SQLite 库"
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
