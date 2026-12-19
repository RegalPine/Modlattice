//! Capability Handler 契约（MLT-IMPL-07 §5 七条约束 + ARCH-006 §8.3）。
//!
//! ## 同步形状的来源
//!
//! §5 的建议接口写的是 `async fn execute(...)`，并自注「上述异步 Trait 形式仅为接口
//! 设计示例……待 PoC 确认」。**ADR-016 §Decision 2** 把它按语义等价转录为同步 `fn`，
//! 语义、状态机、字段不变，故本模块签名与计划 §F6 逐字一致：
//!
//! ```text
//! trait CapabilityHandler: Send + Sync {
//!     fn capability_id(&self) -> &str;
//!     fn execute(&self, ctx: &ExecutionContext, input: CapabilityInput)
//!         -> CapabilityResult<CapabilityOutput>;
//! }
//! ```
//!
//! ## 「不得绕过统一执行入口」的结构性落点
//!
//! §5 约束 2 与 ARCH-006 §8.3 的禁令靠形状而不是纪律保证：Handler 只拿到
//! [`ExecutionContext`] 与已通过契约校验的输入，**端口集合里没有仓储、没有文件系统、
//! 没有协议对象**。要产生业务副作用必须回到应用服务（ADR-005），因此
//! 「Handler 直接操作 Repository」在本 crate 内无法编译，不只是不该做。
//!
//! §5 约束 5（不处理协议层身份与权限）同理：授权判定在 `permission.rs` +
//! `executor.rs` 流水线内完成，Handler 收到的 ctx 已是被采信的执行上下文。

use modlattice_kernel::ExecutionContext;
use modlattice_kernel::error::{DomainError, ErrorCategory, code};

use crate::error::{CapabilityError, CapabilityErrorKind, CapabilityResult};
use crate::identity::CapabilityId;

/// 能力输入（§5 约束 6 的对偶：入参也必须是结构化 JSON 值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityInput {
    value: serde_json::Value,
}

impl CapabilityInput {
    /// 从 JSON 构造（对象形态在受理时校验，见 [`Self::as_object`]）。
    pub fn new(value: serde_json::Value) -> Self {
        Self { value }
    }

    /// 空输入（只读能力的常见形态）。
    pub fn empty() -> Self {
        Self {
            value: serde_json::json!({}),
        }
    }

    /// 只读访问。
    pub fn as_value(&self) -> &serde_json::Value {
        &self.value
    }

    /// 消费并取出内部值。
    pub fn into_value(self) -> serde_json::Value {
        self.value
    }

    /// 校验为 JSON 对象：能力契约一律以对象承载字段，标量/数组无法挂 Schema（§3.2）。
    pub fn as_object(
        &self,
    ) -> Result<&serde_json::Map<String, serde_json::Value>, CapabilityError> {
        self.value
            .as_object()
            .ok_or_else(|| CapabilityError::invalid_field("/input", "能力输入必须是 JSON 对象"))
    }

    /// 输入摘要（写执行记录用；摘要替代原文，见 `error.rs` 的敏感输入纪律）。
    pub fn digest(&self) -> Result<modlattice_kernel::ContentDigest, CapabilityError> {
        modlattice_kernel::canonical::digest(&self.value)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

impl From<serde_json::Value> for CapabilityInput {
    fn from(value: serde_json::Value) -> Self {
        Self::new(value)
    }
}

/// 能力输出（§5 约束 6「Handler 必须返回结构化结果」）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityOutput {
    value: serde_json::Value,
    /// Handler 声明本次执行产生的证据引用（§11.2 / 计划 §F7 五类证据的执行侧）。
    artifact_reference: Option<String>,
    /// 受影响领域对象的身份文本（如模型 ID），用于证据与追溯边关联。
    subject_id: Option<String>,
}

impl CapabilityOutput {
    /// 结构化构造：非对象即被拒（返回 `Err` 而不是静默包装，避免「字符串也算结果」）。
    pub fn object(value: serde_json::Value) -> CapabilityResult<Self> {
        if !value.is_object() {
            return Err(CapabilityError::new(
                CapabilityErrorKind::InternalError,
                "Handler 返回值不是 JSON 对象（§5 约束 6 要求结构化结果）",
            ));
        }
        Ok(Self {
            value,
            artifact_reference: None,
            subject_id: None,
        })
    }

