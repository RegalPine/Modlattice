//! 文件写入器（MLT-08-04 §11、ARCH-009 §8、ARCH-010 §5.3）。
//!
//! ## 与 B01 旧实现的四点根本差异（B06 第 6~8 条）
//!
//! 1. **根约束**：不再接受绝对 `&Path` 调 `std::fs`，而是持有 [`RootedOps`]（生产实现
//!    [`RootedFs`]），所有目标都是**根内相对路径**，符号链接逃逸在内核层被拒。
//! 2. **字节内容**：内容是 `&[u8]`，不是 `&str`。生成的工程文件可能是任意编码，把
//!    它们当字符串会在非 UTF-8 字节上崩溃或悄悄改字节；摘要统一 `ContentDigest::of_bytes`。
//! 3. **显式授权**：覆盖/备份也先过 [`WriteGrant`]（Ownership + 可信旧摘要 + 审批），
//!    `EXPLICIT_OVERWRITE`/`BACKUP_THEN_OVERWRITE` 不能绕过 Ownership。
//! 4. **Hybrid 区域**：共享文件只替换标记界定的生成区，保留用户区字节；标记缺失/重复/
//!    生成区被编辑一律报冲突，绝不整文件覆盖。

use std::path::{Path, PathBuf};

use modlattice_kernel::{ContentDigest, DomainResult};

use crate::error::GenerationFailure;
use crate::io::{RootedFs, RootedOps, TargetKind};

/// 覆盖策略（ARCH-009 §8.2，5 种）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverwritePolicy {
    /// 安全更新（默认）：只更新生成器拥有且旧摘要可信的文件。
    SafeUpdate,
    /// 显式覆盖：覆盖已有文件，但必须先获得授权/审批。
    ExplicitOverwrite,
    /// 跳过已存在。
    SkipExisting,
    /// 备份后覆盖：真正保存原始字节并校验摘要，失败不继续。
    BackupThenOverwrite,
    /// 始终创建新文件：目标存在即失败，绝不覆盖。
    AlwaysCreateNew,
}

impl OverwritePolicy {
    /// 默认策略（ARCH-009 §8.2：默认 SAFE_UPDATE，EXPLICIT_OVERWRITE ≠ 默认）。
    #[must_use]
    pub fn default_policy() -> Self {
        Self::SafeUpdate
    }

    /// 从文本解析。
    #[must_use]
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
    /// 已修改。
    Modified,
    /// 冲突（保留现场，未写入）。
    Conflict,
    /// 跳过。
    Skipped,
}

/// 写入归属决策类（B06 第 6 条，三类）。
///
/// 这是**写侧**的精简口径，由 5 类治理口径（`WorkspaceFileOwnership`）折叠而来：
/// `SHARED → Hybrid`；`CONFIGURATION_MANAGED`/`EXTERNAL → UserOwned`（默认禁写）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOwnership {
    /// 生成器拥有：旧摘要一致时可更新。
    Generated,
    /// 用户拥有：默认禁止写。
    UserOwned,
    /// 混合：只更新标记界定的生成区，保留用户区字节。
    Hybrid,
}

/// Hybrid 生成区标记（B06 第 6 条：唯一、明确的成对标记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HybridRegion {
    /// 生成区起始标记（独占一行）。
    pub begin: String,
    /// 生成区结束标记（独占一行）。
    pub end: String,
}

/// 写入授权（B06 第 8 条：ExplicitOverwrite/BackupThenOverwrite 也先过授权与审批）。
#[derive(Debug, Clone)]
pub struct WriteGrant {
    /// 归属类别。
    pub ownership: WriteOwnership,
    /// 上次生成时（Generated 整文件 / Hybrid 生成区）的可信摘要；更新已存在文件前
    /// 必须与磁盘现状一致，否则视为被外部编辑 → 冲突。
    pub trusted_digest: Option<String>,
    /// 是否已获得显式授权/审批。覆盖用户内容（EXPLICIT/BACKUP 且非 Generated）必须为真。
    pub approved: bool,
    /// Hybrid 生成区标记；仅 `Hybrid` 需要，其它类别忽略。
    pub region: Option<HybridRegion>,
}

impl WriteGrant {
    /// 生成器拥有的普通授权（用于新建与 SAFE_UPDATE 常规路径）。
    #[must_use]
    pub fn generated(trusted_digest: Option<String>) -> Self {
        Self {
            ownership: WriteOwnership::Generated,
            trusted_digest,
            approved: true,
            region: None,
        }
    }
}

