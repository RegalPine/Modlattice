//! Schema 契约文档的加载（MLT-IMPL-08 §4 + §5）。
//!
//! ## 为什么是「契约文档」而不是裸 JSON Schema
//!
//! `modlattice-schema` 的加载入口 [`modlattice_schema::SchemaLoader`] 吃的是
//! [`modlattice_schema::SchemaContract`] 文档，而不是裸 JSON Schema：前者同时承载
//! §5 要求的六类信息——
//!
//! | §5 要求 | 契约文档里的落点 |
//! |---|---|
//! | 属性定义 | `typeDefinitions[].fields[]` |
//! | 类型约束 | `fields[].typeRef` + `TypeDefinition.base` |
//! | 必填约束 | `fields[].required`（与 `jsonSchema.required` 同源） |
//! | 枚举约束 | `base == enum` 的 `enumValues` |
//! | 引用约束 | `base == reference` 的 `referenceTarget` + `relationshipDefinitions[]` |
//! | 版本信息 | 顶层 `version` + `SchemaDefinition.reference()` |
//!
//! 裸 JSON Schema 只能覆盖其中四类（属性/类型/必填/枚举），引用与关系必须靠
//! `pattern` 近似——那正是 §5 末段「JSON Schema 可以承担部分结构验证，但不能代替
//! 语义和引用验证」要说明的事。因此这里走整份契约文档，`jsonSchema` 字段作为结构层
//! 载体一并存在，两者各司其职。
//!
//! ## 文件随二进制内嵌
//!
//! 用 `include_str!` 而不是运行时读盘：Golden Project 的执行证据必须与构建产物同源，
//! 否则「在别的目录跑 bin 就加载不到 Schema」会让可重复运行变成一个假事实。
//! 文件路径同时以常量导出，供报告引用真实位置。

use modlattice_kernel::DomainError;
use modlattice_schema::{LoadedSchema, SchemaLoader};

/// Project Schema 契约文档（`schemas/project.schema.json`）。
pub const PROJECT_SCHEMA_TEXT: &str = include_str!("../schemas/project.schema.json");
/// Task Schema 契约文档（`schemas/task.schema.json`）。
pub const TASK_SCHEMA_TEXT: &str = include_str!("../schemas/task.schema.json");
/// Requirement 场景扩展契约文档（`schemas/requirement.schema.json`，P2-8 新增）。
///
/// 复用 `crates/modlattice-requirement/schemas/requirement.schema.json` 的
/// `requirement.spec` 核心字段（requirement_id / statement / acceptance_summary），
/// 并加场景侧扩展（project_ref / iteration_tag）；正式 12 段 RequirementSpec 仍走核心契约。
pub const REQUIREMENT_SCHEMA_TEXT: &str = include_str!("../schemas/requirement.schema.json");
/// 三份文档在仓库中的相对路径（进报告，便于人工核对）。
pub const SCHEMA_FILES: [&str; 3] = [
    "examples/taskflow/schemas/project.schema.json",
    "examples/taskflow/schemas/task.schema.json",
    "examples/taskflow/schemas/requirement.schema.json",
];

/// `taskflow.requirement` 的模型类型键（P2-8 场景扩展注册入口）。
pub const REQUIREMENT_MODEL_TYPE: &str = "taskflow.requirement";

/// 加载完成的三个模型类型 Schema。
#[derive(Debug, Clone)]
pub struct TaskFlowSchemas {
    /// `taskflow.project` 的结构契约。
    pub project: LoadedSchema,
    /// `taskflow.task` 的结构契约。
    pub task: LoadedSchema,
    /// `taskflow.requirement` 的场景扩展契约（阶段 2 P2-8）。
    pub requirement: LoadedSchema,
}

