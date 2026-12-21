//! Phase 2: 建模（BASE-04 §9.2）。
//!
//! ## 本阶段的真实形状（完整 P0 收口 B04 第 4、6 条）
//!
//! 旧实现直接 `format!("DOM-{}", EntityId::now_v7())` 造三个模型身份，验证报告也是
//! 手写的 `"status": "PASSED"`——那是把结论当输入用。本阶段改成：
//!
//! 1. 从 [`RunContext`] 取 Phase 1 真实入库的需求修订与需求基线，取不到就失败；
//! 2. 按需求身份**回读库内规格**（不是复用内存里的临时对象）；
//! 3. 经 `requirement.model.map` 得到骨架与追溯边；
//! 4. 三层模型经 [`modlattice_application::ModelAssetService`] 的同一应用用例落库，
//!    得到真实 `ModelId` / `RevisionId` / `ContentDigest`；
//! 5. `model.validate.semantic` + `model.quality.gate` 给出可回读的验证与门禁结论；
//! 6. `model.baseline.create` 冻结上面三条确定修订，返回真实 `BaselineId`。
//!
//! 模型资产这一步刻意走应用用例而不是自造 Handler：B04 要求的是「runtime 不拥有业务
//! 序列、Handler 不返回自造 JSON」，创建模型的 Schema 钉定 → 建模型 → 首条修订 →
//! 回读核对整段序列只住在 `ModelAssetService::create` 里。

use modlattice_application::CreateAsset;
use modlattice_requirement::DomainModelSkeleton;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::core_host::CoreHost;
use super::run_context::{AssetRef, ModelBaseline, RunContext};

/// 领域模型资产类型键（TaskFlow 场景扩展层）。
pub const DOMAIN_MODEL_TYPE: &str = "taskflow.domain.model";
/// 软件模型资产类型键。
pub const SOFTWARE_MODEL_TYPE: &str = "taskflow.software.model";
/// 实现模型资产类型键。
pub const IMPLEMENTATION_MODEL_TYPE: &str = "taskflow.implementation.model";
/// 三层模型共用的契约版本（由 `ModelAssetService::ensure_schema` 钉定并复用库内身份）。
pub const MODEL_SCHEMA_VERSION: &str = "1.0.0";

/// Phase 2 执行结果。
#[derive(Debug, Serialize, Deserialize)]
pub struct Phase2Result {
    pub domain_model: Value,
    pub software_model: Value,
    pub implementation_model: Value,
    pub validation_report: Value,
    pub model_baseline: Value,
}

/// 落库一层模型并登记坐标。
fn persist_layer(
    host: &CoreHost,
    run: &RunContext,
    model_type: &str,
    title: &str,
    payload: Value,
) -> Result<AssetRef, Box<dyn std::error::Error>> {
    let write = host.runtime().assets().create(CreateAsset {
        actor: run.actor,
        model_type,
        name: title,
        schema_version: MODEL_SCHEMA_VERSION,
        change_summary: "Phase 2 由需求基线映射产生",
        payload,
    })?;
    Ok(AssetRef {
        model_id: write.model_id.to_text(),
        revision_id: write.revision_id.to_text(),
        content_digest: write.content_digest.to_string(),
    })
}

