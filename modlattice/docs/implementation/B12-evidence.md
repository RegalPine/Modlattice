# B12 证据（逐批追加，含实施项 1～9 对表节）

> **状态横幅（必读）**：B12 **未达 VERIFIED**，M8 **未达成**。判定依据是命令级实测而非措词：
> `python3 scripts/acceptance-manifest.py` → `总验收判定：BLOCKED`（退出码 2，`{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`），
> 其中 4 个 `external:true` 必需 job（`linux-sandbox`／`tauri-native-window`／`node22-browser-baseline`／`remote-ci`）
> 无任何真实 runner 记录。本文件已覆盖计划 §五 B12 第 0 项（治理对齐）与其后的 A4～A7、B12-T1／T2／T3／T3b、
> 阶段 2 的 C1／C2／C4／C5／C6／C7／C8／C9 与阶段 1 门禁变更单，共 33 个 `## ` 节（含本文件末节）；「九项对表」现仅
> **实施项 7（CI 按真实环境划分并真跑）** 判「未闭合（环境阻塞）」，其余已闭合或后半句已承接。
> **不得由本文件推断 B12 已验收，也不得据「批次已开始」推断外部维度已验。**

> **横幅措词订正（2026-12-23，就地加注，不回写判定）**：本横幅与标题在 HEAD `d905637`（2026-12-21，B12-0 当日）
> 原写「B12 证据（当前仅覆盖 B12-0 治理对齐）」与「B12 整批**未开始**……B12 主体……**均无证据**」。该措词已被后续
> 批次证伪：上述 `model-p3/C*` 与门禁变更单的取证节都在本文件里（15 个提交号逐个以 `git cat-file -e` 核实存在），
> 且 `docs/plans/Modlattice 分阶段实现计划.md:18` 早已写为「未达 VERIFIED，但已不再是『未开始』」——两处口径本就不一致。
> 此订正只拆**已不成立的旧说法**，**不构成任何翻绿**：`verdict=BLOCKED`、6 项 BLOCKED、撤横幅的前置（主计划阶段 4 合取支）
> 一字未改。现场与可复核命令见本文件末节「横幅措词订正的现场」。

## B12-0 范围与结论

- 目标：消除「治理文档与门禁预检」与真实交付状态的漂移——这类漂移会**同时掩盖已完成项与虚增缺口**。
- 基础 HEAD：`d905637`；取证时间 `2026-12-21T08:46:19Z`（macOS-26.7.3-arm64）。
- **结论**：四条漂移全部对齐，且对齐方式是**把预检指向既有的真实用例**，不是删校验让门禁变绿。
  `bash scripts/check.sh` 在对齐后仍六步全绿（见「门禁复跑」）。

## 四条漂移的逐处处置

| # | 计划 §五 B12 第 0 项登记的漂移 | 处置 | 落点 |
|---|---|---|---|
| 1 | `scripts/environment-check.py` 的 `remote_mcp_lifecycle` 写死 `NOT_EXECUTED`，而 B08 已有真实用例 `crates/modlattice-mcp/tests/remote_mcp_flow.rs` | 改为**真实执行**该测试二进制并按退出码报告：`cargo test --locked -p modlattice-mcp --test remote_mcp_flow`（`environment-check.py:58–65`）；cargo 类探测超时由 120s 提到 `CARGO_TIMEOUT = 900`，**超时仍判 FAILED**，不因慢而降级为跳过 | `modlattice/scripts/environment-check.py`；夹具 `scripts/tests/test_environment_check.py` 新增 `test_remote_mcp_lifecycle_runs_real_test_binary`（断言确实跑该二进制、命令前缀为 `["cargo","test","--locked","-p"]`）与 `test_remote_mcp_lifecycle_failure_is_not_downgraded`（用例失败必须拖总结果为 `FAILED`，不得当环境缺项 `BLOCKED` 忽略） |
| 2 | 同脚本 `tauri_native_window` 的原因写「B11 原生宿主尚未接入」，与 B11 已交付装配不符 | 状态**保持诚实 `NOT_EXECUTED`**，仅更正原因文本为「CLI 存在与 desktop feature 编译（见 `desktop-gate.py`）均不能证明真实窗口已启动／连接／操作／退出；需图形会话环境，本机未执行」。**没有**因为装配已交付就改判通过 | `environment-check.py:82–87` |
| 3 | `docs/implementation/B02-evidence.md` 的 PG 连库／TLS／池预检行仍参与环境总结果 BLOCKED 的构成 | 加「r2 现行更新（2026-12-21）」五条：PG 全栈整节、三条命令行与预检 PG 行**标为历史归档**，明确 **PG 不再参与环境总判定**；双锁计数改为现行 22／21／9；预检对账表三行改「（历史）→ 现行」写法。**正文历史事实未回写** | `modlattice/docs/implementation/B02-evidence.md` |
| 4 | `docs/reviews/Modlattice 质量整改进度.md` 写「B03～B12 仍待实施」并保留 PG 验收项，与 RISK-LEDGER §现行实施事实矛盾 | 在该节顶部插入「现行状态（2026-12-21 对齐）」小节（批次完成度／预检新构成／A 组未闭合缺口／证据文件状态），并把原两段显式降级为「历史段落（B02 期间事实，保留不回写）」；证据索引由单指 B02 改为指向批次证据全集 | `docs/reviews/Modlattice 质量整改进度.md` |

### 同批顺带对齐的两处同源漂移

- `docs/plans/Modlattice 分阶段实现计划.md` §现行完整 P0 收口进度：原句「各批必须有正反测试和回读，
  **当前均未完成**」已被后续交付推翻 → 改为批次现行状态表（B01～B09 已交付／B10 SUPERSEDED／
  B11 三切片已交付但整批未完成／B12 未开始），并把证据指向补建的索引文件。
- `docs/adr/RISK-LEDGER.md` §六：追加「2026-12-21 追加更正（B12-0）」引用块，说明
  「B10～B12 未完成」需按 r2 口径重读（B10 作废且不计入完成定义、残余转三条可执行缺口），
  并把该节末段「原生窗口及 Remote MCP 生命周期尚未实现，标 NOT_EXECUTED」更正为
  「Remote MCP 生命周期已由 B08 用例真实覆盖并 PASSED；PG 17 DSN 一项随存储收敛作废」；
  `B01-evidence.md`／`B03-evidence.md` 的补建事实同步登记。

## B01／B03 证据缺口的处置方式

计划 §四 批次表与 §五 B12 第 0 项都记了「B01／B03 无独立 `B{n}-evidence.md`」。本批**不新造证据**，
只补建可追溯索引，并在文件顶部把性质写清：

- `modlattice/docs/implementation/B01-evidence.md`：把止血五个面映射到现行落点与守它的用例，
  并附本索引写入时的真实复跑（`writer_fail_closed` **8 passed**、`test_evidence.py` **13** 个夹具用例、
  CI 无吞错项、REST 无 `NOT_IMPLEMENTED` 占位残留）。
- `modlattice/docs/implementation/B03-evidence.md`：把十项实施逐条映射（assembly／VerifiedIdentity／
  PermissionCheckPort 双闸／审批绑定／幂等九项比对／原子提交／内容先行／TenantId 归属），
  附今日复跑（runtime 三套件 **10 passed**、SQLite `execution_atomicity` **5 passed**、
  `modlattice-security` **47 passed**、`architecture` **34 passed**）。
  其中**跨租户幂等碰撞**一条按事实记为「部分」——逐路径越权负例门禁随 RLS 移除而缺失，转计划 §十一 A3 跟踪，
  不因其余条目全绿而宣称多租户隔离已达成。

## 门禁复跑（对齐后真实执行）

工作目录 `modlattice/`：

| 命令 | 实际结果 |
|---|---|
| `bash scripts/check.sh` | **退出 0**；fixtures（`scripts/tests` **Ran 40 tests / OK** ＋ `poc/scripts/tests` **Ran 14 tests / OK**）→ xref → fmt → Clippy `-D warnings`（desktop feature 门禁 **EXECUTED**）→ test → check → doc → deps 全绿 |
| 同次 `cargo test --workspace` 日志经 `scripts/evidence.py --f CI` | **2080 条用例，2079 passed / 0 failed**（1 ignored），`execution_id=EXEC-d905637-32889-084555`，写入 `CI-evidence.md` |
| `python3 scripts/environment-check.py` | 退出 **1**（总状态 **BLOCKED**）；`remote_mcp_lifecycle` = **PASSED**（真实执行 B08 用例，不再是 stub）；BLOCKED 构成仅 `node22`（本机 v24.13.0）＋ `linux_bwrap_namespace_mount`（非 Linux）＋ `tauri_native_window`（无图形会话），**不含 PG**；`recorded_at=2026-12-21T08:46:19Z`，`schema_version=1`，`scope=B02_environment_not_P0_acceptance` |
| `python3 -m unittest scripts.tests.test_environment_check` | **7 个夹具用例全过**（含本批新增 2 例） |

## 诚实边界

- 预检总结果**仍为 BLOCKED 且必须继续为 BLOCKED**：Linux bwrap 真隔离、Tauri 原生窗口、Node 22 属计划 §十一
  B 组环境阻塞，本机不具备条件时**不得降级为通过，也不得反复重跑冒充进度**。
- 环境预检的 scope 仍是 `B02_environment_not_P0_acceptance`：它证明环境可实施性，**不是** P0 验收。
- 本批未修改任何生产业务代码；改动面是 1 个门禁脚本 ＋ 1 个脚本夹具 ＋ 4 份治理文档 ＋ 2 份补建索引。
- 未提交、未推送、未设置 git remote、未部署外部服务，因此**不声称 GitHub Actions 运行过**；
  CI 证据仅为本地 `check.sh` 同次日志。
- B12 出口判据（计划 §五 B12 验收／§六 最终验收矩阵）未评估：本文件只对第 0 项负责。

## 追加（2026-12-21，计划 §十一 A4）：B12-3 GT 真实化——平台侧改消费生成工程运行事实

### 本批结论

计划 §五 B12 实施项 3 与 §六「GT 现状（r2）」要求的对象**已改造完成**：
`examples/taskflow/tests/functional_tests_gt.rs` 不再对渲染产物做 `contains("400") || contains("empty")`
之类的恒真字符串检查，而是消费生成工程**真实跑出来的观测事实**（HTTP 响应码 ＋ 库内状态 ＋ 浏览器回读），
由平台侧独立判定 13 条 GT。本批只闭合 B12-3 一项，**不宣告 B12 整体完成**（剩余项见「诚实边界」）。

### 环境

- 工作目录 `modlattice/`；HEAD `d905637`；工具链 cargo/rustc 1.99.1；host `aarch64-apple-darwin`。
- Node v24.13.0 ＋ `@playwright/test` 1.49.1 ＋ 完整 Chromium（`~/Library/Caches/ms-playwright/chromium-1255`），
  因此浏览器维度本机**可真跑**，不属环境阻塞项。
- 取证目录 `.verify-taskflow/`（已 gitignore）：渲染产物 `gt-a4d/`（首轮）与 `gt-a4e/`（模板修正后的干净复跑）、
  判定落盘 `gt-a4-evidence/`、变异反证 `gt-a4-mutated/`、日志 `gt-a4-real{,2,3,4,5,6,7,8}.log`／
  `gt-a4-mutationA-C.log`（real4～real7 是 RED，成因见 §A4-7）。

### A4-1 为什么必须是「生成工程写事实、平台读文件」这个形状

两条硬约束决定了形状，不是随意设计：

1. **Worker 证据不含正文**：`modlattice_runtime::worker::BuildTestEvidence.stdout` 是
   `OutputSlice{digest, captured_bytes, total_bytes, truncated}`，只有摘要与截断标记。
   逐条 libtest／Playwright 用例名无法从受控执行证据里解析出来，所以运行事实必须由**被测工程自己落盘**。
2. **示例工程依赖白名单**：`scripts/deps-check.py` 把 taskflow 的第三方依赖限为
   `serde/serde_json/thiserror/tempfile`，而 `rusqlite/reqwest/axum/tokio` 属 `infrastructure_sdks`。
   故平台侧**不得**直连生成工程 SQLite、也**不得**自己发 HTTP 复刻一遍业务断言
   （计划 §五 B12 实施项 3 同时要求「平台生成链与生成工程业务测试分开记录」）。

落法：生成工程把**观测值**（不是期望值）以 JSONL 写到 `TASKFLOW_GT_REPORT`；平台把**期望值**
手抄计划 §六 的 GT 表独立比对。断言失败 ⇒ `panic` ⇒ 该行不写出 ⇒ 平台看到 `NOT_EXECUTED`
而非假通过。

### A4-2 落点（逐文件）

| 文件 | 改动 | 事实来源 |
|---|---|---|
| `examples/taskflow/prototype/templates/tests/functional_test.rs.j2` | 全量重写：新增 `record(gt, test, observed)` 与 `create_project/new_project/create_task/new_task/get_json/patch_json` 原语（返回**真实状态码**），13 例改为「捕获观测 → 断言 → 写出观测」 | 渲染后 `tests/functional.rs` 真跑 |
| `examples/taskflow/src/e2e/gt_report.rs`（新，1170 行含测试） | 平台侧判定：`parse_report`／`adjudicate`／`summary`／`render_table` ＋ UI 侧 `parse_ui_report`／`ui_matrix`／`adjudicate_ui`／`combine`／`render_combined_table` ＋ 13 条判定矩阵 ＋ 21 个 hermetic 单测 | 期望值逐条手抄计划 §六 |
| `examples/taskflow/src/e2e/phase5_verification.rs` | 真跑入口 `run_functional_suite`／`run_browser_suite`／`browser_suite_available` ＋ `RealRunEvidence`（Worker 持久化事实 ＋ 报告原文）；`EnvPolicy` **只**额外放开 `TASKFLOW_GT_REPORT`／`PLAYWRIGHT_JSON_OUTPUT_NAME`（＋ `TMPDIR/SHELL/NODE_OPTIONS`），`run_program` 抽取复用 | 受控 Worker 真实退出码 |
| `examples/taskflow/tests/functional_tests_gt.rs` | 旧 13 例 `contains` 全删 → 7 例：4 例结构/漂移门禁 ＋ 1 例 NOT_EXECUTED 口径 ＋ 2 例环境门控真跑 | 见下「判定口径」 |
| `prototype/templates/tests/taskflow.spec.ts.j2` | 浏览器套件 5 例 → **9 例**：补 `空项目名称不会新增项目`（GT-002）、`切换项目只显示该项目的任务`（GT-005）、`状态筛选只显示匹配的任务`（GT-006）、`编辑任务的标题、负责人、优先级与截止日期后列表一致回读`（GT-007）；新增 `clearFilters()` 防共用库残留筛选带偏 | 真实 Chromium 运行 |
| `prototype/templates/frontend/TaskList.tsx.j2` | 编辑按钮补 `data-testid="edit-task"`（原按钮无可稳定定位的标识，GT-007 的 UI 口径此前**不可测**） | 同上 |

### A4-3 判定口径（矩阵 ＋ 双向漂移门禁）

- 期望键与观测键**一一对应**且来源独立：如 GT-011 要求
  `http_delete_status=204 / http_get_after_delete_status=404 / list_count_after_delete=0 /
  db_row_still_present=true / db_deleted_at_set=true`（规范要点是「原数据保留」，只报 HTTP 204 不算过）。
- `parse_report` fail-closed：坏行报错并带行号，同一 GT 重复出现判 `Duplicate`，空文本合法（交 `adjudicate` 判 MISSING）。
- `adjudicate` 同时核对**测试函数名**：矩阵与生成工程改名即 `测试名漂移`；报告出现矩阵外编号单独挂一条 FAILED
  「不得计入 GT 统计」，防新用例静默混进总数。
- UI 侧 `skipped`／`flaky` 一律**不算**「UI 可回读」证据；标题被改名 ⇒ 该 GT 的 UI 行 `NOT_EXECUTED`。
- `combine` 两维都要过：业务事实缺失时浏览器再绿也补不成通过，反之亦然。
- 三条双向门禁（每次渲染产物都跑）：`record("GT-0NN")` 集合 == 矩阵编号集合（且无重复写出）、
  渲染出的 `fn gt_*` 名集合 == 矩阵 `test` 集合、渲染出的 `test('…')` 标题集合 == `ui_matrix()` 标题集合；
  另加一条「矩阵每个期望键都能在渲染产物里找到」，防「只报 HTTP 不报库内状态」蒙过去。

### A4-4 逐条运行证据（真跑，非台账推断）

受控 Worker 事实（`gt-a4-evidence/gt-verdict-*.json`）：

| 步骤 | execution_id | 退出码 | 耗时 | stdout digest |
|---|---|---|---|---|
| 业务套件（临时目录从零渲染＋构建） | `EXEC-GT-REAL:gt-functional` | **0** | 21812 ms | `9f7492cf5a168a73` |
| 业务套件（与 UI 同批） | `EXEC-GT-UI:gt-functional` | **0** | 318 ms | — |
| 浏览器套件（真实 Chromium） | `EXEC-GT-UI:gt-browser` | **0** | 7184 ms | `a0ae0b517e03cbbe` |

生成工程写出的 13 行观测事实（`TASKFLOW_GT_REPORT` 原文，平台逐键比对后判 13/13 PASSED）：

> 下表是首轮取证（real3）的值；模板修好后的复跑（real8）重新写出了同一结论（13 行观测、
> 业务退出码 0／24285 ms、浏览器退出码 0／14107 ms、`stats.expected=9`），具体摘要与时间见 §A4-7。

| GT | 用例 | 真实观测值 |
|---|---|---|
| GT-001 | `gt_001_create_project` | `http_create_status=201`、`http_readback_status=200`、`readback_name=测试项目`、**`db_project_count=1`** |
| GT-002 | `gt_002_empty_project_name_rejected` | `http_create_status=400`、`error_body_present=true`、**`db_project_count=0`** |
| GT-003 | `gt_003_create_task` | `201`、`task_project_matches=true`、`task_status=TODO`、`task_priority=MEDIUM`、**`db_task_count=1`** |
| GT-004 | `gt_004_empty_task_title_rejected` | `400`、**`db_task_count=0`** |
| GT-005 | `gt_005_list_project_tasks_scoped_by_project` | `200`、`list_count=2`、`all_belong_to_project=true` |
| GT-006 | `gt_006_filter_by_status` | `filter_todo_http_status=200`、`filter_todo_count=1`、`filter_todo_first_title=待办`、`http_invalid_filter_status=400` |
| GT-006b | `gt_006b_filter_by_tag` | `200`、**`normalized_tags=["ui","urgent"]`**、`tag_filter_count=1`、`tag_filter_first_task_is_tagged=true` |
| GT-007 | `gt_007_update_task` | `200`、`title_after=新标题`、`assignee_after=张三`、`priority_after=HIGH`、`due_date_after=2020-01-05`、`http_invalid_due_status=400` |
| GT-008 | `gt_008_change_task_status` | 合法迁移 `200`→`status_after_legal=IN_PROGRESS`；非法输入 `400` 且 `status_after_illegal=IN_PROGRESS`（状态未被改写） |
| GT-009 | `gt_009_complete_and_reopen_task` | `completed_at_null_before=true`、`status_after_done=DONE`、`completed_at_present=true`、`completed_at_null_after_reopen=true` |
| GT-010 | `gt_010_get_nonexistent_task` | `http_status=404`、`error_message_present=true`（未退化为成功空对象） |
| GT-011 | `gt_011_delete_task_is_logical` | `204`、删后读 `404`、`list_count_after_delete=0`、**`db_row_still_present=true`**、**`db_deleted_at_set=true`** |
| GT-012 | `gt_012_delete_nonempty_project_rejected` | 有有效任务 `409`，任务清完 `204` |

双维度综合台账（`render_combined_table` 原文，13/13 综合 PASSED）：

| GT | API/DB | UI 回读 | 综合 | 不符项 |
|---|---|---|---|---|
| GT-001 | PASSED | PASSED | PASSED | — |
| GT-002 | PASSED | PASSED | PASSED | — |
| GT-003 | PASSED | PASSED | PASSED | — |
| GT-004 | PASSED | PASSED | PASSED | — |
| GT-005 | PASSED | PASSED | PASSED | — |
| GT-006 | PASSED | PASSED | PASSED | — |
| GT-006b | PASSED | PASSED | PASSED | — |
| GT-007 | PASSED | PASSED | PASSED | — |
| GT-008 | PASSED | 无 UI 口径 | PASSED | — |
| GT-009 | PASSED | PASSED | PASSED | — |
| GT-010 | PASSED | 无 UI 口径 | PASSED | — |
| GT-011 | PASSED | PASSED | PASSED | — |
| GT-012 | PASSED | PASSED | PASSED | — |

浏览器侧独立交叉核对（不经平台、同工程同配置直跑）：
`PLAYWRIGHT_JSON_OUTPUT_NAME=/tmp/pw-direct.json npx playwright test --reporter=json` →
**9 passed（25.8 s）**，`stats={expected:9, skipped:0, unexpected:0, flaky:0}`，`PW_EXIT=0`。

### A4-5 变异反证（证明门禁会咬人，共 4 次）

| 变异 | 手法 | 期望的红灯 | 实际结果 |
|---|---|---|---|
| A | 渲染模板里 `record("GT-007"` → `record("GT-7"`（断言不动，事实落到矩阵外） | 结构门禁 ＋ 判定都应红 | `generated_suite_declares_an_observation_for_every_matrix_case` **FAILED**（left 含 `GT-7`、缺 `GT-007`）；真跑判定 `total=14, passed=11, failed=2, not_executed=1`：`GT-007 NOT_EXECUTED「报告无该 GT 的运行记录」` ＋ `GT-7 FAILED「矩阵外 GT 编号…不得计入 GT 统计」` |
| B | 浏览器用例标题 `状态筛选只显示匹配的任务` → 加 ` v2` | UI 对口三条全红 | `generated_ui_suite_titles_match_the_ui_matrix_both_directions` **FAILED**、lib `every_spec_template_title_is_mapped_or_dropped_deliberately` **FAILED**、`ui_matrix_titles_exist_in_the_generated_spec_template` **FAILED**（needle 带右引号，前缀匹配蒙不过去） |
| C | 平台矩阵把 GT-002 期望 `400` 改成 `422`（期望值不再等于规范） | 真跑必须判该条失败 | 真跑输出 `GT-002 FAILED｜观测值不符：http_create_status = 400，规范要求 422`——**只错那一条**，其余 12 条不受影响，证明期望值不是从报告反推的 |
| D | 判定逻辑自身的反向夹具（`gt_report` 单测） | 矩阵不得是恒真 | 空报告 ⇒ 13 条 NOT_EXECUTED；GT-010 观测成 `200` ⇒ 只失败该条且 `problems.len()==2`；GT-011 `db_row_still_present=false`（物理删除）⇒ 被抓；缺观测键 ⇒ 判 MISMATCH 而非通过；改函数名 ⇒ 测试名漂移；坏行 ⇒ `MalformedLine{line:14}` 不静默跳过；重复行 ⇒ `Duplicate{GT-001}`；矩阵外编号 ⇒ 标 FAILED 且 `all_passed=false` |

变异 A/C 恢复后重跑真跑用例：`7 passed / 0 failed`；变异 B 恢复后：lib `21 passed`、集成 `7 passed`。

### A4-6 门禁复跑

工作目录 `modlattice/`：

| 命令 | 实际结果 |
|---|---|
| `bash scripts/check.sh` | **退出 0**，六步全走完（日志行 30 `1/6 fmt` → 34 `2/6 clippy` → 61 `3/6 test` → 3184 `4/6 check` → 3190 `5/6 doc` → 3387 `6/6 deps`）；开头痛跑 fixtures：`scripts/tests` **Ran 40 tests / OK** ＋ `poc/scripts/tests` **Ran 14 tests / OK**。**模板修好后又重跑了一次**（`/tmp/a4-check2.log`）：同样 **CHECK_EXIT=0**，158 行 `test result: ok`、无 FAILED |
| 同次 `scripts/evidence.py --f CI` | 末轮（即模板修正后那次）`CI-evidence.md`：`execution_id=EXEC-d905637-56608-124717`、`worktree_digest=5d8cfe9e0890a0c9…`、全 workspace **2125 passed / 0 failed**、`taskflow` **196 / 196 PASSED**，时间戳 `2026-12-21T12:47:17Z`；上一轮（修复前）为 `EXEC-d905637-26172-123304`（2080 → 2125，本批 ＋45），`functional_tests_gt` 套件的 **7 例逐条登记 OK** |
| `cargo test -p taskflow --lib gt_report` | **21 passed / 0 failed**（0.03 s） |
| `cargo test -p taskflow --test functional_tests_gt`（**不开**环境开关） | **7 passed / 0 failed**（0.59 s）：只跑结构对口与 NOT_EXECUTED 口径，**不产出任何 GT 通过结论** |
| `MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_TASKFLOW_REAL_UI=1 … cargo test -p taskflow --test functional_tests_gt` | 本轮真跑成功的一次（日志 `.verify-taskflow/gt-a4-real3.log`）：**7 passed / 31.78 s / EXIT=0**，两份取证件落 `gt-a4-evidence/` |

### A4-7 修复后的全绿复跑（四次 RED 后才取到，过程全录）

模板修好（去掉自比竞态）后我连跑了五次复跑：前四次 **均为 RED**，成因各不相同且都已查明：

| 复跑 | 结果 | 根因 | 定性 |
|---|---|---|---|
| real4 | `gt_browser_readback` **FAILED** | 我把 `MODLATTICE_TASKFLOW_GT_GEN_DIR` 传成了父目录 `gt-a4d`，而 `phase4_generation::execute()` 只会渲染到 `<数据目录>/generated-taskflow` | **门禁按设计咬人**：断言 `渲染结果与 {GEN_DIR} 指向不一致：生成链不可信，不得拿该目录交差` 当场 RED，没拿旧目录交差 |
| real5 | `gt_browser_readback` **FAILED**（`stats={expected:8, unexpected:1}`） | 生成用例 `空项目名称不会新增项目` 写了 `await expect(rows).toHaveCount(await rows.count())`：拿瞬时计数自比，基准行未渲染完就取数 ⇒ 竞态 | **真实缺陷**（旧的模板字面量断言发现不了），已改为先等基准行可见再取行数 |
| real6 | 两个真跑用例均 **FAILED** | `phase4_generation::execute()` 传空 `trusted_digests`，新渲染内容与磁盘旧产物不同时，`ArtifactWriter` 的 Generated 分支按 fail-closed 拒覆盖（`旧摘要与磁盘现状不符，疑似被外部编辑，保留现场`） | **设计如此**（B11 定的“旧摘要绝不能取自磁盘”）：取证必须用干净目录，不能复用已有产物的目录 |
| real7 ＋ 单例复跑 | `gt_real_run` 与 `gt_browser_readback` **FAILED** | **本机磁盘写满**：`df` 显示 `/System/Volumes/Data` 可用 **238 MiB（100% 已用）**；panic 为 `Os { code: 28, kind: StorageFull }`，内层 `cargo test` 因此退 101、观测报告为空 ⇒ 13 条 `NOT_EXECUTED` | **环境阻塞而非代码失败**：当时不得引用 real3 的绿冒充修复后的绿 |
| **real8（释放磁盘后）** | **7 passed / 24.96 s / EXIT=0**（日志 `.verify-taskflow/gt-a4-real8.log`） | 经用户授权对 `.verify-taskflow/` 下历史生成工程跑 `cargo clean --manifest-path`（**只删 cargo 可再生 target**，保留 `gen9` 的 `node_modules` 与 `gt-a4e` 热缓存），可用空间从 232 MiB → **8030 MiB** | **修复后的双维度全绿已立住**，取证目录 `gt-a4-evidence/`（20:44 重写） |

real8 本轮事实（均从取证件直读，非引用旧值）：

