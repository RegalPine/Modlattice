//! 契约校验编排 + 审计事件（FVP3-05）。
//!
//! 两块职责，均为纯函数、无 IO、不落库、不建 Outbox 投递器（C11 沿用主项目已登记缺口）：
//!
//! 1. [`crate::audit::ContractValidator`]：编排 MLT-FV-CORE-IMPL-001 §11 的加载期校验——§11.1 Schema
//!    （[`crate::validation::CompiledContracts`] 预编译 19 份）、§11.2 状态机（[`crate::state_machine::StateMachineSet`] 5 台）、
//!    §11.3 规则语义（[`crate::result_semantics::ResultSemanticEngine`] 3 集 + [`crate::aggregation::AggregationEngine`] 2 策略）；
//!    汇总计数并给出 `ok`。§11.4 跨规范一致性属 FVP3-06。
//! 2. [`crate::audit::AuditEvent`] + [`crate::audit::IdempotencyLedger`]：按 MLT-FV-CORE-002 §10.5 事件**形态**
//!    （`event_type/aggregate_type/aggregate_id/aggregate_version/actor/correlation_id/
//!    causation_id/payload` + `content_digest`）产出不可变审计事件。摘要口径唯一走
//!    [`kernel::ContentDigest`]( `modlattice_kernel::ContentDigest`)（ADR-017）；幂等去重
//!    复用 `modlattice-capability/src/idempotency.rs` 的**判定口径**（三档 Fresh/Reuse/
//!    Conflict，同键不同输入不得静默复用），但**不 import** 该 crate（formal 为叶子 crate，
//!    deps-check 禁其依赖非 kernel 的 modlattice-*），故在本地以同形纯函数重述（C10）。

use std::collections::{BTreeMap, BTreeSet};

use modlattice_kernel::ContentDigest;
use serde_json::Value;

use crate::aggregation::AggregationEngine;
use crate::registry::RegistryError;
use crate::result_semantics::ResultSemanticEngine;
use crate::state_machine::{StateMachineSet, TransitionOutcome, TransitionRequest};
use crate::validation::CompiledContracts;

/// MLT-FV-CORE-002 §10.5 事件类型词表（仅取与 FV-P3 执行器相关的子集，逐字转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventType {
    /// 对象创建。
    ObjectCreated,
    /// 对象更新。
    ObjectUpdated,
    /// 状态转换请求。
    StateTransitionRequested,
    /// 状态转换被受理。
    StateTransitionAccepted,
    /// 状态转换被拒绝。
    StateTransitionRejected,
    /// 验证开始。
    VerificationStarted,
    /// 验证完成。
    VerificationCompleted,
    /// 结果归一化。
    ResultNormalized,
    /// 结果校验。
    ResultValidated,
    /// 证据登记。
    EvidenceRegistered,
    /// 门禁评估。
    GateEvaluated,
}

impl EventType {
    /// 稳定 SCREAMING 名。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ObjectCreated => "ObjectCreated",
            Self::ObjectUpdated => "ObjectUpdated",
            Self::StateTransitionRequested => "StateTransitionRequested",
            Self::StateTransitionAccepted => "StateTransitionAccepted",
            Self::StateTransitionRejected => "StateTransitionRejected",
            Self::VerificationStarted => "VerificationStarted",
            Self::VerificationCompleted => "VerificationCompleted",
            Self::ResultNormalized => "ResultNormalized",
            Self::ResultValidated => "ResultValidated",
            Self::EvidenceRegistered => "EvidenceRegistered",
            Self::GateEvaluated => "GateEvaluated",
        }
    }

    /// 全量词表。
    pub const ALL: [EventType; 11] = [
        Self::ObjectCreated,
        Self::ObjectUpdated,
        Self::StateTransitionRequested,
        Self::StateTransitionAccepted,
        Self::StateTransitionRejected,
        Self::VerificationStarted,
        Self::VerificationCompleted,
        Self::ResultNormalized,
        Self::ResultValidated,
        Self::EvidenceRegistered,
        Self::GateEvaluated,
    ];
}

/// 一条不可变审计事件（§10.5 形态；不落库、不投递）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    /// 事件类型。
    pub event_type: EventType,
    /// 聚合类型。
    pub aggregate_type: String,
    /// 聚合 ID。
    pub aggregate_id: String,
    /// 聚合版本。
    pub aggregate_version: u64,
    /// 执行主体。
    pub actor: String,
    /// 关联 ID。
    pub correlation_id: String,
    /// 因果 ID。
    pub causation_id: String,
    /// 事件载荷。
    pub payload: Value,
}

impl AuditEvent {
    /// 规范化字符串（稳定序：类型 + 聚合坐标 + 因果链 + 载荷），供摘要与自证。
    #[must_use]
    pub fn canonical(&self) -> String {
        let payload = serde_json::to_string(&self.payload).unwrap_or_else(|_| "{}".to_string());
        format!(
            "event_type={};aggregate_type={};aggregate_id={};aggregate_version={};correlation_id={};causation_id={};payload={}",
            self.event_type.as_str(),
            self.aggregate_type,
            self.aggregate_id,
            self.aggregate_version,
            self.correlation_id,
            self.causation_id,
            payload,
        )
    }

