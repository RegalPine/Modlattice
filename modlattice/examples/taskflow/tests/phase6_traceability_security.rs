//! 阶段 6 Golden Project 断言（ARCH-011 §17 / ARCH-012 §17 验收标准）。
//!
//! 验证追踪、安全、审计模型的端到端可构造性与词表完整性。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{EntityId, PrincipalId, Timestamp};
use modlattice_repository::{
    ExecutionType, ProvenanceCompleteness, ProvenanceRecord, ProvenanceType, TraceKind,
    TraceOrigin, TraceRelationshipStatus,
};
use modlattice_security::{
    AuditDecision, AuditEvent, AuditEventType, DataClassification, PrincipalStatus, PrincipalType,
    Role, SecurityContextBuilder, SecurityEventSeverity, SecurityEventType, SensitiveFieldFilter,
};
use modlattice_traceability::{CompletenessStatus, CoverageStatus, ImpactType, IntegrityIssueKind};

// ── ARCH-011 §17 追溯验收 ──

/// ARCH-011 §17.1：十三种追溯关系类型全部可构造。
#[test]
fn arch011_17_1_all_trace_kinds_constructable() {
    assert_eq!(TraceKind::ALL.len(), 13);
    for kind in TraceKind::ALL {
        let s = kind.as_str();
        assert!(!s.is_empty(), "TraceKind {:?} 的 as_str() 不得为空", kind);
        let round_trip = TraceKind::from_storage(s).unwrap();
        assert_eq!(round_trip, kind, "TraceKind {} 往返不一致", s);
    }
}

/// ARCH-011 §17.2：五种关系状态全部可构造。
#[test]
fn arch011_17_2_all_relationship_statuses() {
    assert_eq!(TraceRelationshipStatus::ALL.len(), 5);
    for status in TraceRelationshipStatus::ALL {
        let s = status.as_str();
        let rt = TraceRelationshipStatus::from_storage(s).unwrap();
        assert_eq!(rt, status);
    }
}

/// ARCH-011 §17.3：六种来源全部可构造。
#[test]
fn arch011_17_3_all_trace_origins() {
    assert_eq!(TraceOrigin::ALL.len(), 6);
    for origin in TraceOrigin::ALL {
        let s = origin.as_str();
        let rt = TraceOrigin::from_storage(s).unwrap();
        assert_eq!(rt, origin);
    }
}

/// ARCH-011 §17.4：十种执行类型全部可构造。
#[test]
fn arch011_17_4_all_execution_types() {
    assert_eq!(ExecutionType::ALL.len(), 10);
    for et in ExecutionType::ALL {
        let s = et.as_str();
        let rt = ExecutionType::from_storage(s).unwrap();
        assert_eq!(rt, et);
    }
}

/// ARCH-011 §17.5：来源记录可构造并携带多来源。
#[test]
fn arch011_17_5_provenance_record_multiple_sources() {
    let record = ProvenanceRecord {
        provenance_id: EntityId::now_v7().to_text(),
        target_asset_ref: "artifact-001".to_string(),
        source_asset_refs: vec![
            "model-001".to_string(),
            "model-002".to_string(),
            "model-003".to_string(),
        ],
        transformation_ref: Some("transform-001".to_string()),
        execution_id: None,
        provenance_type: ProvenanceType::Generated,
        created_at: Timestamp::now_utc(),
    };
    assert_eq!(record.source_asset_refs.len(), 3);
    assert_eq!(record.provenance_type, ProvenanceType::Generated);
}

/// ARCH-011 §17.6：五种来源类型全部可构造。
#[test]
fn arch011_17_6_all_provenance_types() {
    assert_eq!(ProvenanceType::ALL.len(), 5);
    for pt in ProvenanceType::ALL {
        let s = pt.as_str();
        let rt = ProvenanceType::from_storage(s).unwrap();
        assert_eq!(rt, pt);
    }
}

/// ARCH-011 §17.7：三种来源完整性状态全部可构造。
#[test]
fn arch011_17_7_all_provenance_completeness() {
    assert_eq!(ProvenanceCompleteness::ALL.len(), 3);
    for pc in ProvenanceCompleteness::ALL {
        let s = pc.as_str();
        let rt = ProvenanceCompleteness::from_storage(s).unwrap();
        assert_eq!(rt, pc);
    }
}

/// ARCH-011 §17.8：五种影响类型全部可构造。
#[test]
fn arch011_17_8_all_impact_types() {
    assert_eq!(ImpactType::ALL.len(), 5);
    for it in ImpactType::ALL {
        assert!(!it.as_str().is_empty());
    }
}

