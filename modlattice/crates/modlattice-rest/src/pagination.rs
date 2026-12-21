//! 分页/过滤/排序统一约定（ARCH-014 §4.6）。
//!
//! 提供查询参数解析与分页响应包装，所有列表 API 使用统一结构。
//!
//! ## 总数纪律（B11 剩余 §1）
//!
//! 中立读侧端口 [`PageEnvelope`] 把「总数」表达为 `Option<u64>`：实现方只在拿到
//! 真实 `COUNT(*)`（或未分页的完整集合）时给出数值。协议层**不得**用
//! `offset + items.len()` 回填一个看起来合理的总数——那等于把编出来的页码
//! 当成事实交给工作台。总数未知时，`total_count`／`total_pages` 如实输出 `null`。

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

use modlattice_adapter_common::query_ports::{PageEnvelope, PageQuery};

/// 默认每页大小。
pub const DEFAULT_PAGE_SIZE: u32 = 20;

/// 最大每页大小（防止客户端请求过大页面）。
pub const MAX_PAGE_SIZE: u32 = 100;

/// 数字型分页参数的宽松反序列化。
///
/// query string 的值恒为字符串，而 `serde_urlencoded` 把数值类型转发给
/// `deserialize_any`（只产出字符串），`Option<u32>` 直接派生必然失败
/// （`invalid type: string "1", expected u32`）。这里同时接受整数与字符串形式，
/// 空白值视为未提供，非法值报错（不静默回落默认值）。
fn deserialize_opt_u32<'de, D>(deserializer: D) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw {
        Int(u32),
        Text(String),
    }

    match Option::<Raw>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Raw::Int(value)) => Ok(Some(value)),
        Some(Raw::Text(text)) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            trimmed
                .parse::<u32>()
                .map(Some)
                .map_err(|_| de::Error::custom(format!("分页参数必须是非负整数，收到 {text:?}")))
        }
    }
}

/// 分页查询参数（从 query string 解析）。
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    /// 页码（从 1 开始）。
    #[serde(default, deserialize_with = "deserialize_opt_u32")]
    pub page: Option<u32>,
    /// 每页大小。
    #[serde(default, deserialize_with = "deserialize_opt_u32")]
    pub page_size: Option<u32>,
    /// 排序字段。
    pub sort_by: Option<String>,
    /// 排序方向（asc/desc）。
    pub sort_order: Option<SortOrder>,
}

impl PaginationParams {
    /// 获取规范化的中立分页参数（宿主端口再校验越界，不静默夹取）。
    #[must_use]
    pub fn page_query(&self) -> PageQuery {
        PageQuery {
            page: self.page(),
            page_size: self.page_size(),
        }
    }

    /// 获取规范化的页码（最小为 1）。
    #[must_use]
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }

    /// 获取规范化的每页大小（限制在 `1..=MAX_PAGE_SIZE`）。
    #[must_use]
    pub fn page_size(&self) -> u32 {
        self.page_size
            .unwrap_or(DEFAULT_PAGE_SIZE)
            .clamp(1, MAX_PAGE_SIZE)
    }

    /// 计算偏移量（用于 SQL OFFSET）。
    #[must_use]
    pub fn offset(&self) -> u32 {
        (self.page() - 1) * self.page_size()
    }

    /// 获取排序字段（默认为 "created_at"）。
    #[must_use]
    pub fn sort_by(&self) -> &str {
        self.sort_by.as_deref().unwrap_or("created_at")
    }

    /// 获取排序方向（默认为降序）。
    #[must_use]
    pub fn sort_order(&self) -> SortOrder {
        self.sort_order.unwrap_or(SortOrder::Desc)
    }
}

/// 排序方向。
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    /// 升序。
    Asc,
    /// 降序。
    Desc,
}

/// 分页响应包装。
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    /// 当前页数据。
    pub items: Vec<T>,
    /// 分页元数据。
    pub pagination: PaginationMeta,
}

