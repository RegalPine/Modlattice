//! 应用层（MLT-IMPL-08 §6）：用例编排 + 资产装配 + 解析端口实现。
//!
//! ## 三块内容的分工
//!
//! | 模块 | 职责 | 不含什么 |
//! |---|---|---|
//! | [`services`] | §6 七个正式用例 + 三项通用模型支撑 | 不做 HTTP/CLI 形态的适配，不写 SQL |
//! | [`assets`] | 一次运行的基础设施事实（仓库、契约、类型注册表、验证引擎工厂、证据登记） | 不做业务判定 |
//! | [`resolution`] | `SchemaResolver` / `ReferenceResolver` 的仓库侧实现 | 不新增端口，不碰内存副本捷径 |
//!
//! ## ADR-005 的落实位置
//!
//! 「应用服务是唯一能力入口」意味着 Handler 与 `main.rs` 都只能调用 [`services`] 的方法。
//! 反证很容易：若 Handler 里出现 `ModelRepository::…`，那么 §8.1 主链的「Domain Rule
//! Validation → Repository Persistence」就变成能力实现各自决定要不要验证——十项能力
//! 会有十套校验纪律。因此 [`services`] 是唯一持有 [`assets`] 并写库的地方。
//!
//! ## 事务与并发在哪一层
//!
//! 用例内部不做跨方法事务：F5 的原子性承诺是按方法给出的（`insert` 一个事务、
//! `commit` 一个事务）。用例层负责的是**顺序纪律**——先落库再验证（见 `services`
//! 模块头对 §8.2/§8.4 次序冲突的收口说明），以及把 `expected_revision` 一路带到
//! CAS，绝不在中途用「重新读一次当前」来掩盖调用方的过期视图。

pub mod assets;
pub mod resolution;
pub mod services;

pub use assets::{
    Assets, EVIDENCE_TYPE_CAPABILITY_EXECUTION, EVIDENCE_TYPE_MODEL_CREATION,
    EVIDENCE_TYPE_REPOSITORY_PERSISTENCE, EVIDENCE_TYPE_REVISION_CREATION,
    EVIDENCE_TYPE_SCHEMA_VALIDATION,
};
pub use resolution::{ModelCatalogReferenceResolver, RepositorySchemaResolver};
pub use services::{
    ModelOutcome, ModelTypeDescriptor, NewTask, ProjectOutcome, RevisionOutcome, TaskChanges,
    TaskFlowServices, TaskOutcome, TypeSpecSummary, validation_json,
};
