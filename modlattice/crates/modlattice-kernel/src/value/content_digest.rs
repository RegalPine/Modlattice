//! 内容完整性摘要 `ContentDigest`（MLT-IMPL-03 §5、§9.2、MLT-ADR-017 §Decision 规则 5）。
//!
//! 算法 SHA-256，文本口径**小写十六进制、长度固定 64**。以 `[u8; 32]` 承载而非裸
//! `String`：ADR-017 明令「禁止裸 `String` 传递」，同时避免大小写与长度不一致的两种
//! 文本写法表示同一摘要。
//!
//! 必须与身份分离（§9.2）：
//!
//! - Entity Identity —— 对象是谁；
//! - Content Digest —— 内容是什么（本类型）；
//! - Revision Identity —— 哪次修订；
//! - Version Identity —— 正式发布的版本。
//!
//! 内容变化不得改变 Entity Identity，因此本类型与 [`crate::EntityId`] 之间不存在
//! 双向转换通道（只有 `from_content` 单向派生，且那是身份构造入口）。

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::error::{DomainError, DomainResult, ErrorCategory, code};

/// SHA-256 摘要字节长度。
const DIGEST_BYTES: usize = 32;

/// 内容摘要值对象。
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentDigest([u8; DIGEST_BYTES]);

impl ContentDigest {
    /// 十六进制文本长度（64）。
    pub const HEX_LEN: usize = DIGEST_BYTES * 2;

    /// 对 canonical v1 文本求摘要。
    ///
    /// 入参必须来自 [`crate::value::canonical::serialize`]：直接对非规范化 JSON 求摘要会让
    /// 「字段顺序等表达差异」导致摘要不稳定（IMPL-03 §9.2 末段）。
    pub fn of_canonical(canonical: &str) -> Self {
        Self::of_bytes(canonical.as_bytes())
    }

    /// 对任意字节串求摘要（文件内容寻址存储复用同一算法）。
    pub fn of_bytes(bytes: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        let result = hasher.finalize();
        let mut value = [0u8; DIGEST_BYTES];
        value.copy_from_slice(&result);
        Self(value)
    }

    /// 严格解析十六进制文本：仅接受 64 位小写。
    pub fn from_hex(text: &str) -> DomainResult<Self> {
        let bytes = text.as_bytes();
        if bytes.len() != Self::HEX_LEN
            || !bytes
                .iter()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
        {
            return Err(DomainError::new(
                ErrorCategory::Validation,
                code::INVALID_VALUE,
                format!(
                    "内容摘要必须是 {} 位小写十六进制，实际长度 {}",
                    Self::HEX_LEN,
                    bytes.len()
                ),
            ));
        }
        let mut value = [0u8; DIGEST_BYTES];
        for (index, slot) in value.iter_mut().enumerate() {
            let high = hex_nibble(bytes[index * 2]);
            let low = hex_nibble(bytes[index * 2 + 1]);
            *slot = (high << 4) | low;
        }
        Ok(Self(value))
    }

    /// 摘要字节（内容寻址目录名、SQL BLOB 列使用）。
    pub fn as_bytes(&self) -> &[u8; DIGEST_BYTES] {
        &self.0
    }

    /// 小写十六进制文本（对外唯一文本口径）。
    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(Self::HEX_LEN);
        for byte in &self.0 {
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
        out
    }
}

fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        _ => byte - b'a' + 10,
    }
}

impl fmt::Display for ContentDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl fmt::Debug for ContentDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 只输出前 12 位：完整摘要会淹没日志，且无必要把内容指纹写进运行日志。
        write!(f, "ContentDigest({}…)", &self.to_hex()[..12])
    }
}

impl Serialize for ContentDigest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for ContentDigest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::from_hex(&text).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn hex_round_trip_is_lowercase_and_fixed_length() {
        let digest = ContentDigest::of_canonical("{}");
        let hex = digest.to_hex();
        assert_eq!(hex.len(), ContentDigest::HEX_LEN);
        assert_eq!(hex, hex.to_lowercase());
        assert_eq!(ContentDigest::from_hex(&hex).unwrap(), digest);
        assert_eq!(digest.to_string(), hex);
    }

    #[test]
    fn malformed_digest_text_is_rejected() {
        let valid = ContentDigest::of_canonical("{}").to_hex();
        for bad in [
            valid.to_uppercase(),
            valid[..63].to_string(),
            valid.clone() + "0",
            String::new(),
            format!("{}z", &valid[..63]),
        ] {
            let error = ContentDigest::from_hex(&bad).expect_err("不合规文本必须被拒");
            assert_eq!(error.code, code::INVALID_VALUE);
        }
    }

    #[test]
    fn sha256_golden_vectors_from_independent_implementation() {
        // 期望值由 Python `hashlib` 独立算出，证明本实现的算法选择与文本口径无偏差。
        assert_eq!(
            ContentDigest::of_bytes(b"").to_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            ContentDigest::of_canonical("{}").to_hex(),
            "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
        assert_eq!(
            ContentDigest::of_canonical("[]").to_hex(),
            "4f53cda18c2baa0c0354bb5f9a3ecbe5ed12ab4d8e11ba873c2f11161202b945"
        );
        assert_eq!(
            ContentDigest::of_canonical(r#"{"a":1,"b":[1,2,{"c":null}]}"#).to_hex(),
            "ca68b9d1882fc808ce81fa1404b255c515a64442153e0287ff42453279adabf5"
        );
        // 非 ASCII 原样 UTF-8 输出（不转义）同样是口径的一部分。
        assert_eq!(
            ContentDigest::of_canonical("{\"key\":\"\u{e9}\"}").to_hex(),
            "7df5d813a85c5a24de22daff98195c40c6d8498602e9934d798899c94f78d8e7"
        );
    }
}