- 业务维度 `gt-verdict-functional.json`：`execution_id=EXEC-GT-REAL:gt-functional`，`cargo test --offline --test functional -- --test-threads=1`
  真实退出码 **0**／24285 ms，stdout 摘要 `182853a2f82db353…`、stderr `d8a051797a4d9d94…`，观测报告 **13 行**，
  `summary={total:13, passed:13, failed:0, not_executed:0, all_passed:true}`。
- 双维度 `gt-verdict-combined.json`：业务 `EXEC-GT-UI` 退出 0；浏览器 `EXEC-GT-UI:gt-browser`（`npx playwright test
  --reporter=json`）退出 **0**／14107 ms，stdout 摘要 `4ab8ea79ef6f42a3…`；Playwright `stats={expected:9, skipped:0,
  unexpected:0, flaky:0}`（12.4 s）；综合台账 **13/13 PASSED**（GT-008／GT-010 的 UI 列仍标「无 UI 口径」）。
- 两次取证之间未改平台侧代码：只改了生成模板 `tests/taskflow.spec.ts.j2` 的一处断言写法（先等基准行可见再取行数）。

处置：本轮已把「待补取证」补成实跑事实，而不是删掉开关或降级为 `ignored` 后判过。本批结论构成：
结构/口径双向门禁全绿 ＋ 平台侧判定 21 例单测全绿 ＋ real3／real8 两次逐条运行证据（含双维度 13/13）
＋ 上述四次 RED 的成因与回归行为（它们本身就是“门禁会咬人”的额外证据）。

## A4 诚实边界

- **默认核心门禁不做真跑**：不开 `MODLATTICE_TASKFLOW_REAL_BUILD`／`_REAL_UI` 时只跑 4 例结构/双向漂移门禁
  ＋ 1 例 NOT_EXECUTED 口径；“13/13 PASSED”只在带环境开关的真跑日志与取证件里成立。
- **真跑依赖本机磁盘余量**：本批 real7 因 ENOSPC（可用 238 MiB）假红——表现为内层 `cargo test` 退 101
  ＋ 报告空⇒平台判 13 条 NOT_EXECUTED（fail-closed 而非假通过）；清理可再生 target 后的 real8 才取到全绿，
  阐明该维度对环境的依赖强度远高于 Rust 侧门禁。
- **取证产物不入库**：`.verify-taskflow/` 已被根 `.gitignore` 排除，判定 JSON（`gt-verdict-functional.json` /
  `gt-verdict-combined.json`）与渲染工程都是本机现场，不是可交接制品；他人拉仓后无法直接复现该结果。
- **UI 口径只覆盖 11/13**：GT-008（非法状态输入）与 GT-010（NotFound）是纯 API 语义，在
  `gt_without_ui_criterion()` 里**显式列出**而非默默免测；既不在 UI 矩阵又不在该清单的 GT 会被
  `combine()` 判为“判定不完整”，因此本批不存在“靠缺口径抬高通过率”的通道。
- **浏览器环境不是零配置可复现**：靠符号链接复用 `gen9` 的 `node_modules` ＋本机 `chromium-1255`，
  且 `playwright.config.ts` 的 `reuseExistingServer: true` 意味着服务复用可影响结果；预检的 Node 项仍因
  本机 v24.13.0 非 22 判 BLOCKED，因此 UI 维度不得读作“CI 可复现的端到端验收”。
- **执行链仍未合流**：Playwright 与 `cargo test` 虽经 `LocalWorker` 受控执行（命令白名单、禁 shell 拼接、
  env 剔离密钥、超时/取消整进程组回收），但只落取证件，**未接入 GP-E14～E16 的 Build/Test 证据链与 GT
  事件链**，平台侧仍看不到逐条 GT 事件。
- **本批只闭合 B12 实施项 3**：不推进 B12 VERIFIED，不对 §六 最终验收矩阵下结论；无 git remote／未部署
  外部服务，因此不声称 GitHub Actions 运行过，CI 证据仅为同次 `check.sh` 本地日志。

## 追加（2026-12-21，计划 §十一 A5）：前端四步接入 LocalWorker 受控执行 ＋ 旧摘要改由平台 Journal 承载

### 本批结论

出口判据两项均已立住：**VERIFIED 同时覆盖后端 cargo 与前端 typecheck／vitest／build／playwright**
（`verify_generated_project` 全维度入口，六类真实退出码（后端 build／test ＋ 前端四步）全 0），**旧摘要来源为平台持久 Journal**
（`<数据目录>/.modlattice/generation-journal.jsonl` 主记录 ＋ SQLite `generation_records` 索引，
驱动侧 `.render-record.json` 摘要通道退役）。取证目录已按 B11 §1 纪律移到**任何 cargo workspace 之外**
（仓库根 `.verify-taskflow/`）；现场件：`a5-evidence/{journal-facts.txt,journal-first.log,journal-reuse.log,conflict.log,
nojournal.log,restore.log,frontend-steps.json,frontend-mutant.json,frontend-full.json,frontend-full-baseline.json,
frontend-playwright-report.json,all-in-one-real.log,probe-summary.log}`。

### A5-1 落点（逐文件）

| 文件 | 改动 | 承担的事实 |
|---|---|---|
| `src/e2e/phase4_generation.rs` | 生成结果逐文件摘要追写平台 `GenerationJournal`（JSONL 主记录）＋ `generation_records` DB 索引；`regenerate_from_journal` 的旧摘要**只**从主记录回读 | 摘要来源可持久、可回读、可复核；不再是驱动侧一个可随手删改的 JSON |
| 同上（tests 模块） | 双向变异反证 2 例 ＋ 结构门禁 `phase4_driver_side_render_record_is_fully_retired` | 证明判定读的是主记录而非磁盘字节，且旧通道无残留 |
| `src/e2e/phase5_verification.rs` | `FRONTEND_STEPS` 四步经 `LocalWorker` 受控执行；`frontend_prerequisites` 点名缺项；`install_frontend_dependencies` 把 `npm install` 也纳入受控；`verify_generated_project` 全维度入口 | VERIFIED 的依据是真实退出码，缺前置时诚实拒绝而不是降级放行 |
| `src/bin/taskflow-render.rs` | 打印 Journal 落点与本轮／累计登记数、DB 索引状态 | 外部取证有可复现入口，不靠测试内临时目录 |
| `src/e2e/mod.rs` | GP-E13 证据体改为 `{artifacts, journal}` | 产物清单与摘要主记录落在同一条既有证据 ID 上，**18 类基线不扩容** |
| `tests/phase5_frontend_dimension.rs`（新建） | 3 例 hermetic 生成链前置 ＋ 3 例环境门控真跑 | 「平台该产出的」与「环境该具备的」分面；真跑层逐步留退出码 |

### A5-2 Journal 侧逐条真跑事实（目录 `.verify-taskflow/a5-j2`，21:26）

| 步骤 | 真实退出码 | 观测事实 |
|---|---|---|
| A) 首轮渲染 | **0** | 26 产物；本轮登记 26／累计 26／journal_digest `54212d9923f771bd…`／回读 26 路径／`db_indexed=true` |
| B) `--reuse` | **0** | 累计 **52** 行，`result` 分类 = 26 `CREATED` ＋ 26 `UPDATED`；两个 `operation_id` 各 26 行；两轮 `README.md` 摘要同为 `0f9c81e20b6e…`（与 B11-evidence gen9／gen10 记的 README 摘要一致 ⇒ 模板未漂移） |
| B) DB 索引回读 | **0** | `sqlite3 repo.db` → 2 行 `generation_records`：同一 `project_id`、`success=1`、`journal_ref=.modlattice/generation-journal.jsonl`、`written_paths` 各 26 项（含 `README.md`） |
| C) 产物被外部编辑后 `--reuse` | **1** | `ArtifactWriter: 旧摘要与磁盘现状不符，疑似被外部编辑，保留现场`；用户字节存活；**Journal 仍 52 行 ⇒ 失败轮次不登记** |
| D) 删掉主记录后 `--reuse` | **1** | `平台 Journal 不存在：…/a5-j2/.modlattice/generation-journal.jsonl`；产物目录与 DB 未被删（无静默回退到磁盘摘要） |
| E) 主记录回填后 `--reuse` | **1** | 同一份磁盘现状下仍拦住被改过的 `README.md` ⇒ 判定读的是主记录，不是磁盘 |

### A5-3 前端维度逐条真跑事实（目录 `.verify-taskflow/a5-frontend`，node v24.13.0／npm 11.6.2）

清跑 `EXEC-A5-REAL`（`frontend-steps.json`，`all_succeeded=true`，`ui_report_present=true`）：

| 步骤 | 命令 | 真实退出码 | 耗时 | stdout 摘要 |
|---|---|---|---|---|
| frontend-typecheck | `npx tsc --noEmit` | **0** | 1022 ms | `e3b0c44298fc1c14…`（0 B，成功即空输出） |
| frontend-unit | `npx vitest run` | **0** | 1140 ms | `9c5b429440b43c97…`（390 B） |
| frontend-build | `npx vite build` | **0** | 561 ms | `a8a784629923f854…`（328 B） |
| frontend-e2e | `npx playwright test --reporter=json` | **0** | 6897 ms | `8a59b9e9da9b74c0…`（1052 B）；Playwright 1.49.1 报告 `stats={expected:9, skipped:0, unexpected:0, flaky:0}`／6364 ms |

上表逐字段直读最后一轮（21:32，`--test-threads=1`，`all-in-one-real.log`）的 `frontend-steps.json`；此前
三轮（21:27 三个用例各自 `--exact` 单跑、见 `probe-summary.log`；21:28 单例复跑取回写报告；
21:31 默认并发）**均 `all_succeeded=true`**。退出码四轮稳定，但 **stdout 摘要会变**——
vitest／Playwright 把耗时打进了输出，因此可复核的是退出码与用例条数，不是文本摘要常量。

全维度入口 `EXEC-A5-FULL`（`frontend-full.json` ＋ `frontend-full-baseline.json`）：
`status=VERIFIED`、`verified_scope=backend-cargo-and-frontend`、`build_exit_code=0`、`test_exit_code=0`、
`elapsed_ms=10046`；Project Baseline 候选自报 `kind=project-baseline-candidate`、
`frozen_only_after_verified=true`，内容含 `verified_scope`、`build_test_results_digest`
（`build_stdout e3b0c442…`／`build_stderr 19eafe80…`／`test_stdout 39f71689…`）＋
`frontend_stdout_digests` 四条逐步摘要（`e3b0c442…／ab8ddc0a…／47cb2fbb…／cd47cbe3…`）。后端单维度入口
`verify_project` 仍保留，但报告自标 `verified_scope=backend-cargo-only`，避免把半维度读成全维度。

### A5-4 变异反证（证明判定读运行结果而非文件存在）

- **前端维度**：向 `frontend/src/a5_mutation_probe.ts` 注入 `export const broken: number = "not a number";`
  → `EXEC-A5-MUTANT` 的 `frontend-typecheck` 真实退出码 **2**（1020 ms／stdout 96 B，摘要 `a674f800b913678a…`），
  `all_succeeded` 由 `true` 翻为 **false**，而另外三步仍为 0（判定按步骤而非一刀切）；注入文件由
  `InjectedProbe` 在离开作用域时删除并断言不残留。
- **Journal 侧双向反证**（`phase4_generation` 单测）：方向一改磁盘＋Journal 不动 → 拦；方向二把主记录那行
  追认成磁盘现状 → 同一份磁盘字节下判定翻转 → 证伪「旧摘要取自磁盘」。
  此处有一次**认知修正**：首版单向用例（只篡改／删除主记录）竟然 regenerate 成功——回 `modlattice-generation`
  `writer/mod.rs` 查明 `SafeUpdate` 在「渲染结果与磁盘现状相同」时直接返回 `Unchanged`、**根本不看旧摘要**，
  这是设计而非漏检；任何「篡改旧摘要」类反证都必须先造出真实内容变化。
- **结构门禁**：`phase4_driver_side_render_record_is_fully_retired` 扫 bin／mod／incremental 的**非注释行**，
  确保 `.render-record.json` 没有第二条读写通道（注释点名退役文件是防人退回去，不算通道）。

### A5-5 门禁复跑

| 命令 | 结果 |
|---|---|
| `bash scripts/check.sh` | **CHECK_EXIT=0**：六步全绿（fmt／clippy／test／check／doc／deps ＋ fixtures／xref），159 套件 `test result: ok`，**2177 passed / 0 failed / 1 ignored**，`execution_id=EXEC-5cbfd3a-12899-134050`（本批连跑两次均绿，第二次在文档追写之后） |
| `python3 ../poc/scripts/xref-check.py` | XREF_EXIT=0：四向交叉引用可解析（仅 ADR-023／024 的 `commit_id` 待回填提示） |
| `cargo test -p taskflow --lib` | **102 passed / 0 failed** |
| `cargo test -p taskflow --test phase5_frontend_dimension`（**不开**开关） | **6 passed**（3 例 hermetic ＋ 3 例门控 early-return 打印「不产出结论」，0.43 s）：**默认核心门禁不产出前端通过结论** |
| 同文件＋`MODLATTICE_TASKFLOW_REAL_FRONTEND=1 --test-threads=1` | **6 passed / 29.85 s / EXIT=0**（`all-in-one-real.log`）：四步与全维度真跑全绿 |
| `cargo test -p taskflow --test e2e_golden_project` | **9 passed / 0 failed** |
| `cargo test -p taskflow --test functional_tests_gt` | **7 passed / 0 failed** |
| `cargo clippy -p taskflow --all-targets --all-features -- -D warnings` | **CLIPPY_EXIT=0** |

### A5-6 本批过程中的三次 RED（成因与处置，均未删校验）

| RED | 现象 | 根因 | 定性 |
|---|---|---|---|
| 新增 `collect("GP-E13-journal", …)` 后 `e2e_golden_project` 3 例失败 | phase5 变 `NOT_EXECUTED`、`evidence_count 13≠10`、GP-E17 缺失 | `evidence.rs::collect()` 白名单只接受 `GP-E01…GP-E18`，新 ID 被判非法 → `?` 上抛 → phase4 FAILED 短路下游 | **基线校验按设计咬人**：不把证据 ID 扩容（BASE-04 §13 是规范基线），改为把 Journal 事实并进既有 GP-E13 |
| 前端真跑首轮两用例失败 | `frontend-e2e` 退 1（820 ms）、全维度入口 `build 退出码 101` | 取证目录当时放在 `modlattice/.verify-taskflow/`（**在 workspace 之内**），生成工程 `cargo` 报 `current package believes it's in a workspace when it's not`，Playwright 侧表现为 `Process from config.webServer was not able to start. Exit code: 101` | **取证方法错误**（B11 §1 早已记录该纪律）：整体移到仓库根 `.verify-taskflow/` 后复跑取到全绿，未改任何判定口径 |
| 三个门控用例并发跑时假红 | `frontend-typecheck` 真实退出码 2 出现在**非变异**用例里 | 用例共用同一份磁盘工程，变异注入与并发用例互相污染（默认 `--test-threads`） | **测试设计缺陷**：加 `REAL_RUN_LOCK` 串行 ＋ `InjectedProbe` RAII 清理；`--test-threads=1` 与默认并发各复跑一次均 **6 passed** |

## A5 诚实边界

- **默认核心门禁不做前端真跑**：不开 `MODLATTICE_TASKFLOW_REAL_FRONTEND=1` 时门控用例只打印「不产出结论」，
  「四步全 0」只在带开关的 `all-in-one-real.log` 与取证件里成立。
- **放行面按首参而非语义**：`CommandPolicy` 只校验首参是否在 `AllowedProgram` 子命令表内，故 `npx` 被收窄为
  `tsc／vitest／vite／playwright` 四个子命令，但每个子命令的**参数**仍自由（禁 shell 元字符，cwd 收敛在受控根内）。
- **Playwright 的 webServer 不受策略**：`cargo run`／`npm run dev` 由 Playwright 自己拉起，属受控 `npx` 的**孙进程**，
  不经 `LocalWorker` 白名单；本轮取证结束时 `lsof` 确认端口 3000／5173 无残留监听，故 UI 事实读的是本轮构建产物，
  但 `reuseExistingServer: true` 意味着他人复跑时残留服务会影响结果。
- **防的是旁路而非仓库级攻击**：主记录与产物同处一个数据目录、同一权限域——能写 Journal 就等于持有覆盖授权，
  因此该设计的价值在于把摘要来源收进平台持久层（可回读、可入库索引），而不是抵御已持有仓库写权限的实体。
- **DB 只是索引**：`generation_records.journal_ref` 指向同一 JSONL，`written_paths` 是路径清单而非第二份摘要；
  备份恢复（`VACUUM INTO`）与跨实例回读属 A6，本批未证。
- **依赖安装属环境前置**：`npm install` 已纳入受控执行但不参与 VERIFIED 判定，其结果是网络与 `package-lock.json`
  的产物；他人复跑需自备 Node 工具链，且本机 Node 24 非 22 仍使 `environment-check.py` 的 Node 项判 BLOCKED。
- **取证产物不入库**：`.verify-taskflow/` 由根 `.gitignore` 排除（本批曾误建在 `modlattice/.verify-taskflow/`，
  该路径不在忽略列表内，已整体移出并清空）。
- **本批只闭合 A5 出口判据**：不推进 B12 VERIFIED；GP-E01～18 全量证据与 `M8-evidence.md` 属 A6，
  Prototype Registry 检索接线属 A7。

## 追加（2026-12-21，计划 §十一 A6）：十八份证据逐项门禁 ＋ `VACUUM INTO` 备份恢复到独立空实例

> 上方 A4／A5 两节里登记的「GP-E01～18 全量证据属 A6」「`VACUUM INTO` 备份恢复与跨实例回读属 A6，本批未证」
> 两个跟踪项本批落地。**历史正文不回写**，以本节为现行事实。

### 本批结论

A6 的两条出口判据都已取得现场：**十八份证据齐全且逐份验证内容、上游下游引用与可回读对象**
（真跑 **18/18**：`complete_ok=true`、`missing=[]`、18 份逐份 `ok`），以及
**备份可恢复到独立空实例并验证引用**（66 个资产坐标、Journal 26/26、`plan_hash`、Baseline `frozen_digest`、
10/10 追溯边全部仅靠恢复实例解析，主实例存储对象已退役，全空实例抽样读不到）。
本批**不宣称 M8 达成、也不推 B12 VERIFIED**；完整登记与残余见 `M8-evidence.md`。

取证现场（仓库根 `.verify-taskflow/`，在任何 cargo workspace 之外）：
`a6-e2e-real/`（交付入口现场：18 份 JSON ＋ `repo.db` ＋ `content/` ＋ `.modlattice/generation-journal.jsonl` ＋
`generated-taskflow/`）、`a6-evidence/{audit-default.json,readback-default.json,audit-real.json,backup-restore.json,
backup-site/{restore,tamper-negative-control}/}`、日志 `a6-real-bin.log`／`a6-real-tests.log`／`a6-check.log`。

### A6-1 落点（逐文件）

| 文件 | 改动 | 承担的事实 |
|---|---|---|
| `src/e2e/evidence_audit.rs`（新建） | `EVIDENCE_BASELINE`（18 个 ID，**不扩容**）＋逐份必填字段表＋取值自洽校验＋跨证据引用比对＋GP-E13 产物逐个回磁盘重算摘要＋`asset_coordinates` 统一取资产坐标 | 把「证据文件齐全」这个无效验收面换成三层可执行门禁 |
| `tests/golden_evidence_matrix.rs`（新建 4 例） | 默认运行审计（15/18 **判失败**）、证据坐标逐个回仓储读回、变异反证、`MODLATTICE_TASKFLOW_REAL_BUILD=1` 门控的 18/18 真跑 | 默认口径与真跑口径各自立住，且两个口径互斥时**让路而不假装绿** |
| `tests/golden_backup_restore.rs`（新建 2 例） | 快照→恢复到事先断言为空的独立实例→主实例四个存储对象移入 `primary/retired/`→仅用恢复实例逐条解析引用→全空实例反证；另开现场做篡改内容对象负控 | 备份可恢复不是“复制能成功”，而是“引用只能从备份里解出来” |
| `src/e2e/phase2_modeling.rs`／`src/e2e/incremental.rs` | 改按平台类型 `DomainModelSkeleton` 反序列化骨架，零元素 fail-closed；新增 `mapping_skeleton_kinds` 分类计数 | **修的是真实证据缺陷**（四层骨架字段原本恒为空） |
| `src/e2e/phase5_verification.rs` | 真跑分支把受控 `npm install` 纳入前提，事实以 `frontend_dependency_install` 键登记进 GP-E14／E15 | 取证可重跑，且保留“装不上就拒绝 VERIFIED”的语义 |
| `crates/modlattice-storage-sqlite/src/backup_store.rs` | `STATE_DIRS = [".modlattice"]`：快照连带 Journal 主记录 | 最小一致备份单元补齐（ADR-014 追加 **AMEND-2026-12**） |
| 仓库根 `docs/adr/MLT-ADR-014-storage-tech.md` | 新增「修订记录 AMEND-2026-12」（结论／诱因／验证／边界） | 历史裁决正文不回写，只追加修订 |

### A6-2 门禁为什么拆三层，首轮咬出的 10 条如何定性

三层：① 逐份内容（必填／非 null／非占位／取值自洽，空数组只在 `issues`／`errors`／`integrity_issues`
三处按语义允许）；② 跨证据引用（原型 ID／模板数／模型层／mapping_id／plan_id／`journal_ref`／
产物数↔执行记录／execution_id／build 摘要／前端四步／verified_scope／E05↔E17／E05↔E18／E02＋E03↔E04，
**断链双侧记账**）；③ 可回读对象（GP-E13 产物逐条 `ContentDigest::of_bytes` 重算 ＋ 证据里的资产坐标逐个回仓储读回）。
`missing` 与 `findings` 严格分开：**没跑出来的东西不许被算作通过**。

首轮 10 条 finding 按事实定性：**5 类是我自己的门禁口径错**（空数组被判占位、`COMPATIBLE` 不匹配猜的词表、
基线成员数公式漏算澄清决策资产、Journal 主记录路径解析基准错——`journal_ref` 是**相对平台数据目录**而不是生成工程目录），
**1 类是真实缺陷**（`skeleton["elements"]`／`["entities"]` 键不存在，被 `.as_array().unwrap_or_default()`
静默吞成空清单）——**没有为了变绿删过一条校验**。另有一处**取证方法错误**：首轮只设
`MODLATTICE_TASKFLOW_REAL_BUILD=1` 时 phase5 因缺 `frontend/node_modules` 诚实拒绝，产出 15/18（日志
`a6-evidence-run1.log`）；修的是前提（A6-1）而不是判定。

### A6-3 现场 A：交付入口 bin 真跑 18/18

`MODLATTICE_TASKFLOW_REAL_BUILD=1 TASKFLOW_E2E_DATA_DIR=.verify-taskflow/a6-e2e-real cargo run -p taskflow --bin taskflow-golden-project-e2e` → **EXIT=0**

- Execution `EXEC-E2E-01a298ef-58d7-740a-8b8f-7248947fbea0`／Project `GP-TASKFLOW-01a298ef-58d7-740a-8b8f-724946cc5a75`／`2026-12-21T14:09:12Z`；`Evidence: 18 条`、`Success: true`
- GP-E14：`cargo build` 退出码 **0**（51.2 s）、`cargo test --offline` 退出码 **0**（21.6 s）、前端四步
  （`tsc --noEmit`／`vitest run`／`vite build`／`playwright test`）退出码全 **0**，受控 `npm install` 退出码 **0**（7.2 s）
- GP-E17：coverage 8/8＝100%（分母由真实需求资产计算）、`edges_registered` 10、`integrity_issues` 空
- GP-E18：`entities 2→3`、`mapping_skeleton_elements` 4（`BUSINESS_OBJECT` 2／`DOMAIN_EVENT` 1／`VERIFICATION_CONTRACT` 1）
  ——这四个数字就是骨架缺陷修后的现场（修前恒为 0）

### A6-4 现场 B：审计矩阵（同一开关下的 18/18）

`MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_A6_EVIDENCE_DIR=.verify-taskflow/a6-evidence cargo test -p taskflow --test golden_evidence_matrix --test golden_backup_restore -- --test-threads=1`
→ **6 passed / 0 failed / EXIT=0**（120.89 s ＋ 112.35 s）

| 用例 | 事实 |
|---|---|
| 真跑审计 | `collected=18`、`complete_ok=true`、`missing=[]`；落盘 `audit-real.json`（Execution `EXEC-E2E-01a298f3-549e-74e1-be79-dc6f1d33c3e1`） |
| 产物回读 | GP-E13 事实行「产物回读 **26/26 可读，26/26 摘要相符**，journal entries=26」 |
| 坐标回读 | 66 个资产坐标逐个读回 → **66/66**（E01 2／E02 18／E03 2／E04 2／E05～E07 各 2／E08 1／E09～E16 各 0／E17 28／E18 7） |
| 默认（不开真构建） | `missing` 恰为 `GP-E14／GP-E15／GP-E16`、`evidence_count=15`、`is_complete_ok()=false`、golden 验收 `success=false`——**15/18 判失败是本批要固化的行为** |
| 变异反证 | `audit_rejects_tampered_digest_and_broken_reference`（合成夹具，不依赖真跑）：三份字段齐全的证据把 GP-E12 的 `plan_id` 抄错一位、GP-E13 声明的产物磁盘上不存在 → 同一断链**同时落在 GP-E11 与 GP-E12**（双侧记账），GP-E13 报「磁盘上不存在」，`is_present_ok()` 为 false |

### A6-5 现场 C：备份恢复到独立空实例（`backup-site/restore/`，`real_build: true`）

`backup-restore.json` 落盘字段（逐字取自现场）：

| 字段 | 值 |
|---|---|
| `integrity_check` / `snapshot_inconsistencies` | `ok` / `0` |
| `snapshot_dir` / `restored_dir` | `backup-site/restore/backup` ／ `…/restore/restored`（复制前 `read_dir` 断言为空） |
| `primary_retired` | `repo.db`／`repo.db-wal`／`repo.db-shm`／`content` 四项整体移入 `primary/retired/` |
| `models_resolved` / `revisions_resolved` | 47 ／ 19（共 `coords_total = 66`，逐个过 `load_revision().verify_digest()`） |
| `journal_ref` / `journal_paths` / `written_paths` | `.modlattice/generation-journal.jsonl` / 26 / 26（`written_paths` 全部被 Journal 行覆盖） |
| `plan_hash` / `generation_request_id` | `7c8ac7f8787abbd8…`（与 GP-E12 `plan_id` 同值）／ `gen-01a298f0-8fa7-715b-a271-959bd0ea689d` |
| `project_baseline_id` / `frozen_digest` | `01a298f1-7095-7369-8983-435f12d395b9` ／ `05e8f9fe35683276…`（与 GP-E18 同值） |
| `trace_edges_restored` / `trace_edges_total` | 10 ／ 10 |
| `blank_instance_reads` | 5（全空实例抽样坐标逐个读不到） |
| `evidence_count` | 18 |

恢复实例库内行数（`sqlite3` 直查）：models 20／model_revisions 30／traces 10／generation_records 1／project_baselines 1。

### A6-6 负控与一处测试设计修正

- **篡改负控**（另开现场 `backup-site/tamper-negative-control/`）：按 GP-E05 的 `content_digest` 用
  `ContentDir::path_for` 定位内容对象，追加一个字节 → `detect_inconsistency()` 报出该修订 `DIGEST_MISMATCH`，
  且 `load_revision` 返回 `Err` 而非静默给出内容。
- **追溯边口径修正**（取证方法错，非产品缺陷）：首轮报 0/10——因为 `traces.from_id` 存的是需求资产**模型号**
  （证据里的 `from_model_id`），而我拿需求号（`from`）去查 `edges_from`。直查 `sqlite3 traces` 确认口径后
  改用 `from_model_id` 并加 `kind` 比对 → 10/10。
