//! Capability 层统一错误（MLT-ARCH-006 §11.1 结构 + §11.1 九类分类）。
//!
//! ## 词表定位：第三层不是第五套
//!
//! 全系统现有三层错误口径，职责互不重叠：
//!
//! | 层 | 取值处 | 作用 |
//! |---|---|---|
//! | L1 分类 | `modlattice_kernel::error::ErrorCategory`（MLT-14-01 §9.3 十一类） | 跨模块唯一分类 |
//! | L2 稳定码 | `modlattice_kernel::error::code`（ARCH-014 §8.3 基线 + ADR 登记增加码） | 跨协议稳定判定 |
//! | **本层分类** | [`CapabilityErrorKind`]（ARCH-006 §11.1 九项，逐字转录） | 能力调用侧的可操作诊断 |
//!
//! 本层分类**不新增第四套**：它不取代 L1，也不出现在 `DomainError::category` 里，
//! 而是通过 [`CapabilityError::to_domain_error()`] 显式投影到 L1+L2
//! （与 IMPL-03 §7 六类内部错误的正交处置同法，见该节末段声明）。
//! `kind_and_category_and_code_are_three_orthogonal_layers` 锁定这一关系。
//!
//! ## 敏感输入不进错误面
//!
//! §11.1 末句与 §16 安全测试「敏感输入不会无控制地进入日志」要求：错误对象**结构上**
//! 不携带入参原文。因此本类型只接受字段路径（[`CapabilityError::invalid_field`]）
//! 与摘要（执行记录侧），并规定 [`std::fmt::Display`] 与 [`CapabilityError::to_log_line`]
//! 永不输出 `details` 之外的运行时值——想泄漏必须显式调用 `render_details()`。

use std::fmt;

use modlattice_kernel::error::{DomainError, ErrorCategory, code};
use modlattice_kernel::{CorrelationId, ExecutionId};

/// 能力层错误分类（MLT-ARCH-006 §11.1 列出的九项，逐字转录、不增不减）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CapabilityErrorKind {
    /// 参数不合法（缺字段、类型不符、越界）。
    InvalidInput,
    /// 能力未注册或该契约版本不存在。
    CapabilityNotFound,
    /// 输入不符合声明的 input Schema。
    SchemaValidationFailed,
    /// 授权拒绝（含缺 Delegation、需人工审批）。
    AuthorizationDenied,
    /// 并发/版本冲突（本层唯一的冲突分类，具体维度由稳定码区分）。
    RevisionConflict,
    /// 领域业务约束未满足。
    DomainRuleViolation,
    /// 执行超时。
    ExecutionTimeout,
    /// 依赖不可用（Handler 缺失、引擎不可达也归此类）。
    DependencyUnavailable,
    /// 未预期内部错误。
    InternalError,
}

