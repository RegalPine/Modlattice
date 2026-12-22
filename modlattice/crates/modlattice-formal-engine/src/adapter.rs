//! 高层引擎适配契约 + 归一前后的数据形状（MLT-FV-005 §6.2 同步 P0 子集，FVP5-01 语言中立化）。
//!
//! 只保留全同步执行栈（MLT-ADR-027）下有对应物的六个槽位：
//! `describe` / `check_compatibility` / `translate` / `execute` / `normalize` / `health_check`。
//! `poll` / `cancel` 等异步续跑槽位在同步形态下无对应物，`ProcessOutcome.cancelled` 已表达
//! 同步取消（MLT-ADR-016/027 全同步栈下无异步续跑对应物，不预留空壳方法）。
//!
//! ## FVP5-01 语言中立化（行为逐字节不变）
//!
//! 契约已从 SMT2 专用泛化为语言中立：目标 [`crate::adapter::EngineGoal`]、脚本
//! [`crate::adapter::EngineProgram`] 携带 [`crate::adapter::EngineLanguage`]，`translate` 把
//! `logic` 收进逐目标载荷（形参由 `(goals, logic)` 收敛为 `(goals)`）。为保持既有 Z3 路径
//! 零漂移，旧名 `Smt2Goal` / `Smt2Script` 以类型别名保留（见下），既有引用无需改动。
//! 契约保持 object-safe：`execute` 由各适配器各自实现（读 `EngineProgram` 的 `program` /
//! `args` / `file_name` 落盘并跑子进程），不引入泛型方法或模板默认实现。

use std::collections::BTreeSet;

use modlattice_formal::result_semantics::{MappingOutcome, RawInput, ResultSemanticEngine};
use serde::{Deserialize, Serialize};

use crate::process_port::{ProcessOutcome, ResourceBudget};

/// 引擎原始裁决（分类器 [`crate::z3::classify`] 的输出，**未**经逻辑结论映射）。
///
/// 只描述「引擎吐了什么」，不描述「这意味着证真/证伪」——后者由
/// [`crate::adapter::VerificationEngineAdapter::normalize`] 委托 formal 单一真源裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NativeVerdict {
    /// stdout 独占一行 `sat`。
    Sat,
    /// stdout 独占一行 `unsat`。
    Unsat,
    /// stdout 独占一行 `unknown`（引擎自报不可判定）。
    Unknown,
    /// 超时被回收（**不得**升档为 `DISPROVED`，见计划 D5）。
    Timeout,
    /// 被取消。
    Cancelled,
    /// stdout 无任何被识别的独占行 verdict（畸形/空输出），保守当作不可判定。
    Malformed,
}

impl NativeVerdict {
    /// 映射到 result-mapping 契约的 `raw_result` 词表项（供 [`modlattice_formal::result_semantics`] 消费）。
    ///
    /// `Cancelled` / `Malformed` 无对应引擎原始词，返回 `None`，由 normalize 走运行时终态分支。
    #[must_use]
    pub fn raw_result_key(self) -> Option<&'static str> {
        match self {
            Self::Sat => Some("SAT"),
            Self::Unsat => Some("UNSAT"),
            Self::Unknown => Some("UNKNOWN"),
            Self::Timeout => Some("TIMEOUT"),
            Self::Cancelled | Self::Malformed => None,
        }
    }
}

/// 引擎自述（装配期一次采集，供诊断/证据记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineDescriptor {
    /// 引擎名（如 `z3`）。
    pub name: String,
    /// 引擎自报版本（缺环境为 `None`；版本字符串**不进** canonical 投影，见计划 D5）。
    pub version: Option<String>,
    /// 二进制内容摘要指纹（`ContentDigest` hex，缺环境为 `None`）。
    pub binary_digest: Option<String>,
    /// 引擎声明支持的查询语义集合。
    pub supported_query_semantics: BTreeSet<String>,
}

/// 引擎运行期健康态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineHealth {
    /// 是否可用（探测成功且端口就绪）。
    pub available: bool,
    /// 不可用原因（`available == true` 时为 `None`）。
    pub reason: Option<String>,
}

/// 引擎输入语言（决定 [`crate::adapter::EngineProgram`] 如何被对应适配器解释执行）。
///
/// 穷尽匹配、`Copy`；**不加 `#[non_exhaustive]`**——本 crate 是内部叶子，新增语言须显式改
/// 全部匹配点以强制各适配器作者复核（反「默默漏一分支」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineLanguage {
    /// SMT-LIB2（Z3）。
    Smt2,
    /// Alloy（SAT 模型检查器，经 `java -jar` 包装）。
    Alloy,
    /// TLA+（TLC 模型检查器）。
    TlaPlus,
    /// Lean（定理证明器）。
    Lean,
}

