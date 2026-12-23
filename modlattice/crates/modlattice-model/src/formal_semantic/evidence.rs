//! 证据存储治理与复现等级（MLT-MODEL-POC-16 §4/§8.3/§10.3 / MDP7-01，A13）。
//!
//! 本模块只承载「复现等级」这一**定性领域判定**与其**纯函数**，落在 model 层（仅依赖
//! `modlattice-kernel`）。计划 §10 判据要求「证据完整性与内容完整性分开判定；复现等级可复跑
//! 验证；存储不突破 SQLite-only」——本模块落实前两条为类型层结构，第三条由 runtime 侧复用既有
//! `SqliteEvidenceLedger` 承接（本模块绝不新建证据存储引擎）。
//!
//! ## 两完整性分开（硬判据）
//!
//! [`EvidenceAssessment`] 用**两个独立字段**分别表达：
//! - **证据完整性**（[`is_evidence_complete`](EvidenceAssessment::is_evidence_complete)）：证据记录/
//!   引用是否齐备（`artifact_refs` 非空），对应 POC-16 §4「有没有留下可核验的记录」；
//! - **内容完整性**（[`is_content_complete`](EvidenceAssessment::is_content_complete)）：留存的工件
//!   内容是否经摘要校验（`content_digest_matches`），对应 POC-16 §10.3「记录的内容对不对」。
//!
//! 二者是正交维度：证据齐备但摘要不符（`content_digest_matches=false`）与证据缺失但局部摘要匹配
//! 是不同失效，[等级判定](assess_reproduction) 要求二者**同时**满足才允许越过最低档。
//!
//! ## 与信任等级的关系（不复用、分列）
//!
//! [`ReproductionGrade`] 表达「证据能否复现」，[`TrustLevel`](super::trust::TrustLevel) 表达「结论可
//! 信到什么程度」——MLT-FV-009 明令二者是不同维度（`TrustLevel::T4ReproduciblyVerified` 是信任上探
//! 到「可复现」的**结果**，复现等级是「复现做到哪一步」的**过程**）。本模块不复用 `TrustLevel` 作复现
//! 等级，避免把两个概念塌成一个。
//!
//! ## 词表避让（计划 §10 门禁红线）
//!
//! [`ReproductionGrade`] 的 `as_str` 一律带 `REPRO_` 前缀，避让执行十一态与 FV 结论词，由
//! `architecture.rs` 的 `evidence_incremental_and_consistency_vocabularies_stay_disjoint` 逐词去重。

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────────────────────
// ReproductionGrade（POC-16 §8.3，R0~R4）
// ─────────────────────────────────────────────────────────────────────────────

/// 复现等级（MLT-MODEL-POC-16 §8.3，5 档，自低到高）。
///
/// 变体声明顺序即等级升序（`Ord` 由此派生）：仅可追溯 < 内容可核验 < 环境可复原 <
/// 执行可复现 < 结果可复现。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum ReproductionGrade {
    /// R0：可追溯——证据记录齐备，可指回来源（最低档）。
    ReproTraceable,
    /// R1：内容可核验——证据齐备且工件内容经摘要校验命中。
    ReproContentVerifiable,
    /// R2：环境可复原——在 R1 之上，运行环境/工具版本已登记可复原。
    ReproEnvRestorable,
    /// R3：执行可复现——在 R2 之上，有独立复跑证据（重跑成立）。
    ReproExecReproducible,
    /// R4：结果可复现——在 R3 之上，复跑结果摘要稳定一致（最高档）。
    ReproResultReproducible,
}

impl ReproductionGrade {
    /// 全部取值（自低到高）。
    pub const ALL: [ReproductionGrade; 5] = [
        ReproductionGrade::ReproTraceable,
        ReproductionGrade::ReproContentVerifiable,
        ReproductionGrade::ReproEnvRestorable,
        ReproductionGrade::ReproExecReproducible,
        ReproductionGrade::ReproResultReproducible,
    ];

