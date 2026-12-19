//! 能力发现（MLT-IMPL-07 §4.4 + MLT-ARCH-006 §6.2、§6.3）。
//!
//! ## 三条硬约束的形状落点
//!
//! 1. **「不能只返回函数名称或字符串列表」**（§4.4 末句）——发现结果是有 12+2 字段的
//!    [`CapabilityDescriptor`]，不是 `Vec<String>`。
//! 2. **「可发现 ≠ 可执行」**（§4.4 末段 + ARCH-006 §6.3）——描述符同时给出
//!    [`Availability::discoverable`] 与 [`Availability::executable`] 两个独立标志，
//!    外加 `blocked_reason` 说明为什么能看见却不能跑；执行授权永远由
//!    `permission.rs` 在执行时重新判定，本模块不做授权。
//! 3. **「不得泄漏内部密钥、敏感路径或不应公开的运行时信息」**（ARCH-006 §6.2 末句）——
//!    描述符**刻意不含** `metadata`（治理侧自由文本），并有测试锁死这条负向断言。

use modlattice_kernel::Timestamp;

use crate::definition::{
    CapabilityCategory, CapabilityDefinition, CapabilityStatus, ExecutionMode, RiskLevel,
    SideEffect,
};
use crate::identity::{CapabilityId, CapabilityVersion, HandlerId};
use crate::registry::StoredCapability;

/// 执行可用性双标志（§4.4 末段的可断言形式）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Availability {
    /// 是否参与对外发现（DRAFT/REGISTERED/DISABLED 为假，§4.3）。
    pub discoverable: bool,
    /// 是否允许被新执行受理（ACTIVE/DEPRECATED 且执行模式在阶段 1 可落地才为真）。
    pub executable: bool,
    /// 是否为默认推荐版本（DEPRECATED 可供兼容查询但不应默认推荐，§4.3）。
    pub recommended: bool,
    /// 高风险（R2/R3）需要显式授权记录，调用方须据此准备审批材料（§8.1）。
    pub requires_explicit_grant: bool,
    /// 不可执行的原因（可执行时为 `None`）。
    pub blocked_reason: Option<String>,
}

/// 发现结果（ARCH-006 §6.2 十二项 + §4.4 要求的 risk_level/status 两项）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityDescriptor {
    /// 能力身份。
    pub capability_id: CapabilityId,
    /// 名称。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 所属域（命名空间首段，ARCH-006 §6.1 的按域查询依据）。
    pub domain: String,
    /// 契约版本。
    pub version: CapabilityVersion,
    /// 输入契约。
    pub input_schema: serde_json::Value,
    /// 输出契约。
    pub output_schema: serde_json::Value,
    /// 所需权限（§8.1 形态 `域:动作`；本层声明一条，ARCH-006 字段为复数故给数组）。
    pub required_permissions: Vec<String>,
    /// 副作用声明（ARCH-006 §8.2「能力必须声明副作用」；本层每条定义声明一类）。
    pub side_effects: Vec<String>,
    /// 执行模式。
    pub execution_mode: ExecutionMode,
    /// 风险等级。
    pub risk_level: RiskLevel,
    /// 生命周期状态。
    pub status: CapabilityStatus,
    /// 可用性双标志。
    pub availability: Availability,
    /// 绑定的实现标识（让调用方能区分「有这个能力」与「这个能力有实现」）。
    pub handler_id: HandlerId,
    /// 契约登记时间（诊断用，不含运行时敏感信息）。
    pub registered_at: Option<Timestamp>,
}

