//! 文件扫描引擎（MLT-ARCH-010 §7.3）。
//!
//! 递归扫描工程目录，支持忽略规则、符号链接安全处理、二进制/大文件检测。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::hash::ContentHasher;

/// 扫描到的文件条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    /// 相对路径（相对于 Workspace 根）。
    pub relative_path: PathBuf,
    /// 文件大小（字节）。
    pub size: u64,
    /// 内容哈希（SHA-256）。
    pub content_hash: String,
    /// 是否为二进制文件。
    pub is_binary: bool,
    /// 最后修改时间（UNIX 时间戳，仅作辅助信息）。
    pub modified_at: Option<i64>,
}

/// 扫描结果。
#[derive(Debug, Clone, Default)]
pub struct ScanResult {
    /// 扫描到的文件列表。
    pub files: Vec<ScannedFile>,
    /// 跳过的路径（符号链接、超大文件等）。
    pub skipped: Vec<SkippedEntry>,
    /// 扫描错误（非致命）。
    pub errors: Vec<ScanError>,
}

/// 跳过的条目。
#[derive(Debug, Clone)]
pub struct SkippedEntry {
    /// 路径。
    pub path: PathBuf,
    /// 跳过原因。
    pub reason: SkipReason,
}

/// 跳过原因。
#[derive(Debug, Clone)]
pub enum SkipReason {
    /// 符号链接。
    Symlink,
    /// 超大文件。
    TooLarge {
        /// 最大允许大小。
        max_size: u64,
    },
    /// 匹配忽略规则。
    Ignored,
    /// 权限不足。
    PermissionDenied,
}

/// 扫描错误。
#[derive(Debug, Clone)]
pub struct ScanError {
    /// 路径。
    pub path: PathBuf,
    /// 错误信息。
    pub message: String,
}

/// 文件扫描器配置。
pub struct FileScanner {
    /// 最大文件大小（超过则跳过）。
    max_file_size: u64,
    /// 是否跟随符号链接（P0 默认 false）。
    follow_symlinks: bool,
    /// 忽略的目录名。
    ignored_dirs: Vec<String>,
    /// 忽略的文件扩展名。
    ignored_extensions: Vec<String>,
}

impl Default for FileScanner {
    fn default() -> Self {
        Self {
            max_file_size: 10 * 1024 * 1024, // 10 MB
            follow_symlinks: false,
            ignored_dirs: vec![
                ".git".into(),
                "target".into(),
                "node_modules".into(),
                "__pycache__".into(),
                ".idea".into(),
                ".vscode".into(),
            ],
            ignored_extensions: vec![".pyc".into(), ".pyo".into(), ".o".into(), ".obj".into()],
        }
    }
}

impl FileScanner {
    /// 创建新扫描器（使用默认配置）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置最大文件大小。
    pub fn with_max_file_size(mut self, size: u64) -> Self {
        self.max_file_size = size;
        self
    }

    /// 扫描目录。
    pub fn scan(&self, root: &Path) -> ScanResult {
        let mut result = ScanResult::default();
        self.scan_recursive(root, root, &mut result);
        result
    }

