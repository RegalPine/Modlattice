//! 内容存储实现（不可变位置，键为 content_hash）。
//!
//! 与 DB 指针分离，是 ARCH-005 §6.2「内容提交到不可变目标位置」的承载，并支撑 DB↔文件不一致检测。
//! 二者均不依赖 SQL/协议/UI，属领域侧基础设施抽象，故置于端口层供各适配器复用。

use crate::ContentStore;
use poc01_domain_core::error::{DomainError, ErrorCategory};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

/// 内存内容存储（可克隆共享句柄，便于测试端模拟文件丢失）。
#[derive(Clone, Default)]
pub struct MemContentStore {
    entries: Rc<RefCell<HashMap<String, String>>>,
}

impl MemContentStore {
    pub fn new() -> Self {
        Self::default()
    }
    /// 测试辅助：删除某内容模拟文件丢失（共享句柄影响所有引用）。
    pub fn remove(&mut self, content_hash: &str) {
        self.entries.borrow_mut().remove(content_hash);
    }
}

impl ContentStore for MemContentStore {
    fn put(&mut self, content_hash: &str, content: &str) -> Result<(), DomainError> {
        let mut map = self.entries.borrow_mut();
        // 不可变：同键重复写入要求内容一致（幂等）。
        if let Some(existing) = map.get(content_hash) {
            if existing != content {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "CONTENT_IMMUTABILITY_VIOLATION",
                    format!("内容键 {content_hash} 已存在且不匹配"),
                ));
            }
            return Ok(());
        }
        map.insert(content_hash.to_string(), content.to_string());
        Ok(())
    }
    fn get(&self, content_hash: &str) -> Result<Option<String>, DomainError> {
        Ok(self.entries.borrow().get(content_hash).cloned())
    }
    fn exists(&self, content_hash: &str) -> bool {
        self.entries.borrow().contains_key(content_hash)
    }
}

/// 文件系统内容存储：`root/<hash[0..2]>/<hash>` 两段前缀目录，模拟不可变内容地址。
pub struct FsContentStore {
    root: PathBuf,
}

impl FsContentStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
    fn path(&self, content_hash: &str) -> PathBuf {
        let prefix = &content_hash[..2.min(content_hash.len())];
        self.root.join(prefix).join(content_hash)
    }
}

impl ContentStore for FsContentStore {
    fn put(&mut self, content_hash: &str, content: &str) -> Result<(), DomainError> {
        let path = self.path(content_hash);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(io_err)?;
        }
        // 已存在则校验一致（不可变 + 幂等）。
        if path.exists() {
            let existing = fs::read_to_string(&path).map_err(io_err)?;
            if existing != content {
                return Err(DomainError::new(
                    ErrorCategory::Conflict,
                    "CONTENT_IMMUTABILITY_VIOLATION",
                    format!("文件内容键 {content_hash} 不匹配"),
                ));
            }
            return Ok(());
        }
        // 先写临时再原子 rename，模拟 ARCH-005 §6.2「写临时文件校验摘要后提交不可变位置」。
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, content).map_err(io_err)?;
        fs::rename(&tmp, &path).map_err(io_err)?;
        Ok(())
    }
    fn get(&self, content_hash: &str) -> Result<Option<String>, DomainError> {
        let path = self.path(content_hash);
        match fs::read_to_string(&path) {
            Ok(s) => Ok(Some(s)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_err(e)),
        }
    }
    fn exists(&self, content_hash: &str) -> bool {
        self.path(content_hash).exists()
    }
}

fn io_err(e: std::io::Error) -> DomainError {
    DomainError::new(
        ErrorCategory::Dependency,
        "CONTENT_IO_FAILED",
        e.to_string(),
    )
}
