//! Schema 层的失败场景与错误配对（MLT-IMPL-05 §6.2/§7.2/§8/§11）。
//!
//! ## 只复用、不新增词表
//!
//! 本类型把 Schema 运行时的失败场景映射到 **kernel 已登记的 (L1 分类, L2 稳定码) 配对**
//! （MLT-ADR-002 的两层错误模型），不新增任何分类或码。理由：Schema 校验失败与
//! 模型校验失败在协议侧（IMPL-07 §6.4、MCP/REST 映射表）必须走同一张对账表，
//! 多一套码等于多一套映射。由
//! `every_schema_failure_uses_a_registered_pair` 逐条锁定。
//!
//! ## 三条刻意的配对选择
//!
//! 1. **`EngineFailure` 归 `Dependency`**：JSON Schema 引擎编译失败是本 crate 之外的
//!    组件不可用，不是用户内容有误；把它记成 `Validation` 会让用户去改模型而问题在引擎。
//! 2. **`AccessDenied` 与 `TargetNotFound` 是两个变体、两条码**（§8 末段）：
//!    引用解析必须能区分「不存在」与「存在但你无权看到」，否则探测请求会退化成
//!    与拒绝相同的响应，泄露不可访问资源的存在性。此处两者不同码正是为了
//!    让上层可以按语义选择「合并回答」还是「如实回答」。
//! 3. **`VersionUnavailable` 与 `TargetNotFound` 同码不同景**：都是 `RESOURCE_NOT_FOUND`，
//!    区别在消息里是否带版本坐标。§6.2 要求「指定 Schema 版本不可用时返回明确错误」，
//!    但 L2 码表未给它专属码——新增一码会破坏「所有对外码取自 kernel 码表」的纪律，
//!    因此宁可同码并在 `path` 里给出 `(schema_id, version)` 二元坐标。

use modlattice_kernel::error::code;
use modlattice_kernel::{DomainError, DomainResult, ErrorCategory};

/// Schema 运行时的失败场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SchemaFailure {
    /// 定义本身不合法（缺字段、结构错误、键语法不合规）。
    InvalidDefinition,
    /// 领域不变量被破坏（已发布 Schema 被覆盖、成员重复、状态与内容矛盾）。
    InvariantViolation,
    /// 身份或文本输入不合规（nil 身份、空名、超限文本）。
    InvalidIdentity,
    /// 目标资产不存在或不可见。
    TargetNotFound,
    /// 指定版本不可用（§6.2：不得自动选最新、不得静默回退）。
    VersionUnavailable,
    /// 实例内容与声明类型不匹配（§7.2 的六类识别结果）。
    TypeMismatch,
    /// 版本组合不兼容或使用了不支持的类型扩展（§5.1 interim 边界、§11）。
    Incompatible,
    /// 当前状态不允许该操作（生命周期非法转换、未发布即用于正式验证）。
    IllegalState,
    /// 校验引擎不可用（编译失败、内部错误）。
    EngineFailure,
    /// 资源存在但调用方无权访问（§8 与「不存在」必须可区分）。
    AccessDenied,
}

impl SchemaFailure {
    /// 对外 L1 分类（MLT-14-01 §9.3 十一类之内）。
    pub fn category(self) -> ErrorCategory {
        match self {
            SchemaFailure::InvalidDefinition => ErrorCategory::Validation,
            SchemaFailure::InvariantViolation => ErrorCategory::Validation,
            SchemaFailure::InvalidIdentity => ErrorCategory::Validation,
            SchemaFailure::TargetNotFound => ErrorCategory::NotFound,
            SchemaFailure::VersionUnavailable => ErrorCategory::NotFound,
            SchemaFailure::TypeMismatch => ErrorCategory::Validation,
            SchemaFailure::Incompatible => ErrorCategory::Compatibility,
            SchemaFailure::IllegalState => ErrorCategory::Conflict,
            SchemaFailure::EngineFailure => ErrorCategory::Dependency,
            SchemaFailure::AccessDenied => ErrorCategory::Authorization,
        }
    }

