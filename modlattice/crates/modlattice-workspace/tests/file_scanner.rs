//! 集成测试：文件扫描引擎（P5-3）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_workspace::{ContentHasher, FileScanner};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir() -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "modlattice-integ-scanner-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        id
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cleanup(dir: &std::path::Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn scan_finds_all_regular_files() {
    let dir = temp_dir();
    std::fs::write(dir.join("a.txt"), "hello").unwrap();
    std::fs::write(dir.join("b.rs"), "fn main() {}").unwrap();
    std::fs::create_dir(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/lib.rs"), "pub fn lib() {}").unwrap();

    let scanner = FileScanner::new();
    let result = scanner.scan(&dir);
    assert_eq!(result.files.len(), 3);
    assert!(result.errors.is_empty());
    cleanup(&dir);
}

#[test]
fn scan_ignores_git_directory() {
    let dir = temp_dir();
    std::fs::create_dir(dir.join(".git")).unwrap();
    std::fs::write(dir.join(".git/config"), "data").unwrap();
    std::fs::write(dir.join("file.txt"), "hello").unwrap();

    let scanner = FileScanner::new();
    let result = scanner.scan(&dir);
    assert_eq!(result.files.len(), 1);
    assert_eq!(result.files[0].relative_path, PathBuf::from("file.txt"));
    cleanup(&dir);
}

#[test]
fn scan_skips_oversized_files() {
    let dir = temp_dir();
    std::fs::write(dir.join("small.txt"), "small").unwrap();
    std::fs::write(dir.join("large.bin"), vec![0u8; 200]).unwrap();

    let scanner = FileScanner::new().with_max_file_size(100);
    let result = scanner.scan(&dir);
    assert_eq!(result.files.len(), 1);
    assert_eq!(result.skipped.len(), 1);
    cleanup(&dir);
}

#[test]
fn content_hasher_is_sha256_deterministic() {
    let h1 = ContentHasher::hash_bytes(b"deterministic content");
    let h2 = ContentHasher::hash_bytes(b"deterministic content");
    assert_eq!(h1, h2);
    assert_eq!(h1.len(), 64); // SHA-256 → 64 hex chars.
}

#[test]
fn content_hasher_differs_for_different_content() {
    let h1 = ContentHasher::hash_bytes(b"content A");
    let h2 = ContentHasher::hash_bytes(b"content B");
    assert_ne!(h1, h2);
}

#[test]
fn scan_files_have_content_hashes() {
    let dir = temp_dir();
    std::fs::write(dir.join("file.txt"), "hash me").unwrap();

    let scanner = FileScanner::new();
    let result = scanner.scan(&dir);
    assert_eq!(result.files.len(), 1);
    assert!(!result.files[0].content_hash.is_empty());
    assert_eq!(result.files[0].content_hash.len(), 64);
    cleanup(&dir);
}

#[test]
fn scan_detects_binary_files() {
    let dir = temp_dir();
    std::fs::write(dir.join("text.txt"), "hello world").unwrap();
    std::fs::write(dir.join("binary.bin"), [0x00, 0x01, 0x02, 0x03]).unwrap();

    let scanner = FileScanner::new();
    let result = scanner.scan(&dir);
    let text = result.files.iter().find(|f| !f.is_binary).unwrap();
    let binary = result.files.iter().find(|f| f.is_binary).unwrap();
    assert_eq!(text.relative_path, PathBuf::from("text.txt"));
    assert_eq!(binary.relative_path, PathBuf::from("binary.bin"));
    cleanup(&dir);
}
