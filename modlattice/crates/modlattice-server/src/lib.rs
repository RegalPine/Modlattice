//! # modlattice-server
//!
//! Server Edition 部署入口（ARCH-013 §5）。
//!
//! ## 职责
//!
//! - PostgreSQL 适配 + 租户隔离。
//! - REST Gateway + Remote MCP。
//! - 隔离执行 Worker（ADR-015：P0 进程隔离）。
//! - 服务端 Workspace 隔离。
//! - 服务端身份治理（用户、组织、租户、服务主体）。
//!
//! ## 非职责
//!
//! 不包含 Local Edition 特有逻辑（本地文件存储、嵌入式 MCP 等）。

pub mod execution_worker;
pub mod server_assembly;
pub mod server_identity;
pub mod server_workspace;
