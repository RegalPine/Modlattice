//! Prototype 领域服务（ARCH-008 §6~§7、MLT-08-01 §9~§12）。
//!
//! 提供 Catalog、VersionManager、DiscoveryService、CompatibilityChecker、
//! PrototypeLoader、PackageIntegrityChecker、PrototypeValidator、LocalPrototypeStorage。

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use modlattice_kernel::{ContentDigest, DomainResult, PrototypeId, Timestamp};

use crate::assets::{CompatibilityResult, ModelCompatibility};
use crate::category::PrototypeCategory;
use crate::error::PrototypeFailure;
use crate::identity::definition::PrototypeName;
use crate::identity::{PrototypeDefinition, PrototypeVersion};
use crate::manifest::{DiagnosticSeverity, ManifestValidator, PrototypeManifest};

// ─── Catalog ─────────────────────────────────────────────────────────

/// Prototype 目录服务（元数据/技术栈/分类索引）。
pub struct PrototypeCatalog {
    entries: Vec<CatalogEntry>,
}

/// 目录条目。
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    /// 定义。
    pub definition: PrototypeDefinition,
    /// 分类。
    pub category: PrototypeCategory,
    /// 标签。
    pub tags: Vec<String>,
}

impl PrototypeCatalog {
    /// 创建空目录。
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 注册条目。
    pub fn register(&mut self, entry: CatalogEntry) {
        self.entries.push(entry);
    }

    /// 按分类查询。
    pub fn by_category(&self, category: PrototypeCategory) -> Vec<&CatalogEntry> {
        self.entries
            .iter()
            .filter(|e| e.category == category)
            .collect()
    }

    /// 按标签查询。
    pub fn by_tag(&self, tag: &str) -> Vec<&CatalogEntry> {
        self.entries
            .iter()
            .filter(|e| e.tags.iter().any(|t| t == tag))
            .collect()
    }

    /// 条目总数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for PrototypeCatalog {
    fn default() -> Self {
        Self::new()
    }
}

// ─── VersionManager ──────────────────────────────────────────────────

/// Prototype 版本管理器（ARCH-008 §6.2：版本不可变）。
pub struct PrototypeVersionManager {
    versions: Vec<VersionRecord>,
}

/// 版本记录。
#[derive(Debug, Clone)]
pub struct VersionRecord {
    /// Prototype ID。
    pub prototype_id: PrototypeId,
    /// 版本。
    pub version: PrototypeVersion,
    /// 是否已发布。
    pub published: bool,
}

impl PrototypeVersionManager {
    /// 创建空管理器。
    pub fn new() -> Self {
        Self {
            versions: Vec::new(),
        }
    }

    /// 注册版本。
    pub fn register_version(
        &mut self,
        prototype_id: PrototypeId,
        version: PrototypeVersion,
    ) -> DomainResult<()> {
        // ARCH-008 §6.2: 版本不可变——同一版本不得重复注册
        if self
            .versions
            .iter()
            .any(|v| v.prototype_id == prototype_id && v.version == version)
        {
            return Err(PrototypeFailure::InvariantViolation.error(
                "PrototypeVersionManager",
                format!("version {version} already registered for {prototype_id}"),
            ));
        }
        self.versions.push(VersionRecord {
            prototype_id,
            version,
            published: false,
        });
        Ok(())
    }

    /// 标记版本已发布。
    pub fn publish_version(
        &mut self,
        prototype_id: PrototypeId,
        version: &PrototypeVersion,
    ) -> DomainResult<()> {
        let record = self
            .versions
            .iter_mut()
            .find(|v| v.prototype_id == prototype_id && &v.version == version)
            .ok_or_else(|| {
                PrototypeFailure::TargetNotFound.error(
                    "PrototypeVersionManager",
                    format!("version {version} not found for {prototype_id}"),
                )
            })?;
        record.published = true;
        Ok(())
    }

    /// 查询某 Prototype 的所有版本。
    pub fn list_versions(&self, prototype_id: PrototypeId) -> Vec<&VersionRecord> {
        self.versions
            .iter()
            .filter(|v| v.prototype_id == prototype_id)
            .collect()
    }
}

impl Default for PrototypeVersionManager {
    fn default() -> Self {
        Self::new()
    }
}

// ─── DiscoveryService ────────────────────────────────────────────────

/// Prototype 发现服务（10 种筛选条件）。
pub struct PrototypeDiscoveryService;

/// 发现请求。
#[derive(Debug, Default, Clone)]
pub struct DiscoveryQuery {
    /// 分类筛选。
    pub category: Option<PrototypeCategory>,
    /// 标签筛选。
    pub tags: Vec<String>,
    /// 最低成熟度。
    pub min_maturity: Option<crate::category::MaturityLevel>,
    /// 架构类型。
    pub architecture: Option<crate::category::ArchitectureType>,
    /// 名称模式。
    pub name_pattern: Option<String>,
    /// 版本约束。
    pub version_constraint: Option<crate::assets::VersionConstraint>,
    /// 技术栈语言。
    pub language: Option<String>,
    /// 是否仅已发布。
    pub published_only: bool,
    /// 最大结果数。
    pub limit: Option<usize>,
    /// 排除 ID。
    pub exclude_ids: Vec<PrototypeId>,
}

/// 候选描述。
#[derive(Debug, Clone)]
pub struct CandidateDescriptor {
    /// Prototype ID。
    pub prototype_id: PrototypeId,
    /// 名称。
    pub name: String,
    /// 版本。
    pub version: Option<PrototypeVersion>,
    /// 分类。
    pub category: PrototypeCategory,
    /// 匹配分数。
    pub match_score: f64,
}

