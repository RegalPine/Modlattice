//! 验证引擎（MLT-IMPL-05 §9.1 四层 + §9.3 可追溯）。
//!
//! ## 四层与状态
//!
//! [`ValidationEngine::validate`] 依次执行 `Syntax → Structural → Semantic → Reference`，
//! 每层产出一条 [`LayerResult`]，整体状态由四层聚合推导。§9.1 的两条硬要求因此成为可测性质：
//!
//! 1. **每层都必须有明确执行状态**：结果里恒定四条层记录，没跑的层是 `NOT_EXECUTED`
//!    而不是被省略（省略会让调用方误读为「无问题」）；
//! 2. **结构通过 ≠ 模型有效**：`Structural` 单独 `PASSED` 时，只要 `Semantic` 或
//!    `Reference` 未执行，整体就是 `PARTIAL` 而非 `PASSED`。
//!
//! ## 「执行数」与「跳过数」分离
//!
//! [`Tally`] 是本模块的记账核心：一个检查只有在**真的判定过**时才计入 `executed`，
//! 目标节点定位不到、委托规则未登记、阶段 1 不可判定的约束（如 `Pattern` 需要正则引擎）
//! 一律进 `skipped` 并留一条说明。因此「未执行的检查不得记为通过」（§9.2）不需要在各处
//! 小心维护，而是由两条推导规则保证：`executed == 0 → NOT_EXECUTED`、
//! `executed > 0 && skipped > 0 → PARTIAL`。
//!
//! ## 引擎可替换
//!
//! 结构层依赖 [`SchemaValidator`] trait 而非 `jsonschema`（MLT-ADR-003）；语义与引用层依赖
//! [`ValidationRuleSet`] 与 [`ReferenceResolver`] 两个端口。因此装配层可以只换实现、
//! 不改本引擎（`tests/validator_engine_substitution.rs` 用第二实现证明）。
//!
//! ## 引用文本从哪来
//!
//! 阶段 1 采用**扫描**：遍历实例里形如 `<scheme>://…` 的字符串按引用处理。
//! 与「由 Schema 声明哪些字段是引用」相比这是弱一点的契约，但零配置且不漏报；
//! 声明式引用标注随流式校验一起列入 P1（RISK-LEDGER）。

use std::sync::Arc;

use modlattice_kernel::{ModelId, RevisionId, Timestamp, WorkspaceId};
use serde_json::Value;

use crate::error::{SchemaFailure, SchemaResult};
use crate::resolver::{
    ReferenceOutcome, ReferenceProblem, ReferenceRequest, ReferenceResolver, TypeResolver,
    collect_reference_candidates, parse_reference,
};
use crate::text::validate_property_key;
use crate::types::{ConstraintDefinition, ConstraintKind, ConstraintTarget, MachineCheckable};
use crate::validation::{
    EvaluationStrategy, IssueLocation, LayerResult, SchemaValidator, Severity, ValidationIssue,
    ValidationLayer, ValidationResult, ValidationRuleSet, ValidationStatus,
    normalize_instance_path,
};

/// 缺失属性的哨兵值（委托规则需要一个可读节点，而不能拿到 `None` 自己发明默认）。
const NO_VALUE: &Value = &Value::Null;

/// 一次验证的输入。
#[derive(Debug)]
pub struct ValidationRequest<'a> {
    /// 被验证的模型身份。
    pub model_id: ModelId,
    /// 被验证的**具体修订**（§9.2 要求结果绑定 Revision，不接受「最新版本」）。
    pub revision_id: RevisionId,
    /// 依据的 Schema 定义。
    pub schema: &'a crate::definition::SchemaDefinition,
    /// 实例内容。
    pub instance: &'a Value,
    /// 实例对应的根类型键；缺省时跳过声明类型级检查（结构仍由载体判定）。
    pub root_type: Option<crate::types::TypeKey>,
    /// 开始时间。
    pub started_at: Timestamp,
}

impl<'a> ValidationRequest<'a> {
    /// 构造一次验证输入。
    pub fn new(
        model_id: ModelId,
        revision_id: RevisionId,
        schema: &'a crate::definition::SchemaDefinition,
        instance: &'a Value,
        started_at: Timestamp,
    ) -> Self {
        Self {
            model_id,
            revision_id,
            schema,
            instance,
            root_type: None,
            started_at,
        }
    }

    /// 指定根类型（启用 §7.2 的声明类型级检查）。
    pub fn with_root_type(mut self, key: crate::types::TypeKey) -> Self {
        self.root_type = Some(key);
        self
    }
}

/// 四层验证引擎。
#[derive(Clone)]
pub struct ValidationEngine {
    validator: Arc<dyn SchemaValidator>,
    rules: ValidationRuleSet,
    references: Option<Arc<dyn ReferenceResolver>>,
    actor_workspace: Option<WorkspaceId>,
}

impl core::fmt::Debug for ValidationEngine {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ValidationEngine")
            .field("engine", &self.validator.engine())
            .field("rules", &self.rules.len())
            .field("reference_resolver", &self.references.is_some())
            .field("actor_workspace", &self.actor_workspace)
            .finish()
    }
}

