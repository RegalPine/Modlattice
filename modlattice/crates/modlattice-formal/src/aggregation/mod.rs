//! 聚合引擎（FVP3-04）。
//!
//! 数据驱动读取 [`crate::contracts`] 编译期嵌入的 2 份 `aggregation-*.yaml`
//! （`aggregation_policy`），把 [`crate::aggregation::AggregationInput`]（子对象结果集 + 依赖边 + 判定标志）
//! 按策略 `rules[]` 的**声明顺序**求值，产出 [`crate::aggregation::AggregationDecision`]；无命中则落
//! `fallback.result`。**不硬编码业务优先级**——规则顺序、`fallback`、`aggregation_mode`、
//! `policy_version` 均取自契约 YAML（单一真源）。
//!
//! 关键约束（判据母源 MLT-FV-CORE-IMPL-001 §10.1~§10.4、MLT-FV-CORE-002 §6/§13.3）：
//! - **环检测**：`validate_dependencies` 用三色 DFS 判环（O(V+E)，规模小，不引第三方图库）；
//!   有环 → 结论 `CONFLICT`（§10.3 场景 7）。
//! - **多引擎冲突**：子结果同时含「证明向」（`PROVED`/`DISCHARGED`）与「反驳向」
//!   （`DISPROVED`/`REFUTED`）→ `CONFLICT`，**禁止多数投票**（§10.3 场景 9，C-021）。
//! - **版本失效**：`version_stale` → `UNKNOWN` + `VERSION_STALE` 轨迹（§10.3 场景 8）。
//! - **确定性 §10.4**：子结果一律装入 [`std::collections::BTreeMap`]（按 object_id 稳定序），两次同输入
//!   产出等价结论与轨迹；`decision_digest()` 用 [`kernel::ContentDigest`](
//!   `modlattice_kernel::ContentDigest`) 对规范化字符串求摘要。
//!
//! `when` 谓词按有限解释表求值（`any_*`/`all_*` 作用于子结果集；其余布尔键作标志位）。

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use crate::contracts;
use crate::registry::RegistryError;

/// 聚合结论（含逻辑结论 + 聚合专有的 `CONFLICT`/`PARTIALLY_PROVED`/`IN_PROGRESS`）。
pub type AggResult = String;

/// 单次聚合输入（§10.1 获取子义务集合 + 校验依赖 + 必要/可选 + 版本/适用性）。
#[derive(Debug, Clone, Default)]
pub struct AggregationInput<'a> {
    /// 目标类型（`ProofObligation`/`FormalProperty`），用于选取策略。
    pub target_type: &'a str,
    /// 子对象结果集：object_id → 逻辑结果（装入 BTreeMap 保证稳定序）。
    pub child_results: BTreeMap<String, String>,
    /// 依赖边：object_id → 其依赖的 object_id 列表（用于环检测）。
    pub dependencies: BTreeMap<String, Vec<String>>,
    /// 激活的布尔判定标志（如 `decomposition_complete`、`required_children_incomplete`、
    /// `valid_counterexample_exists`、`all_required_obligations_discharged`）。
    pub flags: BTreeSet<String>,
    /// 子义务/输入版本是否已失效（§10.3 场景 8）。
    pub version_stale: bool,
    /// 多引擎对同一目标给出互相矛盾结论（§10.3 场景 9，C-021 禁多数投票）。
    pub engine_conflict: bool,
}

/// 一条聚合规则（`aggregation_policy.rules[]` 元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggRule {
    /// `when` 的键值对（稳定序：按键名排序，消除 HashMap 迭代序）。
    when: Vec<(String, String)>,
    result: String,
}

/// 一份聚合策略（`aggregation_policy`）。
#[derive(Debug, Clone)]
pub struct AggregationPolicy {
    policy_id: String,
    version: String,
    target_type: String,
    aggregation_mode: String,
    rules: Vec<AggRule>,
    fallback: String,
    prohibitions: Vec<String>,
}

impl AggregationPolicy {
    /// 从 YAML 文本解析策略。
    ///
    /// # Errors
    ///
    /// YAML 非法、缺 `aggregation_policy`/必需字段时返回 [`RegistryError`]。
    pub fn from_yaml(content: &str, label: &str) -> Result<Self, RegistryError> {
        let root: Value = serde_yaml::from_str(content)
            .map_err(|e| RegistryError::Parse(format!("{label}: YAML 非法: {e}")))?;
        let ap = root.get("aggregation_policy").ok_or_else(|| {
            RegistryError::MissingField(format!("{label}: 缺 aggregation_policy"))
        })?;
        let policy_id = req_str(ap, "policy_id", label)?.to_string();
        let version = req_str(ap, "version", label)?.to_string();
        let target_type = req_str(ap, "target_type", label)?.to_string();
        let aggregation_mode = req_str(ap, "aggregation_mode", label)?.to_string();
        let list = ap
            .get("rules")
            .and_then(Value::as_array)
            .ok_or_else(|| RegistryError::MissingField(format!("{label}: rules 非数组")))?;
        let mut rules = Vec::new();
        for item in list {
            let when_obj = item
                .get("when")
                .and_then(Value::as_object)
                .ok_or_else(|| RegistryError::MissingField(format!("{label}: rule 缺 when")))?;
            let mut when: Vec<(String, String)> = when_obj
                .iter()
                .map(|(k, v)| (k.clone(), scalar_to_string(v)))
                .collect();
            when.sort();
            let result = req_str(item, "result", label)?.to_string();
            rules.push(AggRule { when, result });
        }
        let fallback = ap
            .get("fallback")
            .and_then(|f| f.get("result"))
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
            .to_string();
        let prohibitions = ap
            .get("prohibitions")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            policy_id,
            version,
            target_type,
            aggregation_mode,
            rules,
            fallback,
            prohibitions,
        })
    }

    /// 策略 ID。
    pub fn policy_id(&self) -> &str {
        &self.policy_id
    }

    /// 目标类型。
    pub fn target_type(&self) -> &str {
        &self.target_type
    }

    /// 禁止项文本（供审计/一致性测试断言）。
    pub fn prohibitions(&self) -> &[String] {
        &self.prohibitions
    }
}

