//! B08 §1／§4／§5／§6：REST 契约流——真实 HTTP 请求经**可信受理入口**完成受理、
//! 轮询与取消，并回读同一事实。
//!
//! 这里的 [`ExecutionAdmission`] 是一个记录状态迁移的测试替身：它证明的是
//! **HTTP 契约**（202 + Location + 状态投影 + 错误映射），而非队列持久性——
//! 后者由 `modlattice-runtime/tests/durable_dispatch.rs` 用真实 SQLite 证明。
//! 三协议共享同一 `ExecutionAdmission` 契约，故本替身与 runtime 的
//! `DispatcherAdmission` 语义一致（受理即 ACCEPTED、取消即 REJECTED）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use modlattice_adapter_common::execution_bridge::{
    AdmissionCommand, AdmissionError, AdmissionErrorKind, AdmissionStatus, ExecutionAdmission,
    Receipt,
};
use modlattice_kernel::TenantId;
use modlattice_rest::routes::{AppState, build_router_with_state};

/// 把替身装成一个已声明宿主租户的 REST 状态（§十一 A3：无权威则作用域端点回 503）。
fn assembled_state(admission: Arc<StubAdmission>) -> AppState {
    AppState::with_admission(admission)
        .with_tenant_authority(TenantId::parse("local").expect("夹具租户合法"))
}

/// 记录受理事实的确定性测试替身（与真实入口同契约，不含持久层）。
struct StubAdmission {
    entries: Mutex<HashMap<String, AdmissionStatus>>,
    /// 受理时记录的归属租户（§十一 A3：替身同样不留无作用域入口）。
    owners: Mutex<HashMap<String, String>>,
    next_id: Mutex<u64>,
}

impl StubAdmission {
    fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            owners: Mutex::new(HashMap::new()),
            next_id: Mutex::new(0),
        }
    }

    fn snapshot(&self, execution_id: &str) -> Option<AdmissionStatus> {
        self.entries.lock().unwrap().get(execution_id).cloned()
    }

    /// 受理时记录的归属租户是否与请求租户一致（§十一 A3 作用域语义）。
    fn owns(&self, tenant: &modlattice_kernel::TenantId, execution_id: &str) -> bool {
        self.owners
            .lock()
            .unwrap()
            .get(execution_id)
            .is_some_and(|owner| owner == tenant.as_str())
    }
}

impl ExecutionAdmission for StubAdmission {
    fn accept(&self, command: &AdmissionCommand) -> Result<Receipt, AdmissionError> {
        // 契约要求：载荷过大的请求应由受理实现映射为 Overloaded；此处按长度模拟。
        let serialized = serde_json::to_string(&command.input).unwrap();
        if serialized.len() > 4096 {
            return Err(AdmissionError::new(
                AdmissionErrorKind::Overloaded,
                "载荷超预算",
            ));
        }
        let mut counter = self.next_id.lock().unwrap();
        *counter += 1;
        let execution_id = format!("exec-{}", *counter);
        let status = AdmissionStatus {
            execution_id: execution_id.clone(),
            status: "ACCEPTED".into(),
            capability_id: command.capability_id.clone(),
            capability_version: command.capability_version.clone(),
            correlation_id: command.correlation_id.clone(),
            parent_execution_id: None,
            input_digest: Some("a".repeat(64)),
            output_digest: None,
            error_code: None,
        };
        self.entries
            .lock()
            .unwrap()
            .insert(execution_id.clone(), status);
        self.owners
            .lock()
            .unwrap()
            .insert(execution_id.clone(), command.tenant.clone());
        Ok(Receipt {
            execution_id,
            status: "ACCEPTED".into(),
            capability_id: command.capability_id.clone(),
            tenant: command.tenant.clone(),
            input_ref: "a".repeat(64),
            input_digest: "a".repeat(64),
        })
    }