    fn scan_recursive(&self, root: &Path, current: &Path, result: &mut ScanResult) {
        let entries = match std::fs::read_dir(current) {
            Ok(entries) => entries,
            Err(e) => {
                result.errors.push(ScanError {
                    path: current.to_path_buf(),
                    message: e.to_string(),
                });
                return;
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    result.errors.push(ScanError {
                        path: current.to_path_buf(),
                        message: e.to_string(),
                    });
                    continue;
                }
            };

            let path = entry.path();

            // 检查符号链接。
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    result.errors.push(ScanError {
                        path: path.clone(),
                        message: e.to_string(),
                    });
                    continue;
                }
            };

            if metadata.file_type().is_symlink() && !self.follow_symlinks {
                result.skipped.push(SkippedEntry {
                    path: path.clone(),
                    reason: SkipReason::Symlink,
                });
                continue;
            }

            if metadata.is_dir() {
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if self.ignored_dirs.contains(&dir_name) {
                    result.skipped.push(SkippedEntry {
                        path: path.clone(),
                        reason: SkipReason::Ignored,
                    });
                    continue;
                }
                self.scan_recursive(root, &path, result);
                continue;
            }

            if !metadata.is_file() {
                continue;
            }

            // 检查文件扩展名。
            if let Some(ext) = path.extension() {
                let ext_str = format!(".{}", ext.to_string_lossy());
                if self.ignored_extensions.contains(&ext_str) {
                    result.skipped.push(SkippedEntry {
                        path: path.clone(),
                        reason: SkipReason::Ignored,
                    });
                    continue;
                }
            }

            // 检查文件大小。
            let size = metadata.len();
            if size > self.max_file_size {
                result.skipped.push(SkippedEntry {
                    path: path.clone(),
                    reason: SkipReason::TooLarge {
                        max_size: self.max_file_size,
                    },
                });
                continue;
            }

            // 计算哈希。
            let content = match std::fs::read(&path) {
                Ok(c) => c,
                Err(e) => {
                    result.errors.push(ScanError {
                        path: path.clone(),
                        message: e.to_string(),
                    });
                    continue;
                }
            };

            let is_binary = ContentHasher::is_likely_binary(&content);
            let content_hash = ContentHasher::hash_bytes(&content);
            let relative_path = path.strip_prefix(root).unwrap_or(&path).to_path_buf();

            let modified_at = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64);

            result.files.push(ScannedFile {
                relative_path,
                size,
                content_hash,
                is_binary,
                modified_at,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::fs;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "modlattice-scanner-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cleanup(dir: &Path) {
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn scan_finds_files() {
        let dir = temp_dir();
        fs::write(dir.join("file1.txt"), "hello").unwrap();
        fs::write(dir.join("file2.rs"), "fn main() {}").unwrap();

        let scanner = FileScanner::new();
        let result = scanner.scan(&dir);
        assert_eq!(result.files.len(), 2);
        assert!(result.errors.is_empty());
        cleanup(&dir);
    }

    #[test]
    fn scan_ignores_git_directory() {
        let dir = temp_dir();
        fs::create_dir(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/config"), "data").unwrap();
        fs::write(dir.join("file.txt"), "hello").unwrap();

        let scanner = FileScanner::new();
        let result = scanner.scan(&dir);
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].relative_path, PathBuf::from("file.txt"));
        cleanup(&dir);
    }

    #[test]
    fn scan_skips_large_files() {
        let dir = temp_dir();
        fs::write(dir.join("small.txt"), "small").unwrap();
        fs::write(dir.join("large.bin"), vec![0u8; 100]).unwrap();

        let scanner = FileScanner::new().with_max_file_size(50);
        let result = scanner.scan(&dir);
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.skipped.len(), 1);
        cleanup(&dir);
    }

    #[test]
    fn scan_detects_binary_content() {
        let dir = temp_dir();
        fs::write(dir.join("text.txt"), "hello world").unwrap();
        fs::write(dir.join("binary.bin"), [0x48, 0x65, 0x00, 0x6c]).unwrap();

        let scanner = FileScanner::new();
        let result = scanner.scan(&dir);
        let text_file = result
            .files
            .iter()
            .find(|f| f.relative_path == *"text.txt")
            .unwrap();
        let bin_file = result
            .files
            .iter()
            .find(|f| f.relative_path == *"binary.bin")
            .unwrap();
        assert!(!text_file.is_binary);
        assert!(bin_file.is_binary);
        cleanup(&dir);
    }

    #[test]
    fn scan_recursive_into_subdirectories() {
        let dir = temp_dir();
        fs::create_dir(dir.join("src")).unwrap();
        fs::write(dir.join("src/main.rs"), "fn main() {}").unwrap();
        fs::write(dir.join("README.md"), "# Hello").unwrap();

        let scanner = FileScanner::new();
        let result = scanner.scan(&dir);
        assert_eq!(result.files.len(), 2);
        cleanup(&dir);
    }
}
