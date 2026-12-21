//! FV-P2 契约测试的共享夹具（非独立测试二进制，被各 `tests/*.rs` 以 `mod support;` 引入）。
//!
//! 提供：把 19 份 schema 解析为 `$id → Value`；用绝对 `$id` 构建 `jsonschema::Registry`；
//! 编译顶层 schema；定位运行期 `contracts/examples/` 目录。校验栈只在测试期使用。

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use jsonschema::{Registry, Validator};
use serde_json::Value;

use modlattice_formal::contracts;

/// 一份已解析的顶层 schema：叶子名、`$id`、JSON 值。
pub struct LoadedSchema {
    /// 叶子名（与 `examples/<name>/` 对齐）。
    pub name: &'static str,
    /// 绝对 `$id`（跨文件引用的键）。
    pub id: String,
    /// 解析后的 schema 文档。
    pub value: Value,
}

/// 解析全部 19 份顶层 schema（`$id` 缺失即 panic，属测试期硬失败）。
pub fn schemas() -> Vec<LoadedSchema> {
    contracts::schemas()
        .into_iter()
        .map(|cf| {
            let value: Value = serde_json::from_str(cf.content)
                .unwrap_or_else(|e| panic!("{}: schema 非合法 JSON: {e}", cf.name));
            let id = value
                .get("$id")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{}: 缺 $id", cf.name))
                .to_string();
            LoadedSchema {
                name: cf.name,
                id,
                value,
            }
        })
        .collect()
}

/// 用各 schema 的绝对 `$id` 构建 `Registry`（资源借自 `schemas`，故需其存活）。
pub fn registry_for<'a>(schemas: &'a [LoadedSchema]) -> Registry<'a> {
    let mut builder = Registry::new();
    for s in schemas {
        builder = builder
            .add(s.id.as_str(), &s.value)
            .unwrap_or_else(|e| panic!("{}: 注册 $id 失败: {e}", s.name));
    }
    builder
        .prepare()
        .unwrap_or_else(|e| panic!("registry.prepare 失败: {e}"))
}

/// 在给定 registry 下编译一份 schema；返回 `Validator`（`Err` 表示 `$ref` 未解析等）。
pub fn compile(registry: &Registry<'_>, schema: &Value) -> Result<Validator, String> {
    jsonschema::options()
        .with_registry(registry)
        .build(schema)
        .map_err(|e| e.to_string())
}

/// `contracts/examples` 绝对路径（运行期遍历，保「夹具路径可 ls」）。
pub fn examples_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(contracts::CONTRACTS_DIR)
        .join("examples")
}

/// 读取一个 JSON 夹具文件为 `Value`。
pub fn load_json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("读夹具失败 {}: {e}", path.display()));
    serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("夹具非合法 JSON {}: {e}", path.display()))
}

/// 列出 `<examples_root>/<name>/<subdir>/*.json`（按文件名排序，稳定）。
pub fn example_files(name: &str, subdir: &str) -> Vec<PathBuf> {
    let dir = examples_root().join(name).join(subdir);
    let mut out: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("夹具目录缺失 {}: {e}", dir.display()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    out.sort();
    out
}

/// 解析嵌入的 YAML 文本为 `serde_json::Value`（供状态机/规则/registry 断言复用）。
pub fn yaml_value(content: &str, label: &str) -> Value {
    serde_yaml::from_str(content).unwrap_or_else(|e| panic!("{label}: YAML 解析失败: {e}"))
}
