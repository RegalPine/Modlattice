//! B08 §308：真实 CLI 子进程与 REST 请求经**同一宿主可信入口**完成相同操作并回读同一事实。
//!
//! 与 `rest_genuine_flow.rs`（REST 侧自证）互补，本测试证明 CLI 已按 §6／§300
//! 接入真实应用服务：
//! - `modlattice execution run` 子进程 POST `/executions` 得 **202 回执**（真实受理），
//!   随后**直接 REST** `GET /executions/{id}` 回读到同一 `execution_id`／能力／关联链；
//! - 再经 `modlattice execution inspect` 子进程回读同一事实（三协议同一入口，§5）；
//! - `modlattice execution cancel` 子进程落「执行前取消」（§4），REST 回读为 `REJECTED`；
//! - 已接线的读侧则如实回 404／400（B11 剩余 §1 接线后的口径变更，见下方用例）；
//! - FVP4-01 后 `model validate` 已接真实 `model.verify.formal` 能力入口（三入口同源），
//!   未提供义务时诚实回 `NOT_EXECUTED`，`valid` 只反映工程符合性（绝不等于 PROVED）。
//!
//! 服务器运行在**独立线程 + 专用 runtime** 上，测试主体用阻塞式 `reqwest` 与
//! `std::process` 驱动，避免单线程 tokio 被阻塞导致服务停摆。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::net::SocketAddr;
use std::process::Command;

use modlattice_local::assembly::{LocalAssemblyConfig, LocalInstance};
use modlattice_rest::routes::build_router_with_state;

/// 唯一临时目录（进程内序号 + PID 防冲突）。
fn temp_dir(tag: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!(
        "modlattice-local-cli-parity-{tag}-{n}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// 在独立线程 + 专用 runtime 上起真实 axum 服务，返回监听地址。
fn spawn_server(instance: &LocalInstance) -> SocketAddr {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    std_listener.set_nonblocking(true).unwrap();
    let addr = std_listener.local_addr().unwrap();
    let router = build_router_with_state(instance.rest_app_state());
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(std_listener).unwrap();
            axum::serve(listener, router).await.unwrap();
        });
    });
    addr
}

/// 解析同工作区构建出的 `modlattice` CLI 二进制路径。
///
/// `CARGO_BIN_EXE_<name>` 仅对**本包自带** bin 测试可见，跨包不可用；
/// 故从当前测试可执行文件反推 `target/<profile>/modlattice`（门禁以
/// `cargo test --workspace` 先构建全部 bin）。
fn cli_binary() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    let profile_dir = exe
        .ancestors()
        .nth(2)
        .expect("deps 上层 target/<profile> 目录");
    let unix = profile_dir.join("modlattice");
    if unix.exists() {
        return unix;
    }
    profile_dir.join("modlattice.exe")
}

/// 运行 CLI 子进程，返回 (退出码, stdout JSON, stderr JSON)。
fn run_cli(
    base: &SocketAddr,
    args: &[&str],
) -> (Option<i32>, serde_json::Value, serde_json::Value) {
    let output = Command::new(cli_binary())
        .args(["--output", "json", "--base-url", &format!("http://{base}")])
        .args(args)
        .output()
        .unwrap();
    let parse = |bytes: &[u8]| -> serde_json::Value {
        if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(bytes).unwrap_or(serde_json::Value::Null)
        }
    };
    (
        output.status.code(),
        parse(&output.stdout),
        parse(&output.stderr),
    )
}

