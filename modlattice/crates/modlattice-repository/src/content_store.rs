//! 内容存储端口（MLT-IMPL-06 §9.3 / ADR-014）。
//!
//! ## 为什么内容不进 DB 主表
//!
//! §9.3 的建议是「首期优先把规范化内容存 SQLite，减少双写复杂性」，但同一节也写明
//! **「禁止假设 SQLite 事务能够同时保证外部文件系统写入的原子性」**。ADR-014（已 ACCEPTED）
//! 选择的方案是：`repo.db` 只存**指针与元数据**，内容走 `<data_dir>/content/` 的
//! SHA-256 内容寻址目录，写入用 `tmp → rename` 保证单文件原子落地。
//!
//! 本端口按 ADR-014 落地，偏离 §9.3 的建议口径，理由记录在
//! `docs/implementation/F5-evidence.md`：
//!
//! - 内容寻址让「摘要即键」，`detect_inconsistency()` 与 §15 第 11 项（损坏内容识别）
//!   才有独立于数据库的验证对象；若内容只是表里的一个 TEXT 列，摘要校验会退化成
//!   「与自身比较」。
//! - 两阶段写入协议（ADR-004 §3）正是 §9.3 要求的「明确的写入与恢复协议」：
//!   先落地不可变内容，再在单事务里推进指针，崩溃窗口由 `recover()` 三分支收敛。
//! - 双写的代价被内容寻址吸收：同一内容重复写入是幂等的，孤儿 blob 不影响领域事实。
//!
//! ## 键的口径
//!
//! 键是 [`ContentDigest`]（SHA-256，64 位小写十六进制），不是文件名也不是自增 id。
//! 因此本端口**没有** list/delete：不可变内容集合的清理属存储治理，不属领域端口
//! （阶段 1 不实现 GC，已登记为缺口）。

use modlattice_kernel::ContentDigest;
use modlattice_model::ModelContent;

use crate::error::{RepositoryError, RepositoryResult};

/// 规范化内容文本：ADR-017 canonical v1 的唯一口径（端口侧提供，适配器不得各写一套）。
///
/// 返回串与 [`ModelContent::digest()`] 严格同源：`ContentDigest::of_bytes(text)` 必须等于
/// `content.digest()`。这是「内容寻址键 == 摘要」的前提。
pub fn canonical_content_text(content: &ModelContent) -> RepositoryResult<String> {
    modlattice_kernel::canonical::serialize(&content.to_value())
        .map_err(|error| RepositoryError::serialization(error.message))
}

/// 不可变内容存储（键为内容摘要）。
pub trait ContentStore: Send + Sync {
    /// 原子落地：写入临时文件后 rename；已存在同键同内容视为成功（幂等）。
    ///
    /// 适配器必须在写入前校验 `ContentDigest::of_bytes(bytes) == digest`，
    /// 否则会把「与摘要不符的字节」登记成不可变内容，让后续一致性检测失去意义。
    fn put(&self, digest: &ContentDigest, bytes: &[u8]) -> RepositoryResult<()>;

    /// 读取内容；不存在返回 `None`（不报错——缺失本身是一致性检测的输入）。
    fn get(&self, digest: &ContentDigest) -> RepositoryResult<Option<Vec<u8>>>;

    /// 是否存在。
    fn exists(&self, digest: &ContentDigest) -> RepositoryResult<bool>;
}

/// 修订内容的完整读回结果：字节 + 反序列化后的领域内容。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedContent {
    /// 落地的规范化文本。
    pub text: String,
    /// 还原的模型内容。
    pub content: ModelContent,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::{ContentDigest, EntityId, SchemaId};
    use modlattice_model::{SchemaReference, SchemaVersion};

    fn content() -> ModelContent {
        let reference = SchemaReference::new(
            SchemaId::new(EntityId::now_v7()),
            SchemaVersion::new("1.0.0").unwrap(),
        );
        // 键序故意乱序：canonical 口径必须消除表达差异。
        ModelContent::new(
            reference,
            serde_json::json!({ "zebra": 1, "alpha": { "y": [3, 1, 2], "x": "中文" } }),
        )
        .unwrap()
    }

    #[test]
    fn canonical_text_is_digest_source() {
        let content = content();
        let text = canonical_content_text(&content).unwrap();
        assert_eq!(
            ContentDigest::of_bytes(text.as_bytes()).to_hex(),
            content.digest().unwrap().to_hex(),
            "内容寻址键必须等于内容摘要，否则一致性检测失去独立判据"
        );
    }

    #[test]
    fn canonical_text_is_key_order_insensitive() {
        let reference = SchemaReference::new(
            SchemaId::new(EntityId::now_v7()),
            SchemaVersion::new("1.0.0").unwrap(),
        );
        // 同一语义内容，两种键插入顺序 + 两种数组顺序无关字段。
        let first = ModelContent::new(
            reference.clone(),
            serde_json::json!({ "zebra": 1, "alpha": { "y": [3, 1, 2], "x": "中文" } }),
        )
        .unwrap();
        let second = ModelContent::new(
            reference,
            serde_json::json!({ "alpha": { "x": "中文", "y": [3, 1, 2] }, "zebra": 1 }),
        )
        .unwrap();
        assert_eq!(
            canonical_content_text(&first).unwrap(),
            canonical_content_text(&second).unwrap(),
            "表达差异不得影响规范化文本（ADR-017）"
        );
        assert_eq!(
            first.digest().unwrap().to_hex(),
            second.digest().unwrap().to_hex()
        );
    }
}
