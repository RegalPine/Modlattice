//! 架构边界测试（POC-01 §7.2 目标 6/7：验证模块依赖边界；IMPL-01 §3.2 Domain First）。
//!
//! 用「编译器 + 清单双锁」替代重型 arch 工具，保持简洁：
//! 1) 编译期：领域核心源码根本不 use 任何 DB/协议/UI crate（若引用则编译失败）。
//! 2) 清单期：读取本 crate Cargo.toml，断言依赖中不含禁止项。

// 测试/基准夹具：断言失败即 panic 是期望行为，unwrap 不计入生产路径纪律。
#![allow(clippy::unwrap_used)]

/// 领域核心禁止依赖的 DB / 协议 / UI / 推理框架关键字。
const FORBIDDEN: &[&str] = &[
    "rusqlite",
    "sqlx",
    "diesel",
    "axum",
    "actix",
    "rocket",
    "rmcp",
    "rmcp-",
    "tauri",
    "clap",
    "reqwest",
    "tonic",
    "postgresql",
    "tokio-postgres",
];

fn deps_section(manifest: &str) -> String {
    // 取 [dependencies] 到下一个 [section] 之间的内容。
    let start = manifest.find("[dependencies]").unwrap_or(0);
    let rest = &manifest[start..];
    let end = rest[1..].find('[').map(|i| i + 1).unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn domain_core_has_no_infrastructure_dependencies() {
    let manifest = std::fs::read_to_string(format!("{}/Cargo.toml", env!("CARGO_MANIFEST_DIR")))
        .expect("读取 Cargo.toml");
    let deps = deps_section(&manifest);
    for forbidden in FORBIDDEN {
        assert!(
            !deps.contains(forbidden),
            "领域核心不应依赖基础设施 crate: {forbidden}\n实际依赖段:\n{deps}"
        );
    }
}

#[test]
fn domain_core_source_does_not_reference_infrastructure() {
    // 简单源码扫描：src/ 下不得出现 DB/HTTP 的 use 路径。
    let src_dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let mut hits = Vec::new();
    for entry in walk(&src_dir) {
        let text = std::fs::read_to_string(&entry).unwrap_or_default();
        for bad in [
            "use rusqlite",
            "use sqlx",
            "use axum",
            "use rmcp",
            "use tauri",
            "use clap",
        ] {
            if text.contains(bad) {
                hits.push(format!("{entry}: {bad}"));
            }
        }
    }
    assert!(hits.is_empty(), "领域核心源码引用了基础设施:\n{hits:#?}");
}

fn walk(dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(p.to_str().unwrap()));
            } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                out.push(p.to_str().unwrap().to_string());
            }
        }
    }
    out
}
