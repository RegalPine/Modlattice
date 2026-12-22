//! GT-001～GT-012 运行事实的**平台侧**消费与判定（§十一 A4 / 计划 §五 B12-3）。
//!
//! ## 职责
//!
//! 1. 定义 GT 判定矩阵（期望值取自 BASE-04 §14.1 与计划 §六「TaskFlow 业务 GT」表）；
//! 2. 解析生成工程跑出来的 JSONL 观测报告（`tests/functional.rs` 里的 `record()` 写出）；
//! 3. 独立判定每条 GT 的结论：`PASSED`／`MISMATCH`（观测值与规范不符）／`MISSING`（无记录）。
//!
//! ## 非职责
//!
//! - **不**启动被测服务、**不**自己发 HTTP：GT 的业务断言留在生成工程内
//!   （计划要求「平台生成链与业务测试分开记录」，平台重复一遍业务断言只会产生第二套口径）；
//! - **不**判定构建/验证结论（属 [`super::phase5_verification`]）。
//!
//! ## 为什么需要这一层
//!
//! 改造前平台侧 `functional_tests_gt.rs` 只检查渲染出的模板里有没有 `gt_001` 之类字样
//! （`contains("400") || contains("empty")` 恒真），模板在改、结论却在猜。本模块把判定
//! 对象换成**真实运行观测值**：期望值由规范侧写死，观测值由生成工程跑出来，二者不符即
//! `MISMATCH`；一条 GT 没跑出来就是 `MISSING`，**不得**因为「测试文件里有这个名字」算通过。
//!
//! 观测值与期望值的来源必须相互独立，否则判定退化为同义反复：本模块的期望值全部手抄自
//! 计划 §六 的 GT 表，不从报告反推。

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// 环境开关：生成工程跑完后，GT 观测报告 JSONL 的落盘路径（由测试侧注入子进程环境）。
pub const GT_REPORT_ENV: &str = "TASKFLOW_GT_REPORT";

/// 一条 GT 的判定输入：观测报告原文（JSONL）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportIssue {
    /// 某行不是合法 JSON，或缺 `gt`／`test`／`observed` 三键之一。
    MalformedLine {
        /// 行号（1 基）。
        line: usize,
        /// 具体原因。
        reason: String,
    },
    /// 同一 GT 出现多条记录：报告可能被上一轮残留污染，或该用例被重复执行。
    Duplicate {
        /// 重复的 GT 编号。
        gt: String,
    },
}

/// 解析结果：`gt → (test 名, 观测值)`。
pub type Observed = BTreeMap<String, (String, Value)>;

/// 解析 JSONL 观测报告。
///
/// 空文本是合法输入（返回空表）——「一条都没跑」由 [`adjudicate`] 判成 12 条 `MISSING`，
/// 而不是在解析阶段就抛错，好让上层能区分「没跑」与「跑坏了」。
///
/// # Errors
///
/// 任一行形状不合，或同一 GT 重复出现时返回问题清单（fail-closed：坏行不得被跳过）。
pub fn parse_report(text: &str) -> Result<Observed, Vec<ReportIssue>> {
    let mut issues = Vec::new();
    let mut observed: Observed = BTreeMap::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(error) => {
                issues.push(ReportIssue::MalformedLine {
                    line,
                    reason: format!("不是合法 JSON: {error}"),
                });
                continue;
            }
        };
        let Some(gt) = value.get("gt").and_then(Value::as_str) else {
            issues.push(ReportIssue::MalformedLine {
                line,
                reason: "缺少字符串键 gt".to_string(),
            });
            continue;
        };
        let Some(test) = value.get("test").and_then(Value::as_str) else {
            issues.push(ReportIssue::MalformedLine {
                line,
                reason: "缺少字符串键 test".to_string(),
            });
            continue;
        };
        let Some(facts) = value.get("observed") else {
            issues.push(ReportIssue::MalformedLine {
                line,
                reason: "缺少 observed 观测值对象".to_string(),
            });
            continue;
        };
        if !facts.is_object() {
            issues.push(ReportIssue::MalformedLine {
                line,
                reason: "observed 不是对象".to_string(),
            });
            continue;
        }
        if observed
            .insert(gt.to_string(), (test.to_string(), facts.clone()))
            .is_some()
        {
            issues.push(ReportIssue::Duplicate { gt: gt.to_string() });
        }
    }
    if issues.is_empty() {
        Ok(observed)
    } else {
        Err(issues)
    }
}

/// 一条 GT 的判定结论。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GtStatus {
    /// 观测齐备且与规范期望逐项相符。
    Passed,
    /// 报告里没有这条 GT 的运行记录（未执行／中途 panic／用例被改名）。
    Missing,
    /// 跑过，但某个观测值与规范不符，或期望键压根没被记录。
    Mismatch(Vec<String>),
}

impl GtStatus {
    /// 结论的稳定串（入证据用）。
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Passed => "PASSED",
            Self::Missing => "NOT_EXECUTED",
            Self::Mismatch(_) => "FAILED",
        }
    }
}

/// 一条 GT 的完整判定记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GtVerdict {
    /// GT 编号（矩阵权威；报告里出现矩阵外编号时为报告的原文）。
    pub gt: String,
    /// 生成工程里的测试函数名（矩阵权威）。
    pub test: String,
    /// 判定结论。
    pub status: GtStatus,
    /// 报告里实际记录的测试名（缺失时为 None），用于核对漂移。
    pub recorded_test: Option<String>,
}

