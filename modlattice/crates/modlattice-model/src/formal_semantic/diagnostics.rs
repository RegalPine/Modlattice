//! 失败诊断与反例裁决（MLT-MODEL-POC-13 §10.2 / MLT-FV-004 / MDP6-06，A12）。
//!
//! [`classify`] 是**映射表驱动的纯函数**：把引擎归一后的客观事实（超时 / 取消 / 输出截断 /
//! 资源耗尽 / 状态空间爆炸 / 输入畸形 / 后端缺失）映射为**可解释**的诊断结论。核心不变式：
//! 无论输入如何，输出 [`DiagnosticVerdict`] **在类型层就没有**「命题被否 / DISPROVED」这一档
//! ——因为形式化失败（跑不出来）与命题为假（跑出反例）是两回事，MLT-FV-004 明令
//! 「超时/资源不足不得伪装为验证失败」。把结论枚举做成无反驳变体，是对该禁令的类型级固化。
//!
//! ## 与执行解耦
//!
//! 本模块只处理「事实 → 诊断」的纯映射，不依赖 `modlattice-formal-engine` 的
//! `ProcessOutcome`/`classify_tlc`。runtime 侧（`capability/formal_fsir.rs` 的 Step G e2e）把
//! `ProcessOutcome.timed_out/cancelled/stdout_truncated` 与 `classify_tlc` 的 Malformed 归一成
//! [`FailureFacts`] 再调用本函数，模型层不感知具体进程类型。
//!
//! ## 有界护栏
//!
//! [`MAX_RELATIONS_CHECK`] 沿用既有 `MAX_RELATIONS_CHECK` 模式：关系数超限时直接
//! [`Blocked`](DiagnosticVerdict::Blocked)，避免把可解释的边界判断拖成 OOM。

use crate::formal_semantic::gap::{GapCause, SemanticGap};

/// 关系检查上界（超限判 BLOCKED，而非拖垮内存；沿用既有护栏命名纪律）。
pub const MAX_RELATIONS_CHECK: usize = 10_000;

/// 形式化失败类别（MLT-MODEL-POC-15 / POC-19 §10.1）。全部为「无法给出结论」类成因，
/// 不含「命题为假」类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FormalizationFailureClass {
    /// 超时。
    Timeout,
    /// 资源耗尽（内存/CPU）。
    ResourceExhaustion,
    /// 状态空间爆炸。
    StateSpaceExplosion,
    /// 被取消。
    Cancelled,
    /// 输出被截断（结果不完整，不足以定论）。
    OutputTruncated,
    /// 输入畸形（规格/编码错误，非命题为假）。
    MalformedInput,
    /// 后端不可用（缺 jar/tlc 等）。
    BackendUnavailable,
    /// 关系规模超护栏上界。
    ScaleExceeded,
    /// 其它无法归类的不可判定情形。
    Indeterminate,
}

impl FormalizationFailureClass {
    /// 全部取值。
    pub const ALL: [FormalizationFailureClass; 9] = [
        FormalizationFailureClass::Timeout,
        FormalizationFailureClass::ResourceExhaustion,
        FormalizationFailureClass::StateSpaceExplosion,
        FormalizationFailureClass::Cancelled,
        FormalizationFailureClass::OutputTruncated,
        FormalizationFailureClass::MalformedInput,
        FormalizationFailureClass::BackendUnavailable,
        FormalizationFailureClass::ScaleExceeded,
        FormalizationFailureClass::Indeterminate,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            FormalizationFailureClass::Timeout => "TIMEOUT",
            FormalizationFailureClass::ResourceExhaustion => "RESOURCE_EXHAUSTION",
            FormalizationFailureClass::StateSpaceExplosion => "STATE_SPACE_EXPLOSION",
            FormalizationFailureClass::Cancelled => "MAP_CANCELLED",
            FormalizationFailureClass::OutputTruncated => "OUTPUT_TRUNCATED",
            FormalizationFailureClass::MalformedInput => "MALFORMED_INPUT",
            FormalizationFailureClass::BackendUnavailable => "BACKEND_UNAVAILABLE",
            FormalizationFailureClass::ScaleExceeded => "SCALE_EXCEEDED",
            FormalizationFailureClass::Indeterminate => "INDETERMINATE",
        }
    }
}

/// 诊断结论档位。**故意不含**任何「命题被否」变体——纯函数因此不可能伪装验证失败
/// （MLT-FV-004 禁令的类型级落地）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticVerdict {
    /// 不确定：跑了但无法定论（超时/资源/截断/畸形）。
    Inconclusive,
    /// 未知：连执行前提都不满足（后端缺失）。
    Unknown,
    /// 受阻：规模超护栏，须缩范围或加资源后重试。
    Blocked,
}

