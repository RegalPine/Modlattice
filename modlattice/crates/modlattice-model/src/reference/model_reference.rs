//! 跨模型引用（MLT-IMPL-04 §13、MLT-IMPL-05 §8「Reference Resolver」的领域侧形态）。
//!
//! ## 只有钉定形态，没有「最新」
//!
//! `MLT-IMPL-05 §6.2` 禁止「自动选最新」与「版本缺失静默回退」。同一纪律在模型引用上的
//! 落点是：[`ModelReference`] **只有** `to_revision` / `to_version` 两个构造入口，
//! 不存在 `ModelReference::latest()`，也不存在 `Option<target>` 字段——需要「当前状态」时，
//! 调用方必须先去仓储解析出一个确定的 RevisionId，再构造引用。理由与 Schema 引用完全一致：
//! 可复现的输入（§10「Baseline 应能够用于生成活动的可复现输入」、§13.3「Project 必须记录
//! 使用的 Revision 或 Version」）不能建立在一个会漂移的指针上。
//!
//! 下方 `compile_fail` 文档测试是这条规则的编译期证据。

use modlattice_kernel::{DomainResult, ModelId, RevisionId, VersionId};
use serde::{Deserialize, Serialize};

use crate::error::ModelFailure;

/// 被钉定的目标状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PinnedTarget {
    /// 钉定到某个修订（IMPL-04 §8）。
    Revision(RevisionId),
    /// 钉定到某个正式发布版本（IMPL-04 §9）。
    Version(VersionId),
}

impl PinnedTarget {
    /// 目标修订身份（非修订目标返回错误，不静默给 nil）。
    pub fn as_revision(&self) -> DomainResult<RevisionId> {
        match self {
            PinnedTarget::Revision(id) => Ok(*id),
            PinnedTarget::Version(_) => Err(ModelFailure::InvariantViolation.error_at(
                "PinnedTarget",
                "该引用指向发布版本，不是修订",
                "$.target.revision",
            )),
        }
    }

    /// 目标版本身份（非版本目标返回错误）。
    pub fn as_version(&self) -> DomainResult<VersionId> {
        match self {
            PinnedTarget::Version(id) => Ok(*id),
            PinnedTarget::Revision(_) => Err(ModelFailure::InvariantViolation.error_at(
                "PinnedTarget",
                "该引用指向修订，不是发布版本",
                "$.target.version",
            )),
        }
    }

    /// 稳定标签，用于诊断与持久化列值（`revision` / `version`）。
    pub fn as_str(&self) -> &'static str {
        match self {
            PinnedTarget::Revision(_) => "revision",
            PinnedTarget::Version(_) => "version",
        }
    }
}

/// 对另一个模型确定状态的正式引用。
///
/// ## 反例（编译失败）
///
/// ```compile_fail
/// use modlattice_model::{ModelId, ModelReference};
///
/// # fn m() -> ModelId { ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap() }
/// // §6.2 口径：不得存在「指向最新」的引用入口。
/// let _ = ModelReference::latest(m());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelReference {
    model_id: ModelId,
    target: PinnedTarget,
}

impl ModelReference {
    /// 引用某个确定修订。
    pub fn to_revision(model_id: ModelId, revision_id: RevisionId) -> Self {
        Self {
            model_id,
            target: PinnedTarget::Revision(revision_id),
        }
    }

    /// 引用某个正式发布版本。
    pub fn to_version(model_id: ModelId, version_id: VersionId) -> Self {
        Self {
            model_id,
            target: PinnedTarget::Version(version_id),
        }
    }

    /// 被引用模型的身份（§13.3「使用的 Model Identity」）。
    pub fn model_id(&self) -> ModelId {
        self.model_id
    }

    /// 钉定的目标状态。
    pub fn target(&self) -> PinnedTarget {
        self.target
    }

    /// 引用是否指向修订（Baseline 成员完整性检查用）。
    pub fn is_revision_pin(&self) -> bool {
        matches!(self.target, PinnedTarget::Revision(_))
    }

