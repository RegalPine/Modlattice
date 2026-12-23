//! 跨模型一致性领域类型（MLT-MODEL-07 / MDP5-03）。
//!
//! 本模块承载「跨模型一致性检查的规则、层次与报告」的领域类型：
//! 一致性规则（[`rule`]）、检查层次（[`layer`]）、检查报告（[`report`]）。
//!
//! ## 落点与零第二套
//!
//! 依权威判定 MDP1-evidence §3.10，一致性领域类型落 `modlattice-model::consistency`，
//! 执行引擎落 `modlattice-runtime::capability::consistency`——**零新建 crate、零改
//! deps-check / architecture / Cargo.toml**。
//!
//! ## 首期范围（P0，计划 §8 不做清单）
//!
//! C0~C3 做确定性结构/身份/引用检查；C4 仅产出占位（不做 Hoare/Lean/SMT 求解，属 P6）。
//! 智能规则推断、自动修复（P2）**不做**。

pub mod layer;
pub mod report;
pub mod rule;

pub use layer::ConsistencyLayer;
pub use report::{ConsistencyFinding, ConsistencyReport, ConsistencyStatus};
pub use rule::{ConsistencyRuleKind, ConsistencyScope, ConsistencySeverity};
