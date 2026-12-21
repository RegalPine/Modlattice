//! FVP1-04 Lean4 探针核心：`.lean` 夹具、`#print axioms` 解析、公理集审计。
//!
//! 三轴分层（对齐计划 §7.3）：
//! 1. [`LeanVerdict`] — 由 `#print axioms` 公理集**派生**的结论（含 sorryAx / 需登记 / 纯核心公理）。
//! 2. 转换保真度 — Lean 是**全定理证明器**，证成即 EXACT（无有界近似）；但**无 mathlib**
//!    时可用引理有限，能力受限须如实说明，**不得以 UNKNOWN 冒充**（FV-001 §6.6 V3 不支持）。
//! 3. 计划门禁 Go/No-Go 由报告 §结论落笔（允许整体 No-Go）。
//!
//! 红线：Lean 无 mathlib 声明**不得以 UNKNOWN 冒充能力**；`sorryAx` 出现即「未证」。

use std::path::{Path, PathBuf};

/// Lean 4 核心逻辑一致公理（无需额外登记即可视为可信基座）。
pub const CORE_AXIOMS: &[&str] = &[
    "propext",
    "Classical.choice",
    "Quot.sound",
    "funext",
    "ofReduceBool",
];

/// 由 `#print axioms` 公理集派生的结论分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeanVerdict {
    /// 公理集仅含核心公理 → 声明已在可信基座上证明。
    Proven,
    /// 依赖 `sorryAx` → 用了 `sorry`，实为**未证明**。
    HasSorry,
    /// 含核心之外的公理 → 须登记后方可采信。
    Unregistered,
    /// 编译/运行失败，拿不到 axioms 行。
    Error,
    /// 超时被强制取消。
    Timeout,
}

/// 从一次运行结果 + 声明名归类。先判超时/退出码，再解析 axioms 行。
pub fn classify(out: &poc_probe_common::ProbeOutcome, decl: &str) -> LeanVerdict {
    if out.timed_out {
        return LeanVerdict::Timeout;
    }
    let combined = format!("{}\n{}", out.stdout, out.stderr);
    if let Some(axioms) = parse_axioms(&combined, decl) {
        return classify_axioms(&axioms);
    }
    // 无 axioms 行：若进程非零退出判 Error；否则也判 Error（解析不到即不可信）。
    LeanVerdict::Error
}

/// 纯函数：给定公理名集合归类（便于单测，不需装 lean）。
pub fn classify_axioms(axioms: &[String]) -> LeanVerdict {
    if axioms
        .iter()
        .any(|a| a.contains("sorryAx") || a.contains("sorry"))
    {
        return LeanVerdict::HasSorry;
    }
    let all_core = axioms.iter().all(|a| CORE_AXIOMS.contains(&a.as_str()));
    if all_core {
        return LeanVerdict::Proven;
    }
    LeanVerdict::Unregistered
}

/// 解析 `#print axioms` 输出为公理名列表。兼容两种 lean 原生形制：
///
/// - 现代（Lean 4.x 实测）：`'<decl>' depends on axioms: [a, b, c]` / `'<decl>' does not depend on any axioms`
/// - 早期/文档形：`axioms for <decl>: a, b, c` / `axioms for <decl>: No axioms!`
///
/// 未命中该声明的 axioms 行返回 None（调用方据此判 Error）。
pub fn parse_axioms(text: &str, decl: &str) -> Option<Vec<String>> {
    for line in text.lines() {
        let l = line.trim();
        // 现代形：`'<decl>' depends on axioms: [ ... ]`。
        if let Some(pos) = l.find("depends on axioms:") {
            if decl_quoted_matches(l, decl) {
                return Some(parse_axiom_list(&l[pos + "depends on axioms:".len()..]));
            }
            continue;
        }
        // 现代形：`'<decl>' does not depend on any axioms` → 空集。
        if l.contains("does not depend on any axioms") && decl_quoted_matches(l, decl) {
            return Some(Vec::new());
        }
        // 早期形：`axioms for <decl>: <list>`。
        if let Some(after) = l.strip_prefix("axioms for") {
            if let Some(colon) = after.find(':') {
                let lhs = after[..colon].trim();
                if lhs == decl {
                    return Some(parse_axiom_list(&after[colon + 1..]));
                }
            }
        }
    }
    None
}

