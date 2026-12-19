//! 依赖边界证据：SDK 类型不得进入领域层（ARCH-015 §5.3 / §11.3，R-004）。
//!
//! 用「读源码 + 读清单」的轻量断言替代重型 arch 工具（与 POC-01 `architecture.rs` 同法），
//! 保持阶段 0 简洁。结论属性：预研 spike。
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    // 测试可执行文件位于 <workspace>/target/debug/deps/，向上找到含 Cargo.toml 的 poc/。
    let mut dir = std::env::current_dir().unwrap();
    loop {
        if dir.join("Cargo.toml").exists() && dir.join("poc01-domain-core").is_dir() {
            return dir;
        }
        if !dir.pop() {
            panic!("未找到 poc workspace 根目录");
        }
    }
}

fn read(rel: &str) -> String {
    let path: PathBuf = workspace_root().join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("读取 {} 失败: {e}", path.display()))
}

/// 领域侧源码不得出现 rmcp 引用。
#[test]
fn domain_layer_source_never_mentions_the_sdk() {
    let domain_src = read("poc05-agent-mcp-spike/src/lib.rs");
    assert!(
        !domain_src.contains("use rmcp"),
        "领域层 lib.rs 不得 use rmcp（ARCH-015 §5.3）"
    );
    // 文档注释里的 `rmcp` 反引号提及允许，代码引用不允许。
    let code_only: String = domain_src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!code_only.contains("rmcp::"), "领域层存在 SDK 路径引用");
}

/// 全 workspace 中只有 POC-05 边缘层允许依赖 rmcp。
#[test]
fn only_the_edge_crate_depends_on_rmcp() {
    let root = workspace_root();
    let mut offenders = Vec::new();
    let mut crates = Vec::new();
    for entry in std::fs::read_dir(&root).unwrap() {
        let dir = entry.unwrap().path();
        let manifest = dir.join("Cargo.toml");
        if !manifest.exists() {
            continue;
        }
        let text = std::fs::read_to_string(&manifest).unwrap();
        // 只检查行内依赖声明，忽略注释与 workspace 聚合声明。
        let depends = text.lines().any(|l| {
            let t = l.trim();
            !t.starts_with('#') && (t.starts_with("rmcp") || t.contains("rmcp ="))
        });
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if depends {
            crates.push(name.clone());
            if name != "poc05-agent-mcp-spike" {
                offenders.push(name);
            }
        }
    }
    assert_eq!(
        offenders,
        Vec::<String>::new(),
        "MCP SDK 依赖泄漏到非边缘 crate：{offenders:?}"
    );
    assert_eq!(
        crates,
        vec!["poc05-agent-mcp-spike".to_string()],
        "边缘 crate 应且仅应有一个 SDK 依赖点"
    );
}

/// 上游领域/存储 crate 的清单不得引入 MCP/HTTP/UI 依赖（POC-01 白名单纪律的延伸）。
#[test]
fn upstream_crates_stay_protocol_free() {
    for manifest in [
        "poc01-domain-core/Cargo.toml",
        "poc02-model-schema/Cargo.toml",
        "poc03-repo-port/Cargo.toml",
    ] {
        let text = read(manifest);
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect();
        for forbidden in ["rmcp", "axum", "tauri", "handlebars", "minijinja", "tera"] {
            assert!(
                !code.contains(&format!("{forbidden} ")),
                "{manifest} 不应依赖 {forbidden}"
            );
        }
    }
}

/// 边缘层是唯一转换点：`ToolSpec` 定义在领域侧、构造点在边缘侧。
#[test]
fn domain_projection_is_declared_without_sdk_types() {
    let src = read("poc05-agent-mcp-spike/src/lib.rs");
    assert!(src.contains("pub struct ToolSpec"));
    assert!(src.contains("pub trait CapabilityPort"));
    assert!(src.contains("fn invoke("));
    let edge = read("poc05-agent-mcp-spike/src/edge.rs");
    assert!(
        edge.contains("pub fn exported_tools"),
        "单向投影应集中在边缘层"
    );
}
