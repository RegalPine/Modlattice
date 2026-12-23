//! Round-trip 差异可枚举（MLT-MODEL-IMPL-05 §10 / MLT-MODEL-03 §9 / MDP4-06）。
//!
//! ## 首期口径（MLT-MODEL-03 §553 / 计划 §11）
//!
//! P0 **不要求 BYTE_EXACT**（全量 Serializer 属 P1）。此处只做两件事：
//!
//! 1. **未修改内容原样保留原生字节**—— [`crate::NativeContentReference`] 的摘要在「解析 →
//!    不改 → 再取原文」前后恒等，证明原文没被有损改写（IMPL-03 双表示的落点）。
//! 2. **差异可枚举、分级**——两次统一表示对比出的不同，按 [`RoundTripKind`] 分成
//!    `SYNTACTIC / STRUCTURAL / SEMANTIC`（MLT-MODEL-03 §9），而非笼统一个「不相等」布尔。
//!
//! ## 隔离形态（IMPL-05 §12.1）
//!
//! 明确为**同进程内置** Adapter：解析就在本 crate 内同步进行。外部进程 / WASM / 插件市场隔离
//! 属 §12.2 的 P2，不做——本模块不引任何 IPC/FFI。

use serde::{Deserialize, Serialize};

use crate::content::NativeContentReference;
use crate::element::{ElementId, ModelDocument};

/// Round-trip 差异分级（MLT-MODEL-03 §9）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RoundTripKind {
    /// 句法层：文本表示不同（如属性键顺序、空白），语义等价。首期不追求消除。
    Syntactic,
    /// 结构层：元素/关系集合或连接不同。
    Structural,
    /// 语义层：同一元素的关键属性/身份发生变化。
    Semantic,
}

impl RoundTripKind {
    /// 稳定文本。
    pub fn as_str(self) -> &'static str {
        match self {
            RoundTripKind::Syntactic => "SYNTACTIC",
            RoundTripKind::Structural => "STRUCTURAL",
            RoundTripKind::Semantic => "SEMANTIC",
        }
    }
}

/// 一处 Round-trip 差异（分级 + 定位到元素 + 说明）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffItem {
    kind: RoundTripKind,
    /// 涉及元素身份（可定位；无则 None，如集合级增删）。
    element: Option<ElementId>,
    detail: String,
}

/// 一次 Round-trip 的差异集合（可枚举，逐条带分级）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoundTripDiff {
    items: Vec<DiffItem>,
}

impl RoundTripDiff {
    /// 空差异（round-trip 干净）。
    pub fn clean() -> Self {
        Self::default()
    }

    /// 追加分项。
    pub fn push(&mut self, item: DiffItem) {
        self.items.push(item);
    }

    /// 全部分项。
    pub fn items(&self) -> &[DiffItem] {
        &self.items
    }

    /// 是否无差异。
    pub fn is_clean(&self) -> bool {
        self.items.is_empty()
    }

    /// 某分级的差异条数（可核对「结构差异为 0、仅句法差异」这类结论）。
    pub fn count_of(&self, kind: RoundTripKind) -> usize {
        self.items.iter().filter(|item| item.kind == kind).count()
    }

    /// 由逐项分级推导出最高严重度（Semantic > Structural > Syntactic）。
    pub fn worst(&self) -> Option<RoundTripKind> {
        // RoundTripKind 的 Ord 变体序即严重度升序，直接取最大。
        self.items.iter().map(|item| item.kind).max()
    }
}

/// 构造一处差异。
pub fn diff_item(
    kind: RoundTripKind,
    element: Option<ElementId>,
    detail: impl Into<String>,
) -> DiffItem {
    DiffItem {
        kind,
        element,
        detail: detail.into(),
    }
}

