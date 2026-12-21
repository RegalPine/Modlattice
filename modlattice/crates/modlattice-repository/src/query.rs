//! 查询条件与分页（MLT-IMPL-06 §12）。
//!
//! §12 的两条硬约束在本模块成形：
//!
//! 1. **「查询结果应明确排序规则，避免依赖数据库返回顺序」** → 排序不是可选装饰，
//!    [`ModelSort`] 与 [`HistorySort`] 各只有白名单取值，且每个取值都固定一条**次级键**
//!    （通常是稳定身份），使得同值行的相对顺序也确定；
//! 2. **「Repository 不应提供无限制动态 SQL 接口」** → 适配器侧拼接 ORDER BY 时只能取
//!    [`ModelSort::order_clause`] / [`HistorySort::order_clause`] 返回的字面量，
//!    过滤条件同样是结构体字段而非调用方给的表达式。
//!
//! 分页上限 [`Page::MAX_LIMIT`] 是刻意的：无上限的 `limit` 会让一次查询把整库读进内存，
//! 而 §12 的「分页查询」若可被绕过就失去意义。

use modlattice_kernel::Timestamp;
use modlattice_model::ModelStatus;

use crate::error::{RepositoryError, RepositoryResult};

/// 分页请求（偏移式，与 SQLite `LIMIT/OFFSET` 同形但不出现 SQL）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    /// 跳过行数。
    pub offset: u64,
    /// 返回行数上限。
    pub limit: u32,
}

impl Page {
    /// 单页允许的最大行数。
    pub const MAX_LIMIT: u32 = 500;
    /// 未显式指定时的默认页大小。
    pub const DEFAULT_LIMIT: u32 = 50;

    /// 受控构造：`limit` 必须落在 `1..=MAX_LIMIT`。
    ///
    /// 越界归入 §13 的 `IntegrityViolation`（约束未满足）而不是 `StorageFailure`：
    /// 分页参数不是存储层故障，也不能谎称「数据不完整」；因此消息里显式点明
    /// 这是调用方参数越界，以免诊断时被误读为库内损坏。
    pub fn new(offset: u64, limit: u32) -> RepositoryResult<Self> {
        if limit == 0 || limit > Self::MAX_LIMIT {
            return Err(RepositoryError::integrity(
                crate::error::AssetKind::Model,
                format!("page.limit={limit}"),
                format!(
                    "分页大小越界：允许 1..={}，0 与超上限一律拒绝（§12 禁无限制查询）",
                    Self::MAX_LIMIT
                ),
            ));
        }
        Ok(Self { offset, limit })
    }

    /// 默认首页。
    pub fn first() -> Self {
        Self {
            offset: 0,
            limit: Self::DEFAULT_LIMIT,
        }
    }

    /// 请求行数（适配器据此判定返回集是否被截断）。
    pub fn limit(&self) -> u32 {
        self.limit
    }
}

/// 模型列表排序键（§12「按名称和类型过滤」「按生命周期状态过滤」的返回顺序口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModelSort {
    /// 更新时间降序（最近改动优先，`updated_at` 相同时按 `model_id` 升序）。
    UpdatedAtDesc,
    /// 创建时间升序（登记顺序，`created_at` 相同时按 `model_id` 升序）。
    CreatedAtAsc,
    /// 名称升序（人工浏览；大小写敏感以保证跨平台确定性）。
    NameAsc,
    /// 修订序号降序（最新演进优先，相同时按 `model_id` 升序）。
    RevisionNumberDesc,
}

impl ModelSort {
    /// 稳定标识串（进入查询审计与测试断言）。
    pub fn as_str(self) -> &'static str {
        match self {
            ModelSort::UpdatedAtDesc => "UPDATED_AT_DESC",
            ModelSort::CreatedAtAsc => "CREATED_AT_ASC",
            ModelSort::NameAsc => "NAME_ASC",
            ModelSort::RevisionNumberDesc => "REVISION_NUMBER_DESC",
        }
    }

    /// 词表，供测试断言未增删。
    pub const ALL: [ModelSort; 4] = [
        ModelSort::UpdatedAtDesc,
        ModelSort::CreatedAtAsc,
        ModelSort::NameAsc,
        ModelSort::RevisionNumberDesc,
    ];

    /// 适配器唯一允许的 `ORDER BY` 片段（白名单字面量，含次级键）。
    pub fn order_clause(self) -> &'static str {
        match self {
            ModelSort::UpdatedAtDesc => "updated_at DESC, model_id ASC",
            ModelSort::CreatedAtAsc => "created_at ASC, model_id ASC",
            ModelSort::NameAsc => "name ASC, model_id ASC",
            ModelSort::RevisionNumberDesc => "revision_number DESC, model_id ASC",
        }
    }
}

/// 修订历史排序键（§12「查询 Revision 历史」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HistorySort {
    /// 序号升序（时间线正序）。
    NumberAsc,
    /// 序号降序（最新在前）。
    NumberDesc,
}

impl HistorySort {
    /// 稳定标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            HistorySort::NumberAsc => "NUMBER_ASC",
            HistorySort::NumberDesc => "NUMBER_DESC",
        }
    }

    /// 词表。
    pub const ALL: [HistorySort; 2] = [HistorySort::NumberAsc, HistorySort::NumberDesc];

    /// 白名单 `ORDER BY` 片段。
    pub fn order_clause(self) -> &'static str {
        match self {
            HistorySort::NumberAsc => "revision_number ASC",
            HistorySort::NumberDesc => "revision_number DESC",
        }
    }
}

