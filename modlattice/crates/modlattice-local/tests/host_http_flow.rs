//! 嵌入式宿主端到端验证（B11 §2）：进程内启动 Local 宿主 → 真实 HTTP 回读 → 优雅停止。
//!
//! 不用内存桩冒充可用：断言的是宿主在 OS 分配端口上真实接受 TCP 并对
//! `/api/v1` 路由给出合法 HTTP 响应，`shutdown` 后端口不再接受连接。

#![allow(clippy::unwrap_used)]

use std::fs;

use modlattice_local::assembly::LocalAssemblyConfig;
use modlattice_local::host::LocalHost;

fn temp_config(name: &str) -> LocalAssemblyConfig {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    LocalAssemblyConfig {
        data_dir: dir,
        rest_listen_addr: Some("127.0.0.1".to_string()),
        rest_port: Some(0),
    }
}

#[test]
fn host_serves_real_rest_and_shuts_down() {
    let config = temp_config("modlattice-local-host-http");
    let host = LocalHost::start(&config).unwrap();
    let url = format!("{}/projects", host.api_base_url());

    // 真实 HTTP 请求：宿主必须已在监听端口上服务。
    let resp = reqwest::blocking::Client::new()
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .expect("宿主应在临时端口接受连接");
    // 传输层成功且路由已处理该版本化端点即证明宿主真实在服务。
    // `/projects` 在 Local 未接线 → 按 B01 纪律 fail-closed 回 503，
    // 这是路由产出的合法 HTTP 响应（非连接失败／非 404），不是桩。
    let status = resp.status();
    assert_ne!(
        status,
        reqwest::StatusCode::NOT_FOUND,
        "宿主应挂载 /api/v1 路由，不应 404"
    );
    assert!(
        status.is_success() || status == reqwest::StatusCode::SERVICE_UNAVAILABLE,
        "应得到路由服务的真实响应（2xx 或 fail-closed 503），实际 {status}"
    );

    let addr = host.addr();
    host.shutdown().unwrap();

    // 停止后同一地址不应再接受连接（listener 已关闭）。
    let after = reqwest::blocking::Client::new()
        .get(format!("http://{addr}/projects"))
        .timeout(std::time::Duration::from_millis(500))
        .send();
    assert!(after.is_err(), "shutdown 后端口 {addr} 不应仍可连接");

    let _ = fs::remove_dir_all(&config.data_dir);
}
