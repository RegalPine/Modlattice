//! IMPL-03 §12 第 7 项：ContentDigest 的确定性（含 ADR-017 canonical v1 属性测试）。
//!
//! ADR-017 §Consequences 要求以**属性测试 + 固定语料金标**双重兜底。Kernel 依赖白名单
//! 不含 property-testing 框架（`serde/serde_json/uuid/thiserror/sha2/time/
//! unicode-normalization`），因此这里用手写确定性 PRNG 生成语料——种子固定，失败可复现。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::*;
use serde_json::{Map, Value, json};

/// xorshift64* 确定性随机源：不引第三方，跨平台逐位一致。
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    fn flag(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }
}

/// 语料键池：混合大小写、下划线、非 ASCII、数字开头，充分触发字节序排序。
const KEY_POOL: [&str; 12] = [
    "a",
    "Z",
    "b_c",
    "0zero",
    "Ωmega",
    "élan",
    "ключ",
    "日本語",
    "z",
    "A",
    "_under",
    "tilde~",
];

fn random_value(rng: &mut Rng, depth: usize) -> Value {
    let pick = if depth >= 4 {
        rng.below(5)
    } else {
        rng.below(7)
    };
    match pick {
        0 => Value::Null,
        1 => json!(rng.flag()),
        2 => json!(rng.below(1_000_000) as i64 - 500_000),
        3 => json!((rng.below(10_000) as f64) / 100.0),
        4 => {
            let text: String = (0..rng.below(6) + 1)
                .map(|_| KEY_POOL[rng.below(KEY_POOL.len() as u64) as usize])
                .collect();
            json!(text)
        }
        5 => {
            let len = rng.below(4);
            Value::Array((0..len).map(|_| random_value(rng, depth + 1)).collect())
        }
        _ => {
            let len = rng.below(6);
            let mut map = Map::new();
            for _ in 0..len {
                let key = KEY_POOL[rng.below(KEY_POOL.len() as u64) as usize];
                map.insert(key.to_string(), random_value(rng, depth + 1));
            }
            Value::Object(map)
        }
    }
}

