//! §十一 A5：生成工程前端维度接入受控执行（VERIFIED 全维度判定）。
//!
//! ## 这里验的是「前端真的跑过」，不是「前端文件存在」
//!
//! A5 的出口判据要求 VERIFIED 同时覆盖后端 cargo 与前端 typecheck／vitest／build／
//! playwright，且判定依据是**真实退出码**。本文件分两层：
//!
//! 1. **生成链前置（始终运行，hermetic）**：phase4 渲染出的工程必须自带前端四步所需的
//!    配置与脚本清单，缺的只有依赖安装这一项环境前置——这把「平台该做的」与「环境该
//!    有的」分清楚，而不是拿缺依赖当借口跳过前端维度。
//! 2. **前端真实执行（环境门控）**：在同一个受控根内真跑 `npx tsc --noEmit`／
//!    `npx vitest run`／`npx vite build`／`npx playwright test`，逐步核对真实退出码；
//!    并做一次**变异反证**（注入类型错误）证明判定确实读运行结果，而不是读文件存在。
//!
//! ## 未开启时不产出通过结论
//!
//! 真跑需要 node 工具链与已安装的 `frontend/node_modules`（`npm install` 要网络）。这些
//! 不属于核心门禁的 hermetic 前置，故由 `MODLATTICE_TASKFLOW_REAL_FRONTEND=1` 开启；
//! 未开启时本文件只打印一句「不产出结论」，绝不把「没跑」写成「跑过」。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use taskflow::e2e::{phase4_generation, phase5_verification};

/// 开启前端维度真实执行的环境开关。
const REAL_FRONTEND_ENV: &str = "MODLATTICE_TASKFLOW_REAL_FRONTEND";
/// 已预装 `frontend/node_modules` 的生成工程根目录（与 A4 GT 真跑同一约定）。
const GEN_DIR_ENV: &str = "MODLATTICE_TASKFLOW_GT_GEN_DIR";
/// 真跑事实落盘目录（未设置时只打印不落盘）。
const EVIDENCE_DIR_ENV: &str = "MODLATTICE_A5_EVIDENCE_DIR";

fn real_frontend_enabled() -> bool {
    std::env::var(REAL_FRONTEND_ENV).as_deref() == Ok("1")
}

/// 真跑用例共用的生成工程根目录是同一份磁盘现场，故整段串行执行。
///
/// 默认 `--test-threads` 下多个用例会在同一进程里并发跑：变异用例注入的类型错误会被
/// 同时跑的其它用例读成「前端维度失败」，看起来像门禁咬人，实际是用例互相污染。
static REAL_RUN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 取串行锁：中毒（前一个持有者 panic）也必须继续，否则一次失败会让后续真跑用例全跳过。
fn real_run_guard() -> std::sync::MutexGuard<'static, ()> {
    REAL_RUN_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 注入文件的 RAII 清理：串行锁只防并发，不防残留——断言 panic 时也必须删掉注入物，
/// 不然下一条真跑用例读到的是上一条的污染现场。
struct InjectedProbe(PathBuf);

impl Drop for InjectedProbe {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// 真跑用工程目录：渲染到 `GEN_DIR_ENV` 的父目录并核对指向一致，以复用已装依赖。
///
/// 不重渲染就拿旧目录交差等于拿过期产物取证：渲染链一旦变过，四步跑的就不是
/// 本轮生成的字节。渲染失败或目录不匹配都直接 panic，不退而求其次。
fn installed_project() -> PathBuf {
    let override_dir = std::env::var(GEN_DIR_ENV)
        .unwrap_or_else(|_| panic!("前端真跑需要 {GEN_DIR_ENV} 指向已 npm install 的生成工程"));
    let target = PathBuf::from(override_dir);
    let parent = target
        .parent()
        .unwrap_or_else(|| panic!("{GEN_DIR_ENV} 必须是生成工程根目录: {target:?}"));
    let rendered = phase4_generation::execute(parent, "p-a5", "e-a5").unwrap();
    let rendered = PathBuf::from(rendered.output_dir);
    assert_eq!(
        rendered.canonicalize().ok().as_deref(),
        target.canonicalize().ok().as_deref(),
        "渲染结果与 {GEN_DIR_ENV} 指向不一致：生成链不可信，不得拿该目录交差"
    );
    assert!(
        rendered.join("frontend/package.json").exists(),
        "渲染结果缺 frontend/package.json：生成链不可信"
    );
    // 依赖未装时在同一个受控根内真跑 `npm install`：不让取证脚本靠宿主 shell 旁路建立前提。
    if !rendered.join("frontend/node_modules").is_dir() {
        phase5_verification::install_frontend_dependencies(&rendered, "EXEC-A5-INSTALL")
            .expect("已请求前端真跑但依赖安装未成功：如实失败，不降级为跳过");
    }
    assert!(
        rendered.join("frontend/node_modules").is_dir(),
        "{GEN_DIR_ENV} 里没有 frontend/node_modules：缺前置时如实失败，不降级为跳过"
    );
    rendered
}

fn persist_evidence(name: &str, payload: &serde_json::Value) {
    let Ok(dir) = std::env::var(EVIDENCE_DIR_ENV) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        Path::new(&dir).join(format!("frontend-{name}.json")),
        serde_json::to_string_pretty(payload).unwrap(),
    )
    .unwrap();
}

