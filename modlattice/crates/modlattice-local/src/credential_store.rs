//! OS 安全存储凭据适配（ARCH-011 §身份 / B11 §2 / 计划冻结选择：`keyring 3`）。
//!
//! 用户 Token 等长期／短期凭据不得写入 localStorage／日志；本地原始凭据进入
//! OS 安全存储（macOS Keychain、Windows 凭据管理器、Linux Secret Service）。
//! 服务端只保存随机凭据的摘要与元数据——本模块面向的是**客户端本地**保管原始
//! Token，因此这里保存的是原始秘密，交由 OS keystore 加密驻留。
//!
//! 生产后端 [`KeyringStore`] 走 `keyring 3`；[`InMemoryStore`] 供测试与非持久
//! 会话（如 Web 会话只在内存）使用。两者实现同一 [`CredentialStore`] trait，
//! 上层（Tauri command）无需感知后端差异。

use std::collections::HashMap;
use std::sync::Mutex;

/// 凭据存取后端错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialError {
    /// 目标条目不存在。
    NotFound,
    /// 后端（OS keystore／锁）失败，保留原因文本以便 fail-closed 上报。
    Backend(String),
}

impl std::fmt::Display for CredentialError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "credential not found"),
            Self::Backend(msg) => write!(f, "credential backend error: {msg}"),
        }
    }
}

impl std::error::Error for CredentialError {}

/// 凭据存储端口。
///
/// `service` 为逻辑命名空间（如 `modlattice`），`account` 为主体标识（用户／租户）。
/// 实现必须保证：`get` 未命中返回 [`CredentialError::NotFound`]，而非空串冒充。
pub trait CredentialStore: Send + Sync {
    /// 写入或覆盖凭据。
    ///
    /// # Errors
    ///
    /// 后端不可用时返回 [`CredentialError::Backend`]。
    fn set_token(&self, service: &str, account: &str, secret: &str) -> Result<(), CredentialError>;

    /// 读取凭据；未命中返回 [`CredentialError::NotFound`]。
    ///
    /// # Errors
    ///
    /// 后端不可用或未命中时返回相应错误。
    fn get_token(&self, service: &str, account: &str) -> Result<String, CredentialError>;

    /// 删除凭据；未命中返回 [`CredentialError::NotFound`]。
    ///
    /// # Errors
    ///
    /// 后端不可用或未命中时返回相应错误。
    fn delete_token(&self, service: &str, account: &str) -> Result<(), CredentialError>;

    /// 是否存在凭据（不泄露其内容）。默认实现经 `get_token` 探得。
    ///
    /// # Errors
    ///
    /// 后端不可用时返回 [`CredentialError::Backend`]；未命中视为 `false`。
    fn has_token(&self, service: &str, account: &str) -> Result<bool, CredentialError> {
        match self.get_token(service, account) {
            Ok(_) => Ok(true),
            Err(CredentialError::NotFound) => Ok(false),
            Err(e) => Err(e),
        }
    }
}

/// 基于 `keyring 3` 的 OS 安全存储后端。
///
/// 每个 `(service, account)` 映射到一条 OS keystore 记录。真实驻留与加密由
/// 平台 keystore 负责；单元测试不使用此后端（依赖平台交互，见模块文档）。
pub struct KeyringStore;

impl KeyringStore {
    /// 创建 OS keystore 后端。
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Default for KeyringStore {
    fn default() -> Self {
        Self::new()
    }
}

impl CredentialStore for KeyringStore {
    fn set_token(&self, service: &str, account: &str, secret: &str) -> Result<(), CredentialError> {
        let entry = keyring::Entry::new(service, account)
            .map_err(|e| CredentialError::Backend(e.to_string()))?;
        entry
            .set_password(secret)
            .map_err(|e| CredentialError::Backend(e.to_string()))
    }

