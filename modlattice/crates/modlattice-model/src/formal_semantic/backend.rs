//! 后端语义能力矩阵与边界声明（MLT-MODEL-POC-13 §9 / MDP6-04，A10）。
//!
//! 承载「哪个形式化后端能表达哪类语义」的数据化事实（POC-13 §9 表），并对**当前无真实适配**
//! 的后端（TLA+，POC-09 结论）产出**显式能力边界声明**——映射侧遇到只能落 TLA+ 的义务时，
//! 登记 [`BackendSupport::Unsupported`]，由 runtime 侧转为 [`SemanticGap`](crate::formal_semantic::SemanticGap)（成因
//! [`BackendLimitation`](crate::formal_semantic::gap::GapCause::BackendLimitation)），
//! 最终以既有 `model.verify.formal` 的 `NOT_EXECUTED` / `GateDecision::Blocked` 呈现。
//!
//! ## 不新增第二套（计划 §9 / MC-10）
//!
//! - **不改** `modlattice-formal-engine` 的 `tlaplus.rs` 与 `formal.rs` 的 `has_real_adapter()`；
//!   本模块只是模型侧的**能力声明数据**，实际求解执行一律汇入既有 `model.verify.formal`。
//! - **不设** 假开关（如 `MODLATTICE_REQUIRE_TLC`）；**不以 UNKNOWN 冒充** 不支持；
//!   POC-09 结论不变（无 `tla2tools.jar` → BLOCKED，非 UNKNOWN、非伪装成功）。

use serde::{Deserialize, Serialize};

/// 形式化后端语言（对齐既有 `EngineLanguage` 的三后端，本模块不依赖 formal-engine，
/// 仅在模型侧复述其能力边界）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum FsirBackend {
    /// SMT（Z3 等，经既有适配）。
    Smt,
    /// Lean 4（经既有适配）。
    Lean,
    /// TLA+（首期无真实适配，POC-09）。
    TlaPlus,
}

impl FsirBackend {
    /// 全部取值。
    pub const ALL: [FsirBackend; 3] = [FsirBackend::Smt, FsirBackend::Lean, FsirBackend::TlaPlus];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            FsirBackend::Smt => "SMT",
            FsirBackend::Lean => "LEAN",
            FsirBackend::TlaPlus => "TLA_PLUS",
        }
    }
}

/// 某后端对某语义类别的支持度（POC-13 §9 表的定量化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum BackendSupport {
    /// 强支持（该后端的长处）。
    Strong,
    /// 支持（可表达，非首选）。
    Supported,
    /// 有限/部分适用（须抽象或受限域）。
    Limited,
    /// 不属于主要用途（能跑但语义不当）。
    NotPrimary,
    /// 不支持（首期无真实适配或无法表达 → 落缺口/BLOCKED，不冒充）。
    Unsupported,
}

impl BackendSupport {
    /// 全部取值。
    pub const ALL: [BackendSupport; 5] = [
        BackendSupport::Strong,
        BackendSupport::Supported,
        BackendSupport::Limited,
        BackendSupport::NotPrimary,
        BackendSupport::Unsupported,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            BackendSupport::Strong => "STRONG",
            BackendSupport::Supported => "SUPPORTED",
            BackendSupport::Limited => "LIMITED",
            BackendSupport::NotPrimary => "NOT_PRIMARY",
            BackendSupport::Unsupported => "UNSUPPORTED",
        }
    }

    /// 是否足以承接义务（`Unsupported` 与 `NotPrimary` 视为不足以单独承接，须显式声明边界）。
    #[must_use]
    pub fn can_discharge(self) -> bool {
        matches!(
            self,
            BackendSupport::Strong | BackendSupport::Supported | BackendSupport::Limited
        )
    }
}

