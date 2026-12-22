//! 验证结果缓存（进程内有界）—— MLT-FV-010 §13 / 计划 D5/FVP5-04。
//!
//! ## 落点策略（SQLite-only，不新增表/依赖）
//!
//! 比照 [`modlattice_formal::audit::IdempotencyLedger`] 的进程内 `Mutex` 形态，本缓存是**有界
//! 进程内表**（`Mutex<BTreeMap>`，超容量按 `last_accessed` 最旧逐出），持久化留后续（见 FVP5 证据
//! Finding）。缓存键复用 [`modlattice_formal::cache::CacheKey`]（§13.2 五元组），**与回执身份五元组
//! [`crate::verification::outcome::VerificationFiveTuple`] 语义不同**（D5：不新建第二套键、不复用旧型）。
//!
//! ## 命中语义（§13.4 命中≠自动有效）
//!
//! [`crate::verification::cache::VerificationCache::lookup`] 命中后仍走 `VerificationCacheEntry::is_valid_on_hit` 七检；
//! 通过才复用，产 `CACHE_REUSE` 义务行 + WARNING「结论来自缓存，非本轮执行」。因 `decision_digest`
//! 走 canonical 投影（排除版本/耗时/trace 等非确定量），复用行的 `obligation_id/query_semantics/
//! native/logical_result` 与真跑逐字节相同，故**命中路径 `decision_digest` 与真跑逐字节相等**。

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

use modlattice_formal::cache::{CacheKey, CacheKeyInput, HitProbe, VerificationCacheEntry};
use modlattice_formal::fingerprint::SemanticFingerprint;
use modlattice_formal::tally::{Tally, TallySeverity};
use modlattice_kernel::{Timestamp, canonical};
use serde_json::{Value, json};

use super::outcome::{
    ObligationInput, ObligationOutcome, VerificationCommand, VerificationFiveTuple,
    VerificationReceipt, decision_projection,
};

/// 缓存容量上界（防无界增长，进程内策略）。
const DEFAULT_CAPACITY: usize = 1_024;
/// 默认 TTL 秒（§13.5 TTL_EXPIRED 维度）。
const DEFAULT_TTL_SECONDS: i64 = 3_600;
/// 唯一编排预算档位（当前服务只用 STANDARD；作 Configuration 维度）。
const CONFIGURATION: &str = "STANDARD";
/// 命中复用说明（进 diagnostics，不进 decision_projection）。
const REUSE_WARNING: &str = "结论来自缓存，非本轮执行（FVP5-04 命中复用）";

/// 进程内有界验证结果缓存。
pub(crate) struct VerificationCache {
    entries: Mutex<BTreeMap<String, VerificationCacheEntry>>,
    capacity: usize,
}

impl VerificationCache {
    /// 新建空缓存（`VerificationService::new` 内部初始化，签名不变）。
    pub(crate) fn new() -> Self {
        Self {
            entries: Mutex::new(BTreeMap::new()),
            capacity: DEFAULT_CAPACITY,
        }
    }

    /// 由命令 + 引擎标识推导 §13.2 缓存键五元组。
    ///
    /// 引擎**无自报版本**时返回 `None` → 不缓存（诚实：无版本即无法检测场景 F 版本击穿，
    /// 宁可每次真跑，绝不让旧结论冒充新版本结果）。
    fn key_input(
        cmd: &VerificationCommand,
        engine_id: &str,
        engine_version: Option<&str>,
    ) -> Option<CacheKeyInput> {
        let engine_version = engine_version?;
        let po = SemanticFingerprint::of_semantic_value(&obligations_value(&cmd.obligations))
            .ok()?
            .to_hex();
        let context = SemanticFingerprint::of_semantic_value(&json!({
            "model_id": cmd.model_id,
            "revision_id": cmd.revision_id,
            "content_digest": cmd.content_digest,
        }))
        .ok()?
        .to_hex();
        // 假设维度：各义务的 assumption_status / attested_conditions（§13.4③）。
        let assumptions =
            SemanticFingerprint::of_semantic_value(&assumptions_value(&cmd.obligations))
                .ok()?
                .to_hex();
        // 依赖维度：各义务的 completeness / semantic_translation / applicability / evidence_status
        // （影响归一的语义依赖，§13.4④）。
        let dependencies =
            SemanticFingerprint::of_semantic_value(&dependencies_value(&cmd.obligations))
                .ok()?
                .to_hex();
        Some(CacheKeyInput {
            po_fingerprint: po,
            context_fingerprint: context,
            semantic_version: modlattice_formal::SEMANTIC_RULES_VERSION.to_string(),
            engine_version: engine_version.to_string(),
            configuration: json!({"budget": CONFIGURATION, "engine": engine_id}),
            assumptions_hash: assumptions,
            dependencies_hash: dependencies,
            checker_version: engine_id.to_string(),
        })
    }

