//! Golden Project 测试（MLT-IMPL-08 §11.3 的 GP-01~GP-10 逐条断言）。
//!
//! ## 为什么这些用例一律走能力入口
//!
//! ADR-005 把「应用服务是唯一能力入口」定为架构纪律，而 §11.3 要验的是**端到端**
//! 行为。若本文件直接调 `TaskFlowServices::create_project`，验到的就只是应用层的
//! 单元行为，§8.1 主链里的 Schema Resolution / Capability Execution / Evidence
//! Recording 三段全部被绕过。因此每个用例的唯一入口是
//! [`TaskFlowRuntime::execute`]，断言对象是它返回的 `CapabilityExecutionResult`
//! 与**从库里回读**的事实（`executions` / `execution_evidence` 两张表）。
//!
//! ## 断言的取材位置
//!
//! 「成功」不是只看 `status == SUCCEEDED`：一条执行记录可能状态正确但证据缺失，
//! 也可能输出漂亮但库里没有第二次事实。所以正向用例一律补一次按表回读，
//! 负向用例一律补一次「副作用没有发生」的反证（GP-05 与 GP-10 尤其依赖它）。
//!
//! ## 与 §11.4 的关系
//!
//! 本文件只覆盖阶段 1 的最小闭环。MLT-BASE-04 完整 TaskFlow 里的任务删除、列表
//! 筛选、需求到工程生成不在其中，逐条差额记录在
//! `docs/implementation/GOLDEN-PROJECT-REPORT.md`，不在这里假装已具备。

// 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径（仓内既有惯例）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use modlattice_capability::{CapabilityExecutionResult, ExecutionStatus, PolicyGate};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, ExecutionId, ProjectId,
    WorkspaceId,
};
use modlattice_repository::{EvidenceRepository, ExecutionRecord, ExecutionRepository};
use serde_json::{Value, json};
use taskflow::application::{
    EVIDENCE_TYPE_CAPABILITY_EXECUTION, EVIDENCE_TYPE_MODEL_CREATION,
    EVIDENCE_TYPE_REPOSITORY_PERSISTENCE, EVIDENCE_TYPE_REVISION_CREATION,
    EVIDENCE_TYPE_SCHEMA_VALIDATION,
};
use taskflow::capabilities::TaskFlowRuntime;
use taskflow::support::{DataDir, invocation};

/// 一次 Golden 运行的夹具：独立数据目录 + 独立装配 + 独立身份三元组。
///
/// 每个 `#[test]` 各建一份，是因为阶段 1 的 SQLite 是**共享可变状态**：并行的
/// 测试若共用一个库文件，`model.discover` 的条目数与幂等键都会互相污染，断言
/// 就从「事实」退化成「时序巧合」。目录由 [`DataDir`] 在 Drop 时递归删除。
struct Golden {
    dir: DataDir,
    actor: ActorId,
    workspace: WorkspaceId,
    correlation: CorrelationId,
    runtime: TaskFlowRuntime,
    /// 本夹具里发生过的调度（能力名 + 执行身份），用于按表聚合核对 §9 / §10。
    calls: std::sync::Mutex<Vec<(String, ExecutionId)>>,
}

