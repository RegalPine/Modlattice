//! 统一领域错误模型（POC-01 §7.2 目标 4：实现统一错误模型）。
//!
//! 分类语义对齐 `MLT-14-01` §9.3 的 L1 错误分类（11 类，全系统唯一权威）。
//! 领域核心不得自造分类集合，只能在分类之下登记内部错误码（L2 = `MLT-ARCH-014` §8.3）。
//! 这验证了 ARCH-015 §7.3「领域错误具有稳定分类」与 R-004（统一入口）。

use std::fmt;

/// L1 领域错误分类，与 MLT-14-01 §9.3 逐项对齐（11 类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    Authentication,
    Authorization,
    Validation,
    Conflict,
    Compatibility,
    NotFound,
    RateLimit,
    Dependency,
    Execution,
    Protocol,
    Internal,
}

impl ErrorCategory {
    /// 稳定分类标识字符串，供日志、错误码映射与契约测试使用。
    pub fn as_str(&self) -> &'static str {
        match self {
            ErrorCategory::Authentication => "AUTHENTICATION_ERROR",
            ErrorCategory::Authorization => "AUTHORIZATION_ERROR",
            ErrorCategory::Validation => "VALIDATION_ERROR",
            ErrorCategory::Conflict => "CONFLICT_ERROR",
            ErrorCategory::Compatibility => "COMPATIBILITY_ERROR",
            ErrorCategory::NotFound => "NOT_FOUND",
            ErrorCategory::RateLimit => "RATE_LIMIT",
            ErrorCategory::Dependency => "DEPENDENCY_ERROR",
            ErrorCategory::Execution => "EXECUTION_ERROR",
            ErrorCategory::Protocol => "PROTOCOL_ERROR",
            ErrorCategory::Internal => "INTERNAL_ERROR",
        }
    }
}

/// 领域错误：稳定分类 + 内部错误码 + 人读消息 + 可选定位路径。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainError {
    pub category: ErrorCategory,
    /// L2 稳定错误码（如 MODEL_VALIDATION_FAILED），对齐 MLT-ARCH-014 §8.3。
    pub code: &'static str,
    pub message: String,
    /// 出错位置（如实例 JSON path），供可定位错误（ARCH-015 §8.3 验收）。
    pub path: Option<String>,
}

impl DomainError {
    pub fn new(category: ErrorCategory, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            category,
            code,
            message: message.into(),
            path: None,
        }
    }
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {}: {}",
            self.category.as_str(),
            self.code,
            self.message
        )?;
        if let Some(p) = &self.path {
            write!(f, " (at {p})")?;
        }
        Ok(())
    }
}

impl std::error::Error for DomainError {}

/// 领域统一返回类型。
pub type DomainResult<T> = Result<T, DomainError>;
