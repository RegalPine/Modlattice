//! Capability Definition 契约对象（MLT-IMPL-07 §3.2 字段表 + §3.3 分类 + §4.3 生命周期）。
//!
//! ## 字段口径与两处补齐
//!
//! 主体是 §3.2 列出的 14 项。另补两项，理由如下并已登记在 `F6-evidence.md`：
//!
//! - [`CapabilityDefinition::side_effect`]：MLT-ARCH-006 §8.2 明确「能力必须声明副作用」，
//!   而 §3.2 表未列；缺它就无法在不引入第二套元数据的前提下落实 §16 的高风险约束。
//! - [`CapabilityDefinition::provenance`]：MLT-ARCH-006 §5.3 要求正式 ID 由 BASE-03 矩阵
//!   分配且「禁止自动推导」，RISK-LEDGER R-3 要求实施专用能力显式标记；缺它就等于
//!   允许把未经评审的能力冒充权威矩阵能力。
//!
//! ARCH-006 §5.2 的另外几项不重复建模：`domain` 由 `capability_id` 的首段承载
//! （见 `identity.rs::namespace`）、`availability` 由 `status` 承载、
//! `execution_policy` 拆成 `execution_mode` + `timeout_policy`、`tags` 归 `metadata`。
//!
//! ## 序列化只有一套形态
//!
//! 本类型的 serde 线形态**就是**持久化形态（`#[serde(deny_unknown_fields)]` +
//! 读回时 [`CapabilityDefinition::from_value`] 重新校验）。刻意不提供第二种键名形态：
//! 见 RISK-LEDGER R-14（内容类资产曾因 canonical 形态与线形态双键名导致已提交修订读不回）。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};
use serde::{Deserialize, Serialize};

use crate::idempotency::IdempotencyPolicy;
use crate::identity::{CapabilityId, CapabilityMatrixRef, CapabilityProvenance, CapabilityVersion};

/// 能力分类（MLT-IMPL-07 §3.3 首期八类，逐字转录）。
///
/// §3.3 末句：分类用于发现和治理，**不应代替能力本身的语义标识**——因此它只是
/// 发现过滤器（`discovery.rs`），身份判定一律走 [`CapabilityId`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapabilityCategory {
    /// 需求域。
    Requirement,
    /// 模型域。
    Model,
    /// Schema 域。
    Schema,
    /// 映射域。
    Mapping,
    /// 原型域。
    Prototype,
    /// 工程生成域。
    Engineering,
    /// 项目域。
    Project,
    /// 系统域。
    System,
}

impl CapabilityCategory {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            CapabilityCategory::Requirement => "REQUIREMENT",
            CapabilityCategory::Model => "MODEL",
            CapabilityCategory::Schema => "SCHEMA",
            CapabilityCategory::Mapping => "MAPPING",
            CapabilityCategory::Prototype => "PROTOTYPE",
            CapabilityCategory::Engineering => "ENGINEERING",
            CapabilityCategory::Project => "PROJECT",
            CapabilityCategory::System => "SYSTEM",
        }
    }

    /// 八类词表。
    pub const ALL: [CapabilityCategory; 8] = [
        CapabilityCategory::Requirement,
        CapabilityCategory::Model,
        CapabilityCategory::Schema,
        CapabilityCategory::Mapping,
        CapabilityCategory::Prototype,
        CapabilityCategory::Engineering,
        CapabilityCategory::Project,
        CapabilityCategory::System,
    ];

    /// 从持久化列值还原（与 [`CapabilityCategory::as_str`] 互逆）。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == text)
    }

    /// 与能力 ID 首段是否一致（防止分类与命名空间互相矛盾）。
    pub fn matches_namespace(self, id: &CapabilityId) -> bool {
        let head = id.namespace().replace('-', "_").to_uppercase();
        match self {
            CapabilityCategory::Requirement => head == "REQUIREMENT",
            CapabilityCategory::Model => head == "MODEL",
            CapabilityCategory::Schema => head == "SCHEMA",
            CapabilityCategory::Mapping => head == "MAPPING",
            CapabilityCategory::Prototype => head == "PROTOTYPE",
            CapabilityCategory::Engineering => head == "ENGINEERING",
            CapabilityCategory::Project => head == "PROJECT",
            CapabilityCategory::System => head == "SYSTEM" || head == "CORE",
        }
    }

    /// 该能力的命名空间是否属于 §3.3 八个核心分类所覆盖的域。
    pub fn covers_core_namespace(id: &CapabilityId) -> bool {
        Self::ALL
            .iter()
            .any(|candidate| candidate.matches_namespace(id))
    }

    /// 命名空间与分类、来路三者是否自洽（§3.3 末句 + RISK-LEDGER R-3 处置）。
    ///
    /// - 核心命名空间（`model` / `schema` / `project` …）：分类必须一致，否则同一个域
    ///   会出现两套分类，ARCH-006 §6.1 的按域发现直接失真。
    /// - 非核心命名空间（如业务扩展 `taskflow.*`）：§3.3 没给对应分类，也不得为它
    ///   擅造一个（那是扩展 BASE-03 矩阵），因此只允许来路为 `ImplementationOnly`；
    ///   正式矩阵能力占用未知命名空间一律拒。
    pub fn is_coherent_with(
        id: &CapabilityId,
        category: CapabilityCategory,
        provenance: &CapabilityProvenance,
    ) -> bool {
        if Self::covers_core_namespace(id) {
            category.matches_namespace(id)
        } else {
            matches!(provenance, CapabilityProvenance::ImplementationOnly)
        }
    }
}