    /// 命中查询：算键 → 取条目 → §13.4 七检 → 通过则重建回执（不占引擎许可）。
    ///
    /// 失效即从表逐出（下次真跑重建）。任一环节不成立 → `None`（落空至正常执行路径）。
    pub(crate) fn lookup(
        &self,
        cmd: &VerificationCommand,
        engine_id: &str,
        engine_version: Option<&str>,
    ) -> Option<VerificationReceipt> {
        let input = Self::key_input(cmd, engine_id, engine_version)?;
        let key = CacheKey::compute(&input).ok()?;
        let hex = key.to_hex();
        let now = Timestamp::now_utc();
        let mut guard = lock(&self.entries);
        let entry = guard.get_mut(&hex)?;
        let probe = HitProbe {
            po_fingerprint: &input.po_fingerprint,
            context_fingerprint: &input.context_fingerprint,
            semantic_version: &input.semantic_version,
            engine_version: &input.engine_version,
            configuration: &input.configuration,
            assumptions_hash: &input.assumptions_hash,
            dependencies_hash: &input.dependencies_hash,
            evidence_complete: true,
        };
        if entry.is_valid_on_hit(&probe, now).is_err() {
            guard.remove(&hex);
            return None;
        }
        entry.last_accessed_at = now;
        let stored = entry.clone();
        drop(guard);
        receipt_from_entry(&stored, cmd, engine_id, engine_version.map(str::to_string))
    }

    /// 未命中回填：仅收纳真实执行且非 `NOT_EXECUTED` 的结果（未执行绝不入库冒充可复用结论）。
    pub(crate) fn store(
        &self,
        cmd: &VerificationCommand,
        engine_id: &str,
        engine_version: Option<&str>,
        receipt: &VerificationReceipt,
    ) {
        if receipt.outcomes.is_empty() || receipt.tally_status == "NOT_EXECUTED" {
            return;
        }
        let Some(input) = Self::key_input(cmd, engine_id, engine_version) else {
            return;
        };
        let payload = json!({
            "tally_status": receipt.tally_status,
            "outcomes": receipt
                .outcomes
                .iter()
                .map(|o| {
                    json!({
                        "obligation_id": o.obligation_id,
                        "query_semantics": o.query_semantics,
                        "native": o.native,
                        "logical_result": o.logical_result,
                        "mapping_rule_id": o.mapping_rule_id,
                        "decision_trace": o.decision_trace,
                    })
                })
                .collect::<Vec<_>>(),
        });
        // 证据工件引用：指向本轮决策摘要（内存态定位符，非臆造外部证据）。
        let artifact_refs = vec![format!("decision-digest:{}", receipt.decision_digest)];
        let now = Timestamp::now_utc();
        let entry = match VerificationCacheEntry::record(
            &input,
            payload,
            artifact_refs,
            "CACHED".to_string(),
            now,
            Some(DEFAULT_TTL_SECONDS),
        ) {
            Ok(entry) => entry,
            Err(_) => return,
        };
        let mut guard = lock(&self.entries);
        guard.insert(entry.cache_key.to_hex(), entry);
        // 有界驱逐：超容量逐出 last_accessed 最旧者。
        while guard.len() > self.capacity {
            match guard
                .iter()
                .min_by_key(|(_, e)| e.last_accessed_at)
                .map(|(k, _)| k.clone())
            {
                Some(oldest) => {
                    guard.remove(&oldest);
                }
                None => break,
            }
        }
    }
}

