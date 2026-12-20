//! 集成测试（B07 §5）：恢复前检查当前字节，检测用户后续编辑则保留现场，
//! 不能无条件回滚。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use modlattice_workspace::{ContentHasher, RecoveryManager, RestoreSafety};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_file(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "modlattice-b07-extedit-{}-{}-{}.rs",
        tag,
        std::process::id(),
        n
    ))
}

/// 快照哈希与当前字节一致 → 可安全恢复（无用户编辑）。
#[test]
fn unchanged_file_is_safe_to_restore() {
    let path = temp_file("safe");
    std::fs::write(&path, b"generated content").unwrap();
    let snapshot_hash = ContentHasher::hash_bytes(b"generated content");

    let safety = RecoveryManager::verify_file_before_restore(&path, Some(&snapshot_hash));
    assert!(matches!(safety, RestoreSafety::SafeToRestore), "{safety:?}");

    let _ = std::fs::remove_file(&path);
}

/// 用户在生成后继续编辑了文件 → 检测到 ModifiedSinceSnapshot，必须保留现场而非回滚。
#[test]
fn user_edit_after_generation_is_preserved() {
    let path = temp_file("edited");
    // 生成器最后写入的内容哈希（快照里的 last_generated_hash）。
    let generated_hash = ContentHasher::hash_bytes(b"generator output v1");
    // 用户随后手动编辑。
    std::fs::write(&path, b"generator output v1\n// user added this line").unwrap();

    let safety = RecoveryManager::verify_file_before_restore(&path, Some(&generated_hash));
    match safety {
        RestoreSafety::ModifiedSinceSnapshot { expected, actual } => {
            assert_eq!(expected, generated_hash);
            assert_ne!(actual, generated_hash, "实际字节哈希必须与快照不同");
        }
        other => panic!("用户编辑应被检出为 ModifiedSinceSnapshot，实际 {other:?}"),
    }

    // 关键：现场（用户字节）未被恢复流程覆盖。
    assert_eq!(
        std::fs::read(&path).unwrap(),
        b"generator output v1\n// user added this line"
    );

    let _ = std::fs::remove_file(&path);
}

/// 恢复前文件已被删除 → 视为可安全重建（不存在旧数据被覆盖的风险）。
#[test]
fn missing_file_is_safe_to_restore() {
    let path = temp_file("missing");
    // 确保不存在。
    let _ = std::fs::remove_file(&path);

    let safety = RecoveryManager::verify_file_before_restore(&path, Some("any-hash"));
    assert!(matches!(safety, RestoreSafety::SafeToRestore), "{safety:?}");
}

/// 无预期哈希（首建文件）→ 无历史可比，安全。
#[test]
fn no_expected_hash_is_safe() {
    let path = temp_file("nohash");
    std::fs::write(&path, b"brand new").unwrap();

    let safety = RecoveryManager::verify_file_before_restore(&path, None);
    assert!(matches!(safety, RestoreSafety::SafeToRestore), "{safety:?}");

    let _ = std::fs::remove_file(&path);
}
