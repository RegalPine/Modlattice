//! Phase 5: 工程验证（BASE-04 §9.5，完整 P0 收口 B09 §6）。
//!
//! ## 真实构建，而非「文件存在冒充 VERIFIED」
//!
//! 本阶段用 [`modlattice_runtime::worker`] 的受控执行底座**真正拉起外部 cargo 进程**做
//! Build／Test，并把命令、工具版本、退出码、墙钟耗时、stdout／stderr 摘要与截断标记、
//! execution_id 落成 [`modlattice_runtime::worker::BuildTestEvidence`] 事实。判定 VERIFIED 的**唯一依据是真实退出码**
//! （[`modlattice_runtime::worker::BuildTestEvidence::succeeded`]）——产物文件是否存在绝不参与成功判定。
//!
//! ## 为什么默认门禁仍 fail-closed（诚实边界）
//!
//! TaskFlow 生成工程带 axum／tokio／rusqlite(bundled)／reqwest 等外部依赖，真实全量
//! `cargo build` 需要网络且耗时数分钟，不能塞进本地核心门禁。故：
//! - **始终**通过 Worker 真跑一次 `cargo --version` 工具链探针（快、hermetic），证明执行底座
//!   与「按退出码判定」链路是活的；
//! - 仅当显式设置 `MODLATTICE_TASKFLOW_REAL_BUILD=1`（具备网络／工具链的环境，M8／B12 验收）
//!   才对生成工程跑真实 `cargo build`／`cargo test`，并以真实退出码决定 VERIFIED；
//! - 未开启真实构建时**诚实拒绝**产出 GP-E14~E16，绝不因文件已生成就冒充构建通过。
//!
//! 无论是否开启，构建／测试**失败都不可能**产出 VERIFIED 或 Project Baseline。
//!
//! ## GT 真实执行入口（§十一 A4）
//!
//! [`run_functional_suite`] 与 [`run_browser_suite`] 用同一个受控 Worker 真跑生成工程的
//! 业务测试（`cargo test --test functional`）与浏览器端到端（`npx playwright test`），并把
//! 机器可读报告（GT 观测 JSONL／Playwright JSON）**落盘回收**：Worker 证据只保留 stdout
//! 摘要与截断标记、不含正文，因此逐条运行事实必须由被测工程自己写出，平台读文件判定。
//!
//! ## 前端维度纳入 VERIFIED（§十一 A5）
//!
//! [`verify_generated_project`] 是全维度入口：后端 `cargo build`／`cargo test` 之外，还必须在
//! 同一个受控根内真跑前端四步 `npx tsc --noEmit`／`npx vitest run`／`npx vite build`／
//! `npx playwright test`，**八类真实退出码全为 0** 才判 VERIFIED。[`verify_project`] 保留为
//! 后端单维度入口，其报告显式标 `verified_scope = "backend-cargo-only"`，防止被误读成全维度
//! VERIFIED。前端前置（package.json／node_modules／各本地 bin／配置文件）缺失时点名拒绝，
//! 绝不因「后端过了」就宣布整个工程已验证。

use std::path::{Path, PathBuf};

