//! GT-001~GT-012 功能验收（§十一 A4 / 计划 §五 B12-3）。
//!
//! ## 这里验的是「生成工程真的跑对了」，不是「模板里有那些字样」
//!
//! 改造前本文件对渲染产物做 `contains("400") || contains("empty")` 之类的字符串检查：
//! 模板改一个字结论就变，而结论本身从不反映运行事实，属装饰性证据。现在分两层：
//!
//! 1. **平台生成链（始终运行，hermetic）**：渲染出的 `tests/functional.rs` 必须逐条声明
//!    `record("GT-0NN"` 观测写出，且其测试函数名集合与平台判定矩阵**严格相等**（双向漂移
//!    都会被抓住）；浏览器同理。这只证明「生成链把可观测的 GT 套件产出来了」。
//! 2. **生成工程真实运行（环境门控）**：受控 Worker 真跑 `cargo test --test functional`
//!    与 `npx playwright test`，平台侧按矩阵**独立判定** HTTP 响应、库内状态与 UI 回读。
//!    期望值手抄自计划 §六，观测值由被测系统产生，二者来源独立。
//!
//! ## 为什么默认门禁不做真跑
//!
//! 真跑需要生成工程的全部外部依赖（axum/tokio/rusqlite/reqwest）可编译，且浏览器侧要
//! `node_modules`＋Chromium。这些不属于核心门禁的 hermetic 前置，故分别由
//! `MODLATTICE_TASKFLOW_REAL_BUILD=1` 与 `MODLATTICE_TASKFLOW_REAL_UI=1` 开启。
//! **未开启时本文件绝不产出「GT 已通过」结论**：`gt_unavailable_environment_is_reported_as_not_executed`
//! 断言的正是「没有运行事实 ⇒ 全部 NOT_EXECUTED」，与 A3 的诚实边界同一口径。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use modlattice_kernel::ExecutionId;
use modlattice_repository::EvidenceRepository;
use modlattice_storage_sqlite::SqliteStore;
use taskflow::e2e::gt_report::{
    self, GtStatus, GtVerdict, UI_REPORT_ENV, adjudicate, adjudicate_ui, combine, gt_matrix,
    parse_report, parse_ui_report, render_combined_table, summary,
};
use taskflow::e2e::phase2_modeling::DOMAIN_MODEL_TYPE;
use taskflow::e2e::run_context::AssetRef;
use taskflow::e2e::{GoldenProjectE2E, phase4_generation, phase5_verification};

/// 开启 GT 真实业务运行的环境开关（与 phase5 真实构建同源）。
const REAL_RUN_ENV: &str = "MODLATTICE_TASKFLOW_REAL_BUILD";
/// 开启浏览器端到端真实运行的环境开关（需要 node_modules 与 Chromium）。
const REAL_UI_ENV: &str = "MODLATTICE_TASKFLOW_REAL_UI";
/// 判定结果落盘目录（取证用；未设置时只打印不落盘）。
const EVIDENCE_DIR_ENV: &str = "MODLATTICE_GT_EVIDENCE_DIR";
/// 浏览器真跑可选指向的生成工程目录（已预装 `frontend/node_modules`）。
///
/// 设置后仍会在该目录重新渲染（产物不会过期），只是保留住 Playwright 前置。未设置时
/// 浏览器用例会临时渲染并因缺前置而**真失败**，不会退化为跳过。
const GEN_DIR_ENV: &str = "MODLATTICE_TASKFLOW_GT_GEN_DIR";

/// 渲染生成工程，返回其根目录。
fn render_project(dir: &Path) -> PathBuf {
    let result = phase4_generation::execute(dir, "p-gt", "e-gt").unwrap();
    PathBuf::from(result.output_dir)
}