impl Golden {
    fn new(tag: &str) -> Self {
        let dir = DataDir::new(tag);
        let actor = ActorId::new(EntityId::now_v7());
        let runtime = TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new()))
            .expect("§7 的十项能力必然可装配并推进到 ACTIVE");
        Self {
            dir,
            actor,
            workspace: WorkspaceId::new(EntityId::now_v7()),
            correlation: CorrelationId::new(EntityId::now_v7()),
            runtime,
            calls: std::sync::Mutex::new(Vec::new()),
        }
    }

    /// 数据目录（§9 要的是真实 SQLite 文件，不是内存副本）。
    fn db_file(&self) -> std::path::PathBuf {
        self.dir.path().join("repo.db")
    }

    /// 普通用户视角的一次调用上下文。
    fn user(&self) -> ExecutionContext {
        invocation(
            self.actor,
            ActorType::User,
            self.workspace,
            self.correlation,
            None,
        )
    }

    /// 唯一的能力调度入口（IMPL-07 §6.2：身份只能来自上下文，不能来自请求体）。
    fn call(&self, capability: &str, input: Value, key: Option<&str>) -> CapabilityExecutionResult {
        let result = self
            .runtime
            .execute(&self.user(), capability, input, key.map(str::to_string))
            .expect("能力入口不应在终态之外再返回 Err（未知能力名除外）");
        self.calls
            .lock()
            .expect("调度日志的锁不应被污染")
            .push((capability.to_string(), result.execution_id));
        result
    }

    /// 断言成功并交出结构化输出。
    fn ok(&self, capability: &str, input: Value, key: Option<&str>) -> Value {
        let result = self.call(capability, input, key);
        assert_eq!(
            result.status,
            ExecutionStatus::Succeeded,
            "{capability} 期望 SUCCEEDED，实际 {}（错误 {:?}）",
            result.status.as_str(),
            result
                .error
                .as_ref()
                .map(modlattice_capability::CapabilityError::error_code)
        );
        result.output.clone().expect("SUCCEEDED 必然带输出")
    }

    /// 建一个 Project 并交出它的关键身份（多数用例的前置）。
    fn create_project(&self) -> (String, String, String) {
        let output = self.ok(
            "taskflow.project.create",
            json!({"name": "Golden Project", "description": "§11.3 夹具"}),
            Some("gp-project-create"),
        );
        (
            string(&output, "project_id"),
            string(&output, "model_id"),
            string(&output, "revision_id"),
        )
    }

    /// 建一个合法 Task 并交出它的资产身份与修订。
    fn create_task(&self, project_id: &str) -> Value {
        self.create_named_task(project_id, "收口 Golden Project", "gp-task-create")
    }

    /// 建指定标题的 Task。幂等键必须由调用方给出不同值，否则同键不同输入会撞
    /// GP-09b 的冲突路径而不是真的建出第二个资产。
    fn create_named_task(&self, project_id: &str, title: &str, key: &str) -> Value {
        self.ok(
            "taskflow.task.create",
            json!({"project_id": project_id, "title": title, "priority": "HIGH"}),
            Some(key),
        )
    }

    /// 按执行身份回读 Execution Record（§9「Execution Record 能够持久化」）。
    fn record(&self, execution_id: ExecutionId) -> ExecutionRecord {
        ExecutionRepository::get(&**self.runtime.store(), execution_id)
            .expect("executions 表应可查询")
            .unwrap_or_else(|| panic!("执行 {execution_id} 没有留下 Execution Record"))
    }

    /// 按执行身份回读证据条目（§10「Evidence 能够关联实际验证结果」）。
    fn evidence(&self, execution_id: ExecutionId) -> Vec<String> {
        EvidenceRepository::list_for_execution(&**self.runtime.store(), execution_id)
            .expect("execution_evidence 表应可查询")
            .into_iter()
            .map(|entry| entry.evidence_type)
            .collect()
    }

    /// 按类型列出模型资产的 status 文本（用于「有没有多出第二条副作用」的反证）。
    ///
    /// 幂等键随 `model_type` 变化：同一测试里对两种类型各查一次时共用一个键会撞
    /// 「同键不同输入 = 冲突」的纪律（GP-09b），那会把一次正常反证变成误报。
    fn discover_statuses(&self, model_type: &str) -> Vec<String> {
        let output = self.ok(
            "model.discover",
            json!({"model_type": model_type}),
            Some(&format!("gp-discover-{model_type}")),
        );
        output
            .get("items")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("status").and_then(Value::as_str))
                    .map(str::to_string)
                    .collect()
            })
            .expect("model.discover 的输出契约声明了 items 数组")
    }
}

/// 取输出的字符串字段（缺失即 panic 并打印整个输出，便于定位形态回归）。
fn string(json: &Value, key: &str) -> String {
    json.get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("输出 `{json}` 里没有字符串字段 `{key}`"))
        .to_string()
}

/// 取输出里嵌套的 ValidationResult（写路径把结论放在 `validation` 字段）。
fn validation_of(json: &Value) -> &Value {
    json.get("validation")
        .unwrap_or_else(|| panic!("输出 `{json}` 没有嵌套的 validation 结论"))
}

/// 四层验证是否整体 PASSED（§8.4 的判定口径，不看单层）。
fn is_passed(validation: &Value) -> bool {
    validation.get("status").and_then(Value::as_str) == Some("PASSED")
}

// ────────────────────────────── GP-01 / GP-02 ──────────────────────────────