/// ARCH-011 §17.9：五种覆盖状态全部可构造且有序。
#[test]
fn arch011_17_9_all_coverage_statuses() {
    assert_eq!(CoverageStatus::ALL.len(), 5);
    let mut prev_level = 0;
    for cs in CoverageStatus::ALL {
        let level = cs.level();
        assert!(level >= prev_level, "覆盖状态级别必须递增");
        prev_level = level;
    }
}

/// ARCH-011 §17.10：查询完整性状态可构造。
#[test]
fn arch011_17_10_completeness_status() {
    assert_eq!(CompletenessStatus::Complete.as_str(), "COMPLETE");
    assert_eq!(CompletenessStatus::Partial.as_str(), "PARTIAL");
    assert_eq!(CompletenessStatus::Missing.as_str(), "MISSING");
}

/// ARCH-011 §17.11：完整性问题类型全部可构造。
#[test]
fn arch011_17_11_all_integrity_issue_kinds() {
    assert_eq!(IntegrityIssueKind::ALL.len(), 5);
    for kind in IntegrityIssueKind::ALL {
        assert!(!kind.as_str().is_empty());
    }
}

/// ARCH-011 §17.12：遗留追溯类型规范化到标准类型。
#[test]
fn arch011_17_12_legacy_normalization() {
    assert!(TraceKind::RequirementToModel.is_legacy());
    assert_eq!(
        TraceKind::RequirementToModel.normalized(),
        TraceKind::DerivedFrom
    );
    assert_eq!(TraceKind::ModelToModel.normalized(), TraceKind::RefinedFrom);
    assert_eq!(
        TraceKind::ModelToArtifact.normalized(),
        TraceKind::GeneratedBy
    );
    assert_eq!(
        TraceKind::RevisionToVersion.normalized(),
        TraceKind::References
    );
}

/// ARCH-011 §17.13：遗留类型存储映射。
#[test]
fn arch011_17_13_legacy_storage_mapping() {
    assert_eq!(
        TraceKind::from_storage("REQ_MODEL").unwrap(),
        TraceKind::DerivedFrom
    );
    assert_eq!(
        TraceKind::from_storage("MODEL_MODEL").unwrap(),
        TraceKind::RefinedFrom
    );
    assert_eq!(
        TraceKind::from_storage("MODEL_ARTIFACT").unwrap(),
        TraceKind::GeneratedBy
    );
    assert_eq!(
        TraceKind::from_storage("REVISION_VERSION").unwrap(),
        TraceKind::References
    );
}

/// ARCH-011 §17.14：关系状态活跃查询语义。
#[test]
fn arch011_17_14_active_queryable_statuses() {
    assert!(TraceRelationshipStatus::Active.is_active_queryable());
    assert!(TraceRelationshipStatus::Proposed.is_active_queryable());
    assert!(!TraceRelationshipStatus::Invalidated.is_active_queryable());
    assert!(!TraceRelationshipStatus::Superseded.is_active_queryable());
    assert!(!TraceRelationshipStatus::Archived.is_active_queryable());
}

/// ARCH-011 §17.15：未知追溯类型被拒绝。
#[test]
fn arch011_17_15_unknown_trace_kind_rejected() {
    let err = TraceKind::from_storage("UNKNOWN_KIND").expect_err("未知类型必须报错");
    assert_eq!(err.as_str(), "IntegrityViolation");
}

// ── ARCH-012 §17 安全治理验收 ──

/// ARCH-012 §17.1：六种主体类型全部可构造。
#[test]
fn arch012_17_1_all_principal_types() {
    assert_eq!(PrincipalType::ALL.len(), 6);
    for pt in PrincipalType::ALL {
        assert!(!pt.as_str().is_empty());
    }
}

/// ARCH-012 §17.2：六种主体状态全部可构造。
#[test]
fn arch012_17_2_all_principal_statuses() {
    assert_eq!(PrincipalStatus::ALL.len(), 6);
    for ps in PrincipalStatus::ALL {
        assert!(!ps.as_str().is_empty());
    }
}

/// ARCH-012 §17.3：七种角色全部可构造。
#[test]
fn arch012_17_3_all_roles() {
    assert_eq!(Role::ALL.len(), 7);
    for role in Role::ALL {
        assert!(!role.as_str().is_empty());
    }
}

/// ARCH-012 §17.4：SecurityContext 不可变构建。
#[test]
fn arch012_17_4_security_context_builder() {
    let principal_id = PrincipalId::generate();
    let ctx = SecurityContextBuilder::new()
        .principal_id(principal_id)
        .authenticated(true)
        .build();
    assert_eq!(ctx.principal_id, principal_id);
    assert!(ctx.authenticated);
}