    /// 附带证据引用的输出。
    pub fn with_artifact(
        mut self,
        artifact_reference: impl Into<String>,
        subject_id: impl Into<String>,
    ) -> Self {
        self.artifact_reference = Some(artifact_reference.into());
        self.subject_id = Some(subject_id.into());
        self
    }

    /// 输出体。
    pub fn as_value(&self) -> &serde_json::Value {
        &self.value
    }

    /// 消费并取出输出体。
    pub fn into_value(self) -> serde_json::Value {
        self.value
    }

    /// 证据引用。
    pub fn artifact_reference(&self) -> Option<&str> {
        self.artifact_reference.as_deref()
    }

    /// 受影响对象。
    pub fn subject_id(&self) -> Option<&str> {
        self.subject_id.as_deref()
    }

    /// 输出摘要。
    pub fn digest(&self) -> Result<modlattice_kernel::ContentDigest, CapabilityError> {
        modlattice_kernel::canonical::digest(&self.value)
            .map_err(|err| CapabilityError::from_domain_error(&err))
    }
}

/// 能力实现（MLT-IMPL-07 §5）。
pub trait CapabilityHandler: Send + Sync {
    /// 绑定的能力标识（§3.1 稳定身份，注册时会与定义的 `capability_id` 对账）。
    fn capability_id(&self) -> &str;

    /// 实现自身标识（`capability_registrations.handler_id` 列的来源）。
    ///
    /// §5.1 要求「一个正式 Capability 必须绑定明确的 Handler」，而 §3.1 又要求能力身份
    /// 不因实现变化而改变，故实现身份必须由 Handler 自己给出，不能从能力 ID 推导。
    fn handler_id(&self) -> &str;

    /// 执行：只依赖已采信的执行上下文与已通过契约校验的输入。
    fn execute(
        &self,
        context: &ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput>;
}

/// Handler 解析入口（IMPL-07 §12 `modlattice-runtime/capability/handler_resolver.rs` 的端口面）。
///
/// 端口放在能力侧、实现放在装配侧：能力 crate 不知道 Handler 是怎么被注册进来的
/// （静态装配、动态装载均属 §18 待验证事项）。
pub trait HandlerResolver: Send + Sync {
    /// 按能力身份 + 契约版本解析 Handler；不存在时返回 `CapabilityNotFound`
    /// 或 `DependencyUnavailable`（见 `executor.rs` 的分支处置）。
    fn resolve(
        &self,
        capability_id: &CapabilityId,
        version: crate::identity::CapabilityVersion,
    ) -> Result<std::sync::Arc<dyn CapabilityHandler>, CapabilityError>;
}

/// 把 Handler 侧的领域错误统一上浮为能力错误（§16「错误稳定分类」的 Handler 侧入口）。
pub fn lift_domain_error(error: &DomainError) -> CapabilityError {
    let lifted = CapabilityError::from_domain_error(error);
    match &error.path {
        Some(path) => lifted.with_detail(path.clone()),
        None => lifted,
    }
}

/// 供 Handler 实现复用的「未实现」哨兵：显式失败，绝不返回空对象冒充成功。
pub fn unimplemented_handler(what: &str) -> CapabilityError {
    CapabilityError::new(
        CapabilityErrorKind::InternalError,
        format!("Handler 未实现 {what}"),
    )
    .with_detail("/handler")
}

/// 输入契约校验端口（§6.1「输入契约验证」）。
///
/// 完整 JSON Schema 判定属于 `modlattice-schema`（ADR-003 的引擎抽象），能力 crate 不
/// 依赖它（`scripts/deps-check.py` 明列 capability 禁用 `jsonschema`），因此这里只给端口，
/// 由装配层注入真实引擎。**不提供「永远通过」的默认实现**：IMPL-05 §9 规定
/// 未执行的检查不得记为通过，缺校验器时执行器直接拒绝受理（见 `executor.rs`）。
pub trait ContractValidator: Send + Sync {
    /// 校验实例是否符合 Schema；失败必须给出可定位路径（`/input/...`）。
    fn validate(
        &self,
        schema: &serde_json::Value,
        instance: &serde_json::Value,
    ) -> Result<(), CapabilityError>;