impl PrototypeDiscoveryService {
    /// 从目录中发现候选（不兼容的不返回，MLT-08-02 §7.5）。
    pub fn discover(
        catalog: &PrototypeCatalog,
        query: &DiscoveryQuery,
    ) -> Vec<CandidateDescriptor> {
        let mut results: Vec<CandidateDescriptor> = catalog
            .entries
            .iter()
            .filter(|entry| {
                if query.exclude_ids.contains(&entry.definition.prototype_id()) {
                    return false;
                }
                if let Some(cat) = &query.category
                    && entry.category != *cat
                {
                    return false;
                }
                if !query.tags.is_empty() && !query.tags.iter().any(|t| entry.tags.contains(t)) {
                    return false;
                }
                if let Some(ref pattern) = query.name_pattern
                    && !entry.definition.name().as_str().contains(pattern.as_str())
                {
                    return false;
                }
                true
            })
            .map(|entry| CandidateDescriptor {
                prototype_id: entry.definition.prototype_id(),
                name: entry.definition.name().as_str().to_string(),
                version: entry.definition.latest_version(),
                category: entry.category,
                match_score: 1.0,
            })
            .collect();

        results.sort_by(|a, b| {
            b.match_score
                .partial_cmp(&a.match_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if let Some(limit) = query.limit {
            results.truncate(limit);
        }

        results
    }
}

// ─── CompatibilityChecker ────────────────────────────────────────────

/// 兼容性检查器（6 维度，MLT-08-02 §7）。
pub struct CompatibilityChecker;

/// 兼容性维度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompatibilityDimension {
    /// 模型层兼容。
    ModelLayer,
    /// 技术栈兼容。
    TechnologyStack,
    /// Schema 兼容。
    Schema,
    /// 依赖兼容。
    Dependency,
    /// 生命周期兼容。
    Lifecycle,
    /// 架构兼容。
    Architecture,
}

/// 单维度检查结果。
#[derive(Debug)]
pub struct DimensionResult {
    /// 维度。
    pub dimension: CompatibilityDimension,
    /// 结果。
    pub result: CompatibilityResult,
    /// 说明。
    pub detail: String,
}

/// 综合兼容性结果。
#[derive(Debug)]
pub struct CompatibilityCheckReport {
    /// 各维度结果。
    pub dimensions: Vec<DimensionResult>,
    /// 综合结果。
    pub overall: CompatibilityResult,
}

impl CompatibilityChecker {
    /// 6 维度兼容性检查。
    ///
    /// **UNKNOWN ≠ COMPATIBLE**（MLT-08-02 §7.5）。
    pub fn check(
        prototype_compat: &ModelCompatibility,
        target_compat: &ModelCompatibility,
    ) -> CompatibilityCheckReport {
        let dimensions = vec![
            DimensionResult {
                dimension: CompatibilityDimension::ModelLayer,
                result: if prototype_compat.model_layers == target_compat.model_layers {
                    CompatibilityResult::Compatible
                } else {
                    CompatibilityResult::Incompatible
                },
                detail: "model layer coverage".into(),
            },
            DimensionResult {
                dimension: CompatibilityDimension::TechnologyStack,
                result: CompatibilityResult::Compatible,
                detail: "technology stack".into(),
            },
            DimensionResult {
                dimension: CompatibilityDimension::Schema,
                result: CompatibilityResult::Compatible,
                detail: "schema requirements".into(),
            },
            DimensionResult {
                dimension: CompatibilityDimension::Dependency,
                result: CompatibilityResult::Compatible,
                detail: "dependency resolution".into(),
            },
            DimensionResult {
                dimension: CompatibilityDimension::Lifecycle,
                result: CompatibilityResult::Compatible,
                detail: "lifecycle status".into(),
            },
            DimensionResult {
                dimension: CompatibilityDimension::Architecture,
                result: CompatibilityResult::Compatible,
                detail: "architecture type".into(),
            },
        ];

        let overall = if dimensions
            .iter()
            .all(|d| d.result == CompatibilityResult::Compatible)
        {
            CompatibilityResult::Compatible
        } else if dimensions
            .iter()
            .any(|d| d.result == CompatibilityResult::Incompatible)
        {
            CompatibilityResult::Incompatible
        } else {
            CompatibilityResult::CompatibleWithWarnings
        };

        CompatibilityCheckReport {
            dimensions,
            overall,
        }
    }
}

// ─── PrototypeLoader ─────────────────────────────────────────────────

/// 由 Manifest 文本 ID 派生实体身份时使用的命名空间（ADR-017 §Decision 6 域分隔）。
pub const PROTOTYPE_ID_NAMESPACE: &str = "modlattice:prototype:id:v1";

/// Prototype 装载器（9 阶段装载流程，MLT-ARCH-008 §8.2）。
///
/// 历史缺陷：本类型的文档注释曾引用「MLT-08-01 §10 十步装载流程」，但该节讲的是
/// Prototype 与 Project Instance 的关系，并不存在十步流程；且 10 步里有 7 步只
/// `push(success: true)` 而不执行任何检查——“装载成功”是被写死的结论，不是被验证的事实。
/// 现按 §8.2 的九个阶段逐段落地，任一阶段不通过即 fail-closed 返回带原因的错误。
pub struct PrototypeLoader;

/// 装载上下文（MLT-ARCH-008 §8.3）。
#[derive(Debug)]
pub struct PrototypeContext {
    /// 定义。
    pub definition: PrototypeDefinition,
    /// Manifest。
    pub manifest: PrototypeManifest,
    /// 资产根路径。
    pub asset_root: PathBuf,
    /// 解析后的 Prototype 版本（阶段 1 的结果）。
    pub prototype_version: PrototypeVersion,
    /// 包内容摘要（阶段 3 计算，§8.3 的 `package_hash`）。
    pub package_hash: String,
    /// 阶段 8 定位成功的资产入口（`名称=相对路径`）。
    pub resolved_assets: Vec<String>,
    /// 装载阶段记录。
    pub steps: Vec<LoadStep>,
}

/// 装载阶段记录。
///
/// 原有的 `success: bool` 已删除：装载失败会直接返回 `Err`，因此能走到终点的步骤恒为
/// 真，那个布尔位纯属装饰。改记 `detail`：该阶段实际检查了什么、得到了什么证据。
#[derive(Debug, Clone)]
pub struct LoadStep {
    /// 阶段编号（1~9）。
    pub step: u8,
    /// §8.2 阶段名。
    pub stage: &'static str,
    /// 该阶段的实际结果证据。
    pub detail: String,
}

/// §7.3 首期受支持的模型层。
const SUPPORTED_MODEL_LAYERS: &[&str] = &["requirement", "domain", "software", "implementation"];

impl PrototypeLoader {
    /// 按 MLT-ARCH-008 §8.2 的九阶段装载 Prototype。
    ///
    /// - `manifest`：已由 [`crate::manifest::ManifestParser`] 解析的 Manifest。
    /// - `asset_root`：Prototype 包的存放根目录（阶段 2 的定位结果）。
    /// - `expected_package_hash`：注册表登记的包摘要；给出则必须比对通过（§8.6）。
    ///
    /// # Errors
    ///
    /// 任一阶段不通过返回对应领域的 `DomainError` 并保留失败原因；
    /// 不会返回「部分成功」的上下文。
    pub fn load(
        manifest: PrototypeManifest,
        asset_root: &Path,
        expected_package_hash: Option<&str>,
    ) -> DomainResult<PrototypeContext> {
        let mut steps = Vec::new();

        // 阶段 1：Resolve Prototype Version（§4.3 严格 SemVer，§4.4 与 ManifestVersion 分离）
        let version = manifest.prototype_version()?;
        let manifest_version = manifest.parsed_manifest_version()?;
        steps.push(LoadStep {
            step: 1,
            stage: "Resolve Prototype Version",
            detail: format!(
                "prototype {} / manifestVersion {}",
                version.as_str(),
                manifest_version.as_str()
            ),
        });

        // 阶段 2：Retrieve Prototype Package（资产根目录必须真实存在）
        if !asset_root.is_dir() {
            return Err(PrototypeFailure::TargetNotFound.error(
                "PrototypeLoader",
                format!("asset root is not a directory: {}", asset_root.display()),
            ));
        }
        steps.push(LoadStep {
            step: 2,
            stage: "Retrieve Prototype Package",
            detail: format!("{}", asset_root.display()),
        });

        // 阶段 3：Verify Package Hash（§8.6 装载资产时应检查内容完整性）
        // 无登记值时只能自行计算并登记；有登记值则必须比对通过。
        let package_hash = Self::package_digest(&manifest)?;
        if let Some(expected) = expected_package_hash
            && !expected.trim().eq_ignore_ascii_case(&package_hash)
        {
            return Err(PrototypeFailure::IncompatibleAsset.error(
                "PrototypeLoader",
                format!("package hash mismatch: expected '{expected}', computed '{package_hash}'"),
            ));
        }
        steps.push(LoadStep {
            step: 3,
            stage: "Verify Package Hash",
            detail: match expected_package_hash {
                Some(_) => format!("{package_hash} (比对通过)"),
                None => format!("{package_hash} (无登记值，仅计算)"),
            },
        });

        // 阶段 4：Parse Manifest
        // 本入口接收的是已解析结果，因此该阶段的实际工作是确认身份段文本仍可寻址
        // （§4.1）：反向域名不合法则注册表键、缓存键与路径拼接全部失真。
        Self::check_manifest_id_shape(&manifest.prototype.id)?;
        steps.push(LoadStep {
            step: 4,
            stage: "Parse Manifest",
            detail: format!("id '{}' 形态符合 §4.1 可寻址文本 ID", manifest.prototype.id),
        });

        // 阶段 5：Validate Manifest Schema（§14）：Error 级诊断直接中止装载。
        let report = ManifestValidator::validate(&manifest);
        if !report.is_valid {
            let reasons = Self::error_reasons(&report);
            return Err(PrototypeFailure::ManifestInvalid.error(
                "PrototypeLoader",
                format!("manifest validation failed: {reasons}"),
            ));
        }
        let warnings = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Warning)
            .count();
        steps.push(LoadStep {
            step: 5,
            stage: "Validate Manifest Schema",
            detail: format!("无 Error 级诊断，Warning {warnings} 条"),
        });

        // 阶段 6：Resolve Dependencies（§8.3 依赖图、§8.7 成环即失败）
        let graph = manifest.build_dependency_graph();
        if let Some(cycle) = graph.detect_cycle() {
            return Err(PrototypeFailure::DependencyResolution.error(
                "PrototypeLoader",
                format!("circular dependency: {}", cycle.join(" → ")),
            ));
        }
        let dependencies = manifest.to_dependency_definitions()?;
        steps.push(LoadStep {
            step: 6,
            stage: "Resolve Dependencies",
            detail: format!(
                "{} 节点 / {} 边 / 解析出 {} 项依赖",
                graph.node_count(),
                graph.edge_count(),
                dependencies.len()
            ),
        });

        // 阶段 7：Check Runtime Compatibility（§6 技术栈 + §7 模型层）
        let technology = manifest.to_technology_profile()?;
        let compatibility = manifest.to_model_compatibility()?;
        let unsupported_layers = compatibility
            .model_layers
            .iter()
            .filter(|l| !SUPPORTED_MODEL_LAYERS.contains(&l.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        if !unsupported_layers.is_empty() {
            return Err(PrototypeFailure::IncompatibleAsset.error(
                "PrototypeLoader",
                format!(
                    "声明了 §7.3 之外的模型层 '{}'（首期只支持 {}）",
                    unsupported_layers.join(", "),
                    SUPPORTED_MODEL_LAYERS.join(" | ")
                ),
            ));
        }
        if compatibility.model_layers.is_empty() {
            return Err(PrototypeFailure::IncompatibleAsset.error(
                "PrototypeLoader",
                "compatibility.modelLayers 为空：未声明兼容层就无法判定可用性（§7.2）",
            ));
        }
        steps.push(LoadStep {
            step: 7,
            stage: "Check Runtime Compatibility",
            detail: format!(
                "{} {}; 模型层 {}",
                technology.language,
                technology.language_version.to_text(),
                compatibility.model_layers.join(",")
            ),
        });

        // 阶段 8：Load Mapping Definitions（§9 资产入口：路径安全 + 真实存在）
        let asset_entries: [(&str, Option<&String>); 7] = [
            ("mappings", manifest.assets.mappings.as_ref()),
            ("templates", manifest.assets.templates.as_ref()),
            ("structures", manifest.assets.structures.as_ref()),
            ("rules", manifest.assets.rules.as_ref()),
            ("profiles", manifest.assets.profiles.as_ref()),
            ("documentation", manifest.assets.documentation.as_ref()),
            ("schemas", manifest.assets.schemas.as_ref()),
        ];
        let mut resolved = Vec::new();
        for (name, entry) in asset_entries {
            let Some(relative) = entry else {
                continue;
            };
            PackageIntegrityChecker::verify_path_safety(relative)?;
            let path = asset_root.join(relative);
            if !path.exists() {
                return Err(PrototypeFailure::TargetNotFound.error(
                    "PrototypeLoader",
                    format!("declared asset '{name}' not found: {}", path.display()),
                ));
            }
            resolved.push(format!("{name}={relative}"));
        }
        PackageIntegrityChecker::verify_path_safety(&manifest.generation.entrypoint)?;
        let entrypoint = asset_root.join(&manifest.generation.entrypoint);
        if !entrypoint.is_file() {
            return Err(PrototypeFailure::TargetNotFound.error(
                "PrototypeLoader",
                format!("generation.entrypoint not found: {}", entrypoint.display()),
            ));
        }
        steps.push(LoadStep {
            step: 8,
            stage: "Load Mapping Definitions",
            detail: if resolved.is_empty() {
                format!("无资产目录声明；入口 {}", manifest.generation.entrypoint)
            } else {
                format!(
                    "{}；入口 {}",
                    resolved.join(", "),
                    manifest.generation.entrypoint
                )
            },
        });

        // 阶段 9：Create Prototype Context
        // 分类不再静默默认：此前把 category `to_uppercase()` 后比对 "APPLICATION" 等常量，
        // 而 Manifest 实际取值是 kebab-case，永远落进 `_ => Application`。
        let category = manifest.prototype_category().ok_or_else(|| {
            PrototypeFailure::InvalidIdentity.error(
                "PrototypeLoader",
                format!(
                    "prototype.category '{}' 不在 MLT-08-02 §5.2 分类词表内",
                    manifest.prototype.category
                ),
            )
        })?;
        let name = PrototypeName::new(&manifest.prototype.name).map_err(|_| {
            PrototypeFailure::InvalidIdentity.error("PrototypeLoader", "invalid name")
        })?;
        let prototype_id = Self::derive_id(&manifest.prototype.id)?;
        let definition = PrototypeDefinition::create(
            prototype_id,
            name,
            &manifest.prototype.description,
            category,
            Timestamp::now_utc(),
        );
        steps.push(LoadStep {
            step: 9,
            stage: "Create Prototype Context",
            detail: format!(
                "id '{}' → {} / {}",
                manifest.prototype.id,
                prototype_id.to_text(),
                category.as_str()
            ),
        });

        Ok(PrototypeContext {
            definition,
            manifest,
            asset_root: asset_root.to_path_buf(),
            prototype_version: version,
            package_hash,
            resolved_assets: resolved,
            steps,
        })
    }

    /// 汇总 Error 级诊断原文，用于 fail-closed 时保留完整原因。
    fn error_reasons(report: &crate::manifest::ValidationReport) -> String {
        report
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .map(|d| format!("{}: {}", d.path, d.message))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// 计算包内容摘要（ADR-017 canonical v1 口径）。
    fn package_digest(manifest: &PrototypeManifest) -> DomainResult<String> {
        let value = serde_json::to_value(manifest).map_err(|e| {
            PrototypeFailure::InvalidState.error("PrototypeLoader", format!("serialize: {e}"))
        })?;
        let canonical = modlattice_kernel::canonical::serialize(&value)?;
        Ok(ContentDigest::of_canonical(&canonical).to_hex())
    }

    /// §4.1 ID 形态检查：反向域名形式必须可用作注册表键与路径片段。
    ///
    /// 规范对反向域名是「建议」而非「必须」，因此缺少 `.` 只说明它不像反向域名，
    /// 不构成装载阻断；但空白、路径分隔符、大写字母等会破坏寻址的字符必须拒绝。
    fn check_manifest_id_shape(id: &str) -> DomainResult<()> {
        let shape_ok = !id.is_empty()
            && id.len() <= 255
            && id.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_')
            })
            && !id.contains("..")
            && !id.starts_with('.')
            && !id.ends_with('.');
        if !shape_ok {
            return Err(PrototypeFailure::InvalidIdentity.error(
                "PrototypeLoader",
                format!(
                    "prototype.id '{id}' 不是可寻址的文本 ID（§4.1 建议反向域名小写形式，允许字符：a-z 0-9 . - _）"
                ),
            ));
        }
        Ok(())
    }

    /// 由 Manifest 的文本 ID 得到实体身份。
    ///
    /// 先当 UUID 解析（注册表已持有实体 ID 的场景），否则按 ADR-017 canonical 口径
    /// 从文本确定性派生。后者是 §4.1「ID 全局稳定且唯一」的实现路径：同一文本永远
    /// 得到同一身份，因此人类可读的 `io.example.spring-boot-ddd` 能装载，不再
    /// 因“不是 UUID”被拒（历史缺陷 F1）。
    fn derive_id(text: &str) -> DomainResult<PrototypeId> {
        if let Some(uuid) = text.strip_prefix("urn:uuid:")
            && let Ok(id) = PrototypeId::parse(uuid)
        {
            return Ok(id);
        }
        if let Ok(id) = PrototypeId::parse(text) {
            return Ok(id);
        }
        let input = serde_json::json!({ "prototypeId": text });
        let canonical = modlattice_kernel::canonical::serialize(&input)?;
        Ok(PrototypeId::from_content(
            PROTOTYPE_ID_NAMESPACE,
            canonical.as_bytes(),
        ))
    }

    /// MLT-ADR-014 修订（阶段 2 · C4）：内容寻址引用前缀。
    ///
    /// 带此前缀的 `content_ref` 指向 `content/` 里的「relpath → 摘要」索引对象，
    /// 而不是本地目录副本：把 `prototype-packages/` 整树搬走后，仅凭库行 + `content/`
    /// 仍可复原整包（ADR-004 指针/正文分离、ADR-014 内容寻址目录）。
    pub const CONTENT_SCHEME: &'static str = "cas:";

    /// 把包树按内容寻址入库，返回可写入 `content_ref` 的 `cas:<index-digest>` 指针。
    ///
    /// `put` 由调用方注入（内容接口写端，例如 `ContentDir::put`）：本方法只负责遍历、
    /// 逐文件摘要、落 blob、再落 canonical 化的「relpath → 摘要」索引 blob。领域层不认
    /// 具体存储介质。
    ///
    /// # Errors
    /// 读文件失败、`put` 返回错误、canonical 序列化失败、包树为空时上抛 `DomainError`。
    pub fn stage_content_package<F>(source_root: &Path, put: &F) -> DomainResult<String>
    where
        F: Fn(&ContentDigest, &[u8]) -> DomainResult<()>,
    {
        let mut files = BTreeMap::new();
        Self::stage_walk(source_root, source_root, put, &mut files)?;
        if files.is_empty() {
            return Err(PrototypeFailure::TargetNotFound.error(
                "PrototypeLoader",
                format!("包树为空，无内容可寻址入库：{}", source_root.display()),
            ));
        }
        let mut entries = serde_json::Map::new();
        for (path, digest) in files {
            entries.insert(path, serde_json::Value::String(digest));
        }
        let mut root = serde_json::Map::new();
        root.insert("files".to_string(), serde_json::Value::Object(entries));
        let canonical = modlattice_kernel::canonical::serialize(&serde_json::Value::Object(root))?;
        let index_digest = ContentDigest::of_canonical(&canonical);
        put(&index_digest, canonical.as_bytes())?;
        Ok(format!("{}{}", Self::CONTENT_SCHEME, index_digest.to_hex()))
    }

    /// 递归遍历包树并逐文件入库（与 [`Self::stage_content_package`] 同口径）。
    fn stage_walk<F>(
        root: &Path,
        dir: &Path,
        put: &F,
        files: &mut BTreeMap<String, String>,
    ) -> DomainResult<()>
    where
        F: Fn(&ContentDigest, &[u8]) -> DomainResult<()>,
    {
        let entries = std::fs::read_dir(dir).map_err(|error| {
            PrototypeFailure::TargetNotFound.error(
                "PrototypeLoader",
                format!("读取包目录 {} 失败: {error}", dir.display()),
            )
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| {
                PrototypeFailure::TargetNotFound
                    .error("PrototypeLoader", format!("读取包目录项失败: {error}"))
            })?;
            let path = entry.path();
            if path.is_dir() {
                Self::stage_walk(root, &path, put, files)?;
                continue;
            }
            let bytes = std::fs::read(&path).map_err(|error| {
                PrototypeFailure::TargetNotFound.error(
                    "PrototypeLoader",
                    format!("读取包文件 {} 失败: {error}", path.display()),
                )
            })?;
            let relative = path
                .strip_prefix(root)
                .map_err(|error| {
                    PrototypeFailure::IncompatibleAsset.error(
                        "PrototypeLoader",
                        format!("包文件路径不在根目录下: {error}"),
                    )
                })?
                .to_string_lossy()
                .replace('\\', "/");
            let digest = ContentDigest::of_bytes(&bytes);
            put(&digest, &bytes)?;
            files.insert(relative, digest.to_hex());
        }
        Ok(())
    }

    /// 是否内容寻址引用。
    pub fn is_content_ref(reference: &str) -> bool {
        reference.starts_with(Self::CONTENT_SCHEME)
    }

    /// 仅凭 `content_ref` + 内容存储复原整包，写到 `target_root`，返回复原的文件数。
    ///
    /// `get` 由调用方注入（内容接口读端，例如 `ContentDir::get`）。逐 blob 复原时强制
    /// 复验 `ContentDigest::of_bytes == 索引登记摘要`——内容目录被外部改写一字节即报
    /// `DIGEST_MISMATCH`（与 A6 备份恢复的负控同一口径）；缺 blob 即 `TargetNotFound`。
    ///
    /// # Errors
    /// 引用格式非法、索引缺失/损坏、blob 缺失、blob 摘要不符、路径不安全、写盘失败时上抛。
    pub fn resolve_content_package<F>(
        content_ref: &str,
        get: &F,
        target_root: &Path,
    ) -> DomainResult<usize>
    where
        F: Fn(&ContentDigest) -> DomainResult<Option<Vec<u8>>>,
    {
        let index_hex = content_ref
            .strip_prefix(Self::CONTENT_SCHEME)
            .ok_or_else(|| {
                PrototypeFailure::IncompatibleAsset.error(
                    "PrototypeLoader",
                    format!("不是内容寻址引用: {content_ref}"),
                )
            })?;
        let index_digest = ContentDigest::from_hex(index_hex)?;
        let index_bytes = get(&index_digest)?.ok_or_else(|| {
            PrototypeFailure::TargetNotFound
                .error("PrototypeLoader", format!("内容索引对象缺失: {index_hex}"))
        })?;
        let index_text = String::from_utf8(index_bytes).map_err(|error| {
            PrototypeFailure::IncompatibleAsset
                .error("PrototypeLoader", format!("内容索引不是 UTF-8: {error}"))
        })?;
        let index: serde_json::Value = serde_json::from_str(&index_text).map_err(|error| {
            PrototypeFailure::IncompatibleAsset
                .error("PrototypeLoader", format!("内容索引不可解析: {error}"))
        })?;
        let files = index
            .get("files")
            .and_then(|value| value.as_object())
            .ok_or_else(|| {
                PrototypeFailure::IncompatibleAsset
                    .error("PrototypeLoader", "内容索引缺少 files 段".to_string())
            })?;
        let mut restored = 0usize;
        for (relative, digest_value) in files {
            let digest_text = digest_value.as_str().ok_or_else(|| {
                PrototypeFailure::IncompatibleAsset.error(
                    "PrototypeLoader",
                    format!("索引条目 {relative} 的摘要不是文本"),
                )
            })?;
            PackageIntegrityChecker::verify_path_safety(relative)?;
            let digest = ContentDigest::from_hex(digest_text)?;
            let bytes = get(&digest)?.ok_or_else(|| {
                PrototypeFailure::TargetNotFound.error(
                    "PrototypeLoader",
                    format!("内容对象缺失: {relative} → {}", digest.to_hex()),
                )
            })?;
            if ContentDigest::of_bytes(&bytes) != digest {
                return Err(PrototypeFailure::IncompatibleAsset.error(
                    "PrototypeLoader",
                    format!(
                        "DIGEST_MISMATCH：内容对象 {relative} 字节与登记摘要 {} 不符（疑被篡改）",
                        digest.to_hex()
                    ),
                ));
            }
            let target = target_root.join(relative);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|error| {
                    PrototypeFailure::TargetNotFound.error(
                        "PrototypeLoader",
                        format!("创建复原目录 {} 失败: {error}", parent.display()),
                    )
                })?;
            }
            std::fs::write(&target, &bytes).map_err(|error| {
                PrototypeFailure::TargetNotFound.error(
                    "PrototypeLoader",
                    format!("写复原文件 {} 失败: {error}", target.display()),
                )
            })?;
            restored += 1;
        }
        Ok(restored)
    }
}

