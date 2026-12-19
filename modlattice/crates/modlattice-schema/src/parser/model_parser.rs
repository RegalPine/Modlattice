//! 模型解析五阶段（MLT-IMPL-05 §7.1）。
//!
//! §7.1 给出的阶段序列是：
//!
//! ```text
//! JSON 语法 → Model 基本结构 → Schema 绑定 → 类型解析 → 引用解析准备
//! ```
//!
//! 本模块把它落成**逐阶段留痕**的流水：[`ParsedModel`] 里恒定五条 [`StageRecord`]，
//! 未跑到的阶段是 [`StageOutcome::NotExecuted`] 而不是「没有这条记录」。理由与 §9.1
//! 同源——调用方必须能区分「跑过且没问题」与「没跑」。
//!
//! ## 为什么解析产物不算验证结论
//!
//! §7.1 末句：「解析成功不等于语义验证通过」。[`ParsedModel::is_validated`] 因此**恒为
//! `false`**：解析阶段只做「把内容读成结构化事实 + 收集可定位的类型问题」，
//! 是否有效只有 [`crate::ValidationEngine`] 的四层结果说了算（`tests/loader_and_parser.rs`
//! 逐条锁定这一点，避免上层把「解析通过」写成「模型有效」）。
//!
//! ## 与加载器的分工
//!
//! [`crate::SchemaLoader`] 负责把 **Schema 定义**读进来（结构契约），本模块负责把
//! **模型实例**读进来（契约的填充内容）。两者都不做持久化、不判可达性（§6.1）。

use modlattice_model::SchemaReference;
use serde_json::Value;

use crate::definition::{JSON_SCHEMA_DIALECT, SchemaDefinition};
use crate::resolver::{TypeResolver, collect_reference_candidates};
use crate::types::TypeKey;
use crate::validation::ValidationIssue;

/// §7.1 的五个阶段（顺序即执行顺序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ParseStage {
    /// JSON 语法。
    JsonSyntax,
    /// Model 基本结构。
    BasicStructure,
    /// Schema 绑定。
    SchemaBinding,
    /// 类型解析（§7.2 六类识别在此收集问题）。
    TypeResolution,
    /// 引用解析准备（收集候选，不判定可达性）。
    ReferencePreparation,
}

impl ParseStage {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ParseStage::JsonSyntax => "JSON_SYNTAX",
            ParseStage::BasicStructure => "BASIC_STRUCTURE",
            ParseStage::SchemaBinding => "SCHEMA_BINDING",
            ParseStage::TypeResolution => "TYPE_RESOLUTION",
            ParseStage::ReferencePreparation => "REFERENCE_PREPARATION",
        }
    }

    /// 词表（供测试断言未增删）。
    pub const ALL: [ParseStage; 5] = [
        ParseStage::JsonSyntax,
        ParseStage::BasicStructure,
        ParseStage::SchemaBinding,
        ParseStage::TypeResolution,
        ParseStage::ReferencePreparation,
    ];
}

/// 单个阶段的执行结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StageOutcome {
    /// 执行完成。
    Completed,
    /// 执行了但判定不通过（后续阶段因此不再执行）。
    Failed,
    /// 前置缺失，本阶段未执行。
    NotExecuted,
}

impl StageOutcome {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            StageOutcome::Completed => "COMPLETED",
            StageOutcome::Failed => "FAILED",
            StageOutcome::NotExecuted => "NOT_EXECUTED",
        }
    }

    /// 是否执行完成。
    pub fn is_completed(self) -> bool {
        self == StageOutcome::Completed
    }
}

/// 一条阶段留痕。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageRecord {
    /// 阶段。
    pub stage: ParseStage,
    /// 结论。
    pub outcome: StageOutcome,
    /// 说明（诊断用；失败时是原因，完成时是规模）。
    pub detail: String,
}

/// 解析产物。
#[derive(Debug, Clone)]
pub struct ParsedModel {
    instance: Value,
    schema_reference: Option<SchemaReference>,
    stages: Vec<StageRecord>,
    type_issues: Vec<ValidationIssue>,
    reference_candidates: Vec<(String, String)>,
}

impl ParsedModel {
    /// 解析出的实例内容（语法失败时是 `Value::Null`）。
    pub fn instance(&self) -> &Value {
        &self.instance
    }

