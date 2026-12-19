//! 验证 tracing JSON 结构化输出（IMPL-01 §4 待验证依赖）。

use poc01_tracing_probe::BufferWriter;

#[test]
fn emits_structured_json_with_fields() {
    let buf = BufferWriter::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_writer(buf.clone())
        .with_max_level(tracing::Level::INFO)
        .finish();

    tracing::subscriber::with_default(subscriber, || {
        tracing::info!(
            model_id = "m-123",
            category = "VALIDATION_ERROR",
            execution_id = "e-456",
            "模型验证完成"
        );
    });

    let out = buf.contents();
    // 断言为可解析 JSON 且保留结构化字段（对齐测试证据字段 IMPL-01 §8.3）。
    let v: serde_json::Value =
        serde_json::from_str(out.trim()).unwrap_or_else(|e| panic!("非单行 JSON: {out}\n{e}"));
    assert_eq!(v["fields"]["model_id"], "m-123");
    assert_eq!(v["fields"]["category"], "VALIDATION_ERROR");
    assert_eq!(v["fields"]["execution_id"], "e-456");
    assert_eq!(v["level"], "INFO");
}