impl ValidationEngine {
    /// 绑定结构校验引擎。
    pub fn new(validator: Arc<dyn SchemaValidator>) -> Self {
        Self {
            validator,
            rules: ValidationRuleSet::new(),
            references: None,
            actor_workspace: None,
        }
    }

    /// 注册语义/引用规则集合。
    pub fn with_rules(mut self, rules: ValidationRuleSet) -> Self {
        self.rules = rules;
        self
    }

    /// 注入引用解析器（不注入则 Reference 层记 `NOT_EXECUTED`，**不是** 记通过）。
    pub fn with_reference_resolver(mut self, resolver: Arc<dyn ReferenceResolver>) -> Self {
        self.references = Some(resolver);
        self
    }

    /// 声明调用方 Workspace（跨 Workspace 判定的输入，缺省不参与该问判定）。
    pub fn with_actor_workspace(mut self, workspace: WorkspaceId) -> Self {
        self.actor_workspace = Some(workspace);
        self
    }

    /// 当前结构引擎标识（进 Evidence）。
    pub fn engine_id(&self) -> &'static str {
        self.validator.engine()
    }

    /// 是否已注入引用解析器。
    pub fn has_reference_resolver(&self) -> bool {
        self.references.is_some()
    }

    /// 执行四层验证。
    ///
    /// 不因单层问题提前返回：四层是**相互独立的事实**，一次调用要给出完整清单
    /// （§9.1「不能因结构验证通过就宣称模型有效」的反面同样成立——结构失败也要看到语义结论）。
    pub fn validate(&self, request: &ValidationRequest<'_>) -> SchemaResult<ValidationResult> {
        let carrier = &request.schema.json_schema;
        let layers = [
            run_syntax(request),
            self.run_structural(carrier, request),
            self.run_semantic(request),
            self.run_reference(request),
        ];
        let mut builder = ValidationResult::builder(
            request.model_id,
            request.revision_id,
            request.schema.reference(),
            request.started_at,
        );
        for layer in layers {
            builder = builder.layer(layer);
        }
        builder.completed_at(Timestamp::now_utc()).finish()
    }

    /// Structural 层：JSON Schema 载体 + 声明类型级识别（§7.2 六类）。
    fn run_structural(&self, carrier: &Value, request: &ValidationRequest<'_>) -> LayerResult {
        let layer = ValidationLayer::Structural;
        let mut tally = Tally::default();
        if let Err(error) = self.validator.prepare(carrier) {
            // 载体不可用是「结论不完整」，不是「实例有问题」。
            return LayerResult::not_executed(layer, &error.message);
        }
        tally.executed += 1;
        for failure in self.validator.collect(carrier, request.instance) {
            let mut location =
                IssueLocation::instance(&normalize_instance_path(&failure.instance_path));
            if let Some(schema_path) = &failure.schema_path {
                location = location.with_schema_path(schema_path);
            }
            tally.issues.push(ValidationIssue::from_failure(
                SchemaFailure::TypeMismatch,
                format!("[{}] {}", self.validator.engine(), failure.message),
                location,
                None,
            ));
        }
        let Some(key) = &request.root_type else {
            tally.skip("未声明根类型，§7.2 的六类识别未执行（仅载体判定）".to_string());
            return tally.into_layer(layer);
        };
        match request.schema.type_registry() {
            Ok(registry) => {
                match TypeResolver::new(&registry, &request.schema.extension_definitions) {
                    Ok(resolver) => {
                        tally.executed += 1;
                        tally
                            .issues
                            .extend(resolver.check_object(key, request.instance, "$"));
                    }
                    Err(error) => tally.skip(format!("类型规则标识不可用：{}", error.message)),
                }
            }
            Err(error) => tally.skip(format!("类型注册表不可构造：{}", error.message)),
        }
        tally.into_layer(layer)
    }

    /// Semantic 层：机器可判定约束 + 委托约束 + 应用层注册的语义规则。
    fn run_semantic(&self, request: &ValidationRequest<'_>) -> LayerResult {
        let layer = ValidationLayer::Semantic;
        let mut tally = Tally::default();
        for constraint in &request.schema.constraint_definitions {
            self.apply_constraint(constraint, request, &mut tally);
        }
        // FailFast 命中后的剩余规则显式记为未执行，而不是静默丢弃。
        let mut stopped = false;
        for implementation in self.rules.for_layer(layer) {
            let definition = implementation.definition();
            let rule_id = definition.rule_id().to_string();
            if stopped {
                tally.skip(format!("规则 `{rule_id}` 因 FailFast 提前命中未执行"));
                continue;
            }
            if !implementation.is_executable() {
                tally.skip(format!("规则 `{rule_id}` 声明自身不可执行"));
                continue;
            }
            tally.executed += 1;
            let issues = implementation.evaluate(request.instance, "$");
            let blocking = issues.iter().any(|issue| issue.severity == Severity::Error);
            tally.issues.extend(issues);
            if blocking && definition.evaluation == EvaluationStrategy::FailFast {
                stopped = true;
            }
        }
        tally.into_layer(layer)
    }

    /// 判定一条约束（§9.3 六要素在此全部落到 issue 上）。
    fn apply_constraint(
        &self,
        constraint: &ConstraintDefinition,
        request: &ValidationRequest<'_>,
        tally: &mut Tally,
    ) {
        let key = constraint.key().as_str();
        let rule = Some(constraint.rule.clone());
        match &constraint.kind {
            ConstraintKind::Delegated { rule: identity, .. } => {
                let Some(implementation) = self.rules.find(&identity.rule_id) else {
                    tally.skip(format!(
                        "约束 `{key}` 委托的规则 `{}` 未登记，无法判定",
                        identity.rule_id
                    ));
                    return;
                };
                if !implementation.is_executable() {
                    tally.skip(format!(
                        "约束 `{key}` 的委托规则 `{}` 不可执行",
                        identity.rule_id
                    ));
                    return;
                }
                let (path, node) = match locate(constraint, request) {
                    Located::Node(path, node) => (path, node),
                    Located::Absent(path) => (path, NO_VALUE),
                    Located::Unlocatable(reason) => {
                        tally.skip(format!("约束 `{key}` 定位不到实例节点：{reason}"));
                        return;
                    }
                };
                tally.executed += 1;
                for issue in implementation.evaluate(node, &path) {
                    // 委托规则的产出以**约束声明**的严重度与规则锚点为准，
                    // 否则同一个规则被两条约束复用时结论会互相污染。
                    tally.issues.push(
                        issue
                            .with_severity(constraint.severity)
                            .with_rule_reference(rule.clone()),
                    );
                }
            }
            ConstraintKind::MachineCheckable(machine) => {
                let (path, node) = match locate(constraint, request) {
                    Located::Node(path, node) => (path, node),
                    // 字段不存在：可选字段无值可判，按「已判定、不违反」处理。
                    Located::Absent(_) => {
                        tally.executed += 1;
                        return;
                    }
                    Located::Unlocatable(reason) => {
                        tally.skip(format!("约束 `{key}` 定位不到实例节点：{reason}"));
                        return;
                    }
                };
                match evaluate_machine(machine, node) {
                    MachineOutcome::Satisfied => tally.executed += 1,
                    MachineOutcome::Violated(detail) => {
                        tally.executed += 1;
                        tally.issues.push(ValidationIssue::new(
                            modlattice_kernel::error::code::BUSINESS_RULE_VIOLATION.to_string(),
                            constraint.severity,
                            format!("约束 `{key}` 未满足：{detail}"),
                            IssueLocation::instance(&path),
                            rule,
                        ));
                    }
                    MachineOutcome::Inexecutable(reason) => {
                        tally.skip(format!("约束 `{key}` 在本阶段不可判定：{reason}"));
                    }
                }
            }
        }
    }

    /// Reference 层：扫描实例引用文本并按注入的解析器判定五问。
    fn run_reference(&self, request: &ValidationRequest<'_>) -> LayerResult {
        let layer = ValidationLayer::Reference;
        let Some(resolver) = &self.references else {
            return LayerResult::not_executed(
                layer,
                "装配层未注入 ReferenceResolver，引用五问均未判定",
            );
        };
        let mut tally = Tally::default();
        // 扫描本身是一次已执行的检查（即使实例里没有引用文本）。
        tally.executed += 1;
        let mut found: Vec<(String, String)> = Vec::new();
        collect_reference_candidates(request.instance, "$", &mut found);
        for (path, text) in found {
            tally.executed += 1;
            let parsed = match parse_reference(&text) {
                Ok(parsed) => parsed,
                Err(error) => {
                    tally.issues.push(ValidationIssue::new(
                        error.code.to_string(),
                        Severity::Error,
                        format!("引用 `{text}` 不是钉定引用：{}", error.message),
                        IssueLocation::instance(&path),
                        None,
                    ));
                    continue;
                }
            };
            let mut ask = ReferenceRequest::new(parsed);
            if let Some(workspace) = self.actor_workspace {
                ask = ask.in_workspace(workspace);
            }
            match resolver.resolve(&ask) {
                ReferenceOutcome::Resolved(_) => {}
                ReferenceOutcome::Unresolvable(problem) => {
                    tally.issues.push(reference_issue(problem, &text, &path));
                }
            }
        }
        for implementation in self.rules.for_layer(layer) {
            let definition = implementation.definition();
            let rule_id = definition.rule_id().to_string();
            if !implementation.is_executable() {
                tally.skip(format!("引用规则 `{rule_id}` 不可执行"));
                continue;
            }
            tally.executed += 1;
            tally
                .issues
                .extend(implementation.evaluate(request.instance, "$"));
        }
        tally.into_layer(layer)
    }
}

