//! 共享运行时装配：仓储集合 + Local／Server 公共装配（完整 P0 收口 B03 第 1 项）。
//!
//! ## 为什么在 runtime 而不是宿主
//!
//! 「打开存储 → 派生注册表／执行记录／证据端口 → 组装 [`ExecutionCoordinator`] →
//! 套上应用层三件套」这段流程，是 Local Edition（CLI／Desktop）、Server Edition（REST）、
//! MCP 宿主**共用**的装配。此前它被复制在 `examples/taskflow` 与
//! `tests/integration.rs` 里各写一遍，一旦执行/权限契约变动就容易漂移。本模块把它
//! 收口成单一权威装配，宿主只提供**业务能力**（Handler／契约清单）与**授权端口**，
//! 不再各自复制装配代码（计划 B03 §1「宿主通过相同服务集合装配，不复制业务规则」）。
//!
//! ## 授权端口的选择（计划 B03 §3）
//!
//! [`CoreRuntime::assemble`] 接受任意 [`PermissionCheckPort`]：
//! - 阶段 1 结构闸 [`PolicyGate`]：R0／R1 放行、R2／R3 需显式授权记录。
//! - [`SecurityAuthorizationPort`]（经 [`security_authorizer`]）：结构闸之上再叠 security 的
//!   RBAC＋ABAC，角色来自**可信主体存储**而非请求体。装配层不硬编码权限体系，
//!   宿主按部署形态选择注入哪个端口。
//!
//! 依赖纪律：装配层只做端口拼装，不写业务规则；`Local` 与 `Server` 均走
//! `modlattice-storage-sqlite`——存储层已收敛为 SQLite-only（PostgreSQL 方案作废，B10），
//! 同一 `assemble` 共用 `RepositorySet` 构造入口。

use std::path::Path;
use std::sync::Arc;

use modlattice_application::{
    BaselineService, CapabilityDiscoveryService, CapabilityExecutionService,
    CapabilityRegistrationService, ModelAssetService, RequirementBaselineService, RequirementStore,
};
use modlattice_capability::{
    CapabilityDefinition, CapabilityError, CapabilityExecutionRequest, CapabilityExecutor,
    CapabilityHandler, CapabilityId, CapabilityInput, CapabilityOutput, CapabilityRegistry,
    CapabilityResult, CapabilityStatus, CapabilityVersion, EvidenceLedger, ExecutionJournal,
    HandlerResolver, PermissionCheckPort, PolicyGate,
};
use modlattice_kernel::TenantId;
use modlattice_repository::{
    ApprovalRepository, BaselineRepository, CapabilityRegistryRepository, ContentStore,
    DelegationRepository, DispatchRepository, EvidenceRepository, ExecutionRepository,
    GenerationRepository, MappingRepository, ModelRepository, ProjectBaselineRepository,
    ProjectRepository, PrototypeRegistryRepository, RepositoryResult, SchemaRepository,
    TraceRepository, ValidationResultRepository, WorkspaceRepository,
};
use modlattice_security::AuthorizationService;
use modlattice_storage_sqlite::SqliteStore;

use crate::capability::taskflow_scene::CoreHandlerInvoker;
use crate::capability::{
    ConsistencyHandler, EngineeringCapabilityHandler, ExecutionCoordinator,
    FormalVerificationHandler, FsirHandler, IncrementalHandler, LanguageAdapterHandler,
    ModelMappingHandler, PrototypeCapabilityHandler, RequirementModelingHandler,
    SchemaContractValidator, SqliteEvidenceLedger, SqliteExecutionJournal, StaticHandlerResolver,
    consistency_catalogue, engineering_catalogue, formal::default_work_root, formal_catalogue,
    fsir_catalogue, incremental_catalogue, model_catalogue, modeling_catalogue,
    persistent_registry, prototype_catalogue, requirement_catalogue,
};
use crate::security_integration::{PrincipalResolver, SecurityAuthorizationPort};
use modlattice_application::verification::VerificationService;
use modlattice_application::verification::budget::EngineGate;

/// 仓储集合：一次装配所需的全部持久化端口。
///
/// 现阶段由 SQLite 承载（Local Edition）。Server Edition 在 B10 用同一装配入口换 PG 实现，
/// `CoreRuntime` 与各服务不感知底层驱动。
#[derive(Clone)]
pub struct RepositorySet {
    store: Arc<SqliteStore>,
    assets: Arc<ModelAssetService>,
    baselines: Arc<BaselineService>,
    requirement_store: Arc<RequirementStore>,
    requirement_baselines: Arc<RequirementBaselineService>,
    /// 宿主租户权威（§十一 A3）：只能由宿主在装配时显式声明，不来自任何协议输入。
    ///
    /// 用途是给**同步执行路径**补写 `executions.tenant_id`（见
    /// [`SqliteExecutionJournal::with_tenant_authority`]）。`None` = 宿主未声明租户归属，
    /// 此时新写入的执行行按无主遗留处理（作用域读不可见），绝不猜一个。
    tenant_authority: Option<TenantId>,
}

