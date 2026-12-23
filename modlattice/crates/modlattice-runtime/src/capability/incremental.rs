//! P7 增量失效 Capability 入口（MLT-MODEL-POC-17 §8.3 / MDP7-02，A14）。
//!
//! **职责**：落地一条能力 `model.incremental.analyze`——给定变更根资产与变更类别，编排三段既有
//! 能力，产「受影响集 + 失效处置 + 不确定标注 + 超限阻断」报告：
//! 1. 复用 `modlattice-traceability::impact::ImpactAnalyzer`（既有有界 BFS）取受影响资产集；
//! 2. 逐受影响项经 model 侧纯函数
//!    [`modlattice_model::formal_semantic::invalidation_rule`] 映射为 [`InvalidationDecision`]
//!    （`uncertain = impact_type == Unknown`）；
//! 3. 对触发失效的项经 [`TraceRepository::invalidate_relationship`] 落失效（保留历史，非物理删）。
//!
//! **零第二套图算法（计划 §10 硬约束）**：影响**传播**一律复用 traceability 的 `ImpactAnalyzer`，
//! 本入口**绝不内联任何图遍历**；model 侧只承载纯失效规则（`incremental.rs`），二者经此装配衔接。
//!
//! **零第二套引擎路径**：本入口只做治理编排（影响分析 + 失效落边），**绝不解引用任何求解执行
//! 结构**——增量分析不是证明执行，求解仍只汇入既有 `model.verify.formal`。`architecture.rs` 的
//! `incremental_capability_entry_snapshot_and_no_second_engine_path` 扫本文件源码坐实此点。
//!
//! **确定性**：受影响项按 `asset_ref` 稳定序，同输入两次产同 `impactDigest`（可复现失效集）。
//! 达节点上限→`blocked=true`（BLOCKED 非 OOM）；不确定影响→显式列入 `indeterminate` 报告，绝不静默。

use std::sync::{Arc, OnceLock};

use modlattice_capability::{
    CapabilityError, CapabilityHandler, CapabilityInput, CapabilityOutput, CapabilityResult,
    IdempotencyPolicy, RiskLevel, SideEffect,
};
use modlattice_kernel::{ContentDigest, canonical};
use modlattice_model::formal_semantic::{
    ChangeClass, InvalidationDecision, impact_refs_truncated, invalidation_rule,
};
use modlattice_repository::{Page, TraceKind, TraceRelationshipStatus, TraceRepository};
use modlattice_traceability::impact::ImpactAnalyzer;
use serde_json::Value;

use super::model::ModelCapabilitySpec;

/// 增量能力版本戳。
pub const INCREMENTAL_CAPABILITY_VERSION: &str = "1.0.0";

// ─────────────────────────────────────────────────────────────────────────────
// 能力登记表（独立 OnceLock，恰 1 行；不回填 model/consistency/fsir 快照）
// ─────────────────────────────────────────────────────────────────────────────

/// 增量失效能力登记表。
///
/// 沿用 P4/P5/P6 确立的 OCP 先例：独立登记表 + 同一条 `CoreRuntime::ensure_active` 注册链，
/// 不新建第二套注册体系，也不回写既有契约快照。首期恰 1 行 `model.incremental.analyze`。
#[must_use]
pub fn incremental_catalogue() -> &'static [ModelCapabilitySpec] {
    static CATALOGUE: OnceLock<Vec<ModelCapabilitySpec>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        vec![ModelCapabilitySpec {
            id: "model.incremental.analyze",
            title: "增量影响分析与证明失效",
            purpose: "给定变更根与变更类别，复用 traceability::ImpactAnalyzer（有界 BFS）取受影响集，\n             经 model 侧失效规则映射处置，对触发项落 invalidate_relationship（保留历史）；\n             不确定影响显式标注，超限 BLOCKED 非 OOM。零第二套图算法、零第二套引擎路径。",
            risk: RiskLevel::R0,
            permission: "model:incremental-analyze",
            side_effect: SideEffect::ReadOnly,
            idempotency: IdempotencyPolicy::None,
            input_schema: serde_json::json!({
                "type": "object",
                "required": ["rootRef", "changeClass"],
                "properties": {
                    "rootRef": { "type": "string" },
                    "changeClass": {
                        "type": "string",
                        "enum": [
                            "TYPE_CHANGED",
                            "CONSTRAINT_CHANGED",
                            "MAPPING_CHANGED",
                            "ASSUMPTION_CHANGED",
                            "ABSTRACTION_CHANGED",
                            "DEPENDENCY_CHANGED"
                        ]
                    }
                }
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "required": ["affected", "invalidations", "indeterminate", "blocked", "impactDigest"],
                "properties": {
                    "affected": { "type": "array", "items": { "type": "object" } },
                    "invalidations": { "type": "array", "items": { "type": "string" } },
                    "indeterminate": { "type": "array", "items": { "type": "string" } },
                    "blocked": { "type": "boolean" },
                    "impactDigest": { "type": "string" },
                    "warnings": { "type": "array", "items": { "type": "string" } }
                }
            }),
        }]
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Handler
// ─────────────────────────────────────────────────────────────────────────────