/// GP-01 创建 Project：成功，且给出确定的资产身份与 PASSED 结论。
#[test]
fn gp_01_create_project_succeeds() {
    let fixture = Golden::new("gp01");
    let result = fixture.call(
        "taskflow.project.create",
        json!({"name": "阶段 1 收口", "description": "验证六段主链"}),
        Some("gp01-create"),
    );
    assert_eq!(result.status, ExecutionStatus::Succeeded, "GP-01 要求成功");
    let output = result.output.clone().expect("成功执行必须带输出");
    let project_id = string(&output, "project_id");
    let model_id = string(&output, "model_id");
    let revision_id = string(&output, "revision_id");
    assert!(
        ProjectId::parse(&project_id).is_ok(),
        "业务身份必须是合法 ID"
    );
    assert_ne!(model_id, revision_id, "§4.2 资产身份与修订身份不得同值");
    assert!(
        is_passed(validation_of(&output)),
        "§8.1 主链末端的验证结论必须整体 PASSED"
    );
    // 端到端反证：库里确实留下了这条执行记录，而不是只在内存里成功。
    let record = fixture.record(result.execution_id);
    assert_eq!(record.capability_id, "taskflow.project.create");
    assert_eq!(record.status, ExecutionStatus::Succeeded);
    assert!(record.input_digest.is_some(), "§9 执行记录要留输入摘要");
    assert_eq!(record.actor_type, ActorType::User);
}

/// GP-02 查询 Project：返回的是同一份模型资产与同一组业务事实。
#[test]
fn gp_02_get_project_returns_the_same_model() {
    let fixture = Golden::new("gp02");
    let (project_id, model_id, revision_id) = fixture.create_project();
    let output = fixture.ok(
        "taskflow.project.get",
        json!({"project_id": project_id}),
        Some("gp02-get"),
    );
    assert_eq!(string(&output, "model_id"), model_id, "§4.2 查询不得换资产");
    assert_eq!(
        string(&output, "revision_id"),
        revision_id,
        "§8.2 视图必须来自创建时那条确定修订，不是「最新」"
    );
    assert_eq!(string(&output, "project_id"), project_id);
    assert_eq!(string(&output, "name"), "Golden Project");
    assert_eq!(string(&output, "status"), "ACTIVE", "§3.1 业务状态词表");
    // 业务身份 ≠ 资产身份：两者不同域，混用会让 §4.2 的分工失效。
    assert_ne!(string(&output, "project_id"), string(&output, "model_id"));
}

/// GP-02 负例：查询不存在的 Project 得到 NotFound，而不是空视图。
///
/// IMPL-05 §8 要求 NotFound 与「权限拒绝」保持不同语义；这里进一步确认它也不被
/// 伪装成一个字段全空的合法对象。
#[test]
fn gp_02b_missing_project_is_not_found_rather_than_empty_view() {
    let fixture = Golden::new("gp02b");
    let ghost = EntityId::now_v7().to_text();
    let result = fixture.call(
        "taskflow.project.get",
        json!({"project_id": ghost.clone()}),
        Some("gp02b-get"),
    );
    assert_eq!(result.status, ExecutionStatus::Failed);
    assert_eq!(result.output, None, "查不到就不该有输出");
    let code = result
        .error
        .as_ref()
        .map(modlattice_capability::CapabilityError::error_code)
        .expect("失败执行必须带可诊断错误");
    assert_eq!(
        code, "RESOURCE_NOT_FOUND",
        "NotFound 语义不得降级成校验失败"
    );
}

// ────────────────────────────── GP-03 / GP-04 ──────────────────────────────

/// GP-03 创建有效 Task：成功，四层逐项 PASSED，且引用文本可由 §3.3 第 2 条核对。
#[test]
fn gp_03_create_valid_task_succeeds_with_four_layers_passed() {
    let fixture = Golden::new("gp03");
    let (project_id, project_model, project_revision) = fixture.create_project();
    let output = fixture.create_task(&project_id);
    assert_eq!(string(&output, "status"), "TODO", "§3.2 新建任务落 TODO");
    assert_eq!(string(&output, "priority"), "HIGH");
    assert_eq!(string(&output, "project_id"), project_id);
    assert_eq!(
        string(&output, "project_ref"),
        format!("model://{project_model}?revision={project_revision}"),
        "§3.3 第 2 条：引用必须由仓库事实导出，不是调用方给的字符串"
    );
    let validation = validation_of(&output);
    assert!(is_passed(validation));
    assert_eq!(
        string(validation, "revision_id"),
        string(&output, "revision_id"),
        "§8.4 结论绑定的是本次创建的修订"
    );
    let layers: Vec<(String, String)> = validation
        .get("layers")
        .and_then(Value::as_array)
        .expect("结构化结论要逐层给出")
        .iter()
        .map(|layer| {
            (
                layer
                    .get("layer")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                layer
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            )
        })
        .collect();
    let names: Vec<&str> = layers.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["SYNTAX", "STRUCTURAL", "SEMANTIC", "REFERENCE"],
        "IMPL-05 §9 的四层缺一不可，且顺序稳定"
    );
    assert!(
        layers.iter().all(|(_, status)| status == "PASSED"),
        "未执行的层不得记为通过，这里逐层核对：{layers:?}"
    );
}