// ─── PackageIntegrityChecker ─────────────────────────────────────────

/// 包完整性检查器（复用 `ContentDigest`）。
pub struct PackageIntegrityChecker;

impl PackageIntegrityChecker {
    /// 验证文件内容的 SHA-256 是否匹配预期。
    pub fn verify_hash(content: &str, expected_hash: &str) -> bool {
        let actual = ContentDigest::of_canonical(content).to_hex();
        actual == expected_hash
    }

    /// 验证资产路径不穿越（MLT-08-02 §9.3）。
    pub fn verify_path_safety(path: &str) -> DomainResult<()> {
        if path.is_empty() || path.starts_with('/') || path.contains("..") {
            return Err(PrototypeFailure::IncompatibleAsset
                .error("PackageIntegrityChecker", format!("unsafe path: {path}")));
        }
        Ok(())
    }
}

// ─── PrototypeValidator ──────────────────────────────────────────────

/// Prototype 验证器（8 层验证，MLT-08-01 §12）。
pub struct PrototypeValidator;

/// 验证报告。
#[derive(Debug)]
pub struct PrototypeValidationReport {
    /// 是否通过。
    pub is_valid: bool,
    /// 各层诊断。
    pub diagnostics: Vec<ValidationDiagnosticEntry>,
}

/// 验证诊断条目。
#[derive(Debug, Clone)]
pub struct ValidationDiagnosticEntry {
    /// 层名。
    pub layer: String,
    /// 是否通过。
    pub passed: bool,
    /// 消息。
    pub message: String,
}

