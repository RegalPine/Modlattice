//! Phase 3: Prototype 选择（BASE-04 §9.3）。
//!
//! 报告里的规则数与模板资产数**从 Prototype 声明文件真实解析**，不写死常量；
//! 且 `mapping.yaml` 必须能被平台的 [`MappingParser`] 解析成 `PrototypeMapping`
//! —— 资产不是装饰，形状不对就地报红（B11 §3）。
//!
//! 声明文件与渲染器清单的一致性由本模块末尾的漂移测试守住。

use modlattice_generation::MappingParser;
use modlattice_kernel::Timestamp;
use serde::{Deserialize, Serialize};
use std::path::Path;

const MAPPING_YAML: &str = include_str!("../../prototype/mapping.yaml");
const MANIFEST_YAML: &str = include_str!("../../prototype/manifest.yaml");

/// 去掉 YAML 标量的引号与空白。
fn scalar(raw: &str) -> String {
    raw.trim().trim_matches('"').trim_matches('\'').to_string()
}

/// `manifest.yaml` 中声明的模板资产路径（`- path: "templates/..."`）。
///
/// 行扫描而非引 YAML 库：IMPL-08 §12 禁止示例工程引入核心之外的基础设施依赖
/// （`serde_yaml` 会被 `scripts/deps-check.py` 判为违例）。
fn manifest_template_paths() -> Vec<String> {
    MANIFEST_YAML
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- path:").map(scalar))
        .filter(|path| path.ends_with(".j2"))
        .collect()
}

