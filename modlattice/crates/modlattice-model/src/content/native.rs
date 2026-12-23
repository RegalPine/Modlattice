//! 原生内容引用（MLT-MODEL-IMPL-03 §2「原生内容与统一表示分离」/ MLT-MODEL-03 §5 双表示）。
//!
//! ## 为什么原生语义要单独留一份引用
//!
//! 统一表示（[`crate::ModelContent`] / [`crate::ModelDocument`]）是有损投影：它按 Modlattice
//! 的元素/关系模型重组外部模型，无法承载 XMI profile、BPMN 扩展属性、Structurizr Tags 等
//! 语言专属信息。若投影后即丢弃原文，语言语义就永久损失且无法 Round-trip。
//!
//! [`NativeContentReference`] 因此只保存「原文在哪里、是什么格式、指纹是多少」，**不复制**
//! 统一表示已经承载的语义，也不定义第二套摘要口径：指纹一律走 kernel
//! [`modlattice_kernel::ContentDigest::of_bytes`]（ADR-017 / MC-18）。原文字节本身由内容寻址
//! 存储承载（`modlattice-repository` 的 `ContentStore`），本类型只是它的坐标 + 摘要。
//!
//! 归属模型（`ModelId`）不在此承载——它是 Revision 的职责（IMPL-04 §8），与本 crate 的
//! [`crate::ModelContent`] 同一纪律。

use modlattice_kernel::{ContentDigest, DomainResult};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;
use crate::naming::validate_display_text;

/// 媒体类型（MIME），如 `application/xmi+xml`、`application/bpmn20+xml`、
/// `text/x-structurizr-dsl`。是格式识别的稳定串，非显示名。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MediaType(String);

impl MediaType {
    /// 长度上限（MIME 类型远小于此，取宽松值以防厂商后缀）。
    pub const MAX_CHARS: usize = 128;

    /// 受控构造：非空、无空白与控制字符（媒体类型是标识符，不应含空格/换行）。
    pub fn new(text: &str) -> DomainResult<Self> {
        if text.chars().any(char::is_whitespace) {
            return Err(ModelFailure::InvalidIdentity.error_at(
                "MediaType",
                "媒体类型不得含空白字符",
                "$.media_type",
            ));
        }
        Ok(Self(validate_display_text(
            "MediaType",
            "media_type",
            text,
            Self::MAX_CHARS,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for MediaType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for MediaType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 原生内容引用：格式 + 摘要 + 字节数。它是「统一表示之外，原文被完整保留」这一事实的
/// 凭据；投影不丢未知元素的前提下，原文以本引用坐标回指内容寻址存储。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeContentReference {
    media_type: MediaType,
    content_digest: ContentDigest,
    byte_len: usize,
}

impl NativeContentReference {
    /// 由原生字节构造引用（摘要走唯一口径，禁第二套 canonical）。
    pub fn of_bytes(media_type: MediaType, bytes: &[u8]) -> Self {
        Self {
            media_type,
            content_digest: ContentDigest::of_bytes(bytes),
            byte_len: bytes.len(),
        }
    }

    /// 由已知摘要与长度构造（原文已入内容寻址存储后的回指路径）。
    pub fn from_digest(
        media_type: MediaType,
        content_digest: ContentDigest,
        byte_len: usize,
    ) -> Self {
        Self {
            media_type,
            content_digest,
            byte_len,
        }
    }

    /// 媒体类型。
    pub fn media_type(&self) -> &MediaType {
        &self.media_type
    }

    /// 原生字节摘要（ADR-017 单一口径）。
    pub fn content_digest(&self) -> ContentDigest {
        self.content_digest
    }

    /// 原生字节长度。
    pub fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// 确定性结构表示（进摘要/持久化共用同一形状，键跟随语义而非位置）。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "mediaType": self.media_type.as_str(),
            "contentDigest": self.content_digest.to_hex(),
            "byteLen": self.byte_len,
        })
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn digest_matches_the_single_kernel_digest_of_the_same_bytes() {
        let bytes = b"<x/>";
        let reference =
            NativeContentReference::of_bytes(MediaType::new("application/xmi+xml").unwrap(), bytes);
        // 引用里的摘要必须等于 kernel 的 of_bytes——不得有第二套口径。
        assert_eq!(reference.content_digest(), ContentDigest::of_bytes(bytes));
        assert_eq!(reference.byte_len(), 4);
    }

    #[test]
    fn media_type_rejects_whitespace() {
        assert!(MediaType::new("application/ xmi").is_err());
        assert!(MediaType::new("").is_err());
    }
}
