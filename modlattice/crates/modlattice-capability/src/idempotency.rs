//! 幂等策略与重放判定（MLT-IMPL-07 §9.1 + 计划 §F6「同键不同输入不得静默复用」）。
//!
//! ## 判定是纯函数
//!
//! [`decide`] 只吃「策略 + 本次输入摘要 + 既有执行视图」，不碰存储也不发副作用——
//! 存储侧的取记录动作在端口 [`crate::execution::ExecutionJournal::find_prior`]，
//! 因此 §16 的「幂等键冲突」用例可以精确断言三档结论，而不必起数据库。
//!
//! ## 三档语义（§9.1）
//!
//! | 策略 | 判定依据 | 阶段 1 落地 |
//! |---|---|---|
//! | `NONE` | 不保证幂等 | 键即便提供也只作为审计字段，不参与去重 |
//! | `REQUEST_KEY` | 调用方给的请求幂等键 | 必须给键，否则受理前拒绝（比 §9.1 更严，理由见 [`IdempotencyPolicy::requires_key`]） |
//! | `NATURAL_KEY` | 业务唯一标识 | 键由调用方放入同一槽位；**从输入推导自然键的规则属 P1**，已登记缺口 |

use modlattice_kernel::ContentDigest;
use serde::{Deserialize, Serialize};

use crate::status::ExecutionStatus;

/// 幂等策略（MLT-IMPL-07 §9.1 三档，逐字转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IdempotencyPolicy {
    /// 不保证幂等。
    None,
    /// 通过请求幂等键识别重复请求。
    RequestKey,
    /// 通过业务唯一标识识别重复操作。
    NaturalKey,
}

impl IdempotencyPolicy {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            IdempotencyPolicy::None => "NONE",
            IdempotencyPolicy::RequestKey => "REQUEST_KEY",
            IdempotencyPolicy::NaturalKey => "NATURAL_KEY",
        }
    }

    /// 三档词表。
    pub const ALL: [IdempotencyPolicy; 3] = [
        IdempotencyPolicy::None,
        IdempotencyPolicy::RequestKey,
        IdempotencyPolicy::NaturalKey,
    ];

    /// 从持久化列值还原。
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|policy| policy.as_str() == text)
    }

    /// 是否参与去重判定。
    pub fn deduplicates(self) -> bool {
        self != IdempotencyPolicy::None
    }

    /// 是否要求调用方提供键。
    ///
    /// 声明 `REQUEST_KEY` / `NATURAL_KEY` 却拿不到键时，「静默不去重」等于让一个
    /// 自称可去重的写操作重复落地，因此本实现选择受理前拒绝。§9.1 未明写这一支，
    /// 属**更严格**的实施裁量，已登记在 `F6-evidence.md` 的取舍清单。
    pub fn requires_key(self) -> bool {
        self.deduplicates()
    }
}

/// 既有执行的判定所需视图（从执行记录投影，不复制整条记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorExecution {
    /// 既有执行身份。
    pub execution_id: modlattice_kernel::ExecutionId,
    /// 既有执行的输入摘要（受理前崩溃时可为空）。
    pub input_digest: Option<ContentDigest>,
    /// 既有执行状态。
    pub status: ExecutionStatus,
    /// 既有输出摘要（成功时用于直接复用结果）。
    pub output_digest: Option<ContentDigest>,
    /// 既有记录携带的稳定错误码（复用失败结论时回带给调用方）。
    pub error_code: Option<String>,
}

impl PriorExecution {
    /// 是否已给出最终结论（终态才可复用结果）。
    pub fn is_settled(&self) -> bool {
        self.status.is_terminal()
    }
}

/// 重放判定结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdempotencyDecision {
    /// 无重复：按新执行受理。
    Fresh,
    /// 命中既有执行且输入一致：直接复用其结论，不产生第二次副作用（§9.1 末句）。
    Reuse {
        /// 被复用的既有执行。
        prior: Box<PriorExecution>,
    },
    /// 命中既有执行但输入不同：必须明确冲突，不得静默复用（§9.1「同一个幂等键不能在不同
    /// 输入内容下静默复用」）。
    Conflict {
        /// 冲突对象。
        prior: Box<PriorExecution>,
        /// 冲突原因（面向调用方的可操作说明，不含输入原文）。
        reason: String,
    },
}

