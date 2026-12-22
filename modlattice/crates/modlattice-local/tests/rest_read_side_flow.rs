//! B11 剩余 §1／§2：Local 宿主的列表／详情／日志／审批端点接线取证。
//!
//! 与 `modlattice-rest/tests/api_contract_flow.rs`（替身证明 HTTP 契约形状）互补：
//! 本测试用**真实装配**的宿主（SQLite 仓储 + 已安装平台能力 + `ReadModelPorts`），
//! 经真实 HTTP 边界证明：
//! - 能力调用写入的执行／资产，能经 `GET /executions`、`GET /executions/{id}/logs`、
//!   `GET /models`、`GET /models/{id}` 回读到**同一事实**（同一 ID、同一状态、同一修订）；
//! - `approvals` 端点不再回 503，而是转调单库 `approvals` 表：按审批人可见、
//!   他人不可见、决定权属于记录指定的审批人、已决记录不可改写；
//! - 非法查询参数与缺必填参数一律回统一 `ErrorResponse` 契约体（不再是纯文本 400）；
//! - 未知身份回 404，不以空对象冒充成功读取；
//! - 生成读侧不止负例：平台生成端口落库的真实 `generation_records` 能按项目作用域
//!   列表、详情与差异回读出同一行（主计划阶段 2 · C8 生成段）。
//!
//! §十一 A3 补上的判据：同一个物理库上换一份租户权威，列不到、读不到、也取消
//! 不了别人的执行；而已验证会话的租户优先于宿主权威，客户端自报 `x-tenant` 不参与判定。
//!
//! 这里的断言刻意不用「端点返回 200」代替「返回了库里的那一行」——前者只证明路由存在。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;

use modlattice_kernel::{ProjectId, TenantId, Timestamp};
use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_prototype::category::PrototypeCategory;
use modlattice_prototype::identity::definition::PrototypeName;
use modlattice_prototype::{PrototypeDefinition, PrototypeLifecycleStatus, PrototypeVersion};
use modlattice_repository::{
    ApprovalRecord, ApprovalRepository, GenerationRecord, GenerationRepository,
    ProjectLifecycleStatusRecord, ProjectRecord, PrototypeRegistryRepository,
    PrototypeVersionRecord,
};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};
use modlattice_rest::routes::{AppState, build_router_with_state};
use modlattice_storage_sqlite::SqliteStore;

/// 唯一临时目录（进程内序号 + PID 防冲突）。
fn temp_dir(tag: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "modlattice-local-read-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// 合法最小 Requirement 规格（与 `rest_genuine_flow.rs` 同口径）。
fn minimal_spec_value() -> serde_json::Value {
    let actor = Actor::new(ActorKind::HumanUser, "客户", None).unwrap();
    let behavior = Behavior::new("客户", "订单", "查询", None).unwrap();
    let ac = AcceptanceCriterion::new(
        "ac-1",
        "查询响应可观察",
        VerificationMethod::Test,
        "P95 ≤ 500ms",
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .unwrap();
    RequirementSpec::builder(RequirementId::generate())
        .category(RequirementCategory::Functional)
        .statement(
            RequirementStatement::new("查询订单", "系统应允许客户按订单号查询订单状态").unwrap(),
        )
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(Traceability::with_sources(vec!["doc-001#s2".into()]).unwrap())
        .build()
        .unwrap()
        .to_value()
}

async fn serve(instance: &LocalInstance) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = build_router_with_state(instance.rest_app_state());
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    addr
}

/// 在临时端口上起一个指定 [`AppState`] 的服务（§十一 A3：同一库上跑另一个租户权威）。
async fn serve_state(state: AppState) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = build_router_with_state(state);
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    addr
}

fn assembled(tag: &str) -> (std::path::PathBuf, LocalInstance) {
    let dir = temp_dir(tag);
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    (dir, instance)
}

/// 经宿主创建一条需求资产，返回 (model_id, revision_id, execution_id)。
async fn create_requirement(
    client: &reqwest::Client,
    addr: SocketAddr,
) -> (String, String, String) {
    let resp = client
        .post(format!("http://{addr}/api/v1/requirements/models"))
        .json(&minimal_spec_value())
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "创建应真实成功：{body}");
    let execution_id = body["data"]["execution_id"].as_str().unwrap().to_string();
    let model_id = body["data"]["output"]["modelId"]
        .as_str()
        .unwrap()
        .to_string();
    let revision_id = body["data"]["output"]["revisionId"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    (model_id, revision_id, execution_id)
}

