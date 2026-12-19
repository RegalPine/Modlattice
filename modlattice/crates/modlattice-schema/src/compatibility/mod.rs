//! 兼容性判定与迁移（MLT-IMPL-05 §11）。
//!
//! ## 四值与「UNKNOWN 不算兼容」
//!
//! §11 给出 `BACKWARD / FORWARD / BREAKING / UNKNOWN` 四类判定，并明确 **UNKNOWN 不得被
//! 当作兼容**。本模块因此把「判不出来」建成一等公民：任何无法确定方向的变化（载体里
//! 出现我们不做语义推断的关键字改动、约束形态被替换、扩展载荷变化等）都会累积成
//! `unknown_reasons`，只要它非空，结论就是 [`CompatibilityLevel::Unknown`]——
//! **而不是退化成 `BACKWARD`**。这条纪律由 `tests/compatibility_and_migration.rs` 锁定。
//!
//! ## 方向定义（写死，避免各人口径漂移）
//!
//! - `BACKWARD`：按旧 Schema 产出的实例在新 Schema 下仍有效（新契约接受旧数据）；
//! - `FORWARD`：按新 Schema 产出的实例在旧 Schema 下仍有效（旧契约接受新数据）；
//! - 两个方向都不破坏 → 报 `BACKWARD` 并标记 [`CompatibilityAssessment::is_bidirectional`]；
//! - 两个方向都被破坏 → `BREAKING`。
//!
//! ## 迁移五要素与「不覆盖原修订」
//!
//! §11 要求迁移记录五个要素：Source Schema / Target Schema / Migration Rule /
//! Migration Version / Migration Result，并且**迁移产出新修订、不改写原修订**。
//! [`MigrationPlan::apply`] 因此只接受 `&ModelRevision`（`modlattice-model` 的修订创建后
//! 字段私有、无 setter），返回一条全新的 `ModelRevision`；原修订在类型层就无法被改写。

use modlattice_kernel::{ActorId, ContentDigest, RevisionId, Timestamp};
use modlattice_model::{AuditStamp, ModelContent, ModelRevision, SchemaReference};
use serde_json::{Value, json};

use crate::definition::SchemaDefinition;
use crate::error::{SchemaFailure, SchemaResult};
use crate::types::{
    ConstraintDefinition, ConstraintKind, ExtensionDefinition, MachineCheckable,
    RelationshipDefinition, RelationshipKind, RuleIdentity, TypeDefinition,
};

/// 兼容性判定结论（§11 四值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CompatibilityLevel {
    /// 向后兼容：旧实例在新 Schema 下仍有效。
    Backward,
    /// 向前兼容：新实例在旧 Schema 下仍有效。
    Forward,
    /// 破坏性变更。
    Breaking,
    /// 无法判定（**不得视为兼容**）。
    Unknown,
}

impl CompatibilityLevel {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            CompatibilityLevel::Backward => "BACKWARD",
            CompatibilityLevel::Forward => "FORWARD",
            CompatibilityLevel::Breaking => "BREAKING",
            CompatibilityLevel::Unknown => "UNKNOWN",
        }
    }

    /// 词表（供测试断言未增删）。
    pub const ALL: [CompatibilityLevel; 4] = [
        CompatibilityLevel::Backward,
        CompatibilityLevel::Forward,
        CompatibilityLevel::Breaking,
        CompatibilityLevel::Unknown,
    ];

    /// 是否可当作兼容使用（§11：UNKNOWN 与 BREAKING 都不行）。
    pub fn is_compatible(self) -> bool {
        matches!(
            self,
            CompatibilityLevel::Backward | CompatibilityLevel::Forward
        )
    }
}

/// 变更发生的部位。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeAspect {
    /// 类型定义本身。
    TypeDefinition,
    /// 类型字段。
    Field,
    /// 枚举候选值。
    EnumValue,
    /// 约束定义。
    Constraint,
    /// 关系定义。
    Relationship,
    /// 扩展定义。
    Extension,
    /// JSON Schema 载体。
    Carrier,
}

impl ChangeAspect {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeAspect::TypeDefinition => "TYPE_DEFINITION",
            ChangeAspect::Field => "FIELD",
            ChangeAspect::EnumValue => "ENUM_VALUE",
            ChangeAspect::Constraint => "CONSTRAINT",
            ChangeAspect::Relationship => "RELATIONSHIP",
            ChangeAspect::Extension => "EXTENSION",
            ChangeAspect::Carrier => "CARRIER",
        }
    }
}

/// 变更对契约的作用方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChangeEffect {
    /// 新增内容（新契约更宽松/产出更多内容）。
    Additive,
    /// 删除内容（旧数据可能引用被删对象）。
    Removing,
    /// 收紧要求。
    Tightening,
    /// 放宽要求。
    Loosening,
    /// 替换（同位置换语义，两个方向都破坏）。
    Replacement,
    /// 纯文档性改动，不影响判定。
    Neutral,
    /// 无法确定方向（累积成 UNKNOWN）。
    Indeterminate,
}

/// 一条变更明细。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaChange {
    /// 部位。
    pub aspect: ChangeAspect,
    /// 受影响对象（键或路径）。
    pub subject: String,
    /// 作用方向。
    pub effect: ChangeEffect,
    /// 说明。
    pub detail: String,
}

/// 一次兼容性判定结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatibilityAssessment {
    /// 结论。
    pub level: CompatibilityLevel,
    /// 变更明细（按发现顺序，稳定可复现）。
    pub changes: Vec<SchemaChange>,
    /// 导致 UNKNOWN 的原因清单。
    pub unknown_reasons: Vec<String>,
}

