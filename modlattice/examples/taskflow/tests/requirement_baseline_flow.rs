//! B04 验收（Golden Project 侧）：场景能力调用产生的真实资产必须跨重启可读回。
//!
//! 对应计划「完整 P0 收口」B04 出口判据：
//!
//! > 从场景能力调用后重开数据库能读到 Requirement Model、COMMITTED Revision、
//! > 来源／决策及真实 Baseline 成员；空成员、错误摘要、非 COMMITTED 成员、
//! > 跨模型伪造、未确认需求均拒绝且整体回滚。
//!
//! 负例（空成员／错摘要／非 COMMITTED／跨模型伪造／未确认／凭空决策）由
//! `crates/modlattice-runtime/tests/taskflow_scene_e2e.rs` 逐条覆盖；本文件覆盖
//! 同一判据在 **Golden Project 示例工程** 里的正例闭合：Phase 1/2 经真实 Executor
//! 写出的资产，必须能在宿主连接关闭、数据库重开后被仓储原样读回，并且需求基线与
//! Model Baseline 的成员身份确实指向那些修订。
//!
//! 断言一律不吃阶段结果里的自报字段：坐标只用来定位，事实全部从重开后的仓储读。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use modlattice_kernel::{ModelId, RevisionId};
use modlattice_repository::RevisionState;
use modlattice_runtime::assembly::RepositorySet;
use serde_json::Value;
use taskflow::e2e::GoldenProjectE2E;
use taskflow::e2e::run_context::{AssetRef, RunContext};

/// 基线成员的条目类别（REQUIREMENT / DECISION）。
fn entry_kind(entry: &Value) -> &str {
    entry["entryKind"].as_str().unwrap_or_default()
}

