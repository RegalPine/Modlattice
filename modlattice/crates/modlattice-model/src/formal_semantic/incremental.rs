//! 增量影响分析与证明失效规则（MLT-MODEL-POC-17 §8.3 / MDP7-02，A14）。
//!
//! 本模块只承载「变更类别 → 失效处置」的**纯规则函数**与其词表，落在 model 层（仅依赖
//! `modlattice-kernel`）。计划 §10 判据要求「变更必触发影响分析；不确定影响显式标记；失效
//! 传播可复现」。
//!
//! ## 零第二套图算法（硬约束）
//!
//! 影响**传播**（依赖图遍历、可达集计算）复用既有
//! `modlattice-traceability::impact::ImpactAnalyzer`（有界 BFS，`ImpactType::Unknown` 表不确定影响），
//! 由 runtime 侧 `capability::incremental` 编排调用。**本模块绝不做图遍历、绝不 import
//! traceability**（model→kernel 叶子纪律）——只把「已算出的受影响项 + 变更类别 + 深度」归一为
//! 一个 [`InvalidationDecision`]。`architecture.rs` 断言扫描 model 源码不含 `ImpactAnalyzer`/
//! `traceability` 以坐实此点。
//!
//! ## 不确定影响显式标记（硬判据）
//!
//! [`invalidation_rule`] 对 `uncertain = true`（来自 `ImpactType::Unknown`）一律返回
//! [`Indeterminate`](InvalidationDecision::Indeterminate)，**绝不默认 UNCHANGED**——承接计划 §14
//! 零静默丢弃闸：影响面不明必须显式标注，交调用方呈现而非吞掉。
//!
//! ## 有界护栏
//!
//! [`MAX_IMPACT_REFS`] 沿用既有 `MAX_RELATIONS_CHECK` 命名纪律：受影响引用数超界时 runtime
//! 侧据此判 BLOCKED 而非拖垮内存（超限→BLOCKED 非 OOM）。
//!
//! ## 词表避让（计划 §10 门禁红线）
//!
//! [`InvalidationDecision`] 取值刻意**不含** FV 结论词 `INVALIDATED`，也不含执行十一态字面量；
//! [`ChangeClass`] 取值为 `*_CHANGED` 语义，均与外部三词表无碰撞。由 `architecture.rs` 的
//! `evidence_incremental_and_consistency_vocabularies_stay_disjoint` 逐词去重。

use serde::{Deserialize, Serialize};

/// 受影响引用上界（超限 runtime 侧判 BLOCKED，而非拖垮资源；沿用既有护栏命名纪律）。
pub const MAX_IMPACT_REFS: usize = 1_000;

/// 判定受影响引用集是否已越过有界护栏（供 runtime 侧超限→BLOCKED 非 OOM）。
#[must_use]
pub fn impact_refs_truncated(count: usize) -> bool {
    count > MAX_IMPACT_REFS
}

/// 影响传播「深到一定程度即整体重验」的保守深度阈（>= 该深度时多数变更升级为全量重验）。
const DEEP_IMPACT_DEPTH: usize = 3;

// ─────────────────────────────────────────────────────────────────────────────
// ChangeClass（POC-17 §8.3 变更类别）
// ─────────────────────────────────────────────────────────────────────────────

/// 触发增量分析的变更类别（MLT-MODEL-POC-17 §8.3）。
///
/// 取值为纯语义标签，与执行态/FV 结论词无碰撞。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ChangeClass {
    /// 类型定义变更（结构根基，级联面广）。
    TypeChanged,
    /// 逻辑约束变更（直接影响对应义务）。
    ConstraintChanged,
    /// 形式化映射变更（版本/规则/覆盖策略调整）。
    MappingChanged,
    /// 假设变更（soundness 根基，须全量重验）。
    AssumptionChanged,
    /// 抽象变更（保真根基，须全量重验）。
    AbstractionChanged,
    /// 依赖变更（下游受影响，按深度决定重验范围）。
    DependencyChanged,
}