impl EngineLanguage {
    /// 稳定小写标识（证据 / 诊断留痕用，**不进** canonical 决策投影）。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Smt2 => "smt2",
            Self::Alloy => "alloy",
            Self::TlaPlus => "tla",
            Self::Lean => "lean",
        }
    }
}

/// 一条待验目标：义务标识 + set-logic 名 + 已由上层按 [`crate::adapter::EngineLanguage`] 编码的断言主体。
///
/// `logic` 自 FVP5-01 起随目标携带（旧 `translate` 的第二形参），使多引擎共用同一契约时
/// 各语言可自行决定如何解读 `body`（SMT2 用 `(set-logic …)`，其余语言可忽略）。富编码
/// （模型→目标体的完整翻译）留后续阶段；本阶段 `translate` 仍只做**装配框架 + 稳定序 +
/// 逐目标定界**（Z3 路径逐字节不变，见计划 D1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineGoal {
    /// 证明义务标识（用于回填台账行 / 证据定位）。
    pub obligation_id: String,
    /// 逻辑名（SMT2 的 `QF_LIA` 等；非 SMT2 语言可留占位，由对应适配器解释）。
    pub logic: String,
    /// 已编码的断言主体（不含框架；SMT2 为 `declare-const` / `assert` 段）。
    pub body: String,
}

/// 向后兼容别名：旧名 `Smt2Goal` 继续可编译（FVP5-01 泛化的零改动保障，见计划 D1）。
pub type Smt2Goal = EngineGoal;

/// 组装后的可执行引擎程序（写入 work_root 下临时文件，经对应引擎二进制交给子进程）。
///
/// 承载「跑什么二进制、argv、落盘文件名、脚本正文」——语言中立；`execute` 各适配器据此
/// 写盘并 [`crate::process_port::EngineProcess::run`]。`program` / `file_name` 为 `'static`
/// 安全令牌（不含内容/重定向符，argv 不塞正文，见计划 C5 策略约束）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineProgram {
    /// 目标语言（决定哪个适配器解释 `body`）。
    pub language: EngineLanguage,
    /// 可执行程序名（如 `z3`，非绝对路径，遵循 runtime `ProgramId` 约束）。
    pub program: &'static str,
    /// 命令行参数（argv，不含 program 本身）。
    pub args: Vec<String>,
    /// 脚本落盘的相对文件名（落在注入 `cwd` 内）。
    pub file_name: &'static str,
    /// 完整脚本正文（SMT2：含 `(set-logic)` 与逐目标 push/assert/check-sat/pop 定界）。
    pub body: String,
}

/// 向后兼容别名：旧名 `Smt2Script` 继续可编译（FVP5-01 泛化的零改动保障，见计划 D1）。
pub type Smt2Script = EngineProgram;

/// 一次执行的归一前结果（原始事实 + 分类裁决）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawRun {
    /// 分类器对 stdout 的裁决。
    pub native: NativeVerdict,
    /// 进程执行事实（exit/stdout/stderr/timed_out/cancelled）。
    pub outcome: ProcessOutcome,
}

/// 归一输入的非引擎侧语义前置（对应 result-mapping `RawInput` 的七字段中除 raw 外的部分）。
#[derive(Debug, Clone)]
pub struct SemanticsContext<'a> {
    /// 查询语义（决定命中哪条映射规则）。
    pub query_semantics: &'a str,
    /// 完整性（`COMPLETE`/`BOUNDED`/`PARTIAL`/`UNKNOWN`）。
    pub completeness: &'a str,
    /// 语义翻译保真度（`EXACT`/`PARTIAL`/`LOSSY`）。
    pub semantic_translation: &'a str,
    /// 假设状态。
    pub assumption_status: &'a str,
    /// 证据状态。
    pub evidence_status: &'a str,
    /// 适用性。
    pub applicability: &'a str,
    /// 使用方已声明满足的外部条件名。
    pub attested_conditions: &'a BTreeSet<String>,
}

/// 归一后的引擎结论（委托 formal 映射，适配器不自带映射表）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizedVerdict {
    /// 命中映射规则，得 §5.2 逻辑结论。
    Mapped {
        /// 逻辑结果。
        logical_result: String,
        /// 命中规则 ID。
        mapping_rule_id: String,
        /// 命中规则集版本。
        mapping_rule_version: String,
        /// 决策轨迹。
        decision_trace: Vec<String>,
    },
    /// 运行时终态（取消 / 畸形输出）无对应原始词，保守记不可判定并附原因。
    Undetermined {
        /// 稳定逻辑结论（一律 `UNKNOWN`，绝不伪造为 `PROVED`/`DISPROVED`）。
        logical_result: String,
        /// 原因。
        reason: String,
    },
    /// 映射被 formal 拒绝（§9.3 错误码，含 `SAT→PROVED` 冲突禁令命中）。
    Rejected {
        /// 错误码。
        error_code: String,
        /// 原因。
        reason: String,
        /// 决策轨迹。
        decision_trace: Vec<String>,
    },
}