impl CompatibilityAssessment {
    /// 是否可当作兼容使用。
    pub fn is_compatible(&self) -> bool {
        self.level.is_compatible()
    }

    /// 两个方向都不破坏。
    pub fn is_bidirectional(&self) -> bool {
        self.level == CompatibilityLevel::Backward
            && !self
                .changes
                .iter()
                .any(|change| breaks_forward(change.effect) || breaks_backward(change.effect))
    }

    /// 破坏性变更明细。
    pub fn breaking_changes(&self) -> Vec<&SchemaChange> {
        self.changes
            .iter()
            .filter(|change| {
                breaks_backward(change.effect) && breaks_forward(change.effect)
                    || change.effect == ChangeEffect::Replacement
            })
            .collect()
    }

    /// 结构化摘要（进 ValidationResult 附件与迁移记录）。
    pub fn to_value(&self) -> Value {
        json!({
            "level": self.level.as_str(),
            "changes": self.changes.iter().map(|change| json!({
                "aspect": change.aspect.as_str(),
                "subject": change.subject,
                "effect": format!("{:?}", change.effect),
                "detail": change.detail,
            })).collect::<Vec<Value>>(),
            "unknownReasons": self.unknown_reasons,
        })
    }
}

/// 该作用方向是否让旧实例失效。
fn breaks_backward(effect: ChangeEffect) -> bool {
    matches!(
        effect,
        ChangeEffect::Removing | ChangeEffect::Tightening | ChangeEffect::Replacement
    )
}

/// 该作用方向是否让新实例在旧契约下失效。
fn breaks_forward(effect: ChangeEffect) -> bool {
    matches!(
        effect,
        ChangeEffect::Additive | ChangeEffect::Loosening | ChangeEffect::Replacement
    )
}

/// 判定两份 Schema 定义的兼容性（§11）。
///
/// 身份不同的两份定义**不做推断**：跨 Schema 的字段相似性不代表契约演进关系，
/// 把它当成兼容性会掩盖「换了一份完全不同的定义」这一事实。
pub fn assess(source: &SchemaDefinition, target: &SchemaDefinition) -> CompatibilityAssessment {
    if source.schema_id() != target.schema_id() {
        return CompatibilityAssessment {
            level: CompatibilityLevel::Unknown,
            changes: Vec::new(),
            unknown_reasons: vec![format!(
                "两侧不是同一 Schema（`{}` vs `{}`），不推断兼容性",
                source.identity().to_text(),
                target.identity().to_text()
            )],
        };
    }
    let mut changes: Vec<SchemaChange> = Vec::new();
    diff_types(
        &source.type_definitions,
        &target.type_definitions,
        &mut changes,
    );
    diff_constraints(
        &source.constraint_definitions,
        &target.constraint_definitions,
        &mut changes,
    );
    diff_relationships(
        &source.relationship_definitions,
        &target.relationship_definitions,
        &mut changes,
    );
    diff_extensions(
        &source.extension_definitions,
        &target.extension_definitions,
        &mut changes,
    );
    diff_carrier(&source.json_schema, &target.json_schema, &mut changes);
    let unknown_reasons: Vec<String> = changes
        .iter()
        .filter(|change| change.effect == ChangeEffect::Indeterminate)
        .map(|change| {
            format!(
                "{} {}：{}",
                change.aspect.as_str(),
                change.subject,
                change.detail
            )
        })
        .collect();
    let level = if !unknown_reasons.is_empty() {
        CompatibilityLevel::Unknown
    } else {
        let backward = changes.iter().any(|c| breaks_backward(c.effect));
        let forward = changes.iter().any(|c| breaks_forward(c.effect));
        match (backward, forward) {
            (true, true) => CompatibilityLevel::Breaking,
            (true, false) => CompatibilityLevel::Forward,
            (false, true) => CompatibilityLevel::Backward,
            (false, false) => CompatibilityLevel::Backward,
        }
    };
    CompatibilityAssessment {
        level,
        changes,
        unknown_reasons,
    }
}

fn change(
    aspect: ChangeAspect,
    subject: String,
    effect: ChangeEffect,
    detail: impl Into<String>,
) -> SchemaChange {
    SchemaChange {
        aspect,
        subject,
        effect,
        detail: detail.into(),
    }
}