    /// 绑定的 Schema 引用（未绑定则 `None`）。
    pub fn schema_reference(&self) -> Option<&SchemaReference> {
        self.schema_reference.as_ref()
    }

    /// 五阶段留痕（顺序与 [`ParseStage::ALL`] 一致）。
    pub fn stages(&self) -> &[StageRecord] {
        &self.stages
    }

    /// 某阶段的留痕。
    pub fn stage(&self, stage: ParseStage) -> Option<&StageRecord> {
        self.stages.iter().find(|r| r.stage == stage)
    }

    /// 类型解析收集到的问题（带路径与规则锚点）。
    pub fn type_issues(&self) -> &[ValidationIssue] {
        &self.type_issues
    }

    /// 引用候选（路径 + 原文）。
    pub fn reference_candidates(&self) -> &[(String, String)] {
        &self.reference_candidates
    }

    /// 五个阶段是否全部走完。
    pub fn is_parsed(&self) -> bool {
        self.stages.iter().all(|r| r.outcome.is_completed())
    }

    /// 第一个未走到的阶段。
    pub fn halted_at(&self) -> Option<&StageRecord> {
        self.stages
            .iter()
            .find(|r| r.outcome != StageOutcome::Completed)
    }

    /// **恒为 `false`**：解析结论永远不等于验证结论（§7.1 末句）。
    ///
    /// 这不是占位实现，而是本类型的契约：任何调用方都不得把解析产物当作「模型有效」。
    pub fn is_validated(&self) -> bool {
        false
    }

    /// 转成结构化摘要（进诊断输出与 Evidence 摘要，不含实例内容）。
    pub fn to_value(&self) -> Value {
        let stages: Vec<Value> = self
            .stages
            .iter()
            .map(|record| {
                serde_json::json!({
                    "stage": record.stage.as_str(),
                    "outcome": record.outcome.as_str(),
                    "detail": record.detail,
                })
            })
            .collect();
        serde_json::json!({
            "stages": stages,
            "schemaReference": self.schema_reference.as_ref().map(reference_text),
            "typeIssueCount": self.type_issues.len(),
            "referenceCandidateCount": self.reference_candidates.len(),
            "validated": self.is_validated(),
        })
    }
}

/// 解析时的 Schema 绑定输入。
#[derive(Debug, Clone, Copy)]
pub struct ParseBinding<'a> {
    /// 依据的 Schema 定义。
    pub schema: &'a SchemaDefinition,
    /// 实例对应的根类型键（缺省则类型解析阶段记未执行）。
    pub root_type: Option<&'a TypeKey>,
}

impl<'a> ParseBinding<'a> {
    /// 只绑定 Schema。
    pub fn new(schema: &'a SchemaDefinition) -> Self {
        Self {
            schema,
            root_type: None,
        }
    }

    /// 同时指定根类型。
    pub fn with_root_type(mut self, key: &'a TypeKey) -> Self {
        self.root_type = Some(key);
        self
    }
}

/// 模型解析器（无状态）。
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelParser;

impl ModelParser {
    /// 新建解析器。
    pub fn new() -> Self {
        Self
    }

    /// 阶段 1–2：从 JSON 文本解析（无绑定，后三阶段记未执行）。
    pub fn parse_text(&self, text: &str) -> ParsedModel {
        match serde_json::from_str::<Value>(text) {
            Ok(value) => self.parse_value(&value),
            Err(error) => syntax_failed(format!("JSON 语法错误：{error}")),
        }
    }

    /// 阶段 1–2：从已解析的 JSON 值解析。
    pub fn parse_value(&self, value: &Value) -> ParsedModel {
        self.run(value, None)
    }

    /// 全五阶段：绑定 Schema 后解析。
    pub fn parse_bound(&self, value: &Value, binding: &ParseBinding<'_>) -> ParsedModel {
        self.run(value, Some(binding))
    }

