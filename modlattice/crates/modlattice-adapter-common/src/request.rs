//! 统一能力请求模型（ARCH-014 §3.3）。
//!
//! 各协议适配器将各自的外层请求格式转换为 [`CapabilityRequest`]，然后交给
//! `CapabilityExecutor` 执行。协议适配器只负责协议解析与参数转换，不执行业务规则。

use serde::{Deserialize, Serialize};

/// 统一能力请求（ARCH-014 §3.3 逻辑结构）。
///
/// 各协议可以使用不同外层格式，但必须能映射到本结构。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRequest {
    /// 能力标识。
    pub capability_id: String,
    /// 能力契约版本。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub capability_version: Option<String>,
    /// 输入负载（JSON 值，由 Schema 校验）。
    pub input: serde_json::Value,
    /// 上下文信息（项目、Workspace 等）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub context: Option<RequestContext>,
    /// 执行选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub options: Option<RequestOptions>,
}

/// 请求上下文（项目/Workspace 等）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestContext {
    /// 项目 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub project_id: Option<String>,
    /// Workspace ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub workspace_id: Option<String>,
}

/// 执行选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestOptions {
    /// 干运行（不产生实际副作用）。
    #[serde(default)]
    pub dry_run: bool,
    /// 幂等键（ARCH-013 ADR-013 第 6 条冻结的传递方式）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

impl CapabilityRequest {
    /// 新建最小请求（只有能力 ID 和输入）。
    pub fn new(capability_id: impl Into<String>, input: serde_json::Value) -> Self {
        Self {
            capability_id: capability_id.into(),
            capability_version: None,
            input,
            context: None,
            options: None,
        }
    }

    /// 设置能力版本。
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.capability_version = Some(version.into());
        self
    }

    /// 设置上下文。
    pub fn with_context(mut self, context: RequestContext) -> Self {
        self.context = Some(context);
        self
    }

    /// 设置选项。
    pub fn with_options(mut self, options: RequestOptions) -> Self {
        self.options = Some(options);
        self
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn minimal_request_serialization() {
        let request = CapabilityRequest::new(
            "model.validate",
            serde_json::json!({"model_id": "model-taskflow"}),
        );

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("model.validate"));
        assert!(json.contains("model-taskflow"));
        // 可选字段为空时跳过。
        assert!(!json.contains("capability_version"));
        assert!(!json.contains("context"));
        assert!(!json.contains("options"));
    }

    #[test]
    fn full_request_round_trip() {
        let request = CapabilityRequest::new(
            "generation.run",
            serde_json::json!({"project_id": "proj-001"}),
        )
        .with_version("1.0")
        .with_context(RequestContext {
            project_id: Some("proj-001".to_string()),
            workspace_id: Some("ws-001".to_string()),
        })
        .with_options(RequestOptions {
            dry_run: true,
            idempotency_key: Some("key-001".to_string()),
        });

        let json = serde_json::to_string(&request).unwrap();
        let deserialized: CapabilityRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.capability_id, "generation.run");
        assert_eq!(deserialized.capability_version, Some("1.0".to_string()));
        assert_eq!(
            deserialized.context.unwrap().project_id,
            Some("proj-001".to_string())
        );
        assert!(deserialized.options.unwrap().dry_run);
    }
}
