//! 内容寻址目录（ADR-014 存储布局；MLT-IMPL-06 §9.3 的「明确的写入与恢复协议」）。
//!
//! ## 布局
//!
//! ```text
//! <data_dir>/content/
//! ├── 3f/3f2b…（64 位十六进制摘要去掉前两位后的余串）
//! └── a1/a1c8…
//! ```
//!
//! 两位前缀分桶是为了避免单目录内百万文件在 Darwin/Linux 上的一致退化；键就是
//! [`ContentDigest`]，因此**不存在**「文件名与内容不符」的合法状态——写前必校验
//! `of_bytes(bytes) == digest`，不符即拒绝（否则 §15 第 11 项的损坏识别会被自我满足）。
//!
//! ## 落地原子性
//!
//! 写入 = 同目录临时文件 → `flush` → `rename`。POSIX 下同文件系统 `rename` 是原子的，
//! 因此读者只会看到「不存在」或「完整内容」两种状态，不会有半截文件。
//! 临时文件与目标同目录，跨设备 rename 的失败模式被排除。
//!
//! ## 不提供删除
//!
//! 不可变内容的清理属存储治理（GC），不属领域端口：一旦端口提供 `delete`，
//! 「已提交修订的内容被删」就会从异常变成可编程的常规操作。阶段 1 无 GC，已登记缺口。

use std::path::{Path, PathBuf};

use modlattice_kernel::ContentDigest;
use modlattice_repository::{AssetKind, ContentStore, RepositoryError, RepositoryResult};

/// 内容对象根目录。
#[derive(Debug, Clone)]
pub struct ContentDir {
    root: PathBuf,
}

impl ContentDir {
    /// 指向 `<data_dir>/content`。
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// 根目录。
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 摘要对应的对象路径（两位前缀分桶）。
    pub fn path_for(&self, digest: &ContentDigest) -> PathBuf {
        let hex = digest.to_hex();
        let (prefix, rest) = hex.split_at(2);
        self.root.join(prefix).join(rest)
    }

