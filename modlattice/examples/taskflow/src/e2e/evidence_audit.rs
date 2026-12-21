//! 十八份证据的逐项审计（BASE-04 §13；计划 §十一 A6）。
//!
//! ## 为什么需要独立一层
//!
//! §13 只规定「有哪些证据」，`EvidenceCollector` 只保证「每条都落了一个 JSON 文件」。
//! 两者相加仍然挡不住 B12 复核点出的那类失效：**证据齐全但内容是占位值**。因此本模块把
//! 出口判据拆成三类可机检的事实：
//!
//! 1. **逐份内容**：每类证据必须携带该证据语义上的必填字段，且字段值不能是空串／空数组／
//!    空对象／`null`（占位形状一律判失败，而不是"字段在就算过"）；
//! 2. **上下游引用**：跨证据的同一事实必须相等（计划号、原型号、模板数、执行 ID、摘要…），
//!    断链即失败——这是「证据之间互相矛盾」唯一的自动发现手段；
//! 3. **可回读对象**：证据指向的磁盘对象必须真实存在且字节摘要相符（GP-E13 的 26 个生成
//!    文件、GP-E12 声明的产物目录）。仓储内对象的回读放在集成测试层，因为审计函数只依赖
//!    证据本身，不假设数据库还开着。
//!
//! ## 缺失与失败是两件事
//!
//! 未产出的证据进 [`AuditReport::missing`] 而不是 findings：默认运行不开真实构建时
//! GP-E14~E16 本就该缺席（诚实拒绝冒充 VERIFIED）。调用方据此分别断言——「该有的没有」
//! 是缺陷，「环境不具备所以没有」是事实。

use std::path::Path;

use modlattice_kernel::ContentDigest;
use serde_json::Value;

use super::evidence::EvidenceRecord;

/// BASE-04 §13 的证据基线：18 类，不扩容也不许改名。
pub const EVIDENCE_BASELINE: [&str; 18] = [
    "GP-E01", "GP-E02", "GP-E03", "GP-E04", "GP-E05", "GP-E06", "GP-E07", "GP-E08", "GP-E09",
    "GP-E10", "GP-E11", "GP-E12", "GP-E13", "GP-E14", "GP-E15", "GP-E16", "GP-E17", "GP-E18",
];

/// 每类证据的必填字段（缺失、空值或占位即判失败）。
const REQUIRED_FIELDS: &[(&str, &[&str])] = &[
    (
        "GP-E01",
        &[
            "source",
            "source_kind",
            "source_model_id",
            "source_revision_id",
            "source_content_digest",
            "items",
            "raw_count",
        ],
    ),
    (
        "GP-E02",
        &[
            "drafts",
            "draft_count",
            "rejected_count",
            "extraction_model_id",
            "extraction_revision_id",
            "requirement_models",
        ],
    ),
    (
        "GP-E03",
        &[
            "findings",
            "total_findings",
            "decision_count",
            "dimensions_checked",
            "finding_model_id",
            "finding_revision_id",
        ],
    ),
    (
        "GP-E04",
        &[
            "baseline_model_id",
            "baseline_revision_id",
            "content_digest",
            "member_count",
            "status",
            "confirming_principal",
            "project_id",
            "timestamp",
        ],
    ),
    (
        "GP-E05",
        &[
            "model_id",
            "revision_id",
            "content_digest",
            "model_type",
            "skeleton_elements",
        ],
    ),
    (
        "GP-E06",
        &[
            "model_id",
            "revision_id",
            "content_digest",
            "model_type",
            "skeleton_elements",
        ],
    ),
    (
        "GP-E07",
        &[
            "model_id",
            "revision_id",
            "content_digest",
            "model_type",
            "skeleton_elements",
        ],
    ),
    (
        "GP-E08",
        &[
            "model_id",
            "issues",
            "counts",
            "approved",
            "semantic_passed",
        ],
    ),
    (
        "GP-E09",
        &[
            "prototype_id",
            "version",
            "package_hash",
            "template_assets_count",
            "loader_stages",
            "validated_by",
            "lifecycle_status",
            "loaded_by",
            "model_layers",
            // §十一 A7：装载必须能从 Prototype Registry 取包并按登记摘要比对。
            "registry",
        ],
    ),
    (
        "GP-E10",
        &[
            "mapping_id",
            "prototype_id",
            "project_id",
            "overall",
            "dimensions",
            "mapping_rules_count",
            "template_ref_count",
            "required_model_layers",
        ],
    ),
    (
        "GP-E11",
        &[
            "plan_id",
            "mapping_id",
            "prototype_id",
            "project_id",
            "strategy",
            "rules_count",
            "templates_count",
        ],
    ),
    (
        "GP-E12",
        &[
            "execution_id",
            "plan_id",
            "status",
            "files_generated",
            "journal_ref",
            "output_dir",
            "errors",
            "deterministic",
        ],
    ),
    ("GP-E13", &["artifacts", "journal"]),
    (
        "GP-E14",
        &[
            "toolchain_probe",
            "build",
            "test",
            "execution_id",
            "frontend",
        ],
    ),
    (
        "GP-E15",
        &[
            "status",
            "verified_scope",
            "basis",
            "build_exit_code",
            "test_exit_code",
            "build_digest",
            "elapsed_ms",
            "frontend",
        ],
    ),
    (
        "GP-E16",
        &[
            "kind",
            "execution_id",
            "frozen_only_after_verified",
            "verified_scope",
            "build_test_results_digest",
            "frontend_stdout_digests",
        ],
    ),
    (
        "GP-E17",
        &[
            "project_id",
            "trace_edges",
            "edges_registered",
            "coverage",
            "requirement_chains",
            "integrity_issues",
            "trace_chain",
        ],
    ),
    (
        "GP-E18",
        &[
            "all_steps_completed",
            "project_id",
            "new_requirement",
            "domain_model",
            "project_baseline",
            "change_diff",
            "preserved",
            "regression",
            "conflicts_reported",
            "generation_plan",
        ],
    ),
];

