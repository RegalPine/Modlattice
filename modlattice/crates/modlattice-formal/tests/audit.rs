//! FVP3-05 契约校验编排 + 审计事件真断言测试。
//!
//! 规范来源：MLT-PLAN-FV-001 §6 FVP3-05「一次合法转换产 StateTransitionAccepted 形态事件
//! 且带 content_digest；幂等重复请求不产重复事件（C-020）；审计能检出聚合含多数投票违例
//! （§13.1 第 8 项）」。事件形态对齐 MLT-FV-CORE-002 §10.5；摘要口径唯一走 ADR-017；幂等
//! 口径复用 `modlattice-capability/src/idempotency.rs`（本地重述、不 import，C10/C11）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};

use modlattice_formal::audit::{
    AuditEvent, ContractValidator, EventType, IdempotencyLedger, IdempotencyOutcome,
    detect_majority_vote, transition_event,
};
use modlattice_formal::state_machine::{StateMachineSet, TransitionRequest};

fn guards_none() -> BTreeSet<String> {
    BTreeSet::new()
}

/// 取 formal-property DRAFT->TYPE_CHECKED 转换声明的守卫集（令其合法受理）。
fn accepted_guards() -> BTreeSet<String> {
    let set = StateMachineSet::load_all().expect("状态机应可加载");
    set.get("formal-property")
        .and_then(|m| m.find_transition("DRAFT", "TYPE_CHECK_SUCCEEDED"))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default()
}

fn accepted_event() -> AuditEvent {
    let set = StateMachineSet::load_all().expect("状态机应可加载");
    let guards = accepted_guards();
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "TYPE_CHECK_SUCCEEDED",
        satisfied_guards: &guards,
        object_exists: true,
        actor_permitted: true,
        expected_version: 3,
        current_version: 3,
        idempotency_conflict: false,
    };
    let outcome = set.validate_transition(&req);
    assert!(
        matches!(
            outcome,
            modlattice_formal::state_machine::TransitionOutcome::Accepted { .. }
        ),
        "此转换应被受理，实际 {outcome:?}"
    );
    transition_event(&req, &outcome)
}

#[test]
fn validate_all_reports_expected_counts() {
    // §11.1~§11.3 加载期编排计数。
    let sum = ContractValidator::validate_all().expect("全部子系统应可加载");
    assert_eq!(sum.schema_count, 19, "§11.1 应编译 19 份 Schema");
    assert_eq!(sum.state_machine_count, 5, "§11.2 应加载 5 台状态机");
    assert_eq!(sum.mapping_rule_set_count, 3, "§11.3 应加载 3 份映射规则集");
    assert_eq!(sum.aggregation_policy_count, 2, "§11.3 应加载 2 份聚合策略");
    // 终态词集非空且含 verification-attempt 的派生终态。
    assert!(!sum.terminal_state_words.is_empty());
    for w in ["SUCCEEDED", "FAILED", "TIMEOUT", "REVOKED"] {
        assert!(sum.terminal_state_words.contains(w), "缺终态词 {w}");
    }
}

#[test]
fn accepted_transition_emits_event_with_content_digest() {
    // 一次合法转换 → StateTransitionAccepted 形态事件，带非空 content_digest。
    let ev = accepted_event();
    assert_eq!(ev.event_type, EventType::StateTransitionAccepted);
    assert_eq!(ev.aggregate_id, "formal-property");
    assert_eq!(ev.aggregate_version, 4, "受理版本应为 current+1");
    let digest = ev.content_digest().to_hex();
    assert_eq!(digest.len(), 64, "SHA-256 摘要应为 64 位十六进制");
    assert_eq!(ev.event_id(), digest, "event_id 应等于内容摘要");
    assert_eq!(
        ev.payload["to"].as_str(),
        Some("TYPE_CHECKED"),
        "载荷应记录目标态"
    );
}

#[test]
fn event_content_digest_is_deterministic() {
    // 同一事件两次求摘要相等（反装饰性：摘要真实由内容派生，非随机）。
    let a = accepted_event();
    let b = accepted_event();
    assert_eq!(a.content_digest(), b.content_digest());
    assert_eq!(a, b);
}

#[test]
fn rejected_transition_emits_reject_event_with_code() {
    let set = StateMachineSet::load_all().expect("状态机应可加载");
    let req = TransitionRequest {
        machine_id: "formal-property",
        current_state: "DRAFT",
        event: "NO_SUCH_EVENT",
        satisfied_guards: &guards_none(),
        object_exists: true,
        actor_permitted: true,
        expected_version: 1,
        current_version: 1,
        idempotency_conflict: false,
    };
    let outcome = set.validate_transition(&req);
    let ev = transition_event(&req, &outcome);
    assert_eq!(ev.event_type, EventType::StateTransitionRejected);
    assert_eq!(
        ev.payload["diagnostic_code"].as_str(),
        Some("INVALID_TRANSITION"),
        "拒绝事件应带稳定诊断码"
    );
}

#[test]
fn idempotent_duplicate_produces_no_new_event() {
    // C-020 / §11.2 #7：重复转换命令（同键同输入）→ Reuse，不产重复事件。
    let ev = accepted_event();
    let mut ledger = IdempotencyLedger::new();
    let key = "cmd-1";
    let first = ledger.check(key, &ev.canonical());
    assert_eq!(first, IdempotencyOutcome::Fresh, "首次应受理为新事件");
    let second = ledger.check(key, &ev.canonical());
    assert_eq!(second, IdempotencyOutcome::Reuse, "同键同输入应复用不重复");
    assert_eq!(ledger.len(), 1, "复用不得新增登记");
}

#[test]
fn same_key_different_input_conflicts() {
    // 复用 capability 口径：同键不同输入不得静默复用。
    let mut ledger = IdempotencyLedger::new();
    assert_eq!(
        ledger.check("cmd-1", "{\"a\":1}"),
        IdempotencyOutcome::Fresh
    );
    assert_eq!(
        ledger.check("cmd-1", "{\"a\":2}"),
        IdempotencyOutcome::Conflict,
        "同键不同输入必须冲突"
    );
}

#[test]
fn audit_detects_majority_vote_violation() {
    // §13.1 第 8 项 / C-021：混合子结果被判 PROVED = 多数投票违例。
    let mut children = BTreeMap::new();
    children.insert("a".to_string(), "PROVED".to_string());
    children.insert("b".to_string(), "PROVED".to_string());
    children.insert("c".to_string(), "DISPROVED".to_string());
    assert!(
        detect_majority_vote(&children, "PROVED"),
        "混合结果断言 PROVED 应被检出为多数投票违例"
    );
    assert!(
        !detect_majority_vote(&children, "CONFLICT"),
        "判 CONFLICT 是正确处置，不得误报"
    );
    // 全一致则非违例。
    let mut uniform = BTreeMap::new();
    uniform.insert("a".to_string(), "PROVED".to_string());
    uniform.insert("b".to_string(), "PROVED".to_string());
    assert!(!detect_majority_vote(&uniform, "PROVED"));
}

#[test]
fn event_type_vocabulary_is_screaming_camel() {
    // §10.5 事件类型逐字为 CamelCase。
    for t in EventType::ALL {
        let s = t.as_str();
        assert!(
            s.chars().next().is_some_and(char::is_uppercase) && !s.contains('_'),
            "{s}: 事件类型应为 CamelCase 非 SCREAMING"
        );
    }
}
