//! 模型类型与类型注册表（MLT-IMPL-04 §6）。
//!
//! ## 两条纪律
//!
//! 1. **`ModelLayer` 与 `ModelType` 分离**（§6 末段）：层级表达抽象层次，类型表达具体
//!    类别。两者的联结由**注册表条目**给出，不由 `Model` 内部的 `match` 给出。
//! 2. **新增模型类型不改核心运行时**（§6 尾句）：`Model` / `ModelRevision` / `ModelVersion`
//!    / `ModelBaseline` 的构造与演进路径里**没有任何按模型类型分支的 `match`**，全部经
//!    [`ModelTypeRegistry::resolve`] 查询。`tests/type_registry_extensibility.rs` 用「运行期
//!    注册一个全新类型 → 直接走完创建/修订/发布/基线全链」证明这一点。
//!
//! ## 不做的事
//!
//! 不用 feature/编译期枚举穷举类型（那会把「新增类型」变成改核心代码）；不在阶段 1
//! 引入类型的 Schema 绑定（Schema 归属由 `MLT-IMPL-05` §12 与 ADR-018 处理，本处只登记
//! 类型所属层级与显示名）。

use std::collections::HashMap;

use modlattice_kernel::DomainResult;
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;
use crate::layer::ModelLayer;
use crate::naming::validate_dotted_key;

/// 模型类型键：点分隔的小写稳定标识（如 `taskflow.task`、`domain.entity`）。
///
/// 键是**跨资产引用用的稳定串**，不是显示名；显示名变化不得改变键，因此键在构造期
/// 严格校验（小写字母/数字分段，`a.b.c` 形式，1~5 段，总长 ≤128）。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelTypeKey(String);

impl ModelTypeKey {
    /// 长度上限：与 kernel `event_type` 的 128 字节纪律对齐，便于契约对账。
    pub const MAX_LEN: usize = 128;

    /// 受控构造：校验失败返回 `Validation / INVALID_ARGUMENT`。
    pub fn new(text: &str) -> DomainResult<Self> {
        // 语法口径与元素类别键、关系类别键共用（`naming::validate_dotted_key`）。
        Ok(Self(validate_dotted_key(
            "ModelTypeKey",
            "model_type",
            text,
            5,
            Self::MAX_LEN,
        )?))
    }

    /// 文本形式。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for ModelTypeKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::str::FromStr for ModelTypeKey {
    type Err = modlattice_kernel::DomainError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::new(text)
    }
}

// 序列化形式即键文本：注册表条目与持久化列值共用同一串。
impl Serialize for ModelTypeKey {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ModelTypeKey {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(serde::de::Error::custom)
    }
}

/// 已登记的模型类型定义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelTypeDefinition {
    /// 稳定键。
    pub key: ModelTypeKey,
    /// 所属层级（§6：层级与类型是两个维度，此处是**登记关系**而非类型继承）。
    pub layer: ModelLayer,
    /// 人类可读名，可随文案变化，不参与身份与摘要。
    pub display_name: String,
}

impl ModelTypeDefinition {
    /// 构造一个登记条目。
    pub fn new(key: ModelTypeKey, layer: ModelLayer, display_name: impl Into<String>) -> Self {
        Self {
            key,
            layer,
            display_name: display_name.into(),
        }
    }
}

/// 模型类型注册表。
///
/// 阶段 1 为进程内可变注册表（`Send + Sync` 由 `&mut self` 写入口保证）；进程间共享
/// 与持久化属 `MLT-IMPL-07` 的 Registry 议题，不在此解决。
#[derive(Debug, Clone, Default)]
pub struct ModelTypeRegistry {
    entries: HashMap<String, ModelTypeDefinition>,
}

impl ModelTypeRegistry {
    /// 空注册表。
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记类型。同键重复登记视为冲突而不是覆盖——静默覆盖会让已入库模型的层级归属
    /// 在重启后改变，属 IMPL-04 §6 不可接受的行为。
    pub fn register(&mut self, definition: ModelTypeDefinition) -> DomainResult<()> {
        if let Some(existing) = self.entries.get(definition.key.as_str()) {
            // 重复登记归 Conflict / INVALID_STATE：注册表当前状态不允许该操作，
            // 不引入「资源已存在」第五种写法（L2 码表未给该语义与它同义的码）。
            return Err(ModelFailure::InvalidState.error(
                "ModelTypeRegistry",
                format!(
                    "类型键 `{}` 已登记为 {}（显示名 {:?}），不得静默覆盖",
                    definition.key, existing.layer, existing.display_name
                ),
            ));
        }
        self.entries
            .insert(definition.key.as_str().to_string(), definition);
        Ok(())
    }

    /// 解析类型；未登记返回 `NotFound / RESOURCE_NOT_FOUND`（与「无权看到」区分，
    /// 后者由 F6 授权层给出 Authorization）。
    pub fn resolve(&self, key: &ModelTypeKey) -> DomainResult<&ModelTypeDefinition> {
        self.entries.get(key.as_str()).ok_or_else(|| {
            ModelFailure::IncompatibleAsset.error(
                "ModelTypeRegistry",
                format!("模型类型 `{key}` 未登记，无法确定其层级与语义"),
            )
        })
    }

    /// 该键是否已登记。
    pub fn contains(&self, key: &ModelTypeKey) -> bool {
        self.entries.contains_key(key.as_str())
    }

    /// 取层级（§6 的两条纪律在此汇合：层级由注册表给出，不由 `Model` 硬编码）。
    pub fn layer_of(&self, key: &ModelTypeKey) -> DomainResult<ModelLayer> {
        Ok(self.resolve(key)?.layer)
    }

