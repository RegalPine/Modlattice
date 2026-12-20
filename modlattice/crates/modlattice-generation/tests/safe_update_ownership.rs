//! Ownership 三类语义（B06 第 6 条：Generated 可更新、UserOwned 禁写、Hybrid 保留用户区）。
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use modlattice_generation::io::RootedFs;
use modlattice_generation::writer::{
    ArtifactWriter, FileStatus, HybridRegion, OverwritePolicy, WriteGrant, WriteOwnership,
};
use modlattice_kernel::ContentDigest;

fn digest(bytes: &[u8]) -> String {
    ContentDigest::of_bytes(bytes).to_hex()
}

#[test]
fn generated_updates_only_when_old_digest_matches() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let target = Path::new("gen.rs");
    fs.create_new(target, b"GEN v1").unwrap();

    // 磁盘现状与 trusted 一致 → 更新成功
    let ok = WriteGrant {
        ownership: WriteOwnership::Generated,
        trusted_digest: Some(digest(b"GEN v1")),
        approved: true,
        region: None,
    };
    let r = w
        .write(target, b"GEN v2", OverwritePolicy::SafeUpdate, &ok)
        .unwrap();
    assert_eq!(r.status, FileStatus::Modified);
    assert_eq!(fs.read(target).unwrap().unwrap(), b"GEN v2");

    // trusted 停留在旧值（外部已改）→ 冲突，保留现场
    let stale = WriteGrant {
        trusted_digest: Some(digest(b"GEN v1")),
        ..ok.clone()
    };
    assert!(
        w.write(target, b"GEN v3", OverwritePolicy::SafeUpdate, &stale)
            .is_err()
    );
    assert_eq!(fs.read(target).unwrap().unwrap(), b"GEN v2");
}

#[test]
fn user_owned_default_deny_write() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let target = Path::new("user.rs");
    fs.create_new(target, b"USER").unwrap();
    for policy in [
        OverwritePolicy::SafeUpdate,
        OverwritePolicy::BackupThenOverwrite,
    ] {
        let deny = WriteGrant {
            ownership: WriteOwnership::UserOwned,
            trusted_digest: None,
            approved: false,
            region: None,
        };
        assert!(
            w.write(target, b"HACK", policy, &deny).is_err(),
            "{policy:?}"
        );
        assert_eq!(fs.read(target).unwrap().unwrap(), b"USER");
    }
}

#[test]
fn hybrid_replaces_only_generated_region_and_keeps_user_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let target = Path::new("hybrid.rs");
    let begin = "/*<gen>*/";
    let end = "/*</gen>*/";
    let old_region = "OLD GEN";
    let original = format!("user top line\n{begin}{old_region}{end}\nuser bottom line\n");
    fs.create_new(target, original.as_bytes()).unwrap();

    let grant = WriteGrant {
        ownership: WriteOwnership::Hybrid,
        trusted_digest: Some(digest(old_region.as_bytes())),
        approved: true,
        region: Some(HybridRegion {
            begin: begin.into(),
            end: end.into(),
        }),
    };
    let r = w
        .write(target, b"NEW GEN", OverwritePolicy::SafeUpdate, &grant)
        .unwrap();
    assert_eq!(r.status, FileStatus::Modified);
    let after = String::from_utf8(fs.read(target).unwrap().unwrap()).unwrap();
    // 用户区字节保留，生成区被替换。
    assert!(after.contains("user top line"), "{after}");
    assert!(after.contains("user bottom line"), "{after}");
    assert!(after.contains("NEW GEN"), "{after}");
    assert!(!after.contains("OLD GEN"), "旧生成区应被替换");
}

#[test]
fn hybrid_reports_conflict_when_markers_missing_or_duplicated() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let begin = "/*<gen>*/";
    let end = "/*</gen>*/";
    let region = HybridRegion {
        begin: begin.into(),
        end: end.into(),
    };

    // 缺标记
    let nomark = Path::new("a.rs");
    fs.create_new(nomark, b"no markers here").unwrap();
    let g = WriteGrant {
        ownership: WriteOwnership::Hybrid,
        trusted_digest: Some(digest(b"")),
        approved: true,
        region: Some(region.clone()),
    };
    assert!(
        w.write(nomark, b"X", OverwritePolicy::SafeUpdate, &g)
            .is_err()
    );

    // 重复标记
    let dup = Path::new("b.rs");
    fs.create_new(dup, format!("{begin}A{end}{begin}B{end}").as_bytes())
        .unwrap();
    let gdup = WriteGrant {
        trusted_digest: Some(digest(b"A")),
        ..g.clone()
    };
    assert!(
        w.write(dup, b"X", OverwritePolicy::SafeUpdate, &gdup)
            .is_err()
    );
}

#[test]
fn hybrid_missing_region_definition_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let fs = RootedFs::open(dir.path()).unwrap();
    let w = ArtifactWriter::new(&fs);
    let target = Path::new("h.rs");
    fs.create_new(target, b"whatever").unwrap();
    let g = WriteGrant {
        ownership: WriteOwnership::Hybrid,
        trusted_digest: None,
        approved: true,
        region: None, // 标记缺失
    };
    assert!(
        w.write(target, b"X", OverwritePolicy::SafeUpdate, &g)
            .is_err()
    );
}
