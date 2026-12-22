//! 规范来源：MLT-ADR-017（唯一摘要口径）+ MLT-FV-010 §6.4/§13.2 + 计划 D6/C5。
//!
//! 「摘要唯一口径」的**机器锁**（非人工 review）：语义指纹 / 缓存键的业务侧源码一律
//! `canonical::serialize → ContentDigest::of_canonical`，**禁止**对非规范化输入直接
//! `ContentDigest::of_bytes`。本测试源码扫描指纹/缓存模块，业务侧一旦命中 `of_bytes(` 即红。
//!
//! 允许位（allowlist）：
//! - `kernel/value/content_digest.rs`：`of_canonical` 内部委托 `of_bytes` 的实现位（规范化入口自身）；
//! - `kernel/value/canonical.rs`：规范化口径实现位；
//! - `registry/mod.rs` 等**内容寻址文件哈希**（契约资产字节摘要）属另一纪律，不在指纹/缓存键
//!   语义范畴，故不纳入本扫描的业务侧集合。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

/// 指纹 / 缓存键派生的业务侧源码（计划 D6 约束对象）。
///
/// `src/cache.rs` 在 C5 尚未落地，故对不存在的条目跳过；`src/fingerprint.rs` 必须存在，
/// 缺失即视为指纹纪律被移除，测试判红。
fn fingerprint_cache_sources() -> Vec<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    vec![
        manifest.join("src/fingerprint.rs"),
        manifest.join("src/cache.rs"),
    ]
}

/// 收集存在的问题源码（禁 `of_bytes`、须 `of_canonical`），返回（文件, 违规行）。
fn scan(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| {
        panic!("读取指纹/缓存源码失败 {}: {e}", path.display());
    });
    let mut problems = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        // 跳过文档注释行（`///` / `//!` / `//`）：其中「禁止直接 of_bytes」的措辞是纪律说明，
        // 非真实调用；仅对可执行代码行判定。
        let code = line.trim_start();
        if code.starts_with("//") {
            continue;
        }
        if code.contains("of_bytes(") {
            problems.push(format!(
                "{}:{} 指纹/缓存键直接 of_bytes（须走 canonical::serialize→of_canonical）: {}",
                path.file_name().unwrap().to_string_lossy(),
                idx + 1,
                code
            ));
        }
    }
    problems
}

#[test]
fn fingerprint_module_must_exist() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    assert!(
        manifest.join("src/fingerprint.rs").exists(),
        "语义指纹模块 src/fingerprint.rs 缺失：D6 摘要口径的约束对象被删除"
    );
}

#[test]
fn business_side_never_calls_of_bytes_directly() {
    let mut violations: Vec<String> = Vec::new();
    let mut scanned = 0usize;
    for path in fingerprint_cache_sources() {
        if !path.exists() {
            continue;
        }
        scanned += 1;
        violations.extend(scan(&path));
    }
    assert!(scanned >= 1, "至少应扫描到指纹模块源码（防扫描集合空转）");
    assert!(
        violations.is_empty(),
        "指纹/缓存键业务侧禁止对非规范化输入直接 of_bytes（违反 ADR-017/D6）:\n{}",
        violations.join("\n")
    );
}

#[test]
fn business_side_actually_uses_canonical_pipeline() {
    // 正向控制：证明上一测试非「因文件为空/不含相关代码而假绿」——指纹模块确实经 of_canonical 取摘要。
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fp = manifest.join("src/fingerprint.rs");
    let text = fs::read_to_string(&fp).expect("fingerprint.rs 应可读");
    let code_uses_of_canonical = text
        .lines()
        .map(str::trim_start)
        .filter(|l| !l.starts_with("//"))
        .any(|l| l.contains("of_canonical("));
    assert!(
        code_uses_of_canonical,
        "fingerprint.rs 未真正调用 of_canonical：唯一口径可能名存实亡"
    );
}