/// 模型过滤条件（§12 前三项查询能力）。
///
/// 各条件是 AND 关系；`None` 表示不参与过滤。刻意不提供自由表达式字段。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelFilter {
    /// 名称精确匹配（不做大写归一，避免跨平台 collation 差异）。
    pub name: Option<String>,
    /// 模型类型键精确匹配。
    pub model_type: Option<String>,
    /// 生命周期状态。
    pub status: Option<ModelStatus>,
    /// 绑定 Schema 身份。
    pub schema_id: Option<String>,
    /// 只保留不早于该时刻更新的模型。
    pub updated_since: Option<Timestamp>,
}

impl ModelFilter {
    /// 空条件（全量，仍受分页与排序约束）。
    pub fn empty() -> Self {
        Self::default()
    }

    /// 设置名称过滤。
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 设置类型过滤。
    pub fn with_model_type(mut self, key: impl Into<String>) -> Self {
        self.model_type = Some(key.into());
        self
    }

    /// 设置状态过滤。
    pub fn with_status(mut self, status: ModelStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// 设置 Schema 过滤。
    pub fn with_schema(mut self, schema_id: impl Into<String>) -> Self {
        self.schema_id = Some(schema_id.into());
        self
    }

    /// 设置更新时间下界。
    pub fn updated_since(mut self, timestamp: Timestamp) -> Self {
        self.updated_since = Some(timestamp);
        self
    }

    /// 是否未附加任何条件（适配器据此走更简单的语句形状）。
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.model_type.is_none()
            && self.status.is_none()
            && self.schema_id.is_none()
            && self.updated_since.is_none()
    }
}

/// 一页结果：显式携带是否还有更多，避免调用方靠「行数等于 limit」猜测。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageOf<T> {
    /// 本页数据。
    pub items: Vec<T>,
    /// 跳过的行数。
    pub offset: u64,
    /// 请求上限。
    pub limit: u32,
    /// 是否可能还有更多数据（适配器多取一行判定）。
    pub has_more: bool,
    /// 同一过滤条件下的真实总数（`None` = 适配器未计数）。
    ///
    /// 协议层需要展示「共 N 条 / M 页」时必须读此字段；为 `None` 时不得用
    /// `offset + items.len()` 冒充总数（那会把分页页码编造出来）。
    pub total: Option<u64>,
}

impl<T> PageOf<T> {
    /// 由适配器构造：传入按 `limit + 1` 取的原始行。
    pub fn from_window(rows: Vec<T>, page: Page) -> Self {
        let has_more = rows.len() as u32 > page.limit;
        let mut items = rows;
        if has_more {
            items.truncate(page.limit as usize);
        }
        Self {
            items,
            offset: page.offset,
            limit: page.limit,
            has_more,
            total: None,
        }
    }

    /// 带真实总数的窗口构造（总数由适配器在同一作用域条件上 `COUNT(*)` 得到）。
    pub fn with_total(mut self, total: u64) -> Self {
        self.total = Some(total);
        self
    }

    /// 空页。
    pub fn empty(page: Page) -> Self {
        Self {
            items: Vec::new(),
            offset: page.offset,
            limit: page.limit,
            has_more: false,
            total: None,
        }
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 是否无数据。
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn page_rejects_zero_and_oversized_limit() {
        assert!(
            Page::new(0, 0).is_err(),
            "limit = 0 等价于无限制查询，必须拒绝"
        );
        assert!(Page::new(0, Page::MAX_LIMIT + 1).is_err());
        assert!(Page::new(0, Page::MAX_LIMIT).is_ok());
    }

    #[test]
    fn page_new_rejects_zero_limit() {
        let err = Page::new(0, 0).expect_err("零上限必须被拒");
        assert_eq!(err.as_str(), "IntegrityViolation");
        assert!(err.to_string().contains("分页大小越界"), "{err}");
    }

    #[test]
    fn every_sort_carries_a_tiebreaker() {
        // 次级键缺失会让同值行顺序随数据库版本漂移。
        for sort in ModelSort::ALL {
            let clause = sort.order_clause();
            assert!(clause.contains("model_id"), "{} 缺少次级键", sort.as_str());
            assert!(
                clause.contains("ASC") || clause.contains("DESC"),
                "{clause}"
            );
        }
        for sort in HistorySort::ALL {
            assert!(HistorySort::order_clause(sort).contains("revision_number"));
        }
    }

    #[test]
    fn sort_vocabulary_is_stable() {
        let names: Vec<&str> = ModelSort::ALL
            .iter()
            .copied()
            .map(ModelSort::as_str)
            .collect();
        assert_eq!(
            names,
            vec![
                "UPDATED_AT_DESC",
                "CREATED_AT_ASC",
                "NAME_ASC",
                "REVISION_NUMBER_DESC"
            ]
        );
    }

    #[test]
    fn window_determines_has_more_without_leaking_the_probe_row() {
        let page = Page::new(0, 2).unwrap();
        let full = PageOf::from_window(vec![1, 2, 3], page);
        assert_eq!(full.items, vec![1, 2, 3][..2]);
        assert!(full.has_more);

        let exact = PageOf::from_window(vec![1, 2], page);
        assert_eq!(exact.items, vec![1, 2]);
        assert!(!exact.has_more, "恰好一页不得宣称还有更多");

        let empty = PageOf::<u8>::empty(page);
        assert!(empty.is_empty() && !empty.has_more);
    }

    #[test]
    fn empty_filter_reports_itself() {
        assert!(ModelFilter::empty().is_empty());
        assert!(
            !ModelFilter::empty()
                .with_status(ModelStatus::Draft)
                .is_empty()
        );
    }
}
