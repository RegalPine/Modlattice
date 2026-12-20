//! 写入器 fail-closed 回归（B06 第 7~8 条：根约束 + 授权 + 备份 + 符号链接）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_generation::io::RootedFs;
use modlattice_generation::writer::{
    ArtifactWriter, FileStatus, OverwritePolicy, WriteGrant, WriteOwnership,
};
use modlattice_kernel::ContentDigest;
use std::fs;
use std::path::Path;

fn gen_grant() -> WriteGrant {
    WriteGrant::generated(None)
}

#[test]
fn always_create_new_rejects_existing_target_and_preserves_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    fs.create_new(Path::new("asset.txt"), b"original").unwrap();
    for content in [b"original".as_slice(), b"replacement".as_slice()] {
        assert!(
            w.write(
                Path::new("asset.txt"),
                content,
                OverwritePolicy::AlwaysCreateNew,
                &gen_grant()
            )
            .is_err()
        );
        assert_eq!(
            fs.read(Path::new("asset.txt")).unwrap().unwrap(),
            b"original"
        );
    }
}

#[test]
fn safe_update_requires_trusted_ownership_and_old_digest() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    fs.create_new(Path::new("asset.txt"), b"user content")
        .unwrap();
    // 无 trusted_digest → 拒绝，保留现场
    assert!(
        w.write(
            Path::new("asset.txt"),
            b"generated",
            OverwritePolicy::SafeUpdate,
            &gen_grant()
        )
        .is_err()
    );
    assert_eq!(
        fs.read(Path::new("asset.txt")).unwrap().unwrap(),
        b"user content"
    );
}

#[test]
fn safe_update_cannot_bypass_ownership_by_renaming_the_variant() {
    // 改枚举名称绕不过 Ownership：UserOwned 走 SAFE_UPDATE 缺可信摘要仍被拒。
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    fs.create_new(Path::new("keep.txt"), b"mine").unwrap();
    let grant = WriteGrant {
        ownership: WriteOwnership::UserOwned,
        trusted_digest: None,
        approved: false,
        region: None,
    };
    assert!(
        w.write(
            Path::new("keep.txt"),
            b"ours",
            OverwritePolicy::SafeUpdate,
            &grant
        )
        .is_err()
    );
    assert_eq!(fs.read(Path::new("keep.txt")).unwrap().unwrap(), b"mine");
}

#[test]
fn unreadable_directory_target_is_not_treated_as_empty() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("directory")).unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    assert!(
        w.write(
            Path::new("directory"),
            b"",
            OverwritePolicy::ExplicitOverwrite,
            &gen_grant()
        )
        .is_err()
    );
    assert!(dir.path().join("directory").is_dir());
}

#[test]
fn backup_preserves_non_utf8_bytes_before_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let original = [0xff, 0, 0xfe];
    fs.create_new(Path::new("asset.txt"), &original).unwrap();
    // 备份覆盖生成器拥有的文件：trusted_digest 必须与现状一致。
    let grant = WriteGrant::generated(Some(ContentDigest::of_bytes(&original).to_hex()));
    let result = w
        .write(
            Path::new("asset.txt"),
            b"new",
            OverwritePolicy::BackupThenOverwrite,
            &grant,
        )
        .unwrap();
    assert_eq!(result.status, FileStatus::Modified);
    let backup = result.backup_path.unwrap();
    assert_eq!(fs.read(&backup).unwrap().unwrap(), original);
    assert_eq!(fs.read(Path::new("asset.txt")).unwrap().unwrap(), b"new");
}

#[test]
fn new_file_uses_byte_sha256() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let result = w
        .write(
            Path::new("asset.txt"),
            b"hello",
            OverwritePolicy::AlwaysCreateNew,
            &gen_grant(),
        )
        .unwrap();
    assert_eq!(
        result.content_hash,
        ContentDigest::of_bytes(b"hello").to_hex()
    );
}

#[cfg(unix)]
#[test]
fn dangling_symlink_is_not_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(dir.path().join("missing"), dir.path().join("link.txt")).unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    assert!(
        w.write(
            Path::new("link.txt"),
            b"new",
            OverwritePolicy::AlwaysCreateNew,
            &gen_grant()
        )
        .is_err()
    );
    assert!(
        fs::symlink_metadata(dir.path().join("link.txt"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[test]
fn concurrent_create_has_exactly_one_winner() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let root = root.clone();
            std::thread::spawn(move || {
                let fs = RootedFs::open(&root).unwrap();
                let w = ArtifactWriter::new(&fs);
                w.write(
                    Path::new("asset.txt"),
                    format!("writer-{i}").as_bytes(),
                    OverwritePolicy::AlwaysCreateNew,
                    &gen_grant(),
                )
                .is_ok()
            })
        })
        .collect();
    let winners = threads
        .into_iter()
        .map(|t| usize::from(t.join().unwrap()))
        .sum::<usize>();
    assert_eq!(winners, 1);
    assert!(
        fs::read_to_string(dir.path().join("asset.txt"))
            .unwrap()
            .starts_with("writer-")
    );
}