impl RepositorySet {
    /// 在指定数据目录上打开 SQLite 仓储集合（ADR-014 存储布局）。
    pub fn open_local(data_dir: &Path) -> RepositoryResult<Self> {
        Ok(Self::build(SqliteStore::open(data_dir).map(Arc::new)?))
    }

    /// 复用既有句柄构造（测试或宿主已持有 store 时）。
    #[must_use]
    pub fn from_store(store: Arc<SqliteStore>) -> Self {
        Self::build(store)
    }

    /// 单一构造点：资产用例与其依赖的四个仓储端口同源于同一个 store。
    fn build(store: Arc<SqliteStore>) -> Self {
        let assets = Arc::new(ModelAssetService::new(
            Arc::clone(&store) as Arc<dyn ModelRepository>,
            Arc::clone(&store) as Arc<dyn SchemaRepository>,
        ));
        let baselines = Arc::new(BaselineService::new(
            Arc::clone(&assets),
            Arc::clone(&store) as Arc<dyn BaselineRepository>,
        ));
        let requirement_store = Arc::new(RequirementStore::new(Arc::clone(&assets)));
        let requirement_baselines = Arc::new(RequirementBaselineService::new(Arc::clone(&assets)));
        Self {
            store,
            assets,
            baselines,
            requirement_store,
            requirement_baselines,
            tenant_authority: None,
        }
    }

    /// 声明宿主自身的租户权威（单租户宿主如 Local Edition 使用）。
    ///
    /// 与 [`Self::open_local`] 分开而不做成参数：多数调用点（测试、CLI）只关心读回
    /// 自己的资产，不需要参与执行归属判定；默认无权威是更安全的形状。
    #[must_use]
    pub fn with_tenant_authority(mut self, tenant: TenantId) -> Self {
        self.tenant_authority = Some(tenant);
        self
    }

    /// 取宿主租户权威（未声明为 `None`）。
    #[must_use]
    pub fn tenant_authority(&self) -> Option<&TenantId> {
        self.tenant_authority.as_ref()
    }

    /// 底层 SQLite 句柄（按表核对证据／重启回读用例需要）。
    #[must_use]
    pub fn store(&self) -> &Arc<SqliteStore> {
        &self.store
    }

    /// Prototype Registry 端口（B06 §1：注册表以 Repository 为权威）。
    #[must_use]
    pub fn prototypes(&self) -> Arc<dyn PrototypeRegistryRepository> {
        Arc::clone(&self.store) as Arc<dyn PrototypeRegistryRepository>
    }

    /// Mapping 端口（B06 §3：Model / Prototype Mapping 分开持久化）。
    #[must_use]
    pub fn mappings(&self) -> Arc<dyn MappingRepository> {
        Arc::clone(&self.store) as Arc<dyn MappingRepository>
    }

    /// Generation 计划/记录端口（B06 §10：生成操作写 DB 索引）。
    #[must_use]
    pub fn generations(&self) -> Arc<dyn GenerationRepository> {
        Arc::clone(&self.store) as Arc<dyn GenerationRepository>
    }

    /// 追溯边端口（B07 §3：追踪边由真实身份产生并可查询回读）。
    #[must_use]
    pub fn traces(&self) -> Arc<dyn TraceRepository> {
        Arc::clone(&self.store) as Arc<dyn TraceRepository>
    }

    /// 项目端口（B07 §7：Project Baseline 真冻结落库）。
    #[must_use]
    pub fn projects(&self) -> Arc<dyn ProjectRepository> {
        Arc::clone(&self.store) as Arc<dyn ProjectRepository>
    }

    /// Project Baseline 冻结端口（B07 §7：整条交付事实冻结落库、可回读）。
    #[must_use]
    pub fn project_baselines(&self) -> Arc<dyn ProjectBaselineRepository> {
        Arc::clone(&self.store) as Arc<dyn ProjectBaselineRepository>
    }

    /// 持久派发队列端口（B08 §1／§2：异步受理任务落库、重启可回读）。
    #[must_use]
    pub fn dispatch(&self) -> Arc<dyn DispatchRepository> {
        Arc::clone(&self.store) as Arc<dyn DispatchRepository>
    }

    /// 执行记录端口（B08 §1：Dispatcher 复用受理身份推进 ACCEPTED→…）。
    #[must_use]
    pub fn executions(&self) -> Arc<dyn ExecutionRepository> {
        Arc::clone(&self.store) as Arc<dyn ExecutionRepository>
    }

    /// 受控内容存储端口（B08 §2：任务正文按内容寻址保存，不落 executions／日志）。
    #[must_use]
    pub fn content(&self) -> Arc<dyn ContentStore> {
        Arc::clone(&self.store) as Arc<dyn ContentStore>
    }

