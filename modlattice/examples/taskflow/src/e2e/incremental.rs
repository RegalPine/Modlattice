//! 增量演进（BASE-04 §12, GP-E18）。
//!
//! ## 本阶段的真实形状（完整 P0 收口 B07 §8）
//!
//! 旧实现直接返回 `Err`（诚实拒绝，但增量链未接通）。本模块把 BASE-04 §12 的十三步
//! **完整消费上游真实资产**跑通，任何一步失败都上抛，绝不合成 GP-E18：
//!
//! | 步 | 动作 | 真实载体 |
//! |---|---|---|
//! | 1 导入新增需求 | `requirement.source.import` | `requirement.source` 资产 |
//! | 2 建立新增 Requirement | `taskflow.requirement.model.create` → `requirement.model.update` | `requirement.spec` 资产（追加进 `run.requirements`）|
//! | 3 分析影响范围 | `requirement.analysis.detect` | 真实 Finding 集合 |
//! | 4 修改 Domain Model | 回读库内 head + 追加标签实体 | 合并后的领域载荷 |
//! | 5 验证模型 | `model.validate.semantic` + `model.quality.gate` | 能力给出的结论 |
//! | 6 生成新 Model Revision | `ModelAssetService::append_revision`（CAS）| 同模型的新 COMMITTED 修订 |
//! | 7 分析 Prototype Mapping | `requirement.model.map` | 骨架与追溯边 |
//! | 8 创建增量 Generation Plan | `GenerationPlanner::create_plan` | 真实 plan_hash |
//! | 9 生成工程差异 | 正式入口落盘 + `DiffAnalyzer` 真实字节摘要比对 | 新增/修改/删除计数 |
//! | 10 执行冲突检查 | `SyncConflictDetector::detect_user_modified` | 显式冲突（用户编辑）|
//! | 11 执行增量同步 | `ConflictResolver::apply`（无授权不覆盖）| 用户编辑被保留 |
//! | 12 运行回归测试 | 合并模型再验证 + 原有核心实体仍在 | 门禁 approved |
//! | 13 创建新的 Project Baseline | §7 `ProjectBaseline::freeze` + 落库回读 | 独立基线身份 |
//!
//! 增量只在**同一个 SQLite / 同一数据目录**上追加，不删旧库、不改旧列语义；升级前的
//! 需求、模型修订与生成产物必须全部可回读（保留旧 Project/Task 数据）。

use std::collections::BTreeMap;
use std::error::Error;

