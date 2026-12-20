//! 写入器故障注入（B06 第 8~9 条：备份失败、rename 失败、写前外部编辑均拒绝且保留现场）。
//!
//! 通过 `pub trait RootedOps` 接缝注入**真实粒度**故障——私有 `WriteOperations` 做不到
//! 仓外注入，B01 复核已列为缺陷。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::cell::Cell;
use std::io;
use std::path::{Path, PathBuf};

use modlattice_generation::io::{RootedFs, RootedOps, TargetKind};
use modlattice_generation::writer::{ArtifactWriter, OverwritePolicy, WriteGrant, WriteOwnership};
use modlattice_kernel::ContentDigest;

/// 包装 [`RootedFs`] 并按标志注入故障。
struct FaultyOps {
    fs: RootedFs,
    fail_backup: bool,
    fail_rename: bool,
    /// 针对 `watch` 路径：第 2 次及以后的 read 返回被外部改过的字节。
    watch: Option<PathBuf>,
    watch_reads: Cell<u32>,
    edited: &'static [u8],
}

impl FaultyOps {
    fn new(fs: RootedFs) -> Self {
        Self {
            fs,
            fail_backup: false,
            fail_rename: false,
            watch: None,
            watch_reads: Cell::new(0),
            edited: b"EXTERNAL",
        }
    }
}

impl RootedOps for FaultyOps {
    fn kind(&self, relative: &Path) -> io::Result<TargetKind> {
        self.fs.kind(relative)
    }

    fn read(&self, relative: &Path) -> io::Result<Option<Vec<u8>>> {
        let real = self.fs.read(relative)?;
        if self.watch.as_deref() == Some(relative) {
            let n = self.watch_reads.get();
            self.watch_reads.set(n + 1);
            // 首次（existing 检查）返回真实字节；recheck 返回外部改动，触发保留现场。
            if n >= 1 {
                return Ok(Some(self.edited.to_vec()));
            }
        }
        Ok(real)
    }

    fn create_dir_all(&self, relative: &Path) -> io::Result<()> {
        self.fs.create_dir_all(relative)
    }

    fn create_new(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        if self.fail_backup
            && relative
                .file_name()
                .is_some_and(|n| n.to_string_lossy().contains(".backup-"))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "备份故障夹具",
            ));
        }
        self.fs.create_new(relative, bytes)
    }

    fn write_over(&self, relative: &Path, bytes: &[u8]) -> io::Result<()> {
        self.fs.write_over(relative, bytes)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.fail_rename {
            return Err(io::Error::other("rename 故障夹具"));
        }
        self.fs.rename(from, to)
    }

    fn remove_file(&self, relative: &Path) -> io::Result<()> {
        self.fs.remove_file(relative)
    }

    fn sync_root(&self) -> io::Result<()> {
        self.fs.sync_root()
    }
}

fn gen_owned(original: &[u8]) -> WriteGrant {
    WriteGrant {
        ownership: WriteOwnership::Generated,
        trusted_digest: Some(ContentDigest::of_bytes(original).to_hex()),
        approved: true,
        region: None,
    }
}

#[test]
fn backup_failure_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    fs.create_new(Path::new("a.txt"), b"original").unwrap();
    let mut ops = FaultyOps::new(fs);
    ops.fail_backup = true;
    let w = ArtifactWriter::with_ops(&ops);
    let err = w
        .write(
            Path::new("a.txt"),
            b"new",
            OverwritePolicy::BackupThenOverwrite,
            &gen_owned(b"original"),
        )
        .unwrap_err();
    assert!(err.message.contains("备份"), "{err}");
    assert_eq!(
        ops.fs.read(Path::new("a.txt")).unwrap().unwrap(),
        b"original"
    );
}

#[test]
fn rename_failure_preserves_original_and_cleans_temp() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    fs.create_new(Path::new("a.txt"), b"original").unwrap();
    let mut ops = FaultyOps::new(fs);
    ops.fail_rename = true;
    let w = ArtifactWriter::with_ops(&ops);
    let err = w
        .write(
            Path::new("a.txt"),
            b"new",
            OverwritePolicy::SafeUpdate,
            &gen_owned(b"original"),
        )
        .unwrap_err();
    assert!(err.message.contains("重命名"), "{err}");
    assert_eq!(
        ops.fs.read(Path::new("a.txt")).unwrap().unwrap(),
        b"original"
    );
    // 临时文件应被清理，不留悬挂产物。
    let leftovers: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.contains(".tmp-"))
        .collect();
    assert!(leftovers.is_empty(), "临时文件未清理: {leftovers:?}");
}

#[test]
fn external_edit_between_read_and_rename_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    fs.create_new(Path::new("a.txt"), b"original").unwrap();
    let mut ops = FaultyOps::new(fs);
    ops.watch = Some(PathBuf::from("a.txt"));
    ops.edited = b"EXTERNAL EDIT";
    let w = ArtifactWriter::with_ops(&ops);
    let err = w
        .write(
            Path::new("a.txt"),
            b"new",
            OverwritePolicy::SafeUpdate,
            &gen_owned(b"original"),
        )
        .unwrap_err();
    assert!(err.message.contains("外部"), "{err}");
    // 现场保留：writer 未提交，磁盘仍是原始字节（用 std 直读，绕开被投毒的 ops.read）。
    assert_eq!(
        std::fs::read(dir.path().join("a.txt")).unwrap(),
        b"original"
    );
}
