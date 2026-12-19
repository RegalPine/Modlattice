//! Kernel 内部错误类型与到 L1/L2 的显式映射（MLT-IMPL-03 §7）。
//!
//! 六个类别由 IMPL-03 §7 的表格逐项转录，**不得增删**：新增内部类别等同于扩大
//! Kernel 的错误面，必须先回写规范。每个内部类别映射到唯一一对
//! `(ErrorCategory, code)`，映射表本身是契约（测试 `kernel_error_mapping_is_one_to_one`）。

use std::fmt;

use super::{DomainError, ErrorCategory, code};

/// IMPL-03 §7 的六类领域 Kernel 内部错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KernelErrorKind {
    /// 身份格式或值无效（IMPL-03 §7）。
    InvalidIdentity,
    /// 对象当前状态不允许执行该操作。
    InvalidState,
    /// 违反领域不变量。
    InvariantViolation,
    /// 指定实体不存在。
    EntityNotFound,
    /// 状态或版本冲突。
    Conflict,
    /// 当前领域对象不支持该操作。
    UnsupportedOperation,
}

impl KernelErrorKind {
    /// 内部类别的稳定标识串（不等于对外 L1 分类串）。
    pub fn as_str(self) -> &'static str {
        match self {
            KernelErrorKind::InvalidIdentity => "InvalidIdentity",
            KernelErrorKind::InvalidState => "InvalidState",
            KernelErrorKind::InvariantViolation => "InvariantViolation",
            KernelErrorKind::EntityNotFound => "EntityNotFound",
            KernelErrorKind::Conflict => "Conflict",
            KernelErrorKind::UnsupportedOperation => "UnsupportedOperation",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [KernelErrorKind; 6] = [
        KernelErrorKind::InvalidIdentity,
        KernelErrorKind::InvalidState,
        KernelErrorKind::InvariantViolation,
        KernelErrorKind::EntityNotFound,
        KernelErrorKind::Conflict,
        KernelErrorKind::UnsupportedOperation,
    ];

    /// 对外 L1 分类（MLT-14-01 §9.3）。
    ///
    /// 注意 `UnsupportedOperation` 归 Validation 而非 Internal：它是调用方可纠正的
    /// 请求问题，不是服务内部异常（IMPL-03 §243「不将权限拒绝伪装成普通领域错误」的
    /// 同一条纪律在此的镜像）。
    pub fn category(self) -> ErrorCategory {
        match self {
            KernelErrorKind::InvalidIdentity => ErrorCategory::Validation,
            KernelErrorKind::InvalidState => ErrorCategory::Conflict,
            KernelErrorKind::InvariantViolation => ErrorCategory::Validation,
            KernelErrorKind::EntityNotFound => ErrorCategory::NotFound,
            KernelErrorKind::Conflict => ErrorCategory::Conflict,
            KernelErrorKind::UnsupportedOperation => ErrorCategory::Validation,
        }
    }

    /// 对外 L2 稳定码（MLT-ARCH-014 §8.3 基线 + ADR 已登记增加码）。
    pub fn code(self) -> &'static str {
        match self {
            KernelErrorKind::InvalidIdentity => code::INVALID_ARGUMENT,
            KernelErrorKind::InvalidState => code::INVALID_STATE,
            KernelErrorKind::InvariantViolation => code::BUSINESS_RULE_VIOLATION,
            KernelErrorKind::EntityNotFound => code::RESOURCE_NOT_FOUND,
            KernelErrorKind::Conflict => code::VERSION_CONFLICT,
            KernelErrorKind::UnsupportedOperation => code::VALIDATION_FAILED,
        }
    }
}

impl fmt::Display for KernelErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Kernel 不变量违反：内部类别 + 受影响的类型名 + 人读细节。
///
/// `subject` 只允许携带类型/字段名，**不得**携带密钥、内部路径或敏感运行信息
/// （IMPL-03 §244 与 ARCH-014 §8.3 尾段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelViolation {
    /// 内部错误类别。
    pub kind: KernelErrorKind,
    /// 受影响的领域类型或字段名，用于定位。
    pub subject: &'static str,
    /// 面向开发者的补充说明，不进入契约对账。
    pub detail: String,
    /// 可选定位路径（如实例 JSON path）。
    pub path: Option<String>,
}

impl KernelViolation {
    /// 构造一条内部违反。
    pub fn new(kind: KernelErrorKind, subject: &'static str, detail: impl Into<String>) -> Self {
        Self {
            kind,
            subject,
            detail: detail.into(),
            path: None,
        }
    }

    /// 附加定位路径（链式）。
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 显式映射为对外 `DomainError`：L1 分类 + L2 稳定码 + 可定位信息。
    pub fn to_domain_error(&self) -> DomainError {
        let message = format!("{} 违反（{}）: {}", self.kind, self.subject, self.detail);
        let error = DomainError::new(self.kind.category(), self.kind.code(), message);
        match &self.path {
            Some(path) => error.with_path(path.clone()),
            None => error,
        }
    }
}

impl fmt::Display for KernelViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_domain_error())
    }
}

impl From<KernelViolation> for DomainError {
    fn from(value: KernelViolation) -> Self {
        value.to_domain_error()
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::HashSet;

    #[test]
    fn kernel_vocabulary_is_reused_not_invented() {
        let rendered: Vec<&str> = KernelErrorKind::ALL
            .iter()
            .copied()
            .map(KernelErrorKind::as_str)
            .collect();
        assert_eq!(
            rendered,
            vec![
                "InvalidIdentity",
                "InvalidState",
                "InvariantViolation",
                "EntityNotFound",
                "Conflict",
                "UnsupportedOperation"
            ],
            "MLT-IMPL-03 §7 的六个内部类别不得增删"
        );
    }

    #[test]
    fn kernel_error_mapping_is_one_to_one() {
        // 六个内部类别必须映射到六个互不相同的 (分类, 码) 对：既不塌缩也不另造分类。
        let pairs: HashSet<(ErrorCategory, &str)> = KernelErrorKind::ALL
            .iter()
            .copied()
            .map(|kind| (kind.category(), kind.code()))
            .collect();
        assert_eq!(pairs.len(), 6, "映射表存在塌缩: {pairs:?}");
        let categories: HashSet<ErrorCategory> = KernelErrorKind::ALL
            .iter()
            .copied()
            .map(KernelErrorKind::category)
            .collect();
        for category in &categories {
            assert!(
                ErrorCategory::ALL.contains(category),
                "内部映射产生了第五套分类 {category:?}"
            );
        }
        // 授权拒绝不得由内部类别表达（§243：不得伪装成普通领域错误）。
        assert!(!categories.contains(&ErrorCategory::Authorization));
    }

    #[test]
    fn violation_carries_locatable_path_and_stable_pair() {
        let violation = KernelViolation::new(
            KernelErrorKind::InvalidIdentity,
            "ModelId",
            "期望小写连字符 UUID",
        )
        .with_path("/body/model_id");
        let error = violation.to_domain_error();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::INVALID_ARGUMENT);
        assert_eq!(error.path.as_deref(), Some("/body/model_id"));
        assert!(error.message.contains("InvalidIdentity") && error.message.contains("ModelId"));
        assert_eq!(DomainError::from(violation.clone()), error);
    }
}