/// 判断行首单引号包裹的标识符是否等于 `decl`（现代 lean 用 `'name'` 引用声明）。
fn decl_quoted_matches(line: &str, decl: &str) -> bool {
    // 形如 `'u' depends ...`：取第一对单引号内的内容。
    let bytes: Vec<char> = line.chars().collect();
    if bytes.first() != Some(&'\'') {
        // 也允许前缀有空白/其它，退而检查包含。
        return line.contains(&format!("'{decl}'"));
    }
    match bytes.iter().skip(1).position(|c| *c == '\'') {
        Some(idx) => {
            let name: String = bytes[1..=idx].iter().collect();
            name == decl
        }
        None => false,
    }
}

/// 解析公理列表文本：去 `[]`、逗号切分；`No axioms!`/空 → 空集。
fn parse_axiom_list(raw: &str) -> Vec<String> {
    let body = raw
        .trim()
        .trim_matches(|c| c == '[' || c == ']' || c == ' ');
    if body.eq_ignore_ascii_case("no axioms!") || body.is_empty() {
        return Vec::new();
    }
    body.split(',')
        .map(|s| s.trim().trim_matches(|c| c == '[' || c == ']').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// 已证明、仅依赖核心公理的声明（预期 Proven）。
pub fn lean_ok() -> String {
    "theorem t : True := trivial\n#print axioms t\n".to_string()
}

/// 用 `sorry` 招供的声明（预期 HasSorry → 未证）。
pub fn lean_sorry() -> String {
    "theorem u : 1 = 2 := by sorry\n#print axioms u\n".to_string()
}

/// 写入 `.lean` 夹具。
pub fn write_lean(dir: &Path, name: &str, body: &str) -> std::io::Result<PathBuf> {
    let path = dir.join(format!("{name}.lean"));
    std::fs::write(&path, body)?;
    Ok(path)
}

/// 真实就绪探测：`lean --version` **须成功执行且零退出**。
///
/// 关键区别：elan shim 场景下 `lean` 二进制在 PATH 中存在，但**未安装工具链**时
/// `lean --version` 会以非零码 + 下载报错退出——此时不能视为可用（否则双路径降级
/// 会误入真实执行分支导致断言红）。返回 `Some(版本首行)` 表示可用，`None` 表示 BLOCKED。
pub fn lean_ready() -> Option<String> {
    if !poc_probe_common::available("lean") {
        return None;
    }
    let out = poc_probe_common::run(
        "lean",
        &["--version"],
        &poc_probe_common::RunOptions {
            timeout: std::time::Duration::from_secs(30),
            measure_rss: false,
            ..Default::default()
        },
    )
    .ok()?;
    if out.timed_out || out.exit_code != Some(0) {
        return None;
    }
    let text = if out.stdout.trim().is_empty() {
        &out.stderr
    } else {
        &out.stdout
    };
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_axioms_standard_form() {
        // 现代形（Lean 4.x 实测）。
        let modern = "'t' does not depend on any axioms";
        assert_eq!(parse_axioms(modern, "t"), Some(Vec::new()));
        let sorry = "'u' depends on axioms: [sorryAx]";
        assert_eq!(parse_axioms(sorry, "u"), Some(vec!["sorryAx".to_string()]));
        let core = "'x' depends on axioms: [propext, Classical.choice, Quot.sound]";
        assert_eq!(
            parse_axioms(core, "x").unwrap_or_default(),
            vec!["propext", "Classical.choice", "Quot.sound"]
        );
        // 声明名不匹配 → None。
        assert_eq!(parse_axioms(sorry, "t"), None);
        // 早期形兵容。
        let t = "axioms for t: propext, Classical.choice, Quot.sound";
        let a = parse_axioms(t, "t").expect("should parse");
        assert_eq!(a, vec!["propext", "Classical.choice", "Quot.sound"]);
        let none = "axioms for t: No axioms!";
        assert_eq!(parse_axioms(none, "t"), Some(Vec::new()));
    }

    #[test]
    fn classify_axioms_rules() {
        assert_eq!(
            classify_axioms(&["propext".into(), "Quot.sound".into()]),
            LeanVerdict::Proven
        );
        assert_eq!(classify_axioms(&[]), LeanVerdict::Proven);
        assert_eq!(classify_axioms(&["sorryAx".into()]), LeanVerdict::HasSorry);
        assert_eq!(
            classify_axioms(&["myMagicAxiom".into()]),
            LeanVerdict::Unregistered
        );
    }

    #[test]
    fn sorry_fixture_requests_axioms() {
        assert!(lean_sorry().contains("#print axioms u"));
        assert!(lean_ok().contains("theorem t"));
    }
}
