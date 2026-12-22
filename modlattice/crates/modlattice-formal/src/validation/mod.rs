//! Schema 校验器（FVP3-01）。
//!
//! [`crate::validation::CompiledContracts`] 在加载期把 FVP2 嵌入的 19 份顶层 JSON Schema 经
//! `jsonschema` 编译为 `Validator` 并按契约 ID 缓存，进程内不可变复用（编译一次、
//! 多处用）。对外只提供 `&self` 读接口，无内部可变状态，故天然 `Send + Sync`，
//! 可被上层以 `Arc` 跨线程共享。负例诊断携带 JSON-Pointer 字段路径
//! （`/tags/2` 形态），满足 FVP3-01「负例带字段路径」判据。
//!
//! 未知契约 ID（非 19 份 schema 之一）必须报错（[`crate::registry::RegistryError::UnknownContractId`]）。

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use jsonschema::Validator;
use serde_json::Value;

use crate::contracts;
use crate::registry::RegistryError;

/// 单条诊断的稳定错误码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    /// 实例不满足 Schema 约束（结构 / 枚举 / 必填 / `pattern` 等）。
    SchemaViolation,
}

impl fmt::Display for DiagnosticCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SchemaViolation => write!(f, "SCHEMA_VIOLATION"),
        }
    }
}

/// 一条校验诊断：错误码 + 字段路径 + 原文消息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// 稳定错误码。
    pub code: DiagnosticCode,
    /// 出错字段的 JSON-Pointer 路径（根对象为 `""`）。
    pub field_path: String,
    /// 引擎给出的可读消息。
    pub message: String,
}

/// 一次 Schema 校验的汇总结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationReport {
    /// 被校验的契约 ID。
    pub contract_id: String,
    /// 是否通过（`diagnostics` 为空）。
    pub ok: bool,
    /// 全部诊断（通过时为空）。
    pub diagnostics: Vec<Diagnostic>,
}

impl ValidationReport {
    /// 是否无违规。
    pub fn is_valid(&self) -> bool {
        self.ok
    }
}

/// 预编译的契约 Schema 校验器集合（不可变、可 `Arc` 共享）。
#[derive(Debug, Clone)]
pub struct CompiledContracts {
    validators: HashMap<String, Arc<Validator>>,
}

impl CompiledContracts {
    /// 编译全部 19 份顶层 Schema。
    ///
    /// 以各 Schema 的绝对 `$id` 构建 `jsonschema::Registry`，再逐份编译为
    /// 拥有所有权的 `Validator`（键为契约叶子名 = registry schema `contract_id`）。
    ///
    /// # Errors
    ///
    /// 某份 Schema 非法 JSON、缺 `$id`、或 `$ref` 无法在 registry 内解析时返回
    /// [`RegistryError::Compile`] / [`RegistryError::Parse`]。
    pub fn compile() -> Result<Self, RegistryError> {
        let loaded = load_schemas()?;
        let mut builder = jsonschema::Registry::new();
        for (_name, id, value) in &loaded {
            builder = builder
                .add(id.as_str(), value)
                .map_err(|e| RegistryError::Compile(format!("注册 $id {id} 失败: {e}")))?;
        }
        let registry = builder
            .prepare()
            .map_err(|e| RegistryError::Compile(format!("registry.prepare 失败: {e}")))?;
        let mut validators = HashMap::with_capacity(loaded.len());
        for (name, _id, value) in &loaded {
            let validator = jsonschema::options()
                .with_registry(&registry)
                .build(value)
                .map_err(|e| RegistryError::Compile(format!("{name}: 编译失败: {e}")))?;
            validators.insert(name.clone(), Arc::new(validator));
        }
        Ok(Self { validators })
    }

    /// 已编译 Schema 数量（应为 19）。
    pub fn len(&self) -> usize {
        self.validators.len()
    }

    /// 集合是否为空（编译期嵌入保证非空，仅为满足 `len_without_is_empty`）。
    pub fn is_empty(&self) -> bool {
        self.validators.is_empty()
    }

    /// 是否含某契约 ID 的校验器。
    pub fn contains(&self, contract_id: &str) -> bool {
        self.validators.contains_key(contract_id)
    }

    /// 借用某契约的预编译 `Validator`；未知 ID 报 [`crate::registry::RegistryError::UnknownContractId`]。
    ///
    /// # Errors
    ///
    /// `contract_id` 不是 19 份 Schema 之一（含状态机 / 规则 / 完全未知的 ID）。
    pub fn validator(&self, contract_id: &str) -> Result<&Validator, RegistryError> {
        self.validators
            .get(contract_id)
            .map(AsRef::as_ref)
            .ok_or_else(|| RegistryError::UnknownContractId(contract_id.to_string()))
    }

    /// 用契约 ID 对应的 Schema 校验一个实例，产出带字段路径的报告。
    ///
    /// # Errors
    ///
    /// `contract_id` 未知（转 [`crate::registry::RegistryError::UnknownContractId`]）；此时不产出报告。
    pub fn validate(
        &self,
        contract_id: &str,
        instance: &Value,
    ) -> Result<ValidationReport, RegistryError> {
        let validator = self.validator(contract_id)?;
        let diagnostics = validator
            .iter_errors(instance)
            .map(|err| Diagnostic {
                code: DiagnosticCode::SchemaViolation,
                field_path: err.instance_path().to_string(),
                message: err.to_string(),
            })
            .collect::<Vec<_>>();
        let ok = diagnostics.is_empty();
        Ok(ValidationReport {
            contract_id: contract_id.to_string(),
            ok,
            diagnostics,
        })
    }
}

/// 解析全部顶层 Schema 为 `(叶子名, $id, Value)`；非法 JSON / 缺 `$id` 即报错。
fn load_schemas() -> Result<Vec<(String, String, Value)>, RegistryError> {
    let mut out = Vec::with_capacity(19);
    for cf in contracts::schemas() {
        let value: Value = serde_json::from_str(cf.content)
            .map_err(|e| RegistryError::Parse(format!("{}: 非法 JSON: {e}", cf.name)))?;
        let id = value
            .get("$id")
            .and_then(Value::as_str)
            .ok_or_else(|| RegistryError::MissingField(format!("{}: 缺 $id", cf.name)))?
            .to_string();
        out.push((cf.name.to_string(), id, value));
    }
    Ok(out)
}
