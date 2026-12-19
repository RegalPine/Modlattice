//! 验收标准（MLT-05-03 §8 / §11）。
//!
//! ## 每条 AC 独立身份 + 五项必填
//!
//! MLT-05-03 §8.1「每项验收标准必须具有独立身份」+ §8.3 六字段（id / statement /
//! verificationMethod / expectedResult / priority / status）在本模块落到
//! [`AcceptanceCriterion`]。§8.2 的「可观察 / 可验证 / 无模糊词」在 P2-1 只落 **可观察**
//! （expectedResult 非空白），其他两条属 P2-3 语义层。
//!
//! ## Waived 必带授权记录（§11.3）
//!
//! `status == WAIVED` 时 `waiver` 字段必须 Some，且 `WaiverRecord.reason` +
//! `authorized_by` 均非空——这条不变式由 [`AcceptanceCriterion::new`] 保证，构造期
//! 拒绝「静默豁免」。
//!
//! ## Given-When-Then（§8.4）
//!
//! 行为型需求推荐 GWT；P2-1 只落**可选**字段 `gwt`，非空即三字段齐（Given/When/Then
//! 任一非空白）。

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::RequirementFailure;

/// 验收方法四类，严格对齐 MLT-05-03 §11.1。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationMethod {
    /// 检查（人工/自动化检视）。
    Inspection,
    /// 分析（论证、模型分析）。
    Analysis,
    /// 演示（可观察的行为展示）。
    Demonstration,
    /// 测试（用例执行）。
    Test,
}

impl VerificationMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            VerificationMethod::Inspection => "INSPECTION",
            VerificationMethod::Analysis => "ANALYSIS",
            VerificationMethod::Demonstration => "DEMONSTRATION",
            VerificationMethod::Test => "TEST",
        }
    }
    pub const ALL: [VerificationMethod; 4] = [
        VerificationMethod::Inspection,
        VerificationMethod::Analysis,
        VerificationMethod::Demonstration,
        VerificationMethod::Test,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// 验收状态五值，严格对齐 MLT-05-03 §11.3。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AcceptanceStatus {
    /// 未评估。
    NotEvaluated,
    /// 通过。
    Passed,
    /// 失败。
    Failed,
    /// 阻塞（前置条件未满足）。
    Blocked,
    /// 豁免（须带 [`WaiverRecord`]）。
    Waived,
}

impl AcceptanceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            AcceptanceStatus::NotEvaluated => "NOT_EVALUATED",
            AcceptanceStatus::Passed => "PASSED",
            AcceptanceStatus::Failed => "FAILED",
            AcceptanceStatus::Blocked => "BLOCKED",
            AcceptanceStatus::Waived => "WAIVED",
        }
    }
    pub const ALL: [AcceptanceStatus; 5] = [
        AcceptanceStatus::NotEvaluated,
        AcceptanceStatus::Passed,
        AcceptanceStatus::Failed,
        AcceptanceStatus::Blocked,
        AcceptanceStatus::Waived,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
    /// 是否为需要授权记录的豁免态。
    pub fn requires_waiver(self) -> bool {
        matches!(self, AcceptanceStatus::Waived)
    }
}

/// 验收重要性（§8.3 表 `priority` 字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AcceptancePriority {
    /// 核心：不通过则需求失败。
    Critical,
    /// 主要。
    Major,
    /// 次要。
    Minor,
}

impl AcceptancePriority {
    pub fn as_str(self) -> &'static str {
        match self {
            AcceptancePriority::Critical => "CRITICAL",
            AcceptancePriority::Major => "MAJOR",
            AcceptancePriority::Minor => "MINOR",
        }
    }
    pub const ALL: [AcceptancePriority; 3] = [
        AcceptancePriority::Critical,
        AcceptancePriority::Major,
        AcceptancePriority::Minor,
    ];
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.as_str() == text)
    }
}

/// Given-When-Then 三字段（§8.4，行为型需求推荐）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GivenWhenThen {
    /// 前置条件。
    pub given: String,
    /// 触发行为。
    pub when: String,
    /// 预期结果。
    pub then: String,
}

