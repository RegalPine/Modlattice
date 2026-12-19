//! IMPL-03 §12 第 6 项：时间表达的一致性（§9.1 UTC 内部标准 + 不依赖本地时区）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use std::collections::HashSet;

#[test]
fn same_instant_written_differently_is_one_value() {
    let spellings = [
        "2026-12-19T02:30:00.000000Z",
        "2026-12-19T02:30:00Z",
        "2026-12-19T10:30:00.000000+08:00",
        "2026-12-18T21:00:00.000000-05:30",
        "2026-12-19T02:30:00.000000+00:00",
    ];
    let parsed: Vec<Timestamp> = spellings
        .iter()
        .map(|text| Timestamp::parse_rfc3339(text).unwrap())
        .collect();
    for other in &parsed[1..] {
        assert_eq!(&parsed[0], other, "{other} 应与首个样本相等");
    }
    let unique: HashSet<Timestamp> = parsed.into_iter().collect();
    assert_eq!(unique.len(), 1, "同一时刻不得因写法不同产生多个值");
    // 渲染文本集合必须收敛为单元素，否则摘要与身份会随写法漂移。
    let texts: HashSet<String> = spellings
        .iter()
        .map(|text| Timestamp::parse_rfc3339(text).unwrap().to_canonical_text())
        .collect();
    assert_eq!(
        texts.into_iter().collect::<Vec<_>>(),
        vec!["2026-12-19T02:30:00.000000Z".to_string()],
        "canonical 文本必须唯一"
    );
}

#[test]
fn canonical_text_is_the_only_storage_and_digest_form() {
    let value = Timestamp::parse_rfc3339("2026-06-30T23:59:59.123456789+02:00").unwrap();
    let text = value.to_canonical_text();
    assert_eq!(
        text, "2026-06-30T21:59:59.123456Z",
        "纳秒截断到微秒 + 归一 UTC"
    );
    assert_eq!(Timestamp::parse_canonical(&text).unwrap(), value);

    // 严格口径只有一种：带偏移、缺小数、精度超微秒都拒绝。
    for bad in [
        "2026-06-30T21:59:59.123456+00:00",
        "2026-06-30T21:59:59.12345Z",
        "2026-06-30T21:59:59.1234567Z",
        "2026-06-30T21:59:59Z",
        "2026-06-30 21:59:59.123456Z",
        "",
    ] {
        let outcome = Timestamp::parse_canonical(bad);
        assert!(outcome.is_err(), "{bad:?} 不符合 canonical 口径");
        assert_eq!(outcome.unwrap_err().code, code::INVALID_VALUE);
    }
}

#[test]
fn ordering_is_absolute_and_independent_of_offset_spelling() {
    // 两个样本的本地字段序与绝对时刻序相反：文本上 “02:00” 早于 “09:00”，
    // 但 +08:00 那个实际更早—若内部存了未归一的本地时间，比较就会错。
    let earlier = Timestamp::parse_rfc3339("2026-01-01T09:00:00.000000+08:00").unwrap();
    let later = Timestamp::parse_rfc3339("2026-01-01T02:00:00.000000Z").unwrap();
    assert_eq!(earlier.to_canonical_text(), "2026-01-01T01:00:00.000000Z");
    assert!(earlier < later, "比较必须按绝对时刻而不是写法");
    assert!(later > earlier);
    assert_eq!(later.max(earlier), later);

    let mut values = [later, earlier];
    values.sort_unstable();
    assert_eq!(values[0], earlier);

    // 全序键与文本序必须一致：unix_nanos 的单调性就是排序依据。
    assert!(earlier.unix_nanos() < later.unix_nanos());
}

#[test]
fn sub_microsecond_input_cannot_produce_two_distinct_values() {
    // 截断是有意的口径决策（ADR-017 规则 7）：否则同一内容的摘要与值会两套口径。
    let fine = Timestamp::parse_rfc3339("2026-03-01T00:00:00.000000001Z").unwrap();
    let coarse = Timestamp::parse_rfc3339("2026-03-01T00:00:00.000000Z").unwrap();
    assert_eq!(fine, coarse);
    assert_eq!(fine.to_canonical_text(), coarse.to_canonical_text());
    let unique: HashSet<Timestamp> = [fine, coarse].into_iter().collect();
    assert_eq!(unique.len(), 1, "文本相等而值不等会使去重与幂等静默失效");
}

#[test]
fn unix_nanosecond_bridge_round_trips_within_the_microsecond_rule() {
    let value = Timestamp::parse_rfc3339("2026-12-19T02:30:00.123456Z").unwrap();
    let nanos = value.unix_nanos();
    assert_eq!(Timestamp::from_unix_nanos(nanos).unwrap(), value);
    assert_eq!(nanos % 1_000, 0, "导出的纳秒值不得携带业已丢弃的亚微秒位");
    assert_eq!(
        Timestamp::from_unix_nanos(nanos + 1).unwrap(),
        value,
        "canonical 口径为微秒，1 纳秒差异不产生新值"
    );

    let outcome = Timestamp::from_unix_nanos(i128::MAX);
    assert!(outcome.is_err(), "超范围必须报错而不是回绕");
    assert_eq!(outcome.unwrap_err().code, code::INVALID_VALUE);
}

#[test]
fn clock_readings_are_monotonic_enough_for_audit() {
    // §9.1 要求区分创建/更新/执行时间：同一轮内三次读取必须可排序（v7 + 微秒精度）。
    let created = Timestamp::now_utc();
    let updated = Timestamp::now_utc();
    let executed = Timestamp::now_utc();
    assert!(created <= updated && updated <= executed);
    // 语义角色由字段名承载，不建四个包装类型（§5 尾句）。
    assert_eq!(
        created.to_canonical_text().len(),
        "2026-12-19T02:30:00.000000Z".len()
    );
}

#[test]
fn timestamps_feed_canonical_digest_stably() {
    let stamp = Timestamp::parse_rfc3339("2026-12-19T02:30:00.000000+08:00").unwrap();
    let value = serde_json::json!({"createdAt": stamp, "name": "task"});
    let text = canonical::serialize(&value).unwrap();
    assert!(
        text.contains("\"2026-12-18T18:30:00.000000Z\""),
        "时间进入摘要时必须已是归一文本: {text}"
    );
    let other = serde_json::json!({
        "createdAt": Timestamp::parse_rfc3339("2026-12-18T18:30:00.000000Z").unwrap(),
        "name": "task"
    });
    assert_eq!(
        canonical::digest(&value).unwrap(),
        canonical::digest(&other).unwrap(),
        "同一时刻的不同写法必须得到同一摘要"
    );
}