/// 类型定义差异（含字段、枚举候选、元素类型与引用目标）。
fn diff_types(source: &[TypeDefinition], target: &[TypeDefinition], out: &mut Vec<SchemaChange>) {
    let source_keys: Vec<&str> = source.iter().map(|d| d.key().as_str()).collect();
    let target_keys: Vec<&str> = target.iter().map(|d| d.key().as_str()).collect();
    for key in source_keys.iter().filter(|k| !target_keys.contains(k)) {
        out.push(change(
            ChangeAspect::TypeDefinition,
            (*key).to_string(),
            ChangeEffect::Removing,
            "目标 Schema 已删除该类型",
        ));
    }
    for key in target_keys.iter().filter(|k| !source_keys.contains(k)) {
        out.push(change(
            ChangeAspect::TypeDefinition,
            (*key).to_string(),
            ChangeEffect::Additive,
            "目标 Schema 新增了类型",
        ));
    }
    for old in source
        .iter()
        .filter(|d| target_keys.contains(&d.key().as_str()))
    {
        let Some(new) = target
            .iter()
            .find(|d| d.key().as_str() == old.key().as_str())
        else {
            continue;
        };
        let subject = old.key().as_str().to_string();
        if old.base != new.base {
            out.push(change(
                ChangeAspect::TypeDefinition,
                subject.clone(),
                ChangeEffect::Replacement,
                format!(
                    "基础类型由 `{}` 换成 `{}`",
                    old.base.as_str(),
                    new.base.as_str()
                ),
            ));
        }
        if old.name != new.name {
            out.push(change(
                ChangeAspect::TypeDefinition,
                subject.clone(),
                ChangeEffect::Neutral,
                "显示名称变化，不影响契约判定",
            ));
        }
        diff_fields(old, new, subject.clone(), out);
        for value in old
            .enum_values
            .iter()
            .filter(|v| !new.enum_values.iter().any(|n| n == *v))
        {
            out.push(change(
                ChangeAspect::EnumValue,
                format!("{subject}#{value}"),
                ChangeEffect::Tightening,
                "枚举候选值被移除，旧实例该值将不再合法",
            ));
        }
        for value in new
            .enum_values
            .iter()
            .filter(|v| !old.enum_values.iter().any(|o| o == *v))
        {
            out.push(change(
                ChangeAspect::EnumValue,
                format!("{subject}#{value}"),
                ChangeEffect::Additive,
                "枚举候选值新增，新实例可能产出旧契约不接受的值",
            ));
        }
        if old.element_type.as_ref().map(|t| t.describe())
            != new.element_type.as_ref().map(|t| t.describe())
        {
            out.push(change(
                ChangeAspect::TypeDefinition,
                format!("{subject}.elementType"),
                ChangeEffect::Replacement,
                format!(
                    "元素类型由 `{}` 变为 `{}`",
                    old.element_type
                        .as_ref()
                        .map_or_else(|| "无".to_string(), |t| t.describe()),
                    new.element_type
                        .as_ref()
                        .map_or_else(|| "无".to_string(), |t| t.describe())
                ),
            ));
        }
        if old.reference_target.as_ref().map(|t| t.as_str())
            != new.reference_target.as_ref().map(|t| t.as_str())
        {
            out.push(change(
                ChangeAspect::TypeDefinition,
                format!("{subject}.referenceTarget"),
                ChangeEffect::Replacement,
                "引用目标变化",
            ));
        }
    }
}

/// 字段差异（六要素里会影响契约的四项）。
fn diff_fields(
    old: &TypeDefinition,
    new: &TypeDefinition,
    subject: String,
    out: &mut Vec<SchemaChange>,
) {
    let old_keys: Vec<&str> = old.fields().iter().map(|f| f.key()).collect();
    let new_keys: Vec<&str> = new.fields().iter().map(|f| f.key()).collect();
    for key in old_keys.iter().filter(|k| !new_keys.contains(k)) {
        // 删除必填字段是双向破坏：新实例不再产出它，而旧契约要求它必须存在。
        let was_required = old.field(key).is_some_and(|field| field.required);
        out.push(change(
            ChangeAspect::Field,
            format!("{subject}.{key}"),
            if was_required {
                ChangeEffect::Replacement
            } else {
                ChangeEffect::Removing
            },
            if was_required {
                "必填字段被删除，两个方向的实例都可能失效"
            } else {
                "字段被删除，旧实例仍可能携带该属性"
            },
        ));
    }
    for key in new_keys.iter().filter(|k| !old_keys.contains(k)) {
        let Some(field) = new.field(key) else {
            continue;
        };
        // 新增必填字段会让旧实例缺字段；新增可选字段只影响新实例的输出。
        let effect = if field.required {
            ChangeEffect::Tightening
        } else {
            ChangeEffect::Additive
        };
        out.push(change(
            ChangeAspect::Field,
            format!("{subject}.{key}"),
            effect,
            format!("新增{}字段", if field.required { "必填" } else { "可选" }),
        ));
    }
    for old_field in old.fields().iter().filter(|f| new_keys.contains(&f.key())) {
        let Some(new_field) = new.field(old_field.key()) else {
            continue;
        };
        let path = format!("{subject}.{}", old_field.key());
        if old_field.type_ref.describe() != new_field.type_ref.describe() {
            out.push(change(
                ChangeAspect::Field,
                path.clone(),
                ChangeEffect::Replacement,
                format!(
                    "类型由 `{}` 变为 `{}`",
                    old_field.type_ref.describe(),
                    new_field.type_ref.describe()
                ),
            ));
        }
        if old_field.required != new_field.required {
            let effect = if new_field.required {
                ChangeEffect::Tightening
            } else {
                ChangeEffect::Loosening
            };
            out.push(change(
                ChangeAspect::Field,
                path.clone(),
                effect,
                format!(
                    "必填性由 {} 变为 {}",
                    old_field.required, new_field.required
                ),
            ));
        }
        let old_constraints: Vec<&str> = old_field.constraints.iter().map(|c| c.as_str()).collect();
        let new_constraints: Vec<&str> = new_field.constraints.iter().map(|c| c.as_str()).collect();
        for added in new_constraints
            .iter()
            .filter(|c| !old_constraints.contains(c))
        {
            out.push(change(
                ChangeAspect::Field,
                format!("{path}@{added}"),
                ChangeEffect::Tightening,
                "字段新增约束",
            ));
        }
        for removed in old_constraints
            .iter()
            .filter(|c| !new_constraints.contains(c))
        {
            out.push(change(
                ChangeAspect::Field,
                format!("{path}@{removed}"),
                ChangeEffect::Loosening,
                "字段约束被移除",
            ));
        }
    }
}

