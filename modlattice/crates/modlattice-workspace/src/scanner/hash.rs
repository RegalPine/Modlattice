//! 内容哈希工具（MLT-ARCH-010 §7.4）。
//!
//! 首期采用 SHA-256。使用 `sha2` crate 提供真正的 SHA-256，
//! 替代 generation 模块的 `DefaultHasher`（非标准哈希）。

use sha2::{Digest, Sha256};

/// 内容哈希器（SHA-256）。
pub struct ContentHasher;

impl ContentHasher {
    /// 计算字节内容的 SHA-256 十六进制摘要。
    pub fn hash_bytes(content: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content);
        let result = hasher.finalize();
        hex_encode(&result)
    }

    /// 计算文件的 SHA-256 十六进制摘要。
    pub fn hash_file(path: &std::path::Path) -> Result<String, std::io::Error> {
        let content = std::fs::read(path)?;
        Ok(Self::hash_bytes(&content))
    }

    /// 判断内容是否为二进制（简单启发式：前 8KB 含 NUL 字节）。
    pub fn is_likely_binary(content: &[u8]) -> bool {
        let check_len = content.len().min(8192);
        content[..check_len].contains(&0)
    }
}

/// 十六进制编码。
fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn hash_bytes_is_deterministic() {
        let h1 = ContentHasher::hash_bytes(b"hello world");
        let h2 = ContentHasher::hash_bytes(b"hello world");
        assert_eq!(h1, h2);
    }

    #[test]
    fn hash_bytes_different_content_produces_different_hash() {
        let h1 = ContentHasher::hash_bytes(b"hello");
        let h2 = ContentHasher::hash_bytes(b"world");
        assert_ne!(h1, h2);
    }

    #[test]
    fn hash_bytes_produces_sha256_length() {
        let h = ContentHasher::hash_bytes(b"test");
        assert_eq!(h.len(), 64); // SHA-256 = 32 bytes = 64 hex chars
    }

    #[test]
    fn hash_bytes_known_vector() {
        // SHA-256 of empty string.
        let h = ContentHasher::hash_bytes(b"");
        assert_eq!(
            h,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn is_likely_binary_detects_null_bytes() {
        assert!(ContentHasher::is_likely_binary(&[0x48, 0x65, 0x00, 0x6c])); // contains NUL
        assert!(!ContentHasher::is_likely_binary(b"hello world")); // pure text
    }
}