/// 真跑用的工程目录：默认临时渲染；设了 `GEN_DIR_ENV` 则渲染进它的父目录以复用已装前置。
fn project_for_real_run(dir: &Path) -> PathBuf {
    match std::env::var(GEN_DIR_ENV) {
        Ok(override_dir) => {
            let target = PathBuf::from(override_dir);
            let parent = target
                .parent()
                .unwrap_or_else(|| panic!("{GEN_DIR_ENV} 必须是生成工程根目录: {target:?}"));
            let rendered = render_project(parent);
            assert_eq!(
                rendered.canonicalize().ok(),
                target.canonicalize().ok(),
                "渲染结果与 {GEN_DIR_ENV} 指向不一致：生成链不可信，不得拿该目录交差"
            );
            rendered
        }
        Err(_) => render_project(dir),
    }
}

/// 提取渲染产物里所有 `record("GT-xxx"` 的编号（含重复，便于发现重复写出）。
fn recorded_gt_ids(source: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = source;
    while let Some(index) = rest.find("record(\"") {
        let tail = &rest[index + "record(\"".len()..];
        let Some(end) = tail.find('"') else { break };
        ids.push(tail[..end].to_string());
        rest = &tail[end..];
    }
    ids
}

/// 提取渲染产物里的测试函数名（`fn gt_xxx(`，允许 `async`）。
fn test_fn_names(source: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("fn gt_") {
        let tail = &rest[index + "fn ".len()..];
        let name: String = tail
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if name.starts_with("gt_") {
            names.insert(name);
        }
        let Some(end) = tail.find('(') else { break };
        rest = &tail[end..];
    }
    names
}

/// 提取浏览器套件里的用例标题。
fn spec_titles(source: &str) -> BTreeSet<String> {
    let mut titles = BTreeSet::new();
    let mut rest = source;
    while let Some(index) = rest.find("test('") {
        let tail = &rest[index + "test('".len()..];
        let Some(end) = tail.find('\'') else { break };
        titles.insert(tail[..end].to_string());
        rest = &tail[end..];
    }
    titles
}

// ==================== 第 1 层：平台生成链（始终运行） ====================

/// 生成工程必须**逐条**为矩阵里的每个 GT 写出观测事实，一条不多一条不少。
///
/// 这不是「模板里有字样就算过」：`record()` 是运行期写 JSONL 的调用，缺任何一条就意味着
/// 平台侧无从取得该 GT 的运行事实，判定只能停在 NOT_EXECUTED。
#[test]
fn generated_suite_declares_an_observation_for_every_matrix_case() {
    let dir = tempfile::tempdir().unwrap();
    let content =
        std::fs::read_to_string(render_project(dir.path()).join("tests/functional.rs")).unwrap();
    let recorded: BTreeSet<String> = recorded_gt_ids(&content).into_iter().collect();
    let expected: BTreeSet<String> = gt_matrix().iter().map(|row| row.gt.to_string()).collect();
    assert_eq!(
        recorded, expected,
        "渲染出的 GT 套件与判定矩阵不一致：多出的编号既不能计入也不能静默删除"
    );
    // 逐条计数：同一编号被 record 两次说明报告会被自己污染（parse_report 会 fail-closed）。
    let all = recorded_gt_ids(&content);
    let unique: BTreeSet<&String> = all.iter().collect();
    assert_eq!(
        all.len(),
        unique.len(),
        "同一 GT 不得被记录两次（重复行会被平台判为报告污染）"
    );
}

/// 矩阵声明的用例名必须与生成工程里的函数名**严格相等**（改名即漂移）。
#[test]
fn generated_suite_names_match_the_matrix_exactly_both_directions() {
    let dir = tempfile::tempdir().unwrap();
    let content =
        std::fs::read_to_string(render_project(dir.path()).join("tests/functional.rs")).unwrap();
    let actual = test_fn_names(&content);
    let expected: BTreeSet<String> = gt_matrix().iter().map(|row| row.test.to_string()).collect();
    assert_eq!(
        actual, expected,
        "生成工程用例名与矩阵不符：矩阵指向不存在的用例，判定就会假报 NOT_EXECUTED"
    );
}

