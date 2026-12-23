//! 共享的 `modlattice-local mcp-stdio` 子进程夹具。
//!
//! 供 `mcp_stdio_surface_flow.rs`（工具面帧级验证）与 `mcp_admission_inert.rs`
//! （execution.* 受理语义特征化）复用：两者都必须走**真实进程 + 真实 stdin/stdout 帧**，
//! 否则锁定的就不是线上链路而是进程内替身。
//!
//! 单帧读取带超时（`mpsc::recv_timeout`）：子进程崩溃或未按预期输出时测试必须失败，
//! 不允许挂死 CI。

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// 本 crate 的宿主二进制（integration test 由 cargo 注入路径）。
pub const BIN: &str = env!("CARGO_BIN_EXE_modlattice-local");
/// 与 `modlattice_local::data_dir::DATA_DIR_ENV` 一致（子进程据此定位数据目录）。
pub const DATA_DIR_ENV: &str = "MODLATTICE_DATA_DIR";
/// 单帧读取上限：真实装配需要打开 SQLite 并注册能力，留足冷启动时间。
pub const FRAME_TIMEOUT: Duration = Duration::from_secs(60);

/// 独立临时数据目录（每测试唯一，避免相互污染）。
pub fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let path =
        std::env::temp_dir().join(format!("modlattice-stdio-{tag}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// 后台排空 stdout 的帧读取器：主线程按超时取帧。
struct FrameReader {
    rx: mpsc::Receiver<String>,
}

impl FrameReader {
    fn spawn(stdout: ChildStdout) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        let trimmed = line.trim();
                        if trimmed.is_empty() || !trimmed.starts_with('{') {
                            continue;
                        }
                        if tx.send(trimmed.to_string()).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self { rx }
    }

    fn read(&self) -> serde_json::Value {
        let text = self
            .rx
            .recv_timeout(FRAME_TIMEOUT)
            .expect("子进程应在超时窗口内返回一帧 JSON-RPC");
        serde_json::from_str(&text).expect("返回的帧应是合法 JSON")
    }
}

/// 一条真实的 stdio MCP 会话（子进程 + 帧通道）。
pub struct Session {
    child: std::process::Child,
    stdin: ChildStdin,
    reader: FrameReader,
}

impl Session {
    /// 启动 `mcp-stdio` 子进程（数据目录经环境变量注入）。
    pub fn spawn(data_dir: &Path) -> Self {
        let mut child = Command::new(BIN)
            .arg("mcp-stdio")
            .env(DATA_DIR_ENV, data_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("应能 spawn modlattice-local mcp-stdio 子进程");
        let stdin = child.stdin.take().unwrap();
        let reader = FrameReader::spawn(child.stdout.take().unwrap());
        Self {
            child,
            stdin,
            reader,
        }
    }

    fn send(&mut self, payload: &str) {
        self.stdin.write_all(payload.as_bytes()).unwrap();
        self.stdin.write_all(b"\n").unwrap();
        self.stdin.flush().unwrap();
    }

    /// `initialize` + `notifications/initialized` 握手。
    pub fn handshake(&mut self) {
        self.send(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"probe","version":"0"}}}"#,
        );
        let init = self.reader.read();
        assert_eq!(init["id"], 1, "initialize 应回显请求 id：{init}");
        assert!(
            init["result"]["protocolVersion"].is_string(),
            "initialize 应协商协议版本：{init}"
        );
        self.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    }

    /// 列出工具名。
    pub fn tool_names(&mut self, id: u64) -> Vec<String> {
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/list"}}"#
        ));
        let frame = self.reader.read();
        assert_eq!(frame["id"], id);
        frame["result"]["tools"]
            .as_array()
            .expect("tools/list 应返回数组")
            .iter()
            .filter_map(|t| t["name"].as_str())
            .map(str::to_string)
            .collect()
    }

    /// `tools/call`：返回完整响应帧（断言由调用方按语义决定）。
    pub fn call_tool(&mut self, id: u64, name: &str, arguments: &str) -> serde_json::Value {
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#
        ));
        let frame = self.reader.read();
        assert_eq!(frame["id"], id, "{name} 的响应应回显请求 id：{frame}");
        frame
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 用可信侧 CLI 签发一条覆盖全部 R0/R1 的委托（§8.2 唯一入口，非入参可伪造）。
pub fn issue_delegation(data_dir: &Path) {
    let out = Command::new(BIN)
        .arg("delegate")
        .env(DATA_DIR_ENV, data_dir)
        .args(["--scope", "*", "--risk", "R1", "--ttl-days", "30"])
        .output()
        .expect("delegate 子命令应可执行");
    assert!(
        out.status.success(),
        "委托签发应成功：stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
}
