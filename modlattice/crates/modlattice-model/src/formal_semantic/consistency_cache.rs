//! 一致性缓存键单独命名（MLT-MODEL-POC-17 §8.4 / MDP7-03，MC-14）。
//!
//! 计划 MC-14 明令：缓存键以 MLT-FV-010 §13.2 与现仓 `modlattice-formal::cache::CacheKey`（证明
//! 缓存键）为准，**MODEL 侧一致性缓存键单独命名，不得与证明缓存键混用**。本模块即该「单独命名」
//! 的类型载体——[`ConsistencyCacheKey`]。
//!
//! ## 与证明缓存键的关系（同口径、不同名、不互转）
//!
//! - **同口径**：一律 `modlattice_kernel::canonical::serialize → ContentDigest::of_canonical`
//!   （ADR-017 唯一摘要纪律，禁 `of_bytes` 直取）；
//! - **不同名/不互转**：`ConsistencyCacheKey` 是 model 层独立 newtype，与 formal 的 `CacheKey`
//!   无转换、无共享（model→kernel 叶子依赖，本就不 import formal）；键成分也不同（一致性键含
//!   FSIR/Mapping/Assumption/Abstraction/Backend 维度，证明键是 PO/Context/Semantic/Engine/Config
//!   五元组）。**改一侧维度绝不击穿另一侧**（防 FVP5-F-2「场景 F 击穿假绿」）。
//!
//! ## 缺分量即不合格（硬判据）
//!
//! [`ConsistencyCacheKey::compute`] 对关键分量空值一律 `Err`——不以空串成键（否则缓存假命中）。

use modlattice_kernel::{ContentDigest, canonical};
use serde_json::{Value, json};

/// 一致性缓存键入参（POC-17 §8.4 键成分）。
#[derive(Debug, Clone)]
pub struct ConsistencyCacheKeyInput {
    /// 义务指纹（Obligation Hash）。
    pub obligation_hash: String,
    /// FSIR 语义摘要（FSIR Hash）。
    pub fsir_hash: String,
    /// 形式化映射版本/摘要（Mapping Hash）。
    pub mapping_hash: String,
    /// 假设集摘要（Assumption Hash）。
    pub assumption_hash: String,
    /// 抽象集摘要（Abstraction Hash）。
    pub abstraction_hash: String,
    /// 后端标识/版本（Backend Version）。
    pub backend_version: String,
    /// 信任策略版本（Trust Policy Version）。
    pub trust_policy_version: String,
    /// 影响一致性判定的配置对象（Configuration；`Null` 视为未提供）。
    pub configuration: Value,
}

/// 一致性缓存键构造错误（「缺一即不合格」的类型层实现）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsistencyCacheKeyError {
    /// 关键分量之一为空。
    MissingComponent(&'static str),
    /// 规范化失败（透传 canonical 口径错误，不吞错）。
    Canonical(String),
}

impl std::fmt::Display for ConsistencyCacheKeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsistencyCacheKeyError::MissingComponent(name) => {
                write!(f, "一致性缓存键缺少分量 {name}（POC-17 §8.4 缺一即不合格）")
            }
            ConsistencyCacheKeyError::Canonical(reason) => {
                write!(f, "一致性缓存键规范化失败: {reason}")
            }
        }
    }
}

impl std::error::Error for ConsistencyCacheKeyError {}

/// 一致性缓存键：POC-17 §8.4 键成分的规范化内容摘要（与证明 `CacheKey` 独立、不互转）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConsistencyCacheKey(ContentDigest);

impl ConsistencyCacheKey {
    /// 由输入计算一致性缓存键：关键分量任一空 → `Err(MissingComponent)`；否则 canonical 后取摘要。
    ///
    /// # Errors
    ///
    /// [`ConsistencyCacheKeyError::MissingComponent`]：关键分量为空；
    /// [`ConsistencyCacheKeyError::Canonical`]：配置值超深等规范化失败。
    pub fn compute(input: &ConsistencyCacheKeyInput) -> Result<Self, ConsistencyCacheKeyError> {
        for (name, value) in [
            ("ObligationHash", input.obligation_hash.as_str()),
            ("FsirHash", input.fsir_hash.as_str()),
            ("MappingHash", input.mapping_hash.as_str()),
            ("AssumptionHash", input.assumption_hash.as_str()),
            ("AbstractionHash", input.abstraction_hash.as_str()),
            ("BackendVersion", input.backend_version.as_str()),
            ("TrustPolicyVersion", input.trust_policy_version.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ConsistencyCacheKeyError::MissingComponent(name));
            }
        }
        // Configuration 是对象：`Null` 视为未提供（缺一即不合格）。
        if input.configuration.is_null() {
            return Err(ConsistencyCacheKeyError::MissingComponent("Configuration"));
        }
        let value = json!({
            "obligation_hash": input.obligation_hash,
            "fsir_hash": input.fsir_hash,
            "mapping_hash": input.mapping_hash,
            "assumption_hash": input.assumption_hash,
            "abstraction_hash": input.abstraction_hash,
            "backend_version": input.backend_version,
            "trust_policy_version": input.trust_policy_version,
            "configuration": input.configuration,
        });
        let text = canonical::serialize(&value)
            .map_err(|e| ConsistencyCacheKeyError::Canonical(e.message))?;
        Ok(Self(ContentDigest::of_canonical(&text)))
    }

    /// 小写十六进制文本口径（作缓存表排序键）。
    #[must_use]
    pub fn to_hex(&self) -> String {
        self.0.to_hex()
    }

    /// 底层内容摘要。
    #[must_use]
    pub fn digest(&self) -> ContentDigest {
        self.0
    }
}
