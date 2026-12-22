//! Phase 4: 工程生成（BASE-04 §9.4）。
//!
//! B06 第 10 条：走**正式 generation 应用入口**——`GenerationPlanner` 造计划 →
//! `GenerationEngine::execute` 经 `RootedFs`（cap-std 根约束）+ `ArtifactWriter`
//! （授权 / 写前复检 / create_new + rename）真实落盘。**不再**直接
//! `MiniJinjaEngine::render` + `std::fs::write` 旁路写文件。

use std::collections::BTreeMap;
use std::path::Path;

use modlattice_generation::{
    GenerationEngine, GenerationJournal, GenerationOutput, GenerationPlanner, GenerationRequest,
    InputSelector, JournalEntry as GenerationJournalEntry, JournalResult, MappingRule,
    MiniJinjaEngine, OverwritePolicy, PrototypeMapping, RootedFs, TargetType, TemplateEngine,
    WriteGrant,
};
use modlattice_kernel::{ContentDigest, EntityId, ProjectId, Timestamp};
use modlattice_repository::{GenerationRecord, GenerationRepository};
use serde::{Deserialize, Serialize};

/// GP-E13 主记录相对数据目录的落点（平台 `GenerationJournal` 的追加式 JSONL）。
///
/// 它是「上一轮生成摘要」的**唯一权威来源**：再生成只能从这里取旧摘要，既不取当前
/// 磁盘字节（会让外部编辑识别变成空转），也不取驱动侧临时文件（§十一 A5 退役口径）。
pub const JOURNAL_REL: &str = ".modlattice/generation-journal.jsonl";

/// 平台持久化索引句柄（B06 §10 分工：JSONL 是主记录，`generation_records` 仅是可回读索引）。
///
/// `project_id` 受 FK 约束，必须是库里真实存在的 Project——索引不能指向虚构归属。
pub struct GenerationIndex<'a> {
    /// `generation_records` 端口（宿主注入的 SQLite 实现）。
    pub repository: &'a dyn GenerationRepository,
    /// 索引归属的真实 Project 身份。
    pub project_id: ProjectId,
}

/// 模型化渲染输入（主计划 §五 B12 C7）：把标签增量**之后**模型里新增的实体带进渲染链。
///
/// 只承载模型事实，不承载模板清单：新增产物走运行时额外规则注入，`TEMPLATES` 与其
/// 派生的 `mapping.yaml`／`project_structure.yaml` 双向漂移门禁保持原样（新增一条模板
/// 就会被判漂移，那才是本末倒置）。
pub struct ModelRenderInput<'a> {
    /// 增量后新增的模型实体名（如 `["Tag"]`）。
    ///
    /// 由调用方从平台库回读得到，不得手填：写死实体名就等于把「渲染链模型化」
    /// 退化成「模板里多了一句字样」，正是 §十一 A4 裁定的装饰性证据。
    pub entities: &'a [String],
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase4Result {
    pub generation_plan: serde_json::Value,
    pub execution_record: serde_json::Value,
    pub generated_files: serde_json::Value,
    /// Journal 主记录事实：落点、本轮登记数、文件字节摘要、DB 索引状态与回读条数。
    pub journal: serde_json::Value,
    pub output_dir: String,
}

/// 模板清单：`(模板 ID, 模板源文件, 目标相对路径)`。
///
/// 模板 ID 与 `prototype/mapping.yaml` 的 `templateRefs` 严格一致，偏差由
/// `phase3_prototype.rs` 的漂移测试当场报红。
const TEMPLATES: &[(&str, &str, &str)] = &[
    (
        "cargo_toml",
        include_str!("../../prototype/templates/Cargo.toml.j2"),
        "Cargo.toml",
    ),
    (
        "main_rs",
        include_str!("../../prototype/templates/src/main.rs.j2"),
        "src/main.rs",
    ),
    (
        "domain_mod",
        include_str!("../../prototype/templates/src/domain/mod.rs.j2"),
        "src/domain/mod.rs",
    ),
    (
        "domain_project",
        include_str!("../../prototype/templates/src/domain/project.rs.j2"),
        "src/domain/project.rs",
    ),
    (
        "domain_task",
        include_str!("../../prototype/templates/src/domain/task.rs.j2"),
        "src/domain/task.rs",
    ),
    (
        "db_rs",
        include_str!("../../prototype/templates/src/db.rs.j2"),
        "src/db.rs",
    ),
    (
        "schema_sql",
        include_str!("../../prototype/templates/src/db/schema.sql.j2"),
        "src/db/schema.sql",
    ),
    (
        "readme_md",
        include_str!("../../prototype/templates/README.md.j2"),
        "README.md",
    ),
    (
        "package_json",
        include_str!("../../prototype/templates/package.json.j2"),
        "frontend/package.json",
    ),
    (
        "functional_test",
        include_str!("../../prototype/templates/tests/functional_test.rs.j2"),
        "tests/functional.rs",
    ),
    // 后端 lib 目标：集成测试需要 pub 路由与 handler（B11 §3）。
    (
        "lib_rs",
        include_str!("../../prototype/templates/src/lib.rs.j2"),
        "src/lib.rs",
    ),
    // 前端配置（B11 §3）：落在 frontend/ 下，与 package.json 同级。
    (
        "index_html",
        include_str!("../../prototype/templates/index.html.j2"),
        "frontend/index.html",
    ),
    (
        "tsconfig_json",
        include_str!("../../prototype/templates/tsconfig.json.j2"),
        "frontend/tsconfig.json",
    ),
    (
        "vite_config",
        include_str!("../../prototype/templates/vite.config.ts.j2"),
        "frontend/vite.config.ts",
    ),
    (
        "vitest_config",
        include_str!("../../prototype/templates/vitest.config.ts.j2"),
        "frontend/vitest.config.ts",
    ),
    (
        "playwright_config",
        include_str!("../../prototype/templates/playwright.config.ts.j2"),
        "frontend/playwright.config.ts",
    ),
    // 前端源码。
    (
        "frontend_main",
        include_str!("../../prototype/templates/frontend/main.tsx.j2"),
        "frontend/src/main.tsx",
    ),
    (
        "frontend_app",
        include_str!("../../prototype/templates/frontend/App.tsx.j2"),
        "frontend/src/App.tsx",
    ),
    (
        "frontend_api",
        include_str!("../../prototype/templates/frontend/api.ts.j2"),
        "frontend/src/api.ts",
    ),
    (
        "frontend_project_list",
        include_str!("../../prototype/templates/frontend/ProjectList.tsx.j2"),
        "frontend/src/ProjectList.tsx",
    ),
    (
        "frontend_task_list",
        include_str!("../../prototype/templates/frontend/TaskList.tsx.j2"),
        "frontend/src/TaskList.tsx",
    ),
    (
        "frontend_task_form",
        include_str!("../../prototype/templates/frontend/TaskForm.tsx.j2"),
        "frontend/src/TaskForm.tsx",
    ),
    (
        "frontend_styles",
        include_str!("../../prototype/templates/frontend/styles.css.j2"),
        "frontend/src/styles.css",
    ),
    // 前端测试：Vitest 组件/客户端测试 + Playwright 浏览器端到端。
    (
        "frontend_api_test",
        include_str!("../../prototype/templates/tests/api.test.ts.j2"),
        "frontend/tests/api.test.ts",
    ),
    (
        "frontend_unit_test",
        include_str!("../../prototype/templates/tests/task_form.test.tsx.j2"),
        "frontend/tests/task_form.test.tsx",
    ),
    (
        "frontend_e2e_spec",
        include_str!("../../prototype/templates/tests/taskflow.spec.ts.j2"),
        "frontend/tests/taskflow.spec.ts",
    ),
];