/// 适配过程中的确定性错误（不含业务映射判断——那走 [`crate::adapter::NormalizedVerdict`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// 目标为空，无可编码内容。
    EmptyGoals,
    /// 断言段含被策略禁止的字符 / 结构（如 argv 注入面）。
    UnsafeEncoding(String),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyGoals => f.write_str("无待验目标，无法生成 SMT2 脚本"),
            Self::UnsafeEncoding(s) => write!(f, "SMT2 编码含被禁结构: {s}"),
        }
    }
}

/// 高层引擎适配契约（同步 P0 子集）。由 [`crate::z3::Z3Adapter`] 实现，缺环境时由
/// [`crate::z3::UnavailableEngine`] 提供诚实的「不可用」实现。
pub trait VerificationEngineAdapter: Send + Sync {
    /// 引擎自述（名称/版本/指纹/支持语义）。
    fn describe(&self) -> EngineDescriptor;

    /// 装配期兼容性探测：环境缺位返回 `false`，触发 [`crate::z3::UnavailableEngine`] 注入路径。
    fn check_compatibility(&self) -> bool;

    /// 把待验目标编码为可执行引擎程序（装配框架 + 稳定序 + 逐目标定界）。
    ///
    /// FVP5-01 起 `logic` 随 [`crate::adapter::EngineGoal`] 逐目标携带，故形参从
    /// `(goals, logic)` 收敛为 `(goals)`；Z3 路径产出的脚本正文逐字节不变（见计划 D1）。
    fn translate(&self, goals: &[EngineGoal]) -> Result<EngineProgram, EngineError>;

    /// 执行引擎程序（经注入的进程端口跑子进程），交回归一前的原始事实与分类裁决。
    ///
    /// 各适配器读 `program` / `args` / `file_name` / `body` 落盘并执行——保持 object-safe，
    /// 不提供跨语言默认实现（不同引擎的写盘/参数策略各异）。
    fn execute(
        &self,
        script: &EngineProgram,
        cwd: &std::path::Path,
        budget: &ResourceBudget,
    ) -> RawRun;

    /// 把原生裁决 + 语义前置**委托** formal 映射为逻辑结论（不自带映射表）。
    fn normalize(&self, run: &RawRun, ctx: &SemanticsContext<'_>) -> NormalizedVerdict;

    /// 运行期健康检查。
    fn health_check(&self) -> EngineHealth;
}

/// 语言无关的归一：把 [`crate::adapter::RawRun`] 的原始裁决 + 语义前置**委托**
/// [`modlattice_formal::result_semantics`] 映射为 [`crate::adapter::NormalizedVerdict`]。
///
/// Z3 / Alloy / Lean 等各引擎适配器的 `normalize` 统一调此函数（单一真源，计划 §11
/// 复用面）：适配器只负责从各自 stdout 提取原始 [`crate::adapter::NativeVerdict`]，
/// **不自带映射表**，结论一律由数据驱动的结果语义引擎决定（含 `SAT→PROVED` 冲突禁令）。
pub fn normalize_raw(
    run: &RawRun,
    ctx: &SemanticsContext<'_>,
    semantics: &ResultSemanticEngine,
) -> NormalizedVerdict {
    // 运行时终态优先：取消 / 未识别裁决（含畸形/空输出/未证）无对应引擎原始词，
    // 保守记 UNKNOWN，绝不伪造为 PROVED/DISPROVED。
    if run.outcome.cancelled || run.native == NativeVerdict::Cancelled {
        return NormalizedVerdict::Undetermined {
            logical_result: "UNKNOWN".to_string(),
            reason: "引擎执行被取消".to_string(),
        };
    }
    let Some(raw) = run.native.raw_result_key() else {
        return NormalizedVerdict::Undetermined {
            logical_result: "UNKNOWN".to_string(),
            reason: "stdout 无被识别的独占行 verdict（畸形/空输出）".to_string(),
        };
    };
    let input = RawInput {
        query_semantics: ctx.query_semantics,
        raw_engine_result: raw,
        completeness: ctx.completeness,
        semantic_translation: ctx.semantic_translation,
        assumption_status: ctx.assumption_status,
        evidence_status: ctx.evidence_status,
        applicability: ctx.applicability,
        attested_conditions: ctx.attested_conditions,
    };
    match semantics.map(&input) {
        MappingOutcome::Mapped {
            logical_result,
            mapping_rule_id,
            mapping_rule_version,
            decision_trace,
        } => NormalizedVerdict::Mapped {
            logical_result,
            mapping_rule_id,
            mapping_rule_version,
            decision_trace,
        },
        MappingOutcome::Rejected {
            error,
            reason,
            decision_trace,
            ..
        } => NormalizedVerdict::Rejected {
            error_code: error.as_code().to_string(),
            reason,
            decision_trace,
        },
    }
}