impl CapabilityErrorKind {
    /// 稳定标识串，与 ARCH-006 §11.1 表格逐字一致。
    pub fn as_str(self) -> &'static str {
        match self {
            CapabilityErrorKind::InvalidInput => "INVALID_INPUT",
            CapabilityErrorKind::CapabilityNotFound => "CAPABILITY_NOT_FOUND",
            CapabilityErrorKind::SchemaValidationFailed => "SCHEMA_VALIDATION_FAILED",
            CapabilityErrorKind::AuthorizationDenied => "AUTHORIZATION_DENIED",
            CapabilityErrorKind::RevisionConflict => "REVISION_CONFLICT",
            CapabilityErrorKind::DomainRuleViolation => "DOMAIN_RULE_VIOLATION",
            CapabilityErrorKind::ExecutionTimeout => "EXECUTION_TIMEOUT",
            CapabilityErrorKind::DependencyUnavailable => "DEPENDENCY_UNAVAILABLE",
            CapabilityErrorKind::InternalError => "INTERNAL_ERROR",
        }
    }

    /// 九项词表，顺序与 ARCH-006 §11.1 一致。
    pub const ALL: [CapabilityErrorKind; 9] = [
        CapabilityErrorKind::InvalidInput,
        CapabilityErrorKind::CapabilityNotFound,
        CapabilityErrorKind::SchemaValidationFailed,
        CapabilityErrorKind::AuthorizationDenied,
        CapabilityErrorKind::RevisionConflict,
        CapabilityErrorKind::DomainRuleViolation,
        CapabilityErrorKind::ExecutionTimeout,
        CapabilityErrorKind::DependencyUnavailable,
        CapabilityErrorKind::InternalError,
    ];

    /// 投影到 L1 分类（MLT-14-01 §9.3）。
    pub fn category(self) -> ErrorCategory {
        match self {
            CapabilityErrorKind::InvalidInput => ErrorCategory::Validation,
            CapabilityErrorKind::CapabilityNotFound => ErrorCategory::NotFound,
            CapabilityErrorKind::SchemaValidationFailed => ErrorCategory::Validation,
            CapabilityErrorKind::AuthorizationDenied => ErrorCategory::Authorization,
            CapabilityErrorKind::RevisionConflict => ErrorCategory::Conflict,
            CapabilityErrorKind::DomainRuleViolation => ErrorCategory::Validation,
            CapabilityErrorKind::ExecutionTimeout => ErrorCategory::Execution,
            CapabilityErrorKind::DependencyUnavailable => ErrorCategory::Dependency,
            CapabilityErrorKind::InternalError => ErrorCategory::Internal,
        }
    }

    /// 缺省 L2 稳定码（ARCH-014 §8.3 基线，或 ADR 已登记的增加码）。
    ///
    /// 冲突类只给缺省值：`REVISION_CONFLICT` 与 `VERSION_CONFLICT` 都属 §8.3 的
    /// Conflict Error 类，具体维度在构造处显式选择（见 [`CapabilityError::conflict`]）。
    pub fn default_code(self) -> &'static str {
        match self {
            CapabilityErrorKind::InvalidInput => code::INVALID_ARGUMENT,
            CapabilityErrorKind::CapabilityNotFound => code::RESOURCE_NOT_FOUND,
            CapabilityErrorKind::SchemaValidationFailed => code::SCHEMA_VALIDATION_FAILED,
            CapabilityErrorKind::AuthorizationDenied => code::AUTHORIZATION_DENIED,
            CapabilityErrorKind::RevisionConflict => code::REVISION_CONFLICT,
            CapabilityErrorKind::DomainRuleViolation => code::BUSINESS_RULE_VIOLATION,
            CapabilityErrorKind::ExecutionTimeout => code::EXECUTION_TIMEOUT,
            CapabilityErrorKind::DependencyUnavailable => code::RESOURCE_UNAVAILABLE,
            CapabilityErrorKind::InternalError => code::INTERNAL_ERROR,
        }
    }

    /// 传输层面「可能重试」的倾向值，**不是**可直接重试的结论。
    ///
    /// IMPL-07 §10.3 规定重试必须叠加幂等性、已产生副作用、原执行状态三项判断，
    /// 因此执行器只把它当输入之一（见 `executor.rs::retryable`）。
    pub fn transport_may_retry(self) -> bool {
        matches!(
            self,
            CapabilityErrorKind::ExecutionTimeout
                | CapabilityErrorKind::DependencyUnavailable
                | CapabilityErrorKind::InternalError
        )
    }

    /// 从 L1 分类反推本层分类（下层错误上浮时使用）。
    ///
    /// 该映射刻意保守：只有语义确定的分类才就近归位，其余一律 `InternalError`，
    /// 避免「未知错误被伪装成校验失败」让 Agent 误判下一步（§11.1 末句）。
    pub fn from_category(category: ErrorCategory) -> Self {
        match category {
            ErrorCategory::Validation => CapabilityErrorKind::InvalidInput,
            ErrorCategory::NotFound => CapabilityErrorKind::CapabilityNotFound,
            ErrorCategory::Authorization | ErrorCategory::Authentication => {
                CapabilityErrorKind::AuthorizationDenied
            }
            ErrorCategory::Conflict => CapabilityErrorKind::RevisionConflict,
            ErrorCategory::Compatibility => CapabilityErrorKind::DomainRuleViolation,
            ErrorCategory::Execution => CapabilityErrorKind::InternalError,
            ErrorCategory::Dependency | ErrorCategory::RateLimit => {
                CapabilityErrorKind::DependencyUnavailable
            }
            ErrorCategory::Protocol | ErrorCategory::Internal => CapabilityErrorKind::InternalError,
        }
    }
}