/// 引擎对一条机器可判定约束的判定结果。
enum MachineOutcome {
    /// 已判定且不违反。
    Satisfied,
    /// 已判定并违反（附差在哪）。
    Violated(String),
    /// 阶段 1 不具备判定能力（必须落成未执行而不是通过）。
    Inexecutable(&'static str),
}

/// 约束目标在实例里的落点。
enum Located<'a> {
    /// 找到节点及其路径。
    Node(String, &'a Value),
    /// 宿主对象存在但该属性缺失（可选字段的常见情形）。
    Absent(String),
    /// 无法定位（原因用于未执行说明）。
    Unlocatable(String),
}

/// 按 §4 的约束目标定位实例节点。
///
/// 定位规则是确定性的、只依赖声明本身：
/// - `Type { key }`：`key` 等于根类型 → 根节点；否则取根下的同名属性；
/// - `Field { type_key, field_key }`：`type_key` 等于根类型 → `$.<field_key>`；
///   否则先取根下的同名对象再取其属性；
/// - `Relationship { .. }`：关系约束的实例载体布局（关系数组字段名等）在阶段 1 未标准化，
///   因此一律判为定位不到——**记未执行而不是判通过**。
fn locate<'a>(constraint: &ConstraintDefinition, request: &ValidationRequest<'a>) -> Located<'a> {
    let root_type = request.root_type.as_ref().map(|key| key.as_str());
    let root = match request.instance.as_object() {
        Some(map) => map,
        None => return Located::Unlocatable("实例根节点不是对象".to_string()),
    };
    match &constraint.target {
        ConstraintTarget::Type { key } => {
            if root_type == Some(key.as_str()) {
                return Located::Node("$".to_string(), request.instance);
            }
            match root.get(key) {
                Some(node) => Located::Node(format!("$.{key}"), node),
                None => Located::Unlocatable(format!("根下没有类型 `{key}` 对应的节点")),
            }
        }
        ConstraintTarget::Field {
            type_key,
            field_key,
        } => {
            let (base_path, holder) = if root_type == Some(type_key.as_str()) {
                ("$".to_string(), root)
            } else {
                match root.get(type_key).and_then(Value::as_object) {
                    Some(map) => (format!("$.{type_key}"), map),
                    None => {
                        return Located::Unlocatable(format!(
                            "根下没有类型 `{type_key}` 对应的对象"
                        ));
                    }
                }
            };
            match holder.get(field_key) {
                Some(node) => Located::Node(format!("{base_path}.{field_key}"), node),
                None => Located::Absent(format!("{base_path}.{field_key}")),
            }
        }
        ConstraintTarget::Relationship { key } => Located::Unlocatable(format!(
            "关系 `{key}` 的实例载体布局在阶段 1 未标准化（见模块文档）"
        )),
    }
}

