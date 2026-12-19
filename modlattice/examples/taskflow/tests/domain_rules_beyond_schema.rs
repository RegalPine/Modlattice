//! 「领域规则不能仅靠 JSON Schema 表达」——对这一目标本身的差分测试（MLT-IMPL-08 §3.3 第 7 条 + §5 末段）。
//!
//! ## 为什么单独一个文件
//!
//! §3.3 末条不是一条业务规则，而是一条**架构要求**：如果四类领域判定最终被发现
//! 可以塞进 JSON Schema 的 `enum` / `pattern` / `dependentRequired`，那么把规则
//! 写在 `src/domain/rules.rs` 就是多余的复杂度。因此本文件用**同一份载荷的两个结论**
//! 把这个断言钉成可核对的事实：
//!
//! ```text
//! 只读结构载体（jsonSchema 字段）的引擎  →  通过
//! 同一载荷交给领域规则层                 →  失败，且 issue 带 Rule ID + Version
//! ```
//!
//! 两个结论都必须来自**真实实现**：前者用 `modlattice_schema::JsonSchemaValidator`
//! 直接吃 `task.schema.json` 的 `jsonSchema`，后者用 `Assets::engine` 装配的四层引擎
//! （规则集由 `domain::rules::task_rules` 提供，事实快照来自真实仓库）。这里不复现
//! 任何判定逻辑，测试只负责把载荷递进去、再把两侧的结论对齐比较。
//!
//! ## 反空转设计
//!
//! 只证「规则能判出问题」是不够的——若结构载体本身形同虚设，任何载荷都能过结构层，
//! 差分就毫无信息量。因此本文件同时给出**反向对照**：形态违规（越界状态、缺必填）
//! 必须被结构层抓到，且 §3.3 的规则清单里不含任何 SYNTAX/STRUCTURAL 层的键
//! （见 [`layer_of_rule_is_never_structural`]）。一正一反两侧都成立，才说明分层是
//! 「按表达能力分」而不是「随手分」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use modlattice_capability::{ExecutionStatus, PolicyGate};
use modlattice_kernel::{
    ActorId, ActorType, CorrelationId, EntityId, ExecutionContext, ModelId, RevisionId, Timestamp,
    WorkspaceId,
};
use modlattice_schema::{
    JsonSchemaValidator, SchemaValidator, TypeKey, ValidationLayer, ValidationRequest,
    ValidationRuleSet, ValidationStatus,
};
use serde_json::{Value, json};
use taskflow::application::assets::Assets;
use taskflow::capabilities::TaskFlowRuntime;
use taskflow::domain::{
    PROJECT_MODEL_TYPE, ProjectFact, RULE_ARCHIVED_PROJECT_REJECTS_TASK, RULE_TASK_HAS_PROJECT,
    RULE_TASK_IDENTITY_STABLE, RULE_TASK_PROJECT_BINDING_CONSISTENT, RULE_TASK_PROJECT_KNOWN,
    RULE_TASK_STATUS_ENUM, RULE_TASK_TITLE_NON_EMPTY, RULE_VERSION, TASK_MODEL_TYPE, TaskId,
    TaskRuleContext, rule_inventory, task_rules,
};
use taskflow::support::{DataDir, invocation};

/// 占位事实（仅用于先把夹具结构填起来，基线项目创建完即被覆写）。
fn placeholder_fact() -> ProjectFact {
    ProjectFact {
        model_id: ModelId::new(EntityId::now_v7()),
        revision_id: RevisionId::new(EntityId::now_v7()),
        archived: false,
    }
}