    fn get_token(&self, service: &str, account: &str) -> Result<String, CredentialError> {
        let entry = keyring::Entry::new(service, account)
            .map_err(|e| CredentialError::Backend(e.to_string()))?;
        match entry.get_password() {
            Ok(secret) => Ok(secret),
            Err(keyring::Error::NoEntry) => Err(CredentialError::NotFound),
            Err(e) => Err(CredentialError::Backend(e.to_string())),
        }
    }

    fn delete_token(&self, service: &str, account: &str) -> Result<(), CredentialError> {
        let entry = keyring::Entry::new(service, account)
            .map_err(|e| CredentialError::Backend(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Err(CredentialError::NotFound),
            Err(e) => Err(CredentialError::Backend(e.to_string())),
        }
    }
}

/// 进程内内存后端：用于测试及「会话仅在内存、不落盘」的场景。
///
/// 不跨进程持久化；进程退出即消失，符合 Web 会话「不写 localStorage／日志」的约束。
#[derive(Default)]
pub struct InMemoryStore {
    entries: Mutex<HashMap<(String, String), String>>,
}

impl InMemoryStore {
    /// 创建空内存后端。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl CredentialStore for InMemoryStore {
    fn set_token(&self, service: &str, account: &str, secret: &str) -> Result<(), CredentialError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| CredentialError::Backend("credential store lock poisoned".to_string()))?;
        guard.insert(
            (service.to_string(), account.to_string()),
            secret.to_string(),
        );
        Ok(())
    }

    fn get_token(&self, service: &str, account: &str) -> Result<String, CredentialError> {
        let guard = self
            .entries
            .lock()
            .map_err(|_| CredentialError::Backend("credential store lock poisoned".to_string()))?;
        guard
            .get(&(service.to_string(), account.to_string()))
            .cloned()
            .ok_or(CredentialError::NotFound)
    }

    fn delete_token(&self, service: &str, account: &str) -> Result<(), CredentialError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| CredentialError::Backend("credential store lock poisoned".to_string()))?;
        guard
            .remove(&(service.to_string(), account.to_string()))
            .map(|_| ())
            .ok_or(CredentialError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn in_memory_round_trip() {
        let store = InMemoryStore::new();
        store.set_token("modlattice", "alice", "tok-123").unwrap();
        assert_eq!(store.get_token("modlattice", "alice").unwrap(), "tok-123");
        assert!(store.has_token("modlattice", "alice").unwrap());
    }

    #[test]
    fn overwrite_replaces_previous_secret() {
        let store = InMemoryStore::new();
        store.set_token("svc", "acct", "old").unwrap();
        store.set_token("svc", "acct", "new").unwrap();
        assert_eq!(store.get_token("svc", "acct").unwrap(), "new");
    }

    #[test]
    fn missing_entry_reports_not_found_not_empty() {
        let store = InMemoryStore::new();
        // 未命中必须是 NotFound，而非空串冒充成功。
        assert_eq!(
            store.get_token("svc", "ghost"),
            Err(CredentialError::NotFound)
        );
        assert!(!store.has_token("svc", "ghost").unwrap());
    }

    #[test]
    fn delete_removes_and_second_delete_is_not_found() {
        let store = InMemoryStore::new();
        store.set_token("svc", "acct", "secret").unwrap();
        store.delete_token("svc", "acct").unwrap();
        assert_eq!(
            store.get_token("svc", "acct"),
            Err(CredentialError::NotFound)
        );
        assert_eq!(
            store.delete_token("svc", "acct"),
            Err(CredentialError::NotFound)
        );
    }

    #[test]
    fn accounts_are_isolated_within_service() {
        let store = InMemoryStore::new();
        store.set_token("svc", "alice", "a-secret").unwrap();
        store.set_token("svc", "bob", "b-secret").unwrap();
        assert_eq!(store.get_token("svc", "alice").unwrap(), "a-secret");
        assert_eq!(store.get_token("svc", "bob").unwrap(), "b-secret");
    }
}
