//! 修订序号基础类型 `RevisionNumber`（MLT-IMPL-03 §5、MLT-IMPL-04 §8）。
//!
//! 独立语义：它是**同一实体内单调递增的序号**，与「修订身份」（`RevisionId`）和
//! 「正式发布版本」（`VersionId` / 版本标签）是三件事，不得合并为一个字段（IMPL-04 §8）。
//! 本类型提供序关系与自增语义，因此不是无独立语义的包装。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult, ErrorCategory, code};

/// 修订序号：从 1 开始、单调递增、永不复用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RevisionNumber(u64);

impl RevisionNumber {
    /// 首个修订的序号。
    pub const INITIAL: u64 = 1;

    /// 构造首个修订序号。
    pub fn initial() -> Self {
        Self(Self::INITIAL)
    }

    /// 由已持久化的序号重建（读路径）。
    ///
    /// 拒绝 0：0 不是合法修订序号，出现即说明存在「零值初始化」缺陷。
    pub fn new(value: u64) -> DomainResult<Self> {
        if value == 0 {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                code::INVALID_VALUE,
                "修订序号从 1 开始，0 不是合法值",
            ));
        }
        Ok(Self(value))
    }

    /// 取回数值。
    pub fn get(&self) -> u64 {
        self.0
    }

    /// 是否为首个修订。
    pub fn is_initial(&self) -> bool {
        self.0 == Self::INITIAL
    }

    /// 下一个序号；溢出显式失败，不回绕。
    pub fn next(&self) -> DomainResult<Self> {
        self.0.checked_add(1).map(Self).ok_or_else(|| {
            DomainError::new(
                ErrorCategory::Validation,
                code::BUSINESS_RULE_VIOLATION,
                "修订序号已达 u64 上限，不得回绕复用既有序号",
            )
        })
    }
}

impl fmt::Display for RevisionNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn ordering_and_monotonic_progress() {
        let first = RevisionNumber::initial();
        assert!(first.is_initial());
        let second = first.next().unwrap();
        assert_eq!(second.get(), 2);
        assert!(first < second);
        assert_eq!(second.next().unwrap().get(), 3);
    }

    #[test]
    fn zero_and_overflow_are_rejected() {
        assert_eq!(
            RevisionNumber::new(0).expect_err("0 非法").code,
            code::INVALID_VALUE
        );
        let max = RevisionNumber::new(u64::MAX).unwrap();
        assert_eq!(
            max.next().expect_err("溢出必须报错").code,
            code::BUSINESS_RULE_VIOLATION
        );
    }

    #[test]
    fn serializes_as_bare_number() {
        let value = RevisionNumber::new(7).unwrap();
        assert_eq!(serde_json::to_string(&value).unwrap(), "7");
        assert_eq!(serde_json::from_str::<RevisionNumber>("7").unwrap(), value);
        assert_eq!(value.to_string(), "r7");
    }
}