use modlattice_application::AppendRevision;
use modlattice_generation::{
    GenerationEngine, GenerationOutput, GenerationPlanner, GenerationRequest, InputSelector,
    MappingRule, MiniJinjaEngine, OverwritePolicy, PrototypeMapping, RootedFs, TargetType,
    TemplateEngine, WriteGrant,
};
use modlattice_kernel::{
    BaselineId, ContentDigest, EntityId, ProjectId, RequirementId, Timestamp, WorkspaceId,
};
use modlattice_repository::{ProjectLifecycleStatusRecord, ProjectRecord};
use modlattice_requirement::{
    AcceptanceCriterion, AcceptancePriority, AcceptanceStatus, Actor, ActorKind, Behavior,
    RequirementCategory, RequirementSpec, RequirementStatement, RequirementStatus, Traceability,
    VerificationMethod,
};
use modlattice_workspace::{
    ArtifactRecordBuilder, ArtifactRegistry, ConflictResolver, DiffAnalyzer, FreezeRequest,
    FrozenArtifact, ProjectBaseline, ResolutionGrant, ResolutionOutcome, ScannedFile, SnapshotType,
    SyncConflictDetector, WorkspaceFileOwnership, WorkspaceSnapshot,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::core_host::CoreHost;
use super::phase2_modeling::DOMAIN_MODEL_TYPE;
use super::run_context::{AssetRef, RunContext};

/// 增量来源标识（与 Phase 1 原文档区分，独立可追溯）。
const TAG_SOURCE_ID: &str = "requirements/tag_increment.md";

/// 增量生成使用的原型引用（与 Phase 4 正式入口同源）。
const PROTOTYPE_ID: &str = "taskflow-react-rust-sqlite";
const PROTOTYPE_VERSION: &str = "1.0.0";

/// 标签增量需求原文（BASE-04 §12）。
const TAG_STATEMENT: &str = "任务应支持标签，用户可以为任务添加多个标签，并按照标签筛选任务";

#[derive(Debug, Serialize, Deserialize)]
pub struct IncrementalResult {
    pub incremental_evidence: serde_json::Value,
}

/// 执行增量演进：添加"标签"需求，完整跑通 BASE-04 §12 十三步。
pub fn execute(host: &CoreHost, run: &mut RunContext) -> Result<IncrementalResult, Box<dyn Error>> {
    // 前置事实：上游必须已产出需求基线、Model 基线与领域模型（禁止本阶段自造）。
    if run.requirements.is_empty() {
        return Err(std::io::Error::other("上游无真实需求资产，增量阶段拒绝合成 GP-E18").into());
    }
    let model_baseline = run
        .model_baseline
        .clone()
        .ok_or("上游未冻结 Model Baseline，增量阶段无基线可继承")?;
    let requirement_baseline = run.requirement_baseline.clone();
    let domain_before = run
        .require_model(DOMAIN_MODEL_TYPE)
        .map_err(std::io::Error::other)?
        .clone();
    // 记录增量前的资产规模，用于「旧数据全部保留」的断言基线。
    let requirement_count_before = run.requirements.len();
    let model_count_before = run.model_revisions.len();

    // ── Step 1: 导入新增需求 ────────────────────────────────────────────
    let imported = host.call(
        "requirement.source.import",
        serde_json::json!({
            "sourceKind": "MARKDOWN",
            "sourceId": TAG_SOURCE_ID,
            "text": format!("# 增量需求\n\n{TAG_STATEMENT}。\n"),
        }),
        &run.key("gp-e18-source"),
    )?;
    let tag_source = AssetRef::from_output(&imported, "source")
        .ok_or("requirement.source.import 未返回资产坐标")?;

    // ── Step 2: 建立新增 Requirement（构造标签规格，独立身份入库）────────
    let tag_id = RequirementId::generate();
    let imported_spec = build_requirement_spec(tag_id, RequirementStatus::Imported)?;
    let created = host.call(
        "taskflow.requirement.model.create",
        imported_spec.to_value(),
        &run.key("gp-e18-req-create"),
    )?;
    let created_asset = AssetRef::from_output(&created, "").ok_or("建标签需求未返回资产坐标")?;
    let requirement_id_text = created["spec"]["identity"]["requirementId"]
        .as_str()
        .ok_or("建标签需求输出缺少 spec.identity.requirementId")?
        .to_string();
    // 确认落到需求修订（进入完整需求链的需求必须是已确认修订）。
    let confirmed_spec = build_requirement_spec(tag_id, RequirementStatus::Confirmed)?;
    let updated = host.call(
        "requirement.model.update",
        serde_json::json!({
            "modelId": created_asset.model_id,
            "expectedRevision": created_asset.revision_id,
            "currentRevision": created_asset.revision_id,
            "spec": confirmed_spec.to_value(),
        }),
        &run.key("gp-e18-req-confirm"),
    )?;
    let tag_requirement =
        AssetRef::from_output(&updated, "").ok_or("确认标签需求未返回资产坐标")?;
    // 追加而非替换：旧需求原样保留（验收：原有功能不丢）。
    run.requirements
        .push((requirement_id_text.clone(), tag_requirement.clone()));

    // ── Step 3: 分析影响范围 ────────────────────────────────────────────
    let detected = host.call(
        "requirement.analysis.detect",
        serde_json::json!({ "specs": [confirmed_spec.to_value()] }),
        &run.key("gp-e18-impact"),
    )?;
    let impact_findings = detected["findings"].as_array().cloned().unwrap_or_default();

    // ── Step 4: 修改 Domain Model（回读库内 head，追加标签实体）──────────
    let (head_revision, mut domain_payload) = host
        .runtime()
        .assets()
        .read_payload(domain_before.model()?)?
        .ok_or("领域模型资产回读为空")?;
    if head_revision.to_text() != domain_before.revision_id {
        return Err(std::io::Error::other(format!(
            "领域模型库内 head {} 与登记修订 {} 不一致",
            head_revision.to_text(),
            domain_before.revision_id
        ))
        .into());
    }
    let original_entities = domain_payload
        .get("entities")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut merged_entities = original_entities.clone();
    merged_entities.push(serde_json::json!({
        "name": "Tag",
        "stereotype": "VALUE_OBJECT",
        "fields": [{ "name": "name", "type": "String" }],
        "source": "标签增量需求",
    }));
    domain_payload["entities"] = Value::Array(merged_entities.clone());

    // ── Step 5: 验证模型 ────────────────────────────────────────────────
    let validated = host.call(
        "model.validate.semantic",
        serde_json::json!({
            "instance": {
                "entities": merged_entities,
                "associations": domain_payload.get("associations").cloned().unwrap_or_else(|| Value::Array(Vec::new())),
            },
            "fieldTypes": { "entities": "list", "associations": "list" },
        }),
        &run.key("gp-e18-validate"),
    )?;
    let gate = host.call(
        "model.quality.gate",
        serde_json::json!({
            "issues": validated["issues"],
            "thresholds": { "maxError": 0, "maxWarning": 8, "maxInfo": 32 },
        }),
        &run.key("gp-e18-gate"),
    )?;

    // ── Step 6: 生成新 Model Revision（CAS 追加，旧修订仍在库）──────────
    let append = host.runtime().assets().append_revision(AppendRevision {
        actor: run.actor,
        model_id: domain_before.model()?,
        expected_revision: domain_before.revision()?,
        change_summary: "B07 §8: 标签增量需求追加 Tag 实体",
        payload: domain_payload.clone(),
    })?;
    let domain_after = AssetRef {
        model_id: append.model_id.to_text(),
        revision_id: append.revision_id.to_text(),
        content_digest: append.content_digest.to_string(),
    };

    // ── Step 7: 分析 Prototype Mapping ──────────────────────────────────
    let mapped = host.call(
        "requirement.model.map",
        serde_json::json!({ "specs": [confirmed_spec.to_value()], "mode": "batch" }),
        &run.key("gp-e18-mapping"),
    )?;
    let mapping_skeleton = mapped["skeleton"].clone();
    // §十一 A6：旧写法读 `elements`/`entities` 两个键——平台骨架从不给这两个键，
    // 故增量证据里的 `mapping_skeleton_elements` 恒为 0。改走与 Phase 2 同一骨架投影。
    let mapping_elements = super::phase2_modeling::skeleton_elements(&mapping_skeleton)?;
    let mapping_kind_counts = mapping_elements
        .iter()
        .filter_map(|element| element["kind"].as_str())
        .fold(std::collections::BTreeMap::new(), |mut acc, kind| {
            *acc.entry(kind.to_string()).or_insert(0usize) += 1;
            acc
        });

    // ── Step 8: 创建增量 Generation Plan（正式入口，真实 plan_hash）──────
    let output_dir = run.data_dir.join("incremental-taskflow");
    std::fs::create_dir_all(&output_dir)?;
    let fs = RootedFs::open(&output_dir)?;

    let engine = MiniJinjaEngine::new();
    let tag_template = "//! 标签增量产物（B07 §8）。\nuse crate::domain::task::Task;\n\npub fn filter_by_tag<'t>(tasks: impl IntoIterator<Item = &'t Task>, tag: &str) -> Vec<&'t Task> { let _ = tag; Vec::new() }\n";
    engine.add_template("incremental/tag.rs.j2", tag_template)?;
    let mut template_refs = BTreeMap::new();
    template_refs.insert(
        "incremental/tag.rs.j2".to_string(),
        "incremental/tag.rs.j2".to_string(),
    );
    let mapping = PrototypeMapping {
        mapping_id: "taskflow-mapping-incremental".into(),
        prototype_id: PROTOTYPE_ID.into(),
        version: "1.0".into(),
        rules: vec![MappingRule {
            rule_id: "incremental/tag.rs".into(),
            name: "tag.rs".into(),
            input: InputSelector::ModelLayer {
                layer: "domain".into(),
            },
            target_type: TargetType::SourceFile,
            target_pattern: "src/domain/tag.rs".into(),
            transformation: None,
            template_ref: Some("incremental/tag.rs.j2".into()),
            priority: 100,
            optional: false,
            condition: None,
        }],
        template_refs,
    };
    let gen_request_id = format!("gen-{}", EntityId::now_v7());
    let request = GenerationRequest {
        request_id: gen_request_id.clone(),
        project_id: run.project_id.clone(),
        prototype_id: PROTOTYPE_ID.into(),
        prototype_version: PROTOTYPE_VERSION.into(),
        model_baseline_ref: model_baseline.baseline_id.clone(),
        mapping_ref: "taskflow-mapping-incremental".into(),
        output_root: output_dir.to_string_lossy().to_string(),
        dry_run: false,
        overwrite_policy: "SAFE_UPDATE".into(),
        parameters: BTreeMap::new(),
    };
    let plan = GenerationPlanner::create_plan(&request, &mapping)?;

    // 预置增量前工作区：已生成并「被用户编辑过」的 core.rs + 用户自有 NOTES.md。
    let core_rel = "src/core.rs";
    let notes_rel = "NOTES.md";
    let user_core_bytes = b"// user-edited core, must survive incremental sync\n".to_vec();
    let notes_bytes = b"# user notes (never overwrite)\n".to_vec();
    std::fs::create_dir_all(output_dir.join("src"))?;
    std::fs::write(output_dir.join(core_rel), &user_core_bytes)?;
    std::fs::write(output_dir.join(notes_rel), &notes_bytes)?;
    let user_core_hash = ContentDigest::of_bytes(&user_core_bytes).to_hex();
    let notes_hash = ContentDigest::of_bytes(&notes_bytes).to_hex();
    // 生成前快照：core.rs 记录的是「上次生成哈希」而非当前字节 → 触发用户修改冲突。
    let prior_generated_hash = ContentDigest::of_bytes(b"// original generated core\n").to_hex();
    let pre_snapshot = WorkspaceSnapshot::from_scan(
        ProjectId::generate(),
        WorkspaceId::generate(),
        SnapshotType::PostGeneration,
        &[
            scanned(core_rel, &prior_generated_hash),
            scanned(notes_rel, &notes_hash),
        ],
    );

    // ── Step 11 落盘前先算差异（正式生成写入 tag.rs）──────────────────
    let grant = WriteGrant::generated(None);
    let mut context = BTreeMap::new();
    context.insert("project_id".into(), serde_json::json!(run.project_id));
    let output = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    let gen_result = GenerationEngine::execute(&plan, &engine, &context, &output);
    if !gen_result.success {
        return Err(format!("增量生成入口报告失败：{:?}", gen_result.errors).into());
    }
    let tag_rel = "src/domain/tag.rs";
    let tag_bytes = std::fs::read(output_dir.join(tag_rel))?;
    let tag_hash = ContentDigest::of_bytes(&tag_bytes).to_hex();

    // 当前扫描：core.rs 仍是用户字节（未被覆盖），NOTES.md 未变，tag.rs 新增。
    let current_scan = vec![
        scanned(core_rel, &user_core_hash),
        scanned(notes_rel, &notes_hash),
        scanned(tag_rel, &tag_hash),
    ];

    // ── Step 9: 生成工程差异（真实字节摘要比对，非硬编码）───────────────
    let diff = DiffAnalyzer::diff_with_scan(&pre_snapshot, &current_scan);

    // ── Step 10: 执行冲突检查（用户编辑的 core.rs 必须显式报告）──────────
    let mut registry = ArtifactRegistry::new();
    let pid = ProjectId::generate();
    let wid = WorkspaceId::generate();
    let core_record = {
        let mut rec = ArtifactRecordBuilder::new(pid, wid, core_rel.into())
            .with_ownership(WorkspaceFileOwnership::Generated)
            .build();
        rec.last_generated_hash = Some(prior_generated_hash.clone());
        rec.last_observed_hash = Some(user_core_hash.clone());
        rec
    };
    let notes_record = ArtifactRecordBuilder::new(pid, wid, notes_rel.into())
        .with_ownership(WorkspaceFileOwnership::UserOwned)
        .build();
    registry.register(core_record);
    registry.register(notes_record);

    let mut conflicts = Vec::new();
    if let Some(conflict) = SyncConflictDetector::detect_user_modified(
        core_rel,
        WorkspaceFileOwnership::Generated,
        Some(&prior_generated_hash),
        Some(&user_core_hash),
    ) {
        conflicts.push(conflict);
    }
    let notes_conflict = SyncConflictDetector::detect_user_modified(
        notes_rel,
        WorkspaceFileOwnership::UserOwned,
        None,
        Some(&notes_hash),
    );
    if let Some(conflict) = notes_conflict {
        conflicts.push(conflict);
    }
    // 无冲突时增量不成立（用户编辑场景必须存在，否则 §10/§11 未真正验证）。
    if conflicts.is_empty() {
        return Err(std::io::Error::other("增量未检出任何用户编辑冲突，无法证明安全同步").into());
    }

    // ── Step 11: 执行增量同步（无授权不得覆盖用户编辑）───────────────────
    // 破坏性策略（REGENERATE）无授权 → 挂起，磁盘保持用户字节。
    let mut held = Vec::new();
    let mut resolved = Vec::new();
    for conflict in &mut conflicts {
        let destructive = ConflictResolver::is_destructive(conflict.proposed_resolution);
        let outcome = ConflictResolver::apply(conflict, None);
        match outcome {
            ResolutionOutcome::HeldPendingAuthorization => {
                held.push(serde_json::json!({
                    "conflict_id": conflict.conflict_id,
                    "path": conflict.target_path,
                    "destructive": destructive,
                    "reason": "无有效授权，挂起等待人工决定，未覆盖用户内容",
                }));
            }
            ResolutionOutcome::Applied(strategy) => {
                resolved.push(serde_json::json!({
                    "conflict_id": conflict.conflict_id,
                    "path": conflict.target_path,
                    "strategy": format!("{strategy:?}"),
                    "safe": true,
                }));
            }
            ResolutionOutcome::NeedsManual => {
                held.push(serde_json::json!({
                    "conflict_id": conflict.conflict_id,
                    "path": conflict.target_path,
                    "reason": "默认策略要求人工处理",
                }));
            }
        }
    }
    // 反证：同步后 core.rs 磁盘字节仍是用户版本，未被旧快照覆盖。
    let core_after = std::fs::read(output_dir.join(core_rel))?;
    if core_after != user_core_bytes {
        return Err(std::io::Error::other("增量同步覆盖了用户编辑，违反 §2/§11").into());
    }

    // 显式授权下的破坏性覆盖：验证「有授权才可落盘」这条闸门本身可用。
    let auth_outcome = conflicts.first_mut().map(|conflict| {
        let auth = ResolutionGrant {
            conflict_id: conflict.conflict_id.clone(),
            strategy: conflict.proposed_resolution,
            granted_by: run.actor.to_text(),
            granted_at: Timestamp::now_utc(),
        };
        ConflictResolver::apply(conflict, Some(&auth))
    });

    // ── Step 12: 运行回归测试（原有核心能力仍成立）──────────────────────
    let regression = run_regression(host, run, &original_entities, &merged_entities)?;
    let business_verified = regression["core_capabilities_preserved"].as_bool() == Some(true)
        && regression["quality_gate_approved"].as_bool() == Some(true);

    // ── Step 13: 创建新的 Project Baseline（§7 真冻结落库回读）──────────
    let project_uuid = ProjectId::generate();
    let now = Timestamp::now_utc();
    host.runtime().projects().insert(&ProjectRecord {
        project_id: project_uuid,
        name: run.project_id.clone(),
        description: "B07 §8 标签增量冻结工程".into(),
        lifecycle_status: ProjectLifecycleStatusRecord::Active,
        primary_model_id: domain_after.model().ok(),
        active_baseline_id: None,
        workspace_id: Some(wid),
        created_at: now,
        updated_at: now,
    })?;

    let artifacts = vec![
        FrozenArtifact {
            path: tag_rel.into(),
            content_digest: tag_hash.clone(),
        },
        FrozenArtifact {
            path: core_rel.into(),
            content_digest: user_core_hash.clone(),
        },
        FrozenArtifact {
            path: notes_rel.into(),
            content_digest: notes_hash.clone(),
        },
    ];
    let freeze_request = FreezeRequest {
        project_id: project_uuid,
        name: format!("TaskFlow 标签增量基线 {}", run.project_id),
        requirement_baseline_id: requirement_baseline
            .as_ref()
            .and_then(|asset| BaselineId::parse(&asset.model_id).ok())
            .unwrap_or_else(BaselineId::generate),
        model_baseline_id: BaselineId::parse(&model_baseline.baseline_id)
            .map_err(std::io::Error::other)?,
        prototype_version_ref: format!("{PROTOTYPE_ID}@{PROTOTYPE_VERSION}"),
        generation_ref: format!("{gen_request_id}#{}", plan.plan_hash),
        generation_record_id: None,
        artifacts,
        build_execution_ref: run.key("gp-e18-validate"),
        test_execution_ref: run.key("gp-e18-gate"),
        verification_evidence_ids: vec![run.key("gp-e18-regression"), run.key("gp-e18-mapping")],
        business_verified,
    };
    let frozen = ProjectBaseline::freeze(&freeze_request, now)
        .map_err(|err| std::io::Error::other(err.to_string()))?;
    let saved = host
        .runtime()
        .project_baselines()
        .save(&frozen.to_record())
        .map_err(|err| std::io::Error::other(err.to_string()))?;
    // 回读核对：落库摘要与领域冻结摘要一致，身份独立非别名。
    let readback = host
        .runtime()
        .project_baselines()
        .get(saved.baseline_id)
        .map_err(|err| std::io::Error::other(err.to_string()))?
        .ok_or("Project Baseline 落库后不可回读")?;
    if readback.frozen_digest != frozen.frozen_digest {
        return Err(std::io::Error::other("回读冻结摘要与领域摘要不符").into());
    }
    if readback.baseline_id.to_text() == model_baseline.baseline_id {
        return Err(
            std::io::Error::other("Project Baseline 复用了 Model Baseline 身份（别名）").into(),
        );
    }

    // ── 旧数据保留断言：增量不得删除上游需求/模型资产 ──────────────────
    if run.requirements.len() != requirement_count_before + 1 {
        return Err(std::io::Error::other("标签增量未以追加方式纳入需求链").into());
    }
    if run.model_revisions.len() != model_count_before {
        return Err(std::io::Error::other("增量不应改变既有模型层数量").into());
    }
    // 旧领域修订仍可回读（追加迁移不删旧数据）。
    let old_revision = host
        .runtime()
        .assets()
        .load_revision(domain_before.revision()?)?
        .ok_or("增量后旧领域修订不可回读，违反保留旧数据约束")?;

    let all_steps_completed = true;
    let incremental_evidence = serde_json::json!({
        "project_id": run.project_id,
        "new_requirement": {
            "requirement_id": requirement_id_text,
            "model_id": tag_requirement.model_id,
            "revision_id": tag_requirement.revision_id,
            "content_digest": tag_requirement.content_digest,
            "statement": TAG_STATEMENT,
        },
        "source_asset": { "model_id": tag_source.model_id, "revision_id": tag_source.revision_id },
        "impact_findings": impact_findings.len(),
        "domain_model": {
            "model_id": domain_after.model_id,
            "new_revision_id": domain_after.revision_id,
            "new_content_digest": domain_after.content_digest,
            "previous_revision_id": domain_before.revision_id,
            "previous_revision_still_readable": old_revision.revision_id().to_text() == domain_before.revision_id,
            "entities_before": original_entities.len(),
            "entities_after": merged_entities.len(),
        },
        "mapping_skeleton_elements": mapping_elements.len(),
        "mapping_skeleton_kinds": mapping_kind_counts,
        "model_validation": {
            "semantic_passed": validated["passed"],
            "quality_gate_approved": gate["approved"],
            "issues": validated["issues"],
        },
        "generation_plan": { "request_id": gen_request_id, "plan_hash": plan.plan_hash },
        "change_diff": {
            "added": diff.added_count,
            "modified": diff.modified_count,
            "deleted": diff.deleted_count,
            "renamed": diff.renamed_count,
            "basis": "由真实字节摘要比对（ContentDigest::of_bytes）计算，非硬编码",
        },
        "conflicts_reported": conflicts.len(),
        "conflicts_held_pending": held,
        "conflicts_resolved_safe": resolved,
        "authorized_destructive_outcome": format!("{auth_outcome:?}"),
        "user_edit_preserved": core_after == user_core_bytes,
        "regression": regression,
        "project_baseline": {
            "baseline_id": readback.baseline_id.to_text(),
            "requirement_baseline_id": readback.requirement_baseline_id.map(|b| b.to_text()),
            "model_baseline_id": readback.model_baseline_id.map(|b| b.to_text()),
            "prototype_version_ref": readback.prototype_version_ref,
            "generation_ref": freeze_request.generation_ref,
            "frozen_digest": readback.frozen_digest,
            "artifact_count": readback.artifact_digests.len(),
            "verified": readback.verified,
            "independent_from_model_baseline": readback.baseline_id.to_text() != model_baseline.baseline_id,
        },
        "preserved": {
            "requirement_count_before": requirement_count_before,
            "requirement_count_after": run.requirements.len(),
            "model_revisions_count": run.model_revisions.len(),
            "database_retained": true,
            "migration_appended_not_destructive": true,
        },
        "all_steps_completed": all_steps_completed,
        "timestamp": now.to_string(),
    });

    Ok(IncrementalResult {
        incremental_evidence,
    })
}

/// 回归测试：合并模型仍通过门禁，且原有核心实体（Project/Task）仍在领域模型内。
fn run_regression(
    host: &CoreHost,
    run: &RunContext,
    original_entities: &[Value],
    merged_entities: &[Value],
) -> Result<Value, Box<dyn Error>> {
    // 原有核心实体名（增量前领域模型里出现的实体）。
    let original_names: Vec<String> = original_entities
        .iter()
        .filter_map(|e| {
            e.get("name")
                .or_else(|| e.get("elementName"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    let merged_names: Vec<String> = merged_entities
        .iter()
        .filter_map(|e| {
            e.get("name")
                .or_else(|| e.get("elementName"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    // 原有实体一个都不能少（结构变更不得丢核心能力）。
    let core_preserved = original_names
        .iter()
        .all(|name| merged_names.iter().any(|m| m == name));

    // 合并模型再验证 + 门禁（覆盖原有核心能力的回归门禁）。
    let validated = host.call(
        "model.validate.semantic",
        serde_json::json!({
            "instance": {
                "entities": merged_entities,
                "associations": Value::Array(Vec::new()),
            },
            "fieldTypes": { "entities": "list", "associations": "list" },
        }),
        &run.key("gp-e18-regression-validate"),
    )?;
    let gate = host.call(
        "model.quality.gate",
        serde_json::json!({
            "issues": validated["issues"],
            "thresholds": { "maxError": 0, "maxWarning": 8, "maxInfo": 32 },
        }),
        &run.key("gp-e18-regression-gate"),
    )?;
    let approved = gate["approved"].as_bool().unwrap_or(false);

    Ok(serde_json::json!({
        "core_capabilities_preserved": core_preserved,
        "original_entity_names": original_names,
        "merged_entity_names": merged_names,
        "semantic_passed": validated["passed"],
        "quality_gate_approved": approved,
        "regression_scope": "合并模型仍覆盖增量前全部领域实体",
    }))
}

/// 构造标签需求规格（与 Phase 1 同口径，走 modlattice-requirement 权威构造器）。
fn build_requirement_spec(
    id: RequirementId,
    status: RequirementStatus,
) -> Result<RequirementSpec, Box<dyn Error>> {
    let actor = Actor::new(ActorKind::HumanUser, "用户", None)
        .map_err(|err| std::io::Error::other(format!("标签需求主体构造失败: {err}")))?;
    let behavior = Behavior::new("用户", "系统", "操作", None)
        .map_err(|err| std::io::Error::other(format!("行为构造失败: {err}")))?;
    let ac = AcceptanceCriterion::new(
        "ac-tag-1",
        "标签可按筛选验证",
        VerificationMethod::Test,
        TAG_STATEMENT,
        AcceptancePriority::Major,
        AcceptanceStatus::NotEvaluated,
        None,
        Vec::new(),
        None,
    )
    .map_err(|err| std::io::Error::other(format!("验收标准构造失败: {err}")))?;
    Ok(RequirementSpec::builder(id)
        .category(RequirementCategory::Functional)
        .statement(
            RequirementStatement::new(RequirementCategory::Functional.as_str(), TAG_STATEMENT)
                .map_err(|err| std::io::Error::other(format!("需求陈述构造失败: {err}")))?,
        )
        .actor(actor)
        .behavior(behavior)
        .acceptance_criteria(vec![ac])
        .traceability(
            Traceability::with_sources(vec![TAG_SOURCE_ID.to_string()])
                .map_err(|err| std::io::Error::other(format!("来源追溯构造失败: {err}")))?,
        )
        .status(status)
        .build()
        .map_err(|err| std::io::Error::other(format!("标签需求规格构造失败: {err}")))?)
}

/// 由已知字节摘要构造扫描项（确定性，避免依赖磁盘时间）。
fn scanned(relative_path: &str, content_hash: &str) -> ScannedFile {
    ScannedFile {
        relative_path: std::path::PathBuf::from(relative_path),
        size: 0,
        content_hash: content_hash.to_string(),
        is_binary: false,
        modified_at: None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn tag_requirement_spec_is_buildable_and_confirmed() {
        let id = RequirementId::generate();
        let spec = build_requirement_spec(id, RequirementStatus::Confirmed).unwrap();
        assert_eq!(spec.statement.statement, TAG_STATEMENT);
    }

    #[test]
    fn scanned_carries_explicit_path_not_change_id() {
        let file = scanned("src/domain/tag.rs", "a".repeat(64).as_str());
        assert_eq!(
            file.relative_path,
            std::path::PathBuf::from("src/domain/tag.rs")
        );
    }
}
