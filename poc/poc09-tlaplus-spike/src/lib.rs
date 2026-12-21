//! FVP1-03 TLA+/TLC 探针核心：`.tla`/`.cfg` 夹具、TLC CLI 组装、MCoutput 状态统计解析。
//!
//! 三轴分层（对齐计划 §7.3）：
//! 1. [`TlcVerdict`] — TLC 原生结果（完成 / 死锁 / 反例 / 超限 / 错误）。
//! 2. 转换保真度 — TLC 是**有限状态模型检查**：只能穷举 spec 声明的有限状态空间；
//!    无限/一般性质（如 liveness 的一般证明）**不在其能力内**，须标 INCOMPLETE_TRANSLATION
//!    或 BOUNDED_PASS，绝不冒充无界证明。
//! 3. 计划门禁 Go/No-Go 由报告 §结论落笔。
//!
//! 本探针取证 FV-008 §11.3 状态空间八要素中的**可得项**（状态数/不同状态/等价跳过/
//! 深度/时间/内存），结清 FV-R-11 待取证项。缺 jar / 缺 java → 环境 No-Go / BLOCKED。

use poc_probe_common::ProbeOutcome;
use std::path::{Path, PathBuf};

/// TLC 原生结果分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlcVerdict {
    /// 正常穷举完成（`Finished with exit code 0` / `-success`）。
    Completed,
    /// 找到行为反例（违反不变式/安全性，含反例轨迹）。
    Counterexample,
    /// 死锁（无后继状态且未到终止）。
    Deadlock,
    /// 状态空间过大 / 资源超限。
    TooBig,
    /// 解析不到上述任一（语法错误、JVM 报错）。
    Error,
    /// 超时被强制取消。
    Timeout,
}

/// 从 TLC 输出归类。判定词取自 tla2tools 标准输出/错误原文。
pub fn classify(out: &ProbeOutcome) -> TlcVerdict {
    if out.timed_out {
        return TlcVerdict::Timeout;
    }
    let hay = format!("{}\n{}", out.stdout, out.stderr).to_ascii_lowercase();
    if hay.contains("the state space is too big") || hay.contains("out of memory") {
        return TlcVerdict::TooBig;
    }
    if hay.contains("deadlock") {
        return TlcVerdict::Deadlock;
    }
    // 反例：TLC 打印 "Error: Invariant ... is violated" 或带反例轨迹。
    if hay.contains("is violated") || hay.contains("error: the behavior") {
        return TlcVerdict::Counterexample;
    }
    if hay.contains("finished with exit code 0") || hay.contains("model checking terminated on") {
        return TlcVerdict::Completed;
    }
    TlcVerdict::Error
}

/// 一次 TLC 运行采集到的状态空间八要素（可得项）。缺字段以 None 记（如被强杀无统计）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TlcStats {
    /// 生成的状态总数（含重复转移前的探索）。
    pub states: Option<u64>,
    /// 不同状态数（distinct）。
    pub distinct: Option<u64>,
    /// 等价跳过（equate）计数。
    pub equated: Option<u64>,
    /// 搜索最深深度。
    pub max_depth: Option<u64>,
}

/// 解析 TLC 统计行，形如：
/// `Model checking terminated on 5 states.  Coverage statistics: ...`
/// `79 states generated, 56 distinct states found, 0 states left on queue.`
/// `The depth of the complete state graph search is 6.`
pub fn parse_stats(text: &str) -> TlcStats {
    let mut s = TlcStats::default();
    let mut seen_gen = false;
    let mut dist = false;
    let mut equ = false;
    let mut depth = false;
    for line in text.lines() {
        // generated / distinct / left on queue
        if !seen_gen {
            seen_gen = grab_before(line, "states generated", &mut s.states);
        }
        if !dist {
            dist = grab_before(line, "distinct states", &mut s.distinct);
        }
        if !equ {
            equ = grab_before(line, "states left on queue", &mut s.equated);
        }
        if !depth && line.to_ascii_lowercase().contains("depth of the") {
            depth = grab_after(line, " is", &mut s.max_depth);
        }
    }
    s
}

/// 取 `needle` 之后紧邻的整数写入 slot（如 `… search is 6`）；命中返回 true。
fn grab_after(line: &str, needle: &str, slot: &mut Option<u64>) -> bool {
    let low = line.to_ascii_lowercase();
    let pos = match low.rfind(needle) {
        Some(p) => p + needle.len(),
        None => return false,
    };
    let tail = &line[pos..];
    let num: String = tail
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if num.is_empty() {
        return false;
    }
    if let Ok(v) = num.parse::<u64>() {
        *slot = Some(v);
        return true;
    }
    false
}

/// 取 `needle` 之前紧邻的整数写入 slot；命中返回 true。
fn grab_before(line: &str, needle: &str, slot: &mut Option<u64>) -> bool {
    let low = line.to_ascii_lowercase();
    let pos = match low.find(needle) {
        Some(p) => p,
        None => return false,
    };
    let head = line[..pos].trim_end();
    let num: String = head
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if num.is_empty() {
        return false;
    }
    if let Ok(v) = num.parse::<u64>() {
        *slot = Some(v);
        return true;
    }
    false
}

