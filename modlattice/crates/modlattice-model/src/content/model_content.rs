//! 模型内容（MLT-IMPL-04 §7）。
//!
//! ## 内容边界（§7.2）在阶段 1 的落点
//!
//! §7.2 要求 Content 不得混入「数据库内部字段 / UI 临时状态 / Agent 推理过程 / MCP 请求
//! 上下文 / 生成器运行日志 / 本地文件绝对路径」。这些类别里**唯一能零误判地结构化检查**的
//! 是「与 Model/Metadata/Revision 已有字段**同一语义**的顶层键」——它们一旦进 Content 就会
//! 形成两个事实来源，因此本类型在构造期拒绝保留顶层键（见 [`ModelContent::RESERVED_KEYS`]）。
//! 注意判定标准是语义重合而非键名相同：业务 `status`（如 TaskFlow 的 TODO/DONE）与模型
//! 生命周期 `status` 不同词表，属合法语义内容，不在保留之列。
//!
//! 其余类别（绝对路径、UI 临时态、推理痕迹）**无法用键名黑名单可靠识别**（REST 路径
//! `/tasks/123` 与文件路径 `/Users/x` 同为以 `/` 开头的字符串），属**语义规则**，落 F4 的
//! Validation Engine（带 Rule ID + Severity + Version，MLT-IMPL-05 §9.3），F3 不假装已具备。
//! 该切分已登记在 `docs/implementation/F3-evidence.md`。
//!
//! ## 载荷不携带模型归属
//!
//! 载荷顶层不得出现 `modelId` 等保留键（见下），因此内容摘要与**模型资产身份**解耦：
//! 「这份内容属于哪个模型」由 [`crate::ModelRevision`] 的 `model_id` 字段唯一承载
//! （IMPL-04 §8）。注意元素自身的 `modelId` 是 MLT-03-02 §5 的必需字段（元素身份以
//! 模型为作用域），属于语义本身，不在此排除范围内。

use modlattice_kernel::{ContentDigest, DomainResult, canonical};
use serde::{Deserialize, Serialize};

use crate::content::schema_reference::SchemaReference;
use crate::element::ModelDocument;
use crate::error::ModelFailure;

/// 模型语义内容：Schema 引用 + JSON 载荷（§7.1「首期采用 JSON 作为标准交换表达」）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelContent {
    schema_reference: SchemaReference,
    payload: serde_json::Value,
}

impl ModelContent {
    /// 不得出现在载荷顶层的保留键：它们已由 `Model`/`ModelMetadata`/`ModelRevision`
    /// 承载，写进 Content 就会产生第二个事实来源（§7.2 的「数据库内部字段」的具体形态）。
    ///
    /// **`status` 不在此列**（F7 收口时定案）：模型的 `status` 是生命周期词表
    /// （DRAFT/VALIDATING/VALID/PUBLISHED/DEPRECATED/ARCHIVED，IMPL-04 §12），而业务
    /// 对象的 `status` 是领域语义本身——MLT-IMPL-08 §4 明文规定 Project 有
    /// `status ∈ {ACTIVE, ARCHIVED}`、Task 有 `status ∈ {TODO, IN_PROGRESS, DONE}`。
    /// 两者不同词表、不同承载位置（前者在 `models.status` 列与 `Model::status`，后者在
    /// 载荷内），不构成重复事实来源；把它列为保留键会让旗舰 Golden Project 无法表达
    /// 自己的领域（§3.3 第 3、5 条与 GP-06 全部落空）。判别标准始终是「是否与
    /// 模型自身字段同一语义」，而非键名相同。
    pub const RESERVED_KEYS: [&'static str; 9] = [
        "id",
        "modelId",
        "schemaId",
        "revision",
        "revisionId",
        "version",
        "versionId",
        "baselineId",
        "contentDigest",
    ];