/// 对比两份统一表示文档，产出可枚举、分级的差异。
///
/// 只按**语义键身份**对齐元素（不用名称/位置）：`Structural` 记集合增删，`Semantic` 记同身份
/// 元素的名称/属性变化。句法层（键顺序）不参与——`to_value()` 已是确定性形状。
pub fn compare_documents(before: &ModelDocument, after: &ModelDocument) -> RoundTripDiff {
    let mut out = RoundTripDiff::clean();

    let before_ids: Vec<ElementId> = before
        .elements()
        .iter()
        .map(|element| element.id())
        .collect();
    let after_ids: Vec<ElementId> = after
        .elements()
        .iter()
        .map(|element| element.id())
        .collect();

    for id in &before_ids {
        if !after_ids.contains(id) {
            out.push(diff_item(
                RoundTripKind::Structural,
                Some(*id),
                "元素在 round-trip 后缺失",
            ));
        }
    }
    for id in &after_ids {
        if !before_ids.contains(id) {
            out.push(diff_item(
                RoundTripKind::Structural,
                Some(*id),
                "round-trip 多出未预期的元素",
            ));
        }
    }
    // 同身份元素：比对规范化结构，差异落 Semantic。
    for id in &before_ids {
        let (Some(previous), Some(current)) = (before.find_element(id), after.find_element(id))
        else {
            continue;
        };
        if previous.to_value() != current.to_value() {
            out.push(diff_item(
                RoundTripKind::Semantic,
                Some(*id),
                "同一元素身份的内容发生变化",
            ));
        }
    }
    out
}

/// 校验「未修改内容原样保留原生字节」：同一份原文解析两次，其 [`NativeContentReference`]
/// 摘要必须恒等（证明未对原文做有损改写；这是 P0 版的无损 round-trip 底线）。
pub fn native_preservation_holds(
    first: &NativeContentReference,
    second: &NativeContentReference,
) -> bool {
    first.content_digest() == second.content_digest()
        && first.media_type() == second.media_type()
        && first.byte_len() == second.byte_len()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::element::{ElementKind, ModelElement};
    use modlattice_kernel::ModelId;

    fn model() -> ModelId {
        ModelId::generate()
    }

    fn element(id: ModelId, key: &str, name: &str) -> ModelElement {
        ModelElement::from_semantic_key(
            id,
            ElementKind::new("entity").unwrap(),
            key,
            name,
            serde_json::json!({}),
        )
        .unwrap()
    }

    #[test]
    fn identical_documents_yield_clean_diff() {
        let m = model();
        let mut a = ModelDocument::new(m);
        let mut b = ModelDocument::new(m);
        let e = element(m, "k1", "订单");
        a.add_element(e.clone()).unwrap();
        b.add_element(e).unwrap();
        let diff = compare_documents(&a, &b);
        assert!(
            diff.is_clean(),
            "同一身份同内容不得报差异：{:?}",
            diff.items()
        );
    }

    #[test]
    fn rename_same_identity_is_semantic_not_structural() {
        let m = model();
        let mut a = ModelDocument::new(m);
        let mut b = ModelDocument::new(m);
        let left = element(m, "k1", "原名");
        let mut right = element(m, "k1", "新名");
        // 身份来自语义键，改名不改 id → 两文档元素身份集合相同。
        assert_eq!(left.id(), right.id());
        right.rename("新名").unwrap();
        a.add_element(left).unwrap();
        b.add_element(right).unwrap();
        let diff = compare_documents(&a, &b);
        assert_eq!(
            diff.count_of(RoundTripKind::Structural),
            0,
            "身份未变，无结构差异"
        );
        assert_eq!(
            diff.count_of(RoundTripKind::Semantic),
            1,
            "内容变化落语义级"
        );
        assert_eq!(diff.worst(), Some(RoundTripKind::Semantic));
    }

    #[test]
    fn removed_element_is_structural() {
        let m = model();
        let mut a = ModelDocument::new(m);
        let b = ModelDocument::new(m);
        a.add_element(element(m, "k1", "订单")).unwrap();
        let diff = compare_documents(&a, &b);
        assert_eq!(diff.count_of(RoundTripKind::Structural), 1);
    }
}
