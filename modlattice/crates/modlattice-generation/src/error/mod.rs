//! Generation 层领域错误构造。
//!
//! 复用 kernel 错误词表（L1 分类 + L2 稳定码），不新增错误分类。

use modlattice_kernel::error::{DomainError, ErrorCategory, code};

/// Generation 层失败场景的具名 (L1, L2) 配对。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GenerationFailure {
    /// Mapping 规则不合法（缺失、冲突、引用不存在的模板）。
    MappingInvalid,
    /// 模板渲染失败（语法错误、变量缺失）。
    TemplateRender,
    /// 生成计划不可执行（前置条件不满足、依赖环）。
    PlanInvalid,
    /// 文件写入冲突（路径冲突、所有权冲突）。
    WriteConflict,
    /// 资产路径不安全（路径穿越）。
    UnsafePath,
    /// 违反领域不变量。
    InvariantViolation,
    /// 该操作在当前实施阶段不支持。
    Unsupported,
}

impl GenerationFailure {
    /// 对外 L1 分类。
    pub fn category(self) -> ErrorCategory {
        match self {
            Self::MappingInvalid => ErrorCategory::Validation,
            Self::TemplateRender => ErrorCategory::Validation,
            Self::PlanInvalid => ErrorCategory::Validation,
            Self::WriteConflict => ErrorCategory::Conflict,
            Self::UnsafePath => ErrorCategory::Validation,
            Self::InvariantViolation => ErrorCategory::Validation,
            Self::Unsupported => ErrorCategory::Validation,
        }
    }

    /// 对外 L2 稳定码。
    pub fn code(self) -> &'static str {
        match self {
            Self::MappingInvalid => code::SCHEMA_VALIDATION_FAILED,
            Self::TemplateRender => code::VALIDATION_FAILED,
            Self::PlanInvalid => code::BUSINESS_RULE_VIOLATION,
            Self::WriteConflict => code::VERSION_CONFLICT,
            Self::UnsafePath => code::INVALID_ARGUMENT,
            Self::InvariantViolation => code::BUSINESS_RULE_VIOLATION,
            Self::Unsupported => code::VALIDATION_FAILED,
        }
    }

    /// 场景的稳定标识。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MappingInvalid => "MappingInvalid",
            Self::TemplateRender => "TemplateRender",
            Self::PlanInvalid => "PlanInvalid",
            Self::WriteConflict => "WriteConflict",
            Self::UnsafePath => "UnsafePath",
            Self::InvariantViolation => "InvariantViolation",
            Self::Unsupported => "Unsupported",
        }
    }

    /// 词表。
    pub const ALL: [Self; 7] = [
        Self::MappingInvalid,
        Self::TemplateRender,
        Self::PlanInvalid,
        Self::WriteConflict,
        Self::UnsafePath,
        Self::InvariantViolation,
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
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn every_failure_uses_registered_category_and_code() {
        let registered = [
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::BUSINESS_RULE_VIOLATION,
            code::VERSION_CONFLICT,
            code::INVALID_ARGUMENT,
        ];
        for failure in GenerationFailure::ALL {
            assert!(ErrorCategory::ALL.contains(&failure.category()));
            assert!(registered.contains(&failure.code()));
        }
    }
}