/// 判定机器可约束。
///
/// 形态不符（比如给数值字段声明了文本长度）不在这里报错：那是 Structural 层的事实，
/// 重复报告会污染结论，因此这类情况按「已判定、不违反」返回。
fn evaluate_machine(machine: &MachineCheckable, value: &Value) -> MachineOutcome {
    match machine {
        MachineCheckable::TextLength { min, max } => {
            let Some(text) = value.as_str() else {
                return MachineOutcome::Satisfied;
            };
            let chars = text.chars().count();
            if chars < *min {
                MachineOutcome::Violated(format!("长度 {chars} 小于下界 {min}"))
            } else if chars > *max {
                MachineOutcome::Violated(format!("长度 {chars} 超过上界 {max}"))
            } else {
                MachineOutcome::Satisfied
            }
        }
        MachineCheckable::NumericRange { min, max } => {
            let Some(number) = value.as_f64() else {
                return MachineOutcome::Satisfied;
            };
            if number < *min {
                MachineOutcome::Violated(format!("{number} 小于下界 {min}"))
            } else if number > *max {
                MachineOutcome::Violated(format!("{number} 超过上界 {max}"))
            } else {
                MachineOutcome::Satisfied
            }
        }
        MachineCheckable::DateTimeRange { min, max } => {
            let Some(text) = value.as_str() else {
                return MachineOutcome::Satisfied;
            };
            let Ok(moment) = Timestamp::parse_rfc3339(text) else {
                return MachineOutcome::Satisfied;
            };
            for (label, bound, lower) in [("下界", min, true), ("上界", max, false)] {
                if bound.is_empty() {
                    continue;
                }
                let Ok(edge) = Timestamp::parse_rfc3339(bound) else {
                    return MachineOutcome::Inexecutable("边界文本不是合法 RFC 3339");
                };
                let crossed = if lower { moment < edge } else { moment > edge };
                if crossed {
                    return MachineOutcome::Violated(format!("{text} 超出时间{label} {bound}"));
                }
            }
            MachineOutcome::Satisfied
        }
        MachineCheckable::AllowedValues { values } => {
            let text = match value {
                Value::String(inner) => inner.clone(),
                other => other.to_string(),
            };
            if values.iter().any(|allowed| allowed == &text) {
                MachineOutcome::Satisfied
            } else {
                MachineOutcome::Violated(format!("`{text}` 不在白名单 {values:?} 内"))
            }
        }
        // 正则在阶段 1 由 JSON Schema 载体的 `pattern` 承担；本 crate 不引正则依赖。
        MachineCheckable::Pattern { .. } => {
            MachineOutcome::Inexecutable("阶段 1 未内置正则引擎，请改用载体的 pattern")
        }
    }
}

