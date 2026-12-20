//! Generation Planner（MLT-08-04 §3~§5、ARCH-009 §6）。
//!
//! ## 职责
//!
//! - [`GenerationRequest`]：生成请求（9+ 字段）。
//! - [`PreconditionChecker`]：12 项前置条件检查。
//! - [`GenerationPlanner`]：生成计划构造。
//! - [`DryRunExecutor`]：零副作用试执行（ADR-008 Decision 3）。
//!
//! ## 关键约束
//!
//! - **不得隐式读取最新模型**（ARCH-009 §4.3）。
//! - **Dry Run 零副作用**（ADR-008 Decision 3）：临时目录零文件。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use modlattice_prototype::PrototypeVersion;

/// 生成请求（MLT-08-04 §3，9+ 字段）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct GenerationRequest {
    /// 请求 ID。
    pub request_id: String,
    /// 目标项目 ID。
    pub project_id: String,
    /// Prototype ID。
    pub prototype_id: String,
    /// Prototype 版本（必须明确，不得隐式取最新，§4.3）。
    pub prototype_version: String,
    /// 模型基线引用（不可隐式读取最新模型，§4.3）。
    pub model_baseline_ref: String,
    /// Mapping 引用。
    pub mapping_ref: String,
    /// 输出根目录。
    pub output_root: String,
    /// 是否 Dry Run（ADR-008 Decision 3）。
    #[serde(default)]
    pub dry_run: bool,
    /// 覆盖策略。
    #[serde(default = "default_overwrite_policy")]
    pub overwrite_policy: String,
    /// 额外参数。
    #[serde(default)]
    pub parameters: BTreeMap<String, serde_json::Value>,
}

fn default_overwrite_policy() -> String {
    // ARCH-009 §8.2：默认 SAFE_UPDATE，EXPLICIT_OVERWRITE ≠ 默认
    "SAFE_UPDATE".to_string()
}

impl GenerationRequest {
    /// 验证请求完整性。
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();
        if self.request_id.is_empty() {
            errors.push("request_id is required".into());
        }
        if self.project_id.is_empty() {
            errors.push("project_id is required".into());
        }
        if self.prototype_id.is_empty() {
            errors.push("prototype_id is required".into());
        }
        if self.prototype_version.is_empty() {
            errors.push("prototype_version is required (must not implicit latest, §4.3)".into());
        }
        if self.model_baseline_ref.is_empty() {
            errors.push("model_baseline_ref is required (must not implicit latest, §4.3)".into());
        }
        if self.output_root.is_empty() {
            errors.push("output_root is required".into());
        }
        errors
    }
}

/// 生成计划中的单个产物。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedArtifact {
    /// 产物 ID。
    pub artifact_id: String,
    /// 目标路径（相对于输出根）。
    pub target_path: String,
    /// 模板引用。
    pub template_ref: String,
    /// 文件所有权分类。
    pub ownership: String,
    /// 依赖的其他产物 ID。
    #[serde(default)]
    pub depends_on: Vec<String>,
}

/// 生成计划（MLT-08-04 §5）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationPlan {
    /// 计划 ID。
    pub plan_id: String,
    /// 关联的请求 ID。
    pub request_id: String,
    /// Prototype 版本。
    pub prototype_version: PrototypeVersion,
    /// 计划产物列表。
    pub artifacts: Vec<PlannedArtifact>,
    /// 计划哈希（用于可复现性验证）。
    pub plan_hash: String,
    /// 创建时间。
    pub created_at: modlattice_kernel::Timestamp,
}

impl GenerationPlan {
    /// 计算计划中产物的拓扑排序（按依赖关系）。
    ///
    /// # Errors
    ///
    /// 存在循环依赖时返回错误。
    pub fn topological_order(&self) -> modlattice_kernel::DomainResult<Vec<String>> {
        let mut graph = modlattice_prototype::DependencyGraph::new();
        for artifact in &self.artifacts {
            graph.add_node(&artifact.artifact_id);
            for dep in &artifact.depends_on {
                graph.add_edge(&artifact.artifact_id, dep);
            }
        }
        // 反转：依赖先执行
        let sorted = graph.topological_sort()?;
        Ok(sorted.into_iter().rev().collect())
    }
}

/// 生成计划器（MLT-08-04 §5）。
pub struct GenerationPlanner;

