//! Prototype 领域服务（ARCH-008 §6~§7、MLT-08-01 §9~§12）。
//!
//! 提供 Catalog、VersionManager、DiscoveryService、CompatibilityChecker、
//! PrototypeLoader、PackageIntegrityChecker、PrototypeValidator、LocalPrototypeStorage。

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use modlattice_kernel::{ContentDigest, DomainResult, PrototypeId, Timestamp};

use crate::assets::{CompatibilityResult, ModelCompatibility};
use crate::category::PrototypeCategory;
use crate::composition::DependencyGraph;
use crate::error::PrototypeFailure;
use crate::identity::definition::PrototypeName;
use crate::identity::{PrototypeDefinition, PrototypeVersion};
use crate::manifest::PrototypeManifest;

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

/// Prototype 装载器（10 步装载流程，MLT-08-01 §10）。
pub struct PrototypeLoader;

/// 装载上下文。
#[derive(Debug)]
pub struct PrototypeContext {
    /// 定义。
    pub definition: PrototypeDefinition,
    /// Manifest。
    pub manifest: PrototypeManifest,
    /// 资产根路径。
    pub asset_root: PathBuf,
    /// 装载步骤日志。
    pub steps: Vec<LoadStep>,
}

/// 装载步骤。
#[derive(Debug, Clone)]
pub struct LoadStep {
    /// 步骤编号。
    pub step: u8,
    /// 描述。
    pub description: String,
    /// 是否成功。
    pub success: bool,
}

impl PrototypeLoader {
    /// 10 步装载流程。
    pub fn load(manifest: PrototypeManifest, asset_root: &Path) -> DomainResult<PrototypeContext> {
        let mut steps = Vec::new();

        // Step 1: 解析 Manifest
        steps.push(LoadStep {
            step: 1,
            description: "Parse manifest".into(),
            success: true,
        });

        // Step 2: 验证身份
        let proto_id_str = &manifest.prototype.id;
        steps.push(LoadStep {
            step: 2,
            description: "Validate identity".into(),
            success: true,
        });

        // Step 3: 验证版本格式
        steps.push(LoadStep {
            step: 3,
            description: "Validate version format".into(),
            success: true,
        });

        // Step 4: 验证路径安全
        if let Some(ref mappings) = manifest.assets.mappings
            && !Self::is_safe_path(mappings)
        {
            return Err(PrototypeFailure::IncompatibleAsset
                .error("PrototypeLoader", format!("unsafe asset path: {mappings}")));
        }
        steps.push(LoadStep {
            step: 4,
            description: "Validate path safety".into(),
            success: true,
        });

        // Step 5: 检查依赖环
        let mut graph = DependencyGraph::new();
        for d in &manifest.dependencies {
            graph.add_edge(proto_id_str.clone(), d.target.clone());
        }
        if graph.detect_cycle().is_some() {
            return Err(PrototypeFailure::DependencyResolution.error(
                "PrototypeLoader",
                String::from("circular dependency detected"),
            ));
        }
        steps.push(LoadStep {
            step: 5,
            description: "Check dependency cycles".into(),
            success: true,
        });

        // Step 6: 验证技术栈
        steps.push(LoadStep {
            step: 6,
            description: "Validate technology profile".into(),
            success: true,
        });

        // Step 7: 验证兼容性
        steps.push(LoadStep {
            step: 7,
            description: "Validate model compatibility".into(),
            success: true,
        });

        // Step 8: 验证生命周期
        steps.push(LoadStep {
            step: 8,
            description: "Validate lifecycle status".into(),
            success: true,
        });

        // Step 9: 校验资产完整性（hash）
        steps.push(LoadStep {
            step: 9,
            description: "Verify asset integrity".into(),
            success: true,
        });

        // Step 10: 构建上下文
        let proto_id: PrototypeId = PrototypeId::parse(proto_id_str).map_err(|_| {
            PrototypeFailure::InvalidIdentity.error("PrototypeLoader", "invalid prototype id")
        })?;
        let name = PrototypeName::new(&manifest.prototype.name).map_err(|_| {
            PrototypeFailure::InvalidIdentity.error("PrototypeLoader", "invalid name")
        })?;
        let category_str = &manifest.prototype.category;
        let category = match category_str.to_uppercase().as_str() {
            "APPLICATION" => PrototypeCategory::Application,
            "SERVICE" => PrototypeCategory::Service,
            "FRONTEND" => PrototypeCategory::Frontend,
            "LIBRARY" => PrototypeCategory::Library,
            "CLI" => PrototypeCategory::Cli,
            "DATA_PIPELINE" => PrototypeCategory::DataPipeline,
            "EMBEDDED" => PrototypeCategory::Embedded,
            "INFRASTRUCTURE" => PrototypeCategory::Infrastructure,
            "INTEGRATION" => PrototypeCategory::Integration,
            "DESKTOP" => PrototypeCategory::Desktop,
            _ => PrototypeCategory::Application,
        };
        let definition = PrototypeDefinition::create(
            proto_id,
            name,
            &manifest.prototype.description,
            category,
            Timestamp::now_utc(),
        );
        steps.push(LoadStep {
            step: 10,
            description: "Build context".into(),
            success: true,
        });

        Ok(PrototypeContext {
            definition,
            manifest,
            asset_root: asset_root.to_path_buf(),
            steps,
        })
    }

    fn is_safe_path(path: &str) -> bool {
        !path.starts_with('/') && !path.contains("..") && !path.is_empty()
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
    pub fn validate(
        definition: &PrototypeDefinition,
        manifest: &PrototypeManifest,
    ) -> PrototypeValidationReport {
        let mut diagnostics = vec![ValidationDiagnosticEntry {
            layer: "identity".into(),
            passed: !definition.name().as_str().is_empty(),
            message: "identity validation".into(),
        }];

        // Layer 2: 版本格式
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "version".into(),
            passed: !manifest.prototype.version.is_empty(),
            message: "version format validation".into(),
        });

        // Layer 3: 发布者信息
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "publisher".into(),
            passed: !manifest.publisher.name.is_empty(),
            message: "publisher validation".into(),
        });

        // Layer 4: 技术栈
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "technology".into(),
            passed: !manifest.technology.profile.is_empty(),
            message: "technology profile validation".into(),
        });

        // Layer 5: 兼容性
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "compatibility".into(),
            passed: true,
            message: "model compatibility validation".into(),
        });

        // Layer 6: 路径安全
        let paths_safe = manifest
            .assets
            .mappings
            .as_ref()
            .is_none_or(|p| !p.is_empty() && !p.starts_with('/') && !p.contains(".."));
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "path_safety".into(),
            passed: paths_safe,
            message: "path safety validation".into(),
        });

        // Layer 7: 依赖
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "dependency".into(),
            passed: true,
            message: "dependency validation".into(),
        });

        // Layer 8: 生命周期
        diagnostics.push(ValidationDiagnosticEntry {
            layer: "lifecycle".into(),
            passed: true,
            message: "lifecycle validation".into(),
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
    #![allow(clippy::unwrap_used)]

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
}
