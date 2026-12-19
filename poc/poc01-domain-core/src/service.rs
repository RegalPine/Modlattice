//! 应用服务与领域服务组合（POC-01 §7.2 目标 3/6：应用服务组合多个领域能力，
//! 验证模块依赖边界——领域通过 Port 与外部基础设施协作，不依赖具体 DB）。

use crate::error::{DomainError, DomainResult, ErrorCategory};
use crate::event::{DomainEvent, EventId};
use crate::identity::{ModelId, SchemaId};
use crate::model::{Model, ModelElement, ModelValidator};

/// Repository Port：由领域/应用边界定义（ARCH-015 §9、IMPL-06）。
/// 具体适配器（SQLite 等）在阶段 1 实现；此处用内存桩证明领域核心不依赖 DB。
pub trait ModelStore {
    fn save(&mut self, model: &Model) -> DomainResult<()>;
    fn find(&self, id: &ModelId) -> DomainResult<Model>;
}

/// 内存桩，仅用于 POC 验证领域核心可在无数据库下独立测试（IMPL-01 §3.4）。
#[derive(Default)]
pub struct InMemoryModelStore {
    entries: std::collections::HashMap<ModelId, Model>,
}

impl ModelStore for InMemoryModelStore {
    fn save(&mut self, model: &Model) -> DomainResult<()> {
        self.entries.insert(model.id.clone(), model.clone());
        Ok(())
    }
    fn find(&self, id: &ModelId) -> DomainResult<Model> {
        self.entries.get(id).cloned().ok_or_else(|| {
            DomainError::new(
                ErrorCategory::NotFound,
                "MODEL_NOT_FOUND",
                format!("模型不存在: {id}"),
            )
        })
    }
}

/// 应用服务：组合「校验 + 身份派生 + 持久化 + 事件发射」多个领域能力。
pub struct ModelApplicationService<S: ModelStore> {
    store: S,
    emitted: Vec<DomainEvent>,
}

impl<S: ModelStore> ModelApplicationService<S> {
    pub fn new(store: S) -> Self {
        Self {
            store,
            emitted: Vec::new(),
        }
    }

    /// 创建模型用例：验证不变量 → 内容派生身份 → 保存 → 记录领域事件。
    pub fn create_model(
        &mut self,
        schema_id: SchemaId,
        schema_version: impl Into<String>,
        elements: Vec<ModelElement>,
    ) -> DomainResult<ModelId> {
        let draft = Model {
            id: ModelId::new(), // 临时；正式身份由内容派生
            schema_id: schema_id.clone(),
            schema_version: schema_version.into(),
            elements,
        };
        // 领域能力 1：不变量校验（不依赖 DB）。
        ModelValidator::validate(&draft)?;
        // 领域能力 2：身份由规范化内容确定性派生（与名称/路径无关）。
        let id = Model::derive_id("modlattice:model", &draft.canonical_bytes());
        let model = Model {
            id: id.clone(),
            ..draft
        };
        // 领域能力 3：通过 Port 持久化。
        self.store.save(&model)?;
        // 领域能力 4：发射领域事件。
        self.emitted.push(DomainEvent::ModelCreated {
            event_id: EventId::new(),
            model_id: id.clone(),
            schema_id,
        });
        Ok(id)
    }

    pub fn get_model(&self, id: &ModelId) -> DomainResult<Model> {
        self.store.find(id)
    }

    pub fn events(&self) -> &[DomainEvent] {
        &self.emitted
    }
}
