//! 需求澄清条目（P2-3 · MLT-05-04 §5~§7 + MLT-05-05 §4~§6）。
//!
//! ## 权威条款
//!
//! - MLT-05-04 §5：分析维度四类 —— 歧义 / 冲突 / 完整性 / 可验证性。
//! - MLT-05-04 §6：ClarificationItem 生命周期四态 ——
//!   `OPEN → IN_DISCUSSION → RESOLVED → CLOSED`；`RESOLVED` 必带决策证据链，
//!   `CLOSED` 后不得再改（终态）。
//! - MLT-05-05 §4：人机决策闭环（同步端口；Agent 参与入口预留，阶段 3 承接编排）。
//!
//! ## 与三套状态词表的隔离
//!
//! Clarification 生命周期与 [`crate::RequirementStatus`] 七态、`ModelStatus` 六态、
//! `ExecutionStatus` 十一态**互不重叠**：本 enum 只描述「澄清条目」这一独立领域对象。
//! `architecture.rs::clarification_items_do_not_leak_into_model_lifecycle` 做交叉断言。

use modlattice_kernel::{DomainError, DomainResult, ErrorCategory, RequirementId, Timestamp, code};
use serde::{Deserialize, Serialize};

/// 澄清条目业务身份（独立于 `RequirementId`；kernel 未定义 `ClarificationId` newtype，
/// 此处按 ADR-002 精神以 UUID 文本承载，避免在 kernel 侧新增身份类型）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClarificationId(String);

impl ClarificationId {
    pub fn generate() -> Self {
        Self(modlattice_kernel::EntityId::now_v7().to_string())
    }
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 分析维度四类（MLT-05-04 §5 主交付；本切片落关键词级检测，语义级留阶段 3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AnalysisDimension {
    /// 歧义（模糊词 / 主语缺失 / 度量口径不明）。
    Ambiguity,
    /// 冲突（术语不一致 / 数值互斥 / 时序矛盾）。
    Conflict,
    /// 完整性（缺 Actor / 缺 AC / 缺来源引用）。
    Completeness,
    /// 可验证性（AC 无预期结果 / Constraint 未量化）。
    Verifiability,
}

impl AnalysisDimension {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ambiguity => "AMBIGUITY",
            Self::Conflict => "CONFLICT",
            Self::Completeness => "COMPLETENESS",
            Self::Verifiability => "VERIFIABILITY",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "AMBIGUITY" => Some(Self::Ambiguity),
            "CONFLICT" => Some(Self::Conflict),
            "COMPLETENESS" => Some(Self::Completeness),
            "VERIFIABILITY" => Some(Self::Verifiability),
            _ => None,
        }
    }
    pub const ALL: [AnalysisDimension; 4] = [
        AnalysisDimension::Ambiguity,
        AnalysisDimension::Conflict,
        AnalysisDimension::Completeness,
        AnalysisDimension::Verifiability,
    ];
}

/// 严重级（与 `modlattice_schema::Severity` 三档同源命名，便于 validation 报告串联）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClarificationSeverity {
    Error,
    Warning,
    Info,
}

/// 澄清生命周期四态（MLT-05-04 §6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClarificationStatus {
    /// 已识别，等待处理。
    Open,
    /// 讨论中（人评审或 Agent 参与）。
    InDiscussion,
    /// 已决策，等待归档。
    Resolved,
    /// 已归档，终态。
    Closed,
}

impl ClarificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::InDiscussion => "IN_DISCUSSION",
            Self::Resolved => "RESOLVED",
            Self::Closed => "CLOSED",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "OPEN" => Some(Self::Open),
            "IN_DISCUSSION" => Some(Self::InDiscussion),
            "RESOLVED" => Some(Self::Resolved),
            "CLOSED" => Some(Self::Closed),
            _ => None,
        }
    }

    /// 状态迁移合法性（MLT-05-04 §6 转换图）：
    /// - `OPEN → IN_DISCUSSION | RESOLVED`（可直接跳过讨论）
    /// - `IN_DISCUSSION → RESOLVED | OPEN`（回退补充信息）
    /// - `RESOLVED → CLOSED | IN_DISCUSSION`（若发现决策不当可回炉）
    /// - `CLOSED` 终态，不接受任何迁移。
    pub fn can_transition_to(self, target: Self) -> bool {
        use ClarificationStatus::*;
        matches!(
            (self, target),
            (Open, InDiscussion)
                | (Open, Resolved)
                | (InDiscussion, Resolved)
                | (InDiscussion, Open)
                | (Resolved, Closed)
                | (Resolved, InDiscussion)
        )
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Closed)
    }
}