/// 风险等级（MLT-IMPL-07 §8.3 四级；§8.3 末句「风险等级必须由正式 Capability Definition 声明」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RiskLevel {
    /// 只读或低风险（查询模型）。
    R0,
    /// 受控数据修改（创建草稿模型）。
    R1,
    /// 重要资产变更（发布模型版本）。
    R2,
    /// 高风险或不可逆操作（覆盖工程、执行外部副作用）。
    R3,
}

impl RiskLevel {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RiskLevel::R0 => "R0",
            RiskLevel::R1 => "R1",
            RiskLevel::R2 => "R2",
            RiskLevel::R3 => "R3",
        }
    }

    /// 四级词表。
    pub const ALL: [RiskLevel; 4] = [RiskLevel::R0, RiskLevel::R1, RiskLevel::R2, RiskLevel::R3];

    /// 从持久化列值还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|level| level.as_str() == text)
    }

    /// 是否需要显式授权记录才能执行（计划 §F6「R0/R1 放行、R2/R3 需显式授权记录」）。
    pub fn requires_explicit_grant(self) -> bool {
        matches!(self, RiskLevel::R2 | RiskLevel::R3)
    }

    /// Agent 主体是否默认不可调用（§16 安全测试「未授权主体不能执行高风险能力」）。
    pub fn is_high_risk(self) -> bool {
        self.requires_explicit_grant()
    }
}

/// 副作用分类（MLT-ARCH-006 §8.2 五类，逐字转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SideEffect {
    /// 只读，无写入。
    ReadOnly,
    /// 修改模型资产。
    ModelMutation,
    /// 创建或修改其它资产。
    AssetMutation,
    /// 生成或修改工程。
    ProjectMutation,
    /// 执行构建、测试或外部命令。
    ExternalExecution,
}

impl SideEffect {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            SideEffect::ReadOnly => "READ_ONLY",
            SideEffect::ModelMutation => "MODEL_MUTATION",
            SideEffect::AssetMutation => "ASSET_MUTATION",
            SideEffect::ProjectMutation => "PROJECT_MUTATION",
            SideEffect::ExternalExecution => "EXTERNAL_EXECUTION",
        }
    }

    /// 五类词表。
    pub const ALL: [SideEffect; 5] = [
        SideEffect::ReadOnly,
        SideEffect::ModelMutation,
        SideEffect::AssetMutation,
        SideEffect::ProjectMutation,
        SideEffect::ExternalExecution,
    ];

    /// 从持久化列值还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.as_str() == text)
    }

    /// 是否产生写入（§8.2「高风险能力应要求额外的执行策略、权限和确认机制」的判定入口）。
    pub fn mutates(self) -> bool {
        self != SideEffect::ReadOnly
    }
}

/// 执行模式（MLT-ARCH-006 §7.2 三种；ADR-016 规定阶段 1 只落地同步）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionMode {
    /// 同步执行并返回结果。
    Synchronous,
    /// 创建任务并异步执行（阶段 1 不落地，IMPL-07 §15 P1）。
    Asynchronous,
    /// 逐步返回执行进度（后续支持）。
    Streaming,
}

impl ExecutionMode {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ExecutionMode::Synchronous => "SYNCHRONOUS",
            ExecutionMode::Asynchronous => "ASYNC",
            ExecutionMode::Streaming => "STREAMING",
        }
    }

    /// 三类词表。
    pub const ALL: [ExecutionMode; 3] = [
        ExecutionMode::Synchronous,
        ExecutionMode::Asynchronous,
        ExecutionMode::Streaming,
    ];

    /// 从持久化列值还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|mode| mode.as_str() == text)
    }

    /// 阶段 1 是否可执行（ADR-016：核心链全同步，异步/流式属 P1 与阶段 3）。
    pub fn is_executable_in_phase_one(self) -> bool {
        self == ExecutionMode::Synchronous
    }
}

/// 超时策略（MLT-IMPL-07 §10.1「每项 Capability 应声明合理的超时策略」）。
///
/// 阶段 1 只做「超时上抛并留痕」（计划 §F6），因此这里只是**声明**与**上界校验**，
/// 真实计时由调用侧/装配层负责（同步执行器不自己起线程计时，见 `executor.rs`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TimeoutPolicy {
    millis: u64,
}

impl TimeoutPolicy {
    /// 允许的上界：24 小时。超过即视为「未真正设计超时」而非「长任务」。
    pub const MAX_MILLIS: u64 = 24 * 60 * 60 * 1000;

    /// 受校验构造：必须为正且不超过上界。
    pub fn new(millis: u64) -> Result<Self, DomainError> {
        if millis == 0 {
            return Err(violation(
                "/timeout_policy/millis",
                "超时策略不得为 0（0 会被读成「不限时」，与 §10.1 相悖）",
            ));
        }
        if millis > Self::MAX_MILLIS {
            return Err(violation(
                "/timeout_policy/millis",
                format!("超时 {}ms 超过上界 {}ms", millis, Self::MAX_MILLIS),
            ));
        }
        Ok(Self { millis })
    }

    /// 毫秒数。
    pub fn millis(self) -> u64 {
        self.millis
    }
}

/// 定义状态（MLT-IMPL-07 §4.3 五态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CapabilityStatus {
    /// 草稿：不对外发现（§4.3）。
    Draft,
    /// 已登记，尚未开放执行（§4.3）。
    Registered,
    /// 可发现且可执行（§4.3）。
    Active,
    /// 已弃用：可供兼容性查询，不应默认推荐（§4.3）。
    Deprecated,
    /// 已停用：禁止新执行（§4.3）。
    Disabled,
}

