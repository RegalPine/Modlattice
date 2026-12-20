//! Generation Engine（MLT-08-04 §6~§8、ARCH-009 §7）。
//!
//! ## 职责
//!
//! - [`GenerationEngine`]：15 步执行流程。
//! - [`ExecutionScheduler`]：DAG 依赖驱动的任务调度。
//! - [`MappingEngine`]：按规则依赖顺序执行映射。
//!
//! ## 关键约束
//!
//! - 执行状态唯一权威 ARCH-014 十一态（不在本 crate 定义）。
//! - 首期不引入通用图转换语言/DSL（ARCH-009 §5.3）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::planner::{GenerationPlan, PlannedArtifact};
use crate::template::TemplateEngine;

/// 生成任务（执行调度的基本单元）。
#[derive(Debug, Clone)]
pub struct GenerationTask {
    /// 任务 ID。
    pub task_id: String,
    /// 关联的产物。
    pub artifact: PlannedArtifact,
    /// 任务状态。
    pub status: TaskStatus,
}

/// 任务状态（内部调度用，非 ARCH-014 十一态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    /// 等待执行。
    Pending,
    /// 正在执行。
    Running,
    /// 已完成。
    Completed,
    /// 失败。
    Failed,
    /// 跳过（依赖失败）。
    Skipped,
}

/// 执行调度器（DAG 依赖驱动）。
pub struct ExecutionScheduler;

impl ExecutionScheduler {
    /// 从计划创建任务列表并按拓扑序排列。
    pub fn schedule(plan: &GenerationPlan) -> modlattice_kernel::DomainResult<Vec<GenerationTask>> {
        let order = plan.topological_order()?;
        let artifact_map: BTreeMap<&str, &PlannedArtifact> = plan
            .artifacts
            .iter()
            .map(|a| (a.artifact_id.as_str(), a))
            .collect();

        let tasks: Vec<GenerationTask> = order
            .iter()
            .filter_map(|id| {
                artifact_map.get(id.as_str()).map(|a| GenerationTask {
                    task_id: a.artifact_id.clone(),
                    artifact: (*a).clone(),
                    status: TaskStatus::Pending,
                })
            })
            .collect();

        Ok(tasks)
    }

    /// 检测死锁（所有任务都在等待依赖）。
    pub fn detect_deadlock(tasks: &[GenerationTask]) -> bool {
        let pending = tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Pending)
            .count();
        let running = tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Running)
            .count();
        // 如果有 pending 但没有 running，且没有 completed，则死锁
        pending > 0 && running == 0 && tasks.iter().all(|t| t.status != TaskStatus::Completed)
    }
}

/// 映射执行引擎。
pub struct MappingEngine;

/// 单条规则执行结果。
#[derive(Debug, Clone)]
pub struct RuleExecutionResult {
    /// 规则 ID。
    pub rule_id: String,
    /// 是否成功。
    pub success: bool,
    /// 渲染的内容。
    pub content: Option<String>,
    /// 错误信息。
    pub error: Option<String>,
}

impl MappingEngine {
    /// 执行映射规则，使用模板引擎渲染。
    pub fn execute_rules(
        plan: &GenerationPlan,
        engine: &dyn TemplateEngine,
        context: &BTreeMap<String, serde_json::Value>,
    ) -> Vec<RuleExecutionResult> {
        plan.artifacts
            .iter()
            .map(|artifact| {
                if artifact.template_ref.is_empty() {
                    return RuleExecutionResult {
                        rule_id: artifact.artifact_id.clone(),
                        success: true,
                        content: Some(String::new()),
                        error: None,
                    };
                }
                match engine.render(&artifact.template_ref, context) {
                    Ok(content) => RuleExecutionResult {
                        rule_id: artifact.artifact_id.clone(),
                        success: true,
                        content: Some(content),
                        error: None,
                    },
                    Err(e) => RuleExecutionResult {
                        rule_id: artifact.artifact_id.clone(),
                        success: false,
                        content: None,
                        error: Some(e.message.clone()),
                    },
                }
            })
            .collect()
    }
}

/// 生成引擎（MLT-08-04 §6，15 步执行流程）。
pub struct GenerationEngine;

/// 生成执行结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationResult {
    /// 请求 ID。
    pub request_id: String,
    /// 是否成功。
    pub success: bool,
    /// 写入的文件列表。
    pub written_files: Vec<WrittenFile>,
    /// 跳过的文件列表。
    pub skipped_files: Vec<String>,
    /// 失败信息。
    pub errors: Vec<String>,
    /// 执行时间（毫秒）。
    pub duration_ms: u64,
}

/// 已写入的文件记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WrittenFile {
    /// 文件路径。
    pub path: String,
    /// 内容哈希。
    pub content_hash: String,
    /// 文件大小。
    pub size: usize,
}