/// 把 §8 的未通过判定转成带定位的问题。
///
/// 「类别不支持」是 `WARNING`（阶段 1 的已知范围，不是模型的错），其余四类都是 `ERROR`：
/// 不存在的目标、版本不匹配、越权与成环都会让后续结论失去依据。
fn reference_issue(problem: ReferenceProblem, text: &str, path: &str) -> ValidationIssue {
    let severity = if problem == ReferenceProblem::UnsupportedKind {
        Severity::Warning
    } else {
        Severity::Error
    };
    let error = problem.error(text);
    ValidationIssue::new(
        error.code.to_string(),
        severity,
        error.message,
        IssueLocation::instance(path),
        None,
    )
}

/// 单层执行台账（见模块文档「执行数与跳过数分离」）。
#[derive(Default)]
struct Tally {
    executed: usize,
    skipped: Vec<String>,
    issues: Vec<ValidationIssue>,
}

impl Tally {
    /// 记一次未执行（原因在收敛时转成 INFO 说明）。
    fn skip(&mut self, reason: String) {
        self.skipped.push(reason);
    }

    /// 收敛为层结果。
    ///
    /// 推导规则（唯一入口，因此「未执行」不可能被写成「通过」）：
    /// - `executed == 0` → `NOT_EXECUTED`（`executed_checks` 保持 0）；
    /// - 含 `ERROR` 问题 → `FAILED`；
    /// - 有跳过项 → `PARTIAL`；
    /// - 其余 → `PASSED`。
    fn into_layer(self, layer: ValidationLayer) -> LayerResult {
        let skipped = &self.skipped;
        let mut issues = Vec::with_capacity(self.issues.len() + skipped.len());
        for reason in skipped {
            issues.push(ValidationIssue::new(
                modlattice_kernel::error::code::RESOURCE_UNAVAILABLE.to_string(),
                Severity::Info,
                format!("未执行的检查：{reason}"),
                IssueLocation::instance("$"),
                None,
            ));
        }
        issues.extend(self.issues);
        if self.executed == 0 {
            let reason = skipped
                .first()
                .cloned()
                .unwrap_or_else(|| "本层没有可执行的检查".to_string());
            issues.push(ValidationIssue::new(
                modlattice_kernel::error::code::RESOURCE_UNAVAILABLE.to_string(),
                Severity::Error,
                format!("{layer} 层未执行：{reason}"),
                IssueLocation::instance("$"),
                None,
            ));
            return LayerResult {
                layer,
                status: ValidationStatus::NotExecuted,
                executed_checks: 0,
                issues,
            };
        }
        let status = if issues.iter().any(|issue| issue.severity == Severity::Error) {
            ValidationStatus::Failed
        } else if skipped.is_empty() {
            ValidationStatus::Passed
        } else {
            ValidationStatus::Partial
        };
        LayerResult {
            layer,
            status,
            executed_checks: self.executed,
            issues,
        }
    }
}

/// Syntax 层：实例必须是对象，且属性键必须是本系统可用的标识。
///
/// JSON 语法本身在 Loader 就判掉了（进不来 `Value` 的文本不会到这），本层因此判的是
/// 「语法之后仍可判的结构前提」：根节点形态 + 键名可用性（含嵌套，深度不限）。
fn run_syntax(request: &ValidationRequest<'_>) -> LayerResult {
    let layer = ValidationLayer::Syntax;
    let mut tally = Tally::default();
    tally.executed += 1;
    if !request.instance.is_object() {
        tally.issues.push(ValidationIssue::from_failure(
            SchemaFailure::TypeMismatch,
            format!(
                "实例根节点应为 JSON 对象，实际是 {}",
                shape_of(request.instance)
            ),
            IssueLocation::instance("$"),
            None,
        ));
        return tally.into_layer(layer);
    }
    let mut keys = Vec::new();
    collect_keys(request.instance, &mut keys);
    tally.executed += keys.len();
    for (path, key) in keys {
        if let Err(error) = validate_property_key("InstanceKey", "key", &key) {
            tally.issues.push(ValidationIssue::new(
                error.code.to_string(),
                Severity::Error,
                format!("属性键 `{key}` 不可用作字段标识：{}", error.message),
                IssueLocation::instance(&path),
                None,
            ));
        }
    }
    tally.into_layer(layer)
}

/// 收集全部对象属性键（含嵌套）与其定位路径。
fn collect_keys(node: &Value, out: &mut Vec<(String, String)>) {
    match node {
        Value::Object(map) => {
            for (key, value) in map {
                out.push((format!("$.{key}"), key.clone()));
                collect_keys(value, out);
            }
        }
        Value::Array(items) => {
            for value in items {
                collect_keys(value, out);
            }
        }
        _ => {}
    }
}

