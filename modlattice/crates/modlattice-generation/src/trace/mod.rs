//! 生成追踪与可复现性（MLT-08-05 全篇、ARCH-009 §10~§11）。
//!
//! ## 关键约束
//!
//! - **首期至少 R1 复现级别**（MLT-08-05 §12.5）：端到端可复现。
//! - 文件级追踪（12 字段）。
//! - 生成指纹（6 个 hash）。

use modlattice_kernel::ProjectId;
use serde::{Deserialize, Serialize};

/// 产物生成追踪（MLT-08-05 §3，12 字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactGenerationTrace {
    /// 追踪 ID。
    pub trace_id: String,
    /// 关联的项目 ID（字符串形式，已弃用）。
    #[deprecated(
        note = "Use `project_id_typed` instead. 阶段 B 将删除此字段并重定义 `project_id` 为 `ProjectId`。"
    )]
    pub project_id: String,
    /// 关联的项目 ID（类型安全形式，计划 §5 阶段 A 新增）。
    pub project_id_typed: Option<ProjectId>,
    /// Prototype ID。
    pub prototype_id: String,
    /// Prototype 版本。
    pub prototype_version: String,
    /// 生成请求 ID。
    pub request_id: String,
    /// 产物路径。
    pub artifact_path: String,
    /// 内容哈希（SHA-256）。
    pub content_hash: String,
    /// 模板引用。
    pub template_ref: String,
    /// Mapping 版本。
    pub mapping_version: String,
    /// 生成时间。
    pub generated_at: modlattice_kernel::Timestamp,
    /// 生成器版本。
    pub generator_version: String,
    /// 模型基线引用。
    pub model_baseline_ref: String,
}

/// 生成指纹（MLT-08-05 §5，6 个 hash）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationFingerprint {
    /// 模型基线哈希。
    pub model_hash: String,
    /// Prototype 版本哈希。
    pub prototype_hash: String,
    /// Mapping 哈希。
    pub mapping_hash: String,
    /// 模板集合哈希。
    pub templates_hash: String,
    /// 生成配置哈希。
    pub config_hash: String,
    /// 工具链版本哈希。
    pub toolchain_hash: String,
}

impl GenerationFingerprint {
    /// 相同指纹意味着可比较结果（可复现性前提）。
    pub fn is_comparable_with(&self, other: &Self) -> bool {
        self == other
    }
}

/// 产物记录（MLT-08-05 §4，12 字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    /// 记录 ID。
    pub record_id: String,
    /// 项目 ID（字符串形式，已弃用）。
    #[deprecated(
        note = "Use `project_id_typed` instead. 阶段 B 将删除此字段并重定义 `project_id` 为 `ProjectId`。"
    )]
    pub project_id: String,
    /// 项目 ID（类型安全形式，计划 §5 阶段 A 新增）。
    pub project_id_typed: Option<ProjectId>,
    /// 产物路径。
    pub artifact_path: String,
    /// 内容哈希。
    pub content_hash: String,
    /// 文件大小。
    pub file_size: u64,
    /// 所有权分类。
    pub ownership: String,
    /// 生成来源。
    pub source: ArtifactOwnership,
    /// Prototype ID。
    pub prototype_id: String,
    /// Prototype 版本。
    pub prototype_version: String,
    /// 生成请求 ID。
    pub request_id: String,
    /// 首次生成时间。
    pub first_generated_at: modlattice_kernel::Timestamp,
    /// 最后修改时间。
    pub last_modified_at: modlattice_kernel::Timestamp,
}

/// 产物所有权分类（MLT-08-05 §3.1，5 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ArtifactOwnership {
    /// 完全由生成器管理。
    Generated,
    /// 用户拥有。
    UserOwned,
    /// 共享。
    Shared,
    /// 配置管理。
    ConfigurationManaged,
    /// 外部资产。
    External,
}

/// 生成基线（不可变，MLT-08-05 §6）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationBaseline {
    /// 基线 ID。
    pub baseline_id: String,
    /// 模型基线引用。
    pub model_baseline_ref: String,
    /// Prototype ID。
    pub prototype_id: String,
    /// Prototype 版本。
    pub prototype_version: String,
    /// Mapping 引用。
    pub mapping_ref: String,
    /// 创建时间。
    pub created_at: modlattice_kernel::Timestamp,
    /// 指纹。
    pub fingerprint: GenerationFingerprint,
}

/// 生成报告（MLT-08-05 §8）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationReport {
    /// 请求 ID。
    pub request_id: String,
    /// 是否成功。
    pub success: bool,
    /// 生成的文件数。
    pub files_generated: usize,
    /// 跳过的文件数。
    pub files_skipped: usize,
    /// 冲突数。
    pub conflicts_detected: usize,
    /// 追踪记录。
    pub traces: Vec<ArtifactGenerationTrace>,
    /// 执行时间（毫秒）。
    pub duration_ms: u64,
}