/// 允许（且通常应当）为空的字段：这些键的-empty 就是好消息，不能当占位值判。
///
/// 它们仍会在 [`audit_item`] 里被正向校验（如 `errors` 非空就是执行失败、
/// `integrity_issues` 非空就是追踪断裂），所以这不是放宽，而是把「存在性」与「取值」分开。
const EMPTY_ALLOWED_FIELDS: &[(&str, &[&str])] = &[
    ("GP-E08", &["issues"]),
    ("GP-E12", &["errors"]),
    ("GP-E17", &["integrity_issues"]),
];

/// 单份证据的审计结论。
#[derive(Debug, Clone)]
pub struct EvidenceAudit {
    /// 证据编号（GP-E01~GP-E18）。
    pub evidence_id: String,
    /// 本次运行是否产出了该证据。
    pub present: bool,
    /// 失败项（空表示逐份内容与取值均通过）。
    pub findings: Vec<String>,
    /// 可核对事实摘要（供报告与取证直读，不参与判定）。
    pub facts: Vec<String>,
}

impl EvidenceAudit {
    /// 该证据是否可直接采信。
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.present && self.findings.is_empty()
    }
}

/// 十八份证据的整体审计结论。
#[derive(Debug, Clone)]
pub struct AuditReport {
    /// 逐份结论（按 §13 顺序，含未产出项）。
    pub items: Vec<EvidenceAudit>,
    /// 未产出的证据编号。
    pub missing: Vec<String>,
}

impl AuditReport {
    /// 十八份齐全且逐份通过。
    #[must_use]
    pub fn is_complete_ok(&self) -> bool {
        self.missing.is_empty() && self.items.iter().all(EvidenceAudit::is_ok)
    }

    /// 已产出部分是否全部通过（允许 `missing` 非空）。
    #[must_use]
    pub fn is_present_ok(&self) -> bool {
        self.items
            .iter()
            .all(|item| !item.present || item.findings.is_empty())
    }

    /// 全部失败项（带证据编号前缀）。
    #[must_use]
    pub fn failures(&self) -> Vec<String> {
        self.items
            .iter()
            .flat_map(|item| {
                item.findings
                    .iter()
                    .map(move |finding| format!("{}：{finding}", item.evidence_id))
            })
            .collect()
    }

    /// 审计结论的机读形状（落取证目录用）。
    #[must_use]
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "complete_ok": self.is_complete_ok(),
            "present_ok": self.is_present_ok(),
            "collected": self.items.iter().filter(|i| i.present).count(),
            "missing": self.missing,
            "items": self.items.iter().map(|item| serde_json::json!({
                "evidence_id": item.evidence_id,
                "present": item.present,
                "ok": item.is_ok(),
                "findings": item.findings,
                "facts": item.facts,
            })).collect::<Vec<_>>(),
        })
    }
}

/// 读目录内 18 份证据并逐份审计（不访问仓储）。
///
/// 目录读取失败按「全部缺席」处理：调用方拿到的是 `missing` 满格而不是 panic，
/// 便于把「目录没建」与「内容有缺陷」在证据上区分开。
#[must_use]
pub fn audit_dir(evidence_dir: &Path) -> AuditReport {
    let records = EVIDENCE_BASELINE
        .iter()
        .filter_map(|id| read_record(&evidence_dir.join(format!("{id}.json"))))
        .collect::<Vec<_>>();
    audit_records(&records)
}

/// 从既有记录逐份审计：供集成测试、验收 bin 与变异反证共用同一判定口径。
#[must_use]
pub fn audit_records(records: &[EvidenceRecord]) -> AuditReport {
    let by_id = records
        .iter()
        .map(|record| (record.evidence_id.as_str(), record))
        .collect::<std::collections::BTreeMap<_, _>>();

    let mut items = Vec::with_capacity(EVIDENCE_BASELINE.len());
    for id in EVIDENCE_BASELINE {
        let Some(record) = by_id.get(id) else {
            items.push(EvidenceAudit {
                evidence_id: (*id).to_string(),
                present: false,
                findings: Vec::new(),
                facts: Vec::new(),
            });
            continue;
        };
        let mut findings: Vec<String> = Vec::new();
        let mut facts: Vec<String> = Vec::new();
        audit_envelope(record, id, &mut findings, &mut facts);
        if let Some(required) = REQUIRED_FIELDS.iter().find(|(key, _)| *key == id) {
            let empty_ok = EMPTY_ALLOWED_FIELDS
                .iter()
                .find(|(key, _)| *key == id)
                .map(|(_, keys)| *keys)
                .unwrap_or_default();
            for field in required.1 {
                match record.content.get(*field) {
                    None => findings.push(format!("缺必填字段 {field}")),
                    Some(value) if value.is_null() => {
                        findings.push(format!("字段 {field} 为 null：无该事实"));
                    }
                    Some(value) if is_placeholder(value) && !empty_ok.contains(field) => {
                        findings.push(format!("字段 {field} 是占位值：{value}"));
                    }
                    Some(_) => {}
                }
            }
        }
        audit_item(record, id, &mut findings, &mut facts);
        items.push(EvidenceAudit {
            evidence_id: (*id).to_string(),
            present: true,
            findings,
            facts,
        });
    }

    audit_cross_references(records, &mut items);
    let missing = items
        .iter()
        .filter(|item| !item.present)
        .map(|item| item.evidence_id.clone())
        .collect();
    AuditReport { items, missing }
}

