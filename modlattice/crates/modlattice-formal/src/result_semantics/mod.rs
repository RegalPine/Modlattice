//! 结果语义引擎（FVP3-03）。
//!
//! 数据驱动读取 [`crate::contracts`] 编译期嵌入的 3 份 `result-mapping-*.yaml`
//! （`mapping_rule_set`），把 [`crate::result_semantics::RawInput`]（MLT-FV-CORE-IMPL-001 §9.1 七字段）按稳定序
//! 匹配到映射规则，产出 MLT-FV-CORE-002 §5.2 的 9 值 `logical_result` 之一，并在语义
//! 前置不满足时返回 §9.3 的 8 个错误码。**不硬编码业务映射表**——规则真源是契约 YAML
//! （单一真源，计划 §1 原则），本模块只实现「匹配 + 门控 + 禁止项」三段确定性逻辑。
//!
//! 三段裁决（对唯一命中规则，固定顺序，§9.2/§11.2）：
//! 1. **匹配**：按 `(query_semantics, raw_result)` 选取候选；`input.query_semantics == "ANY"`
//!    为通配。0 命中 → `UNSUPPORTED_QUERY_SEMANTICS`；≥2 命中 → `AMBIGUOUS_RESULT_MAPPING`。
//! 2. **语义门控**：命中规则声明的条件按字段核对——
//!    `semantic_translation_is_sound`→非 `EXACT` 报 `UNSOUND_TRANSLATION`；
//!    `assumptions_are_resolved`→非 `RESOLVED` 报 `UNRESOLVED_ASSUMPTION`；
//!    `result_is_complete`→非 `COMPLETE` 报 `INCOMPLETE_RESULT`；
//!    `result_is_applicable`→`STALE` 报 `STALE_RESULT`；
//!    有 `evidence_requirements` 而 `evidence_status != VALID` 报 `INVALID_EVIDENCE`
//!    （即 §9.2 note「不能仅凭 evidence_status=VALID 生成 PROVED」的对偶：VALID 也不豁免其它门）。
//!    非上述的「外部条件」若未在使用方 `attested_conditions` 中声明，则按规则的
//!    `failure_behavior.unresolved_condition`（缺省 `UNKNOWN`）**降级**而非报错。
//! 3. **禁止项**：命中规则输出若构成被禁的结论升级（§5.2/§5.5 + 规则 `prohibitions`：
//!    `SAT→PROVED`、`BOUNDED_PASS→PROVED`、`TIMEOUT→DISPROVED`）→ `MAPPING_RULE_CONFLICT`。
//!
//! 真实契约数据在第 1、3 段恒不触发（表明资产自洽）；二者的负例经
//! [`crate::result_semantics::ResultSemanticEngine::from_rule_sets`] 注入合成规则集以独立测出（§12③）。

use std::collections::BTreeSet;

use serde_json::Value;

use crate::contracts;
use crate::registry::RegistryError;

/// 单次映射输入（MLT-FV-CORE-IMPL-001 §9.1 七字段 + 外部条件声明）。
#[derive(Debug, Clone)]
pub struct RawInput<'a> {
    /// 查询语义（如 `IMPLICATION_COUNTEREXAMPLE`）。
    pub query_semantics: &'a str,
    /// 引擎原始结果（如 `UNSAT`）。
    pub raw_engine_result: &'a str,
    /// 完整性（§5.5：`COMPLETE`/`BOUNDED`/`PARTIAL`/`UNKNOWN`）。
    pub completeness: &'a str,
    /// 语义翻译保真度（`EXACT`/`PARTIAL`/`LOSSY`）。
    pub semantic_translation: &'a str,
    /// 假设状态（`RESOLVED`/`UNRESOLVED`/…）。
    pub assumption_status: &'a str,
    /// 证据状态（`VALID`/`INVALID`/…）。
    pub evidence_status: &'a str,
    /// 适用性（`APPLICABLE`/`NOT_APPLICABLE`/`STALE`/…）。
    pub applicability: &'a str,
    /// 使用方声明「已满足」的外部条件名（无法从上述字段派生的条件，如 `counterexample_is_valid`）。
    pub attested_conditions: &'a BTreeSet<String>,
}

