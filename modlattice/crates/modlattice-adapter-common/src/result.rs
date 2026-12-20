//! 统一能力结果模型（ARCH-014 §8.2）。
//!
//! `CapabilityExecutor` 返回的 [`CapabilityExecutionResult`] 经本模块转换为各协议的
//! 外层格式。各协议可以使用不同响应格式，但核心结果结构保持一致。

use serde::{Deserialize, Serialize};

/// 统一能力执行结果（ARCH-014 §8.2 核心字段）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnifiedResult {
    /// 关联执行 ID。
    pub execution_id: String,
    /// 执行状态（ARCH-014 §8.1 十一态之一）。
    pub status: String,
    /// 能力 ID。
    pub capability_id: String,
    /// 业务结果负载。
    pub result: serde_json::Value,
    /// 关联关联 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub correlation_id: Option<String>,
}

impl UnifiedResult {
    /// 新建成功结果。
    pub fn success(
        execution_id: impl Into<String>,
        capability_id: impl Into<String>,
        result: serde_json::Value,
    ) -> Self {
        Self {
            execution_id: execution_id.into(),
            status: "SUCCEEDED".to_string(),
            capability_id: capability_id.into(),
            result,
            correlation_id: None,
        }
    }

    /// 新建异步受理结果。
    pub fn accepted(
        execution_id: impl Into<String>,
        capability_id: impl Into<String>,
    ) -> Self {
        Self {
            execution_id: execution_id.into(),
            status: "ACCEPTED".to_string(),
            capability_id: capability_id.into(),
            result: serde_json::Value::Null,
            correlation_id: None,
        }
    }

    /// 设置关联 ID。
    pub fn with_correlation(mut self, correlation_id: impl Into<String>) -> Self {
        self.correlation_id = Some(correlation_id.into());
        self
    }
}

/// 将 `CapabilityExecutionResult` 转换为统一结果。
///
/// 该函数从 `modlattice-capability` 的执行结果提取核心字段，
/// 供各协议适配器进一步包装为各自的外层格式。
pub fn from_capability_result(
    result: &modlattice_capability::CapabilityExecutionResult,
) -> UnifiedResult {
    UnifiedResult {
        execution_id: result.execution_id.to_string(),
        status: result.status.as_str().to_string(),
        capability_id: result.capability_id.to_string(),
        result: result.output.clone().unwrap_or(serde_json::Value::Null),
        correlation_id: None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn success_result_has_correct_status() {
        let result = UnifiedResult::success(
            "exec-001",
            "model.validate",
            serde_json::json!({"valid": true}),
        );
        assert_eq!(result.status, "SUCCEEDED");
        assert_eq!(result.execution_id, "exec-001");
        assert_eq!(result.capability_id, "model.validate");
    }

    #[test]
    fn accepted_result_has_null_result() {
        let result = UnifiedResult::accepted("exec-002", "generation.run");
        assert_eq!(result.status, "ACCEPTED");
        assert_eq!(result.result, serde_json::Value::Null);
    }

    #[test]
    fn unified_result_round_trip() {
        let result = UnifiedResult::success(
            "exec-001",
            "model.validate",
            serde_json::json!({"valid": true, "issues": []}),
        )
        .with_correlation("corr-001");

        let json = serde_json::to_string(&result).unwrap();
        let deserialized: UnifiedResult = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.execution_id, "exec-001");
        assert_eq!(deserialized.status, "SUCCEEDED");
        assert_eq!(deserialized.correlation_id, Some("corr-001".to_string()));
    }
}
