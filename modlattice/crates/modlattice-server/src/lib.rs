//! # modlattice-server
//!
//! Server Edition 部署入口（ARCH-013 §5）。
//!
//! ## 职责
//!
//! - SQLite 存储（单一 `RepositorySet`，全部持久端口同源）。
//! - REST Gateway + Remote MCP。
//! - 隔离执行 Worker（ADR-015：P0 进程隔离）。
//! - 服务端 Workspace 隔离与内容寻址存储（§349 本机文件存储、tenant／project 隔离根）。
//! - 服务端身份治理（用户、组织、服务主体、Agent；§349 最小权限、不硬编码 viewer）。
//!
//! ## 非职责
//!
//! 不包含 Local Edition 特有逻辑（本地文件存储、嵌入式 MCP 等）。

pub mod execution_worker;
pub mod server_assembly;
pub mod server_content;
pub mod server_identity;
pub mod server_workspace;
