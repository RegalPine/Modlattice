//! 类型系统（MLT-IMPL-05 §5）。
//!
//! | 文件 | §N | 内容 |
//! |---|---|---|
//! | `primitive_type` | §5.1 | 十类基础类型（封闭词表，interim 口径见模块文档） |
//! | `field_definition` | §5.2 | 字段六要素 + 稳定内部身份 |
//! | `type_definition` | §4/§5.1 | [`TypeKey`] / [`TypeRef`] / [`TypeDefinition`] |
//! | `relationship_definition` | §5.3 | 五类关系语义 + 结构化基数 |
//! | `constraint_definition` | §4/§9.3 | 约束声明 + 规则六要素挂钩 |
//! | `extension_definition` | §4/§7.2 | 扩展清单（「不支持的类型扩展」的判定依据） |
//! | `type_registry` | §5.1 尾句 | 可扩展点：具名类型注册表 |

mod constraint_definition;
mod extended_type;
mod extension_definition;
mod field_definition;
mod primitive_type;
mod relationship_definition;
mod type_definition;
mod type_registry;

pub use constraint_definition::{
    ConstraintDefinition, ConstraintKey, ConstraintKind, ConstraintTarget, MachineCheckable,
    RuleIdentity,
};
pub use extended_type::ExtendedType;
pub use extension_definition::{ExtensionDefinition, ExtensionKey, ExtensionPayload};
pub use field_definition::{FIELD_NAMESPACE, FieldDefinition, FieldIdentity, FieldKey};
pub use primitive_type::PrimitiveType;
pub use relationship_definition::{
    RelationshipCardinality, RelationshipDefinition, RelationshipDefinitionBuilder,
    RelationshipKey, RelationshipKind,
};
pub use type_definition::{
    IdentifierRule, NumberBound, RecordField, TypeDefinition, TypeKey, TypeRef, UnknownFieldPolicy,
};
pub use type_registry::TypeRegistry;
