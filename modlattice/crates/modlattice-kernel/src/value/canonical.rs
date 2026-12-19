//! 规范化序列化 canonical **v1**（MLT-ADR-017 §Decision 规则 1–4、MLT-IMPL-03 §5/§9.2）。
//!
//! 本模块是全系统唯一的内容口径来源：Revision 摘要、Baseline 成员摘要、内容寻址身份、
//! 幂等判定与 Evidence 摘要都必须复用 [`serialize`]，不得各建一套（ADR-017 §Consequences）。
//!
//! 口径显式化，不依赖任何库的未声明行为：
//!
//! 1. **结构**：对象键按 UTF-8 字节序升序；数组保持原序（数组有序是领域语义）；标量原样。
//! 2. **数值**：整数按十进制原样，无前导零无 `+`；浮点仅接受有限值，输出 Rust 最短往返
//!    表示（`{:?}` 语义），`-0.0` 归一为 `0.0`；`NaN`/`Infinity` 直接拒绝
//!    （`Validation / INVALID_VALUE`）；`Decimal` 以字符串承载，按字符串处理，不做数值
//!    等价归一——因此 `1.50` 与 `1.5` 摘要不同。
//! 3. **Unicode**：键与字符串值先做 NFC 归一，再参与排序与摘要；输出转义沿用
//!    `serde_json` 的最小转义集（非 ASCII 原样 UTF-8 输出）。归一后键集合出现重复
//!    （如 `\u{e9}` 与 `e\u{301}` 同现）视为无效输入拒绝，否则会产生不可逆的歧义字节串。
//! 4. **空值**：`null` 保留，空对象/空数组/空字符串原样保留，不剔除、不折叠。
//!
//! **明确后果**（写入 ADR-017 规则 2 末条）：同一逻辑值的不同数值表示会产生不同摘要，
//! 因此整数语义不得用浮点表达，该约束由 F4 的类型系统保证。

use serde_json::{Map, Value};

use crate::error::{DomainError, DomainResult, ErrorCategory, code};
use crate::value::ContentDigest;

/// canonical 口径版本号，参与内容寻址身份的域分隔（ADR-017 §Decision 6）。
pub const CANONICAL_VERSION: u32 = 1;

/// 递归深度上限，与 `serde_json` 解析器的默认递归限制同阶。
///
/// 存在理由：规范化输出要进摘要与身份，超深嵌套导致的栈溢出是不可恢复故障，
/// 必须在领域层转为可返回的错误。
const MAX_DEPTH: usize = 128;

/// 把任意 JSON 值序列化为 canonical v1 文本。
///
/// 返回串即为摘要输入：`ContentDigest::of_canonical(&serialize(v)?)`。
pub fn serialize(value: &Value) -> DomainResult<String> {
    let mut out = String::new();
    write_value(&mut out, value, 0)?;
    Ok(out)
}

/// 便捷组合：规范化后立即求内容摘要。
pub fn digest(value: &Value) -> DomainResult<ContentDigest> {
    Ok(ContentDigest::of_canonical(&serialize(value)?))
}

fn write_value(out: &mut String, value: &Value, depth: usize) -> DomainResult<()> {
    if depth > MAX_DEPTH {
        return Err(DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            format!("值嵌套深度超过 canonical v1 上限 {MAX_DEPTH}"),
        )
        .with_path(format!("$[{depth}]")));
    }
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(number) => out.push_str(&number_text(number)?),
        Value::String(text) => out.push_str(&string_text(text)?),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, item, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(map) => write_object(out, map, depth)?,
    }
    Ok(())
}

fn write_object(out: &mut String, map: &Map<String, Value>, depth: usize) -> DomainResult<()> {
    // 先归一键再排序：NFC 归一可能改变字节序，排序必须在归一之后进行（规则 3 + 规则 1）。
    let mut entries: Vec<(String, &Value)> = map
        .iter()
        .map(|(key, value)| (normalize(key), value))
        .collect();
    // 按 UTF-8 字节序升序，等价于 Rust `str` 的 `Ord`，此处显式写字节比较以匹配 ADR 措辞。
    entries.sort_unstable_by(|(left, _), (right, _)| left.as_bytes().cmp(right.as_bytes()));
    // 派生自规则 3 的必要结论：归一后同名意味着两个键要写入同一字节序列，摘要将不可逆。
    if let Some(pair) = entries.windows(2).find(|pair| pair[0].0 == pair[1].0) {
        return Err(DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            format!(
                "对象键在 NFC 归一后重复为 {:?}，无法产出无歧义的规范化字节串",
                pair[0].0
            ),
        )
        .with_path(pair[0].0.clone()));
    }

    out.push('{');
    for (index, (key, value)) in entries.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&string_text(key)?);
        out.push(':');
        write_value(out, value, depth + 1)?;
    }
    out.push('}');
    Ok(())
}

fn number_text(number: &serde_json::Number) -> DomainResult<String> {
    if let Some(value) = number.as_i64() {
        return Ok(value.to_string());
    }
    if let Some(value) = number.as_u64() {
        return Ok(value.to_string());
    }
    let value = number.as_f64().ok_or_else(|| {
        DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            "数值无法表示为 f64，不进入 canonical 层",
        )
    })?;
    if !value.is_finite() {
        return Err(DomainError::new(
            ErrorCategory::Validation,
            code::INVALID_VALUE,
            "NaN/Infinity 不得参与规范化序列化与摘要（ADR-017 规则 2）",
        ));
    }
    if value == 0.0 {
        // 覆盖 -0.0：符号位对语义无影响，必须归一，否则同一逻辑值得到不同身份。
        return Ok("0.0".to_string());
    }
    Ok(format!("{value:?}"))
}