impl DiagnosticVerdict {
    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            DiagnosticVerdict::Inconclusive => "INCONCLUSIVE",
            DiagnosticVerdict::Unknown => "DIAG_UNKNOWN",
            DiagnosticVerdict::Blocked => "DIAG_BLOCKED",
        }
    }
}

/// 归一后的客观事实（由 runtime 侧从 `ProcessOutcome` / `classify_tlc` 投影而来）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FailureFacts {
    /// 进程超时。
    pub timed_out: bool,
    /// 进程被取消。
    pub cancelled: bool,
    /// 标准输出被截断。
    pub stdout_truncated: bool,
    /// 资源耗尽。
    pub resource_exhausted: bool,
    /// 状态空间爆炸。
    pub state_space_exhausted: bool,
    /// 输入/规格畸形。
    pub malformed: bool,
    /// 后端不可用。
    pub backend_unavailable: bool,
    /// 待检查关系数（用于有界护栏）。
    pub relation_count: usize,
}

/// 一条诊断结果：结论档位 + 失败类别 + 可解释理由。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormalizationDiagnosis {
    /// 结论档位（永不为「命题被否」）。
    pub verdict: DiagnosticVerdict,
    /// 失败类别。
    pub class: FormalizationFailureClass,
    /// 可解释理由文本。
    pub rationale: String,
}

/// 纯函数：客观事实 → 可解释诊断。映射优先级固定，保证同输入同输出、且永不产出反驳结论。
#[must_use]
pub fn classify(facts: &FailureFacts) -> FormalizationDiagnosis {
    // 有界护栏优先：规模超限先拦，避免继续计算拖垮资源。
    if facts.relation_count > MAX_RELATIONS_CHECK {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Blocked,
            class: FormalizationFailureClass::ScaleExceeded,
            rationale: format!(
                "关系数 {} 超过护栏上界 {MAX_RELATIONS_CHECK}，判 BLOCKED（缩范围或加资源后重试）",
                facts.relation_count
            ),
        };
    }
    if facts.backend_unavailable {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Unknown,
            class: FormalizationFailureClass::BackendUnavailable,
            rationale: "后端不可用（缺 jar/tlc），执行前提不满足，判 UNKNOWN 而非伪装成功或失败"
                .to_string(),
        };
    }
    if facts.timed_out {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::Timeout,
            rationale: "求解超时，无法据以判定命题真假（MLT-FV-004：超时不得伪装为验证失败）"
                .to_string(),
        };
    }
    if facts.resource_exhausted {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::ResourceExhaustion,
            rationale: "资源耗尽，结论不确定".to_string(),
        };
    }
    if facts.state_space_exhausted {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::StateSpaceExplosion,
            rationale: "状态空间爆炸，穷举不可完成，判不确定（非命题为假）".to_string(),
        };
    }
    if facts.cancelled {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::Cancelled,
            rationale: "执行被取消，未获结论".to_string(),
        };
    }
    if facts.stdout_truncated {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::OutputTruncated,
            rationale: "输出被截断，结果不完整，不足以定论".to_string(),
        };
    }
    if facts.malformed {
        return FormalizationDiagnosis {
            verdict: DiagnosticVerdict::Inconclusive,
            class: FormalizationFailureClass::MalformedInput,
            rationale: "输入/规格畸形（编码或语法错误），属工具层失败而非命题被否".to_string(),
        };
    }
    FormalizationDiagnosis {
        verdict: DiagnosticVerdict::Inconclusive,
        class: FormalizationFailureClass::Indeterminate,
        rationale: "无明确归因事实，保守判不确定（不默认成功、不默认失败）".to_string(),
    }
}

impl FormalizationDiagnosis {
    /// 把诊断转成一条显式语义缺口（供 runtime 落入 `FormalSemanticModel.gaps`，
    /// 承接零静默丢弃闸）。成因固定为 [`BackendLimitation`](GapCause::BackendLimitation)。
    #[must_use]
    pub fn to_gap(&self, affected_category: impl Into<String>) -> Option<SemanticGap> {
        SemanticGap::new(
            affected_category,
            GapCause::BackendLimitation,
            self.rationale.clone(),
            Vec::new(),
        )
    }
}

/// 反例定位：沿 [`FormalizationMapping`](crate::formal_semantic::mapping::FormalizationMapping)
/// 的 `source_element_refs` 把反例回映射到源元素身份文本（POC-13 §10.2）。
///
/// 返回稳定文本引用（不猜语义、不发明身份）；越界返回 `None`（调用方须登记缺口而非静默忽略）。
#[must_use]
pub fn locate_source_element(refs: &[String], index: usize) -> Option<&str> {
    refs.get(index).map(String::as_str)
}