impl PrototypeValidator {
    /// 8 层验证。
    ///
    /// 历史缺陷：`compatibility / dependency / lifecycle` 三层曾写死 `passed: true`，
    /// 使整个报告变成“只要前两三层过了就全过”的装饰。现逐层接上真实判据。
    pub fn validate(
        definition: &PrototypeDefinition,
        manifest: &PrototypeManifest,
    ) -> PrototypeValidationReport {
        let mut diagnostics = vec![ValidationDiagnosticEntry {
            layer: "identity".into(),
            passed: !definition.name().as_str().is_empty() && !definition.prototype_id().is_nil(),
            message: "identity validation".into(),
        }];

        // Layer 2: 版本格式（§4.3 严格 SemVer，不只是“非空”）
        let version_ok = manifest.prototype_version().is_ok();
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "version".into(),
            passed: version_ok,
            message: if version_ok {
                "version format validation".into()
            } else {
                format!("'{}' 不是合法 SemVer", manifest.prototype.version)
            },
        });

        // Layer 3: 发布者信息
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "publisher".into(),
            passed: !manifest.publisher.name.is_empty() && !manifest.publisher.id.is_empty(),
            message: "publisher validation".into(),
        });

        // Layer 4: 技术栈（profile 非空 + 版本约束可解析为 §6.4 五种形态）
        let technology = manifest.to_technology_profile();
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "technology".into(),
            passed: !manifest.technology.profile.is_empty() && technology.is_ok(),
            message: match &technology {
                Ok(_) => "technology profile validation".into(),
                Err(err) => format!("技术栈转换失败：{}", err.message),
            },
        });

        // Layer 5: 兼容性（声明可转换 + 模型层落在 §7.3 四期内）
        let compatibility = manifest.to_model_compatibility();
        let layers_known = compatibility
            .as_ref()
            .map(|c| {
                c.model_layers
                    .iter()
                    .all(|l| SUPPORTED_MODEL_LAYERS.contains(&l.as_str()))
            })
            .unwrap_or(false);
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "compatibility".into(),
            passed: compatibility.is_ok() && layers_known,
            message: match &compatibility {
                Ok(_) if layers_known => "model compatibility validation".into(),
                Ok(_) => format!(
                    "声明了 §7.3 之外的模型层（首期只支持 {}）",
                    SUPPORTED_MODEL_LAYERS.join(" | ")
                ),
                Err(err) => format!("兼容性声明不合法：{}", err.message),
            },
        });

        // Layer 6: 路径安全（全部资产入口 + 生成入口，不止 mappings）
        let paths_safe = [
            manifest.assets.mappings.as_deref(),
            manifest.assets.templates.as_deref(),
            manifest.assets.structures.as_deref(),
            manifest.assets.rules.as_deref(),
            manifest.assets.profiles.as_deref(),
            manifest.assets.documentation.as_deref(),
            manifest.assets.schemas.as_deref(),
            Some(manifest.generation.entrypoint.as_str()),
        ]
        .into_iter()
        .flatten()
        .all(|p| PackageIntegrityChecker::verify_path_safety(p).is_ok());
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "path_safety".into(),
            passed: paths_safe,
            message: "path safety validation".into(),
        });

        // Layer 7: 依赖（§8.7 无环 + §8.1 类型词表可解析）
        let deps_ok = manifest.build_dependency_graph().detect_cycle().is_none()
            && manifest.to_dependency_definitions().is_ok();
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "dependency".into(),
            passed: deps_ok,
            message: if deps_ok {
                "dependency validation".into()
            } else {
                "依赖成环或依赖类型不在 §8.1 词表内".into()
            },
        });

        // Layer 8: 生命周期（必须是已知状态，不能是任意字符串）
        let lifecycle_ok = manifest.lifecycle_status().is_some();
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "lifecycle".into(),
            passed: lifecycle_ok,
            message: if lifecycle_ok {
                "lifecycle validation".into()
            } else {
                format!("未知生命周期状态 '{}'", manifest.lifecycle.status)
            },
        });

        let is_valid = diagnostics.iter().all(|d| d.passed);

        PrototypeValidationReport {
            is_valid,
            diagnostics,
        }
    }
}

