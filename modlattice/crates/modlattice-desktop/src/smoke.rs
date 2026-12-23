//! 真窗口 smoke 驱动（MLT-ADR-031 · 主计划阶段 3 `tauri-native-window`）。
//!
//! ## 为什么是「二进制内的一条模式」而不是一个 `#[test]`
//!
//! Tauri 的原生事件循环必须跑在主线程上（macOS 的 `NSWindow`／WKWebView 有此约束），
//! 而 `cargo test` 把每个用例放到独立线程执行——在用例里直接 `Builder::build().run()`
//! 得到的不是「真实窗口」，而是平台层的不确定行为。故本模块由 `main.rs` 所在的**主线程**
//! 装配窗口，把观测放到后台线程，用例侧（`tests/native_window_smoke.rs`）只负责**跑真
//! 二进制并按其真实退出码与输出协议判定**——与仓内既有的「只认外部真实副作用」口径一致。
//!
//! ## 输出协议
//!
//! 每步一行 `SMOKE step=<名称> ok=true|false detail=<现场>`，收尾一行
//! `SMOKE result=PASSED|FAILED`。判定权在调用方：本模块只如实报告观测到的事实，
//! 不在窗口没建起来时返回成功，也不把「编译过」「CLI 在」当窗口验过。
//!
//! ## 步骤含义
//!
//! `created` 配置里的 `main` 窗口真的出现在管理器里；`sized` 原生窗口有非零外框尺寸
//! （页面空白也会有，故这只证明原生窗口被真实实现）；`visible` 窗口可见；`title`
//! 设置标题后**读回**一致（证明与窗口句柄的往返调用真的生效）；`closed` 关闭后该
//! label 从窗口表里消失（证明退出路径真的走通，而非进程被 kill）。

use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};

/// 进入 smoke 装配的显式旗标；不带它时 `run()` 与改动前完全同构。
pub const FLAG: &str = "--native-window-smoke";
/// `tauri.conf.json` 里 `app.windows[0].label`，写死以便用例断言同一 label。
pub const WINDOW_LABEL: &str = "main";
/// 全流程硬上限：托管 runner 上没有 WindowServer 时应在合理时间内报失败而不是吊死；
/// 每一步都用同一个上限计时（自窗口出现起算），超时无条件判失败（判红优于放行）。
const TOTAL_DEADLINE: Duration = Duration::from_secs(120);
/// 轮询间隔。
const POLL: Duration = Duration::from_millis(100);

/// 是否被显式要求以 smoke 模式运行。
#[must_use]
pub fn requested() -> bool {
    std::env::args().any(|arg| arg == FLAG)
}

/// 起后台观测线程跑真链，并按结果退出进程（退出码即判定，调用方无需解析日志才知成败）。
pub fn observe(app: AppHandle) {
    std::thread::spawn(move || {
        let code = drive(&app);
        println!(
            "SMOKE result={}",
            if code == 0 { "PASSED" } else { "FAILED" }
        );
        app.exit(code);
    });
}

/// 逐步观测真实窗口；返回进程退出码（0 = 五步全真）。
fn drive(app: &AppHandle) -> i32 {
    let started = Instant::now();

    let Some(window) = wait_until(started, || app.get_webview_window(WINDOW_LABEL)) else {
        return fail(
            "created",
            &format!("主窗口 {WINDOW_LABEL} 未在 {} 内出现", seconds(&started)),
        );
    };
    pass("created", &format!("label={WINDOW_LABEL}"));

    match window.outer_size() {
        Ok(size) if size.width > 0 && size.height > 0 => {
            pass("sized", &format!("{}x{}", size.width, size.height))
        }
        Ok(size) => {
            return fail(
                "sized",
                &format!(
                    "原生窗口外框为 {}x{}（未真实实现）",
                    size.width, size.height
                ),
            );
        }
        Err(e) => return fail("sized", &format!("outer_size 调用失败：{e}")),
    }

    if let Err(e) = window.show().and_then(|()| window.set_focus()) {
        return fail("visible", &format!("show/set_focus 调用失败：{e}"));
    }
    // 只在真的可见时结束轮询（`is_visible` 首次就可能返回 false，那不算成立）。
    match wait_until(started, || {
        window.is_visible().ok().filter(|visible| *visible)
    }) {
        Some(_) => pass("visible", "is_visible=true"),
        None => {
            return fail(
                "visible",
                &format!(
                    "show/set_focus 后 is_visible 在 {} 内仍未成立",
                    seconds(&started)
                ),
            );
        }
    }

    let wanted = format!("Modlattice smoke {}", seconds(&started));
    if let Err(e) = window.set_title(&wanted) {
        return fail("title", &format!("set_title 调用失败：{e}"));
    }
    // 同样等到“读回与期望一致”才算成，否则拿到的可能还是旧标题。
    match wait_until(started, || {
        window.title().ok().filter(|current| *current == wanted)
    }) {
        Some(readback) => pass("title", &format!("wanted={wanted};readback={readback}")),
        None => {
            let last = window.title().ok().unwrap_or_default();
            return fail("title", &format!("wanted={wanted};readback={last}"));
        }
    }

    if let Err(e) = window.close() {
        return fail("closed", &format!("close 调用失败：{e}"));
    }
    let gone = wait_until(started, || {
        (!app.webview_windows().contains_key(WINDOW_LABEL)).then_some(())
    });
    if gone.is_none() {
        return fail("closed", &format!("close 之后 {WINDOW_LABEL} 仍在窗口表里"));
    }
    pass("closed", "窗口表已无该 label");
    0
}

/// 打印成功行并返回哨兵（让 `drive` 里每步都能写成一行 `return`）。
fn pass(step: &str, detail: &str) {
    println!("SMOKE step={step} ok=true detail={detail}");
}

/// 打印失败行并给出非零退出码，调用方据此立即返回。
fn fail(step: &str, detail: &str) -> i32 {
    println!("SMOKE step={step} ok=false detail={detail}");
    1
}

/// 在总时限内轮询某个观测值；拿到 `Some` 即成立，超时返回 `None`（不猜、不当通过）。
fn wait_until<T>(started: Instant, mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    loop {
        if let Some(value) = probe() {
            return Some(value);
        }
        if started.elapsed() >= TOTAL_DEADLINE {
            return None;
        }
        std::thread::sleep(POLL);
    }
}

/// 已用秒数，用于把现场写进日志而不引入时间格式化依赖。
fn seconds(started: &Instant) -> u64 {
    started.elapsed().as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_is_the_only_way_in() {
        // 纯函数口径：旗标名与窗口 label 是记录器与用例共同依赖的合同，改动必须同步。
        assert_eq!(FLAG, "--native-window-smoke");
        assert_eq!(WINDOW_LABEL, "main");
    }

    #[test]
    fn wait_until_gives_up_instead_of_hanging() {
        // 观测拿不到值时必须以超时收尾（判红优于放行），且不得无限自旋。
        let outcome = wait_until(Instant::now() - TOTAL_DEADLINE, || None::<u8>);
        assert!(outcome.is_none());
        assert_eq!(wait_until(Instant::now(), || Some(7u8)), Some(7));
    }
}
