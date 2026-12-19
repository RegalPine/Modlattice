//! 审计戳：主体 + 时刻（MLT-IMPL-04 §5 `created_by`/`created_at`、§8 同、§9 `published_*`）。
//!
//! ## 为什么需要一个值对象
//!
//! §5、§8、§9、§10 四张表里「谁在何时做了这件事」始终成对出现，且规则相同：时刻不得早于
//! 其所比较的既有时刻，主体必须是可追溯的正式身份（§8.1「Revision 必须能够追溯到创建主体」）。
//! 把这对字段绑成一个值对象，好处只有两个且都是真实的：
//!
//! 1. 构造入口的参数数量落到 Rust 参数上限之内（`ModelMetadata::record` 若逐字段展开是 9 个）；
//! 2. 「用同一时刻同时填 created/updated」这类成对写入不再可能只写一半。
//!
//! 存储侧不受影响：字段仍以 `created_at`/`created_by` 等独立列持久化（访问器逐个给出），
//! 本类型只是内存中的成对约束，不是第五种资产身份，也不是 IMPL-03 §5 禁止的「无独立语义
//! 包装类型」。

use modlattice_kernel::{ActorId, Timestamp};
use serde::{Deserialize, Serialize};

/// 一次领域动作的「主体 + 时刻」。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AuditStamp {
    actor: ActorId,
    at: Timestamp,
}

impl AuditStamp {
    /// 显式给定主体与时刻（恢复历史状态、测试确定性场景）。
    pub fn new(actor: ActorId, at: Timestamp) -> Self {
        Self { actor, at }
    }

    /// 以当前 UTC 时刻盖戳（新建资产与就地变更的默认入口）。
    pub fn now(actor: ActorId) -> Self {
        Self::new(actor, Timestamp::now_utc())
    }

    /// 动作主体。
    pub fn actor(&self) -> ActorId {
        self.actor
    }

    /// 动作时刻。
    pub fn at(&self) -> Timestamp {
        self.at
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn actor() -> ActorId {
        ActorId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    #[test]
    fn stamp_carries_both_halves_and_round_trips() {
        let at = Timestamp::parse_canonical("2026-12-19T08:00:00.000000Z").unwrap();
        let stamp = AuditStamp::new(actor(), at);
        assert_eq!((stamp.actor(), stamp.at()), (actor(), at));
        let text = serde_json::to_string(&stamp).unwrap();
        let back: AuditStamp = serde_json::from_str(&text).unwrap();
        assert_eq!(back, stamp);
        assert_eq!(stamp.cmp(&back), std::cmp::Ordering::Equal);
    }

    #[test]
    fn now_uses_the_current_utc_moment_and_keeps_the_given_actor() {
        let stamp = AuditStamp::now(actor());
        assert_eq!(stamp.actor(), actor(), "主体不得被盖戳入口改写");
        assert!(stamp.at() <= Timestamp::now_utc());
        // 文本口径沿用 kernel（UTC + Z），本 crate 不引入 time 依赖。
        assert!(stamp.at().to_canonical_text().ends_with('Z'));
        let given = Timestamp::parse_canonical("2026-12-19T08:00:00.000000Z").unwrap();
        assert!(AuditStamp::new(actor(), given).at() < stamp.at());
    }
}
