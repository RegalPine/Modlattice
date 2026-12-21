//! Phase 3: Prototype 选择（BASE-04 §9.3）。
//!
//! Manifest 与 Mapping **都走平台自身的解析器**：
//! - `prototype/mapping.yaml` → `modlattice_generation::MappingParser` → `PrototypeMapping`；
//! - `prototype/manifest.yaml` → `modlattice_prototype::ManifestParser` → `PrototypeManifest`，
//!   再过 `PrototypeLoader::load`（MLT-ARCH-008 §8.2 九阶段：内部执行 `ManifestValidator`
//!   的 §3.3 字段约束、§6.2/§6.4 技术栈、§8.7 依赖环、§10.2 能力词表，并逐入口核对资产存在）。
//!
//! 报告里的规则数、模板数、兼容结论均来自解析结果，不写死常量；形状不对、资产缺失
//! 或用了平台词表外的取值，阶段直接失败（B11 §3 收口「Manifest 只是装饰」的历史缺陷）。
//!
//! 声明文件 ↔ 渲染器清单 ↔ 磁盘真实文件 的一致性由本模块末尾的漂移测试守住。

use modlattice_generation::{MappingParser, PrototypeMapping};
use modlattice_kernel::Timestamp;
use modlattice_prototype::{
    ArchitectureType, CompatibilityResult, DiagnosticSeverity, ManifestParser, ManifestValidator,
    MaturityLevel, ModelCompatibility, PrototypeCategory, PrototypeContext, PrototypeLoader,
    PrototypeManifest, ScopeLevel, TechnologyProfile,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use super::core_host::CoreHost;
use super::phase3_registry::{self, RegistryOutcome};

type PhaseError = Box<dyn std::error::Error>;

const MAPPING_YAML: &str = include_str!("../../prototype/mapping.yaml");
const MANIFEST_YAML: &str = include_str!("../../prototype/manifest.yaml");
/// 前端钉版清单：Manifest 声明的技术版本必须与真实模板内容一致（漂移测试用）。
#[cfg(test)]
const PACKAGE_JSON_TEMPLATE: &str = include_str!("../../prototype/templates/package.json.j2");

/// 本项目在 Manifest §13 扩展命名空间下的键。
const TASKFLOW_NS: &str = "com.modlattice.taskflow";

/// 本 Prototype 声称覆盖、且生成链真实消费的模型层（MLT-08-02 §7.3）。
const REQUIRED_MODEL_LAYERS: &[&str] = &["domain", "software", "implementation"];

/// Prototype 资产根目录（门禁据此核对声明的资产是否真实存在）。
fn prototype_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("prototype")
}

/// 递归收集 `templates/` 下的全部 `.j2`（返回相对资产根的路径，已排序）。
///
/// fail-closed：目录读不出来直接返回错误，不降级为空清单（空清单会让「资产齐全」
/// 这类断言全部真空通过）。
fn template_files_on_disk() -> Result<Vec<String>, PhaseError> {
    template_files_under(&prototype_dir())
}