/// 约束差异：只在同一约束键上做形态比较，跨键的增删按松/紧处理。
fn diff_constraints(
    source: &[ConstraintDefinition],
    target: &[ConstraintDefinition],
    out: &mut Vec<SchemaChange>,
) {
    let source_keys: Vec<&str> = source.iter().map(|c| c.key().as_str()).collect();
    let target_keys: Vec<&str> = target.iter().map(|c| c.key().as_str()).collect();
    for key in target_keys.iter().filter(|k| !source_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Constraint,
            (*key).to_string(),
            ChangeEffect::Tightening,
            "新增约束，旧实例可能不满足",
        ));
    }
    for key in source_keys.iter().filter(|k| !target_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Constraint,
            (*key).to_string(),
            ChangeEffect::Loosening,
            "约束被移除，新契约不再要求旧实例满足它",
        ));
    }
    for old in source
        .iter()
        .filter(|c| target_keys.contains(&c.key().as_str()))
    {
        let Some(new) = target
            .iter()
            .find(|c| c.key().as_str() == old.key().as_str())
        else {
            continue;
        };
        let subject = old.key().as_str().to_string();
        if old.kind == new.kind {
            if old.severity != new.severity {
                out.push(change(
                    ChangeAspect::Constraint,
                    subject,
                    ChangeEffect::Indeterminate,
                    format!(
                        "严重度由 {:?} 变为 {:?}，影响是否阻断而非是否合法",
                        old.severity, new.severity
                    ),
                ));
            }
            continue;
        }
        match (&old.kind, &new.kind) {
            (ConstraintKind::MachineCheckable(a), ConstraintKind::MachineCheckable(b)) => {
                let effect = compare_machine(a, b);
                out.push(change(
                    ChangeAspect::Constraint,
                    subject,
                    effect,
                    format!("约束形态由 {a:?} 变为 {b:?}"),
                ));
            }
            (
                ConstraintKind::Delegated { rule: a, .. },
                ConstraintKind::Delegated { rule: b, .. },
            ) => {
                // 委托规则换了实现，引擎无法推断新旧规则的强弱关系。
                out.push(change(
                    ChangeAspect::Constraint,
                    subject,
                    ChangeEffect::Indeterminate,
                    format!("委托规则由 `{}` 换成 `{}`", a.rule_id, b.rule_id),
                ));
            }
            _ => out.push(change(
                ChangeAspect::Constraint,
                subject,
                ChangeEffect::Indeterminate,
                "约束在机器可判定与委托规则之间切换，方向不可推断",
            )),
        }
    }
}

/// 两个机器可判定约束之间的强弱推断。
fn compare_machine(old: &MachineCheckable, new: &MachineCheckable) -> ChangeEffect {
    use std::cmp::Ordering;
    match (old, new) {
        (
            MachineCheckable::TextLength {
                min: a_min,
                max: a_max,
            },
            MachineCheckable::TextLength {
                min: b_min,
                max: b_max,
            },
        ) => {
            let tighter = b_min > a_min || b_max < a_max;
            let looser = b_min < a_min || b_max > a_max;
            classify(tighter, looser)
        }
        (
            MachineCheckable::NumericRange {
                min: a_min,
                max: a_max,
            },
            MachineCheckable::NumericRange {
                min: b_min,
                max: b_max,
            },
        ) => {
            let tighter = b_min > a_min || b_max < a_max;
            let looser = b_min < a_min || b_max > a_max;
            classify(tighter, looser)
        }
        (
            MachineCheckable::AllowedValues { values: a },
            MachineCheckable::AllowedValues { values: b },
        ) => {
            let removed = a.iter().any(|v| !b.contains(v));
            let added = b.iter().any(|v| !a.contains(v));
            match (removed, added) {
                (true, true) => ChangeEffect::Replacement,
                (true, false) => ChangeEffect::Tightening,
                (false, true) => ChangeEffect::Loosening,
                (false, false) => ChangeEffect::Neutral,
            }
        }
        (
            MachineCheckable::DateTimeRange {
                min: a_min,
                max: a_max,
            },
            MachineCheckable::DateTimeRange {
                min: b_min,
                max: b_max,
            },
        ) => {
            let bounds = (a_min.cmp(b_min), a_max.cmp(b_max));
            let tighter = matches!(bounds, (Ordering::Less, _) | (_, Ordering::Greater));
            let looser = matches!(bounds, (Ordering::Greater, _) | (_, Ordering::Less));
            classify(tighter, looser)
        }
        // 形态类别不同（如区间换成白名单）无法推断方向。
        _ => ChangeEffect::Indeterminate,
    }
}

fn classify(tighter: bool, looser: bool) -> ChangeEffect {
    match (tighter, looser) {
        (true, true) => ChangeEffect::Replacement,
        (true, false) => ChangeEffect::Tightening,
        (false, true) => ChangeEffect::Loosening,
        (false, false) => ChangeEffect::Neutral,
    }
}

