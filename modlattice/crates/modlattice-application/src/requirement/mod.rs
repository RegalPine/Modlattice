//! 需求建模领域编排（P2-1 · MLT-IMPL-07 §12 + ADR-005「应用服务是唯一能力入口」）。
//!
//! ## 定位与仓储解耦
//!
//! 本模块承担 Capability Handler 到领域层的**契约转换 + 跨段不变式重校验**，
//! 不直接持有 [`modlattice_repository::ModelRepository`]：F5 的仓储端口要求 `Model` /
//! `ModelRevision` 领域对象与 `SchemaReference`（指向已登记契约的 SchemaId + version）
//! 联合构造，而 `requirement.schema.json` 的 Schema 登记属 P2-1 之外的运行时装配步骤
//! （runtime 启动时把 `REQUIREMENT_SCHEMA_TEXT` 通过 `SchemaRepository` 落库并拿到
//! 稳定 `SchemaId` 后，才能建 `Model + Revision`）。
//!
//! 因此本模块分两层：本文件的 [`RequirementModelingService`] 承担**纯领域动作**
//! （结构反序列化、CAS 期望比对、元素增删改的语义收敛），[`store`] 子模块承担同一条
//! 用例的**仓储注入完整形状**——Schema 注册／版本固定 → Model 创建 → Revision
//! prepare／write_content／commit → 回读，全部经 [`crate::ModelAssetService`] 收口。
//!
//! > 更正（完整 P0 收口 B04 §1）：本节此前声称仓储步骤「留给 runtime 注入的
//! > `RequirementPersistence` 端口」，而全仓并不存在该端口，导致需求资产**从未落库**。
//! > 跨段不变式属应用逻辑而非装配逻辑（ADR-005 / MLT-IMPL-07 §12），因此收口在本 crate；
//! > runtime 只提供端口实现（adapter），不再持有业务序列。

//! ## 五个用例
//!
//! | # | 方法 | 对应 Capability | 领域动作 |
//! |---|---|---|---|
//! | 1 | [`RequirementModelingService::prepare_create`] | `requirement.model.create` | JSON → RequirementSpec（触发 §2.1 十二段结构 + 跨段不变式）|
//! | 2 | [`RequirementModelingService::project_read`] | `requirement.model.read` | 承载修订号与聚合的读投影（供 Handler 序列化输出）|
//! | 3 | [`RequirementModelingService::prepare_update`] | `requirement.model.update` | 期望 `expected_revision` 与新 Revision 号一致性 CAS 判定 + 反序列化新内容 |
//! | 4 | [`RequirementModelingService::prepare_add_element`] | `requirement.element.add` | 按元素 kind 分派：AC / Constraint / Actor / Condition；构造期落 §7.3 / §8.1 局部不变式 |
//! | 5 | [`RequirementModelingService::prepare_update_element`] | `requirement.element.update` | 单元素变更：按 id 命中 → 应用 mutation；未命中 → `RESOURCE_NOT_FOUND` |

// 内部编排模块：variant/method 语义已由模块头表格与各方法 doc 覆盖，此处放宽 crate-level `missing_docs`。
#![allow(missing_docs)]

pub mod store;

use modlattice_kernel::{DomainError, DomainResult, ErrorCategory, ModelId, RevisionId, code};

use modlattice_requirement::{
    AcceptanceCriterion, Actor, ConditionExpression, Constraint, RequirementSpec, Traceability,
};
use serde_json::Value;

/// 元素类别（`requirement.element.*` 的 kind 词表；Handler 输入 JSON 中的 discriminator）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElementKind {
    Acceptance,
    Constraint,
    Actor,
    Precondition,
    Traceability,
}

impl ElementKind {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "ACCEPTANCE" => Some(Self::Acceptance),
            "CONSTRAINT" => Some(Self::Constraint),
            "ACTOR" => Some(Self::Actor),
            "PRECONDITION" => Some(Self::Precondition),
            "TRACEABILITY" => Some(Self::Traceability),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Acceptance => "ACCEPTANCE",
            Self::Constraint => "CONSTRAINT",
            Self::Actor => "ACTOR",
            Self::Precondition => "PRECONDITION",
            Self::Traceability => "TRACEABILITY",
        }
    }
    pub const ALL: [ElementKind; 5] = [
        ElementKind::Acceptance,
        ElementKind::Constraint,
        ElementKind::Actor,
        ElementKind::Precondition,
        ElementKind::Traceability,
    ];
}