/// 模型化渲染模板（主计划 §五 B12 C7）。
///
/// 实体清单**只能**来自渲染上下文 `model_entities`：模板本体不出现任何实体字样，
/// 否则「渲染链模型化」就退化成「模板里写死一句 Tag」——那正是 §十一 A4 裁定的装饰性证据。
/// 产物落 `tests/`：cargo 自动发现集成测试，无需改 `src/domain/mod.rs` 的模块声明，
/// 因此既有 26 个产物逐字不变。
const MODEL_TAG_INCREMENTAL_TEMPLATE: &str = r#"//! 标签增量模型驱动产物（主计划 §五 B12 C7）。
//!
//! 下方实体清单在渲染期来自平台库回读的模型实体，模板本身不含任何实体字样。
//! 本文件会被 `cargo test` 自动发现执行：模型化重渲染若产出坏代码，构建与测试当场报红。

#![allow(clippy::unwrap_used, clippy::expect_used)]

/// 本轮增量新增的模型实体（渲染期注入）。
const MODEL_ENTITIES: &[&str] = &[
{%- for entity in model_entities %}
    "{{ entity }}",
{%- endfor %}
];

/// 新增实体必须真的进入渲染产物：空清单说明模型事实没接上渲染链。
#[test]
fn tag_increment_entities_are_rendered_into_the_project() {
    assert!(
        !MODEL_ENTITIES.is_empty(),
        "模型化渲染必须带出至少一个新增实体"
    );
    for entity in MODEL_ENTITIES {
        assert!(!entity.is_empty(), "模型实体名不得为空");
    }
}

/// 重渲染不得挤掉既有领域资产：增量前的源码文件必须仍在。
#[test]
fn tag_increment_render_preserves_prior_domain_sources() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for prior in ["src/domain/project.rs", "src/domain/task.rs", "src/db.rs"] {
        assert!(
            root.join(prior).is_file(),
            "模型化重渲染后既有领域源码缺失：{prior}"
        );
    }
}
"#;

/// 模板清单（ID, 模板源, 目标路径）：供资产漂移测试比对 `mapping.yaml` 与
/// `project_structure.yaml`，避免声明文件与真实渲染器双轨漂移。
pub fn template_inventory() -> &'static [(&'static str, &'static str, &'static str)] {
    TEMPLATES
}

pub fn execute(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    execute_indexed(data_dir, project_id, execution_id, None)
}

/// 带平台 DB 索引的生成入口：`Some` 时把本轮事实登记进 `generation_records`，
/// 其 `journal_ref` 指回同一份 JSONL 主记录（索引与主记录同源，不各写一套）。
pub fn execute_indexed(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    index: Option<&GenerationIndex<'_>>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    generate(
        data_dir,
        project_id,
        execution_id,
        &BTreeMap::new(),
        index,
        None,
    )
}

/// 模型化首轮渲染：把增量后新增的模型实体一起带进产物（计划 §五 B12 C7）。
pub fn execute_indexed_with_model(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    index: Option<&GenerationIndex<'_>>,
    model: &ModelRenderInput<'_>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    generate(
        data_dir,
        project_id,
        execution_id,
        &BTreeMap::new(),
        index,
        Some(model),
    )
}

/// 原地再生成（增量演进入口）：旧摘要**只**取自平台 Journal 主记录。
///
/// 摘要来源换成 Journal 是为了让「上一轮生成事实」由平台持久化承载，而不是驱动侧
/// 一个可随手删改的临时文件。Journal 缺失或没有可信任行时直接失败：回落去读磁盘
/// 字节等于让 `ArtifactWriter` 的外部编辑检测变成空转。
///
/// # Errors
///
/// Journal 缺失／坏行、渲染或写盘失败（含目标被外部编辑）时返回错误，已写入的产物不回滚。
pub fn regenerate_from_journal(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    index: Option<&GenerationIndex<'_>>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let trusted = journal_digests(data_dir)?;
    if trusted.is_empty() {
        return Err(format!(
            "平台 Journal 没有可信任的上一轮摘要（{JOURNAL_REL} 缺失或只含未提交行），\
             拒绝以磁盘字节冒充旧摘要"
        )
        .into());
    }
    generate(data_dir, project_id, execution_id, &trusted, index, None)
}

/// 原地再生成 **且携带模型新增实体**（计划 §五 B12 C7 的「重渲染」入口）。
///
/// 旧摘要仍只取平台 Journal 主记录（与 [`regenerate_from_journal`] 同口径）：
/// 模型化重渲染不得变成「拿磁盘字节冒充旧摘要」的后门。
///
/// # Errors
///
/// Journal 缺失／无可信行、渲染或写盘失败时返回错误。
pub fn regenerate_from_journal_with_model(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    index: Option<&GenerationIndex<'_>>,
    model: &ModelRenderInput<'_>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let trusted = journal_digests(data_dir)?;
    if trusted.is_empty() {
        return Err(format!(
            "平台 Journal 没有可信任的上一轮摘要（{JOURNAL_REL} 缺失或只含未提交行），\
             拒绝以磁盘字节冒充旧摘要"
        )
        .into());
    }
    generate(
        data_dir,
        project_id,
        execution_id,
        &trusted,
        index,
        Some(model),
    )
}

/// 从 Journal 主记录回读 `路径 → 上次生成摘要`（追加式序列，同一路径取最后一条）。
///
/// 只信任真实提交的结果（`Created`／`Updated`）：`Skipped` 表示写盘被短路、该行不代表
/// 新事实，`Failed` 表示未提交，两者都不得充当旧摘要。坏行一律 fail-closed——半读半跳
/// 会让被污染的行悄悄决定覆盖授权。
pub fn journal_digests(
    data_dir: &Path,
) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    Ok(trusted_digests_of(&journal_entries(data_dir)?))
}