/// ARCH-012 §17.5：十四类审计事件类型全部可构造。
#[test]
fn arch012_17_5_all_audit_event_types() {
    assert_eq!(AuditEventType::ALL.len(), 14);
    for aet in AuditEventType::ALL {
        assert!(!aet.as_str().is_empty());
    }
}

/// ARCH-012 §17.6：三种审计判定全部可构造。
#[test]
fn arch012_17_6_all_audit_decisions() {
    assert_eq!(AuditDecision::ALL.len(), 3);
    for ad in AuditDecision::ALL {
        assert!(!ad.as_str().is_empty());
    }
}

/// ARCH-012 §17.7：AuditEvent 十七字段可构造。
#[test]
fn arch012_17_7_audit_event_constructable() {
    let event = AuditEvent {
        event_id: EntityId::now_v7().to_text(),
        event_type: AuditEventType::CapabilityExecution,
        timestamp: Timestamp::now_utc(),
        principal_id: Some(PrincipalId::generate()),
        actor_id: None,
        decision: Some(AuditDecision::Allowed),
        resource: Some("model:read".to_string()),
        action: Some("read".to_string()),
        result: Some("success".to_string()),
        source_ip: None,
        user_agent: None,
        session_id: None,
        execution_id: None,
        correlation_id: None,
        data_classification: None,
        risk_level: None,
        context_json: None,
    };
    assert_eq!(event.event_type, AuditEventType::CapabilityExecution);
    assert_eq!(event.decision, Some(AuditDecision::Allowed));
}

/// ARCH-012 §17.8：九种安全事件类型全部可构造。
#[test]
fn arch012_17_8_all_security_event_types() {
    assert_eq!(SecurityEventType::ALL.len(), 9);
    for set in SecurityEventType::ALL {
        assert!(!set.as_str().is_empty());
    }
}

/// ARCH-012 §17.9：四种安全事件严重度全部可构造。
#[test]
fn arch012_17_9_all_security_severities() {
    assert_eq!(SecurityEventSeverity::ALL.len(), 4);
    for sev in SecurityEventSeverity::ALL {
        assert!(!sev.as_str().is_empty());
    }
}

/// ARCH-012 §17.10：四级数据分类全部可构造。
#[test]
fn arch012_17_10_all_data_classifications() {
    assert_eq!(DataClassification::ALL.len(), 4);
    for dc in DataClassification::ALL {
        let s = dc.as_str();
        let rt = DataClassification::from_storage(s).unwrap();
        assert_eq!(rt, dc);
    }
}

/// ARCH-012 §17.11：数据分类敏感性判定。
#[test]
fn arch012_17_11_data_classification_sensitivity() {
    assert!(!DataClassification::Public.is_sensitive());
    assert!(!DataClassification::Internal.is_sensitive());
    assert!(DataClassification::Confidential.is_sensitive());
    assert!(DataClassification::Restricted.is_sensitive());
}

/// ARCH-012 §17.12：敏感字段过滤器。
#[test]
fn arch012_17_12_sensitive_field_filter() {
    let filter = SensitiveFieldFilter::new();
    assert!(filter.is_sensitive("password"));
    assert!(filter.is_sensitive("api_key"));
    assert!(!filter.is_sensitive("username"));
    assert_eq!(filter.filter("password", "secret"), "[REDACTED]");
    assert_eq!(filter.filter("username", "alice"), "alice");
}

/// ARCH-012 §17.13：PrincipalId 可生成。
#[test]
fn arch012_17_13_principal_id_generation() {
    let id1 = PrincipalId::generate();
    let id2 = PrincipalId::generate();
    assert_ne!(id1, id2, "两次生成的 PrincipalId 必须不同");
}

/// ARCH-012 §17.14：角色权限映射覆盖。
#[test]
fn arch012_17_14_role_permission_coverage() {
    use modlattice_security::has_permission;
    // SystemAdmin 拥有系统管理权限。
    assert!(has_permission(&[Role::SystemAdmin], "system:manage"));
    // Auditor 拥有审计只读权限。
    assert!(has_permission(&[Role::Auditor], "audit:read"));
    // ProjectViewer 拥有项目只读权限。
    assert!(has_permission(&[Role::ProjectViewer], "project:read"));
}

/// ARCH-012 §17.15：Default Deny 语义（无角色匹配时拒绝）。
#[test]
fn arch012_17_15_default_deny() {
    use modlattice_security::has_permission;
    // 空角色列表不应有任何权限。
    assert!(!has_permission(&[], "model:read"));
    assert!(!has_permission(&[], "system:manage"));
}
