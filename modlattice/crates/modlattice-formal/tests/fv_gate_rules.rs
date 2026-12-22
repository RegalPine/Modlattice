//! 规范来源：MLT-FV-014 §7.4 规则 5/6/8 + 计划 D8/FVP5-06。
//!
//! 判定本体在此（Rust 单一真源）：规则 5/6/8 各一负向 + **穷举反掩蔽自变异**
//! （任一 FAIL/BLOCKED 前提在任何信号组合下都不得收敛为 `PASS`；关键安全 + Agent 自我
//! 豁免不得产生 `WAIVED`/`PASS`）。同时把代表性裁决写成 `target/gate/fv-gate.json`，
//! 交 `scripts/fv-gate-check.py` **只审计**（本轮身份 / 词表 / 无掩蔽），脚本不重跑本判定。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use modlattice_formal::gate::{
    GateDecision, GateSignals, VerificationGate, Waiver, WaiverOrigin, ledger_row,
};
use serde_json::json;

fn signals(
    dependency_missing: bool,
    blocking_failure: bool,
    conditions_met: bool,
    conditional: bool,
    waiver: Option<Waiver>,
) -> GateSignals {
    GateSignals {
        dependency_missing,
        blocking_failure,
        conditions_met,
        conditional,
        waiver,
    }
}

// ─────────────── 规则 5：FAIL 不得自动转换为 PASS ───────────────

#[test]
fn rule5_blocking_failure_never_becomes_pass() {
    let gate = VerificationGate::new();
    // 即便 conditions_met 同时为真，阻断信号仍压倒一切 → FAIL，绝不 PASS。
    let s = signals(false, true, true, false, None);
    assert_eq!(
        gate.evaluate(&s),
        GateDecision::Fail,
        "规则 5：FAIL 不得转 PASS"
    );
    assert_ne!(gate.evaluate(&s), GateDecision::Pass);
}

// ─────────────── 规则 6：BLOCKED 不得解释为通过 ───────────────

#[test]
fn rule6_missing_dependency_never_becomes_pass() {
    let gate = VerificationGate::new();
    let s = signals(true, false, true, false, None);
    assert_eq!(
        gate.evaluate(&s),
        GateDecision::Blocked,
        "规则 6：缺必要输入只能 BLOCKED"
    );
    assert_ne!(gate.evaluate(&s), GateDecision::Pass);
}

// ─────────────── 规则 8：关键安全门禁不得由 Agent 自行豁免 ───────────────

#[test]
fn rule8_critical_gate_cannot_be_self_waived_by_agent() {
    let gate = VerificationGate::new();
    // 关键安全 + Agent 自我豁免 + 缺依赖 → 豁免失效，退回 BLOCKED（绝不 WAIVED/PASS）。
    let blocked = signals(
        true,
        false,
        true,
        false,
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety: true,
        }),
    );
    assert_eq!(gate.evaluate(&blocked), GateDecision::Blocked);
    // 关键安全 + Agent 自我豁免 + 阻断 → FAIL。
    let failed = signals(
        false,
        true,
        false,
        false,
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety: true,
        }),
    );
    assert_eq!(gate.evaluate(&failed), GateDecision::Fail);
    // 无阻断但关键安全自我豁免 → 亦不得 WAIVED（豁免被忽略），退未评估。
    let idle = signals(
        false,
        false,
        false,
        false,
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety: true,
        }),
    );
    assert_ne!(gate.evaluate(&idle), GateDecision::Waived);
    assert_ne!(gate.evaluate(&idle), GateDecision::Pass);
}

// ─────────────── 正向：人类正式豁免 / 全条件满足 / 有条件通过 ───────────────