/// 决策选项（MLT-05-05 §4.2：ACCEPT_SUGGESTION / MANUAL_EDIT / DEFER / REJECT）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DecisionOption {
    /// 采纳系统建议。
    AcceptSuggestion,
    /// 人工改写。
    ManualEdit,
    /// 暂缓处理（保留讨论）。
    Defer,
    /// 判定误报，直接关闭。
    Reject,
}

impl DecisionOption {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AcceptSuggestion => "ACCEPT_SUGGESTION",
            Self::ManualEdit => "MANUAL_EDIT",
            Self::Defer => "DEFER",
            Self::Reject => "REJECT",
        }
    }
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "ACCEPT_SUGGESTION" => Some(Self::AcceptSuggestion),
            "MANUAL_EDIT" => Some(Self::ManualEdit),
            "DEFER" => Some(Self::Defer),
            "REJECT" => Some(Self::Reject),
            _ => None,
        }
    }
}

/// 决策留痕（每条 `RESOLVED` / `CLOSED` 必须携带；对应 MLT-05-05 §4.3 证据链要求）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DecisionRecord {
    pub option: DecisionOption,
    pub rationale: String,
    /// 决策主体（ActorId 文本；Agent 参与时同为 ActorId 体系，阶段 3 编排）。
    pub decided_by: String,
    pub decided_at: Timestamp,
    /// 关联证据引用（如 `doc-001#s2` / `chat-thread-42` / `validation-issue:vi-07`）。
    pub evidence_refs: Vec<String>,
}

/// 分析发现（`detect` 输出的最小单元；每个发现可映射到 0..1 条 ClarificationItem）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Finding {
    pub dimension: AnalysisDimension,
    pub severity: ClarificationSeverity,
    pub requirement_id: RequirementId,
    /// JSON Path 指向问题位置（对齐 F4 `IssueLocation` 风格）。
    pub path: String,
    pub message: String,
    pub suggestion: Option<String>,
}

/// 澄清条目主体。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClarificationItem {
    pub id: ClarificationId,
    pub requirement_id: RequirementId,
    pub dimension: AnalysisDimension,
    pub severity: ClarificationSeverity,
    pub status: ClarificationStatus,
    pub opened_at: Timestamp,
    pub question: String,
    pub suggestion: Option<String>,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<DecisionRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub discussion_log: Vec<String>,
}

impl ClarificationItem {
    /// 由 `Finding` 开启一条澄清条目（生命周期起点 = `OPEN`）。
    pub fn open_from(finding: &Finding, question: impl Into<String>) -> Self {
        Self {
            id: ClarificationId::generate(),
            requirement_id: finding.requirement_id,
            dimension: finding.dimension,
            severity: finding.severity,
            status: ClarificationStatus::Open,
            opened_at: Timestamp::now_utc(),
            question: question.into(),
            suggestion: finding.suggestion.clone(),
            path: finding.path.clone(),
            decision: None,
            discussion_log: Vec::new(),
        }
    }

    /// 追加一条讨论日志（不进状态机；OPEN / IN_DISCUSSION 阶段可用）。
    pub fn log(&mut self, entry: impl Into<String>) -> DomainResult<()> {
        if self.status.is_terminal() {
            return Err(illegal_state(self.status, "log"));
        }
        self.discussion_log.push(entry.into());
        Ok(())
    }

    /// 状态迁移；非法目标返回 `Conflict / INVALID_STATE`（对齐 kernel 稳定码）。
    pub fn transition_to(&mut self, target: ClarificationStatus) -> DomainResult<()> {
        if !self.status.can_transition_to(target) {
            return Err(illegal_state(self.status, target.as_str()));
        }
        self.status = target;
        Ok(())
    }