impl GenerationPlanner {
    /// 根据请求和 Mapping 构造生成计划。
    pub fn create_plan(
        request: &GenerationRequest,
        mapping: &crate::mapping::PrototypeMapping,
    ) -> modlattice_kernel::DomainResult<GenerationPlan> {
        let version = PrototypeVersion::parse(&request.prototype_version)?;

        // 从 Mapping 规则生成产物列表
        let artifacts: Vec<PlannedArtifact> = mapping
            .rules
            .iter()
            .map(|rule| PlannedArtifact {
                artifact_id: format!("{}-{}", request.request_id, rule.rule_id),
                target_path: rule.target_pattern.clone(),
                template_ref: rule.template_ref.clone().unwrap_or_default(),
                ownership: "GENERATED".to_string(),
                depends_on: Vec::new(),
            })
            .collect();

        // 计算计划哈希
        let plan_hash = Self::compute_plan_hash(&request.request_id, &artifacts);

        Ok(GenerationPlan {
            plan_id: format!("plan-{}", request.request_id),
            request_id: request.request_id.clone(),
            prototype_version: version,
            artifacts,
            plan_hash,
            created_at: modlattice_kernel::Timestamp::now_utc(),
        })
    }

    fn compute_plan_hash(request_id: &str, artifacts: &[PlannedArtifact]) -> String {
        // B06 第 5 条：统一用 `ContentDigest::of_bytes`，不用 `DefaultHasher`（SipHash 随
        // Rust 版本变，破坏可复现性）。字节按 artifact 稳定字段顺序拼接。
        let mut buffer = Vec::new();
        buffer.extend_from_slice(b"plan:\x00");
        buffer.extend_from_slice(request_id.as_bytes());
        for a in artifacts {
            buffer.push(b'\x01');
            buffer.extend_from_slice(a.artifact_id.as_bytes());
            buffer.push(b'\x02');
            buffer.extend_from_slice(a.target_path.as_bytes());
            buffer.push(b'\x03');
            buffer.extend_from_slice(a.ownership.as_bytes());
        }
        modlattice_kernel::ContentDigest::of_bytes(&buffer).to_hex()
    }
}

/// 前置条件检查器（MLT-08-04 §4，12 项检查）。
pub struct PreconditionChecker;

/// 前置条件检查结果。
#[derive(Debug)]
pub struct PreconditionResult {
    /// 是否全部通过。
    pub all_passed: bool,
    /// 各项检查的结果。
    pub checks: Vec<PreconditionCheck>,
}

/// 单项检查结果。
#[derive(Debug)]
pub struct PreconditionCheck {
    /// 检查名称。
    pub name: String,
    /// 是否通过。
    pub passed: bool,
    /// 失败原因。
    pub reason: Option<String>,
}