/// 分页元数据。
#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    /// 当前页码。
    pub page: u32,
    /// 每页大小。
    pub page_size: u32,
    /// 总记录数（`null` = 数据源未计数，协议层不推算）。
    pub total_count: Option<u64>,
    /// 总页数（总数未知时同样未知）。
    pub total_pages: Option<u32>,
    /// 是否有下一页。
    pub has_next: bool,
    /// 是否有上一页。
    pub has_prev: bool,
}

impl PaginationMeta {
    /// 从当前分页参数和**真实**总记录数构造元数据。
    #[must_use]
    pub fn new(page: u32, page_size: u32, total_count: u64) -> Self {
        let total_pages = if total_count == 0 {
            0
        } else {
            total_count.div_ceil(page_size as u64)
        } as u32;
        Self {
            page,
            page_size,
            total_count: Some(total_count),
            total_pages: Some(total_pages),
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }

    /// 数据源未计数时的元数据：不填推算值，只保留适配器探测出的后继位。
    #[must_use]
    pub fn unknown_total(page: u32, page_size: u32, has_more: bool) -> Self {
        Self {
            page,
            page_size,
            total_count: None,
            total_pages: None,
            has_next: has_more,
            has_prev: page > 1,
        }
    }

    /// 中立端口结果的诚实投影：有真实计数走 [`PaginationMeta::new`]，
    /// 没有就报「未知」，绝不合成一个总数。
    #[must_use]
    pub fn from_envelope(
        page: u32,
        page_size: u32,
        total_count: Option<u64>,
        has_more: bool,
    ) -> Self {
        match total_count {
            Some(count) => Self::new(page, page_size, count),
            None => Self::unknown_total(page, page_size, has_more),
        }
    }
}

impl<T: Serialize> PaginatedResponse<T> {
    /// 构造分页响应。
    #[must_use]
    pub fn new(items: Vec<T>, pagination: PaginationMeta) -> Self {
        Self { items, pagination }
    }
}

/// 把中立端口的 [`PageEnvelope`] 投影为 REST 分页响应（唯一投影处，避免各控制器
/// 各自决定怎么补总数）。
///
/// `project` 只做逐字段搬运，不得在映射里造字段。
#[must_use]
pub fn paged<V, T>(
    envelope: PageEnvelope<V>,
    mut project: impl FnMut(V) -> T,
) -> PaginatedResponse<T>
where
    T: Serialize,
{
    let meta = PaginationMeta::from_envelope(
        envelope.page,
        envelope.page_size,
        envelope.total_count,
        envelope.has_more,
    );
    PaginatedResponse::new(envelope.items.into_iter().map(&mut project).collect(), meta)
}

/// 过滤参数基类（各 controller 可扩展）。
#[derive(Debug, Default, Deserialize)]
pub struct FilterParams {
    /// 按名称模糊搜索。
    pub name: Option<String>,
    /// 按状态过滤。
    pub status: Option<String>,
    /// 按标签过滤。
    pub tag: Option<String>,
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn default_pagination() {
        let params = PaginationParams {
            page: None,
            page_size: None,
            sort_by: None,
            sort_order: None,
        };
        assert_eq!(params.page(), 1);
        assert_eq!(params.page_size(), 20);
        assert_eq!(params.offset(), 0);
        assert_eq!(params.sort_by(), "created_at");
        assert_eq!(params.sort_order(), SortOrder::Desc);
    }

    #[test]
    fn custom_pagination() {
        let params = PaginationParams {
            page: Some(3),
            page_size: Some(50),
            sort_by: Some("name".to_string()),
            sort_order: Some(SortOrder::Asc),
        };
        assert_eq!(params.page(), 3);
        assert_eq!(params.page_size(), 50);
        assert_eq!(params.offset(), 100);
        assert_eq!(params.sort_by(), "name");
        assert_eq!(params.sort_order(), SortOrder::Asc);
    }

