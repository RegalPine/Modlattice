//! 可替换 Schema 校验运行时（ARCH-015 §8.2 / R-009）。
//!
//! **薄封装原则**：对外只暴露 `SchemaValidator` trait，底层引擎（此处 `jsonschema`）可整体替换，
//! 避免把某个校验器焊死进领域（呼应 RISK-LEDGER R-009「抽象过早」反向——此处刻意保留替换点）。
//! 校验失败映射为 `DomainError`（Validation 分类）并携带**可定位 instance path**（ARCH-015 §8.3 验收）。

use crate::instance::ModelInstance;
use poc01_domain_core::error::{DomainError, DomainResult, ErrorCategory};
use poc01_domain_core::identity::SchemaId;
use serde_json::Value;
use std::collections::HashMap;

/// Schema 校验抽象。实现者把「某 schema」绑定后校验实例。引擎可替换。
pub trait SchemaValidator: Send + Sync {
    /// 校验实例；不合法时返回首个错误（含 instance path 定位）。
    fn validate(&self, instance: &Value) -> DomainResult<()>;

    /// 引擎名，供报告与替换性验证（证明未焊死具体实现）。
    fn engine(&self) -> &'static str;
}

/// 基于 `jsonschema` 的默认实现（编译一次、多次校验）。
pub struct JsonSchemaValidator {
    inner: jsonschema::Validator,
}

impl JsonSchemaValidator {
    /// 编译 JSON Schema。非法 schema 映射为 Dependency 分类（运行时基础设施问题）。
    pub fn compile(schema: &Value) -> DomainResult<Self> {
        let inner = jsonschema::validator_for(schema).map_err(|e| {
            DomainError::new(
                ErrorCategory::Dependency,
                "SCHEMA_COMPILE_FAILED",
                e.to_string(),
            )
        })?;
        Ok(Self { inner })
    }
}

impl SchemaValidator for JsonSchemaValidator {
    fn validate(&self, instance: &Value) -> DomainResult<()> {
        match self.inner.iter_errors(instance).next() {
            Some(err) => Err(DomainError::new(
                ErrorCategory::Validation,
                "SCHEMA_VALIDATION_FAILED",
                err.to_string(),
            )
            .with_path(err.instance_path().to_string())),
            None => Ok(()),
        }
    }

    fn engine(&self) -> &'static str {
        "jsonschema"
    }
}

/// 按 (schema_id, version) 组织的校验器注册表：历史实例始终由其绑定的版本校验，
/// Schema 版本演进不静默改变历史语义（ARCH-015 §8.2 验收）。
#[derive(Default)]
pub struct SchemaRuntime {
    validators: HashMap<(SchemaId, u32), Box<dyn SchemaValidator>>,
}

impl SchemaRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册一个已编译校验器；返回被替换的旧引擎名（若有），便于验证「引擎可替换」。
    pub fn register(
        &mut self,
        schema_id: SchemaId,
        version: u32,
        validator: Box<dyn SchemaValidator>,
    ) -> Option<&'static str> {
        self.validators
            .insert((schema_id, version), validator)
            .map(|old| old.engine())
    }

    /// 用实例绑定的 (schema_id, schema_version) 校验；缺注册返回 NotFound（不猜测版本）。
    pub fn validate(&self, instance: &ModelInstance) -> DomainResult<()> {
        let key = (instance.schema_id.clone(), instance.schema_version);
        let validator = self.validators.get(&key).ok_or_else(|| {
            DomainError::new(
                ErrorCategory::NotFound,
                "SCHEMA_NOT_REGISTERED",
                format!(
                    "未注册 schema {} v{}",
                    instance.schema_id, instance.schema_version
                ),
            )
        })?;
        validator.validate(&instance.data)
    }

    pub fn is_registered(&self, schema_id: &SchemaId, version: u32) -> bool {
        self.validators.contains_key(&(schema_id.clone(), version))
    }
}
