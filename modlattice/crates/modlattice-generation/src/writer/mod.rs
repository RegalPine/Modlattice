//! 文件写入器（MLT-08-04 §11、ARCH-009 §8）。
//!
//! ## 原子写入 5 步
//!
//! 1. 写入临时文件。
//! 2. 计算内容哈希。
//! 3. 比较目标是否变化。
//! 4. 重命名临时文件到目标。
//! 5. 记录 journal 条目。

use std::io::Write;
use std::path::{Path, PathBuf};

use modlattice_kernel::{ContentDigest, EntityId};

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
        ContentDigest::of_bytes(content.as_bytes()).to_hex()
    }
}

/// 原子文件写入器。
pub struct ArtifactWriter;

// 私有 I/O 接缝仅用于确定性故障注入；宿主不能替换生产文件操作。
trait WriteOperations {
    fn write_new_file(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()>;
}

struct DiskOperations;

impl WriteOperations for DiskOperations {
    fn write_new_file(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }
}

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
        Self::write_atomic_with(target, content, policy, &DiskOperations)
    }

    fn write_atomic_with(
        target: &Path,
        content: &str,
        policy: OverwritePolicy,
        operations: &dyn WriteOperations,
    ) -> modlattice_kernel::DomainResult<WriteResult> {
        let content_hash = Self::hash_content(content);

        let metadata = match std::fs::symlink_metadata(target) {
            Ok(metadata) => Some(metadata),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(Self::write_error(format!("读取目标元数据失败：{e}"))),
        };
        if metadata.as_ref().is_some_and(|m| !m.file_type().is_file()) {
            return Err(Self::write_error("目标不是普通文件，拒绝写入"));
        }
        let existing = if metadata.is_some() {
            if policy == OverwritePolicy::AlwaysCreateNew {
                return Err(Self::write_error("新建目标已存在，拒绝覆盖"));
            }
            if policy == OverwritePolicy::SkipExisting {
                return Ok(WriteResult {
                    path: target.to_path_buf(),
                    status: FileStatus::Skipped,
                    content_hash,
                });
            }
            Some(
                std::fs::read(target)
                    .map_err(|e| Self::write_error(format!("读取目标失败：{e}")))?,
            )
        } else {
            None
        };
        if existing.as_deref() == Some(content.as_bytes()) {
            return Ok(WriteResult {
                path: target.to_path_buf(),
                status: FileStatus::Unchanged,
                content_hash,
            });
        }
        if existing.is_some() && policy == OverwritePolicy::SafeUpdate {
            return Err(Self::write_error(
                "SAFE_UPDATE 缺少可信旧摘要及 Ownership，拒绝覆盖",
            ));
        }
        let status = if existing.is_some() {
            FileStatus::Modified
        } else {
            FileStatus::New
        };

        // 1. 写入临时文件
        let temp_path = target.with_extension(format!("tmp-{}", EntityId::now_v7()));
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::error::GenerationFailure::WriteConflict
                    .error("ArtifactWriter", format!("failed to create dir: {e}"))
            })?;
        }
        operations
            .write_new_file(&temp_path, content.as_bytes())
            .map_err(|e| Self::write_error(format!("独占写入临时文件失败：{e}")))?;

        // 2-3. 哈希已在前面计算

        if let Some(original) = &existing {
            if policy == OverwritePolicy::BackupThenOverwrite {
                let backup_path = target.with_extension(format!("backup-{}", EntityId::now_v7()));
                operations
                    .write_new_file(&backup_path, original)
                    .map_err(|e| Self::write_error(format!("写入备份失败：{e}")))?;
                let backup = std::fs::read(&backup_path)
                    .map_err(|e| Self::write_error(format!("回读备份失败：{e}")))?;
                if ContentDigest::of_bytes(&backup) != ContentDigest::of_bytes(original) {
                    return Err(Self::write_error("备份摘要不匹配，拒绝覆盖"));
                }
            }
            let current_metadata = std::fs::symlink_metadata(target)
                .map_err(|e| Self::write_error(format!("写前检查目标失败：{e}")))?;
            if !current_metadata.file_type().is_file() {
                return Err(Self::write_error("写前目标类型发生变化"));
            }
            let current = std::fs::read(target)
                .map_err(|e| Self::write_error(format!("写前回读失败：{e}")))?;
            if &current != original {
                return Err(Self::write_error("写前目标已被修改，保留现场"));
            }
            // 外部非协作写者的检查与 rename 间仍有竞态；工程级恢复由 Workspace 承接。
            operations
                .rename(&temp_path, target)
                .map_err(|e| Self::write_error(format!("重命名失败：{e}")))?;
        } else {
            // 同文件系统 hard_link 只创建不存在的目标，防止并发新建退化为覆盖。
            std::fs::hard_link(&temp_path, target)
                .map_err(|e| Self::write_error(format!("发布新文件失败：{e}")))?;
            std::fs::remove_file(&temp_path)
                .map_err(|e| Self::write_error(format!("文件已发布，但清理临时文件失败：{e}")))?;
        }

        Ok(WriteResult {
            path: target.to_path_buf(),
            status,
            content_hash,
        })
    }

    fn hash_content(content: &str) -> String {
        ContentDigest::of_bytes(content.as_bytes()).to_hex()
    }

    fn write_error(message: impl Into<String>) -> modlattice_kernel::DomainError {
        crate::error::GenerationFailure::WriteConflict.error("ArtifactWriter", message)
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

    struct FaultOperations {
        fail_backup: bool,
        rename_attempted: std::sync::atomic::AtomicBool,
    }

    impl WriteOperations for FaultOperations {
        fn write_new_file(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
            if self.fail_backup
                && path
                    .extension()
                    .is_some_and(|ext| ext.to_string_lossy().starts_with("backup-"))
            {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "备份故障夹具",
                ));
            }
            DiskOperations.write_new_file(path, bytes)
        }

        fn rename(&self, _from: &Path, _to: &Path) -> std::io::Result<()> {
            self.rename_attempted
                .store(true, std::sync::atomic::Ordering::SeqCst);
            Err(std::io::Error::other("rename 故障夹具"))
        }
    }

    #[test]
    fn backup_failure_never_attempts_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("original.txt");
        fs::write(&target, b"original").unwrap();
        let operations = FaultOperations {
            fail_backup: true,
            rename_attempted: false.into(),
        };
        let error = ArtifactWriter::write_atomic_with(
            &target,
            "new",
            OverwritePolicy::BackupThenOverwrite,
            &operations,
        )
        .unwrap_err();
        assert!(error.to_string().contains("备份故障夹具"));
        assert!(
            !operations
                .rename_attempted
                .load(std::sync::atomic::Ordering::SeqCst)
        );
        assert_eq!(fs::read(&target).unwrap(), b"original");
    }

    #[test]
    fn rename_failure_preserves_original_and_verified_backup() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("original.txt");
        fs::write(&target, [0xff, 0, 0xfe]).unwrap();
        let operations = FaultOperations {
            fail_backup: false,
            rename_attempted: false.into(),
        };
        let error = ArtifactWriter::write_atomic_with(
            &target,
            "new",
            OverwritePolicy::BackupThenOverwrite,
            &operations,
        )
        .unwrap_err();
        assert!(error.to_string().contains("rename 故障夹具"));
        assert!(
            operations
                .rename_attempted
                .load(std::sync::atomic::Ordering::SeqCst)
        );
        assert_eq!(fs::read(&target).unwrap(), [0xff, 0, 0xfe]);
        let backup = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| {
                p.extension()
                    .is_some_and(|ext| ext.to_string_lossy().starts_with("backup-"))
            })
            .unwrap();
        assert_eq!(fs::read(backup).unwrap(), [0xff, 0, 0xfe]);
    }

    #[test]
    fn file_state_detector_new_file() {
        let status = FileStateDetector::detect(Path::new("/nonexistent/file"), "hash");
        assert_eq!(status, FileStatus::New);
    }
}
