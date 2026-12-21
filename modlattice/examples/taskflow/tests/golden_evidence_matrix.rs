//! §十一 A6：GP-E01～GP-E18 十八份证据的逐项门禁。
//!
//! ## 这里验的是「每份证据内容真、引用连得上、对象读得回」
//!
//! B12 复核指出旧验收的失效形状是「证据文件齐全 + 判定读文件存在」，于是占位内容也能
//! 通过全套断言。本文件把出口判据拆成三层，逐层都要咬人：
//!
//! 1. **逐份内容**（[`evidence_audit::audit_dir`]）：必填字段非空、非占位，取值自洽
//!    （基线必须 `FROZEN`、执行记录必须 `SUCCEEDED` 且无错误、VERIFIED 必须标全维度…）；
//! 2. **上下游引用**：跨证据同一事实相等（原型 ID / 映射 ID / 模板数 / 计划号 /
//!    Journal 指向 / 执行 ID / 构建摘要 / 增量沿用的领域模型）；
//! 3. **可回读对象**：GP-E13 的产物逐个回读磁盘并按同一口径重算摘要；证据里出现的
//!    `*_model_id`／`*_revision_id` 逐个回仓储读出资产对象与修订内容。
//!
//! ## 默认运行只产 15 份，且这是正确行为
//!
//! 未开真实构建时 GP-E14～E16 必须缺席（A5 口径：不能用文件存在冒充 VERIFIED）。故本文件
//! 断言的是「missing 恰为这三份」而不是「18 份都在」。18/18 由 `MODLATTICE_TASKFLOW_REAL_BUILD=1`
//! 门控的真跑用例负责——它与 §A5 的前端真跑共用同一条受控链（含受控 `npm install`）。

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use serde_json::Value;
use taskflow::e2e::evidence::EvidenceCollector;
use taskflow::e2e::evidence_audit;
use taskflow::e2e::phase5_verification;

/// 真跑现场落盘目录（未设置时只打印不落盘，核心门禁不留产物）。
const EVIDENCE_DIR_ENV: &str = "MODLATTICE_A6_EVIDENCE_DIR";

/// 未开真实构建时按口径必须缺席的三份证据。
const BACKEND_GATED: [&str; 3] = ["GP-E14", "GP-E15", "GP-E16"];

fn evidence_out() -> Option<PathBuf> {
    std::env::var(EVIDENCE_DIR_ENV).ok().map(PathBuf::from)
}

fn persist(name: &str, value: &Value) {
    let Some(dir) = evidence_out() else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("{name}.json")),
        serde_json::to_string_pretty(value).unwrap(),
    )
    .unwrap();
}

fn print_report(label: &str, report: &evidence_audit::AuditReport) {
    println!("--- {label} ---");
    println!(
        "齐全且通过: {} | 已产出通过: {} | 缺席: {:?}",
        report.is_complete_ok(),
        report.is_present_ok(),
        report.missing
    );
    for item in &report.items {
        if !item.present {
            println!("  {} 缺席", item.evidence_id);
            continue;
        }
        let mark = if item.findings.is_empty() {
            "✓"
        } else {
            "✗"
        };
        println!("  {mark} {} {}", item.evidence_id, item.facts.join("，"));
        for finding in &item.findings {
            println!("      失败：{finding}");
        }
    }
}

/// 读回目录里的证据内容（只取存在的份，缺席由审计层计入 missing）。
fn read_evidence(evidence_dir: &Path) -> Vec<(String, Value)> {
    evidence_audit::EVIDENCE_BASELINE
        .iter()
        .filter_map(|id| {
            let text = std::fs::read_to_string(evidence_dir.join(format!("{id}.json"))).ok()?;
            let parsed: Value = serde_json::from_str(&text).ok()?;
            Some(((*id).to_string(), parsed["content"].clone()))
        })
        .collect()
}

