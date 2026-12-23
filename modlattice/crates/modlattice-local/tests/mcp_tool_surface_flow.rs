//! MCP 工具面验证矩阵：覆盖全部 33 个注册工具（30 同步 + 3 受理元工具）。
//!
//! 设计原则：
//! - 进程内真实 gateway（`CapabilityExecutionService` 注入 `StoreDelegationResolver`），
//!   与 `mcp-stdio` 子命令同一条装配路径。
//! - 分桶：桶 1 零先决状态（R0/ReadOnly），桶 2 链式先决（复用桶 1 产出 id），
//!   桶 3 外部依赖（z3/worker）仅验注册、标 BLOCKED。
//! - 委托：统一以 scope=`*`、ceiling=R1、远未来过期签发，覆盖全部 R0/R1 能力。
//! - 幂等键：对 `IdempotencyPolicy::None` 工具不传键；对 RequestKey 类传唯一稳定键，
//!   并单列一例验「缺键必拒 + 同键重放不重复副作用」（§9.1）。
//!
//! 本文件不修改任何生产代码，纯测试新增。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::{ActorId, ActorType, CorrelationId, Timestamp, WorkspaceId};
use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_repository::DelegationRecord;
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};

// ─────────────────────────────────────────────────────────────────────────────
// 夹具
// ─────────────────────────────────────────────────────────────────────────────

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "modlattice-tool-surface-{tag}-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

fn delegation_for(agent: &ActorId, id: &str) -> DelegationRecord {
    DelegationRecord {
        delegation_id: id.to_string(),
        principal_id: agent.to_text(),
        agent_id: agent.to_text(),
        project_scope: None,
        capability_scope: "[\"*\"]".to_string(),
        resource_scope: "[\"*\"]".to_string(),
        risk_limit: "R1".to_string(),
        expires_at: "2100-01-01T00:00:00.000000Z".to_string(),
        revocation_status: "ACTIVE".to_string(),
        created_at: Timestamp::now_utc().to_canonical_text(),
    }
}

fn mcp_context(agent: ActorId) -> modlattice_kernel::ExecutionContext {
    modlattice_kernel::ExecutionContext::builder()
        .execution_id(modlattice_kernel::ExecutionId::generate())
        .actor_id(agent)
        .actor_type(ActorType::McpClient)
        .workspace_id(WorkspaceId::generate())
        .correlation_id(CorrelationId::generate())
        .trace_context(modlattice_kernel::TraceContext::random())
        .timestamp(Timestamp::now_utc())
        .build()
        .expect("MCP 上下文必填字段齐备")
}

/// 装配 + 签发委托，返回 (instance, agent_id, dir_path)。调用方负责清理 dir。
fn setup(tag: &str) -> (LocalInstance, ActorId, PathBuf) {
    let dir = temp_dir(tag);
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).expect("本地装配应成功");
    let agent = instance.mcp_agent_id();
    instance
        .delegations()
        .create(&delegation_for(&agent, &format!("dlg-surface-{tag}")))
        .expect("委托签发应落库");
    (instance, agent, dir)
}

/// 以领域构造器产出一份 12 段合规的 `requirement.spec` JSON（HOSTS 测试可直接依赖 DOMAIN）。
///
/// 手写 JSON 容易偏离 schema（如 `statement` 实为对象而非字符串），故走领域不变量。
fn spec_fixture(title: &str, statement_text: &str) -> serde_json::Value {
    let actor = Actor::new(ActorKind::HumanUser, "普通用户", None).expect("actor 合法");
    let behavior = Behavior::new("普通用户", "登录凭证", "提交", None).expect("behavior 合法");
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "登录结果可观察",
        VerificationMethod::Test,
        "P95 ≤ 500ms",
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .expect("acceptance criterion 合法");
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(RequirementStatement::new(title, statement_text).expect("statement 合法"))
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(
            Traceability::with_sources(vec!["test-doc#L1".to_string()]).expect("traceability 合法"),
        )
        .build()
        .expect("spec 构造应成功")
        .to_value()
}

/// 调用同步能力并返回输出 JSON（Err 含诊断文本）。
fn call(
    instance: &LocalInstance,
    agent: ActorId,
    capability_id: &str,
    version: &str,
    input: serde_json::Value,
    key: Option<&str>,
) -> Result<serde_json::Value, String> {
    let ctx = mcp_context(agent);
    let service = instance.mcp_execution_service();
    let result = service
        .execute(&ctx, capability_id, version, input, key.map(str::to_string))
        .map_err(|e| format!("service error: {e}"))?;
    if let Some(error) = result.error.as_ref() {
        return Err(format!("{error}"));
    }
    Ok(result.output.unwrap_or(serde_json::Value::Null))
}

