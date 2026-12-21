//! FVP1-01 Z3 探针核心：SMT-LIB2 夹具生成、结果分类、量化取证。
//!
//! 分类轴严格分三层（对齐计划 §7.3 语义分层）：
//! 1. [`NativeVerdict`] — z3 原生三值 SAT/UNSAT/UNKNOWN（+ ERROR/TIMEOUT）。
//! 2. 转换保真度 — FV-005 §7.3 四值（探针只处理整数/布尔域，取 EXACT）。
//! 3. 计划门禁 Go/No-Go 由报告 §结论人工落笔，不在代码里硬编码。
//!
//! 红线：UNSAT **不得**被解释为原始属性已证明（见报告 §6 已知限制）。

use poc_probe_common::ProbeOutcome;

/// z3 原生返回分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeVerdict {
    Sat,
    Unsat,
    Unknown,
    /// 解析不到 sat/unsat/unknown（畸形输入、内部错误）。
    Error,
    /// 超时被强制取消。
    Timeout,
}

/// 把一次 z3 运行结果归类到原生三值。
///
/// z3 把 `sat`/`unsat`/`unknown` **判定词独占一行打印在 stdout**；而报错走 stderr，
/// 其文本可能含 `unknown` 子串（如 `unknown keyword`）——故权威判定只扫 stdout 的整行，
/// 命中不到再看 exit：非零即 `Error`，否则 stdout 无判定词按 `Error`（解析器未产出结论）。
pub fn classify(out: &ProbeOutcome) -> NativeVerdict {
    if out.timed_out {
        return NativeVerdict::Timeout;
    }
    // 只认 stdout 中独占一行的判定词，避免被 stderr 报错文本里的子串污染。
    for line in out.stdout.lines() {
        match line.trim().to_ascii_lowercase().as_str() {
            "unsat" => return NativeVerdict::Unsat,
            "sat" => return NativeVerdict::Sat,
            "unknown" => return NativeVerdict::Unknown,
            _ => {}
        }
    }
    NativeVerdict::Error
}

/// 一阶整数：单约束可满足（预期 SAT）。
pub fn smt2_sat() -> String {
    "(set-logic QF_LIA)\n(declare-const x Int)\n(assert (>= x 5))\n(assert (<= x 10))\n(check-sat)\n"
        .to_string()
}

/// 矛盾约束（预期 UNSAT）。
pub fn smt2_unsat() -> String {
    "(set-logic QF_LIA)\n(declare-const x Int)\n(assert (> x 0))\n(assert (< x 0))\n(check-sat)\n"
        .to_string()
}

/// 非线性 + 量词交替（易 UNKNOWN）：测引擎返回 unknown 的处理。
pub fn smt2_unknown() -> String {
    "(set-logic ALL)\n(declare-fun f (Int) Int)\n\
(assert (forall ((x Int)) (exists ((y Int)) (> (f y) (f x)))))\n(check-sat)\n"
        .to_string()
}

/// 畸形输入：非法 SMT2 文本，测 z3 报错时解析器不 panic、归类 Error。
pub fn smt2_malformed() -> String {
    "this is ((( not smt2 @@@\n(check-sat".to_string()
}

/// 鸽巢原理 PHP：n 个洞放 n+1 只鸽，UNSAT，且随 n 组合爆炸——用于测超线性拐点。
/// 布尔变量 p[i][j]：鸽 i 在洞 j。每鸽至少一洞；每洞至多一鸽。
pub fn smt2_php(holes: usize) -> String {
    let pigeons = holes + 1;
    let mut s = String::new();
    s.push_str("(set-logic QF_BV)\n(set-option :produce-models false)\n");
    // 用命题布尔：declare 每个 p_i_j 为 Bool。
    for i in 0..pigeons {
        for j in 0..holes {
            s.push_str(&format!("(declare-fun p_{i}_{j} () Bool)\n"));
        }
    }
    // 每鸽至少一洞。
    for i in 0..pigeons {
        let lits: Vec<String> = (0..holes).map(|j| format!("p_{i}_{j}")).collect();
        s.push_str(&format!("(assert (or {}))\n", lits.join(" ")));
    }
    // 每洞至多一鸽（两两不同洞的鸽不同时占该洞）。
    for j in 0..holes {
        for i1 in 0..pigeons {
            for i2 in (i1 + 1)..pigeons {
                s.push_str(&format!("(assert (not (and p_{i1}_{j} p_{i2}_{j})))\n"));
            }
        }
    }
    s.push_str("(check-sat)\n");
    s
}

/// 把 SMT2 文本写入临时 .smt2 文件，返回路径（调用方负责清理）。
pub fn write_smt2(
    dir: &std::path::Path,
    name: &str,
    body: &str,
) -> std::io::Result<std::path::PathBuf> {
    let path = dir.join(format!("{name}.smt2"));
    std::fs::write(&path, body)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_maps_words() {
        let sat = ProbeOutcome {
            stdout: "sat\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&sat), NativeVerdict::Sat);
        let unsat = ProbeOutcome {
            stdout: "unsat\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&unsat), NativeVerdict::Unsat);
        let err = ProbeOutcome {
            stdout: "".into(),
            stderr: "Error: line 1 unknown keyword".into(),
            exit_code: Some(1),
            ..Default::default()
        };
        assert_eq!(classify(&err), NativeVerdict::Error);
        let tmo = ProbeOutcome {
            timed_out: true,
            ..Default::default()
        };
        assert_eq!(classify(&tmo), NativeVerdict::Timeout);
    }

    #[test]
    fn php_fixture_has_expected_shape() {
        // 3 洞 4 鸽：4 条 at-least + C(4,2)*3=18 条 at-most。
        let s = smt2_php(3);
        assert_eq!(s.matches("(assert (or").count(), 4);
        assert_eq!(s.matches("(assert (not (and").count(), 18);
    }
}