/// 语义类别标识（POC-13 §9 行的抽象）。用稳定文本键，避免与执行态/覆盖词表碰撞。
pub mod semantic_category {
    /// 类型定义。
    pub const TYPE_DEFINITION: &str = "TYPE_DEFINITION";
    /// 静态逻辑约束。
    pub const STATIC_LOGIC_CONSTRAINT: &str = "STATIC_LOGIC_CONSTRAINT";
    /// 对象不变量。
    pub const OBJECT_INVARIANT: &str = "OBJECT_INVARIANT";
    /// 关系约束。
    pub const RELATION_CONSTRAINT: &str = "RELATION_CONSTRAINT";
    /// 状态转换。
    pub const STATE_TRANSITION: &str = "STATE_TRANSITION";
    /// 并发行为。
    pub const CONCURRENT_BEHAVIOR: &str = "CONCURRENT_BEHAVIOR";
    /// 时序性质。
    pub const TEMPORAL_PROPERTY: &str = "TEMPORAL_PROPERTY";
    /// 定理证明。
    pub const THEOREM_PROOF: &str = "THEOREM_PROOF";
    /// 可满足性。
    pub const SATISFIABILITY: &str = "SATISFIABILITY";
    /// 反例轨迹。
    pub const COUNTEREXAMPLE_TRACE: &str = "COUNTEREXAMPLE_TRACE";

    /// 全部类别键（矩阵行）。
    pub const ALL: [&str; 10] = [
        TYPE_DEFINITION,
        STATIC_LOGIC_CONSTRAINT,
        OBJECT_INVARIANT,
        RELATION_CONSTRAINT,
        STATE_TRANSITION,
        CONCURRENT_BEHAVIOR,
        TEMPORAL_PROPERTY,
        THEOREM_PROOF,
        SATISFIABILITY,
        COUNTEREXAMPLE_TRACE,
    ];
}

/// 后端能力矩阵（POC-13 §9 表的数据化）。
///
/// 首期只锁 **TLA+ 无真实适配** 的关键事实（MC-10：POC-09 结论不变），其余格取 POC-13 §9
/// 定性。查询不支持/不足时调用方须落缺口，不得以 UNKNOWN 冒充。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackendCapabilityMatrix;

impl BackendCapabilityMatrix {
    /// 查指定后端对指定语义类别的支持度。
    #[must_use]
    pub fn support(backend: FsirBackend, category: &str) -> BackendSupport {
        use semantic_category as c;
        match backend {
            // TLA+：首期无真实适配（POC-09），一律 Unsupported——不区分语义类别，避免
            // 「部分可用」的假象误导义务产出。
            FsirBackend::TlaPlus => BackendSupport::Unsupported,
            FsirBackend::Lean => match category {
                c::TYPE_DEFINITION
                | c::STATIC_LOGIC_CONSTRAINT
                | c::OBJECT_INVARIANT
                | c::RELATION_CONSTRAINT
                | c::THEOREM_PROOF => BackendSupport::Strong,
                c::SATISFIABILITY => BackendSupport::Supported,
                c::STATE_TRANSITION | c::CONCURRENT_BEHAVIOR | c::TEMPORAL_PROPERTY => {
                    BackendSupport::Supported
                }
                c::COUNTEREXAMPLE_TRACE => BackendSupport::Limited,
                _ => BackendSupport::Unsupported,
            },
            FsirBackend::Smt => match category {
                c::STATIC_LOGIC_CONSTRAINT
                | c::OBJECT_INVARIANT
                | c::RELATION_CONSTRAINT
                | c::SATISFIABILITY => BackendSupport::Strong,
                c::TYPE_DEFINITION => BackendSupport::Supported,
                c::STATE_TRANSITION | c::CONCURRENT_BEHAVIOR => BackendSupport::Limited,
                c::TEMPORAL_PROPERTY => BackendSupport::Limited,
                c::THEOREM_PROOF => BackendSupport::NotPrimary,
                c::COUNTEREXAMPLE_TRACE => BackendSupport::Supported,
                _ => BackendSupport::Unsupported,
            },
        }
    }

    /// 该后端首期是否具备真实适配（据 POC-09：TLA+ 无适配）。
    #[must_use]
    pub fn has_real_adapter(backend: FsirBackend) -> bool {
        !matches!(backend, FsirBackend::TlaPlus)
    }
}
