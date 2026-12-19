//! Resource URI 注册与解析（ARCH-007 §8.1）。
//!
//! [`ResourceCatalog`] 管理 MCP Resource URI 的注册与解析。每个 Resource 都有：
//!
//! - URI：唯一标识（`modlattice://capability/model.read`）；
//! - 名称：人类可读；
//! - 描述：说明 Resource 内容；
//! - MIME 类型：内容格式（`application/json` 或 `text/plain`）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// MCP Resource 定义。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceDefinition {
    /// Resource URI。
    pub uri: String,
    /// 名称。
    pub name: String,
    /// 描述。
    pub description: String,
    /// MIME 类型。
    pub mime_type: String,
}

/// Resource URI 目录。
///
/// 管理已注册的 Resource 定义，提供按 URI 查找和列表功能。
#[derive(Debug, Clone, Default)]
pub struct ResourceCatalog {
    /// URI → Resource 定义的索引。
    resources: BTreeMap<String, ResourceDefinition>,
}

impl ResourceCatalog {
    /// 构造空目录。
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一个 Resource。
    pub fn register(&mut self, definition: ResourceDefinition) {
        self.resources.insert(definition.uri.clone(), definition);
    }

    /// 按 URI 查找 Resource。
    pub fn get(&self, uri: &str) -> Option<&ResourceDefinition> {
        self.resources.get(uri)
    }

    /// 列出所有已注册的 Resource。
    pub fn list(&self) -> Vec<&ResourceDefinition> {
        self.resources.values().collect()
    }

    /// 已注册 Resource 数量。
    pub fn len(&self) -> usize {
        self.resources.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
    }

    /// 构建默认的能力契约 Resource 目录。
    ///
    /// 为每个已注册的能力创建一个 `modlattice://capability/{id}` Resource，
    /// 内容为能力的 input/output schema。
    pub fn from_capability_descriptors(
        descriptors: &[modlattice_capability::CapabilityDescriptor],
    ) -> Self {
        let mut catalog = Self::new();
        for descriptor in descriptors {
            let uri = format!(
                "modlattice://capability/{}",
                descriptor.capability_id.as_str()
            );
            let definition = ResourceDefinition {
                uri,
                name: format!("Capability: {}", descriptor.name),
                description: descriptor.description.clone(),
                mime_type: "application/json".to_string(),
            };
            catalog.register(definition);
        }
        catalog
    }
}

/// Resource URI 解析器。
pub struct ResourceUriParser;

impl ResourceUriParser {
    /// 解析 Resource URI，返回 (namespace, id)。
    ///
    /// URI 格式：`modlattice://{namespace}/{id}`
    pub fn parse(uri: &str) -> Option<(&str, &str)> {
        let stripped = uri.strip_prefix("modlattice://")?;
        let slash_pos = stripped.find('/')?;
        let namespace = &stripped[..slash_pos];
        let id = &stripped[slash_pos + 1..];
        if namespace.is_empty() || id.is_empty() {
            return None;
        }
        Some((namespace, id))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn catalog_registers_and_retrieves_resources() {
        let mut catalog = ResourceCatalog::new();
        let def = ResourceDefinition {
            uri: "modlattice://capability/test".to_string(),
            name: "Test".to_string(),
            description: "Test resource".to_string(),
            mime_type: "application/json".to_string(),
        };
        catalog.register(def);

        assert_eq!(catalog.len(), 1);
        assert!(!catalog.is_empty());

        let retrieved = catalog.get("modlattice://capability/test");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "Test");
    }

    #[test]
    fn catalog_lists_all_resources() {
        let mut catalog = ResourceCatalog::new();
        catalog.register(ResourceDefinition {
            uri: "modlattice://capability/a".to_string(),
            name: "A".to_string(),
            description: "".to_string(),
            mime_type: "application/json".to_string(),
        });
        catalog.register(ResourceDefinition {
            uri: "modlattice://capability/b".to_string(),
            name: "B".to_string(),
            description: "".to_string(),
            mime_type: "application/json".to_string(),
        });

        let list = catalog.list();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn uri_parser_extracts_namespace_and_id() {
        let result = ResourceUriParser::parse("modlattice://capability/model.read");
        assert_eq!(result, Some(("capability", "model.read")));

        let result = ResourceUriParser::parse("modlattice://schema/schema-1");
        assert_eq!(result, Some(("schema", "schema-1")));
    }

    #[test]
    fn uri_parser_rejects_invalid_uris() {
        assert!(ResourceUriParser::parse("invalid").is_none());
        assert!(ResourceUriParser::parse("modlattice://").is_none());
        assert!(ResourceUriParser::parse("modlattice://namespace/").is_none());
        assert!(ResourceUriParser::parse("http://example.com").is_none());
    }

    #[test]
    fn empty_catalog_is_valid() {
        let catalog = ResourceCatalog::new();
        assert!(catalog.is_empty());
        assert_eq!(catalog.len(), 0);
        assert!(catalog.list().is_empty());
    }

    #[test]
    fn catalog_get_returns_none_for_missing_uri() {
        let catalog = ResourceCatalog::new();
        assert!(catalog.get("modlattice://nonexistent").is_none());
    }

    #[test]
    fn catalog_register_overwrites_duplicate_uri() {
        let mut catalog = ResourceCatalog::new();
        catalog.register(ResourceDefinition {
            uri: "modlattice://capability/x".to_string(),
            name: "First".to_string(),
            description: "".to_string(),
            mime_type: "application/json".to_string(),
        });
        catalog.register(ResourceDefinition {
            uri: "modlattice://capability/x".to_string(),
            name: "Second".to_string(),
            description: "".to_string(),
            mime_type: "text/plain".to_string(),
        });
        assert_eq!(catalog.len(), 1);
        assert_eq!(
            catalog.get("modlattice://capability/x").unwrap().name,
            "Second"
        );
    }

    #[test]
    fn resource_definition_is_serializable() {
        let def = ResourceDefinition {
            uri: "modlattice://test/item".to_string(),
            name: "Test".to_string(),
            description: "A test resource".to_string(),
            mime_type: "application/json".to_string(),
        };
        let json = serde_json::to_value(&def).unwrap();
        assert_eq!(json["uri"], "modlattice://test/item");
        assert_eq!(json["mime_type"], "application/json");
    }

    #[test]
    fn uri_parser_handles_nested_id_with_slashes() {
        // id 部分可能包含斜杠（如 model.create/v1）
        let result = ResourceUriParser::parse("modlattice://capability/model.create/v1");
        assert_eq!(result, Some(("capability", "model.create/v1")));
    }
}