/// 文件状态检测器（相对根）。
pub struct FileStateDetector;

impl FileStateDetector {
    /// 用给定磁盘现状字节与期望摘要比较。
    #[must_use]
    pub fn compare(current: Option<&[u8]>, expected_hash: &str) -> FileStatus {
        match current {
            None => FileStatus::New,
            Some(bytes) => {
                if ContentDigest::of_bytes(bytes).to_hex() == expected_hash {
                    FileStatus::Unchanged
                } else {
                    FileStatus::Modified
                }
            }
        }
    }
}

/// 写入结果。
#[derive(Debug)]
pub struct WriteResult {
    /// 相对根的目标路径。
    pub path: PathBuf,
    /// 文件状态。
    pub status: FileStatus,
    /// 内容摘要（sha256 hex，`ContentDigest::of_bytes`）。
    pub content_hash: String,
    /// 若为备份，备份文件的相对路径。
    pub backup_path: Option<PathBuf>,
}

/// 根约束的原子写入器。
pub struct ArtifactWriter<'a> {
    ops: &'a dyn RootedOps,
}

impl<'a> ArtifactWriter<'a> {
    /// 绑定一个根约束操作集（生产用 [`RootedFs`]）。
    #[must_use]
    pub fn new(ops: &'a RootedFs) -> Self {
        Self { ops }
    }

    /// 用于故障注入的构造（测试专用接缝）。
    #[must_use]
    pub fn with_ops(ops: &'a dyn RootedOps) -> Self {
        Self { ops }
    }

    /// 原子写入（相对根）。fail-closed：任何必需检查失败都不改动目标，保留现场。
    ///
    /// # Errors
    ///
    /// 目标越界、为符号链接/目录/非常规文件、缺授权、Ownership 冲突、备份失败、
    /// 写前被外部编辑、Hybrid 标记缺失/重复/生成区被编辑时返回错误。
    pub fn write(
        &self,
        target: &Path,
        content: &[u8],
        policy: OverwritePolicy,
        grant: &WriteGrant,
    ) -> DomainResult<WriteResult> {
        let content_hash = ContentDigest::of_bytes(content).to_hex();

        let kind = self
            .ops
            .kind(target)
            .map_err(|e| Self::write_error(format!("读取目标形态失败：{e}")))?;
        match kind {
            // 悬空符号链接也归此列：不是 Missing，不能被当成新文件覆盖（B01 已定口径）。
            TargetKind::Symlink => {
                return Err(Self::write_error("目标是符号链接，拒绝写入（保留链接）"));
            }
            TargetKind::Directory => {
                return Err(Self::write_error("目标是目录，不是普通文件，拒绝写入"));
            }
            TargetKind::Other => {
                return Err(Self::write_error(
                    "目标不是普通文件（FIFO/socket/设备），拒绝写入",
                ));
            }
            TargetKind::Missing | TargetKind::File => {}
        }

        let existing = if kind == TargetKind::File {
            self.ops
                .read(target)
                .map_err(|e| Self::write_error(format!("读取目标失败：{e}")))?
        } else {
            None
        };

        match policy {
            OverwritePolicy::AlwaysCreateNew => {
                if existing.is_some() {
                    return Err(Self::write_error("新建策略：目标已存在，不写"));
                }
                self.commit_new(target, content, content_hash)
            }
            OverwritePolicy::SkipExisting => match &existing {
                Some(_) => Ok(WriteResult {
                    path: target.to_path_buf(),
                    status: FileStatus::Skipped,
                    content_hash,
                    backup_path: None,
                }),
                None => self.commit_new(target, content, content_hash),
            },
            OverwritePolicy::SafeUpdate => match &existing {
                None => self.commit_new(target, content, content_hash),
                Some(current) => {
                    if ContentDigest::of_bytes(current).to_hex() == content_hash {
                        return Ok(WriteResult {
                            path: target.to_path_buf(),
                            status: FileStatus::Unchanged,
                            content_hash,
                            backup_path: None,
                        });
                    }
                    // SAFE_UPDATE 必须确认是生成器拥有且旧摘要可信——改枚举名绕不过去。
                    self.authorize_update(grant, current, target, content, None)
                }
            },
            OverwritePolicy::ExplicitOverwrite | OverwritePolicy::BackupThenOverwrite => {
                match &existing {
                    None => self.commit_new(target, content, content_hash),
                    Some(current) => {
                        if ContentDigest::of_bytes(current).to_hex() == content_hash {
                            return Ok(WriteResult {
                                path: target.to_path_buf(),
                                status: FileStatus::Unchanged,
                                content_hash,
                                backup_path: None,
                            });
                        }
                        // 覆盖用户内容必须先过授权/审批（B06 第 8 条）。
                        if grant.ownership != WriteOwnership::Generated && !grant.approved {
                            return Err(Self::write_error(format!(
                                "{policy:?} 覆盖非生成器拥有的文件缺少审批授权，拒绝",
                            )));
                        }
                        let backup = if policy == OverwritePolicy::BackupThenOverwrite {
                            Some(self.backup(target, current)?)
                        } else {
                            None
                        };
                        self.authorize_update(grant, current, target, content, backup)
                    }
                }
            }
        }
    }