- **两个用例共用现场会互相覆盖**：`Site` 由 `TempDir` 改为 `PathBuf` ＋守卫目录，取证模式下按 `tag` 分子目录
  （`restore` 与 `tamper-negative-control` 分开），避免篡改现场覆盖干净现场。
- **真跑下默认审计用例必红**（我埋的测试设计缺陷）：它断言 15/18，而同一开关下同一次运行产 18 份。两条断言互斥，
  因此给它加了与 `real_run` 对称的 early-return（打印“本轮走真跑口径，本用例不产出结论”），**而不是改断言**。

### A6-7 门禁复跑

| 命令 | 结果 |
|---|---|
| `bash scripts/check.sh` | **CHECK_EXIT=0**：六步全绿＋fixtures／xref（**Ran 40 / OK** ＋ **Ran 14 / OK**）；`execution_id=EXEC-c1e73b8-34481-142224` 写入 `CI-evidence.md`：**2156 passed / 0 failed / 1 ignored**（`taskflow` 227） |
| `python3 ../poc/scripts/xref-check.py` | **XREF_EXIT=0**（29 文件，四向可解析；仅 ADR-023／024 `commit_id` 待回填提示） |
| `cargo test -p taskflow --test golden_evidence_matrix --test golden_backup_restore`（不开开关） | **2 passed ＋ 4 passed / RC=0**（1.49 s ＋ 1.17 s）：默认核心门禁包含备份恢复与审计用例，但面对了 15/18 现场 |
| 同文件＋`MODLATTICE_TASKFLOW_REAL_BUILD=1 --test-threads=1` | **6 passed / EXIT=0**（现场 B ／ C） |
| `cargo test -p taskflow --lib` | **108 passed / 0 failed** |

### A6 诚实边界

- **A6 闭合只覆盖 A6 的出口判据**：不推 B12 VERIFIED，也不宣称 M8 达成（真实多进程／多租户并发、
  Linux bwrap、Tauri 原生窗口、Node 22、远端 CI 跨平台、A7 Registry 接线均在本批之外）。
- **18/18 只在开关下成立**：默认核心门禁仍是 15/18 且判失败；真跑需要网络＋Node 工具链，
  未跑时用例直接 return 并打印不产出结论，**不记通过**。
- **证据文件不在平台备份范围内**：恢复用例证明的是“引用可解析”，不是“十八份 JSON 也一并搬回来了”。
  平台侧 `execution_evidence` 表随 `repo.db` 恢复，但**十八份 GP 证据未入库**（`EvidenceRepository::register`
  未被 E2E 链调用），所以 REST 执行日志端点看不到这批交付证据。
- **备份是同机不同目录**：跨主机搬运／跨 SQLite 版本／跨结构版本（旧快照前滚）未验；
  WAL 伴生文件不入快照，依赖 `snapshot()` 内先行 `wal_checkpoint(TRUNCATE)`。
- **现场靠环境开关保留**：`backup-site/` 只有在 `MODLATTICE_A6_EVIDENCE_DIR` 存在时才落盘保留，
  否则用 `TempDir` 跑完即销毁——取证目录与仓库一样不入库（根 `.gitignore` 排除 `.verify-taskflow/`）。

## 追加（2026-12-21，计划 §十一 A7）：装载从 Registry 取包比对登记摘要，权威状态成立后升 `PUBLISHED`

### 本批结论

出口判据两项**均取得真实执行证据**，不再只有端口与字段：

1. **取包装载**——包正文从 `examples/taskflow/prototype` 入库到 `<data_dir>/prototype-packages/prototypes/<id>/<version>/`，
   装载资产根由版本记录 `package_ref` 解析得出（断言 `!package_root.starts_with(CARGO_MANIFEST_DIR)`），
   `PrototypeLoader::load(manifest, 包根, Some(&登记摘要))` 的阶段 3 记的是**比对**而非自算；
2. **权威升 `PUBLISHED`**——八层验证结果先落定义行（`DRAFT→VALIDATING→VALIDATED`），再经新端口
   `publish_version` 推版本行，最后定义行 `VALIDATED→PUBLISHED`；Manifest 自述仍是 `validated`，两边分开落盘可核。

正反用例均真跑：篡改包内容→ `package hash mismatch` 拒装；定义行仍在 `DRAFT` 就发布→
`Conflict`，且 `resolve_latest_published` 为 `None`（不留发布假象）。**未降级为通过**，也不是改断言。

### A7-1 落点（平台侧，提交 `84bb522`）

| 文件 | 内容 |
|---|---|
| `crates/modlattice-repository/src/prototype_repository.rs` | `publish_version` 端口（进 `PUBLISHED` 的唯一入口；非法迁移 `Conflict(PrototypeState)`、未登记 `NotFound`） |
| `crates/modlattice-storage-sqlite/src/prototype_store.rs` | 条件 `UPDATE` ＋ 影响行数校验；新例 2：`publish_version_advances_row_and_rejects_replay`／`publish_version_refuses_unvalidated_authority` |
| `crates/modlattice-adapter-common/src/query_ports.rs` | `PrototypePackageView` ＋ `AssetQueryPort::prototype_package`（只回描述符不回正文，MLT-14-02 §7.5） |
| `crates/modlattice-rest/src/{controllers/prototypes.rs,routes.rs}` | `GET /api/v1/prototypes/:id/versions/:version/package` ＋ 路由表登记 |
| `crates/modlattice-runtime/src/queries.rs` | 运行时将读端口接到 Registry 仓储 |
| `crates/modlattice-local/tests/rest_read_side_flow.rs` | `prototype_package_readback_reports_registry_authority`：真实 HTTP 回读，未发布 `usable_for_generation=false` → 发布后 `true`（该文件 7 passed） |

### A7-2 落点（示例侧，提交 `d130fa3`）

- `examples/taskflow/src/e2e/phase3_registry.rs`（新建 463 行）—— `register_and_publish` 主链与 `facts()` 产出；
  `drive_to` 在六态图上做 BFS（`path_between`），不硬编码迁移边；发布与定义行推进**解耦**
  （`Published→{Deprecated}` 无法回 `Validated`，原子化会让第二版永远发不出去）。
- `examples/taskflow/src/e2e/phase3_prototype.rs` —— 拆 `parse_facts()`／`build_reports()`；`execute` 改收 `&CoreHost`；
  三段 fail-closed 守卫；3 处单元用例改走 `build_reports(&facts, None, …)` 并断言 `registry` 为空——
  **不把未接线状态伪装成已接线**。
- `examples/taskflow/tests/prototype_registry.rs`（新建 4 例）与 `evidence_audit.rs` 的 `audit_registry_package`（见下）。

### A7-3 现场 A：交付入口 bin 全链跑通（`.verify-taskflow/a7-e2e-real`）

`TASKFLOW_E2E_DATA_DIR=… MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_TASKFLOW_REAL_FRONTEND=1
cargo run -p taskflow --bin taskflow-golden-project-e2e` → **Success: true / 18 条 / exit=0**
（日志 `a7-real-bin.log`）。GP-E09 的 `registry` 对象逐字：

| 字段 | 值 |
|---|---|
| `authoritative_status`／`release_status` | `PUBLISHED`／`PUBLISHED` |
| `package_hash`／`hash_check` | `ca970ee2300c0ae8a53cf61514f938a1d79c4db2a14289e7f3ca23a58e24db9c`／`MATCHED` |
| `loader_hash_stage` | `ca970ee2…24db9c (比对通过)` |
| `package_ref`／`manifest_ref` | `taskflow-react-rust-sqlite/1.0.0`／`manifest.yaml` |
| `published_at` | `2026-12-21T15:07:34.873932Z` |
| `validation_layers` | `identity/version/publisher/technology/compatibility/path_safety/dependency/lifecycle` 均 `=PASS` |
| `reused` | `false`（首次走完整发布链） |
| 报告口径 | `lifecycle_status=PUBLISHED`、`lifecycle_manifest_status=validated`、`loaded_from=registry:taskflow-react-rust-sqlite/1.0.0` |

库侧独立回读（另开只读连接，`a7-db-readback.py` → `a7-db-readback.txt`）：`prototype_definitions.status='PUBLISHED'`，
`prototype_versions` 行的 `package_hash`／`release_status`／`published_at` 与证据逐字相等；
包根目录存在 `manifest.yaml` ＋ 26 个 `.j2`，与 `template_assets_count=26` 一致。

### A7-4 现场 B：审计矩阵（`.verify-taskflow/a7-evidence/audit-real.json`）

`cargo test -p taskflow --test golden_evidence_matrix -- --nocapture`（同名开关另加
`MODLATTICE_A6_EVIDENCE_DIR`）→ **4 passed / 0 failed / EXIT=0**（332.29 s）：
「齐全且通过: true｜缺席: []」，GP-E09 `findings` 为空且 `facts` 包含
`registry PUBLISHED@1.0.0 ca970ee2…24db9c`——**与现场 A 同摘要**（不同宿主、不同临时目录，
canonical 摘要一致，说明登记值确实来自包内容而不是运行期临时量）。

### A7-5 本批的一处 RED：取证一度被磁盘写满卡住（ENOSPC，非代码回归）

首轮 `real_run_yields_all_eighteen_verifiable_evidence_items` **FAILED**（GP-E14/15/16 缺席，
`build Some(0)`／`test Some(101)`），隔离目录复现（`a7-repro-bin.log`）后手跑生成工程 `cargo test --offline`
报出根因：`failed to write …/hyper-tls…/lib-hyper_tls: No space left on device (os error 28)`——
`/System/Volumes/Data` 已 100%（仅剩 116Mi）。处置：经用户授权 `cargo clean` 与删除旧取证目录的
可再生 `generated-taskflow/target`（**不动**任何 `evidence/*.json`、`repo.db`、日志与快照现场）；
清理后**同一条用例不改断言直接复跑 → 4 passed**（见 A7-4）。另记一笔：`cargo clean` 在磁盘临界时
会中途失败并留下 `deps` 满而 `.fingerprint` 缺的半干净态（表现为编译报 `No such file or directory`），
需把 `target/` 删干净才能恢复。

### A7-6 本批修出的真实缺陷：一次性数据目录名缺进程号，并行测试二进制共用同一个 SQLite

清理磁盘后重跑 `bash scripts/check.sh` → **CHECK_EXIT=1**（`cargo test --workspace` 退出码 101）。
`evidence.py` 落盘的 RED 记录：`EXEC-39928cf-45140-153534`、`worktree_digest=c28c4343…b0f8`、
原始日志 `SHA-256=41f4eb5e…f75a`、`test_status=FAILED`，诊断两条「套件汇总缺失或重复：
`unittests src/lib.rs (taskflow-a0cd2739a24388de)`」「存在失败用例」。
注：`CI-evidence.md` 是**单轮快照**（`evidence.py` 每次 `write_text` 重写整页），因此这条 RED 记录
已被同批的绿色复跑覆盖，不再能在 `CI-evidence.md` 里查到——**逐字内容以本节为存档**，
这也是本节把 execution_id 与两个摘要逐字留档的原因。

`taskflow --lib` 有三条用例在**同一时间戳**打出同一句 `Repository(MigrationFailure { version: "1",
detail: "0001_init：table models already exists" })`：

| 用例 | panic 位置 |
|---|---|
| `application::services::tests::use_case_without_an_execution_anchor_is_refused` | `examples/taskflow/src/application/services.rs:1092` |
| `application::services::tests::create_project_writes_asset_and_validation` | `examples/taskflow/src/application/services.rs:1070` |
| `capabilities::tests::discover_reports_unregistered_type_instead_of_empty_page` | `examples/taskflow/src/capabilities/mod.rs:1123` |

三条的失败点全在**开库跑迁移**那一步，与各自断言无关；明细列里后两条虽被记为 `OK`，panic 文本照样留在
同一份证据内——这是解析器按汇总行配对的既有局限，本批不改 `evidence.py`，只如实引用。

**复现条件本身就是线索**：`cargo test -p taskflow --lib` 单跑 109 passed 全绿，只有 `--workspace`
才复现。根因在 `examples/taskflow/src/support.rs::DataDir::new`：目录名只取
`format!("modlattice-taskflow-{tag}-{seq}")`，而 `COUNTER` 是**进程内**静态量——`cargo test --workspace`
并行拉起多个测试二进制，不同进程会算出同名目录，两边同时在同一个 `repo.db` 上跑迁移，后到的一方撞上
已存在的 `models` 表。该函数的文档注释原本就写着「带进程号与序号」，实现里却没有 pid；
且 `let _ = remove_dir_all(...)` 把清不掉残留的错误静默吞掉。

**修复**（不靠 `--test-threads=1` 绕过）：目录名加入 `std::process::id()`；`remove_dir_all`／`create_dir_all`
失败时换名重试至多 8 次并 `eprintln!` 留痕，不再静默共用；补 `#[cfg(test)] mod tests` 两例回归守卫
`data_dir_name_carries_the_process_id`、`same_tag_still_gets_distinct_directories`。
修复后 `cargo test -p taskflow --lib` → **111 passed / 0 failed**（原 109 ＋ 新增 2 例守卫）。

这一修复自身也被门禁拦过一次：首版 `DataDir::new` 里的嵌套 `if` 触发 clippy `collapsible_if`，
在 `-D warnings` 下直接阻断（`CHECK_EXIT=101`，`examples/taskflow/src/support.rs:59`）——
改成带 guard 的 `match` 后 `cargo clippy -p taskflow --all-targets --all-features -- -D warnings` 才干净。

附带核实：仓内其它 crate 自实现的临时目录大多已带 `std::process::id()`（`modlattice-b06-`、
`modlattice-b08-dispatch-`、`modlattice-a3-control-`）；`modlattice-runtime` 的
`tests/contract_validation.rs`（前缀 `modlattice-f6-contract-`）同样缺 pid，但该前缀在全仓唯一
且只有单个测试二进制使用，属潜在而非现实冲突，本批不改，登记为残余。

### A7-7 门禁复跑（缺陷修复后真实执行）

| 命令 | 结果 |
|---|---|
| `bash scripts/check.sh` | **CHECK_EXIT=0**，六步全走完（fixtures → xref → 1/6 fmt → 2/6 clippy → 3/6 test → 4/6 check → 5/6 doc → 6/6 deps）；本次 desktop feature 门禁为 **EXECUTED**（macOS 自带 WebKit 框架），按日志行 58／3211 连 clippy 与单测都跑了 |
| 开头 fixtures | `scripts/tests` **Ran 40 tests / OK** ＋ `poc/scripts/tests` **Ran 20 tests / OK**（后者由并行的 FVP0-09 从 14 例扩到 20 例） |
| 同次 `scripts/evidence.py --f CI` | `execution_id=EXEC-5362995-74724-154609`、`worktree_digest=4ac73245…c4ce1`、原始日志 `SHA-256=0cc29696…74c94`、退出码 0、`test_status=PASSED`；全 workspace **2166 passed / 0 failed**（159 行 `test result: ok`），`taskflow` **234 / 234 PASSED**，时间戳 `2026-12-21T15:46:09Z` |
| `python3 ../poc/scripts/xref-check.py` | **XREF_EXIT=0**：四向交叉引用全部可解析 |
| `cargo test -p taskflow --lib` | **111 passed / 0 failed**（含本批新增两例 DataDir 守卫） |

数字口径：相对 A6 基线的 2156 增 10 条，**本批可归因的是 `prototype_registry` 4 例与 A7-6 的 2 例守卫**，
其余增量来自 HEAD 之间并行的 FVP0 批次提交，本文件不为其归因。
门禁全绿不等于 B12 可判 VERIFIED：A7 只闭合计划 §十一 的两条装载／发布判据，§十一 A7 残余六条（RISK-LEDGER）仍 OPEN。

## 追加（2026-12-21，计划 §五 B12）：实施项 1～9 逐条对表

动机：§十一 A 组是按「出口判据」列的七个切片，**不等于** §五 B12 九个实施项的逐条状态。
本轮把九项逐条对到已存在的真实用例／脚本上：闭合项给出可核对的测试名与文件，未闭合项按事实留在 OPEN。
对表方式只读与交叉引用（本轮不新增代码），因此下表里的用例名均已 `grep` 确认存在于当前工作树。

| 实施项 | 判定 | 现场／落点 | 未闭合部分 |
|---|---|---|---|
| 1 E2E 按真实资产依赖运行、固定夹具、确定性不被随机 plan_id／时间戳破坏 | **已闭合** | `crates/modlattice-generation/src/template/mod.rs::deterministic_render`、`modlattice-runtime/tests/prototype_engineering_e2e.rs::engineering_plan_executes_deterministically_through_coordinator`、`modlattice-workspace/tests/project_baseline_freeze.rs::frozen_digest_is_deterministic_across_freeze_calls`；执行 ID 每次不同由 `e2e_golden_project.rs::e2e_execution_id_is_unique` 守住 | — |
| 2 Build／Test／浏览器／Verification 消费真实 Worker 结果；Baseline 完整通过后真实落库 | **已闭合** | `e2e_cannot_pass_without_real_verification`、`full_dimension_verified_requires_backend_and_frontend_together`、`frontend_suite_produces_real_exit_codes_for_every_step`（A5）；`incremental_evolution.rs::project_baseline_persists_and_reads_back`、`requirement_baseline_flow.rs::requirement_assets_and_baselines_survive_database_reopen`、`golden_project.rs::full_chain_persists_execution_records_and_five_evidence_types` | 浏览器与真跑那一半只在受控 env 开关下执行，**默认核心门禁不产出通过结论**；C8 已用独立编排脚本 `scripts/c8-browser-e2e.sh` 给出浏览器真跑证据（模型/来源导入/审批三段真退码全 0 + `repo.db` 只读回读，见下「C8」节）；「生成」段于 2026-12-23 据实改写：**读侧回读已闭合**（真实 Local 宿主按 `GET /generations/{id}/diff` 回读一条真实落库的生成记录，生成前置＋四步链真退码全 0，见下「C8 生成段读侧」节），仍阻塞的只是它的**写侧**端点（`generations` plan/run 恒 503）；本项取证不并入默认门禁（避免污染总验收语义） |
| 3 GT-001～012 由生成工程 API／库／浏览器验证 | **已闭合**（A4＋C6） | 见上面 A4 节（变异注入均真实报红）；**C6 补 `GoldenProjectE2E::persist_gt_verdicts` 让逐条 GT 判定事件真的入 `execution_evidence` 表**（提交 `daa386d`，见下面「C6」节，回读用例 `golden_gt_ledger.rs` 2 例） | 判定→平台链登记管道已闭合；GT **观测**权威来自生成工程真跑（`MODLATTICE_TASKFLOW_REAL_BUILD`，属 C2 环境门控），未真跑时上层传入 NOT_EXECUTED，不伪装 PASSED |
| 4 GP-E01～18 逐份内容与上下游引用校验 | **已闭合**（A6＋A7＋C1） | `golden_evidence_matrix.rs` 4 例（含 `audit_rejects_tampered_digest_and_broken_reference`、`real_run_yields_all_eighteen_verifiable_evidence_items`）；A7 把 registry 事实并进 GP-E09；**C1 补 `GoldenProjectE2E::persist_evidence_ledger` 让 GP 证据真的入 `execution_evidence` 表**（提交 `2a441e5`，见下面「C1」节，回读用例 `golden_evidence_ledger.rs` 2 例） | 表内 `artifact_reference` 为受控相对引用而非 CAS 键（属证据台账自身的残余；本批 C4 已把 **Prototype 包正文**入 `content/`，与证据表引用不同一物）；golden 执行行 `tenant_id=None` 使 REST **租户作用域** `GET /executions/:id/logs` 看不到这批证据（无主遗留行按 fail-closed 不可见，不伪造归属），作用域回读机制已在 C8 用**真实租户会话**跑通（新执行行携 `tenant=local`→`GET /executions/:id/logs` 可见，见下「C8」节）；但 golden **遗留行** `tenant_id=None` 的 REST 可见性仍未翻绿（需补真实租户归属、触 C1 台账口径，另议，不随 C8 关闭） |
| 5 首次／重复生成确定性、真实标签增量、重启恢复、用户编辑冲突、失败注入；**增量后重跑原有 GT** | **已闭合**（T-1 由本批承接） | `tag_incremental_runs_thirteen_steps_and_preserves_prior_data`（标签增量＋旧数据仍在）、`gp_w_11`～`gp_w_13`（保留用户改动／更新未改文件／不安全合并报冲突）、`golden_backup_restore.rs` 2 例、`e2e_input_io_failure_does_not_generate_downstream_assets`、`injected_type_error_breaks_the_frontend_dimension`；**增量后重跑原有 GT** 由 `functional_tests_gt.rs::gt_suite_is_rerun_after_the_real_tag_incremental` 承接（现场见下面 T-1 节）；**T-1 里登记的「带标签的新工程仍跑对旧 GT」残余已于 2026-12-23 由 C7 闭合**（`regenerate_from_journal_with_model` ＋ `tag_incremental_model_drives_an_in_place_re_render_of_the_project`，重渲染工程 build/test/GT 真退码全 0，见下面「C7 渲染链模型化」节） | 重跑那一半属**环境门控**：默认核心门禁只跑「不产出结论」分支，结论需 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 现场 |
| 6 工程质量门禁（fmt／check／Clippy `-D warnings`／单元·集成·文档测试／**rustdoc 断链**／依赖双锁／xref／前端四步） | **已闭合**（T-2 由本批承接） | `scripts/check.sh` 六步全绿（A7-7）；Doc-tests 确实在 `cargo test --workspace` 内跑（本轮 22 个 Doc-tests 目标）；前端四步见 A5；**rustdoc 断链现由 `RUSTDOCFLAGS="-D warnings"` 阻断**（原 23 条警告逐条修除，见下面 T-2 节） | `cargo doc --workspace` 只跑默认 features 的缺口**已于 2026-12-23 闭合**：`modlattice-desktop --features desktop` 的 rustdoc（`RUSTDOCFLAGS="-D warnings"`）已并入 `desktop-feature` 记录，现场见下面「阶段 1 附带修正」节；残余仅发生在 Tauri 系统依赖缺失的宿主，那时该步随 `desktop-feature` 一起记 BLOCKED，不伪称已验 |
| 7 CI 按真实环境划分（核心／Local 三平台、Server＋bwrap Linux、Desktop 三平台、Web 专项） | **未闭合（环境阻塞）** | `.github/workflows/ci.yml` 已声明 `matrix.os: ubuntu/macos/windows` 的 gate job ＋ governance job | 无 git remote，**从未运行**；冷／热构建与并发预算的原始耗时／内存未采集 |
| 8 证据绑定同次运行与 commit／工作树指纹；**必需 job／资产缺失使总验收 BLOCKED／FAILED** | **后半句已由 T-3 承接** | `evidence.py` 每条记录带 `commit_id`／`worktree_digest`／原始日志 SHA-256／`execution_id`，本轮 RED（`EXEC-39928cf-45140-153534`）与 GREEN（`EXEC-5362995-74724-154609`）均可反查；必需项判定由 `scripts/acceptance-manifest.py` ＋ `scripts/acceptance-manifest.json` ＋ `scripts/tests/test_acceptance_manifest.py`（现 36 例：T-3 当时 31 例，后续轮次与本轮 StepsInput 共 +5）承接，`check.sh` 逐步写 `target/gate/steps.tsv`（现场见下面 T-3 节） | 早期身份绑定欠账**已于 2026-12-23 核实为零**：本行原写的「18 份未绑定判 `OPEN_LEGACY`」是 T-3 当时的现场数。现 `acceptance-manifest.json` 的 34 项资产中标 `early` 的 18 份已全部收敛：**10 份按 `declared` ＋ `execution_ref=EXEC-b7a8ef8-70077-162722` 复补**（该编号在 `RUN-LEDGER.md` 可回读），**8 份按 `B12-T3b-EX-1`～`EX-8` 归档豁免**（豁免编号均已在 `docs/adr/RISK-LEDGER.md` 登记，自宣布的豁免不算豁免）；以最新快照复算得 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且**`OPEN_LEGACY` 出现 0 次**（现场见下面「阶段 1 附带修正」节）。本项只证明「缺记录／缺资产会变红」，不能替缺失的证据凭空变绿；6 项 BLOCKED 全是环境／外部维度（属实施项 7），不因本行消列而变绿 |
| 9 无 remote 时只声明本地门禁 | **已闭合（纪律）** | 本文件与 B11／M8／进度各节逐次写明「未推送、无 remote、不声称 GitHub Actions 运行过」 | — |

对表结论（三处新登记）：

- **T-1**：增量后重跑原有 GT 无用例覆盖（实施项 5 后半句）——**本批已承接**，见下面 T-1 节；
- **T-2**：rustdoc 断链未入门禁（23 条现存警告不阻断，实施项 6 的「rustdoc broken links」）——**本批已承接**，见下面 T-2 节；
- **T-3**：验收清单与「必需 job／资产缺失⇒BLOCKED」判定缺失（实施项 8 后半句）——**本批已承接**，见下面 T-3 节。

其余未闭合项（实施项 7、以及 2／4 的后半句边界）分别归 B 组环境阻塞与 A4／A6 既有残余，不重复登记。

## 追加（2026-12-21，B12-T1）：真实标签增量后重跑原有 GT

### 落点

`examples/taskflow/tests/functional_tests_gt.rs` 新增第 3 层用例
`gt_suite_is_rerun_after_the_real_tag_incremental`（约 110 行新体），串起三段真实链路：

1. 渲染生成工程并真跑一次 GT 套件作增量前基线（退出码必为 0、13 条全过）；
2. 在**独立数据目录**的宿主上跑真实标签增量（Phase 1／2 ＋十三步；`CoreHost` 不可在同一目录
   重复装配，故不得复用同一目录）；
3. 对**同一个**生成工程重跑同一套 GT，要求仍全过、观测编号集不少于增量前、
   且首轮观测文件逐字未变（重跑不得覆盖历史取证件）。

默认不开关时走 early-return 只打印「不产出结论」，与第 2 层同口径；本轮同目录的
`functional_tests_gt` 因此由 **7 passed → 8 passed**。

### 现场（`.verify-taskflow/a8-gt-rerun.log` ＋ `a8-evidence/gt-verdict-rerun.json`）

`MODLATTICE_TASKFLOW_REAL_BUILD=1 MODLATTICE_GT_EVIDENCE_DIR=… cargo test -p taskflow
--test functional_tests_gt -- gt_suite_is_rerun_after_the_real_tag_incremental`
→ **1 passed / 0 failed / 20.63 s / GT_RERUN_EXIT=0**：

| 字段 | 增量前 | 增量后 |
|---|---|---|
| `execution_id` | `EXEC-GT-T1-BEFORE:gt-functional` | `EXEC-GT-T1-AFTER:gt-functional` |
| 命令 | `cargo test --offline --test functional -- --test-threads=1` | 同 |
| `exit_code`／`succeeded` | `0`／`true` | `0`／`true` |
| `elapsed_ms` | `19472` | `200`（二进制已构建，属真实重跑而非重编） |
| `stdout_digest` | `182853a2…0900e10` | `d2880759…ab82cbd`（两次不同 ⇒ 真跑了两遭） |
| 判定 | 13／13 `PASSED`，`not_executed 0`／`failed 0` | 13／13 `PASSED`，同上 |

增量侧回读：`all_steps_completed=true`、`regression.core_capabilities_preserved=true`，
Project Baseline 真实落库（`baseline_id 01a29952-4e9d-77c2-a06d-0ee8060094c9`、
`frozen_digest a1bcdd8d…48866b`、`artifact_count 3`、`verified true`、
`prototype_version_ref taskflow-react-rust-sqlite@1.0.0`）。

### T-1 闭合范围与仍存的边界