/// REQ-018 / §3.3 第 1 条：一个 Project 可以承载多个 Task，彼此身份与引用独立。
///
/// 这条不是凑数：`taskflow.task.project_known` 与 `taskflow.task.project_binding` 的输入
/// 都是「从真实仓库读出的项目事实」，若实现把项目—任务关系误做成 1:1（例如按
/// `project_id` 复用同一份内容或同一资产），第二次创建就会暴露。BASE-04 §4.1 REQ-018
/// 要求的关系基数在此落地，§11.4 的「项目和任务创建、查询」行也才完整。
#[test]
fn gp_03b_one_project_hosts_many_tasks() {
    let fixture = Golden::new("gp03b");
    let (project_id, project_model, project_revision) = fixture.create_project();
    let first = fixture.create_named_task(&project_id, "第一条任务", "gp03b-task-a");
    let second = fixture.create_named_task(&project_id, "第二条任务", "gp03b-task-b");
    assert_ne!(
        string(&first, "task_id"),
        string(&second, "task_id"),
        "同一项目下的两个任务必须有两个业务身份（REQ-018）"
    );
    assert_ne!(
        string(&first, "model_id"),
        string(&second, "model_id"),
        "业务身份不同，承载它们的模型资产也必须不同（§4.2 两个身份不得混用）"
    );
    for task in [&first, &second] {
        assert_eq!(string(task, "project_id"), project_id);
        assert_eq!(
            string(task, "project_ref"),
            format!("model://{project_model}?revision={project_revision}"),
            "两条任务引用的是同一个项目资产的同一修订（§3.3 第 2 条）"
        );
        assert!(
            is_passed(validation_of(task)),
            "多条任务并存不是项目事实的异常：{:?}",
            validation_of(task)
        );
    }
    // 反证：任务是各自独立的模型资产，而不是被塞进项目载荷的内嵌字段。
    assert_eq!(
        fixture.discover_statuses("taskflow.task").len(),
        2,
        "库里应有两条 taskflow.task 资产"
    );
    assert_eq!(
        fixture.discover_statuses("taskflow.project").len(),
        1,
        "项目资产不应因新增任务而被复制"
    );
}

/// GP-04 创建无效 Task（标题去空白后为空）：验证失败，资产不被伪装成合格。
///
/// 「无效」的判定来自 Semantic 层的领域规则（§3.3 第 4 条，规则键见
/// `domain::rules::RULE_TASK_TITLE_NON_EMPTY`），而**不是** JSON Schema 的 minLength——这正是本案例要验证的
/// 命题：领域规则不能只靠 JSON Schema 表达。因 FK 纪律（`validation_results` 要
/// 引用已落库的模型与修订）实现是「先落库再验证」，所以无效资产会留在库里但
/// **停留 DRAFT**；本用例把这一点也断言下来，免得「失败」只停留在返回值上。
#[test]
fn gp_04_invalid_task_fails_validation_and_stays_draft() {
    let fixture = Golden::new("gp04");
    let (project_id, _, _) = fixture.create_project();
    let result = fixture.call(
        "taskflow.task.create",
        json!({"project_id": project_id, "title": "   ", "priority": "LOW"}),
        Some("gp04-invalid"),
    );
    assert_eq!(result.status, ExecutionStatus::Failed, "GP-04 预期验证失败");
    let code = result
        .error
        .as_ref()
        .map(modlattice_capability::CapabilityError::error_code)
        .expect("失败必须留可定位错误码");
    assert_eq!(
        code, "INVALID_ARGUMENT",
        "语义规则失败走契约/入参维，不冒充内部错误"
    );
    assert_eq!(result.output, None);
    // 反证：库里唯一的 taskflow.task 资产状态是 DRAFT，没有一条被晋升为合格资产。
    let statuses = fixture.discover_statuses("taskflow.task");
    assert_eq!(statuses.len(), 1, "无效创建仍留下一条待核对的 DRAFT 资产");
    assert_eq!(
        statuses,
        vec!["DRAFT".to_string()],
        "§8.4：验证未通过的资产不得以 VALID/PUBLISHED 面世"
    );
}