/// 信封字段：BASE-04 §13 末段要求每条证据自带项目标识、版本、执行时间与关联执行记录。
fn audit_envelope(
    record: &EvidenceRecord,
    id: &str,
    findings: &mut Vec<String>,
    facts: &mut Vec<String>,
) {
    if record.project_id.is_empty() {
        findings.push("信封缺 project_id".to_string());
    }
    if record.version.is_empty() {
        findings.push("信封缺 version".to_string());
    }
    if record.commit_id.is_empty() {
        findings.push("信封缺 commit_id（关联执行记录）".to_string());
    }
    if !is_iso_timestamp(&record.timestamp) {
        findings.push(format!("时间戳不可解析：{}", record.timestamp));
    }
    // 项目标识必须自洽：内容里带了 project_id 就必须与信封一致。
    if let Some(inner) = record.content.get("project_id")
        && let Some(text) = inner.as_str()
        && text != record.project_id
    {
        findings.push(format!("内容 project_id 与信封不一致：{text}"));
    }
    facts.push(format!(
        "envelope project_id={} version={}",
        record.project_id, record.version
    ));
    let _ = id;
}

/// 逐份取值核验：把「字段在」推进到「值说得通」。
fn audit_item(
    record: &EvidenceRecord,
    id: &str,
    findings: &mut Vec<String>,
    facts: &mut Vec<String>,
) {
    let content = &record.content;
    match id {
        "GP-E01" => {
            expect_digest(content, "source_content_digest", findings);
            expect_len(
                content,
                "items",
                content.get("raw_count"),
                findings,
                "raw_count",
            );
        }
        "GP-E02" => {
            expect_len(
                content,
                "drafts",
                content.get("draft_count"),
                findings,
                "draft_count",
            );
            let models = content.get("requirement_models").and_then(Value::as_array);
            if let Some(models) = models {
                facts.push(format!("requirement_models={}", models.len()));
                for (index, model) in models.iter().enumerate() {
                    let digest = model
                        .get("asset")
                        .and_then(|asset| asset.get("content_digest"))
                        .and_then(Value::as_str);
                    if !digest.is_some_and(is_hex64) {
                        findings.push(format!("第 {index} 条需求资产缺 content_digest"));
                    }
                }
            }
        }
        "GP-E03" => {
            expect_len(
                content,
                "findings",
                content.get("total_findings"),
                findings,
                "total_findings",
            );
        }
        "GP-E04" => {
            if content.get("status").and_then(Value::as_str) != Some("FROZEN") {
                findings.push("需求基线未处于 FROZEN 状态".to_string());
            }
            expect_digest(content, "content_digest", findings);
            facts.push(format!(
                "member_count={}",
                content
                    .get("member_count")
                    .and_then(Value::as_u64)
                    .unwrap_or_default()
            ));
        }
        "GP-E05" | "GP-E06" | "GP-E07" => {
            expect_digest(content, "content_digest", findings);
            let model = content
                .get("model_id")
                .and_then(Value::as_str)
                .unwrap_or("");
            let revision = content
                .get("revision_id")
                .and_then(Value::as_str)
                .unwrap_or("");
            if !is_uuid(model) {
                findings.push(format!("model_id 非 UUID：{model}"));
            }
            if !is_uuid(revision) {
                findings.push(format!("revision_id 非 UUID：{revision}"));
            }
            facts.push(format!("model_type={}", text(content, "model_type")));
        }
        "GP-E08" => {
            if content.get("semantic_passed") != Some(&Value::Bool(true)) {
                findings.push("语义校验未通过却出具验证报告".to_string());
            }
            if content.get("approved") != Some(&Value::Bool(true)) {
                findings.push("质量门禁未批准".to_string());
            }
            if let Some(issues) = content.get("issues").and_then(Value::as_array) {
                facts.push(format!("issues={}", issues.len()));
            }
        }
        "GP-E09" => {
            expect_digest(content, "package_hash", findings);
            let stages = content
                .get("loader_stages")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            // MLT-ARCH-008 §8.2 的装载链是九阶段，缺阶段说明装载未走全。
            if stages < 9 {
                findings.push(format!("九阶段装载链只记录到 {stages} 段"));
            }
            facts.push(format!("loader_stages={stages}"));
            audit_registry_package(content, findings, facts);
        }
        "GP-E10" => {
            // 平台口径（phase3_prototype::compatibility_label）：COMPATIBLE 与带警告兼容才可进入生成；
            // §7.5 明确 UNKNOWN ≠ COMPATIBLE，不得美化。
            let overall = text(content, "overall");
            if !matches!(overall.as_str(), "COMPATIBLE" | "COMPATIBLE_WITH_WARNINGS") {
                findings.push(format!("兼容性结论为 {overall}，不得进入生成"));
            }
        }
        "GP-E11" => {
            expect_digest(content, "plan_id", findings);
            if text(content, "strategy").is_empty() {
                findings.push("生成策略缺失".to_string());
            }
        }
        "GP-E12" => {
            if content.get("status").and_then(Value::as_str) != Some("SUCCEEDED") {
                findings.push(format!("执行状态为 {}", text(content, "status")));
            }
            if content
                .get("errors")
                .and_then(Value::as_array)
                .is_some_and(|errors| !errors.is_empty())
            {
                findings.push("执行记录带错误却判为成功".to_string());
            }
            expect_digest(content, "plan_id", findings);
        }
        "GP-E13" => audit_generated_project(content, findings, facts),
        "GP-E14" => {
            for step in ["toolchain_probe", "build", "test"] {
                let entry = content.get(step).filter(|value| !value.is_null());
                match entry {
                    Some(value) if value.get("exit_code") == Some(&Value::from(0)) => {
                        facts.push(format!("{step} exit_code=0"));
                    }
                    Some(value) => findings.push(format!(
                        "{step} 未取得退出码 0：{}",
                        value
                            .get("exit_code")
                            .map(Value::to_string)
                            .unwrap_or_default()
                    )),
                    None => findings.push(format!("{step} 缺席：无该步骤的真实执行事实")),
                }
            }
            let frontend = content.get("frontend").and_then(Value::as_object);
            match frontend {
                Some(steps) if steps.contains_key("all_succeeded") => {
                    facts.push("frontend 事实随证据一并落盘".to_string());
                }
                Some(_) => findings.push("GP-E14.frontend 未携带 all_succeeded 结论".to_string()),
                None => findings.push("GP-E14 缺前端维度：只有后端 cargo 结果".to_string()),
            }
        }
        "GP-E15" => {
            if content.get("status").and_then(Value::as_str) != Some("VERIFIED") {
                findings.push(format!("验证状态为 {}", text(content, "status")));
            }
            if content.get("verified_scope").and_then(Value::as_str)
                != Some("backend-cargo-and-frontend")
            {
                findings.push("VERIFIED 未覆盖前后端全维度".to_string());
            }
            expect_digest(content, "build_digest", findings);
        }
        "GP-E16" => {
            if content.get("frozen_only_after_verified") != Some(&Value::Bool(true)) {
                findings.push("基线未声明「仅在 VERIFIED 后冻结」".to_string());
            }
            let digests = content
                .get("frontend_stdout_digests")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            if digests < 4 {
                findings.push(format!("前端四步 stdout 摘要只留了 {digests} 条"));
            }
            facts.push(format!("frontend_stdout_digests={digests}"));
            if let Some(map) = content
                .get("build_test_results_digest")
                .and_then(Value::as_object)
            {
                for key in ["build_stdout", "build_stderr", "test_stdout"] {
                    if !map.get(key).and_then(Value::as_str).is_some_and(is_hex64) {
                        findings.push(format!("build_test_results_digest.{key} 非 64 位摘要"));
                    }
                }
            }
        }
        "GP-E17" => {
            let edges = content
                .get("trace_edges")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let registered = content
                .get("edges_registered")
                .and_then(Value::as_u64)
                .unwrap_or_default() as usize;
            if edges != registered {
                findings.push(format!("追踪边 {} 条与登记 {registered} 条不符", edges));
            }
            if let Some(coverage) = content.get("coverage").and_then(Value::as_object) {
                let total = coverage
                    .get("total_requirements")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                let covered = coverage
                    .get("covered")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                if total == 0 || covered > total {
                    findings.push(format!("覆盖率分母不可信：{covered}/{total}"));
                }
                facts.push(format!("coverage={covered}/{total}"));
            }
            if !content
                .get("integrity_issues")
                .and_then(Value::as_array)
                .is_some_and(Vec::is_empty)
            {
                findings.push("追踪完整性存在问题，证据链不成立".to_string());
            }
        }
        "GP-E18" => {
            if content.get("all_steps_completed") != Some(&Value::Bool(true)) {
                findings.push("增量十三步未全部完成却出具增量证据".to_string());
            }
            if let Some(domain) = content.get("domain_model").and_then(Value::as_object) {
                if domain.get("previous_revision_still_readable") != Some(&Value::Bool(true)) {
                    findings.push("增量后旧修订不再可读（数据丢失）".to_string());
                }
                let before = domain
                    .get("entities_before")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                let after = domain
                    .get("entities_after")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                if after < before {
                    findings.push(format!("实体数由 {before} 降到 {after}，增量变删除"));
                }
                facts.push(format!("entities {before}→{after}"));
            }
            let preserved = content.get("preserved").and_then(Value::as_object);
            if preserved.and_then(|p| p.get("database_retained").and_then(Value::as_bool))
                != Some(true)
            {
                findings.push("增量未保留既有数据库".to_string());
            }
        }
        _ => {}
    }
}