- 闭合的是「**重跑了原有 GT**」＋「**历史取证件不被覆盖**」＋「**GT 编号集不缩减**」三件；
- **未闭合**：生成工程库内旧行在第二轮后的存在性仍靠该工程自带的
  `GT-011 db_row_still_present` 观测间接表达，平台侧没有该工程数据库的直接读取端口（属 A2 写侧／
  读侧收口范围）；而「增量产物真的进到该工程」也未验——本例的标签增量跑在独立宿主上，
  生成工程不会因而重建（否则 GT 基线就变了），所以它证的是「平台增量与既有 GT 不相互破坏」，
  **不是**「带标签的新工程仍跑对旧 GT」——后者需先把增量接到 phase4 渲染链，登记为残余；
- 默认核心门禁不产出本项结论（开关不开只打印），不得拿「functional_tests_gt 8 passed」当重跑已做。
- **（2026-12-23 更新）上面登记的「残余」已闭合**：「带标签的新工程仍跑对旧 GT」不再需要
  「先把增量接到 phase4 渲染链」——该通路已于 C7 接上（见下面「C7 渲染链模型化」节），
  并由新用例 `tag_incremental_model_drives_an_in_place_re_render_of_the_project` 真跑取证；
  本文件所属套件的 hermetic 用例数由 8 回升到 **9**（不开开关时新用例同样只声明不产出结论）。
  本节上面关于「生成工程不会因增量而重建」的描述仍是 T-1 当时的真实口径，不作回溯修改。

### T-1 门禁复跑（新增用例后真实执行）

`bash scripts/check.sh`（`.verify-taskflow/a7-check.log`）与 `python3 ../poc/scripts/xref-check.py`
（`.verify-taskflow/a7-xref.log`）在本批代码落地后重跑：

| 门禁 | 结果 |
|---|---|
| `check.sh` 退出码 | `CHECK_EXIT=0`（六步全走完，desktop feature 编译/lint/单测 `EXECUTED`） |
| `cargo test --workspace` | **2167 passed / 0 failed**（`CI-evidence.md` 记「2168 条用例」），较上一轮基线 2166 增加 1 条，正是本批新增用例 |
| `execution_id` | `EXEC-cb13579-00950-160108`（commit `cb13579` ＋本批未提交改动） |
| `xref-check.py` | `XREF_EXIT=0`，四向交叉引用可解析、状态四处一致 |
| fixtures | `Ran 40 / OK` ＋ `Ran 20 / OK` |

该轮门禁里新用例只走 early-return 分支（未设 `MODLATTICE_TASKFLOW_REAL_BUILD`），因此**门禁数
只能证明「用例已进套件且默认路径不谎报结论」**；「增量后 GT 仍全过」的结论只来自上一节开关现场。
同一轮 `cargo doc --workspace --no-deps` 仍产出 23 条 rustdoc 警告（含 `taskflow` lib doc 4 条）
而不阻断，即台账 B12-T2 仍未闭合。

## 追加（2026-12-21，B12-T3）：验收清单与「必需 job／资产缺失⇒BLOCKED／FAILED」判定

### 落点

- `modlattice/scripts/acceptance-manifest.py`：判定器。核心逻辑是纯函数
  `parse_steps`／`evaluate_jobs`／`evaluate_assets`／`overall_verdict`／`build_report`，文件读取以
  `Callable` 注入，所以「缺记录／缺资产」这些现场能在单测里真造出来，不是只测能跑；
- `modlattice/scripts/acceptance-manifest.json`：**18 个必需 job ＋ 34 项必需资产**（33 份证据文档
  ＋ `examples/taskflow/src/e2e/evidence_audit.rs` 的 `EVIDENCE_BASELINE: [&str; 18]` GP-E01～E18 清单）；
- `modlattice/scripts/tests/test_acceptance_manifest.py`：23 例自测（计划点名的新增件）；
- `modlattice/scripts/check.sh`：新增 `record`／`run_step`，每步真实结果写 `target/gate/steps.tsv`，
  末尾跑判定器并写 `target/gate/acceptance.json`／`acceptance.log`。

### 判定语义（为什么不是又一个装饰性脚本）

| 现场 | 项状态 | 总验收 | 退出码 |
|---|---|---|---|
| 必需 job 在 `steps.tsv` 里没记录 | `NOT_RECORDED` | BLOCKED | 2 |
| job 被门禁记为 `BLOCKED`／`NOT_EXECUTED` | `BLOCKED` | BLOCKED | 2 |
| job 被门禁记为失败 | `FAILED` | **FAILED** | 1 |
| 必需资产文件不存在 | `MISSING` | BLOCKED | 2 |
| 资产过小／`must_contain` 缺项／声明 `declared` 却查不到身份字段 | `FAILED` | **FAILED** | 1 |
| 早期文档未绑定执行身份（`legacy-unbound`） | `OPEN_LEGACY` | BLOCKED（不是 FAILED，也不是通过） | 2 |

`--strict` 把任何非 PASSED 统一成退出码 1，供真正的总验收入口使用。`bash scripts/check.sh`
里 BLOCKED **不**让核心六步变红（核心门禁≠总验收），但会在末尾显式打印
「核心六步全绿不等于总验收通过」；只有 FAILED 才 `exit 1`。

### 现场

`python3 scripts/acceptance-manifest.py`（本仓库真实执行，尚无 `steps.tsv`）：

```text
总验收判定：BLOCKED（steps 记录来源 …/modlattice/target/gate/steps.tsv）
合计：{'NOT_RECORDED': 12, 'BLOCKED': 6, 'PASSED': 16, 'OPEN_LEGACY': 18}
ACC_EXIT=2
```

即 12 个核心 job 无记录、6 个环境／外部阻塞（`taskflow-real-run`／`p0-environment`／`linux-sandbox`／
`tauri-native-window`／`node22-browser-baseline`／`remote-ci`）、18 份早期证据未绑定；
而 34 项资产里 16 项内容核对**真实通过**（含 `CI-evidence.md` 的 `worktree_digest`、
`test_status：PASSED` 与命令退出码 0，以及 18 个 GP-E 基线编号）。

自测：`python3 -m unittest discover -s scripts/tests -p 'test_acceptance_manifest.py' -v` →
**Ran 23 / OK**（逐例断言上面表格里的每种现场都会变红，含「声明已绑定却查不到」与
「早期文档已补齐仍标 legacy」两个反偷工用例）。

### T-3 闭合范围与仍存的边界

- 闭合的是实施项 8 后半句的**判定机制**本身：缺必需 job／必需资产不再只是「不报错」；
- **未闭合**（登记为残余）：`B02`～`B11`（除 `B12`）、`P2-1`／`2`／`4`／`5`／`6`／`7`、`P4`、`P5` 共
  **18 份早期证据文档缺 `execution_id`／`commit_id`**；补写它们需要对应的真实运行记录，
  手抄伪造等于破坏绑定，因此只能逐批回补或明确归档豁免；
- 清单只能证明「缺了会变红」，不能证明「记为 PASSED 的步骤真的跑对了业务结论」——
  后者仍靠 `evidence.py` 的日志自洽校验与各批用例；
- `steps.tsv` 是本次新增的门禁内部产物，此前的任何一轮门禁（F1～F7、B01～B12、A1～A7）都没写过它，
  因此旧轮次的总验收判定只能重跑后得到，不得拿旧 GREEN 日志反推当时「必需项齐备」。

### T-3 门禁复跑（接线后真实执行，`.verify-taskflow/a9-check.log`）

接线后的完整 `bash scripts/check.sh` 一轮：

| 项 | 现场 |
|---|---|
| `check.sh` 退出码 | `CHECK_EXIT=0`（六步仍全绿） |
| `target/gate/steps.tsv` | 12 行全部 `PASSED`（fixtures-scripts／fixtures-poc／xref／fmt／clippy-core／clippy-desktop／desktop-feature／test-workspace／evidence／check／doc／deps） |
| `cargo test --workspace` | **2167 passed / 0 failed**，`execution_id=EXEC-a732247-16954-160858` |
| fixtures | `Ran 63 / OK`（scripts/tests，本批＋23）＋`Ran 24 / OK`（poc/scripts/tests） |
| 总验收判定 | `target/gate/acceptance.json`：**BLOCKED／退出码 2**，`{'PASSED': 28, 'BLOCKED': 6, 'OPEN_LEGACY': 18}` |
| 门禁尾部输出 | 「总验收判定 BLOCKED：…核心六步全绿不等于总验收通过；以上 BLOCKED 项不得被当作已验收」 |
| `xref-check.py` | `XREF_EXIT=0`（`.verify-taskflow/a9-xref.log`） |

与上面「尚无 `steps.tsv`」那次现场的区别已被门禁记录本身说明：核心 12 步真跑后 `NOT_RECORDED`
从 12 降为 0、`PASSED` 从 16 升到 28，而剩下的 6 项环境／外部阻塞＋18 份未绑定早期证据仍把
总验收扣在 BLOCKED——**这正是 T-3 要的效果：核心门禁绿不等于总验收绿**。

## 追加（2026-12-21，B12-T2）：rustdoc 断链入门禁，23 条警告逐条修除

### 修除清单（逐条对应原警告位置，不靠 `#[allow]` 压成静音）

改法只有两种：**路径写对了就补全链接**（19 条），**目标本就不可达（feature 门控、
私有项／`pub(crate)`、rustdoc 不支持的 glob）就改成纯代码文本**（4 条），
没有任何一处靠关掉 lint 过关；20 个源文件共 22 行变更全为文档注释，无代码行改动。

| 位置 | 原链 | 现链 | 原因 |
|---|---|---|---|
| `examples/taskflow/src/e2e/gt_report.rs:13` | `phase5_verification` | `super::phase5_verification` | 同父兄弟模块，模块内 `//!` 不自动包同名项 |
| `examples/taskflow/src/e2e/phase5_verification.rs:7～8` | `BuildTestEvidence`／`::succeeded` | `modlattice_runtime::worker::BuildTestEvidence`／`::succeeded` | 类型在另一 crate 且本模块未 import |
| `examples/taskflow/src/e2e/run_context.rs:10` | `RunContext::require_*` | `[`RunContext`]` ＋文字 `require_*` 方法族 | rustdoc 不支持 glob 链接 |
| `crates/modlattice-cli/src/main.rs:3` | `rest_client::RestClient` | `modlattice_cli::rest_client::RestClient` | 该型属于 lib crate，不是 bin 自己的模块 |
| `crates/modlattice-desktop/src/lib.rs:21` | `[`run`]` | 纯文本 `run` | `run` 由 `#[cfg(feature = "desktop")]` 门控，默认 features 下不存在 |
| `crates/modlattice-mcp/src/approval/mod.rs:14` | `RiskBasedAuthorizationPolicy` | `crate::authorization::RiskBasedAuthorizationPolicy` | 定义在 `authorization::policy` |
| `crates/modlattice-mcp/src/protocol/mod.rs:11` | `McpGateway` | `crate::gateway::McpGateway` | 同上，跨模块引用需路径 |
| `crates/modlattice-mcp/src/protocol/http.rs:3` | `tower_service::Service` | `tower::Service` | `tower_service` 不在本 crate 依赖里，经 `tower` 看得到 |
| `crates/modlattice-mcp/src/protocol/http.rs:5` | `ExecutionAdmission` | `modlattice_adapter_common::execution_bridge::ExecutionAdmission` | 跨 crate 端口 |
| `crates/modlattice-mcp/src/record/mod.rs:10` | `ExecutionJournal` | `modlattice_capability::ExecutionJournal` | crate 根已 re-export |
| `crates/modlattice-mcp/src/resource/mod.rs:16` | `CapabilityDiscoveryService` | `modlattice_application::capability::CapabilityDiscoveryService` | 跨 crate 服务类型 |
| `crates/modlattice-mcp/src/tool/mod.rs:5` | `CapabilityDescriptor`／`Tool` | `modlattice_capability::CapabilityDescriptor`／`rmcp::model::Tool` | 后者是 rmcp 类型，本模块未 import |
| `crates/modlattice-mcp/src/tool/categories/{mod,model,requirement}.rs` | `ToolRegistry` | `crate::tool::ToolRegistry` | 子模块不自动继承父模块名字 |
| `crates/modlattice-mcp/src/tool/registry.rs:27` | `CapabilityDiscoveryService` | `modlattice_application::capability::CapabilityDiscoveryService` | 同 resource |
| `crates/modlattice-mcp/src/tool/resolver.rs:4` | `ToolRegistry::resolve` | `crate::tool::ToolRegistry::resolve` | 方法存在于 `registry.rs:51` |
| `crates/modlattice-mcp/src/tool/schema.rs:4` | `CapabilityDefinition` | `modlattice_capability::CapabilityDefinition` | crate 根已 re-export |
| `crates/modlattice-repository/src/prototype_repository.rs:6` | `CapabilityRegistryRepository` | `crate::CapabilityRegistryRepository` | lib.rs:72 已 re-export |
| `crates/modlattice-schema/src/resolver/type_resolver.rs:902` | `[`TypeResolver::check_object_at`]` | 纯文本 `check_object_at`（注明私有） | `private_intra_doc_links`：公开文档链到私有项 |
| `crates/modlattice-security/src/authentication.rs:81` | `[`BearerToken::digest`]` | 纯文本并注明 `pub(crate)` | 同类：`digest` 在 `authentication.rs:89` 是 `pub(crate)` |

### 现场

1. 改前：上一轮门禁日志里 **23 条** rustdoc 警告（`modlattice-mcp` 14、`taskflow` 4、
   desktop／security／schema／repository／cli 各 1）全部不阻断；
2. 强制重建全 workspace 文档（先 `touch` 各 crate 根文件避免行级缓存遮住结论）：
   `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` → **Finished，零警告**；
3. 逐包复核原来报警的 7 个目标：`cargo doc -p …` 均 **DOC_CLEAN**
   （desktop／mcp／security／schema／taskflow／local／server）；
4. 入门禁：`scripts/check.sh` 第 5 步改为
   `run_step doc … env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`——今后新增断链会直接
   让 `doc` 步记 `FAILED` 并使门禁退 1，而不是打印一条警告后照旧放行。

### T-2 闭合范围与仍存的边界

- 闭合的是实施项 6 的「rustdoc broken links」：断链与私有项链接现为**阻断级**；
- **未覆盖**：`cargo doc` 仍只跑默认 features，`modlattice-desktop --features desktop` 的 Tauri 树
  文档未进 `-D warnings` 范围（feature 门的文档专项属 B 组 Desktop job）；生成工程模板内部的
  注释不属于 workspace 文档范围；本项只治 rustdoc 警告，与 clippy 的 `-D warnings` 各自独立。

### T-2 门禁复跑（断链入门禁后真实执行，.verify-taskflow/a10-check.log）

| 项 | 现场 |
|---|---|
| check.sh 退出码 | CHECK_EXIT=0（六步全走完） |
| doc 步记录 | target/gate/steps.tsv 第 11 行：doc / PASSED / cargo doc --workspace --no-deps（RUSTDOCFLAGS=-D warnings） |
| 该轮 rustdoc 警告 | 0 条（日志里既无 unable to resolve／private_intra_doc_links，也不剩任何「generated N warnings」行） |
| cargo test --workspace | 2167 passed / 0 failed，与上一轮持平（本批只改文档链接，不新增用例） |
| execution_id／commit_id | EXEC-b7a8ef8-70077-162722／b7a8ef8（CI-evidence.md） |
| fixtures | Ran 63 / OK（scripts/tests）＋ Ran 24 / OK（poc/scripts/tests） |
| 总验收判定 | 仍 BLOCKED／退出码 2，{'PASSED': 28, 'BLOCKED': 6, 'OPEN_LEGACY': 18} |
| xref-check.py | XREF_EXIT=0（.verify-taskflow/a10-xref.log） |

所以本项能声明的只有一条：新断链从现在起会把 `doc` 步跑红并使门禁退 1；「文档内容质
量」本身不在门禁范围（rustdoc 只校链接可达性，不校描述是否正确），也不得拿
「2167 passed 未变」当作文档被评审过的说法。

## 追加（2026-12-22，B12-T3b）：早期证据的执行身份复补与归档豁免

### 落点（新增件与改动）

| 文件 | 作用 |
|---|---|
| `scripts/run-ledger.py` | 从每轮 `CI-evidence.md` 抽取运行身份，**只追加**写 `docs/implementation/RUN-LEDGER.md`；必需字段缺任一即拒写，末行非表格行抛 `ValueError` |
| `docs/implementation/RUN-LEDGER.md` | 运行台账（复补绑定的回读账本），同一 `execution_id` 替换、不重复；失败运行同样入表 |
| `scripts/tests/test_run_ledger.py` | 10 例自测（缺字段拒写、幂等、多行追加、畸形末行拒写、工具链行多反引号段解析） |
| `scripts/acceptance-manifest.py` | 新增 `EXEMPT` 状态、`archived-exempt` 绑定与 `execution_ref` 交叉核对、`exempt_ledger` 配置项 |
| `scripts/acceptance-manifest.json` | 18 份早期资产加 `"early": true`：10 份改 `declared`＋`execution_ref`＋`must_contain`，8 份改 `archived-exempt`＋`exempt_id`；新增 `run-ledger` 必需 job（jobs 18→19） |
| `scripts/check.sh` | evidence 步后接 `run-ledger` 记录步，写盘失败即退 1 |
| 18 份早期证据文档 | 各追加「执行身份绑定复补」或「归档豁免登记」节；`git diff --numstat` 为 **299 insertions / 0 deletions**（只追加，未改历史正文） |
| `scripts/tests/test_acceptance_manifest.py` | 31 例（新增 ArchivedExempt 3 例、ExecutionRef 3 例、缺 `exempt_id` 拒判 1 例，并把早期文档硬校为逐份处置） |

### 勘察现场（先弄清有没有可复补的身份，再决定处置）

脚本逐个把文档里的十六进制串过 `git cat-file -e <sha>^{commit}`，并排除工具链横幅哈希
（`cargo 1.99.1 (5f94df478 …)`／`rustc … (58cf8f9c3 …)` 不是提交）：

| 处置 | 文档 | 原文记录的身份 | git 验证 |
|---|---|---|---|
| 复补（10） | B02 | 基础 HEAD `57de93d2a0ccef298915d980955bad66c6010ce9` ＋ 一个 `EXEC-57de93d-84478-071904` | 是提交；但无 `commit_id` 字段名，`EXEC-` 无运行台账可对账 |
| 复补 | B03 | `d905637`（2026-12-21T08:41Z 补建的索引） | 是提交 |
| 复补 | B04 | `57de93d2a0cc…` | 是提交 |
| 复补 | B05 | `361a657a68694daefb3dbf36431a9162b94e66d1` | 是提交 |
| 复补 | B06 | `fc729169140fffaea2688c17c182f0d52f5935cb` | 是提交 |
| 复补 | B07／B08／B09 | `8eb92fc`／`23566e5`／`23566e5` | 均为本仓库提交 |
| 复补 | B11 | `84bb522`／`d130fa3` ＋ 多个 `EXEC-…`＋`worktree_digest` | 是提交；缺 `commit_id` 字段名 |
| 复补 | P2-1 | 基线 `a84fb140e0ef0ff706c6bf3e9f6f556a3c81c7d5` | 是提交；但「执行时间 2026-02-14」早于仓库首提交 `635c1de`（2026-12-19），本身即说明不是绑定记录 |
| 归档豁免（8） | B10 | 整批已判 **SUPERSEDED**（PG 路线作废） | 无身份 ⇒ `B12-T3b-EX-1` |
| 归档豁免 | P2-2／P2-4／P2-5／P2-6／P2-7 | 只有 `2026-02-14` 一类日期占位或「门禁基线：P2-3 VERIFIED」 | 无任何可验证身份 ⇒ `EX-2`／`EX-3`／`EX-4`／`EX-5`／`EX-6` |
| 归档豁免 | P4／P5 | 「完成日期」写成「阶段 4/5 实施完成」，测试总数是「1215＋」的笼统口径 | 无 commit 亦无执行编号 ⇒ `EX-7`／`EX-8` |

### 判定语义（为什么不是「文里写个日期就算补了」）

- `declared` ＋ `execution_ref`：正文既要出现 `execution_id`／`commit_id` 字段名，声称的 `EXEC-…`
  又必须能在**只追加**的 `RUN-LEDGER.md` 里回读得到，否则 FAILED；
- 交叉账本为什么不能是 `CI-evidence.md`：它每轮被 `scripts/evidence.py` 整体重写，上一轮的运行
  到下一轮就不存在了，拿它当账本等于让复补引用随时间凭空失效；
- `archived-exempt`：文档内的豁免标记＋编号，与 `docs/adr/RISK-LEDGER.md` 里的登记编号**两处齐全**
  才判 `EXEMPT`；缺任一处判 FAILED（自宣布的豁免不算豁免）；
- `EXEMPT` 既不计入 `PASSED` 也不进 blockers——它只是把该项从 M8 必需资产集里除去；
- 早期用例 `test_early_documents_are_neither_dropped_nor_self_exempted` 按 `"early": true` 逐份硬校
  18 项，防止有人靠删清单条目或整批标豁免来「让缺口消失」。

### 负控（在真实文档与真实清单上扰动，`.verify-taskflow/b1-negative.log`）

| 扰动 | 判定 | 退出码 |
|---|---|---|
| 基线 | `{'PASSED': 39, 'BLOCKED': 6, 'EXEMPT': 8}` | 2（BLOCKED，因环境项） |
| P4 文档里的编号改错一位 | `[FAILED] evidence-p4：文档内未登记豁免标记` | **1** |
| RISK-LEDGER 里的登记编号改错一位 | `[FAILED] evidence-p4：台账里查不到豁免编号 … 自宣布的豁免不算豁免` | **1** |
| `RUN-LEDGER.md` 里把被引用的 `EXEC-…` 改名 | 10 份复补全红，例：`[FAILED] evidence-b07：EXEC-b7a8ef8-70077-162722 在 … 里查不到 ⇒ 该绑定不是真实运行记录` | **1** |
| 逐字节还原后复判 | 与基线一致 | 2 |

### T-3b 门禁复跑（接线后真实执行，.verify-taskflow/a11-check.log 与 a12-check.log）

| 项 | 现场 |
|---|---|
| check.sh 退出码 | 两轮均 CHECK_EXIT=0（a11 接线首轮、a12 文档回写后的收尾轮） |
| steps.tsv | 13 行全 PASSED，第 10 行 `run-ledger / PASSED`（本轮新增步，排在 evidence 之后） |
| 收尾轮运行身份 | `EXEC-e08fbf1-24418-170259`／commit `e08fbf1`／`worktree_digest 52536981cff9a186…01ee0`（timestamp 2026-12-21T17:02:59Z） |
| RUN-LEDGER | 从 1 行长到 3 行（`b7a8ef8`／`b8c0121`／`e08fbf1` 三轮各一行、无重复），即「只追加且可回读」的现场 |
| cargo test --workspace | 2167 passed / 0 failed（本批未新增 Rust 用例） |
| scripts/tests | Ran 83 / OK（含本批新增的 run-ledger 10 例与 manifest 31 例；另 2 例属并发会话在途的 `test_evidence.py`，未随本批提交） |
| poc/scripts/tests | Ran 24 / OK |
| 总验收判定 | `{'PASSED': 39, 'BLOCKED': 6, 'EXEMPT': 8}`——**`OPEN_LEGACY` 与 `NOT_RECORDED` 均为 0**，剩余 6 项全是环境／外部阻塞 |
| rustdoc | 两轮日志中 `generated N warnings` 行均为 0 条 |
| xref-check.py | XREF_EXIT=0（`.verify-taskflow/a12-xref.log`） |

### T-3b 闭合范围与仍存的边界

- 复补证明的是「本文所述内容在 `EXEC-b7a8ef8-70077-162722` 那轮真实运行的覆盖下成立且可回读」，
  **不是**「当年那次运行留有原始日志」——早期运行的逐条日志永久不可取证，这一条不会被后续任何
  绿灯抹掉；
- 8 份归档豁免是**永久性**的：阶段 2～5 时期的实施细节自此不再拥有验收级证据，需要该时期结论时
  只能以绑定完整的 B01～B12／F1～F7 与每轮 `CI-evidence.md`／`RUN-LEDGER.md` 为准；
- 日期口径：本批文档日期取本机本地时区（UTC+8），而 `RUN-LEDGER.md` 的 `timestamp` 取自 `CI-evidence.md`
  的 UTC 时间，同一行会相差 8 小时（`EXEC-b7a8ef8-70077-162722` = `2026-12-21T16:27:22Z` = 本地
  2026-12-22 00:27），非笔误；
- 台账编号的取证脚本 `.verify-taskflow/b1-probe.py`／`b1-backfill.py`／`b1-manifest.py`／`b1-negative.py`
  位于被 `.gitignore` 排除的 `.verify-taskflow/`，可复核动作已写成本节表格里的 `git cat-file` 命令；
- 本项闭合不等于 B12 达 VERIFIED：实施项 7（CI 按环境划分并真跑）仍属 B 组环境阻塞，T-1 的
  `MODLATTICE_TASKFLOW_REAL_BUILD` 门控边界与「增量尚未接进 phase4 渲染链」仍在；
- 并发在途改动：本批提交时工作树里另有其它会话为 FV-P1 改的 `scripts/tests/test_evidence.py`
  （＋35 行，`--workspace-dir` 归属与 `ignored` 计数）与 `poc/**`，**均未纳入本批提交**；上表的
  `Ran 83` 含其贡献，与本批 diff 不同源，本批自身的自测以 run-ledger 10 例＋manifest 31 例为准。

## 追加（2026-12-22，主计划阶段 8 · C1）：GP 证据入 `execution_evidence` 平台表

> 承接 A6 诚实边界里登记的「十八份 GP 证据未入库」（本文件 §A6 与对表实施项 4 的
> 旧未闭合列），并作为对表实施项 4「已闭合」列的第三支柱（A6＋A7＋C1）。

- **背景与真实副作用**：C1 之前，golden E2E 的 `examples/taskflow/src/e2e/evidence.rs::collect`
  只做 `fs::write`（交付件 `GP-Exx.json`），平台 `execution_evidence` 表对这批交付证据**零行**
  ——`EvidenceRepository::register` 未被 E2E 链调用。本批把「证据已入平台台账」从磁盘事实
  升级为库表事实。
- **落点**（提交 `2a441e5`）：

  | 文件 | 内容 |
  |---|---|
  | `examples/taskflow/src/e2e/mod.rs` | 新增 `GoldenProjectE2E::persist_evidence_ledger()`：先把 golden 运行登记成真实 `ExecutionRecord`（`ExecutionType::Verification`，Succeeded 终态，作 FK 目标行），再逐份读磁盘 `GP-Exx.json` 原文按 `ContentDigest::of_bytes` 求摘要 `EvidenceRepository::register`；`evidence_type` 取 GP 证据 ID 作分类标签；`AlreadyExists`（同 ID 异字节）作为完整性信号上浮不吞 |
  | `examples/taskflow/src/e2e/core_host.rs` | 新增 `CoreHost::workspace()` 访问器，golden 执行行复用宿主真实工作区 |
  | `examples/taskflow/src/bin/taskflow-golden-project-e2e.rs` | 交付入口 bin 接入 `persist_evidence_ledger`，失败即 `exit 1`——真实运行（含 `MODLATTICE_TASKFLOW_REAL_BUILD=1` 时的 18 份）即落库平台表 |
  | `examples/taskflow/tests/golden_evidence_ledger.rs` | 新建 2 例：另开 `SqliteStore` 只读回读（宿主句柄已释放，数据必来自磁盘 `repo.db`），断言 golden 执行行存在、回读条数==磁盘 `GP-Exx.json` 份数、逐条 `content_digest` 与磁盘原文重算一致、`artifact_reference` 为受控相对引用不含绝对路径；负控——陌生 `execution_id` 回读为空 |