impl GivenWhenThen {
    pub fn new(
        given: impl Into<String>,
        when: impl Into<String>,
        then: impl Into<String>,
    ) -> DomainResult<Self> {
        let g = given.into();
        let w = when.into();
        let t = then.into();
        for (name, text) in [("given", &g), ("when", &w), ("then", &t)] {
            if text.trim().is_empty() {
                return Err(RequirementFailure::business_rule(
                    "requirement.acceptance.gwt_complete",
                    &format!("Given-When-Then 的 `{name}` 不能为空（MLT-05-03 §8.4）"),
                ));
            }
        }
        Ok(Self {
            given: g,
            when: w,
            then: t,
        })
    }
}

/// 豁免授权记录（§11.3「Waived 必须记录原因和授权主体」）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct WaiverRecord {
    /// 豁免原因。
    pub reason: String,
    /// 授权主体（ActorId 文本 / 审批人身份 / 权限域字符串）。
    pub authorized_by: String,
}

impl WaiverRecord {
    pub fn new(reason: impl Into<String>, authorized_by: impl Into<String>) -> DomainResult<Self> {
        let reason = reason.into();
        let authorized_by = authorized_by.into();
        if reason.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.waiver_reason_present",
                "Waived 状态必须写明豁免原因（MLT-05-03 §11.3）",
            ));
        }
        if authorized_by.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.waiver_authorizer_present",
                "Waived 状态必须写明授权主体（MLT-05-03 §11.3）",
            ));
        }
        Ok(Self {
            reason,
            authorized_by,
        })
    }
}

/// 一条验收标准（§8.3 六字段 + §8.4 GWT 可选 + §11.3 Waiver 可选）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AcceptanceCriterion {
    /// 独立身份（UUIDv7 文本；聚合内唯一）。
    pub id: String,
    /// 验收条件文本。
    pub statement: String,
    /// 验证方法。
    pub verification_method: VerificationMethod,
    /// 预期结果（非空白）。
    pub expected_result: String,
    /// 重要性。
    pub priority: AcceptancePriority,
    /// 验收状态。
    pub status: AcceptanceStatus,
    /// Given-When-Then（可选，行为型推荐）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gwt: Option<GivenWhenThen>,
    /// 关联的验证证据引用（如 Test Case ID / 报告链接）；P2-1 只做文本占位，正式关联属阶段 6 P6-3。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence_refs: Vec<String>,
    /// 豁免记录（仅 status == WAIVED 时必须有）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiver: Option<WaiverRecord>,
}