/// 把对象键的插入顺序按确定性方式打乱（数组原序不动，那是领域语义）。
fn reshuffle(value: &Value, shift: usize) -> Value {
    match value {
        Value::Object(map) => {
            let entries: Vec<(&String, &Value)> = map.iter().collect();
            let mut rotated = Map::new();
            for offset in 0..entries.len() {
                let (key, nested) = entries[(offset + shift) % entries.len().max(1)];
                rotated.insert(key.clone(), reshuffle(nested, shift + 1));
            }
            Value::Object(rotated)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| reshuffle(item, shift + 1))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[test]
fn property_key_order_never_changes_digest_or_identity() {
    // 复用 POC-01 `identity_independent_of_element_insertion_order` 的思路。
    let mut rng = Rng(0x5EED_2026_1219_0001);
    for round in 0..300 {
        let value = random_value(&mut rng, 0);
        let canonical = canonical::serialize(&value).unwrap();
        let digest = ContentDigest::of_canonical(&canonical);

        let mut shuffler = Rng(0xC0FF_EE00_0000_0000 + round);
        for shift in 1..4 {
            let shuffled = reshuffle(&value, (shift + shuffler.below(3)) as usize);
            let other_text = canonical::serialize(&shuffled).unwrap();
            assert_eq!(
                other_text, canonical,
                "第 {round} 轮 shift={shift} 键序影响了输出: {other_text} vs {canonical}"
            );
            let model = ModelId::from_content("modlattice:model", canonical.as_bytes());
            let other_model = ModelId::from_content("modlattice:model", other_text.as_bytes());
            assert_eq!(model, other_model, "键序不得改变内容寻址身份");
            assert_eq!(ContentDigest::of_canonical(&other_text), digest);
        }
    }
}

#[test]
fn property_digest_matches_canonical_bytes_and_is_stable() {
    let mut rng = Rng(0x1234_5678_9ABC_DEF0);
    for _ in 0..200 {
        let value = random_value(&mut rng, 0);
        let text = canonical::serialize(&value).unwrap();
        // 两条入口必须等价：canonical::digest 与手工 serialize + of_canonical。
        assert_eq!(
            canonical::digest(&value).unwrap(),
            ContentDigest::of_canonical(&text)
        );
        // 重复调用逐字节相同（无随机/时间参与）。
        assert_eq!(canonical::serialize(&value).unwrap(), text);
        // 摘要文本口径固定：64 位小写十六进制。
        let hex = ContentDigest::of_canonical(&text).to_hex();
        assert_eq!(hex.len(), 64);
        assert_eq!(hex, hex.to_lowercase());
        assert!(ContentDigest::from_hex(&hex).is_ok());
    }
}

#[test]
fn golden_corpus_locks_the_v1_wording() {
    // 每条金标的 canonical 串按 ADR-017 规则人工推导，摘要由独立实现（Python hashlib）算出。
    let cases: [(&str, &str, &str); 4] = [
        (
            "混合键序 + -0.0 归一 + 数组保序 + null 保留 + 非 ASCII 原样",
            r#"{"b":1,"C":-0.0,"a":[{"z":null,"y":"Ü"},2,1]}"#,
            // 数组保序：元素次序是领域语义，只有对象键参与排序。
            r#"{"C":0.0,"a":[{"y":"Ü","z":null},2,1],"b":1}"#,
        ),
        (
            "Schema 描述典型形态：字符串承载 Decimal 标度",
            r#"{"version":1,"schema":"taskflow.task","fields":[{"type":"String","name":"title","required":true},{"name":"due","type":"DateTime","required":false}]}"#,
            r#"{"fields":[{"name":"title","required":true,"type":"String"},{"name":"due","required":false,"type":"DateTime"}],"schema":"taskflow.task","version":1}"#,
        ),
        (
            "大整数原样 + 浮点最短往返 + -0.0 归一",
            r#"{"num":1.50,"neg":-0.0,"dec":"1.50","big":12345678901234567890}"#,
            r#"{"big":12345678901234567890,"dec":"1.50","neg":0.0,"num":1.5}"#,
        ),
        (
            "空容器与显式空值不折叠",
            r#"{"d":"","c":[],"b":{},"a":null}"#,
            r#"{"a":null,"b":{},"c":[],"d":""}"#,
        ),
    ];

    // 摘要与派生身份都由独立实现（Python hashlib + uuid）算出绝对期望值锁死，
    // 任何口径漂移（键序、数值渲染、Unicode、域分隔）都会在这里立刻失败。
    let digests = [
        "6ecf01c10e7d47dfb5a09ecae6ea8456314641ccd037c3a20a12b06c0be8abf5",
        "dad1277116c3c2588875d4ed2587639b61050ff17907b2be95d8e55a66ab0280",
        "d292bb21668ab6352a4014438365d0b0b456e0883079626e2784a5bbbb72919b",
        "d103e3f1c63f51580d43d31bff1dc31da79a54c63bcad69bd07caf6e9d1c36c8",
    ];
    let identities = [
        "e9475588-a50c-530a-a994-0c3c757eb6b9",
        "a11797ff-466f-5528-9ef9-85afc43fbe86",
        "d26c861f-a723-5d20-9217-8974fc493c5f",
        "bbfc66c5-995d-5d26-965e-10bce3660373",
    ];

    for (index, (label, source, expected)) in cases.iter().enumerate() {
        let value: Value = serde_json::from_str(source).unwrap();
        let text = canonical::serialize(&value).unwrap();
        assert_eq!(text, *expected, "金标 #{index}（{label}）规范化输出漂移");
        let digest = ContentDigest::of_canonical(&text);
        assert_eq!(
            digest.to_hex(),
            digests[index],
            "金标 #{index}（{label}）摘要漂移"
        );
        assert_eq!(
            ModelId::from_content("modlattice:model", text.as_bytes()).to_text(),
            identities[index],
            "金标 #{index}（{label}）内容寻址身份漂移"
        );
        // 摘要与身份必须可往返：ContentDigest 反解析回同一值。
        assert_eq!(ContentDigest::from_hex(&digest.to_hex()).unwrap(), digest);
    }
}

#[test]
fn golden_content_identity_is_reproducible() {
    // 身份金标：口径 + 域分隔固定后，同一内容的派生身份必须永远不变。
    let text = canonical::serialize(&json!({"kind": "taskflow.task", "name": "写测试"})).unwrap();
    assert_eq!(text, r#"{"kind":"taskflow.task","name":"写测试"}"#);
    // 同一内容的文本入口与字节入口必须产出同一身份（绝对值锁定）。
    let derived = ModelId::from_content("modlattice:model", text.as_bytes());
    assert_eq!(
        derived.to_text(),
        ModelId::from_content(
            "modlattice:model",
            "{\"kind\":\"taskflow.task\",\"name\":\"写测试\"}".as_bytes()
        )
        .to_text()
    );
    assert_eq!(derived.to_text(), "ffc96667-b758-5a8e-9a86-2e0cee3f9aef");
    assert_eq!(derived.as_uuid().get_version_num(), 5);
    // CANONICAL_VERSION 参与域分隔：换 namespace/口径不得静默复用既有身份空间。
    assert_eq!(modlattice_kernel::value::CANONICAL_VERSION, 1);
    assert_ne!(
        ModelId::from_content("modlattice:modelv1", text.as_bytes()),
        ModelId::from_content("modlattice:modelv2", text.as_bytes())
    );
    // 不同类型的 newtype 共享同一派生函数，但类型上互不可替换（§12 第 1 项的运行期侧写）。
    assert_eq!(
        SchemaId::from_content("modlattice:model", text.as_bytes()).to_text(),
        derived.to_text()
    );
}

#[test]
fn nfc_equivalent_strings_cannot_be_distinguished_after_normalization() {
    // 规则 3：NFC 归一等价 → 同摘要；归一后重名键 → 拒绝（否则摘要不可逆）。
    // 组合形式 é（U+00E9）与分解形式 e+◌́（U+0065 U+0301）归一后同串 → 同摘要。
    let composed = json!({"k": "Ü", "é": 1});
    let decomposed = json!({"k": "U\u{308}", "\u{65}\u{301}": 1});
    assert_eq!(
        canonical::serialize(&composed).unwrap(),
        canonical::serialize(&decomposed).unwrap()
    );
    assert_eq!(
        canonical::digest(&composed).unwrap(),
        canonical::digest(&decomposed).unwrap()
    );

    // 归一后重名的键无法产生可逆的规范串（同一摘要对应多种输入），必须直接拒绝。
    let mut map = Map::new();
    map.insert("\u{e9}".to_string(), json!(1));
    map.insert("e\u{301}".to_string(), json!(2));
    let colliding = Value::Object(map);
    assert_eq!(
        colliding.as_object().unwrap().len(),
        2,
        "两个键确实互不相同"
    );
    let outcome = canonical::serialize(&colliding);
    assert!(outcome.is_err(), "归一后重名键必须被拒绝");
    let error = outcome.unwrap_err();
    assert_eq!(error.category, ErrorCategory::Validation);
    assert_eq!(error.code, code::INVALID_VALUE);
    assert!(
        error.message.contains('é'),
        "错误信息需给出冲突键以便定位: {error}"
    );
    assert_eq!(error.path.as_deref(), Some("é"), "path 必须可定位到冲突键");
}

#[test]
fn deeply_nested_input_fails_as_error_not_crash() {
    // 超深嵌套必须转为领域错误：规范化输出要进摘要与身份，栈溢出不可恢复。
    let mut value = json!(0);
    for _ in 0..200 {
        value = json!([value]);
    }
    let outcome = canonical::serialize(&value);
    assert!(outcome.is_err());
    let error = outcome.unwrap_err();
    assert_eq!(error.code, code::INVALID_VALUE);
    assert!(error.message.contains("深度"), "{error}");
    assert!(error.path.is_some(), "超深错误必须带定位路径: {error}");
}
