//! POC-03 共享一致性测试套件（conformance testkit）。
//!
//! 同一组断言驱动**任何**实现 `poc03-repo-port` 契约的适配器，产出可对比矩阵：
//! 两阶段写入、乐观并发（冲突识别率 100%）、崩溃恢复幂等、DB↔文件不一致检测、
//! Outbox、追溯链 Requirement→Model→Artifact、执行记录（ARCH-014 §8.1 终态锁定）。

// 本 crate 是 conformance 测试夹具（断言库），失败即应 panic —— `unwrap` 是刻意选择，
// 不视为生产路径纪律违规（`unwrap_used` 门禁针对适配器/领域层）。
#![allow(clippy::unwrap_used)]

use poc01_domain_core::error::ErrorCategory;
use poc01_domain_core::identity::{AssetId, ModelId, SchemaId};
use poc03_repo_port::{
    EvidenceRecord, EvidenceRepository, ExecutionRecord, ExecutionRepository, ExecutionStatus,
    MemContentStore, ModelRepository, NewModel, TraceEdge, TraceKind, TraceRepository, WriteState,
    sha256_hex,
};
use sha2::{Digest, Sha256};

/// 由内容计算 SHA-256 十六进制，构造待写入模型。
pub fn build_model(content: &str) -> NewModel {
    let mut h = Sha256::new();
    h.update(content.as_bytes());
    let digest = h.finalize();
    let content_hash = digest.iter().map(|b| format!("{b:02x}")).collect();
    NewModel {
        model_id: ModelId::new(),
        schema_id: SchemaId::new(),
        schema_version: 1,
        content: content.to_string(),
        content_hash,
    }
}

