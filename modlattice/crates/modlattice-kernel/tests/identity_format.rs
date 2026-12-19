//! IMPL-03 §12 第 2 项：ID 格式验证（§4.2「外部输入必须经过格式验证」）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;

/// 所有必须被拒绝的外部输入写法，含拒绝理由。
fn rejected_inputs() -> Vec<(&'static str, &'static str)> {
    vec![
        ("", "空串"),
        ("model-1", "名称不是身份（§4.1 不依赖显示名称）"),
        (
            "models/8f14e45f-ceea-467f-a9d4-4e4b4f4e4b4f",
            "路径不是身份",
        ),
        (
            "0F8FAD5B-D9CB-469F-A165-70867728950E",
            "大写形式破坏序列化稳定性",
        ),
        (
            "0f8fad5bd9cb469fa16570867728950e",
            "缺连字符形式与领域口径不同",
        ),
        (
            "{0f8fad5b-d9cb-469f-a165-70867728950e}",
            "花括号形式被底层解析器接受但领域层拒绝",
        ),
        (
            "urn:uuid:0f8fad5b-d9cb-469f-a165-70867728950e",
            "URN 形式同理必须拒绝",
        ),
        ("0f8fad5b-d9cb-469f-a165-70867728950g", "非十六进制字符"),
        ("0f8fad5b-d9cb-469f-a165-70867728950", "长度不足"),
        ("0f8fad5b-d9cb-469f-a165-70867728950ee", "长度超出"),
        ("0f8fad5b d9cb 469f a165 70867728950e", "分隔符错误"),
    ]
}

#[test]
fn entity_id_rejects_every_non_canonical_spelling() {
    for (input, reason) in rejected_inputs() {
        let outcome = EntityId::parse(input);
        assert!(outcome.is_err(), "{input:?} 应被拒绝：{reason}");
        let error = outcome.unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation, "{input:?}");
        assert_eq!(error.code, code::INVALID_ARGUMENT, "{input:?}");
        assert!(
            error.message.contains("EntityId"),
            "错误消息必须点明类型：{error}"
        );
    }
}

#[test]
fn try_from_is_the_same_gate_as_parse() {
    let good = "0f8fad5b-d9cb-469f-a165-70867728950e";
    assert_eq!(
        ModelId::try_from(good).unwrap(),
        ModelId::parse(good).unwrap(),
        "`TryFrom<&str>` 与 `parse` 必须是同一条校验，不得有松紧差异"
    );
    assert_eq!(
        EntityId::try_from(good).unwrap(),
        EntityId::parse(good).unwrap()
    );
    assert!(EntityId::try_from(good.to_string()).is_ok());
    for (input, _) in rejected_inputs() {
        assert!(ModelId::try_from(input).is_err(), "{input:?} 不得通过");
        assert!(EntityId::try_from(input).is_err(), "{input:?} 不得通过");
    }
}

#[test]
fn every_newtype_applies_the_same_validation() {
    // 逐类型走一遍负例，确保没有哪个 newtype 漏掉校验而接受垃圾输入。
    let bad = "NOT-AN-ID";
    macro_rules! check {
        ($($kind:ty),*) => {$({
            let error = <$kind>::parse(bad)
                .expect_err(&format!("{} 不应接受垃圾输入", stringify!($kind)));
            assert_eq!(error.code, code::INVALID_ARGUMENT, stringify!($kind));
            assert!(
                error.message.contains("EntityId"),
                "{} 的错误消息必须可定位：{error}",
                stringify!($kind)
            );
        })*};
    }
    check!(
        ModelId,
        SchemaId,
        ProjectId,
        WorkspaceId,
        ActorId,
        ExecutionId,
        RevisionId,
        VersionId,
        BaselineId,
        EventId
    );
}

#[test]
fn accepted_text_is_canonical_and_stable() {
    let generated = ModelId::generate();
    let text = generated.to_text();
    assert_eq!(text.len(), 36);
    assert_eq!(text, text.to_lowercase());
    assert_eq!(text.matches('-').count(), 4);
    assert_eq!(ModelId::parse(&text).unwrap(), generated, "输出必须可回读");
    assert_eq!(generated.to_string(), text, "Display 与序列化口径必须一致");
}

#[test]
fn error_message_does_not_leak_sensitive_detail() {
    // 只回显长度，不回显可能被当作有效标识的完整原值片段以外的信息。
    let input = "0f8fad5b-d9cb-469f-a165-70867728950Z";
    let error = EntityId::parse(input).unwrap_err();
    assert!(error.message.contains("小写连字符 UUID"));
    assert!(
        !error.message.contains(input),
        "不得把原值完整写回消息：{error}"
    );
}