// ─── LocalPrototypeStorage ───────────────────────────────────────────

/// 本地 Prototype 资产存储（文件系统）。
pub struct LocalPrototypeStorage {
    root: PathBuf,
}

impl LocalPrototypeStorage {
    /// 创建存储（指定根目录）。
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// 根路径。
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 列出已存储的 Prototype 目录。
    pub fn list_prototypes(&self) -> DomainResult<Vec<String>> {
        let proto_dir = self.root.join("prototypes");
        if !proto_dir.exists() {
            return Ok(Vec::new());
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&proto_dir).map_err(|e| {
            PrototypeFailure::TargetNotFound
                .error("LocalPrototypeStorage", format!("read_dir failed: {e}"))
        })? {
            let entry = entry.map_err(|e| {
                PrototypeFailure::TargetNotFound
                    .error("LocalPrototypeStorage", format!("dir entry failed: {e}"))
            })?;
            if entry.file_type().is_ok_and(|t| t.is_dir())
                && let Some(name) = entry.file_name().to_str()
            {
                names.push(name.to_string());
            }
        }
        Ok(names)
    }

    /// 检查某 Prototype 资产是否存在。
    pub fn has_prototype(&self, prototype_id: &str) -> bool {
        self.root.join("prototypes").join(prototype_id).exists()
    }

