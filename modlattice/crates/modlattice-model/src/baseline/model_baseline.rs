//! 基线：一组被明确确认的模型状态（MLT-IMPL-04 §10、§11）。
//!
//! ## 三条约束的类型落点
//!
//! | §10 约束 | 落点 |
//! |---|---|
//! | 创建后不可静默改变成员集合 | 无 `&mut self` 方法、成员只在构造期给定；`members` 字段私有（见下方 `compile_fail`） |
//! | 每个成员必须指向明确模型状态 | [`BaselineMember`] 强制 `revision_id` + `content_digest` |
//! | 成员内容必须能够验证完整性 | [`ModelBaseline::verify_against`] 逐成员复检摘要 |
//! | 后续变化应创建新的 Baseline | 本类型不提供改集入口，演进只能 `ModelBaseline::assigning` 造新基线（新 `BaselineId`） |
//!
//! §11 的第七条「任何工程生成活动必须能够追溯实际使用的模型状态」由 [`ModelBaseline::digest`]
//! 提供单个可写入 Evidence 的指纹：它覆盖成员全集且与登记顺序无关。

use modlattice_kernel::{
    ActorId, BaselineId, ContentDigest, DomainResult, ModelId, Timestamp, canonical,
};
use serde::{Deserialize, Serialize};

use crate::baseline::baseline_member::BaselineMember;
use crate::entity::{AuditStamp, ModelName};
use crate::error::ModelFailure;
use crate::naming::{LONG_TEXT_MAX_CHARS, validate_multiline_text};
use crate::revision::ModelRevision;

/// 模型基线（§10）。
///
/// ## 反例（编译失败）
///
/// ```compile_fail
/// # use modlattice_model::ModelBaseline;
/// # fn tamper(baseline: &mut ModelBaseline) {
/// // §10「创建后不可静默改变成员集合」：集合私有且无改集方法。
/// baseline.members.clear();
/// # }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ModelBaseline {
    baseline_id: BaselineId,
    name: ModelName,
    description: Option<String>,
    members: Vec<BaselineMember>,
    created_at: Timestamp,
    created_by: ActorId,
    /// 成员集合摘要（构造期计算，因此不可能与成员内容脱节）。
    members_digest: ContentDigest,
}

impl ModelBaseline {
    /// 建立基线（自动分配 `BaselineId`）。
    pub fn create(
        name: ModelName,
        description: Option<&str>,
        members: Vec<BaselineMember>,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        Self::assign(BaselineId::generate(), name, description, members, created)
    }

    /// 建立基线并显式指定身份（两阶段写入与仓储恢复共用）。
    pub fn assign(
        baseline_id: BaselineId,
        name: ModelName,
        description: Option<&str>,
        members: Vec<BaselineMember>,
        created: AuditStamp,
    ) -> DomainResult<Self> {
        if baseline_id.is_nil() {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "ModelBaseline",
                "基线身份不得为 nil",
                "$.baseline_id",
            ));
        }
        if members.is_empty() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelBaseline",
                "空集合不构成基线（§10 冻结的是「一组」模型状态）",
                "$.members",
            ));
        }
        let mut seen: Vec<ModelId> = Vec::with_capacity(members.len());
        for member in &members {
            if seen.contains(&member.model_id()) {
                return Err(ModelFailure::InvariantViolation.error_at(
                    "ModelBaseline",
                    format!(
                        "模型 {} 出现多个成员：同一模型在一次基线里只能冻结一个状态",
                        member.model_id().to_text()
                    ),
                    "$.members[].modelId",
                ));
            }
            seen.push(member.model_id());
        }
        let description = match description {
            Some(text) => Some(validate_multiline_text(
                "ModelBaseline",
                "description",
                text,
                LONG_TEXT_MAX_CHARS,
            )?),
            None => None,
        };
        // 摘要按成员身份排序后计算：登记顺序不是领域事实。
        let mut sorted = members.clone();
        sorted.sort_by_key(|member| (member.model_id().to_text(), member.revision_id().to_text()));
        let members_digest = digest_of(&sorted)?;
        Ok(Self {
            baseline_id,
            name,
            description,
            members: sorted,
            created_at: created.at(),
            created_by: created.actor(),
            members_digest,
        })
    }

    /// 基线身份。
    pub fn baseline_id(&self) -> BaselineId {
        self.baseline_id
    }

    /// 名称（可读标签，不参与身份）。
    pub fn name(&self) -> &ModelName {
        &self.name
    }

    /// 说明。
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// 成员集合（已按身份排序，只读）。
    pub fn members(&self) -> &[BaselineMember] {
        &self.members
    }

    /// 成员数量。
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// 是否为空集合（构造期已禁止，保留以便与 `len` 成对出现）。
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// 创建时间。
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// 创建主体。
    pub fn created_by(&self) -> ActorId {
        self.created_by
    }

    /// 冻结的模型清单（升序）。
    pub fn model_ids(&self) -> Vec<ModelId> {
        self.members.iter().map(|m| m.model_id()).collect()
    }

    /// 查找某模型被冻结的状态。
    pub fn find(&self, model_id: ModelId) -> Option<&BaselineMember> {
        self.members.iter().find(|m| m.model_id() == model_id)
    }

    /// 用实际读到的修订复检基线可复现性（§10「用于生成活动的可复现输入」）。
    ///
    /// 未被本基线冻结的模型不会出现于此的拒绝范围——调用方应先 `find`。
    pub fn verify_against(&self, revisions: &[ModelRevision]) -> DomainResult<()> {
        for member in &self.members {
            let matched = revisions
                .iter()
                .find(|revision| revision.revision_id() == member.revision_id());
            let revision = matched.ok_or_else(|| {
                ModelFailure::TargetNotFound.error_at(
                    "ModelBaseline",
                    format!(
                        "基线成员指向的修订 {} 未提供，无法复检",
                        member.revision_id().to_text()
                    ),
                    "$.members[].revisionId",
                )
            })?;
            member.verify_against(revision)?;
        }
        Ok(())
    }

    /// 成员集合摘要（写入 Evidence 的单一指纹）。
    pub fn digest(&self) -> ContentDigest {
        self.members_digest
    }

    /// 结构表示：五段固定键（成员已排序，顺序无关）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "baselineId": self.baseline_id.to_text(),
            "createdBy": self.created_by.to_text(),
            "createdAt": self.created_at.to_canonical_text(),
            "description": self.description,
            "members": self.members.iter().map(|m| m.to_value()).collect::<Vec<_>>(),
            "name": self.name.as_str(),
        })
    }
}

