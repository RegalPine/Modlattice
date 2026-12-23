//! # modlattice-runtime
//!
//! **纯装配层**（MLT-IMPL-02 §4.8 + ADR-018 §Decision 2）。
//!
//! ## 职责
//!
//! - `config`：运行配置与数据目录布局（已落地，ADR-014）。
//! - `capability`：能力侧端口桥接（Handler 解析、契约目录、执行记账、执行器装配）
//!   —— MLT-IMPL-07 §12 指定的 `modlattice-runtime/capability/*`。
//!
//! ## 非职责（由测试强制）
//!
//! 1. **不得成为业务逻辑集中地**：Schema/Model 的定义与执行组件全部在
//!    `modlattice-schema`，Loader/Parser/Resolver/Validation/Serialization 不放本 crate
//!    （ADR-018 对 MLT-IMPL-05 §12 字面建议的实施层偏离记录）。
//! 2. **不得被 `modlattice-application` 依赖**：装配方向是 runtime → application。
//! 3. 不定义领域规则、错误分类、状态词表；一律复用 kernel / model / capability。
//!
//! 上述三条在 `tests/architecture.rs`（MLT-IMPL-02 §5.2/§5.3 六条禁令）与
//! `scripts/deps-check.py` 中被自动校验。

pub mod assembly;
pub mod capability;
pub mod config;
// §8.2 委托签发通道：把 DelegationRepository 适配为 capability 的 DelegationResolver 端口。
pub mod delegation_bridge;
pub mod dispatch;
// B11 剩余 §1：读侧中立端口（执行列表／日志 + 资产列表详情 + 审批）的 SQLite 实现。
pub mod queries;
pub mod security_integration;
// B09：受控进程执行与整棵进程树回收（command policy + command-group 进程组 + Local/Linux 隔离）。
pub mod worker;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-runtime";

// 公共 API 显式收口（MLT-IMPL-02 §15）：对外只暴露运行配置与能力侧装配入口；
// 上层拿到的始终是 `modlattice-capability` 定义的端口 trait 对象，而不是本 crate 的具体类型。
pub use config::{CONTENT_DIR_NAME, DB_FILE_NAME, RuntimeConfig};
// 共享装配入口（计划 B03 §1）：宿主统一经 `CoreRuntime` 驱动 Local／Server 装配。
pub use assembly::{CoreRuntime, RepositorySet, security_authorizer};
pub use delegation_bridge::StoreDelegationResolver;
// B08 §1／§4：有界受理与持久派发入口（Dispatcher 复用 execution_id 走异步生命周期）。
pub use dispatch::{
    AcceptCommand, CANCEL_BEFORE_EXECUTION_CODE, DispatchError, DispatchedTask, Dispatcher,
    DispatcherAdmission, ExecutionSnapshot,
};
