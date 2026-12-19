//! # modlattice-model
//!
//! 模型资产层（MLT-IMPL-04 / MLT-ARCH-003）。`Model` 的身份、层级、内容、修订、
//! 版本、基线与生命周期在此定义。
//!
//! ## 职责
//!
//! - `layer`：`ModelLayer` 四层级，与 `ModelType` 彻底分离（F3 落地模型对象）。
//! - `identity` / `content` / `revision` / `version` / `baseline` / `lifecycle`：
//!   F3 按 MLT-IMPL-04 §14 的目录逐个落地。
//!
//! ## 非职责
//!
//! 不依赖 SQLite、REST、MCP（MLT-IMPL-02 §5.2）；不定义错误分类（复用 kernel）；
//! 不做 Schema 校验（归 modlattice-schema，ADR-018）。

pub mod layer;

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-model";

// 公共 API 显式收口（MLT-IMPL-02 §15）。
pub use layer::ModelLayer;
