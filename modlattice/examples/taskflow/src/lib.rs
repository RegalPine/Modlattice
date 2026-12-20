//! TaskFlow Golden Project —— 阶段 1 的交付入口（MLT-IMPL-08）。
//!
//! ## 这一层存在的证明目的
//!
//! 阶段 1 的出口不是「八个 crate 各自测试通过」，而是「六段主链在真实 SQLite 上跑通」：
//!
//! ```text
//! Model Definition → Schema Resolution → Model Validation
//!   → Repository Persistence → Capability Execution → Evidence Recording
//! ```
//!
//! 本 crate 因此刻意做成**只依赖 `modlattice_*` 的示例工程**（IMPL-08 §12 末段），
//! 而不是核心 crate 的一部分：TaskFlow 的业务类型一旦出现 `taskflow.*` 之外的引用，
//! 就说明闭环是靠业务代码侵入内核达成的，那是 §12 明确禁止的方向。反向禁令由
//! `scripts/deps-check.py` 的核心 crate 检查守住。
//!
//! ## 模块分工
//!
//! | 模块 | 职责 | 对应条款 |
//! |---|---|---|
//! | [`domain`] | Project / Task 业务对象与七条领域规则，零基础设施依赖 | §3、§4、§5 语义面 |
//! | [`schemas`] | 两份 Schema 契约文档的加载（真实 `SchemaLoader`） | §4、§5 |
//! | [`application`] | 七个用例 + 资产装配，唯一的能力入口 | §6 |
//! | [`capabilities`] | 十项能力的 Definition / 契约 / Handler（Handler 只做契约转换） | §7 |
//! | [`error`] | 跨层错误面与 L1 分类归一 | §13 P0-6 |
//!
//! 可执行入口在 `src/main.rs`（bin `taskflow-golden-project`），它跑完整场景序列并把
//! Execution Record / ValidationResult / Evidence 摘要打到 stdout —— 这是「真实运行」
//! 证据，与 `tests/golden_project.rs` 的 GP-01~GP-10 断言互不替代。

pub mod application;
pub mod capabilities;
pub mod domain;
pub mod e2e;
pub mod error;
pub mod schemas;
pub mod support;
