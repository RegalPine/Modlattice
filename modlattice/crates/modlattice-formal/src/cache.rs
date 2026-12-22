//! 验证缓存：缓存键 `CacheKey` 与元数据 `VerificationCacheEntry`（MLT-FV-010 §13）。
//!
//! ## 缓存键 ≠ 回执五元组（计划 D5，务必区分）
//!
//! - [`crate::cache::CacheKey`] 承载 §13.2 的**缓存键五元组** `(PO_Fingerprint, Context_Fingerprint,
//!   Semantic_Version, Engine_Version, Configuration)`（+ §13.2:816「影响结果的其他依赖」）；
//! - 而 `application::verification::outcome::VerificationFiveTuple` 是**回执身份五元组**
//!   `(model_id, revision_id, content_digest, engine_id, engine_version)`。二者语义不同，
//!   本模块**不复用、不重命名**旧类型（复用会使场景 F「改 Engine_Version 必击穿」假绿）。
//!
//! ## 唯一摘要口径（计划 D6）
//!
//! 键 = `canonical::serialize(五元组) → ContentDigest::of_canonical`，禁对非规范化输入直接
//! `of_bytes`（`tests/canonical_discipline.rs` 机器锁覆盖本文件）。
//!
//! ## §13.4 命中七检 = 命中≠结论自动有效
//!
//! [`crate::cache::VerificationCacheEntry::is_valid_on_hit`] 逐条核验输入/语义/假设/依赖/配置/证据/失效七项，
//! 任一不满足即拒绝复用（§13.4:855「缓存命中不代表验证结论自动有效」）。

use modlattice_kernel::{ContentDigest, Timestamp, canonical};
use serde_json::{Value, json};

/// 缓存键入参（§13.2 五分量 + §13.2:816 影响结果的其他依赖）。
#[derive(Debug, Clone)]
pub struct CacheKeyInput {
    /// 证明义务语义指纹（PO_Fingerprint，非 model 文件名/ID）。
    pub po_fingerprint: String,
    /// 上下文指纹（Context_Fingerprint：模型/修订内容摘要等）。
    pub context_fingerprint: String,
    /// 语义版本（Semantic_Version：验证语义/规则口径版本）。
    pub semantic_version: String,
    /// 引擎版本（Engine_Version：场景 F 反向击穿维度）。
    pub engine_version: String,
    /// 配置（Configuration：影响裁决的配置对象）。
    pub configuration: Value,
    /// 假设摘要（§13.2:816 其他依赖之一）。
    pub assumptions_hash: String,
    /// 依赖摘要（§13.2:816 其他依赖之一）。
    pub dependencies_hash: String,
    /// 校验器版本（§13.2:816 其他依赖之一）。
    pub checker_version: String,
}

/// 缓存键构造错误（「缺一即不合格」的类型层实现）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheKeyError {
    /// 五分量之一为空（§13.2「不能仅用文件名/PO ID/版本号」的前提是各分量齐备）。
    MissingComponent(&'static str),
    /// 规范化失败（配置值超深等，透传 canonical 口径错误，不吞错）。
    Canonical(String),
}

impl std::fmt::Display for CacheKeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheKeyError::MissingComponent(name) => {
                write!(f, "缓存键缺少分量 {name}（§13.2 缺一即不合格）")
            }
            CacheKeyError::Canonical(reason) => write!(f, "缓存键规范化失败: {reason}"),
        }
    }
}

impl std::error::Error for CacheKeyError {}

/// 缓存键：§13.2 五元组的规范化内容摘要。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CacheKey(ContentDigest);

impl CacheKey {
    /// 由输入计算缓存键：五分量任一空 → `Err(MissingComponent)`；否则 canonical 后取摘要。
    pub fn compute(input: &CacheKeyInput) -> Result<Self, CacheKeyError> {
        for (name, value) in [
            ("PO_Fingerprint", input.po_fingerprint.as_str()),
            ("Context_Fingerprint", input.context_fingerprint.as_str()),
            ("Semantic_Version", input.semantic_version.as_str()),
            ("Engine_Version", input.engine_version.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(CacheKeyError::MissingComponent(name));
            }
        }
        // Configuration 是对象：`Null` 视为未提供（缺一即不合格）。
        if input.configuration.is_null() {
            return Err(CacheKeyError::MissingComponent("Configuration"));
        }
        let value = json!({
            "po_fingerprint": input.po_fingerprint,
            "context_fingerprint": input.context_fingerprint,
            "semantic_version": input.semantic_version,
            "engine_version": input.engine_version,
            "configuration": input.configuration,
            "assumptions_hash": input.assumptions_hash,
            "dependencies_hash": input.dependencies_hash,
            "checker_version": input.checker_version,
        });
        let text = canonical::serialize(&value).map_err(|e| CacheKeyError::Canonical(e.message))?;
        Ok(Self(ContentDigest::of_canonical(&text)))
    }

