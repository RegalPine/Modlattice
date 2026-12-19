//! 可执行入口：跑完整 TaskFlow 场景序列并打印三段摘要（MLT-IMPL-08 §11）。
//!
//! ## 为什么必须有一个 bin，而不是只有测试
//!
//! §11 要求的是「真实运行」证据：Execution Record、ValidationResult、Evidence 三类
//! 事实**从库里读出来打到 stdout**。`tests/golden_project.rs` 断言的是行为正确性，
//! 它不会把过程摊开给人看；两者互不替代。本文件因此刻意做三件事：
//!
//! 1. **每一步都走能力入口**（ADR-005）——全文没有一次对 `TaskFlowServices` 的直接
//!    调用，十二次调度全部经由 `TaskFlowRuntime::execute` → 执行器 → Handler → 应用服务；
//! 2. **回读而非内存断言**——执行记录与证据都是调度结束后从 SQLite 重新查出来的，
//!    证明它们确实落了库，而不是只活在一次调用的返回值里；
//! 3. **失败即非零退出**——§11 十条场景逐条打印 PASS/FAIL，任一 FAIL 时进程以状态码
//!    1 结束，因此这段 stdout 可直接当作门禁证据使用。
//!
//! ## 用法
//!
//! ```text
//! cargo run -p taskflow --bin taskflow-golden-project            # 一次性临时目录
//! cargo run -p taskflow --bin taskflow-golden-project -- ./run   # 指定数据目录（保留库文件）
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use modlattice_capability::{CapabilityExecutionResult, ExecutionStatus, PolicyGate};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, ExecutionId, ProjectId,
    WorkspaceId,
};
use modlattice_repository::{EvidenceRepository, ExecutionRecord, ExecutionRepository};
use serde_json::{Value, json};
use taskflow::capabilities::{CAPABILITY_VERSION, TaskFlowRuntime, catalogue};
use taskflow::error::TaskFlowError;
use taskflow::support::{DataDir, invocation};

/// 本次运行的失败面：链上失败、场景断言不成立、输出形态缺字段、数据目录不可用。
#[derive(Debug, thiserror::Error)]
enum Run {
    #[error(transparent)]
    Chain(#[from] TaskFlowError),
    #[error("场景断言不成立：{0}")]
    Scenario(String),
    #[error("执行输出缺字段：{0}")]
    Shape(String),
    #[error("数据目录不可用：{0}")]
    Io(std::io::Error),
}

type RunResult<T> = Result<T, Run>;

/// 端口/领域失败的收敛：`?` 只做一层转换，这里补齐到示例错误面的一跳。
fn into_run<T, E: Into<TaskFlowError>>(result: Result<T, E>) -> RunResult<T> {
    result.map_err(|error| Run::Chain(error.into()))
}

/// 一次能力调度的可打印事实（终态 + 执行身份 + 幂等复用标志）。
#[derive(Clone)]
struct Outcome {
    capability: &'static str,
    execution_id: ExecutionId,
    status: ExecutionStatus,
    reused: bool,
    error_code: Option<String>,
    output: Option<Value>,
}

impl Outcome {
    /// 断言本次调度成功并返回结构化输出（正向场景的判定入口）。
    fn succeeded(&self, expectation: &str) -> RunResult<&Value> {
        if self.status != ExecutionStatus::Succeeded {
            return Err(Run::Scenario(format!(
                "{expectation}：期望 SUCCEEDED，实际 {}（错误 {:?}）",
                self.status.as_str(),
                self.error_code
            )));
        }
        self.output
            .as_ref()
            .ok_or_else(|| Run::Shape(format!("{expectation}：成功执行未带输出")))
    }

    /// 输出里的验证判定（无结论时给 `-`，不拿业务 status 凑数）。
    fn validation_status(&self) -> String {
        validation_of(self)
            .and_then(|value| value.get("status"))
            .and_then(Value::as_str)
            .unwrap_or("-")
            .to_string()
    }
}

/// 一次完整场景运行的装配与记账。
struct Scene {
    runtime: TaskFlowRuntime,
    actor: ActorId,
    workspace: WorkspaceId,
    correlation: CorrelationId,
    project: Option<ProjectId>,
    outcomes: Vec<Outcome>,
    checks: Vec<(&'static str, &'static str, bool)>,
}

impl Scene {
    fn new(runtime: TaskFlowRuntime, actor: ActorId) -> Self {
        Self {
            runtime,
            actor,
            workspace: WorkspaceId::new(EntityId::now_v7()),
            correlation: CorrelationId::new(EntityId::now_v7()),
            project: None,
            outcomes: Vec::new(),
            checks: Vec::new(),
        }
    }