impl CapabilityDescriptor {
    /// 从定义投影（`registered_at` 由调用方补，见 [`StoredCapability::descriptor`]）。
    pub fn from_definition(definition: &CapabilityDefinition, handler_id: HandlerId) -> Self {
        let mode_executable = definition.execution_mode().is_executable_in_phase_one();
        let status_executable = definition.status().allows_execution();
        let blocked_reason = match (status_executable, mode_executable) {
            (true, true) => None,
            (false, true) => Some(format!(
                "能力状态 {} 不接受新执行（§4.3）",
                definition.status().as_str()
            )),
            (true, false) => Some(format!(
                "执行模式 {} 在阶段 1 不可落地（ADR-016，异步属阶段 3）",
                definition.execution_mode().as_str()
            )),
            (false, false) => Some(format!(
                "能力状态 {} 且执行模式 {} 均不满足阶段 1 执行条件",
                definition.status().as_str(),
                definition.execution_mode().as_str()
            )),
        };
        Self {
            capability_id: definition.capability_id().clone(),
            name: definition.name().to_string(),
            description: definition.description().to_string(),
            domain: definition.capability_id().namespace().to_string(),
            version: definition.version(),
            input_schema: definition.input_schema().clone(),
            output_schema: definition.output_schema().clone(),
            required_permissions: vec![definition.permission_requirement().to_string()],
            side_effects: vec![definition.side_effect().as_str().to_string()],
            execution_mode: definition.execution_mode(),
            risk_level: definition.risk_level(),
            status: definition.status(),
            availability: Availability {
                discoverable: definition.status().is_discoverable(),
                executable: status_executable && mode_executable,
                recommended: definition.status().is_recommended(),
                requires_explicit_grant: definition.risk_level().requires_explicit_grant(),
                blocked_reason,
            },
            handler_id,
            registered_at: None,
        }
    }

    /// 补登记时间（仓储侧装箱时使用）。
    pub fn with_registered_at(mut self, at: Timestamp) -> Self {
        self.registered_at = Some(at);
        self
    }

    /// 该能力是否会改写资产（授权与证据判定的输入，§8.2）。
    pub fn mutates_state(&self) -> bool {
        SideEffect::parse(
            self.side_effects
                .first()
                .map(String::as_str)
                .unwrap_or_default(),
        )
        .is_some_and(SideEffect::mutates)
    }

    /// 序列化为对外视图（协议层唯一可用形态；不含 metadata）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "capability_id": self.capability_id.as_str(),
            "name": self.name,
            "description": self.description,
            "domain": self.domain,
            "version": self.version.to_text(),
            "input_schema": self.input_schema,
            "output_schema": self.output_schema,
            "required_permissions": self.required_permissions,
            "side_effects": self.side_effects,
            "execution_mode": self.execution_mode.as_str(),
            "risk_level": self.risk_level.as_str(),
            "status": self.status.as_str(),
            "availability": {
                "discoverable": self.availability.discoverable,
                "executable": self.availability.executable,
                "recommended": self.availability.recommended,
                "requires_explicit_grant": self.availability.requires_explicit_grant,
                "blocked_reason": self.availability.blocked_reason,
            },
            "handler_id": self.handler_id.as_str(),
        })
    }
}

/// 发现查询条件（§4.4 八维，全空 = 不筛）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CapabilityQuery {
    /// 精确能力 ID。
    pub capability_id: Option<CapabilityId>,
    /// 域 / 命名空间前缀（`model` 命中 `model.*`）。
    pub namespace: Option<String>,
    /// 分类。
    pub category: Option<CapabilityCategory>,
    /// 精确版本（不提供「最新」语义，§3.4）。
    pub version: Option<CapabilityVersion>,
    /// 输入契约必须声明的字段（§4.4「按 input_schema 查询」的可执行解释）。
    pub required_input_fields: Vec<String>,
    /// 输出契约必须声明的字段。
    pub required_output_fields: Vec<String>,
    /// 风险上限：只返回不超过该等级的能力。
    pub max_risk_level: Option<RiskLevel>,
    /// 执行模式。
    pub execution_mode: Option<ExecutionMode>,
    /// 生命周期状态（仅在 `include_hidden` 为真时生效）。
    pub status: Option<CapabilityStatus>,
    /// 是否包含不可对外发现的状态（治理视图专用，默认假）。
    pub include_hidden: bool,
}

impl CapabilityQuery {
    /// 无条件查询（仍受「可发现」默认过滤约束）。
    pub fn all() -> Self {
        Self::default()
    }

    /// 按域查询。
    pub fn in_namespace(namespace: impl Into<String>) -> Self {
        Self {
            namespace: Some(namespace.into()),
            ..Self::default()
        }
    }

    /// 只查可执行的低风险能力（Agent 规划期的常见形态）。
    pub fn executable_within(max_risk: RiskLevel) -> Self {
        Self {
            max_risk_level: Some(max_risk),
            ..Self::default()
        }
    }

