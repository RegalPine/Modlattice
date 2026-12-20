//! 来源记录端口（MLT-ARCH-011 §8）。
//!
//! 记录资产的形成过程与来源资产。一个工程文件可以有多个来源
//! （多来源关系：不能假设每个文件只能由一个模型元素生成）。

use crate::error::RepositoryResult;
use crate::query::{Page, PageOf};
use crate::record::{ProvenanceCompleteness, ProvenanceRecord};

/// 来源记录端口（ARCH-011 §8 `provenance_records` 表）。
pub trait ProvenanceRepository: Send + Sync {
    /// 记录一条来源关系。`provenance_id` 重复 → `AlreadyExists`。
    fn record(&self, provenance: &ProvenanceRecord) -> RepositoryResult<()>;

    /// 按身份读取。
    fn get(&self, provenance_id: &str) -> RepositoryResult<Option<ProvenanceRecord>>;

    /// 列出某资产的全部来源记录（按 `created_at` 降序、同值按 `provenance_id`）。
    fn list_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>>;

    /// 查询某资产的来源链（所有 `source_asset_refs` 包含该资产的记录，递归向上）。
    ///
    /// 返回按 `created_at` 升序排列的来源记录列表，调用方可据此重建完整来源图。
    fn chain_for_asset(
        &self,
        asset_ref: &str,
        page: Page,
    ) -> RepositoryResult<PageOf<ProvenanceRecord>>;

    /// 判定某资产的来源完整性（ARCH-011 §8.3）。
    ///
    /// - `Untraced`：无任何来源记录。
    /// - `PartiallyTraced`：有来源但预期来源未全部覆盖。
    /// - `FullyTraced`：所有预期来源均已记录。
    fn check_completeness(&self, asset_ref: &str) -> RepositoryResult<ProvenanceCompleteness>;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::record::ProvenanceType;
    use modlattice_kernel::Timestamp;

    struct Probe;

    impl ProvenanceRepository for Probe {
        fn record(&self, _provenance: &ProvenanceRecord) -> RepositoryResult<()> {
            Ok(())
        }

        fn get(&self, _provenance_id: &str) -> RepositoryResult<Option<ProvenanceRecord>> {
            Ok(None)
        }

        fn list_for_asset(
            &self,
            _asset_ref: &str,
            page: Page,
        ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
            Ok(PageOf::empty(page))
        }

        fn chain_for_asset(
            &self,
            _asset_ref: &str,
            page: Page,
        ) -> RepositoryResult<PageOf<ProvenanceRecord>> {
            Ok(PageOf::empty(page))
        }

        fn check_completeness(&self, _asset_ref: &str) -> RepositoryResult<ProvenanceCompleteness> {
            Ok(ProvenanceCompleteness::Untraced)
        }
    }

    fn sample_provenance() -> ProvenanceRecord {
        ProvenanceRecord {
            provenance_id: "prov-001".to_string(),
            target_asset_ref: "artifact-001".to_string(),
            source_asset_refs: vec!["model-001".to_string(), "model-002".to_string()],
            transformation_ref: Some("transform-001".to_string()),
            execution_id: None,
            provenance_type: ProvenanceType::Generated,
            created_at: Timestamp::now_utc(),
        }
    }

    #[test]
    fn ports_are_object_safe() {
        let provenance: &dyn ProvenanceRepository = &Probe;
        let page = Page::first();
        assert!(provenance.get("prov-1").unwrap().is_none());
        assert!(
            provenance
                .list_for_asset("asset-1", page)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            provenance.check_completeness("asset-1").unwrap(),
            ProvenanceCompleteness::Untraced
        );
    }

    #[test]
    fn provenance_record_supports_multiple_sources() {
        let record = sample_provenance();
        assert_eq!(record.source_asset_refs.len(), 2);
        assert_eq!(record.provenance_type, ProvenanceType::Generated);
    }

    #[test]
    fn provenance_type_round_trips() {
        for pt in ProvenanceType::ALL {
            assert_eq!(ProvenanceType::from_storage(pt.as_str()).unwrap(), pt);
        }
        assert_eq!(ProvenanceType::ALL.len(), 5);
    }

    #[test]
    fn provenance_completeness_round_trips() {
        for pc in ProvenanceCompleteness::ALL {
            assert_eq!(
                ProvenanceCompleteness::from_storage(pc.as_str()).unwrap(),
                pc
            );
        }
        assert_eq!(ProvenanceCompleteness::ALL.len(), 3);
    }

    #[test]
    fn execution_type_round_trips() {
        use crate::record::ExecutionType;
        for et in ExecutionType::ALL {
            assert_eq!(ExecutionType::from_storage(et.as_str()).unwrap(), et);
        }
        assert_eq!(ExecutionType::ALL.len(), 10);
    }
}
