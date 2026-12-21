//! Phase 5: 工程验证（BASE-04 §9.5，完整 P0 收口 B09 §6）。
//!
//! ## 真实构建，而非「文件存在冒充 VERIFIED」
//!
//! 本阶段用 [`modlattice_runtime::worker`] 的受控执行底座**真正拉起外部 cargo 进程**做
//! Build／Test，并把命令、工具版本、退出码、墙钟耗时、stdout／stderr 摘要与截断标记、
//! execution_id 落成 [`BuildTestEvidence`] 事实。判定 VERIFIED 的**唯一依据是真实退出码**
//! （[`BuildTestEvidence::succeeded`]）——产物文件是否存在绝不参与成功判定。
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
    run_build_and_test(&gen_dir, execution_id)
}

/// 供集成测试直接调用的 hermetic 入口：在给定（可零依赖）工程目录上真实跑 Build/Test。
pub fn verify_project(
    gen_dir: &Path,
    execution_id: &str,
) -> Result<Phase5Result, Box<dyn std::error::Error>> {
    run_build_and_test(gen_dir, execution_id)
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
}
