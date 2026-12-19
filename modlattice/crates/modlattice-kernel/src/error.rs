//! 统一领域错误模型（MLT-IMPL-03 §7、ADR-002）。
//!
//! L1 分类严格对齐 **MLT-14-01 §9.3 十一类**——该节是全系统错误分类的唯一权威，
//! 领域层不得另行定义分类集合，只能在分类之下登记稳定错误码（L2 = MLT-ARCH-014 §8.3）。
//! MLT-IMPL-03 §7 另有一套六类的「类型层内部错误」口径，属正交维度而非第五套分类：
//! 对外传播一律走本模块的 `ErrorCategory`，F2 提供 `DomainError::to_external()` 显式映射。

use std::fmt;

/// L1 错误分类，与 MLT-14-01 §9.3 逐项对齐（共 11 类，不得增删）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCategory {
    /// 身份认证失败。
    Authentication,
    /// 无权执行。
    Authorization,
    /// 输入或领域验证失败。
    Validation,
    /// 状态或版本冲突。
    Conflict,
    /// Schema、Prototype 或 Mapping 之间不兼容。
    Compatibility,
    /// 资源不存在或不可见。
    NotFound,
    /// 请求频率或资源配额受限。
    RateLimit,
    /// 外部依赖失败或不可用。
    Dependency,
    /// 任务执行失败。
    Execution,
    /// 协议层错误。
    Protocol,
    /// 服务内部异常。
    Internal,
}

impl ErrorCategory {
    /// 稳定分类标识，供日志、错误码映射与契约测试使用。
    pub fn as_str(self) -> &'static str {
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

    /// 全系统错误分类词表（供测试断言「词表复用而非另造」，纪律来源 POC-06
    /// `status_vocabulary_is_reused_not_invented`）。
    pub const ALL: [ErrorCategory; 11] = [
        ErrorCategory::Authentication,
        ErrorCategory::Authorization,
        ErrorCategory::Validation,
        ErrorCategory::Conflict,
        ErrorCategory::Compatibility,
        ErrorCategory::NotFound,
        ErrorCategory::RateLimit,
        ErrorCategory::Dependency,
        ErrorCategory::Execution,
        ErrorCategory::Protocol,
        ErrorCategory::Internal,
    ];
}

/// L2 稳定错误码基线（MLT-ARCH-014 §8.3 子集 + ADR-004/ADR-010 已登记的专用码）。
///
/// 适配层可在此之上增加专用码，但同一语义不得采用不同码（ARCH-014 §8.3）。
pub mod code {
    /// 参数不合法。
    pub const INVALID_ARGUMENT: &str = "INVALID_ARGUMENT";
    /// 输入结构不符合 Schema。
    pub const SCHEMA_VALIDATION_FAILED: &str = "SCHEMA_VALIDATION_FAILED";
    /// 通用验证未通过。
    pub const VALIDATION_FAILED: &str = "VALIDATION_FAILED";
    /// 领域业务约束未满足。
    pub const BUSINESS_RULE_VIOLATION: &str = "BUSINESS_RULE_VIOLATION";
    /// 实例值不符合类型口径（ADR-017 §Decision 2 拦截 NaN/Infinity）。
    pub const INVALID_VALUE: &str = "INVALID_VALUE";
    /// 非法状态迁移。
    pub const INVALID_STATE: &str = "INVALID_STATE";
    /// 身份认证失败。
    pub const AUTHENTICATION_FAILED: &str = "AUTHENTICATION_FAILED";
    /// 权限不足。
    pub const AUTHORIZATION_DENIED: &str = "AUTHORIZATION_DENIED";
    /// 需要人工审批。
    pub const APPROVAL_REQUIRED: &str = "APPROVAL_REQUIRED";
    /// 目标资产不存在或不可见。
    pub const RESOURCE_NOT_FOUND: &str = "RESOURCE_NOT_FOUND";
    /// 版本或并发冲突（基线码）。
    pub const VERSION_CONFLICT: &str = "VERSION_CONFLICT";
    /// 修订并发冲突（ADR-004 两阶段写入 CAS 失败专用码，属 §8.3 允许的增加码）。
    pub const REVISION_CONFLICT: &str = "REVISION_CONFLICT";
    /// Schema/Prototype/Mapping 不兼容。
    pub const INCOMPATIBLE_ASSET: &str = "INCOMPATIBLE_ASSET";
    /// 超出请求频率或资源配额。
    pub const RESOURCE_LIMIT_EXCEEDED: &str = "RESOURCE_LIMIT_EXCEEDED";
    /// 外部资源不可用。
    pub const RESOURCE_UNAVAILABLE: &str = "RESOURCE_UNAVAILABLE";
    /// 执行依赖的前置对象未满足。
    pub const DEPENDENCY_NOT_SATISFIED: &str = "DEPENDENCY_NOT_SATISFIED";
    /// 执行失败。
    pub const EXECUTION_FAILED: &str = "EXECUTION_FAILED";
    /// 执行超时。
    pub const EXECUTION_TIMEOUT: &str = "EXECUTION_TIMEOUT";
    /// 执行记录已终态，不得改写（ADR-010 终态锁定）。
    pub const EXECUTION_TERMINAL_LOCKED: &str = "EXECUTION_TERMINAL_LOCKED";
    /// 协议层错误。
    pub const PROTOCOL_ERROR: &str = "PROTOCOL_ERROR";
    /// 未预期内部错误。
    pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";
    /// 中断修订需要恢复检查（ADR-004 §5）。
    pub const RECOVERY_REQUIRED: &str = "RECOVERY_REQUIRED";
}