    /// 按层级列出已登记类型（键升序，保证输出确定）。
    pub fn list_by_layer(&self, layer: ModelLayer) -> Vec<&ModelTypeDefinition> {
        let mut matched: Vec<&ModelTypeDefinition> = self
            .entries
            .values()
            .filter(|entry| entry.layer == layer)
            .collect();
        matched.sort_by(|left, right| left.key.cmp(&right.key));
        matched
    }

    /// 列出全部已登记类型（跨层级，键升序）。
    ///
    /// `schema.types.discover`（MLT-BASE-03 CAP-SCH-05）需要的是**类型字典**而不是
    /// 按层筛选，故与 [`Self::list_by_layer`] 分开提供：调用方若拿层级过滤当
    /// 「全部」，新增层级时会静默漏项。
    #[must_use]
    pub fn list_all(&self) -> Vec<&ModelTypeDefinition> {
        let mut entries: Vec<&ModelTypeDefinition> = self.entries.values().collect();
        entries.sort_by(|left, right| left.key.cmp(&right.key));
        entries
    }

    /// 已登记条目总数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn key(text: &str) -> ModelTypeKey {
        ModelTypeKey::new(text).unwrap()
    }

    #[test]
    fn type_key_rejects_forms_that_cannot_be_persisted_stably() {
        for bad in [
            "",
            "taskflow.",
            ".taskflow",
            "task..flow",
            "Taskflow.task",
            "task-flow",
            "task flow",
            "1task",
            "task.фlow",
            &"a".repeat(ModelTypeKey::MAX_LEN + 1),
        ] {
            let error = ModelTypeKey::new(bad).unwrap_err();
            assert_eq!(
                (error.category, error.code),
                (ErrorCategory::Validation, code::INVALID_ARGUMENT),
                "{bad:?} 应被拒绝"
            );
        }
        // 合法形式：允许下划线与数字段、允许单段。
        assert_eq!(
            ModelTypeKey::new("taskflow.task_v2").unwrap().as_str(),
            "taskflow.task_v2"
        );
        assert_eq!(ModelTypeKey::new("task").unwrap().as_str(), "task");
    }

    #[test]
    fn registry_is_the_only_place_layer_is_decided_and_overwrite_is_refused() {
        let mut registry = ModelTypeRegistry::new();
        registry
            .register(ModelTypeDefinition::new(
                key("taskflow.task"),
                ModelLayer::Domain,
                "任务",
            ))
            .unwrap();
        assert_eq!(
            registry.layer_of(&key("taskflow.task")).unwrap(),
            ModelLayer::Domain
        );
        // 同键二次登记：冲突，不是覆盖。
        let error = registry
            .register(ModelTypeDefinition::new(
                key("taskflow.task"),
                ModelLayer::Software,
                "改名",
            ))
            .unwrap_err();
        assert_eq!(error.code, code::INVALID_STATE);
        assert_eq!(
            registry.layer_of(&key("taskflow.task")).unwrap(),
            ModelLayer::Domain,
            "被拒登记不得改变既有映射"
        );
    }

    #[test]
    fn unregistered_key_is_not_found_not_silently_defaulted() {
        let registry = ModelTypeRegistry::new();
        let error = registry.resolve(&key("unknown.type")).unwrap_err();
        assert_eq!(error.category, ErrorCategory::Compatibility);
        assert_eq!(error.code, code::INCOMPATIBLE_ASSET);
        assert!(registry.list_by_layer(ModelLayer::Domain).is_empty());
        assert!(registry.is_empty());
    }

    #[test]
    fn listing_is_order_independent() {
        let mut registry = ModelTypeRegistry::new();
        for (text, layer) in [
            ("domain.relation", ModelLayer::Domain),
            ("domain.entity", ModelLayer::Domain),
            ("software.api", ModelLayer::Software),
        ] {
            registry
                .register(ModelTypeDefinition::new(key(text), layer, text))
                .unwrap();
        }
        let listed: Vec<String> = registry
            .list_by_layer(ModelLayer::Domain)
            .into_iter()
            .map(|entry| entry.key.to_string())
            .collect();
        assert_eq!(
            listed,
            vec!["domain.entity".to_string(), "domain.relation".to_string()]
        );
        assert_eq!(registry.len(), 3);
    }

    #[test]
    fn list_all_is_the_type_dictionary_and_is_not_a_layer_filter() {
        let mut registry = ModelTypeRegistry::new();
        for (text, layer) in [
            ("zeta.task", ModelLayer::Domain),
            ("alpha.requirement", ModelLayer::Requirement),
            ("mid.api", ModelLayer::Software),
        ] {
            registry
                .register(ModelTypeDefinition::new(key(text), layer, text))
                .unwrap();
        }
        let all: Vec<String> = registry
            .list_all()
            .into_iter()
            .map(|entry| entry.key.to_string())
            .collect();
        // 跳层级且按键升序：与登记顺序无关。
        assert_eq!(
            all,
            vec![
                "alpha.requirement".to_string(),
                "mid.api".to_string(),
                "zeta.task".to_string()
            ]
        );
        assert_eq!(registry.list_by_layer(ModelLayer::Domain).len(), 1);
    }

    #[test]
    fn type_key_serde_uses_the_plain_text_form() {
        let value = serde_json::to_value(key("taskflow.project")).unwrap();
        assert_eq!(value, serde_json::json!("taskflow.project"));
        let back: ModelTypeKey = serde_json::from_value(value).unwrap();
        assert_eq!(back, key("taskflow.project"));
        // 反序列化同样过校验，防止库里已有脏数据被静默接受。
        assert!(serde_json::from_value::<ModelTypeKey>(serde_json::json!("Bad Key")).is_err());
    }
}
