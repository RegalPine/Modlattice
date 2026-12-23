//! 本地装配入口（ARCH-013 §4.2）。
//!
//! 将 SQLite 存储、REST API、CLI 等组件装配为可运行的本地实例。

use std::sync::Arc;

use modlattice_adapter_common::execution_bridge::{BudgetLimits, ExecutionAdmission};
use modlattice_adapter_common::ports::{AuthPort, TracePort};
use modlattice_capability::PolicyGate;
use modlattice_kernel::TenantId;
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
            data_dir: crate::data_dir::default_data_dir(),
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
    /// 宿主租户权威（§十一 A3）：`None` = 无法确立归属，相关作用域端点回 503。
    tenant_authority: Option<TenantId>,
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

/// Local Edition 的宿主租户权威（§十一 A3）。
///
/// Local 形态单用户单宿主，宿主本身就是租户边界。该值同时用于两处：
///
/// - 给同步执行记账补上归属（[`RepositorySet::with_tenant_authority`]）；
/// - 无会话时的 REST 读作用域（`AppState::with_tenant_authority`）。
///
/// 已验证会话若携带别的租户，会话优先（见 REST `resolve_tenant`）。
///
/// 解析失败只可能是本常量被改坏；此时返回 `None`（相关端点回 503）而不是猜一个租户。
#[must_use]
pub fn local_tenant_authority() -> Option<TenantId> {
    TenantId::parse("local")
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
        //    §十一 A3：同时声明宿主租户权威——同步执行写入需要归属，否则单库下写不出
        //    可被任何租户作用域读回的行。
        let tenant_authority = local_tenant_authority();
        let mut repositories = RepositorySet::open_local(&config.data_dir)
            .map_err(|e| AssemblyError::Storage(e.to_string()))?;
        if let Some(tenant) = &tenant_authority {
            repositories = repositories.with_tenant_authority(tenant.clone());
        }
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
            tenant_authority,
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

    /// 宿主租户权威（§十一 A3）：无会话时的读／写作用域租户。
    #[must_use]
    pub fn tenant_authority(&self) -> Option<&TenantId> {
        self.tenant_authority.as_ref()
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

    /// 装配带真实应用服务的 REST 应用状态（B08 §6／§291、B11 剩余 §1）。
    ///
    /// 注入的是与 MCP／CLI **同源**的共享入口：
    /// - [`ExecutionAdmission`]：持久有界受理（同一 admission 实例）。
    /// - `CapabilityExecutionService`：同步能力执行（requirement/baseline 真实写库）。
    /// - `RequirementStore`：真实仓储回读（GET 读侧非投影）。
    /// - [`TracePort`]／[`AuthPort`]：转调真实 traceability／security 的中立端口。
    /// - `ReadModelPorts`：列表／详情／日志／审批四个读侧端口，全部转调
    ///   同一 SQLite 仓储集合（B11 剩余 §1「未接线即未验收」）。
    #[must_use]
    pub fn rest_app_state(&self) -> modlattice_rest::routes::AppState {
        let execution = Arc::new(modlattice_application::CapabilityExecutionService::new(
            Arc::clone(self.runtime.executor()),
        ));
        let requirement_store = Arc::clone(self.runtime.requirement_store());
        let traces = Arc::new(RuntimeTracePort::new(self.runtime.traces())) as Arc<dyn TracePort>;
        let auth = Arc::new(RuntimeAuthPort::new()) as Arc<dyn AuthPort>;
        // 读侧端口与写侧共用同一仓储集合：宿主端点回读到的就是能力调用刚写入的事实。
        let queries = modlattice_runtime::queries::ReadModelPorts::new(&self.runtime);
        let state = modlattice_rest::routes::AppState::with_admission(self.admission())
            .with_execution(execution, requirement_store)
            .with_governance(traces, auth)
            .with_queries(queries.executions, queries.assets)
            .with_approvals(queries.approvals);
        // §十一 A3：把宿主租户权威交给协议层，否则无会话的本地调用没有任何作用域可用。
        match self.tenant_authority.clone() {
            Some(tenant) => state.with_tenant_authority(tenant),
            None => state,
        }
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
        // 稳定 agent 身份：与 `delegate` CLI 签发的委托 id 对齐（否则跨进程无法命中）。
        let identity = McpIdentityResolver::with_actor(self.mcp_agent_id());
        Ok(
            McpGateway::new(Arc::new(registry), self.mcp_execution_service(), identity)
                .with_admission(self.admission()),
        )
    }

    /// 本地稳定的 MCP agent 身份（与数据目录同文件，跨进程幂等）。
    #[must_use]
    pub fn mcp_agent_id(&self) -> modlattice_kernel::ActorId {
        self.data_dir.mcp_agent_id()
    }

    /// §8.2：MCP 专用执行服务——注入委托解析器，仅对受委托主体（McpClient）从
    /// 可信 `delegations` 表解析委托并贴入请求；REST/CLI 路径不注入，行为逐字不变。
    ///
    /// [`mcp_gateway`](Self::mcp_gateway) 与端到端用例共用此入口，保证测试驱动的就是线上链路。
    #[must_use]
    pub fn mcp_execution_service(&self) -> Arc<modlattice_application::CapabilityExecutionService> {
        Arc::new(
            modlattice_application::CapabilityExecutionService::new(Arc::clone(
                self.runtime.executor(),
            ))
            .with_delegation_resolver(self.runtime.delegation_resolver()),
        )
    }

    /// 委托仓储端口（供 `delegate`/`revoke`/`delegations` CLI 与用例签发/撤销）。
    #[must_use]
    pub fn delegations(&self) -> Arc<dyn modlattice_repository::DelegationRepository> {
        self.runtime.delegations()
    }

    /// 共享执行器端口（供用例构造未注入 resolver 的对照执行服务）。
    #[must_use]
    pub fn runtime_executor(&self) -> &Arc<dyn modlattice_capability::CapabilityExecutor> {
        self.runtime.executor()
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

        let acme = modlattice_kernel::TenantId::parse("acme").unwrap();
        let local = modlattice_kernel::TenantId::parse("local").unwrap();
        let snapshot = admission.status(&acme, &receipt.execution_id).unwrap();
        assert_eq!(snapshot.status, "ACCEPTED");
        assert_eq!(snapshot.execution_id, receipt.execution_id);
        // §十一 A3：其它租户不得回读到这条执行（与不存在同形，不泄露存在性）。
        let cross = admission.status(&local, &receipt.execution_id).unwrap_err();
        assert_eq!(
            cross.kind,
            modlattice_adapter_common::execution_bridge::AdmissionErrorKind::NotFound,
            "跨租户回读必须回 NotFound：{cross:?}"
        );

        // 派发前取消按合法迁移落 REJECTED（B08 §4）；跨租户取消同样被拒。
        assert!(
            admission.cancel(&local, &receipt.execution_id).is_err(),
            "非归属租户不得取消他人执行"
        );
        let cancelled = admission.cancel(&acme, &receipt.execution_id).unwrap();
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