    /// 决策落地：从 `OPEN` / `IN_DISCUSSION` 直接推进到 `RESOLVED` 并写入 [`DecisionRecord`]。
    ///
    /// `evidence_refs` 空集视为违反 MLT-05-05 §4.3 证据链要求。
    pub fn resolve(&mut self, record: DecisionRecord) -> DomainResult<()> {
        if record.evidence_refs.is_empty() {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                code::VALIDATION_FAILED,
                "决策必须至少携带一条证据引用（MLT-05-05 §4.3）",
            ));
        }
        if !self.status.can_transition_to(ClarificationStatus::Resolved) {
            return Err(illegal_state(self.status, "RESOLVED"));
        }
        self.status = ClarificationStatus::Resolved;
        self.decision = Some(record);
        Ok(())
    }

    /// 归档终态。
    pub fn close(&mut self) -> DomainResult<()> {
        if !self.status.can_transition_to(ClarificationStatus::Closed) {
            return Err(illegal_state(self.status, "CLOSED"));
        }
        self.status = ClarificationStatus::Closed;
        Ok(())
    }

    /// 序列化为 JSON Value（供 Capability 输出契约）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }
}

fn illegal_state(from: ClarificationStatus, to: &str) -> DomainError {
    DomainError::new(
        ErrorCategory::Conflict,
        code::INVALID_STATE,
        format!("ClarificationStatus 非法迁移：{} → {to}", from.as_str()),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn finding() -> Finding {
        Finding {
            dimension: AnalysisDimension::Ambiguity,
            severity: ClarificationSeverity::Warning,
            requirement_id: RequirementId::generate(),
            path: "$.statement.statement".into(),
            message: "含模糊词「快速」".into(),
            suggestion: Some("改为「P95 ≤ 500ms」".into()),
        }
    }

    #[test]
    fn status_vocabulary_is_four_states() {
        let all = [
            ClarificationStatus::Open,
            ClarificationStatus::InDiscussion,
            ClarificationStatus::Resolved,
            ClarificationStatus::Closed,
        ];
        let strs: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
        assert_eq!(strs, vec!["OPEN", "IN_DISCUSSION", "RESOLVED", "CLOSED"]);
        for s in strs {
            assert!(ClarificationStatus::parse(s).is_some());
        }
        assert!(ClarificationStatus::parse("DRAFT").is_none());
    }

    #[test]
    fn open_can_move_to_in_discussion_or_resolved() {
        assert!(ClarificationStatus::Open.can_transition_to(ClarificationStatus::InDiscussion));
        assert!(ClarificationStatus::Open.can_transition_to(ClarificationStatus::Resolved));
        assert!(!ClarificationStatus::Open.can_transition_to(ClarificationStatus::Closed));
    }

    #[test]
    fn closed_is_terminal() {
        assert!(ClarificationStatus::Closed.is_terminal());
        for target in [
            ClarificationStatus::Open,
            ClarificationStatus::InDiscussion,
            ClarificationStatus::Resolved,
        ] {
            assert!(!ClarificationStatus::Closed.can_transition_to(target));
        }
    }

    #[test]
    fn resolve_requires_evidence() {
        let mut item = ClarificationItem::open_from(&finding(), "如何界定快速？");
        let bad = DecisionRecord {
            option: DecisionOption::AcceptSuggestion,
            rationale: "同意".into(),
            decided_by: "actor-1".into(),
            decided_at: Timestamp::now_utc(),
            evidence_refs: Vec::new(),
        };
        let err = item.resolve(bad).unwrap_err();
        assert_eq!(err.category, ErrorCategory::Validation);
    }

    #[test]
    fn resolve_then_close_is_happy_path() {
        let mut item = ClarificationItem::open_from(&finding(), "如何界定？");
        item.transition_to(ClarificationStatus::InDiscussion)
            .unwrap();
        item.log("评审人：建议改为量化").unwrap();
        let ok = DecisionRecord {
            option: DecisionOption::AcceptSuggestion,
            rationale: "接受量化建议".into(),
            decided_by: "actor-1".into(),
            decided_at: Timestamp::now_utc(),
            evidence_refs: vec!["chat-thread-1".into()],
        };
        item.resolve(ok).unwrap();
        assert_eq!(item.status, ClarificationStatus::Resolved);
        item.close().unwrap();
        assert_eq!(item.status, ClarificationStatus::Closed);
    }

    #[test]
    fn log_on_closed_is_rejected() {
        let mut item = ClarificationItem::open_from(&finding(), "q");
        item.transition_to(ClarificationStatus::Resolved).unwrap();
        item.close().unwrap();
        let err = item.log("late").unwrap_err();
        assert_eq!(err.category, ErrorCategory::Conflict);
    }
}