    /// 稳定文本（带 `REPRO_` 前缀避让执行/FV 词表）。
    pub fn as_str(self) -> &'static str {
        match self {
            ReproductionGrade::ReproTraceable => "REPRO_TRACEABLE",
            ReproductionGrade::ReproContentVerifiable => "REPRO_CONTENT_VERIFIABLE",
            ReproductionGrade::ReproEnvRestorable => "REPRO_ENV_RESTORABLE",
            ReproductionGrade::ReproExecReproducible => "REPRO_EXEC_REPRODUCIBLE",
            ReproductionGrade::ReproResultReproducible => "REPRO_RESULT_REPRODUCIBLE",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// EvidenceAssessment（两完整性分列 + 复现过程事实）
// ─────────────────────────────────────────────────────────────────────────────

/// 复现等级评估输入（POC-16 §4 两完整性 + §8.3 复现阶梯事实）。
///
/// 字段刻意分列，**不得**用单一布尔「证据 OK」概括：`is_evidence_complete` 与
/// `is_content_complete` 是两个独立可判定的失效面。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvidenceAssessment {
    /// 证据完整性：证据记录/工件引用齐备（`artifact_refs` 非空）。
    pub artifact_refs_nonempty: bool,
    /// 内容完整性：留存工件的内容摘要经校验命中（`ContentDigest::of_canonical` 口径）。
    pub content_digest_matches: bool,
    /// 环境/工具版本是否已登记、可复原。
    pub environment_recorded: bool,
    /// 独立复跑后结果摘要是否稳定一致（对应 R4）。
    pub result_digest_stable: bool,
}

impl EvidenceAssessment {
    /// 证据完整性（记录是否齐备）——独立于内容完整性。
    #[must_use]
    pub fn is_evidence_complete(&self) -> bool {
        self.artifact_refs_nonempty
    }

    /// 内容完整性（工件内容是否经摘要核验命中）——独立于证据完整性。
    #[must_use]
    pub fn is_content_complete(&self) -> bool {
        self.content_digest_matches
    }
}

/// 纯函数：由证据事实逐级判定复现等级（同输入两次稳定，满足「可复跑验证」）。
///
/// 阶梯（严格累积，任一环不满足即停在上一档，缺证据不得上探）：
/// - 证据不完整 **或** 内容不完整 → [`ReproTraceable`](ReproductionGrade::ReproTraceable)（R0 下限；
///   两完整性缺一即不得声称「内容可核验」，坐实「分开判定」）；
/// - 否则 [`ReproContentVerifiable`](ReproductionGrade::ReproContentVerifiable)（R1）；
/// - 叠加环境登记 → [`ReproEnvRestorable`](ReproductionGrade::ReproEnvRestorable)（R2）；
/// - 叠加 `has_rerun_evidence`（有独立复跑）→ [`ReproExecReproducible`](ReproductionGrade::ReproExecReproducible)（R3）；
/// - 再叠加复跑结果摘要稳定 → [`ReproResultReproducible`](ReproductionGrade::ReproResultReproducible)（R4）。
#[must_use]
pub fn assess_reproduction(
    assessment: &EvidenceAssessment,
    has_rerun_evidence: bool,
) -> ReproductionGrade {
    // 两完整性任一不满足：停在最低档（内容核验须同时具备记录齐备 + 摘要命中）。
    if !assessment.is_evidence_complete() || !assessment.is_content_complete() {
        return ReproductionGrade::ReproTraceable;
    }
    if !assessment.environment_recorded {
        return ReproductionGrade::ReproContentVerifiable;
    }
    if !has_rerun_evidence {
        return ReproductionGrade::ReproEnvRestorable;
    }
    if !assessment.result_digest_stable {
        return ReproductionGrade::ReproExecReproducible;
    }
    ReproductionGrade::ReproResultReproducible
}
