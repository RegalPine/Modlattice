//! 结构校验引擎抽象（MLT-IMPL-05 §10/§12、MLT-ADR-003）。
//!
//! ## 为什么要这层 trait
//!
//! MLT-ADR-003 已 ACCEPTED：「Schema 校验以 `SchemaValidator` trait 抽象，引擎可整体替换、
//! 不冻结具体版本」。本模块因此把 `jsonschema` 只关在 [`JsonSchemaValidator`] 一个类型里，
//! [`crate::ValidationEngine`] 依赖的是 trait 而非引擎。替换引擎时**不改核心运行时**，
//! 该性质由 `tests/validator_engine_substitution.rs` 用第二个实现（自写结构检查器）证明。
//!
//! ## 为什么端口接「结构载体」而不是预编译绑定
//!
//! 一个装配层同时服务多种模型类型（IMPL-08 的 TaskFlow 就有 project 与 task 两套 Schema），
//! 若 trait 只接实例、把载体藏在实现里，同一个引擎实例被用于另一份 Schema 时不会报错，
//! 只会**给出错误的验证结论**。因此 [`SchemaValidator::collect`] 显式接收载体，
//! 「用哪份 Schema 校验」是每次调用的输入而不是引擎的隐藏状态。
//! [`JsonSchemaValidator`] 内部按载体的规范化摘要缓存编译结果，因此这不意味着每次全量重编译。
//!
//! ## 流式校验不在阶段 1
//!
//! MLT-ADR-003 §Consequences 要求「采用流式校验必须先给出跨元素约束扫描与回退机制」。
//! 该扫描未实现，因此本层统一走**全量 DOM**（一次性把实例交给引擎）。规模上限以 POC-02
//! 实测为据（50k 元素 ≈ 10.5ms，余量 >190×），并由
//! `tests/canonical_serialization.rs::fifty_thousand_element_model_still_validates` 复验。
//! 流式已列入 P1 待办（RISK-LEDGER）。

use std::sync::{Arc, Mutex};

use serde_json::Value;

use crate::error::{SchemaFailure, SchemaResult};

/// 结构校验的一次失败事实（引擎无关的中性表达）。
///
/// 不直接用 `jsonschema::ValidationError`：它的生命周期参数与内部类型会穿透到
/// `ValidationResult`，那等于把引擎钉进领域模型（违反 ADR-003）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuralFailure {
    /// 实例文档中的位置。
    pub instance_path: String,
    /// 定义中的位置（引擎能给则给）。
    pub schema_path: Option<String>,
    /// 人读消息。
    pub message: String,
    /// 引擎给出的问题类别名（仅用于诊断，不进对外契约）。
    pub kind: Option<String>,
}

/// 结构校验引擎。
pub trait SchemaValidator: Send + Sync {
    /// 按给定结构载体校验实例，返回全部结构问题（空 = 通过）。
    ///
    /// `carrier` 是 [`crate::SchemaDefinition::json_schema`]，即 JSON Schema 2020-12 载体
    /// （MLT-IMPL-05 §2.4：JSON Schema ≠ Modlattice Schema，它只承载结构约束这一段）。
    fn collect(&self, carrier: &Value, instance: &Value) -> Vec<StructuralFailure>;

    /// 引擎标识（进 ExecutionRecord 与 Evidence，便于跨引擎对账）。
    fn engine(&self) -> &'static str;

    /// 载体不可用（编译失败等）时的显式错误；默认实现认为任何载体可用。
    fn prepare(&self, _carrier: &Value) -> SchemaResult<()> {
        Ok(())
    }

    /// 只取第一个问题（`FailFast` 策略用）。
    fn first_failure(&self, carrier: &Value, instance: &Value) -> Option<StructuralFailure> {
        self.collect(carrier, instance).into_iter().next()
    }
}

/// 基于 JSON Schema 2020-12 的实现（阶段 1 唯一内置引擎）。
///
/// 编译结果按载体的规范化摘要缓存**一条**：阶段 1 的执行是单线程顺序的（ADR-016），
/// 一次验证批次通常反复使用同一份载体，一条缓存即可消除重复编译，同时避免无界增长。
/// 多载体交替使用时缓存会失效并重新编译——语义不变，只影响性能（P1 可换成有界 LRU）。
pub struct JsonSchemaValidator {
    cache: Mutex<Option<(String, Arc<jsonschema::Validator>)>>,
}

impl core::fmt::Debug for JsonSchemaValidator {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let cached = self
            .cache
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false);
        f.debug_struct("JsonSchemaValidator")
            .field("engine", &self.engine())
            .field("has_cached_carrier", &cached)
            .finish()
    }
}