    fn status(
        &self,
        tenant: &modlattice_kernel::TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        // §十一 A3：替身也必须按作用域筛——否则「契约形状」测试会比真实实现宽。
        if !self.owns(tenant, execution_id) {
            return Err(AdmissionError::new(
                AdmissionErrorKind::NotFound,
                "本租户作用域内没有该执行",
            ));
        }
        self.snapshot(execution_id)
            .ok_or_else(|| AdmissionError::new(AdmissionErrorKind::NotFound, "执行不存在"))
    }

    fn cancel(
        &self,
        tenant: &modlattice_kernel::TenantId,
        execution_id: &str,
    ) -> Result<AdmissionStatus, AdmissionError> {
        if !self.owns(tenant, execution_id) {
            return Err(AdmissionError::new(
                AdmissionErrorKind::NotFound,
                "本租户作用域内没有该执行",
            ));
        }
        let mut entries = self.entries.lock().unwrap();
        let entry = entries
            .get_mut(execution_id)
            .ok_or_else(|| AdmissionError::new(AdmissionErrorKind::NotFound, "执行不存在"))?;
        entry.status = "REJECTED".into();
        entry.error_code = Some("EXECUTION_CANCELLED_BEFORE_START".into());
        Ok(entry.clone())
    }
}

/// 在临时端口上起一个真实 axum 服务，返回基址与句柄。
async fn serve(state: AppState) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router_with_state(state))
            .await
            .unwrap();
    });
    addr
}