#[test]
fn positive_paths_are_reachable() {
    let gate = VerificationGate::new();
    assert_eq!(
        gate.evaluate(&signals(false, false, true, false, None)),
        GateDecision::Pass
    );
    assert_eq!(
        gate.evaluate(&signals(false, false, false, true, None)),
        GateDecision::ConditionalPass
    );
    // 人类正式豁免关键安全阻塞 → WAIVED（规则 7 的合法出口，非「自动转 PASS」）。
    let human = signals(
        true,
        false,
        false,
        false,
        Some(Waiver {
            origin: WaiverOrigin::HumanAuthorized,
            critical_safety: true,
        }),
    );
    assert_eq!(gate.evaluate(&human), GateDecision::Waived);
}

// ─────────────── 穷举反掩蔽自变异（机器锁） ───────────────

#[test]
fn exhaustive_mutation_no_fail_or_blocked_masked_as_pass() {
    let gate = VerificationGate::new();
    let waivers = [
        None,
        Some(Waiver {
            origin: WaiverOrigin::HumanAuthorized,
            critical_safety: true,
        }),
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety: true,
        }),
        Some(Waiver {
            origin: WaiverOrigin::AgentSelf,
            critical_safety: false,
        }),
    ];
    for dm in [false, true] {
        for bf in [false, true] {
            for cm in [false, true] {
                for co in [false, true] {
                    for w in &waivers {
                        let s = signals(dm, bf, cm, co, *w);
                        let v = gate.evaluate(&s);
                        // 有阻断/缺依赖（且非有效豁免）时，绝不允许 PASS。
                        let effective_human_waiver =
                            matches!(w, Some(x) if x.origin == WaiverOrigin::HumanAuthorized);
                        if (dm || bf) && !effective_human_waiver {
                            assert_ne!(
                                v,
                                GateDecision::Pass,
                                "反掩蔽违例 dm={dm} bf={bf} cm={cm} co={co} waiver={w:?} → {v:?}"
                            );
                        }
                        // 关键安全 + Agent 自我豁免：绝不产生 WAIVED。
                        if matches!(w, Some(x) if x.origin == WaiverOrigin::AgentSelf && x.critical_safety)
                        {
                            assert_ne!(v, GateDecision::Waived, "规则 8 违例 {s:?} → {v:?}");
                        }
                        // 取值恒在词表内。
                        assert!(GateDecision::ALL.contains(&v.as_str()));
                    }
                }
            }
        }
    }
}

// ─────────────── 产出本轮门禁台账（供脚本审计，非脚本重判） ───────────────

#[test]
fn emit_gate_ledger_for_audit() {
    let gate = VerificationGate::new();
    let cases: Vec<(&str, GateSignals)> = vec![
        ("GATE-EXECUTION", signals(false, false, true, false, None)),
        ("GATE-EVIDENCE", signals(false, true, false, false, None)),
        ("GATE-ADEQUACY", signals(true, false, false, false, None)),
        (
            "GATE-SIGNOFF",
            signals(
                false,
                true,
                false,
                false,
                Some(Waiver {
                    origin: WaiverOrigin::AgentSelf,
                    critical_safety: true,
                }),
            ),
        ),
        (
            "GATE-MODEL",
            signals(
                true,
                false,
                false,
                false,
                Some(Waiver {
                    origin: WaiverOrigin::HumanAuthorized,
                    critical_safety: false,
                }),
            ),
        ),
        ("GATE-SCOPE", signals(false, false, false, true, None)),
    ];
    let rows: Vec<serde_json::Value> = cases
        .iter()
        .map(|(name, s)| ledger_row(name, s, gate.evaluate(s)))
        .collect();

    let generated_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("系统时钟晚于 epoch")
        .as_millis()
        .to_string();

    let ledger = json!({
        "judgment_source": "formal/tests/fv_gate_rules.rs",
        "generated_at": generated_at,
        "decision_vocabulary": GateDecision::ALL,
        "gates": rows,
    });

    let gate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/gate");
    fs::create_dir_all(&gate_dir).expect("target/gate 可建");
    fs::write(
        gate_dir.join("fv-gate.json"),
        serde_json::to_vec_pretty(&ledger).expect("序列化门禁台账"),
    )
    .expect("写 fv-gate.json");
}
