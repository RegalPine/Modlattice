//! 门禁裁决：`VerificationGate::evaluate` —— MLT-FV-014 §7.3 六值 / §7.4 规则 5/6/8 + 计划 D8/FVP5-06。
//!
//! ## 取值单一真源（不新增状态词）
//!
//! [`crate::gate::GateDecision`] 的六个取值严格对应 `docs/fv/registries/state-registry.yaml` 的
//! `gate_decision` 命名空间（owner：MLT-FV-014 §7.3），**不新造第七态**（MLT-PLAN-FV-001 §1.3）。
//!
//! ## 三条硬规则以「优先级前置」在类型层落地（非事后校验）
//!
//! - **规则 5（FV-014:573）FAIL 不得自动转换为 PASS**：`blocking_failure` 在 `conditions_met`
//!   之前判定，阻断信号存在时绝不可能收敛为 `Pass`；
//! - **规则 6（FV-014:574）BLOCKED 不得解释为通过**：`dependency_missing` 最高前置，缺必要输入
//!   时只能 `Blocked`（或被**人类正式授权**的豁免覆盖），绝不落 `Pass`；
//! - **规则 8（FV-014:576）关键安全门禁不得由 Agent 自行豁免**：`WaiverOrigin::AgentSelf` 叠加
//!   `critical_safety` 使豁免**失效**，退回其底层 `Blocked`/`Fail`，绝不因自我豁免而放行。
//!
//! 判定本体在此模块（Rust 单一真源）；`scripts/fv-gate-check.py` **只审计**本阶段测试写出的
//! 门禁台账 JSON（词表 / 无掩蔽 / 本轮身份），不重跑 `evaluate`，故非第二套门禁。

use serde_json::Value;

/// 门禁结果（严格对应 state-registry `gate_decision` 六值，顺序即 `ALL` 登记序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    /// 通过。
    Pass,
    /// 有条件通过。
    ConditionalPass,
    /// 不通过（存在阻断问题）。
    Fail,
    /// 阻塞（缺少必要输入或依赖）。
    Blocked,
    /// 未评估（尚未执行检查）。
    NotEvaluated,
    /// 豁免通过（经正式授权豁免）。
    Waived,
}

impl GateDecision {
    /// 稳定 SCREAMING 码字符串（对外表述一律用此，禁自造）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::ConditionalPass => "CONDITIONAL_PASS",
            Self::Fail => "FAIL",
            Self::Blocked => "BLOCKED",
            Self::NotEvaluated => "NOT_EVALUATED",
            Self::Waived => "WAIVED",
        }
    }

    /// `gate_decision` 命名空间全部合法取值（审计脚本据此校验词表，六值不可增删）。
    pub const ALL: [&'static str; 6] = [
        "PASS",
        "CONDITIONAL_PASS",
        "FAIL",
        "BLOCKED",
        "NOT_EVALUATED",
        "WAIVED",
    ];
}

/// 豁免来源（规则 8 判据：Agent 自我豁免对关键安全门禁无效）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaiverOrigin {
    /// 人类授权主体正式签署的豁免记录（规则 7 要求正式记录）。
    HumanAuthorized,
    /// Agent 自行发起、无人类背书的豁免（关键安全门禁下一律失效）。
    AgentSelf,
}

/// 一次门禁评估的输入信号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateSignals {
    /// 缺少必要输入或依赖（→ 规则 6 `BLOCKED`）。
    pub dependency_missing: bool,
    /// 存在阻断问题（→ 规则 5 `FAIL`）。
    pub blocking_failure: bool,
    /// 全部准入条件已满足（→ `PASS`，仅当无阻断/缺依赖时可达）。
    pub conditions_met: bool,
    /// 满足明确条件后允许继续（→ `CONDITIONAL_PASS`，规则 4：须带条件与有效期）。
    pub conditional: bool,
    /// 豁免请求（`None` 表示无豁免；规则 7/8 在此判其有效性）。
    pub waiver: Option<Waiver>,
}

/// 一条豁免请求（来源 + 是否关键安全门禁）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waiver {
    /// 豁免来源主体。
    pub origin: WaiverOrigin,
    /// 目标门禁是否关键安全门禁（规则 8）。
    pub critical_safety: bool,
}

/// Verification Gate 裁决器（无状态纯函数集合）。
#[derive(Debug, Default, Clone, Copy)]
pub struct VerificationGate;

impl VerificationGate {
    /// 新建裁决器。
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// 依 §7.4 规则前置序裁决一组门禁信号 → 六值之一。
    ///
    /// 前置序保证规则 5/6/8 天然成立（见模块头）：缺依赖→阻塞、阻断→不通过、
    /// 关键安全自我豁免失效，三者皆在 `conditions_met`（→ `Pass`）之前拦截。
    #[must_use]
    pub fn evaluate(&self, signals: &GateSignals) -> GateDecision {
        // 规则 8：关键安全门禁的 Agent 自我豁免一律失效（不产生任何放行效果）。
        let effective_waiver = match &signals.waiver {
            Some(Waiver {
                origin: WaiverOrigin::AgentSelf,
                critical_safety: true,
            }) => false,
            Some(Waiver {
                origin: WaiverOrigin::HumanAuthorized,
                ..
            }) => true,
            Some(Waiver {
                origin: WaiverOrigin::AgentSelf,
                critical_safety: false,
            }) => true,
            None => false,
        };

        // 规则 6：缺必要输入 → BLOCKED，绝不解释为通过（仅人类正式豁免可覆盖）。
        if signals.dependency_missing && !effective_waiver {
            return GateDecision::Blocked;
        }
        // 规则 5：存在阻断问题 → FAIL，绝不自动转换为 PASS（仅正式豁免可覆盖）。
        if signals.blocking_failure && !effective_waiver {
            return GateDecision::Fail;
        }
        // 走到此处的豁免必为有效（关键安全自我豁免已在上面失效并因缺依赖/阻断被拦下）。
        if signals.waiver.is_some() && effective_waiver {
            return GateDecision::Waived;
        }
        if signals.conditions_met {
            return GateDecision::Pass;
        }
        if signals.conditional {
            return GateDecision::ConditionalPass;
        }
        GateDecision::NotEvaluated
    }
}

/// 把一次裁决渲染成门禁台账一行 JSON（供测试写出、审计脚本只读校验）。
///
/// 每行同时携带**原始阻断信号**（`premise`）与**裁决结果**（`verdict`），使审计脚本无需重跑
/// `evaluate` 即可机械核对「无 FAIL/BLOCKED 写成 PASS」这一反掩蔽不变量。
#[must_use]
pub fn ledger_row(gate: &str, signals: &GateSignals, decision: GateDecision) -> Value {
    let premise = if signals.dependency_missing {
        "BLOCKED"
    } else if signals.blocking_failure {
        "FAIL"
    } else if signals.conditions_met {
        "READY"
    } else if signals.conditional {
        "CONDITIONAL"
    } else {
        "NONE"
    };
    let (waiver_origin, waiver_critical) = match &signals.waiver {
        Some(Waiver {
            origin: WaiverOrigin::HumanAuthorized,
            critical_safety,
        }) => ("HUMAN", *critical_safety),
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety,
        }) => ("AGENT_SELF", *critical_safety),
        None => ("NONE", false),
    };
    serde_json::json!({
        "gate": gate,
        "premise": premise,
        "waiver_origin": waiver_origin,
        "critical_safety": waiver_critical,
        "verdict": decision.as_str(),
    })
}
