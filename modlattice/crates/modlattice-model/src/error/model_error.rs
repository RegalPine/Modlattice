//! 模型层领域错误构造（MLT-IMPL-04 §14 `error/model_error.rs`）。
//!
//! ## 为什么不新增错误词表
//!
//! 全系统对外错误契约只有两层：L1 分类 = `MLT-14-01` §9.3 十一类（唯一权威），
//! L2 稳定码 = `MLT-ARCH-014` §8.3 基线 + ADR 已登记增加码（合并在
//! `modlattice-kernel::error::code`）。本模块**既不是第三套分类，也不是新的码表**：
//! 它只是把模型层反复出现的失败场景与其**已注册的** (L1, L2) 配对具名化，避免八个
//! 模块各写一遍字符串字面量（IMPL-03 §243「同一语义不得采用不同码」）。
//!
//! 因此本类型不逃出函数签名：所有公开 API 一律返回 `DomainResult<T>`，调用方拿到的
//! 始终是 `DomainError`。`tests/lifecycle_matrix.rs` 断言本模块使用的每个分类都在
//! `ErrorCategory::ALL` 内、每个码都能在 kernel 码表中找到，且配对与 kernel 的映射表
//! 一致（不得为同一场景另立码）。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};

/// 模型层失败场景的具名 (L1, L2) 配对。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelFailure {
    /// 当前生命周期状态不允许该操作（非法状态转换、已归档资产再修订）。
    ///
    /// 与 `KernelErrorKind::InvalidState` 同配对（Conflict / INVALID_STATE），不另立码。
    InvalidState,
    /// 违反领域不变量（Metadata 与 Content 的 Schema 身份不一致等构造期约束）。
    InvariantViolation,
    /// 身份或标识文本无效（名称为空、类型键含空白、摘要长度不符）。
    InvalidIdentity,
    /// 引用的目标不存在（元素、修订、版本、Schema）。
    TargetNotFound,
    /// 修订序号或修订基线冲突（跳号、复用已存在的修订号）。
    RevisionConflict,
    /// 版本与修订的关系不成立（版本摘要与来源修订不符）。
    VersionConflict,
    /// 资产之间不兼容（模型类型未注册、Schema 版本缺失）。
    IncompatibleAsset,
    /// 该操作在当前实施阶段不支持（如跨模型元素迁移保留身份）。
    Unsupported,
}

impl ModelFailure {
    /// 对外 L1 分类。
    pub fn category(self) -> ErrorCategory {
        match self {
            ModelFailure::InvalidState => ErrorCategory::Conflict,
            ModelFailure::InvariantViolation => ErrorCategory::Validation,
            ModelFailure::InvalidIdentity => ErrorCategory::Validation,
            ModelFailure::TargetNotFound => ErrorCategory::NotFound,
            ModelFailure::RevisionConflict => ErrorCategory::Conflict,
            ModelFailure::VersionConflict => ErrorCategory::Conflict,
            ModelFailure::IncompatibleAsset => ErrorCategory::Compatibility,
            ModelFailure::Unsupported => ErrorCategory::Validation,
        }
    }