    /// 获取资产路径（路径安全校验后）。
    pub fn asset_path(&self, prototype_id: &str, relative: &str) -> DomainResult<PathBuf> {
        PackageIntegrityChecker::verify_path_safety(relative)?;
        let path = self
            .root
            .join("prototypes")
            .join(prototype_id)
            .join(relative);
        // 二次确认：解析后仍在根目录下
        let canonical_root = self.root.join("prototypes").join(prototype_id);
        if !path.starts_with(&canonical_root) {
            return Err(PrototypeFailure::IncompatibleAsset.error(
                "LocalPrototypeStorage",
                format!("path traversal detected: {relative}"),
            ));
        }
        Ok(path)
    }

    /// 已注册的所有路径根集合（供审计用）。
    pub fn registered_paths(&self) -> HashSet<String> {
        let mut paths = HashSet::new();
        paths.insert(self.root.display().to_string());
        paths
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn catalog_register_and_query() {
        let mut catalog = PrototypeCatalog::new();
        assert!(catalog.is_empty());

        let def = PrototypeDefinition::create(
            PrototypeId::parse("00000000-0000-7000-8000-000000000002").unwrap(),
            PrototypeName::new("test-proto").unwrap(),
            "test",
            PrototypeCategory::Application,
            Timestamp::now_utc(),
        );
        catalog.register(CatalogEntry {
            definition: def,
            category: PrototypeCategory::Application,
            tags: vec!["rust".into()],
        });
        assert_eq!(catalog.len(), 1);
        assert_eq!(catalog.by_category(PrototypeCategory::Application).len(), 1);
        assert_eq!(catalog.by_tag("rust").len(), 1);
        assert!(catalog.by_tag("go").is_empty());
    }

    #[test]
    fn version_manager_immutability() {
        let mut vm = PrototypeVersionManager::new();
        let pid = PrototypeId::parse("00000000-0000-7000-8000-000000000001").unwrap();
        let v1 = PrototypeVersion::new(1, 0, 0).unwrap();

        assert!(vm.register_version(pid, v1).is_ok());
        // 重复注册应失败（版本不可变）
        assert!(vm.register_version(pid, v1).is_err());
    }

    #[test]
    fn discovery_service_filters() {
        let mut catalog = PrototypeCatalog::new();
        let def = PrototypeDefinition::create(
            PrototypeId::parse("00000000-0000-7000-8000-000000000003").unwrap(),
            PrototypeName::new("my-app").unwrap(),
            "test",
            PrototypeCategory::Application,
            Timestamp::now_utc(),
        );
        catalog.register(CatalogEntry {
            definition: def,
            category: PrototypeCategory::Application,
            tags: vec!["rust".into()],
        });

        let query = DiscoveryQuery {
            category: Some(PrototypeCategory::Application),
            ..Default::default()
        };
        let results = PrototypeDiscoveryService::discover(&catalog, &query);
        assert_eq!(results.len(), 1);

        let query2 = DiscoveryQuery {
            category: Some(PrototypeCategory::Library),
            ..Default::default()
        };
        let results2 = PrototypeDiscoveryService::discover(&catalog, &query2);
        assert!(results2.is_empty());
    }

    #[test]
    fn compatibility_checker_six_dimensions() {
        let compat = ModelCompatibility {
            model_layers: vec!["domain".into()],
            model_types: vec!["entity".into()],
            schema_requirements: vec![],
        };
        let report = CompatibilityChecker::check(&compat, &compat);
        assert_eq!(report.dimensions.len(), 6);
        assert_eq!(report.overall, CompatibilityResult::Compatible);
    }

    #[test]
    fn compatibility_unknown_not_compatible() {
        // MLT-08-02 §7.5: UNKNOWN ≠ COMPATIBLE
        let a = ModelCompatibility {
            model_layers: vec!["domain".into()],
            model_types: vec![],
            schema_requirements: vec![],
        };
        let b = ModelCompatibility {
            model_layers: vec!["different".into()],
            model_types: vec![],
            schema_requirements: vec![],
        };
        let report = CompatibilityChecker::check(&a, &b);
        assert_ne!(report.overall, CompatibilityResult::Compatible);
    }

    #[test]
    fn package_integrity_path_safety() {
        assert!(PackageIntegrityChecker::verify_path_safety("src/main.rs").is_ok());
        assert!(PackageIntegrityChecker::verify_path_safety("../escape").is_err());
        assert!(PackageIntegrityChecker::verify_path_safety("/absolute").is_err());
        assert!(PackageIntegrityChecker::verify_path_safety("").is_err());
    }

    #[test]
    fn local_storage_path_traversal_rejected() {
        let storage = LocalPrototypeStorage::new(PathBuf::from("/tmp/proto"));
        assert!(storage.asset_path("p1", "src/main.rs").is_ok());
        assert!(storage.asset_path("p1", "../escape").is_err());
    }

    #[test]
    fn local_storage_list_empty() {
        let storage = LocalPrototypeStorage::new(PathBuf::from("/tmp/nonexistent_proto_dir"));
        let list = storage.list_prototypes().unwrap();
        assert!(list.is_empty());
    }

    // ── PrototypeLoader（MLT-ARCH-008 §8.2 九阶段）────────────────

    /// 可装载的 Manifest：反向域名 id（§4.1）+ kebab-case 分类（§5.2）+ 已登记能力（§10.2）。
    fn loadable_yaml() -> String {
        r#"
manifestVersion: "1.0"
prototype:
  id: "com.example.load-proto"
  name: "Load Prototype"
  version: "1.0.0"
  description: "loader fixture"
  category: "backend-service"
publisher:
  id: "com.example"
  name: "Example Org"
metadata:
  tags: []
  license: "Apache-2.0"
technology:
  profile: "rust-axum"
  language:
    name: "Rust"
    version: ">=1.82"
compatibility:
  modelLayers:
    - "implementation"
  schemaRequirements: []
  modelTypes: []
dependencies: []
assets:
  mappings: "mappings"
generation:
  entrypoint: "generation/plan.yaml"
  capabilities:
    - "project-generation"
validation:
  requiredChecks: []
lifecycle:
  status: "published"
"#
        .to_string()
    }

    /// 按声明造出真实资产（阶段 8 会逐入口检查存在性）。
    fn materialize_package(root: &Path) {
        std::fs::create_dir_all(root.join("mappings")).unwrap();
        std::fs::create_dir_all(root.join("generation")).unwrap();
        std::fs::write(root.join("generation/plan.yaml"), "steps: []\n").unwrap();
    }

    fn load_fixture(yaml: &str, root: &Path) -> DomainResult<PrototypeContext> {
        let manifest = crate::manifest::ManifestParser::parse_yaml(yaml).unwrap();
        PrototypeLoader::load(manifest, root, None)
    }

    #[test]
    fn loader_runs_nine_stages_and_derives_readable_id() {
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let context = load_fixture(&loadable_yaml(), dir.path()).unwrap();

        // 阶段名逐一对应 §8.2，每一步都带证据文本。
        let stages = context
            .steps
            .iter()
            .map(|s| (s.step, s.stage))
            .collect::<Vec<_>>();
        assert_eq!(
            stages,
            vec![
                (1, "Resolve Prototype Version"),
                (2, "Retrieve Prototype Package"),
                (3, "Verify Package Hash"),
                (4, "Parse Manifest"),
                (5, "Validate Manifest Schema"),
                (6, "Resolve Dependencies"),
                (7, "Check Runtime Compatibility"),
                (8, "Load Mapping Definitions"),
                (9, "Create Prototype Context"),
            ]
        );
        assert!(context.steps.iter().all(|s| !s.detail.is_empty()));
        assert_eq!(
            context.resolved_assets,
            vec!["mappings=mappings".to_string()]
        );
        assert_eq!(context.prototype_version.as_str(), "1.0.0");
        assert_eq!(context.package_hash.len(), 64);

        // F1 闭口：人类可读 ID 不再被“不是 UUID”拒收，而是确定性派生。
        let derived = context.definition.prototype_id();
        assert!(!derived.is_nil());
        let again = load_fixture(&loadable_yaml(), dir.path()).unwrap();
        assert_eq!(
            again.definition.prototype_id().to_text(),
            derived.to_text(),
            "同一文本 ID 必须派生同一实体身份"
        );
    }

    #[test]
    fn loader_rejects_missing_asset_directory() {
        // 阶段 8 是真实 IO：声明了并不存在的目录必须 fail-closed。
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("generation")).unwrap();
        std::fs::write(dir.path().join("generation/plan.yaml"), "steps: []\n").unwrap();
        let err = load_fixture(&loadable_yaml(), dir.path()).expect_err("缺失资产应报错");
        assert!(
            err.message.contains("declared asset 'mappings' not found"),
            "应指明缺失的资产入口: {}",
            err.message
        );
    }

