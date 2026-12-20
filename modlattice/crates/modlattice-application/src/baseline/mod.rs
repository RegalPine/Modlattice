//! Baseline 用例（完整 P0 收口 B04 §3/§4）。
//!
//! ## 两类基线，语义不合并
//!
//! | 基线 | 承载 | 端口 | 冻结对象 |
//! |---|---|---|---|
//! | Model Baseline | `model_baselines` + `model_baseline_members` | [`BaselineRepository::create`]（原子） | 一组模型的确定修订 |
//! | Requirement Baseline | `requirement.baseline` 内容类型（Model + 不可变 Revision） | [`ModelAssetService::create`] | 已确认需求及其修订摘要 + 确认主体 |
//!
//! 两者不能互相伪装：Model Baseline 的成员是「任意模型的修订」，Requirement Baseline
//! 额外要求成员处于 `CONFIRMED` 且来源齐全。把后者塞进前者会让「未确认需求被冻结」
//! 这一负例无处落地（计划 §3 明令）。
//!
//! ## Revision create 不是「创建基线」
//!
//! 计划 §4 明确 `model.revision.create` 不能作为基线的 `delegatesTo`：追加修订只改一个
//! 模型的状态，基线冻结的是**一组**模型的确定状态。本模块因此是基线冻结的唯一应用入口。
//!
//! ## 拒绝即整体回滚
//!
//! [`BaselineService::create_model_baseline`] 在任何一项校验失败时**先于**任何写库动作返回
//! 错误，因此不存在「半成员基线」；写入后仍回读 `get` + `members` 核对成员数量与身份，
//! 兑现「返回真实 BaselineId 并回读」。

use std::sync::Arc;

use modlattice_kernel::{
    ActorId, BaselineId, ContentDigest, DomainError, ErrorCategory, ModelId, PrincipalId,
    RevisionId, Timestamp, code,
};
use modlattice_model::{AuditStamp, BaselineMember, ModelBaseline, ModelName, ModelTypeKey};
use modlattice_repository::{BaselineRepository, RevisionState};
use modlattice_requirement::RequirementStatus;
use serde_json::{Value, json};

use crate::error::{ApplicationError, ApplicationResult};
use crate::model::{AssetWrite, CreateAsset, ModelAssetService, lift_repo, not_found, use_case};

/// Requirement Baseline 的独立内容类型键（不占用 `model.*` 语义）。
pub const REQUIREMENT_BASELINE_MODEL_TYPE: &str = "requirement.baseline";
/// Requirement Baseline 契约的钉定版本。
///
/// 需求规格的内容类型键不在这里重复声明：唯一权威是
/// [`REQUIREMENT_SPEC_MODEL_TYPE`](crate::requirement::store::REQUIREMENT_SPEC_MODEL_TYPE)，
/// 两处各写一份会让基线成员校验与规格写入用到不同的键（同义两名，MLT-03-04 禁止）。
pub const REQUIREMENT_BASELINE_SCHEMA_VERSION: &str = "1.0.0";
/// 需求基线条目类型：普通需求条目。
pub const ENTRY_REQUIREMENT: &str = "REQUIREMENT";
/// 需求基线条目类型：决策记录条目（由已确认的澄清落地派生）。
pub const ENTRY_DECISION: &str = "DECISION";

/// 基线成员声明（调用方给出的期望坐标，逐项都要与库内事实核对）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineMemberInput {
    /// 成员模型。
    pub model_id: ModelId,
    /// 成员修订。
    pub revision_id: RevisionId,
    /// 调用方声称的内容摘要；`None` 表示「以库内摘要为准」。
    pub content_digest: Option<ContentDigest>,
}

/// Model Baseline 创建入参。
#[derive(Debug, Clone)]
pub struct CreateModelBaseline<'a> {
    /// 冻结主体。
    pub actor: ActorId,
    /// 基线名称。
    pub name: &'a str,
    /// 说明。
    pub description: Option<&'a str>,
    /// 成员声明（至少一项）。
    pub members: Vec<BaselineMemberInput>,
}

/// Model Baseline 创建结论（真实身份，已回读）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelBaselineReceipt {
    /// 库内分配的基线身份。
    pub baseline_id: BaselineId,
    /// 成员数量。
    pub member_count: usize,
    /// 成员集合摘要（顺序无关）。
    pub members_digest: ContentDigest,
}

/// Model Baseline 用例。
pub struct BaselineService {
    assets: Arc<ModelAssetService>,
    baselines: Arc<dyn BaselineRepository>,
}

impl BaselineService {
    /// 以模型资产用例与基线端口构造。
    #[must_use]
    pub fn new(assets: Arc<ModelAssetService>, baselines: Arc<dyn BaselineRepository>) -> Self {
        Self { assets, baselines }
    }