/// 聚合裁决结果（§13.3 聚合结论字段）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AggregationDecision {
    /// 聚合结论。
    pub logical_result: AggResult,
    /// 完整性（`COMPLETE`/`PARTIAL`/`BOUNDED`/`UNKNOWN`）。
    pub completeness: String,
    /// 适用性。
    pub applicability: String,
    /// 未解决子项计数。
    pub unresolved_count: usize,
    /// 冲突计数。
    pub conflict_count: usize,
    /// 命中的策略版本。
    pub policy_version: String,
    /// 输入结果引用（稳定序 object_id 列表）。
    pub input_result_ids: Vec<String>,
    /// 决策轨迹（稳定序）。
    pub trace: Vec<String>,
}

impl AggregationDecision {
    /// 规范化字符串（结论 + 稳定轨迹），供确定性摘要比对（§10.4）。
    #[must_use]
    pub fn canonical(&self) -> String {
        let mut s = format!("logical_result={};", self.logical_result);
        s.push_str(&format!("completeness={};", self.completeness));
        s.push_str(&format!("applicability={};", self.applicability));
        s.push_str(&format!("unresolved={};", self.unresolved_count));
        s.push_str(&format!("conflict={};", self.conflict_count));
        s.push_str(&format!("policy_version={};", self.policy_version));
        s.push_str(&format!("inputs=[{}];", self.input_result_ids.join(",")));
        s.push_str(&format!("trace=[{}]", self.trace.join("|")));
        s
    }

    /// 决策摘要（ADR-017 唯一口径 `ContentDigest::of_canonical`）。
    #[must_use]
    pub fn decision_digest(&self) -> String {
        modlattice_kernel::ContentDigest::of_canonical(&self.canonical()).to_hex()
    }
}

/// 聚合引擎（持有已加载策略）。
#[derive(Debug, Clone)]
pub struct AggregationEngine {
    policies: Vec<AggregationPolicy>,
}

impl AggregationEngine {
    /// 加载全部 2 份 `aggregation-*.yaml`。
    ///
    /// # Errors
    ///
    /// 任一策略解析失败时返回 [`RegistryError`]。
    pub fn load() -> Result<Self, RegistryError> {
        let mut policies = Vec::new();
        for cf in contracts::rules() {
            if cf.name.starts_with("aggregation-") {
                policies.push(AggregationPolicy::from_yaml(cf.content, cf.name)?);
            }
        }
        Ok(Self { policies })
    }

    /// 已加载策略数量（应为 2）。
    pub fn policy_count(&self) -> usize {
        self.policies.len()
    }

    /// 按目标类型选取策略。
    pub fn policy_for(&self, target_type: &str) -> Option<&AggregationPolicy> {
        self.policies.iter().find(|p| p.target_type == target_type)
    }

    /// 依赖图环检测（三色 DFS，O(V+E)）。有环返回 `true`。
    #[must_use]
    pub fn has_cycle(deps: &BTreeMap<String, Vec<String>>) -> bool {
        let mut color: HashMap<&str, CycleMark> = deps
            .keys()
            .map(|k| (k.as_str(), CycleMark::White))
            .collect();
        // 确保只引用到已登记的节点也纳入。
        for vs in deps.values() {
            for v in vs {
                color.entry(v.as_str()).or_insert(CycleMark::White);
            }
        }
        for start in color.keys().copied().collect::<Vec<_>>() {
            if dfs_cycle(start, deps, &mut color) {
                return true;
            }
        }
        false
    }

