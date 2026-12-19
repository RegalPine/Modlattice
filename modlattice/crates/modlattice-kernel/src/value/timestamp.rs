//! 统一时间表达 `Timestamp`（MLT-IMPL-03 §5、§9.1、MLT-ADR-017 §Decision 规则 7）。
//!
//! 口径：内部为 `time::OffsetDateTime`，**构造即归一 UTC**——因此「未归一的本地时区状态」
//! 在本类型上不可表达（选 `time` 而非 `chrono` 的确切理由，见 ADR-017 §Decision 8）。
//!
//! 序列化文本固定为 RFC 3339 + `Z` 后缀 + **恰好 6 位小数**（微秒精度，尾零不裁剪）：
//! 精度与后缀任一可变都会改变规范化字节串，进而改变内容摘要与身份。
//!
//! 因此**构造即截断到微秒**：若内部保留亚微秒位，就会出现「canonical 文本相等但值
//! 不相等」——去重集合、幂等键与「写文本再读回」的仓库路径都会静默失效（ADR-017
//! §Decision 规则 7 的必然结论）。丢弃的精度不可恢复，阶段 1 无亚微秒场景。
//!
//! 时间语义角色（创建/更新/业务生效/执行，§9.1）由**拥有者的字段名**承载，不建四个
//! 包装类型——§5 尾句明令「不得为了追求抽象而建立没有独立语义的包装类型」。

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};

use crate::error::{DomainError, DomainResult, ErrorCategory, code};

/// 领域时间：UTC 归一的微秒精度时刻。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Timestamp(OffsetDateTime);

impl Timestamp {
    /// 当前时刻（UTC，截断到微秒）。
    pub fn now_utc() -> Self {
        Self(normalize(&OffsetDateTime::now_utc()))
    }

    /// 从任意带偏移的时刻构造：构造即转换到 UTC 并截断到微秒。
    pub fn from_offset_date_time(value: OffsetDateTime) -> Self {
        Self(normalize(&value))
    }

    /// 由纳秒级 Unix 时间戳构造（跨语言边界的归一入口）。
    ///
    /// 注意：返回值的精度仍为微秒，因此本入口**不保证** `from_unix_nanos(v).unix_nanos() == v`
    /// 对亚微秒部分成立；需要保留纳秒的值不得绕开本类型进领域层。
    pub fn from_unix_nanos(nanos: i128) -> DomainResult<Self> {
        OffsetDateTime::from_unix_timestamp_nanos(nanos)
            .map(|value| Self(normalize(&value)))
            .map_err(|e| {
                DomainError::new(
                    ErrorCategory::Validation,
                    code::INVALID_VALUE,
                    format!("Unix 时间戳超出可表示范围: {e}"),
                )
            })
    }

    /// 严格解析领域文本：必须与 [`Timestamp::to_canonical_text`] 的产出逐字节相同。
    ///
    /// 与 [`Timestamp::parse_rfc3339`] 的区别是本方法**不接受**带偏移写法与别的精度，
    /// 用于校验既有持久化文本是否符合口径（读路径发现不合规文本必须显式失败）。
    /// 判据取「解析后再渲染是否恒等」，因此口径只有一处定义，不会因两套解析规则漂移。
    pub fn parse_canonical(text: &str) -> DomainResult<Self> {
        let parsed = Self::parse_rfc3339(text)?;
        if parsed.to_canonical_text() != text {
            return Err(invalid_text(
                text,
                "canonical 口径要求 Z 后缀与恰好 6 位小数",
            ));
        }
        Ok(parsed)
    }

    /// 宽容解析外部输入：接受任意 RFC 3339 写法（含 `+08:00` 等偏移），归一为 UTC。
    pub fn parse_rfc3339(text: &str) -> DomainResult<Self> {
        OffsetDateTime::parse(text, &Rfc3339)
            .map(|value| Self(normalize(&value)))
            .map_err(|e| invalid_text(text, e))
    }

    /// canonical 口径文本：`YYYY-MM-DDTHH:MM:SS.ffffffZ`。
    pub fn to_canonical_text(&self) -> String {
        // 逐字段手写渲染：口径不依赖格式化描述符，年份超四位时按 `{:04}` 原样扩展。
        let value = self.0;
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
            value.year(),
            u8::from(value.month()),
            value.day(),
            value.hour(),
            value.minute(),
            value.second(),
            value.microsecond()
        )
    }

    /// 纳秒级 Unix 时间戳（本类型的绝对时刻全序键）。
    ///
    /// 低六位十进制位恒为 0（微秒精度），不得用作亚微秒信息载体。
    pub fn unix_nanos(&self) -> i128 {
        self.0.unix_timestamp_nanos()
    }

    /// 底层时刻值，仅供适配层做类型映射。
    pub fn as_offset_date_time(&self) -> &OffsetDateTime {
        &self.0
    }
}

