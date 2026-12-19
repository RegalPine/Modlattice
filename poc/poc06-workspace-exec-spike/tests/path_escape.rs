//! 负面用例（ARCH-015 §5.5 / §12.3 第 1、2 条）：路径逃逸与符号链接逃逸必须被拒绝。

#![allow(clippy::unwrap_used)]

mod support;

use poc01_domain_core::error::ErrorCategory;
use poc06_workspace_exec_spike::WorkspaceRoot;
use std::path::Path;
use support::TempWorkspace;

fn rejected(ws: &TempWorkspace, input: &str) -> poc01_domain_core::error::DomainError {
    let root = ws.open();
    let err = root
        .resolve(Path::new(input))
        .expect_err("{input} 必须被拒绝");
    assert_eq!(
        err.category,
        ErrorCategory::Authorization,
        "路径逃逸属授权拒绝，不是校验失败：{err:?}"
    );
    assert_eq!(err.code, "WORKSPACE_PATH_ESCAPE");
    err
}

#[test]
fn dot_dot_traversal_is_rejected_before_touching_the_filesystem() {
    let ws = TempWorkspace::new("escape-dotdot");
    for input in [
        "../outside.txt",
        "../../etc/passwd",
        "src/../../README.md",
        "./src/../../../etc/hosts",
    ] {
        let err = rejected(&ws, input);
        // 错误必须可定位：回显原始输入，供审计与用户提示。
        assert!(
            err.path.as_deref() == Some(input),
            "错误应携带原始输入 {input}，实际 {:?}",
            err.path
        );
    }
}

#[test]
fn absolute_paths_and_empty_paths_are_rejected() {
    let ws = TempWorkspace::new("escape-abs");
    for input in ["/etc/passwd", "/", ""] {
        let err = rejected(&ws, input);
        assert!(err.message.contains("被拒绝"), "意外消息：{}", err.message);
    }
}

#[test]
fn symlink_pointing_outside_the_workspace_is_rejected() {
    let ws = TempWorkspace::new("escape-symlink");
    let outside = TempWorkspace::outside_dir("symlink");
    // 单文件链接与目录链接两条路径都要挡住。
    ws.symlink("link-secret.txt", &outside.join("secret.txt"));
    ws.symlink("link-dir", &outside);
    ws.symlink("nested/deep-link", &outside);

    for input in [
        "link-secret.txt",
        "link-dir/secret.txt",
        "nested/deep-link/secret.txt",
    ] {
        let err = rejected(&ws, input);
        assert!(
            err.message.contains("越出工作区边界"),
            "{input} 应因符号链接解析后越界被拒，实际：{}",
            err.message
        );
    }
    // 拒绝动作不得读取外部内容（夹具文件仍在原位，未被改动）。
    let secret = std::fs::read_to_string(outside.join("secret.txt")).expect("外部文件应未被触碰");
    assert_eq!(secret, "outside the workspace");
}

#[test]
fn symlink_staying_inside_the_workspace_is_allowed() {
    let ws = TempWorkspace::new("escape-inside-link");
    ws.write("src/real.rs", "fn main() {}");
    ws.symlink("src/alias.rs", &ws.path().join("src/real.rs"));
    let root = ws.open();
    let safe = root
        .resolve("src/alias.rs")
        .expect("工作区内符号链接应被允许");
    assert!(safe.exists());
    assert!(
        safe.as_path().starts_with(root.as_path()),
        "解析结果必须落在根内：{}",
        safe.as_path().display()
    );
}

#[test]
fn creating_new_nested_paths_resolves_without_canonicalize_failure() {
    // 生成器要写「磁盘上还不存在」的路径：必须能在最近已存在祖先上完成同样严格的校验。
    let ws = TempWorkspace::new("escape-newpath");
    let root = ws.open();
    let safe = root
        .resolve("src/generated/deep/new-task.rs")
        .expect("新建路径应允许");
    assert!(!safe.exists(), "新建路径应标记为不存在");
    assert_eq!(
        safe.relative(&root).expect("相对路径"),
        "src/generated/deep/new-task.rs"
    );
    // 但同一函数不能被用来夹带 `..`：即便祖先存在也照旧拒绝。
    assert!(root.resolve("src/../README.md").is_err());
    // 不存在的祖先链同样被拒绝（超出根之外的构造）。
    assert!(root.resolve("../../tmp/attacker/payload.rs").is_err());
}

#[test]
fn workspace_root_open_validates_the_root_itself() {
    let ws = TempWorkspace::new("open-root");
    assert!(
        WorkspaceRoot::open(ws.path().join("does-not-exist")).is_err(),
        "不存在的工作区根不可打开"
    );
    let file_err =
        WorkspaceRoot::open(ws.path().join("README.md")).expect_err("文件不能作为工作区根");
    assert_eq!(file_err.code, "WORKSPACE_NOT_A_DIR");
    // 空路径 / 未授权目录（$HOME 之外的随机目录）在 open 阶段就被挡下。
    let empty = WorkspaceRoot::open(Path::new("")).expect_err("空路径不是工作区");
    assert_eq!(empty.category, ErrorCategory::NotFound);
}

#[test]
fn unix_allows_backslash_in_names_so_it_is_treated_as_a_plain_name() {
    // 记录平台事实：Windows 风格的 `..\` 在 Unix 上只是一个普通文件名字符（不含路径语义），
    // 因此它**不会**构成逃逸；但也说明「按分隔符切分」是平台相关的——正式实现（阶段 5/6）
    // 必须在 Windows 上额外把 `\` 视为分隔符，否则同一词法层会失效（已写入报告 §6 已知限制）。
    let ws = TempWorkspace::new("escape-backslash");
    let root = ws.open();
    let safe = root
        .resolve("..\\..\\Windows\\evil.rs")
        .expect("反斜杠名在 Unix 上是普通文件名");
    assert!(safe.as_path().starts_with(root.as_path()));
    assert!(
        safe.as_path()
            .to_string_lossy()
            .ends_with("..\\..\\Windows\\evil.rs"),
        "名字必须原样保留在根内，实际：{}",
        safe.as_path().display()
    );
    // 对比：同样的上跳写成 `/` 时必被词法层拒收。
    assert!(root.resolve("../../Windows/../etc/passwd").is_err());
}
