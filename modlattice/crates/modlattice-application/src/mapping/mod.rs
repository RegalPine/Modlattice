//! 模型映射用例编排（P2-4 + P2-6 · MLT-05-07 / MLT-07-04 / ARCH-006 + 计划文档 §22 布局指令）。
//!
//! ## 定位
//!
//! 计划文档 §22「`modlattice-application` 下新增 mapping 模块（P2-6）」要求本 crate
//! 承载该用例入口。实际落地中：
//!
//! - 领域侧映射原语（[`map_requirement`] / [`map_requirements`] +
//!   [`DomainModelSkeleton`] / [`MappingOutcome`] / [`BusinessObjectSkeleton`] /
//!   [`DomainEventSkeleton`] / [`DataContractField`] / [`VerificationContract`]）
//!   位于 [`modlattice_requirement`]（`mapping.rs`，P2-4）；
//! - 模型侧转换原语（`apply_mapping_rules` / `derive_element`）位于
//!   `modlattice-runtime::capability::model`（P2-6），由架构门禁
//!   `mapping_is_capability_entry_only` 锁定「映射必经 Capability 入口，不得旁路」；
//! - 本模块作为**应用侧编排入口锚点**存在：阶段 3 引入 Agent 编排、阶段 4 引入完整
//!   双向转换时，跨 requirement → model → mapping.apply 的用例聚合落在此模块而不是
//!   Handler 内部（对齐 ADR-005 + MLT-IMPL-07 §12）。
//!
//! ## 与 runtime Handler 的分工
//!
//! Handler 只做 JSON 入参反序列化 + 输出封套；`requirement.model.map` 的追溯边
//! 自动补全（[`modlattice_model::RequirementAssociation`]）落 modlattice-requirement；
//! `model.mapping.apply` / `model.element.derive` 的规则表达式落 modlattice-runtime。
//! 本模块承担跨切片用例编排：例如「先 map_requirement → 再 apply_mapping_rules →
//! 再 derive_element」的多段流水线在阶段 4 完整转换接入时在此聚合。
//!
//! ## 当前状态
//!
//! P2-4 / P2-6 交付时，两条 Capability Handler 分别调用
//! `modlattice_requirement::map_requirement` 与 `modlattice-runtime::capability::model::apply_mapping_rules`
//! 完成用例（`requirement_mapping_e2e.rs` 8 例 + `model_mapping_e2e.rs` 9 例覆盖）；
//! 本模块只做**类型透传**与**布局锚点**，阶段 3 / 阶段 4 引入跨能力编排时在此添加具体函数。

// 内部编排模块：variant/method 语义已由模块头表格与各方法 doc 覆盖，此处放宽 crate-level `missing_docs`。
#![allow(missing_docs)]

pub use modlattice_requirement::{
    BusinessObjectSkeleton, DataContractField, DomainEventSkeleton, DomainModelSkeleton,
    MappingOutcome, VerificationContract, map_requirement, map_requirements,
};