- **真跑取证**（macOS arm64，HEAD 基线 `9f5a268`）：

  | 命令 | 结果 |
  |---|---|
  | `cargo test -p taskflow --test golden_evidence_ledger` | **2 passed / 0 failed / EXIT=0** |
  | `cargo test -p taskflow --test e2e_golden_project` | **9 passed / 0 failed**（无回归） |
  | `cargo clippy -p taskflow --tests --bins` | 干净（`collapsible_if` 已修） |
  | `python3 ../poc/scripts/xref-check.py` | **XREF_EXIT=0** |

- **口径与边界（不夸大）**：
  - **默认口径 15 份**：golden 默认 `phase5` fail-closed 只产 15 份证据，C1 保证「磁盘有几份、
    表里就有几份且摘要一致」的 1:1 保真；**18 类齐需 real-build**（属 C2 范畴，bin 在
    `MODLATTICE_TASKFLOW_REAL_BUILD=1` 下经本步即落 18 行）。
  - **REST 作用域回读未闭合**：golden 执行行 `tenant_id=None`（无主遗留行），`GET /api/v1/executions/:id/logs`
    是**租户作用域**内容读，按平台 fail-closed 规则对无主行不可见——本批不伪造归属。C8（见下面「C8」节）已用
    **真实租户会话**跑通 workbench 主流程浏览器回读，但**未**把 golden 遗留行的 REST 可见性翻绿（那需给 golden
    执行补真实租户归属、触本台账口径）；故该残余在 C8 后**仍未闭合**，另议。
  - **`artifact_reference` 非 CAS**：GP-E 证据行的 `artifact_reference` 现为 `evidence/GP-Exx.json` 受控相对
    引用，未转 CAS 键（属证据台账自身的残余，与本批 C4 的「Prototype 包正文入 CAS」不同一物——见下面
    「C4/C5」节，包正文已入 `content/`）。
- **C1 完成 ≠ G3 开闸**：本批只消对表实施项 4 的一条未闭合残余，不改 `acceptance-manifest` 总验收判定；
  阶段 3–5 的外部环境／授权依赖不受本批影响。

## 追加（2026-12-22，主计划阶段 8 · C6）：逐条 GT 判定事件入 `execution_evidence` 平台表

> 承接 A4 诚实边界里登记的「逐条 GT 事件未入平台链」（本文件 §A4 与对表实施项 3 的
> 旧未闭合列），作为对表实施项 3「已闭合」列的第二支柱（A4＋C6）。

- **背景与真实副作用**：C6 之前，`examples/taskflow/src/e2e/gt_report.rs` 把生成工程跑出的
  JSONL 解析成 `GtVerdict` 后就止步——平台 `execution_evidence` 表对逐条 GT 事件**零行**，
  `functional_tests_gt.rs::persist_evidence` 也只 `fs::write`。本批把「GT 事件已入平台台账」
  从磁盘事实升级为库表事实。
- **落点**（提交 `daa386d`）：

  | 文件 | 内容 |
  |---|---|
  | `examples/taskflow/src/e2e/gt_report.rs` | 新增 `verdict_payload(&GtVerdict)->Value`：把一条判定归一为可哈希 canonical 载荷（gt/test/status/recorded_test），登记摘要与事后 `verify` 共用同一口径 |
  | `examples/taskflow/src/e2e/mod.rs` | 新增 `GoldenProjectE2E::persist_gt_verdicts(gt_run_ref, verdicts)`：先建真实 `ExecutionRecord`（`ExecutionType::ModelValidation`）作 FK 目标，再逐条 register `evidence_type=GOLDEN_TEST::<gt>`、`content_digest=of_canonical(payload)`；调用方非合法 UUID 时另钉平台执行身份并保留原引用，不伪造 |
  | `examples/taskflow/tests/golden_gt_ledger.rs` | 新建 2 例（hermetic）：用 `gt_matrix()` 期望值数据驱动合成全 PASSED 报告→`adjudicate`→`persist`→另开 `SqliteStore` 回读条数==矩阵、`evidence_type` 集合匹配、逐条 `verify` 往返；负控——篡改 status 后 `verify` 必假 |
  | `examples/taskflow/tests/functional_tests_gt.rs` | 真跑主用例在落盘外接入 `register_gt_verdicts_in_platform`：`MODLATTICE_TASKFLOW_REAL_BUILD=1` 时真跑产出的 verdicts 除磁盘取证外，必须逐条落平台链并只读回读条数==判定条数 |

- **真跑取证**（macOS arm64，HEAD 基线 `fad4e86`）：

  | 命令 | 结果 |
  |---|---|
  | `cargo test -p taskflow --test golden_gt_ledger` | **2 passed / 0 failed / EXIT=0** |
  | `cargo test -p taskflow --test functional_tests_gt` | **8 passed / 0 failed**（真跑体未开 env 时早退，无回归） |
  | `cargo test -p taskflow --test golden_evidence_ledger --test e2e_golden_project` | **2 + 9 passed**（C1 基线无回归） |
  | `MODLATTICE_TASKFLOW_REAL_BUILD=1 cargo test -p taskflow --test functional_tests_gt -- --nocapture` | **8 passed / 0 failed / EXIT=0**（91.11s）：`gt_real_run_passes_every_case_against_the_generated_project` 真跑生成工程 `cargo test --test functional` worker **exit_code 0**（`EXEC-GT-REAL:gt-functional`），GT **13 条全 PASSED**（含 `gt_006b_filter_by_tag`，`all_passed:true / passed:13 / not_executed:0`）；真跑产出的 verdicts 经 `register_gt_verdicts_in_platform` 逐条落平台 `execution_evidence`，另开 store 只读回读条数==13。增量后重跑同一套 GT（`EXEC-GT-T1-AFTER`）亦 exit 0、13 PASSED |
  | `cargo clippy -p taskflow --tests --bins` | 干净（`if let Some(..).ok()` 改 `if let Ok(..)`） |
  | `python3 ../poc/scripts/xref-check.py` | **XREF_EXIT=0** |

- **口径与边界（不夸大）**：
  - **登记管道真、观测源已真跑**：hermetic 用例（`golden_gt_ledger.rs`）证明「判定→平台链登记→回读保真」
    管道为真；且 C2 已把生成工程真构建纳入可用门（`MODLATTICE_TASKFLOW_REAL_BUILD=1`），本轮已现场真跑
    `functional_tests_gt`：13 条 GT 观测由生成工程真实产生（非合成）并逐条落平台链、回读条数==判定条数。
  - **仍未开启浏览器维度**：`MODLATTICE_TASKFLOW_REAL_UI` 未设时 UI 维度按 NOT_EXECUTED 记录（属 C8/阶段 3），
    C6 不把未执行的浏览器判定伪装成 PASSED。
  - **`artifact_reference` 非 CAS**：GT 证据现为 `gt-report/<gt>.json` 受控相对引用，未转 CAS 键
    （属证据台账自身的残余，与本批 C4 的「Prototype 包正文入 CAS」不同一物）。
- **C6 完成 ≠ G3 开闸**：本批只消对表实施项 3 的一条未闭合残余，不改 `acceptance-manifest` 总验收判定。

## 追加（2026-12-22，主计划阶段 8 · C2）：golden 真链走 check.sh 记 steps

> C2 不新增产品代码，而是把 golden E2E 入口 bin 的真实构建链纳入门禁记录。

- **背景与真实副作用**：对表实施项 2／C1 边界里登记的「golden 真跑属环境门控」——C2 前
  `MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` 跑 golden bin 会**失败**：bin 默认
  用固定 `temp_dir()/taskflow-e2e`，CoreHost 在已装配的脏 `repo.db` 上重复注册 `requirement.model.create`
  v1.0.0 → `REVISION_CONFLICT` → 宿主装配失败 → 全链短路 → `persist_evidence_ledger` 报「核心宿主未装配」。
- **修复**（提交 `abacd60`）：bin 默认 data_dir 改为带 pid + Unix epoch 逐次唯一（与
  `functional_tests_gt.rs`「CoreHost 不可在同一数据目录重复装配」、C9 夹具唯一性同源）；
  `TASKFLOW_E2E_DATA_DIR` 覆写仍生效。
- **门禁取证**（macOS arm64，HEAD `abacd60`，`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1`）：

  | 事实 | 结果 |
  |---|---|
  | `bash scripts/check.sh` 整体 | **CHECK_SH_EXIT=0**（核心各步全绿，含 doc） |
  | `steps.tsv` 的 `taskflow-real-run` | **PASSED**（真实构建退出码 0，经 `run_step` 合法记录，非旁路日志） |
  | golden bin 真实构建（同一运行日志） | cargo build/test 退出码 0；tsc/vitest/vite/playwright 四步均 exit 0；verification `status=VERIFIED` |
  | C1 平台台账（同一运行） | 真实落库 **GP-E01~E18 十八条全齐**（证明 C1 「18 类齐需 real-build」已现场达成） |
  | `acceptance-manifest.py --steps <快照>` | 合计 `{PASSED:42, BLOCKED:6, EXEMPT:8}`，taskflow-real-run 由 BLOCKED 翻 PASSED |
  | tracked 快照 | `docs/implementation/acceptance/steps-macos-arm64-20261222T143434Z.tsv`（target/ gitignored，快照可被 `--steps` 复算） |

- **口径与边界（不夸大）**：
  - **总验收仍 BLOCKED**：taskflow-real-run 单 job 翻 PASSED 不等于 `acceptance-manifest` 总判 PASSED——
    余 6 项 BLOCKED 中 5 项属需 Linux 宿主／Node22／图形会话／git remote 的阶段 3 外部 job；
    另 1 项 `fv-bench` 本机有开关且能真跑，但实测不可复现（见下面「`fv-bench` 本机开关实测」节），均不得记 PASSED。
  - **单宿主单次运行**：本快照仅证明 macOS arm64 本机的 taskflow-real-run 真实通过，不声称多环境已聚合。
- **C2 完成 ≠ G3 开闸**：本批只把一条本机可达的真实副作用入台账，阶段 3–5 的外部依赖不受本批影响。

## 追加（2026-12-22，主计划阶段 8 · C4/C5）：Prototype 包正文入内容寻址存储（CAS）

> 对表实施项 4 边界（`artifact_reference`／包正文「属 C4/C5」）与本节闭合。

- **真实副作用**：注册链 `examples/taskflow/src/e2e/phase3_registry.rs` 的 `register_and_publish` 在 fs 入库后新增
  `stage_package_content`——把包树逐文件按 SHA-256 内容寻址落 `data_dir/content/`（与 SqliteStore 同源的
  ADR-014 备份单元），并落一份「relpath → 摘要」canonical 索引 blob，其 `cas:<index>` 指针写入版本行
  新列 `content_ref`（`migrations/0016_prototype_content_ref.sql`，可空、向后兼容）。内容接口以闭包注入，
  实现在领域 crate `modlattice-prototype` 的 `PrototypeLoader::{stage_content_package, resolve_content_package,
  is_content_ref}`——`package_ref` 语义与装载热路径不变（`prototype_registry.rs::package_root_comes_from_the_registry_record`
  仍绿）。
- **取证 C4**（`examples/taskflow/tests/golden_content_package.rs` 2 例，真实宿主链）：

  | 判据 | 结果 |
  |---|---|
  | 版本行携带 `cas:` 指针 | ✅ `content_ref.starts_with("cas:")` |
  | **搬走 `prototype-packages/` 后**仅凭库行 `content_ref` + `content/` 复原 | ✅ 复原 29 文件、模板 **26** 齐 |
  | 复原包按 Registry 登记摘要装载 | ✅ `PrototypeLoader::load` 阶段 3 记「比对通过」（非仅计算） |
  | 篡改 `content/` 一个包正文对象一字节 | ✅ 复原复验报 **DIGEST_MISMATCH**，拒产出被污染半成品包 |

- **取证 C5**（同文件新增 2 例，`VACUUM INTO` 快照 → 恢复到事先为空的新实例 → 退役主实例）：
  包正文入 CAS 后不再只是「由构造落入 `backup_store.rs::snapshot` 的 `content/` `copy_tree`」这一弱论据，
  而是现场真跑取证——把主实例 `repo.db`/`content/` 整体删除后，只认恢复实例自带的对象：

  | 判据 | 结果 |
  |---|---|
  | 快照 `is_recoverable()` 且物理携带 `content/` | ✅ `integrity_check=ok` + `backup/content/` 为目录（包正文随备份搬移） |
  | 主实例退役后仅凭**恢复实例** `repo.db` 读回 `content_ref` | ✅ `resolve_latest_published` 返回行 `content_ref.starts_with("cas:")`（非主实例内存态） |
  | 仅凭恢复实例 `content_ref` + 恢复的 `content/` 复原整包 | ✅ 复原 29 文件、模板 **26** 齐、`PrototypeLoader::load` 按恢复行登记摘要「比对通过」 |
  | 负控——删恢复实例 `content/` 一个模板正文对象 | ✅ 复原报 `内容对象缺失`（缺正文即 fail，不产出半成品包） |

  与 A6 备份恢复取证（`golden_backup_restore.rs`）同一「快照→空实例→退役主实例→仅凭恢复实例回读」口径；
  ADR-014「修订记录」已同步登记（AMEND 段，含 C5 显式测试落点）。
- **门禁取证**（macOS arm64，C5 提交 HEAD `28ea7f5`，`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh`）：
  `CHECK_SH_EXIT=0`；`test-workspace PASSED`（`cargo test --workspace` 现含 4 例 `golden_content_package`）、
  `taskflow-real-run PASSED`（证明 C4 的 `stage_package_content` 接入 `register_and_publish` 未破 golden 真链）、
  `doc/deps/fv-contract/fv-gate` 均 PASSED；台账 `EXEC-28ea7f5-26610-151658` 记 **2393** 例（较 C4 基线 2391 +2，即 C5 新增两例）；
  steps 快照入 `docs/implementation/acceptance/steps-macos-arm64-20261222T151951Z-C5.tsv`（target/ gitignored，快照可被 `--steps` 复算）。
- **口径与边界（不夸大）**：本批让包正文可内容寻址复原，但 `PrototypeLoader::load` 主装载入口仍以
  `package_ref` 解析出的本地目录副本为 `asset_root`（`resolve_content_package` 是独立的复原入口，供搬运/
  恢复场景与取证使用）；把热装载路径整体切成「直接读 CAS 字节」属后续演进，不宣称已完成。

## 追加（2026-12-22，主计划阶段 8 · C8）：B11 §1 主流程浏览器端到端接真实 Local 宿主

> 对表实施项 2/4 边界（REST 作用域回读、浏览器维度「属 C8」）与本节。**四段均已接真实 Local 端点**——
> 2026-12-22 本轮立证三段：「模型」全链路真跑 ＋「来源导入」新接 UI 真跑 ＋「审批」读侧接线；
> 2026-12-23 补上「生成」段的**读侧回读**（下面「C8 生成段读侧」节）。本节当时把「生成」整段记为
> 阻塞（理由：写侧 plan/run 恒 503）——**该结论只对写侧成立**，读侧取证并不依赖它，已据实改写。

- **工具链本机可闭（纠前判过保守）**：node v24.13.0、`apps/workbench/node_modules/.bin` 含
  playwright/vitest/vite/tsc、Chromium 已装（`chromium-1255`/`headless-1255`）。可复现编排脚本
  `scripts/c8-browser-e2e.sh`：临时数据目录起真实 `modlattice-local serve`（`MODLATTICE_CORS_ALLOWED_ORIGINS=http://127.0.0.1:5173`）
  → Playwright 打真实 HTTP → `sqlite3 "file:<data>/.modlattice/repo.db?mode=ro"` 只读回读。**不污染仓库**。
- **四步链真实退出码全 0**（serve 二进制自 `8a6cda0` 后无 Rust 改动；HEAD `c41fee0` 复跑现场、全链绿）：

  | 步骤 | 命令 | 退出码 | 事实 |
  |---|---|---|---|
  | tsc | `npm run typecheck` | **0** | 无类型错误 |
  | vitest | `npm run test` | **0** | 9 文件 / **55** 例全过（本轮来 3 例来源导入） |
  | vite build | `npm run build` | **0** | 产出 `dist/` 真实构建物 |
  | playwright | `npm run e2e`（真实宿主） | **0** | **7/7 通过**（含本轮新增/修正 4 例）；**2026-12-23 接入生成段后为 9/9**，见下面「C8 生成段读侧」节 |

- **repo.db 只读回读真副作用**（主实例退役前）：`models=2`、`model_revisions=2`、`executions=2`、`approvals=0`；
  两条执行均 `SUCCEEDED`：`requirement.model.create`（创建需求模型）与 `requirement.source.import`（来源导入
  新增一份 `requirement.source` 资产→models 从 1→2）。均由浏览器经**共享能力执行入口**真实落库，非合成。
  审批查询走真实 `GET /api/v1/approvals?principal=`（serve 注入 `queries.approvals`）→ 空宿主回 **200 空数组**
  （honest empty，非 503、非伪造待办）。
- **据实修正过时负控**（`apps/workbench/tests/workbench.spec.ts`）：原用例「未接线的列表端点如实显示失败」
  断言 `GET /api/v1/projects` 回 503→`failed`，但 serve 早已注入 `queries.assets`（`controllers/projects.rs:28`
  读 `state.assets()`），实测返回 **200 空列表**→`empty`——负控前提**已随接线推进而失效**，翻绿无据。
  拆成两条各据实：①「项目列表端点已接线→honest empty（且无伪造行）」（真实 200 副作用）；
  ②「端点未接线（503）绝不冒充空表→failed」——因 serve 四类列表**均已接线、无真实 503 列表可打**，
  改以真实构建产物 + `page.route` 强制 503 忠实驱动 `useResource`/`describeError` 的 503→failed 契约分支
  （MLT-10-02 §4 反伪绿不变量，非改判放行）。
- **本轮新接「来源导入」前端入口（`ModelEditor.tsx` `SourceImportPanel`）**：Analysis 页新增
  `POST /requirements/sources` 表单（默认 MARKDOWN 模板）+ vitest 3 例 + Playwright 1 例。**取证中发现并修一个真
  bug**：初版默认模板带 `sourceId:""`，真跑时 `requirement.source.import` 回 **FAILED / INVALID_ARGUMENT**
  （`record_source` 把空 `sourceId` 作为空 `name` 传入 `assets.create` 被拒）——浏览器测只断言「回执可见」会
  漏捕此失败，已改为断言 **未出现「能力执行未成功」**（真 SUCCEEDED）+ 发送前 **剔除空白 `sourceId`**
  交服务端生成（与 `requirementId` 留空生成同口径）。修后现场 `requirement.source.import|SUCCEEDED`。
- **仍未闭合（诚实边界，不宣称 C8 全闭）**：
  - **生成写侧**（2026-12-23 收窄口径：仅指写侧，**不再是整段**）：根因是**后端生成写侧端点本身即未接线的
    503 存根**——`controllers/generations.rs:104-109` `plan_generation` 与 `:112-117` `run_generation` 无条件
    `Err(RestError::unavailable())`（非按状态判定，而是硬编码占位）；且宿主**无 `POST /projects`**
    （见 `ModelEditor.tsx` `ProjectCreateNotice`）。故前端 `Execution.tsx` 虽已接 `planGeneration`/`runGeneration`，
    浏览器驱动的「生成」写入链仍断在这两个写侧存根上。属后端写侧端点缺口（非前端可补，补即凭空
    实现未经裁决的写侧特性），与 C3 同一治理类，归阶段 4 与 A 系写侧收口一并裁决。
    **但本行原写的「造不出 `generation` 记录可读」不成立**：读侧 `list/get/diff` 早已接线，而记录可由
    平台生成端口（与生产路径同一个 `GenerationRepository::save_record`）落进同一个 `repo.db`——已据此闭合读侧取证。
  - **golden REST 租户作用域回读**（C1 残余「归 C8」）：golden 执行行 `tenant_id=None`，`GET /executions/:id/logs`
    按 fail-closed 对无主行不可见——本批以**真实租户会话**跑通 workbench 主流程回读，但未把 golden 遗留行的
    REST 可见性一并翻绿（那需给 golden 执行补真实租户归属，触 C1 台账口径，另议）。故 C1 该残余不随本节关闭。
- **门禁解耦**：本节取证走 `scripts/c8-browser-e2e.sh` 独立编排，**未新增 check.sh 门禁步**（避免污染总验收语义）；
  浏览器维度作 `MODLATTICE_TASKFLOW_REAL_UI`/阶段 3 外部门控的既有定位不变。

## 追加（2026-12-22，主计划阶段 8）：阶段 2 剩余项与阶段 4/5 阻塞的逐条取证（不假装闭合）

> 目的：把「本机可闭、决策无关」与「须外部资源 / 治理—架构裁决」严格分开，留精确代码/ADR 锚点，
> 防后续以「补个实现」为名凭空写侧特性或伪造 PASSED。

- **C3（A7 发布写侧端点）— 治理裁决阻塞（已取证）**：`PrototypeRegistryRepository::publish_version`
  （`prototype_store.rs:301-401`）**已实现且状态守卫完整**（VALIDATED→PUBLISHED 真回读、DRAFT/VALIDATING/未授权
  authority→Conflict、未登记→NotFound，见 `:637-727` 两例）。缺口在 REST 侧无 `POST /prototypes/:id/publications`
  路由（`controllers/prototypes.rs` 仅 `validate_prototype` 且为 503 存根），且 `publish_version` 签名
  `(prototype_id, version, at)` **不携 tenant/actor**——计划字面「审计行记发布者/授权」需写侧审计语义裁决（同 A2 写侧收口），
  非本机可凭空定。`prototypes.rs:76-81` 不接 `POST /publications` 属该裁决未落的现状，非漏接。
- **C8-生成写侧 / C10（Server 隔离 Worker）— 架构—治理阻塞（已取证）**：
  - `controllers/generations.rs:104-109/112-117` `plan_generation`/`run_generation` 为无条件 503 存根（写侧未接）。
    **根因链补全（2026-12-23 复核）**：不止 REST 层——`crates/modlattice-runtime/src/queries.rs` 只有
    `list_generations`/`generation`/`generation_diff` 三个**读侧**方法，无 plan/run 端口方法；已注册能力里没有
    生成执行入口（`engineering.plan` 明写「只读、不落盘」，`engineering.rs:9-10`；`"generation.run"` 仅出现在
    `dispatch.rs:800` 的测试夹具，不是已注册处理器）。因此闭合写侧需新建能力契约＋工作区写盘语义
    （租户/主体/幂等/审计），属需裁决的写侧特性。**与此同时也推翻了「生成段整段阻塞」：读侧不依赖它**，
    已于 2026-12-23 本机真跑闭合（见上面「C8 生成段读侧」节）。
  - `crates/modlattice-server/src/execution_worker.rs:57-70` `WorkerManager` 为骨架；`MLT-ADR-015-execution-isolation-worker.md`
    状态 **DEFERRED**，正文明确「Server 基线固定 Linux＋bubblewrap；缺 bwrap…不退回 cwd 隔离」（:45）、「真实 Worker
    尚未交付」（:48）、且「刻意不建 `ExecutionProvider` trait，避免用本地形状猜测服务端形状」（R-009, :100）。
    故在 Darwin 上补一个进程隔离 Worker 会直接违反本 ADR 口径——属环境+架构双重阻塞，不得伪闭。
- **C7（标签增量接渲染链）— 已闭合（2026-12-23 据实改写，原先的「架构阻塞」结论作废）**：本行原写
  「`phase4_generation::execute_indexed` 无模型标签入口 ⇒ 属架构演进、本路线图不预排其代码」——**不成立**。
  `src/e2e/incremental.rs:231-250` 早就在用运行时 `MiniJinjaEngine::add_template` ＋一条 `TEMPLATES` 之外的
  `MappingRule` 做模型驱动注入，说明该通路在本仓既有口径下可行；缺的只是没人把它接进 phase4 渲染链，
  不是架构不允许。现已实现并真跑取证（见下面「C7 渲染链模型化」节），阶段 2 本机可闭项因此**多闭一项**。
- **阶段 3/4/5 — 外部资源阻塞**：node22（需 Node 22 安装授权）、linux-sandbox（需 Linux 宿主）、
  tauri-native-window（需图形会话）、remote-ci（需 git remote + push 授权）均无本机可达途径；
  `p0-environment` 亦属外部——`environment-check.py` 的三项子探针在本宿主只能出 BLOCKED／NOT_EXECUTED
  （node22 版本不符、非 Linux 故 bwrap 探针 BLOCKED、`tauri_native_window` 当时为无条件写死的 NOT_EXECUTED），
  整体 status 永不为 PASSED，且 `tauri_cli_detected` 子进程若非零会把总判由 BLOCKED 拖成 **FAILED**，故不开该开关。
  **据实跟进（2026-12-23）**：上面两个推断已分别实测——① 写死项已改为真实判定（见下面「`p0-environment` 的
  两面」节），「永不为 PASSED」的探针那半边已消除，今天仍 BLOCKED 的原因是真缺 harness／图形会话；
  ② 非零拖成 FAILED 的机制已真跑验证：子探针跑的是 `cargo tauri --version`，实测缺子命令时退出码 **101**（非 0），
  而 `environment-check.py:27` 的「工具不可用→BLOCKED」只在 `cargo` 本体缺失时命中，故原句成立。
  **再据实跟进（2026-12-23，见下面「真窗口 harness 已落地」节）**：上面两句已到现树需各纠一处——
  harness 已不再缺（`crates/modlattice-desktop/tests/native_window_smoke.rs` 已入库），真窗口今天只卡在
  「未跑」而非「未写」；而 101／FAILED 只描述缺 CLI 的宿主，本机实测 `cargo tauri --version` 退 **0**
  （`tauri-cli 2.12.3`）、预检输出 `tauri_cli_detected PASSED`，即 CLI 前提已满足。
  **据实修正（2026-12-23）**：本节原写「6 项 BLOCKED 均无本机可达途径」不准确——`fv-bench` 有本机开关
  且确实能真跑，只是量测不可复现（见下面「`fv-bench` 本机开关实测」节），应归「本机可跑但证据不稳定」
  而非「无途径」。`acceptance-manifest.py` 现仍 6 项 BLOCKED、verdict=BLOCKED（EXIT=2）。

**阶段 2 本机可闭项收口现状**：C1/C2/C4/C5/C6/C7/C9 已闭；C8 四段（模型/来源导入/审批/生成读侧）已闭、
仅生成**写侧**（与 C10 一并）如上阻塞。
**G3 仍 BLOCKED**：条件(b)（P0/P1/P2 闭合）=TRUE，条件(a)（阶段8 VERIFIED）=FALSE。解锁需用户提供外部资源
（remote+push/Linux/Node22/GUI）或对 C3／generations 写侧、golden 遗留行租户归属作治理口径裁决。

## 追加（2026-12-23，主计划阶段 2/4）：`fv-bench` 本机开关实测——跑得起来但不可复现，据实保持 BLOCKED

> 触发：排查「6 项 BLOCKED 中有没有本机可闭项」。答案是**有一条本机入口**（此前「均无本机可达途径」
> 的说法已在上节据实修正），但**同一 HEAD 三次真跑结论互相矛盾**，因此不得翻 PASSED。

- **入口与口径**：`scripts/check.sh:146-153` 在 `MODLATTICE_GATE_FV_BENCH=1` 下执行
  `cargo bench -p modlattice-formal` → `scripts/fv-bench-aggregate.py` → `scripts/fv-bench-diff.py`，
  与 tracked 基线 `scripts/fv-bench-baseline.json`（7 条，`commit_id=ed6ad70`，本机 2026-12-22T06:05Z 产出）
  比对，判定为「中位回退 >10% 即红」。该项不依赖 Linux／Node22／图形会话／git remote，属纯本机可执行步。