/// GT 判定的平台侧**载荷权威**：把一条判定归一为可哈希、可回读的 JSON 事实。
///
/// 供 `execution_evidence` 登记时求摘要与事后 `verify` 回读共用同一口径（阶段 8 C6）：
/// 落库摘要来自这份 canonical 载荷，回读时重建同结构再比对，篡改任一字段即摘要不符。
#[must_use]
pub fn verdict_payload(verdict: &GtVerdict) -> Value {
    json!({
        "gt": verdict.gt,
        "test": verdict.test,
        "status": verdict.status.as_str(),
        "recorded_test": verdict.recorded_test,
    })
}

/// 一条 GT 期望：键 = 观测键，值 = 规范要求的观测值。
#[derive(Debug, Clone, PartialEq)]
pub struct GtExpectation {
    /// GT 编号。
    pub gt: &'static str,
    /// 生成工程里的测试函数名。
    pub test: &'static str,
    /// 逐项期望（顺序稳定，便于逐条打印）。
    pub expects: Vec<(&'static str, Value)>,
}

/// GT 判定矩阵：期望值逐条手抄自计划 §六「TaskFlow 业务 GT」表与 BASE-04 §14.1。
#[must_use]
pub fn gt_matrix() -> Vec<GtExpectation> {
    vec![
        // GT-001 创建项目，API 成功且数据库／UI 可回读。
        GtExpectation {
            gt: "GT-001",
            test: "gt_001_create_project",
            expects: vec![
                ("http_create_status", json!(201)),
                ("http_readback_status", json!(200)),
                ("readback_name", json!("测试项目")),
                ("db_project_count", json!(1)),
            ],
        },
        // GT-002 空项目名称拒绝，数据库无新增项目。
        GtExpectation {
            gt: "GT-002",
            test: "gt_002_empty_project_name_rejected",
            expects: vec![
                ("http_create_status", json!(400)),
                ("error_body_present", json!(true)),
                ("db_project_count", json!(0)),
            ],
        },
        // GT-003 创建任务，正确关联项目。
        GtExpectation {
            gt: "GT-003",
            test: "gt_003_create_task",
            expects: vec![
                ("http_create_status", json!(201)),
                ("task_project_matches", json!(true)),
                ("task_status", json!("TODO")),
                ("task_priority", json!("MEDIUM")),
                ("db_task_count", json!(1)),
            ],
        },
        // GT-004 空任务标题拒绝，数据库无新增任务。
        GtExpectation {
            gt: "GT-004",
            test: "gt_004_empty_task_title_rejected",
            expects: vec![
                ("http_create_status", json!(400)),
                ("db_task_count", json!(0)),
            ],
        },
        // GT-005 按项目查询只返回本项目有效任务。
        GtExpectation {
            gt: "GT-005",
            test: "gt_005_list_project_tasks_scoped_by_project",
            expects: vec![
                ("http_list_status", json!(200)),
                ("list_count", json!(2)),
                ("all_belong_to_project", json!(true)),
            ],
        },
        // GT-006 状态筛选结果准确（含非法筛选值被拒）。
        GtExpectation {
            gt: "GT-006",
            test: "gt_006_filter_by_status",
            expects: vec![
                ("filter_todo_http_status", json!(200)),
                ("filter_todo_count", json!(1)),
                ("filter_todo_first_title", json!("待办")),
                ("http_invalid_filter_status", json!(400)),
            ],
        },
        // GT-006b 标签筛选（BASE-04 §12 标签增量，随 GT-006 一并取证）。
        GtExpectation {
            gt: "GT-006b",
            test: "gt_006b_filter_by_tag",
            expects: vec![
                ("http_patch_status", json!(200)),
                ("normalized_tags", json!(["ui", "urgent"])),
                ("tag_filter_count", json!(1)),
                ("tag_filter_first_task_is_tagged", json!(true)),
            ],
        },
        // GT-007 修改任务字段，负责人／优先级／截止日期规则一致。
        GtExpectation {
            gt: "GT-007",
            test: "gt_007_update_task",
            expects: vec![
                ("http_patch_status", json!(200)),
                ("title_after", json!("新标题")),
                ("assignee_after", json!("张三")),
                ("priority_after", json!("HIGH")),
                ("due_date_after", json!("2020-01-05")),
                ("http_invalid_due_status", json!(400)),
            ],
        },
        // GT-008 合法状态迁移正确，非法输入有明确错误且不改变状态。
        GtExpectation {
            gt: "GT-008",
            test: "gt_008_change_task_status",
            expects: vec![
                ("http_legal_transition_status", json!(200)),
                ("status_after_legal", json!("IN_PROGRESS")),
                ("http_illegal_status", json!(400)),
                ("status_after_illegal", json!("IN_PROGRESS")),
            ],
        },
        // GT-009 完成记录时间；重开清除完成时间。
        GtExpectation {
            gt: "GT-009",
            test: "gt_009_complete_and_reopen_task",
            expects: vec![
                ("completed_at_null_before", json!(true)),
                ("status_after_done", json!("DONE")),
                ("completed_at_present", json!(true)),
                ("completed_at_null_after_reopen", json!(true)),
            ],
        },
        // GT-010 不存在任务返回明确 NotFound，不返回成功空对象。
        GtExpectation {
            gt: "GT-010",
            test: "gt_010_get_nonexistent_task",
            expects: vec![
                ("http_status", json!(404)),
                ("error_message_present", json!(true)),
            ],
        },
        // GT-011 任务逻辑删除，普通查询不可见且原数据保留。
        GtExpectation {
            gt: "GT-011",
            test: "gt_011_delete_task_is_logical",
            expects: vec![
                ("http_delete_status", json!(204)),
                ("http_get_after_delete_status", json!(404)),
                ("list_count_after_delete", json!(0)),
                ("db_row_still_present", json!(true)),
                ("db_deleted_at_set", json!(true)),
            ],
        },
        // GT-012 有有效任务时拒绝删项目；无有效任务时按策略成功。
        GtExpectation {
            gt: "GT-012",
            test: "gt_012_delete_nonempty_project_rejected",
            expects: vec![
                ("http_delete_with_active_tasks_status", json!(409)),
                ("http_delete_after_tasks_removed_status", json!(204)),
            ],
        },
    ]
}

/// 对一份观测报告逐条判定。
///
/// 判定同时核对测试名：报告里 `GT-005` 若记成了别的函数名，说明矩阵与生成工程已经
/// 漂移（改名／换实现），这属于 `MISMATCH` 而非通过。
/// 报告里出现矩阵外的 GT 编号同样判 `MISMATCH`，防止新用例静默混进 GT 统计。
#[must_use]
pub fn adjudicate(observed: &Observed) -> Vec<GtVerdict> {
    let matrix = gt_matrix();
    let mut verdicts: Vec<GtVerdict> = matrix
        .iter()
        .map(|row| {
            let Some((recorded_test, facts)) = observed.get(row.gt) else {
                return GtVerdict {
                    gt: row.gt.to_string(),
                    test: row.test.to_string(),
                    status: GtStatus::Missing,
                    recorded_test: None,
                };
            };
            let mut problems = Vec::new();
            if recorded_test != row.test {
                problems.push(format!(
                    "测试名漂移：矩阵期望 {}，报告记录 {recorded_test}",
                    row.test
                ));
            }
            for (key, expected) in &row.expects {
                match facts.get(*key) {
                    None => problems.push(format!("缺观测键 {key}（期望 {expected}）")),
                    Some(actual) if actual != expected => {
                        problems.push(format!("观测值不符：{key} = {actual}，规范要求 {expected}"));
                    }
                    Some(_) => {}
                }
            }
            GtVerdict {
                gt: row.gt.to_string(),
                test: row.test.to_string(),
                status: if problems.is_empty() {
                    GtStatus::Passed
                } else {
                    GtStatus::Mismatch(problems)
                },
                recorded_test: Some(recorded_test.clone()),
            }
        })
        .collect();
    // 矩阵外的记录：不归类到任何 GT，单独挂一条失败判定。
    let known: Vec<&str> = matrix.iter().map(|row| row.gt).collect();
    for (gt, (test, _)) in observed
        .iter()
        .filter(|(gt, _)| !known.contains(&gt.as_str()))
    {
        verdicts.push(GtVerdict {
            gt: gt.clone(),
            test: test.clone(),
            status: GtStatus::Mismatch(vec![format!(
                "矩阵外 GT 编号 {gt}：判定矩阵未覆盖，不得计入 GT 统计"
            )]),
            recorded_test: Some(test.clone()),
        });
    }
    verdicts
}

/// 判定汇总（入证据的结构化摘要）。
#[must_use]
pub fn summary(verdicts: &[GtVerdict]) -> Value {
    let passed = verdicts
        .iter()
        .filter(|v| v.status == GtStatus::Passed)
        .count();
    let failed = verdicts
        .iter()
        .filter(|v| matches!(v.status, GtStatus::Mismatch(_)))
        .count();
    let missing = verdicts
        .iter()
        .filter(|v| v.status == GtStatus::Missing)
        .count();
    json!({
        "total": verdicts.len(),
        "passed": passed,
        "failed": failed,
        "not_executed": missing,
        "all_passed": verdicts.iter().all(|v| v.status == GtStatus::Passed),
        "cases": verdicts
            .iter()
            .map(|v| json!({
                "gt": v.gt,
                "test": v.recorded_test.clone().unwrap_or_else(|| v.test.clone()),
                "status": v.status.as_str(),
                "problems": match &v.status {
                    GtStatus::Mismatch(problems) => Value::Array(
                        problems.iter().map(|p| Value::String(p.clone())).collect()
                    ),
                    GtStatus::Missing => json!(["报告无该 GT 的运行记录"]),
                    GtStatus::Passed => json!([]),
                },
            }))
            .collect::<Vec<_>>(),
    })
}

/// 把判定结果渲染成便于贴进证据文档的表格行。
#[must_use]
pub fn render_table(verdicts: &[GtVerdict]) -> String {
    let mut out = String::from("| GT | 生成工程用例 | 结论 | 不符项 |\n|---|---|---|---|\n");
    for verdict in verdicts {
        let problems = match &verdict.status {
            GtStatus::Mismatch(items) => items.join("；"),
            GtStatus::Missing => "无运行记录".to_string(),
            GtStatus::Passed => "—".to_string(),
        };
        out.push_str(&format!(
            "| {} | `{}` | {} | {problems} |\n",
            verdict.gt,
            verdict
                .recorded_test
                .clone()
                .unwrap_or_else(|| verdict.test.clone()),
            verdict.status.as_str(),
        ));
    }
    out
}

// ============================ UI（浏览器回读）维度 ============================

/// 环境开关：Playwright JSON 报告的落盘路径（官方 json reporter 支持写文件）。
pub const UI_REPORT_ENV: &str = "PLAYWRIGHT_JSON_OUTPUT_NAME";

/// 生成工程 `frontend/tests/taskflow.spec.ts` 里一条浏览器用例的观测结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiStatus {
    /// 真实通过。
    Passed,
    /// 失败／超时／flaky（不稳定一律按失败处理，不当作回读证据）。
    Failed,
    /// 被跳过：跳过不是证据。
    Skipped,
}

