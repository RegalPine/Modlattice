//! # modlattice-formal
//!
//! FV 机器契约资产 crate（FV-P2）。把 `docs/fv/` 下的 MLT-FV-CORE-IMPL-002~005
//! 自然语言契约条款固化为可被机器校验、可被门禁拒绝的资产：JSON Schema 结构契约、
//! YAML 状态机与规则、正负例夹具，以及统一契约注册表 `registry.yaml`。
//!
//! ## 职责
//!
//! - 契约资产本体位于 `contracts/`（与 crate 同生命周期），落点依据见 MLT-ADR-026；
//!   经 `src/contracts.rs` 以 `include_str!` 编译期嵌入并暴露清单访问入口。
//! - FVP3-01 起提供契约执行地基：[`registry`] 加载并哈希自证 `registry.yaml`，
//!   [`validation`] 预编译 19 份 Schema 为可复用的 `Validator`（负例带字段路径）。
//!
//! ## 非职责
//!
//! 1. **不做引擎适配**：Z3/Alloy/TLA+/Lean 子进程适配器属 FV-P4/P5，禁止引入任何
//!    求解器 crate（`z3-solver`/`smtparse`/`lean4` 等，禁令见 deps-check）。
//! 2. **不建数据库表 / 不做 REST 接线**：属 FV-P4。
//!
//! ## 依赖纪律
//!
//! 本 crate 是叶子 crate：生产仅依赖 `modlattice-kernel`（摘要口径复用
//! [`modlattice_kernel::ContentDigest`]，ADR-017 禁止第二套摘要）+ serde/serde_json，
//! 并把校验栈 `jsonschema` / `serde_yaml` 作为生产依赖（FVP3-01 执行器进 `src/`）。
//! 禁止 tokio / 网络 / 进程 / DB 驱动 / 求解器绑定。

/// 稳定 crate 标识，供装配自检与诊断输出使用。
pub const CRATE_NAME: &str = "modlattice-formal";

/// 验证语义规则集版本（FVP5-04 缓存键 `Semantic_Version` 维度，计划 D5）。
///
/// 诚实口径：本 crate 即结果映射/聚合规则的载体，其发布版本随规则集变更而递增，
/// 故 `env!("CARGO_PKG_VERSION")` 是「决定裁决结果的语义规则版本」的真实句柄，
/// 非臆造。规则一改即版本变 → 缓存键变 → 旧结论不被跨规则版本复用。
pub const SEMANTIC_RULES_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 编译期嵌入的 `contracts/` 契约资产清单（19 schema + 5 状态机 + 5 规则 + registry），
/// 供 `tests/` 断言 `$ref` 闭包、正负例判定、状态词一致性与 registry 索引完整性。
pub mod contracts;

/// 契约注册表加载与哈希自证（FVP3-01）。
pub mod registry;

/// 预编译 Schema 校验器与带字段路径的诊断报告（FVP3-01）。
pub mod validation;

/// 状态机执行器：加载 5 份状态机 YAML，按 §8.2 流程做结构化转换裁决（FVP3-02）。
pub mod state_machine;

/// 结果语义引擎：数据驱动读 3 份 `result-mapping-*.yaml`，产出 §5.2 逻辑结论/§9.3 错误码（FVP3-03）。
pub mod result_semantics;

/// 聚合引擎：数据驱动读 2 份 `aggregation-*.yaml`，§10.3 九场景 + §10.4 确定性（FVP3-04）。
pub mod aggregation;

/// 契约校验编排 + 审计事件（§10.5 形态）+ 幂等去重口径（FVP3-05）。
pub mod audit;

/// 台账纪律：执行覆盖记账与四段优先级状态推导，移植 `engine.rs:5-23`（FVP4-03）。
pub mod tally;

/// 多引擎结果组合：§12.4 语义一致性前置 + 任一分歧即 `CONFLICT`（复用 `aggregation`/`audit`，FVP5-01c）。
pub mod multi_engine;

/// 语义指纹 `SemanticFingerprint`：§6.4 规范化语义表示摘要（缓存地基，ADR-017 唯一口径 D6，FVP5-03）。
pub mod fingerprint;

/// 验证缓存：§13.2 缓存键五元组 `CacheKey` + §13.3/§13.4/§13.5 `VerificationCacheEntry`（复用 fingerprint 口径，FVP5-04）。
pub mod cache;

/// 治理度量：四维指标（覆盖率/充分性/可信度/风险），分母取自义务集、复用 `Tally`、落 `extensions`（FVP5-05）。
pub mod metrics;

/// 门禁裁决：`VerificationGate::evaluate` 取 `gate_decision` 六值 + §7.4 规则 5/6/8 前置（FVP5-06）。
pub mod gate;