/// GP-E09 里的 Registry 事实：证明装载真的从 Prototype Registry 取包并按登记摘要比对。
///
/// §十一 A7 的出口判据就是这两条（取包装载 + 权威状态成立后升 PUBLISHED）。只断言
/// 字段存在不够：比对基线必须是登记值而不是装载方自算，否则同一个包自己跟自己对账。
fn audit_registry_package(
    content: &Value,
    findings: &mut Vec<String>,
    facts: &mut Vec<String>,
) {
    let Some(registry) = content.get("registry") else {
        findings.push("缺 registry 事实：装载未经 Prototype Registry 取包".to_string());
        return;
    };
    let registered = text(registry, "package_hash");
    if registered.is_empty() {
        findings.push("registry.package_hash 为空：无登记摘要".to_string());
    } else if !is_hex64(&registered) {
        findings.push(format!("registry.package_hash 不是 64-hex：{registered}"));
    } else if registered != text(content, "package_hash") {
        findings.push(format!(
            "登记摘要 {registered} 与装载计算值 {} 不一致",
            text(content, "package_hash")
        ));
    }
    let authoritative = text(registry, "authoritative_status");
    if authoritative != "PUBLISHED" {
        findings.push(format!(
            "服务端权威状态为 {authoritative}，未成为发布事实（MLT-08-02 §12.3）"
        ));
    }
    // 报告口径的生命周期状态应与权威一致，不能回到 Manifest 自述。
    if text(content, "lifecycle_status") != "PUBLISHED" {
        findings.push(format!(
            "lifecycle_status 取的是 {}，不是服务端权威值",
            text(content, "lifecycle_status")
        ));
    }
    if text(registry, "hash_check") != "MATCHED" {
        findings.push("§8.6 摘要比对未通过".to_string());
    }
    if !text(registry, "loader_hash_stage").contains("(比对通过)") {
        findings.push(format!(
            "装载阶段 3 仍是自行计算：{}",
            text(registry, "loader_hash_stage")
        ));
    }
    if text(registry, "package_ref").is_empty() {
        findings.push("registry.package_ref 缺失，包正文无从寻址".to_string());
    }
    if text(registry, "manifest_ref").is_empty() {
        findings.push("registry.manifest_ref 缺失".to_string());
    }
    let layers = registry
        .get("validation_layers")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if layers < 8 {
        findings.push(format!("八层验证只留痕 {layers} 层（MLT-08-01 §12）"));
    }
    facts.push(format!(
        "registry {}@{} {}",
        text(registry, "release_status"),
        text(registry, "version"),
        registered
    ));
}

