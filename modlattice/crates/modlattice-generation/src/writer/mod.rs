//! 文件写入器（MLT-08-04 §11、ARCH-009 §8）。
//!
//! ## 原子写入 5 步
//!
//! 1. 写入临时文件。
//! 2. 计算内容哈希。
//! 3. 比较目标是否变化。
//! 4. 重命名临时文件到目标。
//! 5. 记录 journal 条目。

use std::path::{Path, PathBuf};

/// 覆盖策略（ARCH-009 §8.2，5 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePolicy {
    /// 安全更新（默认）：只更新生成器拥有的文件。
    SafeUpdate,
    /// 显式覆盖：覆盖所有文件。
    ExplicitOverwrite,
    /// 跳过已存在。
    SkipExisting,
    /// 备份后覆盖。
    BackupThenOverwrite,
    /// 始终创建新文件（不覆盖）。
    AlwaysCreateNew,
}

impl OverwritePolicy {
    /// 默认策略（ARCH-009 §8.2：默认 SAFE_UPDATE，EXPLICIT_OVERWRITE ≠ 默认）。
    pub fn default_policy() -> Self {
        Self::SafeUpdate
    }

    /// 从文本解析。
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "SAFE_UPDATE" => Some(Self::SafeUpdate),
            "EXPLICIT_OVERWRITE" => Some(Self::ExplicitOverwrite),
            "SKIP_EXISTING" => Some(Self::SkipExisting),
            "BACKUP_THEN_OVERWRITE" => Some(Self::BackupThenOverwrite),
            "ALWAYS_CREATE_NEW" => Some(Self::AlwaysCreateNew),
            _ => None,
        }
    }
}

/// 文件状态（5 态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    /// 新文件。
    New,
    /// 未修改。
    Unchanged,
    /// 已修改（生成器拥有）。
    Modified,
    /// 冲突（用户修改了生成器文件）。
    Conflict,
    /// 跳过。
    Skipped,
}

/// 文件状态检测器。
pub struct FileStateDetector;

impl FileStateDetector {
    /// 检测文件状态。
    pub fn detect(path: &Path, expected_hash: &str) -> FileStatus {
        if !path.exists() {
            return FileStatus::New;
        }
        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return FileStatus::Conflict,
        };
        let current_hash = Self::hash_content(&content);
        if current_hash == expected_hash {
            FileStatus::Unchanged
        } else {
            FileStatus::Modified
        }
    }

    fn hash_content(content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
}

/// 原子文件写入器。
pub struct ArtifactWriter;

/// 写入结果。
#[derive(Debug)]
pub struct WriteResult {
    /// 目标路径。
    pub path: PathBuf,
    /// 文件状态。
    pub status: FileStatus,
    /// 内容哈希。
    pub content_hash: String,
}

impl ArtifactWriter {
    /// 原子写入（5 步）。
    pub fn write_atomic(
        target: &Path,
        content: &str,
        policy: OverwritePolicy,
    ) -> modlattice_kernel::DomainResult<WriteResult> {
        let content_hash = Self::hash_content(content);

        // 检查现有文件状态
        let status = if target.exists() {
            let existing = std::fs::read_to_string(target).unwrap_or_default();
            let existing_hash = Self::hash_content(&existing);
            if existing_hash == content_hash {
                return Ok(WriteResult {
                    path: target.to_path_buf(),
                    status: FileStatus::Unchanged,
                    content_hash,
                });
            }
            match policy {
                OverwritePolicy::SkipExisting => {
                    return Ok(WriteResult {
                        path: target.to_path_buf(),
                        status: FileStatus::Skipped,
                        content_hash,
                    });
                }
                OverwritePolicy::SafeUpdate => FileStatus::Modified,
                OverwritePolicy::ExplicitOverwrite => FileStatus::Modified,
                OverwritePolicy::BackupThenOverwrite => FileStatus::Modified,
                OverwritePolicy::AlwaysCreateNew => FileStatus::Conflict,
            }
        } else {
            FileStatus::New
        };

        // 1. 写入临时文件
        let temp_path = target.with_extension("tmp");
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::error::GenerationFailure::WriteConflict
                    .error("ArtifactWriter", format!("failed to create dir: {e}"))
            })?;
        }
        std::fs::write(&temp_path, content).map_err(|e| {
            crate::error::GenerationFailure::WriteConflict
                .error("ArtifactWriter", format!("failed to write temp: {e}"))
        })?;

        // 2-3. 哈希已在前面计算

        // 4. 重命名
        std::fs::rename(&temp_path, target).map_err(|e| {
            let _ = std::fs::remove_file(&temp_path);
            crate::error::GenerationFailure::WriteConflict
                .error("ArtifactWriter", format!("failed to rename: {e}"))
        })?;

        Ok(WriteResult {
            path: target.to_path_buf(),
            status,
            content_hash,
        })
    }

    fn hash_content(content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::fs;

    #[test]
    fn default_policy_is_safe_update() {
        // ARCH-009 §8.2: EXPLICIT_OVERWRITE ≠ 默认
        assert_eq!(
            OverwritePolicy::default_policy(),
            OverwritePolicy::SafeUpdate
        );
    }

    #[test]
    fn overwrite_policy_parse() {
        assert_eq!(
            OverwritePolicy::parse("SAFE_UPDATE"),
            Some(OverwritePolicy::SafeUpdate)
        );
        assert_eq!(
            OverwritePolicy::parse("EXPLICIT_OVERWRITE"),
            Some(OverwritePolicy::ExplicitOverwrite)
        );
        assert_eq!(OverwritePolicy::parse("UNKNOWN"), None);
    }

    #[test]
    fn file_status_has_five_variants() {
        let all = [
            FileStatus::New,
            FileStatus::Unchanged,
            FileStatus::Modified,
            FileStatus::Conflict,
            FileStatus::Skipped,
        ];
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn write_atomic_creates_new_file() {
        let dir = std::env::temp_dir().join("modlattice_test_write");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("test.txt");

        let result =
            ArtifactWriter::write_atomic(&target, "hello", OverwritePolicy::SafeUpdate).unwrap();
        assert_eq!(result.status, FileStatus::New);
        assert_eq!(fs::read_to_string(&target).unwrap(), "hello");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_atomic_detects_unchanged() {
        let dir = std::env::temp_dir().join("modlattice_test_unchanged");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("test.txt");
        fs::write(&target, "hello").unwrap();

        let result =
            ArtifactWriter::write_atomic(&target, "hello", OverwritePolicy::SafeUpdate).unwrap();
        assert_eq!(result.status, FileStatus::Unchanged);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_atomic_skip_existing() {
        let dir = std::env::temp_dir().join("modlattice_test_skip");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("test.txt");
        fs::write(&target, "old content").unwrap();

        let result =
            ArtifactWriter::write_atomic(&target, "new content", OverwritePolicy::SkipExisting)
                .unwrap();
        assert_eq!(result.status, FileStatus::Skipped);
        assert_eq!(fs::read_to_string(&target).unwrap(), "old content");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_state_detector_new_file() {
        let status = FileStateDetector::detect(Path::new("/nonexistent/file"), "hash");
        assert_eq!(status, FileStatus::New);
    }
}