/// 需求建模应用服务（P2-1 领域编排部分）。
#[derive(Debug, Default)]
pub struct RequirementModelingService;

impl RequirementModelingService {
    pub fn new() -> Self {
        Self
    }

    /// 用例 1：把 Handler 输入 JSON 转成 `RequirementSpec` 聚合。
    ///
    /// 反序列化 + 跨段不变式落地点：`RequirementSpec::from_value` 内部走 serde
    /// `deny_unknown_fields` 与值对象 `new()`，因此缺段 / 空白字段 / WAIVED 无 waiver
    /// 等均在构造期拒。
    pub fn prepare_create(&self, input: &Value) -> DomainResult<RequirementSpec> {
        RequirementSpec::from_value(input)
    }

    /// 用例 2：把当前聚合投影成 Handler 输出（`{ modelId, revisionId, spec }`）。
    pub fn project_read(
        &self,
        model_id: ModelId,
        revision_id: RevisionId,
        spec: &RequirementSpec,
    ) -> Value {
        serde_json::json!({
            "modelId": model_id.to_text(),
            "revisionId": revision_id.to_text(),
            "spec": spec.to_value(),
        })
    }

    /// 用例 3：CAS 判定 + 新内容反序列化。
    pub fn prepare_update(
        &self,
        current_head: RevisionId,
        expected_revision: RevisionId,
        new_content: &Value,
    ) -> DomainResult<RequirementSpec> {
        if current_head != expected_revision {
            return Err(DomainError::new(
                ErrorCategory::Conflict,
                code::REVISION_CONFLICT,
                format!("expected_revision {expected_revision} 与当前 head {current_head} 不一致"),
            ));
        }
        RequirementSpec::from_value(new_content)
    }

    /// 用例 4：向既有 Spec 追加元素；按 `ElementKind` 分派。
    pub fn prepare_add_element(
        &self,
        mut spec: RequirementSpec,
        kind: ElementKind,
        payload: &Value,
    ) -> DomainResult<RequirementSpec> {
        match kind {
            ElementKind::Acceptance => {
                let ac: AcceptanceCriterion = serde_json::from_value(payload.clone())
                    .map_err(|err| invalid_element("AcceptanceCriterion", &err))?;
                if spec.acceptance_criteria.iter().any(|a| a.id == ac.id) {
                    return Err(DomainError::new(
                        ErrorCategory::Conflict,
                        code::VERSION_CONFLICT,
                        format!("AC id `{}` 已存在", ac.id),
                    ));
                }
                spec.acceptance_criteria.push(ac);
            }
            ElementKind::Constraint => {
                let c: Constraint = serde_json::from_value(payload.clone())
                    .map_err(|err| invalid_element("Constraint", &err))?;
                if spec.constraints.iter().any(|x| x.id == c.id) {
                    return Err(DomainError::new(
                        ErrorCategory::Conflict,
                        code::VERSION_CONFLICT,
                        format!("Constraint id `{}` 已存在", c.id),
                    ));
                }
                spec.constraints.push(c);
            }
            ElementKind::Actor => {
                let a: Actor = serde_json::from_value(payload.clone())
                    .map_err(|err| invalid_element("Actor", &err))?;
                spec.actors.push(a);
            }
            ElementKind::Precondition => {
                let cond: ConditionExpression = serde_json::from_value(payload.clone())
                    .map_err(|err| invalid_element("ConditionExpression", &err))?;
                spec.preconditions.push(cond);
            }
            ElementKind::Traceability => {
                let t: Traceability = serde_json::from_value(payload.clone())
                    .map_err(|err| invalid_element("Traceability", &err))?;
                // 合并 source_references（去重）+ upstream/evidence 引用扩展。
                for src in t.source_references {
                    if !spec.traceability.source_references.contains(&src) {
                        spec.traceability.source_references.push(src);
                    }
                }
                for r in t.upstream_model_refs {
                    if !spec.traceability.upstream_model_refs.contains(&r) {
                        spec.traceability.upstream_model_refs.push(r);
                    }
                }
                for e in t.evidence_refs {
                    if !spec.traceability.evidence_refs.contains(&e) {
                        spec.traceability.evidence_refs.push(e);
                    }
                }
            }
        }
        Ok(spec)
    }