    /// 模型仓储端口（B11 剩余 §1：列表／详情读侧的真实来源）。
    #[must_use]
    pub fn models(&self) -> Arc<dyn ModelRepository> {
        Arc::clone(&self.store) as Arc<dyn ModelRepository>
    }

    /// Schema 仓储端口（B11 剩余 §1：类型契约列表／详情的真实来源）。
    #[must_use]
    pub fn schemas(&self) -> Arc<dyn SchemaRepository> {
        Arc::clone(&self.store) as Arc<dyn SchemaRepository>
    }

    /// Evidence 端口（B11 剩余 §1：执行日志端点只投影真实登记的证据条目，
    /// 不合成日志行）。
    #[must_use]
    pub fn evidences(&self) -> Arc<dyn EvidenceRepository> {
        Arc::clone(&self.store) as Arc<dyn EvidenceRepository>
    }

    /// 审批端口（B10 作废后 SQLite 单库承接 `approvals` 表；B11 剩余 §1 的
    /// approvals 端点唯一数据源）。
    #[must_use]
    pub fn approvals(&self) -> Arc<dyn ApprovalRepository> {
        Arc::clone(&self.store) as Arc<dyn ApprovalRepository>
    }

    /// 工作区端口（B11 剩余 §1：项目详情的根目录来自真实 `workspaces` 行，
    /// 无记录时报「未知」而非填占位路径）。
    #[must_use]
    pub fn workspaces(&self) -> Arc<dyn WorkspaceRepository> {
        Arc::clone(&self.store) as Arc<dyn WorkspaceRepository>
    }

    /// 委托端口（§8.2 委托签发通道：`delegate`/`revoke` CLI 与宿主装配层唯一写入口，
    /// MCP 执行经 [`crate::delegation_bridge::StoreDelegationResolver`] 读回可信委托）。
    #[must_use]
    pub fn delegations(&self) -> Arc<dyn DelegationRepository> {
        Arc::clone(&self.store) as Arc<dyn DelegationRepository>
    }

    /// 验证结果端口（B11 剩余 §1：模型详情的 `validation_status` 唯一真实来源，
    /// 不以固定 PASSED 冒充）。
    #[must_use]
    pub fn validations(&self) -> Arc<dyn ValidationResultRepository> {
        Arc::clone(&self.store) as Arc<dyn ValidationResultRepository>
    }

    /// 模型资产用例（Schema 固定 + 修订写入 + 回读）：全平台唯一的资产写入入口。
    #[must_use]
    pub fn assets(&self) -> &Arc<ModelAssetService> {
        &self.assets
    }

    /// Model Baseline 冻结用例。
    #[must_use]
    pub fn baselines(&self) -> &Arc<BaselineService> {
        &self.baselines
    }

    /// 需求资产仓储注入用例。
    #[must_use]
    pub fn requirement_store(&self) -> &Arc<RequirementStore> {
        &self.requirement_store
    }

    /// Requirement Baseline 冻结用例。
    #[must_use]
    pub fn requirement_baselines(&self) -> &Arc<RequirementBaselineService> {
        &self.requirement_baselines
    }

    fn registry_repo(&self) -> Arc<dyn CapabilityRegistryRepository> {
        Arc::clone(&self.store) as Arc<dyn CapabilityRegistryRepository>
    }

    fn execution_repo(&self) -> Arc<dyn ExecutionRepository> {
        Arc::clone(&self.store) as Arc<dyn ExecutionRepository>
    }

    fn evidence_repo(&self) -> Arc<dyn EvidenceRepository> {
        Arc::clone(&self.store) as Arc<dyn EvidenceRepository>
    }
}

/// 装配后的公共运行入口：协调器 + 应用层三件套 + 仓储集合。
///
/// 不含任何宿主专有语义（能力清单、Handler 由宿主经 [`CoreRuntime::publish`] 注入），
/// 因此 CLI／REST／MCP／Desktop 都能以同一实例驱动执行、发现与登记。
pub struct CoreRuntime {
    repositories: RepositorySet,
    coordinator: ExecutionCoordinator,
    registration: CapabilityRegistrationService,
    discovery: CapabilityDiscoveryService,
    execution: CapabilityExecutionService,
}

impl CoreRuntime {
    /// 用给定仓储集合与授权端口装配。契约校验统一注入 Schema 引擎
    /// （[`SchemaContractValidator`]），不再退回结构级子集。
    pub fn assemble(
        repositories: RepositorySet,
        authorizer: Arc<dyn PermissionCheckPort>,
    ) -> CapabilityResult<Self> {
        let registry = persistent_registry(repositories.registry_repo());
        // 同步执行记账带上宿主租户权威（§十一 A3）：SQLite 单库无 RLS 兜底，
        // 无归属的行无法经协议层读回，因此归属必须在写入侧就确定。
        let mut journal = SqliteExecutionJournal::new(repositories.execution_repo());
        if let Some(tenant) = repositories.tenant_authority().cloned() {
            journal = journal.with_tenant_authority(tenant);
        }
        let journal = Arc::new(journal);
        let ledger = Arc::new(SqliteEvidenceLedger::new(repositories.evidence_repo()));
        let coordinator = ExecutionCoordinator::builder(
            registry,
            Arc::new(StaticHandlerResolver::new()),
            Arc::clone(&journal) as Arc<dyn ExecutionJournal>,
            ledger as Arc<dyn EvidenceLedger>,
            authorizer,
        )
        .contracts(Arc::new(SchemaContractValidator::new()))
        .build()?;
        let registration = CapabilityRegistrationService::new(Arc::clone(coordinator.registry()));
        let discovery = CapabilityDiscoveryService::new(Arc::clone(coordinator.registry()));
        let execution = CapabilityExecutionService::new(Arc::clone(coordinator.executor()));
        Ok(Self {
            repositories,
            coordinator,
            registration,
            discovery,
            execution,
        })
    }