    /// 校验授权 + Hybrid 区域 + 写前复检，然后原子替换。
    fn authorize_update(
        &self,
        grant: &WriteGrant,
        current: &[u8],
        target: &Path,
        content: &[u8],
        backup_path: Option<PathBuf>,
    ) -> DomainResult<WriteResult> {
        let final_bytes: Vec<u8> = match grant.ownership {
            WriteOwnership::UserOwned => {
                // 用户拥有：除非显式审批，否则禁写。此处已被上层审批拦下，若到这仍
                // UserOwned 且未审批则拒绝。
                if !grant.approved {
                    return Err(Self::write_error("UserOwned 文件未获审批，禁止覆盖"));
                }
                content.to_vec()
            }
            WriteOwnership::Generated => {
                // 生成器拥有：旧摘要必须与磁盘现状一致，否则视为被外部编辑。
                if grant.trusted_digest.as_deref()
                    != Some(ContentDigest::of_bytes(current).to_hex().as_str())
                {
                    return Err(Self::write_error(
                        "旧摘要与磁盘现状不符，疑似被外部编辑，保留现场",
                    ));
                }
                content.to_vec()
            }
            WriteOwnership::Hybrid => self.splice_hybrid_region(grant, current, content)?,
        };

        // 写前复检（recheck）：到 rename 之间目标可能被非协作进程改动。
        self.recheck_unchanged(target, current)?;

        let final_hash = ContentDigest::of_bytes(&final_bytes).to_hex();
        self.commit_over(target, &final_bytes)?;
        Ok(WriteResult {
            path: target.to_path_buf(),
            status: FileStatus::Modified,
            // 报告写回磁盘的整文件最终摘要：Generated/UserOwned 时等于 content_hash，
            // Hybrid 时是「用户区 + 新生成区」合并后的整文件摘要。
            content_hash: final_hash,
            backup_path,
        })
    }

    /// Hybrid：只替换成对标记之间的生成区，保留标记外的用户字节。
    fn splice_hybrid_region(
        &self,
        grant: &WriteGrant,
        current: &[u8],
        new_region: &[u8],
    ) -> DomainResult<Vec<u8>> {
        let region = grant.region.as_ref().ok_or_else(|| {
            Self::write_error("Hybrid 归属缺少生成区标记，无法定位生成区（标记缺失）")
        })?;
        let text = std::str::from_utf8(current)
            .map_err(|_| Self::write_error("Hybrid 目标非 UTF-8，无法安全定位生成区标记"))?;

        let begin_count = text.matches(&region.begin).count();
        let end_count = text.matches(&region.end).count();
        if begin_count != 1 || end_count != 1 {
            return Err(Self::write_error(format!(
                "生成区标记必须各出现一次（begin={begin_count}, end={end_count}），疑似重复/缺失"
            )));
        }
        let begin_at = text.find(&region.begin).unwrap_or_default();
        let begin_body = begin_at + region.begin.len();
        let end_at = text.find(&region.end).unwrap_or_default();
        if end_at < begin_body {
            return Err(Self::write_error(
                "生成区结束标记位于起始标记之前，标记错位",
            ));
        }
        let old_region = &text[begin_body..end_at];
        // 区域基线摘要：上次生成区内容必须与 trusted_digest 一致。
        if grant.trusted_digest.as_deref()
            != Some(
                ContentDigest::of_bytes(old_region.as_bytes())
                    .to_hex()
                    .as_str(),
            )
        {
            return Err(Self::write_error(
                "生成区已被编辑，与区域基线摘要不符，报告冲突（不覆盖用户改动）",
            ));
        }
        let new_region_str = std::str::from_utf8(new_region)
            .map_err(|_| Self::write_error("新生成区内容非 UTF-8"))?;
        let mut out = String::with_capacity(text.len());
        out.push_str(&text[..begin_body]);
        out.push_str(new_region_str);
        out.push_str(&text[end_at..]);
        Ok(out.into_bytes())
    }