/// 归一：转 UTC + 截断到微秒，使内部表示与 [`Timestamp::to_canonical_text`] 一一对应。
fn normalize(value: &OffsetDateTime) -> OffsetDateTime {
    let utc = value.to_offset(UtcOffset::UTC);
    match utc.replace_nanosecond(utc.microsecond() * 1_000) {
        Ok(truncated) => truncated,
        // microsecond() ∈ [0, 1_000_000)，换算恒合法；兜底仅用于保持全函数。
        Err(_) => utc,
    }
}

fn invalid_text(text: &str, source: impl std::fmt::Debug) -> DomainError {
    DomainError::new(
        ErrorCategory::Validation,
        code::INVALID_VALUE,
        format!("时间文本不符合 RFC 3339 口径: {text:?} ({source:?})"),
    )
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canonical_text())
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Timestamp({self})")
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_canonical_text())
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse_rfc3339(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn construction_normalizes_to_utc() {
        let east = OffsetDateTime::parse("2026-12-19T10:30:00.123456+08:00", &Rfc3339).unwrap();
        assert_ne!(
            east.offset(),
            UtcOffset::UTC,
            "样本本身必须带非 UTC 偏移才有意义"
        );
        let utc = OffsetDateTime::parse("2026-12-19T02:30:00.123456Z", &Rfc3339).unwrap();
        let from_east = Timestamp::from_offset_date_time(east);
        let from_utc = Timestamp::from_offset_date_time(utc);
        assert_eq!(from_east, from_utc, "同一时刻的不同偏移写法必须相等");
        assert_eq!(
            from_east.to_canonical_text(),
            "2026-12-19T02:30:00.123456Z",
            "输出必须归一并带 Z"
        );
    }

    #[test]
    fn canonical_text_always_has_six_fraction_digits() {
        let exact = Timestamp::parse_rfc3339("2026-01-01T00:00:00Z").unwrap();
        assert_eq!(exact.to_canonical_text(), "2026-01-01T00:00:00.000000Z");
        let nano = Timestamp::parse_rfc3339("2026-01-01T00:00:00.5Z").unwrap();
        assert_eq!(nano.to_canonical_text(), "2026-01-01T00:00:00.500000Z");
        assert!(
            Timestamp::parse_canonical("2026-01-01T00:00:00Z").is_err(),
            "严格口径不接受缺小数"
        );
        assert!(Timestamp::parse_canonical("2026-01-01T00:00:00.5Z").is_err());
        assert!(Timestamp::parse_canonical("2026-01-01T00:00:00.000000+08:00").is_err());
    }

    #[test]
    fn round_trip_is_stable_and_ordered() {
        let first = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000001Z").unwrap();
        let second = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000002Z").unwrap();
        assert!(first < second);
        let text = first.to_canonical_text();
        assert_eq!(Timestamp::parse_canonical(&text).unwrap(), first);
        let json = serde_json::to_string(&first).unwrap();
        assert_eq!(json, format!("\"{text}\""));
        assert_eq!(serde_json::from_str::<Timestamp>(&json).unwrap(), first);
    }

    #[test]
    fn sub_microsecond_precision_is_dropped_at_construction() {
        // 内部表示必须与 canonical 文本一一对应，否则「文本相等但值不等」会破坏
        // 去重集合、幂等键与仓库写读回路径。
        let precise = Timestamp::parse_rfc3339("2026-06-30T23:59:59.123456789+02:00").unwrap();
        let truncated = Timestamp::parse_rfc3339("2026-06-30T21:59:59.123456Z").unwrap();
        assert_eq!(precise, truncated);
        assert_eq!(precise.unix_nanos() % 1_000, 0, "亚微秒位必须已归零");
        assert_eq!(precise.to_canonical_text(), truncated.to_canonical_text());

        // 去重集合必须只留一个元素。
        let set: std::collections::HashSet<Timestamp> = [precise, truncated].into_iter().collect();
        assert_eq!(set.len(), 1);

        // 纳秒入口同样走归一，不开后门（1782856799123456789 = 2026-06-30T21:59:59.123456789Z）。
        let via_nanos = Timestamp::from_unix_nanos(1_782_856_799_123_456_789).unwrap();
        assert_eq!(via_nanos, precise);
    }

    #[test]
    fn out_of_range_is_rejected_not_wrapped() {
        let error = Timestamp::from_unix_nanos(i128::from(i64::MAX) * 1_000_000_000)
            .expect_err("超出可表示范围必须报错");
        assert_eq!(error.code, code::INVALID_VALUE);
        assert_eq!(error.category, ErrorCategory::Validation);
    }
}