#[tokio::test]
async fn accept_then_poll_then_cancel_reads_back_same_fact() {
    let admission = Arc::new(StubAdmission::new());
    let addr = serve(assembled_state(admission.clone())).await;
    let client = reqwest::Client::new();

    // 1. POST → 202 + execution_id + Location。
    let resp = client
        .post(format!("http://{addr}/api/v1/executions"))
        .json(&serde_json::json!({
            "capability_id": "generation.run",
            "capability_version": "1.0.0",
            "input": {"target": "app"}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 202, "异步受理必须回 202");
    assert!(
        resp.headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .unwrap()
            .starts_with("/api/v1/executions/")
    );
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"]["status"], "ACCEPTED");
    let execution_id = body["data"]["execution_id"].as_str().unwrap().to_string();

    // 2. GET 轮询 → 200，状态仍是受理态（回读同一事实）。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"]["status"], "ACCEPTED");
    assert_eq!(body["data"]["execution_id"], execution_id);
    assert!(!body["data"]["input_digest"].is_null(), "应回读产物引用");

    // 3. POST cancel → 200，回读 REJECTED（执行前取消）。
    let resp = client
        .post(format!(
            "http://{addr}/api/v1/executions/{execution_id}/cancel"
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"]["status"], "REJECTED");
    assert_eq!(
        body["data"]["error_code"],
        "EXECUTION_CANCELLED_BEFORE_START"
    );

    // 4. 再 GET → 仍是取消后的事实（一致回读）。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .await
        .unwrap();
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["data"]["status"], "REJECTED");
    assert_eq!(
        admission.snapshot(&execution_id).unwrap().status,
        "REJECTED"
    );
}

#[tokio::test]
async fn unknown_execution_returns_404() {
    let addr = serve(assembled_state(Arc::new(StubAdmission::new()))).await;
    let resp = reqwest::Client::new()
        .get(format!("http://{addr}/api/v1/executions/does-not-exist"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404, "未知执行须 404，不得伪成功");
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error_code"], "RESOURCE_NOT_FOUND");
}

#[tokio::test]
async fn overload_maps_to_503_without_fake_accepted() {
    let admission = Arc::new(StubAdmission::new());
    let addr = serve(assembled_state(admission.clone())).await;
    let big = serde_json::json!({"blob": "x".repeat(5000)});
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/v1/executions"))
        .json(&serde_json::json!({
            "capability_id": "generation.run",
            "input": big
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 503, "过载须可重试状态码，不得回 202");
    // 拒绝不留任何虚假受理。
    assert!(
        admission.entries.lock().unwrap().is_empty(),
        "过载不得创建虚假 ACCEPTED"
    );
}

#[tokio::test]
async fn unassembled_state_still_returns_503() {
    // 装配与未装配的区别：未注入入口时仍一律 503（B08 纪律：不伪成功）。
    let addr = serve(AppState::new()).await;
    let resp = reqwest::Client::new()
        .post(format!("http://{addr}/api/v1/executions"))
        .json(&serde_json::json!({"capability_id": "x", "input": {}}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 503);
    let body: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE");
}

/// §十一 A3：请求头 `x-tenant` 属客户端自报，不得成为租户权威。
///
/// 负例要证的不是「头被读到了」，而是**头没有改变任何结论**：宿主权威是 `local`，
/// 客户端声称 `acme` 时受理仍归 `local`（否则轮换头部就能绕过按租户在飞预算），
/// 且宿主作用域内仍能回读到它（否则就是把自己的行筛没了）。
#[tokio::test]
async fn forged_tenant_header_does_not_move_the_execution() {
    let admission = Arc::new(StubAdmission::new());
    let addr = serve(assembled_state(admission.clone())).await;
    let client = reqwest::Client::new();

    let resp = client
        .post(format!("http://{addr}/api/v1/executions"))
        .header("x-tenant", "acme")
        .json(&serde_json::json!({
            "capability_id": "generation.run",
            "input": {"target": "app"}
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 202, "自报头不得影响受理本身");
    let body: serde_json::Value = resp.json().await.unwrap();
    let execution_id = body["data"]["execution_id"].as_str().unwrap().to_string();

    // 归属仍是宿主租户：替身里记的就是受理时实际下发的租户。
    assert_eq!(
        admission
            .owners
            .lock()
            .unwrap()
            .get(&execution_id)
            .map(String::as_str),
        Some("local"),
        "x-tenant 不得改写执行归属"
    );

    // 宿主作用域内回读同一事实（200），带同样自报头也不被筛掉。
    let resp = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .header("x-tenant", "acme")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "自己的行必须仍能在自己作用域读到");
}

/// §十一 A3：宿主未声明租户权威时，作用域端点一律 503。
///
/// 这是「不留无作用域旁路」的反面证明：端口已注入、受理入口已注入，但没有任何
/// 可信租户可用时，宁可拒绝服务，也不返回全库结果。
#[tokio::test]
async fn scoped_reads_are_unavailable_without_a_tenant_authority() {
    let admission = Arc::new(StubAdmission::new());
    // 只注入受理入口，故意不注入宿主租户权威。
    let addr = serve(AppState::with_admission(admission.clone())).await;
    let client = reqwest::Client::new();

    // 先拿到一条真实存在的执行 ID（POST 同样无权威 → 503，故直接从替身造）。
    let command = AdmissionCommand {
        capability_id: "generation.run".into(),
        capability_version: "1.0.0".into(),
        tenant: "local".into(),
        actor_id: "a".into(),
        workspace_id: "w".into(),
        correlation_id: "c".into(),
        idempotency_key: None,
        input: serde_json::json!({}),
    };
    let receipt = admission.accept(&command).unwrap();

    for path in [
        format!("/api/v1/executions?{}", "page=1"),
        format!("/api/v1/executions/{}", receipt.execution_id),
        format!("/api/v1/executions/{}/logs", receipt.execution_id),
    ] {
        let resp = client
            .get(format!("http://{addr}{path}"))
            .header("x-tenant", "acme")
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 503, "{path}：无权威不得退化成全库可读");
        let body: serde_json::Value = resp.json().await.unwrap();
        assert_eq!(body["error_code"], "RESOURCE_UNAVAILABLE", "{path}");
    }

    let cancelled = client
        .post(format!(
            "http://{addr}/api/v1/executions/{}/cancel",
            receipt.execution_id
        ))
        .header("x-tenant", "acme")
        .send()
        .await
        .unwrap();
    assert_eq!(cancelled.status(), 503, "无权威同样不得代他人取消");
}