/// 两阶段写入 + 乐观并发冲突识别。
pub fn two_phase_and_conflict<R: ModelRepository>(repo: &mut R) {
    let m = build_model(r#"{"elements":[{"id":"p1","type":"Project"}]}"#);

    // 提交前只 PREPARED + 内容就位 → 尚不可读为正式版本。
    let r1 = repo.prepare(&m).unwrap();
    repo.write_content(&m).unwrap();
    assert_eq!(
        repo.revision_state(&r1),
        Ok(Some(WriteState::Prepared)),
        "T1 后应为 PREPARED"
    );
    assert_eq!(
        repo.load_committed(&m.model_id).unwrap(),
        None,
        "未提交不应可读为正式版"
    );

    // T2 首次创建：expected=None。
    repo.commit(&r1, None).unwrap();
    assert_eq!(repo.revision_state(&r1), Ok(Some(WriteState::Committed)));
    let loaded = repo
        .load_committed(&m.model_id)
        .unwrap()
        .expect("提交后可读");
    assert_eq!(loaded.content, m.content, "读回内容应一致");
    assert_eq!(loaded.content_hash, m.content_hash);

    // 追加修订：**同一 model_id** + expected=Some(r1) 才能前移指针。
    let mut m2 = build_model(
        r#"{"elements":[{"id":"p1","type":"Project"},{"id":"t1","type":"Task","status":"todo"}]}"#,
    );
    m2.model_id = m.model_id.clone();
    let r2 = repo.prepare(&m2).unwrap();
    repo.write_content(&m2).unwrap();
    repo.commit(&r2, Some(&r1)).unwrap();
    assert_eq!(
        repo.current_revision(&m2.model_id).unwrap().as_ref(),
        Some(&r2)
    );

    // 乐观并发：用过期的 expected(r1) 提交 → 必判冲突（识别率 100%）。
    let mut m3 = build_model(r#"{"elements":[{"id":"p9","type":"Project"}]}"#);
    m3.model_id = m.model_id.clone();
    let r3 = repo.prepare(&m3).unwrap();
    repo.write_content(&m3).unwrap();
    let err = repo.commit(&r3, Some(&r1)).unwrap_err();
    assert_eq!(
        err.category,
        ErrorCategory::Conflict,
        "过期期望必须触发冲突"
    );
    assert_eq!(
        repo.current_revision(&m.model_id).unwrap().as_ref(),
        Some(&r2),
        "冲突不得改变当前指针"
    );
    assert_eq!(
        repo.revision_state(&r3).unwrap(),
        Some(WriteState::Failed),
        "冲突修订必须作废"
    );

    // 作废的冲突修订不得被恢复流程复活（否则仍是丢失更新）。
    let report = repo.recover().unwrap();
    assert_eq!(report.committed, 0, "作废修订不得被续提交");
    assert_eq!(
        repo.current_revision(&m.model_id).unwrap().as_ref(),
        Some(&r2),
        "恢复后指针仍不变"
    );
}

/// 崩溃恢复：T1 后中断（已写内容未提交）→ 幂等续提交；未写内容 → 标记待恢复。
pub fn recovery<R: ModelRepository>(repo: &mut R) {
    // 情形 A：内容已就位但进程在 T2 前"崩溃"（此处以 prepare+write 后不 commit 模拟）。
    let a = build_model(r#"{"elements":[{"id":"a","type":"Project"}]}"#);
    let ra = repo.prepare(&a).unwrap();
    repo.write_content(&a).unwrap();
    // 情形 B：仅 T1，无内容。
    let b = build_model(r#"{"elements":[{"id":"b","type":"Project"}]}"#);
    repo.prepare(&b).unwrap();

    let report = repo.recover().unwrap();
    assert_eq!(report.committed, 1, "有内容的中断应被幂等续提交");
    assert_eq!(
        report.pending_recovery, 1,
        "无内容的中断应标记待恢复，不静默成功"
    );
    assert_eq!(report.marked_failed, 0, "本场景无作废悬挂修订");
    assert_eq!(
        repo.load_committed(&a.model_id)
            .unwrap()
            .map(|c| c.revision_id),
        Some(ra),
        "恢复后修订 ra 应可读为正式版本"
    );
}

/// DB↔文件不一致检测：COMMITTED 元数据但内容缺失。
pub fn inconsistency<R: ModelRepository>(repo: &mut R, content: &mut MemContentStore) {
    let m = build_model(r#"{"elements":[{"id":"c","type":"Project"}]}"#);
    let r = repo.prepare(&m).unwrap();
    repo.write_content(&m).unwrap();
    repo.commit(&r, None).unwrap();
    assert!(
        repo.detect_inconsistency().unwrap().is_empty(),
        "一致时无不一致项"
    );

    // 删除内容文件，模拟 DB 与文件失配。
    content.remove(&m.content_hash);
    let bad = repo.detect_inconsistency().unwrap();
    assert_eq!(bad, vec![r.clone()], "应检出该修订内容缺失");
    let err = repo.load_committed(&m.model_id).unwrap_err();
    assert_eq!(
        err.category,
        ErrorCategory::Conflict,
        "内容缺失读取应报存储不一致"
    );
}

/// Outbox：提交写入待发事件，投递后可标记。
pub fn outbox_lifecycle<R: ModelRepository>(repo: &mut R) {
    let m = build_model(r#"{"elements":[{"id":"o","type":"Project"}]}"#);
    let r = repo.prepare(&m).unwrap();
    repo.write_content(&m).unwrap();
    repo.commit(&r, None).unwrap();

    let entries = repo.outbox().unwrap();
    let entry = entries
        .iter()
        .find(|e| e.revision_id == r)
        .expect("提交应产生 Outbox 事件");
    assert!(!entry.delivered);
    repo.mark_delivered(&entry.event_id).unwrap();
    let after = repo.outbox().unwrap();
    assert!(
        after.iter().find(|e| e.revision_id == r).unwrap().delivered,
        "标记后应已投递"
    );
}

/// 追溯链：Requirement→Model→Artifact。
pub fn traceability<R: TraceRepository>(repo: &mut R) {
    let req = AssetId::new();
    let model = AssetId::new();
    let artifact = AssetId::new();
    repo.link(&TraceEdge {
        from: req.clone(),
        to: model.clone(),
        kind: TraceKind::RequirementToModel,
    })
    .unwrap();
    repo.link(&TraceEdge {
        from: model.clone(),
        to: artifact.clone(),
        kind: TraceKind::ModelToArtifact,
    })
    .unwrap();

    let chain = repo.trace_from_requirement(&req).unwrap();
    assert_eq!(chain.models, vec![model]);
    assert_eq!(chain.artifacts, vec![artifact]);

    let empty = repo.trace_from_requirement(&AssetId::new()).unwrap();
    assert!(
        empty.models.is_empty() && empty.artifacts.is_empty(),
        "无关需求无链路"
    );
}

/// 执行记录 + ARCH-014 §8.1 终态锁定。
pub fn execution_records<R: ExecutionRepository>(repo: &mut R) {
    let id = "exec-1".to_string();
    let rec = ExecutionRecord {
        execution_id: id.clone(),
        model_id: ModelId::new(),
        status: ExecutionStatus::Running,
        evidence: None,
        baseline: None,
        version: None,
    };
    repo.insert(&rec).unwrap();
    repo.update_status(&id, ExecutionStatus::Succeeded, Some("report://x"))
        .unwrap();
    let got = repo.get(&id).unwrap().expect("应读回");
    assert_eq!(got.status, ExecutionStatus::Succeeded);
    assert_eq!(got.evidence.as_deref(), Some("report://x"));
    // 终态不得被普通更新重开（§8.1）。
    let err = repo
        .update_status(&id, ExecutionStatus::Running, None)
        .unwrap_err();
    assert_eq!(err.category, ErrorCategory::Conflict);

    // 11 态字符串往返（转录 ARCH-014 §8.1，不自造）。
    for st in [
        ExecutionStatus::Accepted,
        ExecutionStatus::Pending,
        ExecutionStatus::Authorized,
        ExecutionStatus::Rejected,
        ExecutionStatus::Running,
        ExecutionStatus::CancelRequested,
        ExecutionStatus::Cancelled,
        ExecutionStatus::TimedOut,
        ExecutionStatus::NeedsRecovery,
        ExecutionStatus::Succeeded,
        ExecutionStatus::Failed,
    ] {
        assert_eq!(ExecutionStatus::from_storage(st.as_str()), Some(st));
    }
}

/// Evidence Registry：登记 + 内容哈希完整性校验 + 按执行检索。
pub fn evidence_registry<R: EvidenceRepository>(repo: &mut R) {
    let exec_id = "exec-ev-1";
    let payload = r#"{"summary":"12 tests passed","commit":"poc03"}"#;
    let rec = EvidenceRecord {
        evidence_id: "ev-1".to_string(),
        execution_id: exec_id.to_string(),
        content_hash: sha256_hex(payload),
        uri: format!("report://{exec_id}"),
    };
    repo.register(&rec).unwrap();
    assert!(repo.verify("ev-1", payload).unwrap(), "内容一致应校验通过");
    assert!(
        !repo.verify("ev-1", "tampered").unwrap(),
        "内容被篡改应校验失败"
    );
    assert_eq!(
        repo.list_for_execution(exec_id).unwrap(),
        vec![rec],
        "按执行应检索到登记项"
    );
    assert!(
        repo.list_for_execution("exec-none").unwrap().is_empty(),
        "无关执行无证据"
    );
    let err = repo.verify("ev-missing", payload).unwrap_err();
    assert_eq!(
        err.category,
        ErrorCategory::NotFound,
        "未登记证据应报 NotFound"
    );
}

/// 一次性跑完全部端口一致性断言。
pub fn run_conformance<R>(repo: &mut R, content: MemContentStore)
where
    R: ModelRepository + TraceRepository + ExecutionRepository + EvidenceRepository,
{
    two_phase_and_conflict(repo);
    recovery(repo);
    inconsistency(repo, &mut content.clone());
    outbox_lifecycle(repo);
    traceability(repo);
    execution_records(repo);
    evidence_registry(repo);
}
