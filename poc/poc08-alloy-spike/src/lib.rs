//! FVP1-02 Alloy 探针核心：`.als` 夹具、CLI 输出分类、jar 发现。
//!
//! 三轴分层（对齐计划 §7.3）：
//! 1. [`AlloyVerdict`] — Alloy 原生结果（反例 / 无反例(有界证明) / 可满足 / 错误）。
//! 2. 转换保真度 — Alloy 是关系/有界模型查找，对本域属性通常是
//!    `SOUND_APPROXIMATION`（有界）而非 `EXACT`；无界性质须标 BOUNDED_PASS。
//! 3. 计划门禁 Go/No-Go 由报告 §结论人工落笔。
//!
//! Alloy 6.2 CLI（`java -jar <jar> exec -f <file>`）语义**反直觉**：对 `check` 断言，
//! 它求解**否定**（找反例）——`SAT` = 找到反例（断言无效），`UNSAT` = 无反例（有界内有效）；
//! 对 `run`，`SAT` = 找到实例（可满足）。scope 用 `for N` 写入模型（本 build 不支持 `exactly`）。
//!
//! 红线：Alloy 在给定 scope 下「无反例」**不等于**「无界证明」（CORE-002 §5.4 八项
//! 边界元数据）；探针须把 scope 写入证据，越界行为单独验证。

use poc_probe_common::ProbeOutcome;
use std::path::{Path, PathBuf};

/// Alloy CLI 原生结果分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlloyVerdict {
    /// `run` 找到满足实例（可满足）。
    Satisfied,
    /// `check` 断言在给定有界 scope 下无反例（UNSAT）。**仅在有界语义下成立**，非无界定理。
    NoCounterexample,
    /// `check` 断言找到反例（SAT）。
    Counterexample,
    /// 解析不到上述任一（语法错误、JVM 报错）。
    Error,
    /// 超时被强制取消。
    Timeout,
}

/// 把一次 Alloy CLI 运行结果归类。逐行找 `check`/`run` 裁决行，避免被告警文本污染。
pub fn classify(out: &ProbeOutcome) -> AlloyVerdict {
    if out.timed_out {
        return AlloyVerdict::Timeout;
    }
    let hay = format!("{}\n{}", out.stdout, out.stderr).to_ascii_lowercase();
    for line in hay.lines() {
        let is_check = line.contains("check");
        let is_run = !is_check && line.contains("run");
        if !is_check && !is_run {
            continue;
        }
        // 先判 unsat（含 sat 子串，须先匹配）。
        let unsat = line.contains("unsat");
        let sat = !unsat && line.contains("sat");
        if !sat && !unsat {
            continue;
        }
        if is_check {
            return if sat {
                AlloyVerdict::Counterexample
            } else {
                AlloyVerdict::NoCounterexample
            };
        }
        return if sat {
            AlloyVerdict::Satisfied
        } else {
            AlloyVerdict::Error
        };
    }
    AlloyVerdict::Error
}

/// 无反例夹具（预期 NoCounterexample）：`all a | a=a` 恒真，scope 决定成本。
pub fn als_proven(scope: usize) -> String {
    format!("sig A {{}}\nassert AllTrue {{ all a: A | a = a }}\ncheck AllTrue for {scope}\n")
}

/// 反例夹具（预期 Counterexample）：断言 A 全等，scope≥2 即破；scope=1 无反例。
pub fn als_counter(scope: usize) -> String {
    format!("sig A {{}}\nassert Single {{ all x, y: A | x = y }}\ncheck Single for {scope}\n")
}

/// 可满足夹具（预期 Satisfied）：`run {}` 令 Alloy 自动寻找一个 A 的实例。
/// （注：本 Alloy build 无 `true` 字面量，故用空体 `run`。）
pub fn als_sat(scope: usize) -> String {
    format!("sig A {{}}\nrun {{}} for {scope}\n")
}

/// scope 递增成本夹具：`check Single for N`，随 N 增大组合空间上升（测 scope→时间）。
pub fn als_scope_cost(scope: usize) -> String {
    als_counter(scope)
}

/// 组装 Alloy CLI 的 java 参数：`-jar <jar> exec -f <file>`。
/// scope 写入模型文件的 `for` 子句，非命令行参数。
pub fn alloy_exec_args(jar: &str, file: &str) -> Vec<String> {
    vec![
        "-jar".to_string(),
        jar.to_string(),
        "exec".to_string(),
        "-f".to_string(),
        file.to_string(),
    ]
}

/// 写入 `.als` 夹具到目录，返回路径。
pub fn write_als(dir: &Path, name: &str, body: &str) -> std::io::Result<PathBuf> {
    let path = dir.join(format!("{name}.als"));
    std::fs::write(&path, body)?;
    Ok(path)
}

/// 在常见 Homebrew 落点发现 Alloy 发行 jar。找不到返回 None（→ 环境缺件降级）。
pub fn find_alloy_jar() -> Option<PathBuf> {
    let roots = [
        "/opt/homebrew/Cellar/alloy-analyzer",
        "/usr/local/Cellar/alloy-analyzer",
        "/opt/homebrew/var/homebrew/tmp/.cellar/alloy-analyzer",
    ];
    for root in roots {
        let rd = Path::new(root);
        if !rd.exists() {
            continue;
        }
        if let Ok(versions) = std::fs::read_dir(rd) {
            for ver in versions.flatten() {
                let libexec = ver.path().join("libexec");
                let search = if libexec.exists() {
                    &libexec
                } else {
                    &ver.path()
                };
                if let Ok(entries) = std::fs::read_dir(search) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.extension().and_then(|x| x.to_str()) == Some("jar")
                            && p.to_string_lossy().contains("alloy")
                        {
                            return Some(p);
                        }
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_check_sat_is_counterexample() {
        let o = ProbeOutcome {
            stdout: "00. check Single                   1/1     SAT\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&o), AlloyVerdict::Counterexample);
    }

    #[test]
    fn classify_check_unsat_is_no_counterexample() {
        let o = ProbeOutcome {
            stdout: "00. check AllTrue                  0       UNSAT\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&o), AlloyVerdict::NoCounterexample);
    }

    #[test]
    fn classify_run_sat_is_satisfied() {
        let o = ProbeOutcome {
            stdout: "00. run                            1/1     SAT\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&o), AlloyVerdict::Satisfied);
    }

    #[test]
    fn classify_syntax_error_not_polluted() {
        // 关键回归：告警/报错文本含 sat/unsat 子串但无裁决行 → Error。
        let o = ProbeOutcome {
            stderr: "[main] ERROR alloy - Syntax error at line 3".into(),
            exit_code: Some(1),
            ..Default::default()
        };
        assert_eq!(classify(&o), AlloyVerdict::Error);
    }

    #[test]
    fn scope_embedded_in_model() {
        assert!(als_counter(3).contains("check Single for 3"));
        assert!(als_proven(2).contains("for 2"));
    }

    #[test]
    fn exec_args_shape() {
        let a = alloy_exec_args("j.jar", "m.als");
        assert_eq!(a[0], "-jar");
        assert!(a.contains(&"exec".to_string()));
        assert!(a.contains(&"-f".to_string()));
        assert_eq!(a.last().map(String::as_str), Some("m.als"));
    }
}