/// GP-E13：产物清单 + 平台 Journal 主记录，并逐个回读磁盘对象。
fn audit_generated_project(content: &Value, findings: &mut Vec<String>, facts: &mut Vec<String>) {
    let Some(artifacts) = content.get("artifacts").and_then(Value::as_object) else {
        findings.push("缺 artifacts 清单".to_string());
        return;
    };
    let output_dir = artifacts
        .get("output_dir")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let Some(files) = artifacts.get("files").and_then(Value::as_array) else {
        findings.push("artifacts.files 不是数组".to_string());
        return;
    };
    let total = artifacts
        .get("total_files")
        .and_then(Value::as_u64)
        .unwrap_or_default() as usize;
    if files.len() != total {
        findings.push(format!(
            "产物清单 {} 项与 total_files {total} 不符",
            files.len()
        ));
    }
    if output_dir.is_empty() {
        findings.push("产物目录未记录，清单无法回读".to_string());
        return;
    }
    let base = Path::new(output_dir);
    let mut readable = 0usize;
    let mut digest_matched = 0usize;
    for file in files {
        let Some(rel) = file.get("path").and_then(Value::as_str) else {
            findings.push("产物条目缺 path".to_string());
            continue;
        };
        let path = base.join(rel);
        if !path.exists() {
            findings.push(format!("{rel} 声明为已生成但磁盘上不存在"));
            continue;
        }
        readable += 1;
        match std::fs::read(&path) {
            Ok(bytes) => {
                let expected = file
                    .get("content_hash")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let actual = ContentDigest::of_bytes(&bytes).to_hex();
                if actual == expected {
                    digest_matched += 1;
                } else {
                    findings.push(format!("{rel} 磁盘字节与证据摘要不符"));
                }
                let declared = file
                    .get("size_bytes")
                    .and_then(Value::as_u64)
                    .unwrap_or_default();
                if declared != bytes.len() as u64 {
                    findings.push(format!(
                        "{rel} 声明 {declared} 字节，实为 {} 字节",
                        bytes.len()
                    ));
                }
            }
            Err(error) => findings.push(format!("{rel} 不可读：{error}")),
        }
    }
    facts.push(format!(
        "产物回读 {readable}/{total} 可读，{digest_matched}/{total} 摘要相符"
    ));

    let Some(journal) = content.get("journal").and_then(Value::as_object) else {
        findings.push("缺 Journal 主记录事实（A5 起 GP-E13 的摘要权威来源）".to_string());
        return;
    };
    for key in ["ref", "request_id", "journal_digest"] {
        if journal
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .is_empty()
        {
            findings.push(format!("journal.{key} 为空"));
        }
    }
    if journal.get("db_indexed") != Some(&Value::Bool(true)) {
        findings.push("Journal 未落 generation_records 索引（主记录不可寻址）".to_string());
    }
    let entries = journal
        .get("entries_total")
        .and_then(Value::as_u64)
        .unwrap_or_default() as usize;
    let readback = journal
        .get("readback_paths")
        .and_then(Value::as_u64)
        .unwrap_or_default() as usize;
    if entries == 0 {
        findings.push("Journal 零条目：旧摘要来源不成立".to_string());
    }
    if readback != entries {
        findings.push(format!("Journal 回读 {readback} 条与总条目 {entries} 不符"));
    }
    if entries != total {
        findings.push(format!("Journal {entries} 条与产物 {total} 项不等"));
    }
    // Journal 主记录落「平台数据目录」（artifacts.output_dir 的父目录），而不是生成工程
    // 目录内：它属平台持久事实（A5），与产物不在同一个写入域。
    let rel = journal
        .get("ref")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let candidates = [
        base.parent().map(|parent| parent.join(rel)),
        Some(base.join(rel)),
    ];
    match candidates.iter().flatten().find(|path| path.exists()) {
        Some(path) => facts.push(format!("journal entries={entries} @ {}", path.display())),
        None => findings.push(format!(
            "Journal 主记录文件不存在：{rel}（相对平台数据目录与工程目录均未命中）"
        )),
    }
}