    /// 内容摘要（ADR-017 唯一口径）；亦充当可追踪的事件标识来源。
    #[must_use]
    pub fn content_digest(&self) -> ContentDigest {
        ContentDigest::of_canonical(&self.canonical())
    }

    /// 事件 ID（内容摘要十六进制，天然唯一且可追踪因果）。
    #[must_use]
    pub fn event_id(&self) -> String {
        self.content_digest().to_hex()
    }
}

/// 幂等去重判定（复用 capability 口径，本地重述、不 import）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdempotencyOutcome {
    /// 新请求：应产出副作用与审计事件。
    Fresh,
    /// 命中既有且输入一致：复用，不产重复事件（C-020 / §11.2 #7）。
    Reuse,
    /// 命中既有但输入不同：冲突，不得静默复用。
    Conflict,
}

/// 幂等账本（纯函数式：键 → 输入规范化摘要；不落库）。
#[derive(Debug, Clone, Default)]
pub struct IdempotencyLedger {
    seen: BTreeMap<String, String>,
}

impl IdempotencyLedger {
    /// 空账本。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记并判定：同键同输入 → `Reuse`；同键不同输入 → `Conflict`；新键 → `Fresh`（并记录）。
    pub fn check(&mut self, key: &str, input_canonical: &str) -> IdempotencyOutcome {
        let digest = ContentDigest::of_canonical(input_canonical).to_hex();
        match self.seen.get(key) {
            None => {
                self.seen.insert(key.to_string(), digest);
                IdempotencyOutcome::Fresh
            }
            Some(prev) if *prev == digest => IdempotencyOutcome::Reuse,
            Some(_) => IdempotencyOutcome::Conflict,
        }
    }

    /// 已登记键数量。
    #[must_use]
    pub fn len(&self) -> usize {
        self.seen.len()
    }

    /// 是否为空。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
}

/// 由转换裁决产出一条审计事件（受理 → `StateTransitionAccepted`；拒绝 → `Rejected`）。
#[must_use]
pub fn transition_event(req: &TransitionRequest<'_>, outcome: &TransitionOutcome) -> AuditEvent {
    let (event_type, aggregate_version, payload) = match outcome {
        TransitionOutcome::Accepted {
            to,
            transition_id,
            resulting_version,
            ..
        } => (
            EventType::StateTransitionAccepted,
            *resulting_version,
            serde_json::json!({
                "from": req.current_state,
                "to": to,
                "event": req.event,
                "transition_id": transition_id,
            }),
        ),
        TransitionOutcome::Rejected { code, reason } => (
            EventType::StateTransitionRejected,
            req.current_version,
            serde_json::json!({
                "from": req.current_state,
                "attempted_event": req.event,
                "diagnostic_code": code.as_code(),
                "reason": reason,
            }),
        ),
    };
    AuditEvent {
        event_type,
        aggregate_type: "StateMachineObject".to_string(),
        aggregate_id: req.machine_id.to_string(),
        aggregate_version,
        actor: req.machine_id.to_string(),
        correlation_id: format!("{}:{}", req.machine_id, req.current_state),
        causation_id: req.event.to_string(),
        payload,
    }
}

/// 检测「多数投票」违例（§13.1 第 8 项 / C-021）：子结果同时含证明向与反驳向，
/// 却把聚合结论断言为 `PROVED`（应判 `CONFLICT`）。为真表示存在违例。
#[must_use]
pub fn detect_majority_vote(children: &BTreeMap<String, String>, asserted: &str) -> bool {
    if asserted != "PROVED" {
        return false;
    }
    let proving = children
        .values()
        .any(|r| r == "PROVED" || r == "DISCHARGED");
    let refuting = children
        .values()
        .any(|r| r == "DISPROVED" || r == "REFUTED");
    proving && refuting
}

/// 加载期校验汇总（§11.1~§11.3 计数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationSummary {
    /// 预编译 Schema 数。
    pub schema_count: usize,
    /// 加载状态机数。
    pub state_machine_count: usize,
    /// 加载映射规则集数。
    pub mapping_rule_set_count: usize,
    /// 加载聚合策略数。
    pub aggregation_policy_count: usize,
    /// 状态机终态集（去重后全部终态词，供 §11.2 复核）。
    pub terminal_state_words: BTreeSet<String>,
}

/// 契约校验编排器。
#[derive(Debug, Clone, Copy)]
pub struct ContractValidator;

impl ContractValidator {
    /// 编排 §11.1 Schema / §11.2 状态机 / §11.3 规则语义的加载期校验。
    ///
    /// # Errors
    ///
    /// 任一子系统加载失败时返回底层 [`RegistryError`]。
    pub fn validate_all() -> Result<ValidationSummary, RegistryError> {
        let cc = CompiledContracts::compile()?;
        let sms = StateMachineSet::load_all()?;
        let rse = ResultSemanticEngine::load()?;
        let agg = AggregationEngine::load()?;
        let mut terminal_state_words = BTreeSet::new();
        for id in sms.machine_ids() {
            if let Some(m) = sms.get(id) {
                terminal_state_words.extend(m.terminal_states());
            }
        }
        Ok(ValidationSummary {
            schema_count: cc.len(),
            state_machine_count: sms.len(),
            mapping_rule_set_count: rse.set_count(),
            aggregation_policy_count: agg.policy_count(),
            terminal_state_words,
        })
    }
}