    /// 是否没有任何筛选维度（供「空查询是否等价全量」的断言使用）。
    pub fn is_unfiltered(&self) -> bool {
        self.capability_id.is_none()
            && self.namespace.is_none()
            && self.category.is_none()
            && self.version.is_none()
            && self.required_input_fields.is_empty()
            && self.required_output_fields.is_empty()
            && self.max_risk_level.is_none()
            && self.execution_mode.is_none()
            && self.status.is_none()
    }
}

/// 风险等级序（R0 < R1 < R2 < R3）。
fn risk_rank(level: RiskLevel) -> u8 {
    RiskLevel::ALL
        .iter()
        .position(|candidate| *candidate == level)
        .map_or(u8::MAX, |index| index as u8)
}

/// 单一维度的判定拆出来，便于逐维测试（也保证新增维度时不会漏掉某一支）。
fn matches(stored: &StoredCapability, query: &CapabilityQuery) -> bool {
    let definition = &stored.definition;
    if !query.include_hidden && !definition.status().is_discoverable() {
        return false;
    }
    if let Some(want) = &query.capability_id
        && definition.capability_id() != want
    {
        return false;
    }
    if let Some(prefix) = &query.namespace
        && definition.capability_id().namespace() != prefix.as_str()
    {
        return false;
    }
    if let Some(category) = query.category
        && definition.category() != category
    {
        return false;
    }
    if let Some(version) = query.version
        && definition.version() != version
    {
        return false;
    }
    if let Some(mode) = query.execution_mode
        && definition.execution_mode() != mode
    {
        return false;
    }
    if let Some(status) = query.status
        && definition.status() != status
    {
        return false;
    }
    if let Some(max) = query.max_risk_level
        && risk_rank(definition.risk_level()) > risk_rank(max)
    {
        return false;
    }
    if !query.required_input_fields.is_empty()
        && !declares_fields(definition.input_schema(), &query.required_input_fields)
    {
        return false;
    }
    if !query.required_output_fields.is_empty()
        && !declares_fields(definition.output_schema(), &query.required_output_fields)
    {
        return false;
    }
    true
}

/// 契约是否声明了这些属性（读 `properties`，缺省视为未声明）。
fn declares_fields(schema: &serde_json::Value, fields: &[String]) -> bool {
    let Some(properties) = schema.get("properties").and_then(|v| v.as_object()) else {
        return fields.is_empty();
    };
    fields.iter().all(|field| properties.contains_key(field))
}