    /// 在指定数据目录上以阶段 1 结构闸装配（最省心的默认路径，与旧宿主行为一致）。
    ///
    /// 存储打开失败与端口装配失败统一以 [`CapabilityError`] 上报（库错误经
    /// `to_domain_error → lift_domain_error` 归一，不再区分两个错误域）。
    pub fn local_with_policy_gate(data_dir: &Path) -> CapabilityResult<Self> {
        let repositories = RepositorySet::open_local(data_dir)
            .map_err(|err| modlattice_capability::lift_domain_error(&err.to_domain_error()))?;
        Self::assemble(repositories, Arc::new(PolicyGate::new()))
    }

    /// 注册表端口（发现／登记共用同一实例）。
    #[must_use]
    pub fn registry(&self) -> &Arc<dyn CapabilityRegistry> {
        self.coordinator.registry()
    }

    /// 执行端口。
    #[must_use]
    pub fn executor(&self) -> &Arc<dyn CapabilityExecutor> {
        self.coordinator.executor()
    }

    /// 协调器（发布能力／Handler 绑定的入口）。
    #[must_use]
    pub fn coordinator(&self) -> &ExecutionCoordinator {
        &self.coordinator
    }

    /// 登记服务（状态推进写入入口）。
    #[must_use]
    pub fn registration(&self) -> &CapabilityRegistrationService {
        &self.registration
    }

    /// 发现服务（不猜版本的读取入口）。
    #[must_use]
    pub fn discovery(&self) -> &CapabilityDiscoveryService {
        &self.discovery
    }

    /// 执行服务（携带版本必填的统一能力入口）。
    #[must_use]
    pub fn execution(&self) -> &CapabilityExecutionService {
        &self.execution
    }

    /// 仓储集合（重启回读、按表核对时使用）。
    #[must_use]
    pub fn repositories(&self) -> &RepositorySet {
        &self.repositories
    }

    /// 底层 SQLite 句柄。
    #[must_use]
    pub fn store(&self) -> &Arc<SqliteStore> {
        self.repositories.store()
    }

    /// 委托解析端口（§8.2 委托签发通道）：把可信 `delegations` 表适配为
    /// [`modlattice_capability::DelegationResolver`]，供宿主注入 MCP 专用的
    /// [`CapabilityExecutionService`]（`with_delegation_resolver`）。REST/CLI 不注入即为 `None` 行为。
    #[must_use]
    pub fn delegation_resolver(&self) -> Arc<dyn modlattice_capability::DelegationResolver> {
        Arc::new(crate::delegation_bridge::StoreDelegationResolver::new(
            self.repositories.delegations(),
        ))
    }

    /// 委托仓储端口（§8.2：`delegate`/`revoke` 签发与撤销的唯一可信写入入口）。
    #[must_use]
    pub fn delegations(&self) -> Arc<dyn DelegationRepository> {
        self.repositories.delegations()
    }

    /// Prototype Registry 端口（宿主据此发布 `prototype.*` 能力，B06 §1）。
    #[must_use]
    pub fn prototypes(&self) -> Arc<dyn PrototypeRegistryRepository> {
        self.repositories.prototypes()
    }

    /// Mapping 端口（Model / Prototype Mapping 分开持久化，B06 §3）。
    #[must_use]
    pub fn mappings(&self) -> Arc<dyn MappingRepository> {
        self.repositories.mappings()
    }

    /// Generation 计划/记录端口（B06 §10）。
    #[must_use]
    pub fn generations(&self) -> Arc<dyn GenerationRepository> {
        self.repositories.generations()
    }

    /// 追溯边端口（B07 §3）。
    #[must_use]
    pub fn traces(&self) -> Arc<dyn TraceRepository> {
        self.repositories.traces()
    }

    /// 项目端口（B07 §7）。
    #[must_use]
    pub fn projects(&self) -> Arc<dyn ProjectRepository> {
        self.repositories.projects()
    }

    /// Project Baseline 冻结端口（B07 §7：供宿主/示例驱动真冻结落库与回读）。
    #[must_use]
    pub fn project_baselines(&self) -> Arc<dyn ProjectBaselineRepository> {
        self.repositories.project_baselines()
    }

