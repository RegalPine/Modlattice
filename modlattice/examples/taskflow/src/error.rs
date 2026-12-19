//! TaskFlow 示例工程的失败类型。
//!
//! ## 为什么不直接把四个 core 失败透传出去
//!
//! 用例层要同时调用 model / schema / repository / capability 四条链，各自的失败
//! 类型不同；若在每个方法签名上写四重 `Result<_, Either<…>>`，可读性为零。这里做
//! 的只是**收敛为单一错误面 + 保留原始分类**：`TaskFlowError::category()` 把失败
//! 归到 kernel 的 `ErrorCategory`（MLT-14-01 §9.3 十一类），上层据此判定「是冲突、
//! 是未找到、还是校验失败」，不靠字符串匹配。
//!
//! ## 刻意没有新增错误码
//!
//! 阶段 1 的 L2 稳定码词表由 `kernel::error::code` 唯一持有（ADR-002）。示例工程
//! 出现新码就等于新增第五套词表，因此这里只做映射，不做发明。

use modlattice_kernel::{DomainError, ErrorCategory};

/// 示例工程内部的可预期失败。
#[derive(Debug, thiserror::Error)]
pub enum TaskFlowError {
    /// 内核/Schema/Model 层的领域失败（含 `SchemaFailure` 上浮后的 `DomainError`）。
    #[error("领域失败：{0}")]
    Domain(#[from] DomainError),
    /// 仓库端口失败（冲突、未找到、内容不一致）。
    #[error("持久化失败：{0}")]
    Repository(#[from] modlattice_repository::RepositoryError),
    /// 能力层失败（契约、授权、幂等、Handler）。
    #[error("能力失败：{0}")]
    Capability(#[from] modlattice_capability::CapabilityError),
    /// 应用服务入口失败（统一执行器拒收）。
    #[error("应用服务失败：{0}")]
    Application(#[from] modlattice_application::ApplicationError),
    /// 请求体缺字段或字段形态不对（在交给契约校验之前的自证）。
    #[error("请求输入不合法：{0}")]
    InvalidInput(String),
    /// 指定身份在库里不存在（与「存在但不可见」区分开，后者由授权链负责）。
    #[error("未找到{what}：{identity}")]
    NotFound {
        /// 找不到的对象类别。
        what: &'static str,
        /// 用于诊断的身份文本。
        identity: String,
    },
    /// Schema 源文件读取失败（示例工程把两份 Schema 随源码交付）。
    #[error("Schema 加载失败：{0}")]
    SchemaSource(String),
    /// 领域验证给出否定结论（§3.3 / §8.4）。
    ///
    /// **必须携带结构化结果**：用例失败时调用方要能看到「是哪一层、哪条规则判的」，
    /// 只有一句文本就等于把 §9.3 要求的可追溯性在边界上丢掉了。验证结果同时已落
    /// `validation_results` 表，这里的副本供调用点就地断言，不要求再回查。
    #[error("模型验证未通过：{reason}")]
    ValidationFailed {
        /// 首要问题摘要。
        reason: String,
        /// 结构化验证结果（四层状态 + 问题清单）。
        result: Box<modlattice_schema::ValidationResult>,
    },
    /// 输出契约装配期的序列化失败（不冒充业务校验结论）。
    #[error("序列化失败：{0}")]
    Serialization(String),
    /// 用例缺少**能力执行锚点**：`ExecutionContext.execution_id` 在 `executions` 表里没有记录。
    ///
    /// 这不是过度设计，而是 F5 落库的硬约束：`execution_evidence.execution_id`
    /// 外键引用 `executions(execution_id)`，而 IMPL-08 §10 的五类证据全部携带
    /// `execution_id`。按 ADR-005「应用服务是唯一能力入口」，用例必然运行在一次能力
    /// 执行之内（执行器在调用 Handler 之前已 `journal.begin` 写入起点记录）；若绕过
    /// 执行器直接调服务，证据将无处可落。此处给出**明确诊断**而不是 SQLite 的
    /// `FOREIGN KEY constraint failed`，是为了让「绕过能力入口」这个错误可被识别。
    #[error("用例必须运行在一次能力执行之内：执行 {execution_id} 无记录")]
    NoExecutionAnchor {
        /// 缺锚点的执行身份。
        execution_id: String,
    },
}

/// 示例工程的统一结果别名。
pub type TaskFlowResult<T> = Result<T, TaskFlowError>;

impl TaskFlowError {
    /// 归一到 L1 分类（十一类词表，不增不减）。
    #[must_use]
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::Domain(error) => error.category,
            Self::Repository(error) => error.category(),
            Self::Capability(error) => error.kind().category(),
            Self::Application(error) => error.category(),
            Self::InvalidInput(_) | Self::SchemaSource(_) => ErrorCategory::Validation,
            Self::ValidationFailed { .. } => ErrorCategory::Validation,
            Self::Serialization(_) => ErrorCategory::Internal,
            Self::NoExecutionAnchor { .. } => ErrorCategory::Execution,
            Self::NotFound { .. } => ErrorCategory::NotFound,
        }
    }

    /// 取回失败时携带的结构化验证结果（GP-04 / GP-05 的断言入口）。
    #[must_use]
    pub fn validation(&self) -> Option<&modlattice_schema::ValidationResult> {
        match self {
            Self::ValidationFailed { result, .. } => Some(result),
            _ => None,
        }
    }

    /// 是否为并发冲突（GP-07 的判定口径：CAS 失败必须是冲突，不得降级成校验失败）。
    #[must_use]
    pub fn is_conflict(&self) -> bool {
        self.category() == ErrorCategory::Conflict
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{EntityId, ModelId, RevisionId};
    use modlattice_repository::{ConflictKind, RepositoryError};

    /// 冲突分类必须从端口一路保留到示例错误面，否则 GP-07 只能靠字符串判。
    #[test]
    fn revision_conflict_keeps_conflict_category_across_the_boundary() {
        let model = ModelId::new(EntityId::now_v7());
        let error = TaskFlowError::from(RepositoryError::Conflict {
            model_id: model,
            expected: Some(RevisionId::new(EntityId::now_v7())),
            actual: Some(RevisionId::new(EntityId::now_v7())),
            kind: ConflictKind::RevisionPointer,
        });
        assert_eq!(error.category(), ErrorCategory::Conflict);
        assert!(error.is_conflict());
    }

    /// 未找到与校验失败不得互相冒充（两类结论的处置动作不同）。
    #[test]
    fn not_found_and_validation_do_not_collapse() {
        let missing = TaskFlowError::NotFound {
            what: "Project",
            identity: "0180f000-0000-7000-8000-000000000000".to_string(),
        };
        let invalid = TaskFlowError::InvalidInput("title 缺省".to_string());
        assert_eq!(missing.category(), ErrorCategory::NotFound);
        assert_eq!(invalid.category(), ErrorCategory::Validation);
        assert!(!missing.is_conflict());
    }
}