impl CapabilityStatus {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            CapabilityStatus::Draft => "DRAFT",
            CapabilityStatus::Registered => "REGISTERED",
            CapabilityStatus::Active => "ACTIVE",
            CapabilityStatus::Deprecated => "DEPRECATED",
            CapabilityStatus::Disabled => "DISABLED",
        }
    }

    /// 五态词表，顺序与 §4.3 一致。
    pub const ALL: [CapabilityStatus; 5] = [
        CapabilityStatus::Draft,
        CapabilityStatus::Registered,
        CapabilityStatus::Active,
        CapabilityStatus::Deprecated,
        CapabilityStatus::Disabled,
    ];

    /// 从持久化列值还原（未知取值必须成为错误，不得就近归入某个已知状态）。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|status| status.as_str() == text)
    }

    /// §4.3 状态约束下的合法后继集合。
    ///
    /// 刻意不提供 `DEPRECATED -> ACTIVE`：弃用的契约要重新对外，应发布新版本
    /// （§4.2「正式发布的定义应视为不可变契约。修改契约时创建新版本」）。
    pub fn allowed_next(self) -> &'static [CapabilityStatus] {
        use CapabilityStatus::*;
        match self {
            Draft => &[Registered, Disabled],
            Registered => &[Active, Disabled],
            Active => &[Deprecated, Disabled],
            Deprecated => &[Disabled],
            // 停用后可显式重新启用；已产生的 Execution Record 不因状态变化而改变（§4.3 末句）。
            Disabled => &[Active],
        }
    }

    /// 迁移是否合法（自迁移非法：状态推进必须是显式动作）。
    pub fn can_transition_to(self, next: CapabilityStatus) -> bool {
        self.allowed_next().contains(&next)
    }

    /// 是否参与能力发现（§4.3：DRAFT 不对外发现）。
    pub fn is_discoverable(self) -> bool {
        matches!(
            self,
            CapabilityStatus::Active | CapabilityStatus::Deprecated
        )
    }

    /// 是否可作为默认推荐（§4.3：DEPRECATED 不应默认推荐）。
    pub fn is_recommended(self) -> bool {
        self == CapabilityStatus::Active
    }

    /// 是否允许新执行（§4.3：REGISTERED 尚未开放执行、DISABLED 禁止新执行）。
    pub fn allows_execution(self) -> bool {
        matches!(
            self,
            CapabilityStatus::Active | CapabilityStatus::Deprecated
        )
    }

    /// 校验迁移，非法即返回 `Conflict` + `INVALID_STATE`（与 model 生命周期同一处置）。
    pub fn ensure_transition(self, next: CapabilityStatus) -> Result<(), DomainError> {
        if self.can_transition_to(next) {
            return Ok(());
        }
        Err(DomainError::new(
            ErrorCategory::Conflict,
            code::INVALID_STATE,
            format!(
                "能力状态迁移 {} -> {} 未在 MLT-IMPL-07 §4.3 定义",
                self.as_str(),
                next.as_str()
            ),
        ))
    }
}

/// 能力完整声明（MLT-IMPL-07 §3.2「定义对象必须可序列化、可校验、可版本化」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityDefinition {
    capability_id: CapabilityId,
    name: String,
    description: String,
    category: CapabilityCategory,
    version: CapabilityVersion,
    input_schema: serde_json::Value,
    output_schema: serde_json::Value,
    risk_level: RiskLevel,
    permission_requirement: String,
    execution_mode: ExecutionMode,
    idempotency: IdempotencyPolicy,
    timeout_policy: TimeoutPolicy,
    status: CapabilityStatus,
    metadata: serde_json::Value,
    side_effect: SideEffect,
    provenance: CapabilityProvenance,
}

impl CapabilityDefinition {
    /// 起稿入口：只给必填四项，其余走 builder。
    pub fn builder(
        capability_id: CapabilityId,
        name: impl Into<String>,
        description: impl Into<String>,
        category: CapabilityCategory,
    ) -> CapabilityDefinitionBuilder {
        CapabilityDefinitionBuilder::new(capability_id, name, description, category)
    }

    /// 起稿快捷方式：`DRAFT` 状态 + 显式实施专用来源（阶段 1 默认路径，R-3）。
    pub fn draft_implementation_only(
        capability_id: CapabilityId,
        name: impl Into<String>,
        description: impl Into<String>,
        category: CapabilityCategory,
    ) -> CapabilityDefinitionBuilder {
        CapabilityDefinition::builder(capability_id, name, description, category)
            .status(CapabilityStatus::Draft)
            .provenance(CapabilityProvenance::ImplementationOnly)
    }

    /// 能力身份。
    pub fn capability_id(&self) -> &CapabilityId {
        &self.capability_id
    }

    /// 契约版本。
    pub fn version(&self) -> CapabilityVersion {
        self.version
    }

    /// 身份 + 版本的全局键（注册表冲突判定用，§4.2「同一 Capability ID 和 Version 不允许静默覆盖」）。
    pub fn contract_key(&self) -> (String, String) {
        (
            self.capability_id.as_str().to_string(),
            self.version.to_text(),
        )
    }

    /// 名称（展示用，不参与身份，§3.1）。
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 语义说明。
    pub fn description(&self) -> &str {
        &self.description
    }

    /// 分类。
    pub fn category(&self) -> CapabilityCategory {
        self.category
    }

    /// 输入契约（JSON Schema 形态的结构声明）。
    pub fn input_schema(&self) -> &serde_json::Value {
        &self.input_schema
    }

    /// 输出契约。
    pub fn output_schema(&self) -> &serde_json::Value {
        &self.output_schema
    }