/// 跨证据引用：同一事实必须只有一份真相。
fn audit_cross_references(records: &[EvidenceRecord], items: &mut [EvidenceAudit]) {
    let content = |id: &str| -> Option<&Value> {
        records
            .iter()
            .find(|record| record.evidence_id == id)
            .map(|record| &record.content)
    };
    let mut push = |findings: &str, ids: &[&str]| {
        for id in ids {
            if let Some(item) = items.iter_mut().find(|item| item.evidence_id == *id) {
                item.findings.push(findings.to_string());
            }
        }
    };

    // 项目标识：所有已产出证据必须属于同一个项目。
    let mut project_ids = records
        .iter()
        .map(|record| record.project_id.as_str())
        .collect::<Vec<_>>();
    project_ids.sort_unstable();
    project_ids.dedup();
    if project_ids.len() > 1 {
        push(
            &format!("证据分属多个项目：{:?}", project_ids),
            EVIDENCE_BASELINE.as_ref(),
        );
    }

    // 原型链：E09 → E10 → E11 的同一事实必须一致。
    if let (Some(e09), Some(e10)) = (content("GP-E09"), content("GP-E10")) {
        let same = e09.get("prototype_id") == e10.get("prototype_id");
        if !same {
            push("原型 ID 与 GP-E09 不一致", &["GP-E09", "GP-E10"]);
        }
        if e10.get("template_ref_count") != e09.get("template_assets_count") {
            push("模板引用数与 GP-E09 资产数不符", &["GP-E09", "GP-E10"]);
        }
        if e10.get("required_model_layers").and_then(Value::as_array)
            != e09.get("model_layers").and_then(Value::as_array)
        {
            push("要求的模型层与 GP-E09 声明不符", &["GP-E09", "GP-E10"]);
        }
    }
    if let (Some(e10), Some(e11)) = (content("GP-E10"), content("GP-E11")) {
        if e10.get("mapping_id") != e11.get("mapping_id") {
            push("映射 ID 与 GP-E10 不符", &["GP-E10", "GP-E11"]);
        }
        if e10.get("mapping_rules_count") != e11.get("rules_count") {
            push("规则数与 GP-E10 不符", &["GP-E10", "GP-E11"]);
        }
    }
    if let (Some(e09), Some(e11)) = (content("GP-E09"), content("GP-E11")) {
        if e09.get("prototype_id") != e11.get("prototype_id") {
            push("原型 ID 与 GP-E09 不一致", &["GP-E09", "GP-E11"]);
        }
        if e09.get("template_assets_count") != e11.get("templates_count") {
            push("模板数与 GP-E09 资产数不符", &["GP-E09", "GP-E11"]);
        }
    }

    // 生成链：E11 → E12 → E13 的计划号、产物数与 Journal 指向。
    if let (Some(e11), Some(e12)) = (content("GP-E11"), content("GP-E12"))
        && e11.get("plan_id") != e12.get("plan_id")
    {
        push("计划号与 GP-E11 不符", &["GP-E11", "GP-E12"]);
    }
    if let (Some(e12), Some(e13)) = (content("GP-E12"), content("GP-E13")) {
        if e12.get("journal_ref") != e13.get("journal").and_then(|journal| journal.get("ref")) {
            push("Journal 指向与 GP-E12 不一致", &["GP-E12", "GP-E13"]);
        }
        let generated = e12.get("files_generated").and_then(Value::as_u64);
        let listed = e13
            .get("artifacts")
            .and_then(|artifacts| artifacts.get("total_files"))
            .and_then(Value::as_u64);
        if generated != listed {
            push(
                &format!("执行记录产物数 {generated:?} 与清单 {listed:?} 不符"),
                &["GP-E12", "GP-E13"],
            );
        }
        if e12.get("output_dir").and_then(Value::as_str)
            != e13
                .get("artifacts")
                .and_then(|artifacts| artifacts.get("output_dir"))
                .and_then(Value::as_str)
        {
            push("产物目录与 GP-E12 声明不一致", &["GP-E12", "GP-E13"]);
        }
    }

    // 验证链：E12 → E14 → E15 → E16 的执行 ID 与摘要。
    if let (Some(e12), Some(e14)) = (content("GP-E12"), content("GP-E14"))
        && e12.get("execution_id") != e14.get("execution_id")
    {
        push("执行 ID 与 GP-E12 不同源", &["GP-E12", "GP-E14"]);
    }
    if let (Some(e14), Some(e15)) = (content("GP-E14"), content("GP-E15")) {
        let build_digest = e14
            .get("build")
            .and_then(|build| build.get("stdout_digest"))
            .and_then(Value::as_str);
        if build_digest.is_none() || e15.get("build_digest").and_then(Value::as_str) != build_digest
        {
            push("构建摘要与 GP-E14 的构建事实不符", &["GP-E14", "GP-E15"]);
        }
        if e15.get("test_exit_code").and_then(Value::as_u64)
            != e14
                .get("test")
                .and_then(|test| test.get("exit_code"))
                .and_then(Value::as_u64)
        {
            push("测试退出码与 GP-E14 不一致", &["GP-E14", "GP-E15"]);
        }
        if e14.get("frontend") != e15.get("frontend") {
            push("前端四步事实与 GP-E14 不是同一份", &["GP-E14", "GP-E15"]);
        }
    }
    if let (Some(e15), Some(e16)) = (content("GP-E15"), content("GP-E16"))
        && e15.get("verified_scope") != e16.get("verified_scope")
    {
        push("冻结范围标签与 GP-E15 不一致", &["GP-E15", "GP-E16"]);
    }
    if let (Some(e14), Some(e16)) = (content("GP-E14"), content("GP-E16")) {
        let report = e14
            .get("build")
            .and_then(|build| build.get("stdout_digest"));
        let frozen = e16
            .get("build_test_results_digest")
            .and_then(|digests| digests.get("build_stdout"));
        if report.is_some() && report != frozen {
            push("基线冻结的构建摘要与 GP-E14 不符", &["GP-E14", "GP-E16"]);
        }
        let frontend_steps = e14
            .get("frontend")
            .and_then(|frontend| frontend.get("steps"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let frozen_digests = e16
            .get("frontend_stdout_digests")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        if frontend_steps > 0 && frontend_steps != frozen_digests {
            push(
                &format!("基线留了 {frozen_digests} 条前端摘要，实跑 {frontend_steps} 步"),
                &["GP-E14", "GP-E16"],
            );
        }
    }

    // 模型链：E05 领域模型必须被 E17 的追踪边引用，且 E18 增量沿用同一模型。
    if let (Some(e05), Some(e17)) = (content("GP-E05"), content("GP-E17")) {
        let domain = e05.get("model_id").and_then(Value::as_str);
        let referenced = e17
            .get("trace_edges")
            .and_then(Value::as_array)
            .map(|edges| {
                edges.iter().any(|edge| {
                    edge.get("to_model_id").and_then(Value::as_str) == domain
                        || edge.get("from_model_id").and_then(Value::as_str) == domain
                })
            })
            .unwrap_or(false);
        if !referenced {
            push(
                "GP-E17 的追踪边未引用 GP-E05 领域模型",
                &["GP-E05", "GP-E17"],
            );
        }
    }
    if let (Some(e05), Some(e18)) = (content("GP-E05"), content("GP-E18"))
        && e05.get("model_id").and_then(Value::as_str)
            != e18
                .get("domain_model")
                .and_then(|domain| domain.get("model_id"))
                .and_then(Value::as_str)
    {
        push(
            "增量证据的领域模型与 GP-E05 不是同一资产",
            &["GP-E05", "GP-E18"],
        );
    }
    // 需求基线成员 = 已确认需求资产 + 歧义澄清决策资产（phase1 把 decision 也作为成员冻结）。
    if let (Some(e04), Some(e02)) = (content("GP-E04"), content("GP-E02")) {
        let members = e04
            .get("member_count")
            .and_then(Value::as_u64)
            .unwrap_or_default();
        let drafted = e02
            .get("requirement_models")
            .and_then(Value::as_array)
            .map_or(0, Vec::len) as u64;
        let decisions = content("GP-E03")
            .and_then(|e03| e03.get("decision_count"))
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if drafted == 0 {
            push("无需求资产却冻结了基线", &["GP-E02", "GP-E04"]);
        } else if members != drafted + decisions {
            push(
                &format!("基线成员数 {members} ≠ 需求资产 {drafted} + 澄清决策 {decisions}"),
                &["GP-E02", "GP-E04"],
            );
        }
    }
}

/// 证据里出现的一个资产坐标（可回读对象的寻址键）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetCoordinate {
    /// `"model"` 或 `"revision"`。
    pub kind: &'static str,
    /// 资产身份（UUID 文本）。
    pub id: String,
    /// 出处（`GP-E05.model_id` 形式，便于失败时直接定位到字段）。
    pub source: String,
}

/// 扫出一份证据 JSON 里的全部资产坐标。
///
/// 只认 `model_id` / `*_model_id` / `revision_id` / `*_revision_id` 四类键名：
/// `requirement_id`、`confirming_principal`、`request_id` 等本就不是模型资产，
/// 混进来会让回读去查不存在的东西、把健康的运行判成失败。
#[must_use]
pub fn asset_coordinates(evidence_id: &str, value: &Value) -> Vec<AssetCoordinate> {
    let mut out = Vec::new();
    walk_coordinates(evidence_id, "$", value, &mut out);
    out
}

fn walk_coordinates(evidence_id: &str, path: &str, value: &Value, out: &mut Vec<AssetCoordinate>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if let Some(text) = child.as_str() {
                    let kind = if key == "model_id" || key.ends_with("_model_id") {
                        Some("model")
                    } else if key == "revision_id" || key.ends_with("_revision_id") {
                        Some("revision")
                    } else {
                        None
                    };
                    if let Some(kind) = kind
                        && is_uuid(text)
                    {
                        out.push(AssetCoordinate {
                            kind,
                            id: text.to_string(),
                            source: format!("{evidence_id}.{path}.{key}"),
                        });
                    }
                }
                walk_coordinates(evidence_id, &format!("{path}.{key}"), child, out);
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                walk_coordinates(evidence_id, &format!("{path}[{index}]"), item, out);
            }
        }
        _ => {}
    }
}