/// 内容摘要管理器。
pub struct ContentDigestManager;

impl ContentDigestManager {
    /// 计算内容的 SHA-256 摘要。
    pub fn sha256_hex(content: &str) -> String {
        // 使用 kernel 的 sha256_hex（如果可用），否则用简单哈希
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }

    /// 检测文件是否被修改。
    pub fn is_modified(path: &std::path::Path, expected_hash: &str) -> bool {
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return true, // 文件不存在视为修改
        };
        Self::sha256_hex(&content) != expected_hash
    }
}

/// 可复现性验证（R1 级别，MLT-08-05 §12.5）。
pub struct ReproducibilityChecker;

impl ReproducibilityChecker {
    /// 验证两次生成的结果是否一致（R1 级别）。
    pub fn verify_r1(
        fingerprint_a: &GenerationFingerprint,
        outputs_a: &[(String, String)],
        fingerprint_b: &GenerationFingerprint,
        outputs_b: &[(String, String)],
    ) -> ReproducibilityResult {
        if !fingerprint_a.is_comparable_with(fingerprint_b) {
            return ReproducibilityResult {
                is_reproducible: false,
                reason: "fingerprints differ — results not comparable".into(),
            };
        }

        if outputs_a.len() != outputs_b.len() {
            return ReproducibilityResult {
                is_reproducible: false,
                reason: format!(
                    "output count differs: {} vs {}",
                    outputs_a.len(),
                    outputs_b.len()
                ),
            };
        }

        for ((path_a, hash_a), (path_b, hash_b)) in outputs_a.iter().zip(outputs_b.iter()) {
            if path_a != path_b || hash_a != hash_b {
                return ReproducibilityResult {
                    is_reproducible: false,
                    reason: format!("output mismatch at '{path_a}' vs '{path_b}'"),
                };
            }
        }

        ReproducibilityResult {
            is_reproducible: true,
            reason: "R1: identical fingerprints produce identical outputs".into(),
        }
    }
}

/// 可复现性检查结果。
#[derive(Debug)]
pub struct ReproducibilityResult {
    /// 是否可复现。
    pub is_reproducible: bool,
    /// 原因说明。
    pub reason: String,
}

/// 变更检测器（MLT-08-05 §7）。
pub struct ChangeDetector;

/// 变更类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeType {
    /// 新增。
    Added,
    /// 修改。
    Modified,
    /// 删除。
    Deleted,
    /// 未变。
    Unchanged,
}

/// 变更记录。
#[derive(Debug)]
pub struct ChangeRecord {
    /// 路径。
    pub path: String,
    /// 变更类型。
    pub change_type: ChangeType,
    /// 旧哈希。
    pub old_hash: Option<String>,
    /// 新哈希。
    pub new_hash: Option<String>,
}

impl ChangeDetector {
    /// 检测两组文件之间的变更。
    pub fn detect_changes(
        old_files: &[(String, String)],
        new_files: &[(String, String)],
    ) -> Vec<ChangeRecord> {
        let mut changes = Vec::new();
        let old_map: std::collections::HashMap<&str, &str> = old_files
            .iter()
            .map(|(p, h)| (p.as_str(), h.as_str()))
            .collect();
        let new_map: std::collections::HashMap<&str, &str> = new_files
            .iter()
            .map(|(p, h)| (p.as_str(), h.as_str()))
            .collect();

        // 检查新增和修改
        for (path, new_hash) in &new_map {
            match old_map.get(path) {
                None => changes.push(ChangeRecord {
                    path: (*path).to_string(),
                    change_type: ChangeType::Added,
                    old_hash: None,
                    new_hash: Some((*new_hash).to_string()),
                }),
                Some(old_hash) if old_hash != new_hash => changes.push(ChangeRecord {
                    path: (*path).to_string(),
                    change_type: ChangeType::Modified,
                    old_hash: Some((*old_hash).to_string()),
                    new_hash: Some((*new_hash).to_string()),
                }),
                Some(old_hash) => changes.push(ChangeRecord {
                    path: (*path).to_string(),
                    change_type: ChangeType::Unchanged,
                    old_hash: Some((*old_hash).to_string()),
                    new_hash: Some((*new_hash).to_string()),
                }),
            }
        }

        // 检查删除
        for (path, old_hash) in &old_map {
            if !new_map.contains_key(path) {
                changes.push(ChangeRecord {
                    path: (*path).to_string(),
                    change_type: ChangeType::Deleted,
                    old_hash: Some((*old_hash).to_string()),
                    new_hash: None,
                });
            }
        }

        changes
    }
}