/// 载荷是否声称「已确认」：未带该键的（来源／解析／发现）按未确认处理。
fn claimed_confirmed(payload: &Value) -> bool {
    payload
        .get("confirmed")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// 重开数据库后的只读视图：所有断言都从这里取事实，而不是从阶段结果取。
struct Reopened {
    repositories: RepositorySet,
}

impl Reopened {
    fn open(run: &RunContext) -> Self {
        Self {
            repositories: RepositorySet::open_local(&run.data_dir).expect("重开数据库必须成功"),
        }
    }

    /// 读回一条资产的（修订号, 载荷）。
    fn asset(&self, asset: &AssetRef, label: &str) -> (RevisionId, Value) {
        let model_id = ModelId::parse(&asset.model_id).unwrap();
        let read = self
            .repositories
            .requirement_store()
            .read_asset(model_id)
            .unwrap_or_else(|error| panic!("{label} 回读不得失败：{error}"));
        read.unwrap_or_else(|| panic!("{label} 资产重开后必须可读（模型 {model_id:?}）"))
    }

    /// 某条修订是否真的处于 COMMITTED 终态。
    fn committed(&self, asset: &AssetRef, label: &str) -> RevisionId {
        let revision_id = RevisionId::parse(&asset.revision_id).unwrap();
        assert_eq!(
            self.repositories
                .assets()
                .revision_state(revision_id)
                .unwrap(),
            Some(RevisionState::Committed),
            "{label} 的修订 {revision_id:?} 必须真的 COMMITTED，而不是仅在回执里声称"
        );
        revision_id
    }
}

/// 主验收：Phase 1/2 产出的需求资产、四类独立内容类型与两组基线成员跨重启可读回。
#[test]
fn requirement_assets_and_baselines_survive_database_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = GoldenProjectE2E::try_new(dir.path())
        .unwrap_or_else(|error| panic!("E2E 宿主装配失败即 B04 未收口：{error}"));
    e2e.run_phase1()
        .expect("Phase 1 必须经真实能力产出需求资产与需求基线");
    e2e.run_phase2()
        .expect("Phase 2 必须经真实能力产出三层模型修订与 Model Baseline");
    let run = e2e.run_context().clone();
    // 阶段之间确实传递了资产坐标（B04 第 6 条），而不是各自造一份 JSON。
    assert!(
        run.asset_count() >= 1 + 1 + 1 + run.requirements.len() + 1 + run.model_revisions.len(),
        "运行上下文登记的资产条数不足：{:?}",
        run.evidence()
    );

    // 关闭宿主连接 → 重开数据库 → 逐类回读。
    drop(e2e);
    let reopened = Reopened::open(&run);

    // ── 1) Requirement Model：COMMITTED 修订 + 已确认状态 + 来源引用齐全 ──
    assert!(
        !run.requirements.is_empty(),
        "需求资产清单为空说明 Phase 1 没有真的建模型"
    );
    for (requirement_id, asset) in &run.requirements {
        reopened.committed(asset, "Requirement Model");
        let (read_revision, payload) = reopened.asset(asset, "Requirement Model");
        assert_eq!(
            read_revision.to_text(),
            asset.revision_id,
            "回读到的修订必须是能力回执那条（确认写回后的最新修订）"
        );
        assert_eq!(
            payload["identity"]["requirementId"].as_str(),
            Some(requirement_id.as_str()),
            "载荷里的需求身份必须与登记的一致"
        );
        assert_eq!(
            payload["identity"]["status"].as_str(),
            Some("CONFIRMED"),
            "进入基线的需求必须已是 CONFIRMED，未确认不得冻结"
        );
        let sources = payload["traceability"]["sourceReferences"]
            .as_array()
            .unwrap_or_else(|| panic!("需求 {requirement_id} 缺少来源引用"));
        assert!(
            !sources.is_empty(),
            "需求 {requirement_id} 的来源引用不得为空（GP-E01 断链）"
        );
    }

    // ── 2) 来源／解析／发现：各自独立内容类型，且不得伪称已确认 ──
    let source = run.require_source().expect("Phase 1 必须产出来源资产");
    reopened.committed(source, "requirement.source");
    let source_payload = reopened.asset(source, "requirement.source").1;
    assert_eq!(source_payload["kind"], Value::from("requirement.source"));
    assert!(
        !claimed_confirmed(&source_payload),
        "来源是未确认事实，不得被写成已确认"
    );
    assert!(
        source_payload["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty()),
        "来源条目必须随来源一起入库，否则解析结果无据可查"
    );

    let extraction = run.require_extraction().expect("Phase 1 必须产出解析资产");
    let extraction_payload = reopened.asset(extraction, "requirement.extraction").1;
    assert_eq!(
        extraction_payload["kind"],
        Value::from("requirement.extraction")
    );
    assert!(
        !claimed_confirmed(&extraction_payload),
        "解析草稿未经确认不得标记为已确认"
    );

    let finding = run.require_finding().expect("Phase 1 必须产出发现资产");
    let finding_payload = reopened.asset(finding, "requirement.finding").1;
    assert_eq!(finding_payload["kind"], Value::from("requirement.finding"));

    // ── 3) 需求基线：确认主体 + 成员逐条指向真实可回读修订 ──
    let baseline = run.require_baseline().expect("Phase 1 必须冻结需求基线");
    let baseline_model = ModelId::parse(&baseline.model_id).unwrap();
    let (baseline_revision, frozen) = reopened
        .repositories
        .requirement_baselines()
        .read(baseline_model)
        .unwrap()
        .unwrap_or_else(|| panic!("需求基线重开后必须可读"));
    assert_eq!(
        baseline_revision.to_text(),
        baseline.revision_id,
        "基线修订必须是冻结回执那条"
    );
    assert_eq!(frozen["kind"], Value::from("requirement.baseline"));
    assert_eq!(
        frozen["confirmingPrincipal"],
        Value::from(run.principal.to_text()),
        "确认主体必须留痕在基线里（B04 第 3 条）"
    );
    let entries = frozen["entries"].as_array().expect("基线必须带冻结清单");
    assert_eq!(
        entries.len(),
        frozen["entryCount"].as_u64().unwrap() as usize,
        "冻结清单条数必须与 entryCount 一致"
    );
    let requirement_entries: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry_kind(entry) == "REQUIREMENT")
        .collect();
    assert_eq!(
        requirement_entries.len(),
        run.requirements.len(),
        "每条已确认需求都必须以 REQUIREMENT 成员进入基线"
    );
    for entry in &requirement_entries {
        let member = AssetRef {
            model_id: entry["modelId"].as_str().unwrap().to_string(),
            revision_id: entry["revisionId"].as_str().unwrap().to_string(),
            content_digest: entry["contentDigest"].as_str().unwrap().to_string(),
        };
        // 成员声明的修订必须确实 COMMITTED，且载荷里的需求身份与成员声明一致。
        reopened.committed(&member, "基线成员修订");
        let (_, payload) = reopened.asset(&member, "基线成员需求");
        assert_eq!(
            payload["identity"]["requirementId"], entry["requirementId"],
            "基线成员不得跨需求伪造身份"
        );
        assert_eq!(
            payload["identity"]["status"],
            Value::from("CONFIRMED"),
            "基线成员引用的修订必须已是确认态"
        );
    }
    assert!(
        entries.iter().any(|entry| entry_kind(entry) == "DECISION"),
        "Golden Project 的需求文档含不可验收口径（BASE-04 §3.1「清晰的界面」「常见浏览器」），\
         因此基线必须带有决策成员：歧义未留决策即 GP-E03/E04 不闭合"
    );
    // 决策成员是「已确认」的唯一合法载体：重开后必须仍能读到它的确认留痕。
    for entry in entries
        .iter()
        .filter(|entry| entry_kind(entry) == "DECISION")
    {
        let decision = AssetRef {
            model_id: entry["modelId"].as_str().unwrap().to_string(),
            revision_id: entry["revisionId"].as_str().unwrap().to_string(),
            content_digest: entry["contentDigest"].as_str().unwrap().to_string(),
        };
        reopened.committed(&decision, "决策资产修订");
        let decision_payload = reopened.asset(&decision, "requirement.decision").1;
        assert_eq!(
            decision_payload["kind"],
            Value::from("requirement.decision")
        );
        assert!(
            claimed_confirmed(&decision_payload),
            "已落地的确认决策必须留痕为已确认"
        );
    }

    // ── 4) 三层模型修订 + Model Baseline 成员 ──
    assert_eq!(
        run.model_revisions.len(),
        3,
        "领域／软件／实现三层必须各有一条真实修订"
    );
    for (model_type, asset) in &run.model_revisions {
        reopened.committed(asset, model_type);
        reopened.asset(asset, model_type);
    }
    let model_baseline = run
        .model_baseline
        .as_ref()
        .expect("Phase 2 必须冻结 Model Baseline");
    assert_eq!(
        model_baseline.member_count,
        run.model_revisions.len(),
        "Model Baseline 成员数必须等于三层修订数"
    );
    assert_eq!(
        model_baseline.baseline_id.len(),
        36,
        "BaselineId 是 UUID 文本"
    );
    for (model_type, asset) in &run.model_revisions {
        let holders = reopened
            .repositories
            .baselines()
            .baselines_containing(ModelId::parse(&asset.model_id).unwrap())
            .unwrap_or_else(|error| panic!("{model_type} 的基线反查不得失败：{error}"));
        assert!(
            holders
                .iter()
                .any(|id| id.to_text() == model_baseline.baseline_id),
            "{model_type} 的修订必须真的被登记进 Model Baseline {model_baseline:?}"
        );
    }
}

/// 反向核对：未跑阶段时上下文不得凭空声称有资产（坐标缺失必须立刻可辨）。
#[test]
fn run_context_starts_empty_and_rejects_self_fabricated_coordinates() {
    let dir = tempfile::tempdir().unwrap();
    let e2e = GoldenProjectE2E::try_new(dir.path()).expect("装配必须成功");
    let run = e2e.run_context();
    assert_eq!(run.asset_count(), 0, "新运行不得携带任何资产坐标");
    for check in [
        run.require_source(),
        run.require_extraction(),
        run.require_finding(),
        run.require_baseline(),
    ] {
        let error = check.expect_err("未执行阶段时资产槽位必须为空");
        assert!(
            error.contains("禁止在本阶段自造资产"),
            "空槽位的失败原因必须点明「不得自造资产」，实际：{error}"
        );
    }
    assert!(
        run.require_model("taskflow.domain.model")
            .expect_err("模型修订尚未产出")
            .contains("禁止自造身份")
    );
}
