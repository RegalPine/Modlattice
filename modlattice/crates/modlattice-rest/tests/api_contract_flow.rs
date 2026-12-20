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
use modlattice_rest::routes::{AppState, build_router_with_state};

/// 记录受理事实的确定性测试替身（与真实入口同契约，不含持久层）。
struct StubAdmission {
    entries: Mutex<HashMap<String, AdmissionStatus>>,
    next_id: Mutex<u64>,
}

impl StubAdmission {
    fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            next_id: Mutex::new(0),
        }
    }

    fn snapshot(&self, execution_id: &str) -> Option<AdmissionStatus> {
        self.entries.lock().unwrap().get(execution_id).cloned()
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
        Ok(Receipt {
            execution_id,
            status: "ACCEPTED".into(),
            capability_id: command.capability_id.clone(),
            tenant: command.tenant.clone(),
            input_ref: "a".repeat(64),
            input_digest: "a".repeat(64),
        })
    }

    fn status(&self, execution_id: &str) -> Result<AdmissionStatus, AdmissionError> {
        self.snapshot(execution_id)
            .ok_or_else(|| AdmissionError::new(AdmissionErrorKind::NotFound, "执行不存在"))
    }

    fn cancel(&self, execution_id: &str) -> Result<AdmissionStatus, AdmissionError> {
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
    let addr = serve(AppState::with_admission(admission.clone())).await;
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
    let addr = serve(AppState::with_admission(Arc::new(StubAdmission::new()))).await;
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
    let addr = serve(AppState::with_admission(admission.clone())).await;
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
