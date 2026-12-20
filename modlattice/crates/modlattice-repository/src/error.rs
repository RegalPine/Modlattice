//! 仓储层错误（MLT-IMPL-06 §13）。
//!
//! ## 这套词表的定位
//!
//! §13 明确 `NotFound / AlreadyExists / Conflict / IntegrityViolation / SerializationFailure /
//! MigrationFailure / StorageFailure` 七类属 **Repository 的内部错误类型**，
//! 「对外暴露前必须映射到 MLT-14-01 §9.3 的错误分类和 MLT-ARCH-014 §8.3 的稳定错误代码」。
//! 因此本类型是端口返回值，而 [`RepositoryError::to_domain_error`] 是唯一的对外投影：
//! 应用服务与协议适配层拿到的是 [`DomainError`]，看不到 SQLite 原始错误
//! （§13 末段「不能将 SQLite 原始错误直接暴露为领域 API」）。
//!
//! ## 不新增稳定码
//!
//! 七个变体的 (L1, L2) 配对全部取自 kernel 已登记码表（`kernel::code`），
//! **没有为本层新增任何码**——ARCH-014 §8.3 允许适配层增加专用码的前提是「同一语义
//! 不得采用不同码」，而仓储层七类语义都能落到既有码上：
//!
//! | RepositoryError | L1 分类 | L2 稳定码 | 依据 |
//! |---|---|---|---|
//! | NotFound | NotFound | `RESOURCE_NOT_FOUND` | §13「资产不存在」＝§8.3「目标资产不存在或不可见」 |
//! | AlreadyExists | Conflict | `BUSINESS_RULE_VIOLATION` | 唯一约束是存储侧领域不变量 |
//! | Conflict | Conflict | 按 [`ConflictKind`] 取 `REVISION_CONFLICT` / `VERSION_CONFLICT` / `INCOMPATIBLE_ASSET` | ADR-004 §3 CAS；§7 末段标签唯一 |
//! | IntegrityViolation | Internal | `RECOVERY_REQUIRED` | ADR-004 §5：完整性断裂的处置动作就是恢复检查 |
//! | SerializationFailure | Internal | `INTERNAL_ERROR` | 自有编解码失败不可归因于调用方 |
//! | MigrationFailure | Internal | `INTERNAL_ERROR` | 同上（存储结构演进失败属未预期内部错误） |
//! | StorageFailure | Dependency | `RESOURCE_UNAVAILABLE` | §8.3「外部资源不可用」 |
//!
//! `AlreadyExists` 与两种编解码失败共用判定原则：**分类按调用方的补救动作取**，
//! 稳定码按语义取，二者不必同轴（L1 十一类与 L2 码表本就是两个维度）。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};
use modlattice_kernel::{ModelId, RevisionId};

/// 并发冲突的具体形态（§10 四要素中的「冲突类型」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConflictKind {
    /// `models.current_revision_id` 与调用方预期不符（ADR-004 两阶段写入 CAS 失败）。
    RevisionPointer,
    /// 修订序号跳号或与既有修订重复（§5.1「Revision Number 在同一 Model 内唯一」）。
    RevisionNumber,
    /// 同一模型内的 Version Label 已被占用（§7 末段）。
    VersionLabel,
    /// 已发布 Schema 的正式版本被尝试原地覆盖（§5.1 末条）。
    SchemaPublished,
    /// `row_version` 过期（§10 乐观并发）。
    RowVersion,
    /// 已进入终态的执行记录被尝试改写（MLT-ARCH-014 §8.1 / ADR-010 终态锁定）。
    ///
    /// 与修订指针无关，因此不能复用 `RevisionPointer`：后者的稳定码是
    /// `REVISION_CONFLICT`，会把「状态机拒绝」误报成「并发覆盖」。
    ExecutionState,
    /// 能力契约定义的五态迁移非法（MLT-IMPL-07 §4.3）。
    ///
    /// 与 `ExecutionState` 分开：前者是「一次执行已定格」，后者是「一份契约
    /// 的生命周期不允许该迁移」，稳定码也不同（`INVALID_STATE` vs
    /// `EXECUTION_TERMINAL_LOCKED`），合并会让调用方把两者当作同一种补救。
    CapabilityState,
    /// Prototype 生命周期状态迁移非法（ARCH-008 §6.3）。
    ///
    /// 六态状态机的非法转换（如 Retired → Published）属此类，与 CapabilityState
    /// 分开因为二者是不同对象的状态词表（词表隔离纪律）。
    PrototypeState,
}