// ────────────────────────────── GP-05 ──────────────────────────────

/// GP-05 引用不存在的 Project：引用维失败，且**没有任何 Task 资产被写入**。
///
/// GP-04 与 GP-05 的差别必须可见：空白标题的载荷在结构上是完整 TaskFlow 引用，
/// 所以先落库再判语义失败；悬空引用连引用坐标都无从给出，因此在写库之前就失败。
/// 用证据条数把这一点钉死，比只断言错误码更接近 §11.3 的「引用验证失败」。
#[test]
fn gp_05_unknown_project_reference_fails_without_persisting_task() {
    let fixture = Golden::new("gp05");
    let ghost = EntityId::now_v7().to_text();
    let result = fixture.call(
        "taskflow.task.create",
        json!({"project_id": ghost.clone(), "title": "悬空引用", "priority": "MEDIUM"}),
        Some("gp05-orphan"),
    );
    assert_eq!(result.status, ExecutionStatus::Failed);
    let code = result
        .error
        .as_ref()
        .map(modlattice_capability::CapabilityError::error_code)
        .expect("拒绝须记录原因");
    assert_eq!(code, "RESOURCE_NOT_FOUND");
    assert!(
        fixture.evidence(result.execution_id).is_empty(),
        "引用失败不得留下任何证据条目——否则说明 Task 资产已被写入"
    );
    assert!(
        fixture.discover_statuses("taskflow.task").is_empty(),
        "taskflow.task 类型下不应出现模型"
    );
}

// ────────────────────────────── GP-06 / GP-07 ──────────────────────────────

/// GP-06 更新 Task：成功且产生**新** Revision，指针确实前进到它。
#[test]
fn gp_06_task_update_creates_a_new_revision() {
    let fixture = Golden::new("gp06");
    let (project_id, _, _) = fixture.create_project();
    let created = fixture.create_task(&project_id);
    let model_id = string(&created, "model_id");
    let first = string(&created, "revision_id");
    let updated = fixture.ok(
        "taskflow.task.update",
        json!({
            "model_id": model_id,
            "expected_revision": first,
            "status": "IN_PROGRESS",
            "title": "收口 Golden Project（进行中）"
        }),
        Some("gp06-update"),
    );
    let second = string(&updated, "revision_id");
    assert_ne!(second, first, "§8.3 更新必须新建修订，不得原地改修订内容");
    assert_eq!(string(&updated, "status"), "IN_PROGRESS");
    assert_eq!(
        string(&updated, "task_id"),
        string(&created, "task_id"),
        "§3.3 第 6 条：业务身份跨修订稳定"
    );
    assert!(is_passed(validation_of(&updated)));
    // 新修订确实成为当前修订：读回资产指针，而不是只看返回值。
    let read = fixture.ok(
        "model.read",
        json!({"model_id": model_id}),
        Some("gp06-read"),
    );
    assert_eq!(string(&read, "revision_id"), second, "当前修订指针应已推进");
    assert_eq!(string(&read, "model_id"), model_id, "改内容不得换资产身份");
}

/// GP-07 使用过期 Revision 更新：并发冲突，且过期视图没有被静默覆盖。
#[test]
fn gp_07_stale_expected_revision_yields_conflict() {
    let fixture = Golden::new("gp07");
    let (project_id, _, _) = fixture.create_project();
    let created = fixture.create_task(&project_id);
    let model_id = string(&created, "model_id");
    let first = string(&created, "revision_id");
    let updated = fixture.ok(
        "taskflow.task.update",
        json!({"model_id": model_id, "expected_revision": first, "status": "IN_PROGRESS"}),
        Some("gp07-update"),
    );
    let second = string(&updated, "revision_id");
    let stale = fixture.call(
        "taskflow.task.update",
        json!({"model_id": model_id, "expected_revision": first, "title": "过期视图的更新"}),
        Some("gp07-stale"),
    );
    assert_eq!(stale.status, ExecutionStatus::Failed, "GP-07 预期并发冲突");
    let code = stale
        .error
        .as_ref()
        .map(modlattice_capability::CapabilityError::error_code)
        .expect("冲突须留下错误码");
    assert!(
        code.contains("CONFLICT"),
        "冲突语义不得降级为校验失败：{code}"
    );
    assert_eq!(stale.output, None);
    // 冲突后当前修订仍是 second：CAS 失败没有留下第三条修订，也没有回退指针。
    let read = fixture.ok(
        "model.read",
        json!({"model_id": model_id}),
        Some("gp07-read"),
    );
    assert_eq!(
        string(&read, "revision_id"),
        second,
        "被拒的更新不得推进当前修订指针"
    );
}

