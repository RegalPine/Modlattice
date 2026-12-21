//! 构建脚本（B11 §8）：默认不介入 Tauri，仅 `desktop` feature 开启时运行原生装配。
//!
//! 无图形／无前端产物环境运行核心门禁时，`tauri-build` 作为可选 build-dependency
//! 不会被编译，本脚本仅登记重跑条件；开启 `desktop` 后才执行 `tauri_build::build()`
//! 读取 `tauri.conf.json`、内嵌前端产物与图标。

fn main() {
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=capabilities");
    println!("cargo:rerun-if-changed=src");

    #[cfg(feature = "desktop")]
    {
        tauri_build::build();
    }
}
