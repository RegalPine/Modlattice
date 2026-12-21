//! 中立读侧端口（B11 剩余 §1：Local 宿主列表／详情／日志接线）。
//!
//! ## 为什么再开一层端口
//!
//! `modlattice-rest` 受依赖门禁约束（MLT-IMPL-02 §5.3、`scripts/deps-check.py`
//! 「协议适配器必须经过 application，不得直接持业务仓储」）不得引用
//! `modlattice-repository`／`modlattice-storage-sqlite`。而 `GET /executions`、
//! `GET /projects` 一列读侧端点的真实数据源恰恰在仓储里。与 [`crate::ports`]
//! 的 `TracePort`／`AuthPort` 同一手法：本层定义**中立 trait + 中立视图**，由宿主
//! （Local／Server）在装配时实现并注入，实现内部转调真实仓储。协议层因此拿不到
//! 领域类型，也无法在三个宿主里各写一份查询语义。
//!
//! ## 纪律
//!
//! - 视图字段与工作台 TS 契约（`apps/workbench/src/api/contracts.ts`）逐字段对齐，
//!   避免「前端读的字段后端没投影」这类假接线。
//! - `total_count` 必须是真实计数：适配器未提供计数时端口返回
//!   [`PageEnvelope::unknown_total`]，协议层据此报「总数未知」，不得用
//!   `offset + items.len()` 冒充（那会把页码编出来）。
//! - 端口不做权限判定，但必须接受作用域参数（tenant／workspace）：SQLite 单库
//!   已无数据库层 RLS 兜底，越权拒绝只能在实现里下推到查询条件。
//!   §十一 A3 已把执行读侧的租户作用域从「文档约定」升为**签名强制**（[`ReadScope`]）。

use serde::{Deserialize, Serialize};

use modlattice_kernel::TenantId;

/// 读侧作用域（§十一 A3：单库形态下跨租户隔离的唯一防线）。
///
/// 为什么它是**必选参数**而不是 [`ExecutionListQuery`] 的一个可选字段：存储收敛为
/// SQLite 单库后，数据库层 RLS 兜底随 B10 作废移除（计划 §一 明确接受的缺口），
/// 「筛不筛租户」只剩端口实现这一道关卡。把作用域放进可选过滤条件里，调用方
/// 忘传就是全表可读；放在签名上则无法忘记。
///
/// 协议层的租户值只能来自**已验证会话**或**宿主自身配置**：请求头 `x-tenant`
/// 属客户端自报，不构成信任（计划 §五 B03／§十二 安全条款）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadScope {
    /// 读取方所属租户。
    pub tenant: TenantId,
}

impl ReadScope {
    /// 以已知租户构造作用域。
    #[must_use]
    pub fn new(tenant: TenantId) -> Self {
        Self { tenant }
    }
}

use modlattice_capability::CapabilityError;

/// 中立分页请求（1 起算页码，与 REST `PaginationParams` 口径一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct PageQuery {
    /// 页码（从 1 开始）。
    pub page: u32,
    /// 每页条数（宿主侧仍有上界约束）。
    pub page_size: u32,
}

/// 中立分页结果。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PageEnvelope<T> {
    /// 本页数据。
    pub items: Vec<T>,
    /// 当前页码。
    pub page: u32,
    /// 每页条数。
    pub page_size: u32,
    /// 真实总数；`None` = 适配器未计数（协议层须如实报「未知」，不得推算）。
    pub total_count: Option<u64>,
    /// 是否还有下一页（适配器多取一行判定，与总数无关）。
    pub has_more: bool,
}

impl<T> PageEnvelope<T> {
    /// 由实现方构造已知总数的结果。
    #[must_use]
    pub fn with_total(items: Vec<T>, page: PageQuery, total_count: u64, has_more: bool) -> Self {
        Self {
            items,
            page: page.page,
            page_size: page.page_size,
            total_count: Some(total_count),
            has_more,
        }
    }

    /// 由实现方构造「总数未知」的结果（不提供伪造值）。
    #[must_use]
    pub fn unknown_total(items: Vec<T>, page: PageQuery, has_more: bool) -> Self {
        Self {
            items,
            page: page.page,
            page_size: page.page_size,
            total_count: None,
            has_more,
        }
    }
}

/// 执行列表过滤条件（字段全空 = 无附加约束）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExecutionListQuery {
    /// 按能力 ID 精确匹配。
    pub capability_id: Option<String>,
    /// 按状态精确匹配（十一态词表文本；实现方须拒绝未定义取值而非当作无约束）。
    pub status: Option<String>,
}

