//! 语义指纹 `SemanticFingerprint`（MLT-FV-010 §6.4）。
//!
//! 定义：`SF(M) = H(CanonicalSemanticRepresentation(M))`，其中 `H` 为密码学哈希（本系统统一
//! SHA-256，见 [`modlattice_kernel::ContentDigest`]），`CanonicalSemanticRepresentation` 为
//! 规范化语义表示（统一走 [`modlattice_kernel::canonical::serialize`]，ADR-017 唯一口径）。
//!
//! ## 唯一摘要口径（计划 D6）
//!
//! 指纹一律「先 `canonical::serialize` 规范化、后 `ContentDigest::of_canonical`」，**禁止**对
//! 非规范化输入直接 `ContentDigest::of_bytes`。该纪律由 `tests/canonical_discipline.rs` 源码
//! 扫描机器锁保证（业务侧零命中即红），而非人工 review。
//!
//! ## 能力边界（§6.4:329/331）
//!
//! 语义指纹必须基于规范化语义表示而非源文件字节；且**只能**用于识别「规范化输入是否一致」，
//! **不能**单独证明两个模型在数学意义上语义等价。故本类型只做摘要封装与相等判定，不做任何
//! 等价推断——两指纹不等只说明「规范化表示不同」，不等价于「语义必然不同」（表示可能有冗余）。

use modlattice_kernel::{ContentDigest, DomainResult, canonical};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 语义指纹：对规范化语义表示的内容摘要封装（FV-010 §6.4）。
///
/// 以 [`ContentDigest`] 承载而非裸 `String`（ADR-017「禁止裸 `String` 传递摘要」），
/// 线格式 `#[serde(transparent)]` 透传内层小写十六进制口径，供缓存键（D5）直接组合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SemanticFingerprint(ContentDigest);

impl SemanticFingerprint {
    /// 从**已规范化**文本构造指纹。
    ///
    /// 入参必须来自 [`modlattice_kernel::canonical::serialize`]：直接对非规范化 JSON / 源字节
    /// 求摘要会让「字段顺序等表达差异」污染指纹（§6.4:329 违例，且破坏缓存命中确定性）。
    #[must_use]
    pub fn of_canonical(canonical_repr: &str) -> Self {
        Self(ContentDigest::of_canonical(canonical_repr))
    }

    /// 从语义 JSON 值构造指纹：先规范化再摘要（§6.4「基于规范化语义表示，而非源文件字节」）。
    ///
    /// 复用 ADR-017 唯一入口 [`modlattice_kernel::canonical::serialize`]，不另建规范化口径；
    /// 规范化失败（如超深嵌套、NFC 归一后键冲突）原样以 [`DomainResult`] 上抛，不吞错、不降级。
    pub fn of_semantic_value(value: &Value) -> DomainResult<Self> {
        Ok(Self::of_canonical(&canonical::serialize(value)?))
    }

    /// 底层内容摘要（供缓存键五元组组合，计划 D5/FVP5-04）。
    #[must_use]
    pub fn digest(&self) -> ContentDigest {
        self.0
    }

    /// 小写十六进制文本口径（与 [`ContentDigest::to_hex`] 严格同源）。
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.0.to_hex()
    }
}

impl std::fmt::Display for SemanticFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_hex())
    }
}