/// §9.3 映射错误码（8 个）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapError {
    /// 无规则覆盖该查询语义/原始结果。
    UnsupportedQuerySemantics,
    /// 多条规则同时命中，无法确定唯一映射。
    AmbiguousResultMapping,
    /// 语义翻译不保真。
    UnsoundTranslation,
    /// 假设未消解。
    UnresolvedAssumption,
    /// 结果不完整。
    IncompleteResult,
    /// 证据无效。
    InvalidEvidence,
    /// 结果已过期/不再适用。
    StaleResult,
    /// 命中禁止的结论升级 / 规则冲突。
    MappingRuleConflict,
}

impl MapError {
    /// 稳定 SCREAMING 码字符串。
    pub fn as_code(self) -> &'static str {
        match self {
            Self::UnsupportedQuerySemantics => "UNSUPPORTED_QUERY_SEMANTICS",
            Self::AmbiguousResultMapping => "AMBIGUOUS_RESULT_MAPPING",
            Self::UnsoundTranslation => "UNSOUND_TRANSLATION",
            Self::UnresolvedAssumption => "UNRESOLVED_ASSUMPTION",
            Self::IncompleteResult => "INCOMPLETE_RESULT",
            Self::InvalidEvidence => "INVALID_EVIDENCE",
            Self::StaleResult => "STALE_RESULT",
            Self::MappingRuleConflict => "MAPPING_RULE_CONFLICT",
        }
    }
}

impl std::fmt::Display for MapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_code())
    }
}

/// 单条映射规则（`mapping_rule_set.rules[]` 元素）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappingRule {
    rule_id: String,
    query_semantics: String,
    raw_result: String,
    conditions: Vec<String>,
    output: String,
    evidence_requirements: Vec<String>,
    unresolved_condition: Option<String>,
}

/// 一份映射规则集（`mapping_rule_set`）。
#[derive(Debug, Clone)]
pub struct RuleSet {
    set_id: String,
    version: String,
    rules: Vec<MappingRule>,
}

impl RuleSet {
    /// 从 YAML 文本解析规则集。
    ///
    /// # Errors
    ///
    /// YAML 非法、缺 `mapping_rule_set`/必需字段时返回 [`RegistryError`]。
    pub fn from_yaml(content: &str, label: &str) -> Result<Self, RegistryError> {
        let root: Value = serde_yaml::from_str(content)
            .map_err(|e| RegistryError::Parse(format!("{label}: YAML 非法: {e}")))?;
        let mrs = root
            .get("mapping_rule_set")
            .ok_or_else(|| RegistryError::MissingField(format!("{label}: 缺 mapping_rule_set")))?;
        let set_id = req_str(mrs, "set_id", label)?.to_string();
        let version = req_str(mrs, "version", label)?.to_string();
        let list = mrs
            .get("rules")
            .and_then(Value::as_array)
            .ok_or_else(|| RegistryError::MissingField(format!("{label}: rules 非数组")))?;
        let mut rules = Vec::new();
        for item in list {
            let input = item
                .get("input")
                .ok_or_else(|| RegistryError::MissingField(format!("{label}: rule 缺 input")))?;
            let output = item
                .get("output")
                .ok_or_else(|| RegistryError::MissingField(format!("{label}: rule 缺 output")))?;
            let conditions = str_array(item.get("conditions"));
            let evidence_requirements = str_array(item.get("evidence_requirements"));
            let unresolved_condition = item
                .get("failure_behavior")
                .and_then(|fb| fb.get("unresolved_condition"))
                .and_then(Value::as_str)
                .map(str::to_string);
            rules.push(MappingRule {
                rule_id: req_str(item, "rule_id", label)?.to_string(),
                query_semantics: req_str(input, "query_semantics", label)?.to_string(),
                raw_result: req_str(input, "raw_result", label)?.to_string(),
                conditions,
                output: req_str(output, "logical_result", label)?.to_string(),
                evidence_requirements,
                unresolved_condition,
            });
        }
        Ok(Self {
            set_id,
            version,
            rules,
        })
    }