    /// 结构表示（进摘要与持久化共用同一形状，键名固定）。
    pub fn to_value(&self) -> serde_json::Value {
        let target_id = match self.target {
            PinnedTarget::Revision(id) => id.to_text(),
            PinnedTarget::Version(id) => id.to_text(),
        };
        serde_json::json!({
            "modelId": self.model_id.to_text(),
            "targetKind": self.target.as_str(),
            "targetId": target_id,
        })
    }
}

// 序列化形态与 `to_value` 同构（camelCase 文本是跨进程契约，不随内部字段名漂移）。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReferenceWire {
    model_id: ModelId,
    target_kind: String,
    target_id: String,
}

impl Serialize for ModelReference {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ReferenceWire {
            model_id: self.model_id,
            target_kind: self.target.as_str().to_string(),
            target_id: match self.target {
                PinnedTarget::Revision(id) => id.to_text(),
                PinnedTarget::Version(id) => id.to_text(),
            },
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelReference {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = ReferenceWire::deserialize(deserializer)?;
        let (kind, id) = (wire.target_kind.as_str(), wire.target_id.as_str());
        match kind {
            "revision" => Ok(Self::to_revision(
                wire.model_id,
                RevisionId::parse(id).map_err(serde::de::Error::custom)?,
            )),
            "version" => Ok(Self::to_version(
                wire.model_id,
                VersionId::parse(id).map_err(serde::de::Error::custom)?,
            )),
            other => Err(serde::de::Error::custom(format!(
                "未知的引用目标类别 `{other}`（只允许 revision/version）"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use modlattice_kernel::error::{ErrorCategory, code};

    fn model() -> ModelId {
        ModelId::parse("00000001-0000-4000-8000-000000000000").unwrap()
    }

    fn revision() -> RevisionId {
        RevisionId::parse("00000002-0000-4000-8000-000000000000").unwrap()
    }

    fn version() -> VersionId {
        VersionId::parse("00000003-0000-4000-8000-000000000000").unwrap()
    }

    #[test]
    fn a_reference_always_names_one_concrete_state() {
        let rev = ModelReference::to_revision(model(), revision());
        assert_eq!(rev.model_id(), model());
        assert_eq!(rev.target().as_revision().unwrap(), revision());
        assert!(rev.is_revision_pin());
        // 取错形态得到明确错误，而不是 nil 或静默回退。
        let error = rev.target().as_version().unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.target.version"));

        let ver = ModelReference::to_version(model(), version());
        assert_eq!(ver.target().as_version().unwrap(), version());
        assert_eq!(
            ver.target().as_revision().unwrap_err().code,
            code::BUSINESS_RULE_VIOLATION
        );
        assert_eq!(rev.target().as_str(), "revision");
        assert_eq!(ver.target().as_str(), "version");
    }

    #[test]
    fn value_and_serde_agree_on_three_keys() {
        let reference = ModelReference::to_revision(model(), revision());
        let value = reference.to_value();
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.as_str())
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["modelId", "targetId", "targetKind"]);
        assert_eq!(
            value["targetId"].as_str(),
            Some(revision().to_text().as_str())
        );

        let back: ModelReference = serde_json::from_value(reference.to_value()).unwrap();
        assert_eq!(back, reference);
        // 「缺目标」的形态被拒：等价于禁止无版本引用。
        assert!(
            serde_json::from_value::<ModelReference>(serde_json::json!({
                "modelId": model().to_text()
            }))
            .is_err()
        );
        // 未知目标类别同样被拒（不得猜测）。
        assert!(
            serde_json::from_value::<ModelReference>(serde_json::json!({
                "modelId": model().to_text(),
                "targetKind": "head",
                "targetId": revision().to_text(),
            }))
            .is_err()
        );
    }

    #[test]
    fn references_to_different_states_are_distinguishable() {
        let rev_a = ModelReference::to_revision(
            model(),
            RevisionId::parse("0000000a-0000-4000-8000-000000000000").unwrap(),
        );
        let rev_b = ModelReference::to_revision(
            model(),
            RevisionId::parse("0000000b-0000-4000-8000-000000000000").unwrap(),
        );
        assert_ne!(rev_a, rev_b);
        assert_ne!(
            rev_a.to_value()["targetId"],
            rev_b.to_value()["targetId"],
            "同一模型的两个修订必须可区分（§13.3 追溯要求）"
        );
    }
}