    /// 真正保存原始字节到备份并校验摘要；失败即中止（不继续覆盖）。
    fn backup(&self, target: &Path, original: &[u8]) -> DomainResult<PathBuf> {
        let backup = RootedFs::sibling_temp(target, "backup")
            .map_err(|e| Self::write_error(format!("生成备份路径失败：{e}")))?;
        self.ops
            .create_new(&backup, original)
            .map_err(|e| Self::write_error(format!("写入备份失败：{e}")))?;
        let read_back = self
            .ops
            .read(&backup)
            .map_err(|e| Self::write_error(format!("回读备份失败：{e}")))?
            .ok_or_else(|| Self::write_error("备份写入后消失"))?;
        if ContentDigest::of_bytes(&read_back) != ContentDigest::of_bytes(original) {
            return Err(Self::write_error("备份摘要不匹配，中止覆盖"));
        }
        Ok(backup)
    }

    /// rename 前再次读取目标并比对，捕获非协作进程的外部编辑。
    fn recheck_unchanged(&self, target: &Path, expected: &[u8]) -> DomainResult<()> {
        let now = self
            .ops
            .read(target)
            .map_err(|e| Self::write_error(format!("写前回读失败：{e}")))?;
        if now.as_deref() != Some(expected) {
            return Err(Self::write_error("写前目标已被外部修改，保留现场"));
        }
        Ok(())
    }

    /// 新建：create_dir_all + create_new（独占，绝不截断）。
    fn commit_new(
        &self,
        target: &Path,
        content: &[u8],
        content_hash: String,
    ) -> DomainResult<WriteResult> {
        self.ensure_parent(target)?;
        self.ops
            .create_new(target, content)
            .map_err(|e| Self::write_error(format!("独占写入失败：{e}")))?;
        let _ = self.ops.sync_root();
        Ok(WriteResult {
            path: target.to_path_buf(),
            status: FileStatus::New,
            content_hash,
            backup_path: None,
        })
    }

    /// 更新：唯一临时文件 → create_new → 同句柄 rename 覆盖。
    fn commit_over(&self, target: &Path, bytes: &[u8]) -> DomainResult<()> {
        self.ensure_parent(target)?;
        let temp = RootedFs::sibling_temp(target, "tmp")
            .map_err(|e| Self::write_error(format!("生成临时路径失败：{e}")))?;
        self.ops
            .create_new(&temp, bytes)
            .map_err(|e| Self::write_error(format!("写入临时文件失败：{e}")))?;
        match self.ops.rename(&temp, target) {
            Ok(()) => {
                let _ = self.ops.sync_root();
                Ok(())
            }
            Err(e) => {
                // rename 失败：清理临时文件，保留原目标现场。
                let _ = self.ops.remove_file(&temp);
                Err(Self::write_error(format!("重命名发布失败：{e}")))
            }
        }
    }