    /// 规则集 ID。
    pub fn set_id(&self) -> &str {
        &self.set_id
    }
}

/// 一次映射裁决结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MappingOutcome {
    /// 成功映射到某逻辑结论。
    Mapped {
        /// 逻辑结果（§5.2 九值之一）。
        logical_result: String,
        /// 命中规则 ID。
        mapping_rule_id: String,
        /// 命中规则集版本。
        mapping_rule_version: String,
        /// 决策轨迹（稳定序）。
        decision_trace: Vec<String>,
    },
    /// 拒绝映射，给出 §9.3 错误码。
    Rejected {
        /// 错误码。
        error: MapError,
        /// 相关规则 ID（若已选定候选）。
        mapping_rule_id: Option<String>,
        /// 可读原因。
        reason: String,
        /// 决策轨迹。
        decision_trace: Vec<String>,
    },
}

/// 结果语义引擎（持有已加载规则集）。
#[derive(Debug, Clone)]
pub struct ResultSemanticEngine {
    sets: Vec<RuleSet>,
}

impl ResultSemanticEngine {
    /// 加载全部 3 份 `result-mapping-*.yaml`。
    ///
    /// # Errors
    ///
    /// 任一规则集解析失败时返回 [`RegistryError`]。
    pub fn load() -> Result<Self, RegistryError> {
        let mut sets = Vec::new();
        for cf in contracts::rules() {
            if cf.name.starts_with("result-mapping-") {
                sets.push(RuleSet::from_yaml(cf.content, cf.name)?);
            }
        }
        Ok(Self { sets })
    }

    /// 从给定规则集构造（供测试注入合成规则以独立测出歧义/冲突码）。
    pub fn from_rule_sets(sets: Vec<RuleSet>) -> Self {
        Self { sets }
    }

    /// 已加载规则集数量（应为 3）。
    pub fn set_count(&self) -> usize {
        self.sets.len()
    }