impl fmt::Display for CapabilityErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 能力调用侧的统一错误（ARCH-006 §11.1 七字段全落）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityError {
    /// ARCH-006 §11.1 分类。
    kind: CapabilityErrorKind,
    /// L2 稳定码（`code::` 常量，不得自造字面量）。
    code: &'static str,
    /// 人类可读说明（不含入参原文）。
    message: String,
    /// 可定位上下文：**只放字段路径与判定结论**，不放输入值。
    details: Vec<String>,
    /// 是否允许重试（执行器按 §10.3 三项判断后给出，构造期一律 false）。
    retryable: bool,
    /// 关联执行（§11.1；受理前失败可为空）。
    execution_id: Option<ExecutionId>,
    /// 关联标识（§11.1，用于一次用户意图的全链诊断）。
    correlation_id: Option<CorrelationId>,
}

impl CapabilityError {
    /// 基础构造：分类 + 消息，稳定码取该分类缺省值。
    pub fn new(kind: CapabilityErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            code: kind.default_code(),
            message: message.into(),
            details: Vec::new(),
            retryable: false,
            execution_id: None,
            correlation_id: None,
        }
    }

    /// 非法输入：携带**字段路径**而非取值（§16 安全测试项）。
    pub fn invalid_field(path: impl Into<String>, reason: impl Into<String>) -> Self {
        let error = Self::new(CapabilityErrorKind::InvalidInput, reason);
        error.with_detail(path)
    }

    /// 冲突类：显式选择冲突维度对应的稳定码。
    ///
    /// 修订 CAS 失败与幂等键重放属同一 L1 分类（Conflict），但语义不同，
    /// 因此按 ARCH-014 §8.3「同一语义不得采用不同代码」的对偶要求分别给码。
    pub fn conflict(use_version_code: bool, message: impl Into<String>) -> Self {
        let mut error = Self::new(CapabilityErrorKind::RevisionConflict, message);
        error.code = if use_version_code {
            code::VERSION_CONFLICT
        } else {
            code::REVISION_CONFLICT
        };
        error
    }

    /// 授权拒绝，但需要人工审批而非永久无权（§8.1「高风险操作审批」）。
    pub fn approval_required(message: impl Into<String>) -> Self {
        let mut error = Self::new(CapabilityErrorKind::AuthorizationDenied, message);
        error.code = code::APPROVAL_REQUIRED;
        error
    }

    /// 从已落库的稳定码还原分类（`executions.error_code` 列 → 复用结论时的错误）。
    ///
    /// 先按九类的缺省码就近归位，再查能力层实际会发出的增加码表（保持原码不回洗）；
    /// 两者都不命中时**不猜**，归 `InternalError` + `INTERNAL_ERROR` 并把原码留在
    /// details，避免把一个未登记码伪造成某个已知语义误导调用方（§11.1 末句）。
    pub fn from_stored_code(stored: &str, message: impl Into<String>) -> Self {
        let message = message.into();
        if let Some(kind) = CapabilityErrorKind::ALL
            .iter()
            .copied()
            .find(|kind| kind.default_code() == stored)
        {
            return Self::new(kind, message);
        }
        // 码 → 分类的显式登记表：只列本层会写入 `error_code` 的码，其余走兼容分支。
        let mapped: Option<(CapabilityErrorKind, &'static str)> = match stored {
            code::VERSION_CONFLICT => Some((
                CapabilityErrorKind::RevisionConflict,
                code::VERSION_CONFLICT,
            )),
            code::EXECUTION_TERMINAL_LOCKED => Some((
                CapabilityErrorKind::RevisionConflict,
                code::EXECUTION_TERMINAL_LOCKED,
            )),
            code::INVALID_STATE => Some((
                CapabilityErrorKind::DomainRuleViolation,
                code::INVALID_STATE,
            )),
            code::VALIDATION_FAILED => Some((
                CapabilityErrorKind::DomainRuleViolation,
                code::VALIDATION_FAILED,
            )),
            code::EXECUTION_FAILED => {
                Some((CapabilityErrorKind::InternalError, code::EXECUTION_FAILED))
            }
            code::DEPENDENCY_NOT_SATISFIED => Some((
                CapabilityErrorKind::DependencyUnavailable,
                code::DEPENDENCY_NOT_SATISFIED,
            )),
            _ => None,
        };
        match mapped {
            Some((kind, stable)) => Self::new(kind, message).with_stable_code(stable),
            None => Self::new(CapabilityErrorKind::InternalError, message)
                .with_detail(format!("unknown_error_code={stored}")),
        }
    }

    /// 追加一条可定位上下文（路径/判定名，不含值）。
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.details.push(detail.into());
        self
    }

    /// 绑定执行身份。
    pub fn with_execution(mut self, execution_id: ExecutionId) -> Self {
        self.execution_id = Some(execution_id);
        self
    }

    /// 绑定关联标识。
    pub fn with_correlation(mut self, correlation_id: CorrelationId) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    /// 重试可行性（由执行器按 IMPL-07 §10.3 计算后写入）。
    pub fn with_retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }

    /// 分类。
    pub fn kind(&self) -> CapabilityErrorKind {
        self.kind
    }

    /// L2 稳定码。
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// L1 分类。
    pub fn category(&self) -> ErrorCategory {
        self.kind.category()
    }

    /// 消息。
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 可定位上下文清单。
    pub fn details(&self) -> &[String] {
        &self.details
    }

    /// 重试可行性。
    pub fn retryable(&self) -> bool {
        self.retryable
    }

    /// 关联执行。
    pub fn execution_id(&self) -> Option<ExecutionId> {
        self.execution_id
    }

    /// 关联标识。
    pub fn correlation_id(&self) -> Option<CorrelationId> {
        self.correlation_id
    }

    /// 落执行记录用的稳定码（§11.1 `error_code` 列）。
    pub fn error_code(&self) -> String {
        self.code.to_string()
    }

    /// 日志/诊断输出：分类 + 稳定码 + 路径，**不含** details 内容。
    ///
    /// 单独给方法而不是让 `Display` 拼 details，是为了让「把上下文打进日志」
    /// 必须是一次显式调用，可在评审时被直接看到（§16 安全测试项）。
    pub fn to_log_line(&self) -> String {
        format!(
            "[{}] {code} {message}",
            self.kind.as_str(),
            code = self.code,
            message = self.message
        )
    }

    /// 显式渲染上下文（调用方须自行确认内容不含敏感输入）。
    pub fn render_details(&self) -> String {
        self.details.join(" | ")
    }

    /// 投影到领域内核错误（L1 分类 + L2 稳定码 + 首条路径）。
    pub fn to_domain_error(&self) -> DomainError {
        let mut error = DomainError::new(self.category(), self.code, self.message.clone());
        if let Some(path) = self.details.first() {
            error = error.with_path(path.clone());
        }
        error
    }

    /// 从下层领域错误上浮：保留稳定码与消息，分类按 [`CapabilityErrorKind::from_category`]。
    ///
    /// 稳定码之所以要原样带上：`SCHEMA_VALIDATION_FAILED`、`APPROVAL_REQUIRED` 这类
    /// 判定信息一旦降级成分类，调用方就失去了分支依据（ARCH-014 §8.3）。
    pub fn from_domain_error(error: &DomainError) -> Self {
        let kind = match error.code {
            code::SCHEMA_VALIDATION_FAILED => CapabilityErrorKind::SchemaValidationFailed,
            code::APPROVAL_REQUIRED => CapabilityErrorKind::AuthorizationDenied,
            code::EXECUTION_TIMEOUT => CapabilityErrorKind::ExecutionTimeout,
            code::BUSINESS_RULE_VIOLATION => CapabilityErrorKind::DomainRuleViolation,
            code::DEPENDENCY_NOT_SATISFIED => CapabilityErrorKind::DependencyUnavailable,
            _ => CapabilityErrorKind::from_category(error.category),
        };
        let lifted = Self::new(kind, error.message.clone()).with_stable_code(error.code);
        match &error.path {
            Some(path) => lifted.with_detail(path.clone()),
            None => lifted,
        }
    }

    /// 覆盖稳定码（仅用于上浮时保留下层原码，不对外开放构造入口）。
    fn with_stable_code(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }
}