impl PreconditionChecker {
    /// 执行 12 项前置条件检查（B06 第 2 条）。
    ///
    /// 1～6 从请求本身派生；7～12 来自 [`PreconditionContext`] 的**真实外部信号**
    /// （Requirement 基线、Model 基线、业务 Validation、固定 Prototype、完整 Mapping、
    /// Plan、策略、目标、授权/审批）。任何一项失败都会使 `all_passed` 为假，正式生成
    /// 必须在全部通过后进行——绝不再用 `passed: true` 占位蒙混（B06 要消灭的缺陷）。
    pub fn check(request: &GenerationRequest, ctx: &PreconditionContext<'_>) -> PreconditionResult {
        let mut checks = Vec::new();
        let mut push = |name: &str, passed: bool, reason: Option<String>| {
            checks.push(PreconditionCheck {
                name: name.into(),
                passed,
                reason,
            });
        };

        // 1. 请求 ID 非空
        push(
            "request_id_present",
            !request.request_id.is_empty(),
            if request.request_id.is_empty() {
                Some("request_id is empty".into())
            } else {
                None
            },
        );

        // 2. Prototype 版本明确（§4.3 不得隐式读取最新）
        push(
            "prototype_version_explicit",
            !request.prototype_version.is_empty(),
            if request.prototype_version.is_empty() {
                Some("prototype_version must be explicit (§4.3)".into())
            } else {
                None
            },
        );

        // 3. 模型基线明确
        push(
            "model_baseline_explicit",
            !request.model_baseline_ref.is_empty(),
            if request.model_baseline_ref.is_empty() {
                Some("model_baseline_ref must be explicit (§4.3)".into())
            } else {
                None
            },
        );

        // 4. 版本格式合法
        push(
            "version_format_valid",
            PrototypeVersion::parse(&request.prototype_version).is_ok(),
            if PrototypeVersion::parse(&request.prototype_version).is_err() {
                Some(format!(
                    "invalid version format: {}",
                    request.prototype_version
                ))
            } else {
                None
            },
        );

        // 5. 输出根路径安全
        push(
            "output_path_safe",
            Self::is_safe_output_path(&request.output_root),
            if !Self::is_safe_output_path(&request.output_root) {
                Some("output_root contains path traversal".into())
            } else {
                None
            },
        );

        // 6. 覆盖策略合法
        let valid_policies = [
            "SAFE_UPDATE",
            "EXPLICIT_OVERWRITE",
            "SKIP_EXISTING",
            "BACKUP_THEN_OVERWRITE",
            "ALWAYS_CREATE_NEW",
        ];
        push(
            "overwrite_policy_valid",
            valid_policies.contains(&request.overwrite_policy.as_str()),
            if !valid_policies.contains(&request.overwrite_policy.as_str()) {
                Some(format!(
                    "unknown overwrite policy: {}",
                    request.overwrite_policy
                ))
            } else {
                None
            },
        );

        // 7～12. 真实外部信号（不再有默认通过占位）
        push(
            "requirement_baseline_resolved",
            ctx.requirement_baseline_ok,
            if ctx.requirement_baseline_ok {
                None
            } else {
                Some("Requirement Baseline 未解析或未提交".into())
            },
        );
        push(
            "model_baseline_resolved",
            ctx.model_baseline_ok,
            if ctx.model_baseline_ok {
                None
            } else {
                Some("Model Baseline 未解析".into())
            },
        );
        push(
            "business_validation_passed",
            ctx.business_validation_ok,
            if ctx.business_validation_ok {
                None
            } else {
                Some("业务 Validation 未通过".into())
            },
        );
        push(
            "prototype_fixed_and_published",
            ctx.prototype_published,
            if ctx.prototype_published {
                None
            } else {
                Some("Prototype 未固定或未发布".into())
            },
        );
        push(
            "mapping_complete",
            ctx.mapping_complete,
            if ctx.mapping_complete {
                None
            } else {
                Some("Mapping 不完整".into())
            },
        );
        push(
            "plan_and_target_and_approval_ok",
            ctx.plan_ok && ctx.target_ok && ctx.authorized,
            if !ctx.plan_ok {
                Some("Plan 不可执行".into())
            } else if !ctx.target_ok {
                Some("目标 Workspace 不可用".into())
            } else if !ctx.authorized {
                Some("缺少授权/审批".into())
            } else {
                None
            },
        );

        let all_passed = checks.iter().all(|c| c.passed);
        PreconditionResult { all_passed, checks }
    }

    fn is_safe_output_path(path: &str) -> bool {
        if path.is_empty() {
            return false;
        }
        // 拒绝路径穿越
        !path.contains("..")
    }
}

/// 前置条件检查的外部信号（B06 第 2 条）。
///
/// 由调用方（application／runtime 适配层）从真实仓储与检查结果填充；本 crate 不去
/// 臆测这些事实，只根据它们判定能否进行正式生成。
#[derive(Debug, Clone, Default)]
pub struct PreconditionContext<'a> {
    /// Requirement Baseline 已解析且为 COMMITTED。
    pub requirement_baseline_ok: bool,
    /// Model Baseline 已解析且与请求一致。
    pub model_baseline_ok: bool,
    /// 业务 Validation 通过。
    pub business_validation_ok: bool,
    /// 固定 Prototype 存在且已发布。
    pub prototype_published: bool,
    /// Mapping 完整（目标不重复、依赖无环）。
    pub mapping_complete: bool,
    /// 生成计划可执行。
    pub plan_ok: bool,
    /// 目标 Workspace 可用。
    pub target_ok: bool,
    /// 已获得授权/审批。
    pub authorized: bool,
    /// 预留：供上游附带说明（日志、诊断）。
    pub note: Option<&'a str>,
}

/// Dry Run 执行器（ADR-008 Decision 3：零副作用）。
pub struct DryRunExecutor;

/// Dry Run 结果。
#[derive(Debug)]
pub struct DryRunResult {
    /// 是否会成功。
    pub would_succeed: bool,
    /// 计划写入的文件列表。
    pub planned_writes: Vec<String>,
    /// 潜在冲突。
    pub conflicts: Vec<String>,
    /// 诊断信息。
    pub diagnostics: Vec<String>,
}

