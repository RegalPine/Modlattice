//! 分页/过滤/排序统一约定（ARCH-014 §4.6）。
//!
//! 提供查询参数解析与分页响应包装，所有列表 API 使用统一结构。

use serde::{Deserialize, Serialize};

/// 默认每页大小。
pub const DEFAULT_PAGE_SIZE: u32 = 20;

/// 最大每页大小（防止客户端请求过大页面）。
pub const MAX_PAGE_SIZE: u32 = 100;

/// 分页查询参数（从 query string 解析）。
#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    /// 页码（从 1 开始）。
    pub page: Option<u32>,
    /// 每页大小。
    pub page_size: Option<u32>,
    /// 排序字段。
    pub sort_by: Option<String>,
    /// 排序方向（asc/desc）。
    pub sort_order: Option<SortOrder>,
}

impl PaginationParams {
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
    /// 总记录数。
    pub total_count: u64,
    /// 总页数。
    pub total_pages: u32,
    /// 是否有下一页。
    pub has_next: bool,
    /// 是否有上一页。
    pub has_prev: bool,
}

impl PaginationMeta {
    /// 从当前分页参数和总记录数构造元数据。
    #[must_use]
    pub fn new(page: u32, page_size: u32, total_count: u64) -> Self {
        let total_pages = if total_count == 0 {
            0
        } else {
            ((total_count as u64) + (page_size as u64) - 1) / (page_size as u64)
        } as u32;
        Self {
            page,
            page_size,
            total_count,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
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

    #[test]
    fn pagination_meta_calculation() {
        let meta = PaginationMeta::new(1, 20, 55);
        assert_eq!(meta.total_pages, 3);
        assert!(meta.has_next);
        assert!(!meta.has_prev);

        let meta2 = PaginationMeta::new(3, 20, 55);
        assert!(!meta2.has_next);
        assert!(meta2.has_prev);
    }

    #[test]
    fn pagination_meta_empty() {
        let meta = PaginationMeta::new(1, 20, 0);
        assert_eq!(meta.total_pages, 0);
        assert!(!meta.has_next);
        assert!(!meta.has_prev);
    }
}