impl ChangeClass {
    /// 全部取值。
    pub const ALL: [ChangeClass; 6] = [
        ChangeClass::TypeChanged,
        ChangeClass::ConstraintChanged,
        ChangeClass::MappingChanged,
        ChangeClass::AssumptionChanged,
        ChangeClass::AbstractionChanged,
        ChangeClass::DependencyChanged,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeClass::TypeChanged => "TYPE_CHANGED",
            ChangeClass::ConstraintChanged => "CONSTRAINT_CHANGED",
            ChangeClass::MappingChanged => "MAPPING_CHANGED",
            ChangeClass::AssumptionChanged => "ASSUMPTION_CHANGED",
            ChangeClass::AbstractionChanged => "ABSTRACTION_CHANGED",
            ChangeClass::DependencyChanged => "DEPENDENCY_CHANGED",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// InvalidationDecision（POC-17 §8.3 失效处置）
// ─────────────────────────────────────────────────────────────────────────────

/// 增量失效处置决策（MLT-MODEL-POC-17 §8.3）。
///
/// **刻意不含** FV 结论词 `INVALIDATED`（那是 FV 内核对证明对象的终局判定，FSIR 侧不复述），
/// 也不含任何执行态字面量。本枚举表达「下游该重做到什么程度」，是过程性处置而非结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum InvalidationDecision {
    /// 无影响：无需重验。
    Unchanged,
    /// 证据过期：结论仍参考，但标记待刷新（不立即作废）。
    ProofStale,
    /// 相关义务需重跑（局部失效传播）。
    ObligationRerun,
    /// 需全量重验（soundness/保真根基变动或影响过深）。
    FullRevalidate,
    /// 不确定：影响面不明（来自 `ImpactType::Unknown`），显式标注交呈现，绝不静默判无影响。
    Indeterminate,
}

impl InvalidationDecision {
    /// 全部取值。
    pub const ALL: [InvalidationDecision; 5] = [
        InvalidationDecision::Unchanged,
        InvalidationDecision::ProofStale,
        InvalidationDecision::ObligationRerun,
        InvalidationDecision::FullRevalidate,
        InvalidationDecision::Indeterminate,
    ];

    /// 稳定文本（`Indeterminate` 带 `IMP_` 前缀以区别于诊断侧 `INDETERMINATE`）。
    pub fn as_str(self) -> &'static str {
        match self {
            InvalidationDecision::Unchanged => "UNCHANGED",
            InvalidationDecision::ProofStale => "PROOF_STALE",
            InvalidationDecision::ObligationRerun => "OBLIGATION_RERUN",
            InvalidationDecision::FullRevalidate => "FULL_REVALIDATE",
            InvalidationDecision::Indeterminate => "IMP_INDETERMINATE",
        }
    }

    /// 是否触发实际失效动作（需落 `invalidate_relationship` 的档：stale/rerun/full）。
    /// `Unchanged` 与 `Indeterminate` 不触发失效（后者仅显式标注，不擅自作废）。
    #[must_use]
    pub fn triggers_invalidation(self) -> bool {
        matches!(
            self,
            InvalidationDecision::ProofStale
                | InvalidationDecision::ObligationRerun
                | InvalidationDecision::FullRevalidate
        )
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// invalidation_rule（纯函数：变更事实 → 失效处置）
// ─────────────────────────────────────────────────────────────────────────────

/// 纯函数：由「变更类别 + 传播深度 + 影响是否确定」给出失效处置（POC-17 §8.3 规则表）。
///
/// 规则（同输入同输出，确定性可复现）：
/// - `uncertain = true`（影响面不明）→ [`Indeterminate`](InvalidationDecision::Indeterminate)，
///   优先于一切（禁默认静默）；
/// - [`AssumptionChanged`](ChangeClass::AssumptionChanged) /
///   [`AbstractionChanged`](ChangeClass::AbstractionChanged) → [`FullRevalidate`](InvalidationDecision::FullRevalidate)
///   （soundness / 保真根基变动，整体重验）；
/// - [`ConstraintChanged`](ChangeClass::ConstraintChanged) → [`ObligationRerun`](InvalidationDecision::ObligationRerun)
///   （仅受影响义务重跑）；
/// - [`TypeChanged`](ChangeClass::TypeChanged) / [`DependencyChanged`](ChangeClass::DependencyChanged) /
///   [`MappingChanged`](ChangeClass::MappingChanged)：浅层（`depth < DEEP_IMPACT_DEPTH`）为
///   [`ObligationRerun`](InvalidationDecision::ObligationRerun) / [`ProofStale`](InvalidationDecision::ProofStale)，
///   深层（`depth >= DEEP_IMPACT_DEPTH`）保守升级为 [`FullRevalidate`](InvalidationDecision::FullRevalidate)。
#[must_use]
pub fn invalidation_rule(
    change: ChangeClass,
    depth: usize,
    uncertain: bool,
) -> InvalidationDecision {
    // 不确定影响优先，显式标注而非默认无影响。
    if uncertain {
        return InvalidationDecision::Indeterminate;
    }
    match change {
        // 根基变动：无论深浅一律全量重验。
        ChangeClass::AssumptionChanged | ChangeClass::AbstractionChanged => {
            InvalidationDecision::FullRevalidate
        }
        // 约束变动：仅受影响义务重跑（不级联结构）。
        ChangeClass::ConstraintChanged => InvalidationDecision::ObligationRerun,
        // 结构/依赖/映射变动：浅层局部，深层保守全量。
        ChangeClass::TypeChanged | ChangeClass::DependencyChanged => {
            if depth >= DEEP_IMPACT_DEPTH {
                InvalidationDecision::FullRevalidate
            } else {
                InvalidationDecision::ObligationRerun
            }
        }
        ChangeClass::MappingChanged => {
            if depth >= DEEP_IMPACT_DEPTH {
                InvalidationDecision::FullRevalidate
            } else {
                InvalidationDecision::ProofStale
            }
        }
    }
}