/// 成员集合的规范化摘要。
fn digest_of(members: &[BaselineMember]) -> DomainResult<ContentDigest> {
    let value = serde_json::Value::Array(
        members
            .iter()
            .map(|member| member.to_value())
            .collect::<Vec<_>>(),
    );
    canonical::digest(&value)
}

// 持久化/传输形态：成员集合与摘要一并携带，读取时重算并比对（防止「集合被改而摘要没改」）。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineWire {
    baseline_id: BaselineId,
    name: ModelName,
    description: Option<String>,
    members: Vec<BaselineMember>,
    created_at: Timestamp,
    created_by: ActorId,
    members_digest: ContentDigest,
}

impl Serialize for ModelBaseline {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        BaselineWire {
            baseline_id: self.baseline_id,
            name: self.name.clone(),
            description: self.description.clone(),
            members: self.members.clone(),
            created_at: self.created_at,
            created_by: self.created_by,
            members_digest: self.members_digest,
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelBaseline {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = BaselineWire::deserialize(deserializer)?;
        let baseline = Self::assign(
            wire.baseline_id,
            wire.name,
            wire.description.as_deref(),
            wire.members,
            AuditStamp::new(wire.created_by, wire.created_at),
        )
        .map_err(serde::de::Error::custom)?;
        if baseline.members_digest != wire.members_digest {
            return Err(serde::de::Error::custom(
                "基线成员集合与记录的摘要不符（内容被改动或口径不一致）",
            ));
        }
        Ok(baseline)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::{ModelContent, SchemaReference, SchemaVersion};
    use modlattice_kernel::error::{ErrorCategory, code};
    use modlattice_kernel::{RevisionId, SchemaId};

    fn model(seed: u32) -> ModelId {
        ModelId::parse(&format!("{seed:08}-0000-4000-8000-000000000000")).unwrap()
    }

    fn actor() -> ActorId {
        ActorId::parse("00000003-0000-4000-8000-000000000000").unwrap()
    }

    fn stamp(hour: &str) -> AuditStamp {
        AuditStamp::new(
            actor(),
            Timestamp::parse_canonical(&format!("2026-12-19T{hour}:00:00.000000Z")).unwrap(),
        )
    }

    fn revision(seed: u32, payload: u32, hour: &str) -> ModelRevision {
        ModelRevision::draft(
            model(seed),
            None,
            ModelContent::new(
                SchemaReference::new(
                    SchemaId::parse("00000002-0000-4000-8000-000000000000").unwrap(),
                    SchemaVersion::new("1.0.0").unwrap(),
                ),
                serde_json::json!({"seq": payload}),
            )
            .unwrap(),
            "初始修订",
            stamp(hour),
        )
        .unwrap()
    }

    fn baseline() -> (ModelBaseline, Vec<ModelRevision>) {
        let first = revision(1, 10, "08");
        let second = revision(2, 20, "08");
        let members = vec![
            BaselineMember::from_revision(&second),
            BaselineMember::from_revision(&first),
        ];
        let subject = ModelBaseline::create(
            ModelName::new("首个基线").unwrap(),
            Some("冻结需求与领域模型"),
            members,
            stamp("09"),
        )
        .unwrap();
        (subject, vec![first, second])
    }

    #[test]
    fn baseline_freese_several_model_states() {
        let (subject, revisions) = baseline();
        assert_eq!(subject.len(), 2, "§10 一例即冻结多个模型状态");
        assert!(!subject.is_empty());
        assert_eq!(subject.name().as_str(), "首个基线");
        assert_eq!(subject.description(), Some("冻结需求与领域模型"));
        assert_eq!(subject.created_at(), stamp("09").at());
        assert_eq!(subject.created_by(), actor());
        assert_eq!(
            subject.model_ids(),
            vec![model(1), model(2)],
            "成员按身份升序，登记顺序不进领域事实"
        );
        assert_eq!(
            subject.find(model(2)).unwrap().revision_id(),
            revisions[1].revision_id()
        );
        assert!(subject.find(model(9)).is_none());
        assert!(subject.verify_against(&revisions).is_ok());
    }

    #[test]
    fn membership_order_does_not_change_the_baseline_digest() {
        let first = revision(1, 10, "08");
        let second = revision(2, 20, "08");
        let left = ModelBaseline::create(
            ModelName::new("基线").unwrap(),
            None,
            vec![
                BaselineMember::from_revision(&first),
                BaselineMember::from_revision(&second),
            ],
            stamp("09"),
        )
        .unwrap();
        let right = ModelBaseline::create(
            ModelName::new("基线").unwrap(),
            None,
            vec![
                BaselineMember::from_revision(&second),
                BaselineMember::from_revision(&first),
            ],
            stamp("09"),
        )
        .unwrap();
        assert_eq!(left.digest(), right.digest());
        assert_eq!(
            left.members(),
            right.members(),
            "成员登记顺序不是领域事实：集合必须归一到同一有序形式"
        );
        // 基线身份是创建时分配的随机值，不列入本例对比（可比字段已逐一对齐）。
        assert_eq!(left.name(), right.name());
        assert_eq!(left.created_at(), right.created_at());

        // 换掉任一成员即改变集合摘要（§10：要变就新建基线）。
        let moved = ModelBaseline::create(
            ModelName::new("基线").unwrap(),
            None,
            vec![
                BaselineMember::from_revision(&first),
                BaselineMember::from_revision(&revision(2, 21, "08")),
            ],
            stamp("09"),
        )
        .unwrap();
        assert_ne!(moved.digest(), left.digest());
    }

    #[test]
    fn empty_and_duplicated_membership_are_refused() {
        let error =
            ModelBaseline::create(ModelName::new("空基线").unwrap(), None, vec![], stamp("09"))
                .unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.members"));

        let first = revision(1, 10, "08");
        let error = ModelBaseline::create(
            ModelName::new("重复模型").unwrap(),
            None,
            vec![
                BaselineMember::from_revision(&first),
                BaselineMember::at_revision(
                    first.model_id(),
                    RevisionId::parse("0000000a-0000-4000-8000-000000000000").unwrap(),
                    first.content_digest(),
                )
                .unwrap(),
            ],
            stamp("09"),
        )
        .unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.members[].modelId"));
    }

    #[test]
    fn verification_names_the_missing_state() {
        let (subject, revisions) = baseline();
        let error = subject.verify_against(&revisions[..1]).unwrap_err();
        assert_eq!(
            (error.category, error.code),
            (ErrorCategory::NotFound, code::RESOURCE_NOT_FOUND)
        );
        assert_eq!(error.path.as_deref(), Some("$.members[].revisionId"));
        assert!(error.message.contains("未提供，无法复检"));
    }

    #[test]
    fn serde_round_trip_recomputes_and_compares_the_digest() {
        let (subject, _) = baseline();
        let value = serde_json::to_value(&subject).unwrap();
        let back: ModelBaseline = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(back, subject);

        // 改成员不改摘要的篡改必须在读取时暴露（§10「不可静默改变」的存储侧对应物）。
        let mut tampered = value.as_object().unwrap().clone();
        let mut members = tampered["members"].as_array().unwrap().clone();
        members.pop();
        tampered.insert("members".into(), serde_json::Value::Array(members));
        assert!(
            serde_json::from_value::<ModelBaseline>(serde_json::Value::Object(tampered)).is_err()
        );
    }
}