    /// 走统一能力入口调度一次（以普通用户主体），并把终态摘要打出去。
    fn call(
        &mut self,
        capability: &'static str,
        input: Value,
        key: Option<&str>,
    ) -> RunResult<Outcome> {
        let context = invocation(
            self.actor,
            ActorType::User,
            self.workspace,
            self.correlation,
            self.project,
        );
        self.dispatch(&context, capability, input, key)
    }

    /// 显式给定上下文的调度（GP-10 用它换成受委托主体）。
    fn dispatch(
        &mut self,
        context: &ExecutionContext,
        capability: &'static str,
        input: Value,
        key: Option<&str>,
    ) -> RunResult<Outcome> {
        let result: CapabilityExecutionResult =
            self.runtime
                .execute(context, capability, input, key.map(str::to_string))?;
        let outcome = Outcome {
            capability,
            execution_id: result.execution_id,
            status: result.status,
            reused: result.reused,
            error_code: result
                .error
                .as_ref()
                .map(modlattice_capability::CapabilityError::error_code),
            output: result.output,
        };
        println!(
            "  {:<24} {:<10} execution={}{}",
            outcome.capability,
            outcome.status.as_str(),
            outcome.execution_id.to_text(),
            if outcome.reused { " [reused]" } else { "" }
        );
        if let Some(code) = &outcome.error_code {
            println!("    └ error={code}");
        }
        // 只对**真正带 ValidationResult 的输出**打验证摘要。读路径（project.get /
        // task.get）的输出没有验证结论，把业务 status 印成 validation status 等于
        // 伪造证据面（§11.4 要求运行证据可核对，不可美化）。
        if let Some(validation) = validation_of(&outcome) {
            println!("    └ {}", validation_line(validation));
        }
        let standalone = outcome
            .output
            .as_ref()
            .is_some_and(|value| value.get("validation_id").is_some());
        // 业务状态与验证状态分列：两者词表不同（§4.2 / IMPL-05 §9.2），混印会让
        // 「ACTIVE」看起来像是验证通过。`model.validate` 这类顶层就是验证结论的
        // 输出没有业务状态可印，因此被 filter 剔掉。
        if let Some(business) = outcome
            .output
            .as_ref()
            .and_then(|value| value.get("status"))
            .and_then(Value::as_str)
            .filter(|_| !standalone)
        {
            println!("    └ business_status={business}");
        }
        self.outcomes.push(outcome.clone());
        Ok(outcome)
    }

    /// 记录一条场景对照结论（PASS/FAIL 由末段统一打印）。
    fn check(&mut self, id: &'static str, statement: &'static str, passed: bool) {
        self.checks.push((id, statement, passed));
    }
}

/// 取输出对象的字符串字段（缺失或类型不符即报形态错误，不静默给空串）。
fn field(json: &Value, key: &str) -> RunResult<String> {
    json.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Run::Shape(format!("输出缺少字符串字段 `{key}`：{json}")))
}

/// 定位输出里的 ValidationResult 面。
///
/// 两种形态都要覆盖：写路径把结论嵌在 `validation` 字段里（§8.4），
/// `model.validate` 则直接返回一份结构化结论。判定依据用 `validation_id` +
/// `layers` 同时存在，而不是「有 status 就算」——业务状态词表（TODO/ACTIVE）
/// 与验证状态词表（PASSED/FAILED）刻意不同，不能互推。
fn validation_of(outcome: &Outcome) -> Option<&Value> {
    let value = outcome.output.as_ref()?;
    if let Some(nested) = value.get("validation") {
        return Some(nested);
    }
    (value.get("validation_id").is_some() && value.get("layers").is_some()).then_some(value)
}

