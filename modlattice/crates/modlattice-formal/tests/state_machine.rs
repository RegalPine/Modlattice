//! FVP3-02 状态机执行器真断言测试。
//!
//! 规范来源：MLT-PLAN-FV-001 §6 FVP3-02「5 台机器合法转换各一条成功；§8.3 七码各一条
//! 负例；F 推导断言；C-017 终态不回 RUNNING」；判据母源 MLT-FV-CORE-IMPL-001 §8.1/§8.3
//! （C3 改名后权威码见 `interface-registry.yaml`）、MLT-FV-CORE-002 §3.1 元组 ⟨S,S0,F,T,G,E⟩。
//! 终态集 F 由 `states − 任何 transition.from` 推导（计划 §0 F4）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use modlattice_formal::state_machine::{
    DiagnosticCode, StateMachineSet, TransitionOutcome, TransitionRequest,
};

/// 构造一条「除指定维度外全通过」的请求，便于逐码打点。
#[allow(clippy::too_many_arguments)]
fn request<'a>(
    machine_id: &'a str,
    current_state: &'a str,
    event: &'a str,
    satisfied: &'a BTreeSet<String>,
) -> TransitionRequest<'a> {
    TransitionRequest {
        machine_id,
        current_state,
        event,
        satisfied_guards: satisfied,
        object_exists: true,
        actor_permitted: true,
        expected_version: 3,
        current_version: 3,
        idempotency_conflict: false,
    }
}

/// 取某转换声明的守卫集（作为「已满足」传入，令合法转换通过）。
fn guards_of(set: &StateMachineSet, machine: &str, from: &str, event: &str) -> BTreeSet<String> {
    set.get(machine)
        .and_then(|m| m.find_transition(from, event))
        .map(|t| t.guards.iter().cloned().collect())
        .unwrap_or_default()
}

fn set() -> StateMachineSet {
    StateMachineSet::load_all().expect("5 份状态机 YAML 应可加载")
}

#[test]
fn loads_all_five_machines() {
    let set = set();
    assert_eq!(set.len(), 5, "应加载 5 台状态机");
    let ids = set.machine_ids();
    for expect in [
        "formal-property",
        "proof-obligation",
        "verification-task",
        "verification-attempt",
        "proof-evidence",
    ] {
        assert!(ids.contains(expect), "缺状态机: {expect}");
    }
}

#[test]
fn legal_transition_succeeds_on_each_machine() {
    // 5 台机器各一条合法转换 → Accepted。
    let cases = [
        (
            "formal-property",
            "DRAFT",
            "TYPE_CHECK_SUCCEEDED",
            "TYPE_CHECKED",
        ),
        ("proof-obligation", "DRAFT", "OBLIGATION_DEFINED", "OPEN"),
        ("verification-task", "CREATED", "PLAN_PREPARED", "PLANNED"),
        (
            "verification-attempt",
            "CREATED",
            "INITIALIZATION_REQUESTED",
            "INITIALIZING",
        ),
        (
            "proof-evidence",
            "DISCOVERED",
            "EVIDENCE_COLLECTED",
            "COLLECTED",
        ),
    ];
    let s = set();
    for (machine, from, event, to) in cases {
        let guards = guards_of(&s, machine, from, event);
        let req = request(machine, from, event, &guards);
        match s.validate_transition(&req) {
            TransitionOutcome::Accepted {
                to: actual_to,
                resulting_version,
                ..
            } => {
                assert_eq!(actual_to, to, "{machine}: 目标态不符");
                assert_eq!(resulting_version, 4, "{machine}: 版本应递增 +1");
            }
            other => panic!("{machine}: 合法转换被拒 -> {other:?}"),
        }
    }
}

#[test]
fn invalid_transition_code() {
    let s = set();
    let guards = BTreeSet::new();
    // 源态存在但 (from,event) 无匹配转换 → INVALID_TRANSITION。
    let req = request("formal-property", "DRAFT", "NO_SUCH_EVENT", &guards);
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::InvalidTransition,
    );
    // 当前态根本不在状态集 → 亦 INVALID_TRANSITION。
    let req = request(
        "formal-property",
        "NOT_A_STATE",
        "TYPE_CHECK_SUCCEEDED",
        &guards,
    );
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::InvalidTransition,
    );
}