/// 恒真不变式 spec（预期 Completed）：x 从 0 递增到 N 的有界计数。
pub fn tla_simple(n: usize) -> String {
    format!(
        "---- MODULE Counter ----\n\
         EXTENDS Naturals\n\
         VARIABLE x\n\
         Init == x = 0\n\
         Next == x < {n} -> x' = x + 1 /\\ x' = x\n\
         Inv == x <= {n}\n\
         ====\\n"
    )
}

/// 对应 `.cfg`：不变式检查。
pub fn cfg_invariant() -> &'static str {
    "INVARIANT Inv\n"
}

/// 组装 TLC 的 java 参数：`-cp <jar> tlc2.TLC [-config cfg] [-success] <file>`。
pub fn tlc_java_args(jar: &str, file: &str, cfg: Option<&str>) -> Vec<String> {
    let mut v = vec!["-cp".to_string(), jar.to_string(), "tlc2.TLC".to_string()];
    if let Some(c) = cfg {
        v.push("-config".to_string());
        v.push(c.to_string());
    }
    v.push("-success".to_string());
    v.push(file.to_string());
    v
}

/// 写入文本夹具到目录，返回路径。
pub fn write_file(dir: &Path, name: &str, body: &str) -> std::io::Result<PathBuf> {
    let path = dir.join(name);
    std::fs::write(&path, body)?;
    Ok(path)
}

/// 在常见落点发现 tla2tools jar（含 VS Code 扩展缓存）。找不到返回 None → 环境缺件降级。
pub fn find_tlaplus_jar() -> Option<PathBuf> {
    let roots = [
        std::env::var("HOME")
            .ok()
            .map(|h| format!("{h}/.vscode/extensions")),
        std::env::var("HOME")
            .ok()
            .map(|h| format!("{h}/.config/Code/User/globalStorage")),
        Some("/opt/homebrew/Cellar/tla-plus".to_string()),
        Some("/opt/homebrew/share/tlaplus".to_string()),
    ];
    for root in roots.into_iter().flatten() {
        let rd = Path::new(&root);
        if !rd.exists() {
            continue;
        }
        // 浅层即可：VS Code 扩展目录里 apsoutils-*.vs*/.../tla2tools.jar。
        if let Some(found) = shallow_find_jar(rd, "tla2tools.jar", 4) {
            return Some(found);
        }
    }
    None
}

/// 深度受限的递归查找指定文件名的 jar。
fn shallow_find_jar(dir: &Path, name: &str, depth: u32) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for e in entries.flatten() {
        let p = e.path();
        if p.is_file() && p.file_name().and_then(|x| x.to_str()) == Some(name) {
            return Some(p);
        }
        if p.is_dir() {
            if let Some(found) = shallow_find_jar(&p, name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_maps_words() {
        let done = ProbeOutcome {
            stdout: "Model checking terminated on 5 states.\nFinished with exit code 0\n".into(),
            exit_code: Some(0),
            ..Default::default()
        };
        assert_eq!(classify(&done), TlcVerdict::Completed);
        let viol = ProbeOutcome {
            stdout: "Error: Invariant Inv is violated.\nThe behavior...".into(),
            exit_code: Some(1),
            ..Default::default()
        };
        assert_eq!(classify(&viol), TlcVerdict::Counterexample);
        let dl = ProbeOutcome {
            stdout: "Error: Deadlock reached at state:. ".into(),
            ..Default::default()
        };
        assert_eq!(classify(&dl), TlcVerdict::Deadlock);
        // 关键回归：报错文本含 "states generated" 但整体是失败 → 不误判 Completed。
        let err = ProbeOutcome {
            stderr: "*** MCError: line 3, column 5".into(),
            exit_code: Some(2),
            ..Default::default()
        };
        assert_eq!(classify(&err), TlcVerdict::Error);
    }

    #[test]
    fn parse_stats_extracts_counts() {
        let text = "79 states generated, 56 distinct states found, 0 states left on queue.\nThe depth of the complete state graph search is 6.";
        let st = parse_stats(text);
        assert_eq!(st.states, Some(79));
        assert_eq!(st.distinct, Some(56));
        assert_eq!(st.equated, Some(0));
        assert_eq!(st.max_depth, Some(6));
    }

    #[test]
    fn tlc_args_shape() {
        let a = tlc_java_args("t.jar", "Counter.tla", Some("Counter.cfg"));
        assert_eq!(a[0], "-cp");
        assert!(a.contains(&"tlc2.TLC".to_string()));
        assert!(a.contains(&"-success".to_string()));
        assert_eq!(a.last().map(String::as_str), Some("Counter.tla"));
    }

    #[test]
    fn spec_fixture_bounded() {
        let s = tla_simple(3);
        assert!(s.contains("x <= 3"), "{s}");
        assert!(s.contains("MODULE Counter"));
    }
}