    /// 原子创建 Model Baseline：校验 → 冻结 → 回读。
    ///
    /// 逐项校验（任一不过即以错误返回，不产生任何写入）：
    /// 1. 成员非空（空集合不构成基线）；
    /// 2. 成员修订存在于库内（不得凭空调用方声明的身份）；
    /// 3. 修订确实属于声称的模型（跨模型伪造拒绝）；
    /// 4. 修订写入状态为 `COMMITTED`（PREPARED / FAILED 不得被冻结）；
    /// 5. 声称摘要与落库摘要一致（错误摘要拒绝）；
    /// 6. 同一模型只能出现一次（[`ModelBaseline::create`] 复核）。
    pub fn create_model_baseline(
        &self,
        cmd: CreateModelBaseline<'_>,
    ) -> ApplicationResult<ModelBaselineReceipt> {
        const USE_CASE: &str = "create_model_baseline";
        if cmd.members.is_empty() {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::BUSINESS_RULE_VIOLATION,
                    "空成员集合不构成基线（MLT-IMPL-06 §10）",
                ),
                USE_CASE,
            ));
        }
        let mut members: Vec<BaselineMember> = Vec::with_capacity(cmd.members.len());
        let mut seen_models: Vec<ModelId> = Vec::with_capacity(cmd.members.len());
        for input in &cmd.members {
            if seen_models.contains(&input.model_id) {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Conflict,
                        code::VERSION_CONFLICT,
                        format!(
                            "模型 {} 在一次基线里只能冻结一个状态",
                            input.model_id.to_text()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            seen_models.push(input.model_id);
            let revision = self
                .assets
                .load_revision(input.revision_id)?
                .ok_or_else(|| {
                    ApplicationError::new(
                        not_found("Revision", &input.revision_id.to_text()),
                        USE_CASE,
                    )
                })?;
            // 跨资源伪造：声称属于 A 模型，实际是 B 模型的修订。
            if revision.model_id() != input.model_id {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Conflict,
                        code::INCOMPATIBLE_ASSET,
                        format!(
                            "修订 {} 属于模型 {}，不属于声称的模型 {}",
                            input.revision_id.to_text(),
                            revision.model_id().to_text(),
                            input.model_id.to_text()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            if self.assets.revision_state(input.revision_id)? != Some(RevisionState::Committed) {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Validation,
                        code::INVALID_STATE,
                        format!(
                            "修订 {} 未 COMMITTED，不得进入基线",
                            input.revision_id.to_text()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            // 只在「声称摘要 ≠ 落库摘要」时报错：相等时无事，缺省声明则以库内为准。
            if let Some(claimed) = input
                .content_digest
                .filter(|claimed| *claimed != revision.content_digest())
            {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Validation,
                        code::VALIDATION_FAILED,
                        format!(
                            "修订 {} 的摘要与落库内容不符：声称 {claimed} / 实为 {}",
                            input.revision_id.to_text(),
                            revision.content_digest()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            members.push(BaselineMember::from_revision(&revision));
        }
        let stamp = AuditStamp::new(cmd.actor, Timestamp::now_utc());
        let name = ModelName::new(cmd.name).map_err(|err| use_case(err, USE_CASE))?;
        let baseline = ModelBaseline::create(name, cmd.description, members, stamp)
            .map_err(|err| use_case(err, USE_CASE))?;
        self.baselines.create(&baseline).map_err(lift_repo)?;
        // 回读核对：身份必须真实落库，成员明细必须齐。
        let stored = self
            .baselines
            .get(baseline.baseline_id())
            .map_err(lift_repo)?
            .ok_or_else(|| {
                ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Internal,
                        code::INTERNAL_ERROR,
                        format!("基线 {} 创建后不可回读", baseline.baseline_id().to_text()),
                    ),
                    USE_CASE,
                )
            })?;
        let rows = self
            .baselines
            .members(baseline.baseline_id())
            .map_err(lift_repo)?;
        if rows.len() != cmd.members.len() || rows.len() != stored.members().len() {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Internal,
                    code::INTERNAL_ERROR,
                    format!(
                        "基线 {} 的成员回读数量不符：声明 {} / 明细 {} / 聚合 {}",
                        baseline.baseline_id().to_text(),
                        cmd.members.len(),
                        rows.len(),
                        stored.members().len()
                    ),
                ),
                USE_CASE,
            ));
        }
        Ok(ModelBaselineReceipt {
            baseline_id: baseline.baseline_id(),
            member_count: rows.len(),
            members_digest: stored.digest(),
        })
    }

    /// 反向查询：某模型被哪些基线冻结（供影响分析）。
    pub fn baselines_containing(&self, model_id: ModelId) -> ApplicationResult<Vec<BaselineId>> {
        self.baselines
            .baselines_containing(model_id)
            .map_err(lift_repo)
    }
}

/// Requirement Baseline 成员声明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementBaselineMember {
    /// 需求业务身份文本。
    pub requirement_id: String,
    /// 承载该需求的模型。
    pub model_id: ModelId,
    /// 冻结的需求修订。
    pub revision_id: RevisionId,
    /// 条目类型（[`ENTRY_REQUIREMENT`] / [`ENTRY_DECISION`]）。
    pub entry_kind: &'static str,
}

