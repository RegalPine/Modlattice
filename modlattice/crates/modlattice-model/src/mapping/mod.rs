//! 跨模型映射领域类型（MLT-MODEL-04 / MDP5-01）。
//!
//! 本模块承载「不同模型之间的元素映射如何定义、分类与冲突裁决」的领域类型：
//! 映射定义（[`definition`]）、映射种类与方向（[`kind`]）、映射规则（[`rule`]）、
//! 冲突与裁决（[`conflict`]）。
//!
//! ## 落点与零第二套（计划 §8 / MC-07 / D4）
//!
//! 依权威判定 MDP1-evidence §3.9，全部落在 `modlattice-model::mapping` 子模块——
//! **零新建 crate、零改 `CRATES`/`deps-check` 分组/Cargo.toml members**。映射执行入口
//! 保留在 `modlattice-runtime::capability::model`（既有 `model.mapping.apply` /
//! `model.element.derive`），本模块只定义类型与领域不变式，不承载执行逻辑。
//!
//! ## 边界：映射 ≠ 生成 ≠ Prototype Mapping（MLT-MODEL-04 §2.4）
//!
//! [`MappingKind`] 词表不含工件生成语义；`TraceKind::GeneratedBy` 属生成轨道，不属映射
//! 轨道。映射是「模型元素之间的关系声明」，生成是「从模型产出工件」，二者入口与词表分离。
//!
//! ## 首期范围（P0，计划 §8 不做清单）
//!
//! 首期只做映射定义类型、规则类型、冲突/裁决类型与词表锁测试。Hoare-style 规范（§11.2）、
//! Lean 形式化映射（§11.3）、智能映射（§13 P2）**不做**。

pub mod conflict;
pub mod definition;
pub mod kind;
pub mod rule;

pub use conflict::{AdjudicationOption, DecisionRecord, MappingConflictKind};
pub use definition::MappingDefinition;
pub use kind::{MappingDirection, MappingKind};
pub use rule::{MappingRule, RuleStatus};