/// 把 Playwright JSON 报告也留一份到取证目录：`ui_report_present=true` 只说明文件写过，
/// 而 UI 维度到底跑了多少条用例必须能从落盘报告里读出来，不能只留一个布尔。
fn persist_ui_report(ui_report: &Path) {
    let Ok(dir) = std::env::var(EVIDENCE_DIR_ENV) else {
        return;
    };
    if !ui_report.exists() {
        return;
    }
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        ui_report,
        Path::new(&dir).join("frontend-playwright-report.json"),
    )
    .unwrap();
}

// ==================== 第 1 层：生成链前置（hermetic） ====================

/// 生成链必须产出前端四步所需的配置与脚本声明，缺项只剩依赖安装。
#[test]
fn generated_project_ships_every_frontend_entry_point() {
    let dir = tempfile::tempdir().unwrap();
    let rendered = phase4_generation::execute(dir.path(), "p-a5", "e-a5").unwrap();
    let gen_dir = PathBuf::from(rendered.output_dir);
    let frontend = gen_dir.join("frontend");
    for required in [
        "package.json",
        "tsconfig.json",
        "vite.config.ts",
        "playwright.config.ts",
        "src/main.tsx",
        "tests/api.test.ts",
        "tests/taskflow.spec.ts",
    ] {
        assert!(
            frontend.join(required).exists(),
            "生成工程缺前端文件 {required}，四步无对象可跑"
        );
    }
    // 前置清单里只应剩「依赖未安装」一项：配置文件都在，四步的本地 bin 待 npm install。
    let missing = phase5_verification::frontend_prerequisites(&gen_dir);
    assert_eq!(
        missing,
        vec!["frontend/node_modules（需先 npm install）".to_string()],
        "生成链应只欠依赖安装，实际缺项: {missing:?}"
    );
}

/// 前端步骤清单与生成工程声明必须同源（漂移即抓）。
#[test]
fn frontend_step_list_matches_project_declarations() {
    let dir = tempfile::tempdir().unwrap();
    let rendered = phase4_generation::execute(dir.path(), "p-a5", "e-a5").unwrap();
    let package_text =
        std::fs::read_to_string(PathBuf::from(rendered.output_dir).join("frontend/package.json"))
            .unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&package_text).unwrap();
    let scripts = parsed["scripts"].as_object().unwrap();
    // 四步各自的承载脚本必须真在 package.json 里（模板与平台清单不得双轨）。
    for script in ["typecheck", "test", "build", "test:e2e"] {
        assert!(
            scripts.contains_key(script),
            "package.json 缺 scripts.{script}"
        );
    }
    let programs: Vec<&str> = phase5_verification::FRONTEND_STEPS
        .iter()
        .map(|(_, program, _)| *program)
        .collect();
    assert_eq!(
        programs,
        vec!["tsc", "vitest", "vite", "playwright"],
        "前端维度四步清单变更必须同步生成模板与本用例"
    );
}

/// 缺依赖时前端维度必须点名拒绝，不给任何通行结论。
///
/// 这里只打 `run_frontend_suite`：全维度入口会先触发分钟级真实 `cargo build`，属于
/// 零依赖 hermetic 单元层与真跑层各自覆盖的面，不该塞进核心门禁。
#[test]
fn frontend_suite_refuses_when_dependencies_are_not_installed() {
    let dir = tempfile::tempdir().unwrap();
    let rendered = phase4_generation::execute(dir.path(), "p-a5", "e-a5").unwrap();
    let gen_dir = PathBuf::from(rendered.output_dir);
    let err = phase5_verification::run_frontend_suite(
        &gen_dir,
        "EXEC-A5-NO-DEPS",
        &dir.path().join("ui.json"),
    )
    .expect_err("未装依赖时四步无真实事实，必须拒绝");
    let message = err.to_string();
    assert!(
        message.contains("node_modules"),
        "拒绝理由要点名缺项：{message}"
    );
    assert!(
        !message.contains("VERIFIED"),
        "拒绝不得反过来声称已验证：{message}"
    );
}

// ==================== 第 2 层：前端真实执行（环境门控） ====================