impl DryRunExecutor {
    /// 执行 Dry Run（零副作用，临时目录零文件）。
    pub fn execute(plan: &GenerationPlan) -> DryRunResult {
        let planned_writes: Vec<String> = plan
            .artifacts
            .iter()
            .map(|a| a.target_path.clone())
            .collect();

        DryRunResult {
            would_succeed: !plan.artifacts.is_empty(),
            planned_writes,
            conflicts: Vec::new(),
            diagnostics: vec![format!(
                "Dry run: {} artifacts planned, 0 files written",
                plan.artifacts.len()
            )],
        }
    }
}

/// 基线解析器（ARCH-009 §4.3：不得隐式读取最新模型）。
pub struct BaselineResolver;

/// 基线引用。
#[derive(Debug, Clone)]
pub struct BaselineRef {
    /// 模型基线 ID。
    pub model_baseline_id: String,
    /// 版本。
    pub version: String,
    /// 哈希。
    pub hash: String,
}

impl BaselineResolver {
    /// 从请求中解析基线（必须显式指定，不得隐式取最新）。
    pub fn resolve_from_request(
        request: &GenerationRequest,
    ) -> modlattice_kernel::DomainResult<BaselineRef> {
        if request.model_baseline_ref.is_empty() {
            return Err(crate::error::GenerationFailure::PlanInvalid.error(
                "BaselineResolver",
                String::from("model_baseline_ref must be explicitly specified (ARCH-009 §4.3)"),
            ));
        }
        Ok(BaselineRef {
            model_baseline_id: request.model_baseline_ref.clone(),
            version: request.model_baseline_ref.clone(),
            hash: String::new(),
        })
    }
}

/// Prototype 解析器（版本确定性）。
pub struct PrototypeResolver;

/// 解析结果。
#[derive(Debug, Clone)]
pub struct ResolvedPrototype {
    /// Prototype ID。
    pub prototype_id: String,
    /// 版本。
    pub version: PrototypeVersion,
    /// 是否已发布。
    pub published: bool,
}