impl ConflictKind {
    /// 稳定标识串（诊断与日志用，不进入对外契约）。
    pub fn as_str(self) -> &'static str {
        match self {
            ConflictKind::RevisionPointer => "RevisionPointer",
            ConflictKind::RevisionNumber => "RevisionNumber",
            ConflictKind::VersionLabel => "VersionLabel",
            ConflictKind::SchemaPublished => "SchemaPublished",
            ConflictKind::RowVersion => "RowVersion",
            ConflictKind::ExecutionState => "ExecutionState",
            ConflictKind::CapabilityState => "CapabilityState",
            ConflictKind::PrototypeState => "PrototypeState",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [ConflictKind; 8] = [
        ConflictKind::RevisionPointer,
        ConflictKind::RevisionNumber,
        ConflictKind::VersionLabel,
        ConflictKind::SchemaPublished,
        ConflictKind::RowVersion,
        ConflictKind::ExecutionState,
        ConflictKind::CapabilityState,
        ConflictKind::PrototypeState,
    ];

    /// 该形态对应的 L2 稳定码。
    pub fn code(self) -> &'static str {
        match self {
            ConflictKind::RevisionPointer | ConflictKind::RevisionNumber => code::REVISION_CONFLICT,
            ConflictKind::VersionLabel | ConflictKind::RowVersion => code::VERSION_CONFLICT,
            // 已发布 Schema 不可原地覆盖是资产兼容性问题：改写会让既有引用失去语义。
            ConflictKind::SchemaPublished => code::INCOMPATIBLE_ASSET,
            // 终态锁定有自己的稳定码（ADR-010），不复用修订/版本冲突码。
            ConflictKind::ExecutionState => code::EXECUTION_TERMINAL_LOCKED,
            // 能力定义五态无专用稳定码，取内核的「状态不允许该操作」。
            ConflictKind::CapabilityState => code::INVALID_STATE,
            // Prototype 六态同理（词表隔离纪律，不与 CapabilityState 共用变体但同码）。
            ConflictKind::PrototypeState => code::INVALID_STATE,
        }
    }
}

/// 冲突发生的资产类别（§13 `AlreadyExists`「唯一约束冲突」的定位信息）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    /// 模型资产（`models.model_id`）。
    Model,
    /// 修订（`model_revisions.revision_id` / `revision_number`）。
    Revision,
    /// 正式发布版本（`model_versions`）。
    Version,
    /// 基线（`model_baselines`）。
    Baseline,
    /// Schema 定义（`schemas`）。
    Schema,
    /// 验证结果（`validation_results`）。
    Validation,
    /// 追溯边（`traces`）。
    Trace,
    /// 执行记录（`executions`）。
    Execution,
    /// 证据记录（`execution_evidence`）。
    Evidence,
    /// 数据库结构迁移版本（`schema_migrations`）。
    Migration,
    /// 在线备份快照（`VACUUM INTO` 产物 + 其内容对象副本，ADR-014）。
    ///
    /// 单列一类而不是复用 `Migration`：快照冲突（同名目录已存在）与结构版本迁移
    /// 失败是两回事，混用会让调用方把「备份重名」当成「库需要升级」。
    Backup,
    /// 能力契约登记（`capability_definitions` / `capability_registrations`）。
    ///
    /// IMPL-07 §15 P0-11 要求注册表落 SQLite，其冲突语义（同一 (ID, Version)
    /// 不得静默覆盖，§4.2）与修订/版本冲突不同对象，必须能被调用方分辨。
    Capability,
    /// Prototype 资产登记（阶段 4，ARCH-008 §6）。
    Prototype,
    /// 工程项目（阶段 5，ARCH-010 §4）。
    Project,
    /// Workspace（阶段 5，ARCH-010 §5）。
    Workspace,
    /// Artifact 资产登记（阶段 5，ARCH-010 §6）。
    Artifact,
    /// Journal 条目（阶段 5，ARCH-010 §12）。
    Journal,
    /// 来源记录（阶段 6，ARCH-011 §8）。
    Provenance,
    /// 安全身份资产（凭据摘要 / 会话 / 租户，完整 P0 收口 B03、ARCH-011 §5）。
    ///
    /// 单列一类：凭据冲突（同一验证子串重复）、会话越权与领域资产冲突语义不同，
    /// 且本类记录**只存摘要、绝不存原始秘密**，需要独立身份以区分诊断。
    Security,
}

