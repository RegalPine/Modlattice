//! `BackupRepository` 的 SQLite 实现（MLT-IMPL-06 §11 末段；ADR-014 备份口径）。
//!
//! ## 快照 = `VACUUM INTO` + 内容对象随附
//!
//! ADR-014 定的存储布局是「`repo.db` + `content/`」两件事，因此**只复制数据库文件不构成备份**：
//! 修订行会在恢复后全部报成 `ContentMissing`。本模块把两者一起落到快照目录，
//! 使快照目录本身就是一个可用数据目录（可直接交给 [`SqliteStore::open`]）。
//!
//! ## 校验为什么必须两步都做
//!
//! `PRAGMA integrity_check` 只覆盖 B-tree 页结构，看不见内容寻址目录；
//! `model_store::scan_inconsistencies` 只看领域一致性，看不见页损坏。
//! 二者缺一都会给出「备份可用」的假结论，故 `BackupReceipt::is_recoverable` 要求两者同时通过。
//!
//! ## verify 走只读连接
//!
//! 校验一份既有快照不得改变它：这里用 `SQLITE_OPEN_READ_ONLY`，且**不经** [`SqliteStore::open`]
//! ——后者会施加 PRAGMA 并推进迁移，等于把快照升级到当前结构版本，让「当时备份能否救回」
//! 这个问题失去答案。一致性判定改由同一连接的只读游标复跑。

use std::path::{Path, PathBuf};

use modlattice_kernel::Timestamp;
use modlattice_repository::{
    AssetKind, BackupReceipt, BackupRepository, BackupVerification, RepositoryError,
    RepositoryResult,
};
use rusqlite::{Connection, OpenFlags};

use crate::content::ContentDir;
use crate::model_store::scan_inconsistencies;
use crate::store::{CONTENT_DIR, DATABASE_FILE, SqliteStore};

/// 快照内内容目录路径。
fn content_of(dir: &Path) -> PathBuf {
    dir.join(CONTENT_DIR)
}

/// 平台状态目录：除 `repo.db` + `content/` 之外，快照必须一并带走的部分。
///
/// §十一 A6 备份恢复取证抓出的真实缺口：`generation_records.journal_ref` 指向
/// `<数据目录>/.modlattice/*.jsonl`，DB 侧按 ADR-014 只是索引。只复制 content 的快照
/// 恢复后「索引查得到、主记录读不出」，生成摘要的唯一权威来源（A5 口径）随之丢失，
/// 故 JSONL 属备份内容而不是可再生衍生件。
const STATE_DIRS: &[&str] = &[".modlattice"];

/// 递归复制目录（内容对象不可变，复制即快照）。
///
/// 不用硬链接：硬链接共享 inode，源文件被 GC 后快照会出现「有名字无内容」的对象，
/// 正好破坏 §15 第 11 项要验证的损坏可检性。
fn copy_tree(from: &Path, to: &Path) -> RepositoryResult<usize> {
    let mut copied = 0usize;
    if !from.exists() {
        return Ok(0);
    }
    std::fs::create_dir_all(to)
        .map_err(|error| RepositoryError::storage(format!("快照目录不可建：{error}")))?;
    let entries = std::fs::read_dir(from)
        .map_err(|error| RepositoryError::storage(format!("内容目录不可枚举：{error}")))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| RepositoryError::storage(format!("内容条目不可读：{error}")))?;
        let path = entry.path();
        let name = entry.file_name();
        let target = to.join(&name);
        if path.is_dir() {
            copied += copy_tree(&path, &target)?;
            continue;
        }
        std::fs::copy(&path, &target).map_err(|error| {
            RepositoryError::storage(format!(
                "内容对象 {} 复制失败：{name:?}：{error}",
                path.display()
            ))
        })?;
        copied += 1;
    }
    Ok(copied)
}