    /// 构造内容。
    ///
    /// 载荷不得是 `null`：「没有内容」应当显式建 `{}`，`null` 会让「显式置空」与
    /// 「字段缺失」在摘要层无法区分（ADR-017 规则 4 的同一条纪律在此的镜像）。
    pub fn new(
        schema_reference: SchemaReference,
        payload: serde_json::Value,
    ) -> DomainResult<Self> {
        if payload.is_null() {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelContent",
                "载荷不得为 null；空内容请显式使用空对象表达",
                "$.payload",
            ));
        }
        if let Some(object) = payload.as_object()
            && let Some(hit) = object
                .keys()
                .find(|key| Self::RESERVED_KEYS.contains(&key.as_str()))
        {
            return Err(ModelFailure::InvariantViolation.error_at(
                "ModelContent",
                format!("顶层键 `{hit}` 属模型/修订/版本自身字段，不得在内容里重复承载"),
                &format!("$.payload.{hit}"),
            ));
        }
        Ok(Self {
            schema_reference,
            payload,
        })
    }

    /// 由模型文档构造内容（取 [`ModelDocument::content_payload`]，归属模型不进内容载荷）。
    pub fn from_document(
        schema_reference: SchemaReference,
        document: &ModelDocument,
    ) -> DomainResult<Self> {
        Self::new(schema_reference, document.content_payload())
    }

    /// Schema 引用。
    pub fn schema_reference(&self) -> &SchemaReference {
        &self.schema_reference
    }

    /// 载荷只读视图。
    pub fn payload(&self) -> &serde_json::Value {
        &self.payload
    }

    /// 内容摘要（ADR-017 canonical v1，唯一口径）。
    ///
    /// 摘要只覆盖「Schema 引用 + 语义载荷」，**不含顶层 ModelId**：归属关系是 Revision
    /// 的职责（IMPL-04 §8），把它烧进摘要会让内容寻址存储失去「相同内容 → 相同 blob」
    /// 的性质。注意元素自身的 `modelId`（MLT-03-02 §5 必需字段，元素身份以模型为
    /// 作用域）属于语义载荷本身，不在排除范围内。
    pub fn digest(&self) -> DomainResult<ContentDigest> {
        // Schema 引用一并进摘要：同一载荷换 Schema 版本是不同内容状态（§13.2）。
        canonical::digest(&self.to_value())
    }

    /// 确定性结构表示：`{schemaReference, payload}` 两段。
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::json!({
            "schemaReference": self.schema_reference.to_value(),
            "payload": self.payload,
        })
    }

    /// 从 canonical 形态还原：与 [`Self::to_value`] 严格对称。
    ///
    /// 与 `Deserialize` 实现的分工：线格式（`schema_reference`）用于接口/事载荷，
    /// canonical 形态（`schemaReference`）用于**摘要与内容寻址落盘**。仓库读回的是后者，
    /// 因此必须走本函数；两段键缺一即视为不自洽资产，不静默补默认值。
    pub fn from_value(value: &serde_json::Value) -> DomainResult<Self> {
        let missing = |key: &str| {
            ModelFailure::InvariantViolation.error_at(
                "ModelContent",
                format!("canonical 形态缺少字段 {key}"),
                "$",
            )
        };
        let reference = value
            .get("schemaReference")
            .ok_or_else(|| missing("schemaReference"))?;
        let payload = value
            .get("payload")
            .cloned()
            .ok_or_else(|| missing("payload"))?;
        Self::new(SchemaReference::from_value(reference)?, payload)
    }
}

// 持久化形态：两段对象，未知字段拒绝（防止上层塞进运行态字段绕过边界）。
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContentWire {
    schema_reference: SchemaReference,
    payload: serde_json::Value,
}

impl Serialize for ModelContent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ContentWire {
            schema_reference: self.schema_reference.clone(),
            payload: self.payload.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModelContent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = ContentWire::deserialize(deserializer)?;
        Self::new(wire.schema_reference, wire.payload).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    // 测试内允许 unwrap/expect：`-D warnings` 只约束 src 生产路径。
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::content::schema_reference::SchemaVersion;
    use modlattice_kernel::error::{ErrorCategory, code};
    use modlattice_kernel::{ModelId, SchemaId};

    fn reference() -> SchemaReference {
        SchemaReference::new(
            SchemaId::parse("00000001-0000-4000-8000-000000000000").unwrap(),
            SchemaVersion::new("1.0.0").unwrap(),
        )
    }

    #[test]
    fn null_payload_and_reserved_keys_are_refused() {
        let error = ModelContent::new(reference(), serde_json::Value::Null).unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);
        assert_eq!(error.path.as_deref(), Some("$.payload"));

        let error = ModelContent::new(
            reference(),
            serde_json::json!({"id": "重复身份", "name": "订单"}),
        )
        .unwrap_err();
        assert!(error.message.contains("顶层键 `id`"));