impl AssetKind {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            AssetKind::Model => "Model",
            AssetKind::Revision => "Revision",
            AssetKind::Version => "Version",
            AssetKind::Baseline => "Baseline",
            AssetKind::Schema => "Schema",
            AssetKind::Validation => "ValidationResult",
            AssetKind::Trace => "Trace",
            AssetKind::Execution => "Execution",
            AssetKind::Evidence => "Evidence",
            AssetKind::Migration => "Migration",
            AssetKind::Backup => "Backup",
            AssetKind::Capability => "Capability",
            AssetKind::Prototype => "Prototype",
            AssetKind::Project => "Project",
            AssetKind::Workspace => "Workspace",
            AssetKind::Artifact => "Artifact",
            AssetKind::Journal => "Journal",
            AssetKind::Provenance => "Provenance",
            AssetKind::Security => "Security",
        }
    }

    /// 词表规模（供测试锁死「未增删」）。
    pub const COUNT: usize = 19;

    /// 词表，供测试断言未增删。
    pub const ALL: [AssetKind; 19] = [
        AssetKind::Model,
        AssetKind::Revision,
        AssetKind::Version,
        AssetKind::Baseline,
        AssetKind::Schema,
        AssetKind::Validation,
        AssetKind::Trace,
        AssetKind::Execution,
        AssetKind::Evidence,
        AssetKind::Migration,
        AssetKind::Backup,
        AssetKind::Capability,
        AssetKind::Prototype,
        AssetKind::Project,
        AssetKind::Workspace,
        AssetKind::Artifact,
        AssetKind::Journal,
        AssetKind::Provenance,
        AssetKind::Security,
    ];
}

/// 仓储层内部错误（§13 七类，逐一对应，不增不减）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepositoryError {
    /// 资产不存在。
    NotFound {
        /// 资产类别。
        asset: AssetKind,
        /// 被查身份（文本形态，便于跨层诊断）。
        identity: String,
        /// 可操作上下文。
        detail: String,
    },
    /// 唯一约束冲突。
    AlreadyExists {
        /// 资产类别。
        asset: AssetKind,
        /// 冲突身份。
        identity: String,
        /// 哪个约束被触发。
        detail: String,
    },
    /// 并发状态冲突（§10 要求四要素齐备）。
    Conflict {
        /// 冲突所属模型。
        model_id: ModelId,
        /// 调用方预期的当前修订。
        expected: Option<RevisionId>,
        /// 存储侧实际的当前修订。
        actual: Option<RevisionId>,
        /// 冲突类型。
        kind: ConflictKind,
    },
    /// 数据完整性异常（指针悬空、摘要与内容不符、孤立修订）。
    IntegrityViolation {
        /// 出现问题的资产类别。
        asset: AssetKind,
        /// 问题身份。
        identity: String,
        /// 违反了哪条 §5.1/§9.2 约束。
        detail: String,
    },
    /// 序列化或反序列化失败。
    SerializationFailure {
        /// 失败详情（不含 SQLite 原始错误串）。
        detail: String,
    },
    /// 数据迁移失败（§11）。
    MigrationFailure {
        /// 失败的迁移编号。
        version: String,
        /// 失败详情。
        detail: String,
    },
    /// 底层存储故障（连接、IO、锁等待超时）。
    StorageFailure {
        /// 失败详情。
        detail: String,
    },
}

impl RepositoryError {
    /// 便捷构造：`NotFound`。
    pub fn not_found(
        asset: AssetKind,
        identity: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::NotFound {
            asset,
            identity: identity.into(),
            detail: detail.into(),
        }
    }

    /// 便捷构造：`AlreadyExists`。
    pub fn already_exists(
        asset: AssetKind,
        identity: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::AlreadyExists {
            asset,
            identity: identity.into(),
            detail: detail.into(),
        }
    }

    /// 便捷构造：`Conflict`（§10 四要素）。
    pub fn conflict(
        model_id: ModelId,
        expected: Option<RevisionId>,
        actual: Option<RevisionId>,
        kind: ConflictKind,
    ) -> Self {
        Self::Conflict {
            model_id,
            expected,
            actual,
            kind,
        }
    }

    /// 便捷构造：`IntegrityViolation`。
    pub fn integrity(
        asset: AssetKind,
        identity: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self::IntegrityViolation {
            asset,
            identity: identity.into(),
            detail: detail.into(),
        }
    }

    /// 便捷构造：`SerializationFailure`。
    pub fn serialization(detail: impl Into<String>) -> Self {
        Self::SerializationFailure {
            detail: detail.into(),
        }
    }

