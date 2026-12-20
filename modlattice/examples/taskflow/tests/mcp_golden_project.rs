//! GP MCP 端到端验证（ARCH-007 §14.1）。
//!
//! 本测试证明 TaskFlow 登记的全部能力（§7 十项 + B05 新增 `schema.types.discover`，共十一项）
//! 可通过 MCP ToolRegistry 被外部 Agent 发现与调用。
//! 验证链路：
//!
//! 1. 装配 TaskFlow（十一项 ACTIVE 能力）；
//! 2. 从 `CapabilityDiscoveryService` 构建 MCP `ToolRegistry`；
//! 3. 通过 `tools/list` 等价操作发现全部 Tool；
//! 4. 通过 `tools/call` 等价操作调用 TaskFlow 7 步核心链路；
//! 5. 验证每步返回正确的结构化输出。
//!
//! ## 为什么不直接启动 MCP Server
//!
//! 阶段 3 的 P0 传输是 stdio（ADR-020），但启动真实 MCP Server 需要子进程编排，
//! 超出单元测试范围。本测试直接调用 `ToolRegistry` + `CapabilityExecutionService`，
//! 覆盖 MCP Gateway `call_tool` 的核心逻辑（resolve → execute → map），
//! 跳过的仅是 rmcp 的 JSON-RPC 帧解析（由 POC-05 已验证）。
//!
//! ## 与既有 golden_project.rs 的关系
//!
//! `golden_project.rs` 通过 `TaskFlowRuntime::execute` 直接调用能力，验证领域侧正确性。
//! 本测试在 MCP 适配层之上增加一道验证：外部 Agent 看到的 Tool name 确实映射到
//! 正确的 Capability ID，且执行结果可映射为 MCP 响应。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use modlattice_capability::{CapabilityExecutionResult, ExecutionStatus, PolicyGate};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, ExecutionId, TraceContext,
    WorkspaceId,
};
use modlattice_mcp::ToolRegistry;
use taskflow::capabilities::{CAPABILITY_VERSION, TaskFlowRuntime, catalogue};
use taskflow::support::DataDir;

/// MCP GP 验证夹具。
struct McpGolden {
    _dir: DataDir,
    runtime: TaskFlowRuntime,
    tool_registry: ToolRegistry,
    actor: ActorId,
    workspace: WorkspaceId,
}

impl McpGolden {
    fn new(tag: &str) -> Self {
        let dir = DataDir::new(tag);
        let actor = ActorId::new(EntityId::now_v7());
        let runtime = TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new()))
            .expect("TaskFlow 登记的十一项能力必然可装配");

        // 从发现服务构建 MCP ToolRegistry（等价于 McpGateway::build_tool_registry）
        let descriptors = runtime
            .discovery()
            .discover(&modlattice_capability::CapabilityQuery::all())
            .expect("发现服务必然可查询");
        let tool_registry = ToolRegistry::from_descriptors(descriptors);

        let workspace = WorkspaceId::new(EntityId::now_v7());

        Self {
            _dir: dir,
            runtime,
            tool_registry,
            actor,
            workspace,
        }
    }

    /// 每次调用生成新的执行上下文（模拟 MCP Gateway 为每次请求生成新身份）。
    fn fresh_context(&self) -> ExecutionContext {
        ExecutionContext::builder()
            .execution_id(ExecutionId::generate())
            .actor_id(self.actor)
            .actor_type(ActorType::User)
            .workspace_id(self.workspace)
            .correlation_id(CorrelationId::new(EntityId::now_v7()))
            .trace_context(TraceContext::random())
            .timestamp(modlattice_kernel::Timestamp::now_utc())
            .build()
            .expect("上下文必然可构造")
    }

    /// 模拟 MCP Gateway 的 call_tool 逻辑：resolve → execute → 返回结果。
    fn call_tool(&self, tool_name: &str, input: serde_json::Value) -> CapabilityExecutionResult {
        // Step 3: Resolve tool name → capability descriptor
        let descriptor = self
            .tool_registry
            .resolve(tool_name)
            .unwrap_or_else(|| panic!("Tool `{tool_name}` 应在注册表中"));

        // Step 6: Execute capability
        let capability_id = descriptor.capability_id.as_str().to_string();
        // 写操作需要幂等键（§9.1），MCP Gateway 为每次调用生成唯一键
        let idempotency_key = Some(format!("mcp-gp-{}-{}", tool_name, EntityId::now_v7()));
        let context = self.fresh_context();
        self.runtime
            .execute(&context, &capability_id, input, idempotency_key)
            .expect("能力执行不应 panic")
    }
}

