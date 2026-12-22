//! 多引擎结果组合（FVP5-01c，规范来源：MLT-FV-005 §12.3 结果组合 + §12.4 语义一致性 +
//! C-021 禁多数投票，见 MLT-FV-CORE-IMPL-005 §10.3 场景 9）。
//!
//! 本模块是**纯判定层**，绝不新建聚合器：真正的统一结论（含 `CONFLICT`）一律**委托**
//! [`crate::aggregation::AggregationEngine`]——多引擎对同一目标互相矛盾时置
//! [`crate::aggregation::AggregationInput`] 的 `engine_conflict`，由既有策略数据驱动产出
//! `CONFLICT`（单一真源）。
//! 「多数投票 / 少数服从多数」违例复用 [`crate::audit::detect_majority_vote`] 交叉复核，
//! 绝不另建投票逻辑（计划 D3）。
//!
//! 三条红线（各配负向测试，见 `tests/fv_multi_engine.rs`）：
//! 1. **§12.4 语义不齐 → 拒绝合并**（`query_semantics` / `completeness` /
//!    `semantic_translation` 任一不一致，不产统一结论，FV-005:790）；
//! 2. **任一分歧即 `CONFLICT`**，绝不按多数升级为通过：3 引擎 2:1 分歧仍 `CONFLICT`
//!    （C-021）；`UNKNOWN` 不被其它 `PROVED` 抵消（FV-005:778）；
//! 3. **诚实未执行不计入**：未跑（`NOT_EVALUATED`/`NOT_EXECUTED`）引擎不贡献结论，
//!    全未跑则整体 `NOT_EVALUATED`——不得把「预期覆盖」当作「已实现结论」
//!    （MLT-FV-012 §12.3:845 超时/资源耗尽 ≠ 通过、§12.4:867 预期 ≠ 已实现、
//!    §12.5:871 不得仅凭执行快慢裁剪验证深度）。

use std::collections::{BTreeMap, BTreeSet};

use crate::aggregation::{AggregationDecision, AggregationEngine, AggregationInput};
use crate::audit::detect_majority_vote;

/// 单引擎对某义务给出的、**已归一**的逻辑结论行（组合输入是逻辑结论，非引擎原始词）。
///
/// 语义一致性三维（[`Self::query_semantics`] / [`Self::completeness`] /
/// [`Self::semantic_translation`]）取自既有归一管线，本模块不新增状态词。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineVerdictRow {
    /// 引擎标识（`z3`/`alloy`/`lean`/`tlc`）。
    pub engine: String,
    /// 被交叉核对的义务 ID（同一 `combine` 调用应针对同一义务）。
    pub obligation_id: String,
    /// 查询语义（§12.4 必须逐字一致，否则拒绝合并）。
    pub query_semantics: String,
    /// 完整性档位（`COMPLETE`/`PARTIAL`/`BOUNDED`/`UNKNOWN`，§12.4 必须一致）。
    pub completeness: String,
    /// 语义转换规则登记标识（§12.4 转换规则须已登记且一致）。
    pub semantic_translation: String,
    /// 已归一的逻辑结论（如 `PROVED`/`DISPROVED`/`SATISFIABLE`/`UNKNOWN`/`NOT_EVALUATED`）。
    pub logical_result: String,
}

/// §12.4 语义一致性维度（用于报告首个不一致的维度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticDimension {
    /// 查询语义。
    QuerySemantics,
    /// 完整性档位。
    Completeness,
    /// 语义转换规则登记。
    SemanticTranslation,
}

/// 多引擎组合结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CombinedOutcome {
    /// §12.4 语义不齐：**拒绝合并，不产统一结论**（FV-005:790）。
    Refused {
        /// 首个不一致的维度。
        dimension: SemanticDimension,
        /// 参与合并的引擎标识（稳定序）。
        engines: Vec<String>,
    },
    /// 无任何已执行结论：**诚实未评估**，绝不伪造结论（:867 预期 ≠ 已实现）。
    NotEvaluated {
        /// 未执行/未评估而被跳过的引擎数。
        skipped: usize,
    },
    /// 复用 [`AggregationEngine`] 得出的统一裁决（一致结论或 `CONFLICT`）。
    Decided {
        /// 聚合真源裁决（`decision.logical_result` 为统一结论；分歧时为 `CONFLICT`）。
        decision: AggregationDecision,
        /// 参与合并的引擎标识（稳定序）。
        engines: Vec<String>,
    },
}

/// 判定一组引擎结论是否构成「多数投票」违例（证明向与反驳向共存却欲断言 `PROVED`）。
///
/// 直接复用 [`crate::audit::detect_majority_vote`]（C-021 单一真源，绝不另建投票器）。
#[must_use]
pub fn is_majority_vote_violation(rows: &[EngineVerdictRow]) -> bool {
    let child = contributing(rows).child_map();
    detect_majority_vote(&child, "PROVED")
}