// ────────────────────────────── GP-08 ──────────────────────────────

/// GP-08 验证模型：返回结构化 ValidationResult，且**绑定调用方点名的那条修订**。
#[test]
fn gp_08_model_validation_returns_structured_result_bound_to_revision() {
    let fixture = Golden::new("gp08");
    let (project_id, _, _) = fixture.create_project();
    let created = fixture.create_task(&project_id);
    let model_id = string(&created, "model_id");
    let first = string(&created, "revision_id");
    let second = string(
        &fixture.ok(
            "taskflow.task.update",
            json!({"model_id": model_id, "expected_revision": first, "status": "IN_PROGRESS"}),
            Some("gp08-update"),
        ),
        "revision_id",
    );
    // 显式点名已被新修订取代的第一条修订：结论必须绑到它，而不是悄悄验到「最新」。
    let result = fixture.ok(
        "model.validate",
        json!({"model_id": model_id, "revision_id": first}),
        Some("gp08-validate"),
    );
    assert_eq!(string(&result, "model_id"), model_id);
    assert_eq!(
        string(&result, "revision_id"),
        first,
        "§8.4：ValidationResult 必须绑定具体修订"
    );
    assert_ne!(
        string(&result, "revision_id"),
        second,
        "不得把过期修订验成当前修订"
    );
    assert!(result.get("validation_id").is_some(), "结论要有可引用身份");
    assert_eq!(string(&result, "status"), "PASSED");
    assert!(result.get("issues").and_then(Value::as_array).is_some());
    assert_eq!(
        result.get("layers").and_then(Value::as_array).map(Vec::len),
        Some(4),
        "四层逐项给出，缺层即未执行"
    );
    assert!(result.get("schema_id").is_some() && result.get("schema_version").is_some());
    assert!(
        result.get("executed_at").is_some(),
        "IMPL-05 §9.2 要留执行时间"
    );
    // 结论确实落库：本次执行留下了 SCHEMA_VALIDATION 证据条目。
    let execution = fixture
        .runtime
        .execute(
            &fixture.user(),
            "model.validate",
            json!({"model_id": model_id, "revision_id": second}),
            Some("gp08-validate-again".to_string()),
        )
        .expect("验证当前修订同样应成功");
    assert!(
        fixture
            .evidence(execution.execution_id)
            .contains(&EVIDENCE_TYPE_SCHEMA_VALIDATION.to_string()),
        "§10：Evidence 要能关联实际验证结果"
    );
}

// ────────────────────────────── GP-09 ──────────────────────────────

/// GP-09 重复幂等请求：复用既有执行身份，不产生第二次副作用。
///
/// 复用结论的凭证形态要看清：F6 将「幂等命中」定为**不回灌产物正文**，
/// 而是把既有执行的 `output_digest` 作为凭证带回去（见
/// `CapabilityExecutionResult::reused` 与 `ensure_coherent` 对「SUCCEEDED + 无输出
/// 但有摘要」的显式容忍）。所以本用例断的是「同一执行身份 + 同一输出摘要」，
/// 而不是两份相等的 JSON——后者会让调用方误以为 Handler 又跑了一次。
#[test]
fn gp_09_repeated_idempotency_key_reuses_without_second_side_effect() {
    let fixture = Golden::new("gp09");
    let input = json!({"name": "幂等重放", "description": "同一请求键重放两次"});
    let first = fixture.call("taskflow.project.create", input.clone(), Some("gp09-key"));
    assert_eq!(first.status, ExecutionStatus::Succeeded);
    assert!(!first.reused, "首次调用不是复用");
    let project_output = first.output.clone().expect("首次成功必须给出输出");
    let second = fixture.call("taskflow.project.create", input, Some("gp09-key"));
    assert!(second.reused, "GP-09 要求识别为复用");
    assert_eq!(
        second.execution_id, first.execution_id,
        "同键同输入必须指回同一次执行"
    );
    assert_eq!(
        second.status,
        ExecutionStatus::Succeeded,
        "既有结论是成功，复用结论也应是成功"
    );
    assert_eq!(
        second.output_digest, first.output_digest,
        "复用靠摘要凭证指认既有产物"
    );
    assert!(second.output_digest.is_some(), "成功结论必须留下输出摘要");
    assert!(
        second.output.is_none(),
        "复用不重新执行，故不得伪造一份新输出"
    );
    // 副作用反证：库里仍只有一条 Project 资产，且只有一份执行记录。
    assert_eq!(
        fixture.discover_statuses("taskflow.project").len(),
        1,
        "重放不得产生第二个模型"
    );
    let record = fixture.record(second.execution_id);
    assert_eq!(record.idempotency_key.as_deref(), Some("gp09-key"));
    assert_eq!(record.capability_id, "taskflow.project.create");
    assert_eq!(
        record.output_digest, first.output_digest,
        "库里的摘要与首次执行一致，才说明真的是同一次执行"
    );
    // 复用的是同一份产物：按首次输出的资产身份回读，当前修订仍那条修订。
    let model_id = string(&project_output, "model_id");
    let read = fixture.ok(
        "model.read",
        json!({"model_id": model_id}),
        Some("gp09-read"),
    );
    assert_eq!(
        string(&read, "revision_id"),
        string(&project_output, "revision_id"),
        "重放既没新建修订，也没推进指针"
    );
}

