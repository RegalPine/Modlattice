//! 本地装配入口（ARCH-013 §4.2）。
//!
//! 将 SQLite 存储、REST API、CLI 等组件装配为可运行的本地实例。

use std::sync::Arc;

use modlattice_adapter_common::execution_bridge::{BudgetLimits, ExecutionAdmission};
use modlattice_adapter_common::ports::{AuthPort, TracePort};
use modlattice_capability::PolicyGate;
use modlattice_mcp::{McpGateway, McpIdentityResolver};
use modlattice_runtime::config::RuntimeConfig;
use modlattice_runtime::worker::RunningProcesses;
use modlattice_runtime::{CoreRuntime, Dispatcher, DispatcherAdmission, RepositorySet};

use crate::data_dir::DataDirectory;
use crate::governance::{RuntimeAuthPort, RuntimeTracePort};

/// Local Edition 装配配置。
#[derive(Debug)]
pub struct LocalAssemblyConfig {
    /// 数据目录路径。
    pub data_dir: std::path::PathBuf,
    /// REST API 监听地址（可选）。
    pub rest_listen_addr: Option<String>,
    /// REST API 监听端口（可选，默认 3847）。
    pub rest_port: Option<u16>,
}

impl LocalAssemblyConfig {
    /// 使用默认配置创建。
    #[must_use]
    pub fn default_local() -> Self {
        Self {
            data_dir: std::path::PathBuf::from(".modlattice"),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(3847),
        }
    }
}

/// Local Edition 运行时实例。
pub struct LocalInstance {
    /// 运行时配置。
    _config: RuntimeConfig,
    /// 数据目录。
    data_dir: DataDirectory,
    /// 三协议共享的可信有界受理入口（REST／CLI／MCP 同一实例 → 同一事实，B08 §6）。
    admission: Arc<DispatcherAdmission>,
    /// 持久派发器（宿主用于启动恢复与后台 `dispatch_next` 循环，B08 §1／§9）。
    dispatcher: Arc<Dispatcher>,
    /// 在飞进程登记表（B09 §4：宿主 Worker 循环按 `execution_id` 登记取消令牌，
    /// 与派发器共享同一实例 → `cancel` 能真正打断正在跑的进程组）。
    running_processes: Arc<RunningProcesses>,
    /// 共享运行入口（发现／执行服务，供 MCP Gateway 构建 Tool 注册表，B08 §8）。
    runtime: CoreRuntime,
}

/// Local Edition 默认预算（B08 §3：业务／租户／载荷／排队均有界）。
///
/// 本地单用户形态下给出宽松但有界的默认值，避免无界排队；保留 2 个控制槽
/// 确保「过载时仍能查询／取消」。
#[must_use]
pub fn local_budget_limits() -> BudgetLimits {
    BudgetLimits {
        max_in_flight_business: 32,
        max_in_flight_per_tenant: 16,
        max_payload_bytes: 4 * 1024 * 1024,
        max_queue_depth: 256,
        reserved_control_slots: 2,
    }
}

impl LocalInstance {
    /// 装配并创建本地实例。
    ///
    /// # Errors
    ///
    /// 如果数据目录初始化失败、存储打开失败或运行时配置验证失败，返回错误。
    pub fn assemble(config: &LocalAssemblyConfig) -> Result<Self, AssemblyError> {
        // 1. 初始化数据目录结构。
        let data_dir = DataDirectory::new(&config.data_dir);
        data_dir
            .ensure_structure()
            .map_err(|e| AssemblyError::DataDirectory(e.to_string()))?;

        // 2. 构建运行时配置。
        let runtime_config = RuntimeConfig::new(&config.data_dir);
        runtime_config
            .validate()
            .map_err(|e| AssemblyError::ConfigValidation(e.to_string()))?;

        // 3. 打开共享仓储集合（SQLite），据其三个权威端口装配持久派发器。
        //    受理入口必须走真实仓储而非内存队列（B08 §2「不用内存队列冒充可靠受理」）。
        let repositories = RepositorySet::open_local(&config.data_dir)
            .map_err(|e| AssemblyError::Storage(e.to_string()))?;
        let running_processes = Arc::new(RunningProcesses::new());
        let dispatcher = Arc::new(
            Dispatcher::new(
                repositories.executions(),
                repositories.dispatch(),
                repositories.content(),
                local_budget_limits(),
            )
            .with_running_processes(Arc::clone(&running_processes)),
        );
        let admission = Arc::new(DispatcherAdmission::shared(Arc::clone(&dispatcher)));

        // 4. 在同一个仓储集合上装配共享运行入口（阶段 1 结构闸授权）：
        //    MCP Gateway 的发现／执行服务与 REST／CLI 同源，保证三协议同一事实（B08 §8）。
        let runtime = CoreRuntime::assemble(repositories, Arc::new(PolicyGate::new()))
            .map_err(|e| AssemblyError::Runtime(e.to_string()))?;

        // 5. 在共享运行入口上安装平台能力（requirement／model／prototype／engineering）：
        //    让 REST／CLI／MCP 三协议经同一执行器驱动真实落库（B08 §6／§291）。
        runtime
            .install_platform_capabilities()
            .map_err(|e| AssemblyError::Runtime(e.to_string()))?;

        Ok(Self {
            _config: runtime_config,
            data_dir,
            admission,
            dispatcher,
            running_processes,
            runtime,
        })
    }