    /// 便捷构造：`MigrationFailure`。
    pub fn migration(version: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::MigrationFailure {
            version: version.into(),
            detail: detail.into(),
        }
    }

    /// 便捷构造：`StorageFailure`。
    pub fn storage(detail: impl Into<String>) -> Self {
        Self::StorageFailure {
            detail: detail.into(),
        }
    }

    /// 对外 L1 分类（MLT-14-01 §9.3 十一类之内，不扩表）。
    pub fn category(&self) -> ErrorCategory {
        match self {
            RepositoryError::NotFound { .. } => ErrorCategory::NotFound,
            RepositoryError::AlreadyExists { .. } | RepositoryError::Conflict { .. } => {
                ErrorCategory::Conflict
            }
            RepositoryError::IntegrityViolation { .. }
            | RepositoryError::SerializationFailure { .. }
            | RepositoryError::MigrationFailure { .. } => ErrorCategory::Internal,
            RepositoryError::StorageFailure { .. } => ErrorCategory::Dependency,
        }
    }

    /// 对外 L2 稳定码（全部取自 kernel 已登记码表）。
    pub fn code(&self) -> &'static str {
        match self {
            RepositoryError::NotFound { .. } => code::RESOURCE_NOT_FOUND,
            RepositoryError::AlreadyExists { .. } => code::BUSINESS_RULE_VIOLATION,
            RepositoryError::Conflict { kind, .. } => kind.code(),
            RepositoryError::IntegrityViolation { .. } => code::RECOVERY_REQUIRED,
            RepositoryError::SerializationFailure { .. }
            | RepositoryError::MigrationFailure { .. } => code::INTERNAL_ERROR,
            RepositoryError::StorageFailure { .. } => code::RESOURCE_UNAVAILABLE,
        }
    }

    /// 变体名的稳定串（诊断用）。
    pub fn as_str(&self) -> &'static str {
        match self {
            RepositoryError::NotFound { .. } => "NotFound",
            RepositoryError::AlreadyExists { .. } => "AlreadyExists",
            RepositoryError::Conflict { .. } => "Conflict",
            RepositoryError::IntegrityViolation { .. } => "IntegrityViolation",
            RepositoryError::SerializationFailure { .. } => "SerializationFailure",
            RepositoryError::MigrationFailure { .. } => "MigrationFailure",
            RepositoryError::StorageFailure { .. } => "StorageFailure",
        }
    }

    /// 错误定位路径（与 `DomainError::path` 同口径，指向逻辑表而非 SQL）。
    pub fn path(&self) -> &'static str {
        match self {
            RepositoryError::NotFound { .. } => "$.repository.not_found",
            RepositoryError::AlreadyExists { .. } => "$.repository.already_exists",
            RepositoryError::Conflict { .. } => "$.repository.conflict",
            RepositoryError::IntegrityViolation { .. } => "$.repository.integrity",
            RepositoryError::SerializationFailure { .. } => "$.repository.serialization",
            RepositoryError::MigrationFailure { .. } => "$.repository.migration",
            RepositoryError::StorageFailure { .. } => "$.repository.storage",
        }
    }

    /// 投影为对外领域错误（§13「对外暴露前必须映射」）。
    pub fn to_domain_error(&self) -> DomainError {
        DomainError::new(self.category(), self.code(), self.to_string()).with_path(self.path())
    }
}

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepositoryError::NotFound {
                asset,
                identity,
                detail,
            } => write!(f, "{} {identity} 不存在：{detail}", asset.as_str()),
            RepositoryError::AlreadyExists {
                asset,
                identity,
                detail,
            } => write!(f, "{} {identity} 已存在：{detail}", asset.as_str()),
            RepositoryError::Conflict {
                model_id,
                expected,
                actual,
                kind,
            } => write!(
                f,
                "模型 {} 并发冲突（{}）：预期修订 {}，实际修订 {}",
                model_id.to_text(),
                kind.as_str(),
                expected
                    .map(|id| id.to_text())
                    .unwrap_or_else(|| "<none>".to_string()),
                actual
                    .map(|id| id.to_text())
                    .unwrap_or_else(|| "<none>".to_string()),
            ),
            RepositoryError::IntegrityViolation {
                asset,
                identity,
                detail,
            } => write!(
                f,
                "{} {identity} 完整性校验未通过：{detail}",
                asset.as_str()
            ),
            RepositoryError::SerializationFailure { detail } => {
                write!(f, "仓储序列化失败：{detail}")
            }
            RepositoryError::MigrationFailure { version, detail } => {
                write!(f, "迁移 {version} 失败：{detail}")
            }
            RepositoryError::StorageFailure { detail } => write!(f, "存储故障：{detail}"),
        }
    }
}

