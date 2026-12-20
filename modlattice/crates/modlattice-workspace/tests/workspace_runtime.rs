//! 集成测试：Workspace Runtime 文件操作（P5-2）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_workspace::{WorkspaceFailure, WorkspaceRuntime};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_workspace() -> (std::path::PathBuf, WorkspaceRuntime) {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "modlattice-integ-ws-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        id
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let runtime = WorkspaceRuntime::new(&dir).unwrap();
    (dir, runtime)
}

fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn write_read_roundtrip() {
    let (dir, runtime) = temp_workspace();
    let content = b"integration test content";
    let result = runtime.write_file(Path::new("test.txt"), content).unwrap();
    assert!(result.success);
    assert!(result.content_hash.is_some());

    let read_back = runtime.read_file(Path::new("test.txt")).unwrap();
    assert_eq!(read_back, content);
    cleanup(&dir);
}

#[test]
fn write_creates_nested_directories() {
    let (dir, runtime) = temp_workspace();
    runtime
        .write_file(Path::new("a/b/c/deep.txt"), b"deep")
        .unwrap();
    let content = runtime.read_file(Path::new("a/b/c/deep.txt")).unwrap();
    assert_eq!(content, b"deep");
    cleanup(&dir);
}

#[test]
fn delete_file_removes_it() {
    let (dir, runtime) = temp_workspace();
    runtime.write_file(Path::new("del.txt"), b"data").unwrap();
    assert!(runtime.file_exists(Path::new("del.txt")).unwrap());

    runtime.delete_file(Path::new("del.txt")).unwrap();
    assert!(!runtime.file_exists(Path::new("del.txt")).unwrap());
    cleanup(&dir);
}

#[test]
fn move_file_changes_path() {
    let (dir, runtime) = temp_workspace();
    runtime.write_file(Path::new("old.txt"), b"data").unwrap();
    runtime
        .move_file(Path::new("old.txt"), Path::new("new.txt"))
        .unwrap();

    assert!(!runtime.file_exists(Path::new("old.txt")).unwrap());
    assert!(runtime.file_exists(Path::new("new.txt")).unwrap());
    let content = runtime.read_file(Path::new("new.txt")).unwrap();
    assert_eq!(content, b"data");
    cleanup(&dir);
}

#[test]
fn calculate_hash_is_deterministic() {
    let (dir, runtime) = temp_workspace();
    runtime
        .write_file(Path::new("hash.txt"), b"content")
        .unwrap();
    let h1 = runtime.calculate_hash(Path::new("hash.txt")).unwrap();
    let h2 = runtime.calculate_hash(Path::new("hash.txt")).unwrap();
    assert_eq!(h1, h2);
    assert!(!h1.is_empty());
    cleanup(&dir);
}

#[test]
fn path_traversal_is_rejected() {
    let (dir, runtime) = temp_workspace();
    let err = runtime
        .read_file(Path::new("../../etc/passwd"))
        .unwrap_err();
    assert!(matches!(
        err,
        WorkspaceFailure::PathSecurityViolation { .. }
    ));
    cleanup(&dir);
}

#[test]
fn read_file_text_returns_utf8() {
    let (dir, runtime) = temp_workspace();
    runtime
        .write_file(Path::new("text.txt"), b"hello world")
        .unwrap();
    let text = runtime.read_file_text(Path::new("text.txt")).unwrap();
    assert_eq!(text, "hello world");
    cleanup(&dir);
}

#[test]
fn create_directory_succeeds() {
    let (dir, runtime) = temp_workspace();
    let resolved = runtime.create_directory(Path::new("sub/dir")).unwrap();
    assert!(resolved.exists());
    cleanup(&dir);
}

#[test]
fn list_directory_returns_entries() {
    let (dir, runtime) = temp_workspace();
    runtime.write_file(Path::new("a.txt"), b"a").unwrap();
    runtime.write_file(Path::new("b.txt"), b"b").unwrap();
    // Create a subdirectory and list it to avoid "." resolution issues.
    runtime.create_directory(Path::new("subdir")).unwrap();
    runtime.write_file(Path::new("subdir/x.txt"), b"x").unwrap();
    runtime.write_file(Path::new("subdir/y.txt"), b"y").unwrap();
    let entries = runtime.list_directory(Path::new("subdir")).unwrap();
    assert!(entries.len() >= 2);
    cleanup(&dir);
}