impl UiStatus {
    /// 结论的稳定串。
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Passed => "PASSED",
            Self::Failed => "FAILED",
            Self::Skipped => "SKIPPED",
        }
    }
}

/// 浏览器报告里的一条观测。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiObservation {
    /// Playwright 用例标题原文。
    pub title: String,
    /// 执行结论。
    pub status: UiStatus,
}

/// 解析 Playwright JSON 报告（递归展平 `suites`/`specs`）。
///
/// # Errors
///
/// 报告不是合法 JSON 或缺 `suites` 数组时返回原因（fail-closed：坏报告不得当空报告）。
pub fn parse_ui_report(text: &str) -> Result<Vec<UiObservation>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("浏览器报告不是合法 JSON: {error}"))?;
    let suites = value
        .get("suites")
        .and_then(Value::as_array)
        .ok_or_else(|| "浏览器报告缺 suites 数组".to_string())?;
    let mut out = Vec::new();
    for suite in suites {
        walk_suite(suite, &mut out);
    }
    Ok(out)
}

/// 递归收集 `specs`：一个 spec 的结论取其全部 project 结果中最差的一个。
fn walk_suite(suite: &Value, out: &mut Vec<UiObservation>) {
    if let Some(specs) = suite.get("specs").and_then(Value::as_array) {
        for spec in specs {
            let title = spec.get("title").and_then(Value::as_str).unwrap_or("");
            out.push(UiObservation {
                title: title.to_string(),
                status: spec_status(spec),
            });
        }
    }
    if let Some(nested) = suite.get("suites").and_then(Value::as_array) {
        for child in nested {
            walk_suite(child, out);
        }
    }
}