    /// 引擎标识，用于把「谁做的判定」写进诊断（RISK-LEDGER R-13 的可归因要求）。
    fn engine(&self) -> &str;
}

/// 结构级校验器：检查 `type: object`、`required` 与已声明字段的类型。
///
/// 这是**能力侧自带的最小可用实现**，不是占位：它真的会拒掉缺字段与类型不符的输入
/// （`structural_validator_rejects_missing_and_mistyped_fields`），因此在装配层换成
/// JSON Schema 引擎之前，契约校验也不是「未执行」。
#[derive(Debug, Default, Clone, Copy)]
pub struct StructuralValidator;

impl StructuralValidator {
    /// 构造。
    pub fn new() -> Self {
        Self
    }

    fn type_matches(declared: &str, value: &serde_json::Value) -> bool {
        match declared {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
            "number" => value.as_f64().is_some(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            // 未识别的类型关键字不在结构级判定能力内：报未知而非默认通过。
            _ => false,
        }
    }
}

impl ContractValidator for StructuralValidator {
    fn validate(
        &self,
        schema: &serde_json::Value,
        instance: &serde_json::Value,
    ) -> Result<(), CapabilityError> {
        let Some(schema) = schema.as_object() else {
            return Err(CapabilityError::new(
                CapabilityErrorKind::SchemaValidationFailed,
                "契约 Schema 不是对象，无法执行结构校验",
            ));
        };
        if let Some(types) = schema.get("type") {
            let candidates: Vec<&str> = match types {
                serde_json::Value::String(text) => vec![text.as_str()],
                serde_json::Value::Array(list) => {
                    list.iter().filter_map(|it| it.as_str()).collect()
                }
                other => {
                    return Err(CapabilityError::new(
                        CapabilityErrorKind::SchemaValidationFailed,
                        format!("Schema `type` 形态未知：{other}"),
                    ));
                }
            };
            if !candidates
                .iter()
                .any(|declared| Self::type_matches(declared, instance))
            {
                return Err(contract_violation(
                    "/input",
                    format!("输入类型不符合声明的 {}", candidates.join("|")),
                ));
            }
        }
        let Some(object) = instance.as_object() else {
            return Ok(());
        };
        if let Some(serde_json::Value::Array(required)) = schema.get("required") {
            for key in required.iter().filter_map(|item| item.as_str()) {
                if !object.contains_key(key) {
                    return Err(contract_violation(
                        format!("/input/{key}"),
                        format!("缺少必填字段 `{key}`"),
                    ));
                }
            }
        }
        if let Some(properties) = schema.get("properties").and_then(|v| v.as_object()) {
            for (key, value) in object {
                let Some(spec) = properties.get(key) else {
                    continue;
                };
                let Some(declared) = spec.get("type").and_then(|v| v.as_str()) else {
                    continue;
                };
                if !Self::type_matches(declared, value) {
                    return Err(contract_violation(
                        format!("/input/{key}"),
                        format!("字段 `{key}` 应为 {declared}"),
                    ));
                }
            }
        }
        Ok(())
    }