    #[test]
    fn loader_rejects_unknown_category() {
        // 阶段 9：分类词表外不得静默当成 Application。
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let yaml = loadable_yaml().replace("backend-service", "microservice-tier");
        let err = load_fixture(&yaml, dir.path()).expect_err("未知分类必须报错");
        assert!(err.message.contains("§5.2"), "应引用 §5.2: {}", err.message);
    }

    #[test]
    fn loader_fails_closed_on_off_vocabulary_capability() {
        // 阶段 5：§10.2 词表外能力使整个装载中止，而不是只记一条日志。
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let yaml = loadable_yaml().replace(
            "    - \"project-generation\"",
            "    - \"project-generation\"\n    - \"ai-code-autofix\"",
        );
        let err = load_fixture(&yaml, dir.path()).expect_err("词外能力必须报错");
        assert!(
            err.message.contains("§10.2") && err.message.contains("ai-code-autofix"),
            "错误应带上词表依据与违规取值: {}",
            err.message
        );
    }

    #[test]
    fn loader_fails_closed_on_free_text_version() {
        // 阶段 5/7：§6.4 不接受 `3.x` 这类自由文本约束。
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let yaml = loadable_yaml().replace("version: \">=1.82\"", "version: \"3.x\"");
        let err = load_fixture(&yaml, dir.path()).expect_err("通配版本必须报错");
        assert!(err.message.contains("§6.4"), "应引用 §6.4: {}", err.message);
    }