/// JSON 值的形态名（错误消息用，避免打印整段内容）。
fn shape_of(value: &Value) -> &'static str {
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
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::{SchemaDefinition, SchemaIdentity, SchemaMetadata};
    use crate::types::{
        ConstraintKey, FieldDefinition, PrimitiveType, TypeDefinition, TypeKey, TypeRef,
    };
    use crate::validation::JsonSchemaValidator;
    use modlattice_kernel::{ModelId, RevisionId};
    use serde_json::json;

    fn carrier() -> Value {
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "properties": {
                "title": {"type": "string", "minLength": 1},
                "estimate": {"type": "integer"},
                "labels": {"type": "array", "items": {"type": "string"}},
                "owner": {"type": "string"}
            },
            "required": ["title"]
        })
    }

    /// 声明一个根类型 `task`：让根类型级检查与约束定位都有真实落点。
    fn task_type(schema_id: modlattice_kernel::SchemaId) -> TypeDefinition {
        let field = |key: &str, type_ref: TypeRef, required: bool| {
            FieldDefinition::new(
                schema_id,
                "task",
                key,
                key,
                type_ref,
                required,
                "",
                Vec::<ConstraintKey>::new(),
            )
            .unwrap()
        };
        TypeDefinition::new(
            "task",
            PrimitiveType::Object,
            "任务",
            "",
            vec![
                field("title", TypeRef::base(PrimitiveType::String), true),
                field("estimate", TypeRef::base(PrimitiveType::Integer), false),
                field(
                    "labels",
                    TypeRef::array(TypeRef::base(PrimitiveType::String)),
                    false,
                ),
                field("owner", TypeRef::base(PrimitiveType::String), false),
            ],
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap()
    }

    fn schema_with(constraints: Vec<ConstraintDefinition>) -> SchemaDefinition {
        let identity = SchemaIdentity::assign();
        let task = task_type(identity.schema_id());
        let mut definition = SchemaDefinition::new(
            identity,
            SchemaMetadata::draft("任务结构", "", "1.0.0").unwrap(),
            "taskflow.task",
            vec![task],
            Vec::new(),
            constraints,
            Vec::new(),
            carrier(),
        )
        .unwrap();
        definition.begin_validation().unwrap();
        definition
    }

    fn field_constraint(
        key: &str,
        field_key: &str,
        machine: MachineCheckable,
        severity: Severity,
    ) -> ConstraintDefinition {
        ConstraintDefinition::new(
            key,
            key,
            ConstraintTarget::Field {
                type_key: "task".to_string(),
                field_key: field_key.to_string(),
            },
            ConstraintKind::MachineCheckable(machine),
            "测试约束",
            severity,
            EvaluationStrategy::CollectAll,
            "rule.test.constraint",
            1,
        )
        .unwrap()
    }

    fn engine() -> ValidationEngine {
        ValidationEngine::new(Arc::new(JsonSchemaValidator::new()))
    }

    fn request<'a>(schema: &'a SchemaDefinition, instance: &'a Value) -> ValidationRequest<'a> {
        ValidationRequest::new(
            ModelId::generate(),
            RevisionId::generate(),
            schema,
            instance,
            Timestamp::now_utc(),
        )
        .with_root_type(TypeKey::new("task").unwrap())
    }

    #[test]
    fn every_layer_is_reported_even_when_nothing_was_declared() {
        let schema = schema_with(Vec::new());
        let instance = json!({"title": "写方案", "estimate": 3});
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        let rendered: Vec<(&str, &str)> = result
            .layer_results
            .iter()
            .map(|layer| (layer.layer.as_str(), layer.status.as_str()))
            .collect();
        assert_eq!(rendered.len(), 4, "{rendered:?}");
        assert_eq!(
            result.layer(ValidationLayer::Syntax).unwrap().status,
            ValidationStatus::Passed,
            "{rendered:?}"
        );
        assert_eq!(
            result.layer(ValidationLayer::Structural).unwrap().status,
            ValidationStatus::Passed,
            "{rendered:?}"
        );
        // 没注入引用解析器 → Reference 未执行；无约束无规则 → Semantic 未执行。
        assert_eq!(
            result.layer(ValidationLayer::Semantic).unwrap().status,
            ValidationStatus::NotExecuted,
            "{rendered:?}"
        );
        assert_eq!(
            result.layer(ValidationLayer::Reference).unwrap().status,
            ValidationStatus::NotExecuted,
            "{rendered:?}"
        );
        assert_eq!(result.status, ValidationStatus::Partial, "{rendered:?}");
        assert!(!result.is_passed());
        assert!(result.has_unexecuted_layer());
    }

    #[test]
    fn structural_pass_alone_never_claims_model_valid() {
        // 载体与类型都过、语义有约束且未违反，但引用层未执行 → 整体 PARTIAL。
        let schema = schema_with(vec![field_constraint(
            "c.range",
            "estimate",
            MachineCheckable::NumericRange {
                min: 0.0,
                max: 10.0,
            },
            Severity::Error,
        )]);
        let instance = json!({"title": "ok", "estimate": 5});
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        assert_eq!(
            result.layer(ValidationLayer::Structural).unwrap().status,
            ValidationStatus::Passed
        );
        let semantic = result.layer(ValidationLayer::Semantic).unwrap();
        assert_eq!(
            semantic.status,
            ValidationStatus::Passed,
            "{:?}",
            semantic.issues
        );
        assert_eq!(semantic.executed_checks, 1);
        assert_eq!(result.status, ValidationStatus::Partial);
    }

    #[test]
    fn machine_constraints_are_executed_and_located() {
        let schema = schema_with(vec![
            field_constraint(
                "c.title",
                "title",
                MachineCheckable::TextLength { min: 3, max: 8 },
                Severity::Error,
            ),
            field_constraint(
                "c.owner",
                "owner",
                MachineCheckable::AllowedValues {
                    values: vec!["alice".to_string()],
                },
                Severity::Warning,
            ),
        ]);
        let instance = json!({"title": "这是一个很长的标题名称", "estimate": 1});
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        let semantic = result.layer(ValidationLayer::Semantic).unwrap();
        assert_eq!(semantic.status, ValidationStatus::Failed);
        // 两条约束都判定过（缺失的可选 owner 同样算判定）。
        assert_eq!(semantic.executed_checks, 2, "{:?}", semantic.issues);
        let issue = semantic
            .issues
            .iter()
            .find(|issue| issue.severity == Severity::Error)
            .expect("长度越界必须报出");
        assert_eq!(issue.location.instance_path, "$.title");
        assert_eq!(
            issue.rule_reference.as_ref().unwrap().rule_id,
            "rule.test.constraint"
        );
        assert_eq!(
            issue.code,
            modlattice_kernel::error::code::BUSINESS_RULE_VIOLATION
        );
    }

    #[test]
    fn unexecutable_checks_are_recorded_not_passed() {
        // Pattern 需要正则引擎；声明了它就必须让 Semantic 层掉到 NOT_EXECUTED。
        let schema = schema_with(vec![field_constraint(
            "c.pattern",
            "title",
            MachineCheckable::Pattern {
                regex: "^[a-z]+$".to_string(),
            },
            Severity::Error,
        )]);
        let instance = json!({"title": "abc"});
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        let semantic = result.layer(ValidationLayer::Semantic).unwrap();
        assert_eq!(semantic.status, ValidationStatus::NotExecuted);
        assert_eq!(semantic.executed_checks, 0);
        assert!(
            semantic
                .issues
                .iter()
                .any(|issue| issue.message.contains("不可判定")),
            "{:?}",
            semantic.issues
        );

        // 委托规则未登记同样落到未执行。
        let delegated = ConstraintDefinition::new(
            "c.delegated",
            "委托",
            ConstraintTarget::Type {
                key: "task".to_string(),
            },
            ConstraintKind::Delegated {
                rule: crate::types::RuleIdentity::new("rule.missing", 1).unwrap(),
                params: json!({}),
            },
            "未登记的委托",
            Severity::Error,
            EvaluationStrategy::CollectAll,
            "rule.delegated",
            1,
        )
        .unwrap();
        let schema = schema_with(vec![delegated]);
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        let semantic = result.layer(ValidationLayer::Semantic).unwrap();
        assert_eq!(semantic.status, ValidationStatus::NotExecuted);
        assert_eq!(semantic.executed_checks, 0);
    }

    #[test]
    fn fail_fast_stops_the_layer_and_records_what_was_left() {
        use crate::validation::{RuleType, ValidationRule, rule_fn};
        let mut rules = ValidationRuleSet::new();
        let bad = ValidationRule::new(
            "rule.first",
            1,
            RuleType::DomainInvariant,
            Severity::Error,
            "总是失败",
            EvaluationStrategy::FailFast,
        )
        .unwrap();
        rules
            .register(rule_fn(bad, |_value, path| {
                vec![ValidationIssue::new(
                    modlattice_kernel::error::code::BUSINESS_RULE_VIOLATION.to_string(),
                    Severity::Error,
                    "命中",
                    IssueLocation::instance(path),
                    None,
                )]
            }))
            .unwrap();
        let good = ValidationRule::new(
            "rule.second",
            1,
            RuleType::DomainInvariant,
            Severity::Error,
            "不该被执行",
            EvaluationStrategy::CollectAll,
        )
        .unwrap();
        let marker = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = Arc::clone(&marker);
        rules
            .register(rule_fn(good, move |_value, _path| {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Vec::new()
            }))
            .unwrap();
        let schema = schema_with(Vec::new());
        let result = engine()
            .with_rules(rules)
            .validate(&request(&schema, &json!({"title": "ok"})))
            .unwrap();
        let semantic = result.layer(ValidationLayer::Semantic).unwrap();
        assert_eq!(semantic.status, ValidationStatus::Failed);
        assert_eq!(semantic.executed_checks, 1);
        assert_eq!(
            marker.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "FailFast 命中后的规则不得被执行"
        );
        assert!(
            semantic
                .issues
                .iter()
                .any(|issue| issue.message.contains("FailFast")),
            "{:?}",
            semantic.issues
        );
    }

    #[test]
    fn reference_layer_answers_the_five_questions() {
        use crate::resolver::{DirectoryEntry, DirectoryReferenceResolver, parse_reference};
        use modlattice_kernel::SchemaId;

        let schema = schema_with(Vec::new());
        let pinned = format!("schema://{}?version=1.0.0", SchemaId::generate().to_text());
        let missing = "schema://00000000-0000-4000-8000-000000000009?version=9.9.9";
        let instance = json!({
            "title": "ok",
            "contract": pinned.clone(),
            "ghost": missing,
            "prototype": "prototype://00000000-0000-4000-8000-00000000000a?version=1"
        });
        let parsed = parse_reference(&pinned).unwrap();
        let resolver =
            DirectoryReferenceResolver::new().with_entry(&parsed, DirectoryEntry::available(None));
        let result = engine()
            .with_reference_resolver(Arc::new(resolver))
            .validate(&request(&schema, &instance))
            .unwrap();
        let reference = result.layer(ValidationLayer::Reference).unwrap();
        assert_eq!(
            reference.status,
            ValidationStatus::Failed,
            "{:?}",
            reference.issues
        );
        assert_eq!(reference.executed_checks, 4, "扫描一次 + 三条引用");
        let not_found: Vec<&ValidationIssue> = reference
            .issues
            .iter()
            .filter(|issue| issue.code == modlattice_kernel::error::code::RESOURCE_NOT_FOUND)
            .collect();
        assert_eq!(not_found.len(), 1, "{:?}", reference.issues);
        assert_eq!(not_found[0].severity, Severity::Error);
        let unsupported = reference
            .issues
            .iter()
            .find(|issue| issue.message.contains("prototype"))
            .expect("不支持的类别必须留痕");
        assert_eq!(unsupported.severity, Severity::Warning);
    }

    #[test]
    fn syntax_layer_rejects_non_object_and_bad_keys() {
        let schema = schema_with(Vec::new());
        let array = json!(["a"]);
        let result = engine().validate(&request(&schema, &array)).unwrap();
        let syntax = result.layer(ValidationLayer::Syntax).unwrap();
        assert_eq!(syntax.status, ValidationStatus::Failed);
        assert!(syntax.issues[0].message.contains("array"));

        let odd = json!({"title": "ok", "带 空格": "x"});
        let result = engine().validate(&request(&schema, &odd)).unwrap();
        let syntax = result.layer(ValidationLayer::Syntax).unwrap();
        assert_eq!(
            syntax.status,
            ValidationStatus::Failed,
            "{:?}",
            syntax.issues
        );
        assert!(
            syntax
                .issues
                .iter()
                .any(|issue| issue.location.instance_path == "$.带 空格"),
            "{:?}",
            syntax.issues
        );
    }

    #[test]
    fn type_level_issues_carry_the_field_identity_into_structural() {
        let schema = schema_with(Vec::new());
        // 缺必填 title：载体的 required 与 §5.2 的字段身份都要出现。
        let instance = json!({"estimate": 1});
        let result = engine().validate(&request(&schema, &instance)).unwrap();
        let structural = result.layer(ValidationLayer::Structural).unwrap();
        assert_eq!(structural.status, ValidationStatus::Failed);
        assert_eq!(structural.executed_checks, 2, "载体一次 + 根类型一次");
        let typed = structural
            .issues
            .iter()
            .find(|issue| issue.location.field_identity.is_some())
            .expect("类型层问题必须带字段身份");
        assert_eq!(typed.location.instance_path, "$.title");
        assert_eq!(
            typed.code,
            modlattice_kernel::error::code::SCHEMA_VALIDATION_FAILED
        );
        assert!(typed.rule_reference.is_some());
    }

    #[test]
    fn missing_root_type_leaves_the_declared_type_check_unexecuted() {
        let schema = schema_with(Vec::new());
        let instance = json!({"estimate": 1});
        let bare = ValidationRequest::new(
            ModelId::generate(),
            RevisionId::generate(),
            &schema,
            &instance,
            Timestamp::now_utc(),
        );
        let result = engine().validate(&bare).unwrap();
        let structural = result.layer(ValidationLayer::Structural).unwrap();
        assert_eq!(structural.executed_checks, 1);
        // 状态优先级写死为「有 ERROR 先判 FAILED」（见 `Tally::into_layer`）：
        // 把已经查出的错误洗成 PARTIAL，调用方会读成「没查出问题」。
        assert_eq!(structural.status, ValidationStatus::Failed);
        // 未执行的那一项仍以 INFO 留痕，不因整体 FAILED 而丢失（§9.2）。
        assert!(
            structural
                .issues
                .iter()
                .any(|issue| issue.severity == Severity::Info
                    && issue.message.contains("未执行的检查")),
            "{:?}",
            structural.issues
        );
    }
}