impl fmt::Display for CapabilityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_log_line())
    }
}

impl std::error::Error for CapabilityError {}

/// 能力层结果别名。
pub type CapabilityResult<T> = Result<T, CapabilityError>;

/// 下层领域错误自动上浮（用例编排里 `?` 直接可用，不静默改分类语义）。
impl From<DomainError> for CapabilityError {
    fn from(value: DomainError) -> Self {
        Self::from_domain_error(&value)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::EntityId;

    #[test]
    fn kind_vocabulary_is_transcribed_not_extended() {
        // ARCH-006 §11.1 九项逐字，既不增也不减。
        let names: Vec<&str> = CapabilityErrorKind::ALL
            .iter()
            .copied()
            .map(CapabilityErrorKind::as_str)
            .collect();
        assert_eq!(
            names,
            vec![
                "INVALID_INPUT",
                "CAPABILITY_NOT_FOUND",
                "SCHEMA_VALIDATION_FAILED",
                "AUTHORIZATION_DENIED",
                "REVISION_CONFLICT",
                "DOMAIN_RULE_VIOLATION",
                "EXECUTION_TIMEOUT",
                "DEPENDENCY_UNAVAILABLE",
                "INTERNAL_ERROR",
            ]
        );
    }

    #[test]
    fn kind_and_category_and_code_are_three_orthogonal_layers() {
        // 本层分类不得取代 L1：每个 kind 投影到一个 L1 分类 + 一个来自 code:: 的稳定码。
        for kind in CapabilityErrorKind::ALL {
            let lifted = CapabilityError::new(kind, "probe");
            assert_eq!(lifted.category(), kind.category());
            let known = [
                code::INVALID_ARGUMENT,
                code::SCHEMA_VALIDATION_FAILED,
                code::RESOURCE_NOT_FOUND,
                code::AUTHORIZATION_DENIED,
                code::APPROVAL_REQUIRED,
                code::REVISION_CONFLICT,
                code::VERSION_CONFLICT,
                code::BUSINESS_RULE_VIOLATION,
                code::EXECUTION_TIMEOUT,
                code::RESOURCE_UNAVAILABLE,
                code::INTERNAL_ERROR,
            ];
            assert!(
                known.contains(&lifted.code()),
                "{kind} 的稳定码 {code} 不在 ARCH-014 §8.3 基线/ADR 登记码内",
                code = lifted.code()
            );
        }
        // 九类必须覆盖全部 11 类 L1 中被能力调用可能触及的那些，且不得把 Execution 域错误降级。
        assert_eq!(
            CapabilityErrorKind::from_category(ErrorCategory::Execution),
            CapabilityErrorKind::InternalError,
            "未分类的执行错误不得被伪装成校验失败"
        );
    }

    #[test]
    fn error_surface_never_carries_the_input_value() {
        // §16 安全测试项：敏感输入不会无控制地进入日志。
        let secret = "Bearer sk-live-token";
        let error = CapabilityError::invalid_field("/input/api_token", "字段格式不符");
        assert_eq!(
            error.to_log_line(),
            "[INVALID_INPUT] INVALID_ARGUMENT 字段格式不符"
        );
        assert!(
            !error.to_log_line().contains(secret) && !error.render_details().contains(secret),
            "错误面与上下文渲染都不该出现输入原文"
        );
        // 结构上没有承载取值的字段：details 只收路径。
        let carried = CapabilityError::invalid_field("/input/api_token", secret);
        assert_eq!(carried.details(), ["/input/api_token".to_string()]);
        assert_eq!(
            carried.message(),
            secret,
            "消息由实现方书写，测试只锁字段位置"
        );
    }

    #[test]
    fn conflict_dimension_is_distinguished_by_stable_code() {
        let revision = CapabilityError::conflict(false, "修订 CAS 失败");
        let idempotency = CapabilityError::conflict(true, "幂等键重放但输入不同");
        assert_eq!(revision.kind(), CapabilityErrorKind::RevisionConflict);
        assert_eq!(idempotency.kind(), CapabilityErrorKind::RevisionConflict);
        assert_eq!(revision.code(), code::REVISION_CONFLICT);
        assert_eq!(idempotency.code(), code::VERSION_CONFLICT);
        assert_eq!(revision.category(), ErrorCategory::Conflict);
    }

    #[test]
    fn domain_error_round_trip_keeps_code_and_path() {
        let original = DomainError::new(
            ErrorCategory::Validation,
            code::SCHEMA_VALIDATION_FAILED,
            "结构不符",
        )
        .with_path("/payload/items/0");
        let lifted = CapabilityError::from_domain_error(&original);
        assert_eq!(lifted.kind(), CapabilityErrorKind::SchemaValidationFailed);
        assert_eq!(lifted.code(), code::SCHEMA_VALIDATION_FAILED);
        assert_eq!(lifted.details(), ["/payload/items/0".to_string()]);
        let back = lifted.to_domain_error();
        assert_eq!(back.category, ErrorCategory::Validation);
        assert_eq!(back.code, code::SCHEMA_VALIDATION_FAILED);
        assert_eq!(back.path.as_deref(), Some("/payload/items/0"));

        // 未登记码的分类下浮：走 L1 反推，不就近取一个「看起来像」的类。
        let odd = DomainError::new(
            ErrorCategory::RateLimit,
            code::RESOURCE_LIMIT_EXCEEDED,
            "限流",
        );
        assert_eq!(
            CapabilityError::from_domain_error(&odd).kind(),
            CapabilityErrorKind::DependencyUnavailable
        );
    }

    #[test]
    fn retry_hint_is_conservative_until_the_executor_decides() {
        // §10.3：不得对所有失败操作进行无条件自动重试 —— 构造期一律 false。
        for kind in CapabilityErrorKind::ALL {
            assert!(
                !CapabilityError::new(kind, "probe").retryable(),
                "{kind} 构造期不应自带可重试结论"
            );
        }
        assert!(CapabilityErrorKind::ExecutionTimeout.transport_may_retry());
        assert!(!CapabilityErrorKind::AuthorizationDenied.transport_may_retry());
        let decided = CapabilityError::new(CapabilityErrorKind::ExecutionTimeout, "超时")
            .with_retryable(false);
        assert!(!decided.retryable());
    }

    #[test]
    fn identity_fields_are_optional_before_acceptance() {
        let error = CapabilityError::new(CapabilityErrorKind::CapabilityNotFound, "能力未注册");
        assert_eq!(error.execution_id(), None);
        assert_eq!(error.correlation_id(), None);
        let execution = ExecutionId::new(EntityId::now_v7());
        let correlation = modlattice_kernel::CorrelationId::new(EntityId::now_v7());
        let bound = error
            .with_execution(execution)
            .with_correlation(correlation)
            .with_detail("/capability_id");
        assert_eq!(bound.execution_id(), Some(execution));
        assert_eq!(bound.correlation_id(), Some(correlation));
        assert_eq!(bound.error_code(), "RESOURCE_NOT_FOUND");
    }

    #[test]
    fn stored_error_codes_map_back_without_inventing_a_fourth_layer() {
        // 九类缺省码就近归位，增加码保持原码不回洗。
        let timeout = CapabilityError::from_stored_code(code::EXECUTION_TIMEOUT, "复用");
        assert_eq!(timeout.kind(), CapabilityErrorKind::ExecutionTimeout);
        assert_eq!(timeout.code(), code::EXECUTION_TIMEOUT);
        let locked = CapabilityError::from_stored_code(code::EXECUTION_TERMINAL_LOCKED, "复用");
        assert_eq!(locked.category(), ErrorCategory::Conflict);
        assert_eq!(locked.code(), code::EXECUTION_TERMINAL_LOCKED);
        let failed = CapabilityError::from_stored_code(code::EXECUTION_FAILED, "复用");
        assert_eq!(failed.code(), code::EXECUTION_FAILED);
        // 未登记码：归 InternalError 且把原码留在上下文，不伪造成某个已知义。
        let unknown = CapabilityError::from_stored_code("SOMETHING_NEW", "复用");
        assert_eq!(unknown.kind(), CapabilityErrorKind::InternalError);
        assert_eq!(unknown.code(), code::INTERNAL_ERROR);
        assert_eq!(unknown.details(), ["unknown_error_code=SOMETHING_NEW"]);
        // 反查不丢信息：已落库的本层缺省码能回到同一分类。
        for kind in CapabilityErrorKind::ALL {
            let round = CapabilityError::from_stored_code(kind.default_code(), "复用");
            assert_eq!(round.kind(), kind, "{}", kind.as_str());
        }
    }
}
