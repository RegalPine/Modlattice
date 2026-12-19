//! 文本规则在 model 与 schema 两侧不漂移（MLT-IMPL-05 §4/§5.2 + MLT-ADR-018）。
//!
//! ## 为什么要单独一个跨 crate 文件
//!
//! `modlattice-schema::text` 是**第二份**文本规则实现——`modlattice-model::naming`
//! 是 `pub(crate)` 的 crate 内部纪律，kernel 按 MLT-IMPL-03 §4 只承载身份与值对象、
//! 不承载文本规则。两份实现是本轮的已知债务：**「把文本规则上移到 kernel」已登记为
//! 阶段 2 收口项**（见 F4 证据文档的已知缺口与 RISK-LEDGER 承接行）。
//!
//! 债务可以接受，静默漂移不能接受——同一份文本在一侧被接受、另一侧被拒绝，会让
//! 「模型名」与「Schema 名」在契约文本、列值与摘要输入上给出两套结论。因此本文件
//! 用**同一份语料**打两侧的公开构造入口，逐条比对判定结果与错误配对。
//!
//! ## 比对口径
//!
//! 只比 `(category, code)` 与接受/拒绝结论，不比错误消息与 `subject`——两侧的
//! `subject` 刻意不同（`SchemaName` vs `ModelName`），那是可诊断性的要求而非漂移。

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{audit_stamp, model_id, schema_id};
use modlattice_kernel::DomainError;
use modlattice_kernel::error::{ErrorCategory, code};
use modlattice_model::{ModelMetadata, ModelName, ModelTypeKey};
use modlattice_schema::{SchemaMetadata, SchemaName, TypeKey};

/// 把结果归一成可跨 crate 比较的形状：`(是否接受, 类别, 稳定码)`。
fn outcome<T>(result: Result<T, DomainError>) -> (bool, Option<(&'static str, &'static str)>) {
    match result {
        Ok(_) => (true, None),
        Err(error) => (false, Some((error.category.as_str(), error.code))),
    }
}

#[test]
fn display_text_rules_agree_on_every_probe() {
    // 合法语料：中文、空格、全角标点、emoji 都应被接受（长度按字符计）。
    let accepted = [
        "订单模型",
        "a",
        "带 空格 的名称",
        "混合 Mixed 123",
        "全角：冒号",
        "任务🎯",
        &"汉".repeat(200),
    ];
    for text in accepted {
        let schema = outcome(SchemaName::new(text).map(|_| ()));
        let model = outcome(ModelName::new(text).map(|_| ()));
        assert_eq!(schema, model, "合法语料 `{text}` 两侧结论不一致");
        assert!(schema.0, "`{text}` 本应被接受");
    }

    // 非法语料：空、首尾空白、任一控制字符、超长。
    let rejected = [
        "",
        "  左侧空格",
        "右侧空格 ",
        "含\n换行",
        "含\t制表",
        "含\0nul",
        "含\r回车",
        &"汉".repeat(201),
    ];
    for text in rejected {
        let schema = outcome(SchemaName::new(text).map(|_| ()));
        let model = outcome(ModelName::new(text).map(|_| ()));
        assert!(!schema.0, "`{}` 本应被拒绝", text.escape_debug());
        assert_eq!(
            schema,
            model,
            "非法语料 `{}` 两侧结论不一致",
            text.escape_debug()
        );
        // 且都归到同一配对：Validation / INVALID_ARGUMENT。
        assert_eq!(
            schema.1,
            Some((ErrorCategory::Validation.as_str(), code::INVALID_ARGUMENT))
        );
    }
    // 长度上限本身也要一致，否则「模型名能存、Schema 名存不下」。
    assert_eq!(SchemaName::MAX_CHARS, ModelName::MAX_CHARS);
}

#[test]
fn dotted_key_rules_agree_on_every_probe() {
    let accepted = [
        "a",
        "a.b.c",
        "taskflow.task",
        "a.b_c1",
        "a1.b2",
        "ext.warehouse.inbound",
    ];
    for key in accepted {
        let schema = outcome(TypeKey::new(key).map(|_| ()));
        let model = outcome(ModelTypeKey::new(key).map(|_| ()));
        assert_eq!(schema, model, "合法键 `{key}` 两侧结论不一致");
        assert!(schema.0, "`{key}` 本应被接受");
    }

    // 数字开头分段必须被拒（ADR-018 口径 8：两侧共用同一纪律）。
    let rejected = [
        "",
        "A.b",
        "a.B",
        "a..b",
        ".a",
        "a.",
        "a b",
        "汉.键",
        "1a.b",
        "a.b.c.d.e.f",
        &"a".repeat(129),
    ];
    for key in rejected {
        let schema = outcome(TypeKey::new(key).map(|_| ()));
        let model = outcome(ModelTypeKey::new(key).map(|_| ()));
        assert!(!schema.0, "`{key}` 本应被拒绝");
        assert_eq!(schema, model, "非法键 `{key}` 两侧结论不一致");
        assert_eq!(
            schema.1,
            Some((ErrorCategory::Validation.as_str(), code::INVALID_ARGUMENT))
        );
    }
    // 段数与总长上限也要一致（1~5 段、≤128）。
    assert_eq!(
        outcome(TypeKey::new("a.b.c.d.e").map(|_| ())),
        outcome(ModelTypeKey::new("a.b.c.d.e").map(|_| ()))
    );
}

#[test]
fn long_text_rules_agree_except_for_the_documented_trim() {
    // 多行文本：`汉`*2000 合法、2001 非法；允许 \n 与 \t，拒绝其它控制字符。
    let accepted = ["第一行\n第二行", "带\t制表", &"汉".repeat(2_000)];
    for text in accepted {
        let schema = outcome(SchemaMetadata::draft("名称", text, "1.0.0").map(|_| ()));
        let model = outcome(model_description(text).map(|_| ()));
        assert_eq!(
            schema,
            model,
            "合法长文本 `{}` 两侧结论不一致",
            text.escape_debug()
        );
        assert!(schema.0, "长文本 `{}` 本应被接受", text.escape_debug());
    }

    let rejected = ["含\0nul", "含\r回车", &"汉".repeat(2_001)];
    for text in rejected {
        let schema = outcome(SchemaMetadata::draft("名称", text, "1.0.0").map(|_| ()));
        let model = outcome(model_description(text).map(|_| ()));
        assert!(!schema.0, "长文本 `{}` 本应被拒绝", text.escape_debug());
        assert_eq!(
            schema,
            model,
            "非法长文本 `{}` 两侧结论不一致",
            text.escape_debug()
        );
    }

    // 已知差异（**不是**漂移，但必须留痕）：model 侧 builder 先 `trim()` 并把空白
    // 视为「未填写」，schema 侧则把首尾空白判为非法。两侧都拒绝「纯空白」，
    // 但语义不同——一个是清空，一个是报错。上移到 kernel 时必须收敛成一个口径。
    assert!(SchemaMetadata::draft("名称", "  ", "1.0.0").is_err());
    assert!(model_description("  ").is_ok());
}

/// 走 model 侧公开面触发 `validate_multiline_text`：builder 收 description 后 `build()`。
fn model_description(text: &str) -> Result<(), DomainError> {
    ModelMetadata::builder(
        model_id(7),
        ModelName::new("漂移对照模型").unwrap(),
        ModelTypeKey::new("drift.compare").unwrap(),
        schema_id(7),
    )
    .description(Some(text))
    .created(audit_stamp())
    .build()
    .map(|_| ())
}
