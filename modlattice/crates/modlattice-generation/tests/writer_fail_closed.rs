//! B01：覆盖失败必须保留原字节，不能把冲突作为写盘许可。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_generation::writer::{ArtifactWriter, FileStatus, OverwritePolicy};
use modlattice_kernel::ContentDigest;
use std::fs;

#[test]
fn always_create_new_rejects_both_equal_and_changed_content() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("asset.txt");
    fs::write(&target, b"original").unwrap();
    for content in ["original", "replacement"] {
        assert!(
            ArtifactWriter::write_atomic(&target, content, OverwritePolicy::AlwaysCreateNew)
                .is_err()
        );
        assert_eq!(fs::read(&target).unwrap(), b"original");
    }
}

#[test]
fn safe_update_requires_trusted_ownership_and_old_digest() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("asset.txt");
    fs::write(&target, b"user content").unwrap();
    assert!(
        ArtifactWriter::write_atomic(&target, "generated", OverwritePolicy::SafeUpdate).is_err()
    );
    assert_eq!(fs::read(&target).unwrap(), b"user content");
}

#[test]
fn unreadable_target_is_not_treated_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("directory");
    fs::create_dir(&target).unwrap();
    assert!(ArtifactWriter::write_atomic(&target, "", OverwritePolicy::ExplicitOverwrite).is_err());
    assert!(target.is_dir());
}

#[test]
fn backup_preserves_non_utf8_bytes_before_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("asset.txt");
    let original = [0xff, 0, 0xfe];
    fs::write(&target, original).unwrap();
    let result =
        ArtifactWriter::write_atomic(&target, "new", OverwritePolicy::BackupThenOverwrite).unwrap();
    assert_eq!(result.status, FileStatus::Modified);
    let backups: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".backup-")
        })
        .collect();
    assert_eq!(backups.len(), 1);
    assert_eq!(fs::read(&backups[0]).unwrap(), original);
    assert_eq!(fs::read(&target).unwrap(), b"new");
}

#[test]
fn new_file_uses_byte_sha256_and_does_not_clobber_fixed_temp() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("asset.txt");
    let other_temp = target.with_extension("tmp");
    fs::write(&other_temp, b"other operation").unwrap();
    let result =
        ArtifactWriter::write_atomic(&target, "hello", OverwritePolicy::AlwaysCreateNew).unwrap();
    assert_eq!(
        result.content_hash,
        ContentDigest::of_bytes(b"hello").to_hex()
    );
    assert_eq!(fs::read(&other_temp).unwrap(), b"other operation");
}

#[cfg(unix)]
#[test]
fn dangling_symlink_is_not_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("link.txt");
    std::os::unix::fs::symlink(dir.path().join("missing"), &target).unwrap();
    assert!(
        ArtifactWriter::write_atomic(&target, "new", OverwritePolicy::AlwaysCreateNew).is_err()
    );
    assert!(
        fs::symlink_metadata(&target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn concurrent_create_has_exactly_one_winner() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("asset.txt");
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let target = target.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                ArtifactWriter::write_atomic(
                    &target,
                    &format!("writer-{i}"),
                    OverwritePolicy::AlwaysCreateNew,
                )
                .is_ok()
            })
        })
        .collect();
    assert_eq!(
        threads
            .into_iter()
            .filter(|t| t.thread().id() != std::thread::current().id())
            .map(|t| usize::from(t.join().unwrap()))
            .sum::<usize>(),
        1
    );
    assert!(fs::read_to_string(&target).unwrap().starts_with("writer-"));
}