/// 领域错误：稳定分类 + 稳定错误码 + 人读消息 + 可选定位路径。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainError {
    /// L1 分类。
    pub category: ErrorCategory,
    /// L2 稳定错误码，取值应来自 [`code`]。
    pub code: &'static str,
    /// 面向人的说明，不进入契约对账。
    pub message: String,
    /// 出错位置（如实例 JSON path），用于可定位错误（MLT-IMPL-05 §9.2）。
    pub path: Option<String>,
}

impl DomainError {
    /// 构造一个不携带定位路径的错误。
    pub fn new(category: ErrorCategory, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            category,
            code,
            message: message.into(),
            path: None,
        }
    }

    /// 附加定位路径（链式）。
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 对外契约表示：`分类 / 错误码` 两段稳定标识。
    ///
    /// 消息与路径不进入稳定标识，避免人读文案变化影响契约对账。
    pub fn to_external(&self) -> (ErrorCategory, &'static str) {
        (self.category, self.code)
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
        if let Some(path) = &self.path {
            write!(f, " (at {path})")?;
        }
        Ok(())
    }
}

impl std::error::Error for DomainError {}

/// 领域统一返回类型。
pub type DomainResult<T> = Result<T, DomainError>;

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// MLT-14-01 §9.3 十一类的稳定标识全表，逐字对账，不得增删。
    const AUTHORITARY: [&str; 11] = [
        "AUTHENTICATION_ERROR",
        "AUTHORIZATION_ERROR",
        "VALIDATION_ERROR",
        "CONFLICT_ERROR",
        "COMPATIBILITY_ERROR",
        "NOT_FOUND",
        "RATE_LIMIT",
        "DEPENDENCY_ERROR",
        "EXECUTION_ERROR",
        "PROTOCOL_ERROR",
        "INTERNAL_ERROR",
    ];

    #[test]
    fn category_vocabulary_is_reused_not_invented() {
        let rendered: Vec<&str> = ErrorCategory::ALL
            .iter()
            .copied()
            .map(ErrorCategory::as_str)
            .collect();
        assert_eq!(
            rendered,
            AUTHORITARY.to_vec(),
            "L1 分类必须逐项等于 MLT-14-01 §9.3"
        );
        assert_eq!(
            rendered
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            11,
            "分类标识不得重复"
        );
    }

    #[test]
    fn stable_codes_do_not_collide() {
        let codes = [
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
        assert_eq!(codes.len(), 22);
        assert_eq!(
            codes
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            22,
            "同一语义不得采用不同码，不同语义不得共用码（MLT-ARCH-014 §8.3）"
        );
    }

    #[test]
    fn external_projection_ignores_human_text() {
        let a = DomainError::new(
            ErrorCategory::Conflict,
            code::REVISION_CONFLICT,
            "基线不匹配",
        );
        let b = DomainError::new(
            ErrorCategory::Conflict,
            code::REVISION_CONFLICT,
            "base mismatch",
        )
        .with_path("/model/revisions/3");
        assert_eq!(
            a.to_external(),
            b.to_external(),
            "人读文案与 path 不得影响契约对账"
        );
        assert_eq!(b.category, ErrorCategory::Conflict);
        assert_eq!(b.path.as_deref(), Some("/model/revisions/3"));
        assert!(
            a.to_string().contains("CONFLICT_ERROR") && a.to_string().contains("REVISION_CONFLICT")
        );
        assert!(
            !a.to_string().contains("(at "),
            "无 path 时不得输出定位后缀"
        );
    }
}