/// 结构层与规则层共同的夹具。
///
/// 夹具只有一个入口：[`TaskFlowRuntime`]——因为它同时供得上真实仓库、已发布的
/// 两份契约与生产策略门。基线项目必须**经能力入口落库**，否则 `project_ref` 的
/// 资产不可达，差分就会把「引用层的资产维」误读成「规则层判错了」。
///
/// `DataDir` 必须由调用方持有到断言结束——它在 Drop 里递归删目录，提前释放会让
/// 仓库文件在断言过程中消失。
struct Harness {
    dir: DataDir,
    runtime: TaskFlowRuntime,
    workspace: WorkspaceId,
    actor: ActorId,
    correlation: CorrelationId,
    /// 真实落库的 ACTIVE 项目（仓库读回的业务身份 + 资产事实）。
    active: (String, ProjectFact),
    /// 合成事实：阶段 1 的十项能力里没有 `taskflow.project.update`，无法经入口
    /// 产出「已归档项目」，因此 §3.3-5 的项目事实只能在夹具里声明（已在报告登记）。
    archived: (String, ProjectFact),
    /// 完全未知的业务身份（§3.3-2 的被试）。
    stranger: String,
}

impl Harness {
    fn new() -> Self {
        let dir = DataDir::new("rules-beyond-schema");
        let actor = ActorId::new(EntityId::now_v7());
        let runtime = TaskFlowRuntime::build(dir.path(), actor, Arc::new(PolicyGate::new()))
            .expect("§7 的十项能力必然可装配");
        let workspace = WorkspaceId::new(EntityId::now_v7());
        let correlation = CorrelationId::new(EntityId::now_v7());
        let mut harness = Self {
            dir,
            runtime,
            workspace,
            actor,
            correlation,
            // 占位：紧接着用真实创建结果覆写。
            active: (String::new(), placeholder_fact()),
            archived: (
                EntityId::now_v7().to_text(),
                ProjectFact {
                    model_id: ModelId::new(EntityId::now_v7()),
                    revision_id: RevisionId::new(EntityId::now_v7()),
                    archived: true,
                },
            ),
            stranger: EntityId::now_v7().to_text(),
        };
        // 基线项目走真实能力入口（六段主链全跑一遍），再把仓库里的事实取回夹具。
        let created = harness
            .runtime
            .execute(
                &harness.user(),
                "taskflow.project.create",
                json!({"name": "规则差分夹具", "description": "为 §3.3 提供可解析的引用目标"}),
                Some("rules-baseline-project".to_string()),
            )
            .expect("入口不应报错");
        assert_eq!(
            created.status,
            ExecutionStatus::Succeeded,
            "基线项目必须经主链真实建成，否则差分是在拿空库做对比"
        );
        let output = created.output.expect("创建成功必带输出");
        let active = (
            output["project_id"]
                .as_str()
                .expect("输出含 project_id")
                .to_string(),
            ProjectFact {
                model_id: ModelId::parse(output["model_id"].as_str().expect("输出含 model_id"))
                    .expect("模型身份合法"),
                revision_id: RevisionId::parse(
                    output["revision_id"].as_str().expect("输出含 revision_id"),
                )
                .expect("修订身份合法"),
                archived: false,
            },
        );
        harness.active = active;
        harness
    }

    /// 普通用户视角的上下文（身份只能来自上下文，IMPL-07 §6.2）。
    fn user(&self) -> ExecutionContext {
        invocation(
            self.actor,
            ActorType::User,
            self.workspace,
            self.correlation,
            None,
        )
    }

    /// 仓库与契约（由 runtime 的应用层持有，不开第二个 SQLite 连接）。
    fn assets(&self) -> &Assets {
        self.runtime.services().assets()
    }

    /// 数据目录（差分的另一方必须是真实仓库，不是内存副本）。
    fn db_file(&self) -> std::path::PathBuf {
        self.dir.path().join("repo.db")
    }

    /// 结构层载体（`task.schema.json` 的 `jsonSchema` 字段，原样递给引擎）。
    fn carrier(&self) -> Value {
        self.assets()
            .loaded(TASK_MODEL_TYPE)
            .expect("task 契约必然已装载")
            .definition
            .json_schema
            .clone()
    }

    /// 只走结构载体时的判定：返回全部结构问题（空 = 载体放行）。
    fn structural(&self, payload: &Value) -> Vec<String> {
        JsonSchemaValidator::new()
            .collect(&self.carrier(), payload)
            .into_iter()
            .map(|failure| format!("{}: {}", failure.instance_path, failure.message))
            .collect()
    }

