//! 健全性与信任评估（MLT-FV-009 §5.1、§5.4 / MDP6-05，A11）。
//!
//! [`TrustLevel`] 表达「FSIR 产出可信到什么程度」（T0~T4，取值权威 = MLT-FV-009 §5.1），
//! [`ProofStatus`] 表达「证明状态」——两者是**正交维度**（MLT-FV-009 §5.4：等级与证明状态
//! 分离）。本模块在类型层落实这一分离：[`TrustAssessment`] 有 `level` 与 `proof_status`
//! 两个**独立字段**，两个枚举无同名变体，`assess` 绝不把任一维度赋值给另一维度。
//!
//! ## 门禁红线（计划 §9 / 硬约束）
//!
//! - [`TrustLevel`] 的 `as_str` **不得含** FV 结论字面量（`PROVED`/`DISPROVED`/`DISCHARGED`/
//!   `REFUTED`/`INVALIDATED`/`IN_VERIFICATION`）；一律带 `TRUST_` 前缀避让（Step H 的
//!   `architecture.rs` 断言逐词去重）。
//! - 定量可信度复用 `modlattice-formal::metrics::CredibilityMetrics`（多维，不塌单一分数），
//!   在 runtime 侧计算；本模块只给**定性等级**，信任投影进 `extensions`，不进 decision_digest。
//! - **未登记公理/假设 → `Err`**（对齐 `lean.rs` 的 `CORE_AXIOMS` 审计关系）：`assess` 见
//!   空公理集直接判失败，不得对「无据信任」给出等级。

use modlattice_kernel::{DomainResult, EntityId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;

// ─────────────────────────────────────────────────────────────────────────────
// TrustLevel（MLT-FV-009 §5.1，T0~T4）
// ─────────────────────────────────────────────────────────────────────────────

/// 信任等级（MLT-FV-009 §5.1，5 级）。`as_str` 带 `TRUST_` 前缀避让 FV 结论词表。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum TrustLevel {
    /// T0：未验证（默认最低，或后端 ERROR 坍缩而来）。
    T0Unverified,
    /// T1：仅结构检查通过。
    T1StructurallyChecked,
    /// T2：经引擎验证（形式化后端给出结果）。
    T2EngineVerified,
    /// T3：产物经核验（工件/证明对象本身被检查）。
    T3ArtifactChecked,
    /// T4：可复现验证（独立复算成立）。
    T4ReproduciblyVerified,
}

impl TrustLevel {
    /// 全部取值（自低到高）。
    pub const ALL: [TrustLevel; 5] = [
        TrustLevel::T0Unverified,
        TrustLevel::T1StructurallyChecked,
        TrustLevel::T2EngineVerified,
        TrustLevel::T3ArtifactChecked,
        TrustLevel::T4ReproduciblyVerified,
    ];

