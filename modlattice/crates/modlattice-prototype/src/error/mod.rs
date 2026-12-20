//! Prototype 层领域错误构造。
//!
//! ## 为什么不新增错误词表
//!
//! 全系统对外错误契约只有两层：L1 分类 = `MLT-14-01` §9.3 十一类（唯一权威），
//! L2 稳定码 = `MLT-ARCH-014` §8.3 基线 + ADR 已登记增加码。本模块**既不是第三套
//! 分类，也不是新的码表**：它只是把 Prototype 层反复出现的失败场景与其**已注册的**
//! (L1, L2) 配对具名化，避免各模块各写一遍字符串字面量。
//!
//! 所有公开 API 一律返回 `DomainResult<T>`，调用方拿到的始终是 `DomainError`。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};

/// Prototype 层失败场景的具名 (L1, L2) 配对。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrototypeFailure {
    /// 当前生命周期状态不允许该操作。
    InvalidState,
    /// 违反领域不变量（构造期约束、版本不可变性）。
    InvariantViolation,
    /// 身份或标识文本无效（名称为空、版本格式错误、路径穿越）。
    InvalidIdentity,
    /// 引用的目标不存在（Prototype、版本、Manifest）。
    TargetNotFound,
    /// Prototype 或资产不兼容（模型类型不匹配、Schema 版本缺失）。
    IncompatibleAsset,
    /// 依赖解析失败（循环依赖、版本冲突）。
    DependencyResolution,
    /// Manifest 格式或内容不合法。
    ManifestInvalid,
    /// 该操作在当前实施阶段不支持。
    Unsupported,
}

impl PrototypeFailure {
    /// 对外 L1 分类。
    pub fn category(self) -> ErrorCategory {
        match self {
            Self::InvalidState => ErrorCategory::Conflict,
            Self::InvariantViolation => ErrorCategory::Validation,
            Self::InvalidIdentity => ErrorCategory::Validation,
            Self::TargetNotFound => ErrorCategory::NotFound,
            Self::IncompatibleAsset => ErrorCategory::Compatibility,
            Self::DependencyResolution => ErrorCategory::Validation,
            Self::ManifestInvalid => ErrorCategory::Validation,
            Self::Unsupported => ErrorCategory::Validation,
        }
    }

    /// 对外 L2 稳定码（全部取自 kernel 已登记码表）。
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidState => code::INVALID_STATE,
            Self::InvariantViolation => code::BUSINESS_RULE_VIOLATION,
            Self::InvalidIdentity => code::INVALID_ARGUMENT,
            Self::TargetNotFound => code::RESOURCE_NOT_FOUND,
            Self::IncompatibleAsset => code::INCOMPATIBLE_ASSET,
            Self::DependencyResolution => code::DEPENDENCY_NOT_SATISFIED,
            Self::ManifestInvalid => code::SCHEMA_VALIDATION_FAILED,
            Self::Unsupported => code::VALIDATION_FAILED,
        }
    }

    /// 场景的稳定标识，仅用于诊断。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidState => "InvalidState",
            Self::InvariantViolation => "InvariantViolation",
            Self::InvalidIdentity => "InvalidIdentity",
            Self::TargetNotFound => "TargetNotFound",
            Self::IncompatibleAsset => "IncompatibleAsset",
            Self::DependencyResolution => "DependencyResolution",
            Self::ManifestInvalid => "ManifestInvalid",
            Self::Unsupported => "Unsupported",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [Self; 8] = [
        Self::InvalidState,
        Self::InvariantViolation,
        Self::InvalidIdentity,
        Self::TargetNotFound,
        Self::IncompatibleAsset,
        Self::DependencyResolution,
        Self::ManifestInvalid,
        Self::Unsupported,
    ];

    /// 构造领域错误。
    pub fn error(self, subject: &str, detail: impl Into<String>) -> DomainError {
        let detail = detail.into();
        let message = if detail.is_empty() {
            subject.to_string()
        } else {
            format!("{subject}: {detail}")
        };
        DomainError::new(self.category(), self.code(), message)
    }

    /// 带定位路径的构造。
    pub fn error_at(self, subject: &str, detail: impl Into<String>, path: &str) -> DomainError {
        self.error(subject, detail).with_path(path)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn every_prototype_failure_uses_registered_category_and_code() {
        let registered = [
            code::INVALID_ARGUMENT,
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::BUSINESS_RULE_VIOLATION,
            code::INVALID_STATE,
            code::RESOURCE_NOT_FOUND,
            code::INCOMPATIBLE_ASSET,
            code::DEPENDENCY_NOT_SATISFIED,
        ];
        for failure in PrototypeFailure::ALL {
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
    fn message_names_the_subject_and_detail() {
        let error = PrototypeFailure::TargetNotFound.error("Prototype", "version 2.0.0 not found");
        assert_eq!(error.category, ErrorCategory::NotFound);
        assert_eq!(error.code, code::RESOURCE_NOT_FOUND);
        assert!(error.message.contains("Prototype"));
        assert!(error.message.contains("version 2.0.0 not found"));
    }

    #[test]
    fn error_at_includes_path() {
        let error = PrototypeFailure::ManifestInvalid.error_at(
            "Manifest",
            "missing required field",
            "$.technology.language",
        );
        assert_eq!(error.path.as_deref(), Some("$.technology.language"));
    }
}