/// 浏览器套件的用例标题必须与 UI 矩阵双向一致。
#[test]
fn generated_ui_suite_titles_match_the_ui_matrix_both_directions() {
    let dir = tempfile::tempdir().unwrap();
    let content =
        std::fs::read_to_string(render_project(dir.path()).join("frontend/tests/taskflow.spec.ts"))
            .unwrap();
    let actual = spec_titles(&content);
    let expected: BTreeSet<String> = gt_report::ui_matrix()
        .iter()
        .map(|row| row.title.to_string())
        .collect();
    assert_eq!(
        actual, expected,
        "浏览器用例与 UI 矩阵漂移：未进矩阵的 UI 用例不得凭空不计入证据"
    );
}

/// 观测键与期望键同源：矩阵每个 `expects` 键都必须在渲染产物里出现（防「只报 HTTP 不报库内」）。
#[test]
fn every_matrix_observation_key_is_produced_by_the_generated_suite() {
    let dir = tempfile::tempdir().unwrap();
    let content =
        std::fs::read_to_string(render_project(dir.path()).join("tests/functional.rs")).unwrap();
    for row in gt_matrix() {
        for (key, _) in &row.expects {
            assert!(
                content.contains(&format!("\"{key}\"")),
                "{} 的期望观测键 {key} 未被生成工程写出，规范口径无法核对",
                row.gt
            );
        }
    }
}

// ==================== 诚实边界：没有运行事实就没有通过 ====================

