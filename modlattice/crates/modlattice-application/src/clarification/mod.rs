//! 澄清决策用例编排（P2-3 · MLT-05-04 / MLT-05-05 / MLT-02-05 + 计划文档 §22 布局指令）。
//!
//! ## 定位
//!
//! 计划文档 §22「`modlattice-application` 下新增 clarification 模块（P2-3）」要求本
//! crate 承载该用例入口。实际落地中：
//!
//! - 领域对象（[`ClarificationItem`]、[`ClarificationStatus`]、[`DecisionRecord`]、
//!   [`Finding`]、[`AnalysisDimension`]、[`ClarificationSeverity`]、[`ClarificationId`]、
//!   [`DecisionOption`]）与分析原语（[`detect_ambiguity`] 等）位于
//!   [`modlattice_requirement`]（`clarification.rs` + `analysis.rs`）；
//! - 三条 Capability（`requirement.analysis.detect` / `requirement.clarification.open`
//!   / `requirement.clarification.resolve`）的 Handler 位于
//!   `modlattice-runtime::capability::requirement`；
//! - 本模块作为**应用侧编排入口锚点**存在：Agent 参与（阶段 3 承接）与 UI 交互
//!   （阶段 7 承接）在扩展现有 Capability Handler 时，若需要在跨用例层做上下文
//!   聚合，落点在此模块而不是 Handler 内部（对齐 ADR-005「应用服务是唯一能力入口」
//!   + MLT-IMPL-07 §12「用例逻辑不得写进 Handler」）。
//!
//! ## 与 runtime Handler 的分工
//!
//! Handler 只做 JSON 入参反序列化 + 输出封套；澄清生命周期不变式
//! （OPEN → IN_REVIEW → RESOLVED / REJECTED → CLOSED）由
//! [`ClarificationItem::transition_to`] / [`ClarificationItem::resolve`] 保证；
//! 阶段 3 引入 Agent 编排时，跨 item 的批量决策、上下文摘要、审计留痕等动作在
//! 本模块承接，不再新增领域规则到 modlattice-requirement 或 modlattice-runtime。
//!
//! ## 当前状态
//!
//! P2-3 交付时，三条 Capability Handler 直接调用 `modlattice_requirement::analysis::*`
//! 与 `ClarificationItem::*` 完成用例（`crates/modlattice-runtime/tests/
//! requirement_clarification_e2e.rs` 11 例覆盖）；本模块只做**类型透传**与**布局锚点**，
//! 阶段 3 引入跨 item 编排时在此添加具体函数。

// 内部编排模块：variant/method 语义已由模块头表格与各方法 doc 覆盖，此处放宽 crate-level `missing_docs`。
#![allow(missing_docs)]

pub use modlattice_requirement::{
    AnalysisDimension, ClarificationId, ClarificationItem, ClarificationSeverity,
    ClarificationStatus, DecisionOption, DecisionRecord, Finding,
};
pub use modlattice_requirement::{
    detect_ambiguity, detect_completeness, detect_conflict, detect_verifiability,
};
