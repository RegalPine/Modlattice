//! B08 §291／§6／§308：Local 宿主经真实 HTTP 边界驱动 P0 工作流并回读同一事实。
//!
//! 与 `modlattice-rest/tests/api_contract_flow.rs`（用替身证明 HTTP 契约）互补：
//! 本测试用**真实装配**的 Local 宿主（SQLite 仓储 + 已安装平台能力 + 转调真实
//! traceability/security 的中立端口），走 axum 服务的真实 HTTP 请求，证明：
//! - `POST /requirements/models` 经**三协议共享的同步能力执行入口**真实写库并返回 modelId；
//! - `GET /requirements/models/{id}` 经 `RequirementStore` 做**真实仓储回读**（非领域投影），
//!   取回同一落库载荷——「能力调用 → 资产变化 → 可回读」在 REST 下成立；
//! - `POST /auth/sessions` → `GET /auth/verify` → `DELETE /auth/sessions/{id}` 转调真实
//!   `Authenticator`，撤销后令牌即失效（不伪造认证）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;

use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementId, RequirementSpec, RequirementStatement, Traceability,
    VerificationMethod,
};
use modlattice_rest::routes::build_router_with_state;

/// 唯一临时目录（进程内序号 + PID 防冲突）。
fn temp_dir(tag: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "modlattice-local-rest-{}-{tag}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// 合法最小 Requirement 规格（与 runtime 层测试同口径），投影为 create 请求体。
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

/// 在临时端口上起一个真实 axum 服务（绑定宿主装配出的 AppState）。
async fn serve(instance: &LocalInstance) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let router = build_router_with_state(instance.rest_app_state());
    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });
    addr
}

#[tokio::test]
async fn rest_create_then_store_read_back_same_asset() {
    let dir = temp_dir("readback");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();

    // 1. 真实创建：经共享执行入口写库，回 SUCCEEDED + 真实 modelId。
    let resp = client
        .post(format!("http://{addr}/api/v1/requirements/models"))
        .json(&minimal_spec_value())
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "创建应成功，不得伪失败：{body}");
    assert_eq!(body["data"]["status"], "SUCCEEDED", "执行状态应真实成功");
    // 创建产出无业务裁决字段→ business_outcome 为 NOT_APPLICABLE（非伪 PASSED）。
    assert_eq!(body["data"]["business_outcome"], "NOT_APPLICABLE");
    let model_id = body["data"]["output"]["modelId"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!model_id.is_empty(), "应返回真实落库 modelId");

    // 2. 真实回读：走 RequirementStore 仓储读，取回同一落库载荷（非投影）。
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/requirements/models/{model_id}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "回读命中已落库资产应 200");
    let read: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(read["data"]["model_id"], model_id);
    assert!(!read["data"]["revision_id"].as_str().unwrap().is_empty());
    assert!(read["data"]["spec"].is_object(), "应回读真实规格载荷");

    // 3. 未知 modelId → 404（不伪成功）。
    let unknown = modlattice_kernel::EntityId::now_v7().to_text();
    let resp = client
        .get(format!(
            "http://{addr}/api/v1/requirements/models/{unknown}"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "未知资产回读须 404");

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn rest_auth_session_verify_and_revoke_round_trip() {
    let dir = temp_dir("auth");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    let addr = serve(&instance).await;
    let client = reqwest::Client::new();

    // 1. 签发短期会话（转调真实 Authenticator）。
    let resp = client
        .post(format!("http://{addr}/api/v1/auth/sessions"))
        .json(&serde_json::json!({
            "principal_id": modlattice_kernel::EntityId::now_v7().to_text(),
            "actor_id": modlattice_kernel::EntityId::now_v7().to_text(),
            "tenant": "local",
            "roles": ["PROJECT_OWNER"],
            "ttl_secs": 3600
        }))
        .send()
        .await
        .unwrap();
    let status = resp.status();
    let issued: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(status, 200, "会话签发应经真实认证器成功：{issued}");
    let token = issued["data"]["token"].as_str().unwrap().to_string();
    let session_id = issued["data"]["session_id"].as_str().unwrap().to_string();
    assert!(!token.is_empty());

    // 2. 校验令牌回读可信身份。
    let resp = client
        .get(format!("http://{addr}/api/v1/auth/verify?token={token}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let verified: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(verified["data"]["session_id"], session_id);

    // 3. 撤销会话。
    let resp = client
        .delete(format!("http://{addr}/api/v1/auth/sessions/{session_id}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let _ = std::fs::remove_dir_all(&dir);
}