    /// 用例 5：更新单元素（AC 状态 / Constraint 数值 / Actor 标签）；按 id 命中。
    pub fn prepare_update_element(
        &self,
        mut spec: RequirementSpec,
        kind: ElementKind,
        element_id: &str,
        patch: &Value,
    ) -> DomainResult<RequirementSpec> {
        match kind {
            ElementKind::Acceptance => {
                let target = spec
                    .acceptance_criteria
                    .iter_mut()
                    .find(|a| a.id == element_id)
                    .ok_or_else(|| element_not_found("AcceptanceCriterion", element_id))?;
                let replacement: AcceptanceCriterion = serde_json::from_value(patch.clone())
                    .map_err(|err| invalid_element("AcceptanceCriterion (patch)", &err))?;
                if replacement.id != target.id {
                    return Err(DomainError::new(
                        ErrorCategory::Validation,
                        code::INVALID_ARGUMENT,
                        format!(
                            "AC patch.id `{}` 与目标 `{}` 不一致",
                            replacement.id, target.id
                        ),
                    ));
                }
                *target = replacement;
            }
            ElementKind::Constraint => {
                let target = spec
                    .constraints
                    .iter_mut()
                    .find(|c| c.id == element_id)
                    .ok_or_else(|| element_not_found("Constraint", element_id))?;
                let replacement: Constraint = serde_json::from_value(patch.clone())
                    .map_err(|err| invalid_element("Constraint (patch)", &err))?;
                if replacement.id != target.id {
                    return Err(DomainError::new(
                        ErrorCategory::Validation,
                        code::INVALID_ARGUMENT,
                        format!(
                            "Constraint patch.id `{}` 与目标 `{}` 不一致",
                            replacement.id, target.id
                        ),
                    ));
                }
                *target = replacement;
            }
            ElementKind::Actor => {
                // Actor 通过 label 命中（无 id 字段）；patch 提供新 Actor 完整对象，位置一致替换。
                let idx = spec
                    .actors
                    .iter()
                    .position(|a| {
                        a.label == element_id || a.reference.as_deref() == Some(element_id)
                    })
                    .ok_or_else(|| element_not_found("Actor", element_id))?;
                let replacement: Actor = serde_json::from_value(patch.clone())
                    .map_err(|err| invalid_element("Actor (patch)", &err))?;
                spec.actors[idx] = replacement;
            }
            ElementKind::Precondition => {
                return Err(DomainError::new(
                    ErrorCategory::Validation,
                    code::VALIDATION_FAILED,
                    "Precondition 元素的 update 走「整段 preconditions 替换」路径（属用例 3 update_model）",
                ));
            }
            ElementKind::Traceability => {
                return Err(DomainError::new(
                    ErrorCategory::Validation,
                    code::VALIDATION_FAILED,
                    "Traceability 元素的 update 走整段替换路径（属用例 3 update_model）",
                ));
            }
        }
        Ok(spec)
    }
}

fn invalid_element(what: &str, err: &serde_json::Error) -> DomainError {
    DomainError::new(
        ErrorCategory::Validation,
        code::INVALID_ARGUMENT,
        format!("元素 `{what}` 反序列化失败：{err}"),
    )
}

fn element_not_found(what: &str, id: &str) -> DomainError {
    DomainError::new(
        ErrorCategory::NotFound,
        code::RESOURCE_NOT_FOUND,
        format!("未找到 {what} id=`{id}` 的元素"),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn element_kind_vocabulary_has_five() {
        assert_eq!(ElementKind::ALL.len(), 5);
        for kind in ElementKind::ALL {
            assert_eq!(ElementKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(ElementKind::parse("UNKNOWN"), None);
    }
}
