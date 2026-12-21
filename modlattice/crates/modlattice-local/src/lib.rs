//! # modlattice-local
//!
//! Local Edition 部署入口（ARCH-013 §4）。
//!
//! ## 职责
//!
//! - 本地核心进程装配：SQLite + 文件系统 Adapter + Embedded MCP + CLI + Local REST。
//! - 本地 Workspace 根目录限制（ARCH-013 §2.5）。
//! - 本地数据目录结构管理（ARCH-013 §4.2）。
//! - 本地恢复能力（ARCH-013 §10）。
//! - 本地日志与执行关联（ARCH-013 §11）。
//!
//! ## 非职责
//!
//! 不包含领域业务规则（由领域 crate 承载）；不包含 Server Edition 特有逻辑
//! （租户隔离、远程身份治理等由 `modlattice-server` 承载）。

pub mod assembly;
pub mod cors;
pub mod credential_store;
pub mod data_dir;
pub mod governance;
pub mod host;
pub mod recovery;
pub mod workspace_boundary;