    /// 已知项目快照（规则集的事实来源）。
    ///
    /// ACTIVE 那一条来自真实仓库；§3.3-5 需要的归档项目因入口没有对应能力而合成。
    fn facts(&self, include_archived: bool) -> BTreeMap<String, ProjectFact> {
        let mut map = BTreeMap::new();
        map.insert(self.active.0.clone(), self.active.1);
        if include_archived {
            map.insert(self.archived.0.clone(), self.archived.1);
        }
        map
    }

    /// 一条形态完全合法的 Task 载荷（差分实验的基线）。
    fn payload(&self, project_id: &str, overrides: Value) -> Value {
        let fact = self
            .facts(true)
            .get(project_id)
            .copied()
            .unwrap_or(ProjectFact {
                model_id: ModelId::new(EntityId::now_v7()),
                revision_id: RevisionId::new(EntityId::now_v7()),
                archived: false,
            });
        let mut base = json!({
            "task_id": EntityId::now_v7().to_text(),
            "project_id": project_id,
            "project_ref": project_ref_of(&fact),
            "title": "收口 F7 端到端闭环",
            "status": "TODO",
            "priority": "HIGH",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z",
        });
        if let Value::Object(extra) = overrides {
            base.as_object_mut().unwrap().extend(extra);
        }
        base
    }

    /// 把载荷送进四层引擎，只取判定、不写 `validation_results`。
    ///
    /// 为什么不用 `Assets::validate`：那个入口会把结论**落库**，而 `validation_results`
    /// 对 `models` / `model_revisions` 有外键约束（F7 的锁点纪律）。本实验递进去的是
    /// 「假想载荷」（空白标题、悬空引用），它们从未作为一条真实修订存在过——把它们的
    /// 结论写成某条已存修订的验证结果，等于伪追证据。因此这里直接用引擎面
    /// （`Assets::engine` 与生产装配完全同一台引擎：同一个 `JsonSchemaValidator` + 同一
    /// 个 `ModelCatalogReferenceResolver`），而「结论可持久化」那一面由
    /// `golden_project.rs::gp_08` 在真实修订上举证。
    fn judged(
        &self,
        rules: ValidationRuleSet,
        payload: &Value,
    ) -> modlattice_schema::SchemaResult<modlattice_schema::ValidationResult> {
        let loaded = self
            .assets()
            .loaded(TASK_MODEL_TYPE)
            .expect("task 契约必然已装载");
        let request = ValidationRequest::new(
            ModelId::new(EntityId::now_v7()),
            RevisionId::new(EntityId::now_v7()),
            &loaded.definition,
            payload,
            Timestamp::now_utc(),
        )
        .with_root_type(TypeKey::new(TASK_MODEL_TYPE).expect("类型键合法"));
        self.assets()
            .engine(rules, self.workspace)
            .validate(&request)
    }

