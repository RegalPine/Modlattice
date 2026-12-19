//! 备份与完整性端口（MLT-IMPL-06 §15 第 10 项、§9.2；ADR-014 的 `VACUUM INTO` + 恢复校验）。
//!
//! ## 快照必须自己带内容
//!
//! ADR-014 的存储布局是「`repo.db` + `content/`」两处，而 `VACUUM INTO` 只产出一个
//! 数据库副本。因此 [`BackupRepository::snapshot`] 的契约是**一致性快照目录**：
//! 内含 `repo.db` 与随附的内容对象（或其清单），单靠一个 `.db` 文件不构成可恢复备份。
//! 这也是 [`BackupRepository::verify_backup`] 必须复跑
//! [`crate::ModelRepository::detect_inconsistency`] 的原因——否则「备份能打开」会被误当成
//! 「备份能恢复」。
//!
//! ## 端口不暴露文件操作细节
//!
//! 目的地由调用方给定目录，端口不返回句柄、不提供增量备份与远端上传（阶段 1 不做，
//! 已登记为缺口）。

use std::path::{Path, PathBuf};

use modlattice_kernel::Timestamp;

use crate::error::RepositoryResult;
use crate::record::Inconsistency;

/// 一次备份的结果凭据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReceipt {
    /// 快照目录。
    pub directory: PathBuf,
    /// 快照内的数据库文件名（ADR-014 布局）。
    pub database: String,
    /// 快照产生时间。
    pub taken_at: Timestamp,
    /// 数据库页校验结果（`PRAGMA integrity_check` 的首行，正常为 `ok`）。
    pub integrity_check: String,
    /// 快照内检出的不一致条目（正常为空）。
    pub inconsistencies: usize,
}

impl BackupReceipt {
    /// 快照是否可直接用于恢复。
    pub fn is_recoverable(&self) -> bool {
        self.integrity_check == "ok" && self.inconsistencies == 0
    }
}

/// 对一份既有快照的独立校验结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupVerification {
    /// 被校验的快照数据库路径。
    pub database: PathBuf,
    /// `PRAGMA integrity_check` 结论。
    pub integrity_check: String,
    /// 逐条不一致明细（空表示内容齐全且摘要相符）。
    pub inconsistencies: Vec<Inconsistency>,
    /// 校验时间。
    pub checked_at: Timestamp,
}

impl BackupVerification {
    /// 是否通过（结构完整 + 内容一致）。
    pub fn is_ok(&self) -> bool {
        self.integrity_check == "ok" && self.inconsistencies.is_empty()
    }
}

/// 备份与恢复校验端口。
pub trait BackupRepository: Send + Sync {
    /// 产出一致性快照（在线 `VACUUM INTO` + 内容对象随附），返回凭据。
    ///
    /// 目标目录不存在时必须创建；已存在同名快照文件一律拒绝覆盖
    /// （`AlreadyExists`），否则「备份」会变成一次静默的数据销毁。
    fn snapshot(&self, dest_dir: &Path) -> RepositoryResult<BackupReceipt>;

    /// 独立校验一份快照：打开只读连接跑 `integrity_check` 并复跑一致性检测。
    ///
    /// §11「关键迁移前应具备备份策略」的可执行前提就是本方法可用。
    fn verify_backup(&self, snapshot_db: &Path) -> RepositoryResult<BackupVerification>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::error::RepositoryError;
    use crate::record::InconsistencyKind;
    use modlattice_kernel::EntityId;
    use modlattice_model::RevisionId;

    struct Probe;

    impl BackupRepository for Probe {
        fn snapshot(&self, _dest: &Path) -> RepositoryResult<BackupReceipt> {
            Err(RepositoryError::storage("probe"))
        }

        fn verify_backup(&self, snapshot_db: &Path) -> RepositoryResult<BackupVerification> {
            Ok(BackupVerification {
                database: snapshot_db.to_path_buf(),
                integrity_check: "ok".to_string(),
                inconsistencies: Vec::new(),
                checked_at: Timestamp::now_utc(),
            })
        }
    }

    fn receipt(check: &str, gaps: usize) -> BackupReceipt {
        BackupReceipt {
            directory: PathBuf::from("/tmp/snap"),
            database: "repo.db".to_string(),
            taken_at: Timestamp::now_utc(),
            integrity_check: check.to_string(),
            inconsistencies: gaps,
        }
    }

    #[test]
    fn port_is_object_safe() {
        let backups: &dyn BackupRepository = &Probe;
        assert!(
            backups
                .verify_backup(Path::new("/tmp/snap/repo.db"))
                .unwrap()
                .is_ok()
        );
        assert_eq!(
            backups
                .snapshot(Path::new("/tmp/snap"))
                .expect_err("probe 不落盘")
                .as_str(),
            "StorageFailure"
        );
    }

    #[test]
    fn recoverability_requires_both_checks() {
        // 「能打开」不等于「能恢复」：两项任一不过就不得宣称可恢复。
        assert!(receipt("ok", 0).is_recoverable());
        assert!(!receipt("ok", 1).is_recoverable());
        assert!(!receipt("*** wrong number of values ***", 0).is_recoverable());

        let broken = BackupVerification {
            database: PathBuf::from("/tmp/snap/repo.db"),
            integrity_check: "ok".to_string(),
            inconsistencies: vec![Inconsistency {
                revision_id: RevisionId::new(EntityId::now_v7()),
                model_id: modlattice_model::ModelId::new(EntityId::now_v7()),
                kind: InconsistencyKind::ContentMissing,
                detail: "内容对象缺失".to_string(),
            }],
            checked_at: Timestamp::now_utc(),
        };
        assert!(!broken.is_ok());
    }
}