impl std::error::Error for RepositoryError {}

/// 仓储端口统一返回类型。
pub type RepositoryResult<T> = Result<T, RepositoryError>;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    fn model_id() -> ModelId {
        ModelId::new(EntityId::now_v7())
    }

    fn revision_id() -> RevisionId {
        RevisionId::new(EntityId::now_v7())
    }

    #[test]
    fn seven_categories_are_the_spec_vocabulary() {
        // §13 表格七类，逐一对应且不增不减。
        let all = [
            RepositoryError::not_found(AssetKind::Model, "m", "x"),
            RepositoryError::already_exists(AssetKind::Version, "v", "x"),
            RepositoryError::conflict(
                model_id(),
                Some(revision_id()),
                Some(revision_id()),
                ConflictKind::RevisionPointer,
            ),
            RepositoryError::integrity(AssetKind::Revision, "r", "x"),
            RepositoryError::serialization("x"),
            RepositoryError::migration("0001", "x"),
            RepositoryError::storage("x"),
        ];
        let names: Vec<&str> = all.iter().map(RepositoryError::as_str).collect();
        assert_eq!(
            names,
            vec![
                "NotFound",
                "AlreadyExists",
                "Conflict",
                "IntegrityViolation",
                "SerializationFailure",
                "MigrationFailure",
                "StorageFailure"
            ]
        );
    }

    #[test]
    fn mapping_uses_only_registered_codes() {
        let cases = [
            RepositoryError::not_found(AssetKind::Model, "m", "x"),
            RepositoryError::already_exists(AssetKind::Version, "v", "x"),
            RepositoryError::integrity(AssetKind::Revision, "r", "x"),
            RepositoryError::serialization("x"),
            RepositoryError::migration("0001", "x"),
            RepositoryError::storage("x"),
        ];
        let registered = [
            code::RESOURCE_NOT_FOUND,
            code::BUSINESS_RULE_VIOLATION,
            code::RECOVERY_REQUIRED,
            code::INTERNAL_ERROR,
            code::RESOURCE_UNAVAILABLE,
        ];
        for case in cases {
            assert!(
                registered.contains(&case.code()),
                "{} 的码 {} 不在 kernel 已登记码表内",
                case.as_str(),
                case.code()
            );
            assert!(ErrorCategory::ALL.contains(&case.category()));
        }
    }

    #[test]
    fn conflict_carries_the_four_required_elements() {
        // §10：并发冲突必须包含 ModelId / Expected / Actual / 冲突类型。
        let expected = revision_id();
        let actual = revision_id();
        let error = RepositoryError::conflict(
            model_id(),
            Some(expected),
            Some(actual),
            ConflictKind::RevisionPointer,
        );
        match &error {
            RepositoryError::Conflict {
                model_id: id,
                expected: e,
                actual: a,
                kind,
            } => {
                assert_eq!(*e, Some(expected));
                assert_eq!(*a, Some(actual));
                assert_eq!(*kind, ConflictKind::RevisionPointer);
                assert!(!id.is_nil());
            }
            other => panic!("unexpected: {other:?}"),
        }
        let text = error.to_string();
        assert!(text.contains("预期修订") && text.contains("实际修订"));
    }

    #[test]
    fn conflict_kind_codes_are_distinct_per_semantics() {
        // 同一语义不得采用不同码：修订类同码，版本/行号类同码。
        assert_eq!(
            ConflictKind::RevisionPointer.code(),
            ConflictKind::RevisionNumber.code()
        );
        assert_eq!(
            ConflictKind::VersionLabel.code(),
            ConflictKind::RowVersion.code()
        );
        assert_ne!(
            ConflictKind::RevisionPointer.code(),
            ConflictKind::VersionLabel.code()
        );
    }

    #[test]
    fn domain_projection_keeps_category_and_code() {
        let error = RepositoryError::storage("磁盘写入失败");
        let domain = error.to_domain_error();
        assert_eq!(
            domain.to_external(),
            (ErrorCategory::Dependency, code::RESOURCE_UNAVAILABLE)
        );
        assert_eq!(domain.path.as_deref(), Some("$.repository.storage"));
        // 领域错误文本不得出现 SQL 或 SQLite 原始错误串。
        assert!(!domain.message.to_uppercase().contains("SQLITE"));
    }
}