    /// 差分断言的主体：结构载体放行 + 指定层因指定规则判失败。
    ///
    /// 两侧都必须成立：载体不放行则差分说明不了任何事（该判定本可以只靠 Schema），
    /// 规则不判失败则 §3.3 该条就是多余的复杂度。
    fn assert_rule_catches(
        &self,
        label: &str,
        rule_id: &str,
        layer: ValidationLayer,
        rules: ValidationRuleSet,
        payload: Value,
    ) {
        let carrier_gaps = self.structural(&payload);
        assert!(
            carrier_gaps.is_empty(),
            "{label}：结构载体本应放行（否则差分说明不了任何事），实际报了 {carrier_gaps:?}"
        );

        let result = self
            .judged(rules, &payload)
            .expect("四层引擎应给出结论而不是报错");
        let judged = result
            .layer(layer)
            .unwrap_or_else(|| panic!("{label}：结论里缺 {} 层", layer.as_str()));
        assert_eq!(
            judged.status,
            ValidationStatus::Failed,
            "{label}：{} 层应判失败，实际 {}",
            layer.as_str(),
            judged.status.as_str()
        );
        assert!(
            judged.executed_checks > 0,
            "{label}：判失败的层必须真的执行过检查"
        );
        let hit = judged
            .issues
            .iter()
            .find(|issue| {
                issue
                    .rule_reference
                    .as_ref()
                    .is_some_and(|rule| rule.rule_id == rule_id)
            })
            .unwrap_or_else(|| {
                panic!(
                    "{label}：{} 层没有由规则 `{rule_id}` 判出的问题，实际 {:?}",
                    layer.as_str(),
                    judged
                        .issues
                        .iter()
                        .map(|issue| issue.rule_reference.as_ref().map_or_else(
                            || "<无规则锚点>".to_string(),
                            |rule| rule.rule_id.clone()
                        ))
                        .collect::<Vec<_>>()
                )
            });
        let rule = hit.rule_reference.as_ref().expect("上一条已确认存在");
        assert_eq!(
            rule.version, RULE_VERSION,
            "{label}：结论必须带上规则版本，否则无法追溯是哪一版判的"
        );
        assert_eq!(
            result.status,
            ValidationStatus::Failed,
            "{label}：单层失败必须把整体结论拉到 FAILED"
        );
    }
}

/// 钉定引用文本（与 `ProjectRef::to_text` 同形，这里不重复实现解析）。
fn project_ref_of(fact: &ProjectFact) -> String {
    taskflow::domain::ProjectRef::to_text(fact.model_id, fact.revision_id)
}

/// 新建场景的规则集。
fn creation(harness: &Harness, include_archived: bool) -> ValidationRuleSet {
    task_rules(TaskRuleContext::Creation {
        projects: harness.facts(include_archived),
    })
    .expect("规则集必然可构造")
}

// ──────────────── §3.3 逐条：结构载体放行、规则层判失败 ────────────────

/// §3.3 第 1 条：`project_id` 缺失是**结构层**能抓的（required），
/// 但「空白串形态合法却构不成归属」只有规则能抓。
///
/// 因此本用例给的是空白 `project_id`？不行——`pattern` 会先拦下。真正只有规则
/// 能判的是「形状合法但不是本项目」。这里取 §3.3-1 的实操面：载荷带合法的
/// UUID 形状但语义上未归属任何已知项目 —— 该结论由第 2 条给出，本条则用
/// 「结构层放行 + 规则层没有误报」证明规则不是载体的重复。
#[test]
fn ownership_rule_does_not_redundantly_flag_what_carrier_already_covers() {
    let harness = Harness::new();
    let active = harness.active.0.clone();
    let payload = harness.payload(&active, json!({}));
    let result = harness
        .judged(creation(&harness, true), &payload)
        .expect("合法载荷应给出结论");
    let ownership_issues = result
        .issues
        .iter()
        .filter(|issue| {
            issue
                .rule_reference
                .as_ref()
                .is_some_and(|rule| rule.rule_id == RULE_TASK_HAS_PROJECT)
        })
        .count();
    assert_eq!(
        ownership_issues, 0,
        "载体已保证 project_id 存在且形状合法，{} 不应重复报问题（重复报等于把规则层降级为载体的复读）",
        RULE_TASK_HAS_PROJECT
    );
    assert_eq!(
        result.status,
        ValidationStatus::Passed,
        "合法载荷的整体结论必须 PASSED，实际 {:?}",
        result
            .layer_results
            .iter()
            .map(|layer| format!("{}={}", layer.layer.as_str(), layer.status.as_str()))
            .collect::<Vec<_>>()
    );
}

/// §3.3 第 2 条：Project 不存在时不得建 Task —— 引用目标存不存在，载体无从得知。
#[test]
fn unknown_project_is_invisible_to_the_carrier_but_fails_the_reference_layer() {
    let harness = Harness::new();
    let stranger = harness.stranger.clone();
    let payload = harness.payload(&stranger, json!({}));
    harness.assert_rule_catches(
        "§3.3-2 项目未知",
        RULE_TASK_PROJECT_KNOWN,
        ValidationLayer::Reference,
        creation(&harness, true),
        payload,
    );
}