/// 任意资产根下的模板清单（Registry 包根与源码目录共用一套计数口径）。
fn template_files_under(root: &Path) -> Result<Vec<String>, PhaseError> {
    let templates = root.join("templates");
    let mut out = Vec::new();
    collect_j2(root, &templates, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect_j2(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), PhaseError> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("读取模板目录 {} 失败: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("读取 {} 目录项失败: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            collect_j2(root, &path, out)?;
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("j2") {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .map_err(|e| format!("模板路径 {} 不在资产根内: {e}", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        out.push(rel);
    }
    Ok(())
}

/// 去掉 YAML 标量的引号与空白。
#[cfg(test)]
fn scalar(raw: &str) -> String {
    raw.trim().trim_matches('"').trim_matches('\'').to_string()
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

/// 扩展字段取值必须落在给定平台词表内，否则阶段失败（fail-closed）。
fn require_vocabulary(
    label: &str,
    raw: Option<&str>,
    vocabulary: &[&str],
) -> Result<String, PhaseError> {
    let value = raw.ok_or_else(|| format!("扩展字段 {label} 缺失或非字符串"))?;
    if !vocabulary.contains(&value) {
        return Err(format!("{label}='{value}' 不在平台词表 {vocabulary:?}").into());
    }
    Ok(format!("{label}={value}"))
}

/// 平台兼容结论 → 报告口径文本（保持 GP-E10 既有取值不变）。
fn compatibility_label(result: CompatibilityResult) -> &'static str {
    match result {
        CompatibilityResult::Compatible => "COMPATIBLE",
        CompatibilityResult::CompatibleWithWarnings => "COMPATIBLE_WITH_WARNINGS",
        CompatibilityResult::Incompatible => "INCOMPATIBLE",
        // §7.5：UNKNOWN ≠ COMPATIBLE，不得美化成 COMPATIBLE。
        CompatibilityResult::Unknown => "UNKNOWN",
    }
}

/// 工具名 → `package.json` 依赖键（用于版本漂移门禁）。
///
/// `SQLite` 由后端 `Cargo.toml.j2` 的 rusqlite（bundled）承载，不在前端清单里，返回 None。
#[cfg(test)]
fn npm_dependency_key(name: &str) -> Option<&'static str> {
    match name {
        "TypeScript" => Some("typescript"),
        "Vite" => Some("vite"),
        "Vitest" => Some("vitest"),
        "Playwright" => Some("@playwright/test"),
        "React" => Some("react"),
        _ => None,
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase3Result {
    pub manifest: serde_json::Value,
    pub compatibility_report: serde_json::Value,
}

/// 源树解析与装载得到的事实（不含 Registry 链，供单元用例直接复用）。
pub struct PackageFacts {
    pub mapping: PrototypeMapping,
    pub manifest: PrototypeManifest,
    /// 源树上的装载结果：此处没有登记值可比对，阶段 3 只能自行计算摘要。
    pub source_context: PrototypeContext,
    pub warnings: Vec<String>,
    pub templates: Vec<String>,
    pub technology: TechnologyProfile,
    pub model_compatibility: ModelCompatibility,
    pub compatibility: CompatibilityResult,
    pub category: PrototypeCategory,
    pub vocabulary: Vec<String>,
}

/// 权威装载证据：Registry 版本记录 + 按该记录取包后的装载结果。
pub struct AuthorityEvidence {
    pub outcome: RegistryOutcome,
    pub context: PrototypeContext,
    /// 包入库后在包根下数到的模板数（与源树一致才说明入库没丢文件）。
    pub staged_template_count: usize,
}

/// 解析 Mapping / Manifest，并在源码资产根上走一遍平台装载器。
fn parse_facts() -> Result<PackageFacts, PhaseError> {
    // 1) Mapping：平台解析器读正式映射，解析失败即阶段失败。
    let mapping = MappingParser::parse_yaml(MAPPING_YAML)
        .map_err(|e| format!("prototype/mapping.yaml 未被平台解析器接受: {e}"))?;

    // 2) Manifest：必须被平台解析器接受，否则报告里的数字没有来源。
    let manifest = ManifestParser::parse_yaml(MANIFEST_YAML)
        .map_err(|e| format!("prototype/manifest.yaml 未被平台 ManifestParser 接受: {e}"))?;

    // 3) 平台装载器（MLT-ARCH-008 §8.2 九阶段）：Manifest 字段/路径/依赖环/§6.4 版本
    //    约束/§10.2 能力词表由 `ManifestValidator` 在此内部执行，资产入口存在性、分类
    //    映射与身份派生也在这一层完成——业务侧不再自建同构门禁（历史上此处是双轨）。
    //    注意这一遍只用于取得派生身份与包内容摘要；GP-E09 报告的装载证据取自
    //    Registry 记录解析出的包（见 `execute`），否则「装载」与「发布」是两轨。
    let asset_root = prototype_dir();
    let source_context = PrototypeLoader::load(manifest.clone(), &asset_root, None)
        .map_err(|e| format!("prototype 包未被平台 PrototypeLoader 装载: {e}"))?;
    let validation = ManifestValidator::validate(&manifest);
    let warnings = validation
        .diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Warning)
        .map(|d| format!("{}: {}", d.path, d.message))
        .collect::<Vec<_>>();

    // 4) 扩展命名空间取值必须是平台枚举认可的词（防止自造 architectureType）。
    let extension = manifest
        .extensions
        .get(TASKFLOW_NS)
        .ok_or_else(|| format!("Manifest 缺少扩展命名空间 {TASKFLOW_NS}"))?;
    let architecture_known: Vec<&str> = ArchitectureType::ALL.iter().map(|a| a.as_str()).collect();
    let maturity_known: Vec<&str> = MaturityLevel::ALL.iter().map(|m| m.as_str()).collect();
    let scope_known: Vec<&str> = ScopeLevel::ALL.iter().map(|s| s.as_str()).collect();
    let parsed_vocabulary = vec![
        require_vocabulary(
            "architectureType",
            extension
                .content
                .get("architectureType")
                .and_then(|v| v.as_str()),
            &architecture_known,
        )?,
        require_vocabulary(
            "maturityLevel",
            extension
                .content
                .get("maturityLevel")
                .and_then(|v| v.as_str()),
            &maturity_known,
        )?,
        require_vocabulary(
            "scope",
            extension.content.get("scope").and_then(|v| v.as_str()),
            &scope_known,
        )?,
    ];

    // 5) 兼容结论由声明的 modelLayers 真实计算，不写死 COMPATIBLE。
    let compatibility = manifest.check_compatibility(REQUIRED_MODEL_LAYERS);
    if !compatibility.allows_generation() {
        return Err(format!(
            "Prototype 与所需模型层 {REQUIRED_MODEL_LAYERS:?} 不兼容（{:?}），不进入生成阶段",
            compatibility
        )
        .into());
    }
    let category = manifest.prototype_category().ok_or_else(|| {
        format!(
            "category '{}' 无法映射到平台 PrototypeCategory",
            manifest.prototype.category
        )
    })?;

    // 6) 模板资产数取磁盘真实清单（与 mapping/渲染器交叉断言在测试中）。
    let templates = template_files_on_disk()?;
    let technology = manifest.to_technology_profile()?;
    let model_compatibility = manifest.to_model_compatibility()?;

    Ok(PackageFacts {
        mapping,
        manifest,
        source_context,
        warnings,
        templates,
        technology,
        model_compatibility,
        compatibility,
        category,
        vocabulary: parsed_vocabulary,
    })
}

/// 装载阶段 3 的原文（§8.6 的比对结论就落在这里）。
fn hash_stage(context: &PrototypeContext) -> String {
    context
        .steps
        .iter()
        .find(|step| step.stage == "Verify Package Hash")
        .map(|step| step.detail.clone())
        .unwrap_or_else(|| "MISSING：装载未产出阶段 3 摘要核对".to_string())
}

/// 组装 GP-E09 / GP-E10 两份报告。
///
/// `authority` 存在时，装载证据一律取自 **Registry 记录解析出的包**：资产根是
/// `package_ref` 指向的目录，阶段 3 是「比对通过」而不是「仅计算」，
/// `lifecycle_status` 是服务端权威状态而不是 Manifest 自述（MLT-08-02 §12.3）。
/// `None` 只用于单元用例检查源树事实，E2E 主链必须带权威（见 [`execute`]）。
fn build_reports(
    facts: &PackageFacts,
    authority: Option<&AuthorityEvidence>,
    project_id: &str,
) -> (serde_json::Value, serde_json::Value) {
    let manifest = &facts.manifest;
    let mapping = &facts.mapping;
    let technology = &facts.technology;
    let model_compatibility = &facts.model_compatibility;
    let authoritative = authority.map(|e| e.outcome.authoritative_status.as_str());
    let (context, loaded_from, template_count, registry) = match authority {
        Some(evidence) => (
            &evidence.context,
            format!("registry:{}", evidence.outcome.record.package_ref),
            evidence.staged_template_count,
            Some(
                evidence
                    .outcome
                    .facts(manifest, &evidence.context.package_hash, &hash_stage(&evidence.context)),
            ),
        ),
        None => (
            &facts.source_context,
            "prototype/manifest.yaml".to_string(),
            facts.templates.len(),
            None,
        ),
    };
    let loader_stages = context
        .steps
        .iter()
        .map(|s| format!("{} {}", s.stage, s.detail))
        .collect::<Vec<_>>();

    let mut manifest_report = serde_json::json!({
        "prototype_id": manifest.prototype.id,
        "version": manifest.prototype.version,
        "name": manifest.prototype.name,
        "category": manifest.prototype.category,
        "category_resolved": facts.category.as_str(),
        "manifest_version": manifest.manifest_version,
        // 报告口径的生命周期状态：权威成立后取服务端状态，而不是 Manifest 自述。
        "lifecycle_status": authoritative.unwrap_or(manifest.lifecycle.status.as_str()),
        "lifecycle_manifest_status": manifest.lifecycle.status,
        "lifecycle_resolved": manifest.lifecycle_status().map(|s| format!("{s:?}")),
        "technology": {
            "profile": manifest.technology.profile,
            "language": technology.language,
            "language_version": manifest.technology.language.version,
            "runtime": technology.runtime,
            "frameworks": manifest.technology.frameworks
                .iter()
                .map(|f| format!("{} {}", f.name, f.version))
                .collect::<Vec<_>>(),
            "build_tool": technology.build_tool,
        },
        "model_layers": model_compatibility.model_layers,
        "model_types": model_compatibility.model_types,
        "generation_entrypoint": manifest.generation.entrypoint,
        "generation_capabilities": manifest.generation.capabilities,
        "template_assets_count": template_count,
        "resolved_assets": context.resolved_assets,
        "extension_vocabulary": facts.vocabulary,
        "loaded_from": loaded_from,
        "loaded_by": "modlattice_prototype::PrototypeLoader",
        "loader_stages": loader_stages,
        "package_hash": context.package_hash,
        "entity_id": context.definition.prototype_id().to_text(),
        "validation_warnings": facts.warnings,
        "validated_by": "modlattice_prototype::ManifestValidator",
        "timestamp": Timestamp::now_utc().to_string(),
    });
    // BASE-04 §13 的 18 类基线不扩容：Registry 事实并进 GP-E09，而不是另造一类证据。
    if let Some(registry) = registry {
        manifest_report["registry"] = registry;
    }

    let compatibility_report = serde_json::json!({
        "prototype_id": manifest.prototype.id,
        "project_id": project_id,
        "required_model_layers": REQUIRED_MODEL_LAYERS,
        "dimensions": {
            "model_type": {
                "status": compatibility_label(facts.compatibility),
                "detail": format!("{:?}", manifest.compatibility.model_types),
            },
            "schema": {
                "status": "DECLARED",
                "detail": format!("{:?}", manifest.compatibility.schema_requirements
                    .iter()
                    .map(|s| s.schema_id.clone())
                    .collect::<Vec<_>>()),
            },
            "technology": {
                "status": "DECLARED",
                "detail": format!("{} / {}", manifest.technology.profile, technology.language),
            },
        },
        "overall": compatibility_label(facts.compatibility),
        "mapping_loaded": true,
        "mapping_id": mapping.mapping_id,
        "mapping_rules_count": mapping.rules.len(),
        "template_ref_count": mapping.template_refs.len(),
        "timestamp": Timestamp::now_utc().to_string(),
    });

    (manifest_report, compatibility_report)
}

/// Phase 3 主链（§十一 A7）：源树解析 → Registry 注册/验证/发布 → 按登记记录取包装载。
pub fn execute(
    host: &CoreHost,
    data_dir: &Path,
    project_id: &str,
    _execution_id: &str,
) -> Result<Phase3Result, PhaseError> {
    let facts = parse_facts()?;

    // Registry 链：包入库 → 注册 → 八层权威验证 → 发布 → 以库为准回读。
    let outcome = phase3_registry::register_and_publish(
        host,
        data_dir,
        &facts.manifest,
        &facts.source_context.definition,
        &facts.source_context.package_hash,
        &prototype_dir(),
    )?;

    // 取包装载：资产根由 `package_ref` 解析，摘要取 Registry 登记值（§8.6 走比对）。
    let context = PrototypeLoader::load(
        facts.manifest.clone(),
        &outcome.package_root,
        Some(&outcome.record.package_hash),
    )
    .map_err(|e| {
        format!(
            "按 Registry 记录 {}@{} 取包装载失败: {}",
            outcome.record.prototype_id,
            outcome.record.version.as_str(),
            e.message
        )
    })?;
    if context.asset_root != outcome.package_root {
        return Err(format!(
            "装载入口 {} 不是 Registry 解析出的包根 {}，Registry 未成为权威",
            context.asset_root.display(),
            outcome.package_root.display()
        )
        .into());
    }
    let staged = template_files_under(&outcome.package_root)?;
    if staged.len() != facts.templates.len() {
        return Err(format!(
            "包入库后模板数不一致：源树 {}，包内 {}（入库丢文件或源树漂移）",
            facts.templates.len(),
            staged.len()
        )
        .into());
    }

    let (manifest_report, compatibility_report) = build_reports(
        &facts,
        Some(&AuthorityEvidence {
            outcome,
            context,
            staged_template_count: staged.len(),
        }),
        project_id,
    );
    Ok(Phase3Result {
        manifest: manifest_report,
        compatibility_report,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::e2e::phase4_generation;
    use modlattice_prototype::{
        GenerationCapability, PrototypeCategory, PrototypeLifecycleStatus, TechnologyRole,
        VersionConstraint,
    };
    use std::collections::BTreeSet;

    #[test]
    fn phase3_loads_manifest() {
        let facts = parse_facts().unwrap();
        let (manifest_report, _) = build_reports(&facts, None, "test-project");
        assert_eq!(
            manifest_report["prototype_id"],
            "taskflow-react-rust-sqlite"
        );
    }

    #[test]
    fn phase3_compatibility_is_compatible() {
        let facts = parse_facts().unwrap();
        let (_, compatibility_report) = build_reports(&facts, None, "test-project");
        assert_eq!(compatibility_report["overall"], "COMPATIBLE");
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
        let prototype_dir = prototype_dir();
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

    /// Manifest 必须能被平台解析器读成 `PrototypeManifest` 并通过平台验证器。
    ///
    /// 这是本轮新增的核心门禁：过去 `manifest.yaml` 因带平台未知字段
    /// （`architectureType`）与词表外取值（`FULL_STACK_WEB`）而无法装载。
    #[test]
    fn manifest_yaml_is_accepted_and_validated_by_platform() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML)
            .expect("manifest.yaml 应符合 MLT-08-02 §3.1 标准形状");
        let report = ManifestValidator::validate(&manifest);
        let errors: Vec<String> = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .map(|d| format!("{}: {}", d.path, d.message))
            .collect();
        assert!(report.is_valid, "Manifest 平台验证失败: {errors:?}");

        // 身份/版本/分类/生命周期都要能被平台类型解析，而不只是「字符串非空」。
        assert_eq!(manifest.parsed_manifest_version().unwrap().as_str(), "1.0");
        assert_eq!(manifest.prototype_version().unwrap().as_str(), "1.0.0");
        assert_eq!(
            manifest.prototype_category(),
            Some(PrototypeCategory::Application),
            "full-stack-application 应映射到平台的 APPLICATION"
        );
        assert_eq!(
            manifest.lifecycle_status(),
            Some(PrototypeLifecycleStatus::Validated)
        );
        assert_eq!(
            manifest.publisher.id, "dev.modlattice.golden-project",
            "§4.6：显示名称不能替代发布者身份"
        );
    }

    /// §9.5：Manifest 声明的每个资产入口都必须能在 prototype 根下解析到真实路径。
    #[test]
    fn manifest_asset_entries_resolve_on_disk() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML).unwrap();
        let root = prototype_dir();
        let entries: Vec<(&str, &str)> = [
            ("assets.mappings", manifest.assets.mappings.as_deref()),
            ("assets.templates", manifest.assets.templates.as_deref()),
            ("assets.structures", manifest.assets.structures.as_deref()),
            (
                "generation.entrypoint",
                Some(manifest.generation.entrypoint.as_str()),
            ),
        ]
        .into_iter()
        .filter_map(|(label, value)| value.map(|v| (label, v)))
        .collect();
        assert!(entries.len() >= 4, "资产入口不得缺项，实际 {entries:?}");
        for (label, rel) in &entries {
            assert!(root.join(rel).exists(), "{label}='{rel}' 指向的资产不存在");
        }
        assert!(
            root.join(manifest.assets.templates.as_deref().unwrap_or(""))
                .is_dir(),
            "assets.templates 必须是目录"
        );
    }

    /// 磁盘上的 `.j2` 集合必须与 `templateRefs` **完全**相等（双向）。
    ///
    /// 单向检查会漏掉「新增了模板文件但没登记」这一类漂移：文件在磁盘上却不在
    /// 任何声明里，Manifest 的资产完整性声明（§9.4）随之失真。
    #[test]
    fn template_directory_matches_mapping_refs_both_directions() {
        let on_disk: BTreeSet<String> = template_files_on_disk().unwrap().into_iter().collect();
        let mapping = MappingParser::parse_yaml(MAPPING_YAML).unwrap();
        let declared: BTreeSet<String> = mapping.template_refs.values().cloned().collect();

        let unregistered: Vec<&String> = on_disk.difference(&declared).collect();
        assert!(
            unregistered.is_empty(),
            "templates/ 下存在未登记进 mapping.templateRefs 的模板: {unregistered:?}"
        );
        let missing_files: Vec<&String> = declared.difference(&on_disk).collect();
        assert!(
            missing_files.is_empty(),
            "mapping.templateRefs 登记的模板文件不在磁盘上: {missing_files:?}"
        );
        assert_eq!(
            on_disk.len(),
            phase4_generation::template_inventory().len(),
            "磁盘模板数与渲染器模板数必须一致"
        );
    }

    /// 扩展命名空间（§13）里的取值必须是平台枚举认可的词。
    #[test]
    fn manifest_extension_vocabulary_is_platform_defined() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML).unwrap();
        let ext = manifest
            .extensions
            .get(TASKFLOW_NS)
            .unwrap_or_else(|| panic!("缺少扩展命名空间 {TASKFLOW_NS}"));
        let arch = ext.content["architectureType"].as_str().unwrap();
        let maturity = ext.content["maturityLevel"].as_str().unwrap();
        let scope = ext.content["scope"].as_str().unwrap();
        assert!(
            ArchitectureType::parse(arch).is_some(),
            "architectureType '{arch}' 不在平台 8 类词表内"
        );
        assert!(
            MaturityLevel::parse(maturity).is_some(),
            "maturityLevel '{maturity}' 不在平台 4 级词表内"
        );
        assert!(
            ScopeLevel::parse(scope).is_some(),
            "scope '{scope}' 不在平台 5 类词表内"
        );
        assert_eq!(
            ext.content["assetIntegrity"]["templateCount"].as_u64(),
            Some(phase4_generation::template_inventory().len() as u64),
            "§9.4 资产完整性声明的模板数与渲染器不一致"
        );
    }

    /// §10.2：生成能力声明只能用规范词表，且不得宣称未验证的增量能力。
    ///
    /// 词表本身不再在本文件重抄一份（旧双轨）：权威定义已收回平台
    /// `GenerationCapability`，装载时由 `PrototypeLoader` 阶段 5 真实拦住词外取值。
    #[test]
    fn manifest_generation_capabilities_use_spec_vocabulary() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML).unwrap();
        for capability in &manifest.generation.capabilities {
            assert!(
                GenerationCapability::parse(capability).is_some(),
                "generation.capabilities 含规范外取值 '{capability}'"
            );
        }
        // 增量能力尚未接进本 Prototype 的正式生成入口，声明出来即为夸大。
        assert!(
            !manifest
                .generation
                .capabilities
                .contains(&"incremental-generation".to_string()),
            "未接线的增量能力不得在 Manifest 中声明"
        );
    }

    /// Manifest 声明的技术版本必须与 `package.json.j2` 的钉定依赖一致。
    ///
    /// 历史缺陷：Manifest 写 Vitest 2.x，模板实际钉 3.2.7，声明与产物双轨。
    /// 技术清单现已从 §13 扩展收回标准 `technology.toolchain`（§6.2/§6.3），
    /// 因此本门禁直接读平台类型，不再读扩展 JSON。
    #[test]
    fn manifest_toolchain_versions_match_template() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML).unwrap();
        let toolchain = &manifest.technology.toolchain;
        assert!(
            !toolchain.is_empty(),
            "technology.toolchain 必须给出完整技术清单"
        );
        // 双轨已删：扩展命名空间不得再保留一份技术清单。
        let ext = manifest.extensions.get(TASKFLOW_NS).unwrap();
        assert!(
            ext.content.get("toolchain").is_none(),
            "§13 扩展不得重复声明技术清单（已与标准字段双轨）"
        );

        // §6.2：每项的 role 必须落在平台八类词表内，且关键类目都要被覆盖。
        let roles: BTreeSet<&'static str> = toolchain
            .iter()
            .map(|item| {
                TechnologyRole::parse(item.role.as_deref().unwrap_or_default())
                    .unwrap_or_else(|| panic!("{} 的 role 不在 §6.2 词表内", item.name))
                    .as_str()
            })
            .collect();
        for expected in [
            "language",
            "runtime",
            "build-tool",
            "package-manager",
            "database",
        ] {
            assert!(roles.contains(expected), "§6.2 分类覆盖缺失: {expected}");
        }

        let mut checked = 0usize;
        for item in toolchain {
            let Some(key) = npm_dependency_key(&item.name) else {
                continue;
            };
            // §6.4：约定期依赖必须是可解析约束，npm 钉版则要求精确形态。
            let constraint = VersionConstraint::parse(&item.version)
                .unwrap_or_else(|e| panic!("{} 的版本约束不合法: {}", item.name, e.message));
            assert!(
                matches!(constraint, VersionConstraint::Exact(_)),
                "{} 作为钉定依赖应使用精确版本，实际 '{}'",
                item.name,
                item.version
            );
            assert!(
                PACKAGE_JSON_TEMPLATE.contains(&format!("\"{key}\": \"{}\"", item.version)),
                "Manifest 声明 {} {}，但 templates/package.json.j2 未钉该版本",
                item.name,
                item.version
            );
            checked += 1;
        }
        // 标准 technology.frameworks 里的 React 版本同样要能在模板中找到。
        for framework in &manifest.technology.frameworks {
            if let Some(key) = npm_dependency_key(&framework.name) {
                assert!(
                    PACKAGE_JSON_TEMPLATE
                        .contains(&format!("\"{key}\": \"{}\"", framework.version)),
                    "technology.frameworks 声明 {} {}，模板未钉该版本",
                    framework.name,
                    framework.version
                );
                checked += 1;
            }
        }
        assert!(checked >= 5, "版本比对没有真实覆盖足够条目: {checked}");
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

    /// 负例注入：把资产入口改成路径穿越后，平台验证器必须判失败（§9.3）。
    ///
    /// 先断言替换**确实生效**，避免字符串没匹配上导致本用例空转。
    #[test]
    fn tampered_asset_path_fails_platform_validation() {
        let tampered = MANIFEST_YAML.replace(
            "  templates: \"templates\"",
            "  templates: \"../../../etc\"",
        );
        assert_ne!(
            tampered,
            MANIFEST_YAML.to_string(),
            "注入未生效：manifest.yaml 的 templates 入口写法变了"
        );
        let manifest = ManifestParser::parse_yaml(&tampered).unwrap();
        let report = ManifestValidator::validate(&manifest);
        assert!(!report.is_valid, "路径穿越必须被 ManifestValidator 拒绝");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.message.contains("path traversal")),
            "应报出路径穿越诊断"
        );
    }

    /// 平台装载器（MLT-ARCH-008 §8.2）必须能真实装载本 Prototype 包，并把人类
    /// 可读 ID 确定性派生成实体 UUID（F1「人类可读 prototype id 无法装载」闭口证明）。
    #[test]
    fn prototype_package_loads_through_platform_nine_stages() {
        let manifest = ManifestParser::parse_yaml(MANIFEST_YAML).unwrap();
        let root = prototype_dir();
        let first = PrototypeLoader::load(manifest.clone(), &root, None)
            .expect("本 Prototype 包应能被平台装载");
        assert_eq!(
            first.steps.iter().map(|s| s.step).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(first.resolved_assets.len(), 3, "三个资产入口都应命中磁盘");

        let again = PrototypeLoader::load(manifest, &root, None).unwrap();
        assert_eq!(
            again.package_hash, first.package_hash,
            "同一包必须得到同一摘要"
        );
        assert_eq!(
            again.definition.prototype_id().to_text(),
            first.definition.prototype_id().to_text(),
            "§4.1 稳定身份：同一文本 ID 派生同一 UUID"
        );

        // 阶段报告里必须带上装载证据，而不是只写“已验证”。
        let facts = parse_facts().unwrap();
        let (manifest_report, _) = build_reports(&facts, None, "test-project");
        assert_eq!(
            manifest_report["loader_stages"].as_array().unwrap().len(),
            9
        );
        assert_eq!(manifest_report["package_hash"].as_str().unwrap().len(), 64);
        // 源树那一遍没有登记值，阶段 3 只能是「仅计算」；比对通过必须由 Registry
        // 链证明（见 tests/prototype_registry.rs），这里断言未带权威证据以免伪装。
        assert!(manifest_report["registry"].is_null());
        assert!(hash_stage(&facts.source_context).contains("无登记值"));
    }

    /// 负例注入：声明一个平台词表外的生成能力，装载必须失败（守门已进平台）。
    #[test]
    fn off_vocabulary_capability_breaks_platform_load() {
        let tampered = MANIFEST_YAML.replace(
            "    - \"project-generation\"",
            "    - \"project-generation\"\n    - \"ai-code-autofix\"",
        );
        assert_ne!(tampered, MANIFEST_YAML.to_string(), "注入未生效");
        let manifest = ManifestParser::parse_yaml(&tampered).unwrap();
        let err = PrototypeLoader::load(manifest, &prototype_dir(), None)
            .expect_err("§10.2 词外能力必须让装载失败");
        assert!(
            err.message.contains("§10.2"),
            "应引用 §10.2: {}",
            err.message
        );
    }

    /// 负例注入：§6.4 不接受通配版本写法（历史上被无条件包成 Exact 伪装精确）。
    #[test]
    fn free_text_version_constraint_breaks_platform_load() {
        let tampered = MANIFEST_YAML.replace("      version: \">=3.0\"", "      version: \"3.x\"");
        assert_ne!(tampered, MANIFEST_YAML.to_string(), "注入未生效");
        let manifest = ManifestParser::parse_yaml(&tampered).unwrap();
        let err = PrototypeLoader::load(manifest, &prototype_dir(), None)
            .expect_err("通配版本约束必须让装载失败");
        assert!(err.message.contains("§6.4"), "应引用 §6.4: {}", err.message);
    }
}