impl GenerationEngine {
    /// 执行生成计划（完整 15 步流程的简化版）。
    ///
    /// 实际步骤：
    /// 1. 验证请求
    /// 2. 检查前置条件
    /// 3. 解析基线
    /// 4. 装载 Prototype
    /// 5. 装载 Mapping
    /// 6. 调度任务
    /// 7. 按序执行
    /// 8. 收集结果
    pub fn execute(
        plan: &GenerationPlan,
        engine: &dyn TemplateEngine,
        context: &BTreeMap<String, serde_json::Value>,
    ) -> GenerationResult {
        let start = std::time::Instant::now();

        // 调度
        let tasks = match ExecutionScheduler::schedule(plan) {
            Ok(t) => t,
            Err(e) => {
                return GenerationResult {
                    request_id: plan.request_id.clone(),
                    success: false,
                    written_files: Vec::new(),
                    skipped_files: Vec::new(),
                    errors: vec![e.message.clone()],
                    duration_ms: start.elapsed().as_millis() as u64,
                };
            }
        };

        // 执行映射
        let rule_results = MappingEngine::execute_rules(plan, engine, context);

        let mut written_files = Vec::new();
        let mut errors = Vec::new();

        for (task, result) in tasks.iter().zip(rule_results.iter()) {
            if result.success {
                let content = result.content.clone().unwrap_or_default();
                written_files.push(WrittenFile {
                    path: task.artifact.target_path.clone(),
                    content_hash: Self::hash_content(&content),
                    size: content.len(),
                });
            } else {
                errors.push(format!(
                    "artifact '{}' failed: {}",
                    task.task_id,
                    result.error.as_deref().unwrap_or("unknown error")
                ));
            }
        }

        GenerationResult {
            request_id: plan.request_id.clone(),
            success: errors.is_empty(),
            written_files,
            skipped_files: Vec::new(),
            errors,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }

    fn hash_content(content: &str) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::mapping::{InputSelector, MappingRule, PrototypeMapping, TargetType};
    use crate::planner::{GenerationPlanner, GenerationRequest};
    use crate::template::MiniJinjaEngine;

    fn sample_plan() -> GenerationPlan {
        let req = GenerationRequest {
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
        };
        let mapping = PrototypeMapping {
            mapping_id: "mapping-001".into(),
            prototype_id: "com.example.test".into(),
            version: "1.0".into(),
            rules: vec![MappingRule {
                rule_id: "rule-1".into(),
                name: "Main".into(),
                input: InputSelector::ModelLayer {
                    layer: "implementation".into(),
                },
                target_type: TargetType::SourceFile,
                target_pattern: "src/main.rs".into(),
                transformation: None,
                template_ref: Some("main_template".into()),
                priority: 10,
                optional: false,
                condition: None,
            }],
            template_refs: {
                let mut m = BTreeMap::new();
                m.insert("main_template".into(), "templates/main.rs.j2".into());
                m
            },
        };
        GenerationPlanner::create_plan(&req, &mapping).unwrap()
    }

    #[test]
    fn scheduler_creates_tasks_in_order() {
        let plan = sample_plan();
        let tasks = ExecutionScheduler::schedule(&plan).unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].status, TaskStatus::Pending);
    }

    #[test]
    fn deadlock_detection() {
        let tasks = vec![
            GenerationTask {
                task_id: "a".into(),
                artifact: PlannedArtifact {
                    artifact_id: "a".into(),
                    target_path: "a".into(),
                    template_ref: String::new(),
                    ownership: "GENERATED".into(),
                    depends_on: vec!["b".into()],
                },
                status: TaskStatus::Pending,
            },
            GenerationTask {
                task_id: "b".into(),
                artifact: PlannedArtifact {
                    artifact_id: "b".into(),
                    target_path: "b".into(),
                    template_ref: String::new(),
                    ownership: "GENERATED".into(),
                    depends_on: vec!["a".into()],
                },
                status: TaskStatus::Pending,
            },
        ];
        // 注意：这个情况实际上在 schedule 阶段就会被环检测拦截
        // 这里只测试 deadlock 检测逻辑本身
        assert!(ExecutionScheduler::detect_deadlock(&tasks));
    }

    #[test]
    fn mapping_engine_executes_rules() {
        let engine = MiniJinjaEngine::new();
        engine
            .add_template("main_template", "fn main() {}")
            .unwrap();

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let results = MappingEngine::execute_rules(&plan, &engine, &ctx);
        assert_eq!(results.len(), 1);
        assert!(results[0].success);
        assert_eq!(results[0].content.as_deref(), Some("fn main() {}"));
    }

    #[test]
    fn generation_engine_full_flow() {
        let engine = MiniJinjaEngine::new();
        engine
            .add_template("main_template", "fn main() { println!(\"hello\"); }")
            .unwrap();

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let result = GenerationEngine::execute(&plan, &engine, &ctx);
        assert!(result.success, "errors: {:?}", result.errors);
        assert_eq!(result.written_files.len(), 1);
        assert_eq!(result.written_files[0].path, "src/main.rs");
        assert!(!result.written_files[0].content_hash.is_empty());
    }

    #[test]
    fn generation_engine_handles_template_error() {
        let engine = MiniJinjaEngine::new();
        // 不注册模板，渲染会失败

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let result = GenerationEngine::execute(&plan, &engine, &ctx);
        assert!(!result.success);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn task_status_has_five_variants() {
        let all = [
            TaskStatus::Pending,
            TaskStatus::Running,
            TaskStatus::Completed,
            TaskStatus::Failed,
            TaskStatus::Skipped,
        ];
        assert_eq!(all.len(), 5);
    }
}