/// 用真实加载器读入三份契约。
///
/// 加载即校验：契约解析（`deny_unknown_fields`）、类型形态（Enum 必须有候选值、
/// Reference 必须有目标）、`SchemaDefinition` 不变式（键唯一 + 载体方言 + 至少声明
/// 一个结构）全部走 `modlattice-schema` 的实现，这里不复做任何判定。
pub fn load() -> Result<TaskFlowSchemas, DomainError> {
    let loader = SchemaLoader::new();
    Ok(TaskFlowSchemas {
        project: loader.load_json_text(PROJECT_SCHEMA_TEXT)?,
        task: loader.load_json_text(TASK_SCHEMA_TEXT)?,
        requirement: loader.load_json_text(REQUIREMENT_SCHEMA_TEXT)?,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_schema::{PrimitiveType, SchemaStatus};

    /// 三份契约必须能被生产加载器整份读入（文件写歪了要在测试里炸，不是等到跑 main）。
    #[test]
    fn all_contracts_load_through_the_production_loader() {
        let schemas = load().expect("三份契约必然可加载");
        assert_eq!(
            schemas.project.definition.model_type().as_str(),
            "taskflow.project"
        );
        assert_eq!(
            schemas.task.definition.model_type().as_str(),
            "taskflow.task"
        );
        assert_eq!(
            schemas.requirement.definition.model_type().as_str(),
            REQUIREMENT_MODEL_TYPE
        );
        // 加载结果一律 DRAFT：发布状态是事实，不是契约内容。
        assert_eq!(schemas.project.definition.status(), SchemaStatus::Draft);
        assert_eq!(schemas.task.definition.status(), SchemaStatus::Draft);
        assert_eq!(schemas.requirement.definition.status(), SchemaStatus::Draft);
    }

    /// §5 的六类信息在契约里确实各自有落点，而不是只靠 `jsonSchema` 近似。
    #[test]
    fn contract_carries_all_six_kinds_of_schema_information() {
        let schemas = load().unwrap();
        let task = &schemas.task.definition;

        // 属性定义：Task 对象声明 9 个字段。
        let object = task
            .type_definition("taskflow.task")
            .expect("Task 对象类型必须已声明");
        assert_eq!(object.fields().len(), 9);
        assert_eq!(object.base, PrimitiveType::Object);
        // 必填约束：8 个必填 + 1 个可选。
        assert_eq!(object.fields().iter().filter(|f| f.required).count(), 8);
        // 枚举约束。
        let status = task
            .type_definition("taskflow.task.status")
            .expect("状态枚举必须已声明");
        assert_eq!(status.base, PrimitiveType::Enum);
        assert_eq!(status.enum_values, vec!["TODO", "IN_PROGRESS", "DONE"]);
        // 引用约束：Reference 类型带目标，且关系定义给出端点与基数。
        let reference = task
            .type_definitions
            .iter()
            .find(|definition| definition.base == PrimitiveType::Reference)
            .expect("项目引用类型必须已声明");
        assert_eq!(
            reference.reference_target.as_ref().unwrap().as_str(),
            "taskflow.project"
        );
        assert_eq!(task.relationship_definitions.len(), 1);
        // 版本信息。
        assert_eq!(task.version(), "1.0.0");
        assert_eq!(task.reference().version().as_str(), "1.0.0");
    }

    /// 三份契约的类型引用必须闭合（IMPL-05 §7.2）：验证引擎内部会走这条路。
    #[test]
    fn all_contracts_build_a_closed_type_registry() {
        let schemas = load().unwrap();
        let project = schemas
            .project
            .definition
            .type_registry()
            .expect("Project 契约的引用必须闭合");
        let task = schemas
            .task
            .definition
            .type_registry()
            .expect("Task 契约的引用必须闭合");
        let requirement = schemas
            .requirement
            .definition
            .type_registry()
            .expect("Requirement 契约的引用必须闭合");
        // 6 个声明 vs 5 个声明 vs 3 个声明（含引用目标投影）。
        assert_eq!(project.len(), 2);
        assert_eq!(task.len(), 5);
        assert_eq!(requirement.len(), 3);
    }

    /// Requirement 场景扩展契约的 §5 六类信息落点：属性/类型/必填/引用/关系/版本齐。
    #[test]
    fn requirement_contract_carries_scene_extension_fields() {
        let schemas = load().unwrap();
        let requirement = &schemas.requirement.definition;
        let object = requirement
            .type_definition(REQUIREMENT_MODEL_TYPE)
            .expect("Requirement 对象类型必须已声明");
        // 属性定义：7 字段（复用 requirement.spec 的 identity/statement/acceptance + 场景扩展）。
        assert_eq!(object.fields().len(), 7);
        assert_eq!(object.base, PrimitiveType::Object);
        // 必填约束：6 required + 1 optional（iteration_tag）。
        assert_eq!(object.fields().iter().filter(|f| f.required).count(), 6);
        // 引用约束：project_ref 指向 taskflow.project。
        let reference = requirement
            .type_definitions
            .iter()
            .find(|definition| definition.base == PrimitiveType::Reference)
            .expect("项目引用类型必须已声明");
        assert_eq!(
            reference.reference_target.as_ref().unwrap().as_str(),
            "taskflow.project"
        );
        // 关系：1 条 taskflow.requirement.in.project。
        assert_eq!(requirement.relationship_definitions.len(), 1);
        // 版本。
        assert_eq!(requirement.version(), "1.0.0");
    }

    /// 契约摘要稳定：同一份文档两次加载的摘要必须逐位相同（Evidence 依赖这点）。
    #[test]
    fn source_digest_is_reproducible() {
        let first = load().unwrap();
        let second = load().unwrap();
        assert_eq!(first.project.source_digest, second.project.source_digest);
        assert_eq!(first.task.source_digest, second.task.source_digest);
        assert_eq!(
            first.requirement.source_digest,
            second.requirement.source_digest
        );
        assert_ne!(first.project.source_digest, first.task.source_digest);
        assert_ne!(first.project.source_digest, first.requirement.source_digest);
        assert_ne!(first.task.source_digest, first.requirement.source_digest);
    }
}
