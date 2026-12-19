//! 集成测试共用夹具：临时工作区 + 子进程夹具路径。
//!
//! 放在 `tests/support/` 子目录下，因此不会被编译成独立测试二进制，由各测试文件 `mod support;` 引入。

#![allow(dead_code)]

use poc06_workspace_exec_spike::WorkspaceRoot;
use std::path::{Path, PathBuf};

/// 一次性临时工作区。Drop 时尽力清理；清理失败不影响测试结论（避免 flaky）。
pub struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    pub fn new(tag: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let raw = std::env::temp_dir().join(format!("poc06-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&raw).expect("创建临时工作区");
        // macOS 下 /var → /private/var，必须先 canonicalize 才能与 WorkspaceRoot 的解析结果一致。
        let root = raw.canonicalize().expect("canonicalize 临时工作区");
        let _ = std::fs::write(root.join("README.md"), "user owned file\n");
        let _ = std::fs::create_dir_all(root.join("src"));
        Self { root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    pub fn open(&self) -> WorkspaceRoot {
        WorkspaceRoot::open(&self.root).expect("打开工作区根")
    }

    /// 在临时工作区之外建一个目录，用于验证逃逸。
    pub fn outside_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let p = std::env::temp_dir().join(format!(
            "poc06-outside-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&p).expect("创建外部目录");
        let canonical = p.canonicalize().expect("canonicalize 外部目录");
        let _ = std::fs::write(canonical.join("secret.txt"), "outside the workspace");
        canonical
    }

    /// 相对路径写入（测试准备用，不走被测守卫）。
    pub fn write(&self, rel: &str, content: &str) {
        let target = self.root.join(rel);
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(target, content).expect("写入夹具文件");
    }

    pub fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.root.join(rel)).unwrap_or_default()
    }

    pub fn symlink(&self, link: &str, target: &Path) {
        use std::os::unix::fs::symlink;
        let link = self.root.join(link);
        if let Some(parent) = link.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        symlink(target, link).expect("创建符号链接");
    }

    pub fn journal_path(&self) -> PathBuf {
        self.root
            .join(".modlattice")
            .join("workspace-journal.jsonl")
    }

    /// `poc06-hog` 子进程夹具的绝对路径。
    pub fn hog() -> PathBuf {
        PathBuf::from(env!("CARGO_BIN_EXE_poc06-hog"))
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