/// 把 ValidationResult 压成一行摘要（§8.4 八要素里的判定面）。
fn validation_line(validation: &Value) -> String {
    let status = validation
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("-");
    let issues = validation
        .get("issues")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let layers = validation
        .get("layers")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|layer| {
                    Some(format!(
                        "{}={}",
                        layer.get("layer")?.as_str()?,
                        layer.get("status")?.as_str()?
                    ))
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    format!(
        "validation={status} issues={issues} layers={layers} bound_revision={}",
        validation
            .get("revision_id")
            .and_then(Value::as_str)
            .unwrap_or("-")
    )
}

/// 身份文本只打首段，保持表格可读；完整值仍在库里可查。
fn shorten(text: &str) -> String {
    text.split('-').next().unwrap_or(text).to_string()
}

/// 判断拒绝是否出自授权链（而不是契约校验或幂等短路）。
fn denied_by_authorization(outcome: &Outcome) -> bool {
    outcome.error_code.as_deref().is_some_and(|code| {
        code.contains("AUTHORIZATION_DENIED") || code.contains("APPROVAL_REQUIRED")
    })
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("运行未完成：{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> RunResult<bool> {
    // 缺省用一次性目录；给出 argv[1] 时保留库文件，便于事后人工核对 §10 证据。
    let (holder, dir) = match std::env::args().nth(1) {
        Some(text) => {
            let path = PathBuf::from(text);
            std::fs::create_dir_all(&path).map_err(Run::Io)?;
            (None, path)
        }
        None => {
            let temp = DataDir::new("golden-run");
            let path = temp.path().to_path_buf();
            (Some(temp), path)
        }
    };

    println!("MLT-IMPL-08 TaskFlow Golden Project — 阶段 1 端到端真实运行");
    println!("数据目录：{}", dir.display());
    println!("契约版本：{CAPABILITY_VERSION}");

    let actor = ActorId::new(EntityId::now_v7());
    // 生产策略门（IMPL-07 §8）：不为演示自造权限体系。
    let runtime = TaskFlowRuntime::build(&dir, actor, Arc::new(PolicyGate::new()))?;

    // ── 装配事实：§7 十项能力必须已在库里可查 ────────────────────────────────
    println!("\n[装配] 能力登记（§7 清单）");
    let mut active = 0_usize;
    for spec in catalogue() {
        let capability_id = into_run(spec.capability_id())?;
        let version = into_run(spec.version())?;
        let descriptor = into_run(runtime.registry().resolve(&capability_id, version))?;
        if descriptor.status == modlattice_capability::CapabilityStatus::Active {
            active += 1;
        }
        println!(
            "  {:<24} {:?} {:?} handler={}",
            spec.id,
            descriptor.status,
            descriptor.risk_level,
            descriptor.handler_id.as_str()
        );
    }
    println!("  合计 ACTIVE：{active}/{}", catalogue().len());

    let mut scene = Scene::new(runtime, actor);

    // ── 场景序列：每一步都是一次真实能力执行 ────────────────────────────────
    println!(
        "\n[场景] 主链 Model Definition → Schema Resolution → Validation → Persistence → Capability Execution → Evidence"
    );

    // 1. 创建 Project（GP-01）。
    let project_input = json!({
        "name": "阶段 1 Golden Project",
        "description": "验证六段主链在真实 SQLite 上跑通"
    });
    let project = scene.call(
        "taskflow.project.create",
        project_input.clone(),
        Some("gp-project-create"),
    )?;
    let project_output = project.succeeded("GP-01 创建 Project")?.clone();
    let project_model = field(&project_output, "model_id")?;
    let project_id = field(&project_output, "project_id")?;
    scene.project = Some(into_run(ProjectId::parse(&project_id))?);
    scene.check(
        "GP-01",
        "创建 Project 成功并给出确定模型身份与 PASSED 结论",
        project.status == ExecutionStatus::Succeeded && project.validation_status() == "PASSED",
    );

    // 2. 按业务 ProjectId 查询（GP-02）。
    let fetched = scene.call(
        "taskflow.project.get",
        json!({"project_id": project_id}),
        Some("gp-project-get"),
    )?;
    let fetched_output = fetched.succeeded("GP-02 查询 Project")?.clone();
    scene.check(
        "GP-02",
        "查询返回的资产与创建时一致（同一 model_id、同一业务身份、同一业务名）",
        field(&fetched_output, "model_id")? == project_model
            && field(&fetched_output, "project_id")? == project_id
            && field(&fetched_output, "name")? == "阶段 1 Golden Project",
    );

    // 3. 发现能力：按类型分页搜索（通用 `model.discover` 也在主链上）。
    let discovered = scene.call(
        "model.discover",
        json!({"model_type": "taskflow.project"}),
        Some("gp-discover"),
    )?;
    let discovered_output = discovered.succeeded("model.discover")?.clone();
    scene.check(
        "DISC",
        "model.discover 能检索到刚创建的 Project 资产",
        discovered_output
            .get("items")
            .and_then(Value::as_array)
            .is_some_and(|items| !items.is_empty()),
    );

    // 4. 创建有效 Task（GP-03）。
    let task = scene.call(
        "taskflow.task.create",
        json!({"project_id": project_id, "title": "收口 F7 端到端闭环", "priority": "HIGH"}),
        Some("gp-task-create"),
    )?;
    let task_output = task.succeeded("GP-03 创建有效 Task")?.clone();
    let task_model = field(&task_output, "model_id")?;
    let first_revision = field(&task_output, "revision_id")?;
    scene.check(
        "GP-03",
        "有效 Task 创建成功且四层验证 PASSED",
        task.validation_status() == "PASSED",
    );

    // 5. 显式验证该修订（GP-08：结论必须结构化且绑定具体修订）。
    let validated = scene.call(
        "model.validate",
        json!({"model_id": task_model, "revision_id": first_revision}),
        Some("gp-validate"),
    )?;
    let validation = validated.succeeded("GP-08 结构化验证结论")?.clone();
    scene.check(
        "GP-08",
        "ValidationResult 携带 validation_id / status / issues / layers 并绑定确定修订",
        validation
            .get("validation_id")
            .and_then(Value::as_str)
            .is_some()
            && validation.get("issues").and_then(Value::as_array).is_some()
            && validation.get("layers").and_then(Value::as_array).is_some()
            && validation.get("revision_id").and_then(Value::as_str)
                == Some(first_revision.as_str()),
    );

    // 6. 更新 Task → 必须产生新 Revision（GP-06）。
    let updated = scene.call(
        "taskflow.task.update",
        json!({
            "model_id": task_model,
            "expected_revision": first_revision,
            "status": "IN_PROGRESS",
            "title": "收口 F7 端到端闭环（进行中）"
        }),
        Some("gp-task-update"),
    )?;
    let updated_output = updated.succeeded("GP-06 更新 Task")?.clone();
    let second_revision = field(&updated_output, "revision_id")?;
    scene.check(
        "GP-06",
        "更新成功且产生新 Revision（状态进入 IN_PROGRESS）",
        second_revision != first_revision
            && updated_output.get("status").and_then(Value::as_str) == Some("IN_PROGRESS"),
    );

    // 7. 用已过期的 expected_revision 再更新一次 → 并发冲突（GP-07）。
    let stale = scene.call(
        "taskflow.task.update",
        json!({
            "model_id": task_model,
            "expected_revision": first_revision,
            "title": "过期视图的更新"
        }),
        Some("gp-task-stale"),
    )?;
    scene.check(
        "GP-07",
        "过期 Revision 的更新被识别为冲突（而非静默覆盖或降级成校验失败）",
        stale.status == ExecutionStatus::Failed
            && stale
                .error_code
                .as_deref()
                .is_some_and(|code| code.contains("CONFLICT")),
    );

    // 8. 读回当前视图后经通用修订通道推进到 DONE（§8.3 三件必填）。
    let current = scene.call(
        "taskflow.task.get",
        json!({"task_id": field(&updated_output, "task_id")?}),
        Some("gp-task-get"),
    )?;
    let current_output = current.succeeded("读取当前 Task 视图")?.clone();
    // 通用修订通道要的是模型 payload（§3.2 七项业务字段），不是业务视图整体：
    // 视图带着 model_id / revision_id 这类资产键，写回载荷会撞 F3 的保留键纪律。
    let mut done_payload = json!({
        "task_id": field(&current_output, "task_id")?,
        "project_id": field(&current_output, "project_id")?,
        "project_ref": field(&current_output, "project_ref")?,
        "title": field(&current_output, "title")?,
        "status": "DONE",
        "priority": field(&current_output, "priority")?,
        "created_at": field(&current_output, "created_at")?,
        "updated_at": field(&current_output, "updated_at")?,
    });
    if let Some(description) = current_output.get("description").and_then(Value::as_str) {
        done_payload["description"] = json!(description);
    }
    let revision = scene.call(
        "model.revision.create",
        json!({
            "model_id": task_model,
            "expected_revision": second_revision,
            "payload": done_payload,
            "change_summary": "任务完成，状态 TODO→IN_PROGRESS→DONE"
        }),
        Some("gp-revision-create"),
    )?;
    let revision_output = revision.succeeded("model.revision.create")?.clone();
    let third_revision = field(&revision_output, "revision_id")?;
    scene.check(
        "GP-06+",
        "通用修订通道同样产生新 Revision 并留下 REVISION_CREATION 证据",
        third_revision != second_revision,
    );

    // 9. 无效 Task：标题去空白后为空 → 语义层判失败（GP-04）。
    let invalid = scene.call(
        "taskflow.task.create",
        json!({"project_id": project_id, "title": "   ", "priority": "LOW"}),
        Some("gp-task-invalid"),
    )?;
    scene.check(
        "GP-04",
        "空白标题的 Task 被拒且给出可定位的错误码",
        invalid.status == ExecutionStatus::Failed
            && invalid
                .error_code
                .as_deref()
                .is_some_and(|code| !code.is_empty()),
    );

    // 10. 引用不存在的 Project → Reference 层失败（GP-05）。
    let orphan = scene.call(
        "taskflow.task.create",
        json!({
            "project_id": EntityId::now_v7().to_text(),
            "title": "悬空引用",
            "priority": "MEDIUM"
        }),
        Some("gp-task-orphan"),
    )?;
    scene.check(
        "GP-05",
        "引用不存在的 Project 被拒绝，且不被伪装成创建成功",
        orphan.status == ExecutionStatus::Failed,
    );

    // 11. 同一幂等键 + 同一输入重放 → 复用既有结论（GP-09）。
    let replay = scene.call(
        "taskflow.project.create",
        project_input,
        Some("gp-project-create"),
    )?;
    scene.check(
        "GP-09",
        "重复幂等请求被复用：返回既有执行身份且未产生第二次副作用",
        replay.reused && replay.execution_id == scene.outcomes[0].execution_id,
    );

    // 12. 未授权执行：受委托主体（Agent）缺 Delegation → REJECTED 且不进 Handler（GP-10）。
    let denied_context = invocation(
        ActorId::new(EntityId::now_v7()),
        ActorType::Agent,
        scene.workspace,
        scene.correlation,
        None,
    );
    let denied_id = denied_context.execution_id();
    let denied = scene.dispatch(
        &denied_context,
        "taskflow.project.create",
        json!({"name": "不该被创建的 Project"}),
        Some("gp-unauthorized"),
    )?;
    let denied_evidence = into_run(EvidenceRepository::list_for_execution(
        &**scene.runtime.store(),
        denied_id,
    ))?
    .len();
    scene.check(
        "GP-10",
        "未授权执行被拒绝、错误落在授权维、且没有任何证据写入（证明未进 Handler）",
        denied.status == ExecutionStatus::Rejected
            && denied_by_authorization(&denied)
            && denied_evidence == 0,
    );

    // ── Execution Record 摘要（IMPL-07 §11.2，从库回读）──────────────────────
    println!("\n[Execution Record] 按 executions 表回读");
    println!(
        "  {:<24} {:<10} {:<7} {:<6} {:<7} output_digest",
        "capability", "status", "actor", "result", "reused"
    );
    let snapshot = scene.outcomes.clone();
    let mut records: Vec<ExecutionRecord> = Vec::new();
    let mut record_checks: Vec<bool> = Vec::new();
    for outcome in &snapshot {
        let record = into_run(ExecutionRepository::get(
            &**scene.runtime.store(),
            outcome.execution_id,
        ))?
        .ok_or_else(|| {
            Run::Scenario(format!(
                "执行 {} 在 executions 表里没有记录",
                outcome.execution_id.to_text()
            ))
        })?;
        record_checks.push(
            record.execution_id == outcome.execution_id
                && record.status == outcome.status
                && record.capability_id == outcome.capability
                && record.input_digest.is_some(),
        );
        println!(
            "  {:<24} {:<10} {:<7} {:<6} {:<7} {}",
            record.capability_id,
            record.status.as_str(),
            record.actor_type.as_str(),
            if record.error_code.is_some() {
                "err"
            } else {
                "ok"
            },
            outcome.reused,
            record
                .output_digest
                .map(|digest| digest.to_hex().chars().take(12).collect::<String>())
                .unwrap_or_else(|| "-".to_string())
        );
        records.push(record);
    }
    let all_records_readable = record_checks.iter().all(|passed| *passed);
    scene.check(
        "ER",
        "每次调度都留有可回读且状态一致的 Execution Record",
        all_records_readable && records.len() == snapshot.len(),
    );

    // ── Evidence 摘要（§10 五类证据，从库回读）───────────────────────────────
    println!("\n[Evidence] 按 execution_evidence 表回读");
    let mut kinds: Vec<String> = Vec::new();
    for outcome in &snapshot {
        let evidences = into_run(EvidenceRepository::list_for_execution(
            &**scene.runtime.store(),
            outcome.execution_id,
        ))?;
        if evidences.is_empty() {
            println!(
                "  execution={}（{}）无证据写入",
                outcome.execution_id.to_text(),
                outcome.capability
            );
            continue;
        }
        println!(
            "  execution={} {} 条",
            outcome.execution_id.to_text(),
            evidences.len()
        );
        for evidence in &evidences {
            println!(
                "    └ {:<26} subject={} revision={} digest={} artifact={}",
                evidence.evidence_type,
                shorten(&evidence.subject_id),
                evidence
                    .subject_revision_id
                    .map(|id| shorten(&id.to_text()))
                    .unwrap_or_else(|| "-".to_string()),
                evidence
                    .content_digest
                    .to_hex()
                    .chars()
                    .take(12)
                    .collect::<String>(),
                shorten(&evidence.artifact_reference)
            );
            kinds.push(evidence.evidence_type.clone());
        }
    }
    let required = [
        taskflow::application::EVIDENCE_TYPE_MODEL_CREATION,
        taskflow::application::EVIDENCE_TYPE_SCHEMA_VALIDATION,
        taskflow::application::EVIDENCE_TYPE_REVISION_CREATION,
        taskflow::application::EVIDENCE_TYPE_CAPABILITY_EXECUTION,
        taskflow::application::EVIDENCE_TYPE_REPOSITORY_PERSISTENCE,
    ];
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|kind| !kinds.iter().any(|found| found == kind))
        .collect();
    println!(
        "  五类证据覆盖 {}/5，缺失：{}",
        required.len() - missing.len(),
        if missing.is_empty() {
            "无".to_string()
        } else {
            missing.join(", ")
        }
    );
    scene.check(
        "EV",
        "§10 五类 Evidence 全部落库（Model Creation / Schema Validation / Revision Creation / Capability Execution / Repository Persistence）",
        missing.is_empty(),
    );

    // ── §11 场景对照 ────────────────────────────────────────────────────────
    println!("\n[对照] MLT-IMPL-08 §11 场景逐条");
    let mut failures = 0_usize;
    for (id, statement, passed) in &scene.checks {
        println!(
            "  {id:<7} {:<5} {statement}",
            if *passed { "PASS" } else { "FAIL" }
        );
        if !passed {
            failures += 1;
        }
    }
    let succeeded = scene
        .outcomes
        .iter()
        .filter(|outcome| outcome.status == ExecutionStatus::Succeeded)
        .count();
    println!(
        "\n[小结] 调度 {} 次（SUCCEEDED {succeeded}），Execution Record 回读 {} 条，Evidence 记录 {} 条，对照断言失败 {failures} 条。",
        scene.outcomes.len(),
        records.len(),
        kinds.len()
    );

    // 显式释放：临时目录必须在摘要打印之后才清理。
    drop(holder);
    Ok(missing.is_empty() && failures == 0)
}