/// GP-09 补充：同键**不同输入**不得被静默复用（IMPL-07 §9.1 的「明确冲突」分支）。
///
/// 阶段 1 把这一分支定为「执行前置检查就拒收」：它不进 Handler、不新建执行、
/// 不写证据，而是以 `Conflict` 分类直接上浮（见 `capability::idempotency::decide`
/// 的 Conflict 分支）。因此这里的断言入口是 `Err` 本身，而不是一个 FAILED 终态。
#[test]
fn gp_09b_same_key_with_different_input_is_not_silently_reused() {
    use modlattice_kernel::ErrorCategory;
    use taskflow::error::TaskFlowError;

    let fixture = Golden::new("gp09b");
    let first = fixture.call(
        "taskflow.project.create",
        json!({"name": "第一次"}),
        Some("gp09b-key"),
    );
    assert_eq!(first.status, ExecutionStatus::Succeeded);
    let second = fixture.runtime.execute(
        &fixture.user(),
        "taskflow.project.create",
        json!({"name": "第二次"}),
        Some("gp09b-key".to_string()),
    );
    let error = match second {
        Ok(result) => panic!(
            "同键不同输入必须拒收，实际给了终态 {}",
            result.status.as_str()
        ),
        Err(error) => error,
    };
    assert_eq!(
        error.category(),
        ErrorCategory::Conflict,
        "必须是冲突语义，不能降级成入参或内部错误：{error}"
    );
    assert!(
        matches!(error, TaskFlowError::Application(_)),
        "冲突由统一执行入口上浮，不是示例自己包的错：{error}"
    );
    assert_eq!(
        fixture.discover_statuses("taskflow.project").len(),
        1,
        "被拒的重放不得产生第二个项目"
    );
}

// ────────────────────────────── GP-10 ──────────────────────────────

/// GP-10 未授权执行：REJECTED、错误落在授权维，且**没有进入 Handler**。
///
/// 「未进 Handler」不能只靠返回值断言——Handler 若在写库之后才被拒，库里就会留下
/// 痕迹。这里用两条硬事实收口：该执行的证据条数为 0，且库里没有多出项目资产。
/// 授权判定用的是生产 [`PolicyGate`]（受委托主体缺 Delegation 即拒），不是为测试
/// 自造的假权限体系——阶段 1 的权限边界正是如此（IMPL-07 §8、ARCH-012 留阶段 6）。
#[test]
fn gp_10_unauthorized_execution_is_rejected_before_handler() {
    let fixture = Golden::new("gp10");
    let delegated = invocation(
        ActorId::new(EntityId::now_v7()),
        ActorType::Agent,
        fixture.workspace,
        fixture.correlation,
        None,
    );
    let result = fixture
        .runtime
        .execute(
            &delegated,
            "taskflow.project.create",
            json!({"name": "不该被创建的 Project"}),
            Some("gp10-agent".to_string()),
        )
        .expect("授权失败是终态 REJECTED，不是入口 Err");
    assert_eq!(
        result.status,
        ExecutionStatus::Rejected,
        "§11.3 要求「拒绝执行」，不得退化成为 FAILED"
    );
    assert_eq!(result.output, None, "被拒的执行不应有任何业务输出");
    let code = result
        .error
        .as_ref()
        .map(modlattice_capability::CapabilityError::error_code)
        .expect("IMPL-07 §7.1：拒绝必须记录原因");
    assert!(
        code.contains("AUTHORIZATION_DENIED") || code.contains("APPROVAL_REQUIRED"),
        "拒绝原因必须落在授权维而不是 Handler 失败：{code}"
    );
    assert!(
        fixture.evidence(result.execution_id).is_empty(),
        "证据条数为 0 才证明 Handler 未被调用"
    );
    assert!(
        fixture.discover_statuses("taskflow.project").is_empty(),
        "被拒的执行不得留下模型资产"
    );
    // 执行记录本身仍须可查：拒绝也是一种需要留痕的事实。
    let record = fixture.record(result.execution_id);
    assert_eq!(record.status, ExecutionStatus::Rejected);
    assert_eq!(record.actor_type, ActorType::Agent);
    assert_eq!(record.error_code.as_deref(), Some(code.as_str()));
}