/// 执行摘要视图。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExecutionSummaryView {
    /// 执行 ID。
    pub id: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 能力版本。
    pub capability_version: String,
    /// 执行状态（十一态之一）。
    pub status: String,
}

/// 执行日志条目。
///
/// 只有真实落库的事实才能成为一条日志：Worker 侧保存的是有界截断的输出摘要与
/// 证据条目，端口据此投影，不合成时间戳或消息文本。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExecutionLogView {
    /// 事实发生时间（RFC 3339）。
    pub timestamp: String,
    /// 级别（INFO／WARN／ERROR，来自证据类型或输出截断标记）。
    pub level: String,
    /// 消息（真实引用文本：证据身份、产物摘要或存储引用）。
    pub message: String,
}

/// 执行读侧端口：由宿主转调 `ExecutionRepository`／`EvidenceRepository`／`ContentStore`。
///
/// 每个方法都强制携带 [`ReadScope`]：本端口是协议层看执行的**唯一**入口，
/// 不给它留「不带租户就能读」的旁路（仓储侧仍有无作用域的 `get`／`list`，
/// 那些只供启动恢复与 Worker 领取等控制路径使用，不由本端口可达）。
pub trait ExecutionQueryPort: Send + Sync {
    /// 条件分页列出**本租户**的执行记录（约束下推到查询，不取全量再内存筛）。
    fn list(
        &self,
        scope: &ReadScope,
        query: &ExecutionListQuery,
        page: PageQuery,
    ) -> Result<PageEnvelope<ExecutionSummaryView>, CapabilityError>;

    /// 读取一次执行的真实日志事实。执行不存在**或不属于本租户** → `NotFound`
    /// （跨租户不得返回 403，那会把「该身份存在」泄露给越权方）。
    fn logs(
        &self,
        scope: &ReadScope,
        execution_id: &str,
        page: PageQuery,
    ) -> Result<PageEnvelope<ExecutionLogView>, CapabilityError>;
}

/// 项目摘要视图。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectSummaryView {
    /// 项目 ID。
    pub id: String,
    /// 项目名称。
    pub name: String,
    /// 描述。
    pub description: Option<String>,
    /// 创建时间（RFC 3339）。
    pub created_at: String,
    /// 更新时间（RFC 3339）。
    pub updated_at: String,
}

/// 项目详情视图。
///
/// 字段只取 `ProjectRecord` 与其关联 `WorkspaceRecord` 里真实存在的列：旧骨架里的
/// `model_count`／`schema_count` 在仓储侧没有任何可查询的来路（models 表无
/// project 列），保留它们只能靠编数字，故删除而非置零（B11 剩余 §1「不得以
/// mock 页面充数」）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectDetailView {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: ProjectSummaryView,
    /// 生命周期状态（ACTIVE／ARCHIVED／DELETED 等真实词表文本）。
    pub lifecycle_status: String,
    /// 主模型身份（未绑定为 `None`）。
    pub primary_model_id: Option<String>,
    /// 当前活跃基线（未冻结为 `None`）。
    pub active_baseline_id: Option<String>,
    /// 关联工作区根目录（无工作区记录为 `None`，不填占位路径）。
    pub root_path: Option<String>,
}

/// 模型摘要视图。
///
/// 旧契约里的 `version` 字段在仓储侧无对应列：`ModelSummary` 只有
/// `current_revision`（RevisionId 指针）与 `revision_count`（JOIN 计数）。把
/// RevisionId 当版本号展示会误导调用方以为模型有 SemVer 语义，故两个真实字段
/// 分开给出（B11 剩余 §1）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ModelSummaryView {
    /// 模型 ID。
    pub id: String,
    /// 模型名称。
    pub name: String,
    /// 模型类型键。
    pub model_type: String,
    /// 关联 Schema 标识。
    pub schema_id: String,
    /// 生命周期状态（DRAFT／…／ARCHIVED）。
    pub status: String,
    /// 当前修订身份（无已提交修订为 `None`）。
    pub current_revision_id: Option<String>,
    /// 修订总数（真实计数，来自列表投影的 JOIN 计数）。
    pub revision_count: u64,
    /// 创建时间（RFC 3339）。
    pub created_at: String,
    /// 更新时间（RFC 3339）。
    pub updated_at: String,
}