    /// 对输入做数据驱动映射裁决（纯函数，确定性）。
    #[must_use]
    pub fn map(&self, input: &RawInput<'_>) -> MappingOutcome {
        // 段 1：跨全部规则集收集命中（稳定序：按加载顺序、集内规则顺序）。
        let mut hits: Vec<(&RuleSet, &MappingRule)> = Vec::new();
        for set in &self.sets {
            for rule in &set.rules {
                let qs_match =
                    rule.query_semantics == "ANY" || rule.query_semantics == input.query_semantics;
                if qs_match && rule.raw_result == input.raw_engine_result {
                    hits.push((set, rule));
                }
            }
        }
        match hits.len() {
            0 => {
                return MappingOutcome::Rejected {
                    error: MapError::UnsupportedQuerySemantics,
                    mapping_rule_id: None,
                    reason: format!(
                        "无规则覆盖 query={} raw={}",
                        input.query_semantics, input.raw_engine_result
                    ),
                    decision_trace: vec!["QUERY_SEMANTICS_UNMATCHED".to_string()],
                };
            }
            n if n > 1 => {
                let ids: Vec<&str> = hits.iter().map(|(_, r)| r.rule_id.as_str()).collect();
                return MappingOutcome::Rejected {
                    error: MapError::AmbiguousResultMapping,
                    mapping_rule_id: None,
                    reason: format!("多规则同时命中: {ids:?}"),
                    decision_trace: vec!["MULTIPLE_RULES_MATCHED".to_string()],
                };
            }
            _ => {}
        }
        let (set, rule) = hits[0];
        let mut trace = vec!["QUERY_SEMANTICS_MATCHED".to_string()];

        // 段 3（先于门控）：被禁的结论升级检查。
        if is_forbidden_upgrade(input.raw_engine_result, &rule.output) {
            return MappingOutcome::Rejected {
                error: MapError::MappingRuleConflict,
                mapping_rule_id: Some(rule.rule_id.clone()),
                reason: format!(
                    "命中禁止的结论升级: raw={} -> {}",
                    input.raw_engine_result, rule.output
                ),
                decision_trace: trace,
            };
        }

        // 段 2：语义门控（固定顺序，命中规则声明的条件才检查）。
        for cond in &rule.conditions {
            match cond.as_str() {
                "semantic_translation_is_sound" => {
                    if input.semantic_translation == "EXACT" {
                        trace.push("TRANSLATION_SOUNDNESS_CONFIRMED".to_string());
                    } else {
                        return MappingOutcome::Rejected {
                            error: MapError::UnsoundTranslation,
                            mapping_rule_id: Some(rule.rule_id.clone()),
                            reason: format!("语义翻译不保真: {}", input.semantic_translation),
                            decision_trace: trace,
                        };
                    }
                }
                "assumptions_are_resolved" => {
                    if input.assumption_status == "RESOLVED" {
                        trace.push("ASSUMPTIONS_RESOLVED".to_string());
                    } else {
                        return MappingOutcome::Rejected {
                            error: MapError::UnresolvedAssumption,
                            mapping_rule_id: Some(rule.rule_id.clone()),
                            reason: format!("假设未消解: {}", input.assumption_status),
                            decision_trace: trace,
                        };
                    }
                }
                "result_is_complete" => {
                    if input.completeness == "COMPLETE" {
                        trace.push("RESULT_COMPLETE".to_string());
                    } else {
                        return MappingOutcome::Rejected {
                            error: MapError::IncompleteResult,
                            mapping_rule_id: Some(rule.rule_id.clone()),
                            reason: format!("结果不完整: {}", input.completeness),
                            decision_trace: trace,
                        };
                    }
                }
                "result_is_applicable" => {
                    if input.applicability == "APPLICABLE" {
                        trace.push("RESULT_APPLICABLE".to_string());
                    } else {
                        return MappingOutcome::Rejected {
                            error: MapError::StaleResult,
                            mapping_rule_id: Some(rule.rule_id.clone()),
                            reason: format!("结果不适用/已过期: {}", input.applicability),
                            decision_trace: trace,
                        };
                    }
                }
                other => {
                    // 外部条件：使用方未声明满足则按 failure_behavior 降级。
                    if input.attested_conditions.contains(other) {
                        trace.push(format!("CONDITION_ATTESTED:{other}"));
                    } else {
                        let downgraded = rule
                            .unresolved_condition
                            .clone()
                            .unwrap_or_else(|| "UNKNOWN".to_string());
                        trace.push(format!("CONDITION_UNRESOLVED:{other}"));
                        return MappingOutcome::Mapped {
                            logical_result: downgraded,
                            mapping_rule_id: rule.rule_id.clone(),
                            mapping_rule_version: set.version.clone(),
                            decision_trace: trace,
                        };
                    }
                }
            }
        }

        // 证据门控（有 evidence_requirements 才检查）。
        if !rule.evidence_requirements.is_empty() {
            if input.evidence_status == "VALID" {
                trace.push("EVIDENCE_REQUIREMENTS_SATISFIED".to_string());
            } else {
                return MappingOutcome::Rejected {
                    error: MapError::InvalidEvidence,
                    mapping_rule_id: Some(rule.rule_id.clone()),
                    reason: format!("证据无效: {}", input.evidence_status),
                    decision_trace: trace,
                };
            }
        }

        MappingOutcome::Mapped {
            logical_result: rule.output.clone(),
            mapping_rule_id: rule.rule_id.clone(),
            mapping_rule_version: set.version.clone(),
            decision_trace: trace,
        }
    }
}

/// 被禁的结论升级（§5.2 查询层≠命题层、§5.5 有界不升无界、CORE-002:355 超时不转反例）。
fn is_forbidden_upgrade(raw: &str, logical: &str) -> bool {
    matches!(
        (raw, logical),
        ("SAT", "PROVED") | ("BOUNDED_PASS", "PROVED") | ("TIMEOUT", "DISPROVED")
    )
}

/// 读取可选字符串数组字段。
fn str_array(val: Option<&Value>) -> Vec<String> {
    val.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// 读取必需字符串字段。
fn req_str<'a>(obj: &'a Value, key: &str, label: &str) -> Result<&'a str, RegistryError> {
    obj.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| RegistryError::MissingField(format!("{label}: 缺字段 {key}")))
}