/// 增量失效能力 Handler（持追溯端口，复用既有 `ImpactAnalyzer` + `invalidate_relationship`）。
pub struct IncrementalHandler {
    spec: &'static ModelCapabilitySpec,
    traces: Option<Arc<dyn TraceRepository>>,
}

impl IncrementalHandler {
    /// 为指定能力规格构造 Handler（无追溯端口，仅登记表快照测试用）。
    #[must_use]
    pub fn new(spec: &'static ModelCapabilitySpec) -> Self {
        Self { spec, traces: None }
    }

    /// 注入追溯端口：影响分析读边、失效落边均需它。
    #[must_use]
    pub fn with_traces(
        spec: &'static ModelCapabilitySpec,
        traces: Arc<dyn TraceRepository>,
    ) -> Self {
        Self {
            spec,
            traces: Some(traces),
        }
    }
}

impl CapabilityHandler for IncrementalHandler {
    fn capability_id(&self) -> &str {
        self.spec.id
    }

    fn handler_id(&self) -> &str {
        // 与 Fsir/Consistency 同法：从登记表派生与能力 ID 不同形的 Handler ID（§5.1）。
        static IDS: OnceLock<Vec<(&str, String)>> = OnceLock::new();
        let table = IDS.get_or_init(|| {
            incremental_catalogue()
                .iter()
                .map(|s| (s.id, s.handler_id()))
                .collect()
        });
        table
            .iter()
            .find(|(id, _)| *id == self.spec.id)
            .map(|(_, h)| h.as_str())
            .unwrap_or(self.spec.id)
    }

    fn execute(
        &self,
        context: &modlattice_kernel::ExecutionContext,
        input: CapabilityInput,
    ) -> CapabilityResult<CapabilityOutput> {
        let body = input.as_value();
        match self.spec.id {
            "model.incremental.analyze" => self.run_impact_analyze(context, body),
            other => Err(CapabilityError::invalid_field(
                "/capability",
                format!("未知增量能力：{other}"),
            )),
        }
    }
}