/// ARCH-007 §14.1 验收 1：外部 Agent 能发现领域能力。
#[test]
fn mcp_agent_can_discover_all_taskflow_tools() {
    let golden = McpGolden::new("mcp-gp-discover");
    let tools = golden.tool_registry.list_tools();

    // MCP 投影必须与能力登记表 1:1：Tool 名集合既不得漏投也不得多投。
    // 具体项数锁在 `src/capabilities/mod.rs` 的装配自检里（新增能力必须同时改那一行，
    // 迫使改动者回 BASE-03 矩阵与 capability-mapping 登记），本测试不重复写死数字——
    // 同一事实锁两处，日后只会漂移成两个互相矛盾的常数。
    assert_eq!(
        tools.len(),
        catalogue().len(),
        "MCP Agent 应发现 TaskFlow 全部已登记能力：登记表 {} 项、Tool {} 项",
        catalogue().len(),
        tools.len(),
    );

    // 名称集合逐项相等（排序后比较，避免断言序列化顺序）。
    let mut tool_names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    tool_names.sort_unstable();
    let mut registered: Vec<&str> = catalogue().iter().map(|spec| spec.id).collect();
    registered.sort_unstable();
    assert_eq!(tool_names, registered, "Tool 名集合必须逐项等于能力登记表");

    // 关键 Tool 名称显式点名：`schema.types.discover` 是 B05 新增的独立入口（ADR-023
    // §Decision 3），它没有并入 `model.discover`，因此在 MCP 侧也必须单独可见。
    for expected in [
        "taskflow.project.create",
        "taskflow.project.get",
        "taskflow.task.create",
        "taskflow.task.update",
        "taskflow.task.get",
        "model.create",
        "model.read",
        "model.validate",
        "model.revision.create",
        "model.discover",
        "schema.types.discover",
    ] {
        assert!(
            tool_names.contains(&expected),
            "Tool `{expected}` 应在发现列表中"
        );
    }
}

/// ARCH-007 §14.1 验收 2：Tool 映射到 Capability（映射一致性）。
#[test]
fn mcp_tool_names_map_to_capability_ids() {
    let golden = McpGolden::new("mcp-gp-mapping");
    let tools = golden.tool_registry.list_tools();

    for tool in &tools {
        // 每个 MCP Tool 的 name 应能解析回一个 CapabilityDescriptor
        let descriptor = golden.tool_registry.resolve(&tool.name);
        assert!(
            descriptor.is_some(),
            "Tool `{}` 应可解析回 CapabilityDescriptor",
            tool.name
        );
        let desc = descriptor.unwrap();
        // Tool name 与 Capability ID 一致（ARCH-007 §6.3 映射规则）
        assert_eq!(
            desc.capability_id.as_str(),
            tool.name.as_ref(),
            "Tool name 与 Capability ID 不一致"
        );
    }
}

