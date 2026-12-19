//! 解析与解析器（MLT-IMPL-05 §6.2 / §7.2 / §8）。
//!
//! | 文件 | §N | 职责 |
//! |---|---|---|
//! | `schema_resolver` | §6.2 | 按钉定引用取 Schema 定义；禁选最新、禁静默回退 |
//! | `type_resolver` | §7.2 | 实例值的六类类型识别，问题带字段路径 |
//! | `reference_resolver` | §8 | Model / Schema 引用的五问判定 |

mod reference_resolver;
mod schema_resolver;
mod type_resolver;

pub use reference_resolver::{
    DirectoryEntry, DirectoryReferenceResolver, FORBIDDEN_LATEST, ParsedReference, ReferenceKind,
    ReferenceOutcome, ReferenceProblem, ReferenceRequest, ReferenceResolver, ResolvedTarget,
    collect_reference_candidates, is_reference_text, parse_reference,
};
pub use schema_resolver::{InMemorySchemaResolver, SchemaResolver};
pub use type_resolver::{TypeResolver, TypeRule, TypeRules};