/// 未真跑时判定必须全 NOT_EXECUTED——本测试锁死「字符串检查冒充 GT 通过」的回退路径。
///
/// 它与下面两个真跑用例互补：真跑缺事实时同样停在 NOT_EXECUTED，而不是退化为旧的模板检查。
#[test]
fn gt_unavailable_environment_is_reported_as_not_executed() {
    let observed = parse_report("").unwrap();
    let api = adjudicate(&observed);
    assert_eq!(api.len(), 13);
    assert!(
        api.iter().all(|v| v.status == GtStatus::Missing),
        "空报告不得产出任何通过结论：{}",
        summary(&api)
    );
    let ui = adjudicate_ui(&parse_ui_report(r#"{"suites":[],"stats":{}}"#).unwrap());
    let combined = combine(&api, &ui);
    assert_eq!(summary(&combined)["all_passed"], serde_json::json!(false));
    assert_eq!(summary(&combined)["not_executed"], serde_json::json!(13));
}

fn real_run_enabled() -> bool {
    std::env::var(REAL_RUN_ENV).as_deref() == Ok("1")
}

fn real_ui_enabled() -> bool {
    std::env::var(REAL_UI_ENV).as_deref() == Ok("1")
}

// ==================== 第 2 层：生成工程真实运行（环境门控） ====================

/// 真跑生成工程业务套件，按矩阵逐条判定 HTTP 响应与库内状态。
///
/// 判定链：受控 Worker 真跑 → 生成工程写 JSONL 观测 → 平台独立比对期望 → 要求 13/13 通过，
/// 且 Worker 真实退出码为 0（构建失败／用例 panic 都不算跑过）。
#[test]
fn gt_real_run_passes_every_case_against_the_generated_project() {
    if !real_run_enabled() {
        eprintln!("GT 真实运行未开启（设 {REAL_RUN_ENV}=1）：本文件不产出 GT 通过结论");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = render_project(dir.path());
    let report = dir.path().join("gt-observations.jsonl");
    let run = phase5_verification::run_functional_suite(&gen_dir, "EXEC-GT-REAL", &report).unwrap();
    let observed = parse_report(&run.report_text).unwrap_or_else(|issues| {
        panic!(
            "GT 观测报告形状不合法（退出码 {:?}）: {issues:?}",
            run.exit_code
        )
    });
    let verdicts = adjudicate(&observed);
    persist_evidence(
        "functional",
        &serde_json::json!({
            "suite": "functional",
            "worker_execution": run.execution,
            "exit_code": run.exit_code,
            "report_path": run.report_path,
            "report_lines": run.report_text.lines().count(),
            "observations": run.report_text,
            "summary": summary(&verdicts),
            "table": render_table_plain(&verdicts),
        }),
    );
    assert_eq!(
        run.exit_code,
        Some(0),
        "生成工程业务套件真实退出码非 0：{}",
        render_table_plain(&verdicts)
    );
    assert!(
        verdicts.iter().all(|v| v.status == GtStatus::Passed),
        "GT 逐条判定未全过:\n{}",
        render_table_plain(&verdicts)
    );
    assert_eq!(summary(&verdicts)["passed"], serde_json::json!(13));
    // 逐条 GT 判定事件入平台 execution_evidence 表并只读回读（阶段 8 C6）：真跑的 verdicts
    // 不止落盘，还必须按执行身份落进平台链——回读条数 == 判定条数，缺一条即名不副实。
    register_gt_verdicts_in_platform("EXEC-GT-REAL", &verdicts);
}

/// 真跑浏览器端到端，按 UI 矩阵判定「UI 可回读」是否成立。
#[test]
fn gt_browser_readback_passes_for_the_generated_project() {
    if !real_ui_enabled() {
        eprintln!("GT 浏览器真实运行未开启（设 {REAL_UI_ENV}=1）：UI 维度按 NOT_EXECUTED 记录");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = project_for_real_run(dir.path());
    if !phase5_verification::browser_suite_available(&gen_dir) {
        panic!(
            "已请求 UI 真跑，但生成工程缺 Playwright 前置（node_modules／Chromium）：如实失败，不降级为通过"
        );
    }
    let ui_report = dir.path().join("gt-browser.json");
    let api_report = dir.path().join("gt-observations.jsonl");
    let business =
        phase5_verification::run_functional_suite(&gen_dir, "EXEC-GT-UI", &api_report).unwrap();
    let browser =
        phase5_verification::run_browser_suite(&gen_dir, "EXEC-GT-UI", &ui_report).unwrap();

    let api = adjudicate(
        &parse_report(&business.report_text)
            .unwrap_or_else(|issues| panic!("业务报告不合法: {issues:?}")),
    );
    let ui = adjudicate_ui(
        &parse_ui_report(&browser.report_text)
            .unwrap_or_else(|error| panic!("浏览器报告不合法: {error}")),
    );
    let combined = combine(&api, &ui);
    persist_evidence(
        "combined",
        &serde_json::json!({
            "suite": "combined",
            "gt_report_env": gt_report::GT_REPORT_ENV,
            "ui_report_env": UI_REPORT_ENV,
            "business_exit_code": business.exit_code,
            "browser_exit_code": browser.exit_code,
            "business_execution": business.execution,
            "browser_execution": browser.execution,
            "browser_report": browser.report_text,
            "summary": summary(&combined),
            "table": render_combined_table(&api, &ui),
        }),
    );
    assert_eq!(browser.exit_code, Some(0), "浏览器套件真实退出码非 0");
    assert_eq!(business.exit_code, Some(0), "业务套件真实退出码非 0");
    assert!(
        combined.iter().all(|v| v.status == GtStatus::Passed),
        "GT 双维度判定未全过:\n{}",
        render_combined_table(&api, &ui)
    );
}

fn render_table_plain(verdicts: &[GtVerdict]) -> String {
    gt_report::render_table(verdicts)
}

// ==================== 第 3 层：真实标签增量后重跑原有 GT（计划 §五 B12 实施项 5 后半句）===================

/// 承接台账 B12-T1：过往的「回归」只到领域模型（`incremental.rs::run_regression` 比实体名
/// ＋再验证＋门禁），**从不重跑 GT 套件**，所以「增量把既有功能改坏了没有」在生成工程侧无从证伪。
/// 本用例把三件事串成一条真实链路：
///
/// 1. 渲染生成工程并**真跑一次** GT 套件，作为增量前基线（13 条全过、退出码 0）；
/// 2. 用独立宿主跑**真实标签增量**（Phase 1／2 ＋十三步，非模拟）；
/// 3. 对**同一个**生成工程**重跑同一套 GT**，要求仍全过、观测到的编号不少于增量前，
///    且首轮观测文件逐字未变（重跑不得覆盖历史取证件，否则旧数据不存在）。
///
/// 与第 2 层同口径：未开 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 时只声明「不产出结论」，不降级为通过。
#[test]
fn gt_suite_is_rerun_after_the_real_tag_incremental() {
    if !real_run_enabled() {
        eprintln!("GT 真实运行未开启（设 {REAL_RUN_ENV}=1）：本用例不产出「增量后 GT 仍通过」结论");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = render_project(dir.path());

    // 1) 增量前基线：同一个工程先跑一次。
    let before_report = dir.path().join("gt-before-incremental.jsonl");
    let first =
        phase5_verification::run_functional_suite(&gen_dir, "EXEC-GT-T1-BEFORE", &before_report)
            .expect("增量前 GT 套件应能真跑");
    let first_observed = parse_report(&first.report_text)
        .unwrap_or_else(|issues| panic!("增量前观测不合法: {issues:?}"));
    let first_verdicts = adjudicate(&first_observed);
    let first_bytes = std::fs::read(&before_report).expect("首轮观测文件应落在取证路径上");
    assert_eq!(
        first.exit_code,
        Some(0),
        "增量前基线真跑退出码非 0:\n{}",
        render_table_plain(&first_verdicts)
    );
    assert!(
        first_verdicts.iter().all(|v| v.status == GtStatus::Passed),
        "增量前基线未全过:\n{}",
        render_table_plain(&first_verdicts)
    );

    // 2) 真实标签增量：CoreHost 不可在同一数据目录重复装配，因此用独立宿主。
    let host_dir = tempfile::tempdir().unwrap();
    let evidence = {
        let mut e2e = GoldenProjectE2E::try_new(host_dir.path()).expect("宿主应装配成功");
        e2e.run_phase1().expect("Phase 1 应成功");
        e2e.run_phase2().expect("Phase 2 应成功");
        let phase = e2e.run_incremental().expect("上游齐备时十三步增量应成功");
        assert!(phase.success, "增量阶段应判定成功: {:?}", phase.details);
        phase.details["incremental_evidence"].clone()
    };
    assert_eq!(evidence["all_steps_completed"], serde_json::json!(true));
    assert_eq!(
        evidence["regression"]["core_capabilities_preserved"],
        serde_json::json!(true),
        "增量未保留原有核心实体，后面的 GT 重跑就没有意义"
    );

    // 3) 增量后对同一工程重跑原有 GT。
    let after_report = dir.path().join("gt-after-incremental.jsonl");
    let second =
        phase5_verification::run_functional_suite(&gen_dir, "EXEC-GT-T1-AFTER", &after_report)
            .expect("增量后应能重跑同一套 GT");
    let second_observed = parse_report(&second.report_text).unwrap_or_else(|issues| {
        panic!(
            "增量后观测不合法（退出码 {:?}）: {issues:?}",
            second.exit_code
        )
    });
    let second_verdicts = adjudicate(&second_observed);
    persist_evidence(
        "rerun",
        &serde_json::json!({
            "suite": "gt-rerun-after-incremental",
            "before_exit_code": first.exit_code,
            "before_execution": first.execution,
            "before_case_count": first_observed.len(),
            "after_exit_code": second.exit_code,
            "after_execution": second.execution,
            "after_case_count": second_observed.len(),
            "incremental_host_execution": host_dir.path().display().to_string(),
            "incremental_baseline": evidence["project_baseline"],
            "summary": summary(&second_verdicts),
            "table": render_table_plain(&second_verdicts),
        }),
    );
    assert_eq!(
        second.exit_code,
        Some(0),
        "增量后重跑 GT 退出码非 0:\n{}",
        render_table_plain(&second_verdicts)
    );
    assert!(
        second_verdicts.iter().all(|v| v.status == GtStatus::Passed),
        "增量后重跑 GT 未全过:\n{}",
        render_table_plain(&second_verdicts)
    );
    // 原有 GT 一条都不能少：重跑观测到的编号集必须包含增量前全部编号。
    let missing: Vec<&String> = first_observed
        .keys()
        .filter(|id| !second_observed.contains_key(*id))
        .collect();
    assert!(
        missing.is_empty(),
        "增量后重跑丢掉了原有 GT 观测: {missing:?}"
    );
    // 旧数据仍存在：首轮观测文件必须逐字未变。
    assert_eq!(
        std::fs::read(&before_report).expect("首轮观测文件应仍可读"),
        first_bytes,
        "增量后重跑覆盖了首轮 GT 观测文件，历史结论不可回读"
    );
}

/// 从平台库回读领域模型当前 head 的实体名清单。
///
/// 只认库内事实：读的是 `ModelAssetService::read_payload`（已提交 head 修订），而不是
/// 驱动侧内存副本或能力回执里的自报字段——否则「模型驱动渲染」可以靠手填实体名就成立。
/// 实体名同时接 `name`/`elementName`（与 `incremental::run_regression` 同一口径）。
/// 同时返回 head 修订身份，用来证实增量真追写了新修订而不是就地改写。
fn domain_head_in_library(e2e: &GoldenProjectE2E, domain: &AssetRef) -> (String, Vec<String>) {
    let host = e2e.host().expect("装配成功即可回读库内资产");
    let model_id = domain.model().expect("领域模型坐标应为合法身份");
    let (head, payload) = host
        .runtime()
        .assets()
        .read_payload(model_id)
        .expect("库内领域模型回读不应报错")
        .expect("领域模型资产必须已入库");
    let names = payload
        .get("entities")
        .and_then(serde_json::Value::as_array)
        .map(|entities| {
            entities
                .iter()
                .filter_map(|entity| {
                    entity
                        .get("name")
                        .or_else(|| entity.get("elementName"))
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default();
    (head.to_text(), names)
}

// ==================== 第 4 层：主计划 §五 B12 C7——渲染链模型化（真跑取证）====================

/// 承接台账 B12-T1 后半句：过往的「标签增量」只到领域模型，**从不把新标签重渲染进
/// 生成工程**，所以「模型变了而代码链跟不上」无从证伪。本用例把 C7 判据串成一条真实链：
///
/// 1. 先渲染工程并拍存量字节（重渲染不得改动既有产物）；
/// 2. 跑**真实**标签增量（Phase 1／2 ＋十三步），并从平台库**回读**增量前后的领域实体名，
///    取差集得到真正新增的实体（不手填 `Tag`，否则又是装饰性取证）；
/// 3. 用该差集驱动 `regenerate_from_journal_with_model` 原地重渲染同一工程（旧摘要仍只取
///    Journal）；
/// 4. 对重渲染工程真跑 `cargo build`/`cargo test`（受控 Worker 真退码）与原有 GT 套件：新产物
///    `tests/tag_incremental.rs` 会被 cargo 自动发现并真执行，产物有坏就当场报红；
/// 5. 库回读：新实体仍在、增量前实体一个不少（旧数据仍存在）。
///
/// 与第 2／3 层同口径：未开 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 时只声明「不产出结论」。
#[test]
fn tag_incremental_model_drives_an_in_place_re_render_of_the_project() {
    if !real_run_enabled() {
        eprintln!(
            "GT 真实运行未开启（设 {REAL_RUN_ENV}=1）：本用例不产出「模型驱动重渲染工程可用」结论"
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = render_project(dir.path());

    // 1) 重渲染前拍存量事实：平台 Journal 摘要＋原有 GT 套件字节（模型化入口不得改动它们）。
    let functional_before =
        std::fs::read(gen_dir.join("tests/functional.rs")).expect("增量前 GT 套件应已落盘");
    let digest_before =
        phase4_generation::journal_digests(dir.path()).expect("首轮渲染应已写 Journal 主记录");
    assert!(
        !digest_before.contains_key("tests/tag_incremental.rs"),
        "默认渲染不得已有模型化产物，否则后面的「新增」就不是增量带来的"
    );

    // 2) 真实标签增量，并从库里回读增量前后实体名取差集。
    let host_dir = tempfile::tempdir().unwrap();
    let (added, evidence_snapshot) = {
        let mut e2e = GoldenProjectE2E::try_new(host_dir.path()).expect("宿主应装配成功");
        e2e.run_phase1().expect("Phase 1 应成功");
        e2e.run_phase2().expect("Phase 2 应成功");
        let domain = e2e
            .run_context()
            .require_model(DOMAIN_MODEL_TYPE)
            .expect("领域模型修订应已入库")
            .clone();
        let (head_before, before) = domain_head_in_library(&e2e, &domain);
        let phase = e2e.run_incremental().expect("上游齐备时十三步增量应成功");
        assert!(phase.success, "增量阶段应判定成功: {:?}", phase.details);
        let (head_after, after) = domain_head_in_library(&e2e, &domain);
        let added: Vec<String> = after
            .iter()
            .filter(|name| !before.contains(name))
            .cloned()
            .collect();
        // 库回读得自己看出新增：接不上模型就后面的重渲染没有模型事实可带。
        assert!(
            !added.is_empty(),
            "增量后库内领域实体应出现新增，实际 before={before:?} after={after:?}"
        );
        // 旧数据仍在：增量是追加而非替换，原有实体一个不能少。
        let lost: Vec<&String> = before.iter().filter(|name| !after.contains(name)).collect();
        assert!(lost.is_empty(), "标签增量丢掉了原有实体: {lost:?}");
        // 增量必须是追写新修订而不是就地改写，否则「旧修订仍可读」无从谈起。
        assert_ne!(
            head_before, head_after,
            "增量后库内 head 修订未变，新实体就不是真入库的模型事实"
        );
        let library_readback = serde_json::json!({
            "entities_before": before,
            "entities_after": after,
            "added": added,
            "head_revision_before": head_before,
            "head_revision_after_incremental": head_after,
        });
        (added, library_readback)
    };

    // 3) 新标签驱动原地重渲染（旧摘要仍只取 Journal 主记录）。
    let model = phase4_generation::ModelRenderInput { entities: &added };
    let re_render = phase4_generation::regenerate_from_journal_with_model(
        dir.path(),
        "p-c7-model-render",
        "e-c7-model-render",
        None,
        &model,
    )
    .expect("带新标签的原地重渲染应成功");
    assert_eq!(
        PathBuf::from(&re_render.output_dir).canonicalize().ok(),
        gen_dir.canonicalize().ok(),
        "重渲染必须落在同一个工程，而不是另起目录装作过了"
    );
    let product = gen_dir.join("tests/tag_incremental.rs");
    let product_text =
        std::fs::read_to_string(&product).expect("模型化产物必须随重渲染真实落盘到工程里");
    for name in &added {
        assert!(
            product_text.contains(&format!("\"{name}\"")),
            "库回读的新增实体 {name} 必须进入重渲染产物"
        );
    }
    assert_eq!(
        std::fs::read(gen_dir.join("tests/functional.rs")).expect("原有 GT 套件应仍在"),
        functional_before,
        "重渲染改动了原有产物字节：旧工程资产没被保护住"
    );
    // 平台 Journal 主记录口径逐条对比：既有产物一条摘要都不准变，新产物必须登记。
    let digest_after =
        phase4_generation::journal_digests(dir.path()).expect("重渲染后 Journal 应仍可回读");
    for (path, digest) in &digest_before {
        assert_eq!(
            digest_after.get(path),
            Some(digest),
            "重渲染改动了既有产物摘要：{path}"
        );
    }
    assert!(
        digest_after.contains_key("tests/tag_incremental.rs"),
        "模型化产物未进 Journal 主记录，下一轮重渲染就不认它"
    );

    // 4) 重渲染工程真跑 build/test + 原有 GT 套件（全走受控 Worker，只认真退码）。
    let backend = phase5_verification::verify_project(&gen_dir, "EXEC-C7-RENDER")
        .expect("重渲染工程的 build/test 应真实通过");
    assert_eq!(
        backend.verification_report["build_exit_code"],
        serde_json::json!(0),
        "重渲染工程 build 真退码非 0"
    );
    assert_eq!(
        backend.verification_report["test_exit_code"],
        serde_json::json!(0),
        "重渲染工程 test 真退码非 0（含被自动发现的模型化产物套件）"
    );
    assert_eq!(
        backend.verification_report["verified_scope"],
        serde_json::json!("backend-cargo-only"),
        "只跑后端维度时不得冒充全维度 VERIFIED"
    );

    let report_path = dir.path().join("gt-after-model-re-render.jsonl");
    let gt = phase5_verification::run_functional_suite(&gen_dir, "EXEC-C7-GT", &report_path)
        .expect("重渲染后应能跑原有 GT 套件");
    let observed = parse_report(&gt.report_text).unwrap_or_else(|issues| {
        panic!(
            "重渲染后 GT 观测不合法（退出码 {:?}）: {issues:?}",
            gt.exit_code
        )
    });
    let verdicts = adjudicate(&observed);
    persist_evidence(
        "model-render",
        &serde_json::json!({
            "suite": "c7-model-driven-re-render",
            "library_readback": evidence_snapshot,
            "model_product": product.display().to_string(),
            "build_exit_code": backend.verification_report["build_exit_code"],
            "test_exit_code": backend.verification_report["test_exit_code"],
            "gt_exit_code": gt.exit_code,
            "gt_execution": gt.execution,
            "case_count": observed.len(),
            "summary": summary(&verdicts),
            "table": render_table_plain(&verdicts),
        }),
    );
    assert_eq!(
        gt.exit_code,
        Some(0),
        "重渲染后 GT 真跑退出码非 0:\n{}",
        render_table_plain(&verdicts)
    );
    assert!(
        verdicts
            .iter()
            .all(|verdict| verdict.status == GtStatus::Passed),
        "重渲染后 GT 未全过:\n{}",
        render_table_plain(&verdicts)
    );
    let expected_ids: BTreeSet<String> = gt_matrix().iter().map(|row| row.gt.to_string()).collect();
    let missing: Vec<&String> = expected_ids
        .iter()
        .filter(|id| !observed.contains_key(*id))
        .collect();
    assert!(
        missing.is_empty(),
        "重渲染工程丢掉了原有 GT 观测: {missing:?}"
    );
}

/// 把判定结果落到取证目录（未设置开关时只打印，不静默丢弃）。
fn persist_evidence(name: &str, value: &serde_json::Value) {
    let Ok(dir) = std::env::var(EVIDENCE_DIR_ENV) else {
        println!("{value}");
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    let path = Path::new(&dir).join(format!("gt-verdict-{name}.json"));
    std::fs::write(&path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    eprintln!("GT 判定已落盘: {}", path.display());
}

/// 把真跑得出的逐条 GT 判定登记进平台 `execution_evidence` 表，并另开 store 只读回读。
///
/// 阶段 8 C6：真跑的 verdicts 必须真的进平台链，而不只停在磁盘。独立临时宿主建
/// `ExecutionRecord`（FK 目标）后逐条 register，再用 `SqliteStore::open` 另开实例断言回读
/// 条数 == 判定条数（只认磁盘 repo.db 的真实副作用，不以登记返回值作数）。
fn register_gt_verdicts_in_platform(run_ref: &str, verdicts: &[GtVerdict]) {
    let host_dir = tempfile::tempdir().unwrap();
    let outcome = {
        let e2e = GoldenProjectE2E::new(host_dir.path());
        e2e.persist_gt_verdicts(run_ref, verdicts)
            .expect("宿主已装配，GT 平台链登记不应失败")
    };
    let store = SqliteStore::open(host_dir.path()).expect("应能重开同一 SQLite 实例");
    let execution_id =
        ExecutionId::parse(&outcome.execution_id).expect("台账应返回合法 UUID 执行身份");
    assert!(
        modlattice_repository::ExecutionRepository::get(&store, execution_id)
            .expect("执行行读取不应报错")
            .is_some(),
        "GT 台账执行行必须已落 executions 表（FK 目标为真）"
    );
    let rows = EvidenceRepository::list_for_execution(&store, execution_id)
        .expect("按执行身份回读不应报错");
    assert_eq!(
        rows.len(),
        verdicts.len(),
        "平台回读 GT 事件条数应与真跑判定条数一致"
    );
}
