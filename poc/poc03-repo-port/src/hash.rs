//! 内容寻址哈希（SHA-256 十六进制），端口层共用。
//!
//! 与 POC-02 `instance::content_hash` 同源算法，保证「模型内容键」与「证据内容键」口径一致，
//! 便于 ARCH-005 §6.2 的摘要校验与 R-007 不一致检测复用同一凭据。

use sha2::{Digest, Sha256};

/// 计算 UTF-8 文本的 SHA-256 十六进制摘要（小写，无分隔）。
pub fn sha256_hex(content: &str) -> String {
    let mut h = Sha256::new();
    h.update(content.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::sha256_hex;

    #[test]
    fn stable_and_case_sensitive() {
        let a = sha256_hex("modlattice");
        assert_eq!(a, sha256_hex("modlattice"));
        assert_ne!(a, sha256_hex("Modlattice"));
        assert_eq!(a.len(), 64);
        // 已知向量：SHA-256("") = e3b0c442...
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