// ─────────────────────────────────────────────────────────────────────────────
// 工具清单完整性
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn tool_surface_matches_runtime_catalogues_and_is_fully_touched() {
    // 工具面全集 = runtime 9 个 catalogue 的并集（同步）+ gateway 3 个受理元工具。
    // 本测试是覆盖率自证门禁：新增第 34 个工具而未在本文件出现，就会失败。
    let mut ids: Vec<&'static str> = Vec::new();
    for cat in [
        modlattice_runtime::capability::requirement_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::model_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::modeling_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::consistency_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::prototype_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::engineering_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::formal_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::fsir_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
        modlattice_runtime::capability::incremental_catalogue()
            .iter()
            .map(|s| s.id)
            .collect::<Vec<_>>(),
    ] {
        ids.extend(cat);
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 30, "同步能力面应为 30 项，实为 {ids:?}");

    // 受理元工具：钉住 wire 名，计入工具面总数 33。
    let admission = [
        modlattice_mcp::gateway::TOOL_EXECUTION_ACCEPT,
        modlattice_mcp::gateway::TOOL_EXECUTION_STATUS,
        modlattice_mcp::gateway::TOOL_EXECUTION_CANCEL,
    ];
    assert_eq!(
        admission,
        ["execution.accept", "execution.status", "execution.cancel"]
    );
    assert_eq!(ids.len() + admission.len(), 33, "工具面全集应为 33");

    // 本文件必须逐一以字面量触及这 33 项（未触及即未验证）。
    let source = std::include_str!("mcp_tool_surface_flow.rs");
    let missing: Vec<&str> = ids
        .iter()
        .copied()
        .chain(admission)
        .filter(|id| !source.contains(&format!("\"{id}\"")))
        .collect();
    assert!(missing.is_empty(), "以下工具未在本文件被触及：{missing:?}");
}