/// 从缓存条目重建回执，并复算 `decision_digest`（与真跑逐字节相等由此保证）。
fn receipt_from_entry(
    entry: &VerificationCacheEntry,
    cmd: &VerificationCommand,
    engine_id: &str,
    engine_version: Option<String>,
) -> Option<VerificationReceipt> {
    let payload = &entry.result;
    let tally_status = payload.get("tally_status")?.as_str()?.to_string();
    let outcomes: Vec<ObligationOutcome> = payload
        .get("outcomes")?
        .as_array()?
        .iter()
        .map(|o| -> Option<ObligationOutcome> {
            let mut trace: Vec<String> = o
                .get("decision_trace")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            trace.push("CACHE_REUSE".to_string());
            Some(ObligationOutcome {
                obligation_id: o.get("obligation_id")?.as_str()?.to_string(),
                query_semantics: o.get("query_semantics")?.as_str()?.to_string(),
                native: o.get("native")?.as_str()?.to_string(),
                logical_result: o.get("logical_result")?.as_str()?.to_string(),
                mapping_rule_id: o
                    .get("mapping_rule_id")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                decision_trace: trace,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    if outcomes.is_empty() {
        return None;
    }
    // 命中复用：以 executed 记账（结论确已判定），记一条 WARNING（非本轮执行）。
    let mut tally = Tally::new();
    tally.record_executed_n(outcomes.len() as u32);
    tally.push_issue(TallySeverity::Warning, REUSE_WARNING.to_string());
    let (_status, issues) = tally.into_status();
    // tally_status 以缓存原值为准（保证与真跑 decision_projection 一致）。
    let diagnostics: Vec<String> = issues.into_iter().map(|i| i.message).collect();
    let five_tuple = VerificationFiveTuple {
        model_id: cmd.model_id.clone(),
        revision_id: cmd.revision_id.clone(),
        content_digest: cmd.content_digest.clone(),
        engine_id: engine_id.to_string(),
        engine_version: engine_version.clone(),
    };
    let mut receipt = VerificationReceipt {
        tally_status,
        outcomes,
        diagnostics,
        decision_digest: String::new(),
        engine_version,
        evidence_refs: entry.artifact_refs.clone(),
        five_tuple,
    };
    receipt.decision_digest = canonical::digest(&decision_projection(&receipt))
        .map(|d| d.to_hex())
        .unwrap_or_default();
    Some(receipt)
}

/// 义务逻辑内容（PO_Fingerprint 输入，稳定序由 canonical 内部排序保证）。
fn obligations_value(obligations: &[ObligationInput]) -> Value {
    Value::Array(
        obligations
            .iter()
            .map(|o| {
                json!({
                    "obligation_id": o.obligation_id,
                    "query_semantics": o.query_semantics,
                    "logic": o.logic,
                    "smt2_body": o.smt2_body,
                })
            })
            .collect(),
    )
}

/// 假设维度（§13.4③）。
fn assumptions_value(obligations: &[ObligationInput]) -> Value {
    Value::Array(
        obligations
            .iter()
            .map(|o| {
                json!({
                    "obligation_id": o.obligation_id,
                    "assumption_status": o.assumption_status,
                    "attested_conditions": o.attested_conditions,
                })
            })
            .collect(),
    )
}

/// 依赖维度（§13.4④：影响归一的语义前置）。
fn dependencies_value(obligations: &[ObligationInput]) -> Value {
    Value::Array(
        obligations
            .iter()
            .map(|o| {
                json!({
                    "obligation_id": o.obligation_id,
                    "completeness": o.completeness,
                    "semantic_translation": o.semantic_translation,
                    "applicability": o.applicability,
                    "evidence_status": o.evidence_status,
                })
            })
            .collect(),
    )
}

/// 锁获取（毒锁恢复：缓存丢失只降级为不命中，绝不让编排 panic；与 `IdempotencyLedger` 同纪律）。
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