/// 读取单份证据文件（损坏或缺席返回 `None`，由调用方计入 missing）。
fn read_record(path: &Path) -> Option<EvidenceRecord> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn is_placeholder(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(map) => map.is_empty(),
        _ => false,
    }
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn expect_digest(content: &Value, key: &str, findings: &mut Vec<String>) {
    if !content
        .get(key)
        .and_then(Value::as_str)
        .is_some_and(is_hex64)
    {
        findings.push(format!("{key} 不是 64 位十六进制摘要"));
    }
}

fn expect_len(
    content: &Value,
    array_key: &str,
    count: Option<&Value>,
    findings: &mut Vec<String>,
    count_key: &str,
) {
    let Some(items) = content.get(array_key).and_then(Value::as_array) else {
        return;
    };
    let declared = count.and_then(Value::as_u64).unwrap_or_default() as usize;
    if declared != items.len() {
        findings.push(format!(
            "{array_key} 实有 {} 项，{count_key} 声明 {declared} 项",
            items.len()
        ));
    }
}

fn is_hex64(value: &str) -> bool {
    value.len() == 64
        && value
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
}

fn is_uuid(value: &str) -> bool {
    value.len() == 36
        && value.matches('-').count() == 4
        && value.chars().all(|ch| ch.is_ascii_hexdigit() || ch == '-')
}