    fn engine(&self) -> &str {
        "capability:structural"
    }
}

/// 校验失败的统一错误构造（供装配层注入的引擎适配器复用，保持分类一致）。
pub fn contract_violation(path: impl Into<String>, reason: impl Into<String>) -> CapabilityError {
    let error = CapabilityError::new(CapabilityErrorKind::SchemaValidationFailed, reason);
    error.with_detail(path)
}

/// 保留字段清单：请求体里出现这些键即视为试图伪造执行上下文（§6.2 末句）。
///
/// 之所以是黑名单而不是「Handler 自己忽略」：一旦允许请求体携带身份字段，
/// 后面的授权判定就会读到调用方写的值，`ExecutionContext` 的信任前提失效。
/// 执行器在受理前拒掉（见 `executor.rs::reject_forged_identity_fields`）。
pub const RESERVED_INPUT_KEYS: &[&str] = &[
    "actor_id",
    "actorId",
    "actor_type",
    "actorType",
    "permission",
    "permissions",
    "authorization",
    "authorized",
    "approval",
    "approved",
    "delegation",
    "risk_level",
    "riskLevel",
    "workspace_id",
    "workspaceId",
    "execution_id",
    "executionId",
    "correlation_id",
    "correlationId",
];

/// 输入里是否混入了保留身份/权限字段，返回首个命中的键。
pub fn forged_identity_field(input: &serde_json::Value) -> Option<&'static str> {
    let object = input.as_object()?;
    RESERVED_INPUT_KEYS
        .iter()
        .copied()
        .find(|key| object.contains_key(*key))
}

/// 把「保留字段命中」表达为错误（供执行器与测试共用同一措辞）。
pub fn forgery_error(field: &str) -> CapabilityError {
    CapabilityError::invalid_field(
        format!("/input/{field}"),
        format!("输入不得携带执行上下文字段 `{field}`（MLT-IMPL-07 §6.2）"),
    )
}

/// 端口层用到的稳定码别名（避免各模块散落字面量）。
pub const INVALID_STATE_CODE: &str = code::INVALID_STATE;

/// 与内核错误分类对齐的别名，便于 `executor.rs` 只依赖本模块。
pub use modlattice_kernel::ErrorCategory as KernelErrorCategory;

/// 领域错误直传时的分类保底（装配层桥接使用）。
pub fn domain_conflict(message: impl Into<String>) -> DomainError {
    DomainError::new(ErrorCategory::Conflict, code::VERSION_CONFLICT, message)
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::identity::CapabilityVersion;
    use modlattice_kernel::{ActorId, CorrelationId, EntityId, WorkspaceId};

    struct EchoHandler;

    impl CapabilityHandler for EchoHandler {
        fn capability_id(&self) -> &str {
            "model.read"
        }

        fn handler_id(&self) -> &str {
            "svc.model.read.v1"
        }

        fn execute(
            &self,
            context: &ExecutionContext,
            input: CapabilityInput,
        ) -> CapabilityResult<CapabilityOutput> {
            // 结构化返回 + 把执行身份带回去，证明 ctx 已被采信且来自内核构造。
            CapabilityOutput::object(serde_json::json!({
                "echo": input.as_value(),
                "execution_id": context.execution_id().to_text(),
            }))
            .map(|out| out.with_artifact("artifact://echo", "model-1"))
        }
    }

    fn context() -> ExecutionContext {
        ExecutionContext::start(
            ActorId::new(EntityId::now_v7()),
            modlattice_kernel::ActorType::User,
            WorkspaceId::new(EntityId::now_v7()),
            CorrelationId::new(EntityId::now_v7()),
        )
    }

    #[test]
    fn handler_contract_is_sync_and_object_safe() {
        // ADR-016：同步 fn + Send/Sync 装箱；本用例即形状锁。
        let handler: std::sync::Arc<dyn CapabilityHandler> = std::sync::Arc::new(EchoHandler);
        let out = handler
            .execute(
                &context(),
                CapabilityInput::from(serde_json::json!({ "q": 1 })),
            )
            .unwrap();
        assert_eq!(out.artifact_reference(), Some("artifact://echo"));
        assert_eq!(out.subject_id(), Some("model-1"));
        assert_eq!(out.as_value()["echo"]["q"], serde_json::json!(1));
        assert_eq!(handler.capability_id(), "model.read");
        assert_eq!(handler.handler_id(), "svc.model.read.v1");
    }

    #[test]
    fn non_object_handler_result_is_rejected_not_wrapped() {
        // §5 约束 6：结构化结果不可退化为「随便一个值」。
        for bad in [
            serde_json::json!("done"),
            serde_json::json!(7),
            serde_json::json!([]),
            serde_json::json!(null),
        ] {
            let err =
                CapabilityOutput::object(bad.clone()).expect_err(&format!("{bad} 不是结构化结果"));
            assert_eq!(err.kind(), CapabilityErrorKind::InternalError);
            assert_eq!(err.code(), code::INTERNAL_ERROR);
        }
        assert!(CapabilityOutput::object(serde_json::json!({})).is_ok());
    }

    #[test]
    fn input_must_be_an_object_and_digests_stably() {
        assert!(
            CapabilityInput::from(serde_json::json!("x"))
                .as_object()
                .is_err()
        );
        let input = CapabilityInput::from(serde_json::json!({ "a": 1, "b": "x" }));
        let reordered = CapabilityInput::from(serde_json::json!({ "b": "x", "a": 1 }));
        // 键序不同的同一逻辑输入必须同摘要（ADR-017），否则幂等判定会漏放重复请求。
        assert_eq!(input.digest().unwrap(), reordered.digest().unwrap());
        // 空对象与业务对象不得同摘要：否则「缺输入」会被幂等判定当成重放命中。
        assert_ne!(
            input.digest().unwrap(),
            CapabilityInput::empty().digest().unwrap()
        );
        // 不同字段值必须不同摘要（否则 §9.1 的同键不同输入检测形同虚设）。
        assert_ne!(
            input.digest().unwrap(),
            CapabilityInput::from(serde_json::json!({ "a": 2, "b": "x" }))
                .digest()
                .unwrap()
        );
    }

    #[test]
    fn structural_validator_rejects_missing_and_mistyped_fields() {
        let validator = StructuralValidator::new();
        let schema = serde_json::json!({
            "type": "object",
            "required": ["model_type"],
            "properties": { "model_type": { "type": "string" }, "count": { "type": "integer" } }
        });
        assert!(
            validator
                .validate(
                    &schema,
                    &serde_json::json!({ "model_type": "task", "count": 2 })
                )
                .is_ok()
        );
        let missing = validator
            .validate(&schema, &serde_json::json!({ "count": 2 }))
            .expect_err("缺必填字段必须被拒");
        assert_eq!(missing.kind(), CapabilityErrorKind::SchemaValidationFailed);
        assert_eq!(missing.details(), ["/input/model_type"]);
        let mistyped = validator
            .validate(&schema, &serde_json::json!({ "model_type": 3 }))
            .expect_err("类型不符必须被拒");
        assert!(mistyped.message().contains("string"), "{mistyped}");
        // 未知类型关键字不能默认放行。
        assert!(
            validator
                .validate(
                    &serde_json::json!({ "type": "currency" }),
                    &serde_json::json!(1)
                )
                .is_err()
        );
        // 非对象实例按声明判型；标量契约在本层被禁止（见 CapabilityInput::as_object）。
        assert!(
            validator
                .validate(
                    &serde_json::json!({ "type": "string" }),
                    &serde_json::json!("x")
                )
                .is_ok()
        );
        assert_eq!(validator.engine(), "capability:structural");
    }

    #[test]
    fn reserved_input_keys_are_detected_in_both_spellings() {
        // §6.2 末句：调用方不得通过输入参数伪造 actor/权限/审批结果。
        for payload in [
            serde_json::json!({ "actor_id": "someone-else" }),
            serde_json::json!({ "actorType": "SYSTEM" }),
            serde_json::json!({ "permissions": ["model:delete"] }),
            serde_json::json!({ "approval": "pre-approved" }),
            serde_json::json!({ "delegation": { "unlimited": true } }),
            serde_json::json!({ "workspace_id": "other-tenant" }),
        ] {
            let hit = forged_identity_field(&payload)
                .unwrap_or_else(|| panic!("{payload} 应被识别为伪造企图"));
            assert!(RESERVED_INPUT_KEYS.contains(&hit));
            let err = forgery_error(hit);
            assert_eq!(err.kind(), CapabilityErrorKind::InvalidInput);
        }
        // 正常业务字段不得被误判。
        assert!(forged_identity_field(&serde_json::json!({ "title": "正常字段" })).is_none());
        assert!(forged_identity_field(&serde_json::json!("标量")).is_none());
        assert!(
            forged_identity_field(&serde_json::json!({ "nested": { "actor_id": "x" } })).is_none(),
            "只扫顶层：嵌套业务对象不得被当作保留键"
        );
    }

    #[test]
    fn resolver_port_is_object_safe_and_reports_missing_bindings() {
        struct Empty;
        impl HandlerResolver for Empty {
            fn resolve(
                &self,
                _capability_id: &CapabilityId,
                _version: CapabilityVersion,
            ) -> Result<std::sync::Arc<dyn CapabilityHandler>, CapabilityError> {
                Err(CapabilityError::new(
                    CapabilityErrorKind::DependencyUnavailable,
                    "无 Handler 绑定",
                ))
            }
        }
        let resolver: &dyn HandlerResolver = &Empty;
        // `Arc<dyn CapabilityHandler>` 无 Debug，不能用 expect_err；这里显式分支以保证「未绑定即失败」。
        let err = match resolver.resolve(
            &CapabilityId::parse("model.create").unwrap(),
            CapabilityVersion::new(1, 0, 0),
        ) {
            Ok(_) => panic!("未绑定时必须失败而不是返回哑实现"),
            Err(err) => err,
        };
        assert_eq!(err.category(), ErrorCategory::Dependency);
        assert_eq!(
            unimplemented_handler("discover").code(),
            code::INTERNAL_ERROR
        );
        assert_eq!(INVALID_STATE_CODE, "INVALID_STATE");
        assert_eq!(domain_conflict("x").code, code::VERSION_CONFLICT);
        assert_eq!(
            lift_domain_error(&domain_conflict("y")).kind(),
            CapabilityErrorKind::RevisionConflict
        );
    }
}