    /// 小写十六进制文本口径（作内存缓存 `BTreeMap` 的排序键）。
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

/// §13.5 缓存失效原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidationReason {
    /// TTL 过期。
    TtlExpired,
    /// 依赖变化。
    DependencyChanged,
    /// 语义变化。
    SemanticChanged,
    /// 引擎版本变化（场景 F 反向击穿）。
    EngineVersionChanged,
    /// 策略变化。
    PolicyChanged,
    /// 证据损坏。
    ArtifactCorrupted,
    /// 人工失效。
    ManualInvalidation,
}

impl InvalidationReason {
    /// 稳定标识串（§13.5 词表）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            InvalidationReason::TtlExpired => "TTL_EXPIRED",
            InvalidationReason::DependencyChanged => "DEPENDENCY_CHANGED",
            InvalidationReason::SemanticChanged => "SEMANTIC_CHANGED",
            InvalidationReason::EngineVersionChanged => "ENGINE_VERSION_CHANGED",
            InvalidationReason::PolicyChanged => "POLICY_CHANGED",
            InvalidationReason::ArtifactCorrupted => "ARTIFACT_CORRUPTED",
            InvalidationReason::ManualInvalidation => "MANUAL_INVALIDATION",
        }
    }

    /// 失效原因词表（§13.5 七种）。
    pub const ALL: [InvalidationReason; 7] = [
        InvalidationReason::TtlExpired,
        InvalidationReason::DependencyChanged,
        InvalidationReason::SemanticChanged,
        InvalidationReason::EngineVersionChanged,
        InvalidationReason::PolicyChanged,
        InvalidationReason::ArtifactCorrupted,
        InvalidationReason::ManualInvalidation,
    ];
}

/// §13.3 `validity_status`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidityStatus {
    /// 有效。
    Valid,
    /// 已失效。
    Invalid,
}

/// §13.4 命中七检中某一检不满足（映射到最贴切的失效语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitCheckFailure {
    /// 输入不一致。
    Input,
    /// 语义不一致。
    Semantic,
    /// 假设不一致。
    Assumptions,
    /// 依赖不一致。
    Dependencies,
    /// 配置不一致。
    Configuration,
    /// 证据不完整。
    Evidence,
    /// 缓存已失效（附具体原因）。
    Validity(InvalidationReason),
}

/// 命中复核探针：本轮请求重新导出的可比对分量（§13.4 七检的当前侧输入）。
#[derive(Debug, Clone)]
pub struct HitProbe<'a> {
    /// 当前 PO 指纹。
    pub po_fingerprint: &'a str,
    /// 当前上下文指纹。
    pub context_fingerprint: &'a str,
    /// 当前语义版本。
    pub semantic_version: &'a str,
    /// 当前引擎版本。
    pub engine_version: &'a str,
    /// 当前配置。
    pub configuration: &'a Value,
    /// 当前假设摘要。
    pub assumptions_hash: &'a str,
    /// 当前依赖摘要。
    pub dependencies_hash: &'a str,
    /// 本轮证据是否完整（§13.4「证据完整」）。
    pub evidence_complete: bool,
}

/// 验证缓存条目（§13.3 元数据形状 + §13.4/§13.5 判定行为）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationCacheEntry {
    /// 缓存键。
    pub cache_key: CacheKey,
    /// 证明义务指纹（PO_Fingerprint）。
    pub proof_obligation_fingerprint: String,
    /// 上下文指纹。
    pub context_fingerprint: String,
    /// 语义版本。
    pub semantic_version: String,
    /// 引擎版本。
    pub engine_version: String,
    /// 校验器版本。
    pub checker_version: String,
    /// 配置摘要。
    pub configuration_hash: String,
    /// 假设摘要。
    pub assumptions_hash: String,
    /// 依赖摘要。
    pub dependencies_hash: String,
    /// 缓存结果（opaque，应用侧回填义务行）。
    pub result: Value,
    /// 证据工件引用（§13.4「证据完整」判据之一：非空）。
    pub artifact_refs: Vec<String>,
    /// 信任级别（§13.3；无独立契约字段时由既有组合表达，见 Finding）。
    pub trust_level: String,
    /// 创建时刻。
    pub created_at: Timestamp,
    /// 最近访问时刻（有界缓存驱逐序）。
    pub last_accessed_at: Timestamp,
    /// 有效态。
    pub validity_status: ValidityStatus,
    /// TTL 秒（`None` = 不过期）。
    pub ttl_seconds: Option<i64>,
    /// 失效原因（仅 `Invalid` 时有值）。
    pub invalidation: Option<InvalidationReason>,
}

