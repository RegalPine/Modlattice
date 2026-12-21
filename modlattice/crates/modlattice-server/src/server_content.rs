//! 服务端内容存储（B10 §349 实现项 6、§354「内容与文件访问不交叉」、ADR-014 内容寻址）。
//!
//! Server 使用**本机文件存储**（不强制对象存储）：内容对象落在 `<content_root>/<tenant>/<project>/content/`
//! 这一 **tenant／project 隔离根**之下，与 [`crate::server_workspace::ServerWorkspace`] 的隔离路径同源。
//! 键为 [`ContentDigest`]（SHA-256，64 位小写十六进制），两位前缀分桶，写入用「同目录临时文件
//! → `flush` → `rename`」保证单文件原子落地；写前必校验 `of_bytes(bytes) == digest`，不符即拒。
//!
//! 因每个 [`ServerContentStore`] 绑定一个租户/项目隔离根，A 租户的摘要键无法解析到 B 租户的
//! 目录——内容级跨租户不可达由路径隔离强制（与数据库 RLS 同构，呼应 §354）。阶段 1 无 GC，
//! 端口只提供 put／get／exists（不可变内容集合的清理属存储治理）。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_kernel::ContentDigest;
use modlattice_repository::{AssetKind, ContentStore, RepositoryError, RepositoryResult};

use crate::server_workspace::ServerWorkspace;

/// 隔离根内内容目录段名（`<isolated_path>/content`）。
const CONTENT_DIR: &str = "content";

/// 绑定单一 tenant／project 隔离根的内容寻址存储。
#[derive(Debug, Clone)]
pub struct ServerContentStore {
    root: PathBuf,
}

impl ServerContentStore {
    /// 从 workspace 派生租户/项目隔离的内容根 `<isolated_path>/content`。
    #[must_use]
    pub fn for_workspace(workspace: &ServerWorkspace) -> Self {
        Self {
            root: workspace.isolated_path().join(CONTENT_DIR),
        }
    }

    /// 直接指定内容根目录。
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// 内容根目录。
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// 摘要对应的对象路径（两位前缀分桶；键即摘要，故无路径穿越面）。
    #[must_use]
    pub fn path_for(&self, digest: &ContentDigest) -> PathBuf {
        let hex = digest.to_hex();
        let (prefix, rest) = hex.split_at(2);
        self.root.join(prefix).join(rest)
    }

    /// 原子落地一个内容对象。
    ///
    /// 已存在同键对象：内容一致→幂等成功；不一致→`IntegrityViolation`（同摘要对应不同字节
    /// 意味着哈希冲突或目录被手工篡改，绝不静默覆盖）。写前校验字节摘要，不符即拒绝。
    ///
    /// # Errors
    ///
    /// 摘要与字节不符或既有对象被篡改返回 [`RepositoryError::IntegrityViolation`]；
    /// 目录创建／写入／rename 等 IO 故障返回 [`RepositoryError::StorageFailure`]。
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
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        {
            use std::io::Write as _;
            let mut file = std::fs::File::create(&tmp)
                .map_err(|error| RepositoryError::storage(format!("临时内容文件：{error}")))?;
            file.write_all(bytes)
                .map_err(|error| RepositoryError::storage(format!("临时内容写入：{error}")))?;
            file.sync_all()
                .map_err(|error| RepositoryError::storage(format!("临时内容 sync：{error}")))?;
        }
        std::fs::rename(&tmp, &target).map_err(|error| {
            let _ = std::fs::remove_file(&tmp);
            RepositoryError::storage(format!("内容对象 rename 失败：{error}"))
        })
    }

    /// 读取内容对象；不存在返回 `None`（缺失是一致性检测的输入，不是错误）。
    ///
    /// # Errors
    ///
    /// 非「不存在」类 IO 故障返回 [`RepositoryError::StorageFailure`]。
    pub fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>> {
        let path = self.path_for(digest);
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(RepositoryError::storage(format!("内容对象不可读：{error}"))),
        }
    }

    /// 对象是否存在。
    #[must_use]
    pub fn exists_at(&self, digest: &ContentDigest) -> bool {
        self.path_for(digest).exists()
    }
}

impl ContentStore for ServerContentStore {
    fn put(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()> {
        ServerContentStore::put(self, digest, bytes)
    }

    fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>> {
        ServerContentStore::get(self, digest)
    }

    fn exists(&self, digest: &ContentDigest) -> RepositoryResult<bool> {
        Ok(ServerContentStore::exists_at(self, digest))
    }
}

impl ServerContentStore {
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

static COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn temp_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "modlattice-server-content-{tag}-{}-{}",
            std::process::id(),
            EntityId::now_v7().to_text()
        ))
    }

    #[test]
    fn roundtrip_bucket_and_idempotent() {
        let root = temp_root("roundtrip");
        let store = ServerContentStore::new(root.join("tenant_a").join("proj").join("content"));
        let bytes = b"{\"a\":1}".to_vec();
        let digest = ContentDigest::of_bytes(&bytes);
        store.put(&digest, &bytes).unwrap();
        // 两位前缀分桶。
        assert_eq!(
            store
                .path_for(&digest)
                .parent()
                .unwrap()
                .file_name()
                .unwrap(),
            &digest.to_hex()[..2]
        );
        assert_eq!(
            store.get(&digest).unwrap().as_deref(),
            Some(bytes.as_slice())
        );
        assert!(store.exists_at(&digest));
        // 幂等重写成功。
        store.put(&digest, &bytes).unwrap();
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn digest_mismatch_refused_and_missing_is_none() {
        let root = temp_root("guards");
        let store = ServerContentStore::new(root.clone());
        let bytes = b"canonical payload".to_vec();
        let wrong = ContentDigest::of_bytes(b"some other payload");
        let error = store.put(&wrong, &bytes).expect_err("摘要不符必须拒绝");
        assert_eq!(error.as_str(), "IntegrityViolation");
        assert!(!store.exists_at(&wrong), "被拒写入不得留下对象");
        let absent = ContentDigest::of_bytes(b"never written");
        assert_eq!(store.get(&absent).unwrap(), None);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn tampered_same_digest_is_integrity_violation() {
        let root = temp_root("tamper");
        let store = ServerContentStore::new(root.clone());
        let bytes = b"first".to_vec();
        let digest = ContentDigest::of_bytes(&bytes);
        store.put(&digest, &bytes).unwrap();
        std::fs::write(store.path_for(&digest), b"tampered").unwrap();
        let error = store
            .put(&digest, &bytes)
            .expect_err("同键不同内容必须报错");
        assert_eq!(error.as_str(), "IntegrityViolation");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn tenant_isolated_roots_do_not_share_objects() {
        let base = temp_root("isolation");
        let ws_a = ServerWorkspace::new(base.clone(), "tenant_a".to_string(), "p1".to_string());
        let ws_b = ServerWorkspace::new(base.clone(), "tenant_b".to_string(), "p1".to_string());
        let store_a = ServerContentStore::for_workspace(&ws_a);
        let store_b = ServerContentStore::for_workspace(&ws_b);
        let bytes = b"secret-of-a".to_vec();
        let digest = ContentDigest::of_bytes(&bytes);
        store_a.put(&digest, &bytes).unwrap();
        // A 写入的摘要键在 B 的隔离根内不可见——内容级跨租户不可达。
        assert!(store_a.exists_at(&digest));
        assert!(!store_b.exists_at(&digest));
        assert_eq!(store_b.get(&digest).unwrap(), None);
        std::fs::remove_dir_all(&base).ok();
    }
}