#[test]
fn cli_and_rest_observe_the_same_execution() {
    let dir = temp_dir("execution");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    let addr = spawn_server(&instance);
    let client = reqwest::blocking::Client::new();

    // 1. CLI 子进程提交执行 → 真实 202 受理回执（同 REST execute_capability）。
    let (code, stdout, stderr) = run_cli(
        &addr,
        &[
            "execution",
            "run",
            "--capability",
            "generation.run",
            "--version",
            "1.0.0",
            "--input",
            "{\"target\":\"app\"}",
        ],
    );
    assert_eq!(code, Some(0), "真实受理应成功退出，stderr={stderr}");
    let execution_id = stdout["execution_id"]
        .as_str()
        .unwrap_or_else(|| panic!("CLI 应回显真实 execution_id，stdout={stdout}"))
        .to_string();
    assert!(!execution_id.is_empty());
    assert_eq!(stdout["status"], "ACCEPTED");

    // 2. 直接 REST 回读同一事实（跨协议同一持久记录）。
    let rest: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .unwrap()
        .json()
        .unwrap();
    assert_eq!(
        rest["data"]["execution_id"], execution_id,
        "REST 应回读同一执行"
    );
    assert_eq!(rest["data"]["capability_id"], "generation.run");
    assert_eq!(rest["data"]["status"], "ACCEPTED");

    // 3. CLI inspect 回读同一 execution_id（§5：三协议状态/身份一致）。
    let (code, inspect, _) = run_cli(&addr, &["execution", "inspect", &execution_id]);
    assert_eq!(code, Some(0));
    assert_eq!(inspect["execution_id"], execution_id);
    assert_eq!(inspect["capability_id"], "generation.run");

    // 4. CLI 取消 → 派发前按合法迁移落 REJECTED（§4），REST 回读一致。
    let (code, cancelled, _) = run_cli(&addr, &["execution", "cancel", &execution_id]);
    assert_eq!(code, Some(0), "取消应成功，code={code:?}");
    assert_eq!(cancelled["status"], "REJECTED");
    let rest: serde_json::Value = client
        .get(format!("http://{addr}/api/v1/executions/{execution_id}"))
        .send()
        .unwrap()
        .json()
        .unwrap();
    assert_eq!(
        rest["data"]["status"], "REJECTED",
        "REST 回读取消后状态一致"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_model_validate_is_wired_and_reports_honest_projection() {
    let dir = temp_dir("validate-wired");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    let addr = spawn_server(&instance);

    // FVP4-01：`POST /models/{id}/validate` 已接真实 `model.verify.formal` 能力入口（与 CLI/MCP 同源）。
    // CLI 以 `{}` 调用→未提供义务→能力诚实 NOT_EXECUTED→REST 200；不得再当未接线回 503。
    let (code, stdout, stderr) = run_cli(&addr, &["model", "validate", "m-1"]);
    assert_eq!(code, Some(0), "已接线端点应成功退出，stderr={stderr}");

    // 形状不变：valid / diagnostics / execution_id 三字段俱在。
    assert!(stdout.get("valid").is_some(), "须保留 valid 字段：{stdout}");
    assert!(
        stdout.get("diagnostics").is_some(),
        "须保留 diagnostics：{stdout}"
    );

    // 红线（REV-008/D4）：valid 只反映工程符合性，绝不等于 PROVED；未执行必留 warning，不省略。
    let diags = stdout["diagnostics"]
        .as_array()
        .expect("diagnostics 为数组");
    assert!(
        diags.iter().any(|d| d["severity"] == "warning"
            && d["message"]
                .as_str()
                .unwrap_or_default()
                .contains("不作为通过依据")),
        "未执行必须留一条 warning 说明，不得省略或伪通过：{stdout}"
    );
    // 未提供义务→不得把 PROVED 当作 valid 的来源（valid 与 PROVED 解耦）。
    assert!(
        !diags
            .iter()
            .any(|d| d["message"].as_str().unwrap_or_default().contains("PROVED")),
        "无义务时不应凭空出现 PROVED 结论：{stdout}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// B11 剩余 §1：模型读侧已接真实仓储，所以不再回 503——但失败仍得如实传。
///
/// 本用例把「接线后」的两类失败分开验证：规范 ID 但不存在→ 404；非法 ID 形状→
/// 400。两者都非零退出，不得退化成空对象成功（GT-010 同口径）。
#[test]
fn model_inspect_now_reaches_the_store_and_reports_absence() {
    let dir = temp_dir("model-inspect");
    let config = LocalAssemblyConfig {
        data_dir: dir.clone(),
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    };
    let instance = LocalInstance::assemble(&config).unwrap();
    let addr = spawn_server(&instance);

    // 1. 规范但不存在的模型 ID → 5（NotFound），不再是 10（未装配）。
    let unknown = modlattice_kernel::EntityId::now_v7().to_text();
    let (code, stdout, stderr) = run_cli(&addr, &["model", "inspect", &unknown]);
    assert_eq!(code, Some(5), "已接线端点应报不存在，stderr={stderr}");
    assert!(stdout.is_null(), "不存在时不得输出负载：{stdout}");
    assert_eq!(stderr["error_code"], "RESOURCE_NOT_FOUND");

    // 2. 非法 ID 形状 → 2（InvalidArgument），错因不因“查不到”而被掩成 NotFound。
    let (code, _stdout, stderr) = run_cli(&addr, &["model", "inspect", "m-1"]);
    assert_eq!(code, Some(2), "非法身份形状须拒参数，stderr={stderr}");
    assert_eq!(stderr["error_code"], "INVALID_ARGUMENT");

    let _ = std::fs::remove_dir_all(&dir);
}