/// 由 `tests[].status` 归并单条 spec 的结论（未知取值一律当失败）。
fn spec_status(spec: &Value) -> UiStatus {
    let Some(tests) = spec.get("tests").and_then(Value::as_array) else {
        return UiStatus::Failed;
    };
    if tests.is_empty() {
        return UiStatus::Failed;
    }
    let mut status = UiStatus::Passed;
    for test in tests {
        match test.get("status").and_then(Value::as_str) {
            Some("expected") => {}
            Some("skipped") if status == UiStatus::Passed => status = UiStatus::Skipped,
            // unexpected／flaky／未知取值：不得当成通过。
            _ => return UiStatus::Failed,
        }
    }
    status
}

/// 一条 GT 的浏览器期望：`ui_matrix` 的行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UiExpectation {
    /// GT 编号。
    pub gt: &'static str,
    /// `taskflow.spec.ts` 里的用例标题原文（漂移会被发现）。
    pub title: &'static str,
}

/// GT → 浏览器用例映射：标题逐条取自生成工程 `tests/taskflow.spec.ts.j2`，
/// 并由单测 `ui_matrix_titles_exist_in_the_generated_spec_template` 反向门禁。
///
/// 一个标题可同时为多条 GT 提供 UI 口径（如首条用例覆盖创建回读、任务关联、
/// 标签筛选与字段展示）。
#[must_use]
pub fn ui_matrix() -> Vec<UiExpectation> {
    vec![
        UiExpectation {
            gt: "GT-001",
            title: "创建项目与任务后可见，并可按标签筛选",
        },
        UiExpectation {
            gt: "GT-002",
            title: "空项目名称不会新增项目",
        },
        UiExpectation {
            gt: "GT-003",
            title: "创建项目与任务后可见，并可按标签筛选",
        },
        UiExpectation {
            gt: "GT-004",
            title: "空标题不会发出请求，表单给出可读原因",
        },
        UiExpectation {
            gt: "GT-005",
            title: "切换项目只显示该项目的任务",
        },
        UiExpectation {
            gt: "GT-006",
            title: "状态筛选只显示匹配的任务",
        },
        UiExpectation {
            gt: "GT-006b",
            title: "创建项目与任务后可见，并可按标签筛选",
        },
        UiExpectation {
            gt: "GT-007",
            title: "编辑任务的标题、负责人、优先级与截止日期后列表一致回读",
        },
        UiExpectation {
            gt: "GT-009",
            title: "完成任务记录完成时间，重新打开后清除",
        },
        UiExpectation {
            gt: "GT-011",
            title: "删除任务是逻辑删除：列表消失但服务端仍保留数据",
        },
        UiExpectation {
            gt: "GT-012",
            title: "含有效任务的项目不可删除，并显示服务端原因",
        },
    ]
}