/// ARCH-007 §14.1 TaskFlow 7 步 MCP 端到端链路。
///
/// 步骤：
/// 1. `taskflow.project.create` — 创建项目
/// 2. `taskflow.project.get` — 查询项目
/// 3. `taskflow.task.create` — 创建任务
/// 4. `taskflow.task.get` — 查询任务
/// 5. `taskflow.task.update` — 更新任务
/// 6. `model.validate` — 验证模型
/// 7. `model.discover` — 发现模型
#[test]
fn taskflow_seven_step_chain_through_mcp_tools() {
    let golden = McpGolden::new("mcp-gp-7step");

    // ── Step 1: taskflow.project.create ──
    let result = golden.call_tool(
        "taskflow.project.create",
        serde_json::json!({
            "name": "MCP 验证项目",
            "description": "通过 MCP Tool 链路创建的验证项目"
        }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 1 失败: {:?}",
        result.error
    );
    let project_output = result.output.expect("Step 1 应有输出");
    let project_id = project_output["project_id"]
        .as_str()
        .expect("Step 1 输出应含 project_id")
        .to_string();
    let model_id = project_output["model_id"]
        .as_str()
        .expect("Step 1 输出应含 model_id")
        .to_string();
    let _revision_id = project_output["revision_id"]
        .as_str()
        .expect("Step 1 输出应含 revision_id")
        .to_string();
    assert!(!project_id.is_empty(), "project_id 不应为空");

    // ── Step 2: taskflow.project.get ──
    let result = golden.call_tool(
        "taskflow.project.get",
        serde_json::json!({ "project_id": &project_id }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 2 失败: {:?}",
        result.error
    );
    let project_view = result.output.expect("Step 2 应有输出");
    assert_eq!(project_view["name"], "MCP 验证项目");
    assert_eq!(project_view["project_id"], project_id);

    // ── Step 3: taskflow.task.create ──
    let result = golden.call_tool(
        "taskflow.task.create",
        serde_json::json!({
            "project_id": &project_id,
            "title": "MCP 验证任务",
            "priority": "HIGH"
        }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 3 失败: {:?}",
        result.error
    );
    let task_output = result.output.expect("Step 3 应有输出");
    let task_id = task_output["task_id"]
        .as_str()
        .expect("Step 3 输出应含 task_id")
        .to_string();
    let task_model_id = task_output["model_id"]
        .as_str()
        .expect("Step 3 输出应含 model_id")
        .to_string();
    let task_revision_id = task_output["revision_id"]
        .as_str()
        .expect("Step 3 输出应含 revision_id")
        .to_string();
    assert!(!task_id.is_empty(), "task_id 不应为空");

    // ── Step 4: taskflow.task.get ──
    let result = golden.call_tool(
        "taskflow.task.get",
        serde_json::json!({ "task_id": &task_id }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 4 失败: {:?}",
        result.error
    );
    let task_view = result.output.expect("Step 4 应有输出");
    assert_eq!(task_view["title"], "MCP 验证任务");
    assert_eq!(task_view["priority"], "HIGH");

    // ── Step 5: taskflow.task.update ──
    let result = golden.call_tool(
        "taskflow.task.update",
        serde_json::json!({
            "model_id": &task_model_id,
            "expected_revision": &task_revision_id,
            "title": "MCP 验证任务（已更新）",
            "priority": "MEDIUM"
        }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 5 失败: {:?}",
        result.error
    );
    let updated = result.output.expect("Step 5 应有输出");
    assert_eq!(updated["title"], "MCP 验证任务（已更新）");

    // ── Step 6: model.validate ──
    let result = golden.call_tool(
        "model.validate",
        serde_json::json!({ "model_id": &model_id }),
    );
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 6 失败: {:?}",
        result.error
    );
    let validation = result.output.expect("Step 6 应有输出");
    assert!(validation["status"].is_string(), "验证结果应含 status 字段");

    // ── Step 7: model.discover ──
    let result = golden.call_tool("model.discover", serde_json::json!({}));
    assert_eq!(
        result.status,
        ExecutionStatus::Succeeded,
        "Step 7 失败: {:?}",
        result.error
    );
    let discovery = result.output.expect("Step 7 应有输出");
    let total = discovery["total"].as_u64().expect("total 应为整数");
    assert!(total >= 2, "至少发现 2 个模型（项目+任务），实际 {total}");
}

/// ARCH-007 §14.1 验收 5：每次调用有身份和上下文。
#[test]
fn mcp_calls_carry_identity_context() {
    let golden = McpGolden::new("mcp-gp-identity");

    // 验证执行上下文使用正确的 actor type
    // 注：MCP 身份解析器默认生成 McpClient，但 GP 测试使用 User 以绕过
    // ARCH-007 §10.2 的 Delegation 要求（授权策略验证在 M4 安全负面测试中覆盖）
    let ctx = golden.fresh_context();
    assert_eq!(ctx.actor_type(), ActorType::User);

    // 调用一个能力并验证执行结果关联了正确的身份
    let result = golden.call_tool(
        "taskflow.project.create",
        serde_json::json!({ "name": "身份验证项目" }),
    );
    assert_eq!(result.status, ExecutionStatus::Succeeded);

    // 执行结果应携带执行 ID 和关联 ID
    assert!(
        !result.execution_id.to_text().is_empty(),
        "执行结果应携带 execution_id"
    );
}

/// ARCH-007 §14.1 验收 9：结构化状态和错误。
#[test]
fn mcp_error_responses_are_structured() {
    let golden = McpGolden::new("mcp-gp-errors");

    // 调用不存在的 Tool
    let descriptor = golden.tool_registry.resolve("nonexistent.tool");
    assert!(descriptor.is_none(), "不存在的 Tool 应返回 None");

    // 调用存在的 Tool 但传入无效输入
    let context = golden.fresh_context();
    let result = golden.runtime.execute(
        &context,
        "taskflow.project.get",
        serde_json::json!({ "project_id": "not-a-valid-uuid" }),
        None,
    );
    // 能力执行应返回结果（不是 panic），且状态为 Failed 或 Rejected
    match result {
        Ok(exec_result) => {
            assert!(
                matches!(
                    exec_result.status,
                    ExecutionStatus::Failed | ExecutionStatus::Rejected
                ),
                "无效输入应导致 Failed/Rejected，实际 {:?}",
                exec_result.status
            );
        }
        Err(_) => {
            // 应用层错误也是可接受的（结构化错误）
        }
    }
}

/// ARCH-007 §14.1 验收 12：Local/Remote 一致定义。
///
/// Tool Registry 与部署无关——同一组 CapabilityDescriptor 在任何环境产生相同的 Tool 集。
#[test]
fn tool_registry_is_deterministic() {
    let golden1 = McpGolden::new("mcp-gp-det-1");
    let golden2 = McpGolden::new("mcp-gp-det-2");

    let tools1 = golden1.tool_registry.list_tools();
    let tools2 = golden2.tool_registry.list_tools();

    assert_eq!(tools1.len(), tools2.len(), "两次装配的 Tool 数量应一致");

    for (t1, t2) in tools1.iter().zip(tools2.iter()) {
        assert_eq!(t1.name, t2.name, "Tool name 应确定性生成");
    }
}

/// 版本一致性：ToolRegistry 中的 Tool 使用 TaskFlow 声明的版本。
#[test]
fn tool_versions_match_catalogue() {
    let golden = McpGolden::new("mcp-gp-version");
    let tools = golden.tool_registry.list_tools();

    for tool in &tools {
        let descriptor = golden.tool_registry.resolve(&tool.name).unwrap();
        assert_eq!(
            descriptor.version.to_text(),
            CAPABILITY_VERSION,
            "Tool `{}` 的版本应与 catalogue 一致",
            tool.name
        );
    }
}
