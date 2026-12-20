//! 本地装配入口（ARCH-013 §4.2）。
//!
//! 将 SQLite 存储、REST API、CLI 等组件装配为可运行的本地实例。

use modlattice_runtime::config::RuntimeConfig;

use crate::data_dir::DataDirectory;

/// Local Edition 装配配置。
#[derive(Debug)]
pub struct LocalAssemblyConfig {
    /// 数据目录路径。
    pub data_dir: std::path::PathBuf,
    /// REST API 监听地址（可选）。
    pub rest_listen_addr: Option<String>,
    /// REST API 监听端口（可选，默认 3847）。
    pub rest_port: Option<u16>,
}

impl LocalAssemblyConfig {
    /// 使用默认配置创建。
    #[must_use]
    pub fn default_local() -> Self {
        Self {
            data_dir: std::path::PathBuf::from(".modlattice"),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(3847),
        }
    }
}

/// Local Edition 运行时实例。
pub struct LocalInstance {
    /// 运行时配置。
    _config: RuntimeConfig,
    /// 数据目录。
    data_dir: DataDirectory,
}

impl LocalInstance {
    /// 装配并创建本地实例。
    ///
    /// # Errors
    ///
    /// 如果数据目录初始化失败或运行时配置验证失败，返回错误。
    pub fn assemble(config: &LocalAssemblyConfig) -> Result<Self, AssemblyError> {
        // 1. 初始化数据目录结构。
        let data_dir = DataDirectory::new(&config.data_dir);
        data_dir
            .ensure_structure()
            .map_err(|e| AssemblyError::DataDirectory(e.to_string()))?;

        // 2. 构建运行时配置。
        let runtime_config = RuntimeConfig::new(&config.data_dir);
        runtime_config
            .validate()
            .map_err(|e| AssemblyError::ConfigValidation(e.to_string()))?;

        Ok(Self {
            _config: runtime_config,
            data_dir,
        })
    }

    /// 获取数据目录。
    #[must_use]
    pub fn data_dir(&self) -> &DataDirectory {
        &self.data_dir
    }

    /// 执行启动前检查。
    #[must_use]
    pub fn preflight_check(&self) -> Vec<String> {
        let mut issues = Vec::new();

        // 检查数据目录结构。
        let missing = self.data_dir.validate_structure();
        issues.extend(missing);

        issues
    }
}

/// 装配错误。
#[derive(Debug)]
pub enum AssemblyError {
    /// 数据目录初始化失败。
    DataDirectory(String),
    /// 配置验证失败。
    ConfigValidation(String),
}

impl std::fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DataDirectory(msg) => write!(f, "Data directory error: {msg}"),
            Self::ConfigValidation(msg) => write!(f, "Configuration validation failed: {msg}"),
        }
    }
}

impl std::error::Error for AssemblyError {}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::fs;

    #[test]
    fn assemble_creates_data_directory() {
        let tmp = std::env::temp_dir().join("modlattice-local-assembly-test");
        let _ = fs::remove_dir_all(&tmp);

        let config = LocalAssemblyConfig {
            data_dir: tmp.clone(),
            rest_listen_addr: Some("127.0.0.1".to_string()),
            rest_port: Some(0),
        };

        let instance = LocalInstance::assemble(&config).unwrap();
        let issues = instance.preflight_check();
        assert!(issues.is_empty(), "Preflight issues: {issues:?}");

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn default_config_has_expected_values() {
        let config = LocalAssemblyConfig::default_local();
        assert_eq!(config.rest_port, Some(3847));
        assert_eq!(config.rest_listen_addr.as_deref(), Some("127.0.0.1"));
    }
}
