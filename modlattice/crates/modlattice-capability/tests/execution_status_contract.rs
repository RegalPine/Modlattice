//! Capability 执行状态词表的对外契约测试（MLT-IMPL-07 §16 / ARCH-014 §8.1）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_capability::status::{ExecutionStatus, ensure_transition};

#[test]
fn public_vocabulary_exposes_exactly_eleven_states() {
    let names: Vec<&str> = ExecutionStatus::ALL
        .iter()
        .copied()
        .map(ExecutionStatus::as_str)
        .collect();
    assert_eq!(names.len(), 11);
    assert_eq!(names[0], "ACCEPTED");
    assert_eq!(names[10], "FAILED");
}

#[test]
fn illegal_transition_carries_locatable_code() {
    let err = ensure_transition(ExecutionStatus::Cancelled, ExecutionStatus::Running).unwrap_err();
    assert_eq!(err.code, "EXECUTION_TERMINAL_LOCKED");
    let rendered = err.to_string();
    assert!(
        rendered.contains("CANCELLED") && rendered.contains("RUNNING"),
        "{rendered}"
    );
}
