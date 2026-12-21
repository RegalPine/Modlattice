//! 类型化运行上下文（完整 P0 收口 B04 第 6 条）。
//!
//! ## 要解决的问题
//!
//! 旧 E2E 各阶段只收到 `project_id` / `execution_id` 两个字符串，于是每个阶段都只能
//! 自己 `format!("DOM-{}", EntityId::now_v7())` 造身份——阶段之间传递的是**编出来的
//! 文本**，不是上游真的写进仓储的资产。这样 GP-E01~E18 的链条在证据上是假的。
//!
//! 本模块把跨阶段事实收进一个类型：上游阶段调用能力成功后登记 [`AssetRef`]
//! （模型 / 修订 / 内容摘要三元组），下游阶段必须经 [`RunContext`] 的 `require_*` 方法族取用。
//! 取不到就报错，不允许现场伪造一个 ID 继续往下走。

use std::path::{Path, PathBuf};

use modlattice_kernel::{ActorId, ContentDigest, ModelId, PrincipalId, RevisionId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 一次真实落库回执：模型身份 + 不可变修订 + 内容摘要。
///
/// 三个字段都来自仓储而非调用方自报，因此可以据此回查「声称的修订确实是那条内容」。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetRef {
    /// 模型身份（UUID 文本）。
    pub model_id: String,
    /// 修订身份（UUID 文本）。
    pub revision_id: String,
    /// 修订内容摘要（64 位小写十六进制）。
    pub content_digest: String,
}

impl AssetRef {
    /// 由能力输出构造。
    ///
    /// 能力输出的命名约定是唯一形状（IMPL-07 §12）：通用资产用
    /// `modelId`/`revisionId`/`contentDigest`，多产物能力用**首字母小写**的前缀
    /// 区分（`sourceModelId`、`decisionRevisionId` 等）。两种都接，但不接任意键
    /// ——坐标必须来自能力回执而不是调用方自报。
    pub fn from_output(output: &Value, prefix: &str) -> Option<Self> {
        let head = prefix.trim();
        let lower =
            |text: &str| -> String { format!("{}{}", text[..1].to_lowercase(), &text[1..]) };
        let pick = |suffix: &str| {
            let mut candidates = Vec::new();
            if !head.is_empty() {
                candidates.push(format!("{}{suffix}", lower(head)));
                candidates.push(format!("{}{suffix}", head[..1].to_uppercase() + &head[1..]));
            }
            candidates.push(lower(suffix));
            candidates
                .iter()
                .find_map(|key| output.get(key.as_str()).and_then(Value::as_str))
                .map(str::to_string)
        };
        Some(Self {
            model_id: pick("ModelId")?,
            revision_id: pick("RevisionId")?,
            content_digest: pick("ContentDigest").or_else(|| pick("Digest"))?,
        })
    }

    /// 模型身份（解析为强类型，避免下游继续传字符串）。
    pub fn model(&self) -> Result<ModelId, modlattice_kernel::DomainError> {
        ModelId::parse(&self.model_id)
    }

    /// 修订身份。
    pub fn revision(&self) -> Result<RevisionId, modlattice_kernel::DomainError> {
        RevisionId::parse(&self.revision_id)
    }

    /// 内容摘要。
    pub fn digest(&self) -> Result<ContentDigest, modlattice_kernel::DomainError> {
        ContentDigest::from_hex(&self.content_digest)
    }

    /// 作为 Model Baseline 成员提交。
    #[must_use]
    pub fn as_baseline_member(&self) -> Value {
        serde_json::json!({
            "modelId": self.model_id,
            "revisionId": self.revision_id,
            "contentDigest": self.content_digest,
        })
    }
}

/// 一次 E2E 运行的全部跨阶段事实。
#[derive(Debug, Clone)]
pub struct RunContext {
    /// 数据目录（真实 SQLite 所在处）。
    pub data_dir: PathBuf,
    /// 业务项目标识（仅作展示与追踪标签，不再充当资产身份的替身）。
    pub project_id: String,
    /// 本次运行标识（幂等键前缀，避免同库重复运行命中复用路径）。
    pub execution_id: String,
    /// 运行主体。
    pub actor: ActorId,
    /// 需求确认主体（基线冻结必须留痕，B04 第 3 条）。
    pub principal: PrincipalId,
    /// `requirement.source` 资产（GP-E01）。
    pub source: Option<AssetRef>,
    /// `requirement.extraction` 资产（GP-E02）。
    pub extraction: Option<AssetRef>,
    /// `requirement.finding` 资产（GP-E03）。
    pub finding: Option<AssetRef>,
    /// 已入库需求：业务 RequirementId → `requirement.spec` 资产。
    pub requirements: Vec<(String, AssetRef)>,
    /// `requirement.baseline` 资产（GP-E04）。
    pub requirement_baseline: Option<AssetRef>,
    /// 各模型修订：model_type → 资产（GP-E05~E07）。
    pub model_revisions: Vec<(String, AssetRef)>,
    /// Model Baseline 身份与成员摘要（GP-E08 之后的冻结事实）。
    pub model_baseline: Option<ModelBaseline>,
}