#[test]
fn guard_failed_code() {
    let s = set();
    // verification-attempt CREATED→INITIALIZING 有 2 个守卫，这里一个都不满足。
    let empty = BTreeSet::new();
    let req = request(
        "verification-attempt",
        "CREATED",
        "INITIALIZATION_REQUESTED",
        &empty,
    );
    assert_rejected(s.validate_transition(&req), DiagnosticCode::GuardFailed);
}

#[test]
fn authorization_denied_code() {
    // C3 改名后：原 PERMISSION_DENIED → AUTHORIZATION_DENIED。
    let s = set();
    let machine = "verification-attempt";
    let guards = guards_of(&s, machine, "RUNNING", "EXECUTION_CANCELLED");
    let mut req = request(machine, "RUNNING", "EXECUTION_CANCELLED", &guards);
    req.actor_permitted = false;
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::AuthorizationDenied,
    );
}

#[test]
fn revision_conflict_code() {
    let s = set();
    let guards = guards_of(&s, "formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED");
    let mut req = request("formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED", &guards);
    req.expected_version = 2;
    req.current_version = 3;
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::RevisionConflict,
    );
}

#[test]
fn idempotency_key_conflict_code_first() {
    // 幂等键冲突最先检查（§8.2 首步），即便其余全合法也应拒绝。
    let s = set();
    let guards = guards_of(&s, "formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED");
    let mut req = request("formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED", &guards);
    req.idempotency_conflict = true;
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::IdempotencyKeyConflict,
    );
}

#[test]
fn resource_not_found_code() {
    let s = set();
    let guards = guards_of(&s, "formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED");
    let mut req = request("formal-property", "DRAFT", "TYPE_CHECK_SUCCEEDED", &guards);
    req.object_exists = false;
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::ResourceNotFound,
    );
}

#[test]
fn state_machine_not_found_code() {
    let s = set();
    let guards = BTreeSet::new();
    let req = request("no-such-machine", "DRAFT", "X", &guards);
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::StateMachineNotFound,
    );
}

#[test]
fn terminal_states_are_derived_from_sink_states() {
    // F = states − 任何 transition.from（计划 §0 F4）。
    let s = set();
    let attempt = s.get("verification-attempt").expect("存在");
    let terminal = attempt.terminal_states();
    let expect: BTreeSet<String> = [
        "SUCCEEDED",
        "FAILED",
        "TIMEOUT",
        "CANCELLED",
        "RESOURCE_EXHAUSTED",
        "INTERRUPTED",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    assert_eq!(terminal, expect, "verification-attempt 终态集不符");
    for live in ["CREATED", "INITIALIZING", "RUNNING"] {
        assert!(
            !attempt.is_terminal(live),
            "verification-attempt: {live} 不应为终态"
        );
    }
    // formal-property 终态 = {UNSUPPORTED, ERROR}。
    let prop = s.get("formal-property").expect("存在");
    let expect_prop: BTreeSet<String> = ["UNSUPPORTED", "ERROR"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    assert_eq!(
        prop.terminal_states(),
        expect_prop,
        "formal-property 终态集不符"
    );
}

#[test]
fn terminal_state_cannot_return_to_running() {
    // C-017：终态 Attempt 不得恢复为 RUNNING（无 SUCCEEDED→RUNNING 转换）。
    let s = set();
    let guards = BTreeSet::new();
    let req = request(
        "verification-attempt",
        "SUCCEEDED",
        "EXECUTION_STARTED",
        &guards,
    );
    assert!(
        s.get("verification-attempt")
            .expect("存在")
            .is_terminal("SUCCEEDED"),
        "SUCCEEDED 应为终态"
    );
    assert_rejected(
        s.validate_transition(&req),
        DiagnosticCode::InvalidTransition,
    );
}

/// 断言被拒且码匹配。
fn assert_rejected(outcome: TransitionOutcome, expect: DiagnosticCode) {
    match outcome {
        TransitionOutcome::Rejected { code, .. } => assert_eq!(
            code,
            expect,
            "拒绝码不符：期望 {} 实际 {}",
            expect.as_code(),
            code.as_code()
        ),
        other => panic!("期望被拒（{}），实际通过 -> {other:?}", expect.as_code()),
    }
}
