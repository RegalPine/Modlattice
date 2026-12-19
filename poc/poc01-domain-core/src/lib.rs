//! POC-01 Domain Core（ARCH-015 §7）。
//!
//! 验证 Rust 领域内核能在不依赖具体 UI、HTTP、MCP 或数据库实现的情况下提供统一领域能力：
//! - `error`：统一领域错误模型（对齐 MLT-14-01 §9.3 的 11 类 L1 分类）
//! - `identity`：稳定身份类型（内容/UUID 驱动，与名称路径无关）
//! - `event`：领域事件（纯数据、可序列化）
//! - `model`：核心领域对象与不变量（不依赖数据库）
//! - `service`：应用服务经 Port 组合多个领域能力（内存桩证明无 DB 依赖）
//!
//! 依赖边界由 `tests/architecture.rs` 读取 Cargo.toml 强制（编译器 + 清单双锁）。

pub mod error;
pub mod event;
pub mod identity;
pub mod model;
pub mod service;

pub use error::{DomainError, DomainResult, ErrorCategory};
pub use event::{DomainEvent, EventId};
pub use identity::{AssetId, BaselineId, ModelId, ProjectId, RevisionId, SchemaId, VersionId};
pub use model::{Model, ModelElement, ModelValidator};
pub use service::{InMemoryModelStore, ModelApplicationService, ModelStore};
