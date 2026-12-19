//! IMPL-03 §12 第 5 项：ExecutionContext 必填字段验证（§8 表格与五条设计约束）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;

fn required_context() -> ExecutionContextBuilder {
    ExecutionContext::builder()
        .execution_id(ExecutionId::generate())
        .correlation_id(CorrelationId::generate())
        .actor_id(ActorId::generate())
        .actor_type(ActorType::User)
        .workspace_id(WorkspaceId::generate())
        .timestamp(Timestamp::now_utc())
        .trace_context(TraceContext::random())
}

#[test]
fn seven_fields_are_mandatory_and_two_are_optional() {
    let context = required_context().build().unwrap();
    // §8：只有 project_id 与 workflow_id 可选。
    assert!(context.project_id().is_none());
    assert!(context.workflow_id().is_none());
    assert_eq!(context.actor_type(), ActorType::User);
    assert!(!context.execution_id().is_nil());
    assert!(!context.actor_id().is_nil());
    assert!(!context.workspace_id().is_nil());
    assert!(!context.correlation_id().is_nil());

    let project = ProjectId::generate();
    let workflow = WorkflowId::generate();
    let full = required_context()
        .project(project)
        .workflow(workflow)
        .build()
        .unwrap();
    assert_eq!(full.project_id(), Some(project));
    assert_eq!(full.workflow_id(), Some(workflow));
}

#[test]
fn each_missing_required_field_is_reported_by_name() {
    // 逐字段剔除，验证「必填」是真约束而不是文档说法。
    let base = required_context().build().unwrap();
    for skip in [
        "execution_id",
        "correlation_id",
        "actor_id",
        "actor_type",
        "workspace_id",
        "timestamp",
        "trace_context",
    ] {
        let mut builder = ExecutionContext::builder();
        if skip != "execution_id" {
            builder = builder.execution_id(base.execution_id());
        }
        if skip != "correlation_id" {
            builder = builder.correlation_id(base.correlation_id());
        }
        if skip != "actor_id" {
            builder = builder.actor_id(base.actor_id());
        }
        if skip != "actor_type" {
            builder = builder.actor_type(base.actor_type());
        }
        if skip != "workspace_id" {
            builder = builder.workspace_id(base.workspace_id());
        }
        if skip != "timestamp" {
            builder = builder.timestamp(base.timestamp());
        }
        if skip != "trace_context" {
            builder = builder.trace_context(base.trace_context().clone());
        }

        let outcome = builder.build();
        assert!(outcome.is_err(), "缺 {skip} 必须失败");
        let error = outcome.unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION, "{skip}");
        assert!(error.message.contains(skip), "缺失清单应含 {skip}: {error}");
        assert!(error.message.contains("ExecutionContext"), "{error}");
    }
}

#[test]
fn empty_builder_lists_every_missing_field_at_once() {
    let outcome = ExecutionContext::builder().build();
    assert!(outcome.is_err());
    let error = outcome.unwrap_err();
    for field in [
        "execution_id",
        "correlation_id",
        "actor_id",
        "actor_type",
        "workspace_id",
        "timestamp",
        "trace_context",
    ] {
        assert!(
            error.message.contains(field),
            "应一次报全，缺 {field}: {error}"
        );
    }
}

#[test]
fn actor_type_vocabulary_is_exact() {
    let rendered: Vec<&str> = ActorType::ALL
        .iter()
        .copied()
        .map(ActorType::as_str)
        .collect();
    assert_eq!(
        rendered,
        vec![
            "USER",
            "AGENT",
            "SERVICE",
            "MCP_CLIENT",
            "SYSTEM",
            "CLI_CLIENT"
        ],
        "MLT-IMPL-03 §4.4 主体类型六值不得增删"
    );
    for actor in ActorType::ALL {
        let text = serde_json::to_string(&actor).unwrap();
        assert_eq!(text, format!("\"{actor}\""));
        assert_eq!(serde_json::from_str::<ActorType>(&text).unwrap(), actor);
    }
}

#[test]
fn context_carries_exactly_nine_fields_and_no_authorization_state() {
    // §8 约束 1/2：ExecutionContext ≠ 授权上下文，ActorId 不代表权限授予。
    let context = required_context().build().unwrap();
    let value: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&context).unwrap()).unwrap();
    let object = value.as_object().unwrap();
    let keys: Vec<&String> = object.keys().collect();
    assert_eq!(
        object.len(),
        9,
        "字段集合必须恰为 §8 表格九项，实际: {keys:?}"
    );

    for key in keys {
        let lower = key.to_lowercase();
        for forbidden in [
            "permission",
            "authorized",
            "allowed",
            "policy",
            "role",
            "grant",
        ] {
            assert!(
                !lower.contains(forbidden),
                "上下文不得携带授权结果字段 {key}"
            );
        }
        for forbidden in ["headers", "argv", "socket", "http", "request"] {
            assert!(
                !lower.contains(forbidden),
                "上下文不得携带协议对象字段 {key}"
            );
        }
    }
}

#[test]
fn unknown_fields_cannot_smuggle_protocol_objects() {
    let context = required_context().build().unwrap();
    // 用结构化方式注入额外字段，避免字符串手术带来的括号/逗号干扰。
    let mut payload: serde_json::Value = serde_json::to_value(&context).unwrap();
    let object = payload.as_object_mut().unwrap();
    let keys_before = object.len();
    object.insert(
        "http_request".to_string(),
        serde_json::json!({"method": "GET", "path": "/x", "headers": {"authorization": "Bearer x"}}),
    );
    assert_eq!(object.len(), keys_before + 1);
    let outcome = serde_json::from_value::<ExecutionContext>(payload.clone());
    assert!(
        outcome.is_err(),
        "完整 HTTP 请求对象不得塞进 ExecutionContext"
    );
    let error = outcome.unwrap_err().to_string();
    assert!(
        error.contains("unknown field") && error.contains("http_request"),
        "必须是未知字段错误而不是静默忽略: {error}"
    );
    // 反向验证：原样文本必须能回读，排除“任何输入都报错”的伪阳性。
    let clean: serde_json::Value = serde_json::to_value(&context).unwrap();
    assert!(serde_json::from_value::<ExecutionContext>(clean).is_ok());
}

#[test]
fn trace_context_shape_is_enforced() {
    assert!(TraceContext::new("0".repeat(32), "1".repeat(16)).is_ok());
    let cases = [
        ("0".repeat(31), "1".repeat(16)),
        ("0".repeat(32), "1".repeat(15)),
        ("F".repeat(32), "1".repeat(16)),
        ("0".repeat(32), format!("{}0", "1".repeat(16))),
    ];
    for (trace, span) in cases {
        let outcome = TraceContext::new(trace, span);
        assert!(outcome.is_err(), "形状不符必须失败");
        let error = outcome.unwrap_err();
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert!(error.message.contains("小写十六进制"), "{error}");
        assert!(error.path.is_some(), "必须可定位到具体字段: {error}");
    }
    let context = TraceContext::random();
    assert_eq!(context.to_traceparent().split('-').count(), 4);
    assert!(context.to_traceparent().starts_with("00-"));
}