    fn run(&self, value: &Value, binding: Option<&ParseBinding<'_>>) -> ParsedModel {
        // 阶段 1：进来的是 `Value` 说明语法已过；`parse_text` 失败时不会走到这里。
        let mut stages = vec![StageRecord {
            stage: ParseStage::JsonSyntax,
            outcome: StageOutcome::Completed,
            detail: "实例已是合法 JSON 值".to_string(),
        }];
        // 阶段 2：基本结构——根必须是对象（数组/标量没有可绑定的字段集合）。
        if !value.is_object() {
            stages.push(StageRecord {
                stage: ParseStage::BasicStructure,
                outcome: StageOutcome::Failed,
                detail: format!("根节点不是 JSON 对象（实际 {}）", shape(value)),
            });
            return halted(value, stages, "基本结构未通过");
        }
        let member_count = value.as_object().map_or(0, |map| map.len());
        stages.push(StageRecord {
            stage: ParseStage::BasicStructure,
            outcome: StageOutcome::Completed,
            detail: format!("根对象含 {member_count} 个属性"),
        });
        // 阶段 3：Schema 绑定。
        let Some(binding) = binding else {
            return halted(value, stages, "调用方未提供 Schema 绑定");
        };
        // 定义的 `$schema` 方言在构造期已被 `SchemaDefinition::check_invariants` 锁定，
        // 因此这里不存在「绑定到非 2020-12 载体」的形态；仍复核一次以免定义被绕过构造。
        let dialect = binding
            .schema
            .json_schema
            .get("$schema")
            .and_then(Value::as_str)
            .unwrap_or("");
        if dialect != JSON_SCHEMA_DIALECT {
            stages.push(StageRecord {
                stage: ParseStage::SchemaBinding,
                outcome: StageOutcome::Failed,
                detail: format!("载体方言不是 {JSON_SCHEMA_DIALECT}（实际 `{dialect}`）"),
            });
            return halted(value, stages, "Schema 绑定未通过");
        }
        stages.push(StageRecord {
            stage: ParseStage::SchemaBinding,
            outcome: StageOutcome::Completed,
            detail: format!("绑定 {}", reference_text(&binding.schema.reference())),
        });
        // 阶段 4：类型解析（收集 §7.2 六类问题，不在此判有效性）。
        let (type_outcome, detail, type_issues) =
            match (binding.root_type, binding.schema.type_registry()) {
                (Some(key), Ok(registry)) => {
                    match TypeResolver::new(&registry, &binding.schema.extension_definitions) {
                        Ok(resolver) => {
                            let found = resolver.check_object(key, value, "$");
                            (
                                StageOutcome::Completed,
                                format!("按根类型 `{key}` 解析，收集到 {} 个类型问题", found.len()),
                                found,
                            )
                        }
                        Err(error) => (StageOutcome::Failed, error.message, Vec::new()),
                    }
                }
                (None, Ok(_)) => (
                    StageOutcome::NotExecuted,
                    "未声明根类型，§7.2 的六类识别未执行".to_string(),
                    Vec::new(),
                ),
                (_, Err(error)) => (StageOutcome::Failed, error.message, Vec::new()),
            };
        stages.push(StageRecord {
            stage: ParseStage::TypeResolution,
            outcome: type_outcome,
            detail,
        });
        if type_outcome == StageOutcome::Failed {
            stages.push(StageRecord {
                stage: ParseStage::ReferencePreparation,
                outcome: StageOutcome::NotExecuted,
                detail: "类型解析失败，引用准备未执行".to_string(),
            });
            return ParsedModel {
                instance: value.clone(),
                schema_reference: Some(binding.schema.reference()),
                stages,
                type_issues,
                reference_candidates: Vec::new(),
            };
        }
        // 阶段 5：引用解析准备——只收集候选，可达性由 Reference 验证层判定。
        let mut candidates = Vec::new();
        collect_reference_candidates(value, "$", &mut candidates);
        stages.push(StageRecord {
            stage: ParseStage::ReferencePreparation,
            outcome: StageOutcome::Completed,
            detail: format!("收集到 {} 个引用候选", candidates.len()),
        });
        ParsedModel {
            instance: value.clone(),
            schema_reference: Some(binding.schema.reference()),
            stages,
            type_issues,
            reference_candidates: candidates,
        }
    }
}