impl IncrementalHandler {
    /// `model.incremental.analyze`：影响分析（复用 traceability）→ 失效规则（model）→ 落失效。
    fn run_impact_analyze(
        &self,
        _context: &modlattice_kernel::ExecutionContext,
        body: &Value,
    ) -> CapabilityResult<CapabilityOutput> {
        let repo = self.traces.as_ref().ok_or_else(|| {
            CapabilityError::invalid_field(
                "/capability",
                "增量分析需追溯端口（未注入 TraceRepository）".to_string(),
            )
        })?;
        let root_ref = required_text(body, "rootRef")?;
        let change =
            parse_change_class(body.get("changeClass").and_then(Value::as_str).ok_or_else(
                || CapabilityError::invalid_field("/input/changeClass", "changeClass 必填"),
            )?)
            .ok_or_else(|| {
                CapabilityError::invalid_field(
                    "/input/changeClass",
                    "未知变更类别（须取 ChangeClass 六值之一）".to_string(),
                )
            })?;

        // 段 1：影响传播——复用既有有界 BFS，绝不内联遍历。
        let analyzer = ImpactAnalyzer::new(Arc::clone(repo));
        let result = analyzer
            .analyze(&root_ref)
            .map_err(|e| CapabilityError::invalid_field("/impact", format!("影响分析失败：{e}")))?;

        // 有界护栏：受影响集超 MAX_IMPACT_REFS 或 BFS 达节点上限 → BLOCKED（非 OOM），仍呈现已有结果。
        let blocked =
            impact_refs_truncated(result.affected_assets.len()) || !result.warnings.is_empty();

        // 段 2 + 段 3：逐项映射失效处置；触发项落 invalidate_relationship（保留历史）。
        let mut affected: Vec<Value> = Vec::new();
        let mut invalidations: Vec<String> = Vec::new();
        let mut indeterminate: Vec<String> = Vec::new();

        for asset in &result.affected_assets {
            // 不确定影响显式标记：ImpactType::Unknown → uncertain=true。
            let uncertain =
                asset.impact_type == modlattice_traceability::impact::ImpactType::Unknown;
            let decision = invalidation_rule(change, asset.depth, uncertain);

            affected.push(serde_json::json!({
                "assetRef": asset.asset_ref,
                "impactType": asset.impact_type.as_str(),
                "depth": asset.depth,
                "decision": decision.as_str(),
            }));

            match decision {
                InvalidationDecision::Indeterminate => {
                    indeterminate.push(asset.asset_ref.clone());
                }
                d if d.triggers_invalidation() => {
                    // 失效落边：定位 via→asset_ref 的传播边关系，置 Invalidated（保留历史）。
                    if let Some(relationship_id) = locate_edge_relationship(
                        repo,
                        asset.via.as_deref(),
                        &asset.asset_ref,
                        asset.relation,
                    )? {
                        let _ = repo.invalidate_relationship(&relationship_id);
                        invalidations.push(asset.asset_ref.clone());
                    }
                }
                // Unchanged：既不触发失效，也无需标注（本规则对确定变更不会返回 Unchanged）。
                _ => {}
            }
        }

        // 确定性稳定序：受影响项按 asset_ref 升序（同输入必同序 → 同 impactDigest）。
        affected.sort_by(|a, b| {
            let ka = a.get("assetRef").and_then(Value::as_str).unwrap_or("");
            let kb = b.get("assetRef").and_then(Value::as_str).unwrap_or("");
            ka.cmp(kb)
        });
        invalidations.sort();
        indeterminate.sort();

        // 摘要单一口径：canonical + ContentDigest（ADR-017），证「同输入失效集可复现」。
        let impact_digest = canonical_digest(&serde_json::json!({
            "affected": affected,
            "invalidations": invalidations,
            "indeterminate": indeterminate,
            "blocked": blocked,
        }))?;

        CapabilityOutput::object(serde_json::json!({
            "affected": affected,
            "invalidations": invalidations,
            "indeterminate": indeterminate,
            "blocked": blocked,
            "impactDigest": impact_digest.to_string(),
            "warnings": result.warnings,
        }))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// 纯辅助（无副作用）
// ─────────────────────────────────────────────────────────────────────────────

fn required_text(body: &Value, key: &str) -> CapabilityResult<String> {
    body.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            CapabilityError::invalid_field(format!("/input/{key}"), format!("{key} 必填"))
        })
}

/// 定位 `from`→`to` 的传播边关系 ID（用于失效）；找不到则 None（无 Active 边可失效）。
fn locate_edge_relationship(
    repo: &Arc<dyn TraceRepository>,
    from: Option<&str>,
    to: &str,
    kind: TraceKind,
) -> CapabilityResult<Option<String>> {
    let Some(from) = from else { return Ok(None) };
    let page = repo
        .edges_from_with_status(
            from,
            Some(kind),
            Some(TraceRelationshipStatus::Active),
            Page::first(),
        )
        .map_err(|e| CapabilityError::invalid_field("/impact", format!("追溯边查询失败：{e}")))?;
    Ok(page
        .items
        .into_iter()
        .find(|edge| edge.to_id == to)
        .map(|edge| edge.relationship_id))
}

fn canonical_digest(value: &Value) -> CapabilityResult<ContentDigest> {
    let text = canonical::serialize(value).map_err(|e| {
        CapabilityError::invalid_field("/output", format!("增量结果规范化失败：{}", e.message))
    })?;
    Ok(ContentDigest::of_canonical(&text))
}

fn parse_change_class(text: &str) -> Option<ChangeClass> {
    ChangeClass::ALL.into_iter().find(|c| c.as_str() == text)
}