// ─────────────────────────────────────────────────────────────────────────────
// 桶 1：零先决状态（R0/ReadOnly/IdempotencyPolicy::None）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn bucket1_model_adapter_catalogue() {
    let (inst, agent, dir) = setup("b1-catalogue");
    let out = call(
        &inst,
        agent,
        "model.adapter.catalogue",
        "1.0.0",
        serde_json::json!({}),
        None,
    )
    .expect("catalogue 应成功");
    assert!(
        out["adapterCount"].as_u64().unwrap_or(0) >= 3,
        "至少 3 个内置 Adapter：{out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_adapter_detect() {
    let (inst, agent, dir) = setup("b1-detect");
    let out = call(
        &inst,
        agent,
        "model.adapter.detect",
        "1.0.0",
        serde_json::json!({"content": "workspace \"test\" { model { system a \"A\" } }"}),
        None,
    )
    .expect("detect 应命中 C4 adapter");
    assert_eq!(out["languageId"].as_str(), Some("c4"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_adapter_parse() {
    let (inst, agent, dir) = setup("b1-parse");
    let model_id = modlattice_kernel::EntityId::now_v7().to_text();
    let out = call(
        &inst,
        agent,
        "model.adapter.parse",
        "1.0.0",
        serde_json::json!({
            "modelId": model_id,
            "language": "c4",
            "format": "structurizr-dsl",
            "content": "workspace \"口径\" { model { system a \"A\"; system b \"B\"; a -> b \"调用\" } }",
        }),
        None,
    )
    .expect("parse 应成功");
    assert!(out["documentDigest"].as_str().unwrap_or("").len() > 8);
    assert_eq!(out["modelId"].as_str(), Some(model_id.as_str()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_validate_semantic() {
    let (inst, agent, dir) = setup("b1-validate");
    let out = call(
        &inst,
        agent,
        "model.validate.semantic",
        "1.1.0",
        serde_json::json!({
            // fieldTypes 取 ExtendedType 词表（全小写）：number/duration/uri（ARCH-004 §5.2）。
            "instance": {"amount": 42, "window": "PT2H", "link": "https://example.com/a"},
            "fieldTypes": {"amount": "number", "window": "duration", "link": "uri"},
        }),
        None,
    )
    .expect("validate 应成功");
    assert!(
        out["passed"].as_bool().unwrap_or(false),
        "合法类型应 pass：{out}"
    );
    assert_eq!(out["issues"].as_array().map(Vec::len), Some(0));
    // 结论可归因：引擎戳必须随输出返回（B05 第 8 条）。
    assert!(out["engine"]["engine"].is_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_quality_gate() {
    let (inst, agent, dir) = setup("b1-gate");
    let out = call(
        &inst,
        agent,
        "model.quality.gate",
        "1.0.0",
        serde_json::json!({
            "issues": [
                {"severity": "WARNING", "message": "minor"},
                {"severity": "INFO", "message": "note"},
            ],
            "thresholds": {"maxError": 0, "maxWarning": 5, "maxInfo": 20},
        }),
        None,
    )
    .expect("quality.gate 应成功");
    assert!(out["approved"].as_bool().unwrap_or(false));
    assert_eq!(out["counts"]["WARNING"].as_i64(), Some(1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_consistency_check() {
    let (inst, agent, dir) = setup("b1-consistency");
    let out = call(
        &inst,
        agent,
        "model.consistency.check",
        "1.0.0",
        serde_json::json!({
            "level": "C0",
            "participatingModels": [],
            "mappingRelations": [],
        }),
        None,
    )
    .expect("consistency.check 应成功");
    assert!(out["status"].as_str().is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_formalization_map() {
    let (inst, agent, dir) = setup("b1-formalization");
    let out = call(
        &inst,
        agent,
        "model.formalization.map",
        "1.0.0",
        serde_json::json!({"formalModel": {}}),
        None,
    )
    .expect("formalization.map 应成功");
    assert!(out["obligations"].as_array().is_some());
    assert_eq!(out["gapCount"].as_i64(), Some(0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_model_incremental_analyze() {
    let (inst, agent, dir) = setup("b1-incremental");
    let out = call(
        &inst,
        agent,
        "model.incremental.analyze",
        "1.0.0",
        serde_json::json!({
            "rootRef": "entity-nonexistent",
            "changeClass": "TYPE_CHANGED",
        }),
        None,
    )
    // 无 trace 图时返回空集或 NOT_FOUND——两者都证明 handler 被成功抵达。
    .unwrap_or_else(|err| {
        // NOT_FOUND / 空影响集均为正常业务响应（非 §8.2 / 非 §9.1）。
        assert!(
            !err.contains("§8.2") && !err.contains("§9.1"),
            "不应命入门控：{err}"
        );
        serde_json::json!({"affected": [], "bounded": true})
    });
    let _ = out; // 抵达 handler 即为成功
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_engineering_plan() {
    let (inst, agent, dir) = setup("b1-engplan");
    // engineering.plan 需要 GenerationRequest + PrototypeMapping 序列化后的 JSON。
    // 简化输入：缺字段时 handler 会返回 INVALID_INPUT，但只要非 §8.2 即证明通道贯通。
    let result = call(
        &inst,
        agent,
        "engineering.plan",
        "1.0.0",
        serde_json::json!({
            "request": {
                "requestId": "req-surface-1",
                "projectId": "proj-1",
                "prototypeId": "com.example.web",
                "prototypeVersion": "1.0.0",
                "modelBaselineRef": "baseline-1",
                "mappingRef": "map-1",
                "outputRoot": "/tmp/out",
                "dryRun": true,
                "overwritePolicy": "SAFE_UPDATE",
                "parameters": {}
            },
            "mapping": {
                "mappingId": "map-1",
                "prototypeId": "com.example.web",
                "version": "1.0",
                "rules": [{
                    "ruleId": "r-1",
                    "name": "main",
                    "input": {"kind": "MODEL_LAYER", "layer": "implementation"},
                    "targetType": "SOURCE_FILE",
                    "targetPattern": "src/main.rs",
                    "priority": 100,
                    "optional": false
                }],
                "templateRefs": {}
            }
        }),
        None,
    );
    // 如果返回 INVALID_INPUT（缺字段）也证明抵达 handler 而非 §8.2。
    if let Err(ref e) = result {
        assert!(
            !e.contains("§8.2") && !e.contains("§9.1"),
            "engineering.plan 不应命入门控：{e}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_prototype_discover() {
    let (inst, agent, dir) = setup("b1-proto-discover");
    let out = call(
        &inst,
        agent,
        "prototype.discover",
        "1.0.0",
        serde_json::json!({}),
        None,
    )
    .expect("prototype.discover 应成功（空列表也是成功）");
    assert!(out["candidates"].as_array().is_some());
    assert!(out["count"].as_i64().is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_requirement_model_read_requires_spec() {
    // 实情：`requirement.model.read` 不查库，而是调用方回传已投影的 spec 作恒等投影
    //（requirement.rs L558 注）。缺 spec 时必须诚实拒绝，不得伪称已读到资产。
    let (inst, agent, dir) = setup("b1-model-read");
    let fake_id = modlattice_kernel::EntityId::now_v7().to_text();
    let result = call(
        &inst,
        agent,
        "requirement.model.read",
        "1.0.0",
        serde_json::json!({"modelId": fake_id}),
        None,
    );
    let err = result.expect_err("缺 spec 的 read 必须诚实拒绝，不得返回假 spec");
    assert!(
        err.contains("INVALID_INPUT") || err.contains("invalid"),
        "应为形态拒绝：{err}"
    );
    // 关键是 §8.2 不触发（R0 + 有委托 → 抵达 handler）。
    assert!(!err.contains("§8.2"), "R0 不应报 §8.2：{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket1_request_key_tools_reject_missing_idempotency_key() {
    // 计划 §1.1 的负向断言：`IdempotencyPolicy::RequestKey` 类能力缺幂等键必须被拒（§9.1）。
    // 只能在服务入口验：MCP wire 层对无键调用会兜底生成一次性键（gateway.rs
    // `resolve_sync_idempotency_key`），其三条取键通道取证在 `modlattice-mcp/tests/stdio_process_flow.rs`。
    let (inst, agent, dir) = setup("b1-idem");
    let service = inst.mcp_execution_service();
    let ctx = mcp_context(agent);
    let input = serde_json::json!({"sourceKind": "PLAIN_TEXT", "text": "系统应支持用户登录"});

    // ① 缺键 → 拒。本轮实测的拒形：不是折进 `result.error`，而是直接服务层
    // `Err(ApplicationError { category: Validation, code: INVALID_ARGUMENT })`，
    // path 指认 `/idempotency_key`、消息带契约申报的 `REQUEST_KEY` 与 §9.1 依据。
    let text = match service.execute(
        &ctx,
        "requirement.source.import",
        "1.0.0",
        input.clone(),
        None,
    ) {
        Err(err) => {
            assert!(
                err.to_string().contains("§9.1"),
                "Display 必须带上 §9.1 依据：{err}"
            );
            format!("{err:?}")
        }
        Ok(res) => panic!("RequestKey 能力缺键必须被拒，实际放行：{:?}", res.status),
    };
    assert!(
        text.contains("/idempotency_key") && text.contains("REQUEST_KEY"),
        "拒因必须点明缺的是哪个字段、按哪条策略：{text}"
    );
    assert!(
        !text.contains("§8.2"),
        "缺键拒不得与委托缺口混为一谈：{text}"
    );

    // ② 同能力补上稳定键 → 通过，首调不判复用。
    let first = service
        .execute(
            &ctx,
            "requirement.source.import",
            "1.0.0",
            input.clone(),
            Some("tool-surface-idem-1".to_string()),
        )
        .expect("带键调用不应失败");
    assert!(first.error.is_none(), "带键应成功：{:?}", first.error);
    assert!(first.output.is_some(), "首调应产出输出");
    assert!(!first.reused, "首次调用不是复用");

    // ③ 同键 + 同载荷重放 → Reuse：指认同一执行身份、不重跑 handler。
    let replay = service
        .execute(
            &ctx,
            "requirement.source.import",
            "1.0.0",
            input,
            Some("tool-surface-idem-1".to_string()),
        )
        .expect("重放调用不应失败");
    assert!(replay.reused, "同键同载荷必须走幂等复用，否则副作用会重复");
    assert_eq!(
        replay.execution_id, first.execution_id,
        "复用必须指认既有执行而非新建"
    );
    assert_eq!(
        replay.output_digest, first.output_digest,
        "复用靠既有输出摘要指认产物"
    );

    // ④ 对照：`IdempotencyPolicy::None` 工具不传键照样通过（拒的是键策略，不是整条链路）。
    let free = call(
        &inst,
        agent,
        "model.adapter.catalogue",
        "1.0.0",
        serde_json::json!({}),
        None,
    )
    .expect("Policy::None 不传键应通过");
    assert!(free["adapterCount"].as_u64().unwrap_or(0) >= 3);

    let _ = std::fs::remove_dir_all(&dir);
}

// ─────────────────────────────────────────────────────────────────────────────
// 桶 2：链式先决（source.import → … → baseline.freeze → 后续工具）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn bucket2_chained_requirement_tools() {
    let (inst, agent, dir) = setup("b2-chain");

    // 1. import
    let imp = call(
        &inst,
        agent,
        "requirement.source.import",
        "1.0.0",
        serde_json::json!({"sourceKind": "PLAIN_TEXT", "text": "系统应支持用户登录"}),
        Some("b2-import-1"),
    )
    .expect("import 应成功");
    let source_id = imp["sourceModelId"].as_str().unwrap().to_string();
    assert!(!source_id.is_empty());

    // 2. extract（携带 import 产出的上游资产 id，才能落 extractionModelId）
    let source_revision = imp["sourceRevisionId"].as_str().unwrap_or("").to_string();
    let items = imp["items"].clone();
    let ext = call(
        &inst,
        agent,
        "requirement.structure.extract",
        "1.0.0",
        serde_json::json!({
            "items": items,
            "sourceModelId": source_id,
            "sourceRevisionId": source_revision
        }),
        Some("b2-extract-1"),
    )
    .expect("extract 应成功");
    assert!(
        ext["drafts"].is_array(),
        "extract 应产出 drafts 数组：{ext}"
    );
    let extraction_model = ext["extractionModelId"].as_str().unwrap_or("").to_string();
    let extraction_revision = ext["extractionRevisionId"]
        .as_str()
        .unwrap_or("")
        .to_string();

    // 3. create（领域构造器产出的 12 段合规 spec）
    // 故意带模糊词“尽快”：后续 detect 必须至少产出一条 Ambiguity finding，
    // 否则 finding.record / clarification 链形同未跑（No Silent Completion）。
    let create_body = spec_fixture("登录功能", "系统应尽快支持用户名/密码登录");
    let req_id = create_body["identity"]["requirementId"]
        .as_str()
        .unwrap()
        .to_string();
    let cr = call(
        &inst,
        agent,
        "requirement.model.create",
        "1.0.0",
        create_body.clone(),
        Some("b2-create-1"),
    )
    .expect("create 应成功");
    let model_id = cr["modelId"].as_str().unwrap().to_string();
    let rev1 = cr["revisionId"].as_str().unwrap().to_string();
    assert_eq!(
        cr["spec"]["identity"]["requirementId"].as_str(),
        Some(req_id.as_str()),
        "创建回产 spec 的 requirementId 应与入参一致：{cr}"
    );

    // 4. model.read（回传 create 的 spec 作恒等投影，带 modelId/revisionId）
    let rd = call(
        &inst,
        agent,
        "requirement.model.read",
        "1.0.0",
        serde_json::json!({
            "modelId": model_id,
            "revisionId": rev1,
            "spec": create_body
        }),
        None,
    )
    .expect("model.read 应成功");
    assert_eq!(
        rd["modelId"].as_str(),
        Some(model_id.as_str()),
        "read 应原样回投 modelId：{rd}"
    );
    assert_eq!(rd["revisionId"].as_str(), Some(rev1.as_str()));
    assert!(rd["spec"].is_object());

    // 5. element.add（ACCEPTANCE 段，携带当前 spec）
    let ea = call(
        &inst,
        agent,
        "requirement.element.add",
        "1.0.0",
        serde_json::json!({
            "kind": "ACCEPTANCE",
            "spec": create_body,
            "payload": {
                "id": "ac-2",
                "statement": "重复登录应幂等",
                "verificationMethod": "TEST",
                "expectedResult": "连续两次登录返回同一会话",
                "priority": "MAJOR",
                "status": "NOT_EVALUATED"
            }
        }),
        Some("b2-ea-1"),
    )
    .expect("element.add 应成功");
    assert!(
        ea["spec"]["acceptanceCriteria"]
            .as_array()
            .is_some_and(|list| list.len() >= 2),
        "element.add 后 spec 应至少两条验收准则：{ea}"
    );
    assert!(
        ea["spec"]["acceptanceCriteria"]
            .as_array()
            .unwrap()
            .iter()
            .any(|ac| ac["id"].as_str() == Some("ac-2")),
        "新增的 ac-2 必须出现在回产 spec 中：{ea}"
    );

    // 6. element.update（按 elementId 打 patch）
    let eu = call(
        &inst,
        agent,
        "requirement.element.update",
        "1.0.0",
        serde_json::json!({
            "kind": "ACCEPTANCE",
            "elementId": "ac-1",
            "spec": create_body,
            "patch": {
                "id": "ac-1",
                "statement": "登录响应可观察（更新）",
                "verificationMethod": "TEST",
                "expectedResult": "P95 ≤ 300ms",
                "priority": "CRITICAL",
                "status": "PASSED"
            }
        }),
        Some("b2-eu-1"),
    )
    .expect("element.update 应成功");
    assert!(eu["spec"].is_object(), "element.update 应回产 spec：{eu}");
    assert!(
        eu["spec"]["acceptanceCriteria"]
            .as_array()
            .unwrap()
            .iter()
            .any(|ac| ac["status"].as_str() == Some("PASSED")),
        "patch 后的 ac-1 状态应变为 PASSED：{eu}"
    );

    // 7. analysis.detect → findings（供 finding.record / clarification 链复用）
    let det = call(
        &inst,
        agent,
        "requirement.analysis.detect",
        "1.0.0",
        serde_json::json!({"specs": [create_body]}),
        Some("b2-detect-1"),
    )
    .expect("detect 应成功");
    let findings = det["findings"].clone();
    assert!(findings.is_array(), "detect 应产出 findings 数组：{det}");

    // 8. finding.record（挂在 extract 产出的解析资产上）
    assert!(
        !extraction_model.is_empty() && !extraction_revision.is_empty(),
        "携带 sourceModelId/RevisionId 的 extract 应落库并回产 extraction 资产 id：{ext}"
    );
    let fr = call(
        &inst,
        agent,
        "requirement.finding.record",
        "1.0.0",
        serde_json::json!({
            "findings": findings,
            "extractionModelId": extraction_model,
            "extractionRevisionId": extraction_revision
        }),
        Some("b2-fr-1"),
    )
    .expect("finding.record 应成功");
    assert!(
        !fr["findingModelId"].as_str().unwrap_or("").is_empty(),
        "finding.record 应产出 findingModelId：{fr}"
    );

    // 9~10. clarification.open → clarification.resolve
    let first = findings
        .as_array()
        .and_then(|a| a.first().cloned())
        .unwrap_or_else(|| panic!("detect 应对该 spec 至少产出一条 finding"));
    let open = call(
        &inst,
        agent,
        "requirement.clarification.open",
        "1.0.0",
        serde_json::json!({"finding": first, "question": "请明确登录失败的口径"}),
        Some("b2-cl-open"),
    )
    .expect("clarification.open 应成功");
    let item = open["item"].clone();
    assert!(item.is_object(), "open 应产出 item：{open}");

    let resolved = call(
        &inst,
        agent,
        "requirement.clarification.resolve",
        "1.0.0",
        serde_json::json!({
            "item": item,
            "decision": {
                "option": "ACCEPT_SUGGESTION",
                "rationale": "采纳系统建议：补充失败码枚举",
                "decidedBy": agent.to_text(),
                "decidedAt": modlattice_kernel::Timestamp::now_utc().to_canonical_text(),
                "evidenceRefs": ["test-doc#L1"]
            },
            "close": true
        }),
        Some("b2-cl-resolve"),
    )
    .expect("clarification.resolve 应成功");
    assert_eq!(
        resolved["status"].as_str(),
        Some("CLOSED"),
        "close=true 应进入终止态：{resolved}"
    );
    assert!(
        !resolved["decisionModelId"]
            .as_str()
            .unwrap_or("")
            .is_empty(),
        "已落地决策应生成可追溯确认记资产：{resolved}"
    );

    // 11. model.map（从 spec 集合派生 Domain Model 骨架）
    let map = call(
        &inst,
        agent,
        "requirement.model.map",
        "1.0.0",
        serde_json::json!({"specs": [create_body], "mode": "single"}),
        Some("b2-map-1"),
    )
    .expect("model.map 应成功");
    assert!(
        map["skeleton"].is_object(),
        "model.map 应产出 skeleton：{map}"
    );
    assert!(map["associations"].is_array());

    let _ = std::fs::remove_dir_all(&dir);
    // 链式产出留痕（rev1 供阅读）
    let _ = rev1;
}

#[test]
fn bucket2_chained_model_tools() {
    let (inst, agent, dir) = setup("b2-model-chain");

    // 前置链：import → extract → create → detect → update(CONFIRMED) → freeze
    let imp = call(
        &inst,
        agent,
        "requirement.source.import",
        "1.0.0",
        serde_json::json!({"sourceKind": "PLAIN_TEXT", "text": "测试基线链路"}),
        Some("b2mc-import"),
    )
    .expect("import 应成功");

    let items = imp["items"].clone();
    let _ext = call(
        &inst,
        agent,
        "requirement.structure.extract",
        "1.0.0",
        serde_json::json!({
            "items": items,
            "sourceModelId": imp["sourceModelId"],
            "sourceRevisionId": imp["sourceRevisionId"]
        }),
        Some("b2mc-extract"),
    )
    .expect("extract 应成功");

    let create_body = spec_fixture("基线测试", "系统应支持基线冻结");
    let req_id = create_body["identity"]["requirementId"]
        .as_str()
        .unwrap()
        .to_string();
    let cr = call(
        &inst,
        agent,
        "requirement.model.create",
        "1.0.0",
        create_body.clone(),
        Some("b2mc-create"),
    )
    .expect("create 应成功");
    let model_id = cr["modelId"].as_str().unwrap().to_string();
    let rev1 = cr["revisionId"].as_str().unwrap().to_string();

    // detect
    let _det = call(
        &inst,
        agent,
        "requirement.analysis.detect",
        "1.0.0",
        serde_json::json!({"specs": [create_body]}),
        Some("b2mc-detect"),
    );

    // update → CONFIRMED
    let mut confirmed_body = create_body.clone();
    confirmed_body["identity"]["status"] = serde_json::json!("CONFIRMED");
    let upd = call(
        &inst,
        agent,
        "requirement.model.update",
        "1.0.0",
        serde_json::json!({
            "modelId": model_id,
            "expectedRevision": rev1,
            "currentRevision": rev1,
            "spec": confirmed_body
        }),
        Some("b2mc-update"),
    )
    .expect("update 应成功");
    let rev2 = upd["revisionId"]
        .as_str()
        .unwrap_or(rev1.as_str())
        .to_string();

    // freeze
    let frz = call(
        &inst,
        agent,
        "requirement.baseline.freeze",
        "1.0.0",
        serde_json::json!({
            "name": "surface-baseline",
            "confirmingPrincipal": req_id,
            "members": [{"requirementId": req_id, "modelId": model_id, "revisionId": rev2, "entryKind": "REQUIREMENT"}]
        }),
        Some("b2mc-freeze"),
    )
    .expect("freeze 应成功");
    let baseline_id = frz["baselineModelId"].as_str().unwrap_or("").to_string();
    assert!(!baseline_id.is_empty(), "应产出 baselineModelId：{frz}");

    // model.baseline.create（领域层基线，复用已确认 Revision）
    let mbc = call(
        &inst,
        agent,
        "model.baseline.create",
        "1.0.0",
        serde_json::json!({
            "name": "domain-baseline",
            "members": [{"modelId": model_id, "revisionId": rev2}]
        }),
        Some("b2mc-mpc"),
    )
    .expect("model.baseline.create 应成功");
    assert!(
        !mbc["baselineId"].as_str().unwrap_or("").is_empty(),
        "model.baseline.create 应产出 baselineId：{mbc}"
    );

    // element.derive（RENAME：契约 enum 仅 RENAME/WRAP/PROJECT）
    let ed = call(
        &inst,
        agent,
        "model.element.derive",
        "1.0.0",
        serde_json::json!({
            "sourceElement": {"id": "elem-1", "kind": "ENTITY", "name": "User"},
            "derivationKind": "RENAME",
            "params": {"from": "name", "to": "title"}
        }),
        Some("b2mc-derive"),
    )
    .expect("model.element.derive 应成功");
    assert_eq!(
        ed["derivedElement"]["title"].as_str(),
        Some("User"),
        "RENAME 后 name 应变为 title：{ed}"
    );
    assert!(
        ed["derivedElement"]["name"].is_null(),
        "RENAME 必须移除原键：{ed}"
    );

    // mapping.apply（源骨架 + 一条 RENAME 规则）
    let mp = call(
        &inst,
        agent,
        "model.mapping.apply",
        "1.0.0",
        serde_json::json!({
            "sourceSkeleton": {"objects": [{"name": "Order", "amount": "Decimal"}]},
            "mappingRules": [{"kind": "RENAME", "field": "objects", "from": "name", "to": "title"}],
            "mappingDefinition": {"kind": "BIDIRECTIONAL", "direction": "FORWARD"}
        }),
        Some("b2mc-apply"),
    )
    .expect("model.mapping.apply 应成功");
    assert!(
        mp["appliedCount"].as_i64().unwrap_or(0) >= 1,
        "至少一条规则应生效：{mp}"
    );
    assert_eq!(
        mp["targetSkeleton"]["objects"][0]["title"].as_str(),
        Some("Order"),
        "目标骨架应体现重命名结果：{mp}"
    );

    // mapping.adjudicate（对一条冲突登记裁决，确定性摘要可复现）
    let adj = call(
        &inst,
        agent,
        "model.mapping.adjudicate",
        "1.0.0",
        serde_json::json!({
            "conflict": {"conflictKind": "TARGET_COLLISION", "involvedElements": ["elem-1"]},
            "adjudication": {
                "option": "ACCEPT_SOURCE",
                "rationale": "源侧命名符合 MLT-07-04",
                "decidedBy": agent.to_text(),
                "decidedAt": modlattice_kernel::Timestamp::now_utc().to_canonical_text(),
                "evidenceRefs": ["test-doc#L1"]
            }
        }),
        Some("b2mc-adjudicate"),
    )
    .expect("model.mapping.adjudicate 应成功");
    let digest = adj["decisionDigest"].as_str().unwrap_or("").to_string();
    assert!(digest.len() > 8, "应产出确定性 decisionDigest：{adj}");

    // fsir.build（计划桶 3 条目：链式 Revision 已可用，故上调为实跑覆盖）
    let fsir = call(
        &inst,
        agent,
        "model.fsir.build",
        "1.0.0",
        serde_json::json!({
            "modelId": model_id,
            "revisionId": rev2,
            "elements": [{"elementId": "elem-1", "typeKey": "Entity", "properties": {"name": "User"}}]
        }),
        Some("b2mc-fsir"),
    )
    .expect("model.fsir.build 应成功");
    assert!(
        !fsir["fsirDigest"].as_str().unwrap_or("").is_empty(),
        "应产出 fsirDigest：{fsir}"
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = (baseline_id, digest);
}

#[test]
fn bucket2_prototype_register_then_discover() {
    // 链式：register（R1/AssetMutation）落 Registry 后，discover（R0/ReadOnly）必须能看得到。
    let (inst, agent, dir) = setup("b2-prototype");
    let now = modlattice_kernel::Timestamp::now_utc();
    let mut definition = modlattice_prototype::PrototypeDefinition::create(
        modlattice_kernel::PrototypeId::generate(),
        modlattice_prototype::identity::definition::PrototypeName::new("com.example.surface-proto")
            .expect("名称合法"),
        "工具面验证注册体",
        modlattice_prototype::category::PrototypeCategory::Application,
        now,
    );
    // discover 会丢弃无版本的候选（“不猜版本”）：要命中必须带 latest_version。
    definition.set_latest_version(
        modlattice_prototype::PrototypeVersion::parse("1.0.0").expect("版本合法"),
        now,
    );
    let expected_id = definition.prototype_id().to_text();

    let reg = call(
        &inst,
        agent,
        "prototype.register",
        "1.0.0",
        serde_json::json!({
            "definition": serde_json::to_value(&definition).expect("definition 可序列化")
        }),
        Some("b2-proto-register"),
    )
    .expect("prototype.register 应成功");
    assert_eq!(
        reg["prototypeId"].as_str(),
        Some(expected_id.as_str()),
        "注册应回显同一 prototypeId：{reg}"
    );

    let found = call(
        &inst,
        agent,
        "prototype.discover",
        "1.0.0",
        serde_json::json!({}),
        None,
    )
    .expect("prototype.discover 应成功");
    assert!(
        found["candidates"]
            .as_array()
            .unwrap_or(&Vec::new())
            .iter()
            .any(|c| c["prototypeId"].as_str() == Some(expected_id.as_str())
                || c["id"].as_str() == Some(expected_id.as_str())),
        "discover 应回见刚注册的 prototype：{found}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

// ─────────────────────────────────────────────────────────────────────────────
// 桶 3：外部依赖/暂不可验——仅验注册与通道贯通
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn bucket3_execution_accept_inert() {
    // 特征化：execution.accept 不经 §8.2（走 DispatcherAdmission，非 CapabilityExecutionService）。
    // 当前行为：直接受理 → ACCEPTED 回执。落库语义取证与看守见 `mcp_admission_inert.rs`
    // （RISK-LEDGER R-17）。
    // wire 名在 tool_surface_matches_runtime_catalogues_and_is_fully_touched 中钉住：
    // "execution.accept" / "execution.status" / "execution.cancel"。
    let (inst, _agent, dir) = setup("b3-exec-accept");
    let admission = inst.admission();
    let command = modlattice_adapter_common::execution_bridge::AdmissionCommand {
        capability_id: "generation.run".to_string(),
        capability_version: "1.0.0".to_string(),
        tenant: "local".to_string(),
        actor_id: modlattice_kernel::EntityId::now_v7().to_text(),
        workspace_id: WorkspaceId::generate().to_text(),
        correlation_id: CorrelationId::generate().to_text(),
        idempotency_key: Some("b3-accept-1".to_string()),
        input: serde_json::json!({"n": 1}),
    };
    let receipt = admission
        .accept(&command)
        .expect("accept 应返回回执（无 §8.2 门控）");
    assert_eq!(receipt.status, "ACCEPTED");
    assert!(!receipt.execution_id.is_empty());

    // status 回读
    let tenant = modlattice_kernel::TenantId::parse("local").unwrap();
    let status = admission
        .status(&tenant, &receipt.execution_id)
        .expect("status 应回读");
    assert_eq!(status.status, "ACCEPTED");

    // cancel
    let cancelled = admission
        .cancel(&tenant, &receipt.execution_id)
        .expect("cancel 应成功");
    assert!(
        cancelled.status == "REJECTED" || cancelled.status == "CANCELLED",
        "cancel 后应为终止态：{}",
        cancelled.status
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bucket3_model_verify_formal_blocked_without_engine() {
    // z3 引擎缺失时，handler 应诚实返回 NOT_EXECUTED（非 panic/非 §8.2）。
    let (inst, agent, dir) = setup("b3-verify");
    let result = call(
        &inst,
        agent,
        "model.verify.formal",
        "1.0.0",
        serde_json::json!({
            "modelId": modlattice_kernel::EntityId::now_v7().to_text(),
            "revisionId": modlattice_kernel::EntityId::now_v7().to_text(),
            "obligations": [{
                "obligationId": "obl-1",
                "querySemantics": "SAFETY",
                "smt2Body": "(check-sat)"
            }]
        }),
        Some("b3-verify-1"),
    );
    // 缺 z3 环境时返回错误是预期的，只要不报 §8.2 就证明通道贯通。
    if let Err(ref e) = result {
        assert!(!e.contains("§8.2"), "verify.formal 不应报 §8.2：{e}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