    /// 对外 L2 稳定码（全部取自 kernel 已登记码表）。
    pub fn code(self) -> &'static str {
        match self {
            ModelFailure::InvalidState => code::INVALID_STATE,
            ModelFailure::InvariantViolation => code::BUSINESS_RULE_VIOLATION,
            ModelFailure::InvalidIdentity => code::INVALID_ARGUMENT,
            ModelFailure::TargetNotFound => code::RESOURCE_NOT_FOUND,
            ModelFailure::RevisionConflict => code::REVISION_CONFLICT,
            ModelFailure::VersionConflict => code::VERSION_CONFLICT,
            ModelFailure::IncompatibleAsset => code::INCOMPATIBLE_ASSET,
            ModelFailure::Unsupported => code::VALIDATION_FAILED,
        }
    }

    /// 场景的稳定标识，仅用于诊断，不进入对外契约。
    pub fn as_str(self) -> &'static str {
        match self {
            ModelFailure::InvalidState => "InvalidState",
            ModelFailure::InvariantViolation => "InvariantViolation",
            ModelFailure::InvalidIdentity => "InvalidIdentity",
            ModelFailure::TargetNotFound => "TargetNotFound",
            ModelFailure::RevisionConflict => "RevisionConflict",
            ModelFailure::VersionConflict => "VersionConflict",
            ModelFailure::IncompatibleAsset => "IncompatibleAsset",
            ModelFailure::Unsupported => "Unsupported",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [ModelFailure; 8] = [
        ModelFailure::InvalidState,
        ModelFailure::InvariantViolation,
        ModelFailure::InvalidIdentity,
        ModelFailure::TargetNotFound,
        ModelFailure::RevisionConflict,
        ModelFailure::VersionConflict,
        ModelFailure::IncompatibleAsset,
        ModelFailure::Unsupported,
    ];

    /// 构造领域错误。`subject` 为领域对象名（`Model` / `ModelRevision` …），
    /// 与 `detail` 一起拼成人读消息；契约对 (category, code) 由本类型决定。
    pub fn error(self, subject: &str, detail: impl Into<String>) -> DomainError {
        let detail = detail.into();
        let message = if detail.is_empty() {
            subject.to_string()
        } else {
            format!("{subject}: {detail}")
        };
        DomainError::new(self.category(), self.code(), message)
    }

    /// 带定位路径的构造（路径口径与 kernel 一致：`$` 起头的字段路径）。
    pub fn error_at(self, subject: &str, detail: impl Into<String>, path: &str) -> DomainError {
        self.error(subject, detail).with_path(path)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::KernelErrorKind;

    #[test]
    fn every_model_failure_uses_a_registered_category_and_code() {
        // 不得为模型层新增分类或码：全部落在 kernel 已登记的两层词表内。
        let registered = [
            code::INVALID_ARGUMENT,
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::BUSINESS_RULE_VIOLATION,
            code::INVALID_VALUE,
            code::INVALID_STATE,
            code::AUTHENTICATION_FAILED,
            code::AUTHORIZATION_DENIED,
            code::APPROVAL_REQUIRED,
            code::RESOURCE_NOT_FOUND,
            code::VERSION_CONFLICT,
            code::REVISION_CONFLICT,
            code::INCOMPATIBLE_ASSET,
            code::RESOURCE_LIMIT_EXCEEDED,
            code::RESOURCE_UNAVAILABLE,
            code::DEPENDENCY_NOT_SATISFIED,
            code::EXECUTION_FAILED,
            code::EXECUTION_TIMEOUT,
            code::EXECUTION_TERMINAL_LOCKED,
            code::PROTOCOL_ERROR,
            code::INTERNAL_ERROR,
            code::RECOVERY_REQUIRED,
        ];
        for failure in ModelFailure::ALL {
            assert!(
                ErrorCategory::ALL.contains(&failure.category()),
                "{failure:?} 的分类不在 L1 十一类内"
            );
            assert!(
                registered.contains(&failure.code()),
                "{failure:?} 使用了未登记的稳定码 {}",
                failure.code()
            );
        }
    }

    #[test]
    fn pairs_that_kernel_already_decided_are_not_re_decided_here() {
        // 同一场景在 kernel 与 model 必须给出同一 (L1, L2)：防止「同义不同码」。
        let shared = [
            (
                KernelErrorKind::InvalidState,
                ModelFailure::InvalidState,
                "状态不允许操作",
            ),
            (
                KernelErrorKind::InvariantViolation,
                ModelFailure::InvariantViolation,
                "不变量违反",
            ),
            (
                KernelErrorKind::InvalidIdentity,
                ModelFailure::InvalidIdentity,
                "身份无效",
            ),
            (
                KernelErrorKind::EntityNotFound,
                ModelFailure::TargetNotFound,
                "目标不存在",
            ),
            (
                KernelErrorKind::Conflict,
                ModelFailure::VersionConflict,
                "版本冲突",
            ),
            (
                KernelErrorKind::UnsupportedOperation,
                ModelFailure::Unsupported,
                "不支持的操作",
            ),
        ];
        for (kernel, model, scene) in shared {
            assert_eq!(
                kernel.category(),
                model.category(),
                "{scene} 的 L1 分类两处不一致"
            );
            assert_eq!(kernel.code(), model.code(), "{scene} 的稳定码两处不一致");
        }

        // RevisionConflict 用的是 ADR-004 已登记的 REVISION_CONFLICT（修订冲突：同一修订内
        // 身份重复、序号跳号，以及后续仓储层的 CAS 失败）；kernel 内部六类只给到通用的
        // VERSION_CONFLICT，属两个场景，因此不强求同码，但不得新增未登记码。
        assert_eq!(
            ModelFailure::RevisionConflict.code(),
            code::REVISION_CONFLICT
        );
        assert_eq!(
            ModelFailure::RevisionConflict.category(),
            ErrorCategory::Conflict
        );
    }

    #[test]
    fn message_names_the_subject_and_keeps_the_contract_pair() {
        let error = ModelFailure::TargetNotFound.error_at(
            "ModelRelationship",
            "端点元素不存在",
            "$.relationships[0].to",
        );
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
        assert_eq!(error.path.as_deref(), Some("$.relationships[0].to"));
        assert!(error.message.contains("ModelRelationship"));
        assert!(error.message.contains("端点元素不存在"));
        // detail 为空时不产生尾随分隔符。
        assert_eq!(
            ModelFailure::Unsupported.error("Model", "").message,
            "Model"
        );
    }
}