    /// 对外 L2 稳定码（全部取自 kernel 已登记码表）。
    pub fn code(self) -> &'static str {
        match self {
            SchemaFailure::InvalidDefinition => code::INVALID_ARGUMENT,
            SchemaFailure::InvariantViolation => code::BUSINESS_RULE_VIOLATION,
            SchemaFailure::InvalidIdentity => code::INVALID_ARGUMENT,
            SchemaFailure::TargetNotFound => code::RESOURCE_NOT_FOUND,
            SchemaFailure::VersionUnavailable => code::RESOURCE_NOT_FOUND,
            SchemaFailure::TypeMismatch => code::SCHEMA_VALIDATION_FAILED,
            SchemaFailure::Incompatible => code::INCOMPATIBLE_ASSET,
            SchemaFailure::IllegalState => code::INVALID_STATE,
            SchemaFailure::EngineFailure => code::RESOURCE_UNAVAILABLE,
            SchemaFailure::AccessDenied => code::AUTHORIZATION_DENIED,
        }
    }

    /// 场景的稳定标识，仅用于诊断，不进入对外契约。
    pub fn as_str(self) -> &'static str {
        match self {
            SchemaFailure::InvalidDefinition => "InvalidDefinition",
            SchemaFailure::InvariantViolation => "InvariantViolation",
            SchemaFailure::InvalidIdentity => "InvalidIdentity",
            SchemaFailure::TargetNotFound => "TargetNotFound",
            SchemaFailure::VersionUnavailable => "VersionUnavailable",
            SchemaFailure::TypeMismatch => "TypeMismatch",
            SchemaFailure::Incompatible => "Incompatible",
            SchemaFailure::IllegalState => "IllegalState",
            SchemaFailure::EngineFailure => "EngineFailure",
            SchemaFailure::AccessDenied => "AccessDenied",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [SchemaFailure; 10] = [
        SchemaFailure::InvalidDefinition,
        SchemaFailure::InvariantViolation,
        SchemaFailure::InvalidIdentity,
        SchemaFailure::TargetNotFound,
        SchemaFailure::VersionUnavailable,
        SchemaFailure::TypeMismatch,
        SchemaFailure::Incompatible,
        SchemaFailure::IllegalState,
        SchemaFailure::EngineFailure,
        SchemaFailure::AccessDenied,
    ];

    /// 构造领域错误。`subject` 为领域对象名（`SchemaDefinition` / `TypeResolver` …），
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

/// Schema 层内部使用的结果别名，避免每个模块重复 import 两个名字。
pub type SchemaResult<T> = DomainResult<T>;

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_schema_failure_uses_a_registered_pair() {
        // 不得为 Schema 层新增分类或码：全部落在 kernel 已登记的两层词表内。
        let registered = [
            code::INVALID_ARGUMENT,
            code::SCHEMA_VALIDATION_FAILED,
            code::VALIDATION_FAILED,
            code::BUSINESS_RULE_VIOLATION,
            code::INVALID_VALUE,
            code::INVALID_STATE,
            code::RESOURCE_NOT_FOUND,
            code::INCOMPATIBLE_ASSET,
            code::RESOURCE_UNAVAILABLE,
            code::AUTHORIZATION_DENIED,
            code::DEPENDENCY_NOT_SATISFIED,
            code::INTERNAL_ERROR,
        ];
        for failure in SchemaFailure::ALL {
            assert!(
                registered.contains(&failure.code()),
                "{} 的码 `{}` 不在 kernel 已登记码表内",
                failure.as_str(),
                failure.code()
            );
            // 分类必须是十一类之一（kernel 已保证，此处再钉一次场景归属）。
            assert!(
                ErrorCategory::ALL.contains(&failure.category()),
                "{} 的分类不在 L1 词表内",
                failure.as_str()
            );
        }
    }

    #[test]
    fn not_found_and_access_denied_are_distinguishable() {
        // §8：权限拒绝与资源不存在必须保持不同错误语义。
        let missing = SchemaFailure::TargetNotFound.error("ReferenceResolver", "目标模型不存在");
        let denied = SchemaFailure::AccessDenied.error("ReferenceResolver", "目标模型不可访问");
        assert_ne!(missing.category, denied.category);
        assert_ne!(missing.code, denied.code);
    }

    #[test]
    fn version_unavailable_shares_the_not_found_code_by_design() {
        // 与 TargetNotFound 同码：登记在案，不是疏漏（见模块文档第 3 条）。
        assert_eq!(
            SchemaFailure::VersionUnavailable.code(),
            SchemaFailure::TargetNotFound.code()
        );
        assert_eq!(
            SchemaFailure::VersionUnavailable.category(),
            SchemaFailure::TargetNotFound.category()
        );
    }

    #[test]
    fn engine_failure_is_not_blamed_on_the_content() {
        // 引擎问题归 Dependency，用户内容问题归 Validation——两者不得混用同一分类。
        assert_eq!(
            SchemaFailure::EngineFailure.category(),
            ErrorCategory::Dependency
        );
        assert_eq!(
            SchemaFailure::TypeMismatch.category(),
            ErrorCategory::Validation
        );
    }

    #[test]
    fn vocabulary_has_no_duplicates() {
        let names: BTreeSet<&str> = SchemaFailure::ALL.iter().map(|f| f.as_str()).collect();
        assert_eq!(names.len(), SchemaFailure::ALL.len());
    }

    #[test]
    fn message_names_the_subject_and_path_is_carried() {
        let error = SchemaFailure::TypeMismatch.error_at(
            "TypeResolver",
            "字段类型不符",
            "$.elements[3].priority",
        );
        assert_eq!(error.message, "TypeResolver: 字段类型不符");
        assert_eq!(error.path.as_deref(), Some("$.elements[3].priority"));
        assert_eq!(error.category, ErrorCategory::Validation);
        // 无明细时只留主体名，不产生尾随冒号。
        assert_eq!(
            SchemaFailure::InvalidDefinition
                .error("SchemaDefinition", "")
                .message,
            "SchemaDefinition"
        );
    }
}