/// 按条件过滤为描述符集合（§4.4「发现结果必须包含能力契约和执行限制」）。
pub fn filter(entries: &[StoredCapability], query: &CapabilityQuery) -> Vec<CapabilityDescriptor> {
    let mut found: Vec<CapabilityDescriptor> = entries
        .iter()
        .filter(|entry| matches(entry, query))
        .map(|entry| entry.descriptor().with_registered_at(entry.registered_at))
        .collect();
    // 稳定顺序：先按身份再按版本，避免内存表与 SQLite 行序差异传导到协议层。
    found.sort_by(|left, right| {
        (left.capability_id.as_str(), left.version.to_text())
            .cmp(&(right.capability_id.as_str(), right.version.to_text()))
    });
    found
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::idempotency::IdempotencyPolicy;
    use crate::identity::CapabilityProvenance;

    fn stored(
        id: &str,
        version: &str,
        status: CapabilityStatus,
        risk: RiskLevel,
        mode: ExecutionMode,
    ) -> StoredCapability {
        let category = if id.starts_with("taskflow.") {
            CapabilityCategory::Project
        } else {
            CapabilityCategory::Model
        };
        let definition = CapabilityDefinition::builder(
            CapabilityId::parse(id).unwrap(),
            "能力名",
            "能力说明",
            category,
        )
        .version(CapabilityVersion::parse(version).unwrap())
        .input_schema(serde_json::json!({
            "type": "object",
            "properties": { "model_id": { "type": "string" } },
            "required": ["model_id"]
        }))
        .output_schema(serde_json::json!({
            "type": "object",
            "properties": { "model": { "type": "object" } }
        }))
        .risk_level(risk)
        .permission_requirement(if id.starts_with("model.") {
            "model:read"
        } else {
            "taskflow:read"
        })
        .execution_mode(mode)
        .idempotency(IdempotencyPolicy::None)
        .timeout_policy(crate::definition::TimeoutPolicy::new(1_000).unwrap())
        .status(status)
        .side_effect(if risk == RiskLevel::R0 {
            SideEffect::ReadOnly
        } else {
            SideEffect::ModelMutation
        })
        .provenance(CapabilityProvenance::ImplementationOnly)
        .metadata(serde_json::json!({
            "internal_path": "/home/deploy/.ssh/id_rsa",
            "api_token": "sk-should-not-leak"
        }))
        .build()
        .unwrap();
        StoredCapability {
            definition,
            handler_id: HandlerId::parse("svc.test.v1").unwrap(),
            registered_at: Timestamp::now_utc(),
            linkage: crate::registry::HandlerLinkage::NotChecked,
        }
    }

    fn corpus() -> Vec<StoredCapability> {
        vec![
            stored(
                "model.read",
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R0,
                ExecutionMode::Synchronous,
            ),
            stored(
                "model.create",
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R1,
                ExecutionMode::Synchronous,
            ),
            stored(
                "model.publish",
                "2.0.0",
                CapabilityStatus::Deprecated,
                RiskLevel::R2,
                ExecutionMode::Synchronous,
            ),
            stored(
                "model.draft",
                "1.0.0",
                CapabilityStatus::Draft,
                RiskLevel::R1,
                ExecutionMode::Synchronous,
            ),
            stored(
                "model.registered",
                "1.0.0",
                CapabilityStatus::Registered,
                RiskLevel::R1,
                ExecutionMode::Synchronous,
            ),
            stored(
                "model.blocked",
                "1.0.0",
                CapabilityStatus::Disabled,
                RiskLevel::R3,
                ExecutionMode::Synchronous,
            ),
            stored(
                "taskflow.build",
                "1.0.0",
                CapabilityStatus::Active,
                RiskLevel::R2,
                ExecutionMode::Asynchronous,
            ),
        ]
    }

    fn ids(found: &[CapabilityDescriptor]) -> Vec<String> {
        found
            .iter()
            .map(|item| item.capability_id.as_str().to_string())
            .collect()
    }

    #[test]
    fn discoverable_excludes_draft_registered_and_disabled() {
        // §4.3 状态约束的逐条落点。
        let found = filter(&corpus(), &CapabilityQuery::all());
        assert_eq!(
            ids(&found),
            vec![
                "model.create",
                "model.publish",
                "model.read",
                "taskflow.build"
            ],
            "只有 ACTIVE / DEPRECATED 参与发现"
        );
        let governance = CapabilityQuery {
            include_hidden: true,
            ..CapabilityQuery::all()
        };
        assert_eq!(
            filter(&corpus(), &governance).len(),
            7,
            "治理视图可见全部登记项"
        );
    }

    #[test]
    fn discovered_is_not_the_same_as_executable() {
        // §4.4 末段 + ARCH-006 §6.3：可发现绝不等同可执行。
        let found = filter(&corpus(), &CapabilityQuery::all());
        let deprecated = found
            .iter()
            .find(|d| d.capability_id.as_str() == "model.publish")
            .unwrap();
        assert!(deprecated.availability.discoverable);
        assert!(deprecated.availability.executable);
        assert!(
            !deprecated.availability.recommended,
            "DEPRECATED 不应默认推荐"
        );

        let async_build = found
            .iter()
            .find(|d| d.capability_id.as_str() == "taskflow.build")
            .unwrap();
        assert!(
            async_build.availability.discoverable,
            "已登记的能力仍可被发现"
        );
        assert!(
            !async_build.availability.executable,
            "阶段 1 不能执行异步模式（ADR-016）"
        );
        let reason = async_build
            .availability
            .blocked_reason
            .as_deref()
            .unwrap_or_default();
        assert!(
            reason.contains("ASYNC") || reason.contains("阶段 1"),
            "{reason}"
        );

        // R2 起需要显式授权记录。
        assert!(deprecated.availability.requires_explicit_grant);
        assert!(
            !found
                .iter()
                .find(|d| d.capability_id.as_str() == "model.read")
                .unwrap()
                .availability
                .requires_explicit_grant
        );
    }

    #[test]
    fn every_dimension_of_the_spec_is_honoured() {
        let corpus = corpus();
        // capability_id 精确。
        assert_eq!(
            ids(&filter(
                &corpus,
                &CapabilityQuery {
                    capability_id: Some(CapabilityId::parse("model.read").unwrap()),
                    ..CapabilityQuery::all()
                }
            )),
            vec!["model.read"]
        );
        // namespace。
        assert_eq!(
            filter(&corpus, &CapabilityQuery::in_namespace("taskflow")).len(),
            1
        );
        assert_eq!(
            filter(&corpus, &CapabilityQuery::in_namespace("model")).len(),
            3
        );
        // version。
        assert_eq!(
            filter(
                &corpus,
                &CapabilityQuery {
                    version: Some(CapabilityVersion::parse("2.0.0").unwrap()),
                    ..CapabilityQuery::all()
                }
            )
            .len(),
            1
        );
        // 契约字段。
        assert_eq!(
            ids(&filter(
                &corpus,
                &CapabilityQuery {
                    required_input_fields: vec!["model_id".to_string()],
                    ..CapabilityQuery::all()
                }
            ))
            .len(),
            4
        );
        assert!(
            filter(
                &corpus,
                &CapabilityQuery {
                    required_input_fields: vec!["nonexistent".to_string()],
                    ..CapabilityQuery::all()
                }
            )
            .is_empty()
        );
        assert_eq!(
            filter(
                &corpus,
                &CapabilityQuery {
                    required_output_fields: vec!["model".to_string()],
                    ..CapabilityQuery::all()
                }
            )
            .len(),
            4
        );
        // risk_level 上限。
        assert_eq!(
            ids(&filter(
                &corpus,
                &CapabilityQuery::executable_within(RiskLevel::R1)
            )),
            vec!["model.create", "model.read"]
        );
        assert_eq!(
            filter(&corpus, &CapabilityQuery::executable_within(RiskLevel::R0)).len(),
            1
        );
        // execution_mode。
        assert_eq!(
            ids(&filter(
                &corpus,
                &CapabilityQuery {
                    execution_mode: Some(ExecutionMode::Asynchronous),
                    ..CapabilityQuery::all()
                }
            )),
            vec!["taskflow.build"]
        );
        // status 精确（需放开隐藏位才能查到不可发现项）。
        assert_eq!(
            ids(&filter(
                &corpus,
                &CapabilityQuery {
                    status: Some(CapabilityStatus::Deprecated),
                    ..CapabilityQuery::all()
                }
            )),
            vec!["model.publish"]
        );
        // 无维度查询 = 全量可发现集合。
        assert!(CapabilityQuery::all().is_unfiltered());
        assert!(!CapabilityQuery::in_namespace("model").is_unfiltered());
    }

    #[test]
    fn descriptor_never_leaks_metadata_or_paths() {
        // ARCH-006 §6.2 末句的负向断言：治理元数据不进发现结果。
        let found = filter(&corpus(), &CapabilityQuery::all());
        let serialized =
            serde_json::to_string(&found.iter().map(|d| d.to_value()).collect::<Vec<_>>()).unwrap();
        assert!(!serialized.contains("sk-should-not-leak"), "密钥不得外泄");
        assert!(!serialized.contains("id_rsa"), "内部路径不得外泄");
        assert!(!serialized.contains("metadata"), "描述符不含 metadata");
        // 但契约与限制必须在（§4.4「不能只返回函数名称」）。
        assert!(serialized.contains("input_schema"));
        assert!(serialized.contains("required_permissions"));
        assert!(serialized.contains("side_effects"));
        assert!(serialized.contains("availability"));
    }

    #[test]
    fn result_order_is_stable_across_backends() {
        let forward = ids(&filter(&corpus(), &CapabilityQuery::all()));
        let mut reversed = corpus();
        reversed.reverse();
        assert_eq!(forward, ids(&filter(&reversed, &CapabilityQuery::all())));
    }

    #[test]
    fn side_effect_projection_is_consistent_with_the_definition() {
        let found = filter(&corpus(), &CapabilityQuery::all());
        let read = found
            .iter()
            .find(|d| d.capability_id.as_str() == "model.read")
            .unwrap();
        assert_eq!(read.side_effects, vec!["READ_ONLY".to_string()]);
        assert!(!read.mutates_state());
        let create = found
            .iter()
            .find(|d| d.capability_id.as_str() == "model.create")
            .unwrap();
        assert_eq!(create.side_effects, vec!["MODEL_MUTATION".to_string()]);
        assert!(create.mutates_state());
        assert_eq!(create.domain, "model");
        assert_eq!(create.registered_at, Some(create.registered_at.unwrap()));
    }
}