#[test]
fn default_run_evidence_items_pass_content_and_reference_audit() {
    // 本用例断言的是「未开真构建」的口径（15/18 + 判失败）。开了 `MODLATTICE_TASKFLOW_REAL_BUILD`
    // 时同一次运行会产出 18 份，那部分结论由 `real_run_yields_all_eighteen_verifiable_evidence_items`
    // 负责——两条断言互斥，因此这里也让路，而不是把环境变量的影响掩盖掉。
    if phase5_verification::real_build_enabled() {
        println!(
            "已开启 {}，本轮走真跑口径，本用例不产出结论",
            phase5_verification::REAL_BUILD_ENV
        );
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = taskflow::e2e::GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    let evidence_dir = dir.path().join("evidence");

    let report = evidence_audit::audit_dir(&evidence_dir);
    print_report("默认运行十八份审计", &report);
    assert!(
        report.failures().is_empty(),
        "已产出的证据必须逐份通过内容与引用审计，实得 {:?}",
        report.failures()
    );
    assert_eq!(
        report.missing,
        BACKEND_GATED
            .iter()
            .map(|id| (*id).to_string())
            .collect::<Vec<_>>(),
        "未开真实构建时只许缺席后端验证三份，其余必须齐全"
    );
    assert!(!report.is_complete_ok(), "15/18 不得判「十八份齐全」");
    assert_eq!(result.evidence_count, 15);
    assert!(!result.success, "证据不齐时 golden 验收必须判失败");
    persist(
        "audit-default",
        &serde_json::json!({
            "execution_id": result.execution_id,
            "project_id": result.project_id,
            "report": report.to_json(),
        }),
    );
}

#[test]
fn every_asset_reference_in_evidence_is_readable_from_the_repository() {
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = taskflow::e2e::GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    let host = e2e.host().unwrap_or_else(|| {
        panic!(
            "宿主未装配，无从回读证据指向的对象：{}",
            e2e.bootstrap_error().unwrap_or_default()
        )
    });
    let models = host.runtime().models();

    let evidence = read_evidence(&dir.path().join("evidence"));
    let mut refs = Vec::new();
    for (id, content) in &evidence {
        let coords = evidence_audit::asset_coordinates(id, content);
        println!("{id} 携带 {} 个资产坐标", coords.len());
        refs.extend(coords);
    }
    assert!(
        refs.len() > 20,
        "证据链应携带大量资产坐标，实得 {}",
        refs.len()
    );

    let mut unresolved = Vec::new();
    let mut resolved = 0usize;
    for coord in &refs {
        let readable = if coord.kind == "model" {
            modlattice_model::ModelId::parse(&coord.id)
                .ok()
                .and_then(|id| models.get(id).ok().flatten())
                .is_some()
        } else {
            modlattice_model::RevisionId::parse(&coord.id)
                .ok()
                .and_then(|id| models.load_revision(id).ok().flatten())
                .is_some()
        };
        if readable {
            resolved += 1;
        } else {
            unresolved.push(format!("{} ({}:{})", coord.source, coord.kind, coord.id));
        }
    }
    println!("资产坐标回读 {resolved}/{}", refs.len());
    persist(
        "readback-default",
        &serde_json::json!({
            "execution_id": result.execution_id,
            "refs_total": refs.len(),
            "resolved": resolved,
            "unresolved": unresolved,
        }),
    );
    assert!(
        unresolved.is_empty(),
        "证据引用的对象必须真实可读，未解析：{unresolved:?}"
    );
}

/// 变异反证：改坏一份证据的字节摘要与一处跨证据引用，门禁必须分别咬住。
#[test]
fn audit_rejects_tampered_digest_and_broken_reference() {
    let dir = tempfile::tempdir().unwrap();
    let evidence_dir = dir.path().join("evidence");
    let mut collector = EvidenceCollector::new(&evidence_dir);
    let digest = "a".repeat(64);

    collector
        .collect(
            "GP-E11",
            "GP-TASKFLOW-1",
            &serde_json::json!({
                "plan_id": digest, "mapping_id": "m1", "prototype_id": "p1",
                "project_id": "GP-TASKFLOW-1", "strategy": "FULL_PROJECT",
                "rules_count": 1, "templates_count": 1,
            }),
        )
        .unwrap();
    // 计划号抄错一位：单看 GP-E12 一切字段齐全，只有引用比对能发现。
    collector
        .collect(
            "GP-E12",
            "GP-TASKFLOW-1",
            &serde_json::json!({
                "execution_id": "EXEC-1", "plan_id": "b".repeat(64), "status": "SUCCEEDED",
                "files_generated": 1, "journal_ref": ".modlattice/journal.jsonl",
                "output_dir": evidence_dir.parent().unwrap().join("gen").display().to_string(),
                "errors": [], "deterministic": true,
            }),
        )
        .unwrap();
    // 产物声明存在但磁盘上没有：可回读对象这一层必须判失败。
    collector
        .collect(
            "GP-E13",
            "GP-TASKFLOW-1",
            &serde_json::json!({
                "artifacts": {
                    "output_dir": evidence_dir.parent().unwrap().join("gen").display().to_string(),
                    "total_files": 1,
                    "files": [{"path": "README.md", "content_hash": digest, "size_bytes": 1}],
                },
                "journal": {
                    "ref": ".modlattice/journal.jsonl", "request_id": "gen-1",
                    "journal_digest": digest, "db_indexed": true,
                    "entries_total": 1, "readback_paths": 1,
                },
            }),
        )
        .unwrap();

    let report = evidence_audit::audit_dir(&evidence_dir);
    let findings = |id: &str| -> Vec<String> {
        report
            .items
            .iter()
            .find(|item| item.evidence_id == id)
            .map(|item| item.findings.clone())
            .unwrap_or_default()
    };
    assert!(
        findings("GP-E11")
            .iter()
            .any(|f| f.contains("计划号与 GP-E11 不符")),
        "引用断链必须落在 GP-E11 上，实得 {:?}",
        findings("GP-E11")
    );
    assert!(
        findings("GP-E12")
            .iter()
            .any(|f| f.contains("计划号与 GP-E11 不符")),
        "同一断链必须双侧记账，实得 {:?}",
        findings("GP-E12")
    );
    assert!(
        findings("GP-E13")
            .iter()
            .any(|f| f.contains("磁盘上不存在")),
        "无磁盘对象的清单必须判失败，实得 {:?}",
        findings("GP-E13")
    );
    assert!(!report.is_present_ok());
}

/// 真跑：18/18 齐全（含后端 cargo 与前端四步的全维度 VERIFIED）。
///
/// 需要网络与 node 工具链，故由 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 门控；未开启时本用例
/// 只打印一句不产出结论，绝不把「没跑」写成「跑过」。
#[test]
fn real_run_yields_all_eighteen_verifiable_evidence_items() {
    if !phase5_verification::real_build_enabled() {
        println!(
            "未开启 {name}，本用例不产出结论",
            name = phase5_verification::REAL_BUILD_ENV
        );
        return;
    }
    let _serial = REAL_RUN_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let mut e2e = taskflow::e2e::GoldenProjectE2E::new(dir.path());
    let result = e2e.run();
    let report = evidence_audit::audit_dir(&dir.path().join("evidence"));
    print_report("真实构建运行十八份审计", &report);
    persist(
        "audit-real",
        &serde_json::json!({
            "execution_id": result.execution_id,
            "project_id": result.project_id,
            "report": report.to_json(),
        }),
    );
    assert!(result.success, "全维度真跑未通过 golden 验收");
    assert!(report.missing.is_empty(), "缺席：{:?}", report.missing);
    assert_eq!(report.items.len(), 18);
    assert!(
        report.is_complete_ok(),
        "十八份未全部通过审计：{:?}",
        report.failures()
    );
}

/// 真跑用例与默认用例都会渲染到同一份生成工程（临时目录各一份），加锁只为避免
/// 并发跑时相互读到对方的中间态。
static REAL_RUN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