/// 关系差异。
fn diff_relationships(
    source: &[RelationshipDefinition],
    target: &[RelationshipDefinition],
    out: &mut Vec<SchemaChange>,
) {
    let source_keys: Vec<&str> = source.iter().map(|r| r.key.as_str()).collect();
    let target_keys: Vec<&str> = target.iter().map(|r| r.key.as_str()).collect();
    for key in source_keys.iter().filter(|k| !target_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Relationship,
            (*key).to_string(),
            ChangeEffect::Removing,
            "关系被删除",
        ));
    }
    for key in target_keys.iter().filter(|k| !source_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Relationship,
            (*key).to_string(),
            ChangeEffect::Additive,
            "新增关系",
        ));
    }
    for old in source
        .iter()
        .filter(|r| target_keys.contains(&r.key.as_str()))
    {
        let Some(new) = target.iter().find(|r| r.key.as_str() == old.key.as_str()) else {
            continue;
        };
        let subject = old.key.as_str().to_string();
        if old.kind != new.kind {
            out.push(change(
                ChangeAspect::Relationship,
                subject.clone(),
                ChangeEffect::Replacement,
                format!(
                    "关系语义由 `{}` 变为 `{}`",
                    RelationshipKind::as_str(old.kind),
                    RelationshipKind::as_str(new.kind)
                ),
            ));
        }
        if old.source.as_str() != new.source.as_str() || old.target.as_str() != new.target.as_str()
        {
            out.push(change(
                ChangeAspect::Relationship,
                subject,
                ChangeEffect::Replacement,
                "关系两端类型变化",
            ));
        }
    }
}

/// 扩展差异。
fn diff_extensions(
    source: &[ExtensionDefinition],
    target: &[ExtensionDefinition],
    out: &mut Vec<SchemaChange>,
) {
    let source_keys: Vec<&str> = source.iter().map(|e| e.key.as_str()).collect();
    let target_keys: Vec<&str> = target.iter().map(|e| e.key.as_str()).collect();
    for key in source_keys.iter().filter(|k| !target_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Extension,
            (*key).to_string(),
            ChangeEffect::Removing,
            "扩展声明被移除，依赖它的类型将不可判定",
        ));
    }
    for key in target_keys.iter().filter(|k| !source_keys.contains(k)) {
        out.push(change(
            ChangeAspect::Extension,
            (*key).to_string(),
            ChangeEffect::Additive,
            "新增扩展声明",
        ));
    }
    for old in source
        .iter()
        .filter(|e| target_keys.contains(&e.key.as_str()))
    {
        let Some(new) = target.iter().find(|e| e.key.as_str() == old.key.as_str()) else {
            continue;
        };
        if old.payload != new.payload || old.body != new.body {
            out.push(change(
                ChangeAspect::Extension,
                old.key.as_str().to_string(),
                ChangeEffect::Indeterminate,
                "扩展载荷或内容变化，其语义由扩展实现决定，无法推断方向",
            ));
        }
    }
}

/// 载体差异：只看能确定语义的三项，其余一律不猜。
///
/// `properties` / `required` / `additionalProperties` / `$schema` 之外的关键字
/// （`pattern`、`format`、`oneOf`…）语义丰富，本模块不做推断 → `INDETERMINATE`。
fn diff_carrier(source: &Value, target: &Value, out: &mut Vec<SchemaChange>) {
    let source_props = properties(source);
    let target_props = properties(target);
    for key in source_props.iter().filter(|k| !target_props.contains(k)) {
        out.push(change(
            ChangeAspect::Carrier,
            format!("properties.{key}"),
            ChangeEffect::Removing,
            "载体不再声明该属性",
        ));
    }
    for key in target_props.iter().filter(|k| !source_props.contains(k)) {
        out.push(change(
            ChangeAspect::Carrier,
            format!("properties.{key}"),
            ChangeEffect::Additive,
            "载体新增属性",
        ));
    }
    for key in source_props.iter().filter(|k| target_props.contains(k)) {
        let old_type = member_type(source, key);
        let new_type = member_type(target, key);
        if old_type != new_type {
            out.push(change(
                ChangeAspect::Carrier,
                format!("properties.{key}"),
                ChangeEffect::Replacement,
                format!("属性声明类型由 `{old_type}` 变为 `{new_type}`"),
            ));
        }
        // 属性子 Schema 里除 `type` 之外的关键字（pattern / minLength / enum / format …）
        // 一律不推断方向：判「收紧还是放宽」需要正则与区间语义，阶段 1 不引这些依赖，
        // 因此累积成 UNKNOWN 而不是退化成 BACKWARD（§11）。
        let old_member = source
            .get("properties")
            .and_then(|props| props.get(key.as_str()));
        let new_member = target
            .get("properties")
            .and_then(|props| props.get(key.as_str()));
        if let (Some(old), Some(new)) = (old_member, new_member) {
            let old_map = as_object(old);
            let new_map = as_object(new);
            let mut keywords: Vec<&str> = old_map
                .keys()
                .chain(new_map.keys())
                .map(String::as_str)
                .filter(|name| *name != "type")
                .collect();
            keywords.sort_unstable();
            keywords.dedup();
            for keyword in keywords {
                if old.get(keyword) != new.get(keyword) {
                    out.push(change(
                        ChangeAspect::Carrier,
                        format!("properties.{key}.{keyword}"),
                        ChangeEffect::Indeterminate,
                        "属性约束表达式变化，方向不可静态推断".to_string(),
                    ));
                }
            }
        }
    }
    let old_required = required(source);
    let new_required = required(target);
    for key in old_required.iter().filter(|k| !new_required.contains(k)) {
        out.push(change(
            ChangeAspect::Carrier,
            format!("required.{key}"),
            ChangeEffect::Loosening,
            "必填要求被取消",
        ));
    }
    for key in new_required.iter().filter(|k| !old_required.contains(k)) {
        out.push(change(
            ChangeAspect::Carrier,
            format!("required.{key}"),
            ChangeEffect::Tightening,
            "新增必填要求",
        ));
    }
    if source.get("$schema") != target.get("$schema") {
        out.push(change(
            ChangeAspect::Carrier,
            "$schema".to_string(),
            ChangeEffect::Replacement,
            "载体方言变化",
        ));
    }
    if source.get("additionalProperties") != target.get("additionalProperties") {
        out.push(change(
            ChangeAspect::Carrier,
            "additionalProperties".to_string(),
            ChangeEffect::Indeterminate,
            "未知属性策略变化：是否破坏取决于实例是否携带额外属性，不可静态推断",
        ));
    }
    let documented = [
        "$schema",
        "type",
        "properties",
        "required",
        "additionalProperties",
    ];
    let mut other_changed: Vec<String> = Vec::new();
    for (key, value) in as_object(source) {
        if documented.contains(&key.as_str()) {
            continue;
        }
        if target.get(&key).is_none_or(|current| *current != value) {
            other_changed.push(key.clone());
        }
    }
    for key in as_object(target).keys() {
        if !documented.contains(&key.as_str()) && source.get(key).is_none() {
            other_changed.push(key.clone());
        }
    }
    for key in other_changed {
        out.push(change(
            ChangeAspect::Carrier,
            key.clone(),
            ChangeEffect::Indeterminate,
            "载体出现本模块不推断语义的关键字改动",
        ));
    }
}