impl Default for JsonSchemaValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl JsonSchemaValidator {
    /// 惰性引擎（首次用到载体时才编译）。
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(None),
        }
    }

    /// 立即编译载体并预热缓存。
    ///
    /// 编译失败归 `EngineFailure`（分类 `Dependency`）：这是**定义本身不合语法的 JSON
    /// Schema**，不是被校验内容有误。把它记成 `Validation` 会让用户去改模型而问题在定义，
    /// 因此单独一条通道（配对理由见 [`crate::error::SchemaFailure`] 模块文档）。
    pub fn compile(carrier: &Value) -> SchemaResult<Self> {
        let validator = compile_carrier(carrier)?;
        Ok(Self {
            cache: Mutex::new(Some((carrier_key(carrier), validator))),
        })
    }

    /// 缓存里当前载体的规范化摘要（诊断用，`None` 表示尚未编译）。
    pub fn cached_carrier(&self) -> Option<String> {
        match self.cache.lock() {
            Ok(guard) => guard.as_ref().map(|(key, _)| key.clone()),
            Err(poisoned) => poisoned.into_inner().as_ref().map(|(key, _)| key.clone()),
        }
    }

    /// 取该载体对应的已编译校验器（命中缓存则复用，否则编译后写入缓存）。
    fn validator_for(&self, carrier: &Value) -> SchemaResult<Arc<jsonschema::Validator>> {
        let key = carrier_key(carrier);
        let hit = match self.cache.lock() {
            Ok(guard) => guard.clone(),
            // 持锁线程 panic 不会污染缓存内容（只存 Arc 与字符串），取内层值继续。
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        if let Some((_, validator)) = hit.filter(|(cached_key, _)| *cached_key == key) {
            return Ok(validator);
        }
        let validator = compile_carrier(carrier)?;
        let mut guard = match self.cache.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        *guard = Some((key, Arc::clone(&validator)));
        Ok(validator)
    }
}

/// 编译入口（错误分类与消息的唯一产生点）。
fn compile_carrier(carrier: &Value) -> SchemaResult<Arc<jsonschema::Validator>> {
    jsonschema::validator_for(carrier)
        .map(Arc::new)
        .map_err(|error| {
            SchemaFailure::EngineFailure.error_at(
                "JsonSchemaValidator",
                format!("JSON Schema 编译失败：{error}"),
                "$.jsonSchema",
            )
        })
}

/// 载体身份：规范化摘要文本（ADR-017 口径，键序无关）。
///
/// 规范化失败时退回 `Debug` 文本——只影响缓存命中率，不影响结论，因此不在此处上抛错误。
fn carrier_key(carrier: &Value) -> String {
    modlattice_kernel::canonical::digest(carrier)
        .map(|digest| digest.to_string())
        .unwrap_or_else(|_| format!("{carrier:?}"))
}

impl SchemaValidator for JsonSchemaValidator {
    fn collect(&self, carrier: &Value, instance: &Value) -> Vec<StructuralFailure> {
        let Ok(validator) = self.validator_for(carrier) else {
            // 载体不可用不是「实例有问题」：由 `prepare` 提前挡掉，这里只兜底。
            return Vec::new();
        };
        validator
            .iter_errors(instance)
            .map(|error| StructuralFailure {
                instance_path: error.instance_path().to_string(),
                schema_path: Some(error.schema_path().to_string()),
                message: error.to_string(),
                kind: Some(format!("{:?}", error.kind())),
            })
            .collect()
    }

    fn engine(&self) -> &'static str {
        "jsonschema-2020-12"
    }

    fn prepare(&self, carrier: &Value) -> SchemaResult<()> {
        self.validator_for(carrier).map(|_| ())
    }
}

