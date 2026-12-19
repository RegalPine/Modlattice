//! Schema 解析器（MLT-IMPL-05 §6.2）。
//!
//! §6.2 的三条禁令在这里是**结构性**的：
//!
//! 1. 「禁止自动选任意最新版本」——本模块**不存在** `resolve_latest` 之类的入口，
//!    只有 [`SchemaResolver::resolve`]，其输入 [`SchemaReference`] 自带版本；
//! 2. 「禁止版本缺失时静默回退」——缺失版本在 `SchemaReference` 构造期就不可能
//!    （MLT-IMPL-04 §7.3 已把版本做成必填字段），因此没有可回退的形态；
//! 3. 「禁止把不兼容 Schema 当兼容使用」——兼容性由 [`crate::compatibility`] 显式判定，
//!    判定为 `UNKNOWN` 时不被视为可用（§11）。
//!
//! 列出某 Schema 的全部版本（[`InMemorySchemaResolver::versions`]）是**只读诊断**能力，
//! 它的返回值不能直接用于解析，因此不构成「自动选最新」的后门。

use std::collections::BTreeMap;

use modlattice_kernel::SchemaId;
use modlattice_model::SchemaReference;

use crate::definition::SchemaDefinition;
use crate::error::{SchemaFailure, SchemaResult};

/// Schema 解析端口。
pub trait SchemaResolver: Send + Sync {
    /// 按**钉定的引用**解析定义；不可用即失败，不猜、不回退。
    fn resolve(&self, reference: &SchemaReference) -> SchemaResult<SchemaDefinition>;

    /// 该引用指向的版本是否存在（用于把「不存在」与「不可访问」分开表述）。
    fn contains(&self, reference: &SchemaReference) -> bool {
        self.resolve(reference).is_ok()
    }
}

/// 阶段 1 的内存实现（装配层与测试用；持久化版本在 F5 由 repository 提供）。
#[derive(Debug, Clone, Default)]
pub struct InMemorySchemaResolver {
    by_coordinate: BTreeMap<(String, String), SchemaDefinition>,
}

impl InMemorySchemaResolver {
    /// 空解析器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记一个定义。同一 `(schemaId, version)` 重复登记被拒——§4.3 的
    /// 「已发布版本不可静默覆盖」在装配层的对应约束。
    pub fn register(&mut self, definition: SchemaDefinition) -> SchemaResult<()> {
        let coordinate = (
            definition.schema_id().to_text(),
            definition.version().to_string(),
        );
        if self.by_coordinate.contains_key(&coordinate) {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "InMemorySchemaResolver",
                format!(
                    "Schema `{}` 的版本 `{}` 已存在，不得覆盖",
                    coordinate.0, coordinate.1
                ),
                "$.schemas",
            ));
        }
        self.by_coordinate.insert(coordinate, definition);
        Ok(())
    }

    /// 某 Schema 的全部版本标签（诊断用，升序）。
    pub fn versions(&self, schema_id: SchemaId) -> Vec<String> {
        let key = schema_id.to_text();
        self.by_coordinate
            .keys()
            .filter(|(id, _)| id == &key)
            .map(|(_, version)| version.clone())
            .collect()
    }

    /// 已登记数量。
    pub fn len(&self) -> usize {
        self.by_coordinate.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.by_coordinate.is_empty()
    }
}

impl SchemaResolver for InMemorySchemaResolver {
    fn resolve(&self, reference: &SchemaReference) -> SchemaResult<SchemaDefinition> {
        let coordinate = (
            reference.schema_id().to_text(),
            reference.version().as_str().to_string(),
        );
        self.by_coordinate.get(&coordinate).cloned().ok_or_else(|| {
            // 消息里带完整二元坐标：§6.2 要求「返回明确错误」，只说「找不到」不足以定位。
            SchemaFailure::VersionUnavailable.error_at(
                "SchemaResolver",
                format!(
                    "Schema `{}` 的版本 `{}` 不可用（未登记或已撤回，不做版本回退）",
                    coordinate.0, coordinate.1
                ),
                "$.schemaReference",
            )
        })
    }