/// §3.3 第 4 条：`minLength: 1` 放行全空白标题。
#[test]
fn blank_title_passes_min_length_but_fails_the_semantic_rule() {
    let harness = Harness::new();
    let active = harness.active.0.clone();
    let payload = harness.payload(&active, json!({"title": "   "}));
    // 载体确实看到了这个字段并判定它「长度足够」——这才是 minLength 挡不住空白的证据。
    let title = harness
        .carrier()
        .get("properties")
        .and_then(|p| p.get("title"))
        .cloned()
        .expect("载体声明了 title");
    assert_eq!(
        title.get("minLength").and_then(Value::as_u64),
        Some(1),
        "§3.3-4 的差分前提是载体只约束 minLength"
    );
    harness.assert_rule_catches(
        "§3.3-4 空白标题",
        RULE_TASK_TITLE_NON_EMPTY,
        ValidationLayer::Semantic,
        creation(&harness, true),
        payload,
    );
}

/// §3.3 第 5 条：已归档 Project 不接纳新 Task —— 需要**被引用对象**的当前状态。
#[test]
fn archived_project_passes_the_carrier_but_fails_the_semantic_rule() {
    let harness = Harness::new();
    let archived = harness.archived.0.clone();
    let payload = harness.payload(&archived, json!({}));
    harness.assert_rule_catches(
        "§3.3-5 归档项目拒新",
        RULE_ARCHIVED_PROJECT_REJECTS_TASK,
        ValidationLayer::Semantic,
        creation(&harness, true),
        payload,
    );
}

/// §3.3 第 6 条：更新必须保留稳定身份 —— 需要**前一分修订**才能判定。
#[test]
fn identity_drift_passes_the_carrier_but_fails_the_semantic_rule() {
    let harness = Harness::new();
    let active = harness.active.0.clone();
    let prior = TaskId::assign();
    let payload = harness.payload(&active, json!({ "task_id": prior.to_text() }));
    let rules = task_rules(TaskRuleContext::Update {
        projects: harness.facts(false),
        prior_task_id: prior,
    })
    .expect("更新场景规则集必然可构造");
    // 载荷里的 task_id 是 prior，规则要比对的是「换掉了」——因此改写 task_id 才触发。
    let mut drifted = payload;
    drifted["task_id"] = json!(EntityId::now_v7().to_text());
    harness.assert_rule_catches(
        "§3.3-6 身份漂移",
        RULE_TASK_IDENTITY_STABLE,
        ValidationLayer::Semantic,
        rules,
        drifted,
    );
}

/// §4.2 派生：`project_id` 与 `project_ref` 必须同属一个项目 —— 跨字段一致性。
#[test]
fn split_project_binding_passes_the_carrier_but_fails_the_semantic_rule() {
    let harness = Harness::new();
    // 业务归属写 active 项目，资产引用却钉到另一个模型的修订：两个字段各自都合法。
    let active = harness.active.0.clone();
    let payload = harness.payload(
        &active,
        json!({
            "project_ref": format!("model://{}?revision={}",
                EntityId::now_v7().to_text(),
                EntityId::now_v7().to_text())
        }),
    );
    harness.assert_rule_catches(
        "§4.2 归属与引用不一致",
        RULE_TASK_PROJECT_BINDING_CONSISTENT,
        ValidationLayer::Semantic,
        creation(&harness, true),
        payload,
    );
}

// ──────────────── 反向对照：载体不是摆设，规则不越界抢载体的活 ────────────────