    /// 获取数据目录。
    #[must_use]
    pub fn data_dir(&self) -> &DataDirectory {
        &self.data_dir
    }

    /// 三协议共享的可信受理入口（REST／CLI／MCP 注入同一实例）。
    #[must_use]
    pub fn admission(&self) -> Arc<dyn ExecutionAdmission> {
        Arc::clone(&self.admission) as Arc<dyn ExecutionAdmission>
    }

    /// 持久派发器句柄（宿主用于启动 `recover` 与后台派发循环）。
    #[must_use]
    pub fn dispatcher(&self) -> &Arc<Dispatcher> {
        &self.dispatcher
    }

    /// 共享在飞进程登记表句柄（B09 §4：宿主 Worker 循环 `register`／`complete`，
    /// 派发器 `cancel` 对同一实例 `signal` → 取消能真正终止进程组）。
    #[must_use]
    pub fn running_processes(&self) -> &Arc<RunningProcesses> {
        &self.running_processes
    }

    /// 装配带真实应用服务的 REST 应用状态（B08 §6／§291）。
    ///
    /// 注入的是与 MCP／CLI **同源**的共享入口：
    /// - [`ExecutionAdmission`]：持久有界受理（同一 admission 实例）。
    /// - [`CapabilityExecutionService`]：同步能力执行（requirement/baseline 真实写库）。
    /// - [`RequirementStore`]：真实仓储回读（GET 读侧非投影）。
    /// - [`TracePort`]／[`AuthPort`]：转调真实 traceability／security 的中立端口。
    ///
    /// 审批端口暂不注入（Local 无跨进程审批来源）。
    #[must_use]
    pub fn rest_app_state(&self) -> modlattice_rest::routes::AppState {
        let execution = Arc::new(modlattice_application::CapabilityExecutionService::new(
            Arc::clone(self.runtime.executor()),
        ));
        let requirement_store = Arc::clone(self.runtime.requirement_store());
        let traces = Arc::new(RuntimeTracePort::new(self.runtime.traces())) as Arc<dyn TracePort>;
        let auth = Arc::new(RuntimeAuthPort::new()) as Arc<dyn AuthPort>;
        modlattice_rest::routes::AppState::with_admission(self.admission())
            .with_execution(execution, requirement_store)
            .with_governance(traces, auth)
    }

    /// 构建与本宿主共享同一受理入口的 [`McpGateway`]（B08 §8）。
    ///
    /// Tool 注册表来自共享运行入口的发现服务；执行与受理都是
    /// REST／CLI 使用的同一实例，因此三协议对同一能力产生同一事实。
    ///
    /// # Errors
    ///
    /// 发现服务失败时返回 [`AssemblyError::Discovery`]。
    pub fn mcp_gateway(&self) -> Result<McpGateway, AssemblyError> {
        let registry = McpGateway::build_tool_registry(self.runtime.discovery())
            .map_err(|e| AssemblyError::Discovery(e.to_string()))?;
        let execution = Arc::new(modlattice_application::CapabilityExecutionService::new(
            Arc::clone(self.runtime.executor()),
        ));
        Ok(
            McpGateway::new(Arc::new(registry), execution, McpIdentityResolver::new())
                .with_admission(self.admission()),
        )
    }

    /// 构建挂载在 `/mcp` 的 Remote Streamable HTTP 路由（B08 §8／§9）。
    ///
    /// 默认仅放行 loopback 主机（防 DNS rebinding）；不用 permissive 通配。
    ///
    /// # Errors
    ///
    /// 见 [`LocalInstance::mcp_gateway`]。
    pub fn mcp_router(&self) -> Result<axum::Router, AssemblyError> {
        Ok(modlattice_mcp::protocol::http::build_router(
            self.mcp_gateway()?,
            vec!["127.0.0.1".to_string(), "localhost".to_string()],
            vec![],
        ))
    }

    /// 执行启动前检查。
    #[must_use]
    pub fn preflight_check(&self) -> Vec<String> {
        let mut issues = Vec::new();

        // 检查数据目录结构。
        let missing = self.data_dir.validate_structure();
        issues.extend(missing);

        issues
    }
}

