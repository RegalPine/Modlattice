#![cfg(feature = "desktop")]
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! 原生窗口 smoke（MLT-ADR-031 · 主计划阶段 3 的 `tauri-native-window`）。
//!
//! ## 它在证明什么
//!
//! 跑**真实构建出来的 desktop 二进制**，让它自己装配 Tauri 主窗口，再按输出协议断言
//! 「创建 → 有尺寸 → 可见 → 标题读回一致 → 关闭」五步全部真实发生，并要求进程以 0 退出。
//! 事件循环必须在主线程跑（`src/smoke.rs` 模块头写明原因），所以装配放在二进制里、
//! 判定放在这里——本用例不自己宣布成功，只读子进程的真实退出码与真实观测行。
//!
//! ## 为什么 `#[ignore]`
//!
//! 这条用例会在用户的桌面上**真的弹出一个窗口**。默认门禁（`cargo test --workspace` 与
//! `check.sh` 的 `desktop-feature` 步都跑 `cargo test -p modlattice-desktop --features desktop`）
//! 绝不该擅自开窗口，故默认跳过；`scripts/check.sh` 的 `MODLATTICE_GATE_TAURI_WINDOW=1`
//! 记录器与 `scripts/environment-check.py` 的 `WINDOW_SMOKE` 都显式带 `-- --ignored` 才跑它。
//! 漏掉 `--ignored` 时 cargo 会以「0 passed; 1 ignored」退出 0 —— 那不是窗口验过，
//! 记录器因此另有一条「必须有 `... ok` 执行行」的校验（见 `test_gate_recorders.py`）。
//!
//! ## 本文件里非 ignore 的部分
//!
//! `verdict` 的正反例：它们不开窗口，却把「日志缺步／某步 ok=false／自报 PASSED 但现场不全」
//! 这几类冒充钉死，因而每轮门禁都在跑（`desktop-feature` 步）。

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// 与 `modlattice_desktop::smoke::FLAG` 同一合同（`flag_contract_is_shared` 锁住漂移）。
const FLAG: &str = "--native-window-smoke";
/// 驱动必须观测到的五步，缺一即判红。
const REQUIRED: [&str; 5] = ["created", "sized", "visible", "title", "closed"];
/// 子进程上限：真窗口跑不出来就判红，不允许把门禁吊死。
const DEADLINE: Duration = Duration::from_secs(240);

/// 一条 `SMOKE step=… ok=… detail=…` 观测行。
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    ok: bool,
    detail: String,
}

/// 把子进程输出解析成（按步骤名的观测表，`result` 行是否为 PASSED）。
///
/// `detail` 按行尾整段取：标题现场本身含空格（`wanted=Modlattice smoke 1;readback=…`），
/// 按空白切词会把它截成 `Modlattice`——首轮实测就红在这里，故留注释与用例钉住。
fn parse(lines: &[String]) -> (BTreeMap<String, Step>, Option<bool>) {
    let mut steps = BTreeMap::new();
    let mut result = None;
    for line in lines {
        let Some(body) = line.strip_prefix("SMOKE ") else {
            continue;
        };
        if let Some(value) = body.strip_prefix("result=") {
            result = Some(value == "PASSED");
            continue;
        }
        let mut fields = body.split(' ');
        let name = fields.next().and_then(|field| field.strip_prefix("step="));
        let ok = fields.next().and_then(|field| field.strip_prefix("ok=")) == Some("true");
        let raw = fields.collect::<Vec<&str>>().join(" ");
        let detail = raw.strip_prefix("detail=").unwrap_or_default().to_string();
        if let Some(name) = name {
            steps.insert(name.to_string(), Step { ok, detail });
        }
    }
    (steps, result)
}

/// 判定：现场必须齐、每步必须真、`result` 必须 PASSED。返回问题清单（空即通过）。
fn verdict(lines: &[String]) -> Vec<String> {
    let (steps, result) = parse(lines);
    let mut problems: Vec<String> = Vec::new();
    for name in REQUIRED {
        match steps.get(name) {
            None => problems.push(format!("缺步骤观测：{name}")),
            Some(step) if !step.ok => {
                problems.push(format!("步骤判红：{name} detail={}", step.detail))
            }
            Some(step) => {
                if step.detail.is_empty() {
                    problems.push(format!(
                        "步骤缺现场：{name}（detail 为空即无法核对窗口真的存在）"
                    ));
                }
            }
        }
    }
    // 逐步 ok=true 仍不够：`sized` 得是真尺寸、`title` 得是读回一致，否则就是在念日志。
    if let Some(step) = steps.get("sized").filter(|step| step.ok) {
        let real = step
            .detail
            .split('x')
            .filter_map(|part| part.parse::<u32>().ok())
            .filter(|value| *value > 0)
            .count();
        if real != 2 {
            problems.push(format!("sized 现场不是真实非零尺寸：{}", step.detail));
        }
    }
    if let Some(step) = steps.get("title").filter(|step| step.ok) {
        let wanted = step
            .detail
            .split(';')
            .find_map(|field| field.strip_prefix("wanted="));
        let readback = step
            .detail
            .split(';')
            .find_map(|field| field.strip_prefix("readback="));
        if wanted.is_none() || wanted != readback {
            problems.push(format!("title 未真实读回：{}", step.detail));
        }
    }
    if result != Some(true) {
        problems.push(format!("驱动未自报 PASSED（result={result:?}）"));
    }
    problems
}