// ────────────────────────────── §9 / §10 汇总面 ──────────────────────────────

impl Golden {
    /// 聚合本夹具里**每一次已发生的调度**留下的证据类型（§10 覆盖度核对）。
    ///
    /// 刻意不用「全表扫描」：`EvidenceRepository` 给的是 `list_for_execution` /
    /// `list_for_model` 两个按对象回读的入口，没有全量接口。逐执行身份聚合既贴合
    /// 端口形状，也把「哪次执行留了哪类证据」这条关联链一并跑过一遍。
    fn evidence_types_of_all_calls(&self) -> Vec<String> {
        let logged = self.calls.lock().expect("调度日志的锁不应被污染").clone();
        let mut kinds = Vec::new();
        for (_, execution_id) in logged {
            kinds.extend(self.evidence(execution_id));
        }
        kinds
    }
}

/// §9 + §10：跑完 Project → Task → 更新 → 验证 → 读回这段主链后，每一步的
/// Execution Record 都可回读且状态一致，五类 Evidence 全部落库。
#[test]
fn full_chain_persists_execution_records_and_five_evidence_types() {
    let fixture = Golden::new("chain");
    let (project_id, _, _) = fixture.create_project();
    let created = fixture.create_task(&project_id);
    let model_id = string(&created, "model_id");
    let first = string(&created, "revision_id");
    let updated = fixture.ok(
        "taskflow.task.update",
        json!({"model_id": model_id, "expected_revision": first, "status": "IN_PROGRESS"}),
        Some("chain-update"),
    );
    fixture.ok(
        "model.validate",
        json!({"model_id": model_id, "revision_id": string(&updated, "revision_id")}),
        Some("chain-validate"),
    );
    fixture.ok(
        "taskflow.task.get",
        json!({"task_id": string(&created, "task_id")}),
        Some("chain-read"),
    );
    // §9：每次调度都留下状态一致、可回读的 Execution Record。
    let logged = fixture
        .calls
        .lock()
        .expect("调度日志的锁不应被污染")
        .clone();
    assert_eq!(logged.len(), 5, "主链应是五次调度");
    for (capability, execution_id) in &logged {
        let record = fixture.record(*execution_id);
        assert_eq!(
            record.status,
            ExecutionStatus::Succeeded,
            "{capability} 的执行记录终态不一致"
        );
        assert!(
            record.completed_at.is_some(),
            "{capability} 已进入终态却没写结束时间"
        );
        assert!(record.input_digest.is_some(), "{capability} 缺输入摘要");
        assert!(
            record.output_digest.is_some(),
            "{capability} 成功却没留下输出摘要"
        );
        assert!(
            !record.terminal_without_reason(),
            "IMPL-07 §7.1：非成功的终态必须留原因"
        );
    }
    // §10：五类证据全部可回读。
    let kinds = fixture.evidence_types_of_all_calls();
    for required in [
        EVIDENCE_TYPE_MODEL_CREATION,
        EVIDENCE_TYPE_SCHEMA_VALIDATION,
        EVIDENCE_TYPE_REVISION_CREATION,
        EVIDENCE_TYPE_CAPABILITY_EXECUTION,
        EVIDENCE_TYPE_REPOSITORY_PERSISTENCE,
    ] {
        assert!(
            kinds.iter().any(|found| found == required),
            "§10 要求的证据类型 `{required}` 未落库；已收集：{kinds:?}"
        );
    }
    // 持久化真的是 SQLite 文件（而不是内存数据库）：库文件与内容寻址目录都在。
    assert!(fixture.db_file().exists(), "§9 要求真实 SQLite 库文件");
    assert!(
        fixture.dir.path().join("content").is_dir(),
        "ADR-014 要求内容寻址目录与库文件同层"
    );
}