    /// 风险等级。
    pub fn risk_level(&self) -> RiskLevel {
        self.risk_level
    }

    /// 权限要求（`域:动作` 形态，ARCH-006 §8.1 示例；真实权限命名属阶段 6）。
    pub fn permission_requirement(&self) -> &str {
        &self.permission_requirement
    }

    /// 执行模式。
    pub fn execution_mode(&self) -> ExecutionMode {
        self.execution_mode
    }

    /// 幂等策略。
    pub fn idempotency(&self) -> IdempotencyPolicy {
        self.idempotency
    }

    /// 超时策略。
    pub fn timeout_policy(&self) -> TimeoutPolicy {
        self.timeout_policy
    }

    /// 定义状态。
    pub fn status(&self) -> CapabilityStatus {
        self.status
    }

    /// 扩展元数据。
    pub fn metadata(&self) -> &serde_json::Value {
        &self.metadata
    }

    /// 副作用声明。
    pub fn side_effect(&self) -> SideEffect {
        self.side_effect
    }

    /// 身份来源（是否属 BASE-03 权威矩阵）。
    pub fn provenance(&self) -> &CapabilityProvenance {
        &self.provenance
    }

    /// 矩阵编号（仅正式能力有）。
    pub fn formal_ref(&self) -> Option<&CapabilityMatrixRef> {
        match &self.provenance {
            CapabilityProvenance::Formal(reference) => Some(reference),
            CapabilityProvenance::ImplementationOnly => None,
        }
    }

    /// 状态迁移（唯一改状态入口，禁止直接赋值字段）。
    pub fn transition_to(&mut self, next: CapabilityStatus) -> Result<(), DomainError> {
        self.status.ensure_transition(next)?;
        self.status = next;
        Ok(())
    }

    /// 线形态（= 持久化形态，无第二套键名）。
    ///
    /// 手写 `json!` 而不是 `to_value(self).expect(..)`：src 生产路径禁 用
    /// unwrap/expect（workspace clippy `-D warnings`），而且手写字面键能与
    /// 同文件内 `Wire` 的 derive 形态形成双向比对（见
    /// `definition_round_trips_through_a_single_wire_form`），这就是 R-14
    /// 要求的「只允许一套形态」的可断言形式。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "capability_id": self.capability_id.as_str(),
            "name": self.name,
            "description": self.description,
            "category": self.category.as_str(),
            "version": self.version.to_text(),
            "input_schema": self.input_schema,
            "output_schema": self.output_schema,
            "risk_level": self.risk_level.as_str(),
            "permission_requirement": self.permission_requirement,
            "execution_mode": self.execution_mode.as_str(),
            "idempotency": self.idempotency.as_str(),
            "timeout_millis": self.timeout_policy.millis(),
            "status": self.status.as_str(),
            "metadata": self.metadata,
            "side_effect": self.side_effect.as_str(),
            "provenance": self.provenance,
        })
    }

    /// 从线形态还原并**重新校验**：持久化内容可能被外部篡改，读回同样要过 §4.2 的结构检查。
    pub fn from_value(value: &serde_json::Value) -> Result<Self, DomainError> {
        let wire: Wire = serde_json::from_value(value.clone())
            .map_err(|err| violation("/capability_definition", format!("定义结构不符：{err}")))?;
        let definition = CapabilityDefinition::builder(
            wire.capability_id,
            wire.name,
            wire.description,
            wire.category,
        )
        .version(wire.version)
        .input_schema(wire.input_schema)
        .output_schema(wire.output_schema)
        .risk_level(wire.risk_level)
        .permission_requirement(wire.permission_requirement)
        .execution_mode(wire.execution_mode)
        .idempotency(wire.idempotency)
        .timeout_millis(wire.timeout_millis)
        .status(wire.status)
        .metadata(wire.metadata)
        .side_effect(wire.side_effect)
        .provenance(wire.provenance)
        .build()?;
        Ok(definition)
    }

    /// 契约完整性自检（§4.2「定义结构是否完整 / 输入输出 Schema 是否有效 /
    /// 风险等级是否明确 / 权限要求是否存在」）。
    /// 结构完整性校验（MLT-IMPL-07 §4.2 第 2、3、5、6 项）。
    ///
    /// 对外公开是为了让 Registry 能**显式复查**一次：`build()` / `from_value()` 已经
    /// 调过，但把「注册时检查定义结构」做成可指认的调用而不是依赖构造副作用，
    /// 验收时才拿得到 §4.2 的逐条证据。
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.name.trim().is_empty() {
            return Err(violation("/name", "能力名称不得为空"));
        }
        if self.name.chars().count() > 80 {
            return Err(violation("/name", "能力名称长度超过 80"));
        }
        if self.description.trim().is_empty() {
            return Err(violation(
                "/description",
                "能力语义说明不得为空（§4.2 结构完整性）",
            ));
        }
        for (field, schema) in [
            ("/input_schema", &self.input_schema),
            ("/output_schema", &self.output_schema),
        ] {
            let object = schema
                .as_object()
                .ok_or_else(|| violation(field, "Schema 必须是 JSON 对象（§4.2）"))?;
            if object.is_empty() {
                return Err(violation(
                    field,
                    "Schema 不得是空对象（空对象等于不声明契约）",
                ));
            }
            // 只做结构校验：完整 JSON Schema 合法性由装配层注入的引擎判定（ADR-003）。
            if let Some(types) = object.get("type") {
                let shaped = types.as_str().is_some()
                    || types.as_array().is_some_and(|list| {
                        !list.is_empty() && list.iter().all(|item| item.is_string())
                    });
                if !shaped {
                    return Err(violation(
                        format!("{field}/type"),
                        "`type` 必须是字符串或非空字符串数组",
                    ));
                }
            }
        }
        if !is_permission_shape(&self.permission_requirement) {
            return Err(violation(
                "/permission_requirement",
                format!(
                    "权限要求须为 `域:动作` 形态（ARCH-006 §8.1），实际 `{}`",
                    self.permission_requirement
                ),
            ));
        }
        if !CapabilityCategory::is_coherent_with(
            &self.capability_id,
            self.category,
            &self.provenance,
        ) {
            let detail = if CapabilityCategory::covers_core_namespace(&self.capability_id) {
                format!(
                    "分类 {} 与能力 ID 的命名空间 `{}` 矛盾（§3.3 末句：分类不得代替语义标识）",
                    self.category.as_str(),
                    self.capability_id.namespace()
                )
            } else {
                format!(
                    "命名空间 `{}` 不属 §3.3 八个核心分类，来路必须是 ImplementationOnly（RISK-LEDGER R-3：不得擅改 BASE-03 矩阵），实际为 {:?}",
                    self.capability_id.namespace(),
                    self.provenance
                )
            };
            return Err(violation("/category", detail));
        }
        // §8.3 与 §8.2 的联动：写副作用的能力不能申报为只读风险。
        if self.side_effect.mutates() && self.risk_level == RiskLevel::R0 {
            return Err(violation(
                "/risk_level",
                format!(
                    "声明 {} 副作用的能力风险等级不得为 R0",
                    self.side_effect.as_str()
                ),
            ));
        }
        if !self.metadata.is_object() {
            return Err(violation("/metadata", "扩展元数据必须是 JSON 对象"));
        }
        Ok(())
    }
}

