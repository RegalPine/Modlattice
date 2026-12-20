//! 类型注册表（MLT-IMPL-05 §5.1 尾句 / MLT-ADR-018 §Decision 3 的可扩展点）。
//!
//! [`crate::PrimitiveType`] 是封闭的十类；「新增类型」在这里发生：
//! 登记一个 [`TypeDefinition`]，它引用某个 base kind 并补齐字段/候选值/元素类型/引用目标。
//! 运行时（[`crate::TypeResolver`]、[`crate::ValidationEngine`]）只按注册表解析，
//! **不存在按类型名的分支**——该性质由 `tests/type_extensibility.rs` 的源码扫描与
//! 运行期注册用例锁定（手法与 F3 `type_registry_extensibility.rs` 一致）。

use std::collections::BTreeMap;

use crate::error::{SchemaFailure, SchemaResult};
use crate::types::{PrimitiveType, RelationshipDefinition, TypeDefinition, TypeKey};

/// 具名类型注册表。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeRegistry {
    by_key: BTreeMap<String, TypeDefinition>,
}

impl TypeRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 从若干定义构建。
    pub fn from_definitions(
        definitions: impl IntoIterator<Item = TypeDefinition>,
    ) -> SchemaResult<Self> {
        let mut registry = Self::new();
        for definition in definitions {
            registry.register(definition)?;
        }
        Ok(registry)
    }

    /// 登记一个具名类型。
    ///
    /// 两类冲突被拒：
    /// - 同键重复登记（内容相同也一样）——静默覆盖会让已发布 Schema 的语义漂移（§4.3）；
    /// - 键与十类基础类型名撞车——否则 `TypeRef::Named("string")` 会有两种解释。
    pub fn register(&mut self, definition: TypeDefinition) -> SchemaResult<()> {
        let key = definition.key().as_str().to_string();
        if PrimitiveType::parse(&key).is_ok() {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "TypeRegistry",
                format!("具名类型键 `{key}` 与基础类型名撞车"),
                "$.typeDefinitions[].key",
            ));
        }
        if self.by_key.contains_key(&key) {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "TypeRegistry",
                format!("具名类型 `{key}` 已登记，不得覆盖"),
                "$.typeDefinitions[].key",
            ));
        }
        self.by_key.insert(key, definition);
        Ok(())
    }

    /// 解析具名类型；未登记返回 `TargetNotFound`（不猜测、不降级为基础类型）。
    pub fn resolve(&self, key: &TypeKey) -> SchemaResult<&TypeDefinition> {
        self.by_key.get(key.as_str()).ok_or_else(|| {
            SchemaFailure::TargetNotFound.error_at(
                "TypeRegistry",
                format!("具名类型 `{}` 未登记", key.as_str()),
                "$.typeDefinitions",
            )
        })
    }

    /// 是否已登记。
    pub fn contains(&self, key: &TypeKey) -> bool {
        self.by_key.contains_key(key.as_str())
    }

    /// 登记项数量。
    pub fn len(&self) -> usize {
        self.by_key.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.by_key.is_empty()
    }

    /// 全部定义（按键有序，保证遍历顺序不影响结论）。
    pub fn definitions(&self) -> impl Iterator<Item = &TypeDefinition> {
        self.by_key.values()
    }

    /// 校验字段引用闭合：所有 `TypeRef::Named` 必须已登记。
    ///
    /// 这是 §7.2「未知类型」的注册表侧检查，与实例侧的 [`crate::TypeResolver`] 互补。
    pub fn assert_references_closed(&self) -> SchemaResult<()> {
        for definition in self.by_key.values() {
            let mut pending: Vec<&crate::types::TypeRef> = definition
                .fields()
                .iter()
                .map(|field| &field.type_ref)
                .chain(definition.element_type.iter())
                .collect();
            if let Some(target) = &definition.reference_target {
                self.resolve(target)?;
            }
            while let Some(reference) = pending.pop() {
                if let crate::types::TypeRef::Named { key } = reference {
                    // 自引用（树形结构）是合法形态，但目标必须存在。
                    self.resolve(key)?;
                    continue;
                }
                // B05：新增的组合形态（List/Set/Map/Record/Union/Optional）同样要闭合，
                // 否则「引用不存在」只能到运行期才暴露。
                pending.extend(reference.nested());
            }
        }
        Ok(())
    }

    /// 校验组合关系不成环（组合语义下的环没有可实例化的形态）。
    pub fn assert_no_ownership_cycle(
        &self,
        relationships: &[RelationshipDefinition],
    ) -> SchemaResult<()> {
        let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for relationship in relationships.iter().filter(|r| r.kind.implies_ownership()) {
            edges
                .entry(relationship.source.as_str().to_string())
                .or_default()
                .push(relationship.target.as_str().to_string());
        }
        let mut visiting = BTreeMap::new();
        for source in edges.keys() {
            self.walk(source, &edges, &mut visiting)?;
        }
        Ok(())
    }

    /// 深度优先遍历，`visiting` 三值：0 未访问、1 在栈上、2 已完成。
    fn walk(
        &self,
        node: &str,
        edges: &BTreeMap<String, Vec<String>>,
        visiting: &mut BTreeMap<String, u8>,
    ) -> SchemaResult<()> {
        match visiting.get(node).copied() {
            Some(1) => {
                return Err(SchemaFailure::InvariantViolation.error_at(
                    "TypeRegistry",
                    format!("组合关系在 `{node}` 处成环"),
                    "$.relationshipDefinitions",
                ));
            }
            Some(2) => return Ok(()),
            _ => {}
        }
        visiting.insert(node.to_string(), 1);
        for next in edges.get(node).into_iter().flatten() {
            self.walk(next, edges, visiting)?;
        }
        visiting.insert(node.to_string(), 2);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::types::{RelationshipDefinition, RelationshipKind, TypeRef};
    use modlattice_kernel::error::{ErrorCategory, code};

    fn scalar(key: &str, base: PrimitiveType) -> TypeDefinition {
        TypeDefinition::scalar(key, base, key).unwrap()
    }

    fn relationship(key: &str, source: &str, target: &str) -> RelationshipDefinition {
        RelationshipDefinition::builder(key, "关系", RelationshipKind::Composition, source, target)
            .build()
            .unwrap()
    }

    #[test]
    fn registration_is_additive_and_order_independent() {
        let mut forward = TypeRegistry::new();
        for key in ["b.two", "a.one", "c.three"] {
            forward
                .register(scalar(key, PrimitiveType::String))
                .unwrap();
        }
        let mut backward = TypeRegistry::new();
        for key in ["c.three", "a.one", "b.two"] {
            backward
                .register(scalar(key, PrimitiveType::String))
                .unwrap();
        }
        // 遍历顺序稳定（进摘要与报告的输入不得依赖插入顺序）。
        let listed: Vec<&str> = forward.definitions().map(|d| d.key().as_str()).collect();
        assert_eq!(listed, vec!["a.one", "b.two", "c.three"]);
        assert_eq!(forward, backward);
        assert_eq!(forward.len(), 3);
        assert!(forward.resolve(&TypeKey::new("a.one").unwrap()).is_ok());
    }

    #[test]
    fn duplicate_and_shadowing_registration_are_refused() {
        let mut registry = TypeRegistry::new();
        registry
            .register(scalar("task.state", PrimitiveType::String))
            .unwrap();
        let error = registry
            .register(scalar("task.state", PrimitiveType::Integer))
            .expect_err("重复登记必须被拒");
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        // 与基础类型撞名同样被拒。
        assert!(
            registry
                .register(scalar("string", PrimitiveType::String))
                .is_err()
        );
        assert!(
            registry
                .register(scalar("datetime", PrimitiveType::String))
                .is_err()
        );
        // 被拒的登记不改变既有内容。
        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry
                .resolve(&TypeKey::new("task.state").unwrap())
                .unwrap()
                .base,
            PrimitiveType::String
        );
    }

    #[test]
    fn unregistered_named_type_is_not_fallback_guessed() {
        let registry = TypeRegistry::new();
        let error = registry
            .resolve(&TypeKey::new("missing.type").unwrap())
            .expect_err("未登记类型必须报错");
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
        assert!(!registry.contains(&TypeKey::new("missing.type").unwrap()));
    }

    #[test]
    fn field_references_must_close_over_the_registry() {
        use crate::types::FieldDefinition;
        use modlattice_kernel::SchemaId;
        let schema_id = SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap();
        let pointing = TypeDefinition::new(
            "order.line",
            PrimitiveType::Object,
            "订单行",
            "",
            vec![
                FieldDefinition::new(
                    schema_id,
                    "order.line",
                    "product",
                    "商品",
                    TypeRef::named(TypeKey::new("catalog.product").unwrap()),
                    false,
                    "",
                    Vec::new(),
                )
                .unwrap(),
            ],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        let mut registry = TypeRegistry::new();
        registry.register(pointing).unwrap();
        let error = registry
            .assert_references_closed()
            .expect_err("悬空字段引用必须被检出");
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert!(
            error.message.contains("catalog.product"),
            "{}",
            error.message
        );
        // 补上目标后即闭合。
        registry.register(pointed()).unwrap();
        assert!(registry.assert_references_closed().is_ok());
    }

    fn pointed() -> TypeDefinition {
        TypeDefinition::new(
            "catalog.product",
            PrimitiveType::Object,
            "商品",
            "",
            Vec::new(),
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap()
    }

    #[test]
    fn ownership_cycles_are_caught_but_plain_association_may_loop() {
        // A --组合--> B --组合--> A 不可实例化。
        let mut registry = TypeRegistry::new();
        for key in ["node.a", "node.b"] {
            registry
                .register(scalar(key, PrimitiveType::Object))
                .unwrap();
        }
        let cyclic = vec![
            relationship("a.uses.b", "node.a", "node.b"),
            relationship("b.uses.a", "node.b", "node.a"),
        ];
        let error = registry
            .assert_no_ownership_cycle(&cyclic)
            .expect_err("组合环必须被检出");
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        // 非组合关系允许成环（依赖环由别处治理，不在本阶段禁令内）。
        let associative: Vec<RelationshipDefinition> = vec![
            RelationshipDefinition::builder(
                "a.depends.b",
                "依赖",
                RelationshipKind::Dependency,
                "node.a",
                "node.b",
            )
            .build()
            .unwrap(),
            RelationshipDefinition::builder(
                "b.depends.a",
                "反向依赖",
                RelationshipKind::Dependency,
                "node.b",
                "node.a",
            )
            .build()
            .unwrap(),
        ];
        assert!(registry.assert_no_ownership_cycle(&associative).is_ok());
        // 自组合也是环。
        let self_cycle = vec![relationship("a.uses.a", "node.a", "node.a")];
        assert!(registry.assert_no_ownership_cycle(&self_cycle).is_err());
    }

    #[test]
    fn empty_registry_is_explicitly_empty() {
        let registry = TypeRegistry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
        assert!(registry.assert_references_closed().is_ok());
        assert!(registry.assert_no_ownership_cycle(&[]).is_ok());
    }
}
