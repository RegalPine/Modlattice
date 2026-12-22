//! FVP5-01 适配契约语言中立化的行为回归锁（见计划 D1 / C1）。
//!
//! 两道锁，缺一即视为泛化破坏了「Z3 路径逐字节不变 + 单一 object-safe 契约」的前提：
//! 1. [`z3_program_bytes_unchanged_after_generalization`]——固化 Z3 脚本正文的精确字节，
//!    证明 `Smt2Goal`→`EngineGoal`（`logic` 移入逐目标、形参 `(goals,logic)`→`(goals)`）
//!    与 `Smt2Script`→`EngineProgram` 未改动 Z3 产出的任何一字节；
//! 2. [`arc_dyn_stays_object_safe`]——编译期证明 `translate` 签名泛化后 trait 仍 object-safe，
//!    `Arc<dyn VerificationEngineAdapter>` 可正常构造并经 trait 对象分发（多引擎共用单一编排链的地基）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::Arc;

use modlattice_formal::result_semantics::ResultSemanticEngine;
use modlattice_formal_engine::adapter::{
    EngineGoal, EngineLanguage, Smt2Goal, Smt2Script, VerificationEngineAdapter,
};
use modlattice_formal_engine::probe::EngineFingerprint;
use modlattice_formal_engine::process_port::{EngineProcess, ProcessOutcome, ResourceBudget};
use modlattice_formal_engine::z3::{Z3_PROGRAM, Z3_SCRIPT_FILE, Z3Adapter};

/// translate 不触碰进程端口：提供占位实现即可（execute 不在本回归锁覆盖内）。
struct UnusedProcess;

impl EngineProcess for UnusedProcess {
    fn run(
        &self,
        _program: &str,
        _args: &[String],
        _cwd: &Path,
        _budget: &ResourceBudget,
    ) -> ProcessOutcome {
        ProcessOutcome {
            exit_code: None,
            stdout: Vec::new(),
            stderr: Vec::new(),
            timed_out: false,
            cancelled: false,
            stdout_truncated: false,
            stderr_truncated: false,
        }
    }
}

fn adapter() -> Z3Adapter {
    Z3Adapter::new(
        Arc::new(UnusedProcess),
        Some(EngineFingerprint {
            version: "5.5.0".to_string(),
            binary_digest: None,
        }),
        ResultSemanticEngine::load().expect("formal 契约应可加载"),
    )
}

/// 回归锁 1：泛化后 Z3 脚本正文与旧实现逐字节一致，且语言中立载荷指向 z3 二进制。
#[test]
fn z3_program_bytes_unchanged_after_generalization() {
    let a = adapter();
    let goals = vec![EngineGoal {
        obligation_id: "obl-x".to_string(),
        logic: "QF_LIA".to_string(),
        // 两端留空白，锁定 translate 仍对 body 做 trim（与 FV-P4 旧实现一致）。
        body: "  (declare-const x Int)\n(assert (> x 0))  ".to_string(),
    }];
    let program = a.translate(&goals).expect("单目标应编码成功");

    // 语言中立载荷：Smt2 语言 + z3 二进制 + -smt2 + 相对文件名。
    assert_eq!(program.language, EngineLanguage::Smt2);
    assert_eq!(program.program, Z3_PROGRAM);
    assert_eq!(program.file_name, Z3_SCRIPT_FILE);
    assert_eq!(
        program.args,
        vec!["-smt2".to_string(), Z3_SCRIPT_FILE.to_string()],
        "argv 须逐字节 = [\"-smt2\", 相对文件名]（正文不塞 argv）"
    );

    // 正文逐字节锁定：与 FV-P4 旧 translate 输出完全一致。
    let expected = "(set-logic QF_LIA)\n(push 1)\n; obligation: obl-x\n(declare-const x Int)\n(assert (> x 0))\n(check-sat)\n(pop 1)\n";
    assert_eq!(
        program.body, expected,
        "Z3 脚本正文须与泛化前逐字节相等（behavior-unchanged 硬约束）"
    );
}

/// 回归锁 2：契约泛化后仍 object-safe——`Arc<dyn VerificationEngineAdapter>` 可构造并跨 trait 分发。
#[test]
fn arc_dyn_stays_object_safe() {
    let engine: Arc<dyn VerificationEngineAdapter> = Arc::new(adapter());
    let goals = [EngineGoal {
        obligation_id: "obl-y".to_string(),
        logic: "QF_BV".to_string(),
        body: "(declare-const y (_ BitVec 8) #x01)".to_string(),
    }];
    // 经 trait 对象调用泛化后的 translate(&[EngineGoal])，证明动态分发未被破坏。
    let program: Smt2Script = engine
        .translate(&goals)
        .expect("trait 对象 translate 应成功");
    assert_eq!(program.language, EngineLanguage::Smt2);
    assert!(
        program.body.starts_with("(set-logic QF_BV)"),
        "logic 应取自逐目标载荷"
    );
    assert!(engine.check_compatibility(), "有指纹应判定兼容");

    // 旧别名类型（Smt2Goal）仍指向泛化后类型（零改动保障）。
    let _alias: Smt2Goal = EngineGoal {
        obligation_id: "obl-alias".to_string(),
        logic: "QF_LIA".to_string(),
        body: "(check-sat)".to_string(),
    };
}