/// 模型详情视图。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ModelDetailView {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: ModelSummaryView,
    /// 当前修订的模型内容（真实回读，非占位）。
    pub content: serde_json::Value,
    /// 验证状态（`ValidationStatus` 词表文本；无验证记录时为 `NOT_EXECUTED`）。
    pub validation_status: String,
    /// 验证结果详情（无验证记录时为 `None`）。
    pub validation_result: Option<serde_json::Value>,
}

/// Schema 摘要视图。
///
/// 注册表的 `schemas` 表没有独立的显示名列（名称在 `SchemaMetadata` 内，需逐行
/// 反序列化定义正文才能拿到），故投影真实存在的 `model_type` 作归类键，不编名字。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SchemaSummaryView {
    /// Schema ID。
    pub id: String,
    /// 版本。
    pub version: String,
    /// 绑定的模型类型键。
    pub category: String,
    /// 生命周期状态。
    pub status: String,
    /// 定义内容摘要（完整性凭据）。
    pub content_digest: String,
    /// 登记时间（RFC 3339）。
    pub created_at: String,
}

/// Schema 详情视图。
///
/// 不复用 [`SchemaSummaryView`] 展开：详情来自 `SchemaRepository::get` 返回的
/// `SchemaDefinition` 聚合，里面有真实的 `metadata.name`／`description`，但**没有**
/// 列表投影才有的 `content_digest`／`registered_at`
/// （那两个是 `schemas` 表的列，端口不把整行交回来）。把两类来源混进同一个结构
/// 只能靠空串补位，那就成了伪造字段（B11 剩余 §1）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SchemaDetailView {
    /// Schema ID。
    pub id: String,
    /// 显示名称（`SchemaMetadata.name`，真实字段）。
    pub name: String,
    /// 版本标签。
    pub version: String,
    /// 绑定的模型类型键。
    pub category: String,
    /// 生命周期状态。
    pub status: String,
    /// 描述（空串读作 `None`）。
    pub description: Option<String>,
    /// Schema 定义正文（JSON）。
    pub definition: serde_json::Value,
}

/// Prototype 摘要视图。
///
/// 定义聚合上没有 `platform` 列（平台维度属版本记录的 Package 属性），
/// 此处投影真实的 `category`，不拿它冒充平台名。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrototypeSummaryView {
    /// Prototype ID。
    pub id: String,
    /// 名称。
    pub name: String,
    /// 主分类。
    pub category: String,
    /// 最新版本（无发布版本时空串）。
    pub version: String,
    /// 生命周期状态。
    pub status: String,
    /// 创建时间（RFC 3339）。
    pub created_at: String,
}

/// Prototype 版本条目（真实 `prototype_versions` 行投影）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrototypeVersionView {
    /// 版本号（SemVer）。
    pub version: String,
    /// Manifest 引用（包内相对路径）。
    pub manifest_ref: String,
    /// Package 内容哈希（SHA-256）。
    pub package_hash: String,
    /// 发布状态。
    pub release_status: String,
    /// 发布时间（未发布为 `None`）。
    pub published_at: Option<String>,
}

/// Prototype 详情视图。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrototypeDetailView {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: PrototypeSummaryView,
    /// 描述（定义聚合真实字段）。
    pub description: String,
    /// 更新时间（RFC 3339）。
    pub updated_at: String,
    /// 标签（发现与筛选用）。
    pub tags: Vec<String>,
    /// 已登记版本（真实 `prototype_versions` 行）。
    pub versions: Vec<PrototypeVersionView>,
}

/// Prototype 包描述符（MLT-14-02 §7.2「查询版本／查询发布状态／查询资产」）。
///
/// 只回 Registry 已登记的权威事实：包引用、Manifest 引用与内容摘要。**不**在此
/// 返回包正文——模板内容按 §7.5 走对象引用或受控内容接口，把整包塞进检索响应
/// 会让一次查询变成搬运，也把路径安全交给读侧端口去兼顾。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PrototypePackageView {
    /// Prototype ID。
    pub prototype_id: String,
    /// 版本号（SemVer）。
    pub version: String,
    /// Manifest 引用（包内相对路径）。
    pub manifest_ref: String,
    /// 包引用（资产包相对路径或 URL）。
    pub package_ref: String,
    /// 包内容摘要（装载时必须比对，MLT-ARCH-008 §8.6）。
    pub package_hash: String,
    /// 发布状态（服务端权威状态，不是 Manifest 自述）。
    pub release_status: String,
    /// 发布时间（未发布为 `None`，RFC 3339）。
    pub published_at: Option<String>,
    /// 是否可作为生成输入（ARCH-008 §6.3：只有 `PUBLISHED` 可以）。
    pub usable_for_generation: bool,
}