        // 嵌套位置不受限：保留键只查顶层，避免误伤业务字段（如 task.id）。
        assert!(
            ModelContent::new(reference(), serde_json::json!({"tasks": [{"id": "t1"}]})).is_ok()
        );
    }

    #[test]
    fn digest_covers_schema_version() {
        let payload = serde_json::json!({"name": "订单"});
        let left = ModelContent::new(reference(), payload.clone()).unwrap();
        let upgraded = SchemaReference::new(
            reference().schema_id(),
            SchemaVersion::new("1.1.0").unwrap(),
        );
        let right = ModelContent::new(upgraded, payload).unwrap();
        assert_ne!(
            left.digest().unwrap(),
            right.digest().unwrap(),
            "同一载荷配不同 Schema 版本引用是不同内容状态"
        );
        assert_eq!(left.digest().unwrap(), left.digest().unwrap());
    }

    #[test]
    fn serde_round_trip_revalidates() {
        let content = ModelContent::new(reference(), serde_json::json!({"k": 1})).unwrap();
        let text = serde_json::to_string(&content).unwrap();
        let back: ModelContent = serde_json::from_str(&text).unwrap();
        assert_eq!(back, content);
        // 未知字段被拒（运行态字段无法从序列化通道混入）。
        assert!(
            serde_json::from_value::<ModelContent>(serde_json::json!({
                "schema_reference": {"schema_id": reference().schema_id().to_text(), "version": "1.0.0"},
                "payload": {},
                "db_row_id": 7
            }))
            .is_err()
        );
    }

    /// 文档 → 内容 的桥接不改变语义载荷，但摘要口径不同：文档摘要额外绑定归属模型。
    #[test]
    fn document_bridge_projects_the_same_payload() {
        use crate::element::{ElementKind, ModelElement};
        let model = ModelId::parse("0000000a-0000-4000-8000-000000000000").unwrap();
        let mut document = ModelDocument::new(model);
        document
            .add_element(
                ModelElement::new(
                    crate::ElementId::assign(),
                    model,
                    ElementKind::new("entity").unwrap(),
                    "订单",
                    serde_json::json!({}),
                )
                .unwrap(),
            )
            .unwrap();
        let content = ModelContent::from_document(reference(), &document).unwrap();
        // 载荷与文档内容视图逐字相等（保留键检查因此不会误伤文档桥接）。
        assert_eq!(content.payload(), &document.content_payload());
        assert!(
            content.payload().get("modelId").is_none(),
            "§7.2：顶层归属字段由 Model / Revision 承载，不得混进内容"
        );
        // 同一载荷重建一次仍得同一摘要（确定性）。
        let rebuilt = ModelContent::from_document(reference(), &document).unwrap();
        assert_eq!(rebuilt.digest().unwrap(), content.digest().unwrap());
        let other_model = ModelId::parse("0000000b-0000-4000-8000-000000000000").unwrap();
        let mut foreign = ModelDocument::new(other_model);
        for element in document.elements() {
            foreign
                .add_element(
                    ModelElement::new(
                        element.id(),
                        other_model,
                        element.kind().clone(),
                        element.name(),
                        element.properties().clone(),
                    )
                    .unwrap(),
                )
                .unwrap();
        }
        // 元素自带的 `modelId` 是语义载荷的一部分（MLT-03-02 §5：元素身份以模型为
        // 作用域），因此同一内容挂到另一个模型下会得到不同摘要。
        assert_ne!(
            ModelContent::from_document(reference(), &foreign)
                .unwrap()
                .digest()
                .unwrap(),
            content.digest().unwrap()
        );
        // 文档视图同理区分归属模型（顶层 modelId 参与文档摘要）。
        assert_ne!(document.digest().unwrap(), foreign.digest().unwrap());
    }

    /// F5 存储读回协议：落盘的是 canonical 形态，还原必须走 `from_value`。
    ///
    /// 这里的断言不是走过场：适配器写入用 `to_value()`（与摘要同源），
    /// 若读回直接用 `from_str::<ModelContent>`（与 `Serialize` 同源的 snake_case），
    /// 每条已提交修订都会反序列化失败—— F5 集成测试首跑就是这么撞红的。
    /// 两侧必须在此钉住，不能再靠约定。
    #[test]
    fn canonical_form_round_trips_and_refuses_the_wire_form() {
        let content = ModelContent::new(reference(), serde_json::json!({"name": "订单"})).unwrap();
        let value = content.to_value();
        assert_eq!(
            ModelContent::from_value(&value).unwrap(),
            content,
            "canonical 形态必须可逐字还原"
        );
        // 摘要与落盘内容同源：还原后的内容重算摘要必须一致。
        assert_eq!(
            ModelContent::from_value(&value).unwrap().digest().unwrap(),
            content.digest().unwrap()
        );

        // 线形态（snake_case）不得被误当成 canonical 形态接受。
        let wire = serde_json::to_value(&content).unwrap();
        assert!(
            wire.get("schema_reference").is_some(),
            "线形态仍用 snake_case"
        );
        let error = ModelContent::from_value(&wire).unwrap_err();
        assert_eq!(error.category, ErrorCategory::Validation);
        assert_eq!(error.code, code::BUSINESS_RULE_VIOLATION);

        // 缺 payload 同样被拒（空内容不是合法模型内容）。
        assert!(
            ModelContent::from_value(
                &serde_json::json!({ "schemaReference": value["schemaReference"].clone() })
            )
            .is_err()
        );
    }
}