impl IdempotencyDecision {
    /// 是否为「不新建执行」的结论。
    pub fn short_circuits(&self) -> bool {
        !matches!(self, IdempotencyDecision::Fresh)
    }
}

/// 纯函数判定（§9.1）。
///
/// `supplied_key` 为本次请求携带的幂等键；`input_digest` 必须是
/// `canonical::digest(&input)` 的结果——只有规范化后的摘要才让「同一逻辑输入」
/// 在键序不同的两次请求下可比（ADR-017）。
/// `prior` 是按键查到的既有执行（无则 `None`）。
pub fn decide(
    policy: IdempotencyPolicy,
    supplied_key: Option<&str>,
    input_digest: Option<ContentDigest>,
    prior: Option<PriorExecution>,
) -> IdempotencyDecision {
    if !policy.deduplicates() {
        return IdempotencyDecision::Fresh;
    }
    let has_key = supplied_key.is_some_and(|key| !key.trim().is_empty());
    if !has_key {
        // 无键即无从判定，交给上层按 `requires_key` 拒绝；这里保守地按新执行返回，
        // 保证本函数不会因为「键缺失」把请求误判成重放。
        return IdempotencyDecision::Fresh;
    }
    let Some(prior) = prior else {
        return IdempotencyDecision::Fresh;
    };
    // 摘要缺失（受理前崩溃留下的记录）不能被当成「与本次输入一致」——
    // 否则一次未完成的执行会把后续同键请求永久粘住。
    let Some(prior_digest) = prior.input_digest else {
        return IdempotencyDecision::Conflict {
            reason: "既有执行未留下输入摘要（可能在受理前中断），无法判定同键请求是否等价"
                .to_string(),
            prior: Box::new(prior),
        };
    };
    if input_digest != Some(prior_digest) {
        return IdempotencyDecision::Conflict {
            reason: "同一幂等键携带了不同的输入内容".to_string(),
            prior: Box::new(prior),
        };
    }
    if !prior.is_settled() {
        return IdempotencyDecision::Conflict {
            reason: format!(
                "同一幂等键的执行仍在进行中（状态 {}），不得并发复用",
                prior.status.as_str()
            ),
            prior: Box::new(prior),
        };
    }
    IdempotencyDecision::Reuse {
        prior: Box::new(prior),
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{EntityId, ExecutionId};

    fn digest_of(text: &str) -> ContentDigest {
        ContentDigest::of_canonical(text)
    }

    fn prior(status: ExecutionStatus, input: Option<&str>) -> PriorExecution {
        PriorExecution {
            execution_id: ExecutionId::new(EntityId::now_v7()),
            input_digest: input.map(digest_of),
            status,
            output_digest: None,
            error_code: None,
        }
    }

    #[test]
    fn policy_vocabulary_is_transcribed() {
        assert_eq!(
            IdempotencyPolicy::ALL
                .iter()
                .copied()
                .map(IdempotencyPolicy::as_str)
                .collect::<Vec<_>>(),
            vec!["NONE", "REQUEST_KEY", "NATURAL_KEY"]
        );
        for policy in IdempotencyPolicy::ALL {
            assert_eq!(IdempotencyPolicy::parse(policy.as_str()), Some(policy));
        }
        assert_eq!(IdempotencyPolicy::parse("BEST_EFFORT"), None);
        assert!(!IdempotencyPolicy::None.deduplicates());
        assert!(IdempotencyPolicy::NaturalKey.requires_key());
    }

    #[test]
    fn none_policy_never_short_circuits() {
        // §9.1 NONE：不保证幂等，因此给了键、且有同键记录，也仍按新执行处理。
        let decision = decide(
            IdempotencyPolicy::None,
            Some("key-1"),
            Some(digest_of("{}")),
            Some(prior(ExecutionStatus::Succeeded, Some("{}"))),
        );
        assert_eq!(decision, IdempotencyDecision::Fresh);
        assert!(!decision.short_circuits());
    }

    #[test]
    fn same_key_same_input_reuses_the_settled_result() {
        let settled = prior(ExecutionStatus::Succeeded, Some("{\"a\":1}"));
        let decision = decide(
            IdempotencyPolicy::RequestKey,
            Some("key-1"),
            Some(digest_of("{\"a\":1}")),
            Some(settled.clone()),
        );
        assert_eq!(
            decision,
            IdempotencyDecision::Reuse {
                prior: Box::new(settled)
            }
        );
        assert!(decision.short_circuits());
        // 失败终态同样是「已有结论」：复用它的错误码，而不是再跑一次副作用。
        let failed = PriorExecution {
            status: ExecutionStatus::Failed,
            error_code: Some("EXECUTION_FAILED".to_string()),
            ..prior(ExecutionStatus::Failed, Some("{\"a\":1}"))
        };
        let reused = decide(
            IdempotencyPolicy::RequestKey,
            Some("key-1"),
            Some(digest_of("{\"a\":1}")),
            Some(failed.clone()),
        );
        assert_eq!(
            reused,
            IdempotencyDecision::Reuse {
                prior: Box::new(failed)
            }
        );
    }

    #[test]
    fn same_key_different_input_is_a_conflict_not_a_silent_reuse() {
        // §9.1 的核心禁令。
        let settled = prior(ExecutionStatus::Succeeded, Some("{\"a\":1}"));
        let decision = decide(
            IdempotencyPolicy::RequestKey,
            Some("key-1"),
            Some(digest_of("{\"a\":2}")),
            Some(settled.clone()),
        );
        let IdempotencyDecision::Conflict { reason, prior } = decision else {
            panic!("同键不同输入必须冲突，实际 {decision:?}");
        };
        assert_eq!(*prior, settled);
        assert!(reason.contains("不同的输入内容"), "{reason}");
    }

    #[test]
    fn in_flight_and_digestless_priors_are_conflicts() {
        // 未终态：不得并发复用同一键。
        let running = prior(ExecutionStatus::Running, Some("{\"a\":1}"));
        let decision = decide(
            IdempotencyPolicy::RequestKey,
            Some("key-1"),
            Some(digest_of("{\"a\":1}")),
            Some(running),
        );
        let IdempotencyDecision::Conflict { reason, .. } = decision else {
            panic!("进行中的同键执行必须冲突");
        };
        assert!(reason.contains("RUNNING"), "{reason}");
        // 既有记录没有摘要（受理前中断）：不能凭「都是 None」判成等价。
        let blank = prior(ExecutionStatus::Accepted, None);
        let decision = decide(
            IdempotencyPolicy::RequestKey,
            Some("key-1"),
            Some(digest_of("{\"a\":1}")),
            Some(blank.clone()),
        );
        let IdempotencyDecision::Conflict { reason, prior } = decision else {
            panic!("缺摘要的历史执行不得被复用");
        };
        assert_eq!(*prior, blank);
        assert!(reason.contains("输入摘要"), "{reason}");
    }

    #[test]
    fn missing_key_does_not_get_misread_as_replay() {
        // 判定函数对「无键」保守返回 Fresh，拒绝动作由执行器按 requires_key 做出，
        // 两处职责分离便于分别测试。
        for policy in [IdempotencyPolicy::RequestKey, IdempotencyPolicy::NaturalKey] {
            let decision = decide(
                policy,
                None,
                Some(digest_of("{}")),
                Some(prior(ExecutionStatus::Succeeded, Some("{}"))),
            );
            assert_eq!(decision, IdempotencyDecision::Fresh, "{policy:?}");
            let decision = decide(
                policy,
                Some("   "),
                Some(digest_of("{}")),
                Some(prior(ExecutionStatus::Succeeded, Some("{}"))),
            );
            assert_eq!(
                decision,
                IdempotencyDecision::Fresh,
                "{policy:?} 全空白键等同缺键"
            );
        }
    }
}
