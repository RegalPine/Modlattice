//! MODEL-P7（MDP7-04，A15）资源治理验收 e2e（MLT-FV-005 §9 / MLT-MODEL-POC-18 §12）。
//!
//! **纯验收**：本测试**不改**任何生产码（尤其不动 `EngineBudget::STANDARD` 硬编码档位），只锁定
//! 既有资源治理资产的行为，证明计划 §10 判据成立：
//! - **超额即 BLOCKED，不排队**：`EngineGate::try_acquire` 占满后**立即**返 `None`（无队列堆积），
//!   `EnginePermit::Drop` 归还槽位后可再获；
//! - **超时/取消是可解释结论，绝非反驳**：经 `CancelToken` 与 model 侧 `classify` 证「超时/取消 →
//!   Inconclusive/Unknown」，`DiagnosticVerdict` 在类型层就没有「命题被否」这一档；
//! - **档位硬编码不变（回归护栏）**：`STANDARD=120s` / `LIGHT=15s` 保持（分档调优属后续性能批次）。
//!
//! **诚实门槛**：真跑求解器缺 z3/lean 环境一律 `NOT_EXECUTED`（本文件不驱动真实引擎进程，只验治理
//! 语义），绝不自证假绿。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_application::verification::{EngineBudget, EngineGate};
use modlattice_formal_engine::process_port::ResourceBudget;
use modlattice_model::formal_semantic::{
    DiagnosticVerdict, FailureFacts, FormalizationFailureClass, classify,
};
use modlattice_runtime::worker::CancelToken;

// ───────────────────────── 超额即 BLOCKED，不排队 ─────────────────────────

#[test]
fn gate_exhaustion_returns_none_immediately_without_queueing() {
    let gate = EngineGate::new(2);
    let p1 = gate.try_acquire().expect("第一槽应可得");
    let p2 = gate.try_acquire().expect("第二槽应可得");
    // 占满后第三个：立即 None（=BLOCKED）。无队列 → 不会阻塞等待、不会排队堆积。
    assert!(
        gate.try_acquire().is_none(),
        "超额应即时 BLOCKED（None），不得排队"
    );
    assert!(
        gate.try_acquire().is_none(),
        "重复探测仍即时 None（无队列增长）"
    );

    // 归还一个槽位（Drop）后即可再获——证「超额=BLOCKED 非永久拒绝」。
    drop(p1);
    assert!(gate.try_acquire().is_some(), "Drop 归还后应可再获");
    drop(p2);
}

#[test]
fn gate_never_exceeds_capacity_concurrently() {
    // 在持有全部 max 个许可期间，任何额外 try_acquire 恒为 None → 并发上界不被击穿。
    let gate = EngineGate::new(1);
    let _held = gate.try_acquire().expect("首槽可得");
    let still_blocked = gate.try_acquire().is_none();
    assert!(still_blocked, "cap=1 时并发第二请求必须 BLOCKED");
}

// ─────────────────── 超时/取消 → 可解释结论（绝非反驳） ───────────────────

#[test]
fn cancellation_is_cancelled_inconclusive_never_refutation() {
    // CancelToken 语义：取消后 is_cancelled 为真（供轮询侧归一为 cancelled 事实）。
    let token = CancelToken::new();
    assert!(!token.is_cancelled(), "新令牌未取消");
    token.cancel();
    assert!(token.is_cancelled(), "取消后令牌应置真");

    // 取消事实 → classify 落 Inconclusive/Cancelled；verdict 取「无法结论」族，绝无「命题被否」。
    let facts = FailureFacts {
        cancelled: true,
        ..FailureFacts::default()
    };
    let diag = classify(&facts);
    assert_eq!(diag.verdict, DiagnosticVerdict::Inconclusive);
    assert_eq!(diag.class, FormalizationFailureClass::Cancelled);
    assert_not_refutation(&diag.verdict);
}

#[test]
fn timeout_is_inconclusive_never_refutation() {
    // 超时事实（对应 EngineBudget 到时 SIGKILL 置 timed_out）→ Inconclusive/Timeout，非 DISPROVED。
    let diag = classify(&FailureFacts {
        timed_out: true,
        ..FailureFacts::default()
    });
    assert_eq!(diag.verdict, DiagnosticVerdict::Inconclusive);
    assert_eq!(diag.class, FormalizationFailureClass::Timeout);
    assert_not_refutation(&diag.verdict);
}

#[test]
fn resource_exhaustion_is_inconclusive_not_disproved() {
    // 资源耗尽（超额被拦下后的客观事实）→ Inconclusive/ResourceExhaustion，绝非「跑出反例」。
    let diag = classify(&FailureFacts {
        resource_exhausted: true,
        ..FailureFacts::default()
    });
    assert_eq!(diag.verdict, DiagnosticVerdict::Inconclusive);
    assert_eq!(diag.class, FormalizationFailureClass::ResourceExhaustion);
    assert_not_refutation(&diag.verdict);
}

/// 断言一个 verdict 属「无法给出结论」族，绝不表达「命题被否 / 反例成立」。
fn assert_not_refutation(verdict: &DiagnosticVerdict) {
    assert!(
        matches!(
            verdict,
            DiagnosticVerdict::Inconclusive
                | DiagnosticVerdict::Unknown
                | DiagnosticVerdict::Blocked
        ),
        "超时/取消/资源类结论只能是 Inconclusive/Unknown/Blocked，绝不允许反驳类判定"
    );
}

// ─────────────── 档位硬编码不变（回归护栏，本批不调优） ───────────────

#[test]
fn engine_budget_tiers_are_unchanged_this_batch() {
    // 计划明确：本批不改 EngineBudget 硬编码分档（移交后续性能批次）——此断言守卫基线不回退。
    assert_eq!(EngineBudget::STANDARD.timeout_ms, 120_000);
    assert_eq!(EngineBudget::LIGHT.timeout_ms, 15_000);
}

#[test]
fn budget_projects_to_port_resource_budget() {
    // 应用层档位 → formal-engine 端口 ResourceBudget 的投影一致（治理预算单一真源，无第二套数值）。
    let rb: ResourceBudget = EngineBudget::STANDARD.to_resource_budget();
    assert_eq!(rb.timeout_ms, EngineBudget::STANDARD.timeout_ms);
    assert_eq!(rb.max_stdout_bytes, EngineBudget::STANDARD.max_stdout_bytes);
    assert_eq!(rb.max_stderr_bytes, EngineBudget::STANDARD.max_stderr_bytes);
}

// ───────────────── 真跑求解环境门控（诚实 NOT_EXECUTED） ─────────────────

#[test]
fn real_engine_run_is_honestly_gated() {
    // 本批无 z3/lean/tlc 环境时不得驱动真实求解、不得自证假绿：仅证「治理层可解释 BLOCKED/UNKNOWN」
    // 已就绪，真跑属环境门控项（evidence 记 NOT_EXECUTED）。此处显式缺环境判定为后端不可用 → Unknown。
    let diag = classify(&FailureFacts {
        backend_unavailable: true,
        ..FailureFacts::default()
    });
    assert_eq!(
        diag.verdict,
        DiagnosticVerdict::Unknown,
        "缺后端环境须诚实判 UNKNOWN（前提不满足），绝不伪装成功或失败"
    );
    assert_eq!(diag.class, FormalizationFailureClass::BackendUnavailable);
}