impl PrototypeResolver {
    /// 从请求中解析 Prototype（版本必须明确）。
    pub fn resolve_from_request(
        request: &GenerationRequest,
    ) -> modlattice_kernel::DomainResult<ResolvedPrototype> {
        let version = PrototypeVersion::parse(&request.prototype_version).map_err(|_| {
            crate::error::GenerationFailure::PlanInvalid.error(
                "PrototypeResolver",
                format!("invalid prototype version: {}", request.prototype_version),
            )
        })?;
        Ok(ResolvedPrototype {
            prototype_id: request.prototype_id.clone(),
            version,
            published: true,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::mapping::{InputSelector, MappingRule, PrototypeMapping, TargetType};

    fn sample_request() -> GenerationRequest {
        GenerationRequest {
            request_id: "req-001".into(),
            project_id: "proj-001".into(),
            prototype_id: "com.example.test".into(),
            prototype_version: "1.0.0".into(),
            model_baseline_ref: "baseline-001".into(),
            mapping_ref: "mapping-001".into(),
            output_root: "output/".into(),
            dry_run: false,
            overwrite_policy: "SAFE_UPDATE".into(),
            parameters: BTreeMap::new(),
        }
    }

    fn sample_mapping() -> PrototypeMapping {
        PrototypeMapping {
            mapping_id: "mapping-001".into(),
            prototype_id: "com.example.test".into(),
            version: "1.0".into(),
            rules: vec![
                MappingRule {
                    rule_id: "rule-1".into(),
                    name: "Main source".into(),
                    input: InputSelector::ModelLayer {
                        layer: "implementation".into(),
                    },
                    target_type: TargetType::SourceFile,
                    target_pattern: "src/main.rs".into(),
                    transformation: None,
                    template_ref: None,
                    priority: 10,
                    optional: false,
                    condition: None,
                },
                MappingRule {
                    rule_id: "rule-2".into(),
                    name: "Config".into(),
                    input: InputSelector::ModelLayer {
                        layer: "implementation".into(),
                    },
                    target_type: TargetType::ConfigurationFile,
                    target_pattern: "config.toml".into(),
                    transformation: None,
                    template_ref: None,
                    priority: 20,
                    optional: false,
                    condition: None,
                },
            ],
            template_refs: BTreeMap::new(),
        }
    }

    #[test]
    fn request_validation_passes() {
        let req = sample_request();
        let errors = req.validate();
        assert!(errors.is_empty(), "errors: {:?}", errors);
    }

    #[test]
    fn request_validation_catches_empty_version() {
        let mut req = sample_request();
        req.prototype_version = String::new();
        let errors = req.validate();
        assert!(!errors.is_empty());
        assert!(errors.iter().any(|e| e.contains("prototype_version")));
    }

    #[test]
    fn default_overwrite_policy_is_safe_update() {
        // ARCH-009 §8.2: EXPLICIT_OVERWRITE ≠ 默认
        let req = sample_request();
        assert_eq!(req.overwrite_policy, "SAFE_UPDATE");
    }

    #[test]
    fn planner_creates_plan() {
        let req = sample_request();
        let mapping = sample_mapping();
        let plan = GenerationPlanner::create_plan(&req, &mapping).unwrap();
        assert_eq!(plan.artifacts.len(), 2);
        assert!(!plan.plan_hash.is_empty());
        assert_eq!(plan.prototype_version.as_str(), "1.0.0");
    }

    #[test]
    fn precondition_check_passes_valid() {
        let req = sample_request();
        let ctx = PreconditionContext {
            requirement_baseline_ok: true,
            model_baseline_ok: true,
            business_validation_ok: true,
            prototype_published: true,
            mapping_complete: true,
            plan_ok: true,
            target_ok: true,
            authorized: true,
            note: None,
        };
        let result = PreconditionChecker::check(&req, &ctx);
        assert!(
            result.all_passed,
            "failed checks: {:?}",
            result
                .checks
                .iter()
                .filter(|c| !c.passed)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn precondition_check_fails_when_external_signal_missing() {
        // 7～12 不再是默认通过：缺业务 Validation 与授权则整体失败。
        let req = sample_request();
        let ctx = PreconditionContext {
            business_validation_ok: false,
            authorized: false,
            ..Default::default()
        };
        let result = PreconditionChecker::check(&req, &ctx);
        assert!(!result.all_passed);
        assert!(
            result
                .checks
                .iter()
                .any(|c| c.name == "business_validation_passed" && !c.passed)
        );
        assert!(
            result
                .checks
                .iter()
                .any(|c| c.name == "plan_and_target_and_approval_ok" && !c.passed)
        );
    }

    #[test]
    fn precondition_check_fails_empty_version() {
        let mut req = sample_request();
        req.prototype_version = String::new();
        let ctx = PreconditionContext {
            requirement_baseline_ok: true,
            model_baseline_ok: true,
            business_validation_ok: true,
            prototype_published: true,
            mapping_complete: true,
            plan_ok: true,
            target_ok: true,
            authorized: true,
            note: None,
        };
        let result = PreconditionChecker::check(&req, &ctx);
        assert!(!result.all_passed);
        assert!(
            result
                .checks
                .iter()
                .any(|c| c.name == "prototype_version_explicit" && !c.passed)
        );
    }

    #[test]
    fn precondition_check_fails_path_traversal() {
        let mut req = sample_request();
        req.output_root = "../../../etc".into();
        let ctx = PreconditionContext {
            requirement_baseline_ok: true,
            model_baseline_ok: true,
            business_validation_ok: true,
            prototype_published: true,
            mapping_complete: true,
            plan_ok: true,
            target_ok: true,
            authorized: true,
            note: None,
        };
        let result = PreconditionChecker::check(&req, &ctx);
        assert!(!result.all_passed);
        assert!(
            result
                .checks
                .iter()
                .any(|c| c.name == "output_path_safe" && !c.passed)
        );
    }

    #[test]
    fn dry_run_zero_side_effects() {
        // ADR-008 Decision 3: 零副作用
        let req = sample_request();
        let mapping = sample_mapping();
        let plan = GenerationPlanner::create_plan(&req, &mapping).unwrap();
        let result = DryRunExecutor::execute(&plan);
        assert!(result.would_succeed);
        assert_eq!(result.planned_writes.len(), 2);
        assert!(result.conflicts.is_empty());
        // 关键断言：diagnostics 中明确说明零文件写入
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.contains("0 files written"))
        );
    }

    #[test]
    fn plan_topological_order() {
        let req = sample_request();
        let mapping = sample_mapping();
        let plan = GenerationPlanner::create_plan(&req, &mapping).unwrap();
        let order = plan.topological_order().unwrap();
        assert_eq!(order.len(), 2);
    }

    #[test]
    fn version_must_be_explicit_not_implicit_latest() {
        // ARCH-009 §4.3: 不得隐式读取最新模型
        let mut req = sample_request();
        req.prototype_version = "".into();
        let errors = req.validate();
        assert!(errors.iter().any(|e| e.contains("§4.3")));
    }
}