/// 从已读回的条目抽出可信摘要（与 [`journal_digests`] 同一口径，避免两处过滤漂移）。
fn trusted_digests_of(entries: &[GenerationJournalEntry]) -> BTreeMap<String, String> {
    entries
        .iter()
        .filter(|entry| {
            matches!(
                entry.result,
                JournalResult::Created | JournalResult::Updated
            )
        })
        .map(|entry| (entry.path.clone(), entry.content_hash.clone()))
        .collect()
}

/// 逐行读回 Journal 主记录（含 `Skipped`／`Failed`），供证据核对与摘要抽取共用。
fn journal_entries(
    data_dir: &Path,
) -> Result<Vec<GenerationJournalEntry>, Box<dyn std::error::Error>> {
    let fs = RootedFs::open(data_dir)?;
    let raw = fs
        .read(Path::new(JOURNAL_REL))
        .map_err(|error| format!("平台 Journal 读取失败：{error}"))?
        .ok_or_else(|| {
            format!(
                "平台 Journal 不存在：{}",
                data_dir.join(JOURNAL_REL).display()
            )
        })?;
    let text =
        String::from_utf8(raw).map_err(|error| format!("平台 Journal 不是合法 UTF-8：{error}"))?;
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let entry: GenerationJournalEntry = serde_json::from_str(line).map_err(|error| {
            format!(
                "平台 Journal 第 {} 行不可解析（完整性受损，拒绝半读）：{error}",
                index + 1
            )
        })?;
        entries.push(entry);
    }
    Ok(entries)
}

/// 为 `generation_records` 索引确保一条真实 Project 行（按名称幂等）。
///
/// `generation_records.project_id` 受 FK 约束，而示例侧的项目标识是一个展示用字符串：
/// 与其把索引做成指向不存在 Project 的悬空行，不如先落一行真 Project 再登记。
/// 同名复用既有行，避免每轮取证长出一个孤儿项目。
pub fn ensure_index_project(
    projects: &dyn modlattice_repository::ProjectRepository,
    name: &str,
) -> Result<ProjectId, Box<dyn std::error::Error>> {
    if let Some(existing) = projects
        .list_all()?
        .into_iter()
        .find(|record| record.name == name)
    {
        return Ok(existing.project_id);
    }
    let now = Timestamp::now_utc();
    let inserted = projects.insert(&modlattice_repository::ProjectRecord {
        project_id: ProjectId::generate(),
        name: name.to_string(),
        description: "GP-E13 generation_records 索引归属（示例侧）".into(),
        lifecycle_status: modlattice_repository::ProjectLifecycleStatusRecord::Active,
        primary_model_id: None,
        active_baseline_id: None,
        workspace_id: None,
        created_at: now,
        updated_at: now,
    })?;
    Ok(inserted.project_id)
}

