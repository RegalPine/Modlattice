//! 模型修订序列（MLT-IMPL-04 §8）。
//!
//! §14 的文件建议里还有 `revision/revision_number.rs`；`RevisionNumber` 已作为值对象定义在
//! `modlattice-kernel::value`（F2 / IMPL-03 §9.2），在此再造就是第二套序号口径，故本模块
//! 只保留模型修订对象本身，序号沿用 kernel 类型（§14 末句允许按实际规模调整文件拆分）。

mod model_revision;

pub use model_revision::{ModelRevision, RevisionRestore};