/// 装配错误。
#[derive(Debug)]
pub enum AssemblyError {
    /// 数据目录初始化失败。
    DataDirectory(String),
    /// 配置验证失败。
    ConfigValidation(String),
    /// 存储打开失败。
    Storage(String),
    /// 共享运行入口装配失败。
    Runtime(String),
    /// MCP Tool 注册表发现失败。
    Discovery(String),
}

impl std::fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DataDirectory(msg) => write!(f, "Data directory error: {msg}"),
            Self::ConfigValidation(msg) => write!(f, "Configuration validation failed: {msg}"),
            Self::Storage(msg) => write!(f, "Storage open failed: {msg}"),
            Self::Runtime(msg) => write!(f, "Core runtime assembly failed: {msg}"),
            Self::Discovery(msg) => write!(f, "MCP discovery failed: {msg}"),
        }
    }
}

impl std::error::Error for AssemblyError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::fs;

    #[test]
    fn assemble_creates_data_directory() {
        let tmp = std::env::temp_dir().join("modlattice-local-assembly-test");
        let _ = fs::remove_dir_all(&tmp);

        let config = LocalAssemblyConfig {
            data_dir: tmp.clone(),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        };

        let instance = LocalInstance::assemble(&config).unwrap();
        let issues = instance.preflight_check();
        assert!(issues.is_empty(), "Preflight issues: {issues:?}");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn default_config_has_expected_values() {
        let config = LocalAssemblyConfig::default_local();
        assert_eq!(config.rest_port, Some(3847));
        assert_eq!(config.rest_listen_addr.as_deref(), Some("127.0.0.1"));
    }

    /// B08 §6／§9：装配后的 Local 宿主注入的是真实持久受理入口——
    /// 受理→回读→取消在同一实例上走真实 SQLite，且 REST 状态确实持有该入口。
    #[test]
    fn assembled_admission_round_trips_through_storage() {
        use modlattice_adapter_common::execution_bridge::AdmissionCommand;
        use modlattice_kernel::{ActorId, CorrelationId, EntityId, WorkspaceId};

        let tmp = std::env::temp_dir().join("modlattice-local-assembly-admission");
        let _ = fs::remove_dir_all(&tmp);
        let config = LocalAssemblyConfig {
            data_dir: tmp.clone(),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        };
        let instance = LocalInstance::assemble(&config).unwrap();

        // 宿主暴露的 REST 状态必须持有真实入口（非 None → 不是伪 503 骨架）。
        assert!(
            instance.rest_app_state().admission().is_some(),
            "rest_app_state 必须注入真实受理入口"
        );

        let admission = instance.admission();
        let command = AdmissionCommand {
            capability_id: "generation.run".to_string(),
            capability_version: "1.0.0".to_string(),
            tenant: "acme".to_string(),
            actor_id: ActorId::new(EntityId::now_v7()).to_text(),
            workspace_id: WorkspaceId::new(EntityId::now_v7()).to_text(),
            correlation_id: CorrelationId::new(EntityId::now_v7()).to_text(),
            idempotency_key: None,
            input: serde_json::json!({"target": "app"}),
        };
        let receipt = admission.accept(&command).unwrap();
        assert_eq!(receipt.status, "ACCEPTED");

        let snapshot = admission.status(&receipt.execution_id).unwrap();
        assert_eq!(snapshot.status, "ACCEPTED");
        assert_eq!(snapshot.execution_id, receipt.execution_id);

        // 派发前取消按合法迁移落 REJECTED（B08 §4）。
        let cancelled = admission.cancel(&receipt.execution_id).unwrap();
        assert_eq!(cancelled.status, "REJECTED");
        assert_eq!(
            cancelled.error_code.as_deref(),
            Some(modlattice_runtime::CANCEL_BEFORE_EXECUTION_CODE)
        );

        // 启动恢复在新目录上无遗留 CLAIMED。
        assert_eq!(instance.dispatcher().recover().unwrap(), 0);

        let _ = fs::remove_dir_all(&tmp);
    }

    /// B08 §8／§9：宿主能在同一仓储集合上构建共享受理入口的 MCP Gateway 与
    /// Remote `/mcp` 路由（发现／执行与 REST／CLI 同源）。
    #[test]
    fn assembled_host_builds_mcp_gateway_and_router() {
        let tmp = std::env::temp_dir().join("modlattice-local-assembly-mcp");
        let _ = fs::remove_dir_all(&tmp);
        let config = LocalAssemblyConfig {
            data_dir: tmp.clone(),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        };
        let instance = LocalInstance::assemble(&config).unwrap();

        assert!(
            instance.mcp_gateway().is_ok(),
            "MCP Gateway 应能从共享发现服务构建"
        );
        assert!(instance.mcp_router().is_ok(), "Remote /mcp 路由应能挂载");

        let _ = fs::remove_dir_all(&tmp);
    }
}