/// `CapabilityDefinition` 的构造器（§4.2 的注册前检查在 [`Self::build`] 一次性执行）。
#[derive(Debug, Clone)]
pub struct CapabilityDefinitionBuilder {
    capability_id: CapabilityId,
    name: String,
    description: String,
    category: CapabilityCategory,
    version: Option<CapabilityVersion>,
    input_schema: Option<serde_json::Value>,
    output_schema: Option<serde_json::Value>,
    risk_level: Option<RiskLevel>,
    permission_requirement: Option<String>,
    execution_mode: ExecutionMode,
    idempotency: Option<IdempotencyPolicy>,
    timeout_millis: Option<u64>,
    status: CapabilityStatus,
    metadata: serde_json::Value,
    side_effect: Option<SideEffect>,
    provenance: Option<CapabilityProvenance>,
}

impl CapabilityDefinitionBuilder {
    fn new(
        capability_id: CapabilityId,
        name: impl Into<String>,
        description: impl Into<String>,
        category: CapabilityCategory,
    ) -> Self {
        Self {
            capability_id,
            name: name.into(),
            description: description.into(),
            category,
            version: None,
            input_schema: None,
            output_schema: None,
            risk_level: None,
            permission_requirement: None,
            execution_mode: ExecutionMode::Synchronous,
            idempotency: None,
            timeout_millis: None,
            status: CapabilityStatus::Draft,
            metadata: serde_json::json!({}),
            side_effect: None,
            provenance: None,
        }
    }

    /// 契约版本。
    pub fn version(mut self, value: CapabilityVersion) -> Self {
        self.version = Some(value);
        self
    }

    /// 输入契约。
    pub fn input_schema(mut self, value: serde_json::Value) -> Self {
        self.input_schema = Some(value);
        self
    }

    /// 输出契约。
    pub fn output_schema(mut self, value: serde_json::Value) -> Self {
        self.output_schema = Some(value);
        self
    }

    /// 风险等级。
    pub fn risk_level(mut self, value: RiskLevel) -> Self {
        self.risk_level = Some(value);
        self
    }

    /// 权限要求。
    pub fn permission_requirement(mut self, value: impl Into<String>) -> Self {
        self.permission_requirement = Some(value.into());
        self
    }

    /// 执行模式。
    pub fn execution_mode(mut self, value: ExecutionMode) -> Self {
        self.execution_mode = value;
        self
    }

    /// 幂等策略。
    pub fn idempotency(mut self, value: IdempotencyPolicy) -> Self {
        self.idempotency = Some(value);
        self
    }

    /// 超时（毫秒）。
    pub fn timeout_millis(mut self, value: u64) -> Self {
        self.timeout_millis = Some(value);
        self
    }

    /// 超时策略对象。
    pub fn timeout_policy(mut self, value: TimeoutPolicy) -> Self {
        self.timeout_millis = Some(value.millis());
        self
    }

    /// 定义状态。
    pub fn status(mut self, value: CapabilityStatus) -> Self {
        self.status = value;
        self
    }

    /// 扩展元数据。
    pub fn metadata(mut self, value: serde_json::Value) -> Self {
        self.metadata = value;
        self
    }

    /// 副作用声明。
    pub fn side_effect(mut self, value: SideEffect) -> Self {
        self.side_effect = Some(value);
        self
    }

    /// 身份来源。
    pub fn provenance(mut self, value: CapabilityProvenance) -> Self {
        self.provenance = Some(value);
        self
    }

