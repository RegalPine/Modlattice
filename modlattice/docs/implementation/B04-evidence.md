# B04 真实需求资产与 Baseline 场景证据（关闭 R-16 产品缺口）

## 范围与当前结论

- 批次状态：本批三项出口（类型注册／真实场景／GP 回归）已达成并有可复跑证据；R-16 据此在 `docs/adr/RISK-LEDGER.md` §六 关闭。
- 本批只关闭「Requirement Model 与 Baseline 的产品能力未在真实场景端到端验证」这一缺口，不关闭 R-3／R-4／R-5／R-007／R-010，也不回写历史 F7 为「当时已覆盖」：F7 当时 `taskflow.requirement` 未注册、示例内无 Baseline 场景、无对应 GP 断言，这些事实照此保留。
- 基础 HEAD：`57de93d2a0ccef298915d980955bad66c6010ce9`；以下均为未提交工作树结果，不声明外部 CI／远端部署。
- Phase 5（工程验证）／traceability／incremental 仍是显式 fail-closed 桩，由 B06／B07／B12 替换；本批不以其通过与否作为出口依据。

## B04 实施逐条落地

1. **仓储注入的完整应用用例**：`modlattice-application/src/requirement/mod.rs` 承担 Schema 注册／版本固定 → Model 创建 → Revision `prepare`／`write_content`／`commit` → 回读整段业务编排；`modlattice-application/src/model/mod.rs`、`baseline/mod.rs` 为新增公共资产用例并由 `lib.rs` 导出。`modlattice-runtime/src/capability/requirement.rs` 只做薄适配并调用这些用例，不再持有该段逻辑。
2. **独立内容类型**：来源／解析／歧义／澄清／确认分别落 `requirement.source`、`requirement.extraction`、`requirement.finding`、`requirement.clarification`、`requirement.decision`，载荷保留 `SourceId`／定位／原始摘要；未确认事项保持未确认，仅已确认规则生成可追溯 DecisionRecord。
3. **`requirement.baseline` 独立内容类型**：以 Model＋不可变 Revision 承载冻结清单，载荷含 `kind="requirement.baseline"`、`confirmingPrincipal`、`frozenAt`、`entryCount`、`entries[]`（`application/src/baseline/mod.rs`），并按 `(entryKind, requirementId)` 确定性排序；未被冒充为 ModelBaseline。
4. **Model Baseline 复用 `BaselineRepository` 原子 create**：校验成员模型、COMMITTED 修订、摘要、重复项与跨资源访问，返回真实 `BaselineId` 并可 `baselines_containing` 反查；`revision.create` 未被登记为「创建基线」的 `delegatesTo`。
5. **TaskFlow Requirement 类型真实注册**：`examples/taskflow/src/schemas.rs:50` 定义 `REQUIREMENT_MODEL_TYPE="taskflow.requirement"`，`examples/taskflow/src/application/assets.rs:91-106` 把它按 `ModelLayer::Requirement` 注册进 `ModelTypeRegistry` 并 `SchemaRepository::save` 持久化契约；`requirement_contract_carries_scene_extension_fields` 单测核对 7 字段／6 必填／Reference 落点。场景能力 `taskflow.requirement.model.create`（`runtime/src/capability/taskflow_scene.rs:131`）经 `CoreRuntime::scene_invoker()` 委托核心能力，Handler 不直接返回自造 JSON。
6. **类型化运行上下文**：`examples/taskflow/src/e2e/run_context.rs` 的 `RunContext` 持有来源／解析／发现／需求／需求基线／各模型修订／模型基线七类 `AssetRef` 槽位，`require_*` 在缺失时报「禁止在本阶段自造资产（B04 第 6 条）」；`AssetRef::from_output` 只接能力回执给出的坐标，不接受调用方自报。

## 本次已执行命令与结果