/// `project_structure.yaml` 中标记为 GENERATED 的路径（仅漂移测试使用）。
#[cfg(test)]
fn structure_generated_paths() -> Vec<String> {
    let structure = include_str!("../../prototype/structures/project_structure.yaml");
    let mut out = Vec::new();
    let mut pending: Option<String> = None;
    for line in structure.lines() {
        let text = line.trim();
        if let Some(rest) = text.strip_prefix("- path:") {
            pending = Some(scalar(rest));
        } else if let Some(rest) = text.strip_prefix("ownership:") {
            let ownership = scalar(rest);
            if ownership == "GENERATED" {
                out.extend(pending.take());
            } else {
                pending = None;
            }
        }
    }
    out
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase3Result {
    pub manifest: serde_json::Value,
    pub compatibility_report: serde_json::Value,
}

pub fn execute(
    _data_dir: &Path,
    project_id: &str,
    _execution_id: &str,
) -> Result<Phase3Result, Box<dyn std::error::Error>> {
    // 用平台自身的解析器读取 Mapping 资产：解析失败即阶段失败，不回落到默写数字。
    let mapping = MappingParser::parse_yaml(MAPPING_YAML)
        .map_err(|e| format!("prototype/mapping.yaml 未被平台解析器接受: {e}"))?;

    let manifest = serde_json::json!({
        "prototype_id": "taskflow-react-rust-sqlite",
        "version": "1.0.0",
        "name": "TaskFlow React+Rust+SQLite",
        "technology": {
            "frontend": "React+TypeScript+Vite",
            "backend": "Rust+axum",
            "database": "SQLite",
        },
        "template_assets_count": manifest_template_paths().len(),
        "loaded_from": "prototype/manifest.yaml",
        "timestamp": Timestamp::now_utc().to_string(),
    });

    let compatibility_report = serde_json::json!({
        "prototype_id": "taskflow-react-rust-sqlite",
        "project_id": project_id,
        "dimensions": {
            "model_type": {"status": "COMPATIBLE", "detail": "taskflow.project + taskflow.task supported"},
            "schema": {"status": "COMPATIBLE", "detail": "Schema requirements met"},
            "technology": {"status": "COMPATIBLE", "detail": "React+Rust+SQLite stack available"},
        },
        "overall": "COMPATIBLE",
        "mapping_loaded": true,
        "mapping_id": mapping.mapping_id,
        "mapping_rules_count": mapping.rules.len(),
        "timestamp": Timestamp::now_utc().to_string(),
    });

    Ok(Phase3Result {
        manifest,
        compatibility_report,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::e2e::phase4_generation;
    use std::collections::BTreeSet;

    #[test]
    fn phase3_loads_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert_eq!(
            result.manifest["prototype_id"],
            "taskflow-react-rust-sqlite"
        );
    }

    #[test]
    fn phase3_compatibility_is_compatible() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert_eq!(result.compatibility_report["overall"], "COMPATIBLE");
    }

    /// Mapping 资产必须能被平台解析器读成 `PrototypeMapping`。
    #[test]
    fn mapping_yaml_is_parseable_by_platform() {
        let mapping = MappingParser::parse_yaml(MAPPING_YAML)
            .expect("mapping.yaml 应符合平台 PrototypeMapping 形状");
        assert_eq!(mapping.mapping_id, "taskflow-mapping-v1");
        assert_eq!(
            mapping.prototype_id, "taskflow-react-rust-sqlite",
            "Mapping 必须绑定本 Prototype"
        );
        assert!(!mapping.rules.is_empty(), "Mapping 规则不得为空");
    }

    /// 声明的映射规则必须与渲染器清单严格一致（模板 ID + 目标路径）。
    ///
    /// 没有这条断言，`mapping.yaml` 只是装饰：加模板不改 YAML 也不会红。
    #[test]
    fn mapping_yaml_matches_renderer_inventory() {
        let mapping = MappingParser::parse_yaml(MAPPING_YAML).unwrap();
        let declared: BTreeSet<(String, String)> = mapping
            .rules
            .iter()
            .map(|r| {
                (
                    r.template_ref.clone().unwrap_or_default(),
                    r.target_pattern.clone(),
                )
            })
            .collect();
        let inventory: BTreeSet<(String, String)> = phase4_generation::template_inventory()
            .iter()
            .map(|(id, _, target)| ((*id).to_string(), (*target).to_string()))
            .collect();

        assert_eq!(
            declared, inventory,
            "mapping.yaml 规则与 phase4 渲染器清单漂移"
        );
    }

    /// `templateRefs` 指向的模板文件必须真实存在于 Prototype 目录。
    #[test]
    fn template_refs_point_to_existing_files() {
        let mapping = MappingParser::parse_yaml(MAPPING_YAML).unwrap();
        let prototype_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("prototype");
        assert_eq!(
            mapping.template_refs.len(),
            phase4_generation::template_inventory().len(),
            "templateRefs 数量应与渲染器模板数一致"
        );
        for (id, rel) in &mapping.template_refs {
            assert!(
                prototype_dir.join(rel).is_file(),
                "templateRef {id} 指向的模板不存在：{}",
                prototype_dir.join(rel).display()
            );
        }
        // 每条规则引用的模板 ID 都必须在 templateRefs 中有定义。
        for rule in &mapping.rules {
            let id = rule.template_ref.as_deref().unwrap_or("<无>");
            assert!(
                mapping.template_refs.contains_key(id),
                "规则 {} 引用了未定义的模板 {id}",
                rule.rule_id
            );
        }
    }

    /// `manifest.yaml` 的模板资产清单必须与 `templateRefs` 同源。
    #[test]
    fn manifest_lists_every_template_asset() {
        let listed: BTreeSet<String> = manifest_template_paths().into_iter().collect();
        let mapping = MappingParser::parse_yaml(MAPPING_YAML).unwrap();
        let referenced: BTreeSet<String> = mapping.template_refs.values().cloned().collect();
        assert_eq!(
            listed, referenced,
            "manifest 资产清单与 mapping templateRefs 漂移"
        );
    }

    /// 结构声明要覆盖每一个生成路径，否则「预期目录树」是假的。
    #[test]
    fn project_structure_declares_every_generated_path() {
        let declared: BTreeSet<String> = structure_generated_paths().into_iter().collect();
        let generated: BTreeSet<String> = phase4_generation::template_inventory()
            .iter()
            .map(|(_, _, target)| (*target).to_string())
            .collect();
        assert_eq!(
            declared, generated,
            "project_structure.yaml 的 GENERATED 条目与渲染器产物集不一致"
        );
    }
}
