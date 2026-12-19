//! 契约校验的引擎接线（ADR-018 预留的接入点，IMPL-01 §7.6 验收 2）。
//!
//! ## 为什么这一层必须在装配阶段存在
//!
//! `modlattice-capability` 依赖表里**没有** `jsonschema`（`scripts/deps-check.py` 明列
//! 核心链不得引入 Schema 引擎），它只给出 [`ContractValidator`] 端口与一个不依赖引擎的
//! 结构级实现 [`StructuralValidator`]。真正按 JSON Schema 2020-12 判定的是
//! `modlattice-schema::JsonSchemaValidator`（ADR-003 的引擎抽象）。两者只能在装配层
//! 相遇——本模块就是那个相遇点。
//!
//! 缺了这一层，「输入参数可以依据 Schema 校验」就只能靠结构级子集兑现：`enum`、
//! `pattern`、`minimum`、`additionalProperties: false`、嵌套 `required` 这些声明
//! 会被**当作通过**，而这正是 IMPL-05 §9「未执行的检查不得记为通过」禁止的情形。
//!
//! ## 两种失败必须分开
//!
//! - 实例不符合 Schema → `SchemaValidationFailed` + `/input/...` 定位（调用方的错）；
//! - Schema 自身编译不了 → `DependencyUnavailable`（契约有缺陷，是登记方的错）。
//!
//! 把后者报成 `INVALID_ARGUMENT` 会让调用方去改输入，而问题在能力定义里。
//!
//! ## 路径口径的换算只发生在这里
//!
//! 引擎给出的 `instance_path` 是 JSON Pointer 形态（`/priority`，根为空串），
//! 而 [`ContractValidator`] 要求以 `/input` 为根的指针（IMPL-07 §6.1，执行器据此
//! 把拒绝定位到输入体）。换算集中在 `input_path`（模块内部函数）一处，不散落进判定逻辑。

use modlattice_capability::{
    CapabilityError, CapabilityErrorKind, CapabilityResult, ContractValidator, StructuralValidator,
    contract_violation,
};
use modlattice_schema::{JsonSchemaValidator, SchemaValidator};
use serde_json::Value;

/// 引擎标识前缀：诊断里要能看出「结构级」与「引擎级」不是同一个判定者（RISK-LEDGER R-13）。
const ENGINE_TAG: &str = "json-schema-contract";

/// 用 `modlattice-schema` 的 JSON Schema 引擎兑现 [`ContractValidator`]。
pub struct SchemaContractValidator {
    engine: JsonSchemaValidator,
    /// 结构级校验器只用于一处：给出「引擎比它多拦下了什么」的可核对口径。
    structural: StructuralValidator,
}

impl SchemaContractValidator {
    /// 以惰性引擎构造（首次用到载体时才编译，之后按载体摘要缓存）。
    pub fn new() -> Self {
        Self {
            engine: JsonSchemaValidator::new(),
            structural: StructuralValidator::new(),
        }
    }

    /// 预热：启动自检时先编译一遍契约，避免第一次调用才暴露「定义不合法」。
    pub fn prepare(&self, schema: &Value) -> CapabilityResult<()> {
        self.compile(schema).map(|_| ())
    }

    /// 被委托的引擎标识（`jsonschema-2020-12`，见 IMPL-05 §9）。
    pub fn inner_engine(&self) -> &'static str {
        self.engine.engine()
    }

    /// 结构级子集是否也判失败——用于 §16 的「换引擎不改变已有一致结论」核对。
    ///
    /// 这不是回退通道：判定结论始终由引擎给出，本函数只为测试提供可比性。
    pub fn structural_also_rejects(&self, schema: &Value, instance: &Value) -> bool {
        self.structural.validate(schema, instance).is_err()
    }

    /// 编译载体；失败即契约缺陷。
    fn compile(&self, schema: &Value) -> CapabilityResult<()> {
        self.engine.prepare(schema).map_err(|failure| {
            CapabilityError::new(
                CapabilityErrorKind::DependencyUnavailable,
                format!(
                    "能力契约的 Schema 无法交给 {} 编译：{failure}（缺陷在定义侧，不在输入侧）",
                    self.engine.engine()
                ),
            )
            .with_detail("$.schema")
        })
    }
}

impl ContractValidator for SchemaContractValidator {
    fn validate(&self, schema: &Value, instance: &Value) -> Result<(), CapabilityError> {
        self.compile(schema)?;
        let failures = self.engine.collect(schema, instance);
        let Some(first) = failures.first() else {
            return Ok(());
        };
        // 只报第一条不合格项 + 总条数：调用方需要的是「改哪里」，不是引擎的全部
        // 推理链；但总数必须给出，否则重复修正会一轮一轮空转。
        Err(contract_violation(
            input_path(&first.instance_path),
            format!(
                "{}（位置 {}；{} 共判出 {} 处不符）",
                first.message,
                input_path(&first.instance_path),
                self.engine.engine(),
                failures.len()
            ),
        ))
    }

    fn engine(&self) -> &str {
        // 执行器把它写进诊断（`validator=…`），因此这里必须同时说明「哪个引擎」
        // 与「哪一层接线」，不能只回引擎名。
        ENGINE_TAG
    }
}

impl Default for SchemaContractValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// 引擎实例路径 → 能力侧 `/input/...` 定位串。
///
/// 非 Pointer 形态（换成别的引擎时可能给出 `$.x`）原样挂在 `/input` 之后：宁可诊断串
/// 生硬，也不在这里猜测别人的路径语法。
fn input_path(raw: &str) -> String {
    if raw.is_empty() || raw == "/" {
        return "/input".to_string();
    }
    match raw.strip_prefix('/') {
        Some(pointer) => format!("/input/{pointer}"),
        None => format!("/input/{raw}"),
    }
}