    fn contains(&self, reference: &SchemaReference) -> bool {
        let coordinate = (
            reference.schema_id().to_text(),
            reference.version().as_str().to_string(),
        );
        self.by_coordinate.contains_key(&coordinate)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::types::{PrimitiveType, TypeDefinition};
    use modlattice_kernel::error::{ErrorCategory, code};

    fn published(version: &str) -> SchemaDefinition {
        let mut definition = SchemaDefinition::draft("taskflow.task", "任务", version).unwrap();
        definition.type_definitions = vec![
            TypeDefinition::scalar("taskflow.task.title", PrimitiveType::String, "标题").unwrap(),
        ];
        definition.begin_validation().unwrap();
        definition.publish(true).unwrap();
        definition
    }

    /// 同一 `SchemaId` 下的另一个已发布版本。
    ///
    /// 必须走 `revise`：`published()` 每次分配新身份，直接拿来当「同 Schema 的第二版」
    /// 会让测试断言的是两件不同的资产（§4.1 身份与版本分离）。
    fn published_of(base: &SchemaDefinition, version: &str) -> SchemaDefinition {
        let mut next = base.revise(version, base.clone()).unwrap();
        next.begin_validation().unwrap();
        next.publish(true).unwrap();
        next
    }

    #[test]
    fn resolution_is_exact_and_carries_the_pinned_version() {
        let mut resolver = InMemorySchemaResolver::new();
        let one = published("1.0.0");
        let two = published_of(&one, "2.0.0");
        let schema_id = one.schema_id();
        resolver.register(one).unwrap();
        resolver.register(two).unwrap();
        let reference = SchemaReference::new(
            schema_id,
            modlattice_model::SchemaVersion::new("2.0.0").unwrap(),
        );
        let resolved = resolver.resolve(&reference).unwrap();
        assert_eq!(resolved.version(), "2.0.0");
        assert_eq!(resolved.schema_id(), reference.schema_id());
        assert_eq!(resolver.versions(schema_id), vec!["1.0.0", "2.0.0"]);
        assert_eq!(resolver.len(), 2);
    }

    #[test]
    fn a_missing_version_is_an_error_not_a_fallback() {
        let mut resolver = InMemorySchemaResolver::new();
        let one = published("1.0.0");
        resolver.register(one.clone()).unwrap();
        // 用已登记的 SchemaId 造一个不存在的版本。
        let registered = published_of(&one, "3.0.0");
        resolver.register(registered.clone()).unwrap();
        let reference = registered.reference();
        let stale = SchemaReference::parse(
            reference.schema_id(),
            "2.5.0", // 该版本从未登记
        )
        .unwrap();
        assert!(!resolver.contains(&stale));
        assert!(resolver.contains(&reference));
        let error = resolver.resolve(&stale).expect_err("缺失版本必须报错");
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
        assert_eq!(error.path.as_deref(), Some("$.schemaReference"));
        // 错误消息带坐标，且不暗示「已回退到 1.0.0」。
        assert!(error.message.contains("2.5.0"), "{}", error.message);
        assert!(!error.message.contains("已回退"), "{}", error.message);
    }

    #[test]
    fn overwriting_a_registered_version_is_refused() {
        let mut resolver = InMemorySchemaResolver::new();
        let first = published("1.0.0");
        let coordinate_owner = first.schema_id();
        resolver.register(first).unwrap();
        let mut impostor = published("1.0.0");
        impostor.identity = crate::SchemaIdentity::from_schema_id(coordinate_owner).unwrap();
        let error = resolver.register(impostor).expect_err("同版本覆盖必须被拒");
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(resolver.len(), 1);
    }

    #[test]
    fn empty_resolver_resolves_nothing() {
        let resolver = InMemorySchemaResolver::new();
        assert!(resolver.is_empty());
        let reference = SchemaReference::parse(
            SchemaId::parse("00000009-0000-4000-8000-000000000000").unwrap(),
            "1.0.0",
        )
        .unwrap();
        assert!(resolver.resolve(&reference).is_err());
    }
}