- **同一 HEAD 三次真跑，结果不一致**（HEAD `469473e`，其间无任何 Rust 代码改动）：

  | 次序 | 运行上下文 | 真实退出码 | 实测回退 |
  |---|---|---|---|
  | 1 | 单独跑三步链（开工时） | `BENCH/AGG/DIFF = 0/0/0` → **通过** | 7 条全部 ≤10% |
  | 2 | `MODLATTICE_GATE_FV_BENCH=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` | `CHECK_SH_EXIT=1`，记 **`fv-bench FAILED`** | 7 条**齐涨** +10.4%～+27.2% |
  | 3 | 门禁结束后再单独跑（机器已空闲） | `BENCH/AGG = 0/0`、`DIFF_EXIT=1` → **不通过** | 5 条 +10.3%～**+44.4%** |

  同一条 `registry_compile` 三轮为 7 213 973 ns（基线）→ 9 175 399 ns → 10 417 858 ns：**代码未变而量测漂移 >30%**。
  第 2 轮「七条同向齐涨」正是前序 `cargo test --workspace`／`cargo check --all-targets`／`cargo doc`
  把核心占满后的系统性偏移，而非七项彼此独立的真实回退。
- **处置（严格 fail-closed，不放行、不洗绿）**：
  - **不改判定口径**：未调 `scripts/fv-bench-diff.py` 的 10% 阈值、未加容差、未删基准条目；
  - **不重做基线**：没有把 `scripts/fv-bench-baseline.json` 刷成今天更慢的数字——那会把可能的真实回退
    与宿主噪声一起抹掉，与计划「Rejected Alternatives：改脚本放行」同源，属禁行区；
  - **还原门禁状态**：失败轮的 `steps.tsv`（含 `fv-bench FAILED`）已还原为本轮开工前的已验证快照
    （`fv-bench BLOCKED` ＋ 17 项 PASSED）；该次运行重写的两份 tracked 产物
    `docs/implementation/CI-evidence.md` 与 `docs/implementation/RUN-LEDGER.md` 一并回退，
    以免「证据绑定同次运行」被跨运行混排破坏（实施项 8 口径）。原始失败现场只留在 gitignored 目录，
    **刻意不作为文档里的可核对证据路径**（干净检出不可复现，见既有教训）。
  - 还原后复算 `python3 scripts/acceptance-manifest.py` → `ACC_EXIT=2`、合计 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`，
    与本轮开工前基线**逐项一致**；`git status` 干净——本次探查未留下任何状态损伤。
  - **随后以正常口径复跑确认健康**：`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
    `CHECK_SH_EXIT=0`，18 行 steps 中 17 项 PASSED、`fv-bench` 记 BLOCKED；`cargo test --workspace`
    **2393 passed / 0 failed** 重锚到同次运行 `EXEC-df4d32d-82004-182836`（`docs/implementation/CI-evidence.md`
    ＋`docs/implementation/RUN-LEDGER.md` 同步）。此轮**不开** bench 开关——既是先前已验证的口径，
    也避开上面证实的宿主计时噪声；steps 快照入 tracked
    `docs/implementation/acceptance/steps-macos-arm64-20261222T182836Z-df4d32d.tsv`，用 `--steps <绝对路径>`
    复算得同一 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`（快照可独立复算，非只读存档）。
- **诚实结论**：`fv-bench` 判 BLOCKED 不变。它的真实阻塞点从「默认开关没开」修正为
  「**开发宿主的时间噪声大于门禁容差**」：要闭合需一台空闲／专用 runner 上重复多轮取稳定中位
  （正是阶段 3「CI 按真实环境划分」的用途），或按 MLT-PLAN-FV-001 §1.5⑥ 把它明确定位成 CI 专属证据。
  **不得**以「三轮里有一轮绿了」记 PASSED，也不得因两轮红就断言存在真实性能回退——现有证据不足以区分二者。

## 追加（2026-12-23，主计划阶段 2）：C7 渲染链模型化——标签增量后的新实体驱动重渲染，真跑闭合

> 触发：重审上面那条「C7 架构阻塞」。结论：该结论错在把「没人做」当成「不能做」。
> 计划 §五 B12 实施项对 C7 **没有任何前置裁决**，判据是外部真实副作用，属本机可闭项。

### 实现（不碰两道已有门禁的前提下新增入口）

- `src/e2e/phase4_generation.rs`：新增 `ModelRenderInput { entities }`、`execute_indexed_with_model`（首轮）、
  `regenerate_from_journal_with_model`（原地重渲染，旧摘要**仍只取** Journal 主记录）；`generate` 多一个
  `model` 参数，渲染上下文固定注入 `model_entities`（默认路径为空清单，不留 `undefined`——缺键会被
  静默渲染成空串，把「模型没接上」伪装成「模型没有新增」）。
- **刻意不改 `TEMPLATES`**：资产漂移门禁（`phase3_prototype.rs`）以 `template_inventory()` 的
  `(templateRef, targetPattern)` 集合与 `mapping.yaml`／`project_structure.yaml` **严格相等**为判据，新增一条
  模板当场被判漂移。模型化产物走 `incremental.rs` 同一手法：运行时 `add_template` ＋一条只在模型路径
  注册的额外规则（`target_pattern = tests/tag_incremental.rs`，`priority = 110`）。
- **产物落 `tests/`**：cargo 自动发现集成测试，无需改 `src/domain/mod.rs` 的模块声明 ⇒ 既有 26 个产物逐字不变。
- `src/bin/taskflow-render.rs`：新增可重复的 `--model-entity <名>`，使该取证在干净检出上可复现（不依赖
  跑完即删的临时目录）：
  `cargo run -p taskflow --bin taskflow-render -- <目录> --reuse --model-entity Tag`。

### 证据（只认真退码与库内回读）

1. **hermetic（默认门禁内始终运行，5 例）**——`cargo test -p taskflow --lib` 全绿：
   - 默认路径不变：`execute` 仍产 `TEMPLATES.len()` 个产物、磁盘上无 `tests/tag_incremental.rs`；
   - 语义边界：`entities` 为空清单时必须退回默认产物集合（不得凭空造产物）；
   - 模型路径：`execute_indexed_with_model` 只多 1 个产物，实体名进入产物、无 `{{`／`%}` 残留，
     且**逐文件与默认渲染字节相等**；`template_inventory()` 不含模型化模板（漂移门禁未被牵动）；
   - 原地重渲染：`regenerate_from_journal_with_model` 后旧产物 Journal 摘要逐条不变、新产物已登记；
   - 负控：Journal 缺失／只含 `FAILED` 行时模型化重渲染一律拒绝，且不得先把产物写下去。
2. **真跑（受控 Worker 真实退出码）**——`MODLATTICE_TASKFLOW_REAL_BUILD=1 cargo test -p taskflow
   --test functional_tests_gt tag_incremental_model_drives` → **EXIT=0**（用例 `tag_incremental_model_drives_an_in_place_re_render_of_the_project`，91.80s）：
   - Phase 1／2 ＋十三步真实增量后，**从平台库回读**领域实体：`before = ["系统","用户"]` →
     `after = ["系统","用户","Tag"]`，差集 `["Tag"]` 驱动重渲染（不手填 `Tag`）；head 修订
     `01a29f1c-c41f-768a-…` → `01a29f1c-c4e3-7104-…`（追写新修订而非就地改写，原有实体一个不少）；
   - 重渲染落在**同一工程**，`tests/functional.rs` 字节逐字未变，旧产物 Journal 摘要逐条一致；
   - 重渲染工程真跑 `cargo build --offline` / `cargo test --offline`：`build_exit_code = 0`、`test_exit_code = 0`；
   - 原有 GT 套件 `cargo test --offline --test functional`：`gt_exit_code = 0`，13 条全 PASSED。
3. **可证伪的两项补充实测**（一次性执行，现场在 gitignored 目录，**不作为文档内可核对证据路径**）：
   - **发现性**：在 `taskflow-render` 渲染出的工程里直接 `cargo test --offline`，输出含
     `Running tests/tag_incremental.rs` → `running 2 tests` → 两条均 `ok`，证明模型化产物真被 cargo 发现并执行；
   - **变异负控**：把产物里的 `MODEL_ENTITIES` 改空后重跑 → `test result: FAILED`（报「模型化渲染必须带出
     至少一个新增实体」），恢复后 → `ok`。说明该断言非装饰性、不会空跑。

### 处置与边界

- 本轮**未**改任何门禁阈值／判定集合，**未**动 `TEMPLATES`、`mapping.yaml`、`project_structure.yaml`；
  资产漂移与 GT 矩阵双向断言保持原样且仍绿。
- 模型化入口是**可选参数**：既有三个入口（`execute`／`execute_indexed`／`regenerate_from_journal`）签名行为
  不变，调用方不传模型时逐字节相同——默认渲染链未被重写。
- C7 闭合**不等于**阶段 2 全闭：C3（发布写侧审计语义）、C8-生成**写侧**（`controllers/generations.rs:104-117` 恒 503）、
  C10（Server 隔离 Worker，MLT-ADR-015 DEFERRED）仍阻塞；阶段 3/4/5 仍需外部资源。**G3 仍 BLOCKED**。

### C7 门禁复跑（代码入 HEAD 后的真实执行）

`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh`（**不开** `MODLATTICE_GATE_FV_BENCH`，避开上面
已证实的宿主计时噪声）→ `CHECK_SH_EXIT=0`：18 行 steps 中 17 项 PASSED（含 `taskflow-real-run PASSED`）、
`fv-bench` 记 BLOCKED，**无 FAILED**；`cargo test --workspace` **2399 passed / 0 failed**（较上轮 2393 增 6：
本批 5 条 hermetic 守卫＋1 条真跑门控用例）重锚到同次运行 `EXEC-7805886-22392-190536`（`CI-evidence.md` ＋
`RUN-LEDGER.md` 同步）。steps 快照入 tracked
`docs/implementation/acceptance/steps-macos-arm64-20261222T190536Z-7805886.tsv`，用 `--steps <绝对路径>` 独立复算
得同一 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`——C7 是阶段 2 的代码／取证据缺口，
**不是** manifest 里的一个 job，因此总验收计数不变（不得拿它当「翻了一项 PASSED」上报）。

## 追加（2026-12-23，主计划阶段 2 · C8）：生成段**读侧**真跑闭合——原「整段阻塞」结论作废

> 触发：C7 的「架构阻塞」被证实是误判后，同类结论逐条重查。C8-生成段属**同一形状的误判**：
> 计划判据是「四段接真实 Local 端点 ＋ 每步后 `repo.db` 只读回读持久对象」（重点是**回读**），
> 而旧结论用「写侧 REST 端点未接线」否掉了整段取证——读侧并不依赖那两个写侧端点。

### 先只读核实通路存在（不看结论看代码）

- `crates/modlattice-rest/src/controllers/generations.rs:80-101/123-133`：`list_generations`／`get_generation`／
  `get_generation_diff` 三个读侧端点**真的转调 `state.assets()` 端口**（与 projects/models 同一路子），非存根；
- `crates/modlattice-runtime/src/queries.rs:623-700`：三者下推到 `GenerationRepository` 的
  `list_records_for_project`／`latest_record_for_request`，且 `list_generations` 强制项目作用域
  （无 `project_id` 直接 400，不跨项目全表扫）；
- `generation_records` 的**生产写入方确实存在**：`examples/taskflow/src/e2e/phase4_generation.rs:629-647`
  经 `GenerationRepository::save_record` 登记——旧口径只把它当示例侧自用，所以没进 REST 取证的视野。

### 变更

1. `scripts/c8-browser-e2e.sh` 新增**步骤 0（生成段前置）**：用平台正式渲染入口 `taskflow-render` 把
   一轮真实生成写进 serve 即将打开的**同一个** SQLite 文件（`$SITE/.modlattice/repo.db`），再回读
   `request_id`/`project_id` 注入 Playwright。`RENDER_EXIT` 非 0、库不存在、ID 取不到或形状不是
   `gen-<UUIDv7>` 一律 `exit 91`——不把脏值/空值递给浏览器去验一条不存在的记录。
2. `apps/workbench/tests/workbench.spec.ts` 新增生成段用例（填真实记录 ID →「读取差异」→
   `GET /api/v1/generations/{id}/diff`）：断言真实 HTTP **200**、面板 JSON 含该 `request_id`、差异条目含
   `"action": "UPDATED"`、且不得出现「端点未接线」；ID 未注入时**直接失败**而非跳过。
3. 同文件把原「项目列表 honest empty」升级为**真实行回读**（生成记录受 FK 约束必须挂真 Project 行，
   `GET /projects` 因而回真实一行 → `data-state=ready` ＋行内含该 project_id）；honest empty 不变量
   **不删**，改由受控空分页响应驱动（原反伪绿判据保留，不降级）。
4. `crates/modlattice-local/tests/rest_read_side_flow.rs` 新增 hermetic 正例
   `generation_records_written_by_the_platform_port_read_back_through_rest`：经平台仓储端口落一条真实
   `generation_records`（FK 前置的真 Project 行由 `ProjectRepository::insert` 造），再走真实 HTTP 断言
   列表按项目作用域回那一行、详情回同一 `plan_hash` 与 `journal_ref`、差异逐条 `UPDATED`/`UNCHANGED`
   来自落库路径，并补一条「别的项目检索应为空」证明作用域是真过滤。该文件原有的生成读侧
   只有两条负例（缺作用域→400、未知 ID→404），无一条正例——本项补的就是这个缺口。

### 真跑证据（一次性编排，非默认门禁）

`bash scripts/c8-browser-e2e.sh` → **EXIT=0 / `C8_CHAIN_ALL_GREEN=1`**：
`RENDER_EXIT/TSC/VITEST/BUILD/E2E = 0/0/0/0/0`，Playwright **9 passed / 0 failed**（22.5s）。
生成段真实记录（现场 `SITE=/tmp/mlt-c8-site.FQeUXx`）：`request_id=gen-01a29f35-f725-7419-8549-831c0d4871c6`、
`project_id=01a29f35-f70d-763a-8dc7-bf8fe4ded432`；`repo.db` 回读 `generation_records=1`（`success=1`、
`journal_ref=.modlattice/generation-journal.jsonl`），且既有三段回读不变（`models=2`/`model_revisions=2`/
`executions=2`/`approvals=0`，两条执行仍 `requirement.model.create|SUCCEEDED` 与 `requirement.source.import|SUCCEEDED`）。

- **可证伪负控（一次性实测，现场在 /tmp，故不作文档内可核对证据路径）**：把注入的 `request_id`
  换成编造的 `gen-01a29f35-0000-7000-8000-000000000000` 重跑该用例 → **FAILED（报「生成差异端点未回 200」，
  真实 404）**，说明断言绑定的是库里那一行，不是装饰性文案。
- **门内 hermetic 证据**：`cargo test -p modlattice-local --test rest_read_side_flow` → **8 passed / 0 failed**
  （新用例在内，进 `cargo test --workspace` 默认门禁）；`cargo clippy -p modlattice-local --all-targets
  -- -D warnings` 与 `cargo fmt --all --check` 均干净。
- **实测撞上的一个真实现状（据实记录，不写成「只读回读」的空话）**：刚写完的 **WAL 模式**库在 `-shm`
  尚未建立时，`sqlite3 "file:…?mode=ro"` 会报 `unable to open database file`（不是库不可读）。脚本因此
  允许回退到**仅 SELECT** 的普通连接取 ID，并把回退打到 stderr 显式记账；本轮生成段 ID 的读取即走了
  该回退（日志现 `note: 只读 URI 连接未就绪…`）。首轮取证中回退提示泄进变量污染了 `GEN_ID`，用例随即
  **真失败**而非假绿——该形状校验因此作为硬门留在脚本里。

### 脚本定稿后的复跑确认 + 默认门禁复跑（真实退出码）

把绿条件从「四步全 0」收紧为「**含 `RENDER_EXIT` 的五步全 0**」之后重跑一次，确认文档里的数字对应的是
**入库那一版脚本**，而不是中途版本：

- `bash scripts/c8-browser-e2e.sh` → **CHAIN_EXIT=0 / `C8_CHAIN_ALL_GREEN=1`**，
  `SUMMARY RENDER_EXIT=0 TSC_EXIT=0 VITEST_EXIT=0 BUILD_EXIT=0 E2E_EXIT=0`；Playwright **9 passed（14.3s）**、
  vitest **55 passed（9 文件）**；现场 `SITE=/tmp/mlt-c8-site.JLmDks`，新记录
  `request_id=gen-01a29f5d-a302-737b-a33d-716bf7a2d5d6`、`project_id=01a29f5d-a2f8-77dd-90e8-e325ea563273`，
  `repo.db` 回读 `generation_records|1`（明细 `…|1|.modlattice/generation-journal.jsonl`，`success=1`），
  既有三段不变（`models|2`、`model_revisions|2`、`executions|2`、`approvals|0`，两条执行仍
  `requirement.model.create|SUCCEEDED` 与 `requirement.source.import|SUCCEEDED`）。两次运行的记录 ID 不同
  正是「每轮真造一条」的旁证——不是把上一轮的 ID 抄进文档。
- **默认门禁复跑**：`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`**；
  `target/gate/steps.tsv` 共 18 行 = **17 PASSED + 1 BLOCKED**（仅 `fv-bench`，默认不开基准开关），**无 FAILED**；
  `cargo test --workspace` **2400 passed / 0 failed**（较上轮 2399 增 1：本批新增的生成读侧 hermetic 正例）；
  运行身份 `EXEC-31ab877-63627-195217` 同步重锚到 `CI-evidence.md` 与 `RUN-LEDGER.md`（台账只追加 1 行，
  `commit=31ab877`、`worktree_digest=6840b280e1043e1c…`、`exit=0`、`2400/0`）。本轮门禁跑在 HEAD `31ab877`
  ＋本批未提交改动的工作树上，绑定关系由 `worktree_digest` 承载，不声称代码已在该 commit 内。
- steps 快照入 tracked `docs/implementation/acceptance/steps-macos-arm64-20261222T200601Z-31ab877.tsv`，用
  `python3 scripts/acceptance-manifest.py --steps <该文件绝对路径>` 独立复算得**同一**
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`——C8 生成段读侧与 C7 一样**不是** manifest 里的 job，
  总验收计数不变（不得拿它当「又翻了一项 PASSED」上报）。
- **一次环境事件（据实记录，未改任何门禁口径）**：本批第一次跑门禁时 `modlattice/target/` 在
  `cargo test --workspace` 的 doc-test 阶段整体消失（日志现 `error[E0463]: can't find crate for
  modlattice_mcp` 与 `scripts/check.sh: line 88: target/gate/test.exit-code: No such file or directory`，
  `CHECK_SH_EXIT=1`）。排查：`scripts/` 内无 `rm -rf`／`cargo clean`；本轮会话亦未发过删除命令；磁盘余
  60 GiB 非空间耗尽——判为**仓库外的环境侧清理**，非门禁缺陷。处置：不改脚本、不清 steps，直接在同一 HEAD
  ＋同一改动集上重跑取上述绿证（冷编译全量重建）。

### 边界（不借本项宣称写侧或 C8 全闭）

- 闭合的是**生成段读侧回读**（浏览器 → 真实 Local 读侧端点 → 真库行）。生成**写侧** REST 端点仍恒 503、
  `queries.rs` 仍无 plan/run 端口方法，**未**因本项实现或宣称（见上面「阶段 2 剩余项…」节）。
- 生成记录由平台生成端口落库，**不是**由浏览器经 HTTP 写入：Local 侧不存在可用的生成写侧入口，
  凭空补一个就是绕过待裁决的写侧特性。该前置已在脚本注释与用例注释里写明，不留「像是 UI 造出来的」误读。
- 本项**未新增 check.sh 门禁步**（与既有 C8 口径一致，避免污染总验收语义）。

## 追加（2026-12-23，主计划阶段 1 附带修正）：门禁孤儿记录键 `desktop-feature-test` 并入判定

> 本批逐条对表阶段 1 时发现：计划字面列的「附带修正：`desktop-feature-test` key 不在 manifest 内」尚未落地。
> 属同一「跑了但不算数」形状——`evaluate_jobs` 只按 job→step 映射取值，没有 job 消费的键不会进总验收。

- **变更**：`scripts/check.sh` 把 Tauri feature 的 clippy、单测与文档合并为**一条** `desktop-feature` 记录（任一步
  退出码非 0 即记 FAILED 并中断）。采「并记录」而不是「新增 job」，是为了不让同一 tracked 快照在新旧
  manifest 下复算出不同计数（那会作废已登记的 42/6/8 台账声明）。未动 `acceptance-manifest.json` 的 job
  集合，也未改任何判定语义（MLT-ADR-031 第 4 条），详见该 ADR「实施跟进」节。
- **防复发守卫**：新增 `scripts/tests/test_gate_step_keys.py`（5 例）把「每个记录键都要被 manifest 消费」
  固化为断言，并用 fixture 自证该守卫能报红（含 `desktop-feature-test` 本身）与识别 `PASSED) record …`
  这类同行分支写法。整套 fixtures 由 118 → **123 例全过**。
- **门禁复跑（真实退出码）**：`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`**；
  steps 由 18 行降为 **17 行 = 16 PASSED + 1 BLOCKED**（仅 `fv-bench`）**无 FAILED、无孤儿键**；
  `cargo test --workspace` 仍 **2400 passed / 0 failed**；运行身份 `EXEC-e93d1dd-80619-201325`；快照入 tracked
  `docs/implementation/acceptance/steps-macos-arm64-20261222T201841Z-e93d1dd.tsv`，独立复算得同一
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`——**计数不变**是本项未改判的直接证据。
  （该轮跑在 HEAD `e93d1dd` ＋本批未提交改动的工作树上，绑定关系由台账里的 `worktree_digest` 承载。）
- **顺手一项仓库卫生**：`modlattice/scripts/__pycache__/*.pyc` 等 9 个字节码文件历史上误入版本库，导致任何
  一次本地跑测试都会把工作树弄脏（「干净」不再可判）。本轮解除追踪并在根 `.gitignore` 补 `__pycache__/`
  与 `*.pyc` 规则；不删任何源文件、不影响任何门禁判定。

### 同一条记录里顺带关掉的两列对表欠账（实施项 6 与 8）

逐项对表本批前面「九项对表」那节时，发现两列「未闭合」已经陈旧：

- **实施项 6（工程质量门禁）——`cargo doc` 不覆盖 Tauri 树**：5/9 的 `cargo doc --workspace --no-deps`
  只走默认 features，`modlattice-desktop --features desktop` 下的断链与私有项链接从不被 rustdoc 检。已把
  `env RUSTDOCFLAGS="-D warnings" cargo doc --locked -p modlattice-desktop --features desktop --no-deps` 并入
  `desktop-feature` 链（同样不新增 key，守卫用例仍绿）。**先实测再进门禁**：单独跑该命令
  → `DOC_EXIT=0`（Tauri 树文档本来就干净，无需修警告）；入链后的整轮门禁也回 `CHECK_SH_EXIT=0`。
  缺 Tauri 系统依赖的宿主上该步随 `desktop-feature` 一起记 BLOCKED，不伪称已验。
- **实施项 8（证据绑定）——「18 份早期文档未绑定」已不成立**：按当前清单复算，34 项资产里标 `early`
  的 18 份已全部收敛（10 份 `declared` ＋ `execution_ref` 且编号在 `RUN-LEDGER.md` 可回读，8 份
  `archived-exempt` 且豁免编号在 `RISK-LEDGER.md` 已登记），**`OPEN_LEGACY` 出现 0 次**。同时把本行
  引用的自测例数由旧的 23 例订正为现值 **31 例**（`python3 -m unittest scripts.tests.test_acceptance_manifest`）。
- 两列改写都只拆「已不成立的旧说法」，**不拿它当翻绿**：6 项 BLOCKED 全是环境／外部维度（属实施项 7），
  总验收仍 `ACC_EXIT=2`／verdict BLOCKED。