命令在 `modlattice/` 下执行：

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-runtime --test taskflow_scene_e2e` | 15 passed，0 failed／ignored | GP-11～14 正向回读＋空成员／错摘要／非 COMMITTED／跨模型／未确认五类负例整体回滚 |
| `cargo test -p taskflow --test requirement_baseline_flow` | 2 passed，0 failed／ignored | 重开数据库后读回需求资产、四类内容类型与两组基线成员；起点零资产且拒绝自造坐标 |
| `cargo test -p taskflow --test e2e_golden_project` | 9 passed，0 failed／ignored | 示例侧 E2E 编排与证据落盘，含装配失败 fail-closed 用例 |
| `cargo test -p taskflow --test golden_project`／`--test functional_tests_gt` | 14 passed／13 passed，0 failed | GP 回归与 BASE-04 §11 业务 GT，未新增「通过」定义 |
| `cargo run -p taskflow --bin taskflow-golden-project-e2e` | phase1～phase4 ✓、phase5 ✗ FAILED（fail-closed）、traceability／incremental NOT_EXECUTED；证据 13／18 | 真实链路产出：`requirement.baseline` 成员 9、DecisionRecord 1、歧义发现 2、`model.baseline` 成员 3 且返回真实 `BaselineId` |
| `bash scripts/check.sh` | 退出 0，「本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps」 | `cargo test --workspace` 合计 1785 passed／0 failed／1 ignored；clippy `-D warnings` 与 deps／xref 边界全绿 |
| `git diff --check` | 退出 0 | 空白检查，不是功能证据 |

## 本批修出的真实缺陷（不是测试改动）

1. `AssetRef::from_output` 曾按首字母大写前缀取键，而能力输出约定是首字母小写（`sourceModelId`、`decisionRevisionId`），导致阶段全部取不到资产坐标 → 按现有输出约定重写候选键。
2. `draft_row_to_spec` 曾读 `category`，而 `RequirementDraft` 给出的是 `suggestedCategory`，且分类枚举无 `NonFunctional` 变体 → 改用权威入口 `RequirementCategory::parse`，不维护本地映射表。
3. 示例 E2E 宿主装配失败原先直接 panic，与「失败要可见但不伪造成功」的口径冲突 → 改为记录 `bootstrap_error`、Phase 1 判 FAILED、下游 NOT_EXECUTED、证据计数 0。
4. `modlattice-requirement/src/analysis.rs` 的 `VAGUE_TERMS` 缺「清晰」「常见」，BASE-04 §3.1 原文（「清晰的 Web 界面，支持常见桌面浏览器」）因此不产歧义发现，GP-E03 空转且冻结无 DecisionRecord → 补入这两个量词（MLT-05-03 §10.2 口径）。
5. Phase 1 Step 5 曾按下标把发现兑到需求上，会把 A 的歧义当成 B 的决策依据 → 改为按 `requirementId` 匹配并输出 `decision_trace` 留痕。
6. `modlattice-workspace` 三处测试临时目录助手仅用 pid＋时钟命名，同一进程并行线程可能取到同值并被其它用例 `cleanup` 删除，造成 `write_creates_parent_directories` flaky → 叠加进程内原子序列号。

## 残余缺口

- `clarification.resolve` 会对同一条目再次 `record_clarification`，产出两个 clarification 资产快照；不影响冻结正确性，待后续批次收敛写入次数语义。
- Phase 3／Phase 4 仍走示例侧 MiniJinja＋直接 fs 写入旁路，按 B06 第 10 条删除并改走正式 generation 应用入口；本批未改动其口径，`GP-E09~E13` 不作为生成链路交付证据。
- Project Baseline、真实构建／测试、浏览器与增量属 B07／B12。
- PG 17 真连库、Linux bwrap、可复现 Node 22、Tauri 原生窗口与 Remote MCP 生命周期仍为 BLOCKED／NOT_EXECUTED，本批不涉及、不判过。未提交、未推送、未改用户全局配置。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD，未留执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `57de93d2a0ccef298915d980955bad66c6010ce9` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