/// 反向对照 1：形态违规必须被结构层抓到（否则上面的差分是空转）。
#[test]
fn carrier_rejects_malformed_shape_so_the_layers_are_not_toothless() {
    let harness = Harness::new();
    let active = harness.active.0.clone();
    let bad_status = harness.payload(
        &active,
        json!({"status": "DOING", "priority": "URGENT", "title": ""}),
    );
    let gaps = harness.structural(&bad_status);
    assert!(
        gaps.len() >= 3,
        "越界状态 / 越界优先级 / 空标题三处形态问题都应被结构载体抓到，实际只有 {gaps:?}"
    );
    // 缺必填同样要被抓到（载体确实约束了 §3.2 的七个必填字段）。
    let mut missing = harness.payload(&active, json!({}));
    missing.as_object_mut().unwrap().remove("project_ref");
    assert!(
        !harness.structural(&missing).is_empty(),
        "缺 project_ref 必须被结构载体抓到"
    );
}

/// 反向对照 2：§3.3 的规则清单里不得出现结构维的键（分层是按表达能力分的）。
#[test]
fn layer_of_rule_is_never_structural() {
    let inventory = rule_inventory();
    assert_eq!(inventory.len(), 7, "§3.3 七条 + §4.2 派生一条的对账表");
    for (rule_id, clause, layer) in &inventory {
        assert!(
            matches!(*layer, "SEMANTIC" | "REFERENCE"),
            "规则 `{rule_id}`（{clause}）落在了 {layer} 层：结构性判定应由 JSON Schema 载体承担"
        );
        assert!(
            clause.starts_with("§"),
            "条款号必须可与需求对账，实际 {clause}"
        );
        assert!(
            rule_id.starts_with("taskflow."),
            "规则键受 IMPL-05 §9.3 点分小写约束，实际 {rule_id}"
        );
    }
    // 状态词表规则存在，是为了让「越界状态」在**载体被绕过**时仍有一道判定
    // （通用 `model.create` 的 raw payload 通道），而不是替代载体的 enum。
    assert!(
        inventory
            .iter()
            .any(|(rule_id, _, _)| rule_id == &RULE_TASK_STATUS_ENUM),
        "§3.3-3 必须有对应的规则键"
    );
    assert!(
        inventory
            .iter()
            .any(|(rule_id, _, _)| rule_id == &RULE_TASK_HAS_PROJECT),
        "§3.3-1 必须有对应的规则键"
    );
}

/// 反向对照 3：七条规则全部声明 Severity=ERROR + Version>0（结论可追溯的前提）。
#[test]
fn every_rule_declares_error_severity_and_a_version() {
    let harness = Harness::new();
    let rules = task_rules(TaskRuleContext::Update {
        projects: harness.facts(true),
        prior_task_id: TaskId::assign(),
    })
    .expect("更新场景规则集必然可构造");
    let mut seen = 0_usize;
    for layer in [ValidationLayer::Semantic, ValidationLayer::Reference] {
        for implementation in rules.for_layer(layer) {
            let definition = implementation.definition();
            assert_eq!(definition.severity, modlattice_schema::Severity::Error);
            assert_eq!(definition.version(), RULE_VERSION);
            assert!(!definition.description.is_empty(), "规则须自带描述");
            seen += 1;
        }
    }
    assert_eq!(seen, 7, "更新场景应登记全部 7 条规则");
}

/// 载体自身的服务面：Project 契约也在库中可查（§9 表清单），差分的另一方不是幽灵。
#[test]
fn both_contract_carriers_are_loaded_and_addressable() {
    let harness = Harness::new();
    assert!(
        harness.db_file().exists(),
        "夹具必须落在真实 SQLite 文件上，实际 {}",
        harness.db_file().display()
    );
    for model_type in [PROJECT_MODEL_TYPE, TASK_MODEL_TYPE] {
        let loaded = harness
            .assets()
            .loaded(model_type)
            .expect("两份契约都应可装载");
        let reference = harness
            .assets()
            .reference_of(model_type)
            .expect("契约应给出钉定引用");
        let resolved = harness
            .assets()
            .resolve_schema(&reference)
            .expect("主链第二段应从 schemas 表解析回来");
        assert_eq!(resolved.model_type, loaded.definition.model_type);
        assert!(
            resolved.json_schema.get("required").is_some(),
            "{model_type} 的载体必须声明必填面"
        );
    }
}