/// 规范未定义 UI 口径的 GT：必须显式列出，不能默默当成已测。
///
/// GT-008（非法状态输入）与 GT-010（NotFound）是纯 API 语义：UI 只提供合法动作，
/// 没有可观察的错误输入入口（计划 §六只要求逐条有运行证据，未要求伪造 UI 口径）。
#[must_use]
pub fn gt_without_ui_criterion() -> Vec<&'static str> {
    vec!["GT-008", "GT-010"]
}

/// 逐条判定浏览器证据。
///
/// 判定对象是「规范定义的 UI 口径有没有真实浏览器回读证据」，而不是「Playwright 总共
/// 跑了多少条」：报告里没出现的标题算 `Missing`（被改名／被删／没跑）。
#[must_use]
pub fn adjudicate_ui(observations: &[UiObservation]) -> Vec<GtVerdict> {
    ui_matrix()
        .iter()
        .map(|row| {
            let hits: Vec<&UiObservation> = observations
                .iter()
                .filter(|obs| obs.title == row.title)
                .collect();
            let outcome = match hits.len() {
                0 => GtStatus::Missing,
                1 => match hits[0].status {
                    UiStatus::Passed => GtStatus::Passed,
                    // 失败／flaky／跳过都不是「UI 可回读」证据。
                    other => {
                        GtStatus::Mismatch(vec![format!("浏览器回读未通过（{}）", other.as_str())])
                    }
                },
                n => GtStatus::Mismatch(vec![format!(
                    "同一浏览器用例在报告里出现 {n} 次，报告可能被污染"
                )]),
            };
            GtVerdict {
                gt: row.gt.to_string(),
                test: row.title.to_string(),
                recorded_test: (!hits.is_empty()).then(|| row.title.to_string()),
                status: outcome,
            }
        })
        .collect()
}

/// 该 GT 的 UI 口径是否已被显式界定：要么在矩阵里要求浏览器回读，
/// 要么被列入无口径清单并给出理由。两者都不是时属于“判定不完整”，不能当作免测。
#[must_use]
pub fn ui_criterion_declared(gt: &str) -> bool {
    if ui_matrix().iter().any(|row| row.gt == gt) {
        return true;
    }
    // 列了无口径清单才是合法缺席；矩阵外又不在清单里的 GT 属于判定不完整。
    gt_without_ui_criterion().contains(&gt)
}

/// 把 API/DB 判定与 UI 判定合成台账上一行（两个维度都过才算过）。
///
/// 业务维度本身缺失时不得被 UI 证据“补”成通过；UI 缺失同样不得被 HTTP 状态码补上。
#[must_use]
pub fn combine(api: &[GtVerdict], ui: &[GtVerdict]) -> Vec<GtVerdict> {
    api.iter()
        .map(|row| match &row.status {
            GtStatus::Missing => GtVerdict {
                gt: row.gt.clone(),
                test: row.test.clone(),
                status: GtStatus::Missing,
                recorded_test: row.recorded_test.clone(),
            },
            other => {
                let mut problems: Vec<String> = match other {
                    GtStatus::Mismatch(items) => items.clone(),
                    _ => Vec::new(),
                };
                match ui.iter().find(|v| v.gt == row.gt) {
                    Some(ui_row) => match &ui_row.status {
                        GtStatus::Passed => {}
                        GtStatus::Missing => {
                            problems.push(format!("缺浏览器回读证据（用例 {}）", ui_row.test));
                        }
                        GtStatus::Mismatch(items) => {
                            problems.extend(items.iter().cloned());
                        }
                    },
                    None if ui_criterion_declared(&row.gt) => {}
                    None => problems.push(format!(
                        "{} 既未列入 UI 矩阵也未列入无口径清单，判定不完整",
                        row.gt
                    )),
                }
                GtVerdict {
                    gt: row.gt.clone(),
                    test: row.test.clone(),
                    status: if problems.is_empty() {
                        GtStatus::Passed
                    } else {
                        GtStatus::Mismatch(problems)
                    },
                    recorded_test: row.recorded_test.clone(),
                }
            }
        })
        .collect()
}