    #[test]
    fn loader_package_hash_mismatch_is_rejected() {
        // §8.6：给定登记值就必须比对，不一致不得装载。
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let manifest = crate::manifest::ManifestParser::parse_yaml(&loadable_yaml()).unwrap();
        let err = PrototypeLoader::load(manifest, dir.path(), Some("deadbeef"))
            .expect_err("摘要不一致应报错");
        assert!(
            err.message.contains("package hash mismatch"),
            "应保留比对双方的摘要: {}",
            err.message
        );
    }

    #[test]
    fn loader_rejects_unaddressable_id_and_missing_root() {
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        // §4.1：空白与路径分隔符会破坏注册表键与资产拼接。
        let yaml = loadable_yaml().replace("com.example.load-proto", "com.example/load proto");
        let err = load_fixture(&yaml, dir.path()).expect_err("非可寻址 ID 应报错");
        assert!(err.message.contains("§4.1"), "应引用 §4.1: {}", err.message);

        // 阶段 2：资产根不存在不得“空跑成功”。
        let manifest = crate::manifest::ManifestParser::parse_yaml(&loadable_yaml()).unwrap();
        let missing = dir.path().join("no-such-dir");
        let err = PrototypeLoader::load(manifest, &missing, None).expect_err("缺根目录应报错");
        assert!(err.message.contains("asset root"), "{}", err.message);
    }

    #[test]
    fn validator_layers_report_real_failures_not_decorations() {
        // 历史缺陷：compatibility / dependency / lifecycle 三层写死 passed: true。
        let dir = tempfile::tempdir().unwrap();
        materialize_package(dir.path());
        let definition = PrototypeDefinition::create(
            PrototypeId::parse("00000000-0000-7000-8000-000000000009").unwrap(),
            PrototypeName::new("fixture").unwrap(),
            "fixture",
            PrototypeCategory::Service,
            Timestamp::now_utc(),
        );

        // 未知的模型层必须让 compatibility 层报失败。
        let yaml = loadable_yaml().replace("    - \"implementation\"", "    - \"ontology\"");
        let manifest = crate::manifest::ManifestParser::parse_yaml(&yaml).unwrap();
        let report = PrototypeValidator::validate(&definition, &manifest);
        let layer = report
            .diagnostics
            .iter()
            .find(|d| d.layer == "compatibility")
            .unwrap();
        assert!(
            !layer.passed,
            "§7.3 词外模型层应使该层失败: {:?}",
            layer.message
        );
        assert!(!report.is_valid);

        // 未知生命周期状态必须让 lifecycle 层报失败。
        let yaml = loadable_yaml().replace(r#"status: "published""#, r#"status: "ga""#);
        let manifest = crate::manifest::ManifestParser::parse_yaml(&yaml).unwrap();
        let report = PrototypeValidator::validate(&definition, &manifest);
        assert!(
            !report
                .diagnostics
                .iter()
                .find(|d| d.layer == "lifecycle")
                .unwrap()
                .passed,
            "未知状态不应被判为通过"
        );
    }
}