    /// 稳定文本（带前缀避让 FV 结论词）。
    pub fn as_str(self) -> &'static str {
        match self {
            TrustLevel::T0Unverified => "TRUST_T0_UNVERIFIED",
            TrustLevel::T1StructurallyChecked => "TRUST_T1_STRUCTURAL",
            TrustLevel::T2EngineVerified => "TRUST_T2_ENGINE",
            TrustLevel::T3ArtifactChecked => "TRUST_T3_ARTIFACT",
            TrustLevel::T4ReproduciblyVerified => "TRUST_T4_REPRODUCIBLE",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// ProofStatus（MLT-FV-009 §5.4：与 TrustLevel 分离的独立维度）
// ─────────────────────────────────────────────────────────────────────────────

/// 证明状态（独立于 [`TrustLevel`]）。本枚举与 `TrustLevel` 无同名变体，类型层禁止互相赋值。
///
/// 取值刻意避开 FV 结论字面量：`Proven`/`Refuted` 等词属 FV 内核权威口径，FSIR 侧不复制，
/// 故此处以「证明进度」语义命名。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ProofStatus {
    /// 尚未发起证明。
    NotStarted,
    /// 证明依赖未确认假设（结论条件成立才有效）。
    Conditional,
    /// 证明已由后端给出（结果另存 FV 侧，FSIR 不复述结论词）。
    DischargedByBackend,
    /// 证明无法给出（超时/资源/能力边界等，非「命题被否」）。
    Indeterminate,
}

impl ProofStatus {
    /// 全部取值。
    pub const ALL: [ProofStatus; 4] = [
        ProofStatus::NotStarted,
        ProofStatus::Conditional,
        ProofStatus::DischargedByBackend,
        ProofStatus::Indeterminate,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            ProofStatus::NotStarted => "PROOF_NOT_STARTED",
            ProofStatus::Conditional => "PROOF_CONDITIONAL",
            ProofStatus::DischargedByBackend => "PROOF_DISCHARGED_BACKEND",
            ProofStatus::Indeterminate => "PROOF_INDETERMINATE",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EngineVerdict（后端结果的抽象，不含 FV 结论词）
// ─────────────────────────────────────────────────────────────────────────────

/// 后端给出结果的粗粒度归类（供 `assess` 判定信任上探；不含 FV 结论字面量）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum EngineVerdict {
    /// 未运行（缺环境/被跳过）。
    NotRun,
    /// 给出结论（成功判定，具体结论词由 FV 侧承载）。
    Conclusive,
    /// 不确定（超时/资源/能力边界，不得据此升信任）。
    Inconclusive,
    /// 后端错误（信任坍缩至 T0）。
    Error,
}

// ─────────────────────────────────────────────────────────────────────────────
// TrustAssessment + assess
// ─────────────────────────────────────────────────────────────────────────────

/// 信任评估输入。
#[derive(Debug, Clone)]
pub struct TrustEvidence {
    /// 已登记公理（空集视为「无据」，`assess` 直接判 `Err`）。
    pub registered_axioms: Vec<String>,
    /// 未确认（仍 Proposed）的假设引用；非空则信任不得越过 T1。
    pub unconfirmed_assumption_refs: Vec<EntityId>,
    /// 后端结果归类。
    pub engine_verdict: EngineVerdict,
    /// 产物是否经独立核验。
    pub artifact_checked: bool,
    /// 是否可复现。
    pub reproducible: bool,
}

/// 信任评估结果：`level` 与 `proof_status` 两个独立维度（§5.4 分离）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustAssessment {
    /// 信任等级（§5.1）。
    pub level: TrustLevel,
    /// 证明状态（§5.4，独立于等级）。
    pub proof_status: ProofStatus,
}

/// 评估 FSIR 产出的信任等级与证明状态。
///
/// 规则（承接计划 §9 与 MLT-FV-009 §5.1/§5.4）：
/// - 公理未登记（`registered_axioms` 空）→ `Err`（对齐 `CORE_AXIOMS` 审计，不给无据信任打分）；
/// - `EngineVerdict::Error` → `T0`（ERROR⇒T0）；
/// - 存在未确认假设 → 至多 `T1`（未批准假设→等级不升），且 `proof_status = Conditional`；
/// - `Inconclusive` / `NotRun` → 至多 `T1`，`proof_status` 分别 `Indeterminate` / `NotStarted`；
/// - `Conclusive` 且假设全确认 → 上探 `T2`，`artifact_checked`→`T3`，`reproducible`→`T4`，
///   `proof_status = DischargedByBackend`（T2~T4 时）。
///
/// 高信任**不掩盖**覆盖/支持缺口：本函数与覆盖度、后端能力矩阵互不引用（正交），调用方须
/// 各自判定后再合并呈现。
///
/// # Errors
///
/// [`ModelFailure::InvariantViolation`]：公理未登记。
pub fn assess(evidence: &TrustEvidence) -> DomainResult<TrustAssessment> {
    if evidence.registered_axioms.is_empty() {
        return Err(ModelFailure::InvariantViolation.error_at(
            "TrustAssessment",
            "信任评估要求已登记公理（对齐 lean CORE_AXIOMS 审计），不得为无据信任打分",
            "$.registeredAxioms",
        ));
    }

    // ERROR ⇒ T0，优先于其它判定。
    if evidence.engine_verdict == EngineVerdict::Error {
        return Ok(TrustAssessment {
            level: TrustLevel::T0Unverified,
            proof_status: ProofStatus::Indeterminate,
        });
    }

    let has_unconfirmed = !evidence.unconfirmed_assumption_refs.is_empty();

    let level = match evidence.engine_verdict {
        EngineVerdict::NotRun | EngineVerdict::Inconclusive => TrustLevel::T1StructurallyChecked,
        EngineVerdict::Conclusive if has_unconfirmed => TrustLevel::T1StructurallyChecked,
        EngineVerdict::Conclusive => {
            if evidence.reproducible {
                TrustLevel::T4ReproduciblyVerified
            } else if evidence.artifact_checked {
                TrustLevel::T3ArtifactChecked
            } else {
                TrustLevel::T2EngineVerified
            }
        }
        // Error 分支已在上面提前返回。
        EngineVerdict::Error => TrustLevel::T0Unverified,
    };

    let proof_status = match evidence.engine_verdict {
        EngineVerdict::NotRun => ProofStatus::NotStarted,
        EngineVerdict::Inconclusive => ProofStatus::Indeterminate,
        EngineVerdict::Conclusive if has_unconfirmed => ProofStatus::Conditional,
        EngineVerdict::Conclusive => ProofStatus::DischargedByBackend,
        EngineVerdict::Error => ProofStatus::Indeterminate,
    };

    Ok(TrustAssessment {
        level,
        proof_status,
    })
}