/// 执行 Phase 2：建模。
pub fn execute(
    host: &CoreHost,
    run: &mut RunContext,
) -> Result<Phase2Result, Box<dyn std::error::Error>> {
    // 上游事实：需求基线与已确认的需求修订必须已经在库里（禁止本阶段自造）。
    let requirement_baseline = run.require_baseline()?.clone();
    let requirement_refs = run.requirements.clone();
    if requirement_refs.is_empty() {
        return Err(
            std::io::Error::other("Phase 1 未入库任何需求模型，Phase 2 不得凭空建模").into(),
        );
    }

    // 按资产身份回读规格：映射的输入来自库，而不是上一阶段的内存变量。
    let mut specs = Vec::new();
    for (requirement_id, asset) in &requirement_refs {
        let stored = host
            .runtime()
            .requirement_store()
            .read_asset(asset.model()?)?
            .ok_or_else(|| format!("需求 {requirement_id} 的资产回读为空"))?;
        if stored.0.to_text() != asset.revision_id {
            return Err(std::io::Error::other(format!(
                "需求 {requirement_id} 的库内 head {} 与登记修订 {} 不一致",
                stored.0.to_text(),
                asset.revision_id
            ))
            .into());
        }
        specs.push(stored.1);
    }

    // 需求 → 模型骨架 + 追溯边（GP-E05~E07 的来源）。
    let mapped = host.call(
        "requirement.model.map",
        serde_json::json!({ "specs": specs, "mode": "batch" }),
        &run.key("gp-e05-map"),
    )?;
    let skeleton = mapped["skeleton"].clone();
    let associations = mapped["associations"].clone();
    // 骨架元素按平台类型取（A6）：空骨架直接失败，不再静默交空清单。
    let elements = skeleton_elements(&skeleton)?;
    let frozen_from = serde_json::json!({
        "requirementBaselineModel": requirement_baseline.model_id,
        "requirementBaselineRevision": requirement_baseline.revision_id,
        "requirementBaselineDigest": requirement_baseline.content_digest,
        "requirements": requirement_refs
            .iter()
            .map(|(id, asset)| serde_json::json!({
                "requirementId": id,
                "modelId": asset.model_id,
                "revisionId": asset.revision_id,
                "contentDigest": asset.content_digest,
            }))
            .collect::<Vec<_>>(),
    });

    let entities = Value::Array(entities_of(&elements));
    let domain = persist_layer(
        host,
        run,
        DOMAIN_MODEL_TYPE,
        &format!("TaskFlow 领域模型 {}", run.project_id),
        serde_json::json!({
            "model_type": "DOMAIN",
            "project_id": run.project_id,
            "skeleton": skeleton,
            "entities": entities,
            "associations": associations,
            "frozen_from": frozen_from,
        }),
    )?;
    let software = persist_layer(
        host,
        run,
        SOFTWARE_MODEL_TYPE,
        &format!("TaskFlow 软件模型 {}", run.project_id),
        serde_json::json!({
            "model_type": "SOFTWARE",
            "project_id": run.project_id,
            "derived_from_domain": domain.model_id,
            "modules": module_view(&entities),
            "associations": associations,
        }),
    )?;
    let implementation = persist_layer(
        host,
        run,
        IMPLEMENTATION_MODEL_TYPE,
        &format!("TaskFlow 实现模型 {}", run.project_id),
        serde_json::json!({
            "model_type": "IMPLEMENTATION",
            "project_id": run.project_id,
            "derived_from_software": software.model_id,
            "files": file_view(&entities),
        }),
    )?;
    run.model_revisions
        .push((DOMAIN_MODEL_TYPE.to_string(), domain.clone()));
    run.model_revisions
        .push((SOFTWARE_MODEL_TYPE.to_string(), software.clone()));
    run.model_revisions.push((
        IMPLEMENTATION_MODEL_TYPE.to_string(),
        implementation.clone(),
    ));

    // 语义验证 + 质量门禁（GP-E08）：结论由能力给出，不是写死的 PASSED。
    let validated = host.call(
        "model.validate.semantic",
        serde_json::json!({
            "instance": {
                "entities": entities,
                "associations": associations,
            },
            "fieldTypes": {
                "entities": "list",
                "associations": "list",
            },
        }),
        &run.key("gp-e08-validate"),
    )?;
    let gate = host.call(
        "model.quality.gate",
        serde_json::json!({
            "issues": validated["issues"],
            "thresholds": { "maxError": 0, "maxWarning": 8, "maxInfo": 32 },
        }),
        &run.key("gp-e08-gate"),
    )?;
    let approved = gate["approved"].as_bool().unwrap_or(false);

    // Model Baseline：原子冻结三条确定修订（B04 第 4 条）。
    let members = Value::Array(vec![
        domain.as_baseline_member(),
        software.as_baseline_member(),
        implementation.as_baseline_member(),
    ]);
    let frozen = host.call(
        "model.baseline.create",
        serde_json::json!({
            "name": format!("TaskFlow 模型基线 {}", run.project_id),
            "description": "Phase 2 三层模型的确定修订集合",
            "members": members,
        }),
        &run.key("gp-e08-model-baseline"),
    )?;
    let model_baseline = ModelBaseline {
        baseline_id: frozen["baselineId"]
            .as_str()
            .ok_or("model.baseline.create 未返回 baselineId")?
            .to_string(),
        member_count: frozen["memberCount"].as_u64().unwrap_or(0) as usize,
        members_digest: frozen["membersDigest"]
            .as_str()
            .ok_or("model.baseline.create 未返回 membersDigest")?
            .to_string(),
    };
    run.model_baseline = Some(model_baseline.clone());

    Ok(Phase2Result {
        domain_model: layer_evidence(DOMAIN_MODEL_TYPE, &domain, &elements),
        software_model: layer_evidence(SOFTWARE_MODEL_TYPE, &software, &elements),
        implementation_model: layer_evidence(IMPLEMENTATION_MODEL_TYPE, &implementation, &elements),
        validation_report: serde_json::json!({
            "model_id": domain.model_id,
            "semantic_passed": validated["passed"],
            "approved": approved,
            "issues": validated["issues"],
            "counts": gate["counts"],
            "blocked_by": gate["blockedBy"],
        }),
        model_baseline: serde_json::json!({
            "baseline_id": model_baseline.baseline_id,
            "member_count": model_baseline.member_count,
            "members_digest": model_baseline.members_digest,
            "members": members,
        }),
    })
}