    #[test]
    fn page_size_clamped() {
        let params = PaginationParams {
            page: Some(1),
            page_size: Some(500),
            sort_by: None,
            sort_order: None,
        };
        assert_eq!(params.page_size(), MAX_PAGE_SIZE);
    }

    #[test]
    fn page_zero_becomes_one() {
        let params = PaginationParams {
            page: Some(0),
            page_size: None,
            sort_by: None,
            sort_order: None,
        };
        assert_eq!(params.page(), 1);
    }

    /// 数字型参数同时接受字符串与整数形式（query string 恒为字符串）。
    #[test]
    fn numeric_params_accept_string_and_integer_forms() {
        let from_strings: PaginationParams =
            serde_json::from_str(r#"{"page":"2","page_size":"50"}"#).unwrap();
        assert_eq!(from_strings.page(), 2);
        assert_eq!(from_strings.page_size(), 50);

        let from_ints: PaginationParams =
            serde_json::from_str(r#"{"page":3,"page_size":10}"#).unwrap();
        assert_eq!(from_ints.page(), 3);
        assert_eq!(from_ints.page_size(), 10);
    }

    /// 空白值视为未提供；非法值必须报错，不得静默回落默认值。
    #[test]
    fn blank_numeric_param_is_absent_and_invalid_is_rejected() {
        let blank: PaginationParams = serde_json::from_str(r#"{"page":"  "}"#).unwrap();
        assert_eq!(blank.page, None);
        assert_eq!(blank.page(), 1);

        assert!(serde_json::from_str::<PaginationParams>(r#"{"page":"abc"}"#).is_err());
        assert!(serde_json::from_str::<PaginationParams>(r#"{"page_size":"-1"}"#).is_err());
    }

    #[test]
    fn pagination_meta_calculation() {
        let meta = PaginationMeta::new(1, 20, 55);
        assert_eq!(meta.total_pages, Some(3));
        assert_eq!(meta.total_count, Some(55));
        assert!(meta.has_next);
        assert!(!meta.has_prev);

        let meta2 = PaginationMeta::new(3, 20, 55);
        assert!(!meta2.has_next);
        assert!(meta2.has_prev);
    }

    #[test]
    fn pagination_meta_empty() {
        let meta = PaginationMeta::new(1, 20, 0);
        assert_eq!(meta.total_pages, Some(0));
        assert!(!meta.has_next);
        assert!(!meta.has_prev);
    }

    /// 数据源未计数时报「未知」，不得用 offset + len 推算出页码。
    #[test]
    fn unknown_total_is_not_fabricated() {
        let meta = PaginationMeta::unknown_total(3, 20, true);
        assert_eq!(meta.total_count, None);
        assert_eq!(meta.total_pages, None);
        assert!(meta.has_next, "后继位只用适配器探测结果");
        assert!(meta.has_prev);

        let from_envelope = PaginationMeta::from_envelope(2, 10, None, false);
        assert_eq!(from_envelope.total_count, None);
        assert_eq!(from_envelope.total_pages, None);
        assert!(!from_envelope.has_next);

        assert_eq!(
            PaginationMeta::from_envelope(1, 20, Some(41), true).total_pages,
            Some(3)
        );
    }

    /// 中立结果的诚实投影：无总数时即使第二页空也不得填零。
    #[test]
    fn paged_projects_envelope_without_fabricating_total() {
        let page = PageQuery {
            page: 2,
            page_size: 10,
        };
        let env = PageEnvelope::unknown_total(vec![1u8, 2], page, true);
        let resp: PaginatedResponse<u8> = paged(env, |value| value);
        assert_eq!(resp.items, vec![1, 2]);
        assert_eq!(resp.pagination.total_count, None);
        assert!(resp.pagination.has_next);

        let env = PageEnvelope::with_total(vec!["a".to_string()], page, 7, false);
        let resp: PaginatedResponse<String> = paged(env, |value| value);
        assert_eq!(resp.pagination.total_count, Some(7));
        assert_eq!(resp.pagination.total_pages, Some(1));
    }
}