    /// 收敛为定义对象：必填缺失与 §4.2 结构检查一并在此报告。
    pub fn build(self) -> Result<CapabilityDefinition, DomainError> {
        let mut missing: Vec<&'static str> = Vec::new();
        if self.version.is_none() {
            missing.push("version");
        }
        if self.input_schema.is_none() {
            missing.push("input_schema");
        }
        if self.output_schema.is_none() {
            missing.push("output_schema");
        }
        if self.risk_level.is_none() {
            missing.push("risk_level");
        }
        if self.permission_requirement.is_none() {
            missing.push("permission_requirement");
        }
        if self.idempotency.is_none() {
            missing.push("idempotency");
        }
        if self.timeout_millis.is_none() {
            missing.push("timeout_policy");
        }
        if self.side_effect.is_none() {
            missing.push("side_effect");
        }
        if self.provenance.is_none() {
            missing.push("provenance");
        }
        if !missing.is_empty() {
            return Err(violation(
                "/capability_definition",
                format!("必填字段缺失：{}", missing.join(", ")),
            ));
        }
        // 必填项取出：用单一 match 而不是逐字段 `expect`——src 生产路径禁
        // `expect_used`（workspace lints + `-D warnings`），且「静默默认值」会把
        // 缺契约定义的能力伪装成合法定义。
        let (
            version,
            input_schema,
            output_schema,
            risk_level,
            permission_requirement,
            idempotency,
            side_effect,
            provenance,
        ) = match (
            self.version,
            self.input_schema,
            self.output_schema,
            self.risk_level,
            self.permission_requirement,
            self.idempotency,
            self.side_effect,
            self.provenance,
        ) {
            (
                Some(version),
                Some(input_schema),
                Some(output_schema),
                Some(risk_level),
                Some(permission_requirement),
                Some(idempotency),
                Some(side_effect),
                Some(provenance),
            ) => (
                version,
                input_schema,
                output_schema,
                risk_level,
                permission_requirement,
                idempotency,
                side_effect,
                provenance,
            ),
            // 上面已逐项检查并报出字段名，走到这里说明构造器与检查表不一致。
            _ => {
                return Err(violation(
                    "/capability_definition",
                    format!("必填字段缺失：{}", missing.join(", ")),
                ));
            }
        };
        let timeout_millis = self.timeout_millis.unwrap_or(0);
        let definition = CapabilityDefinition {
            capability_id: self.capability_id,
            name: self.name,
            description: self.description,
            category: self.category,
            version,
            input_schema,
            output_schema,
            risk_level,
            permission_requirement,
            execution_mode: self.execution_mode,
            idempotency,
            timeout_policy: TimeoutPolicy::new(timeout_millis)?,
            status: self.status,
            metadata: self.metadata,
            side_effect,
            provenance,
        };
        definition.validate()?;
        Ok(definition)
    }
}

/// 线形态：与领域对象一一对应，唯一区别是把 `TimeoutPolicy` 摊平成数值列。
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    capability_id: CapabilityId,
    name: String,
    description: String,
    category: CapabilityCategory,
    version: CapabilityVersion,
    input_schema: serde_json::Value,
    output_schema: serde_json::Value,
    risk_level: RiskLevel,
    permission_requirement: String,
    execution_mode: ExecutionMode,
    idempotency: IdempotencyPolicy,
    timeout_millis: u64,
    status: CapabilityStatus,
    metadata: serde_json::Value,
    side_effect: SideEffect,
    provenance: CapabilityProvenance,
}

impl From<CapabilityDefinition> for Wire {
    fn from(value: CapabilityDefinition) -> Self {
        Self {
            capability_id: value.capability_id,
            name: value.name,
            description: value.description,
            category: value.category,
            version: value.version,
            input_schema: value.input_schema,
            output_schema: value.output_schema,
            risk_level: value.risk_level,
            permission_requirement: value.permission_requirement,
            execution_mode: value.execution_mode,
            idempotency: value.idempotency,
            timeout_millis: value.timeout_policy.millis(),
            status: value.status,
            metadata: value.metadata,
            side_effect: value.side_effect,
            provenance: value.provenance,
        }
    }
}

/// 权限要求形态：`域:动作`，两侧均为小写标识符。
fn is_permission_shape(text: &str) -> bool {
    let mut parts = text.split(':');
    let (Some(domain), Some(action), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    [domain, action].iter().all(|segment| {
        !segment.is_empty()
            && segment
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_lowercase())
            && segment
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
    })
}