/// Requirement Baseline 冻结入参。
#[derive(Debug, Clone)]
pub struct FreezeRequirementBaseline<'a> {
    /// 发起写入的主体（审计戳）。
    pub actor: ActorId,
    /// 确认主体：需求经谁确认才进入基线（与写入主体可不同，必须留痕）。
    pub confirming_principal: PrincipalId,
    /// 基线名称。
    pub name: &'a str,
    /// 冻结成员。
    pub members: Vec<RequirementBaselineMember>,
}

/// Requirement Baseline 冻结结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementBaselineReceipt {
    /// 承载基线的模型资产。
    pub model_id: ModelId,
    /// 不可变修订。
    pub revision_id: RevisionId,
    /// 冻结清单摘要。
    pub content_digest: ContentDigest,
    /// 成员条目数量。
    pub member_count: usize,
}

/// Requirement Baseline 用例：以 `requirement.baseline` 内容类型承载冻结清单。
pub struct RequirementBaselineService {
    assets: Arc<ModelAssetService>,
}

impl RequirementBaselineService {
    /// 以模型资产用例构造（Requirement Baseline 不需要 `model_baselines` 表）。
    #[must_use]
    pub fn new(assets: Arc<ModelAssetService>) -> Self {
        Self { assets }
    }

    /// 共享的模型资产用例（读取成员修订用）。
    #[must_use]
    pub fn assets(&self) -> &Arc<ModelAssetService> {
        &self.assets
    }