/// 语法阶段失败的产物。
fn syntax_failed(detail: String) -> ParsedModel {
    ParsedModel {
        instance: Value::Null,
        schema_reference: None,
        stages: std::iter::once(StageRecord {
            stage: ParseStage::JsonSyntax,
            outcome: StageOutcome::Failed,
            detail,
        })
        .chain(rest_not_executed(
            ParseStage::BasicStructure,
            "JSON 语法未通过",
        ))
        .collect(),
        type_issues: Vec::new(),
        reference_candidates: Vec::new(),
    }
}

/// 阶段中断后的产物。
///
/// 已记录的阶段之后一律补成 [`StageOutcome::NotExecuted`]——**恒定五条留痕**是本类型的
/// 契约（见模块文档），缺记录会让调用方把「没跑」读成「没问题」。引用候选仍尽力收集，
/// 因为候选本身是可诊断事实，不依赖后续阶段是否执行。
fn halted(value: &Value, mut stages: Vec<StageRecord>, reason: &str) -> ParsedModel {
    for stage in ParseStage::ALL[stages.len()..].to_vec() {
        stages.push(StageRecord {
            stage,
            outcome: StageOutcome::NotExecuted,
            detail: reason.to_string(),
        });
    }
    let mut candidates = Vec::new();
    collect_reference_candidates(value, "$", &mut candidates);
    ParsedModel {
        instance: value.clone(),
        schema_reference: None,
        stages,
        type_issues: Vec::new(),
        reference_candidates: candidates,
    }
}

/// 从 `first` 起把剩余阶段记为未执行。
fn rest_not_executed(first: ParseStage, reason: &str) -> Vec<StageRecord> {
    ParseStage::ALL
        .into_iter()
        .filter(|stage| *stage >= first)
        .map(|stage| StageRecord {
            stage,
            outcome: StageOutcome::NotExecuted,
            detail: reason.to_string(),
        })
        .collect()
}

/// 引用文本（`schema://<id>?version=<标签>`，与 [`crate::resolver`] 的钉定语法同形）。
///
/// 不在 `modlattice-model::SchemaReference` 上加 `to_text`：F3 已 VERIFIED，该类型的
/// 契约表达是 `to_value()`；文本形态属于本 crate 的诊断与引用语法，归属此处。
fn reference_text(reference: &SchemaReference) -> String {
    format!(
        "schema://{}?version={}",
        reference.schema_id().to_text(),
        reference.version()
    )
}