fn violation(path: impl Into<String>, detail: impl AsRef<str>) -> DomainError {
    DomainError::new(
        ErrorCategory::Validation,
        code::INVALID_ARGUMENT,
        detail.as_ref().to_string(),
    )
    .with_path(path)
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::idempotency::IdempotencyPolicy;

    fn object(properties: &[&str]) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        map.insert("type".to_string(), serde_json::json!("object"));
        map.insert(
            "properties".to_string(),
            serde_json::Value::Object(
                properties
                    .iter()
                    .map(|key| ((*key).to_string(), serde_json::json!({ "type": "string" })))
                    .collect(),
            ),
        );
        serde_json::Value::Object(map)
    }

    /// 阶段 1 真实形态的最小可用定义（与 F7 要注册的 `model.create` 同形状）。
    fn draft() -> CapabilityDefinitionBuilder {
        CapabilityDefinition::draft_implementation_only(
            CapabilityId::parse("model.create").unwrap(),
            "创建模型",
            "创建正式模型资产并产出首个修订",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(object(&["model_type", "payload"]))
        .output_schema(object(&["model_id", "revision_id"]))
        .risk_level(RiskLevel::R1)
        .permission_requirement("model:create")
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_millis(5_000)
        .side_effect(SideEffect::ModelMutation)
    }

    #[test]
    fn vocabularies_are_transcribed_from_the_specs() {
        assert_eq!(CapabilityCategory::ALL.len(), 8);
        assert_eq!(
            RiskLevel::ALL
                .iter()
                .copied()
                .map(RiskLevel::as_str)
                .collect::<Vec<_>>(),
            vec!["R0", "R1", "R2", "R3"]
        );
        assert_eq!(
            SideEffect::ALL
                .iter()
                .map(|kind| (*kind).as_str())
                .collect::<Vec<_>>(),
            vec![
                "READ_ONLY",
                "MODEL_MUTATION",
                "ASSET_MUTATION",
                "PROJECT_MUTATION",
                "EXTERNAL_EXECUTION"
            ]
        );
        // ARCH-006 §7.2 表格里的异步模式稳定串是 ASYNC。
        assert_eq!(ExecutionMode::Asynchronous.as_str(), "ASYNC");
        for category in CapabilityCategory::ALL {
            assert_eq!(CapabilityCategory::parse(category.as_str()), Some(category));
        }
        for status in CapabilityStatus::ALL {
            assert_eq!(CapabilityStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(CapabilityStatus::parse("SUSPENDED"), None);
    }

    #[test]
    fn definition_is_complete_or_reports_every_missing_field() {
        let built = draft().build().unwrap();
        assert_eq!(built.capability_id().as_str(), "model.create");
        assert_eq!(built.version(), CapabilityVersion::new(1, 0, 0));
        assert_eq!(built.status(), CapabilityStatus::Draft);
        // 缺字段一次性报全，而不是逐个试（§4.2 注册前检查的可操作性）。
        let missing = CapabilityDefinition::draft_implementation_only(
            CapabilityId::parse("model.read").unwrap(),
            "读取模型",
            "按身份读取模型",
            CapabilityCategory::Model,
        )
        .risk_level(RiskLevel::R0)
        .build()
        .expect_err("缺大半必填字段");
        assert!(
            missing.message.contains("input_schema")
                && missing.message.contains("version")
                && missing.message.contains("side_effect"),
            "{missing}"
        );
    }

    #[test]
    fn schema_and_permission_are_checked_before_registration() {
        // Schema 不是对象 / 是空对象 / type 形态不对。
        for bad in [
            serde_json::json!([]),
            serde_json::json!({}),
            serde_json::json!({ "type": 3 }),
            serde_json::json!({ "type": [] }),
        ] {
            let err = draft()
                .input_schema(bad.clone())
                .build()
                .expect_err(&format!("{bad} 不该被当成有效输入契约"));
            assert_eq!(err.category, ErrorCategory::Validation);
        }
        for bad_permission in ["model", "model:create:extra", "MODEL:create", "model:  "].iter() {
            assert!(
                draft()
                    .permission_requirement(*bad_permission)
                    .build()
                    .is_err(),
                "{bad_permission:?} 不是合法权限要求"
            );
        }
        assert!(
            draft()
                .permission_requirement("model:create")
                .build()
                .is_ok()
        );
    }

    #[test]
    fn risk_level_must_match_declared_side_effect() {
        // §8.3 + ARCH-006 §8.2：写副作用却申报 R0（只读/低风险）等于给高风险操作开后门。
        let err = draft()
            .risk_level(RiskLevel::R0)
            .build()
            .expect_err("MODEL_MUTATION 不得申报 R0");
        assert!(err.message.contains("R0"), "{err}");
        // 只读能力反过来也不该虚报高风险。
        let readable = CapabilityDefinition::draft_implementation_only(
            CapabilityId::parse("model.read").unwrap(),
            "读取模型",
            "按身份读取模型资产",
            CapabilityCategory::Model,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(object(&["model_id"]))
        .output_schema(object(&["model"]))
        .risk_level(RiskLevel::R0)
        .permission_requirement("model:read")
        .idempotency(IdempotencyPolicy::NaturalKey)
        .timeout_millis(2_000)
        .side_effect(SideEffect::ReadOnly)
        .build();
        assert!(readable.is_ok(), "{readable:?}");
        assert!(!RiskLevel::R0.requires_explicit_grant());
        assert!(RiskLevel::R2.requires_explicit_grant() && RiskLevel::R3.is_high_risk());
    }

    #[test]
    fn category_must_not_contradict_capability_namespace() {
        // 与§3.3 末句直接相关：分类只是发现过滤器，一旦与 ID 命名空间互相矛盾，
        // 调用方就能靠改分类绕过按域发现与治理。
        let err = CapabilityDefinition::draft_implementation_only(
            CapabilityId::parse("model.create").unwrap(),
            "创建模型",
            "创建模型资产",
            CapabilityCategory::Project,
        )
        .version(CapabilityVersion::new(1, 0, 0))
        .input_schema(object(&["payload"]))
        .output_schema(object(&["model_id"]))
        .risk_level(RiskLevel::R1)
        .permission_requirement("model:create")
        .idempotency(IdempotencyPolicy::RequestKey)
        .timeout_millis(1_000)
        .side_effect(SideEffect::ModelMutation)
        .build()
        .expect_err("分类 PROJECT 与命名空间 `model` 矛盾");
        assert!(err.message.contains("矛盾"), "{err}");
        // SYSTEM 类允许跨域使用（`core.*` 等系统命名空间）。
        assert!(
            CapabilityCategory::System.matches_namespace(&CapabilityId::parse("core.gc").unwrap())
        );
    }

    #[test]
    fn status_transitions_follow_the_registered_table() {
        use CapabilityStatus::*;
        // 全矩阵：合法表逐项通过，其余一律非法（含自迁移）。
        let legal = [
            (Draft, Registered),
            (Draft, Disabled),
            (Registered, Active),
            (Registered, Disabled),
            (Active, Deprecated),
            (Active, Disabled),
            (Deprecated, Disabled),
            (Disabled, Active),
        ];
        for from in CapabilityStatus::ALL {
            for to in CapabilityStatus::ALL {
                let expected = legal.contains(&(from, to));
                assert_eq!(
                    from.can_transition_to(to),
                    expected,
                    "{} -> {} 判定与 §4.3 表不符",
                    from.as_str(),
                    to.as_str()
                );
            }
        }
        // 非法迁移：Conflict + INVALID_STATE（不得静默改状态字段）。
        let err = Active
            .ensure_transition(Registered)
            .expect_err("ACTIVE 不得退回 REGISTERED");
        assert_eq!(err.category, ErrorCategory::Conflict);
        assert_eq!(err.code, code::INVALID_STATE);
        // 唯一改状态入口。
        let mut definition = draft()
            .status(CapabilityStatus::Registered)
            .build()
            .unwrap();
        definition.transition_to(CapabilityStatus::Active).unwrap();
        assert_eq!(definition.status(), CapabilityStatus::Active);
        assert!(definition.transition_to(CapabilityStatus::Draft).is_err());
    }

    #[test]
    fn discovery_and_execution_gates_are_distinct() {
        use CapabilityStatus::*;
        // §4.3 四条约束：DRAFT 不可发现；REGISTERED 可登记但不可执行；
        // ACTIVE 可发现可执行；DEPRECATED 可查询但不推荐、仍可执行存量调用；DISABLED 禁止新执行。
        assert!(!Draft.is_discoverable() && !Draft.allows_execution());
        assert!(!Registered.is_discoverable() && !Registered.allows_execution());
        assert!(Active.is_discoverable() && Active.is_recommended() && Active.allows_execution());
        assert!(Deprecated.is_discoverable() && !Deprecated.is_recommended());
        assert!(!Disabled.is_discoverable() && !Disabled.allows_execution());
    }

    #[test]
    fn definition_round_trips_through_a_single_wire_form() {
        let built = draft().build().unwrap();
        let value = built.to_value();
        assert_eq!(CapabilityDefinition::from_value(&value).unwrap(), built);
        // 只有一套键名：线形态即 `to_value()` 的产物（R-14 教训的直接落实）。
        let derived = serde_json::to_value(Wire::from(built.clone())).unwrap();
        assert_eq!(derived, value, "derive 形态与 to_value 形态必须是同一份");
        assert_eq!(
            value.get("capability_id").and_then(|v| v.as_str()),
            Some("model.create")
        );
        // 未知字段、缺失字段、非对象一律被拒（读回不再信库里写着什么）。
        let mut tampered = value.as_object().unwrap().clone();
        tampered.insert("extension".to_string(), serde_json::json!(1));
        assert!(
            CapabilityDefinition::from_value(&serde_json::Value::Object(tampered.clone())).is_err()
        );
        tampered.remove("extension");
        tampered.remove("side_effect");
        assert!(CapabilityDefinition::from_value(&serde_json::Value::Object(tampered)).is_err());
        // 读回同样重跑校验：篡改超时为 0 的存档不会被静默接受。
        let mut zeroed = value.as_object().unwrap().clone();
        zeroed.insert("timeout_millis".to_string(), serde_json::json!(0));
        zeroed.remove("timeout_policy");
        let err = CapabilityDefinition::from_value(&serde_json::Value::Object(zeroed))
            .expect_err("超时 0 必须被拒");
        assert_eq!(err.code, code::INVALID_ARGUMENT);
    }

    #[test]
    fn timeout_policy_refuses_unbounded_declarations() {
        assert!(TimeoutPolicy::new(0).is_err());
        assert!(TimeoutPolicy::new(TimeoutPolicy::MAX_MILLIS + 1).is_err());
        let policy = TimeoutPolicy::new(30_000).unwrap();
        assert_eq!(policy.millis(), 30_000);
        assert_eq!(
            draft()
                .timeout_policy(policy)
                .build()
                .unwrap()
                .timeout_policy(),
            policy
        );
    }

    #[test]
    fn implementation_only_provenance_cannot_claim_a_matrix_ref() {
        // R-3：未经 BASE-03 评审的能力不得自称矩阵能力。
        let built = draft().build().unwrap();
        assert!(matches!(
            built.provenance(),
            CapabilityProvenance::ImplementationOnly
        ));
        assert_eq!(built.formal_ref(), None);
        let formal_ref = CapabilityMatrixRef::parse("CAP-MOD-01").unwrap();
        let formal = draft()
            .provenance(CapabilityProvenance::Formal(formal_ref.clone()))
            .build()
            .unwrap();
        assert_eq!(formal.formal_ref(), Some(&formal_ref));
        // 形态串 `model.create` 不会被误当成矩阵编号。
        assert!(CapabilityMatrixRef::parse("model.create").is_err());
    }

    #[test]
    fn contract_key_is_stable_across_display_changes() {
        let built = draft().build().unwrap();
        let renamed = CapabilityDefinition::from_value(&{
            let mut value = built.to_value();
            let map = value.as_object_mut().unwrap();
            map.insert("name".to_string(), serde_json::json!("改名"));
            map.insert(
                "description".to_string(),
                serde_json::json!("改名后的说明，仍属同一契约"),
            );
            value
        })
        .unwrap();
        // §3.1：名称/说明变化不改身份与契约键。
        assert_eq!(renamed.contract_key(), built.contract_key());
        assert_ne!(renamed.name(), built.name());
        // 版本变化才产生新契约键。
        let bumped = CapabilityDefinition::from_value(&{
            let mut value = built.to_value();
            value["version"] = serde_json::json!("1.1.0");
            value
        })
        .unwrap();
        assert_ne!(bumped.contract_key(), built.contract_key());
    }
}