fn as_object(value: &Value) -> serde_json::Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn properties(value: &Value) -> Vec<String> {
    value
        .get("properties")
        .and_then(Value::as_object)
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default()
}

fn required(value: &Value) -> Vec<String> {
    value
        .get("required")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn member_type(value: &Value, key: &str) -> String {
    value
        .get("properties")
        .and_then(|props| props.get(key))
        .map(|member| {
            member
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("未声明")
                .to_string()
        })
        .unwrap_or_else(|| "未声明".to_string())
}

/// 迁移计划（§11 五要素中的四项静态要素，第五项是执行产物）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationPlan {
    /// Source Schema 引用。
    source: SchemaReference,
    /// Target Schema 引用。
    target: SchemaReference,
    /// Migration Rule（§9.3 的规则锚点）。
    rule: RuleIdentity,
    /// Migration Version。
    version: u32,
}

impl MigrationPlan {
    /// 构造并校验五要素的静态部分。
    ///
    /// 两个引用必须指向**同一 Schema 身份**的不同版本：跨身份的「迁移」其实是换契约，
    /// 不应伪装成数据迁移（§11）。
    pub fn new(
        source: SchemaReference,
        target: SchemaReference,
        rule_id: &str,
        version: u32,
    ) -> SchemaResult<Self> {
        if source.schema_id() != target.schema_id() {
            return Err(SchemaFailure::Incompatible.error_at(
                "MigrationPlan",
                format!(
                    "迁移只发生在同一 Schema 的版本之间（`{}` → `{}`）",
                    source.schema_id().to_text(),
                    target.schema_id().to_text()
                ),
                "$.migration.target",
            ));
        }
        if source.version().as_str() == target.version().as_str() {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "MigrationPlan",
                "源与目标版本相同，无需迁移",
                "$.migration.version",
            ));
        }
        if version == 0 {
            return Err(SchemaFailure::InvalidDefinition.error_at(
                "MigrationPlan",
                "迁移版本必须 ≥ 1",
                "$.migration.version",
            ));
        }
        Ok(Self {
            source,
            target,
            rule: RuleIdentity::new(rule_id, version)?,
            version,
        })
    }

    /// 源 Schema 引用。
    pub fn source(&self) -> &SchemaReference {
        &self.source
    }

    /// 目标 Schema 引用。
    pub fn target(&self) -> &SchemaReference {
        &self.target
    }

    /// 迁移规则标识。
    pub fn rule(&self) -> &RuleIdentity {
        &self.rule
    }

    /// 迁移版本。
    pub fn version(&self) -> u32 {
        self.version
    }

    /// 五要素摘要（`result` 在执行前是 `NOT_EXECUTED`）。
    pub fn to_value(&self) -> Value {
        json!({
            "sourceSchema": self.source.to_value(),
            "targetSchema": self.target.to_value(),
            "migrationRule": {
                "ruleId": self.rule.rule_id,
                "version": self.rule.version,
            },
            "migrationVersion": self.version,
            "migrationResult": "NOT_EXECUTED",
        })
    }

    /// 执行迁移：产出**新修订**，原修订保持不变（§11 末段）。
    ///
    /// 判定不通过（`BREAKING` / `UNKNOWN`）时拒绝执行，返回 `Incompatible`——
    /// 「不确定的兼容性」与「明确破坏」在这里同等阻断，不给静默放行留口子。
    pub fn apply(
        &self,
        assessment: &CompatibilityAssessment,
        source: &ModelRevision,
        transform: impl Fn(&Value) -> Value,
        actor: ActorId,
        at: Timestamp,
    ) -> SchemaResult<MigrationOutcome> {
        if !assessment.is_compatible() {
            return Err(SchemaFailure::Incompatible.error_at(
                "MigrationPlan",
                format!(
                    "兼容性判定为 {}，不得执行迁移（{}）",
                    assessment.level.as_str(),
                    assessment
                        .unknown_reasons
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "存在破坏性变更".to_string())
                ),
                "$.migration.assessment",
            ));
        }
        if source.schema_reference() != &self.source {
            return Err(SchemaFailure::InvariantViolation.error_at(
                "MigrationPlan",
                "被迁移修订绑定的 Schema 与计划的源不一致",
                "$.migration.source",
            ));
        }
        let content =
            ModelContent::new(self.target.clone(), transform(source.content().payload()))?;
        let produced = ModelRevision::draft(
            source.model_id(),
            Some(source),
            content,
            &format!(
                "按迁移规则 `{}` v{} 从 Schema `{}` 迁移",
                self.rule.rule_id,
                self.version,
                self.source.version()
            ),
            AuditStamp::new(actor, at),
        )?;
        Ok(MigrationOutcome {
            produced,
            source_revision_id: source.revision_id(),
            source_digest: source.content_digest(),
            plan: self.clone(),
            assessment_level: assessment.level,
        })
    }
}