use modlattice_runtime::worker::command_policy::EnvPolicy;
use modlattice_runtime::worker::local_process::LocalWorker;
use modlattice_runtime::worker::process::CancelToken;
use modlattice_runtime::worker::{
    AllowedProgram, CommandPolicy, Invocation, ProgramId, ResourceLimits,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::gt_report::{GT_REPORT_ENV, UI_REPORT_ENV};

/// 开启真实全量构建／测试的环境开关（网络 + 工具链，M8／B12 环境设置）。
pub const REAL_BUILD_ENV: &str = "MODLATTICE_TASKFLOW_REAL_BUILD";

#[derive(Debug, Serialize, Deserialize)]
pub struct Phase5Result {
    pub build_test_results: serde_json::Value,
    pub verification_report: serde_json::Value,
    pub project_baseline: serde_json::Value,
}

/// 一次真实 Worker 执行的持久化事实（命令／退出码／耗时／摘要／截断标记／execution_id）。
fn evidence_json(e: &modlattice_runtime::worker::BuildTestEvidence) -> serde_json::Value {
    json!({
        "execution_id": e.execution_id,
        "program": e.program,
        "args": e.args,
        "exit_code": e.exit_code,
        "terminated_by": e.terminated_by,
        "elapsed_ms": e.elapsed_ms,
        "timed_out": e.timed_out,
        "cancelled": e.cancelled,
        "succeeded": e.succeeded(),
        "stdout_digest": e.stdout.digest.to_hex(),
        "stdout_captured_bytes": e.stdout.captured_bytes,
        "stdout_total_bytes": e.stdout.total_bytes,
        "stdout_truncated": e.stdout.truncated,
        "stderr_digest": e.stderr.digest.to_hex(),
        "stderr_truncated": e.stderr.truncated,
        "tool_version_digest": e.tool_version_digest.map(|d| d.to_hex()),
    })
}

/// 以生成工程目录为受控根，装配只放开构建／测试类子命令的 Local Worker。
// "cargo" 为编译期合法裸名，expect 不可能是真失败。
#[allow(clippy::expect_used)]
fn worker_for(gen_dir: &Path) -> LocalWorker {
    let policy = CommandPolicy::new(
        gen_dir,
        vec![modlattice_runtime::worker::AllowedProgram::new(
            modlattice_runtime::worker::ProgramId::new("cargo").expect("cargo 合法裸名"),
            ["build", "test", "check", "--version", "-V"],
        )],
        EnvPolicy::new([
            "PATH",
            "HOME",
            "LANG",
            "LC_ALL",
            "CARGO_HOME",
            "RUSTUP_HOME",
        ]),
    );
    // 真实构建（含编译依赖）放宽超时；日志上限与树回收仍由默认策略兜底。
    let limits = ResourceLimits {
        timeout: std::time::Duration::from_secs(1800),
        ..ResourceLimits::default()
    };
    LocalWorker::new(policy, limits)
}

/// 从当前进程环境取白名单变量（策略随后再次过滤，密钥类绝不进入子进程）。
fn child_env() -> Vec<(String, String)> {
    base_env_keys()
        .into_iter()
        .filter_map(|key| {
            std::env::var(key)
                .ok()
                .map(|value| (key.to_string(), value))
        })
        .collect()
}

/// 受控执行透传的基础环境变量（构建与测试共用）。
fn base_env_keys() -> [&'static str; 6] {
    [
        "PATH",
        "HOME",
        "LANG",
        "LC_ALL",
        "CARGO_HOME",
        "RUSTUP_HOME",
    ]
}

/// 在 `gen_dir` 内以 Worker 真实跑一次 cargo 子命令并返回持久化证据。
fn run_cargo(
    worker: &LocalWorker,
    execution_id: &str,
    step: &str,
    args: &[&str],
) -> Result<modlattice_runtime::worker::BuildTestEvidence, Box<dyn std::error::Error>> {
    run_program(
        worker,
        execution_id,
        step,
        "cargo",
        args,
        gen_cwd(worker, step)?,
        child_env(),
    )
}

/// 以受控 Worker 真跑一条命令：程序名、参数、cwd、环境都过 [`CommandPolicy`]。
fn run_program(
    worker: &LocalWorker,
    execution_id: &str,
    step: &str,
    program: &str,
    args: &[&str],
    cwd: PathBuf,
    env: Vec<(String, String)>,
) -> Result<modlattice_runtime::worker::BuildTestEvidence, Box<dyn std::error::Error>> {
    let invocation = Invocation {
        program: program.to_string(),
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd,
        env,
    };
    let evidence = worker
        .execute(
            &format!("{execution_id}:{step}"),
            &invocation,
            &CancelToken::new(),
        )
        .map_err(|error| std::io::Error::other(format!("{step} 受控执行失败: {error}")))?;
    Ok(evidence)
}

/// 受控根目录（生成工程目录）：策略已把它收敛为绝对路径，这里取回作为 cwd。
fn gen_cwd(
    worker: &LocalWorker,
    _step: &str,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let root = worker.work_root().to_path_buf();
    if !root.join("Cargo.toml").exists() {
        return Err(std::io::Error::other(format!(
            "受控根缺少 Cargo.toml，无法在其内构建：{}",
            root.display()
        ))
        .into());
    }
    Ok(root)
}

/// 真实执行工具链探针（始终运行）：证明「按真实退出码判定」的执行链路是活的。
fn run_probe(
    gen_dir: &Path,
    execution_id: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let worker = worker_for(gen_dir);
    let probe = run_cargo(&worker, execution_id, "toolchain-probe", &["--version"])?;
    if !probe.succeeded() {
        return Err(std::io::Error::other(format!(
            "工具链探针真实执行未成功（退出码 {:?}）：拒绝冒充 VERIFIED",
            probe.exit_code
        ))
        .into());
    }
    Ok(evidence_json(&probe))
}

/// 对生成工程真实跑 Build + Test 并据退出码决定 VERIFIED（仅在真实构建开启时调用）。
fn run_build_and_test(
    gen_dir: &Path,
    execution_id: &str,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    let worker = worker_for(gen_dir);
    let probe = run_cargo(&worker, execution_id, "toolchain-probe", &["--version"])?;
    let build = run_cargo(&worker, execution_id, "build", &["build", "--offline"])?;
    let verified = probe.succeeded() && build.succeeded();
    // 仅当构建真实成功才跑测试；否则不得用「测试也没跑」冒充测过。
    let test = if build.succeeded() {
        Some(run_cargo(
            &worker,
            execution_id,
            "test",
            &["test", "--offline"],
        )?)
    } else {
        None
    };
    let test_verified = test.as_ref().is_none_or(|t| t.succeeded());

    let build_test_results = json!({
        "toolchain_probe": evidence_json(&probe),
        "build": evidence_json(&build),
        "test": test.as_ref().map(evidence_json),
        "execution_id": execution_id,
    });
    if !verified || !test_verified {
        // 真实 cargo 失败：绝不产出 VERIFIED／baseline。
        return Err(std::io::Error::other(format!(
            "真实 cargo Build/Test 未通过（build 退出码 {:?}，test {:?}）：不产出 VERIFIED 或 Project Baseline",
            build.exit_code,
            test.as_ref().and_then(|t| t.exit_code),
        ))
        .into());
    }

    let verification_report = json!({
        "status": "VERIFIED",
        // 后端单维度标签：全维度 VERIFIED 只能由 verify_generated_project 给出。
        "verified_scope": "backend-cargo-only",
        "basis": "worker real exit codes (not file existence)",
        "build_exit_code": build.exit_code,
        "test_exit_code": test.as_ref().and_then(|t| t.exit_code),
        "build_digest": build.stdout.digest.to_hex(),
        "elapsed_ms": build.elapsed_ms + test.as_ref().map_or(0, |t| t.elapsed_ms),
    });
    let project_baseline = json!({
        "kind": "project-baseline-candidate",
        "execution_id": execution_id,
        "frozen_only_after_verified": true,
        "build_test_results_digest": {
            "build_stdout": build.stdout.digest.to_hex(),
            "build_stderr": build.stderr.digest.to_hex(),
            "test_stdout": test.as_ref().map(|t| t.stdout.digest.to_hex()),
        },
    });
    Ok(Phase5Result {
        build_test_results,
        verification_report,
        project_baseline,
    })
}

pub fn execute(
    data_dir: &Path,
    project_id: &str,
    execution_id: &str,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    execute_with(data_dir, project_id, execution_id, real_build_enabled())
}

/// 是否开启真实全量构建／测试（由环境控制，读操作安全）。
#[must_use]
pub fn real_build_enabled() -> bool {
    std::env::var(REAL_BUILD_ENV).as_deref() == Ok("1")
}

/// 显式传入 `real_build` 的确定性入口：供编排与测试分别走「真构建」与「诚实拒绝」两分支。
pub fn execute_with(
    data_dir: &Path,
    _project_id: &str,
    execution_id: &str,
    real_build: bool,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    let gen_dir = data_dir.join("generated-taskflow");
    if !gen_dir.join("Cargo.toml").exists() {
        return Err(std::io::Error::other("生成工程缺失，Phase 5 无工程可验证").into());
    }
    // 始终真跑工具链探针：这是真实执行底座 + 按退出码判定的活证据。
    let probe = run_probe(&gen_dir, execution_id)?;

    if !real_build {
        // 诚实 fail-closed：未开启真实构建（网络 + 耗时）时，绝不因文件已生成而产出 VERIFIED。
        let _ = probe;
        return Err(std::io::Error::other(
            "真实 Worker Build/Test 尚未开启（设 MODLATTICE_TASKFLOW_REAL_BUILD=1 并提供网络/工具链）；不能用文件存在冒充 VERIFIED",
        )
        .into());
    }
    // §十一 A5：真实分支走全维度入口（后端 cargo + 前端 typecheck/vitest/build/playwright）。
    // §十一 A6：前端四步的前提（node_modules）也由受控底座建立，而不是要取证脚本走旁路。
    // 安装失败不回退成「跳过前端」——缺前提时 verify_generated_project 仍会拒绝 VERIFIED，
    // 这里只是把拒绝理由从「前提缺失」换成一条带真实退出码的执行事实。
    let frontend_install = install_frontend_dependencies(&gen_dir, execution_id)?;
    let mut result = verify_generated_project(
        &gen_dir,
        execution_id,
        &data_dir.join("reports").join("playwright-ui.json"),
    )?;
    result
        .verification_report
        .as_object_mut()
        .ok_or_else(|| {
            std::io::Error::other("verification_report 非对象，无法登记前端依赖安装事实")
        })?
        .insert("frontend_dependency_install".to_string(), frontend_install);
    Ok(result)
}

/// 供集成测试直接调用的 hermetic 入口：在给定（可零依赖）工程目录上真实跑 Build/Test。
///
/// 注意：这只覆盖**后端 cargo 维度**，报告里的 `verified_scope` 恒为
/// `backend-cargo-only`。需要「后端 + 前端全维度」判定时用 [`verify_generated_project`]。
pub fn verify_project(
    gen_dir: &Path,
    execution_id: &str,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    run_build_and_test(gen_dir, execution_id)
}

/// 前端维度必须真跑的四步：`(步骤名, npx 子命令, 其余参数)`。
///
/// `CommandPolicy` 只校验首参是否在登记子命令内，因此可放行面被固定为这四个子命令，
/// 而不是笼统放开整个 `npx`（那等价于放开任意 npm 脚本）。
pub const FRONTEND_STEPS: &[(&str, &str, &[&str])] = &[
    ("frontend-typecheck", "tsc", &["--noEmit"]),
    ("frontend-unit", "vitest", &["run"]),
    ("frontend-build", "vite", &["build"]),
    ("frontend-e2e", "playwright", &["test", "--reporter=json"]),
];

/// 真跑前端维度的环境开关（需要 node 工具链与已安装的 node_modules）。
pub const REAL_FRONTEND_ENV: &str = "MODLATTICE_TASKFLOW_REAL_FRONTEND";

/// 前端维度缺哪些前置：返回缺失项清单，空表示四步都有真实可执行前提。
///
/// 逐项点名而不是笼统报「前置不足」：取证时要能看出是没装依赖还是没生成配置。
#[must_use]
pub fn frontend_prerequisites(gen_dir: &Path) -> Vec<String> {
    let frontend = gen_dir.join("frontend");
    let mut missing = Vec::new();
    if !frontend.join("package.json").exists() {
        missing.push("frontend/package.json".to_string());
    }
    let bins = frontend.join("node_modules/.bin");
    if !frontend.join("node_modules").is_dir() {
        missing.push("frontend/node_modules（需先 npm install）".to_string());
    } else {
        for (_, program, _) in FRONTEND_STEPS {
            if !bins.join(*program).exists() {
                missing.push(format!("frontend/node_modules/.bin/{program}"));
            }
        }
    }
    for config in ["tsconfig.json", "vite.config.ts", "playwright.config.ts"] {
        if !frontend.join(config).exists() {
            missing.push(format!("frontend/{config}"));
        }
    }
    missing
}

/// 前端专用 Worker：以生成工程目录为受控根，`npx` 只放开四步子命令。
///
/// `cargo run` 仍登记在内，因为 Playwright 的 webServer 需要拉起后端可执行文件。
fn worker_for_frontend(gen_dir: &Path) -> LocalWorker {
    // "npx" 为编译期合法裸名，expect 不可能是真失败。
    #[allow(clippy::expect_used)]
    let npx = ProgramId::new("npx").expect("npx 合法裸名");
    let policy = CommandPolicy::new(
        gen_dir,
        vec![
            cargo_allowed_program(["build", "run", "--version", "-V"]),
            AllowedProgram::new(npx, FRONTEND_STEPS.iter().map(|(_, program, _)| *program)),
        ],
        EnvPolicy::new(base_env_keys().into_iter().chain([
            UI_REPORT_ENV,
            "TMPDIR",
            "SHELL",
            "NODE_OPTIONS",
        ])),
    );
    LocalWorker::new(policy, generous_limits())
}

/// 前端步骤透传的环境：基础白名单 + node 运行变量 + Playwright JSON 报告落点。
fn frontend_child_env(ui_report_path: &Path) -> Vec<(String, String)> {
    base_env_keys()
        .into_iter()
        .chain(["TMPDIR", "SHELL", "NODE_OPTIONS"])
        .filter_map(|key| {
            std::env::var(key)
                .ok()
                .map(|value| (key.to_string(), value))
        })
        .chain(std::iter::once((
            UI_REPORT_ENV.to_string(),
            ui_report_path.display().to_string(),
        )))
        .collect()
}

/// 取证前置：在同一个受控根内真跑 `npm install`，而不是走宿主 shell 旁路。
///
/// 它**不参与** VERIFIED 判定，只是让「前端四步能真跑」这个前提也由平台执行底座建立：
/// 否则取证脚本会变成一个不受策略约束的旁路入口。`npm` 只放开安装类子命令。
///
/// # Errors
///
/// 缺 package.json、受控执行失败或退出码非 0 时上抛（带真实退出码）。
pub fn install_frontend_dependencies(
    gen_dir: &Path,
    execution_id: &str,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let frontend = gen_dir.join("frontend");
    if !frontend.join("package.json").exists() {
        return Err(std::io::Error::other(format!(
            "生成工程缺少 frontend/package.json，无依赖清单可装：{}",
            gen_dir.display()
        ))
        .into());
    }
    // "npm" 为编译期合法裸名，expect 不可能是真失败。
    #[allow(clippy::expect_used)]
    let npm = ProgramId::new("npm").expect("npm 合法裸名");
    let policy = CommandPolicy::new(
        gen_dir,
        vec![AllowedProgram::new(npm, ["install", "ci"])],
        EnvPolicy::new(
            base_env_keys()
                .into_iter()
                .chain(["TMPDIR", "SHELL", "NODE_OPTIONS"]),
        ),
    );
    let worker = LocalWorker::new(policy, generous_limits());
    let evidence = run_program(
        &worker,
        execution_id,
        "frontend-install",
        "npm",
        &["install", "--no-audit", "--no-fund"],
        frontend,
        child_env(),
    )?;
    if !evidence.succeeded() {
        return Err(std::io::Error::other(format!(
            "前端依赖安装未通过（退出码 {:?}）：四步无法取得真实事实",
            evidence.exit_code
        ))
        .into());
    }
    Ok(evidence_json(&evidence))
}

/// 真跑前端四步并返回逐步真实退出码事实（不论成败都跑完，缺前置直接点名拒绝）。
///
/// # Errors
///
/// 前置缺失、受控执行本身失败（策略拒绝／超时）时上抛。单步退出码非 0 **不是**错误：
/// 它作为 `all_succeeded = false` 的完整事实返回，由全维度入口据此拒绝 VERIFIED。
pub fn run_frontend_suite(
    gen_dir: &Path,
    execution_id: &str,
    ui_report_path: &Path,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let missing = frontend_prerequisites(gen_dir);
    if !missing.is_empty() {
        return Err(std::io::Error::other(format!(
            "生成工程前端前置缺失（{}），{}：拒绝凭猜测判定前端维度通过",
            missing.join("、"),
            gen_dir.display()
        ))
        .into());
    }
    let worker = worker_for_frontend(gen_dir);
    let cwd = gen_dir.join("frontend");
    prepare_report(ui_report_path)?;
    let mut steps = Vec::new();
    let mut all_ok = true;
    for (step, program, args) in FRONTEND_STEPS {
        let argv = std::iter::once(*program).chain(args.iter().copied());
        let evidence = run_program(
            &worker,
            execution_id,
            step,
            "npx",
            &argv.clone().collect::<Vec<_>>(),
            cwd.clone(),
            frontend_child_env(ui_report_path),
        )?;
        let ok = evidence.succeeded();
        all_ok &= ok;
        steps.push(json!({
            "step": step,
            "command": format!("npx {}", argv.collect::<Vec<_>>().join(" ")),
            "exit_code": evidence.exit_code,
            "succeeded": ok,
            "elapsed_ms": evidence.elapsed_ms,
            "execution": evidence_json(&evidence),
        }));
    }
    Ok(json!({
        "scope": "frontend",
        "basis": "worker real exit codes (not file existence)",
        "steps": steps,
        "steps_expected": FRONTEND_STEPS.len(),
        "all_succeeded": all_ok,
        "ui_report_path": ui_report_path.display().to_string(),
        "ui_report_present": ui_report_path.exists(),
    }))
}

/// §十一 A5 全维度 VERIFIED 入口：后端 cargo Build/Test + 前端四步**全部**真实退出码为 0。
///
/// 任一维度未过（含前端缺前置）都不产出 VERIFIED／Project Baseline。报告保持后端平面
/// 字段不变，另附 `frontend` 段，便于既有证据读取方继续按原路径取 build/test 事实。
///
/// # Errors
///
/// 后端或前端任一维度真实失败时上抛，错误里带上可核对的退出码。
pub fn verify_generated_project(
    gen_dir: &Path,
    execution_id: &str,
    ui_report_path: &Path,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    let backend = run_build_and_test(gen_dir, execution_id)?;
    let frontend = run_frontend_suite(gen_dir, execution_id, ui_report_path)?;
    if frontend["all_succeeded"] != json!(true) {
        let failed: Vec<String> = frontend["steps"]
            .as_array()
            .map(|steps| {
                steps
                    .iter()
                    .filter(|s| s["succeeded"] != json!(true))
                    .map(|s| format!("{} 退出码 {:?}", s["step"], s["exit_code"]))
                    .collect()
            })
            .unwrap_or_default();
        return Err(std::io::Error::other(format!(
            "前端受控执行未全部通过（{}）：不产出 VERIFIED 或 Project Baseline",
            failed.join("；")
        ))
        .into());
    }
    let frontend_digests: Vec<serde_json::Value> = frontend["steps"]
        .as_array()
        .map(|steps| {
            steps
                .iter()
                .map(|s| {
                    json!({
                        "step": s["step"],
                        "stdout_digest": s["execution"]["stdout_digest"],
                        "elapsed_ms": s["elapsed_ms"],
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let frontend_elapsed_ms: u64 = frontend["steps"]
        .as_array()
        .map(|steps| steps.iter().filter_map(|s| s["elapsed_ms"].as_u64()).sum())
        .unwrap_or(0);

    let mut build_test_results = backend.build_test_results.clone();
    build_test_results["frontend"] = frontend.clone();
    let verification_report = json!({
        "status": "VERIFIED",
        "verified_scope": "backend-cargo-and-frontend",
        "basis": "worker real exit codes for cargo build/test + npx tsc/vitest/vite/playwright",
        "build_exit_code": backend.verification_report["build_exit_code"],
        "test_exit_code": backend.verification_report["test_exit_code"],
        "build_digest": backend.verification_report["build_digest"],
        "frontend": frontend,
        "elapsed_ms": backend.verification_report["elapsed_ms"]
            .as_u64()
            .unwrap_or(0)
            + frontend_elapsed_ms,
    });
    let project_baseline = json!({
        "kind": "project-baseline-candidate",
        "execution_id": execution_id,
        "frozen_only_after_verified": true,
        "verified_scope": "backend-cargo-and-frontend",
        "build_test_results_digest": backend.project_baseline["build_test_results_digest"],
        "frontend_stdout_digests": frontend_digests,
    });
    Ok(Phase5Result {
        build_test_results,
        verification_report,
        project_baseline,
    })
}

/// 一次 GT 真实执行的结果：Worker 持久化证据 + 落盘报告原文。
///
/// `succeeded` 为假的常见原因是生成工程里有用例断言失败（panic），此时对应 GT 在报告里
/// **没有记录**——上层会把它判成 `NOT_EXECUTED` 而不是「跑挂了也算过」。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealRunEvidence {
    /// 受控执行 ID（`{execution_id}:{step}`）。
    pub execution_ref: String,
    /// 步骤名（`gt-functional`／`gt-browser`）。
    pub step: String,
    /// 真实退出码（None 表示被信号终止）。
    pub exit_code: Option<i32>,
    /// 是否按退出码判定为成功。
    pub succeeded: bool,
    /// Worker 持久化事实（digest／耗时／截断标记，不含正文）。
    pub execution: serde_json::Value,
    /// 报告落盘路径。
    pub report_path: String,
    /// 报告是否真的产出。
    pub report_present: bool,
    /// 报告原文（缺文件时为空串）。
    pub report_text: String,
}

/// GT 业务测试专用 Worker：只额外放开 [`GT_REPORT_ENV`] 一个环境变量。
fn worker_for_cargo_test(gen_dir: &Path) -> LocalWorker {
    let policy = CommandPolicy::new(
        gen_dir,
        vec![cargo_allowed_program([
            "build",
            "test",
            "check",
            "--version",
            "-V",
        ])],
        EnvPolicy::new(base_env_keys().into_iter().chain([GT_REPORT_ENV])),
    );
    LocalWorker::new(policy, generous_limits())
}

/// 浏览器端到端专用 Worker：额外放开 [`UI_REPORT_ENV`]，并登记 `npx playwright`。
fn worker_for_browser(gen_dir: &Path) -> LocalWorker {
    // "npx" 为编译期合法裸名，expect 不可能是真失败。
    #[allow(clippy::expect_used)]
    let npx = ProgramId::new("npx").expect("npx 合法裸名");
    let policy = CommandPolicy::new(
        gen_dir,
        vec![
            cargo_allowed_program(["build", "run", "--version", "-V"]),
            AllowedProgram::new(npx, ["playwright"]),
        ],
        EnvPolicy::new(base_env_keys().into_iter().chain([
            UI_REPORT_ENV,
            "TMPDIR",
            "SHELL",
            "NODE_OPTIONS",
        ])),
    );
    LocalWorker::new(policy, generous_limits())
}

// "cargo" 为编译期合法裸名，expect 不可能是真失败。
#[allow(clippy::expect_used)]
fn cargo_allowed_program(
    subcommands: impl IntoIterator<Item = impl Into<String>>,
) -> AllowedProgram {
    AllowedProgram::new(
        ProgramId::new("cargo").expect("cargo 合法裸名"),
        subcommands,
    )
}

/// GT 真跑的超时（含首次编译依赖与浏览器拉起）。
fn generous_limits() -> ResourceLimits {
    ResourceLimits {
        timeout: std::time::Duration::from_secs(1800),
        ..ResourceLimits::default()
    }
}

/// 准备干净的报告文件：删除旧内容并把父目录建好，避免上一轮残留被当成本轮事实。
fn prepare_report(report_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = report_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match std::fs::remove_file(report_path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(std::io::Error::other(format!("GT 报告无法清理: {error}")).into()),
    }
    Ok(())
}

/// 真跑生成工程的 GT 业务套件（`cargo test --offline --test functional`）。
///
/// 只注入 [`GT_REPORT_ENV`]：观测值由生成工程自己产生，平台不参与业务断言。
/// `--test-threads=1` 保证逐条 JSONL 不交错。
pub fn run_functional_suite(
    gen_dir: &Path,
    execution_id: &str,
    report_path: &Path,
) -> Result<RealRunEvidence, Box<dyn std::error::Error>> {
    prepare_report(report_path)?;
    let worker = worker_for_cargo_test(gen_dir);
    let mut env = child_env();
    env.push((GT_REPORT_ENV.to_string(), report_path.display().to_string()));
    let evidence = run_program(
        &worker,
        execution_id,
        "gt-functional",
        "cargo",
        &[
            "test",
            "--offline",
            "--test",
            "functional",
            "--",
            "--test-threads=1",
        ],
        gen_cwd(&worker, "gt-functional")?,
        env,
    )?;
    Ok(collect(
        "gt-functional",
        execution_id,
        &evidence,
        report_path,
    ))
}

/// 浏览器端到端前置是否齐备（缺依赖时上层如实报 `NOT_EXECUTED`，不降级为通过）。
#[must_use]
pub fn browser_suite_available(gen_dir: &Path) -> bool {
    let frontend = gen_dir.join("frontend");
    frontend.join("playwright.config.ts").exists()
        && frontend.join("node_modules/@playwright/test").exists()
}

/// 真跑生成工程的浏览器端到端（`npx playwright test`）并回收 Playwright JSON 报告。
pub fn run_browser_suite(
    gen_dir: &Path,
    execution_id: &str,
    report_path: &Path,
) -> Result<RealRunEvidence, Box<dyn std::error::Error>> {
    if !browser_suite_available(gen_dir) {
        return Err(std::io::Error::other(format!(
            "生成工程缺少 Playwright 前置（frontend/playwright.config.ts 或 node_modules）：{}",
            gen_dir.display()
        ))
        .into());
    }
    prepare_report(report_path)?;
    let worker = worker_for_browser(gen_dir);
    let mut env = child_env();
    env.push((UI_REPORT_ENV.to_string(), report_path.display().to_string()));
    let evidence = run_program(
        &worker,
        execution_id,
        "gt-browser",
        "npx",
        &["playwright", "test", "--reporter=json"],
        gen_dir.join("frontend"),
        env,
    )?;
    Ok(collect("gt-browser", execution_id, &evidence, report_path))
}

/// 把一次 Worker 执行与报告文件汇总为 [`RealRunEvidence`]。
fn collect(
    step: &str,
    execution_id: &str,
    evidence: &modlattice_runtime::worker::BuildTestEvidence,
    report_path: &Path,
) -> RealRunEvidence {
    let report_text = std::fs::read_to_string(report_path).unwrap_or_default();
    RealRunEvidence {
        execution_ref: format!("{execution_id}:{step}"),
        step: step.to_string(),
        exit_code: evidence.exit_code,
        succeeded: evidence.succeeded(),
        execution: evidence_json(evidence),
        report_path: report_path.display().to_string(),
        report_present: report_path.exists(),
        report_text,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 造一个**零依赖** cargo 工程：`cargo build --offline` 无需网络即可真实成功。
    fn hermetic_crate(dir: &Path, main_body: &str) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"gp-hermetic\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/main.rs"), main_body).unwrap();
    }

    #[test]
    fn phase5_rejects_files_without_real_build_enabled() {
        let dir = tempfile::tempdir().unwrap();
        // 先运行 phase4 生成文件（文件存在，但默认门禁不开真实构建）。
        crate::e2e::phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
        // 默认（未开真实构建）→ 确定性走诚实拒绝分支（不受环境干扰）。
        let error = execute_with(dir.path(), "p1", "e1", false).unwrap_err();
        assert!(
            error.to_string().contains("VERIFIED"),
            "拒绝理由应明确指向不冒充 VERIFIED：{error}"
        );
        assert!(!dir.path().join("evidence/GP-E16.json").exists());
    }

    #[test]
    fn phase5_real_hermetic_build_produces_verified_evidence() {
        // hermetic 正例：零依赖工程真实 `cargo build --offline` 成功 → 据真实退出码产出 VERIFIED。
        let dir = tempfile::tempdir().unwrap();
        hermetic_crate(dir.path(), "fn main() {}\n");
        let result = verify_project(dir.path(), "exec-hermetic").unwrap();
        assert_eq!(result.verification_report["status"], "VERIFIED");
        // build 证据带真实退出码 0、digest、elapsed、execution_id（非文件存在）。
        let build = &result.build_test_results["build"];
        assert_eq!(build["exit_code"], 0);
        assert_eq!(build["succeeded"], true);
        assert!(build["stdout_digest"].as_str().unwrap().len() >= 16);
        assert_eq!(result.build_test_results["execution_id"], "exec-hermetic");
    }

    #[test]
    fn phase5_real_build_failure_does_not_fabricate_verified() {
        // hermetic 负例：源码编译不过 → 真实 cargo 退出码非 0 → 绝不产出 VERIFIED／baseline。
        let dir = tempfile::tempdir().unwrap();
        hermetic_crate(dir.path(), "this is not Rust\n");
        let err = verify_project(dir.path(), "exec-bad").unwrap_err();
        assert!(err.to_string().contains("VERIFIED"), "{err}");
    }

    #[test]
    fn phase5_does_not_fabricate_baseline_after_build_failure() {
        // 默认（未开真实构建）：即使 phase4 已生成文件且源码被改坏，也必须诚实拒绝，
        // 绝不在门禁里对带网络依赖的重工程触发分钟级真实构建。
        let dir = tempfile::tempdir().unwrap();
        crate::e2e::phase4_generation::execute(dir.path(), "p1", "e1").unwrap();
        std::fs::write(
            dir.path().join("generated-taskflow/src/main.rs"),
            "this is not Rust",
        )
        .unwrap();
        assert!(execute_with(dir.path(), "p1", "e1", false).is_err());
        assert!(!dir.path().join("evidence/GP-E16.json").exists());
    }

    #[test]
    fn phase5_backend_only_entry_is_labelled_as_not_full_dimension() {
        // 全维度 VERIFIED 只能来自主入口：后端单维度入口必须把 scope 写进报告，
        // 否则一份「只跑了 cargo」的证据会被下游读成工程已整体验证。
        let dir = tempfile::tempdir().unwrap();
        hermetic_crate(dir.path(), "fn main() {}\n");
        let result = verify_project(dir.path(), "exec-backend-only").unwrap();
        assert_eq!(result.verification_report["status"], "VERIFIED");
        assert_eq!(
            result.verification_report["verified_scope"], "backend-cargo-only",
            "后端单维度入口必须自报 scope"
        );
        assert!(
            result.build_test_results.get("frontend").is_none(),
            "后端入口不得携带前端维度事实"
        );
    }

    #[test]
    fn phase5_full_dimension_refuses_verdict_when_frontend_absent() {
        // 后端 hermetic 全过，但工程没有 frontend 目录：全维度入口必须拒绝而不是降级成
        // backend-cargo-only VERIFIED。
        let dir = tempfile::tempdir().unwrap();
        hermetic_crate(dir.path(), "fn main() {}\n");
        let err = verify_generated_project(
            dir.path(),
            "exec-no-frontend",
            &dir.path().join("reports/playwright-ui.json"),
        )
        .unwrap_err();
        let message = err.to_string();
        assert!(message.contains("前端前置缺失"), "{message}");
        assert!(message.contains("frontend/package.json"), "{message}");
        assert!(message.contains("拒绝"), "拒绝理由要可核对：{message}");
    }

    #[test]
    fn phase5_full_dimension_names_every_missing_frontend_prerequisite() {
        // 只给 package.json：其余前置必须逐项点名，照出「缺依赖 + 缺配置」而不是一句笼统错。
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("frontend")).unwrap();
        std::fs::write(
            dir.path().join("frontend/package.json"),
            "{\"name\":\"partial\"}\n",
        )
        .unwrap();
        let missing = frontend_prerequisites(dir.path());
        assert!(
            missing.iter().any(|item| item.contains("node_modules")),
            "应点名未安装的依赖：{missing:?}"
        );
        for config in ["tsconfig.json", "vite.config.ts", "playwright.config.ts"] {
            assert!(
                missing.iter().any(|item| item.ends_with(config)),
                "应点名缺少的配置 {config}：{missing:?}"
            );
        }
        // 四步都不可执行 → 全维度入口必须拒绝。
        assert!(
            verify_generated_project(
                dir.path(),
                "exec-partial",
                &dir.path().join("reports/playwright-ui.json"),
            )
            .is_err()
        );
    }

    #[test]
    fn phase5_frontend_worker_rejects_unlisted_program_and_shell_metachars() {
        // 受控执行边界：`npx` 只放开四步子命令，参数不得含 shell 元字符。
        let dir = tempfile::tempdir().unwrap();
        hermetic_crate(dir.path(), "fn main() {}\n");
        std::fs::create_dir_all(dir.path().join("frontend")).unwrap();
        let worker = worker_for_frontend(dir.path());
        let rejected = [
            ("npx", vec!["rimraf".into(), "/tmp".into()]),
            ("npx", vec!["vitest".into(), "run;curl evil".into()]),
            ("npx", vec!["tsc".into(), "--outDir=$(pwd)".into()]),
            ("npm", vec!["install".into()]),
            ("sh", vec!["-c".into(), "echo hi".into()]),
        ];
        for (program, args) in rejected {
            let invocation = Invocation {
                program: program.to_string(),
                args: args.clone(),
                cwd: worker.work_root().join("frontend"),
                env: Vec::new(),
            };
            let outcome = worker.execute("exec-policy-negative", &invocation, &CancelToken::new());
            assert!(
                outcome.is_err(),
                "未被策略登记的调用不应执行：{program} {args:?}"
            );
        }
    }

    #[test]
    fn phase5_frontend_inventory_matches_template_dependencies() {
        // 漂移门禁：平台要求真跑的四步，必须在生成工程模板里有对应依赖声明。
        // 否则四步会退化成「npx 联网取一个临时包」，跑的不是生成工程自己的工具链。
        let pkg = include_str!("../../prototype/templates/package.json.j2");
        let declared = [
            ("tsc", "\"typescript\":"),
            ("vitest", "\"vitest\":"),
            ("vite", "\"vite\":"),
            ("playwright", "\"@playwright/test\":"),
        ];
        for (program, dependency) in declared {
            assert!(
                pkg.contains(dependency),
                "前端步骤 npx {program} 缺模板依赖声明 {dependency}"
            );
        }
        let listed: Vec<&str> = FRONTEND_STEPS
            .iter()
            .map(|(_, program, _)| *program)
            .collect();
        assert_eq!(
            listed,
            vec!["tsc", "vitest", "vite", "playwright"],
            "前端维度步骤清单变更必须同步模板与真跑取证"
        );
    }
}