    /// 对输入做数据驱动聚合裁决（纯函数，确定性）。
    ///
    /// # Errors
    ///
    /// 目标类型无对应策略时返回 [`crate::registry::RegistryError::UnknownContractId`]。
    pub fn aggregate(
        &self,
        input: &AggregationInput<'_>,
    ) -> Result<AggregationDecision, RegistryError> {
        let policy = self.policy_for(input.target_type).ok_or_else(|| {
            RegistryError::UnknownContractId(format!("aggregation:{}", input.target_type))
        })?;

        let input_result_ids: Vec<String> = input.child_results.keys().cloned().collect();
        let mut trace = vec![format!(
            "POLICY_SELECTED:{}:{}",
            policy.policy_id, policy.aggregation_mode
        )];

        // 前置：版本失效（场景 8）。
        if input.version_stale {
            trace.push("VERSION_STALE".to_string());
            return Ok(decision(
                "UNKNOWN",
                policy,
                input,
                input_result_ids,
                trace,
                0,
                usize::from(input.engine_conflict),
            ));
        }
        // 前置：依赖图有环（场景 7）。
        if Self::has_cycle(&input.dependencies) {
            trace.push("DEPENDENCY_CYCLE_DETECTED".to_string());
            return Ok(decision(
                "CONFLICT",
                policy,
                input,
                input_result_ids,
                trace,
                unresolved_count(input),
                1,
            ));
        }
        // 前置：多引擎结果冲突（场景 9，C-021 禁多数投票）。
        if input.engine_conflict {
            trace.push("ENGINE_RESULT_CONFLICT".to_string());
            return Ok(decision(
                "CONFLICT",
                policy,
                input,
                input_result_ids,
                trace,
                unresolved_count(input),
                1,
            ));
        }

        // 按策略 rules[] 声明顺序求值。
        for (idx, rule) in policy.rules.iter().enumerate() {
            if matches_rule(rule, input) {
                trace.push(format!("RULE[{}]MATCHED:{}", idx, rule.result));
                return Ok(decision(
                    &rule.result,
                    policy,
                    input,
                    input_result_ids,
                    trace,
                    unresolved_count(input),
                    0,
                ));
            }
        }
        // 无命中 → fallback。
        trace.push(format!("FALLBACK:{}", policy.fallback));
        Ok(decision(
            &policy.fallback,
            policy,
            input,
            input_result_ids,
            trace,
            unresolved_count(input),
            0,
        ))
    }
}

/// 判定单条规则 `when` 是否整体成立。
fn matches_rule(rule: &AggRule, input: &AggregationInput<'_>) -> bool {
    rule.when.iter().all(|(key, value)| match key.as_str() {
        "any_required_child" | "any_required_obligation" => {
            input.child_results.values().any(|r| r == value)
        }
        "all_required_children" => {
            !input.child_results.is_empty() && input.child_results.values().all(|r| r == value)
        }
        // 其余键（含 `*_complete`/`*_processed`/`*_incomplete`/`*_exists`/`*_discharged` 等布尔门）
        // 一律作标志位存在性判定。
        _ => input.flags.contains(key),
    })
}

/// 未解决子项计数（UNKNOWN/BLOCKED/IN_PROGRESS 视为未解决）。
fn unresolved_count(input: &AggregationInput<'_>) -> usize {
    input
        .child_results
        .values()
        .filter(|r| matches!(r.as_str(), "UNKNOWN" | "BLOCKED" | "IN_PROGRESS"))
        .count()
}

/// 组装决策。
fn decision(
    logical_result: &str,
    policy: &AggregationPolicy,
    input: &AggregationInput<'_>,
    input_result_ids: Vec<String>,
    trace: Vec<String>,
    unresolved_count: usize,
    conflict_count: usize,
) -> AggregationDecision {
    let completeness = if input.flags.contains("decomposition_complete")
        || input.flags.contains("all_required_children_processed")
    {
        "COMPLETE"
    } else if input.flags.contains("required_children_incomplete")
        || input.flags.contains("required_obligations_incomplete")
    {
        "PARTIAL"
    } else {
        "UNKNOWN"
    };
    AggregationDecision {
        logical_result: logical_result.to_string(),
        completeness: completeness.to_string(),
        applicability: if input.flags.contains("applicable") {
            "APPLICABLE".to_string()
        } else {
            "UNKNOWN".to_string()
        },
        unresolved_count,
        conflict_count,
        policy_version: policy.version.clone(),
        input_result_ids,
        trace,
    }
}

/// DFS 判环（返回路径中是否存在回到 Gray 的后边）。
fn dfs_cycle<'a>(
    node: &'a str,
    deps: &'a BTreeMap<String, Vec<String>>,
    color: &mut HashMap<&'a str, CycleMark>,
) -> bool {
    if color.get(node) == Some(&CycleMark::Gray) {
        return true;
    }
    if color.get(node) == Some(&CycleMark::Black) {
        return false;
    }
    color.insert(node, CycleMark::Gray);
    if let Some(nexts) = deps.get(node) {
        for next in nexts {
            if dfs_cycle(next.as_str(), deps, color) {
                return true;
            }
        }
    }
    color.insert(node, CycleMark::Black);
    false
}

/// 三色标记。
#[derive(Clone, Copy, PartialEq)]
enum CycleMark {
    White,
    Gray,
    Black,
}

/// 把标量 `Value` 转成字符串（bool/number/string）。
fn scalar_to_string(v: &Value) -> String {
    match v {
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// 读取必需字符串字段。
fn req_str<'a>(obj: &'a Value, key: &str, label: &str) -> Result<&'a str, RegistryError> {
    obj.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: 缺字段 {key}")))
}