#[test]
fn verdict_rejects_logs_that_do_not_prove_a_real_window() {
    // 「没跑成」的三种冒充形态都必须判红，而不是被当成绿灯。
    let partial = vec![
        "SMOKE step=created ok=true detail=label=main".to_string(),
        "SMOKE step=result never".to_string(),
    ];
    assert!(verdict(&partial).iter().any(|p| p.contains("缺步骤观测")));

    let red = vec![
        "SMOKE step=created ok=true detail=label=main".to_string(),
        "SMOKE step=sized ok=false detail=原生窗口外框为 0x0（未真实实现）".to_string(),
        "SMOKE step=visible ok=true detail=is_visible=true".to_string(),
        "SMOKE step=title ok=true detail=wanted=t;readback=t".to_string(),
        "SMOKE step=closed ok=true detail=窗口表已无该 label".to_string(),
        "SMOKE result=FAILED".to_string(),
    ];
    let problems = verdict(&red);
    assert!(
        problems.iter().any(|p| p.contains("步骤判红：sized")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("result=Some(false)")),
        "{problems:?}"
    );

    // 自报 PASSED 但现场是假的：尺寸 0、标题没读回。
    let lying = vec![
        "SMOKE step=created ok=true detail=label=main".to_string(),
        "SMOKE step=sized ok=true detail=0x0".to_string(),
        "SMOKE step=visible ok=true detail=is_visible=true".to_string(),
        "SMOKE step=title ok=true detail=wanted=t".to_string(),
        "SMOKE step=closed ok=true detail=".to_string(),
        "SMOKE result=PASSED".to_string(),
    ];
    let problems = verdict(&lying);
    assert!(
        problems.iter().any(|p| p.contains("不是真实非零尺寸")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("title 未真实读回")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("步骤缺现场：closed")),
        "{problems:?}"
    );
}

#[test]
fn verdict_accepts_a_complete_observed_lifecycle() {
    let green = vec![
        "SMOKE step=created ok=true detail=label=main".to_string(),
        "SMOKE step=sized ok=true detail=1280x800".to_string(),
        "SMOKE step=visible ok=true detail=is_visible=true".to_string(),
        "SMOKE step=title ok=true detail=wanted=Modlattice smoke 1;readback=Modlattice smoke 1"
            .to_string(),
        "SMOKE step=closed ok=true detail=窗口表已无该 label".to_string(),
        "SMOKE result=PASSED".to_string(),
    ];
    assert_eq!(verdict(&green), Vec::<String>::new());
    let (steps, result) = parse(&green);
    assert_eq!(result, Some(true));
    assert_eq!(steps.len(), REQUIRED.len(), "解析器必须把五步全收进来");
    // detail 含空格时必须整段保留，否则 title 的读回比对是自欺。
    assert_eq!(
        steps["title"].detail,
        "wanted=Modlattice smoke 1;readback=Modlattice smoke 1"
    );
}

#[test]
fn flag_contract_is_shared_with_the_host() {
    // 记录器、预检与本用例都按同一个旗标与同一个 label 说话，改一处必须同步。
    assert_eq!(FLAG, modlattice_desktop::smoke::FLAG);
    assert_eq!(modlattice_desktop::smoke::WINDOW_LABEL, "main");
}

#[test]
#[ignore = "会在用户桌面真的弹出一个窗口：仅 `MODLATTICE_GATE_TAURI_WINDOW=1` 且经显式 `-- --ignored` 执行"]
fn native_window_is_created_operated_and_closed_for_real() {
    let binary = env!("CARGO_BIN_EXE_modlattice-desktop");
    let mut child = Command::new(binary)
        .arg(FLAG)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("无法启动 desktop 二进制 {binary}：{e}"));

    let stdout = child.stdout.take().expect("stdout 已 piped");
    let collected: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let writer = Arc::clone(&collected);
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            writer.lock().unwrap().push(line);
        }
    });

    let started = Instant::now();
    let finished = loop {
        if collected
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.starts_with("SMOKE result="))
        {
            break true;
        }
        if started.elapsed() > DEADLINE {
            break false;
        }
        thread::sleep(Duration::from_millis(200));
    };
    if !finished {
        let _ = child.kill();
        let _ = child.wait();
        panic!(
            "真窗口 smoke 在 {:?} 内没有收尾（现场：{:#?}）——不拿超时冒充通过",
            DEADLINE,
            *collected.lock().unwrap()
        );
    }

    let status = child.wait().expect("等待 desktop 子进程退出");
    let lines = collected.lock().unwrap().clone();
    let problems = verdict(&lines);
    assert!(
        status.success(),
        "子进程退出码非 0（{status:?}），现场：{lines:#?}"
    );
    assert_eq!(
        problems,
        Vec::<String>::new(),
        "窗口生命周期未被真实观测到，现场：{lines:#?}"
    );
}
