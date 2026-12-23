//! 映射定义主体（MLT-MODEL-04 §4.1 P0 子集）。
//!
//! [`MappingDefinition`] 是一条完整映射的顶层容器：身份、版本、种类、方向、源/目标
//! 作用域与所属规则集。它描述「做什么映射」，不描述「怎么做」（那由 capability 层的
//! 执行逻辑承载）。
//!
//! 身份使用 `modlattice_kernel::EntityId`（UUIDv7 随机分配或内容派生），不依赖名称——
//! 与 MLT-IMPL-04 §4 模型身份纪律一致。

use modlattice_kernel::EntityId;
use serde::{Deserialize, Serialize};

use crate::mapping::kind::{MappingDirection, MappingKind};
use crate::mapping::rule::MappingRule;

/// 映射作用域（P0 简化为模型标识列表；后续扩展为过滤谓词）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelScope {
    /// 参与本作用域的模型标识集。
    pub model_ids: Vec<String>,
}

impl ModelScope {
    /// 单模型作用域快捷构造。
    pub fn single(model_id: impl Into<String>) -> Self {
        Self {
            model_ids: vec![model_id.into()],
        }
    }

    /// 多模型作用域。
    pub fn multiple(model_ids: Vec<String>) -> Self {
        Self { model_ids }
    }
}

/// 映射定义（MLT-MODEL-04 §4.1 P0 子集）。
///
/// 一条映射定义完整描述「哪些源模型的元素以什么规则映射到哪些目标模型的元素」。
/// `mapping_id` 使用 kernel `EntityId`，身份不依赖 `name`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MappingDefinition {
    /// 映射身份（EntityId，分配或派生）。
    pub mapping_id: EntityId,
    /// 人类可读名称（展示用，非身份来源）。
    pub name: String,
    /// 映射版本（语义版本字符串，用于增量失效判断）。
    pub version: String,
    /// 映射种类（§4.2 八选一）。
    pub kind: MappingKind,
    /// 映射方向（§4.3 五选一）。
    pub direction: MappingDirection,
    /// 源模型作用域。
    pub source_scope: ModelScope,
    /// 目标模型作用域。
    pub target_scope: ModelScope,
    /// 所属映射规则列表（至少一条才可执行）。
    pub rules: Vec<MappingRule>,
}

impl MappingDefinition {
    /// 新建一条映射定义（自动生成随机身份）。
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        kind: MappingKind,
        direction: MappingDirection,
        source_scope: ModelScope,
        target_scope: ModelScope,
        rules: Vec<MappingRule>,
    ) -> Self {
        Self {
            mapping_id: EntityId::now_v7(),
            name: name.into(),
            version: version.into(),
            kind,
            direction,
            source_scope,
            target_scope,
            rules,
        }
    }

    /// 是否存在可执行规则（至少一条 Active 规则）。
    pub fn has_executable_rules(&self) -> bool {
        self.rules.iter().any(|r| r.is_executable())
    }
}