/// 真跑前端四步：逐步真实退出码必须全为 0，且 Playwright JSON 报告真产出。
#[test]
fn frontend_suite_produces_real_exit_codes_for_every_step() {
    if !real_frontend_enabled() {
        eprintln!("前端维度真跑未开启（设 {REAL_FRONTEND_ENV}=1）：本文件不产出前端通过结论");
        return;
    }
    let _serial = real_run_guard();
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = installed_project();
    let ui_report = dir.path().join("playwright-ui.json");
    let facts =
        phase5_verification::run_frontend_suite(&gen_dir, "EXEC-A5-REAL", &ui_report).unwrap();
    persist_evidence("steps", &facts);
    let steps = facts["steps"].as_array().unwrap();
    assert_eq!(
        steps.len(),
        phase5_verification::FRONTEND_STEPS.len(),
        "四步必须逐步留下事实，不得静默少跑"
    );
    for step in steps {
        assert_eq!(
            step["exit_code"],
            serde_json::json!(0),
            "{} 真实退出码非 0：{}",
            step["step"],
            serde_json::to_string_pretty(step).unwrap()
        );
        // 事实必须来自 Worker 持久化（execution_id／digest），不是只记一个布尔。
        assert!(step["execution"]["stdout_digest"].as_str().unwrap().len() >= 16);
        assert!(
            step["execution"]["execution_id"]
                .as_str()
                .unwrap()
                .contains("EXEC-A5-REAL")
        );
    }
    assert_eq!(facts["all_succeeded"], serde_json::json!(true));
    assert_eq!(
        facts["ui_report_present"],
        serde_json::json!(true),
        "Playwright JSON 报告未产出，UI 维度就没有运行事实"
    );
    persist_ui_report(&ui_report);
}

/// 变异反证：注入一个类型错误，前端维度必须失败并拉低全维度判定。
///
/// 这条证明 VERIFIED 确实读前端运行结果：若判定只读文件是否存在，一处类型错误不会
/// 改变任何结论。注入物由 `InjectedProbe` 在离开作用域时删除（panic 也不残留）。
#[test]
fn injected_type_error_breaks_the_frontend_dimension() {
    if !real_frontend_enabled() {
        eprintln!("前端维度真跑未开启（设 {REAL_FRONTEND_ENV}=1）：变异反证未执行，不产出结论");
        return;
    }
    let _serial = real_run_guard();
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = installed_project();
    let polluted_path = gen_dir.join("frontend/src/a5_mutation_probe.ts");
    let polluted = InjectedProbe(polluted_path.clone());
    std::fs::write(
        &polluted.0,
        "export const broken: number = \"not a number\";\n",
    )
    .unwrap();
    let ui_report = dir.path().join("playwright-ui.json");

    let outcome = phase5_verification::run_frontend_suite(&gen_dir, "EXEC-A5-MUTANT", &ui_report);
    let facts = match outcome {
        Ok(facts) => facts,
        Err(error) => panic!("受控执行本身应成功，失败的是用例步骤：{error}"),
    };
    persist_evidence("mutant", &facts);
    drop(polluted);
    assert!(
        !polluted_path.exists(),
        "注入文件必须清理，不得污染生成工程"
    );

    assert_eq!(
        facts["all_succeeded"],
        serde_json::json!(false),
        "类型错误必须让前端维度失败：{}",
        serde_json::to_string_pretty(&facts["steps"]).unwrap()
    );
    let typecheck = facts["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|step| step["step"] == "frontend-typecheck")
        .unwrap();
    assert_eq!(typecheck["succeeded"], serde_json::json!(false));
    assert_ne!(typecheck["exit_code"], serde_json::json!(0));
}

/// 全维度入口真跑：后端 cargo 与前端四步都过才产出 VERIFIED，且报告标全维度 scope。
#[test]
fn full_dimension_verified_requires_backend_and_frontend_together() {
    if !real_frontend_enabled() {
        eprintln!("全维度真跑未开启（设 {REAL_FRONTEND_ENV}=1）：不产出 VERIFIED 结论");
        return;
    }
    let _serial = real_run_guard();
    let dir = tempfile::tempdir().unwrap();
    let gen_dir = installed_project();
    let ui_report = dir.path().join("playwright-ui.json");
    let result =
        phase5_verification::verify_generated_project(&gen_dir, "EXEC-A5-FULL", &ui_report)
            .expect("已装前置且后端可构建时，全维度入口应按真实退出码给出结论");
    persist_evidence("full", &result.verification_report);
    persist_evidence("full-baseline", &result.project_baseline);
    assert_eq!(result.verification_report["status"], "VERIFIED");
    assert_eq!(
        result.verification_report["verified_scope"], "backend-cargo-and-frontend",
        "全维度入口必须自报 scope，与后端单维度入口区分开"
    );
    assert_eq!(
        result.build_test_results["frontend"]["all_succeeded"],
        serde_json::json!(true),
        "全维度 VERIFIED 必须携带通过的前端四步事实"
    );
    assert_eq!(
        result.project_baseline["verified_scope"],
        "backend-cargo-and-frontend"
    );
    let digests = result.project_baseline["frontend_stdout_digests"]
        .as_array()
        .unwrap();
    assert_eq!(
        digests.len(),
        phase5_verification::FRONTEND_STEPS.len(),
        "Project Baseline 要留下逐步 stdout 摘要，否则前端维度不可复核"
    );
}
