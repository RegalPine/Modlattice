//! Capability → MCP Tool 映射引擎（ARCH-007 §6.3）。
//!
//! [`ToolRegistry`] 从 [`CapabilityDescriptor`] 集合构建 MCP Tool 列表。
//! 映射是纯函数式的——不持有状态，不执行能力，只做结构转换。

use std::collections::BTreeMap;
use std::sync::Arc;

use rmcp::model::{JsonObject, Tool, ToolAnnotations};

use modlattice_capability::CapabilityDescriptor;

/// MCP Tool 注册表：从领域能力描述符构建 Tool 集合。
///
/// 注册表是不可变的：构造后不再接受新 Tool。这与阶段 1 同步执行模型一致——
/// 能力集在启动时确定，运行时不变（ADR-016）。
#[derive(Debug, Clone)]
pub struct ToolRegistry {
    /// Tool name → 能力描述符的索引（用于 call_tool 时快速查找）。
    tools_by_name: BTreeMap<String, CapabilityDescriptor>,
}

impl ToolRegistry {
    /// 从能力描述符集合构建 Tool 注册表。
    ///
    /// 重复的 capability_id 会被去重（保留第一个），但正常情况下注册表上游
    /// （[`modlattice_application::capability::CapabilityDiscoveryService`]）已保证唯一性。
    pub fn from_descriptors(descriptors: Vec<CapabilityDescriptor>) -> Self {
        let mut tools_by_name = BTreeMap::new();
        for descriptor in descriptors {
            let name = descriptor.capability_id.as_str().to_string();
            tools_by_name.entry(name).or_insert(descriptor);
        }
        Self { tools_by_name }
    }

    /// 列出所有已注册的 MCP Tool。
    pub fn list_tools(&self) -> Vec<Tool> {
        self.tools_by_name
            .values()
            .map(descriptor_to_tool)
            .collect()
    }

    /// 按名称查找 Tool。
    pub fn get_tool(&self, name: &str) -> Option<Tool> {
        self.tools_by_name.get(name).map(descriptor_to_tool)
    }

    /// 按名称查找能力描述符（供 Gateway 执行链使用）。
    pub fn resolve(&self, name: &str) -> Option<&CapabilityDescriptor> {
        self.tools_by_name.get(name)
    }

    /// 已注册 Tool 数量。
    pub fn len(&self) -> usize {
        self.tools_by_name.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.tools_by_name.is_empty()
    }
}

/// 将领域能力描述符转换为 MCP Tool。
///
/// 映射规则（ARCH-007 §6.3）：
/// - name = capability_id
/// - description = capability description
/// - input_schema = capability input_schema（直接透传）
/// - output_schema = capability output_schema（可选）
/// - annotations = 从 side_effects 和 risk_level 派生
fn descriptor_to_tool(descriptor: &CapabilityDescriptor) -> Tool {
    let input_schema =
        serde_json::from_value::<JsonObject>(descriptor.input_schema.clone()).unwrap_or_default();

    let mut tool = Tool::new(
        descriptor.capability_id.as_str().to_string(),
        descriptor.description.clone(),
        input_schema,
    )
    .with_title(descriptor.name.clone());

    // Output schema (optional)
    if let Ok(output_schema) =
        serde_json::from_value::<JsonObject>(descriptor.output_schema.clone())
        && !output_schema.is_empty()
    {
        tool = tool.with_raw_output_schema(Arc::new(output_schema));
    }

    let annotations = derive_annotations(descriptor);
    tool.with_annotations(annotations)
}