/// 一次 Model Baseline 冻结的回执。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelBaseline {
    /// 仓储返回的真实 BaselineId。
    pub baseline_id: String,
    /// 成员数。
    pub member_count: usize,
    /// 成员集合摘要（顺序无关确定性）。
    pub members_digest: String,
}

impl RunContext {
    /// 建立一次运行的上下文；资产槽位全部为空，由阶段函数逐个填。
    pub fn new(
        data_dir: &Path,
        project_id: impl Into<String>,
        execution_id: impl Into<String>,
        actor: ActorId,
        principal: PrincipalId,
    ) -> Self {
        Self {
            data_dir: data_dir.to_path_buf(),
            project_id: project_id.into(),
            execution_id: execution_id.into(),
            actor,
            principal,
            source: None,
            extraction: None,
            finding: None,
            requirements: Vec::new(),
            requirement_baseline: None,
            model_revisions: Vec::new(),
            model_baseline: None,
        }
    }

    /// 本次运行的幂等键（同一运行内按步骤区分，跨运行不碰撞）。
    #[must_use]
    pub fn key(&self, step: &str) -> String {
        format!("{}:{step}", self.execution_id)
    }

    /// 取上游必须已产出的资产；缺失即失败，不接受「先跑下去再说」。
    fn require<'a>(slot: &'a Option<AssetRef>, what: &str) -> Result<&'a AssetRef, String> {
        slot.as_ref().ok_or_else(|| {
            format!("{what} 尚未由上游阶段产出，禁止在本阶段自造资产（B04 第 6 条）")
        })
    }

    /// 来源资产（GP-E01 的落库事实）。
    pub fn require_source(&self) -> Result<&AssetRef, String> {
        Self::require(&self.source, "requirement.source")
    }

    /// 解析结果资产（GP-E02 的落库事实）。
    pub fn require_extraction(&self) -> Result<&AssetRef, String> {
        Self::require(&self.extraction, "requirement.extraction")
    }

    /// 发现资产（GP-E03 的落库事实）。
    pub fn require_finding(&self) -> Result<&AssetRef, String> {
        Self::require(&self.finding, "requirement.finding")
    }

    /// 需求基线资产（GP-E04 的冻结事实）。
    pub fn require_baseline(&self) -> Result<&AssetRef, String> {
        Self::require(&self.requirement_baseline, "requirement.baseline")
    }

    /// 某类型的模型修订资产。
    pub fn require_model(&self, model_type: &str) -> Result<&AssetRef, String> {
        self.model_revisions
            .iter()
            .find(|(key, _)| key == model_type)
            .map(|(_, asset)| asset)
            .ok_or_else(|| format!("模型 {model_type} 的修订尚未产出，禁止自造身份（B04 第 6 条）"))
    }

    /// 已入库需求的资产坐标（供映射与生成阶段引用真实修订）。
    pub fn requirement(&self, requirement_id: &str) -> Option<&AssetRef> {
        self.requirements
            .iter()
            .find(|(key, _)| key == requirement_id)
            .map(|(_, asset)| asset)
    }

    /// 已登记资产的条数（负例与跨重启回读断言用）。
    #[must_use]
    pub fn asset_count(&self) -> usize {
        usize::from(self.source.is_some())
            + usize::from(self.extraction.is_some())
            + usize::from(self.finding.is_some())
            + self.requirements.len()
            + usize::from(self.requirement_baseline.is_some())
            + self.model_revisions.len()
            + usize::from(self.model_baseline.is_some())
    }

    /// 运行上下文的证据投影（进 Evidence，便于按 JSON 核对链路闭合）。
    #[must_use]
    pub fn evidence(&self) -> Value {
        serde_json::json!({
            "project_id": self.project_id,
            "execution_id": self.execution_id,
            "source": self.source,
            "extraction": self.extraction,
            "finding": self.finding,
            "requirement_count": self.requirements.len(),
            "requirement_baseline": self.requirement_baseline,
            "model_revisions": self
                .model_revisions
                .iter()
                .map(|(kind, asset)| serde_json::json!({"model_type": kind, "asset": asset}))
                .collect::<Vec<_>>(),
            "model_baseline": self.model_baseline,
        })
    }
}
