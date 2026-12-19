//! 内容摘要（MLT-IMPL-04 §14 `content/content_digest.rs`、§5 表 `ContentDigest` 行）。
//!
//! ## 为什么不新建模型层摘要类型
//!
//! `MLT-IMPL-03 §12` 与 ADR-017 已把「规范化序列化 + SHA-256 摘要」定为**单一口径**，
//! 类型 `ContentDigest` 定义在 `modlattice-kernel::value`。模型层若再包一层
//! `ModelContentDigest`，就会出现两个可互相转换但语义等价的类型，直接违反 ADR-017
//! 「禁止并存第二套 canonical 口径」的结论；F2 已用金标测试锁定该类型的绝对值，
//! 复用即继承那份证据。
//!
//! 因此本模块只做**带文档的再导出**：它标记「摘要属于 Content 语义」这一归属，
//! 不提供任何新构造入口，也不定义新别名类型。摘要的计算入口只有一个
//! （[`modlattice_kernel::canonical`]），本 crate 内的调用点是
//! [`crate::ModelContent::digest`] 与 [`crate::ModelDocument::digest`]。
//!
//! [`crate::ModelContent::digest`]: crate::ModelContent::digest
//! [`crate::ModelDocument::digest`]: crate::ModelDocument::digest

pub use modlattice_kernel::ContentDigest;

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::ContentDigest;
    use modlattice_kernel::canonical;

    #[test]
    fn the_model_layer_alias_is_the_kernel_type_itself() {
        // 同一类型而非可转换的两个类型：赋值兼容即证据。
        let value = serde_json::json!({"b": 1, "a": [3, 1, 2]});
        let digest: ContentDigest = canonical::digest(&value).unwrap();
        assert_eq!(digest.to_hex().len(), ContentDigest::HEX_LEN);
        assert_eq!(
            digest,
            ContentDigest::of_canonical(&canonical::serialize(&value).unwrap())
        );
    }
}
