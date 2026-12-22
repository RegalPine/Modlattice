//! 高层引擎适配契约 + 归一前后的数据形状（MLT-FV-005 §6.2 同步 P0 子集）。
//!
//! 只保留全同步执行栈（MLT-ADR-027）下有对应物的六个槽位：
//! `describe` / `check_compatibility` / `translate` / `execute` / `normalize` / `health_check`。
//! `poll` / `cancel` 等异步续跑槽位在同步形态下无对应物，登记留 FVP5（见 crate 文档），
//! 不预留空壳方法。

use std::collections::BTreeSet;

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

/// 一条待验目标：义务标识 + 已由上层编码的 SMT-LIB2 断言段。
///
/// 富编码（模型→SMT2 的完整翻译）留后续阶段；本阶段 `translate` 只负责**装配框架 +
/// 稳定序 + 逐目标 check-sat 定界**，是真实且必要的组合工作（非空壳）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Smt2Goal {
    /// 证明义务标识（用于回填台账行 / 证据定位）。
    pub obligation_id: String,
    /// 已编码的 `declare-const` / `assert` 等 SMT2 主体（不含框架）。
    pub smt2_body: String,
}

/// 组装后的可执行 SMT2 脚本（写入 work_root 下临时文件，经 `-smt2` 交给 Z3）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Smt2Script {
    /// `(set-logic ...)` 逻辑名（如 `QF_LIA`）。
    pub logic: String,
    /// 完整脚本正文（含逐目标的 push/assert/check-sat/pop 定界）。
    pub body: String,
}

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

    /// 把待验目标编码为可执行 SMT2 脚本（装配框架 + 稳定序 + 逐目标 check-sat 定界）。
    fn translate(&self, goals: &[Smt2Goal], logic: &str) -> Result<Smt2Script, EngineError>;

    /// 执行脚本（经注入的进程端口跑子进程），交回归一前的原始事实与分类裁决。
    fn execute(
        &self,
        script: &Smt2Script,
        cwd: &std::path::Path,
        budget: &ResourceBudget,
    ) -> RawRun;

    /// 把原生裁决 + 语义前置**委托** formal 映射为逻辑结论（不自带映射表）。
    fn normalize(&self, run: &RawRun, ctx: &SemanticsContext<'_>) -> NormalizedVerdict;

    /// 运行期健康检查。
    fn health_check(&self) -> EngineHealth;
}