/// 从能力描述符派生 MCP Tool Annotations。
///
/// 映射规则：
/// - read_only_hint = side_effect 为 READ_ONLY
/// - destructive_hint = risk_level 为 R2/R3（高风险可能破坏性）
/// - idempotent_hint = 幂等策略非 None
/// - open_world_hint = 始终 false（Modlattice 是封闭世界）
fn derive_annotations(descriptor: &CapabilityDescriptor) -> ToolAnnotations {
    let is_read_only = descriptor
        .side_effects
        .first()
        .is_some_and(|s| s == "READ_ONLY");

    let is_destructive = descriptor.risk_level.requires_explicit_grant();

    ToolAnnotations::from_raw(
        Some(descriptor.name.clone()),
        Some(is_read_only),
        Some(is_destructive),
        Some(!is_destructive),
        Some(false),
    )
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

    fn test_descriptor(id: &str, read_only: bool) -> CapabilityDescriptor {
        let capability_id = CapabilityId::parse(id).unwrap();
        let side_effect = if read_only {
            SideEffect::ReadOnly
        } else {
            SideEffect::ModelMutation
        };

        CapabilityDescriptor {
            capability_id: capability_id.clone(),
            name: format!("Test {id}"),
            description: format!("Test description for {id}"),
            domain: capability_id.namespace().to_string(),
            version: CapabilityVersion::new(1, 0, 0),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "model_id": { "type": "string" }
                },
                "required": ["model_id"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "model": { "type": "object" }
                }
            }),
            required_permissions: vec!["model:read".to_string()],
            side_effects: vec![side_effect.as_str().to_string()],
            execution_mode: ExecutionMode::Synchronous,
            risk_level: if read_only {
                RiskLevel::R0
            } else {
                RiskLevel::R1
            },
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
    fn registry_builds_from_descriptors() {
        let descriptors = vec![
            test_descriptor("model.read", true),
            test_descriptor("model.create", false),
        ];
        let registry = ToolRegistry::from_descriptors(descriptors);
        assert_eq!(registry.len(), 2);
        assert!(!registry.is_empty());
    }

    #[test]
    fn registry_lists_tools() {
        let descriptors = vec![
            test_descriptor("model.read", true),
            test_descriptor("model.create", false),
        ];
        let registry = ToolRegistry::from_descriptors(descriptors);
        let tools = registry.list_tools();
        assert_eq!(tools.len(), 2);
    }

    #[test]
    fn registry_resolves_by_name() {
        let descriptors = vec![test_descriptor("model.read", true)];
        let registry = ToolRegistry::from_descriptors(descriptors);

        let descriptor = registry.resolve("model.read");
        assert!(descriptor.is_some());
        assert_eq!(descriptor.unwrap().name, "Test model.read");

        assert!(registry.resolve("nonexistent").is_none());
    }

    #[test]
    fn registry_get_tool_returns_mcp_tool() {
        let descriptors = vec![test_descriptor("model.read", true)];
        let registry = ToolRegistry::from_descriptors(descriptors);

        let tool = registry.get_tool("model.read");
        assert!(tool.is_some());
        let tool = tool.unwrap();
        assert_eq!(tool.name.as_ref(), "model.read");
        assert_eq!(tool.title.as_deref(), Some("Test model.read"));
        assert!(tool.description.is_some());
    }

    #[test]
    fn tool_annotations_reflect_side_effects() {
        let read_descriptor = test_descriptor("model.read", true);
        let read_tool = descriptor_to_tool(&read_descriptor);
        let read_annotations = read_tool.annotations.unwrap();
        assert_eq!(read_annotations.read_only_hint, Some(true));
        assert_eq!(read_annotations.destructive_hint, Some(false));

        let write_descriptor = test_descriptor("model.create", false);
        let write_tool = descriptor_to_tool(&write_descriptor);
        let write_annotations = write_tool.annotations.unwrap();
        assert_eq!(write_annotations.read_only_hint, Some(false));
    }

    #[test]
    fn tool_input_schema_is_preserved() {
        let descriptor = test_descriptor("model.read", true);
        let tool = descriptor_to_tool(&descriptor);

        let schema = serde_json::to_value(tool.input_schema.as_ref()).unwrap();
        assert_eq!(schema["type"], "object");
        assert!(schema["properties"]["model_id"].is_object());
    }

    #[test]
    fn empty_registry_is_valid() {
        let registry = ToolRegistry::from_descriptors(vec![]);
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        assert!(registry.list_tools().is_empty());
    }
}