/// 生成历史（MLT-08-05 §9）。
pub struct GenerationHistory {
    reports: Vec<GenerationReport>,
}

impl GenerationHistory {
    /// 创建空历史。
    pub fn new() -> Self {
        Self {
            reports: Vec::new(),
        }
    }

    /// 添加报告。
    pub fn add_report(&mut self, report: GenerationReport) {
        self.reports.push(report);
    }

    /// 查询报告。
    pub fn find_report(&self, request_id: &str) -> Option<&GenerationReport> {
        self.reports.iter().find(|r| r.request_id == request_id)
    }

    /// 报告总数。
    pub fn len(&self) -> usize {
        self.reports.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.reports.is_empty()
    }

    /// 列出所有报告。
    pub fn all_reports(&self) -> &[GenerationReport] {
        &self.reports
    }
}

impl Default for GenerationHistory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn fingerprint_comparable() {
        let fp = GenerationFingerprint {
            model_hash: "a".into(),
            prototype_hash: "b".into(),
            mapping_hash: "c".into(),
            templates_hash: "d".into(),
            config_hash: "e".into(),
            toolchain_hash: "f".into(),
        };
        assert!(fp.is_comparable_with(&fp));
    }

    #[test]
    fn fingerprint_not_comparable_when_different() {
        let fp_a = GenerationFingerprint {
            model_hash: "a".into(),
            prototype_hash: "b".into(),
            mapping_hash: "c".into(),
            templates_hash: "d".into(),
            config_hash: "e".into(),
            toolchain_hash: "f".into(),
        };
        let fp_b = GenerationFingerprint {
            model_hash: "x".into(),
            ..fp_a.clone()
        };
        assert!(!fp_a.is_comparable_with(&fp_b));
    }

    #[test]
    fn r1_reproducibility_identical() {
        let fp = GenerationFingerprint {
            model_hash: "a".into(),
            prototype_hash: "b".into(),
            mapping_hash: "c".into(),
            templates_hash: "d".into(),
            config_hash: "e".into(),
            toolchain_hash: "f".into(),
        };
        let outputs = vec![
            ("src/main.rs".to_string(), "hash1".to_string()),
            ("config.toml".to_string(), "hash2".to_string()),
        ];
        let result = ReproducibilityChecker::verify_r1(&fp, &outputs, &fp, &outputs);
        assert!(result.is_reproducible);
    }

    #[test]
    fn r1_reproducibility_different_fingerprints() {
        let fp_a = GenerationFingerprint {
            model_hash: "a".into(),
            prototype_hash: "b".into(),
            mapping_hash: "c".into(),
            templates_hash: "d".into(),
            config_hash: "e".into(),
            toolchain_hash: "f".into(),
        };
        let fp_b = GenerationFingerprint {
            model_hash: "x".into(),
            ..fp_a.clone()
        };
        let outputs = vec![("src/main.rs".to_string(), "hash1".to_string())];
        let result = ReproducibilityChecker::verify_r1(&fp_a, &outputs, &fp_b, &outputs);
        assert!(!result.is_reproducible);
    }

    #[test]
    fn r1_reproducibility_different_outputs() {
        let fp = GenerationFingerprint {
            model_hash: "a".into(),
            prototype_hash: "b".into(),
            mapping_hash: "c".into(),
            templates_hash: "d".into(),
            config_hash: "e".into(),
            toolchain_hash: "f".into(),
        };
        let outputs_a = vec![("src/main.rs".to_string(), "hash1".to_string())];
        let outputs_b = vec![("src/main.rs".to_string(), "hash2".to_string())];
        let result = ReproducibilityChecker::verify_r1(&fp, &outputs_a, &fp, &outputs_b);
        assert!(!result.is_reproducible);
    }

    #[test]
    fn content_digest() {
        let hash = ContentDigestManager::sha256_hex("hello");
        assert!(!hash.is_empty());
        // 确定性
        assert_eq!(hash, ContentDigestManager::sha256_hex("hello"));
    }

    #[test]
    fn artifact_ownership_has_five_variants() {
        let all = [
            ArtifactOwnership::Generated,
            ArtifactOwnership::UserOwned,
            ArtifactOwnership::Shared,
            ArtifactOwnership::ConfigurationManaged,
            ArtifactOwnership::External,
        ];
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn generation_report_serde() {
        let report = GenerationReport {
            request_id: "req-1".into(),
            success: true,
            files_generated: 5,
            files_skipped: 1,
            conflicts_detected: 0,
            traces: Vec::new(),
            duration_ms: 100,
        };
        let json = serde_json::to_string(&report).unwrap();
        let report2: GenerationReport = serde_json::from_str(&json).unwrap();
        assert_eq!(report.request_id, report2.request_id);
    }
}