#[tokio::test]
async fn execution_list_and_logs_read_back_the_same_fact() {
    let (dir, instance) = assembled("executions");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let (_model_id, _revision_id, execution_id) = create_requirement(&client, addr).await;

    // 1. 列表页必须包含刚创建的那条执行，且状态／能力与详情端点一致。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/executions?page=1&page_size=50"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "已接线端点不应再回 503");
    let list: serde_json::Value = resp.json().await.unwrap();
    let items = list["items"].as_array().unwrap();
    let row = items
        .iter()
        .find(|item| item["id"] == execution_id.as_str())
        .unwrap_or_else(|| panic!("列表应包含刚创建的执行 {execution_id}：{list}"));
    assert_eq!(
        row["capability_id"], "requirement.model.create",
        "列表投影的能力名应来自真实执行记录"
    );

    // 2. 详情端点回读同一事实（同一 ID、同一状态）。
    let detail: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(detail["data"]["execution_id"], execution_id);
    assert_eq!(
        detail["data"]["status"], row["status"],
        "列表与详情必须投影同一状态，不能一处实时一处快照"
    );

    // 3. 总数为真实计数（executions 端口带 COUNT），不是本页长度推算的伪值。
    let total = list["pagination"]["total_count"]
        .as_u64()
        .expect("执行列表应给出真实总数");
    assert!(total >= 1, "至少包含本次执行：{list}");

    // 4. 日志端点分页返回，且每条都指向该执行（B08 §2：只报摘要不报正文）。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/executions/{execution_id}/logs?page=1&page_size=50"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let logs: serde_json::Value = resp.json().await.unwrap();
    let entries = logs["items"].as_array().unwrap();
    assert!(
        !entries.is_empty(),
        "已落库执行必有事实条目，不得返回空数组冒充：{logs}"
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry["message"].as_str().unwrap().contains(&execution_id)),
        "日志条目只能描述该执行自身：{logs}"
    );

    // 5. 未知执行的日志回 404，不当成「无日志」返回空页。
    let unknown = modlattice_kernel::EntityId::now_v7().to_text();
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{unknown}/logs"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "未知执行不得伪装成空日志");

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn model_list_and_detail_read_back_created_asset() {
    let (dir, instance) = assembled("models");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let (model_id, revision_id, _execution_id) = create_requirement(&client, addr).await;

    // 1. 列表包含刚创建的模型，且修订指针与创建响应一致（同一事实的两个投影）。
    let list: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/models?page=1&page_size=50"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let row = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == model_id.as_str())
        .unwrap_or_else(|| panic!("模型列表应包含 {model_id}：{list}"));
    assert_eq!(row["revision_count"].as_u64().unwrap(), 1);
    if !revision_id.is_empty() {
        assert_eq!(
            row["current_revision_id"].as_str().unwrap(),
            revision_id,
            "列表的修订指针应等于创建响应返回的修订"
        );
    }
    // 旧契约里的 `version` 字段在仓储侧无来源，已删除而非补空串。
    assert!(
        row.get("version").is_none(),
        "模型列表不得再暴露无来源的 version 字段：{row}"
    );

    // 2. 详情回读真实内容（非占位对象）。
    let detail: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/models/{model_id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(detail["data"]["id"], model_id);
    assert!(detail["data"]["content"].is_object());
    assert!(
        detail["data"]["validation_status"] != "PASSED",
        "未经真实验证不得报 PASSED：{}",
        detail["data"]["validation_status"]
    );

    // 3. 未知模型 404。
    let unknown = modlattice_kernel::EntityId::now_v7().to_text();
    let resp = client
        .get(format!("http://{addr}/api/v1/models/{unknown}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);

    let _ = std::fs::remove_dir_all(&dir);
}

/// 待决审批记录（绑定六要素，`is_bound()` 口径与仓储测试一致）。
fn pending_approval(approval_id: &str, approver: &str) -> ApprovalRecord {
    ApprovalRecord {
        approval_id: approval_id.to_string(),
        requester_id: "requester-1".to_string(),
        approver_id: approver.to_string(),
        decision: "PENDING".to_string(),
        execution_id: Some("EXEC-APPROVAL".to_string()),
        delegation_id: Some("DLG-1".to_string()),
        created_at: "2026-12-21T00:00:00Z".to_string(),
        decided_at: None,
        decided_by: None,
        subject: Some("actor-1".to_string()),
        operation: Some("generation.run".to_string()),
        workspace_id: Some("ws-1".to_string()),
        project_id: Some("prj-1".to_string()),
        input_digest: Some("sha256:input".to_string()),
        expires_at: Some("2027-01-01T00:00:00Z".to_string()),
    }
}

#[tokio::test]
async fn approvals_endpoints_are_wired_to_the_single_database() {
    let (dir, instance) = assembled("approvals");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();

    // 审批记录由单库 `approvals` 表承载（B10 作废后不再依赖其它进程来源）。
    let store = SqliteStore::open(&dir).unwrap();
    ApprovalRepository::create(&store, &pending_approval("apr-host-1", "approver-owner")).unwrap();
    ApprovalRepository::create(&store, &pending_approval("apr-host-2", "approver-other")).unwrap();

    // 1. 按审批人列出：只回自己的待办，他人记录不泄露。
    let mine: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/approvals?principal=approver-owner"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let views = mine["data"].as_array().unwrap();
    assert_eq!(views.len(), 1, "只应看到指派给自己的审批：{mine}");
    assert_eq!(views[0]["approval_id"], "apr-host-1");
    assert_eq!(views[0]["operation"], "generation.run");
    assert_eq!(views[0]["status"], "PENDING");
    assert!(
        views[0]["decided_by"].is_null(),
        "未裁决不得伪造决定主体：{}",
        views[0]["decided_by"]
    );

    // 2. 非指定审批人查不到该记录。
    let other: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/approvals?principal=approver-x"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        other["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|view| view["approval_id"] != "apr-host-1"),
        "别人的审批不得出现在此列表：{other}"
    );

    // 3. 非指定审批人无权裁决（决定权属于记录本身，不属于自报身份）。
    let resp = client
        .post(format!(
            "http://{addr}/api/v1/approvals/apr-host-1/decision"
        ))
        .json(&serde_json::json!({"decision": "APPROVED", "principal": "approver-x"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403, "越权裁决须拒绝");

    // 4. 指定审批人裁决成功并留痕 decided_by。
    let resp = client
        .post(format!(
            "http://{addr}/api/v1/approvals/apr-host-1/decision"
        ))
        .json(&serde_json::json!({"decision": "APPROVED", "principal": "approver-owner"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "指定审批人应能裁决");
    let decided: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(decided["data"]["status"], "APPROVED");
    assert_eq!(decided["data"]["decided_by"], "approver-owner");

    // 5. 已决记录不可改写（CAS 未命中报冲突，不是静默成功）。
    let resp = client
        .post(format!(
            "http://{addr}/api/v1/approvals/apr-host-1/decision"
        ))
        .json(&serde_json::json!({"decision": "REJECTED", "principal": "approver-owner"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409, "历史批准是审计事实，不得重复裁决");

    // 6. 未知审批 404（证明请求真的到了库里，而非占位分支）。
    let resp = client
        .post(format!(
            "http://{addr}/api/v1/approvals/apr-missing/decision"
        ))
        .json(&serde_json::json!({"decision": "APPROVED", "principal": "approver-owner"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);

    let _ = std::fs::remove_dir_all(&dir);
}

/// 断言响应是统一 `ErrorResponse` 契约体（B11 剩余 §2）。
async fn assert_contract_error(
    resp: reqwest::Response,
    expected_status: u16,
    expected_code: &str,
    needle: &str,
) {
    let status = resp.status().as_u16();
    assert_eq!(
        status, expected_status,
        "应回 {expected_status}，实得 {status}"
    );
    // 关键：错误体必须是 JSON，不能再是 text/plain 裸文本。
    let content_type = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    assert!(
        content_type.starts_with("application/json"),
        "错误响应须走统一契约体，实得 content-type={content_type}"
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error_code"], expected_code, "稳定码须一致：{body}");
    assert!(
        body["message"].as_str().unwrap().contains(needle),
        "须保留可诊断原因（含 {needle}）：{body}"
    );
}

#[tokio::test]
async fn illegal_query_params_return_the_contract_error_body() {
    let (dir, instance) = assembled("bad-query");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();

    // 1. 非数值／符号非法的分页参数：过去回纯文本 400，现须回 INVALID_ARGUMENT 契约体。
    // 注意只断言「无法读出一个整数」的情形；page=0 与 page_size 越界属于
    // `PaginationParams::page()／page_size()` 已文档化的夹取（见下方单独取证）。
    for query in [
        "page=abc",
        "page_size=-1",
        "page=1.5",
        "page=99999999999999",
    ] {
        let resp = client
            .get(format!("http://{addr}/api/v1/executions?{query}"))
            .send()
            .await
            .unwrap();
        assert_contract_error(resp, 400, "INVALID_ARGUMENT", "分页参数").await;
    }

    // 1b. 夹取行为得是真的：页码 0 读作首页，超上界的页大小钉在上界，
    //     而不是静默丢弃参数后报未知页码。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/executions?page=0&page_size=100000"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let clamped: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(
        clamped["pagination"]["page"], 1,
        "page=0 应读作首页：{clamped}"
    );
    assert!(
        clamped["pagination"]["page_size"].as_u64()
            == Some(u64::from(modlattice_rest::pagination::MAX_PAGE_SIZE)),
        "page_size 越界须钉在上界，不得无限制拉取：{}",
        clamped["pagination"]["page_size"]
    );

    // 2. 状态过滤词表外取值：不能当成「无过滤」返回全量。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/executions?status=NOT_A_STATE"
        ))
        .send()
        .await
        .unwrap();
    assert_contract_error(resp, 400, "INVALID_ARGUMENT", "词表").await;

    // 3. 未接线的过滤参数显式拒绝，而非静默忽略。
    let resp = client
        .get(format!("http://{addr}/api/v1/prototypes?platform=web"))
        .send()
        .await
        .unwrap();
    assert_contract_error(resp, 400, "INVALID_ARGUMENT", "平台").await;

    // 4. 缺必填作用域参数：拒绝而不是无条件全表读。
    let resp = client
        .get(format!("http://{addr}/api/v1/schemas"))
        .send()
        .await
        .unwrap();
    assert_contract_error(resp, 400, "INVALID_ARGUMENT", "模型类型").await;
    let resp = client
        .get(format!("http://{addr}/api/v1/generations"))
        .send()
        .await
        .unwrap();
    assert_contract_error(resp, 400, "INVALID_ARGUMENT", "项目").await;

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn unknown_ids_return_not_found_instead_of_empty_success() {
    let (dir, instance) = assembled("not-found");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let unknown = modlattice_kernel::EntityId::now_v7().to_text();

    for path in [
        format!("/api/v1/projects/{unknown}"),
        format!("/api/v1/models/{unknown}"),
        format!("/api/v1/schemas/{unknown}"),
        format!("/api/v1/prototypes/{unknown}"),
        format!("/api/v1/generations/{unknown}"),
        format!("/api/v1/generations/{unknown}/diff"),
        format!("/api/v1/executions/{unknown}"),
    ] {
        let resp = client
            .get(format!("http://{addr}{path}"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            404,
            "{path} 未知身份应 404，不得回 null 冒充成功"
        );
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error_code"], "RESOURCE_NOT_FOUND", "{body}");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// 造一条真实 Project 行（`generation_records.project_id` 受 FK 约束，索引不得指向虚构归属）。
///
/// 写全限定而不 `use ProjectRepository`：该 trait 与 `PrototypeRegistryRepository` 同有
/// `update_lifecycle_status`，导入会让本文件已有的原型发布调用陷于歧义（E0034）。
fn insert_project(store: &SqliteStore, name: &str) -> ProjectId {
    let now = Timestamp::now_utc();
    modlattice_repository::ProjectRepository::insert(
        store,
        &ProjectRecord {
            project_id: ProjectId::generate(),
            name: name.to_string(),
            description: "生成读侧回录取证的项目行".into(),
            lifecycle_status: ProjectLifecycleStatusRecord::Active,
            primary_model_id: None,
            active_baseline_id: None,
            workspace_id: None,
            created_at: now,
            updated_at: now,
        },
    )
    .unwrap()
    .project_id
}

/// 主计划阶段 2 · C8 生成段：平台生成端口写下的真实记录必须能经 REST 读侧端点回读**同一事实**。
///
/// 此前的生成读侧只有两条拒绝路径的正控（缺作用域→400、未知 ID→404），没有一条正例证明
/// `generation_records` 里真有一行时端点回的就是那一行。生成**写侧** REST 端点（`POST
/// /generations/plan|run`）仍是未裁决的 503 存根，本用例不伪造也不绕过它：它经平台仓储端口
/// （与生产生成路径同一个 `GenerationRepository::save_record`）落库，再走真实 HTTP 回读。
/// 浏览器侧的真跑取证见 `B12-evidence.md`「C8」节。
#[tokio::test]
async fn generation_records_written_by_the_platform_port_read_back_through_rest() {
    let (dir, instance) = assembled("generation-readback");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let store = SqliteStore::open(&dir).unwrap();
    let project_id = insert_project(&store, "生成读侧回读归属项目");
    let now = Timestamp::now_utc();

    GenerationRepository::save_record(
        &store,
        &GenerationRecord {
            request_id: "gen-readback-1".into(),
            project_id,
            plan_hash: "plan-hash-readback-1".into(),
            success: true,
            written_paths: vec!["src/domain/mod.rs".into(), "README.md".into()],
            skipped_paths: vec!["frontend/src/App.tsx".into()],
            errors: Vec::new(),
            journal_ref: Some(".modlattice/generation-journal.jsonl".into()),
            recorded_at: now,
        },
    )
    .unwrap();

    // 1. 列表按项目作用域回真实那一行（不是 503，也不是空表冒充）。
    let list: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/generations?project_id={project_id}"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "列表应含刚落库的那条：{list}");
    assert_eq!(items[0]["id"], "gen-readback-1");
    assert_eq!(items[0]["project_id"], project_id.to_text());
    assert_eq!(
        items[0]["status"], "SUCCEEDED",
        "success=true 不得投影成 FAILED"
    );

    // 2. 详情回同一个 plan_hash 与 journal 指针：DB 索引与 JSONL 主记录同源。
    let detail: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/generations/gen-readback-1"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        detail["data"]["plan_hash"], "plan-hash-readback-1",
        "{detail}"
    );
    assert_eq!(
        detail["data"]["journal_ref"], ".modlattice/generation-journal.jsonl",
        "详情必须把 DB 索引指回 JSONL 主记录：{detail}"
    );

    // 3. 差异逐条由已落库的写入／跳过路径构成：written→UPDATED，skipped→UNCHANGED。
    let diff: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/generations/gen-readback-1/diff"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let actions: Vec<(&str, &str)> = diff["data"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| {
            (
                file["path"].as_str().unwrap(),
                file["action"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        actions,
        vec![
            ("src/domain/mod.rs", "UPDATED"),
            ("README.md", "UPDATED"),
            ("frontend/src/App.tsx", "UNCHANGED"),
        ],
        "差异条目必须逐条来自落库路径，不按目录重新比对：{diff}"
    );

    // 4. 项目作用域是真过滤：另一个真项目看不到别人的生成记录（也不得 404）。
    let other = insert_project(&store, "无关项目");
    let empty: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/generations?project_id={other}"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        empty["items"].as_array().unwrap().len(),
        0,
        "按别的项目检索应为空：{empty}"
    );
    assert_eq!(empty["pagination"]["total_count"], 0);

    let _ = std::fs::remove_dir_all(&dir);
}

/// §十一 A3：真实 HTTP 边界上的跨租户越权门禁（同一物理库，不同租户权威）。
///
/// 这里不用替身：`storage-sqlite/tests/tenant_scope_gate.rs` 证明 SQL 侧筛得对，
/// 本用例证明**协议栈整条链**都走的是那条路——控制器把作用域传给端口、端口下推到
/// SQLite。三段判据缺一不可：
///
/// 1. 前提：宿主权威（local）读得到刚创建的执行（否则下面的拒绝是假阳性）；
/// 2. 换一份宿主权威（globex）打到同一个库：列表为空、详情/日志/取消一律 404，
///    且 404 与「不存在」同形，不泄露「这行在别人名下」；
/// 3. 已验证会话携带的租户优先于宿主权威，而客户端自报的 `x-tenant` 不参与判定
///    ——这正是 A3 修掉的越权根因（旧实现直接读该头并默认 "local"）。
#[tokio::test]
async fn execution_reads_stop_at_the_tenant_boundary() {
    let (dir, instance) = assembled("tenant-boundary");
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let (_model_id, _revision_id, execution_id) = create_requirement(&client, addr).await;

    // 1. 前提：宿主权威下这条执行确实可读、可列。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "本租户应读到自己刚写的执行");

    let list: serde_json::Value = client
        .get(format!(
            "http://{addr}/api/v1/executions?page=1&page_size=50"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(
        list["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == execution_id.as_str()),
        "宿主权威下列表应包含该执行：{list}"
    );

    // 2. 同一份端口、另一租户权威：读得到 200，但内容为空——不是 503 也不是错误。
    let foreign_addr = serve_state(
        instance
            .rest_app_state()
            .with_tenant_authority(TenantId::parse("globex").unwrap()),
    )
    .await;
    let foreign_list: serde_json::Value = client
        .get(format!(
            "http://{foreign_addr}/api/v1/executions?page=1&page_size=50"
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        foreign_list["items"].as_array().unwrap().len(),
        0,
        "他租权威不得看到本地宿主写入的执行：{foreign_list}"
    );
    assert_eq!(
        foreign_list["pagination"]["total_count"].as_u64(),
        Some(0),
        "总数也要随作用域收缩，不得把他人行数报出去：{foreign_list}"
    );

    for (method, path) in [
        ("GET", format!("/api/v1/executions/{execution_id}")),
        ("GET", format!("/api/v1/executions/{execution_id}/logs")),
        ("POST", format!("/api/v1/executions/{execution_id}/cancel")),
    ] {
        let request = match method {
            "GET" => client.get(format!("http://{foreign_addr}{path}")),
            _ => client
                .post(format!("http://{foreign_addr}{path}"))
                .json(&serde_json::json!({"capability_id": "requirement.model.create"})),
        };
        let resp = request.send().await.unwrap();
        assert_eq!(
            resp.status(),
            404,
            "{method} {path} 跨租户必须 404（与不存在同形，不泄露存在性）"
        );
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error_code"], "RESOURCE_NOT_FOUND", "{body}");
    }

    // 3. 已验证会话的租户压过宿主权威：拿 local 会话仍能读到，拿 globex 会话读不到。
    let session = |tenant: &str| {
        let client = client.clone();
        let tenant = tenant.to_string();
        async move {
            let resp = client
                .post(format!("http://{addr}/api/v1/auth/sessions"))
                .json(&serde_json::json!({
                    "principal_id": modlattice_kernel::EntityId::now_v7().to_text(),
                    "actor_id": modlattice_kernel::EntityId::now_v7().to_text(),
                    "tenant": tenant,
                    "roles": ["PROJECT_OWNER"],
                    "ttl_secs": 3600,
                }))
                .send()
                .await
                .unwrap();
            assert_eq!(resp.status(), 200, "会话签发应经真实认证器成功");
            let issued: serde_json::Value = resp.json().await.unwrap();
            issued["data"]["token"].as_str().unwrap().to_string()
        }
    };
    let local_token = session("local").await;
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .bearer_auth(&local_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "本租户会话应读得到本租户的执行");

    let foreign_token = session("globex").await;
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .bearer_auth(&foreign_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        404,
        "会话租户与归属不符时必须拒读，宿主权威不得被拿来放行"
    );

    // 自报头无效：带 globex 会话 + `x-tenant: local` 仍读不到（旧实现在这里越权）。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .bearer_auth(&foreign_token)
        .header("x-tenant", "local")
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        404,
        "客户端自报 x-tenant 不得改变作用域判定（A3 修的正是这一条）"
    );

    // 无会话但带自报头：作用域仍取宿主权威（local），说明头确实被忽略了。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .header("x-tenant", "globex")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "宿主权威不因自报头而收窄成他租");

    let _ = std::fs::remove_dir_all(&dir);
}

/// §十一 A7：Registry 侧包检索与获取经真实 HTTP 回读服务端权威状态。
///
/// 三段判据缺一就回到「Manifest 自述冒充权威」的老路：
/// 1. 未发布（VALIDATED）的版本行检索得到，但 `usable_for_generation=false`——
///    端点不把「已验证」美化成「已发布」（ARCH-008 §6.3：只有 PUBLISHED 可作生成输入）；
/// 2. `publish_version` 后同一坐标回读为 PUBLISHED，`package_hash` 与登记值逐字符
///    一致——调用方拿到的就是可用于摘要比对的凭据（MLT-ARCH-008 §8.6）；
/// 3. 详情端点与包端点必须给同一份权威事实，未登记的坐标回 404 契约体。
#[tokio::test]
async fn prototype_package_readback_reports_registry_authority() {
    let (dir, instance) = assembled("prototype-package");
    let store = SqliteStore::open(&dir).unwrap();
    let now = modlattice_kernel::Timestamp::now_utc();
    let definition = PrototypeDefinition::create(
        modlattice_kernel::PrototypeId::generate(),
        PrototypeName::new("com.example.rest-proto").unwrap(),
        "REST 包检索取证用",
        PrototypeCategory::Application,
        now,
    );
    let id = definition.prototype_id().to_text();
    store.save_definition(&definition).unwrap();
    let digest = format!("{:0>64}", "cafe1234");
    store
        .save_version(&prototype_version(
            &id,
            "1.0.0",
            PrototypeLifecycleStatus::Validated,
            &digest,
        ))
        .unwrap();

    let addr = serve(&instance).await;
    let client = reqwest::Client::new();
    let package_path = format!("/api/v1/prototypes/{id}/versions/1.0.0/package");

    // 1. 定义行还停在 DRAFT：权威验证未成立，发布入口必须拦下。
    let err = store
        .publish_version(&id, "1.0.0", now)
        .expect_err("服务端验证未成立不得发布");
    assert_eq!(err.as_str(), "Conflict");
    let body: serde_json::Value = client
        .get(format!("http://{addr}{package_path}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(body["data"]["release_status"], "VALIDATED", "{body}");
    assert_eq!(
        body["data"]["usable_for_generation"], false,
        "未发布的版本不得被报成可用于生成"
    );
    assert!(
        body["data"]["published_at"].is_null(),
        "未发布不应有发布时间：{body}"
    );

    // 2. 先把验证事实落到定义行，再发布版本行，最后推进定义行到 PUBLISHED。
    for next in [
        PrototypeLifecycleStatus::Validating,
        PrototypeLifecycleStatus::Validated,
    ] {
        store.update_lifecycle_status(&id, next, now).unwrap();
    }
    let published = store.publish_version(&id, "1.0.0", now).unwrap();
    assert_eq!(
        published.release_status,
        PrototypeLifecycleStatus::Published
    );
    store
        .update_lifecycle_status(&id, PrototypeLifecycleStatus::Published, now)
        .unwrap();

    let body: serde_json::Value = client
        .get(format!("http://{addr}{package_path}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(body["data"]["prototype_id"], id, "{body}");
    assert_eq!(body["data"]["version"], "1.0.0", "{body}");
    assert_eq!(body["data"]["release_status"], "PUBLISHED", "{body}");
    assert_eq!(
        body["data"]["package_hash"], digest,
        "包摘要必须是 Registry 登记值，否则装载无从比对"
    );
    assert_eq!(body["data"]["usable_for_generation"], true, "{body}");
    assert!(
        body["data"]["published_at"]
            .as_str()
            .is_some_and(|text| !text.is_empty()),
        "发布后须回读出发布时间：{body}"
    );

    // 3. 详情端点与包端点不得互相矛盾。
    let detail: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/prototypes/{id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(detail["data"]["status"], "PUBLISHED", "{detail}");
    assert_eq!(
        detail["data"]["versions"][0]["package_hash"], digest,
        "{detail}"
    );
    assert_eq!(
        detail["data"]["versions"][0]["release_status"], "PUBLISHED",
        "同一版本在两个端点上必须是同一权威状态"
    );

    // 4. 未登记的版本坐标：404 契约体，不回空对象。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/prototypes/{id}/versions/9.9.9/package"
        ))
        .send()
        .await
        .unwrap();
    assert_contract_error(resp, 404, "RESOURCE_NOT_FOUND", "包记录").await;

    let _ = std::fs::remove_dir_all(&dir);
}

/// 构造一条版本行（包引用与 Manifest 引用均为包内相对路径）。
fn prototype_version(
    prototype_id: &str,
    version: &str,
    status: PrototypeLifecycleStatus,
    package_hash: &str,
) -> PrototypeVersionRecord {
    let now = modlattice_kernel::Timestamp::now_utc();
    PrototypeVersionRecord {
        prototype_id: prototype_id.to_string(),
        version: PrototypeVersion::parse(version).unwrap(),
        manifest_ref: "manifest.yaml".to_string(),
        package_ref: "package".to_string(),
        content_ref: None,
        package_hash: package_hash.to_string(),
        release_status: status,
        published_at: matches!(status, PrototypeLifecycleStatus::Published).then(|| now),
        created_at: now,
    }
}
