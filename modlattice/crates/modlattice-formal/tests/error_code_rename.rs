//! 旧错误码清零：`contracts/` 内禁出现 `PERMISSION_DENIED` / `OBJECT_NOT_FOUND`。
//!
//! 规范来源：MLT-PLAN-FV-001 §5 FVP2-07 改名落地 + 判据作用域 D7（仅限本 crate `contracts/`
//! 新资产；interface-registry 的 rename 行、CORE-IMPL-001 §8.3 历史正文保留旧码属正确，不受此约束）。
//! 新码依据 interface-registry.yaml:24-46：AUTHORIZATION_DENIED / RESOURCE_NOT_FOUND / REVISION_CONFLICT。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

const OLD_CODES: &[&str] = &["PERMISSION_DENIED", "OBJECT_NOT_FOUND"];

/// 递归收集 contracts/ 下所有 .json / .yaml 文本文件。
fn contract_text_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in
        std::fs::read_dir(dir).unwrap_or_else(|e| panic!("读目录失败 {}: {e}", dir.display()))
    {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            contract_text_files(&path, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && (ext == "json" || ext == "yaml")
        {
            out.push(path);
        }
    }
}

#[test]
fn no_legacy_error_codes_in_contracts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(modlattice_formal::contracts::CONTRACTS_DIR);
    let mut files = Vec::new();
    contract_text_files(&root, &mut files);
    assert!(
        files.len() >= 30,
        "应至少扫到 30 份契约文本，实得 {}",
        files.len()
    );
    for path in &files {
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("读失败 {}: {e}", path.display()));
        for code in OLD_CODES {
            assert!(
                !text.contains(code),
                "{}: 残留旧错误码 {code}（应改用 interface-registry 新码）",
                path.display()
            );
        }
    }
}