impl AcceptanceCriterion {
    /// 构造一条 AC；`expectedResult` 空白即 `requirement.acceptance.observability` 违反；
    /// `WAIVED` 缺 `waiver` 即 `requirement.acceptance.waiver_record_required` 违反。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        statement: impl Into<String>,
        verification_method: VerificationMethod,
        expected_result: impl Into<String>,
        priority: AcceptancePriority,
        status: AcceptanceStatus,
        gwt: Option<GivenWhenThen>,
        evidence_refs: Vec<String>,
        waiver: Option<WaiverRecord>,
    ) -> DomainResult<Self> {
        let id = id.into();
        let statement = statement.into();
        let expected_result = expected_result.into();
        if id.trim().is_empty() {
            return Err(RequirementFailure::missing_field(
                "id",
                "每条 AC 独立身份（MLT-05-03 §8.1）",
            ));
        }
        if statement.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.statement_non_empty",
                "验收条件不能为空白（MLT-05-03 §8.2）",
            ));
        }
        if expected_result.trim().is_empty() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.observability",
                "expectedResult 必须可观察、非空白（MLT-05-03 §8.2）",
            ));
        }
        if status.requires_waiver() != waiver.is_some() {
            return Err(RequirementFailure::business_rule(
                "requirement.acceptance.waiver_record_required",
                "status=WAIVED 必带授权记录；非 WAIVED 不得携带 waiver（MLT-05-03 §11.3）",
            ));
        }
        Ok(Self {
            id,
            statement,
            verification_method,
            expected_result,
            priority,
            status,
            gwt,
            evidence_refs,
            waiver,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn vocabularies_are_transcribed_from_the_specs() {
        let rendered: Vec<&str> = VerificationMethod::ALL
            .iter()
            .copied()
            .map(VerificationMethod::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec!["INSPECTION", "ANALYSIS", "DEMONSTRATION", "TEST"]
        );
        let rendered: Vec<&str> = AcceptanceStatus::ALL
            .iter()
            .copied()
            .map(AcceptanceStatus::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec!["NOT_EVALUATED", "PASSED", "FAILED", "BLOCKED", "WAIVED"]
        );
        let rendered: Vec<&str> = AcceptancePriority::ALL
            .iter()
            .copied()
            .map(AcceptancePriority::as_str)
            .collect();
        assert_eq!(rendered, vec!["CRITICAL", "MAJOR", "MINOR"]);
    }

    #[test]
    fn blank_expected_result_is_rejected() {
        let err = AcceptanceCriterion::new(
            "ac-1",
            "订单支付后发送通知",
            VerificationMethod::Test,
            "   ",
            AcceptancePriority::Major,
            AcceptanceStatus::NotEvaluated,
            None,
            Vec::new(),
            None,
        )
        .unwrap_err();
        assert_eq!(err.code, modlattice_kernel::code::BUSINESS_RULE_VIOLATION);
        assert!(err.message.contains("observability"));
    }

    #[test]
    fn waived_requires_waiver_record() {
        let err = AcceptanceCriterion::new(
            "ac-2",
            "性能达标",
            VerificationMethod::Test,
            "P95 ≤ 500ms",
            AcceptancePriority::Critical,
            AcceptanceStatus::Waived,
            None,
            Vec::new(),
            None,
        )
        .unwrap_err();
        assert!(err.message.contains("waiver_record_required"));
    }

    #[test]
    fn non_waived_must_not_carry_waiver() {
        let err = AcceptanceCriterion::new(
            "ac-3",
            "登录成功",
            VerificationMethod::Test,
            "返回 200",
            AcceptancePriority::Major,
            AcceptanceStatus::Passed,
            None,
            Vec::new(),
            Some(WaiverRecord {
                reason: "误填".into(),
                authorized_by: "PM".into(),
            }),
        )
        .unwrap_err();
        assert!(err.message.contains("waiver_record_required"));
    }

    #[test]
    fn waiver_record_requires_reason_and_authorizer() {
        assert!(WaiverRecord::new("", "PM").is_err());
        assert!(WaiverRecord::new("  原因  ", "").is_err());
        assert!(WaiverRecord::new("临时豁免", "PM-01").is_ok());
    }

    #[test]
    fn gwt_requires_three_non_blank_fields() {
        assert!(GivenWhenThen::new("已登录", "", "返回 200").is_err());
        assert!(GivenWhenThen::new("已登录", "查询订单", "返回结果").is_ok());
    }

    #[test]
    fn serde_shape_is_camel_case_and_skips_empty_fields() {
        let ac = AcceptanceCriterion::new(
            "ac-4",
            "查询响应",
            VerificationMethod::Test,
            "P95 ≤ 500ms",
            AcceptancePriority::Major,
            AcceptanceStatus::NotEvaluated,
            None,
            Vec::new(),
            None,
        )
        .unwrap();
        let value = serde_json::to_value(&ac).unwrap();
        assert_eq!(value["id"], serde_json::json!("ac-4"));
        assert_eq!(value["verificationMethod"], serde_json::json!("TEST"));
        assert_eq!(value["expectedResult"], serde_json::json!("P95 ≤ 500ms"));
        assert!(value.get("gwt").is_none());
        assert!(value.get("evidenceRefs").is_none());
        assert!(value.get("waiver").is_none());
    }
}
