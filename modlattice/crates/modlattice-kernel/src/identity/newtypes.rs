//! 领域专属 newtype 身份（MLT-IMPL-03 §4.2/§4.3/§4.4、§5、ADR-002）。
//!
//! 每个领域对象拥有自己的身份类型，而不是共享无差别的字符串：这是「不允许将不同类型
//! ID 随意混用」这条约束在 Rust 里唯一可强制的表达方式。因此本模块**不提供**
//! newtype 之间的 `From`/`Into` 转换，也不提供 `From<EntityId>` 的隐式入口——
//! 只有 `T::new(EntityId)`（显式包装）与 `T -> EntityId`（向上取基础身份，安全）两条通道。
//!
//! 每个 newtype 统一具备四个受控入口：
//!
//! - `generate()`：新随机身份（UUIDv7）。
//! - `from_content(namespace, canonical_bytes)`：内容派生身份（ADR-017 §Decision 6）。
//! - `parse(&str)`：外部输入，严格格式校验。
//! - `from_uuid(Uuid)`：适配层读路径的受控重建。

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::identity::EntityId;

/// 定义一个领域身份 newtype：语义由文档给出，行为由本宏统一。
macro_rules! define_identity {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(EntityId);

        impl $name {
            /// 类型名，用于诊断输出与「身份不可混用」的运行时负例。
            pub const TYPE_NAME: &'static str = stringify!($name);

            /// 显式包装一个已有基础身份。
            pub fn new(id: EntityId) -> Self {
                Self(id)
            }

            /// 生成新的随机身份（UUIDv7，时间有序）。
            pub fn generate() -> Self {
                Self(EntityId::now_v7())
            }

            /// 由规范化内容派生确定性身份（ADR-002 内容寻址、ADR-017 §Decision 6）。
            pub fn from_content(namespace: &str, canonical_bytes: &[u8]) -> Self {
                Self(EntityId::from_content(namespace, canonical_bytes))
            }

            /// 严格解析外部输入文本。
            pub fn parse(input: &str) -> crate::DomainResult<Self> {
                EntityId::parse(input).map(Self)
            }

            /// 适配层读路径的受控重建入口。
            pub fn from_uuid(id: Uuid) -> Self {
                Self(EntityId::from_uuid(id))
            }

            /// 取回底层基础身份。
            pub fn as_entity_id(&self) -> EntityId {
                self.0
            }

            /// 取回 UUID 值（持久化列写入用）。
            pub fn as_uuid(&self) -> Uuid {
                self.0.as_uuid()
            }

            /// 稳定文本表示（小写连字符 UUID）。
            pub fn to_text(&self) -> String {
                self.0.to_text()
            }

            /// 是否为 nil 身份，用于识别零值初始化缺陷（不得持久化）。
            pub fn is_nil(&self) -> bool {
                self.0.is_nil()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", Self::TYPE_NAME, self.0)
            }
        }

        impl From<$name> for EntityId {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl TryFrom<&str> for $name {
            type Error = crate::DomainError;

            /// 外部输入入口：格式不符返回 `InvalidIdentity`，不做静默降级。
            fn try_from(value: &str) -> Result<Self, Self::Error> {
                Self::parse(value)
            }
        }

        impl TryFrom<String> for $name {
            type Error = crate::DomainError;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::parse(&value)
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.to_text())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                Self::parse(&text).map_err(serde::de::Error::custom)
            }
        }
    };
}

define_identity!(
    /// 模型身份：与名称、slug、路径彻底分离（MLT-IMPL-04 §4）。
    ModelId
);
define_identity!(
    /// Schema 身份，跨 Revision 引用已发布结构约束。
    SchemaId
);
define_identity!(
    /// 原型资产身份（阶段 1 仅占位语义，不实现 Prototype Registry）。
    PrototypeId
);
define_identity!(
    /// 工程项目身份。
    ProjectId
);
define_identity!(
    /// 需求身份。
    RequirementId
);
define_identity!(
    /// 一次受控能力执行的身份（MLT-IMPL-07 §6.2）。
    ExecutionId
);
define_identity!(
    /// 产物身份（追踪链路末端）。
    ArtifactId
);
define_identity!(
    /// 通用资产身份：仅在确实无更具体语义时使用。
    AssetId
);
define_identity!(
    /// Workspace 身份：工程资产与执行活动的操作边界，不等同 ProjectId（MLT-IMPL-03 §4.3）。
    WorkspaceId
);
define_identity!(
    /// 操作主体身份：只表达「谁」，不代表授权结果（MLT-IMPL-03 §4.4）。
    ActorId
);
define_identity!(
    /// 跨操作关联标识：一次用户意图可能对应多个 execution。
    CorrelationId
);
define_identity!(
    /// 修订身份：一次不可变的内容快照。
    RevisionId
);
define_identity!(
    /// 版本身份：正式发布的逻辑集合。
    VersionId
);
define_identity!(
    /// 基线身份：一组确定的 Revision/Version 成员集合。
    BaselineId
);
define_identity!(
    /// 领域事件身份：Outbox 去重键（MLT-IMPL-06 §5.1）。
    EventId
);
define_identity!(
    /// 工作流身份（MLT-IMPL-03 §8 可选字段）。
    WorkflowId
);
define_identity!(
    /// 验证结果身份：必须绑定具体 Revision（MLT-IMPL-05 §9.1）。
    ValidationId
);
define_identity!(
    /// 安全主体身份（阶段 6，ARCH-012 §4）。
    PrincipalId
);

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径，约定与理由见 docs/testing/README.md。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use std::collections::HashSet;

    #[test]
    fn newtypes_are_distinct_types_at_runtime() {
        // TypeId 互不相同是「同一 UUID 文本不会自动变成另一种身份」的编译期证据镜像。
        let ids: HashSet<std::any::TypeId> = [
            std::any::TypeId::of::<ModelId>(),
            std::any::TypeId::of::<SchemaId>(),
            std::any::TypeId::of::<ProjectId>(),
            std::any::TypeId::of::<WorkspaceId>(),
            std::any::TypeId::of::<RevisionId>(),
            std::any::TypeId::of::<ValidationId>(),
        ]
        .into_iter()
        .collect();
        assert_eq!(ids.len(), 6);
        assert_eq!(ModelId::TYPE_NAME, "ModelId");
        assert_ne!(ModelId::TYPE_NAME, SchemaId::TYPE_NAME);
    }

    #[test]
    fn same_base_identity_wraps_to_equal_text_but_keeps_type() {
        let base = EntityId::now_v7();
        let model = ModelId::new(base);
        let revision = RevisionId::new(base);
        assert_eq!(model.to_text(), revision.to_text());
        assert_eq!(model.as_entity_id(), revision.as_entity_id());
        assert_ne!(
            format!("{model:?}"),
            format!("{revision:?}"),
            "Debug 输出必须携带类型名，避免日志混淆身份"
        );
        assert_eq!(EntityId::from(model), base);
    }
}
