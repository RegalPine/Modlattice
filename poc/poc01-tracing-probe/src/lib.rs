//! POC-01 附加：验证 tracing + JSON 结构化日志（IMPL-01 §4 待验证依赖 / ARCH-015 §5.1）。
//!
//! 结论写入 reports/poc01-domain-core.md，支撑 ADR-002 的可观测性字段。

use std::sync::{Arc, Mutex};
use tracing_subscriber::fmt::MakeWriter;

/// 捕获到内存缓冲的 MakeWriter，便于测试断言结构化输出。
#[derive(Clone, Default)]
pub struct BufferWriter(Arc<Mutex<Vec<u8>>>);

/// 已捕获内容。锁中毒时取回内部缓冲而非 panic：日志采集不得因其他线程失败而丢证据。
fn snapshot(buf: &Arc<Mutex<Vec<u8>>>) -> Vec<u8> {
    buf.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

impl BufferWriter {
    pub fn contents(&self) -> String {
        String::from_utf8_lossy(&snapshot(&self.0)).to_string()
    }
}

impl std::io::Write for BufferWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for BufferWriter {
    type Writer = BufferWriter;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// 使用 JSON 分层初始化 tracing，返回捕获缓冲。
pub fn init_json_capture() -> BufferWriter {
    let buf = BufferWriter::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(buf.clone())
        .with_max_level(tracing::Level::INFO)
        .finish();
    // 仅在尚未设置全局默认时安装，避免多次初始化 panic。
    let _ = tracing::subscriber::set_global_default(subscriber);
    buf
}
