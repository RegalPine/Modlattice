//! Tool name → Capability ID 解析器（ARCH-007 §6.3）。
//!
//! [`ToolResolver`] 从 MCP Tool name 反查到领域能力标识 + 版本。
//! 这是 [`crate::tool::ToolRegistry::resolve`] 的薄封装，增加版本解析逻辑。

use modlattice_capability::{CapabilityDescriptor, CapabilityVersion};

/// Tool 解析结果。
#[derive(Debug, Clone)]
pub struct ResolvedTool {
    /// 能力 ID。
    pub capability_id: String,
    /// 能力版本。
    pub capability_version: CapabilityVersion,
    /// 原始描述符（供 Gateway 执行链使用）。
    pub descriptor: CapabilityDescriptor,
}

/// Tool name → Capability 解析器。
///
/// 解析规则：
/// - Tool name 直接等于 capability_id（`model.create`）；
/// - 版本从描述符取（阶段 1 每个 capability_id 只有一个版本）。
#[derive(Debug, Clone)]
pub struct ToolResolver;

impl ToolResolver {
    /// 从描述符解析 Tool。
    ///
    /// 返回 `None` 表示 Tool 未注册。
    pub fn resolve(descriptor: &CapabilityDescriptor) -> ResolvedTool {
        ResolvedTool {
            capability_id: descriptor.capability_id.as_str().to_string(),
            capability_version: descriptor.version,
            descriptor: descriptor.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_capability::{
        Availability, CapabilityId, CapabilityStatus, CapabilityVersion, ExecutionMode, HandlerId,
        RiskLevel, SideEffect,
    };
    use modlattice_kernel::Timestamp;

    fn test_descriptor() -> CapabilityDescriptor {
        let capability_id = CapabilityId::parse("model.read").unwrap();
        CapabilityDescriptor {
            capability_id: capability_id.clone(),
            name: "Test Model Read".to_string(),
            description: "Test description".to_string(),
            domain: capability_id.namespace().to_string(),
            version: CapabilityVersion::new(1, 0, 0),
            input_schema: serde_json::json!({}),
            output_schema: serde_json::json!({}),
            required_permissions: vec![],
            side_effects: vec![SideEffect::ReadOnly.as_str().to_string()],
            execution_mode: ExecutionMode::Synchronous,
            risk_level: RiskLevel::R0,
            status: CapabilityStatus::Active,
            availability: Availability {
                discoverable: true,
                executable: true,
                recommended: true,
                requires_explicit_grant: false,
                blocked_reason: None,
            },
            handler_id: HandlerId::parse("test.handler.v1").unwrap(),
            registered_at: Some(Timestamp::now_utc()),
        }
    }

    #[test]
    fn resolver_extracts_capability_id_and_version() {
        let descriptor = test_descriptor();
        let resolved = ToolResolver::resolve(&descriptor);

        assert_eq!(resolved.capability_id, "model.read");
        assert_eq!(resolved.capability_version, CapabilityVersion::new(1, 0, 0));
    }

    #[test]
    fn resolver_preserves_descriptor() {
        let descriptor = test_descriptor();
        let resolved = ToolResolver::resolve(&descriptor);

        assert_eq!(resolved.descriptor.name, "Test Model Read");
    }
}
