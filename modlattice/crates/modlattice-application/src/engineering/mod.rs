//! 模型工程用例编排（P2-5 · MLT-04 系列 / ARCH-003 + 计划文档 §22 布局指令）。
//!
//! ## 定位
//!
//! 计划文档 §22「`modlattice-application` 下新增 engineering 模块（P2-5）」要求本
//! crate 承载该用例入口。实际落地中：
//!
//! - 五层模型体系（[`ModelLayer`] 的 `BUSINESS / REQUIREMENT / DOMAIN / SOFTWARE /
//!   IMPLEMENTATION` + `depth()` + `may_reference()`）位于 [`modlattice_model`]
//!   （`layer.rs`，P2-5 扩至五值）；
//! - 层级纯度门禁 `model_layer_purity_preserved` 位于
//!   `crates/modlattice-runtime/tests/architecture.rs`（P2-5），锁定「五层词表 +
//!   depth 单调 + may_reference 不对称 + 单一定义源」；
//! - 本模块作为**应用侧编排入口锚点**存在：跨层批量操作（Business → Requirement
//!   → Domain → Software → Implementation 的骨架传播）与模型工程用例聚合落在此
//!   模块而不是 Handler 内部（对齐 ADR-005 + MLT-IMPL-07 §12）。
//!
//! ## 与 runtime Handler 的分工
//!
//! Handler 只做 JSON 入参反序列化 + 输出封套；层间引用合法性判定走
//! [`ModelLayer::may_reference`]（P2-5 VERIFIED）；跨层 `ModelReference` 存储侧硬
//! 约束（拒绝同层引用）属阶段 4 完整转换落地。
//!
//! ## 当前状态
//!
//! P2-5 交付时，`ModelLayer` 从四值扩到五值不新增 Capability 行；架构门禁与
//! `layer.rs` 单元测试 92 例覆盖跨层引用规则；本模块只做**类型透传**与**布局锚点**，
//! 阶段 3 引入模型工程批量操作时在此添加具体函数。

// 内部编排模块：variant/method 语义已由模块头表格与各方法 doc 覆盖，此处放宽 crate-level `missing_docs`。
#![allow(missing_docs)]

pub use modlattice_model::{BaselineMember, ModelBaseline, ModelLayer};
