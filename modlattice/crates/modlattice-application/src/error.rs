//! 应用层错误包络（MLT-IMPL-01 §7.6 统一错误映射的应用侧落点）。
//!
//! 应用层**不重新分类**：L1 分类永远来自 `modlattice-kernel::error::ErrorCategory`
//! （MLT-14-01 §9.3 唯一权威）。本包络只补两件事：出错的应用用例名，以及
//! 「同一语义不得采用不同错误码」所要求的直通（ADR-002）。

use modlattice_kernel::error::{DomainError, ErrorCategory};

/// 应用层用例的统一返回：错误一律带用例上下文，不新增第二种错误类型。
pub type ApplicationResult<T> = Result<T, ApplicationError>;

/// 应用层错误：领域错误 + 用例上下文。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationError {
    /// 原始领域错误，分类与稳定码由它承载。
    pub source: DomainError,
    /// 出错的应用用例名（如 `create_model_revision`），供日志与 ExecutionRecord 定位。
    pub use_case: Option<&'static str>,
}

impl ApplicationError {
    /// 包装一个领域错误。
    pub fn new(source: DomainError, use_case: &'static str) -> Self {
        Self {
            source,
            use_case: Some(use_case),
        }
    }

    /// L1 分类直通，不做二次映射。
    pub fn category(&self) -> ErrorCategory {
        self.source.category
    }

    /// L2 稳定码直通。
    pub fn code(&self) -> &'static str {
        self.source.code
    }
}

impl From<DomainError> for ApplicationError {
    fn from(source: DomainError) -> Self {
        Self {
            source,
            use_case: None,
        }
    }
}

impl std::fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.use_case {
            Some(use_case) => write!(f, "use case `{use_case}` failed: {}", self.source),
            None => write!(f, "{}", self.source),
        }
    }
}

impl std::error::Error for ApplicationError {}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    #[test]
    fn category_and_code_pass_through_unchanged() {
        let domain = DomainError::new(
            ErrorCategory::Conflict,
            code::REVISION_CONFLICT,
            "CAS 影响行数 0",
        );
        let app = ApplicationError::new(domain.clone(), "create_model_revision");
        assert_eq!(app.category(), ErrorCategory::Conflict);
        assert_eq!(app.code(), code::REVISION_CONFLICT);
        assert_eq!(app.source, domain, "包络不得丢失原始错误");
    }

    #[test]
    fn display_keeps_stable_pair_and_adds_context() {
        let app = ApplicationError::from(DomainError::new(
            ErrorCategory::Validation,
            code::SCHEMA_VALIDATION_FAILED,
            "缺少必填字段",
        ));
        let rendered = app.to_string();
        assert!(rendered.contains("VALIDATION_ERROR"), "{rendered}");
        assert!(rendered.contains("SCHEMA_VALIDATION_FAILED"), "{rendered}");
    }
}