/// 迁移执行产物（§11 五要素的第五项）。
#[derive(Debug, Clone)]
pub struct MigrationOutcome {
    /// 迁移产生的**新**修订。
    pub produced: ModelRevision,
    /// 原修订身份（保留以便追溯链）。
    pub source_revision_id: RevisionId,
    /// 原修订内容摘要。
    pub source_digest: ContentDigest,
    /// 执行的计划。
    pub plan: MigrationPlan,
    /// 判定结论。
    pub assessment_level: CompatibilityLevel,
}

impl MigrationOutcome {
    /// 五要素完整摘要（可进 Evidence 与 `validation_results` 附件）。
    pub fn to_value(&self) -> Value {
        let mut value = self.plan.to_value();
        value["migrationResult"] = json!({
            "status": "COMPLETED",
            "producedRevisionId": self.produced.revision_id().to_text(),
            "producedRevisionNumber": self.produced.revision_number().get(),
            "sourceRevisionId": self.source_revision_id.to_text(),
            "sourceDigest": self.source_digest.to_hex(),
            "assessmentLevel": self.assessment_level.as_str(),
        });
        value
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::definition::{JSON_SCHEMA_DIALECT, SchemaIdentity, SchemaMetadata};
    use crate::types::{PrimitiveType, TypeRef};
    use serde_json::json;

    fn definition_with(
        identity: &SchemaIdentity,
        version: &str,
        fields: Vec<(&str, bool)>,
        carrier: Value,
    ) -> SchemaDefinition {
        let mut type_fields = Vec::new();
        for (key, required) in fields {
            type_fields.push(
                crate::types::FieldDefinition::new(
                    identity.schema_id(),
                    "task",
                    key,
                    key,
                    TypeRef::base(PrimitiveType::String),
                    required,
                    "",
                    Vec::new(),
                )
                .unwrap(),
            );
        }
        let task = TypeDefinition::new(
            "task",
            PrimitiveType::Object,
            "任务",
            "",
            type_fields,
            Vec::new(),
            None,
            None,
            Vec::new(),
        )
        .unwrap();
        SchemaDefinition::new(
            *identity,
            SchemaMetadata::draft("任务结构", "", version).unwrap(),
            "taskflow.task",
            vec![task],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            carrier,
        )
        .unwrap()
    }

    fn carrier(fields: &[(&str, bool)]) -> Value {
        let properties: serde_json::Map<String, Value> = fields
            .iter()
            .map(|(key, _)| ((*key).to_string(), json!({"type": "string"})))
            .collect();
        let required: Vec<&str> = fields
            .iter()
            .filter(|(_, req)| *req)
            .map(|(key, _)| *key)
            .collect();
        json!({
            "$schema": JSON_SCHEMA_DIALECT,
            "type": "object",
            "properties": properties,
            "required": required,
        })
    }

    #[test]
    fn identical_contracts_are_bidirectionally_compatible() {
        let identity = SchemaIdentity::assign();
        let fields = vec![("title", true), ("owner", false)];
        let source = definition_with(&identity, "1.0.0", fields.clone(), carrier(&fields));
        let target = definition_with(&identity, "1.1.0", fields.clone(), carrier(&fields));
        let assessment = assess(&source, &target);
        assert_eq!(assessment.level, CompatibilityLevel::Backward);
        assert!(
            assessment
                .changes
                .iter()
                .all(|c| c.effect == ChangeEffect::Neutral)
                || assessment.changes.is_empty()
        );
        assert!(assessment.is_compatible());
        assert!(assessment.is_bidirectional());
    }

    #[test]
    fn adding_an_optional_field_is_backward_only() {
        let identity = SchemaIdentity::assign();
        let old = vec![("title", true)];
        let mut new = old.clone();
        new.push(("owner", false));
        let source = definition_with(&identity, "1.0.0", old.clone(), carrier(&old));
        let target = definition_with(&identity, "1.1.0", new.clone(), carrier(&new));
        let assessment = assess(&source, &target);
        // 旧实例在新契约下仍然有效；新实例带 owner，旧契约未声明它 → 不向前。
        assert_eq!(assessment.level, CompatibilityLevel::Backward);
        assert!(!assessment.is_bidirectional());
        assert!(
            assessment
                .changes
                .iter()
                .any(|c| c.subject == "task.owner" && c.effect == ChangeEffect::Additive),
            "{:?}",
            assessment.changes
        );
    }

    #[test]
    fn making_a_field_required_breaks_backward() {
        let identity = SchemaIdentity::assign();
        let source = definition_with(
            &identity,
            "1.0.0",
            vec![("owner", false)],
            carrier(&[("owner", false)]),
        );
        let target = definition_with(
            &identity,
            "1.1.0",
            vec![("owner", true)],
            carrier(&[("owner", true)]),
        );
        let assessment = assess(&source, &target);
        assert_eq!(assessment.level, CompatibilityLevel::Forward);
        assert!(assessment.is_compatible());
        assert!(
            assessment
                .changes
                .iter()
                .any(|c| c.effect == ChangeEffect::Tightening),
            "{:?}",
            assessment.changes
        );
    }

    #[test]
    fn removing_a_field_and_its_required_is_breaking() {
        let identity = SchemaIdentity::assign();
        let source = definition_with(
            &identity,
            "1.0.0",
            vec![("title", true), ("owner", false)],
            carrier(&[("title", true), ("owner", false)]),
        );
        let target = definition_with(&identity, "2.0.0", vec![], carrier(&[]));
        let assessment = assess(&source, &target);
        assert_eq!(assessment.level, CompatibilityLevel::Breaking);
        assert!(!assessment.is_compatible());
        assert!(!assessment.breaking_changes().is_empty());
    }

    #[test]
    fn undecidable_changes_are_unknown_and_not_compatible() {
        let identity = SchemaIdentity::assign();
        let fields = vec![("title", true)];
        let source = definition_with(
            &identity,
            "1.0.0",
            fields.clone(),
            json!({
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {"title": {"type": "string", "pattern": "^a"}},
                "required": ["title"],
            }),
        );
        let target = definition_with(
            &identity,
            "1.1.0",
            fields,
            json!({
                "$schema": JSON_SCHEMA_DIALECT,
                "type": "object",
                "properties": {"title": {"type": "string", "pattern": "^b"}},
                "required": ["title"],
            }),
        );
        let assessment = assess(&source, &target);
        assert_eq!(assessment.level, CompatibilityLevel::Unknown);
        assert!(!assessment.is_compatible(), "§11：UNKNOWN 不视为兼容");
        assert!(!assessment.unknown_reasons.is_empty());
    }

    #[test]
    fn different_schema_identities_are_never_inferred() {
        let left = SchemaIdentity::assign();
        let right = SchemaIdentity::assign();
        let fields = vec![("title", true)];
        let source = definition_with(&left, "1.0.0", fields.clone(), carrier(&fields));
        let target = definition_with(&right, "1.0.0", fields.clone(), carrier(&fields));
        let assessment = assess(&source, &target);
        assert_eq!(assessment.level, CompatibilityLevel::Unknown);
        assert!(assessment.changes.is_empty());
        assert!(assessment.unknown_reasons[0].contains("不是同一 Schema"));
    }

    #[test]
    fn tightening_a_numeric_range_breaks_backward_only() {
        let constraint = |min: f64, max: f64| {
            ConstraintDefinition::new(
                "c.range",
                "区间",
                crate::types::ConstraintTarget::Type {
                    key: "task".to_string(),
                },
                ConstraintKind::MachineCheckable(MachineCheckable::NumericRange { min, max }),
                "区间约束",
                crate::validation::Severity::Error,
                crate::validation::EvaluationStrategy::CollectAll,
                "rule.range",
                1,
            )
            .unwrap()
        };
        let identity = SchemaIdentity::assign();
        let fields = vec![("title", true)];
        let mut source = definition_with(&identity, "1.0.0", fields.clone(), carrier(&fields));
        source.constraint_definitions.push(constraint(0.0, 100.0));
        let mut target = definition_with(&identity, "1.1.0", fields.clone(), carrier(&fields));
        target.constraint_definitions.push(constraint(10.0, 100.0));
        let assessment = assess(&source, &target);
        // 收紧区间：旧实例（值 5）在新契约下失效，新实例在旧契约下始终有效 → FORWARD。
        assert_eq!(
            assessment.level,
            CompatibilityLevel::Forward,
            "{:?}",
            assessment.changes
        );
        assert!(
            assessment
                .changes
                .iter()
                .any(|c| c.effect == ChangeEffect::Tightening),
            "{:?}",
            assessment.changes
        );
        assert!(assessment.unknown_reasons.is_empty());
        // 放宽区间的方向相反。
        let assessment = assess(&target, &source);
        assert_eq!(
            assessment.level,
            CompatibilityLevel::Backward,
            "{:?}",
            assessment.changes
        );
    }

    #[test]
    fn plan_requires_same_identity_and_a_real_version_bump() {
        let identity = SchemaIdentity::assign();
        let source = definition_with(&identity, "1.0.0", vec![], carrier(&[])).reference();
        let error = MigrationPlan::new(source.clone(), source.clone(), "rule.migrate", 1)
            .expect_err("同版本无需迁移");
        assert!(error.message.contains("无需迁移"), "{error}");
        // 版本为 0 被拒。
        let target = definition_with(&identity, "2.0.0", vec![], carrier(&[])).reference();
        assert!(MigrationPlan::new(source.clone(), target.clone(), "rule.migrate", 0).is_err());
        // 跨身份不构造迁移计划。
        let other = definition_with(&SchemaIdentity::assign(), "3.0.0", vec![], carrier(&[]));
        let error = MigrationPlan::new(source.clone(), other.reference(), "rule.migrate", 1)
            .expect_err("跨身份不得推断为迁移");
        assert_eq!(
            error.code,
            modlattice_kernel::error::code::INCOMPATIBLE_ASSET
        );
        // 合法计划把五要素写全（迁移结果在执行前是 NOT_EXECUTED）。
        let plan = MigrationPlan::new(source, target, "rule.migrate", 2).unwrap();
        let value = plan.to_value();
        for key in [
            "sourceSchema",
            "targetSchema",
            "migrationRule",
            "migrationVersion",
            "migrationResult",
        ] {
            assert!(value.get(key).is_some(), "五要素缺 {key}：{value}");
        }
        assert_eq!(value["migrationResult"], json!("NOT_EXECUTED"));
        assert_eq!(value["migrationVersion"], json!(2));
    }
}