- **定稿后的整轮门禁复跑**：`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`**；
  steps **17 行 = 16 PASSED + 1 BLOCKED**、无 FAILED；`desktop-feature` 记录明细为「Tauri feature clippy
  -D warnings、cargo test 与 rustdoc 均退出码 0」；`cargo test --workspace` **2400 passed / 0 failed**；运行身份
  `EXEC-ce112a7-93591-202449`；快照入 tracked `docs/implementation/acceptance/steps-macos-arm64-20261222T203137Z-ce112a7.tsv`，
  独立复算仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`。

## 追加（2026-12-23，主计划阶段 1「同步改自测」条）：外部证据记录器的 fail-closed 用例

> 逐条对表阶段 1 时发现的第二处未落地项：计划要求「改门禁后自测同 commit，必须保留等强度替代断言
> （如「external 未记录仍不得计入 PASSED」的正反用例）」。`check.sh:195-213` 的 `remote-ci`／
> `tauri-native-window` 记录入口当时只有代码，**没有任何用例钉住它的 fail-closed 行为**——补入口而不
> 补卡口，等于把「总验收数学不可达」换成「本机可把入口点成 PASSED」的新风险。

- **`scripts/tests/test_gate_recorders.py`（新，6 例）**：不匹配脚本文本，而是把 `check.sh` 里那两小段
  bash **抽出来交给真实 bash 解释器执行**（桩 `record`／`run_step` 收住写出的键·状态·明细）：开关不开
  ⇒ 一条记录都不许写；开而无 CI 标志 ⇒ 只能 BLOCKED；开且 `GITHUB_ACTIONS=true` ⇒ 才允许 PASSED 且明细
  须带 `run=/repo=/head=` 可回读标识；无 smoke 用例／无 tauri CLI／无图形会话的宿主上 tauri 只能 BLOCKED
  （明细含「冒充」字样）。另有一条全文扫描拦「在判定块外面抢补一行 `record … PASSED`」。
- **变异注入实测（三个变异，跑完逐字节还原，`git diff --quiet scripts/check.sh` 判 byte-exact）**：
  A 把 remote-ci 的 BLOCKED 改 PASSED → **报红 1 例**；B 把 tauri 的 BLOCKED 改 PASSED → **报红 2 例**；
  C 在开关判定之前抢记 remote-ci PASSED → 初版实现只截 `if…fi`，该变异**确实溜过去了（EXIT 仍 0）**，
  据此把抽取区间放宽到整个记录器小节并补上全文扫描，改后 C 也被抓红（`MUTC_EXIT=1`）。这条溜号与修复
  写进文档，是因为它同时是「守卫自己曾经不足」的现场。
- **`scripts/tests/test_acceptance_manifest.py` +2 例（凑成计划要求的正反一对）**：正——有真实 PASSED
  记录的 external job 必须把判定翻到 `PASSED`／退出码 0（否则补记录器就是白做）；负——单宿主绿不得把
  未跑的平台抹出阻塞清单（该例同时实测出 `external` job 未记录映射为 `BLOCKED` 而非普通 job 的
  `NOT_RECORDED`，断言按实现写）。整套 fixtures 由 123 → **131 例全过**（`Ran 131 tests / OK`）。
- **两轮门禁复跑（真实退出码，非旁路日志）**：
  1. 干净树、HEAD `f210c04`（即 `fix(gate)` 与 `docs(gate)` 已入库那一刻）→ **`CHECK_SH_EXIT=0`**，
     `EXEC-f210c04-08600-203802`，17 行 = 16 PASSED + 1 BLOCKED，2400 passed / 0 failed，快照
     `docs/implementation/acceptance/steps-macos-arm64-20261222T204207Z-f210c04.tsv`；
  2. HEAD `446218f`（本批自测入库后）→ **`CHECK_SH_EXIT=0`**，`EXEC-446218f-19546-204658`，同样 17 行
     （16 PASSED + `fv-bench` BLOCKED）无 FAILED，门禁内 `scripts/tests 自测` 那一步的日志即为
     `Ran 131 tests`，`cargo test --workspace` 仍 **2400 passed / 0 failed**；快照
     `docs/implementation/acceptance/steps-macos-arm64-20261222T212241Z-446218f.tsv` 独立复算仍
     `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`、`OPEN_LEGACY` 0 次。
- **边界（不拿本项当翻绿）**：本轮只补「入口不可被本机点绿」的卡口，**没有**把任何 external job 翻成
  PASSED——`remote-ci`／`tauri-native-window`／`linux-sandbox`／`node22-browser-baseline` 仍受外部资源
  限制（无 remote／非 Linux／本机 Node 24），总验收仍 BLOCKED。本轮亦不新增 check.sh 记录
  键（`test_gate_step_keys.py` 的孤儿键守卫仍绿），因此计数不变就是未改判定的旁证。
- **顺手一条现场更正**：判定 `tauri-native-window` 前提时实测发现 `command -v cargo-tauri` 有值
  （`/Users/wangqingsong/.cargo/bin/cargo-tauri`），**与基线里「无 tauri CLI」那句不符**；该 job 当前
  真实卡的是 `crates/modlattice-desktop/tests/` 目录不存在（即「真窗口 smoke harness 未建」，MLT-ADR-031
  已将其列为剩余实施项）＋需真正图形会话跑起来。两项本批均未实现，故本行仍记 BLOCKED；更正只为了
  不把「缺工具」当成阻塞理由误报。

## 追加（2026-12-23，主计划阶段 1 残余＋阶段 3「聚合」）：记录器有实现但无触发入口，以及 steps 快照／合并工具落地

定位手段只有一条 grep：`grep -rn "MODLATTICE_GATE_REMOTE_CI\|MODLATTICE_GATE_TAURI_WINDOW"` 全仓——结果只命中
`scripts/check.sh` 与 `scripts/tests/test_gate_recorders.py`，`.github/workflows/ci.yml` 一次都没出现。

### 这一轮补的是上一节的反向形状

- 阶段 1 那批关掉的是「记录了却无人消费」（`desktop-feature-test` 孤儿键）；本批实测发现同一个门禁里还留着
  「**有人消费但无人触发**」：`remote-ci`／`tauri-native-window` 两个记录器**在 `check.sh` 里实现完了，但
  workflow 从不设对应开关**——即使真 runner 具备条件（Actions 自带 `GITHUB_ACTIONS=true`、macOS job 有图形会话），
  这两条记录仍永远 `NOT_RECORDED`→BLOCKED。换句说：MLT-ADR-031 宣称的「总验收数学不可达已解除」当时**并未真正
  解除**，只是把判定器修好了而没人按下开关。
- 同样在本机可闭范围内排查过的其余缺口：仓内**没有任何 steps 快照／聚合工具**（`ls scripts/` 无 `steps-*`），
  tracked 的 9 份快照也没有「runner·commit·exec」对表文档；而 `acceptance-manifest.py::parse_steps`（`:102-111`）
  对同键**静默取末条**——直接 `cat` 多份 steps 会让一台的 FAILED 被另一台的 PASSED 悄悄盖掉。这两件都是
  阶段 3「聚合」的前置，不依赖外部资源，因此本批一并闭。

### 变更

- `.github/workflows/ci.yml`：新增**开关消费矩阵**注释块，把 9 个 `MODLATTICE_(GATE|REQUIRE)_*` 开关逐条登记为
  `job: <名>`／`no-runner:`／`internal:`（6/2/1）；`check` job 加 `MODLATTICE_GATE_REMOTE_CI: "1"`，`desktop-native`
  job 加 `MODLATTICE_GATE_TAURI_WINDOW: "1"`（与原有 `MODLATTICE_GATE_DESKTOP` 共存）；四个跑 `check.sh` 的 job 各加
  `python3 scripts/steps-snapshot.py`（`if: always()`）步骤，artifact 路径补 `modlattice/docs/implementation/acceptance/`；
  两处 grep 键集扩充 `remote-ci|tauri-native-window`；`desktop-native` 的边界注释与「Declare what this job does NOT
  prove」文案改为明写 `tauri-native-window` 在无图形会话时记 BLOCKED。
- 新脚本 `modlattice/scripts/steps-snapshot.py`：命名即身份 `steps-<host>-<UTC stamp>-<commit>.tsv`；steps 缺失／
  为空／同键互斥状态 → 退出 1；**commit 在 `RUN-LEDGER.md` 无行 → 退出 1**（不让身份不明的记录入档）；同名异内容
  无 `--force` 拒绝覆盖；自动维 `docs/implementation/acceptance/INDEX.md`（同文件只替换自己那一行）。
- 新脚本 `modlattice/scripts/steps-merge.py`：只收符合上述命名的快照（命名不合法→退出 1）；合并产物**每 key 单条**
  且 detail 带 `host=/commit=` 溯源；同键异状态判为冲突 → 退出 2 且**不落盘**，冲突报告留双方原文；已裁决行必须
  `--resolve KEY=STATUS` 配 `--note KEY=依据`，且裁决状态属于候选集；execution_id 查不到写 `exec=?` 而不编造。
- 新文档 `modlattice/docs/implementation/acceptance/INDEX.md`：10 份快照（9 份历史 ＋ 本轮）的 runner／commit／
  execution_id 台账（两份早于命名约定的快照人工补登并写明命名缺陷），并明写「没有任何一份快照来自远端 CI」；
  `test_steps_snapshot.py::TrackedRepoTest` 断言该表与目录里的文件**一一对应**（不只 fixture 自证）。
- 三个测试模块共 38 例：`test_ci_workflow_switches.py`（10）／`test_steps_snapshot.py`（16）／`test_steps_merge.py`（12）。
  开关守卫断言脚本消费集与矩阵登记集**双向相等**、`job:` 声明等于实际 env、跑门禁的 job 必须有快照步骤且
  artifact 含 tracked 目录；命名交叉用例把「两脚本对 `steps-<host>-…` 的理解一致」锁住（该用例首轮即抓到
  `host_id()` 产 `linux-x86_64` 而被合并器判非法的真实缺陷，故 `NAME_RE` 的 host 字符类补下划线）。

### 真跑证据（只认退出码与产物，不拿解析当执行）

1. **定稿门禁**（本批代码／配置／守卫均已在工作树内；两份文档新节按该轮结果回写）：
   `MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
   **`CHECK_SH_EXIT=0`**；`target/gate/steps.tsv` 终态 17 行 = **16 PASSED + 1 BLOCKED**（`fv-bench`）、无 FAILED，
   含末行 `taskflow-real-run	PASSED`；运行台账 `EXEC-a83dbc6-49849-230632`（退出码 0／2400 passed／0 failed）；
   门禁内 `scripts/tests 自测` 那一步的日志即为 **`Ran 169 tests / OK`**（基线 131 → 本轮 +38），即新守卫用例
   确实跑在真门禁里而非旁路日志。
2. **快照 dogfood**：本轮快照 `docs/implementation/acceptance/steps-macos-arm64-20261222T230927Z-a83dbc6.tsv`
   由 `steps-snapshot.py` 自己产出（`SNAP_EXIT=0`，现场做台账反查与命名校验），回显
   `runner=macos-arm64 commit=a83dbc6 execution_id=EXEC-a83dbc6-49849-230632 计数={'PASSED': 16, 'BLOCKED': 1}`；
   再用 `acceptance-manifest.py --steps <绝对路径>` **独立复算**得 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、
   **`ACC_EXIT=2`**、`OPEN_LEGACY` 0 次——计数与历轮一致，说明本批未新增也未删减必需项。
3. **合并正例**（三份 tracked 快照）：`steps-merge.py --input …ce112a7.tsv --input …f210c04.tsv --input …a83dbc6.tsv`
   → `MERGE_EXIT=0`，`# inputs=3 份快照 / keys=17`，每 key 单条且 detail 同时带三个 `commit=` 溯源头。
4. **冲突负控**（真实两状态）：macos 真实快照的 `fv-bench BLOCKED` 上合成一份 Linux 快照的 `fv-bench PASSED` →
   **`CONFLICT_EXIT=2`** 且经 `[ -f 输出文件 ]` 实测**未落盘**；冲突报告逐行保留双方原文（status／host／commit／
   文件名／detail）并给出处置提示「不得手改快照其中一份来对齐」。
5. **裁决正例**：加 `--resolve fv-bench=BLOCKED --note fv-bench="…"` → `RESOLVE_EXIT=0`，得 18 个 key，裁决行原文
   `fv-bench	BLOCKED	裁决：…｜候选：BLOCKED@macos-arm64/a83dbc6；PASSED@linux-x86_64/abcdfff`；再喂回
   `acceptance-manifest.py --steps /tmp/mtest/merged.tsv` → **`ACC_EXIT=2` 且合计仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`**，
   BLOCKED 明细行直接带着裁决依据——即「凭空造一台 runner 的 PASSED」翻不动判定，必须留人工裁决痕迹。

### 边界（本批不把任何 external job 翻绿）

- **没有一份证据来自 GitHub Actions**：仓库无 remote、未推送，本批 workflow 变更**从未在真 runner 上执行过**；
  `yaml.safe_load` 解析通过只证明文件语义合法，不证明那些 job 跑绿。因此 `remote-ci`／`tauri-native-window`／
  `linux-sandbox`／`node22-browser-baseline` 四项**仍 BLOCKED**，总验收仍 `ACC_EXIT=2`。
- `p0-environment` 在本机必 BLOCKED（`environment-check.py` 硬要求 node22／linux bwrap／tauri 真窗口，本机
  Node 24 且非 Linux）；`fv-bench` 维持 BLOCKED（三轮实测不可复现，本批未开 `MODLATTICE_GATE_FV_BENCH`）。
- 唯一「本机接近可达」的是 `tauri-native-window`：`~/.cargo/bin/cargo-tauri` 实测存在（`tauri-cli 2.12.3`）、
  `crates/modlattice-desktop` 为真 Tauri 2 装配，但仍缺 `tests/native_window_smoke.rs` harness 且需真图形会话
  跑起来（会在用户桌面弹出真实窗口）——**需用户许可，本批未擅自实施**，因此开关入口先接上而记录仍诚实 BLOCKED。
- 未动 `acceptance-manifest.json` 的 job 集合、未降级任何 `required`、未删 job、未手改 steps；计数不变即本批
  未改判定语义的旁证。

## 追加（2026-12-23，主计划阶段 1 line 32 收尾）：`p0-environment` 的两面——记录器从未真跑过，探针则写死了永不可翻绿

计划 line 32 原文是两个子句：「`environment-check.py:85-87` 写死项改真实探测」＋「`check.sh:4,40` 的 pipefail 中断
使 `MODLATTICE_REQUIRE_P0_ENV=1` 探测非零不整体中断门禁、按真实状态记录」。上一批只做了后者的代码改动，
**两者都没被执行验证过**（本文件当时只写「`p0-environment` 在本机必 BLOCKED」的推断）。本轮把两面都补到可证伪。

### 缺口一：开了开关会怎样，此前零证据

真跑预检（无桩，本宿主 macOS arm64 / Node 24）：`python3 scripts/environment-check.py` → **退出码 1**，
`status=BLOCKED`，9 项子探针为：`rust`/`cargo`/`npm`/`rmcp_features_compile`/`remote_mcp_lifecycle`/
`tauri_cli_detected` **PASSED** ＋ `node22` **BLOCKED**（当前版本不满足验收基线）＋
`linux_bwrap_namespace_mount` **BLOCKED**（当前不是 Linux）＋ `tauri_native_window` **NOT_EXECUTED**。

记录器行为由 `scripts/tests/test_gate_recorders.py::P0EnvironmentRecorderTests`（7 例）固定：把 `check.sh` 里
`MODLATTICE_REQUIRE_P0_ENV` 那一小节**抽出来交给真实 bash 执行**，只 PATH 桩 `environment-check.py`（桩内把
`python3 -c` 转给真解释器，否则连 status 回读这一步都是假的）。逐态断言：

- 开关不开 ⇒ 零记录（不冒充通过也不冒充阻塞）；
- 预检非零退出 ⇒ 门禁**不被点断**，且留 `p0-environment BLOCKED`＋来源 `status=BLOCKED`；哨兵行（块后的
  `record after-probe PASSED`）证实后续仍在跑——旧写法在 `set -euo pipefail` 下正好死在这里；
- `status=FAILED` ⇒ 记 FAILED，不得静默降为 BLOCKED；全绿 ⇒ 才允许 PASSED；
- 输出读不到（空行／非 JSON）⇒ BLOCKED 且写 `status=UNKNOWN`，不得当通过；
- **自相矛盾**（自称 `PASSED` 却退出码非 0）⇒ 不得记 PASSED。这是本轮跑出的真空子：旧写法只看 JSON，
  该用例首轮即红，据此在 `check.sh` 补了 `env_exit=${PIPESTATUS[0]}` 与交叉印证分支。

### 缺口二：`tauri_native_window` 被无条件写死，导致 `p0-environment` 永无 PASSED 路径

旧代码是一个不分青红皂白的 `results.append({"name": "tauri_native_window", "status": "NOT_EXECUTED", ...})`：
即使 harness 已建、图形会话齐备，预检也只会永报 NOT_EXECUTED → `p0-environment` 在**任何**机器上都不可能
PASSED。这与上一批查出的「记录器有实现但无触发入口」同族，只是位置在预检里。现改为 `tauri_window_probe()`：

- 三层前提逐项实查（harness 文件存在、`tauri_cli_detected` 本轮真为 PASSED、Darwin 或有 DISPLAY／WAYLAND），
  缺哪项就在 `reason` 里点名哪项；本轮真跑输出的 reason 已从旧「需图形会话环境，本机未执行」变成
  「缺真窗口 smoke 用例 native_window_smoke.rs」——**这就是写死与探测的区别，前者连缺什么都不肯说**；
- 前提齐备但未开 `MODLATTICE_GATE_TAURI_WINDOW` 时仍记 NOT_EXECUTED，**不调任何命令**（由用例断言
  `self.calls == []` 守住）：预检无权擅自弹出用户桌面的真窗口，要跑必须显式授权；
- 开关开了才真跑 `cargo test -p modlattice-desktop --features desktop --test native_window_smoke`，按退出码
  报告（FAILED 不降级为 BLOCKED）；该命令与 `check.sh` 的记录器逐字对齐，由
  `test_environment_check.py::test_probe_command_is_the_same_one_the_gate_recorder_runs` 防漂移；
- 顺手把总状态聚合抽成 `overall_status()`，并把此前**从未被使用**的 `environ` 参数真正接上（旧签名
  `check_environment(runner, environ, system)` 收了 env 却不用，本轮才有消费点）。

配套 9 例守卫（`TauriWindowProbeTests`），含一条 16 组合全扇扫：任何 `PASSED` 必须伴随一次真实的
`WINDOW_SMOKE` 调用。变异负控：把 `tauri_window_probe` 强制改回写死 NOT_EXECUTED →
`test_overall_status_can_turn_passed_once_every_probe_is_green` 报红（`mutant: ran 16 failures 1`），
即该用例能拦住退化而不是只自证当前实现。

### 一条被实测推翻的推测（写进台账防再造）

上一轮曾在 `ci.yml` 矩阵与 ADR-031 里写「缺 tauri CLI 时该探针记 BLOCKED『工具不可用』而非 FAILED」——
**错了**，本轮实测推翻：子命令缺失时 `cargo tauri --version` 退码 **101**（拿不存在的子命令复跑同样 101），
命中 `environment-check.py:31` 的「非 0 即 FAILED」；`:27` 的 FileNotFoundError→BLOCKED 只在 `cargo` 本体
缺失时命中。所以原句（缺 CLI 会把 p0 拖成 FAILED 并压红核心门禁）成立，已按实测数字回改两处文本。

**同一行的结论在现树上已不适用（就地加注）**：上述机制仍适用于缺 CLI 的宿主，但**不适用于本机**：
本轮实测 `command -v cargo-tauri` 有值、`cargo tauri --version` 退 **0**（`tauri-cli 2.12.3`），预检现场
输出 `tauri_cli_detected PASSED` → 真窗口的本机瓶颈从来不是 CLI，而是 harness 一行未写（已补，
见下面「真窗口 harness 已落地」节）。不得再拿「缺 CLI → 101」当本机 `tauri-native-window` 的阻塞理由。

### 真跑证据（定稿轮，只认退出码与落盘记录）

1. **定稿门禁**：`MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
   **`CHECK_SH_EXIT=0`**；steps **18 行 = 16 PASSED + 2 BLOCKED（`p0-environment`、`fv-bench`），无 FAILED**；
   `p0-environment` 行原文 `完整 P0 环境预检存在未执行／阻塞项（status=BLOCKED）`，且其后 13 步（fmt →
   taskflow-real-run）全部照常记录——这是「非零预检不再点断门禁」的端到端证据，不只有哨兵用例；
   同轮 `scripts/tests 自测` 步骤日志为 **`Ran 185 tests / OK`**（基线 169 → ＋7 记录器 ＋9 探针），
   `cargo test --workspace` 仍 **2400 passed**。
2. **独立复算**：本轮快照 `docs/implementation/acceptance/steps-macos-arm64-20261223T004112Z-1c39a18.tsv`
   （由 `steps-snapshot.py` 自己产出，身份 `EXEC-1c39a18-85244-003852`）喂 `acceptance-manifest.py --steps <绝对路径>`
   → **`ACC_EXIT=2`、合计仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`OPEN_LEGACY` 0 次**。
   关键旁证：**开不开 `MODLATTICE_REQUIRE_P0_ENV` 都不改总验收计数**（该 job 是 conditional，无记录与记录
   BLOCKED 同样落 BLOCKED）→ 本批既没把门禁压红，也没伪造成绿；变的只是 `p0-environment` 的明细从
   「环境/外部阻塞：…」换成预检真实回读的 `status`。
3. **不弹窗口**：本轮全程未创建 `native_window_smoke.rs`，真跑预检时 `tauri_native_window` 因缺 harness 直接
   NOT_EXECUTED（不执行任何命令），用户桌面未被弹窗口。
4. **记录器块在真宿主无桩直开**（补上“只有桩证据”那一块）：把 `check.sh:211-221` 原样取出交给真实 bash，
   只把 `record` 定义成本地写 steps 文件的实现、`run_step` 定义成只打印不执行（全程不调 cargo/tauri 命令），`export
   MODLATTICE_GATE_TAURI_WINDOW=1` 后执行 → `BLOCK_EXIT=0`，记录为
   `tauri-native-window\tBLOCKED\t缺真窗口 smoke 用例（native_window_smoke.rs）／tauri CLI／图形会话：不以 feature 编译冒充真实窗口`，
   且 `run_step` 包装器未被调用——即本机开了开关也不会去拉真窗口。

### 边界（本批不翻任何一项）

- `p0-environment` 仍 **BLOCKED**：node22／bwrap 两项真缺（需 Node 22 安装授权与 Linux 宿主），真窗口需
  harness ＋图形会话授权；本批只把「永不可翻绿」的写死消除，使这些外部条件一旦满足就能自然进 PASSED。
- 4 项 external job（`linux-sandbox`／`node22-browser-baseline`／`tauri-native-window`／`remote-ci`）判定不变，
  仍全 BLOCKED；总验收仍 `ACC_EXIT=2`，`B12_VERIFIED` 与 G3 未开启。
- 开头对表九项里那行历史取证（完整引了旧原因文本「…需图形会话环境，本机未执行」）保留原样不改，
  不重写历史；本轮真跑输出的 reason 已是「缺哪一前提」，以本节为准。上面「阶段 3/4/5」那条里的
  「写死 NOT_EXECUTED」已就地标成「当时写死」并补了跟进。

## 追加（2026-12-23，主计划阶段 1 附带修正）：证据路径可复现核查——把「只写已入库路径」从散文变成判定

> 触发：本轮要在干净 worktree 里复跑门禁守卫（计划 Test Plan「干净 worktree 复跑 xref」），顺手核
> `MDP0-evidence.md` §11 那条方法学结论「任何 ADR／报告的 Validation Evidence 一律只写已纳入版本控制的
> 路径」——它当时只让 ADR-027/028 改对了三处，**没有任何判定器守着**，同类失效可再犯而无人与告警。

### 缺口与手段

- 该纪律此前只靠写文档的人自觉：`xref-check.py` 只校 ADR 的 Validation Evidence 章节与 PoC 报告
  front-matter，**不看证据文档正文里的反引号路径**；`acceptance-manifest.py` 只校 34 项资产的路径存否。
  也就是说「在 `B12-evidence.md` 里写一条本机才有路径当现场」不触任何红灯。
- 新脚本 `modlattice/scripts/evidence-paths-check.py`（只读，不改任何文件）：在 `git ls-files` 的 tracked
  集合里解析每个被反引号声称存在的路径，允许三种常见写法（crate 内相对、省略扩展名的模块名、目录式
  提及）并剥掉 `:行号`／`@commit` 后缀；解析不到且未登记豁免 → 退出码 1。
- 新台账 `modlattice/scripts/evidence-paths-exemptions.json`：豁免必须可审——逐条带 `category`＋不少于
  16 字的 `reason`；除 `gitignored-artifact`（由 `git check-ignore` 现场证明）外一律要给 `verified_by`，
  且 `verified_by` 自身必须能在 tracked 里解析（白名单式自宣布不算豁免，与 `acceptance-manifest.py` 的
  归档豁免同一口径）；条目失效（路径已可解析或已不再出现）→ 退出码 2，逼着随仓库演进清账。
- **不新增 steps 记录键**：核查经 `check.sh:35` 既有的 `fixtures-scripts`（`python3 -m unittest discover
  -s scripts/tests`）步真跑，故未动 `acceptance-manifest.json` 的 job 集合，也不改任何判定阈值。

### 真跑取证（只认退出码，不拿解析当执行）

1. **主树全量**：`python3 scripts/evidence-paths-check.py` → **`EVP_EXIT=0`**，扫 **73 份** tracked 证据
   文档／ADR 正文共 **914 个**路径声称（含本节自身写的每一个文件——该计数随文档行文浮动，故只以
   本批定稿提交为准），其中 **866 个**直接在 tracked 集合里解析得到，剩下 **48 处**由 **30 条**豁免
   覆盖（同一文档里重复出现同一文件算多处）：
   `gitignored-artifact` 13／`superseded-batch` 5（均为已作废的 B10 PostgreSQL 侧）／`planned-or-normative` 4／
   `generated-project-output` 3／`quoted-source-text` 3／`stale-assertion` 1／`historical-mention` 1，
   19 条带 `verified_by`（共指向 21 个仍存在的 tracked 文件）。
2. **守卫用例**：`scripts/tests/test_evidence_paths_check.py` 20 例（抽取口径 4／解析 4／判定行为 6／
   豁免证明 2／台账 schema 3／真仓 1），`python3 -m unittest discover -s scripts/tests -p 'test_*.py'` →
   **`Ran 205 tests / OK`**（基线 185 → 本批 ＋20）。
3. **干净 worktree 复跑**（计划 Test Plan 那一条的首次真实执行，`git worktree add --detach … HEAD`；该树里
   无 `target/`、无 `_raw/`、无 `node_modules/`）：`xref-check.py` **EXIT=0**、`scripts/tests` **205 例 OK**、
   核查器自身 **`EVP_CLEAN_EXIT=0`**；同时 `steps-snapshot.py` 因无 `target/gate/steps.tsv` **fail-closed
   退出 1**、`acceptance-manifest.py --field verdict` → **`BLOCKED`／退出码 2**（干净检出里没有本轮记录，
   因而不得声称通过）；取完即 `git worktree remove --force` 回收，主工作树未动。
4. **变异负控**（均在上述 worktree 内做，事后逐件复位）：向 `B12-evidence.md` 追一条指向不存在文件的
   悬空路径（临时构造，不入库也不当证据）→ 退出码 **1** 且报告行逐字列出该路径原文；把 ADR-013
   豁免的 `verified_by` 换成不存在的路径 → **2**（“verified_by 自身解析不到”）；凭空追一条无关豁免 →
   **2**（“失效豁免”）；复位后再跑 → **0**。即本核查不是装饰性断言，判定器也不靠自觉。
5. **门禁复跑（核查器入库后的首轮，HEAD `5d30d7e`）**：`MODLATTICE_REQUIRE_P0_ENV=1
   MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`**，
   `target/gate/steps.tsv` **18 行 = 16 PASSED + 2
   BLOCKED、无 FAILED**；门禁日志第 28 行为 **`Ran 205 tests in 5.526s`**，即上面那 20 例是跑在门禁的
   `fixtures-scripts` 步内（不是旁路日志）。快照由 `scripts/steps-snapshot.py` 自己产出（dogfood）→
   `docs/implementation/acceptance/steps-macos-arm64-20261223T011123Z-5d30d7e.tsv`，与现场 steps **逐字节
   相同**、`INDEX.md` 自动追加该行执行身份 `EXEC-5d30d7e-38602-010635`；再以该快照独立复算
   `python3 scripts/acceptance-manifest.py --steps <绝对路径>` → **`{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／
   `ACC_EXIT=2` 不变**。
6. **本批定稿轮复跑**（含 `--steps` fail-closed 修正与上面那 3 例新守卫，HEAD `f11d613`）：同命令
   → **`CHECK_SH_EXIT=0`**、steps 仍 **18 行 = 16 PASSED + 2 BLOCKED**（仅 `p0-environment`／`fv-bench`
   仍 BLOCKED）；`target/gate/gate.log:28` → **`Ran 208 tests in 6.095s`**。快照
   `steps-macos-arm64-20261223T012431Z-f11d613.tsv`（执行身份 `EXEC-f11d613-59069-012048`）与现场逐
   字节相同，独立复算仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／退出 **2**。

### 三个实测拓出的真问题

- **目录专用 gitignore 模式与本机状态耦合**（判定器自己的缺陷，首轮即红）：`modlattice/.gitignore:7` 的
  `/docs/implementation/_raw/` 与前端 `dist/` 都以斜杠结尾，对「干净检出里根本不存在的目录」本身**不命中**，
  导致 `git check-ignore` 在本机绿、worktree 里把 13 条合法豁免中的 3 条判成不成立（`EVP_CLEAN_EXIT=2`）。
  改为先探「目录内一个子项」（`…/_raw/.probe`），证明不再依赖本机是否已建出该目录；补
  `GitIgnoredProofTests` 2 例把这个陷阱锁住。**这正是本核查要抓的那类缺陷——它把结论绑在了本机状态上。**
- **`MLT-ADR-013` 的契约断言系于一个从未存在的文件**：决策第 9 条与 Consequences 都写「由
  `tests/tri_contract_consistency.rs` 断言」，而 `git log --all --name-only -- '*tri_contract_consistency*'`
  **零命中**（不是重命名也不是删除，是从未入库）。真实强制是 B08 交付并登记在 `docs/adr/RISK-LEDGER.md`
  R-3（已 CLOSED）的五个 tracked 用例：`cli_rest_parity`（3 例）／`rest_genuine_flow`／`api_contract_flow`／
  `stdio_process_flow`／`remote_mcp_flow`。按 §16 历史不回写：原句保留，只加 2026-12-23 实测注写明事实
  与真实落点（提交于本批第二刀），并把它登记成全台账唯一一条 `stale-assertion`。

- **`acceptance-manifest.py --steps` 打错路径会静默退化成「本轮无记录」**（本轮自己踩到的，已修）：
  跑阶段 3 的终判命令时必须把 `--steps` 指到 `docs/implementation/acceptance/` 下的快照名，而快照名
  含 UTC 时间戳——靠记忆写就会错。本轮先拿 `--dry-run` 预测的文件名去跑，实际写入时时间戳已变，
  那个路径根本不存在：旧行为是 `OSError` 后当空记录继续算，输出 `{NOT_RECORDED: 15, BLOCKED: 7,
  PASSED: 26, EXEMPT: 8}` 这样一份**看着成立**的计数（只有末尾 verdict 行能看出不对）。现改为：显式
  `--steps` 指向读不到的文件 ⇒ 报用法错误退出 **1** 且不输出计数；默认路径缺失仍按「门禁还没跑」
  判 BLOCKED／退出 **2**（本批不扩大改动，`scripts/check.sh` 里的调用用默认路径、不受影响）。补
  `StepsInputTests` 3 例（缺文件／默认缺失／显式指向空文件），`scripts/tests` 由 205 → **208 例全过**；
  真退码现场：故意把快照名末位 commit 写错 → **`MIS_EXIT=1`**，正确绝对路径 → 合计
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／退出 **2** 不变。

### 边界（本批不翻任何结论、不降级任何判定）

- 本批改的是**证据可核性**加上判定器自身的两处 fail-closed 缺口（gitignored 证明与 `--steps` 误路径），
  不是验收判定：6 项 BLOCKED（`p0-environment`／`fv-bench`／`linux-sandbox`／
  `tauri-native-window`／`node22-browser-baseline`／`remote-ci`）逐条原因不变，总验收仍 `verdict=BLOCKED`／
  `EXIT=2`，计数仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`；`G3` 与 `B12_VERIFIED` 均未达成。