    fn ensure_parent(&self, target: &Path) -> DomainResult<()> {
        if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
            self.ops
                .create_dir_all(parent)
                .map_err(|e| Self::write_error(format!("创建父目录失败：{e}")))?;
        }
        Ok(())
    }

    fn write_error(message: impl Into<String>) -> modlattice_kernel::DomainError {
        GenerationFailure::WriteConflict.error("ArtifactWriter", message)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::io::RootedFs;

    fn rooted(dir: &Path) -> RootedFs {
        RootedFs::open(dir).unwrap()
    }

    fn gen_grant() -> WriteGrant {
        WriteGrant::generated(None)
    }

    #[test]
    fn default_policy_is_safe_update() {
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
    fn creates_new_file_with_byte_digest() {
        let dir = tempfile::tempdir().unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        let r = w
            .write(
                Path::new("src/main.rs"),
                b"fn main() {}",
                OverwritePolicy::SafeUpdate,
                &gen_grant(),
            )
            .unwrap();
        assert_eq!(r.status, FileStatus::New);
        assert_eq!(
            r.content_hash,
            ContentDigest::of_bytes(b"fn main() {}").to_hex()
        );
        assert_eq!(
            fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
            b"fn main() {}"
        );
    }

    #[test]
    fn safe_update_requires_matching_trusted_digest() {
        let dir = tempfile::tempdir().unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        let target = Path::new("gen.txt");
        fs.create_new(target, b"first").unwrap();
        // 无 trusted_digest → 拒绝，保留现场
        let err = w
            .write(target, b"second", OverwritePolicy::SafeUpdate, &gen_grant())
            .unwrap_err();
        assert!(err.message.contains("旧摘要"));
        assert_eq!(fs.read(target).unwrap().unwrap(), b"first");
        // 正确 trusted_digest → 更新成功
        let grant = WriteGrant::generated(Some(ContentDigest::of_bytes(b"first").to_hex()));
        let r = w
            .write(target, b"second", OverwritePolicy::SafeUpdate, &grant)
            .unwrap();
        assert_eq!(r.status, FileStatus::Modified);
        assert_eq!(fs.read(target).unwrap().unwrap(), b"second");
    }

    #[test]
    fn explicit_overwrite_requires_approval_for_user_owned() {
        let dir = tempfile::tempdir().unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        let target = Path::new("user.toml");
        fs.create_new(target, b"user").unwrap();
        let unapproved = WriteGrant {
            ownership: WriteOwnership::UserOwned,
            trusted_digest: None,
            approved: false,
            region: None,
        };
        let err = w
            .write(
                target,
                b"gen",
                OverwritePolicy::ExplicitOverwrite,
                &unapproved,
            )
            .unwrap_err();
        assert!(err.message.contains("审批"));
        assert_eq!(fs.read(target).unwrap().unwrap(), b"user");
    }

    #[test]
    fn hybrid_preserves_user_region_and_rejects_edited_generated_region() {
        let dir = tempfile::tempdir().unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        let target = Path::new("hybrid.rs");
        let begin = "// <gen>";
        let end = "// </gen>";
        let old_region = "GENERATED_A";
        let file = format!("user head\n{begin}{old_region}{end}\nuser tail\n");
        fs.create_new(target, file.as_bytes()).unwrap();
        let grant = WriteGrant {
            ownership: WriteOwnership::Hybrid,
            trusted_digest: Some(ContentDigest::of_bytes(old_region.as_bytes()).to_hex()),
            approved: true,
            region: Some(HybridRegion {
                begin: begin.to_string(),
                end: end.to_string(),
            }),
        };
        let r = w
            .write(target, b"GENERATED_B", OverwritePolicy::SafeUpdate, &grant)
            .unwrap();
        assert_eq!(r.status, FileStatus::Modified);
        let after = String::from_utf8(fs.read(target).unwrap().unwrap()).unwrap();
        assert!(
            after.contains("user head")
                && after.contains("GENERATED_B")
                && after.contains("user tail")
        );
        // 生成区被用户编辑后，trusted_digest 不再匹配 → 冲突
        let stale = WriteGrant {
            trusted_digest: Some("wrong".into()),
            ..grant
        };
        assert!(
            w.write(target, b"GENERATED_C", OverwritePolicy::SafeUpdate, &stale)
                .unwrap_err()
                .message
                .contains("生成区已被编辑")
        );
    }

    #[test]
    fn always_create_new_rejects_existing_target() {
        let dir = tempfile::tempdir().unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        let target = Path::new("dup.txt");
        fs.create_new(target, b"orig").unwrap();
        assert!(
            w.write(
                target,
                b"new",
                OverwritePolicy::AlwaysCreateNew,
                &gen_grant()
            )
            .is_err()
        );
        assert_eq!(fs.read(target).unwrap().unwrap(), b"orig");
    }

    #[test]
    fn symlink_target_is_rejected_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let victim = outside.path().join("victim.txt");
        std::fs::write(&victim, b"do not touch").unwrap();
        std::os::unix::fs::symlink(&victim, dir.path().join("link.txt")).unwrap();
        let fs = rooted(dir.path());
        let w = ArtifactWriter::new(&fs);
        assert!(
            w.write(
                Path::new("link.txt"),
                b"x",
                OverwritePolicy::AlwaysCreateNew,
                &gen_grant()
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&victim).unwrap(), b"do not touch");
    }
}