fn generate(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
    trusted_digests: &BTreeMap<String, String>,
    index: Option<&GenerationIndex<'_>>,
    model: Option<&ModelRenderInput<'_>>,
) -> Result<Phase4Result, Box<dyn std::error::Error>> {
    let output_dir = data_dir.join("generated-taskflow");
    // 根目录本身是 IO 前置，不属于被生成产物：先建根，再由 RootedFs 约束内部写入。
    std::fs::create_dir_all(&output_dir)?;
    let fs = RootedFs::open(&output_dir)?;

    // 模板上下文（确定性来源：除 timestamp 外全固定；timestamp 不进任何字节比较的产物）。
    let mut context = BTreeMap::new();
    let project_name = "taskflow-generated";
    context.insert("project_name".to_string(), serde_json::json!(project_name));
    // Rust crate 名不能含连字符：模板据此渲染 [lib] name / 集成测试 use 路径与
    // `cargo run --bin`，缺失会静默渲染成空串并产出损坏工程，故必须显式提供。
    context.insert(
        "crate_name".to_string(),
        serde_json::json!(project_name.replace('-', "_")),
    );
    context.insert(
        "prototype_id".to_string(),
        serde_json::json!("taskflow-react-rust-sqlite"),
    );
    context.insert("prototype_version".to_string(), serde_json::json!("1.0.0"));
    context.insert("project_id".to_string(), serde_json::json!(project_id));
    // 模型实体永远入上下文（默认路径为空清单）：缺键时渲染器会静默渲染成空串，
    // 把「模型没接上」伪装成「模型没有新增」，因此这里不留 undefined。
    let model_entities: &[String] = model.map(|input| input.entities).unwrap_or(&[]);
    context.insert(
        "model_entities".to_string(),
        serde_json::json!(model_entities),
    );

    // 注册模板引擎；仅收录能成功注册的模板，规则与之严格对应（缺模板即不进计划）。
    let engine = MiniJinjaEngine::new();
    let mut rules = Vec::new();
    let mut template_refs = BTreeMap::new();
    let mut rejected: Vec<String> = Vec::new();
    for (name, source, target) in TEMPLATES {
        if let Err(err) = engine.add_template(name, source) {
            // fail-closed：语法错误的模板不得被静默跳过（否则产物静默缺文件）。
            rejected.push(format!("{name}: {err}"));
            continue;
        }
        template_refs.insert((*name).to_string(), (*name).to_string());
        rules.push(MappingRule {
            rule_id: (*name).to_string(),
            name: (*name).to_string(),
            input: InputSelector::ModelLayer {
                layer: "implementation".into(),
            },
            target_type: TargetType::SourceFile,
            target_pattern: (*target).to_string(),
            transformation: None,
            template_ref: Some((*name).to_string()),
            priority: 100,
            optional: false,
            condition: None,
        });
    }

    if !rejected.is_empty() {
        return Err(format!("模板注册失败（fail-closed，不静默缺文件）：{rejected:?}").into());
    }

    // 模型化追加规则（计划 §五 B12 C7）：仅在携带新增实体时注入一条额外规则。
    // 刻意不改 `TEMPLATES`：`template_inventory()` 与 `mapping.yaml`/`project_structure.yaml`
    // 的集合相等断言是资产漂移门禁，动它们等于把渲染链的权威清单交给声明文件。
    if model.is_some_and(|input| !input.entities.is_empty()) {
        let name = "model_tag_incremental.rs.j2";
        engine
            .add_template(name, MODEL_TAG_INCREMENTAL_TEMPLATE)
            .map_err(|error| format!("模型化模板注册失败（fail-closed）：{error}"))?;
        template_refs.insert((*name).to_string(), (*name).to_string());
        rules.push(MappingRule {
            rule_id: (*name).to_string(),
            name: (*name).to_string(),
            input: InputSelector::ModelLayer {
                layer: "implementation".into(),
            },
            target_type: TargetType::SourceFile,
            target_pattern: "tests/tag_incremental.rs".to_string(),
            transformation: None,
            template_ref: Some((*name).to_string()),
            priority: 110,
            optional: false,
            condition: None,
        });
    }

    let mapping = PrototypeMapping {
        mapping_id: "taskflow-mapping-v1".into(),
        prototype_id: "taskflow-react-rust-sqlite".into(),
        version: "1.0".into(),
        rules,
        template_refs,
    };

    let request = GenerationRequest {
        request_id: format!("gen-{}", EntityId::now_v7()),
        project_id: project_id.into(),
        prototype_id: "taskflow-react-rust-sqlite".into(),
        prototype_version: "1.0.0".into(),
        model_baseline_ref: "taskflow-baseline".into(),
        mapping_ref: "taskflow-mapping-v1".into(),
        output_root: output_dir.to_string_lossy().to_string(),
        dry_run: false,
        overwrite_policy: "SAFE_UPDATE".into(),
        parameters: BTreeMap::new(),
    };

    let plan = GenerationPlanner::create_plan(&request, &mapping)?;
    let grant = WriteGrant::generated(None);
    let output = GenerationOutput {
        fs: &fs,
        policy: OverwritePolicy::SafeUpdate,
        grant: &grant,
        dry_run: false,
    };
    // 首轮（无历史摘要）等价于正式入口本身；再生成时按产物携带旧摘要过授权。
    let result = if trusted_digests.is_empty() {
        GenerationEngine::execute(&plan, &engine, &context, &output)
    } else {
        GenerationEngine::execute_with_digests(&plan, &engine, &context, &output, trusted_digests)
    };

    let generated: Vec<serde_json::Value> = result
        .written_files
        .iter()
        .map(|wf| {
            serde_json::json!({
                "path": wf.path,
                "size_bytes": wf.size,
                "content_hash": wf.content_hash,
            })
        })
        .collect();

    // 失败轮次绝不登记 Journal：未提交的事实一旦进入主记录，下一轮就会拿它当旧摘要放行覆盖。
    if !result.success {
        return Err(format!("正式生成入口报告失败：{:?}", result.errors).into());
    }

    // GP-E13 主记录（§十一 A5）：本轮真实落盘摘要交给平台 `GenerationJournal`。
    let mut journal = GenerationJournal::new();
    for written in &result.written_files {
        journal.record(GenerationJournalEntry {
            operation_id: request.request_id.clone(),
            path: written.path.clone(),
            content_hash: written.content_hash.clone(),
            // 带旧摘要的目标是「更新」，其余是本轮新建：口径与 WriteGrant 一致。
            result: if trusted_digests.contains_key(&written.path) {
                JournalResult::Updated
            } else {
                JournalResult::Created
            },
        });
    }
    // `skipped_files` 不登记：内容未变时写盘被短路，其摘要由更早的一行继续有效，
    // 追写重复行只会让主记录长出没有事实增量的条目。
    let journal_root = RootedFs::open(data_dir)?;
    let recorded = journal
        .flush_to(&journal_root, Path::new(JOURNAL_REL))
        .map_err(|error| format!("Generation Journal 落盘失败：{}", error.message))?;
    if !journal.all_flushed() {
        return Err("Generation Journal 未全部落盘，不得宣称 GP-E13 已持久化".into());
    }
    // 回读自检：主记录必须真能从平台侧读回并给出摘要，而不是写完就宣称成功。
    let journal_bytes = journal_root
        .read(Path::new(JOURNAL_REL))
        .map_err(|error| format!("Generation Journal 回读失败：{error}"))?
        .ok_or("Generation Journal 回读为空")?;
    let entries = journal_entries(data_dir)?;
    let readback = trusted_digests_of(&entries);
    if readback.is_empty() {
        return Err(format!("Generation Journal 回读不到任何可信摘要：{JOURNAL_REL}").into());
    }

    // DB 侧仅是指向同一主记录的索引（B06 §10）：没拿到宿主端口时如实记 false，
    // 绝不把「本地有 JSONL」冒充成「平台已登记」。
    let mut indexed = false;
    if let Some(handle) = index {
        handle
            .repository
            .save_record(&GenerationRecord {
                request_id: request.request_id.clone(),
                project_id: handle.project_id,
                plan_hash: plan.plan_hash.clone(),
                success: result.success,
                written_paths: result
                    .written_files
                    .iter()
                    .map(|written| written.path.clone())
                    .collect(),
                skipped_paths: result.skipped_files.clone(),
                errors: result.errors.clone(),
                journal_ref: Some(JOURNAL_REL.to_string()),
                recorded_at: Timestamp::now_utc(),
            })
            .map_err(|error| format!("generation_records DB 索引写入失败：{error}"))?;
        indexed = true;
    }

    // Generation Plan (GP-E11)
    let generation_plan = serde_json::json!({
        "plan_id": plan.plan_hash,
        "project_id": project_id,
        "prototype_id": "taskflow-react-rust-sqlite",
        "mapping_id": "taskflow-mapping-v1",
        "strategy": "FULL_PROJECT",
        "rules_count": mapping.rules.len(),
        "templates_count": mapping.rules.len(),
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Execution Record (GP-E12)
    let execution_record = serde_json::json!({
        "execution_id": execution_id,
        "plan_id": plan.plan_hash,
        "status": if result.success { "SUCCEEDED" } else { "FAILED" },
        "files_generated": result.written_files.len(),
        "errors": result.errors,
        "output_dir": output_dir.to_string_lossy(),
        "deterministic": result.success,
        "journal_ref": JOURNAL_REL,
        "timestamp": Timestamp::now_utc().to_string(),
    });

    // Generated Files (GP-E13)
    let generated_files = serde_json::json!({
        "output_dir": output_dir.to_string_lossy(),
        "files": generated,
        "total_files": generated.len(),
    });

    // Journal 主记录事实：落点、本轮登记数、字节摘要、回读条数与 DB 索引状态。
    let journal_evidence = serde_json::json!({
        "ref": JOURNAL_REL,
        "request_id": request.request_id,
        "entries_recorded": recorded,
        "entries_total": entries.len(),
        "journal_bytes": journal_bytes.len(),
        "journal_digest": ContentDigest::of_bytes(&journal_bytes).to_hex(),
        "readback_paths": readback.len(),
        "db_indexed": indexed,
    });

    Ok(Phase4Result {
        generation_plan,
        execution_record,
        generated_files,
        journal: journal_evidence,
        output_dir: output_dir.to_string_lossy().to_string(),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_repository::{ProjectLifecycleStatusRecord, ProjectRecord};

    #[test]
    fn phase4_generates_files_via_official_entry() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert!(result.generated_files["total_files"].as_u64().unwrap_or(0) > 0);
    }

    #[test]
    fn phase4_output_dir_exists() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        assert!(Path::new(&result.output_dir).exists());
    }

    #[test]
    fn phase4_writes_real_files_through_writer() {
        // 正式入口必须真实落盘（磁盘断言），而不是仅登记。
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let cargo = Path::new(&result.output_dir).join("Cargo.toml");
        assert!(cargo.exists(), "生成产物必须经 ArtifactWriter 真实写到磁盘");
        let bytes = std::fs::read(&cargo).unwrap();
        assert!(!bytes.is_empty());
        // content_hash 与磁盘字节同源（ContentDigest::of_bytes 口径）。
        let entry = result.generated_files["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["path"] == "Cargo.toml")
            .unwrap();
        assert_eq!(
            entry["content_hash"].as_str().unwrap(),
            modlattice_kernel::ContentDigest::of_bytes(&bytes).to_hex()
        );
    }

    #[test]
    fn phase4_generation_is_deterministic() {
        let dir1 = tempfile::tempdir().unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let r1 = execute(dir1.path(), "p1", "e1").unwrap();
        let r2 = execute(dir2.path(), "p1", "e1").unwrap();

        // 同一上下文生成的文件内容应一致
        let file1 = std::fs::read_to_string(Path::new(&r1.output_dir).join("Cargo.toml")).unwrap();
        let file2 = std::fs::read_to_string(Path::new(&r2.output_dir).join("Cargo.toml")).unwrap();
        assert_eq!(file1, file2, "确定性渲染：同输入应产生字节一致输出");
        // 内容摘要一致（同 model/mapping/prototype/参数 → 同生成字节，B06 验收口径）。
        let hash_of = |r: &Phase4Result| -> String {
            r.generated_files["files"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["path"] == "Cargo.toml")
                .unwrap()["content_hash"]
                .as_str()
                .unwrap()
                .to_string()
        };
        assert_eq!(hash_of(&r1), hash_of(&r2), "同输入产物字节摘要必须一致");
    }

    /// 每条模板都必须真实落盘且无未解析占位符（防静默丢文件 / 空串渲染）。
    #[test]
    fn phase4_renders_every_template_without_placeholders() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let files = result.generated_files["files"].as_array().unwrap();
        assert_eq!(
            files.len(),
            TEMPLATES.len(),
            "模板数与落盘文件数必须一致，不得静默跳过"
        );

        for (name, _, target) in TEMPLATES {
            let entry = files
                .iter()
                .find(|f| f["path"] == *target)
                .unwrap_or_else(|| panic!("模板 {name} 未落盘到 {target}"));
            assert!(
                entry["size_bytes"].as_u64().unwrap_or(0) > 0,
                "{target} 不得为空产物"
            );
            let text = std::fs::read_to_string(Path::new(&result.output_dir).join(target))
                .unwrap_or_else(|e| panic!("{target} 未真实写入磁盘: {e}"));
            for marker in ["{{", "%}"] {
                assert!(
                    !text.contains(marker),
                    "{target} 残留未解析标记 {marker}（上下文变量缺失会静默渲染为空串）"
                );
            }
        }
    }

    /// B11 §3：前端产物（配置 + 源码 + 测试）必须出现在生成工程中。
    #[test]
    fn phase4_emits_frontend_assets() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "test-project", "exec-1").unwrap();
        let paths: Vec<&str> = result.generated_files["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|f| f["path"].as_str())
            .collect();

        for expected in [
            "frontend/package.json",
            "frontend/index.html",
            "frontend/tsconfig.json",
            "frontend/vite.config.ts",
            "frontend/vitest.config.ts",
            "frontend/playwright.config.ts",
            "frontend/src/main.tsx",
            "frontend/src/App.tsx",
            "frontend/src/api.ts",
            "frontend/src/ProjectList.tsx",
            "frontend/src/TaskList.tsx",
            "frontend/src/TaskForm.tsx",
            "frontend/src/styles.css",
            "frontend/tests/api.test.ts",
            "frontend/tests/task_form.test.tsx",
            "frontend/tests/taskflow.spec.ts",
            "src/lib.rs",
        ] {
            assert!(paths.contains(&expected), "缺少前端产物 {expected}");
        }

        // crate_name 必须真实解析（空串会产出损坏工程）。
        let cargo =
            std::fs::read_to_string(Path::new(&result.output_dir).join("Cargo.toml")).unwrap();
        assert!(
            cargo.contains("name = \"taskflow_generated\""),
            "Cargo.toml 的 crate_name 未解析: {cargo}"
        );
        let playwright = std::fs::read_to_string(
            Path::new(&result.output_dir).join("frontend/playwright.config.ts"),
        )
        .unwrap();
        assert!(
            playwright.contains("cargo run --quiet --bin taskflow_generated"),
            "playwright 配置的 bin 名未解析"
        );
    }

    /// 原地再生成：旧摘要取自平台 Journal，写完后产物字节集合与首轮一致。
    ///
    /// 这一条把历史缺陷（复用输出目录重渲染被 `ArtifactWriter` 以「旧摘要与磁盘
    /// 现状不符」拦下）从「诚实边界」变成正向证据。
    #[test]
    fn phase4_regeneration_completes_in_place_and_is_deterministic() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        let second = regenerate_from_journal(dir.path(), "p1", "e2", None).unwrap();

        let digest_map = |r: &Phase4Result| -> BTreeMap<String, String> {
            r.generated_files["files"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| {
                    (
                        f["path"].as_str().unwrap().to_string(),
                        f["content_hash"].as_str().unwrap().to_string(),
                    )
                })
                .collect()
        };
        assert_eq!(
            digest_map(&first),
            digest_map(&second),
            "同输入原地再生成必须产出字节一致的产物集"
        );
        assert_eq!(
            second.generated_files["total_files"].as_u64().unwrap(),
            TEMPLATES.len() as u64,
            "再生成不得静默少写产物"
        );
    }

    /// 负例注入：产物被用户改过后，再生成必须报冲突并保留现场，不得覆盖。
    #[test]
    fn phase4_regeneration_reports_external_edit_and_preserves_it() {
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();
        let readme = dir.path().join("generated-taskflow").join("README.md");
        let user_bytes = b"# user edited readme, must survive\n";
        std::fs::write(&readme, user_bytes).unwrap();

        let err = regenerate_from_journal(dir.path(), "p1", "e2", None)
            .expect_err("被外部编辑的产物必须拦下来");
        assert!(
            err.to_string().contains("旧摘要"),
            "失败原因必须说明旧摘要不符，实际: {err}"
        );
        assert_eq!(
            std::fs::read(&readme).unwrap(),
            user_bytes,
            "冲突时必须保留用户现场"
        );
    }

    /// A5 正向：每份真实落盘产物都要在 Journal 里有一条可回读摘要，且摘要等于磁盘字节。
    #[test]
    fn phase4_journal_records_every_committed_artifact_with_disk_matching_digest() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        assert_eq!(first.journal["ref"], JOURNAL_REL);
        assert_eq!(
            first.journal["entries_recorded"].as_u64().unwrap() as usize,
            TEMPLATES.len(),
            "本轮每条落盘产物都要登记，不得静默少行"
        );
        // 未注入宿主端口时如实记 false：不得把「本地有 JSONL」冒充成「平台已登记」。
        assert_eq!(first.journal["db_indexed"], serde_json::json!(false));

        let digests = journal_digests(dir.path()).unwrap();
        assert_eq!(digests.len(), TEMPLATES.len());
        for (path, digest) in &digests {
            let bytes = std::fs::read(Path::new(&first.output_dir).join(path)).unwrap();
            assert_eq!(
                *digest,
                ContentDigest::of_bytes(&bytes).to_hex(),
                "{path} 的 Journal 摘要与磁盘现状不符"
            );
        }
    }

    /// A5 正向：Journal 是追加式主记录——第二轮只追写新行，且旧摘要真被消费（行记 Updated）。
    #[test]
    fn phase4_journal_is_append_only_across_rounds() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        let second = regenerate_from_journal(dir.path(), "p1", "e2", None).unwrap();

        assert_eq!(
            second.journal["entries_total"].as_u64().unwrap() as usize,
            TEMPLATES.len() * 2,
            "第二轮应追写同样条数，而不是覆写或清空主记录"
        );
        assert!(
            second.journal["journal_bytes"].as_u64().unwrap()
                > first.journal["journal_bytes"].as_u64().unwrap(),
            "追加式主记录只能增长"
        );
        // 两轮属于不同生成请求：主记录得能区分是谁写的。
        assert_ne!(
            first.journal["request_id"].as_str().unwrap(),
            second.journal["request_id"].as_str().unwrap()
        );
    }

    /// A5 诚实边界：产物还在磁盘上但 Journal 没了，也必须拒绝再生成。
    ///
    /// 旧口径会从驱动侧记录或磁盘字节重建摘要，等于让外部编辑检测变成空转；
    /// 现在摘要来源失去就是失去，绝不伪造。
    #[test]
    fn phase4_refuses_regeneration_without_journal_even_when_products_exist() {
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();
        std::fs::remove_file(dir.path().join(JOURNAL_REL)).unwrap();

        let err = regenerate_from_journal(dir.path(), "p1", "e2", None).unwrap_err();
        assert!(
            err.to_string().contains("Journal"),
            "拒绝理由要点名摘要来源：{err}"
        );
        // 拒绝的是摘要来源缺失，不是把生成工程删掉。
        assert!(dir.path().join("generated-taskflow/Cargo.toml").exists());
    }

    /// A5 反污染：未提交行不得当旧摘要，坏行不得半读半跳。
    #[test]
    fn phase4_journal_ignores_uncommitted_rows_and_rejects_corrupt_lines() {
        let dir = tempfile::tempdir().unwrap();
        let first = execute(dir.path(), "p1", "e1").unwrap();
        let journal = dir.path().join(JOURNAL_REL);
        let committed = journal_digests(dir.path()).unwrap()["README.md"].clone();
        assert_eq!(
            committed,
            first.generated_files["files"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["path"] == "README.md")
                .unwrap()["content_hash"]
                .as_str()
                .unwrap()
        );

        // 伪造一条「未提交」行声称 README 换了内容：不得被信任。
        let mut raw = std::fs::read_to_string(&journal).unwrap();
        raw.push_str(
            "{\"operation_id\":\"op-forged\",\"path\":\"README.md\",\
             \"content_hash\":\"deadbeef\",\"result\":\"FAILED\"}\n",
        );
        std::fs::write(&journal, &raw).unwrap();
        assert_eq!(journal_digests(dir.path()).unwrap()["README.md"], committed);

        // 中部坏行：完整性受损时 fail-closed，不能跳过坏行继续拿剩下的当事实。
        raw.push_str("{这不是合法的 JSON 行\n");
        std::fs::write(&journal, &raw).unwrap();
        let err = journal_digests(dir.path()).unwrap_err();
        assert!(
            err.to_string().contains("不可解析"),
            "应报 Journal 完整性失败：{err}"
        );
    }

    /// A5 平台接线：`generation_records` 索引与 Journal 主记录同源（真库往返回读）。
    #[test]
    fn phase4_registers_generation_record_pointing_at_the_journal() {
        let dir = tempfile::tempdir().unwrap();
        let repos = modlattice_runtime::assembly::RepositorySet::open_local(dir.path()).unwrap();
        let project = ProjectId::generate();
        let now = Timestamp::now_utc();
        repos
            .projects()
            .insert(&ProjectRecord {
                project_id: project,
                name: "A5 生成索引归属项目".into(),
                description: "generation_records 索引的 FK 前置".into(),
                lifecycle_status: ProjectLifecycleStatusRecord::Active,
                primary_model_id: None,
                active_baseline_id: None,
                workspace_id: None,
                created_at: now,
                updated_at: now,
            })
            .unwrap();
        let generations = repos.generations();
        let index = GenerationIndex {
            repository: generations.as_ref(),
            project_id: project,
        };

        let first = execute_indexed(dir.path(), "p1", "e1", Some(&index)).unwrap();
        assert_eq!(first.journal["db_indexed"], serde_json::json!(true));

        let request_id = first.journal["request_id"].as_str().unwrap();
        let record = repos
            .generations()
            .latest_record_for_request(request_id)
            .unwrap()
            .expect("索引必须可回读");
        assert_eq!(record.project_id, project);
        assert!(record.success);
        assert_eq!(record.journal_ref.as_deref(), Some(JOURNAL_REL));
        assert_eq!(record.written_paths.len(), TEMPLATES.len());

        // 索引指向的主记录必须真能读出同一集合：两层不是各写一套事实。
        let digests = journal_digests(dir.path()).unwrap();
        for path in &record.written_paths {
            assert!(digests.contains_key(path), "{path} 在索引里但主记录读不到");
        }
    }

    /// 把主记录内某路径的已提交摘要改写成给定值（保留其余行原样）。
    ///
    /// 只用于变异用例模拟主记录被篡改／被追认，生产代码从不这样写 Journal。
    fn rewrite_journal_digest(data_dir: &Path, path: &str, replacement: &str) -> String {
        let journal = data_dir.join(JOURNAL_REL);
        let original = journal_digests(data_dir).unwrap()[path].clone();
        let raw = std::fs::read_to_string(&journal).unwrap();
        let rewritten: Vec<String> = raw
            .lines()
            .map(|line| {
                if line.contains(&format!("\"{path}\"")) && line.contains(&original) {
                    line.replace(&original, replacement)
                } else {
                    line.to_string()
                }
            })
            .collect();
        assert!(
            rewritten.iter().any(|line| line.contains(replacement)),
            "{path} 的摘要改写未生效，用例没有建立前置"
        );
        std::fs::write(&journal, format!("{}\n", rewritten.join("\n"))).unwrap();
        original
    }

    /// A5 变异反证（双向）：授权判读的是 Journal 说什么，而不是磁盘是什么。
    ///
    /// 方向一：磁盘被改、主记录没跟着改 → 拦住。若旧摘要其实取自磁盘现状，它会跟着
    /// 变成改后的摘要，覆盖就会被放行，外部编辑检测成了空转。
    /// 方向二：把主记录那行追认成磁盘现状 → 同一份磁盘字节下判定翻转。两方向合起来
    /// 才能定位到「判定读的确实是主记录」。
    ///
    /// 诚实边界：能写 Journal 就等于持有覆盖授权，所以上一轮摘要必须由平台侧持久化
    /// 承载（受仓储与权限边界保护），而不是驱动侧一个可随手删改的临时文件。
    #[test]
    fn phase4_authorization_reads_the_digest_the_journal_records() {
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();
        let readme = dir.path().join("generated-taskflow").join("README.md");
        let generated = std::fs::read(&readme).unwrap();
        // 造出真实内容变化：同内容重渲染直接判 `Unchanged`、不查旧摘要（设计如此，
        // 不是漏检），只有真要覆盖时授权分支才会被触及。
        let user_bytes = b"# user edited readme\n".to_vec();
        std::fs::write(&readme, &user_bytes).unwrap();
        let user_digest = ContentDigest::of_bytes(&user_bytes).to_hex();

        let err = regenerate_from_journal(dir.path(), "p1", "e2", None)
            .expect_err("磁盘与主记录不符时必须拒绝覆盖");
        assert!(err.to_string().contains("旧摘要"), "应报旧摘要不符：{err}");
        assert_eq!(
            std::fs::read(&readme).unwrap(),
            user_bytes,
            "拦住时必须保留现场"
        );

        rewrite_journal_digest(dir.path(), "README.md", &user_digest);
        let second = regenerate_from_journal(dir.path(), "p1", "e3", None)
            .expect("主记录追认的现状应可作为旧摘要");
        assert_eq!(
            std::fs::read(&readme).unwrap(),
            generated,
            "追认后按生成结果覆盖"
        );
        assert_eq!(
            second.journal["entries_recorded"].as_u64().unwrap() as usize,
            TEMPLATES.len(),
            "追认轮次同样要逐条登记，不得静默少行"
        );
    }

    /// A5 变异反证：删掉某条已提交行后，该产物没有回落通道，不得凭磁盘现状放行覆盖。
    ///
    /// 其余产物仍在主记录里，因此走的不是「Journal 空」分支，而是逐路径缺旧摘要分支。
    #[test]
    fn phase4_missing_journal_row_leaves_no_fallback_for_that_artifact() {
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();
        let readme = dir.path().join("generated-taskflow").join("README.md");
        let user_bytes = b"# user edited readme, must survive\n".to_vec();
        std::fs::write(&readme, &user_bytes).unwrap();

        let journal = dir.path().join(JOURNAL_REL);
        let raw = std::fs::read_to_string(&journal).unwrap();
        let kept: Vec<&str> = raw
            .lines()
            .filter(|line| !line.contains("\"README.md\""))
            .collect();
        assert!(
            kept.len() + 1 == raw.lines().count(),
            "未找到 README.md 的已提交行，用例没有建立前置"
        );
        std::fs::write(&journal, format!("{}\n", kept.join("\n"))).unwrap();
        let digests = journal_digests(dir.path()).unwrap();
        assert!(
            !digests.is_empty() && !digests.contains_key("README.md"),
            "其余路径的摘要应保持可用"
        );

        let err = regenerate_from_journal(dir.path(), "p1", "e2", None)
            .expect_err("缺旧摘要不得凭磁盘现状放行覆盖");
        assert!(err.to_string().contains("旧摘要"), "应报旧摘要缺失：{err}");
        assert_eq!(
            std::fs::read(&readme).unwrap(),
            user_bytes,
            "拦住时必须保留现场"
        );
    }

    /// A5 结构门禁：驱动侧 `render-record` 摘要通道必须彻底退役。
    ///
    /// 留着它就等于有第二条摘要来源，「平台 Journal 是唯一权威来源」只是说法而不是事实。
    /// 只扫非注释行：注释里点名被退役的文件是历史说明（正是为了防人退回去），不算第二
    /// 条通道；但任何代码路径重新碰它都应抓住。
    #[test]
    fn phase4_driver_side_render_record_is_fully_retired() {
        let drivers = [
            (
                "bin/taskflow-render.rs",
                include_str!("../bin/taskflow-render.rs"),
            ),
            ("e2e/mod.rs", include_str!("mod.rs")),
            ("e2e/incremental.rs", include_str!("incremental.rs")),
        ];
        for (name, source) in drivers {
            for line in source
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
            {
                assert!(
                    !line.contains("render-record") && !line.contains("render_record"),
                    "{name} 仍在读写驱动侧摘要记录：{}",
                    line.trim()
                );
            }
        }
    }

    // ==================== 主计划 §五 B12 C7：渲染链模型化 ====================

    /// C7 守卫（默认路径字节不变）：不带模型实体时产物集合必须仍是旧口径。
    ///
    /// 模型化入口一旦渗进默认渲染，`phase4_renders_every_template_without_placeholders`
    /// 之类的既有断言就成了假事实，所以这里正面钉住「默认路径没有模型化产物」。
    #[test]
    fn phase4_default_render_emits_no_model_product() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute(dir.path(), "p1", "e1").unwrap();
        let files = result.generated_files["files"].as_array().unwrap();
        assert_eq!(
            files.len(),
            TEMPLATES.len(),
            "默认渲染的产物数必须仍等于模板清单长度，模型化入口不得偷偷加产物"
        );
        assert!(
            !files
                .iter()
                .any(|file| file["path"] == "tests/tag_incremental.rs"),
            "默认渲染不得登记模型化产物"
        );
        assert!(
            !Path::new(&result.output_dir)
                .join("tests/tag_incremental.rs")
                .exists(),
            "模型化产物不得落到磁盘上（默认路径字节不变的硬要求）"
        );
    }

    /// C7 语义边界：模型说「没有新增实体」时不得凭空造产物。
    ///
    /// 否则「渲染链已模型化」就只是入口存在，而不是入口真的以模型为输入。
    #[test]
    fn phase4_model_render_with_empty_entities_stays_on_default_products() {
        let dir = tempfile::tempdir().unwrap();
        let result = execute_indexed_with_model(
            dir.path(),
            "p1",
            "e1",
            None,
            &ModelRenderInput { entities: &[] },
        )
        .unwrap();
        let files = result.generated_files["files"].as_array().unwrap();
        assert_eq!(
            files.len(),
            TEMPLATES.len(),
            "空实体清单必须退回默认产物集合，不得产出模型化文件"
        );
        assert!(
            !Path::new(&result.output_dir)
                .join("tests/tag_incremental.rs")
                .exists(),
            "空实体清单不得落模型化产物"
        );
    }

    /// C7 正向：带新增实体渲染时产出模型化文件，且既有产物逐字节不变。
    #[test]
    fn phase4_model_render_adds_product_and_preserves_existing_bytes() {
        let entities = vec!["Tag".to_string(), "Label".to_string()];
        let model_dir = tempfile::tempdir().unwrap();
        let modelled = execute_indexed_with_model(
            model_dir.path(),
            "p1",
            "e1",
            None,
            &ModelRenderInput {
                entities: &entities,
            },
        )
        .unwrap();

        let files = modelled.generated_files["files"].as_array().unwrap();
        assert_eq!(
            files.len(),
            TEMPLATES.len() + 1,
            "模型化渲染只应多出一个模型化产物，不得牵动其它产物"
        );
        let text = std::fs::read_to_string(
            Path::new(&modelled.output_dir).join("tests/tag_incremental.rs"),
        )
        .expect("模型化产物必须真实落盘");
        for entity in &entities {
            assert!(
                text.contains(&format!("\"{entity}\"")),
                "模型实体 {entity} 必须进入渲染产物，否则渲染链没接上模型"
            );
        }
        for marker in ["{{", "%}"] {
            assert!(
                !text.contains(marker),
                "模型化产物残留未解析标记 {marker}（上下文变量缺失会静默渲染成空串）"
            );
        }
        // 资产漂移门禁不受影响：模型化模板刻意不进 `TEMPLATES`（进了就被判漂移）。
        assert!(
            template_inventory()
                .iter()
                .all(|(name, _, _)| *name != "model_tag_incremental.rs.j2"),
            "模型化模板不得进模板清单：漂移门禁以该清单与声明文件严格相等为判据"
        );

        // 既有产物逐字节不变：模型化入口不得改动默认渲染结果。
        let plain_dir = tempfile::tempdir().unwrap();
        let plain = execute(plain_dir.path(), "p1", "e1").unwrap();
        for entry in plain.generated_files["files"].as_array().unwrap() {
            let path = entry["path"].as_str().unwrap();
            let plain_bytes = std::fs::read(Path::new(&plain.output_dir).join(path)).unwrap();
            let modelled_bytes = std::fs::read(Path::new(&modelled.output_dir).join(path))
                .unwrap_or_else(|error| panic!("模型化渲染后既有产物缺失 {path}: {error}"));
            assert_eq!(
                plain_bytes, modelled_bytes,
                "模型化渲染改动了既有产物字节：{path}"
            );
        }
    }

    /// C7「重渲染」入口：增量后的工程原地重渲染，只增不改，且新产物进 Journal。
    #[test]
    fn phase4_regenerate_with_model_adds_product_in_place() {
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();
        let before = journal_digests(dir.path()).unwrap();
        assert_eq!(
            before.len(),
            TEMPLATES.len(),
            "首轮 Journal 应逐条登记默认产物"
        );

        let entities = vec!["Tag".to_string()];
        let second = regenerate_from_journal_with_model(
            dir.path(),
            "p1",
            "e2",
            None,
            &ModelRenderInput {
                entities: &entities,
            },
        )
        .unwrap();

        let text =
            std::fs::read_to_string(Path::new(&second.output_dir).join("tests/tag_incremental.rs"))
                .expect("重渲染必须把模型化产物写进同一个工程");
        assert!(text.contains("\"Tag\""), "重渲染未带出增量实体");

        let after = journal_digests(dir.path()).unwrap();
        for (path, digest) in &before {
            assert_eq!(
                after.get(path),
                Some(digest),
                "重渲染改动了既有产物摘要：{path}"
            );
            let on_disk = ContentDigest::of_bytes(
                &std::fs::read(Path::new(&second.output_dir).join(path)).unwrap(),
            )
            .to_hex();
            assert_eq!(&on_disk, digest, "{path} 的 Journal 摘要与磁盘现状不符");
        }
        assert!(
            after.contains_key("tests/tag_incremental.rs"),
            "模型化产物必须登记进 Journal 主记录，否则下一轮重渲染不认它"
        );
    }

    /// C7 负控：模型化重渲染不得放宽摘要来源口径——Journal 缺失／只含未提交行均拒。
    ///
    /// 这是 [`phase4_refuses_regeneration_without_journal_even_when_products_exist`] 与
    /// [`phase4_journal_ignores_uncommitted_rows_and_rejects_corrupt_lines`] 的模型化对应项：
    /// 加了新入口不能顺手把 fail-closed 口径放宽成后门。
    #[test]
    fn phase4_regenerate_with_model_refuses_without_trusted_journal() {
        let entities = vec!["Tag".to_string()];
        let model = ModelRenderInput {
            entities: &entities,
        };
        let dir = tempfile::tempdir().unwrap();
        execute(dir.path(), "p1", "e1").unwrap();

        // 1) Journal 缺失：拒收并点名摘要来源，且不删现有工程。
        std::fs::remove_file(dir.path().join(JOURNAL_REL)).unwrap();
        let err = regenerate_from_journal_with_model(dir.path(), "p1", "e2", None, &model)
            .expect_err("无 Journal 主记录时模型化重渲染应被拒");
        assert!(
            err.to_string().contains("Journal"),
            "拒绝理由要点名摘要来源：{err}"
        );
        assert!(
            dir.path().join("generated-taskflow/Cargo.toml").exists(),
            "拒的是摘要来源缺失，不是把生成工程删掉"
        );
        assert!(
            !dir.path()
                .join("generated-taskflow/tests/tag_incremental.rs")
                .exists(),
            "摘要来源缺失时不得先把模型化产物写下去"
        );

        // 2) Journal 只含未提交行：同样不得当旧摘要（否则伪造一行 FAILED 就能开锁）。
        std::fs::write(
            dir.path().join(JOURNAL_REL),
            "{\"operation_id\":\"op-forged\",\"path\":\"README.md\",\
             \"content_hash\":\"deadbeef\",\"result\":\"FAILED\"}\n",
        )
        .unwrap();
        let err = regenerate_from_journal_with_model(dir.path(), "p1", "e3", None, &model)
            .expect_err("无可信行时模型化重渲染应被拒");
        assert!(
            err.to_string().contains("拒绝以磁盘字节冒充旧摘要"),
            "应报摘要来源不可信，实际: {err}"
        );
    }
}
