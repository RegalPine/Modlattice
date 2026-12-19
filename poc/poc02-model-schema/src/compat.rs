//! Schema 版本兼容性最小判定（ARCH-015 §8.2「Schema 版本变化不静默改变历史语义」）。
//!
//! 仅做**保守最小判定**（R-001/R-009 规避，不做完整 JSON Schema 兼容代数）：递归收集各层
//! object 子schema 的 `required` 与已声明 `properties`，据此判断旧实例是否在新 schema 下仍合法：
//! - 新增必填属性 → 破坏性（旧实例可能缺该字段）
//! - 删除已声明属性且 `additionalProperties:false` → 破坏性
//! - 仅新增可选属性 → 向后兼容

use crate::schema_def::SchemaDef;
use serde_json::Value;
use std::collections::BTreeSet;

/// 兼容性判定结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompatVerdict {
    /// 旧实例在新 schema 下仍合法。
    BackwardCompatible,
    /// 破坏性变更：附具体原因。
    Breaking { reasons: Vec<String> },
}

impl CompatVerdict {
    pub fn is_backward_compatible(&self) -> bool {
        matches!(self, CompatVerdict::BackwardCompatible)
    }
}

/// 判定 `new` 相对 `old` 是否向后兼容。
pub fn assess_compatibility(old: &SchemaDef, new: &SchemaDef) -> CompatVerdict {
    let mut reasons = Vec::new();

    let old_required = collect_required(&old.schema);
    let new_required = collect_required(&new.schema);
    for added in new_required.difference(&old_required) {
        reasons.push(format!("新增必填属性 `{added}`，旧实例可能缺失"));
    }

    let old_props = collect_properties(&old.schema);
    let new_props = collect_properties(&new.schema);
    for removed in old_props.difference(&new_props) {
        // 仅当 schema 关闭额外属性时，删除已声明属性才会让携带该属性的旧实例失效。
        if disallows_additional(&new.schema) {
            reasons.push(format!("移除已声明属性 `{removed}` 且禁止额外属性"));
        }
    }

    if reasons.is_empty() {
        CompatVerdict::BackwardCompatible
    } else {
        CompatVerdict::Breaking { reasons }
    }
}

/// 递归收集所有 object 子schema 的 `required` 属性名。
fn collect_required(schema: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    walk(schema, &mut |node| {
        if let Some(Value::Array(req)) = node.get("required") {
            for r in req {
                if let Some(s) = r.as_str() {
                    out.insert(s.to_string());
                }
            }
        }
    });
    out
}

/// 递归收集所有 `properties` 下声明的属性名。
fn collect_properties(schema: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    walk(schema, &mut |node| {
        if let Some(Value::Object(props)) = node.get("properties") {
            for k in props.keys() {
                out.insert(k.clone());
            }
        }
    });
    out
}

/// 递归判断是否存在 `additionalProperties: false`。
fn disallows_additional(schema: &Value) -> bool {
    let mut found = false;
    walk(schema, &mut |node| {
        if node.get("additionalProperties") == Some(&Value::Bool(false)) {
            found = true;
        }
    });
    found
}

/// 深度遍历所有嵌套 object/array 节点，对每个 object 节点回调。
fn walk<F>(value: &Value, f: &mut F)
where
    F: FnMut(&Value),
{
    match value {
        Value::Object(map) => {
            f(&Value::Object(map.clone()));
            for child in map.values() {
                walk(child, f);
            }
        }
        Value::Array(items) => {
            for child in items {
                walk(child, f);
            }
        }
        _ => {}
    }
}