    /// 冻结需求基线。
    ///
    /// 硬约束（计划 §3「只有成员已确认、来源齐全时允许冻结」）：
    /// - 成员非空；
    /// - 每条需求成员的落库载荷 `identity.status == CONFIRMED`，否则拒绝；
    /// - 每条需求成员的 `traceability.sourceReferences` 至少一条非空，否则拒绝；
    /// - 成员修订必须真实存在且 `COMMITTED`；
    /// - 决策条目只接受其 `requirement_id` 已被需求成员覆盖的项（决策不得凭空引入需求）。
    pub fn freeze(
        &self,
        cmd: FreezeRequirementBaseline<'_>,
    ) -> ApplicationResult<RequirementBaselineReceipt> {
        const USE_CASE: &str = "freeze_requirement_baseline";
        if cmd.members.is_empty() {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::BUSINESS_RULE_VIOLATION,
                    "空清单不构成需求基线",
                ),
                USE_CASE,
            ));
        }
        let mut entries: Vec<Value> = Vec::with_capacity(cmd.members.len());
        let mut covered: Vec<String> = Vec::new();
        for member in &cmd.members {
            let revision = self
                .assets
                .load_revision(member.revision_id)?
                .ok_or_else(|| {
                    ApplicationError::new(
                        not_found("Revision", &member.revision_id.to_text()),
                        USE_CASE,
                    )
                })?;
            if revision.model_id() != member.model_id {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Conflict,
                        code::INCOMPATIBLE_ASSET,
                        format!(
                            "修订 {} 不属于模型 {}",
                            member.revision_id.to_text(),
                            member.model_id.to_text()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            if self.assets.revision_state(member.revision_id)? != Some(RevisionState::Committed) {
                return Err(ApplicationError::new(
                    DomainError::new(
                        ErrorCategory::Validation,
                        code::INVALID_STATE,
                        format!(
                            "修订 {} 未 COMMITTED，不得冻结进需求基线",
                            member.revision_id.to_text()
                        ),
                    ),
                    USE_CASE,
                ));
            }
            let payload = revision.content().payload();
            if member.entry_kind == ENTRY_REQUIREMENT {
                Self::ensure_confirmed_with_sources(
                    USE_CASE,
                    member.requirement_id.as_str(),
                    payload,
                )?;
                covered.push(member.requirement_id.clone());
            } else {
                let owner = payload
                    .get("requirementId")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                if !covered.iter().any(|id| id == owner) && owner != member.requirement_id {
                    return Err(ApplicationError::new(
                        DomainError::new(
                            ErrorCategory::Validation,
                            code::DEPENDENCY_NOT_SATISFIED,
                            format!(
                                "决策条目 `{}·{}` 关联的需求 {} 未进入基线",
                                ENTRY_DECISION, member.requirement_id, owner
                            ),
                        ),
                        USE_CASE,
                    ));
                }
                covered.push(member.requirement_id.clone());
            }
            entries.push(json!({
                "entryKind": member.entry_kind,
                "requirementId": member.requirement_id,
                "modelId": member.model_id.to_text(),
                "revisionId": member.revision_id.to_text(),
                "contentDigest": revision.content_digest().to_string(),
            }));
        }
        // 确定性排序：冻结清单摘要必须与调用方传入顺序无关（同输入 → 同摘要）。
        entries.sort_by(|left, right| {
            let key = |value: &Value| {
                (
                    value["entryKind"].as_str().unwrap_or_default().to_string(),
                    value["requirementId"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                )
            };
            key(left).cmp(&key(right))
        });
        let frozen_at = Timestamp::now_utc();
        let payload = json!({
            "kind": REQUIREMENT_BASELINE_MODEL_TYPE,
            "confirmingPrincipal": cmd.confirming_principal.to_text(),
            "frozenAt": frozen_at.to_string(),
            "entryCount": entries.len(),
            "entries": entries,
        });
        let write: AssetWrite = self.assets.create(CreateAsset {
            actor: cmd.actor,
            model_type: REQUIREMENT_BASELINE_MODEL_TYPE,
            name: cmd.name,
            schema_version: REQUIREMENT_BASELINE_SCHEMA_VERSION,
            change_summary: "需求基线冻结",
            payload,
        })?;
        Ok(RequirementBaselineReceipt {
            model_id: write.model_id,
            revision_id: write.revision_id,
            content_digest: write.content_digest,
            member_count: entries.len(),
        })
    }

    /// 读取一条需求基线的冻结清单。
    pub fn read(&self, model_id: ModelId) -> ApplicationResult<Option<(RevisionId, Value)>> {
        self.assets.read_payload(model_id)
    }

    /// 校验需求成员「已确认 + 来源齐全」，并把失败原因定位到具体需求。
    fn ensure_confirmed_with_sources(
        use_case_name: &'static str,
        requirement_id: &str,
        payload: &Value,
    ) -> ApplicationResult<()> {
        let status = payload
            .get("identity")
            .and_then(|value| value.get("status"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let parsed = RequirementStatus::parse(status).ok_or_else(|| {
            ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::INVALID_VALUE,
                    format!("需求 `{requirement_id}` 的落库状态无法识别：`{status}`"),
                ),
                use_case_name,
            )
        })?;
        if parsed != RequirementStatus::Confirmed {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::BUSINESS_RULE_VIOLATION,
                    format!(
                        "需求 `{requirement_id}` 处于 {}，未确认的需求不得进入基线",
                        parsed.as_str()
                    ),
                ),
                use_case_name,
            ));
        }
        let sourced = payload
            .get("traceability")
            .and_then(|value| value.get("sourceReferences"))
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(Value::as_str)
                    .any(|text| !text.trim().is_empty())
            })
            .unwrap_or(false);
        if !sourced {
            return Err(ApplicationError::new(
                DomainError::new(
                    ErrorCategory::Validation,
                    code::DEPENDENCY_NOT_SATISFIED,
                    format!("需求 `{requirement_id}` 缺少来源引用，不得进入基线"),
                ),
                use_case_name,
            ));
        }
        Ok(())
    }
}

/// 校验内容类型键可用（提前失败，避免把非法键带进仓储调用栈）。
pub fn validate_model_type_key(text: &str) -> ApplicationResult<ModelTypeKey> {
    ModelTypeKey::new(text).map_err(|err| use_case(err, "validate_model_type_key"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn requirement_baseline_type_key_is_valid_dotted() {
        assert_eq!(
            validate_model_type_key(REQUIREMENT_BASELINE_MODEL_TYPE)
                .unwrap()
                .as_str(),
            "requirement.baseline"
        );
        assert!(validate_model_type_key("Bad Key").is_err());
    }

    #[test]
    fn unconfirmed_requirement_cannot_enter_baseline() {
        let payload = json!({
            "identity": { "status": "DRAFT" },
            "traceability": { "sourceReferences": ["doc#a"] }
        });
        let error = RequirementBaselineService::ensure_confirmed_with_sources(
            "freeze_requirement_baseline",
            "req-1",
            &payload,
        )
        .expect_err("未确认需求必须拒绝");
        assert_eq!(error.code(), code::BUSINESS_RULE_VIOLATION);
    }

    #[test]
    fn confirmed_requirement_without_sources_is_rejected() {
        let payload = json!({
            "identity": { "status": "CONFIRMED" },
            "traceability": { "sourceReferences": ["  "] }
        });
        let error = RequirementBaselineService::ensure_confirmed_with_sources(
            "freeze_requirement_baseline",
            "req-1",
            &payload,
        )
        .expect_err("缺来源必须拒绝");
        assert_eq!(error.code(), code::DEPENDENCY_NOT_SATISFIED);
    }
}