/// 配置对象的规范化摘要（§13.2 Configuration 维度；D6 唯一口径）。
fn config_hash(configuration: &Value) -> String {
    // 经 canonical 后取 of_canonical，绝不 of_bytes 直取（本文件受 canonical_discipline 锁覆盖）。
    canonical::serialize(configuration)
        .map(|c| ContentDigest::of_canonical(&c).to_hex())
        .unwrap_or_default()
}

impl VerificationCacheEntry {
    /// 缓存未命中回填：由输入计算键并落 §13.3 元数据（miss 后写路径）。
    pub fn record(
        input: &CacheKeyInput,
        result: Value,
        artifact_refs: Vec<String>,
        trust_level: String,
        created_at: Timestamp,
        ttl_seconds: Option<i64>,
    ) -> Result<Self, CacheKeyError> {
        let cache_key = CacheKey::compute(input)?;
        Ok(Self {
            cache_key,
            proof_obligation_fingerprint: input.po_fingerprint.clone(),
            context_fingerprint: input.context_fingerprint.clone(),
            semantic_version: input.semantic_version.clone(),
            engine_version: input.engine_version.clone(),
            checker_version: input.checker_version.clone(),
            configuration_hash: config_hash(&input.configuration),
            assumptions_hash: input.assumptions_hash.clone(),
            dependencies_hash: input.dependencies_hash.clone(),
            result,
            artifact_refs,
            trust_level,
            created_at,
            last_accessed_at: created_at,
            validity_status: ValidityStatus::Valid,
            ttl_seconds,
            invalidation: None,
        })
    }

    /// §13.4 命中七检：任一不满足即 `Err(HitCheckFailure)`（命中≠结论自动有效）。
    ///
    /// 逐项独立可判定：输入→语义→假设→依赖→配置→证据→失效（含场景 F 引擎版本）。
    pub fn is_valid_on_hit(
        &self,
        probe: &HitProbe<'_>,
        now: Timestamp,
    ) -> Result<(), HitCheckFailure> {
        // ① 输入一致。
        if probe.po_fingerprint != self.proof_obligation_fingerprint
            || probe.context_fingerprint != self.context_fingerprint
        {
            return Err(HitCheckFailure::Input);
        }
        // ② 语义一致。
        if probe.semantic_version != self.semantic_version {
            return Err(HitCheckFailure::Semantic);
        }
        // ③ 假设一致。
        if probe.assumptions_hash != self.assumptions_hash {
            return Err(HitCheckFailure::Assumptions);
        }
        // ④ 依赖一致。
        if probe.dependencies_hash != self.dependencies_hash {
            return Err(HitCheckFailure::Dependencies);
        }
        // ⑤ 配置一致。
        if config_hash(probe.configuration) != self.configuration_hash {
            return Err(HitCheckFailure::Configuration);
        }
        // ⑥ 证据完整。
        if !probe.evidence_complete || self.artifact_refs.is_empty() {
            return Err(HitCheckFailure::Evidence);
        }
        // ⑦ 缓存未失效：有效态 + 引擎版本匹配（场景 F 反向击穿）+ TTL 未到。
        if self.validity_status != ValidityStatus::Valid {
            return Err(HitCheckFailure::Validity(
                self.invalidation
                    .unwrap_or(InvalidationReason::ManualInvalidation),
            ));
        }
        if probe.engine_version != self.engine_version {
            return Err(HitCheckFailure::Validity(
                InvalidationReason::EngineVersionChanged,
            ));
        }
        if self.is_ttl_expired(now) {
            return Err(HitCheckFailure::Validity(InvalidationReason::TtlExpired));
        }
        Ok(())
    }

    /// TTL 是否已过期（§13.5 TTL_EXPIRED）。
    #[must_use]
    pub fn is_ttl_expired(&self, now: Timestamp) -> bool {
        match self.ttl_seconds {
            Some(ttl) => {
                now.unix_nanos() > self.created_at.unix_nanos() + i128::from(ttl) * 1_000_000_000
            }
            None => false,
        }
    }

    /// 主动失效（§13.5）：置 `Invalid` 并记录原因。
    pub fn invalidate(&mut self, reason: InvalidationReason) {
        self.validity_status = ValidityStatus::Invalid;
        self.invalidation = Some(reason);
    }
}
