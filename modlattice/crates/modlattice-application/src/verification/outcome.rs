//! 形式化验证的命令输入与回执输出（三入口共用契约形状）。
//!
//! 命令由上层（REST/CLI/MCP 经能力 handler）组装：携带模型/修订标识 + 一组待验义务
//! （每条义务含已编码的 SMT2 目标 + 语义前置）。回执 [`crate::verification::outcome::VerificationReceipt`]
//! 承载台账状态、逐义务结论、决策摘要与五元组标识；`valid` 之类的工程符合性由调用方
//! （REST handler）另行投影，**不在此折叠**（计划 D4：FV 结论绝不等于 `PROVED` 也不回填 `valid`）。

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 一条待验义务：引擎执行 + 归一所需的全部输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObligationInput {
    /// 证明义务标识（回填台账行 / 证据定位）。
    pub obligation_id: String,
    /// 查询语义（决定命中哪条 result-mapping 规则，如 `MODEL_SATISFIABILITY`）。
    pub query_semantics: String,
    /// SMT2 set-logic 名（如 `QF_LIA`）。
    pub logic: String,
    /// 已编码的 SMT2 断言主体（不含框架）。
    pub smt2_body: String,
    /// 完整性（`COMPLETE`/`BOUNDED`/`PARTIAL`/`UNKNOWN`）。
    pub completeness: String,
    /// 语义翻译保真度（`EXACT`/`PARTIAL`/`LOSSY`）。
    pub semantic_translation: String,
    /// 假设状态。
    pub assumption_status: String,
    /// 证据状态。
    pub evidence_status: String,
    /// 适用性。
    pub applicability: String,
    /// 使用方已声明满足的外部条件名。
    pub attested_conditions: Vec<String>,
}

/// 一次形式化验证命令。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationCommand {
    /// 目标模型标识。
    pub model_id: String,
    /// 目标修订标识（五元组之一）。
    pub revision_id: String,
    /// 修订内容摘要（五元组之一，缺定位时为 `None`）。
    pub content_digest: Option<String>,
    /// 工作目录（引擎子进程 cwd + SMT2 落盘位置，须落在 work_root 内）。
    pub work_dir: PathBuf,
    /// 幂等键（复用 formal::audit::IdempotencyLedger 判定）。
    pub idempotency_key: String,
    /// 待验义务集合（顺序无关，服务内部按 obligation_id 稳定排序）。
    pub obligations: Vec<ObligationInput>,
}

/// 单条义务的执行后结论。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObligationOutcome {
    /// 义务标识。
    pub obligation_id: String,
    /// 查询语义。
    pub query_semantics: String,
    /// 引擎原始裁决的稳定码（`SAT`/`UNSAT`/`UNKNOWN`/`TIMEOUT`/`CANCELLED`/`MALFORMED`/`NOT_EXECUTED`）。
    pub native: String,
    /// 归一后的逻辑结论（§5.2 九值之一，或映射拒绝时的错误码）。
    pub logical_result: String,
    /// 命中映射规则 ID（若成功映射）。
    pub mapping_rule_id: Option<String>,
    /// 决策轨迹（可复现，稳定序）。
    pub decision_trace: Vec<String>,
}

/// 验证回执（服务层权威输出；REST/CLI/MCP 各自投影，不改此形状）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationReceipt {
    /// 台账收敛态码（`NOT_EXECUTED`/`FAILED`/`PASSED`/`PARTIAL`，复用 [`modlattice_formal::tally`] 单一真源）。
    pub tally_status: String,
    /// 逐义务结论（按 obligation_id 稳定序；缺环境时逐行保留）。
    pub outcomes: Vec<ObligationOutcome>,
    /// 汇总诊断行（含未执行说明，不省行）。
    pub diagnostics: Vec<String>,
    /// 决策摘要（canonical 投影，排除版本/耗时/进程号等非确定量；同输入两次调用必相等）。
    pub decision_digest: String,
    /// 引擎自报版本（仅诊断，不进 decision_digest）。
    pub engine_version: Option<String>,
    /// 证据引用（本阶段留空，落盘/证据链见 FVP4-07 / FVP5）。
    pub evidence_refs: Vec<String>,
    /// 五元组标识（为 FVP5-04 结果缓存预留；本阶段字段齐备但不做缓存）。
    pub five_tuple: VerificationFiveTuple,
}

/// 结果缓存五元组（FVP5-04 预留键，本阶段仅落盘不建缓存）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationFiveTuple {
    /// 模型标识。
    pub model_id: String,
    /// 修订标识。
    pub revision_id: String,
    /// 修订内容摘要。
    pub content_digest: Option<String>,
    /// 引擎标识。
    pub engine_id: String,
    /// 引擎版本（仅作标识，不进 canonical）。
    pub engine_version: Option<String>,
}

/// 模型基线读侧摘要（get_baseline 组装用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelBaselineSummary {
    /// 当前修订标识。
    pub revision_id: String,
    /// 修订内容摘要。
    pub content_digest: String,
    /// 关联基线标识（无则为 `None`）。
    pub baseline_id: Option<String>,
}

/// 把回执投影为 canonical 决策输入的 JSON（排除非确定量，供 [`modlattice_kernel::canonical`] 摘要）。
#[must_use]
pub fn decision_projection(receipt: &VerificationReceipt) -> Value {
    let obligations: Vec<Value> = receipt
        .outcomes
        .iter()
        .map(|o| {
            serde_json::json!({
                "obligation_id": o.obligation_id,
                "query_semantics": o.query_semantics,
                "native": o.native,
                "logical_result": o.logical_result,
            })
        })
        .collect();
    serde_json::json!({
        "tally_status": receipt.tally_status,
        "five_tuple_model": receipt.five_tuple.model_id,
        "five_tuple_revision": receipt.five_tuple.revision_id,
        "obligations": obligations,
    })
}

/// 去重后的外部条件集合（供 [`modlattice_formal_engine::adapter::SemanticsContext`]）。
#[must_use]
pub fn attested_set(conditions: &[String]) -> BTreeSet<String> {
    conditions.iter().cloned().collect()
}
