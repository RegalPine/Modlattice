//! # modlattice-application
//!
//! 应用服务层（ADR-005 / MLT-ARCH-006）。**应用服务是唯一能力入口**：Capability
//! Registry/Executor 与后续 REST/CLI/MCP 适配器都必须经本层收敛，不得直连领域对象
//! 或存储（R-004 的机器化落点）。
//!
//! ## 职责
//!
//! - `error`：应用层错误包络，保留领域分类并附加用例上下文（已落地）。
//! - `service` / `capability`：F6/F7 按 ADR-005 落地用例编排与注册/发现/执行服务。
//!
//! ## 非职责
//!
//! 不依赖 `modlattice-storage-sqlite`（SQLite Adapter 由 runtime 装配注入，
//! MLT-IMPL-02 §5.2）；不依赖 `modlattice-runtime`（装配层方向相反，ADR-018）；
//! Handler 只做契约转换，用例逻辑不得写进 Handler。

pub mod error;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-application";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use error::ApplicationError;