/// 对同一义务的多个引擎结论做组合裁决（纯函数，确定性；结论委托既有聚合真源）。
///
/// `agg` 为已加载的 [`AggregationEngine`]（`target_type = ProofObligation` 策略必然存在）。
#[must_use]
pub fn combine(agg: &AggregationEngine, rows: &[EngineVerdictRow]) -> CombinedOutcome {
    let collected = contributing(rows);
    if rows.is_empty() {
        return CombinedOutcome::NotEvaluated { skipped: 0 };
    }
    if collected.executed.is_empty() {
        // 全部未执行（如缺 `tlc` 逐义务保留行）：诚实未评估，绝不伪造统一结论。
        return CombinedOutcome::NotEvaluated {
            skipped: rows.len(),
        };
    }

    // §12.4 语义一致性前置：三维度任一不一致即拒绝合并（不进入统一结论）。
    for (dimension, pick) in [
        (
            SemanticDimension::QuerySemantics,
            (|r: &EngineVerdictRow| &r.query_semantics) as fn(&EngineVerdictRow) -> &String,
        ),
        (SemanticDimension::Completeness, |r| &r.completeness),
        (SemanticDimension::SemanticTranslation, |r| {
            &r.semantic_translation
        }),
    ] {
        let distinct: BTreeSet<&str> = collected
            .executed
            .iter()
            .map(|r| pick(r).as_str())
            .collect();
        if distinct.len() > 1 {
            return CombinedOutcome::Refused {
                dimension,
                engines: collected.engines(),
            };
        }
    }

    // 分歧检测：任一逻辑结论不一致 → engine_conflict（含 UNKNOWN 不被 PROVED 抵消）。
    let child_map = collected.child_map();
    let distinct_results: BTreeSet<&str> = collected
        .executed
        .iter()
        .map(|r| r.logical_result.as_str())
        .collect();
    // 交叉复核多数投票违例（C-021）：结论名看似统一也不放过证明向/反驳向共存。
    let engine_conflict = distinct_results.len() > 1 || detect_majority_vote(&child_map, "PROVED");

    // 委托聚合真源：分歧 → `CONFLICT`（既有策略场景 9），一致 → 按规则得统一结论。
    let mut flags = BTreeSet::new();
    flags.insert("all_required_children_processed".to_string());
    // 无未跑引擎时视交叉核对为完整分解（有未跑引擎则不升级到 `PROVED`，:867/:871）。
    if collected.skipped == 0 {
        flags.insert("decomposition_complete".to_string());
    }
    let input = AggregationInput {
        target_type: "ProofObligation",
        child_results: child_map,
        flags,
        engine_conflict,
        ..AggregationInput::default()
    };
    match agg.aggregate(&input) {
        Ok(decision) => CombinedOutcome::Decided {
            decision,
            engines: collected.engines(),
        },
        // `ProofObligation` 策略在 `load()` 后必然存在；理论不可达，防御性回落为未评估。
        Err(_) => CombinedOutcome::NotEvaluated {
            skipped: rows.len(),
        },
    }
}

/// 执行行集合（内部结构，区分「已产出结论」与「诚实未执行」）。
struct Collected<'a> {
    /// 已产出逻辑结论的行（排除 `NOT_EVALUATED`/`NOT_EXECUTED`）。
    executed: Vec<&'a EngineVerdictRow>,
    /// 未执行而被跳过的行数。
    skipped: usize,
}

impl<'a> Collected<'a> {
    /// engine → 逻辑结论（稳定序，键为引擎名）。
    fn child_map(&self) -> BTreeMap<String, String> {
        self.executed
            .iter()
            .map(|r| (r.engine.clone(), r.logical_result.clone()))
            .collect()
    }

    /// 参与合并的引擎标识（稳定序）。
    fn engines(&self) -> Vec<String> {
        self.executed.iter().map(|r| r.engine.clone()).collect()
    }
}

/// 把行集拆成「已执行」与「未执行」。
fn contributing<'a>(rows: &'a [EngineVerdictRow]) -> Collected<'a> {
    let mut executed = Vec::new();
    let mut skipped = 0usize;
    for row in rows {
        if is_honest_absent(&row.logical_result) {
            skipped += 1;
        } else {
            executed.push(row);
        }
    }
    Collected { executed, skipped }
}

/// 判定结论是否为「诚实未执行」（该行未产出可参与合并的结论）。
fn is_honest_absent(logical_result: &str) -> bool {
    matches!(logical_result, "NOT_EVALUATED" | "NOT_EXECUTED")
}