/// 从备份文件名推出对应内容目录（快照目录布局 = 主数据目录布局）。
fn sibling_content(database: &Path) -> PathBuf {
    database
        .parent()
        .map(content_of)
        .unwrap_or_else(|| PathBuf::from(CONTENT_DIR))
}

/// 只读打开一份快照数据库。
fn open_read_only(database: &Path) -> RepositoryResult<Connection> {
    Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|error| {
        RepositoryError::storage(format!("快照 {} 不可只读打开：{error}", database.display()))
    })
}

/// `PRAGMA integrity_check` 首行结论。
fn integrity_of(conn: &Connection) -> RepositoryResult<String> {
    conn.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
        .map_err(|error| RepositoryError::storage(format!("integrity_check：{error}")))
}

impl BackupRepository for SqliteStore {
    fn snapshot(&self, dest_dir: &Path) -> RepositoryResult<BackupReceipt> {
        let taken_at = Timestamp::now_utc();
        std::fs::create_dir_all(dest_dir).map_err(|error| {
            RepositoryError::storage(format!("快照目录 {} 不可建：{error}", dest_dir.display()))
        })?;
        let target = dest_dir.join(DATABASE_FILE);
        if target.exists() {
            // 覆盖同名快照 = 一次静默的数据销毁，端口明确要求一律拒绝。
            return Err(RepositoryError::already_exists(
                AssetKind::Backup,
                target.display().to_string(),
                "快照文件已存在，拒绝覆盖既有备份".to_string(),
            ));
        }
        // 先把 WAL 收敛进主库文件，使快照只靠 `repo.db` + `content/` 即可自洽恢复。
        self.checkpoint()?;
        {
            let guard = self.conn()?;
            // `VACUUM INTO` 不接受绑定参数，路径必须自行转义单引号。
            let quoted = target.display().to_string().replace('\'', "''");
            guard
                .execute_batch(&format!("VACUUM INTO '{quoted}';"))
                .map_err(|error| RepositoryError::storage(format!("在线快照失败：{error}")))?;
        }
        let copied = copy_tree(self.content_dir().root(), &content_of(dest_dir))?;
        // 平台状态目录（生成 Journal 等主记录）同步进入快照。
        // 数据目录 = repo.db 的父目录（ADR-014 布局）。
        let mut carried = 0usize;
        if let Some(data_dir) = self.database_path().parent() {
            for state_dir in STATE_DIRS {
                carried += copy_tree(&data_dir.join(state_dir), &dest_dir.join(state_dir))?;
            }
        }
        // 对象计数只用于日志级别的可观测性，端口不暴露，故此处显式丢弃。
        let _ = (copied, carried);
        // 校验快照自身：页结构 + 领域一致性（此时锁已释放，可安全另开连接）。
        let conn = open_read_only(&target)?;
        let integrity_check = integrity_of(&conn)?;
        let inconsistencies = if integrity_check == "ok" {
            scan_inconsistencies(&conn, &ContentDir::new(content_of(dest_dir)))?
        } else {
            // 页结构已不可信，一致性判定只会产出噪音，故不执行（结论由 `is_recoverable` 拦截）。
            Vec::new()
        };
        Ok(BackupReceipt {
            directory: dest_dir.to_path_buf(),
            database: DATABASE_FILE.to_string(),
            taken_at,
            integrity_check,
            inconsistencies: inconsistencies.len(),
        })
    }

    fn verify_backup(&self, snapshot_db: &Path) -> RepositoryResult<BackupVerification> {
        let checked_at = Timestamp::now_utc();
        let conn = open_read_only(snapshot_db)?;
        let integrity_check = integrity_of(&conn)?;
        let inconsistencies = if integrity_check == "ok" {
            scan_inconsistencies(&conn, &ContentDir::new(sibling_content(snapshot_db)))?
        } else {
            Vec::new()
        };
        Ok(BackupVerification {
            database: snapshot_db.to_path_buf(),
            integrity_check,
            inconsistencies,
            checked_at,
        })
    }
}