fn is_iso_timestamp(value: &str) -> bool {
    // 形如 2026-12-21T13:43:35.105639Z：只校验骨架，不引 chrono（示例工程零额外依赖）。
    let bytes = value.as_bytes();
    bytes.len() >= 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && value.ends_with('Z')
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use serde_json::json;

    fn record(id: &str, content: Value) -> EvidenceRecord {
        EvidenceRecord {
            evidence_id: id.to_string(),
            project_id: "GP-TASKFLOW-1".to_string(),
            version: "1.0.0".to_string(),
            timestamp: "2026-12-21T13:43:35.105639Z".to_string(),
            commit_id: "0123456789abcdef".to_string(),
            content,
        }
    }

    fn ok_item(id: &str) -> Value {
        match id {
            "GP-E05" => json!({
                "model_id": "01a298d7-e52e-73c6-a15b-439957aa3cbc",
                "revision_id": "01a298d7-e52f-73a0-b591-49c8ea57c10d",
                "content_digest": "a".repeat(64),
                "model_type": "taskflow.domain.entity",
                "skeleton_elements": 3,
            }),
            _ => json!({"value": 1}),
        }
    }

    #[test]
    fn absent_records_are_reported_as_missing_not_failed() {
        let report = audit_records(&[]);
        assert_eq!(report.missing.len(), 18);
        assert!(report.is_present_ok(), "缺席项不得算作内容失败");
        assert!(!report.is_complete_ok(), "证据不齐不得判通过");
        assert!(report.failures().is_empty());
    }

    #[test]
    fn placeholder_content_is_rejected() {
        // 只有空对象的 GP-E05：字段齐不等于内容真，必须判失败。
        let report = audit_records(&[record("GP-E05", json!({}))]);
        let item = report
            .items
            .iter()
            .find(|item| item.evidence_id == "GP-E05")
            .unwrap();
        assert!(item.present);
        assert!(
            item.findings.iter().any(|f| f.contains("缺必填字段")),
            "实得 {:?}",
            item.findings
        );
        assert!(!report.is_present_ok());
    }

    #[test]
    fn model_ids_must_be_uuid_shaped() {
        let mut content = ok_item("GP-E05");
        content["model_id"] = json!("TODO");
        let report = audit_records(&[record("GP-E05", content)]);
        let item = report
            .items
            .iter()
            .find(|i| i.evidence_id == "GP-E05")
            .unwrap();
        assert!(
            item.findings.iter().any(|f| f.contains("model_id")),
            "实得 {:?}",
            item.findings
        );
    }

    #[test]
    fn cross_reference_break_is_attributed_to_both_sides() {
        let e11 = json!({
            "plan_id": "b".repeat(64), "mapping_id": "m1", "prototype_id": "p1",
            "project_id": "GP-TASKFLOW-1", "strategy": "FULL_PROJECT",
            "rules_count": 26, "templates_count": 26,
        });
        let mut e12 = json!({
            "execution_id": "EXEC-1", "plan_id": "c".repeat(64), "status": "SUCCEEDED",
            "files_generated": 26, "journal_ref": ".modlattice/generation-journal.jsonl",
            "output_dir": "/tmp/gen", "errors": [], "deterministic": true,
        });
        e12["plan_id"] = json!("mismatched");
        let report = audit_records(&[record("GP-E11", e11), record("GP-E12", e12)]);
        for id in ["GP-E11", "GP-E12"] {
            let item = report.items.iter().find(|i| i.evidence_id == id).unwrap();
            assert!(
                item.findings.iter().any(|f| f.contains("计划号")),
                "{id} 实得 {:?}",
                item.findings
            );
        }
    }

    #[test]
    fn generated_project_requires_readable_disk_objects() {
        // 产物目录不存在：清单里的每个对象都回读不到，必须判失败而不是"清单齐全"。
        let dir = std::env::temp_dir().join("a6-absent-evidence-objects");
        let content = json!({
            "artifacts": {
                "output_dir": dir.join("no-such-project").display().to_string(),
                "total_files": 1,
                "files": [{"path": "README.md", "content_hash": "a".repeat(64), "size_bytes": 10}],
            },
            "journal": {
                "ref": ".modlattice/generation-journal.jsonl",
                "request_id": "gen-1", "journal_digest": "b".repeat(64),
                "db_indexed": true, "entries_total": 1, "readback_paths": 1,
            },
        });
        let report = audit_records(&[record("GP-E13", content)]);
        let item = report
            .items
            .iter()
            .find(|i| i.evidence_id == "GP-E13")
            .unwrap();
        assert!(
            item.findings
                .iter()
                .any(|f| f.contains("声明为已生成但磁盘上不存在")),
            "实得 {:?}",
            item.findings
        );
    }

    #[test]
    fn envelope_timestamp_must_be_parseable() {
        let mut record = record("GP-E05", ok_item("GP-E05"));
        record.timestamp = "昨天".to_string();
        let report = audit_records(&[record]);
        let item = report
            .items
            .iter()
            .find(|i| i.evidence_id == "GP-E05")
            .unwrap();
        assert!(
            item.findings.iter().any(|f| f.contains("时间戳")),
            "实得 {:?}",
            item.findings
        );
    }
}
