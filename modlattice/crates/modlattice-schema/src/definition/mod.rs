//! Schema 定义（MLT-IMPL-05 §4）。
//!
//! | 文件 | §N | 内容 |
//! |---|---|---|
//! | `schema_identity` | §4.1 | [`SchemaIdentity`]：名称/版本/摘要都不能替代 SchemaId |
//! | `schema_status` | §4.3 | [`SchemaStatus`] 五态转换表（**无 `VALID`**） |
//! | `schema_metadata` | §4 | [`SchemaMetadata`] 四项：Name/Description/Version/Status |
//! | `schema_definition` | §2.4/§4 | [`SchemaDefinition`] 八段聚合 + 修订通道 |

mod schema_definition;
mod schema_identity;
mod schema_metadata;
mod schema_status;

pub use schema_definition::{JSON_SCHEMA_DIALECT, SchemaDefinition};
pub use schema_identity::SchemaIdentity;
pub use schema_metadata::{SchemaMetadata, SchemaName};
pub use schema_status::SchemaStatus;