    /// 执行记录端口（B11 剩余 §1：宿主读侧列表／详情的真实来源）。
    #[must_use]
    pub fn executions(&self) -> Arc<dyn ExecutionRepository> {
        self.repositories.executions()
    }

    /// 受控内容存储端口（B11 剩余 §1：执行日志正文按摘要回读）。
    #[must_use]
    pub fn content(&self) -> Arc<dyn ContentStore> {
        self.repositories.content()
    }

    /// 模型仓储端口（B11 剩余 §1）。
    #[must_use]
    pub fn models(&self) -> Arc<dyn ModelRepository> {
        self.repositories.models()
    }

    /// Schema 仓储端口（B11 剩余 §1）。
    #[must_use]
    pub fn schemas(&self) -> Arc<dyn SchemaRepository> {
        self.repositories.schemas()
    }

    /// Evidence 端口（B11 剩余 §1）。
    #[must_use]
    pub fn evidences(&self) -> Arc<dyn EvidenceRepository> {
        self.repositories.evidences()
    }

    /// 审批端口（B11 剩余 §1：approvals 端点的真实数据源）。
    #[must_use]
    pub fn approvals(&self) -> Arc<dyn ApprovalRepository> {
        self.repositories.approvals()
    }

    /// 工作区端口（B11 剩余 §1：项目详情根目录的真实数据源）。
    #[must_use]
    pub fn workspaces(&self) -> Arc<dyn WorkspaceRepository> {
        self.repositories.workspaces()
    }

    /// 验证结果端口（B11 剩余 §1：模型验证状态的真实数据源）。
    #[must_use]
    pub fn validations(&self) -> Arc<dyn ValidationResultRepository> {
        self.repositories.validations()
    }

    /// 模型资产用例（供宿主直接驱动资产写入与回读）。
    #[must_use]
    pub fn assets(&self) -> &Arc<ModelAssetService> {
        self.repositories.assets()
    }

    /// Model Baseline 冻结用例。
    #[must_use]
    pub fn baselines(&self) -> &Arc<BaselineService> {
        self.repositories.baselines()
    }

    /// 需求资产仓储注入用例。
    #[must_use]
    pub fn requirement_store(&self) -> &Arc<RequirementStore> {
        self.repositories.requirement_store()
    }

    /// Requirement Baseline 冻结用例。
    #[must_use]
    pub fn requirement_baselines(&self) -> &Arc<RequirementBaselineService> {
        self.repositories.requirement_baselines()
    }

    /// 场景能力委托核心 Handler 的执行桥（计划 B04 §5：场景不新建入口，必经核心一层）。
    #[must_use]
    pub fn scene_invoker(&self) -> Arc<dyn CoreHandlerInvoker> {
        Arc::new(ResolverCoreInvoker::new(Arc::clone(
            self.coordinator.handlers(),
        )))
    }

    /// 登记契约并绑定 Handler（先绑定后登记，序见 [`ExecutionCoordinator::publish`]）。
    pub fn publish(
        &self,
        definition: &CapabilityDefinition,
        handler: Arc<dyn CapabilityHandler>,
    ) -> CapabilityResult<modlattice_capability::Registration> {
        self.coordinator.publish(definition, handler)
    }

