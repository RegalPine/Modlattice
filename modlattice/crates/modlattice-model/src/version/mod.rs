//! 正式发布版本（MLT-IMPL-04 §9）。
//!
//! §14 的文件建议在此逐条对应：`version/model_version.rs` + `version/version_label.rs`。

mod model_version;
mod version_label;

pub use model_version::{ModelVersion, VersionRestore};
pub use version_label::VersionLabel;