/// JSON 形态名（诊断消息用）。
fn shape(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::{SchemaDefinition, SchemaIdentity, SchemaMetadata};
    use crate::types::{ConstraintKey, FieldDefinition, PrimitiveType, TypeDefinition, TypeRef};
    use serde_json::json;

    fn bound_schema() -> SchemaDefinition {
        let identity = SchemaIdentity::assign();
        let field = FieldDefinition::new(
            identity.schema_id(),
            "task",
            "title",
            "标题",
            TypeRef::base(PrimitiveType::String),
            true,
            "",
            Vec::<ConstraintKey>::new(),
        )
        .unwrap();
        let task = TypeDefinition::new(
            "task",
            PrimitiveType::Object,
            "任务",
            "",
            vec![field],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        SchemaDefinition::new(
            identity,
            SchemaMetadata::draft("任务结构", "", "1.0.0").unwrap(),
            "taskflow.task",
            vec![task],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            json!({
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {"title": {"type": "string"}},
            }),
        )
        .unwrap()
    }

    #[test]
    fn five_stages_are_always_recorded() {
        let parser = ModelParser::new();
        for case in [
            parser.parse_text("{ not json"),
            parser.parse_value(&json!(["a"])),
            parser.parse_value(&json!({"title": "ok"})),
        ] {
            let rendered: Vec<&str> = case.stages().iter().map(|r| r.stage.as_str()).collect();
            assert_eq!(rendered.len(), 5, "{rendered:?}");
            assert!(!case.is_validated(), "解析产物不得自称已验证");
        }
    }

    #[test]
    fn syntax_failure_stops_the_pipeline_and_names_the_reason() {
        let parsed = ModelParser::new().parse_text("{\"a\": }");
        let syntax = parsed.stage(ParseStage::JsonSyntax).unwrap();
        assert_eq!(syntax.outcome, StageOutcome::Failed);
        assert!(syntax.detail.contains("JSON 语法错误"));
        for stage in &ParseStage::ALL[1..] {
            assert_eq!(
                parsed.stage(*stage).unwrap().outcome,
                StageOutcome::NotExecuted,
                "{stage:?} 不得被记为已完成"
            );
        }
        assert!(!parsed.is_parsed());
        assert_eq!(parsed.instance(), &Value::Null);
    }

    #[test]
    fn non_object_root_fails_the_structure_stage() {
        let parsed = ModelParser::new().parse_value(&json!("裸字符串"));
        let structure = parsed.stage(ParseStage::BasicStructure).unwrap();
        assert_eq!(structure.outcome, StageOutcome::Failed);
        assert!(structure.detail.contains("string"));
        assert_eq!(
            parsed.stage(ParseStage::SchemaBinding).unwrap().outcome,
            StageOutcome::NotExecuted
        );
    }

    #[test]
    fn unbound_parsing_leaves_binding_type_and_reference_stages_unexecuted() {
        let parsed = ModelParser::new().parse_value(&json!({"title": "ok"}));
        assert_eq!(
            parsed.stage(ParseStage::SchemaBinding).unwrap().outcome,
            StageOutcome::NotExecuted
        );
        assert!(parsed.schema_reference().is_none());
        assert_eq!(parsed.instance()["title"], json!("ok"));
    }

    #[test]
    fn bound_parsing_binds_reference_and_collects_candidates() {
        let schema = bound_schema();
        let key = TypeKey::new("task").unwrap();
        let instance = json!({
            "title": "写方案",
            "contract": "schema://00000000-0000-4000-8000-000000000001?version=1.0.0"
        });
        let parsed = ModelParser::new()
            .parse_bound(&instance, &ParseBinding::new(&schema).with_root_type(&key));
        assert!(parsed.is_parsed(), "{:?}", parsed.stages());
        assert_eq!(parsed.schema_reference(), Some(&schema.reference()));
        assert_eq!(
            parsed.to_value()["schemaReference"],
            json!(reference_text(&schema.reference()))
        );
        assert_eq!(parsed.reference_candidates().len(), 1);
        assert_eq!(parsed.reference_candidates()[0].0, "$.contract");
        assert!(parsed.type_issues().is_empty());
    }

    #[test]
    fn type_problems_are_collected_but_not_turned_into_a_verdict() {
        let schema = bound_schema();
        let key = TypeKey::new("task").unwrap();
        let parsed = ModelParser::new().parse_bound(
            &json!({"estimate": 1}),
            &ParseBinding::new(&schema).with_root_type(&key),
        );
        let stage = parsed.stage(ParseStage::TypeResolution).unwrap();
        assert_eq!(stage.outcome, StageOutcome::Completed, "解析跑通≠没问题");
        assert!(
            parsed
                .type_issues()
                .iter()
                .any(|issue| issue.location.instance_path == "$.title"),
            "{:?}",
            parsed.type_issues()
        );
        // 引用准备仍然执行（阶段 4 完成即可继续）。
        assert!(parsed.is_parsed());
        // 摘要里明确写出未验证。
        assert_eq!(parsed.to_value()["validated"], json!(false));
    }

    #[test]
    fn missing_root_type_records_type_resolution_as_unexecuted() {
        let schema = bound_schema();
        let parsed =
            ModelParser::new().parse_bound(&json!({"title": "x"}), &ParseBinding::new(&schema));
        let stage = parsed.stage(ParseStage::TypeResolution).unwrap();
        assert_eq!(stage.outcome, StageOutcome::NotExecuted);
        assert_eq!(
            parsed
                .stage(ParseStage::ReferencePreparation)
                .unwrap()
                .outcome,
            StageOutcome::Completed
        );
    }

    #[test]
    fn stage_vocabulary_is_stable_and_ordered() {
        let rendered: Vec<&str> = ParseStage::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            rendered,
            vec![
                "JSON_SYNTAX",
                "BASIC_STRUCTURE",
                "SCHEMA_BINDING",
                "TYPE_RESOLUTION",
                "REFERENCE_PREPARATION"
            ]
        );
    }

    #[test]
    fn halting_point_is_reported_for_the_caller() {
        let parsed = ModelParser::new().parse_value(&json!([1]));
        assert_eq!(
            parsed.halted_at().unwrap().stage,
            ParseStage::BasicStructure
        );
    }
}
