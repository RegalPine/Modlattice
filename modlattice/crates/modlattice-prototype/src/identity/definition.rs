//! Prototype 聚合定义（MLT-ARCH-008 §4.1、MLT-08-01 §3）。
//!
//! `PrototypeDefinition` 持有 Prototype 的身份、名称、描述、分类与当前最新
//! 版本信息。它是 Registry 中注册和查询的基本单元。
//!
//! ## 身份与名称分离
//!
//! `PrototypeId` 由 kernel 分配或内容派生，`name` 只是人读标签——名称变更不改身份
//! （ARCH-008 §4.1「`prototype_id` 是稳定身份，不应依赖文件夹名称或展示名称」）。

use modlattice_kernel::{PrototypeId, Timestamp};
use serde::{Deserialize, Serialize};

use crate::category::PrototypeCategory;
use crate::identity::version::PrototypeVersion;
use crate::lifecycle::PrototypeLifecycleStatus;

/// Prototype 的人读名称（不参与身份）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PrototypeName(String);

impl PrototypeName {
    /// 构造名称。
    ///
    /// # Errors
    ///
    /// 空字符串或超长（>200 字符）返回错误。
    pub fn new(text: impl Into<String>) -> modlattice_kernel::DomainResult<Self> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err(crate::error::PrototypeFailure::InvalidIdentity
                .error("PrototypeName", "name must not be empty"));
        }
        if text.len() > 200 {
            return Err(crate::error::PrototypeFailure::InvalidIdentity.error(
                "PrototypeName",
                format!("name exceeds 200 characters: {}", text.len()),
            ));
        }
        Ok(Self(text))
    }

    /// 取回文本内容。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Prototype 聚合（MLT-ARCH-008 §4.1 字段建议表）。
///
/// 持有身份、名称、描述、分类、生命周期状态与最新版本号。
/// 本类型**不持有** Manifest 内容或 Package 数据——那些由版本记录承载。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrototypeDefinition {
    /// 稳定身份（kernel newtype）。
    prototype_id: PrototypeId,
    /// 人读名称（不参与身份）。
    name: PrototypeName,
    /// 简短描述。
    description: String,
    /// 主分类。
    category: PrototypeCategory,
    /// 当前生命周期状态。
    status: PrototypeLifecycleStatus,
    /// 最新版本号（若无发布版本则为 `None`）。
    latest_version: Option<PrototypeVersion>,
    /// 创建时间戳。
    created_at: Timestamp,
    /// 最近更新时间戳。
    updated_at: Timestamp,
    /// 标签（用于发现与筛选）。
    tags: Vec<String>,
}

impl PrototypeDefinition {
    /// 创建新的 Prototype 定义（初始状态为 `Draft`，无发布版本）。
    pub fn create(
        prototype_id: PrototypeId,
        name: PrototypeName,
        description: impl Into<String>,
        category: PrototypeCategory,
        now: Timestamp,
    ) -> Self {
        Self {
            prototype_id,
            name,
            description: description.into(),
            category,
            status: PrototypeLifecycleStatus::Draft,
            latest_version: None,
            created_at: now,
            updated_at: now,
            tags: Vec::new(),
        }
    }

    /// 取回 Prototype 身份。
    pub fn prototype_id(&self) -> PrototypeId {
        self.prototype_id
    }

    /// 取回名称。
    pub fn name(&self) -> &PrototypeName {
        &self.name
    }

    /// 取回描述。
    pub fn description(&self) -> &str {
        &self.description
    }

    /// 取回分类。
    pub fn category(&self) -> PrototypeCategory {
        self.category
    }

    /// 取回生命周期状态。
    pub fn status(&self) -> PrototypeLifecycleStatus {
        self.status
    }

    /// 取回最新版本号。
    pub fn latest_version(&self) -> Option<PrototypeVersion> {
        self.latest_version
    }

    /// 取回创建时间。
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }

    /// 取回更新时间。
    pub fn updated_at(&self) -> Timestamp {
        self.updated_at
    }

    /// 取回标签。
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// 添加标签（去重）。
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        let tag = tag.into();
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
        self
    }

    /// 更新最新版本号并推进时间戳。
    pub fn set_latest_version(&mut self, version: PrototypeVersion, now: Timestamp) {
        self.latest_version = Some(version);
        self.updated_at = now;
    }

    /// 转换生命周期状态（经领域方法，不直接暴露 setter）。
    ///
    /// # Errors
    ///
    /// 非法转换返回错误。
    pub fn transition_to(
        &mut self,
        target: PrototypeLifecycleStatus,
        now: Timestamp,
    ) -> modlattice_kernel::DomainResult<()> {
        self.status.transition_to(target)?;
        self.updated_at = now;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::Timestamp;

    fn now() -> Timestamp {
        Timestamp::now_utc()
    }

    fn make_def() -> PrototypeDefinition {
        let id = PrototypeId::generate();
        let name = PrototypeName::new("React Web App").unwrap();
        PrototypeDefinition::create(
            id,
            name,
            "A React prototype",
            PrototypeCategory::Application,
            now(),
        )
    }

    #[test]
    fn new_definition_starts_as_draft_with_no_version() {
        let def = make_def();
        assert_eq!(def.status(), PrototypeLifecycleStatus::Draft);
        assert!(def.latest_version().is_none());
    }

    #[test]
    fn identity_is_stable() {
        let def = make_def();
        let id = def.prototype_id();
        assert_eq!(def.prototype_id(), id);
    }

    #[test]
    fn name_change_does_not_affect_identity() {
        let mut def = make_def();
        let id_before = def.prototype_id();
        def.name = PrototypeName::new("Renamed").unwrap();
        assert_eq!(def.prototype_id(), id_before);
    }

    #[test]
    fn set_latest_version_updates_fields() {
        let mut def = make_def();
        let v = PrototypeVersion::new(1, 0, 0).unwrap();
        let t = now();
        def.set_latest_version(v, t);
        assert_eq!(def.latest_version(), Some(v));
        assert_eq!(def.updated_at(), t);
    }

    #[test]
    fn tags_are_deduplicated() {
        let def = make_def().with_tag("rust").with_tag("web").with_tag("rust");
        assert_eq!(def.tags().len(), 2);
    }

    #[test]
    fn empty_name_is_rejected() {
        assert!(PrototypeName::new("").is_err());
        assert!(PrototypeName::new("   ").is_err());
    }

    #[test]
    fn serde_round_trip() {
        let def = make_def().with_tag("test");
        let json = serde_json::to_string(&def).unwrap();
        let def2: PrototypeDefinition = serde_json::from_str(&json).unwrap();
        assert_eq!(def.prototype_id(), def2.prototype_id());
        assert_eq!(def.name().as_str(), def2.name().as_str());
        assert_eq!(def.category(), def2.category());
    }
}