/// 生成记录摘要视图。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GenerationSummaryView {
    /// 生成请求 ID（对外即 generation ID）。
    pub id: String,
    /// 所属项目。
    pub project_id: String,
    /// 结果状态（SUCCEEDED／FAILED，来自真实落库的 success 位）。
    pub status: String,
    /// 记录时间（RFC 3339）。
    pub created_at: String,
}

/// 生成记录详情视图（列表之外补齐真实产物路径与失败原因）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GenerationDetailView {
    /// 基础摘要。
    #[serde(flatten)]
    pub summary: GenerationSummaryView,
    /// 计划摘要（确定性指纹）。
    pub plan_hash: String,
    /// 真实提交后登记的写入路径。
    pub written_paths: Vec<String>,
    /// 跳过的路径。
    pub skipped_paths: Vec<String>,
    /// 失败信息。
    pub errors: Vec<String>,
    /// JSONL 主记录指针（相对数据目录；DB 仅是索引）。
    pub journal_ref: Option<String>,
}

/// 生成差异视图（`GET /generations/{id}/diff`）。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GenerationDiffView {
    /// 生成请求 ID。
    pub generation_id: String,
    /// 计划摘要。
    pub plan_hash: String,
    /// 逐文件变更条目（写入＝created/updated，跳过＝unchanged）。
    pub files: Vec<GenerationFileEntry>,
    /// 失败信息（成功时为空）。
    pub errors: Vec<String>,
}

/// 单个文件的变更条目。
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GenerationFileEntry {
    /// 根内相对路径。
    pub path: String,
    /// 动作（CREATED／UPDATED／UNCHANGED）。
    pub action: String,
}

/// 资产读侧端口：由宿主转调各 `*Repository` 的真实查询。
///
/// 所有方法都要求 `project` 作用域参数（`None` = 宿主未限定作用域）。实现方在
/// 单库形态下必须把作用域下推到查询条件——数据库层已无 RLS 兜底，这里不筛就没人筛。
pub trait AssetQueryPort: Send + Sync {
    /// 列出项目。
    fn list_projects(
        &self,
        page: PageQuery,
    ) -> Result<PageEnvelope<ProjectSummaryView>, CapabilityError>;

    /// 读取项目详情；不存在 → `NotFound`。
    fn project(&self, project_id: &str) -> Result<Option<ProjectDetailView>, CapabilityError>;

    /// 列出模型（可按 `schema_type` 即 model_type 过滤）。
    fn list_models(
        &self,
        model_type: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<ModelSummaryView>, CapabilityError>;

    /// 读取模型详情；不存在 → `NotFound`。
    fn model(&self, model_id: &str) -> Result<Option<ModelDetailView>, CapabilityError>;

    /// 列出 Schema（可按 model_type 过滤）。
    fn list_schemas(
        &self,
        model_type: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<SchemaSummaryView>, CapabilityError>;

    /// 读取 Schema 详情（`id@version` 或最新可见版本）。
    fn schema(&self, schema_id: &str) -> Result<Option<SchemaDetailView>, CapabilityError>;

    /// 列出 Prototype 定义。
    fn list_prototypes(
        &self,
        page: PageQuery,
    ) -> Result<PageEnvelope<PrototypeSummaryView>, CapabilityError>;

    /// 读取 Prototype 详情。
    fn prototype(&self, prototype_id: &str)
    -> Result<Option<PrototypeDetailView>, CapabilityError>;

    /// 检索指定版本的包描述符（Registry 侧包检索与获取的读侧落点）。
    ///
    /// `version` 必须是确切 SemVer：「最新已发布」属于版本解析（ARCH-008 §6.2
    /// 规则 5，结果需可追溯），不在读侧端点上隐式猜版本。
    fn prototype_package(
        &self,
        prototype_id: &str,
        version: &str,
    ) -> Result<Option<PrototypePackageView>, CapabilityError>;

    /// 列出生成记录（`project` 为 `None` 时由实现方决定是否拒绝——不得静默全表扫）。
    fn list_generations(
        &self,
        project: Option<&str>,
        page: PageQuery,
    ) -> Result<PageEnvelope<GenerationSummaryView>, CapabilityError>;

    /// 读取生成记录详情。
    fn generation(
        &self,
        generation_id: &str,
    ) -> Result<Option<GenerationDetailView>, CapabilityError>;

    /// 读取生成差异（真实写入／跳过路径投影）。
    fn generation_diff(
        &self,
        generation_id: &str,
    ) -> Result<Option<GenerationDiffView>, CapabilityError>;
}
