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

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use modlattice_kernel::ContentDigest;

use crate::io::RootedFs;
use crate::planner::{GenerationPlan, PlannedArtifact};
use crate::template::TemplateEngine;
use crate::writer::{ArtifactWriter, OverwritePolicy, WriteGrant};
use std::path::Path;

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
    ///
    /// **按 `artifact_id` 建表返回**（B06 第 4 条）：调用方按 artifact_id 取回结果，
    /// 而不是依赖“渲染结果与原任务列表同序”这一脆弱假设——下游是按拓扑序执行的，
    /// 若按 `zip` 关联就会把渲染内容配到错误的产物上。
    pub fn execute_rules(
        plan: &GenerationPlan,
        engine: &dyn TemplateEngine,
        context: &BTreeMap<String, serde_json::Value>,
    ) -> HashMap<String, RuleExecutionResult> {
        plan.artifacts
            .iter()
            .map(|artifact| {
                let result = if artifact.template_ref.is_empty() {
                    RuleExecutionResult {
                        rule_id: artifact.artifact_id.clone(),
                        success: true,
                        content: Some(String::new()),
                        error: None,
                    }
                } else {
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
                };
                (artifact.artifact_id.clone(), result)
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

/// 生成落盘参数（B06 第 4/7/8 条）。
///
/// 引擎不再“只算不写”：它把渲染产物交给 [`ArtifactWriter`] 经过根约束、授权
/// 与写前复检后才落盘；`written_files` 仅在真实提交后登记。
#[derive(Debug)]
pub struct GenerationOutput<'a> {
    /// 根约束的文件句柄（目标均为根内相对路径）。
    pub fs: &'a RootedFs,
    /// 覆盖策略。
    pub policy: OverwritePolicy,
    /// 写入授权（Ownership + 可信旧摘要 + 审批）。
    pub grant: &'a WriteGrant,
    /// Dry Run：为真时零副作用，不写盘也不登记 written_files（ADR-008 Decision 3）。
    pub dry_run: bool,
}

/// 已写入的文件记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WrittenFile {
    /// 相对根的文件路径。
    pub path: String,
    /// 内容摘要（`ContentDigest::of_bytes`）。
    pub content_hash: String,
    /// 文件字节大小。
    pub size: usize,
}

impl GenerationEngine {
    /// 执行生成计划（渲染→按 artifact_id 关联→根约束落盘）。
    ///
    /// # 关键约束
    ///
    /// - 只按 `artifact_id` 取渲染结果，绝不把拓扑序任务与原序结果 `zip`（B06 第 4 条）。
    /// - `written_files` 仅在真实 rename 提交后登记；渲染失败、缺映射、写盘失败都进 `errors`。
    pub fn execute(
        plan: &GenerationPlan,
        engine: &dyn TemplateEngine,
        context: &BTreeMap<String, serde_json::Value>,
        output: &GenerationOutput<'_>,
    ) -> GenerationResult {
        Self::execute_with_digests(plan, engine, context, output, &BTreeMap::new())
    }

    /// 同 [`Self::execute`]，但按目标路径提供**上次生成摘要**（增量再生成入口）。
    ///
    /// `trusted_digests` 的键是根内相对路径（与 `PlannedArtifact::target_path` 同口径），
    /// 值必须是**上一次生成时登记的摘要**（来自生成 Journal / GP-E13 清单），不能取
    /// 自当前磁盘字节——否则 `ArtifactWriter` 的「外部编辑」识别会被绕过（ARCH-009 §8.2）。
    ///
    /// 语义：
    /// - 命中标记的目标 → 用该摘要构造 `WriteGrant.trusted_digest`，磁盘现状一致才允许更新；
    /// - 未命中的目标 → 沿用 `output.grant`（新建路径不受影响；命中已存在文件仍 fail-closed）。
    ///
    /// # Errors
    ///
    /// 单个产物写盘冲突/失败进 `GenerationResult::errors`，`success` 为假且现场保留。
    pub fn execute_with_digests(
        plan: &GenerationPlan,
        engine: &dyn TemplateEngine,
        context: &BTreeMap<String, serde_json::Value>,
        output: &GenerationOutput<'_>,
        trusted_digests: &BTreeMap<String, String>,
    ) -> GenerationResult {
        let start = std::time::Instant::now();

        // 调度（拓扑序，含环检测）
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

        // 渲染：按 artifact_id 建表
        let rule_results = MappingEngine::execute_rules(plan, engine, context);
        let writer = ArtifactWriter::new(output.fs);

        let mut written_files = Vec::new();
        let mut skipped_files = Vec::new();
        let mut errors = Vec::new();

        for task in &tasks {
            let aid = task.artifact.artifact_id.as_str();
            // 用 artifact_id 取回自己的渲染结果（不是 zip 的下标对齐）。
            let Some(result) = rule_results.get(aid) else {
                errors.push(format!("artifact '{aid}' 缺少渲染结果"));
                continue;
            };
            if !result.success {
                errors.push(format!(
                    "artifact '{aid}' failed: {}",
                    result.error.as_deref().unwrap_or("unknown error")
                ));
                continue;
            }
            let content = result.content.clone().unwrap_or_default();
            let bytes = content.as_bytes();
            if output.dry_run {
                // 零副作用：不写盘、不登记 written_files（仅计划）。
                continue;
            }
            let target = Path::new(&task.artifact.target_path);
            // 有历史摘要的目标按「生成器拥有 + 可信旧摘要」授权，其余沿用调用方授权。
            let scoped_grant;
            let grant = match trusted_digests.get(&task.artifact.target_path) {
                Some(digest) => {
                    scoped_grant = WriteGrant {
                        trusted_digest: Some(digest.clone()),
                        ..output.grant.clone()
                    };
                    &scoped_grant
                }
                None => output.grant,
            };
            match writer.write(target, bytes, output.policy, grant) {
                Ok(wr) => {
                    if wr.status == crate::writer::FileStatus::Skipped {
                        skipped_files.push(task.artifact.target_path.clone());
                    } else {
                        written_files.push(WrittenFile {
                            path: task.artifact.target_path.clone(),
                            content_hash: wr.content_hash,
                            size: bytes.len(),
                        });
                    }
                }
                Err(e) => errors.push(format!("artifact '{aid}' 写入失败：{}", e.message)),
            }
        }

        GenerationResult {
            request_id: plan.request_id.clone(),
            success: errors.is_empty(),
            written_files,
            skipped_files,
            errors,
            duration_ms: start.elapsed().as_millis() as u64,
        }
    }

    /// 内容摘要统一入口（供上层复用，避免再引入 `DefaultHasher`）。
    #[must_use]
    pub fn content_digest(content: &[u8]) -> String {
        ContentDigest::of_bytes(content).to_hex()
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
    fn mapping_engine_executes_rules_keyed_by_artifact_id() {
        let engine = MiniJinjaEngine::new();
        engine
            .add_template("main_template", "fn main() {}")
            .unwrap();

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let results = MappingEngine::execute_rules(&plan, &engine, &ctx);
        assert_eq!(results.len(), 1);
        let aid = &plan.artifacts[0].artifact_id;
        let result = &results[aid];
        assert!(result.success);
        assert_eq!(result.content.as_deref(), Some("fn main() {}"));
    }

    #[test]
    fn generation_engine_full_flow_writes_to_disk() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let engine = MiniJinjaEngine::new();
        engine
            .add_template("main_template", "fn main() { println!(\"hello\"); }")
            .unwrap();

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let grant = WriteGrant::generated(None);
        let output = GenerationOutput {
            fs: &fs,
            policy: OverwritePolicy::SafeUpdate,
            grant: &grant,
            dry_run: false,
        };
        let result = GenerationEngine::execute(&plan, &engine, &ctx, &output);
        assert!(result.success, "errors: {:?}", result.errors);
        assert_eq!(result.written_files.len(), 1);
        assert_eq!(result.written_files[0].path, "src/main.rs");
        // 真实磁盘断言：文件存在且字节等于渲染内容。
        let written = fs.read(Path::new("src/main.rs")).unwrap().unwrap();
        assert_eq!(written, b"fn main() { println!(\"hello\"); }");
        assert_eq!(
            result.written_files[0].content_hash,
            ContentDigest::of_bytes(&written).to_hex()
        );
    }

    #[test]
    fn generation_engine_dry_run_has_zero_side_effects() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let engine = MiniJinjaEngine::new();
        engine
            .add_template("main_template", "fn main() {}")
            .unwrap();
        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let grant = WriteGrant::generated(None);
        let output = GenerationOutput {
            fs: &fs,
            policy: OverwritePolicy::SafeUpdate,
            grant: &grant,
            dry_run: true,
        };
        let result = GenerationEngine::execute(&plan, &engine, &ctx, &output);
        assert!(result.success);
        assert!(
            result.written_files.is_empty(),
            "dry run 不得登记 written_files"
        );
        assert_eq!(
            fs.kind(Path::new("src/main.rs")).unwrap(),
            crate::io::TargetKind::Missing
        );
    }

    #[test]
    fn generation_engine_handles_template_error() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let engine = MiniJinjaEngine::new();
        // 不注册模板，渲染会失败

        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let grant = WriteGrant::generated(None);
        let output = GenerationOutput {
            fs: &fs,
            policy: OverwritePolicy::SafeUpdate,
            grant: &grant,
            dry_run: false,
        };
        let result = GenerationEngine::execute(&plan, &engine, &ctx, &output);
        assert!(!result.success);
        assert!(!result.errors.is_empty());
        assert!(result.written_files.is_empty(), "失败不得登记已写");
    }

    /// 增量再生成必须消费「上次生成摘要」：无旧摘要不得覆盖、带可信旧摘要则更新、
    /// 磁盘被外部编辑时冲突并保留现场（ARCH-009 §8.2）。
    #[test]
    fn regeneration_requires_trusted_digest_and_preserves_external_edits() {
        let dir = tempfile::tempdir().unwrap();
        let fs = RootedFs::open(dir.path()).unwrap();
        let plan = sample_plan();
        let ctx = BTreeMap::new();
        let grant = WriteGrant::generated(None);
        let output = GenerationOutput {
            fs: &fs,
            policy: OverwritePolicy::SafeUpdate,
            grant: &grant,
            dry_run: false,
        };

        let first = MiniJinjaEngine::new();
        first.add_template("main_template", "// v1").unwrap();
        let r1 = GenerationEngine::execute(&plan, &first, &ctx, &output);
        assert!(r1.success, "首轮生成失败: {:?}", r1.errors);
        let v1_hash = ContentDigest::of_bytes(b"// v1").to_hex();
        assert_eq!(r1.written_files[0].content_hash, v1_hash);

        let second = MiniJinjaEngine::new();
        second.add_template("main_template", "// v2").unwrap();

        // 历史缺陷：不带旧摘要的二次生成撞在「旧摘要与磁盘现状不符」上，无法原地更新。
        let blocked = GenerationEngine::execute(&plan, &second, &ctx, &output);
        assert!(!blocked.success, "无 trusted_digest 不得覆盖已存在产物");
        assert!(
            blocked.errors.iter().any(|e| e.contains("旧摘要")),
            "应报出旧摘要缺失/不符: {:?}",
            blocked.errors
        );
        assert_eq!(
            fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
            b"// v1",
            "拒绝覆盖时不得改动磁盘"
        );

        // 携带上次登记的摘要 → 真实更新到 v2。
        let mut digests = BTreeMap::new();
        digests.insert("src/main.rs".to_string(), v1_hash.clone());
        let updated =
            GenerationEngine::execute_with_digests(&plan, &second, &ctx, &output, &digests);
        assert!(
            updated.success,
            "带可信旧摘要应更新成功: {:?}",
            updated.errors
        );
        assert_eq!(
            fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
            b"// v2"
        );
        assert_eq!(
            updated.written_files[0].content_hash,
            ContentDigest::of_bytes(b"// v2").to_hex()
        );

        // 外部编辑注入：磁盘字节与登记摘要不符 → 冲突且保留现场（不覆盖用户改动）。
        std::fs::write(dir.path().join("src/main.rs"), b"// user edited").unwrap();
        let stale = GenerationEngine::execute_with_digests(&plan, &first, &ctx, &output, &digests);
        assert!(
            !stale.success,
            "磁盘被外部编辑后必须报冲突: {:?}",
            stale.errors
        );
        assert_eq!(
            fs.read(Path::new("src/main.rs")).unwrap().unwrap(),
            b"// user edited",
            "冲突必须保留用户现场"
        );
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