/// 路径归一：引擎给出的路径（`/title`、`` ）转成本 crate 的 `$.` 口径。
///
/// `jsonschema` 用 JSON Pointer 风格，本 crate 统一用 `$.field[index]`（与 kernel
/// `DomainError::path` 同形，见 MLT-ADR-017 的定位口径）。两者必须在报告里可比，
/// 因此归一放在边界层而不是散落在各调用点。
pub fn normalize_instance_path(raw: &str) -> String {
    if raw.is_empty() || raw == "/" {
        return "$".to_string();
    }
    let mut path = String::with_capacity(raw.len() + 2);
    path.push('$');
    for segment in raw.split('/').filter(|s| !s.is_empty()) {
        if segment.parse::<usize>().is_ok() {
            path.push_str(&format!("[{segment}]"));
        } else {
            path.push('.');
            path.push_str(segment);
        }
    }
    path
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};
    use serde_json::json;

    fn task_schema() -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "properties": {
                "title": {"type": "string", "minLength": 1},
                "priority": {"type": "integer", "minimum": 0, "maximum": 9},
                "tags": {"type": "array", "items": {"type": "string"}},
            },
            "required": ["title"],
            "additionalProperties": false,
        })
    }

    #[test]
    fn compiling_is_eager_and_reports_engine_failure_not_validation() {
        let error = JsonSchemaValidator::compile(&json!({"type": 123, "required": "not-an-array"}))
            .expect_err("坏定义必须编译失败");
        assert_eq!(error.category, ErrorCategory::Dependency);
        assert_eq!(error.code, code::RESOURCE_UNAVAILABLE);
        assert_eq!(error.path.as_deref(), Some("$.jsonSchema"));
        assert!(JsonSchemaValidator::compile(&task_schema()).is_ok());
    }

    #[test]
    fn prepare_exposes_carrier_problems_before_validating() {
        let validator = JsonSchemaValidator::new();
        assert!(validator.cached_carrier().is_none());
        let broken = json!({"type": 123, "required": "not-an-array"});
        let error = validator
            .prepare(&broken)
            .expect_err("载体不可用必须显式上抛");
        assert_eq!(error.category, ErrorCategory::Dependency);
        assert!(validator.prepare(&task_schema()).is_ok());
        assert!(validator.cached_carrier().is_some());
    }

    #[test]
    fn valid_and_invalid_instances_are_separated() {
        let validator = JsonSchemaValidator::new();
        let carrier = task_schema();
        assert_eq!(validator.engine(), "jsonschema-2020-12");
        let good = json!({"title": "写方案", "priority": 3, "tags": ["a", "b"]});
        assert!(validator.collect(&carrier, &good).is_empty());
        assert!(validator.first_failure(&carrier, &good).is_none());

        let bad = json!({"priority": "high"});
        let failures = validator.collect(&carrier, &bad);
        assert!(!failures.is_empty());
        // 缺必填与类型不符都要被看到（全量收集，不是命中即停）。
        let messages: String = failures
            .iter()
            .map(|f| format!("{}@{}", f.message, f.instance_path))
            .collect();
        assert!(messages.contains("title"), "{messages}");
        assert!(
            failures.iter().any(|f| f.instance_path == "/priority"),
            "{messages}"
        );
        assert!(failures.iter().all(|f| f.kind.is_some()));
    }

    #[test]
    fn a_different_carrier_is_not_silently_reused() {
        // 缓存只有一条：换载体必须换结论，否则「用错 Schema」会被当成通过。
        let validator = JsonSchemaValidator::compile(&task_schema()).unwrap();
        let first = validator.cached_carrier();
        let loose = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
        });
        let strict = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "required": ["mustExist"],
        });
        let instance = json!({"title": "ok"});
        assert!(validator.collect(&loose, &instance).is_empty());
        assert_eq!(
            validator.collect(&strict, &instance).len(),
            1,
            "换载体后必须按新载体判定"
        );
        assert_ne!(first, validator.cached_carrier());
        // 同一载体重复使用命中缓存（键稳定 → 键序无关）。
        let again = validator.cached_carrier();
        validator.collect(&strict, &instance);
        assert_eq!(again, validator.cached_carrier());
    }

    #[test]
    fn carrier_key_is_independent_of_member_order() {
        let left =
            json!({"type": "object", "required": ["a"], "properties": {"a": {"type": "string"}}});
        let right =
            json!({"properties": {"a": {"type": "string"}}, "required": ["a"], "type": "object"});
        assert_eq!(carrier_key(&left), carrier_key(&right));
    }

    #[test]
    fn failure_carries_a_schema_side_pointer_when_available() {
        let validator = JsonSchemaValidator::new();
        let carrier = task_schema();
        let failure = validator
            .first_failure(&carrier, &json!({"title": "ok", "unknown": 1}))
            .unwrap();
        assert!(failure.schema_path.is_some());
        assert!(failure.message.contains("unknown"), "{}", failure.message);
    }

    #[test]
    fn instance_paths_are_normalized_into_the_crate_vocabulary() {
        assert_eq!(normalize_instance_path(""), "$");
        assert_eq!(normalize_instance_path("/"), "$");
        assert_eq!(normalize_instance_path("/title"), "$.title");
        assert_eq!(normalize_instance_path("/tags/2"), "$.tags[2]");
        assert_eq!(
            normalize_instance_path("/elements/10/assignee/name"),
            "$.elements[10].assignee.name"
        );
        // 归一后必须能直接被 `DomainError::path` 使用（同一形态）。
        let validator = JsonSchemaValidator::new();
        let failure = validator
            .first_failure(&task_schema(), &json!({"title": "x", "priority": 100}))
            .unwrap();
        assert_eq!(
            normalize_instance_path(&failure.instance_path),
            "$.priority"
        );
    }
}