    /// 原子落地一个内容对象。
    ///
    /// 已存在同键对象时：内容一致 → 幂等成功；不一致 → `IntegrityViolation`
    /// （同一摘要对应不同字节意味着哈希冲突或目录被手工篡改，绝不能静默覆盖）。
    pub fn put(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()> {
        self.verify(digest, bytes)?;
        let target = self.path_for(digest);
        let dir = target.parent().ok_or_else(|| {
            RepositoryError::integrity(AssetKind::Model, digest.to_hex(), "内容路径无父目录")
        })?;
        std::fs::create_dir_all(dir)
            .map_err(|error| RepositoryError::storage(format!("内容分桶目录不可建：{error}")))?;
        if target.exists() {
            let existing = std::fs::read(&target).map_err(|error| {
                RepositoryError::storage(format!("已存在的内容对象不可读：{error}"))
            })?;
            if existing == bytes {
                return Ok(());
            }
            return Err(RepositoryError::integrity(
                AssetKind::Model,
                digest.to_hex(),
                "同一摘要对应不同字节，内容目录已被篡改",
            ));
        }
        // 临时名带进程号与递增序号，避免并发同键写入互相截断。
        let tmp = dir.join(format!(
            ".{}.{}.{}.tmp",
            digest.to_hex(),
            std::process::id(),
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        {
            use std::io::Write as _;
            let mut file = std::fs::File::create(&tmp)
                .map_err(|error| RepositoryError::storage(format!("临时内容文件：{error}")))?;
            file.write_all(bytes)
                .map_err(|error| RepositoryError::storage(format!("临时内容写入：{error}")))?;
            // 掉电语义留待后续阶段验证（计划 §范围外与风险已登记），此处至少保证
            // rename 前数据已交给内核。
            file.sync_all()
                .map_err(|error| RepositoryError::storage(format!("临时内容 sync：{error}")))?;
        }
        std::fs::rename(&tmp, &target).map_err(|error| {
            let _ = std::fs::remove_file(&tmp);
            RepositoryError::storage(format!("内容对象 rename 失败：{error}"))
        })
    }

    /// 读取内容对象；不存在返回 `None`（缺失是一致性检测的输入，不是错误）。
    pub fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>> {
        let path = self.path_for(digest);
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(RepositoryError::storage(format!("内容对象不可读：{error}"))),
        }
    }

    /// 对象是否存在。
    pub fn exists(&self, digest: &ContentDigest) -> bool {
        self.path_for(digest).exists()
    }

    /// 目录内遗留的临时文件（恢复巡检用：孤儿 tmp 不影响领域事实，但应被清理）。
    pub fn leftover_temporaries(&self) -> RepositoryResult<Vec<PathBuf>> {
        let mut out = Vec::new();
        if !self.root.exists() {
            return Ok(out);
        }
        let buckets = std::fs::read_dir(&self.root)
            .map_err(|error| RepositoryError::storage(format!("内容目录不可枚举：{error}")))?;
        for bucket in buckets {
            let bucket = bucket
                .map_err(|error| RepositoryError::storage(format!("内容分桶不可读：{error}")))?;
            if !bucket.path().is_dir() {
                continue;
            }
            for entry in std::fs::read_dir(bucket.path())
                .map_err(|error| RepositoryError::storage(format!("分桶不可枚举：{error}")))?
            {
                let entry = entry
                    .map_err(|error| RepositoryError::storage(format!("条目不可读：{error}")))?;
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.starts_with('.') && name.ends_with(".tmp") {
                    out.push(entry.path());
                }
            }
        }
        out.sort();
        Ok(out)
    }

    fn verify(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()> {
        let computed = ContentDigest::of_bytes(bytes);
        if computed != *digest {
            return Err(RepositoryError::integrity(
                AssetKind::Model,
                digest.to_hex(),
                format!(
                    "字节与摘要不符，拒绝登记为不可变内容（实际 {}）",
                    computed.to_hex()
                ),
            ));
        }
        Ok(())
    }
}

static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl ContentStore for ContentDir {
    fn put(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()> {
        ContentDir::put(self, digest, bytes)
    }

    fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>> {
        ContentDir::get(self, digest)
    }

    fn exists(&self, digest: &ContentDigest) -> RepositoryResult<bool> {
        Ok(ContentDir::exists(self, digest))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn temp_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "modlattice-content-{tag}-{}-{}",
            std::process::id(),
            EntityId::now_v7().to_text()
        ))
    }

    #[test]
    fn digest_mismatch_is_refused_before_write() {
        let root = temp_root("mismatch");
        let dir = ContentDir::new(root.clone());
        let bytes = b"canonical payload".to_vec();
        let wrong = ContentDigest::of_bytes(b"some other payload");
        let error = dir.put(&wrong, &bytes).expect_err("摘要不符必须拒绝");
        assert_eq!(error.as_str(), "IntegrityViolation");
        assert!(!dir.exists(&wrong), "被拒写入不得留下对象");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn two_char_bucket_and_round_trip() {
        let root = temp_root("bucket");
        let dir = ContentDir::new(root.clone());
        let bytes = b"{\"a\":1}".to_vec();
        let digest = ContentDigest::of_bytes(&bytes);
        dir.put(&digest, &bytes).unwrap();
        let path = dir.path_for(&digest);
        assert_eq!(
            path.parent().unwrap().file_name().unwrap(),
            &digest.to_hex()[..2]
        );
        assert_eq!(dir.get(&digest).unwrap().as_deref(), Some(bytes.as_slice()));
        assert!(dir.exists(&digest));
        // 幂等重写成功，且不产生临时残留。
        dir.put(&digest, &bytes).unwrap();
        assert!(dir.leftover_temporaries().unwrap().is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_object_is_none_not_error() {
        let root = temp_root("missing");
        let dir = ContentDir::new(root.clone());
        let absent = ContentDigest::of_bytes(b"never written");
        assert_eq!(dir.get(&absent).unwrap(), None);
        assert!(!dir.exists(&absent));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn same_digest_different_bytes_is_integrity_violation() {
        let root = temp_root("tamper");
        let dir = ContentDir::new(root.clone());
        let bytes = b"first".to_vec();
        let digest = ContentDigest::of_bytes(&bytes);
        dir.put(&digest, &bytes).unwrap();
        // 强行以正确摘要之外的字节触碰同一路径（模拟目录被外部改写）。
        std::fs::write(dir.path_for(&digest), b"tampered").unwrap();
        let error = dir.put(&digest, &bytes).expect_err("同键不同内容必须报错");
        assert_eq!(error.as_str(), "IntegrityViolation");
        std::fs::remove_dir_all(&root).ok();
    }
}