- 未动 `acceptance-manifest.json` 的 job 集合、未降级 `required`、未改 `fv-bench-diff.py` 的 10% 阈值、
  未手改 steps；未创建 `native_window_smoke.rs`、未弹用户桌窗口（需许可）、未 push（仓库仍无 remote）。
- 历史证据文档（B02／B03／B10／F7／FVP2／FVP5／MDP0 等）里的非 tracked 路径**不删不改**，只按上述
  7 类逐条给出可审解释；若后续这些路径重新可解析，核查器会因「失效豁免」退出 2 而逼着把条目删掉。

## 追加（2026-12-23，主计划阶段 1 line 53 收尾）：真窗口 smoke harness 落地——「阻塞」与「未实现」的边界由此改写

> 起因是一个直接提问：「除了阻塞的还有没实现的吗」。逐条实测对表后结论：`tauri-native-window`
> 不属「环境不给跑」，而属「**harness 一行未写**」——这是阶段 1 line 53 列出的最后一个本机可闭实现项。

### 实测对表：哪些是「未实现」而不是「被外部阻塞」

| 项 | 实树证据（本轮当场跑） | 分类 |
| --- | --- | --- |
| C3 发布写侧端点 | `grep -rn 'publication' crates/modlattice-rest/src/` **零命中**；而端口层已在：`modlattice-prototype/src/services/mod.rs:134`、`modlattice-storage-sqlite/src/prototype_store.rs:301`（含 `publish_version_advances_row_and_rejects_replay`／`publish_version_refuses_unvalidated_authority`） | 实现未写 ＋ 治理裁决未给（tenant/actor 与审计语义），**双缺** |
| C8 生成写侧 | `crates/modlattice-rest/src/controllers/generations.rs:104-117` 的 `plan_generation`／`run_generation` 仍恒 `Err(RestError::unavailable())`（503）；读侧 `get_generation`／`get_generation_diff` 已真接 | 实现未写（不是环境阻塞） |
| C10 Server 隔离 Worker | `crates/modlattice-server/src/execution_worker.rs` 仅 90 行，`pub struct WorkerManager { _config: WorkerConfig }` 只有 `new()`，注释自陈「Worker 管理器（骨架）」 | 实现未写（MLT-ADR-015 DEFERRED ＋ 需 Linux） |
| tauri 真窗口 harness | `ls crates/modlattice-desktop/tests/` → **No such file or directory** | 实现未写 → **本批已闭** |
| 全仓隐藏骨架 | `grep -rn 'todo!()\|unimplemented!()' --include='*.rs' crates/ examples/` 命中**全部**在 `#[cfg(test)]` 的 trait 对象安全探针（`workspace_repository.rs:135`、`journal_repository.rs:95`、`generation_repository.rs`） | 生产代码无骨架 |

### 变更

- **新增** `crates/modlattice-desktop/src/smoke.rs`：`--native-window-smoke` 旗标下起后台观测线程跑
  五步真链（created／sized／visible／title／closed），逐行输出 `SMOKE step=… ok=… detail=…` 与
  `SMOKE result=PASSED|FAILED`，并按结果 `app.exit(code)`；总期限 120s、轮询 100ms，超时一律判红不猜。
- **新增** `crates/modlattice-desktop/tests/native_window_smoke.rs`：纯函数 `parse`／`verdict` 守住
  「日志必须证明真窗口」（缺步、ok=false、detail 空、sized 非真实非零、title 未读回、result≠PASSED
  全部记问题）；3 例非 ignore 守卫进默认门禁，1 例真窗口用例带 `#[ignore]`。
- **改** `src/lib.rs`：`run()` 仅在旗标在场时追加 `setup` 观测，默认路径同构不变。不能把装配搬进
  `#[test]` 的原因是硬约束：macOS 的 NSWindow／WKWebView 事件循环必须跑在主线程，而 `cargo test`
  跑在用例线程上——所以用例只跑真子进程并按真实退出码判定。
- **改** `scripts/check.sh`：记录块走 `tauri_window_smoke()`，退 0 后还须 `grep` 到 `^test … ok$` 执行行
  否则 `return 3`；PASSED 仍只能由 `run_step` 产生（脚本里不出现字面 `record … PASSED`）。
- **改** `scripts/environment-check.py`：`WINDOW_SMOKE` 追加 `-- --ignored`，与记录器保持同一条用例。

### 真跑取证（只认退出码与落盘输出，本批未弹任何窗口）

| 命令 | 现场结果 |
| --- | --- |
| `cargo test -p modlattice-desktop --features desktop --test native_window_smoke` | **退 0**；`3 passed; 0 failed; 1 ignored`，且日志明写该例 `ignored, 会在用户桌面真的弹出一个窗口…` → 默认门禁不弹窗 |
| `… -- --ignored --list` | `1 test, 0 benchmarks` → ignored 用例存在且只能显式拉到 |
| `cargo check -p modlattice-desktop`（不带 feature）／`--features desktop` | 均 **退 0**（两条 feature 配置都不被本批破坏） |
| `cargo clippy -p modlattice-desktop --features desktop --all-targets -- -D warnings` | **CLIPPY_DESKTOP_EXIT=0** |
| `cargo fmt --all --check` | 首跑 **退 1**（新增两文件未按 rustfmt）→ `cargo fmt --all` 后复跑 **退 0** |
| `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` | **退 0**；`Ran 213 tests / OK`（上批 208） |
| `python3 scripts/environment-check.py` | ENV_EXIT=1、总状态 BLOCKED；`tauri_cli_detected PASSED`；`tauri_native_window NOT_EXECUTED reason="真窗口前提已齐但未开 MODLATTICE_GATE_TAURI_WINDOW…"` |

### 三个变异负控（其中一个把守卫本身打回原形）

| 变异 | 预期 | 实测 |
| --- | --- | --- |
| M1：`WINDOW_SMOKE` 去掉 `"--", "--ignored"` | 共存守卫报红 | `FAILED (failures=1)`·`test_ignored_harness_and_explicit_ignore_flag_go_together`（退 1） |
| M2：`check.sh` 去掉 executed 行校验 | 0 executed 被记 PASSED 时被抓 | `FAILED (failures=1)`·`test_zero_executed_green_is_not_taken_as_passed`：`AssertionError: 'PASSED' != 'FAILED'`（退 1） |
| M3：harness 去掉行首 `#[ignore]` 属性 | 跳屏防御守卫报红 | **首轮未抓到**（`Ran 23 tests / OK`）。根因：旧断言只查 `#[ignore` 子串，而该文件文档注释里就写着这个词（`//! ## 为什么 `#[ignore]``）→ 子串恒真。改为锚「行首属性紧跟该用例 `fn`」后重放 → `FAILED (failures=2)`（退 1），且脚本打印的 `M3_REAPPLIED True` 正是子串仍存在的自证 |

同时修掉一处既有缺陷：`test_gate_recorders.py` 的 `MODLATTICE_ROOT = CHECK_SH.parent` 实为 `scripts/`，
旧代码 `MODLATTICE_ROOT / "crates/…"` 永不存在 → 旧 `host_ready` 恒假，「harness 已落库 ⇒ 必须真跑」
那条分支从未被守卫覆盖过（本轮才首次有人跑到它）。

### 台账副作用：三条豁免按预告失效并删除

上面「证据路径可复现核查」节预言过：路径重新可解析时核查器会退出 2 逼着删条目。本批就发生了这件事，
并且顺序不能反——核查器以 **git tracked** 文件为准，harness 还是 untracked 时 `EVP_EXIT=0`（豁免仍算必要），
只有先提交代码刀再跑才会退出 2。实测两跑均存档：

| 时机 | `python3 scripts/evidence-paths-check.py` | 输出 |
| --- | --- | --- |
| harness 仍 untracked | **EVP_EXIT=0** | 914 个路径声称、豁免 48 条，全部可解析 |
| 代码刀入库后（`f85c264`） | **EVP_EXIT=2** | 三条「失效豁免」，与预期逐字对得上 |
| 删除三条后 | **EVP_EXIT=0** | 929 个路径声称、豁免命中 45 次，干净检出全部可解析 |

### 定稿轮（最终树干净门禁，只认退码与落盘记录）

`MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
**`CHECK_SH_EXIT=0`**（不开 `MODLATTICE_GATE_TAURI_WINDOW`）。现场核对：

| 项 | 结果 |
| --- | --- |
| steps 行数 | 18 行 = **16 PASSED ＋ 2 BLOCKED**（`p0-environment`、`fv-bench`），无 FAILED |
| `tauri-native-window` | **根本不在 steps 里**（未开开关就不写行）——而非被记成 PASSED／BLOCKED 冒充 |
| 门禁内的 fixtures | `Ran 213 tests / OK`（日志行 28） |
| 快照 | `modlattice/docs/implementation/acceptance/steps-macos-arm64-20261223T015733Z-cb53075.tsv`（由 `steps-snapshot.py` 自己产出，身份 `EXEC-cb53075-11904-015538`，计数 `{'PASSED': 16, 'BLOCKED': 2}`） |
| 独立复算 | `python3 scripts/acceptance-manifest.py` → `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`ACC_EXIT=2`（与基线逐项一致，本批不改变计数） |
| 逐用例证据台账 | `CI-evidence.md` 整批换成本轮 2407 行（该文件存「最新一轮」而非累积，行数与原一致）；形如 `… (line 46) - compile fail ... ok` 的行已回查原始日志——那是 rustdoc 对仅做编译校验的 doctest 自己的命名，状态列确实是 `ok`，全轮 `... FAILED` 计数为 **0** |

删的是 `scripts/evidence-paths-exemptions.json` 里这三条：ADR-031 的
`crates/modlattice-desktop/tests/native_window_smoke.rs`（planned-or-normative）、B12 的
`crates/modlattice-desktop/tests` 与 `tests/native_window_smoke.rs`。而 B11 里那条指向
Tauri 生成目录的 gitignored-artifact 豁免与本批无关，保留。

### 边界（本批不翻任何一项）

- **本批没有跑 `-- --ignored`**，未弹用户桌面窗口——要跑需用户许可 + `MODLATTICE_GATE_TAURI_WINDOW=1`；
  `tauri-native-window` 仍 NOT_RECORDED，`p0-environment` 仍 BLOCKED。
- 总验收计数不因本批改变：`python3 scripts/acceptance-manifest.py` 仍
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`verdict=BLOCKED`（EXIT=2）；未改 job 集合、未降级任何阈值。
- 本批只把「未写」改成「写了且默认不跑」，不声称任何外部条件已满足；真窗口这一项眼下仍只能由真跑翻绿。

## 追加（2026-12-23，主计划阶段 3「聚合」的另一半）：跨 runner 合并有工具，但没有触发入口

### 缺口是怎么定位到的

上一节把快照侧闭上了（`modlattice/scripts/steps-snapshot.py` 已接进 `ci.yml` 每个 job）。本批对表
计划 line 55 剩下的那半句「各 runner 快照 → 合并 → 终判断言 verdict=PASSED」时发现：

- `modlattice/scripts/steps-merge.py`（227 行，合并规则）**早就存在**，但 `ci.yml` 里 `steps-merge`
  只出现在注释文本中，**没有任何调用点**，也没有消费各 job artifact 的聚合 job（基线 `c97611e` 上
  `git grep -n steps-merge` 只得 7 处注释／文档／自测引用，无一个执行入口）。
- 口径说清：`acceptance-manifest.py` 本身是**有**调用点的——`modlattice/scripts/check.sh:251` 会对本机
  单轮跑一次终判；缺的是计划 line 55 那整段「各 runner 快照 → **合并** → 对合并结果终判断言」，
  即多 runner 形状下那份终判根本没人产生。
- 这与 MLT-ADR-031 第二轮登记的「记录器有实现但无触发入口」是同一形状：**工具在，没人跑**，
  于是「每 key 单条、冲突必须人工裁决」这些规则只在散文里成立——谁都能手 cat 三份 steps 再自称
  「多环境已验」，而 `parse_steps` 同键静默取末条会把 FAILED 洗掉。
- 本项**不依赖外部资源**（写脚本＋接 workflow 都能本机完成与取证），所以属本机可闭范围，本批闭。

### 实现：`modlattice/scripts/steps-aggregate.py`

把「收集 → 合并 → 终判 → 回读」变成一条可执行、可失败、可复核的链，规则是判定而不是注释：

| 规则 | 具体判定 |
| --- | --- |
| 绝对路径强制 | `--out/--acceptance/--collect/--input/--manifest/--ledger` 一律要求绝对，相对即退出 1；脚本给子进程固定 `cwd=仓库根`，相对路径会让终判读到别的文件 |
| 同产出方取新 | 按**（目录，host）**分组只留最新 stamp，弃用者逐条点名；`--collect` 递归子目录以接住 `download-artifact` 的默认布局 |
| 身份不明不进合并 | 命名不合 `steps-<host>-<stamp>-<commit>.tsv` 的文件**可见地排除**（点名但不阻断），绝不进合并 |
| 证据绑定同次运行 | 跨 commit 混合默认拒绝，确要混合必须给 `--mixed-commits-ok "理由"`，理由写进输出可 grep |
| 不吞退出码 | `steps-merge.py` 退 2 时原样退出 2 且**不落盘任何结果**；终判 BLOCKED=2／FAILED=1 原样带出 |
| 断言两个合取支 | `--require-passed` 同时断言计划 line 55 写明的 `--field verdict`=PASSED **与** `--field exit_code`=0；「退了 0 但断言不成立」抬为 1 |
| 空集合不是通过 | 一份快照都没收到即退出 1，不产出可被误读的 verdict |

### 实现过程中被实测推翻的三处自身缺陷

1. **首跑真数据即不可用**：tracked 的 `modlattice/docs/implementation/acceptance/` 里真有命名规则
   建立之前的早期快照（如 `steps-macos-arm64-20261222T143434Z.tsv` 缺 commit 段）。一律 raise 会让
   聚合在真数据上根本跑不起来，静默跳过又等于悄悄缩小证据集 → 改为「可见地排除」，并有断言证明
   被排除文件的原文不得出现在合并产物里。
2. **按全局 host 取新是错的**：这是写多 job 夹具时才暴露的缺陷——CI 里同一个 OS 会跑多个 job
   （`check`／`linux-sandbox`／`desktop-native`／`web-taskflow-browser`），`host_id()` 由平台推导故**同名**，
   但它们记录的是各自开关下的专项步骤。全局取新会把别的 job 刚产出的证据丢掉，终判就拿着「缺记录的
   清单」给出错结论 → 分组加上父目录（一个 artifact＝一个产出方），并补递归收集。
3. **用法校验顺序**：首轮守卫报红显示相对路径错误被「没有收集到任何 steps 快照」掩盖（校验发生在
   收集之后）→ 把所有路径校验提到主流程开头，并断言下游报错不得出现。

### 守卫与变异注入（真实退出码）

`modlattice/scripts/tests/test_steps_aggregate.py` 16 例，主链一律走**真实子进程**退出码与落盘回读；
只有「终判工具自己矛盾（退了 0 但 verdict 不是 PASSED／exit_code 不是 0）」那 2 例在子进程边界上桩测
——真实的 `EXIT_BY_VERDICT` 不会自相矛盾，桩掉的是外部命令的返回而不是要验的判定。

| 变异（注入 `steps-aggregate.py`） | 命中的用例 |
| --- | --- |
| 吞掉 merge 退出码（`if proc.returncode != 0:` → `if False:`） | `test_conflict_exits_two_and_writes_no_result`、`test_conflicting_status_across_jobs_on_same_host_still_needs_adjudication` |
| 去掉绝对路径校验 | `test_relative_out_and_acceptance_are_refused` |
| 去掉陈旧快照剔除 | `test_stale_snapshot_cannot_mask_the_newer_verdict` |
| 去掉 `--require-passed` 的矛盾抬升 | `test_exit_code_contradicting_verdict_is_not_silently_passed`、`test_passed_verdict_with_nonzero_exit_code_is_also_refused` |
| 去掉 `exit_code=0` 那个合取支 | `test_passed_verdict_with_nonzero_exit_code_is_also_refused`、`test_require_passed_keeps_blocked_code_and_states_the_assertion` |
| 收集改回非递归（`rglob` → `glob`） | `test_collect_recurses_into_artifact_subdirectories` ＋另 2 例 |
| 分组改回全局 host | `test_same_host_from_two_artifact_dirs_both_contribute`、`test_conflicting_status_across_jobs_on_same_host_still_needs_adjudication` |

七个变异复位后复绿：`Ran 16 tests / OK`；全量 `modlattice/scripts/tests` **`Ran 235 tests / OK`**
（基线 213 例——按 `git show c97611e` 逐文件数出的 `def test_ ` 总数；本批新增聚合守卫 16 例
＋ workflow 守卫 6 例）。

### workflow 侧接线与守卫对表

`ci.yml` 新增 `gate-aggregate` job：`needs` 恰为全仓跑 `check.sh` 的四个 job、`if: always()`（上游 FAILED
也要把记录拉来合并，否则红轮次从总验收里消失＝结构性洗红）、两次 `download-artifact`
（pattern `gate-*` ＋ `evidence-*`，因为 `remote-ci` 的记录只在 check job 的 `evidence-<os>` 里）、
聚合命令一律绝对路径且带 `--require-passed`，并上传合并结果与终判。

`modlattice/scripts/tests/test_ci_workflow_switches.py` 10 → 16 例把两侧对表：聚合 job 存在且
`needs == 产记录 job 集合`、每个 `upload-artifact` 名都能被某个 download pattern 接住、命令无降级
开关且不含预置的 `--resolve`／`--mixed-commits-ok`。守卫有效性同样逐个变异实测（改 `.github/workflows/ci.yml`）：

| ci.yml 变异 | 命中的用例 |
| --- | --- |
| `needs` 少一个 job | `test_aggregate_job_is_wired_to_every_record_producer` |
| 删 `if: always()` | `test_aggregate_job_is_wired_to_every_record_producer` |
| 聚合步骤加 `continue-on-error: true` | `test_aggregate_adjudicates_without_downgrade_or_relative_paths` |
| 删 `--require-passed` | `test_aggregate_adjudicates_without_downgrade_or_relative_paths` |
| 把某个 artifact 改名成不被 pattern 消费 | `test_aggregate_downloads_every_uploaded_record_artifact` |
| `--out` 改相对路径 | `test_aggregate_adjudicates_without_downgrade_or_relative_paths` |

另有一处守卫自身的真缺陷首轮即暴露：`covers()` 把 `fnmatch` 的参数顺序写反（`pattern` 当文件名、
`name` 当模式），于是 `gate-*` 对 `gate-desktop-*` 被判成不匹配、守卫假红；已按
`fnmatch(name, pattern)` 修正并留注释。

### 真数据实跑（本机 tracked 目录）

```
python3 scripts/steps-aggregate.py --collect "$PWD/docs/implementation/acceptance" --require-passed
· 排除 steps-macos-arm64-20261222T143434Z.tsv：命名不合 steps-<host>-<stamp>-<commit>.tsv，身份不明的记录不进合并
· 排除 steps-macos-arm64-20261222T151951Z-C5.tsv：命名不合 …（共点名排除 2 份）
· 弃用 steps-macos-arm64-20261222T182836Z-df4d32d.tsv：acceptance/macos-arm64 有更新一轮 …（同 host 共点名弃用 11 份陈旧快照）
· commit=cb53075 hosts=macos-arm64
· merged=…/target/gate/steps-merged.tsv（keys=18）
· acceptance=…/target/gate/acceptance.json verdict=BLOCKED exit_code=2
· --require-passed 断言 verdict=PASSED 且 exit_code=0，实测 verdict=BLOCKED／exit_code=2：总验收未过
AGGREGATE_EXIT=2
```

即：聚合链真跑通了（产出可溯源的合并文件与终判 JSON），但**如实报非零**——本机仍是
`{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／`verdict=BLOCKED`，本批不改变任何计数。

### 对本批前两刀提交信息的更正

`6c5fb05` 与 `749ee40` 的提交信息里写了「workflow 守卫 13 → 16 例」，**与实测不符**：
`test_ci_workflow_switches.py` 在基线 commit `c97611e` 上数出的是 **10 例**（本批 +6 → 16）。
13 这个数来自本轮中途的一次旧估计，没拿基线核对。两笔提交已入库且本节就是可复核的更正记录，
故不改写历史；ADR-031 第二轮当时记的「10 例」与本节一致。

### 边界（本批不翻任何一项）

- 本机只有**一个宿主**，聚合入口目前是「一份快照也要走真链」；多 runner 的真实聚合与
  `remote-ci`、`linux-sandbox`、`node22-browser-baseline`、`tauri-native-window` 四项仍属外部资源依赖，
  本批**没有任何一份证据来自 GitHub Actions**（无 remote、未 push），YAML 解析通过只证明文件语义合法。
- 总验收计数不变：`python3 scripts/acceptance-manifest.py` 仍 `verdict=BLOCKED`（EXIT=2）；未删必需项、
  未降级阈值、未新增 job 键。
- 本批改变的是「等真 runner 就位时无需再补聚合入口」，不是「多环境已验」。

### 定稿轮（在文档与代码全部入库后的干净门禁＋快照＋聚合复跑）

| 项 | 真实结果 |
| --- | --- |
| 定稿门禁 | `MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`** |
| steps | 18 行 = **16 PASSED ＋ 2 BLOCKED**（`p0-environment`、`fv-bench`），无 FAILED |
| 快照 | `docs/implementation/acceptance/steps-macos-arm64-20261223T023331Z-8e7c043.tsv`（由 `steps-snapshot.py` 自产，身份 `EXEC-8e7c043-60580-022806`，计数 `{'PASSED': 16, 'BLOCKED': 2}`） |
| 独立复算 | `python3 scripts/acceptance-manifest.py` → `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`ACC_EXIT=2`（与基线逐项一致） |
| 聚合链 dogfood | 对上述新一轮快照重跑 `steps-aggregate.py --require-passed`（聚合器按文件名与时间戳选择，不依赖 git tracked）→ 选中 `commit=8e7c043`、keys=18、`verdict=BLOCKED`、**`AGGREGATE_EXIT=2`**（12 份陈旧快照逐条点名弃用，新轮不被历史掩盖） |
| 守卫全量 | `Ran 235 tests / OK`；`evidence-paths-check.py` → `EVP_EXIT=0`（本批未新增豁免） |

## 追加（2026-12-23）：横幅措词订正的现场

动机：回答「P3 收口了吗」时逐条复核本文件，发现顶部横幅的「整批未开始／B12 主体均无证据」与同文件正文早已不符。
这类漂移是**双向**的——虚报进度会让验收失真，低估进度同样会让后续判定失去可核对的落点（读者会以为下面 33 个节不存在）。
本批**只改措词，不改任何判定**，因此不走「阶段 4 撤横幅」那条需要 VERIFIED 的路径。

### 订正前后对照

| 位置 | 原文（HEAD `d905637` 起） | 现文 | 依据 |
| --- | --- | --- | --- |
| 标题 | 「B12 证据（当前仅覆盖 B12-0 治理对齐）」 | 「B12 证据（逐批追加，含实施项 1～9 对表节）」 | `grep -c "^## "` 现 **33**（订正前 32，差 1 即本末节）；`grep -c "已闭合"` 现 13（订正前 11） |
| 横幅第 1 句 | 「B12 整批**未开始**」 | 「B12 **未达 VERIFIED**」 | `verdict=BLOCKED` 才是判据；「未开始」是状态误述 |
| 横幅第 2 句 | 「只登记……第 0 项……的完成情况与取证」 | 列出第 0 项之后的 A4～A7、B12-T1／T2／T3／T3b、C1／C2／C4／C5／C6／C7／C8／C9、阶段 1 变更单 | 逐节在本文件可见 |
| 横幅第 3 句 | 「B12 主体（全 GT／GP-E01～18……）**均无证据**」 | 改为「九项对表现仅实施项 7 判未闭合（环境阻塞）」 | 本文件「九项对表」节实测原值 |

### 现场取证（全部本轮真实执行）

| 项 | 结果 |
| --- | --- |
| 引用面反查 | **订正前**（HEAD `ed10039`）`git grep -c "整批未开始\|整批\*\*未开始"` → 共 **3 处**：本文件 1（横幅本体，`:3`）＋ `MDP3-evidence.md` 2（`:48` 引作 §3(b2) 证据、`:53` 漂移登记）；命令：`git grep -c <串> ed10039 -- modlattice/docs/implementation/`。**订正后**同一串只以历史引文形式存在（本文件 4 处、`MDP3-evidence.md` 3 处，均为加注或引号内原文），不再是状态声明 |
| 标题文本引用 | `git grep -n "当前仅覆盖 B12-0"` → 仅本文件 `:1` 一处，改名无外部依赖 |
| 提交存在性 | `git cat-file -e <sha>^{commit}` 对 C1 `2a441e5`／C2 `abacd60`・`0a1ff38`／C4 `c5d4be6`・`dcfdda4`・`8a6cda0`／C5 `28ea7f5`／C6 `daa386d`／C7 `f7e98b4`／C8 `5faa8e2`・`c41fee0`・`743bdae`・`aba1b83`・`e93d1dd`／C9 `fad4e86` 共 **15 枚逐个 OK，零 MISSING** |
| 只读复算 | `python3 scripts/acceptance-manifest.py` → `总验收判定：BLOCKED`、`合计：{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、**`ACC_EXIT=2`**（6 项 BLOCKED：`fv-bench`、`p0-environment`、`linux-sandbox`、`tauri-native-window`、`node22-browser-baseline`、`remote-ci`） |
| 清单↔记录器双向对表 | `acceptance-manifest.json` 22 个必需 step：`check.sh` 写入集 ⊇ step 集（无孤儿记录）、最新快照 key 集 ⊆ step 集（无进不了总验收的记录）、只有 4 个 step 本轮无记录且正是上述外部四项 |
| 守卫 | `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` → `Ran 235 tests / OK`、`FIXTURES_EXIT=0`（工作树未被本批之外的动作改动） |

### 边界

- 本批**没有**改动 `acceptance-manifest.py`／`check.sh`／`ci.yml`／任何脚本与代码，**没有**新增或删除必需项、**没有**降级阈值。
- 撤除「未达 VERIFIED」声明仍按主计划阶段 4 的前置执行（`acceptance.verdict=PASSED` ∧ 九项对表未闭合列全空 ∧ 4 external job 真 runner PASSED），本批不预判。
- `MDP3-evidence.md` 的 G3 谓词求值不受影响：其 §3(b2) 的 FALSE 由 `verdict=BLOCKED` 独立支撑，横幅措词只是当时的旁证。

### 对本节首刀提交信息的更正（不改写历史）

首刀 `e7e2825` 的提交信息写「12 个提交号逐个以 `git cat-file -e` 核实存在」——**数字不完整**：当时只列了
C1/C2/C5/C6/C7/C8/C9 十二枚，漏了 C4 的 `c5d4be6`・`dcfdda4`・`8a6cda0`（本刀补验，同样逐个 OK）。实为 **15 枚**。
该提交已入库且未 push，按既有纪律**不回写其提交信息**，现场留在本小节；订正后的横幅与本节均以 15 为准。








