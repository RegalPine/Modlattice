//! B07 §7：Project Baseline 真冻结领域闸门与确定性摘要。
//!
//! 覆盖 §7 三条硬约束：
//! 1. 仅业务验证通过才建立（`business_verified == false` 直接拒绝）。
//! 2. 不是随机字符串、不是 ModelBaseline 别名（身份独立、载荷完整非占位）。
//! 3. 确定性摘要（同一冻结输入恒得同一 `frozen_digest`，可复现）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{BaselineId, ProjectId, Timestamp};
use modlattice_workspace::{BaselineFreezeFailure, FreezeRequest, FrozenArtifact, ProjectBaseline};

fn hex64(seed: char) -> String {
    seed.to_string().repeat(64)
}

/// 一份「完整且已验证」的冻结请求（各负例在此基础上做单点篡改）。
fn valid_request() -> FreezeRequest {
    FreezeRequest {
        project_id: ProjectId::generate(),
        name: "release-1.0".into(),
        requirement_baseline_id: BaselineId::generate(),
        model_baseline_id: BaselineId::generate(),
        prototype_version_ref: "proto@v1".into(),
        generation_ref: "gen-req-42".into(),
        generation_record_id: Some(42),
        artifacts: vec![
            FrozenArtifact {
                path: "Cargo.toml".into(),
                content_digest: hex64('a'),
            },
            FrozenArtifact {
                path: "src/main.rs".into(),
                content_digest: hex64('b'),
            },
        ],
        build_execution_ref: "build-123".into(),
        test_execution_ref: "test-456".into(),
        verification_evidence_ids: vec!["ev-1".into(), "ev-2".into()],
        business_verified: true,
    }
}

#[test]
fn freeze_requires_business_verification() {
    let mut request = valid_request();
    request.business_verified = false;
    let err = ProjectBaseline::freeze(&request, Timestamp::now_utc())
        .expect_err("业务验证未通过禁止建立基线");
    assert_eq!(err, BaselineFreezeFailure::NotBusinessVerified);
}

#[test]
fn frozen_digest_is_deterministic_across_freeze_calls() {
    // 同一冻结输入（除随机身份/时间外）必须恒得同一 frozen_digest。
    let request = valid_request();
    let first = ProjectBaseline::freeze(&request, Timestamp::now_utc()).unwrap();
    let second = ProjectBaseline::freeze(&request, Timestamp::now_utc()).unwrap();
    assert_eq!(
        first.frozen_digest, second.frozen_digest,
        "确定性摘要必须可复现"
    );
    assert_eq!(first.frozen_digest.len(), 64);
    assert!(first.frozen_digest.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn artifact_order_does_not_change_digest() {
    // 规范化排序：产物输入顺序无关（同一冻结事实，仅产物提交顺序不同）。
    let base_request = valid_request();
    let mut a = base_request.clone();
    a.artifacts.reverse();
    let base = ProjectBaseline::freeze(&base_request, Timestamp::now_utc()).unwrap();
    let reversed = ProjectBaseline::freeze(&a, Timestamp::now_utc()).unwrap();
    assert_eq!(base.frozen_digest, reversed.frozen_digest);
    // 落库记录按路径升序。
    assert_eq!(reversed.artifacts[0].path, "Cargo.toml");
    assert_eq!(reversed.artifacts[1].path, "src/main.rs");
}

#[test]
fn changing_frozen_payload_changes_digest() {
    let base = ProjectBaseline::freeze(&valid_request(), Timestamp::now_utc()).unwrap();
    let mut altered = valid_request();
    altered.artifacts[0].content_digest = hex64('9');
    let other = ProjectBaseline::freeze(&altered, Timestamp::now_utc()).unwrap();
    assert_ne!(
        base.frozen_digest, other.frozen_digest,
        "冻结事实变化摘要必须变化"
    );
}

#[test]
fn freeze_rejects_invalid_artifact_digest() {
    let mut request = valid_request();
    request.artifacts[0].content_digest = "not-a-real-digest".into();
    let err = ProjectBaseline::freeze(&request, Timestamp::now_utc())
        .expect_err("非 64 位十六进制摘要必须拒绝");
    assert!(
        matches!(err, BaselineFreezeFailure::InvalidArtifactDigest(_)),
        "{err:?}"
    );
}

#[test]
fn freeze_rejects_incomplete_payload() {
    type Mutation = (&'static str, fn(&mut FreezeRequest));
    let cases: [Mutation; 7] = [
        ("name", |r: &mut FreezeRequest| r.name.clear()),
        ("prototype", |r: &mut FreezeRequest| {
            r.prototype_version_ref.clear()
        }),
        ("generation", |r: &mut FreezeRequest| {
            r.generation_ref.clear()
        }),
        ("build", |r: &mut FreezeRequest| {
            r.build_execution_ref.clear()
        }),
        ("test", |r: &mut FreezeRequest| r.test_execution_ref.clear()),
        ("artifacts", |r: &mut FreezeRequest| r.artifacts.clear()),
        ("evidence", |r: &mut FreezeRequest| {
            r.verification_evidence_ids.clear()
        }),
    ];
    for (label, mutate) in cases {
        let mut request = valid_request();
        mutate(&mut request);
        let err = ProjectBaseline::freeze(&request, Timestamp::now_utc())
            .expect_err("空占位载荷必须拒绝（{label}）");
        assert!(
            matches!(err, BaselineFreezeFailure::IncompletePayload(_)),
            "{label}: {err:?}"
        );
    }
}

#[test]
fn baseline_id_is_independent_not_model_alias() {
    // §7：不是 ModelBaseline 的别名——身份必须是独立新生成的。
    let request = valid_request();
    let model_baseline = request.model_baseline_id;
    let requirement_baseline = request.requirement_baseline_id;
    let baseline = ProjectBaseline::freeze(&request, Timestamp::now_utc()).unwrap();
    assert_ne!(
        baseline.baseline_id, model_baseline,
        "Project Baseline 身份不得复用模型基线"
    );
    assert_ne!(
        baseline.baseline_id, requirement_baseline,
        "Project Baseline 身份不得复用需求基线"
    );
}

#[test]
fn to_record_carries_all_frozen_facts() {
    let request = valid_request();
    let baseline = ProjectBaseline::freeze(&request, Timestamp::now_utc()).unwrap();
    let record = baseline.to_record();
    assert!(record.verified, "已冻结基线必须标记 verified=true");
    assert_eq!(record.baseline_id, baseline.baseline_id);
    assert_eq!(record.project_id, baseline.project_id);
    assert_eq!(
        record.requirement_baseline_id,
        Some(request.requirement_baseline_id)
    );
    assert_eq!(record.model_baseline_id, Some(request.model_baseline_id));
    assert_eq!(record.generation_record_id, request.generation_record_id);
    assert_eq!(record.artifact_digests.len(), 2);
    assert_eq!(record.verification_evidence_ids.len(), 2);
    assert_eq!(record.frozen_digest, baseline.frozen_digest);
    assert_eq!(record.build_execution_ref.as_deref(), Some("build-123"));
    assert_eq!(record.test_execution_ref.as_deref(), Some("test-456"));
}
