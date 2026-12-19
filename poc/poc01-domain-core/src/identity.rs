//! 稳定领域身份类型（POC-01 §7.2 目标 2 / IMPL-03 重点对象）。
//!
//! 关键不变量（ARCH-015 §8.3 验收）：身份由内容/UUID 驱动，与文件路径和显示名称无关。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use uuid::Uuid;

/// 定义 newtype 身份包装，统一 Debug/Display/Serialize 语义。
macro_rules! identity {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// 生成新的随机身份。
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }
            /// 由已有 UUID 构造（反序列化/查询用）。
            pub fn from_uuid(id: Uuid) -> Self {
                Self(id)
            }
            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }
            /// 由任意稳定字节（如内容哈希）派生确定性身份（UUIDv5 风格）。
            pub fn from_content(namespace: &str, content: &[u8]) -> Self {
                let mut hasher = Sha256::new();
                hasher.update(namespace.as_bytes());
                hasher.update(content);
                let digest = hasher.finalize();
                // 取前 16 字节构造确定性 Uuid（设置 version/variant 便于稳定）。
                let mut bytes = [0u8; 16];
                bytes.copy_from_slice(&digest[..16]);
                bytes[6] = (bytes[6] & 0x0f) | 0x50; // version 5
                bytes[8] = (bytes[8] & 0x3f) | 0x80; // RFC4122 variant
                Self(Uuid::from_bytes(bytes))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

identity!(
    /// 通用资产身份。
    AssetId
);
identity!(
    /// 模型身份：不依赖名称/路径（ARCH-015 §8.3）。
    ModelId
);
identity!(
    /// Schema 身份。
    SchemaId
);
identity!(
    /// 工程项目身份。
    ProjectId
);
identity!(
    /// 修订身份。
    RevisionId
);
identity!(
    /// 版本身份。
    VersionId
);
identity!(
    /// 基线身份。
    BaselineId
);