/// 逐条双维度表格（入证据：API/DB 与 UI 分开列，不揉成一个总数）。
#[must_use]
pub fn render_combined_table(api: &[GtVerdict], ui: &[GtVerdict]) -> String {
    let mut out =
        String::from("| GT | API/DB | UI 回读 | 综合 | 不符项 |\n|---|---|---|---|---|\n");
    for row in api {
        let ui_cell = match ui.iter().find(|v| v.gt == row.gt) {
            Some(v) => v.status.as_str().to_string(),
            None => "无 UI 口径".to_string(),
        };
        let problems: Vec<String> = match (&row.status, ui.iter().find(|v| v.gt == row.gt)) {
            (GtStatus::Mismatch(items), Some(v)) => {
                let mut merged = items.clone();
                if let GtStatus::Mismatch(ui_items) = &v.status {
                    merged.extend(ui_items.iter().cloned());
                }
                merged
            }
            (GtStatus::Missing, _) => vec!["无运行记录".to_string()],
            (GtStatus::Mismatch(items), None) => items.clone(),
            (GtStatus::Passed, Some(v)) => match &v.status {
                GtStatus::Missing => vec!["缺浏览器回读证据".to_string()],
                GtStatus::Mismatch(items) => items.clone(),
                GtStatus::Passed => Vec::new(),
            },
            (GtStatus::Passed, None) => Vec::new(),
        };
        let overall = if problems.is_empty() {
            GtStatus::Passed
        } else {
            GtStatus::Mismatch(problems.clone())
        };
        out.push_str(&format!(
            "| {} | {} | {ui_cell} | {} | {} |\n",
            row.gt,
            row.status.as_str(),
            overall.as_str(),
            if problems.is_empty() {
                "—".to_string()
            } else {
                problems.join("；")
            },
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// 造一份「全对」报告原文：逐条取矩阵期望值反向拼行。
    ///
    /// 注意它只用于**判定逻辑自身**的单测（证明判定不是恒真），不是 GT 通过证据——
    /// GT 通过证据只能来自生成工程的真实运行（见 `tests/functional_tests_gt.rs`）。
    fn all_pass_report() -> String {
        let mut lines = Vec::new();
        for row in gt_matrix() {
            let mut facts = serde_json::Map::new();
            for (key, value) in &row.expects {
                facts.insert((*key).to_string(), value.clone());
            }
            lines.push(
                json!({"gt": row.gt, "test": row.test, "observed": Value::Object(facts)})
                    .to_string(),
            );
        }
        lines.join("\n")
    }

    fn observed_of(text: &str) -> Observed {
        parse_report(text).unwrap_or_else(|issues| panic!("解析失败: {issues:?}"))
    }

    #[test]
    fn matrix_covers_gt_001_through_012() {
        let ids: Vec<&str> = gt_matrix().iter().map(|row| row.gt).collect();
        for index in 1..=12 {
            let expected = format!("GT-{index:03}");
            assert!(
                ids.contains(&expected.as_str()),
                "矩阵缺 {expected}：{ids:?}"
            );
        }
        assert_eq!(ids.len(), 13, "GT-001~012 加标签增量 GT-006b 共 13 条");
    }

    #[test]
    fn a_report_matching_the_matrix_passes_every_case() {
        let verdicts = adjudicate(&observed_of(&all_pass_report()));
        assert_eq!(verdicts.len(), 13);
        assert!(
            verdicts.iter().all(|v| v.status == GtStatus::Passed),
            "全符报告不得被判失败: {:?}",
            summary(&verdicts)
        );
        assert_eq!(summary(&verdicts)["all_passed"], json!(true));
    }

    #[test]
    fn an_empty_report_marks_every_case_not_executed() {
        let verdicts = adjudicate(&observed_of(""));
        assert_eq!(verdicts.len(), 13);
        assert!(
            verdicts.iter().all(|v| v.status == GtStatus::Missing),
            "一条都没跑时必须全部 NOT_EXECUTED"
        );
        assert_eq!(summary(&verdicts)["not_executed"], json!(13));
        assert_eq!(summary(&verdicts)["all_passed"], json!(false));
    }

    #[test]
    fn a_single_wrong_http_status_fails_only_that_case() {
        let text = all_pass_report().replace(
            &json!({"gt": "GT-010", "test": "gt_010_get_nonexistent_task", "observed": {
                "http_status": 404, "error_message_present": true
            }})
            .to_string(),
            &json!({"gt": "GT-010", "test": "gt_010_get_nonexistent_task", "observed": {
                "http_status": 200, "error_message_present": false
            }})
            .to_string(),
        );
        let verdicts = adjudicate(&observed_of(&text));
        let gt010 = verdicts.iter().find(|v| v.gt == "GT-010").unwrap();
        assert!(
            matches!(&gt010.status, GtStatus::Mismatch(problems) if problems.len() == 2),
            "NotFound 退化为成功空对象必须被抓出来: {:?}",
            gt010.status
        );
        let mut others = verdicts.iter().filter(|v| v.gt != "GT-010");
        assert!(others.all(|v| v.status == GtStatus::Passed));
        assert_eq!(summary(&verdicts)["all_passed"], json!(false));
    }

    #[test]
    fn a_physical_delete_instead_of_logical_delete_is_caught() {
        // GT-011 的规范要点是「原数据保留」：把 db_row_still_present 观测成 false 必须判失败。
        let text = all_pass_report().replace(
            "\"db_row_still_present\":true",
            "\"db_row_still_present\":false",
        );
        let verdicts = adjudicate(&observed_of(&text));
        let gt011 = verdicts.iter().find(|v| v.gt == "GT-011").unwrap();
        assert!(
            matches!(&gt011.status, GtStatus::Mismatch(problems)
                if problems.iter().any(|p| p.contains("db_row_still_present"))),
            "物理删除不得被判通过: {:?}",
            gt011.status
        );
    }

    #[test]
    fn a_missing_observation_key_is_a_mismatch_not_a_pass() {
        let row = gt_matrix().remove(0);
        let mut facts = serde_json::Map::new();
        for (key, value) in &row.expects {
            if *key != "db_project_count" {
                facts.insert((*key).to_string(), value.clone());
            }
        }
        let line =
            json!({"gt": row.gt, "test": row.test, "observed": Value::Object(facts)}).to_string();
        let verdicts = adjudicate(&observed_of(&line));
        let gt001 = verdicts.iter().find(|v| v.gt == "GT-001").unwrap();
        assert!(
            matches!(&gt001.status, GtStatus::Mismatch(problems)
                if problems.iter().any(|p| p.contains("缺观测键 db_project_count"))),
            "只报 HTTP 不报库内状态不得算满足「数据库可回读」: {:?}",
            gt001.status
        );
    }

    #[test]
    fn a_renamed_test_function_is_reported_as_drift() {
        let text = all_pass_report().replace("gt_003_create_task", "gt_003_create_task_v2");
        let verdicts = adjudicate(&observed_of(&text));
        let gt003 = verdicts.iter().find(|v| v.gt == "GT-003").unwrap();
        assert!(
            matches!(&gt003.status, GtStatus::Mismatch(problems)
                if problems.iter().any(|p| p.contains("测试名漂移"))),
            "{:?}",
            gt003.status
        );
    }

    #[test]
    fn malformed_and_duplicate_lines_are_refused_not_skipped() {
        let broken = format!("{}\nnot json at all", all_pass_report());
        let issues = parse_report(&broken).unwrap_err();
        assert!(
            matches!(&issues[..], [ReportIssue::MalformedLine { line: 14, .. }]),
            "坏行必须报错而不是静默跳过: {issues:?}"
        );
        let line = all_pass_report().lines().next().unwrap().to_string();
        let doubled = format!("{line}\n{line}");
        let issues = parse_report(&doubled).unwrap_err();
        assert!(
            matches!(&issues[..], [ReportIssue::Duplicate { gt } ] if gt == "GT-001"),
            "同一 GT 出现两次应视为污染: {issues:?}"
        );
    }

    #[test]
    fn an_unknown_gt_in_the_report_is_flagged() {
        let text = format!(
            "{}\n{}",
            all_pass_report(),
            json!({"gt": "GT-013", "test": "gt_013_extra", "observed": {}})
        );
        let verdicts = adjudicate(&observed_of(&text));
        let extra = verdicts.iter().find(|v| v.gt == "GT-013").unwrap();
        assert!(
            matches!(&extra.status, GtStatus::Mismatch(problems)
                if problems.iter().any(|p| p.contains("矩阵外"))),
            "未进矩阵的用例不得静默计入通过: {:?}",
            extra.status
        );
        assert_eq!(summary(&verdicts)["total"], json!(14));
        assert_eq!(summary(&verdicts)["all_passed"], json!(false));
    }

    #[test]
    fn the_table_renders_one_row_per_case() {
        let verdicts = adjudicate(&observed_of(""));
        let table = render_table(&verdicts);
        assert!(table.contains("| GT-012 |"), "{table}");
        assert_eq!(table.matches("NOT_EXECUTED").count(), 13);
    }

    /// 造一份 Playwright JSON 报告：`(标题, tests[].status)` 逐条拼 `suites`。
    fn playwright_report(specs: &[(&str, &str)]) -> String {
        let items: Vec<Value> = specs
            .iter()
            .map(|(title, status)| {
                json!({
                    "title": title,
                    "ok": *status == "expected",
                    "tests": [{
                        "projectName": "chromium",
                        "status": status,
                        "results": [{
                            "status": if *status == "expected" { "passed" } else { "failed" }
                        }]
                    }]
                })
            })
            .collect();
        json!({"suites": [{"title": "taskflow.spec.ts", "specs": items}], "stats": {}}).to_string()
    }

    fn ui_of(specs: &[(&str, &str)]) -> Vec<UiObservation> {
        parse_ui_report(&playwright_report(specs)).unwrap_or_else(|error| panic!("{error}"))
    }

    /// 生成工程 spec 模板里的全部用例标题（与 `ui_matrix()` 双向核对用）。
    fn spec_template() -> String {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/prototype/templates/tests/taskflow.spec.ts.j2"
        );
        std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("读不到浏览器用例模板 {path}: {error}"))
    }

    /// 反向门禁之一：UI 矩阵指向的用例必须在生成工程里真的存在，否则「UI 回读」是空的。
    #[test]
    fn ui_matrix_titles_exist_in_the_generated_spec_template() {
        let spec = spec_template();
        for row in ui_matrix() {
            let needle = format!("test('{}'", row.title);
            assert!(
                spec.contains(&needle),
                "UI 矩阵指向不存在的浏览器用例：{needle}"
            );
        }
    }

    /// 反向门禁之二：模板里的用例不得游离子体系——新增一条却未进矩阵会被发现。
    #[test]
    fn every_spec_template_title_is_mapped_or_dropped_deliberately() {
        let spec = spec_template();
        let mapped: Vec<&str> = ui_matrix().iter().map(|row| row.title).collect();
        let mut titles = Vec::new();
        let mut rest = spec.as_str();
        while let Some(index) = rest.find("test('") {
            let tail = &rest[index + "test('".len()..];
            let Some(end) = tail.find('\'') else { break };
            titles.push(tail[..end].to_string());
            rest = &tail[end..];
        }
        assert!(titles.len() >= 9, "模板里应至少扫到 9 条用例：{titles:?}");
        for title in &titles {
            assert!(
                mapped.iter().any(|m| m == title),
                "浏览器用例 {title:?} 未进 UI 矩阵，不得静默不计入证据"
            );
        }
    }

    #[test]
    fn every_gt_has_a_declared_ui_position() {
        for row in gt_matrix() {
            assert!(
                ui_criterion_declared(row.gt),
                "{} 既不在 UI 矩阵也不在无口径清单",
                row.gt
            );
        }
    }

    #[test]
    fn a_full_browser_report_passes_every_ui_row() {
        let titles: Vec<&str> = ui_matrix().iter().map(|row| row.title).collect();
        let unique: Vec<&str> = titles
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let specs: Vec<(&str, &str)> = unique.iter().map(|t| (*t, "expected")).collect();
        let verdicts = adjudicate_ui(&ui_of(&specs));
        assert_eq!(verdicts.len(), 11);
        assert!(
            verdicts.iter().all(|v| v.status == GtStatus::Passed),
            "全通过的浏览器报告不得被判失败: {:?}",
            render_table(&verdicts)
        );
    }

    #[test]
    fn a_missing_browser_case_is_not_executed() {
        let verdicts = adjudicate_ui(&ui_of(&[]));
        assert_eq!(verdicts.len(), 11);
        assert!(
            verdicts.iter().all(|v| v.status == GtStatus::Missing),
            "空浏览器报告必须全 NOT_EXECUTED，不能当没这个维度"
        );
    }

    #[test]
    fn a_flaky_browser_case_is_not_counted_as_readback() {
        let mut specs: Vec<(&str, &str)> = ui_matrix()
            .iter()
            .map(|row| (row.title, "expected"))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        for spec in &mut specs {
            if spec.0 == "创建项目与任务后可见，并可按标签筛选" {
                spec.1 = "flaky";
            }
        }
        let verdicts = adjudicate_ui(&ui_of(&specs));
        let flaky: Vec<&str> = verdicts
            .iter()
            .filter(|v| v.status != GtStatus::Passed)
            .map(|v| v.gt.as_str())
            .collect();
        assert_eq!(
            flaky,
            ["GT-001", "GT-003", "GT-006b"],
            "flaky 不得当作回读证据，且只影响共用该标题的 GT"
        );
    }

    #[test]
    fn a_skipped_browser_case_is_not_evidence() {
        let verdicts = adjudicate_ui(&ui_of(&[("状态筛选只显示匹配的任务", "skipped")]))
            .into_iter()
            .filter(|v| v.gt == "GT-006")
            .collect::<Vec<_>>();
        assert!(
            matches!(&verdicts[..], [one] if matches!(&one.status, GtStatus::Mismatch(items)
                if items.iter().any(|p| p.contains("SKIPPED")))),
            "跳过的浏览器用例不是 UI 证据: {verdicts:?}"
        );
    }

    #[test]
    fn a_renamed_browser_title_leaves_a_gap() {
        let specs: Vec<(String, &'static str)> = ui_matrix()
            .iter()
            .map(|row| {
                let title = if row.gt == "GT-011" {
                    format!("{} 改名", row.title)
                } else {
                    row.title.to_string()
                };
                (title, "expected")
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let owned: Vec<(&str, &str)> = specs.iter().map(|(t, s)| (t.as_str(), *s)).collect();
        let verdicts = adjudicate_ui(&ui_of(&owned));
        let gt011 = verdicts.iter().find(|v| v.gt == "GT-011").unwrap();
        assert_eq!(gt011.status, GtStatus::Missing, "改名得当成没测");
    }

    #[test]
    fn combining_requires_both_dimensions() {
        let api = adjudicate(&observed_of(&all_pass_report()));
        let no_ui = combine(&api, &adjudicate_ui(&ui_of(&[])));
        assert_eq!(
            no_ui
                .iter()
                .filter(|v| v.status == GtStatus::Passed)
                .count(),
            2,
            "API 全对但无浏览器证据时，只有无 UI 口径的 GT 能算过: {}",
            render_combined_table(&api, &adjudicate_ui(&ui_of(&[])))
        );

        let titles: Vec<(&str, &str)> = ui_matrix()
            .iter()
            .map(|row| (row.title, "expected"))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let ui = adjudicate_ui(&ui_of(&titles));
        let both = combine(&api, &ui);
        assert!(
            both.iter().all(|v| v.status == GtStatus::Passed),
            "两维齐备应全过: {}",
            render_combined_table(&api, &ui)
        );
        assert_eq!(summary(&both)["total"], json!(13));
    }

    #[test]
    fn a_business_gap_is_not_papered_over_by_ui_evidence() {
        // GT-001 业务事实缺失：浏览器再绿也不能补成通过。
        let text = all_pass_report().replace("\"gt\":\"GT-001\"", "\"gt\":\"GT-999\"");
        let api = adjudicate(&observed_of(&text));
        let titles: Vec<(&str, &str)> = ui_matrix()
            .iter()
            .map(|row| (row.title, "expected"))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let combined = combine(&api, &adjudicate_ui(&ui_of(&titles)));
        let gt001 = combined.iter().find(|v| v.gt == "GT-001").unwrap();
        assert_eq!(gt001.status, GtStatus::Missing, "UI 不能替代业务事实");
        assert_eq!(summary(&combined)["all_passed"], json!(false));
    }

    #[test]
    fn a_malformed_browser_report_is_refused_not_treated_as_empty() {
        let error = parse_ui_report("not json").unwrap_err();
        assert!(error.contains("JSON"), "{error}");
        let error = parse_ui_report("{}").unwrap_err();
        assert!(error.contains("suites"), "{error}");
    }
}
