//! 语义覆盖与形式化保真度（MLT-MODEL-POC-13 §5.5、§5.6 / MDP6-02）。
//!
//! **覆盖与保真分开度量**（计划 §9 硬约束）：[`SemanticCoverage`] 回答「某语义类别是否被
//! 表达」（§5.5 六值，**按语义类别**统计，非元素计数），[`FormalizationFidelity`] 回答
//! 「表达得多忠实」（§5.6 F0~F5）。二者是正交维度，可共存（如结构覆盖 `EXACT` 而保真
//! 仅 `F2`，或全部节点转换成功但行为语义 `UNSUPPORTED` 仍判不完整）。
//!
//! 定量覆盖率比率口径复用 `modlattice-formal::metrics::CoverageMetrics`（MLT-FV-011 §8.3），
//! 在可依赖 formal 的 runtime 侧计算；本模块只承载模型侧的**定性**类别，避免第二套度量。

use serde::{Deserialize, Serialize};

/// 语义覆盖类别等级（MLT-MODEL-POC-13 §5.5，6 值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[non_exhaustive]
pub enum SemanticCoverage {
    /// 精确覆盖（语义完全等价）。
    Exact,
    /// 无损覆盖（可无损还原）。
    Lossless,
    /// 部分覆盖。
    Partial,
    /// 抽象覆盖（经有意近似）。
    Abstracted,
    /// 不支持（目标无法表达该语义）。
    Unsupported,
    /// 未知（尚不能判定覆盖情况）。
    Unknown,
}

impl SemanticCoverage {
    /// 全部取值。
    pub const ALL: [SemanticCoverage; 6] = [
        SemanticCoverage::Exact,
        SemanticCoverage::Lossless,
        SemanticCoverage::Partial,
        SemanticCoverage::Abstracted,
        SemanticCoverage::Unsupported,
        SemanticCoverage::Unknown,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            SemanticCoverage::Exact => "EXACT",
            SemanticCoverage::Lossless => "LOSSLESS",
            SemanticCoverage::Partial => "PARTIAL",
            SemanticCoverage::Abstracted => "ABSTRACTED",
            SemanticCoverage::Unsupported => "UNSUPPORTED",
            SemanticCoverage::Unknown => "UNKNOWN",
        }
    }

    /// 是否属于「未达完整覆盖」（不支持或未知），用于完整性判定。
    #[must_use]
    pub fn is_gap(self) -> bool {
        matches!(
            self,
            SemanticCoverage::Unsupported | SemanticCoverage::Unknown
        )
    }
}

/// 形式化保真度等级（MLT-MODEL-POC-13 §5.6，F0~F5）。
///
/// F5 不能解释为原生建模语言所有语义均已得到证明（§5.6 尾句）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub enum FormalizationFidelity {
    /// 无形式化映射。
    F0,
    /// 仅建立来源追踪。
    F1,
    /// 结构和类型映射。
    F2,
    /// 逻辑语义映射。
    F3,
    /// 行为语义映射。
    F4,
    /// 在明确假设与范围内完成形式化证明。
    F5,
}

impl FormalizationFidelity {
    /// 全部取值。
    pub const ALL: [FormalizationFidelity; 6] = [
        FormalizationFidelity::F0,
        FormalizationFidelity::F1,
        FormalizationFidelity::F2,
        FormalizationFidelity::F3,
        FormalizationFidelity::F4,
        FormalizationFidelity::F5,
    ];

    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            FormalizationFidelity::F0 => "F0",
            FormalizationFidelity::F1 => "F1",
            FormalizationFidelity::F2 => "F2",
            FormalizationFidelity::F3 => "F3",
            FormalizationFidelity::F4 => "F4",
            FormalizationFidelity::F5 => "F5",
        }
    }
}

/// 单语义类别的覆盖评定（§5.5：覆盖率按语义类别计算）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCoverage {
    /// 语义类别标识（如「结构」「行为」「时间」「数据」）。
    pub category: String,
    /// 该类别覆盖等级。
    pub grade: SemanticCoverage,
}

/// 一份模型的类别化覆盖评定集合。
///
/// [`is_complete`](Self::is_complete) 体现 §5.5 判据：只要存在任一类别为 `Unsupported`
/// 或 `Unknown`，即便其它类别覆盖满，也判为不完整。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageAssessment {
    /// 逐类别覆盖评定。
    pub categories: Vec<CategoryCoverage>,
}

impl CoverageAssessment {
    /// 由 (类别, 等级) 序列构造。
    #[must_use]
    pub fn new(categories: Vec<CategoryCoverage>) -> Self {
        Self { categories }
    }

    /// 是否存在覆盖缺口（任一类别 `is_gap`）。空评定集视为存在缺口（未证明即不完整）。
    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.categories.is_empty() && self.categories.iter().all(|c| !c.grade.is_gap())
    }

    /// 取指定类别的覆盖等级（无则 `None`）。
    #[must_use]
    pub fn grade_of(&self, category: &str) -> Option<SemanticCoverage> {
        self.categories
            .iter()
            .find(|c| c.category == category)
            .map(|c| c.grade)
    }
}