/// 平台骨架 → 带来源类别的元素清单（GP-E05～E07 的 `skeleton_elements`）。
///
/// §十一 A6 证据审计抓出的真实缺陷：旧实现读的是 `elements`/`entities` 两个键，而
/// [`DomainModelSkeleton`] 的序列化形状是 `businessObjects`/`domainEvents`/
/// `dataContractFields`/`verificationContracts`——键名对不上时旧写法静默给出空数组，
/// 于是三层模型带着零元素落库而证据形状依旧齐全。这里改成按平台类型反序列化：
/// 形状漂移（`deny_unknown_fields`）会直接失败而不是退回空清单。
pub fn skeleton_elements(skeleton: &Value) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let parsed: DomainModelSkeleton = serde_json::from_value(skeleton.clone()).map_err(|error| {
        std::io::Error::other(format!(
            "requirement.model.map 的骨架不符平台类型 DomainModelSkeleton，拒绝按猜测取元素：{error}"
        ))
    })?;
    let mut elements = Vec::new();
    elements.extend(parsed.business_objects.iter().map(|object| {
        serde_json::json!({
            "kind": "BUSINESS_OBJECT",
            "name": object.name,
            "basis": object.source,
        })
    }));
    elements.extend(parsed.domain_events.iter().map(|event| {
        serde_json::json!({
            "kind": "DOMAIN_EVENT",
            "name": event.name,
            "basis": event.trigger_kind,
        })
    }));
    elements.extend(parsed.data_contract_fields.iter().map(|field| {
        serde_json::json!({
            "kind": "DATA_CONTRACT_FIELD",
            "name": field.name,
            "basis": field.type_hint,
        })
    }));
    elements.extend(parsed.verification_contracts.iter().map(|contract| {
        serde_json::json!({
            "kind": "VERIFICATION_CONTRACT",
            "name": contract.ac_id,
            "basis": contract.statement,
        })
    }));
    if elements.is_empty() {
        return Err(std::io::Error::other(
            "需求映射未派生任何骨架元素：三层模型将退化为空壳，不得继续建模",
        )
        .into());
    }
    Ok(elements)
}

/// 骨架元素里的业务对象即领域实体（与增量阶段追加的实体同形状：name + source）。
fn entities_of(elements: &[Value]) -> Vec<Value> {
    elements
        .iter()
        .filter(|element| element["kind"] == serde_json::json!("BUSINESS_OBJECT"))
        .map(|element| {
            serde_json::json!({
                "name": element["name"],
                "source": element["basis"],
            })
        })
        .collect()
}

/// 一层模型的证据投影：身份、修订与摘要都取自落库回执。
fn layer_evidence(model_type: &str, asset: &AssetRef, elements: &[Value]) -> Value {
    serde_json::json!({
        "model_type": model_type,
        "model_id": asset.model_id,
        "revision_id": asset.revision_id,
        "content_digest": asset.content_digest,
        "skeleton_elements": elements,
    })
}

/// 由骨架元素给出模块视图。
fn module_view(entities: &Value) -> Value {
    let names = entities
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    row.get("name")
                        .or_else(|| row.get("elementName"))
                        .and_then(Value::as_str)
                })
                .map(|name| serde_json::json!({"name": name.to_lowercase(), "components": [name]}))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if names.is_empty() {
        return serde_json::json!([{"name": "application", "components": []}]);
    }
    Value::Array(names)
}

/// 由骨架元素给出实现文件视图。
fn file_view(entities: &Value) -> Value {
    let rows = entities
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|row| {
                    row.get("name")
                        .or_else(|| row.get("elementName"))
                        .and_then(Value::as_str)
                })
                .map(|name| {
                    serde_json::json!({
                        "path": format!("src/{}.rs", name.to_lowercase()),
                        "type": "SOURCE",
                        "maps_to": name,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if rows.is_empty() {
        return Value::Array(Vec::new());
    }
    Value::Array(rows)
}