/// NFC 归一后按 `serde_json` 最小转义集输出字符串字面量（含首尾双引号）。
fn string_text(text: &str) -> DomainResult<String> {
    let normalized = normalize(text);
    // 复用 serde_json 的字符串编码器：转义口径由此与「同一 JSON 值的非规范化写法」一致，
    // 且不会因自实现转义表遗漏而产生「同输入不同输出」的隐性缺陷（ADR-017 §Risks）。
    serde_json::to_string(&normalized).map_err(|e| {
        DomainError::new(
            ErrorCategory::Internal,
            code::INTERNAL_ERROR,
            format!("字符串规范化输出失败: {e}"),
        )
    })
}

/// 规则 3：键与字符串值在参与排序与摘要前做 NFC 归一。
fn normalize(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;

    if text.is_ascii() {
        // ASCII 恒等于其 NFC 形式，短路以避免逐字符开销。
        return text.to_string();
    }
    text.nfc().collect()
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use serde_json::json;

    fn canonical(value: Value) -> String {
        serialize(&value).unwrap()
    }

    #[test]
    fn object_keys_are_byte_sorted_and_arrays_keep_order() {
        let value = json!({"b": 1, "a": {"z": 1, "y": [3, 1, 2]}, "C": true});
        assert_eq!(
            canonical(value),
            r#"{"C":true,"a":{"y":[3,1,2],"z":1},"b":1}"#,
            "键按 UTF-8 字节序（大写先于小写），数组保持原序"
        );
    }

    #[test]
    fn key_insertion_order_does_not_change_output() {
        let first = json!({"one": 1, "two": 2, "three": {"a": 1, "b": 2}});
        let mut shuffled = Map::new();
        shuffled.insert("three".into(), json!({"b": 2, "a": 1}));
        shuffled.insert("two".into(), json!(2));
        shuffled.insert("one".into(), json!(1));
        assert_eq!(canonical(first), canonical(Value::Object(shuffled)));
    }

    #[test]
    fn numbers_follow_v1_rules() {
        assert_eq!(canonical(json!(42)), "42");
        assert_eq!(canonical(json!(-7)), "-7");
        assert_eq!(canonical(json!(1.0)), "1.0", "整数语义的浮点仍输出浮点形式");
        assert_eq!(canonical(json!(-0.0)), "0.0", "-0.0 必须归一");
        assert_eq!(canonical(json!(0.1)), "0.1");
        assert_eq!(
            canonical(json!("1.50")),
            r#""1.50""#,
            "Decimal 以字符串承载，保留精确标度"
        );
    }

    #[test]
    fn non_finite_numbers_cannot_reach_canonical_layer() {
        // serde_json 在构造期就排除非有限值：`Number::from_f64` 返回 None、`json!` 降级为
        // null、解析器拒绝 `NaN` 文本，因此本模块的有限性守卫是纵深防御而非主防线。
        assert!(serde_json::Number::from_f64(f64::NAN).is_none());
        assert!(serde_json::Number::from_f64(f64::INFINITY).is_none());
        assert_eq!(json!(f64::NAN), Value::Null);
        assert!(serde_json::from_str::<Value>("{\"a\": NaN}").is_err());
        assert!(serialize(&json!({"a": Value::Null})).is_ok());
    }

    #[test]
    fn nfc_colliding_keys_are_rejected() {
        // 组合形式与分解形式同现 → 归一后同名 → 若放行会产出 `{"é":1,"é":2}` 这类歧义串。
        let mut map = Map::new();
        map.insert("\u{e9}".into(), json!(1));
        map.insert("e\u{301}".into(), json!(2));
        let error = serialize(&Value::Object(map)).expect_err("归一后重名键必须被拒");
        assert_eq!(error.code, code::INVALID_VALUE);
    }

    #[test]
    fn null_and_empty_containers_are_preserved() {
        assert_eq!(
            canonical(json!({"a": null, "b": {}, "c": [], "d": ""})),
            r#"{"a":null,"b":{},"c":[],"d":""}"#
        );
        assert_ne!(
            canonical(json!({"a": null})),
            canonical(json!({})),
            "显式置空与字段缺失必须可区分"
        );
    }

    #[test]
    fn unicode_is_nfc_normalized_but_non_ascii_is_raw() {
        // "é" 的 NFC 组合形式与 NFD 分解形式必须产出同一字节串。
        let composed = json!({"key": "\u{e9}"});
        let decomposed = json!({"key": "e\u{301}"});
        assert_eq!(canonical(composed.clone()), canonical(decomposed.clone()));
        assert_eq!(
            canonical(composed),
            r#"{"key":"é"}"#,
            "非 ASCII 原样输出不转义"
        );
    }

    #[test]
    fn escaping_matches_serde_json_minimal_set() {
        let value = json!({"quote\"": "back\\slash", "ctrl\u{1}": "tab\tnew\nline"});
        let text = canonical(value);
        assert!(text.contains(r#""quote\"""#), "键内引号必须转义: {text}");
        assert!(text.contains(r#"back\\slash"#), "反斜杠必须转义: {text}");
        assert!(
            text.contains(r#"ctrl\u0001"#),
            "控制字符走 \u{5c}u00XX 小写十六进制: {text}"
        );
        assert!(
            text.contains(r#"tab\tnew\nline"#),
            "制表符与换行按 serde_json 口径转义: {text}"
        );
    }

    #[test]
    fn depth_beyond_limit_is_reported_as_invalid_value() {
        let mut value = json!(1);
        for _ in 0..(MAX_DEPTH + 2) {
            value = json!([value]);
        }
        let error = serialize(&value).expect_err("超深嵌套必须报错而不是栈溢出");
        assert_eq!(error.code, code::INVALID_VALUE);
    }
}