    /// 装配平台核心能力：把 requirement / model / prototype / engineering 四条
    /// 目录登记、绑定 Handler 并推进到 `Active`（完整 P0 收口 B08 §6／§10）。
    ///
    /// 为什么由 runtime 而不是宿主承担：能力 Handler 与仓储用例都在平台核心内
    /// （[`RepositorySet`]），宿主只提供部署形态与授权端口；把这段登记收口成
    /// 单一入口，CLI／REST／MCP／Desktop 才能在**同一实例**上调用同一批真实能力，
    /// 从而「三种协议完成相同操作并回读同一事实」（B08 验收）。
    ///
    /// 幂等：重启后持久注册表已有同名契约，`ensure_active` 只在缺失或未到
    /// `Active` 时推进状态，不重复登记、不把已产生执行记录的终态改回草稿。
    pub fn install_platform_capabilities(&self) -> CapabilityResult<()> {
        for spec in requirement_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(RequirementModelingHandler::with_store(
                spec,
                Arc::clone(self.repositories.requirement_store()),
                Arc::clone(self.repositories.requirement_baselines()),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        for spec in model_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(ModelMappingHandler::with_baselines_and_traces(
                spec,
                Arc::clone(self.repositories.baselines()),
                self.repositories.traces(),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        // MDP4-01：语言 Adapter 三条能力（目录／嗅探／解析）走同一条注册链，
        // 解析实现住在 `modlattice-model::language`，装配层只做契约转换（MC-05）。
        // 三语言 Adapter 内置于同一进程（IMPL-05 §12.1），无插件／隔离子系统。
        let adapter_registry = LanguageAdapterHandler::builtin_registry();
        for spec in modeling_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(LanguageAdapterHandler::with_registry(
                spec,
                Arc::clone(&adapter_registry),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        // MDP5-03：跨模型一致性能力走独立登记表（不回填 P2/P4 契约快照）。
        // MDP5-04：一致性检查完成后写 ValidatedBy 追溯边，故注入追溯端口。
        for spec in consistency_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(ConsistencyHandler::with_traces(
                spec,
                self.repositories.traces(),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        for spec in prototype_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(PrototypeCapabilityHandler::with_registry(
                spec,
                self.prototypes(),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        for spec in engineering_catalogue() {
            let definition = spec.definition()?;
            let handler =
                Arc::new(EngineeringCapabilityHandler::new(spec)) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        // FVP4-05/06：注册唯一 `model.verify.formal`（REST/CLI/MCP 经同一 CapabilityExecutionService
        // 自动同源，计划 D3）。装配期探测 z3，缺引擎注入 UnavailableEngine（能力仍 Active、诚实 NOT_EXECUTED）。
        let fv_work_root = default_work_root();
        let fv_service = Arc::new(VerificationService::new(
            FormalVerificationHandler::build_engine(&fv_work_root),
            EngineGate::new(2),
            None,
        ));
        for spec in formal_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(FormalVerificationHandler::with_service(
                spec,
                Arc::clone(&fv_service),
                fv_work_root.clone(),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        // MODEL-P6（MDP6-01/02/03）：FSIR 能力走独立登记表（OCP，不回填 P2/P5 契约快照）。
        // 只产 FSIR 语义对象与 obligations[]；求解执行汇入既有 model.verify.formal（上方已注册），
        // 零第二套引擎路径。VALIDATED/ACTIVE 映射需落 ValidatedBy 追溯边，故注入追溯端口。
        for spec in fsir_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(FsirHandler::with_traces(spec, self.repositories.traces()))
                as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        // MODEL-P7（MDP7-02）：增量失效能力走独立登记表（OCP）。复用 traceability::ImpactAnalyzer
        // 取受影响集，model 侧纯规则映射处置，触发项落 invalidate_relationship——零第二套图算法、
        // 零第二套引擎路径（求解仍汇入既有 model.verify.formal，上方已注册）。需追溯端口。
        for spec in incremental_catalogue() {
            let definition = spec.definition()?;
            let handler = Arc::new(IncrementalHandler::with_traces(
                spec,
                self.repositories.traces(),
            )) as Arc<dyn CapabilityHandler>;
            self.ensure_active(&definition, handler)?;
        }
        Ok(())
    }

    /// 绑定 Handler 并把契约推进到 `Active`。
    ///
    /// 区分两种入口：全新契约走 [`ExecutionCoordinator::publish`]（绑定 Handler + 以
    /// Draft 登记）再逐级推进；重启场景持久注册表已有同名契约，`publish` 会在登记
    /// 侧冲突，故只重绑进程内 Handler（`StaticHandlerResolver` 每进程都是新的），
    /// 再把状态推进到 `Active`；已是 `Active` 则幂等返回。非法终态不重新上线。
    fn ensure_active(
        &self,
        definition: &CapabilityDefinition,
        handler: Arc<dyn CapabilityHandler>,
    ) -> CapabilityResult<()> {
        let id = definition.capability_id().clone();
        let version = definition.version();
        let existing = self
            .registration()
            .registration(&id, version)
            .map_err(|err| CapabilityError::from_domain_error(&err.source))?;
        match existing {
            None => {
                self.coordinator().publish(definition, handler)?;
                self.advance(
                    &id,
                    version,
                    CapabilityStatus::Draft,
                    CapabilityStatus::Registered,
                )?;
                self.advance(
                    &id,
                    version,
                    CapabilityStatus::Registered,
                    CapabilityStatus::Active,
                )
            }
            Some(stored) => {
                // 注册表已有行：重绑进程内 Handler，不重复登记。
                self.coordinator()
                    .handlers()
                    .register(&id, version, handler)?;
                match stored.definition.status() {
                    CapabilityStatus::Active => Ok(()),
                    CapabilityStatus::Registered => self.advance(
                        &id,
                        version,
                        CapabilityStatus::Registered,
                        CapabilityStatus::Active,
                    ),
                    CapabilityStatus::Draft => {
                        self.advance(
                            &id,
                            version,
                            CapabilityStatus::Draft,
                            CapabilityStatus::Registered,
                        )?;
                        self.advance(
                            &id,
                            version,
                            CapabilityStatus::Registered,
                            CapabilityStatus::Active,
                        )
                    }
                    other => Err(CapabilityError::conflict(
                        true,
                        format!("能力 {id} v{version} 处于 {other:?}，不予重新上线"),
                    )),
                }
            }
        }
    }

    fn advance(
        &self,
        id: &CapabilityId,
        version: CapabilityVersion,
        from: CapabilityStatus,
        to: CapabilityStatus,
    ) -> CapabilityResult<()> {
        self.registration()
            .transition(id, version, from, to)
            .map_err(|err| CapabilityError::from_domain_error(&err.source))?;
        Ok(())
    }

    /// 一次能力调用（原样转给执行器；身份只来自传入的 [`CapabilityExecutionRequest`]
    /// 所属执行上下文，装配层不加判定）。
    pub fn execute(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        request: &CapabilityExecutionRequest,
    ) -> CapabilityResult<modlattice_capability::CapabilityExecutionResult> {
        self.coordinator.execute(context, request)
    }
}

/// 场景侧委托端口 [`CoreHandlerInvoker`] 的装配实现：按能力 ID 精确定位核心 Handler 并调用。
///
/// 为什么走核心 **Handler** 而不是再套一次 Executor：场景能力本身就是一次 Executor 调用
/// （外层已写执行记录与证据），在 Handler 内再进 Executor 会同线程递归占用绑定表与账本端口；
/// 而架构门禁要的形状正是「必经核心 Handler 一层」——委托目标是核心能力的实现，
/// 场景侧拿不到仓储端口，也就无法形成旁路写入。
pub struct ResolverCoreInvoker {
    handlers: Arc<StaticHandlerResolver>,
}

impl ResolverCoreInvoker {
    /// 以装配期的 Handler 绑定表构造。
    #[must_use]
    pub fn new(handlers: Arc<StaticHandlerResolver>) -> Self {
        Self { handlers }
    }
}

impl CoreHandlerInvoker for ResolverCoreInvoker {
    fn invoke(
        &self,
        capability_id: &str,
        contract_version: &str,
        context: &modlattice_kernel::ExecutionContext,
        input: &serde_json::Value,
    ) -> CapabilityResult<serde_json::Value> {
        let id = CapabilityId::parse(capability_id)
            .map_err(|err| CapabilityError::from_domain_error(&err))?;
        let version = CapabilityVersion::parse(contract_version)
            .map_err(|err| CapabilityError::from_domain_error(&err))?;
        let handler = self.handlers.resolve(&id, version)?;
        let output: CapabilityOutput =
            handler.execute(context, CapabilityInput::new(input.clone()))?;
        Ok(output.as_value().clone())
    }
}

/// 从可信主体解析器装配统一授权端口（RBAC＋ABAC 桥，计划 B03 §3 的落点）。
///
/// 桥内部先过阶段 1 结构闸再走 security 授权服务；解析不到主体的调用一律 Default Deny。
/// 这把「角色来自可信存储、不来自请求体」这一约束实际接进执行器，而非停留在注释。
#[must_use]
pub fn security_authorizer(resolver: Arc<dyn PrincipalResolver>) -> Arc<dyn PermissionCheckPort> {
    Arc::new(SecurityAuthorizationPort::new(
        AuthorizationService::new(),
        resolver,
    ))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

    use modlattice_capability::{
        CapabilityCategory, CapabilityInput, CapabilityOutput, CapabilityProvenance,
        CapabilityStatus, CapabilityVersion, ExecutionMode, IdempotencyPolicy, RiskLevel,
        SideEffect, TimeoutPolicy,
    };
    use modlattice_kernel::{
        ActorId, CorrelationId, EntityId, PrincipalId, Timestamp, WorkspaceId,
    };
    use modlattice_security::{Role, RoleAssignment, RoleScope};

    use super::*;

    const CAPABILITY: &str = "assembly.echo";
    const HANDLER: &str = "svc.assembly.echo.v1";
    const VERSION: &str = "1.0.0";

    /// 进程内临时数据目录（不引入 `tempfile` 依赖，与既有运行测试同口径）。
    struct TempDir {
        path: std::path::PathBuf,
    }

    impl TempDir {
        fn new(tag: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "modlattice-assembly-{}-{tag}-{n}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).expect("临时目录可建");
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    /// 只记录被调用次数的桩 Handler，不参与任何安全判定。
    struct CountingHandler {
        calls: Arc<AtomicU32>,
    }

    impl CapabilityHandler for CountingHandler {
        fn capability_id(&self) -> &str {
            CAPABILITY
        }

        fn handler_id(&self) -> &str {
            HANDLER
        }

        fn execute(
            &self,
            _context: &modlattice_kernel::ExecutionContext,
            input: CapabilityInput,
        ) -> CapabilityResult<CapabilityOutput> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            CapabilityOutput::object(serde_json::json!({
                "echo": input.as_value().clone()
            }))
        }
    }

    /// 一份合法的只读 R0 模型查询契约：供授权端口在结构闸上放行、由 RBAC 裁决。
    fn definition() -> CapabilityDefinition {
        CapabilityDefinition::builder(
            modlattice_capability::CapabilityId::parse(CAPABILITY).unwrap(),
            "装配自检",
            "共享装配回归用最小契约",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(serde_json::json!({"type": "object"}))
        .output_schema(serde_json::json!({"type": "object"}))
        .risk_level(RiskLevel::R0)
        .permission_requirement("model:read")
        .execution_mode(ExecutionMode::Synchronous)
        .idempotency(IdempotencyPolicy::None)
        .timeout_policy(TimeoutPolicy::new(5_000).unwrap())
        .status(CapabilityStatus::Active)
        .side_effect(SideEffect::ReadOnly)
        .provenance(CapabilityProvenance::ImplementationOnly)
        .build()
        .unwrap()
    }

    fn context(actor: ActorId, workspace: WorkspaceId) -> modlattice_kernel::ExecutionContext {
        modlattice_kernel::ExecutionContext::start(
            actor,
            modlattice_kernel::ActorType::User,
            workspace,
            CorrelationId::new(EntityId::now_v7()),
        )
    }

    /// 装配共享运行入口 → 登记并激活只读能力 → 经统一入口调用成功并留下可回读执行。
    #[test]
    fn local_assembly_publishes_and_executes_through_shared_runtime() {
        let dir = TempDir::new("publish");
        let runtime = CoreRuntime::local_with_policy_gate(dir.path()).expect("SQLite 装配应成功");
        let calls = Arc::new(AtomicU32::new(0));
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&calls),
        });
        let def = definition();
        runtime
            .publish(&def, handler as Arc<dyn CapabilityHandler>)
            .expect("绑定+登记应成功");
        // 定义声明为 ACTIVE，登记即可执行（无需再走 Draft→Registered→Active）。

        let actor = ActorId::new(EntityId::now_v7());
        let request =
            CapabilityExecutionRequest::new(CAPABILITY, VERSION, serde_json::json!({"q": 1}), None)
                .unwrap();
        let result = runtime
            .execute(
                &context(actor, WorkspaceId::new(EntityId::now_v7())),
                &request,
            )
            .expect("执行应有结论");
        assert_eq!(
            result.status,
            modlattice_capability::ExecutionStatus::Succeeded,
            "{:?}",
            result.error
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1, "Handler 恰被调用一次");
    }

    /// 把 [`SecurityAuthorizationPort`] 接进实际装配：未映射主体在调用 Handler 前即被拒。
    #[test]
    fn security_authorizer_wired_into_runtime_denies_unmapped_actor() {
        let dir = TempDir::new("sec-deny");
        let resolver = Arc::new(crate::security_integration::InMemoryPrincipalResolver::new());
        let runtime = CoreRuntime::assemble(
            RepositorySet::open_local(dir.path()).unwrap(),
            security_authorizer(resolver),
        )
        .expect("装配应成功");
        let calls = Arc::new(AtomicU32::new(0));
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&calls),
        });
        let def = definition();
        runtime
            .publish(&def, handler as Arc<dyn CapabilityHandler>)
            .unwrap();

        let stranger = ActorId::new(EntityId::now_v7());
        let request =
            CapabilityExecutionRequest::new(CAPABILITY, VERSION, serde_json::json!({"q": 1}), None)
                .unwrap();
        let result = runtime
            .execute(
                &context(stranger, WorkspaceId::new(EntityId::now_v7())),
                &request,
            )
            .expect("执行应有结论");
        assert_eq!(
            result.status,
            modlattice_capability::ExecutionStatus::Rejected,
            "未映射主体必须被拒：{:?}",
            result.status
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0, "拒绝不得触达 Handler");
    }

    /// 已认证且持范围相符角色的主体经桥放行（角色来自可信解析器，非请求自报）。
    #[test]
    fn security_authorizer_grants_mapped_editor_for_read() {
        let dir = TempDir::new("sec-grant");
        let actor = ActorId::new(EntityId::now_v7());
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let principal = PrincipalId::generate();
        let resolver = Arc::new(
            crate::security_integration::InMemoryPrincipalResolver::new().with_principal(
                actor,
                principal,
                vec![Role::ProjectEditor],
                vec![RoleAssignment {
                    assignment_id: "ra-asm".to_string(),
                    principal_id: principal,
                    role: Role::ProjectEditor,
                    scope: RoleScope::Workspace(workspace),
                    granted_at: Timestamp::now_utc(),
                    expires_at: None,
                }],
            ),
        );
        let runtime = CoreRuntime::assemble(
            RepositorySet::open_local(dir.path()).unwrap(),
            security_authorizer(resolver),
        )
        .unwrap();
        let calls = Arc::new(AtomicU32::new(0));
        let handler = Arc::new(CountingHandler {
            calls: Arc::clone(&calls),
        });
        let def = definition();
        runtime
            .publish(&def, handler as Arc<dyn CapabilityHandler>)
            .unwrap();

        let request =
            CapabilityExecutionRequest::new(CAPABILITY, VERSION, serde_json::json!({"q": 1}), None)
                .unwrap();
        let result = runtime
            .execute(&context(actor, workspace), &request)
            .expect("执行应有结论");
        assert_eq!(
            result.status,
            modlattice_capability::ExecutionStatus::Succeeded,
            "已授权主体应放行：{:?}",
            result.error
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
