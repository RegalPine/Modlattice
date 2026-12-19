# Golden Project 执行报告（MLT-IMPL-08 §11.4 / §14 / §15）

- **子阶段：** F7（阶段 1 Implementation Foundation 最后一个子阶段，出口 = M1）
- **代码 commit：** `b04709b` `feat(f7): TaskFlow 最小端到端闭环与 Golden Project` + `b99378a` `test(f7): 补 REQ-018 多任务并存断言并修证据脚本的示例 crate 归属`
- **测试证据：** `docs/implementation/F7-evidence.md`（execution_id `EXEC-b99378a-*`，808 条用例逐条列表 + 出口对账）
- **原始日志：** `docs/implementation/_raw/f7-check.log`（门禁六项，1222 行）、`docs/implementation/_raw/f7-golden-run.log`（真实运行 stdout，126 行）
- **工具链：** `cargo 1.99.1` / `rustc 1.99.1` / host `aarch64-apple-darwin`（ADR-001 基线，stable，无 nightly）

---

## 0. 结论摘要

阶段 1 的旗舰主链**已真实跑通并有可复跑证据**：

`Model Definition → Schema Resolution → Model Validation → Repository Persistence → Capability Execution → Evidence Recording`

- `cargo test --workspace` = **808 passed / 0 failed**（62 个套件；F6 收口时 755，F7 净增 53 = `taskflow` 52 + `modlattice-model` 保留键回归护栏 1）。
- `bash scripts/check.sh` 六项全绿（fmt / clippy `-D warnings` / test / check / doc / deps），`cargo doc --workspace --no-deps` 零告警。
- `cargo run -p taskflow --bin taskflow-golden-project <dir>` **退出码 0**：13 次真实能力调度、13 条 Execution Record 回读、28 条 Evidence 落库、§10 五类证据覆盖 **5/5**、场景对照 **14 条全 PASS**。
- MLT-IMPL-08 §14 十二条**全部达成**（逐条证据见 `F7-evidence.md` 的「F7 出口对账」§14 表）。
- **M1 出口的双依据均已对账**：除上述 §14 十二条外，`F7-evidence.md` 另有一节「MLT-IMPL-01 §11『阶段完成标准』十条对账」——这是跨 F1~F7 的阶段 1 总出口（数据取当前 HEAD 的逐 crate 汇总，不沿用各子阶段当时的旧数字）。十条中第 1~10 条**全部通过**（第 6 条附口径区分、第 9 条附 `_raw/` 不入库的显式声明）；第 10 条原记「有条件通过」（条件 = **R-16**），已于 **M1 评审 2026-12-19 裁决**：选「正式移交阶段 2」而非补进阶段 1，回写件为 IMPL-01 §14 **CH-001**（本文 1.0→1.1）+ 计划 §5 **P2-8**，条件因此消解。
- **已列全的未覆盖项**（不是未处理冲突）：IMPL-01 §7.7 的「创建 Requirement Model」「创建 Baseline」两条未被 Golden Project 场景触达 —— 该口径差已经 M1 评审判定**移交阶段 2**（见 §7 与 IMPL-01 §14 CH-001），仍属实测缺项、不得写为已完成；BASE-04 §4.1 的 25 条原子需求中 7 条未覆盖、2 条部分覆盖（§3 矩阵）。

本报告不宣称 BASE-04 §14.1 的 11 维通过标准已满足——阶段 1 只对其中 **Model / Validation / Verification** 三维 + **Traceability 的模型侧**持有证据（§3/§4）。

---

## 1. 交付形态

```text
modlattice/examples/taskflow/            # workspace 成员（F7 从 exclude 移入 members）
├── Cargo.toml                           # 第三方依赖仅 serde / serde_json / thiserror
├── schemas/project.schema.json          # SchemaContract：外层六类信息 + jsonSchema 结构载体
├── schemas/task.schema.json
├── src/lib.rs                           # 库面：bin 的符号不被集成测试链接，故夹具与装载入口须另立一层
├── src/domain/     identity / project / task / rules     # 领域对象与七条规则
├── src/application/ services / assets / resolution      # 七个用例 + 契约装载 + 引用解析
├── src/capabilities/mod.rs              # 十项能力 Definition/契约/Handler + TaskFlowRuntime
├── src/schemas.rs                       # SchemaContract 文档加载（非裸 JSON Schema）
├── src/support.rs                       # 一次性数据目录生命周期（bin 与 tests 共用同一实现）
├── src/error.rs                         # 收敛四条链的失败面，仅映射不发明新码（ADR-002）
├── src/main.rs                          # 可执行入口（13 次调度 + 三类摘要 + 场景对照）
└── tests/golden_project.rs              # GP-01~GP-10（含 3 条边界补强）= 14 例
    tests/domain_rules_beyond_schema.rs  # §3.3 第 7 条差分证据 = 10 例
```

`taskflow` 在 workspace `members` 内，因此 GP 与差分套件必然被 `cargo test --workspace` 与 `cargo clippy --workspace --all-targets` 覆盖——这是把「测试证据」与「门禁」绑死的手段（否则示例可以长期躲在 `exclude` 里只跑手工）。

---

## 2. 已执行场景

### 2.1 真实运行证据（非仅测试断言，兑现计划 F7「main.rs」条目）

命令：`cargo run -q -p taskflow --bin taskflow-golden-project /tmp/f7-run-docs` → 退出码 0。

| 摘要段 | 内容 | 关键数值 |
|---|---|---|
| `[Execution Record]` | 从 `executions` 表按 execution_id 逐条回读，打印 `capability / status / actor_type / result / reused / output_digest` | 13 条，与调度结论逐字段一致 |
| `[Evidence]` | 从 `execution_evidence` 表按执行分组回读，打印 `evidence_type / subject / revision / digest / artifact` | 28 条，五类覆盖 5/5 |
| `[验证结论]` | 每次验证打印 `validation_id / status / 四层逐项状态 / issues` | 含 PASSED 与 FAILED 两种真实分支 |
| `[对照]` | §11.3 场景逐条 PASS/FAIL（14 条：GP-01/02/DISC/03/08/06/07/06+/04/05/09/10/ER/EV） | 失败 0 条 |
| `[小结]` | 一行汇总 | 调度 13（SUCCEEDED 9），记录 13，证据 28，对照失败 0 |

`reused` 列与 `SUCCEEDED 9 / 13` 的差额是**有意的负向场景**：GP-04（无效标题）、GP-05（孤儿引用）、GP-07（过期修订）、GP-10（未授权）本来就必须以非成功终态收场，把它们算作「失败运行」是错的，因此场景对照里它们各自是一条 PASS。

### 2.2 MLT-IMPL-08 §11.3 Golden Project（14 例，全 ok）

| 编号 | 用例 | 断言要点 |
|---|---|---|
| GP-01 | `gp_01_create_project_succeeds` | 成功 + 确定 `model_id` + 验证 PASSED + 业务 `project_id` 回填 |
| GP-02 | `gp_02_get_project_returns_the_same_model` | 资产身份、业务身份、业务名三者与创建时一致 |
| GP-02b | `gp_02b_missing_project_is_not_found_rather_than_empty_view` | NotFound 不塌缩成空视图（IMPL-05 §8「NotFound 与权限拒绝不同语义」） |
| GP-03 | `gp_03_create_valid_task_succeeds_with_four_layers_passed` | Syntax/Structural/Semantic/Reference 四层顺序稳定且逐层 `PASSED`；`project_ref` 由仓库事实导出 |
| GP-03b | `gp_03b_one_project_hosts_many_tasks` | 同一项目下两个 Task：业务身份不同、资产身份不同、引用同一项目同一修订、库内 task=2 而 project=1（BASE-04 REQ-018） |
| GP-04 | `gp_04_invalid_task_fails_validation_and_stays_draft` | 结论 FAILED 且资产停留 DRAFT，不被伪装成合格 |
| GP-05 | `gp_05_unknown_project_reference_fails_without_persisting_task` | 引用不存在的 Project → Reference 维失败且不留下可用 Task |
| GP-06 | `gp_06_task_update_creates_a_new_revision` | 更新成功 → 新 `revision_id`，`model_id` 不变 |
| GP-07 | `gp_07_stale_expected_revision_yields_conflict` | 过期 `expected_revision` → `Conflict` + `REVISION_CONFLICT`，且不产生新修订 |
| GP-08 | `gp_08_model_validation_returns_structured_result_bound_to_revision` | 结构化结论四件俱全**且绑定确定修订**（计划 F7 明令） |
| GP-09 | `gp_09_repeated_idempotency_key_reuses_without_second_side_effect` | 同键同输入 → 复用既有执行身份，无第二次副作用 |
| GP-09b | `gp_09b_same_key_with_different_input_is_not_silently_reused` | 同键不同输入 → 明确冲突，不静默复用 |
| GP-10 | `gp_10_unauthorized_execution_is_rejected_before_handler` | REJECTED + 错误落在授权维 + Handler 0 调用 + **无任何证据写入** |
| 主链 | `full_chain_persists_execution_records_and_five_evidence_types` | §8.1 六段贯通后的 Execution Record 与五类 Evidence 齐全 |

### 2.3 §3.3 第 7 条「领域规则不能仅靠 JSON Schema 表达」的差分证据（10 例）

`tests/domain_rules_beyond_schema.rs` 的判定形状是**同一载荷走两条路**：

1. 只喂结构载体 `JsonSchemaValidator::collect(carrier, payload)` → 零问题；
2. 喂生产同一台四层引擎（`Assets::engine(...)` 内装的正是同一个 `JsonSchemaValidator` + `ModelCatalogReferenceResolver`）→ 目标层 `FAILED`，且 issue 带 `RuleIdentity{rule_id, version}`。

| 用例 | 规则键 | 条款 | 载体为何看不见 |
|---|---|---|---|
| `unknown_project_is_invisible_to_the_carrier_but_fails_the_reference_layer` | `taskflow.task.project_known` | §3.3-2 | 引用文本形态合法（`model://<uuid>?revision=<uuid>`），存在性只有查仓库才知道 |
| `blank_title_passes_min_length_but_fails_the_semantic_rule` | `taskflow.task.title_non_empty` | §3.3-4 | `minLength: 1` 挡不住全空白串（契约注释已写明这一点） |
| `archived_project_passes_the_carrier_but_fails_the_semantic_rule` | `taskflow.task.archived_project` | §3.3-5 | 归档状态在**另一个资产**上，单载荷不可判定 |
| `identity_drift_passes_the_carrier_but_fails_the_semantic_rule` | `taskflow.task.identity_stable` | §3.3-6 | 新旧 task_id 都是合法 UUID |
| `split_project_binding_passes_the_carrier_but_fails_the_semantic_rule` | `taskflow.task.project_binding` | §4.2 | 两个字段各自合法，只有彼此不一致 |
| `ownership_rule_does_not_redundantly_flag_what_carrier_already_covers` | `taskflow.task.has_project` | §3.3-1 | 反向纪律：`required` 已保证的，规则层不得重复报（否则规则在掩盖载体） |

三条**反空转对照**保证上述差分不是自说自话：

- `carrier_rejects_malformed_shape_so_the_layers_are_not_toothless`：越界状态 / 越界优先级 / 空 title / 缺必填**必须**被结构层抓到（若载体什么都抓不到，「只有规则才能抓」的论证就没有信息量）；
- `layer_of_rule_is_never_structural`：`rule_inventory()` 恰 7 行，层只允许 `SEMANTIC`/`REFERENCE`，条款号以 `§` 开头、规则键以 `taskflow.` 开头；
- `every_rule_declares_error_severity_and_a_version`：每条规则 `Severity = ERROR`、`version == RULE_VERSION`、description 非空，Update 上下文恰 7 条。

一处诚实交代：本套件的假想载荷**不落库**，走的是 `ValidationEngine::validate(&request)` 引擎面。原因有二——`validation_results` 对 `models/revisions` 有 FK，未落库的假想修订无法承载结论；更根本的是，把假想载荷写成某条已存修订的验证结果等于伪造证据。「结论可以持久化且可反查修订」由 GP-08 在真实修订上举证。

### 2.4 内联单测（28 例）

覆盖 `domain::identity`（业务身份 ≠ 资产身份、格式校验、文本往返）、`domain::project`（归档保身份、缺省 description 不写成 null、载荷无损往返）、`domain::task`（未钉定引用被拒、状态词表大小写敏感、载荷无损往返）、`domain::rules`（七条注册与分层、版本为正、Update 场景补身份规则）、`application::services`（七用例主链、无执行锚点即拒、空白标题落 Semantic、过期修订成冲突、越界状态经通用通道端到端触达、归档项目拒新任务、引用由仓库导出）、`application::schemas`（两份契约经生产加载器读入、六类 Schema 信息齐、类型注册表引用闭合、来源摘要可复现）、`capabilities`（十项注册 ACTIVE 且契约齐、经执行器产出执行与证据、未知类型如实报空）、`error`（NotFound 与 Validation 不塌缩、冲突跨边界保类别）。

---

## 3. MLT-BASE-04 §4.1 原子需求覆盖矩阵

阶段 1 只声明下表中「覆盖」的部分有证据；「部分」「未覆盖」按 §11.4 要求逐条列出，不留含糊。

| Requirement | 内容 | 状态 | 证据 / 缺口原因 |
|---|---|---|---|
| REQ-001 | 用户可以创建项目 | 覆盖 | `gp_01`、`main.rs` 场景 1 |
| REQ-002 | 项目具有名称 | 覆盖 | project 契约 `name` 必填 + `maxLength`；`gp_02` 回读 |
| REQ-003 | 项目具有描述 | 覆盖 | 契约可选字段；内联 `absent_description_is_omitted_not_nulled` |
| REQ-004 | 用户可以在项目中创建任务 | 覆盖 | `gp_03`、`gp_03b` |
| REQ-005 | 任务具有标题 | 覆盖 | 契约 `title` 必填 + §3.3-4 规则 |
| REQ-006 | 任务具有描述 | 覆盖 | 契约可选字段；内联 `payload_round_trip_is_lossless` |
| REQ-007 | 任务具有负责人 | **未覆盖** | IMPL-08 §3.2 Task 字段表不含负责人（BASE-04 Q-002 本身待澄清）；补字段属阶段 2 |
| REQ-008 | 任务具有优先级 | 覆盖 | 契约 `priority` enum + `gp_03` 断言 HIGH |
| REQ-009 | 任务具有截止日期 | **未覆盖** | IMPL-08 §3.2 无 `due_date`；Q-005「能否早于今天」未裁决，不擅自定 |
| REQ-010 | 任务具有状态 | 覆盖 | 契约 `status` 必填 |
| REQ-011 | 状态包括三种指定状态 | 覆盖 | enum `{TODO,IN_PROGRESS,DONE}` + `taskflow.task.status_enum` + 内联 `vocabulary_is_case_sensitive` + `generic_channel_carries_out_of_vocabulary_status` 端到端 |
| REQ-012 | 用户可以查看项目任务 | **部分** | 只有按业务 ID 单查（`taskflow.task.get` / `taskflow.project.get`）；「列出某项目下全部任务」无对应能力 |
| REQ-013 | 用户可以按状态筛选任务 | **未覆盖** | `model.discover` 只按 `model_type` 分页，不支持属性谓词；筛选属应用层查询能力，IMPL-08 §7 未列 |
| REQ-014 | 用户可以修改任务 | 覆盖 | `gp_06`、`gp_06+`（通用修订通道） |
| REQ-015 | 用户可以删除任务 | **未覆盖** | IMPL-08 §7 十项能力无删除；Q-004（软删除语义）未确认，按 §14.2 第 3 条不得把未确认需求伪装成已确认 |
| REQ-016 | 用户可以修改任务状态 | 覆盖 | `main.rs` 场景 TODO→IN_PROGRESS→DONE 三次修订 |
| REQ-017 | 完成任务时记录完成时间 | **未覆盖** | 契约无 `completed_at`；这是业务规则（BASE-04 分类 Business Rule），需先定字段再落规则 |
| REQ-018 | 一个项目可以包含多个任务 | 覆盖 | `gp_03b_one_project_hosts_many_tasks` |
| REQ-019 | 一个任务只能属于一个项目 | 覆盖 | §4.2 `taskflow.task.project_binding` + 差分 `split_project_binding_...` |
| REQ-020 | 任务标题不能为空 | 覆盖 | `gp_04` + 差分 `blank_title_...` |
| REQ-021 | 项目名称不能为空 | **部分** | 载体有 `minLength: 1`，但 IMPL-08 §3.3 只把「非空白」列为 Task 规则，项目名未落语义规则（全空白项目名当前可过） |
| REQ-022 | 系统提供 Web 界面 | **未覆盖** | IMPL-08 §2.2 与分阶段计划范围外（不做完整前端） |
| REQ-023 | 支持常见桌面浏览器 | **未覆盖** | 同上，无 UI 即无兼容性面 |
| REQ-024 | 系统支持本地运行 | 覆盖 | 单二进制 + 本地数据目录，无网络依赖 |
| REQ-025 | 数据保存在本地数据库 | 覆盖 | `repo.db`（WAL）+ `content/` 内容寻址目录（ADR-014） |

合计：覆盖 16 条，部分 2 条（REQ-012、REQ-021），未覆盖 7 条（REQ-007、REQ-009、REQ-013、REQ-015、REQ-017、REQ-022、REQ-023）。

---

## 4. 未覆盖的完整案例需求与延期项（§11.4 三行表格的落地口径）

| 完整案例范围 | 阶段 1 覆盖到哪 | 后续处理 |
|---|---|---|
| 项目和任务创建、查询 | 创建与按身份单查 + 一对多基数（REQ-018）；无列表/筛选 | 阶段 2 补查询能力面（`model.discover` 的属性谓词或专门的 list 能力），完整应用接口与页面另行验收 |
| 任务修改、状态变化 | 修订创建 + 状态三段流转 + 并发冲突（GP-06/07） | 「完成时间」「重开策略」（Q-006）待需求澄清后落字段与规则 |
| 任务删除、列表筛选 | 未覆盖 | 后续完整案例验收；删除语义依赖 Q-004 裁决 |
| 需求到工程生成及 Web 交付 | 未覆盖（阶段 1 禁生成引擎、禁 MCP 产品化） | 原型、生成、交付三阶段分别留存证据（IMPL-08 §16 的 `Requirement → Model → Prototype → Project` 链） |

阶段 1 延期项（已有实现骨架但故意不收口）：

1. **协作式取消与超时中断**：只实现「未开始可取消」与超时上抛留痕，`TIMED_OUT` 目前只能由 Handler 自报或预算前置判定产生（延续 F6 取舍 7）。
2. **Outbox 无投递器**：能力执行写出的 Outbox 记录尚无消费者（延续 F5 缺口 6）。
3. **流式校验**：ADR-003 要求先给出跨元素约束扫描与回退机制，未实现 → 阶段 1 统一全量 DOM（POC-02 实测 50k 元素 ≈ 10.5 ms，余量 >190×）。
4. **`model_versions` / `model_baselines` 的业务入口**：表与端口齐备（F5），Golden Project 场景不触达（§8）。
5. **权限体系**：`PolicyGate` 是内置最小策略，真实 RBAC+ABAC / Delegation 属阶段 6（ARCH-012），阶段 1 明令不自造。

---

## 5. 未通过项、端口缺口与取舍

**未通过的测试：0 条**（808 passed / 0 failed）。以下是执行过程中暴露并已按证据处置的问题，不做隐瞒：

| # | 事项 | 处置 |
|---|---|---|
| 1 | 差分套件首轮 6 例报 `FOREIGN KEY constraint failed` | 根因是给「假想载荷」写验证结论。改用引擎面 `ValidationEngine::validate(&request)` 不落库，持久化面交给 GP-08。**不改表结构、不放宽 FK** |
| 2 | 合法载荷的 `REFERENCE` 层误判 FAILED | 根因是夹具用了从未落库的合成 `model_id`。改为经 `taskflow.project.create` 真实建项目再取事实，并断言其 SUCCEEDED |
| 3 | 7 项 clippy 违例此前被增量缓存静默 | `cargo clippy --all-targets --all-features -- -D warnings` 实跑后逐条处置：`too_many_arguments` ×2 用 `#[allow]` + 写明哪些坐标不可折叠；`collapsible_if` ×2、`redundant_closure`、`print_literal` 真改；`expect_used` 保留断言 + 理由，不换成另一种 panic 形式绕 lint |
| 4 | `cargo doc` 2 条 taskflow 文档链接告警 | 一处链到不存在的关联项（改名 `take_dependency_error`），一处链私有项（降为纯文本并注明 crate 内部类型）；顺带清掉 runtime 里同类历史告警 1 条 |
| 5 | `RESERVED_KEYS` 含 `status` 使业务状态字段无法进载荷 | 由 10 项收敛为 9 项，并加回归护栏 `business_status_in_payload_is_not_a_reserved_key_collision`；F3 证据的「10 项」表述已同步更正 |

已登记的端口/设计缺口（不是本轮未做完，而是需要上游裁决）：

1. **`ReferenceResolver` 无法表达「解析器自身故障」**：五问里没有这一问。SQLite 查询失败时返回 `VersionMismatch`（唯一不与「目标不存在」混淆且此刻为真的陈述）并留存原文；绝不返回 `Missing`。建议阶段 2 给端口补第 6 问。
2. **`models` 表无 `workspace_id`**：跨 Workspace 那一问在示例场景里不参与判定（返回 `None`），不假装已隔离。
3. **幂等键冲突复用 `REVISION_CONFLICT` 稳定码**：`CapabilityError::conflict()` 只开放 VERSION / REVISION 两码，语义有偏差；待与 MLT-14-01 §9.3 词表一并评审，不私自扩码。
4. **task 契约内声明一个 fields 为空的 `taskflow.project` 类型**：为通过 F4 的 `assert_references_closed`（引用目标必须在同一定义内闭合）而做的装配妥协，登记为契约装配的收紧点。
5. **§3.3-5 的归档项目事实在差分夹具里只能合成**：阶段 1 能力面无 `taskflow.project.update`，该条只证明「规则层能抓、载体抓不到」，不主张端到端归档链路。

---

## 6. 待 PoC 项与技术 PoC 记录回指

§15 要求交付「技术 PoC 记录」。既有载体是 `poc/`（独立 workspace，与产品链物理隔离，代码不晋升）：

| PoC | 结论如何被阶段 1 使用 |
|---|---|
| `poc/poc01-domain-core`、`poc01-tracing-probe` | newtype 身份与规范化摘要纪律；tracing 选型结论（R-2） |
| `poc/poc02-model-schema` | `instance.rs::canonicalize` 作 ADR-017 基线；50k 元素 ≈ 10.5 ms 是「全量 DOM 够用」的实测依据 |
| `poc/poc03-repo-rusqlite`、`poc03-repo-port`、`poc03-repo-diesel`、`poc03-repo-sqlx`、`poc03-repo-testkit` | rusqlite(bundled) 主选（ADR-004）；两阶段写入 + `base_revision` CAS 的难逆语义；6 线程同预期 → 冲突识别率 100% 的场景被 F5 复用 |
| `poc/poc04-generation-spike` | 证明生成链不得进阶段 1（计划「禁止晋升」清单） |
| `poc/poc05-agent-mcp-spike`、`poc06-workspace-exec-spike` | MCP/Agent 与执行隔离的阶段边界；`RLIMIT_AS` 在 Darwin 的硬缺口 → R-11，阶段 1 不触碰资源配额 |

**待做 PoC（阶段 1 明确不做，需真实环境）**：

1. 多进程/多实例真实并发下的 CAS 与 `busy_timeout` 行为（同进程已证，跨进程未证）。
2. 掉电与 `fsync` 失败下的两阶段写入恢复语义（需要可控故障注入环境）。
3. `detect_inconsistency()` 全表扫描在大数据量下的开销。
4. 流式/增量校验的跨元素约束扫描与回退机制（ADR-003 的前置条件）。
5. Tauri 与 PostgreSQL 候选（R-2 保持候选，不晋升为既成事实）。

---

## 7. MLT-IMPL-01 §7.7「首期范围」十条口径差

§7.7 列了 10 条首期范围，其中第 2 条「创建 Requirement Model」与第 8 条「创建 Baseline」**未被 Golden Project 场景触达**（第 1 条只做到「模型定义导入」）。这不是实现遗漏而未记录，而是两份规范之间的口径差：

- 分阶段计划 F7 段明令「领域对象仅 **Project + Task**」，十项能力照 IMPL-08 §7 表格取值（无 requirement/baseline 能力）；
- IMPL-08 §16（L567）把「扩展 Requirement Model 和 Domain Model」列为**后续阶段**；IMPL-08 §6 / §7 / §11.3 均无对应条目；
- 计划把 F7 的出口定为「IMPL-08 §14 十二条」，因此 M1 以 §14 判定；
- Baseline 的可用性在 F3（`ModelBaseline` + `BaselineMember` 不可静默改集）与 F5（`sqlite_repository.rs::baseline_freezes_member_revisions`）持有证据，只是没有能力入口与端到端场景。

逐条对账表与「通过/部分/移交」判定见 `F7-evidence.md` 的「MLT-IMPL-01 §7.7 首期范围」小节；该口径差已登记 `docs/adr/RISK-LEDGER.md` **R-16**。

**M1 评审已裁决（2026-12-19）：正式移交阶段 2**，不补进阶段 1。理由是把两条场景强行塞进本轮会与计划 F7 段「领域对象仅 Project + Task」和 IMPL-08 §6/§7/§11.3 的场景集正面冲突，而 IMPL-08 §16（L567）本来就把 Requirement / Domain Model 扩展列为后续阶段——两条规范并不真矛盾，只是阶段划分不一致。因此走 BASE-06 §14 变更治理把裁决写回规范面：

- **MLT-IMPL-01**：§7.7 第 2、8 两条标注为阶段 2 承接，新增 §14 变更记录 **CH-001**（类型 **Compatible**，版本 1.0→1.1）；
- **IMPL-08**：文本未改（仅回指其 §16 L567 既有口径），故 §14 十二条出口判定不受影响；
- **分阶段计划**：§5 新增 **P2-8** 承接行（Requirement 类型注册 + 用例、示例 Baseline 场景 + GP 断言与验收表重跑），§13.2 M1 行记「已达成」。

**本报告不因此抬高完成度**：`taskflow.requirement` 仍未注册、示例内仍无 Baseline 场景、无对应 GP 断言；Baseline 的**机制**仍按 IMPL-01 §11 第 6 项属阶段 1 已交付（F3 领域层 + F5 `baseline_freezes_member_revisions` 持有证据），裁决只改变责任阶段而不改变实测状态。R-16 **仍开放**至 P2-8 完成，届时才可宣布 §7.7 十条全部达成。

---

## 8. §15 阶段交付物清单对账

| §15 交付物 | 位置 | 状态 |
|---|---|---|
| Rust Workspace 工程 | `modlattice/`（8 核心 crate + 1 示例成员） | 已交付（F1） |
| Domain Kernel | `crates/modlattice-kernel` | 已交付（F2，103 例） |
| Model Identity 与 Model Object | `crates/modlattice-model` | 已交付（F3，161 例） |
| Schema Runtime | `crates/modlattice-schema` | 已交付（F4，250 例） |
| SQLite Model Repository | `crates/modlattice-repository` + `crates/modlattice-storage-sqlite` | 已交付（F5，37 + 55 例） |
| Capability Registry | `crates/modlattice-capability/{registry,discovery}` | 已交付（F6，117 例） |
| Capability Executor | `crates/modlattice-capability/executor.rs` + `crates/modlattice-runtime/capability` | 已交付（F6） |
| TaskFlow Golden Project | `examples/taskflow` | 已交付（F7） |
| 自动化测试 | 808 例 + `scripts/check.sh` 六项门禁 | 已交付 |
| Golden Project 执行报告 | 本文件 | 已交付 |
| 技术 PoC 记录 | `poc/`（§6 回指） | 已交付（既有） |
| 未完成事项清单 | 本报告 §4 / §5 / §6 / §7 + `RISK-LEDGER.md` R-12~R-16 | 已交付 |

---

## 9. 复现步骤

```bash
cd modlattice
bash scripts/check.sh                                   # 六项门禁，期望末行「门禁通过」
cargo test -p taskflow --test golden_project            # 期望 14 passed / 0 failed
cargo test -p taskflow --test domain_rules_beyond_schema # 期望 10 passed / 0 failed
rm -rf /tmp/taskflow-golden && cargo run -q -p taskflow --bin taskflow-golden-project /tmp/taskflow-golden
echo $?                                                 # 期望 0；目录内 repo.db + content/
python3 scripts/deps-check.py                            # 期望末行含「taskflow 无反向依赖」
```

五次门禁实测（上述命令均在 `modlattice/` 下执行）：

| HEAD | `check.sh` | 用例 | 日志 | 备注 |
|---|---|---|---|---|
| `b99378a`（代码收口） | 退出码 0，六项全绿 | 62 套件 / **808 passed / 0 failed** / 0 条代码或 doc 告警 | 1222 行 | 即 `F7-evidence.md` 的 `commit_id`/`execution_id` 来源 |
| `0e76942`（docs 收口） | 退出码 0，六项全绿 | 62 套件 / **808 passed / 0 failed** | 1226 行 | 本轮仅改 markdown，数字逐项不变 → 证据不因文档提交而漂移 |
| `524ac36`（R-16 裁决回写件） | 退出码 0，六项全绿 | 62 套件 / **808 passed / 0 failed** | 1222 行 | 裁决回写仍仅改 markdown（含 IMPL-01 规范文本），代码零变更；数字与 `F7-evidence.md` 逐条表完全一致 |
| `2b8d8c8`（criterion 补声明件） | 退出码 0，六项全绿 | 62 套件 / **808 passed / 0 failed** | 1231 行 | M1 完成审计发现的唯一静默偏离修正件；自 `b99378a` 起首次触碰非文档文件（仅 `Cargo.toml` +7 行），门禁中性理由见下「可核事实」第 2 项 |
| `ecd964e`（M1 出口收口件） | 退出码 0，六项全绿 | 62 套件 / **808 passed / 0 failed** | 1222 行（存 `_raw/m1-final-check.log`） | 在阶段 1 的**交付终态**上重跑；其后的唯一提交只往本表追加一行 markdown——`check.sh` 六步均只作用于 Rust 源码与 Cargo 声明（前五步是 cargo 子命令，第六步 `deps-check.py` 读 `cargo metadata --no-deps` 的声明边），不读 markdown，故不影响上述数字 |

日志里出现的 7 处 `warning` 字样均为环境侧提示（`~/.cargo/config` 路径弃用）与
`check.sh` 自身的步骤标题，**不是**代码/文档告警（按此区分计 0 告警）。

**真实运行也在 `524ac36` 上复跑过**（工作树当时干净）：`cargo run -q -p taskflow --bin taskflow-golden-project /tmp/f7-run-m1`
→ 退出码 **0**，126 行，`[小结] 调度 13 次（SUCCEEDED 9），Execution Record 回读 13 条，Evidence 记录 28 条，对照断言失败 0 条`，
与 §2.1 当时捕获的日志逐数字一致（两份日志仅差数据目录名的字符长度），即 M1 出口结论在阶段 1 结束时仍**可复现**而非仅当时成立。

**引入 criterion 声明后（`fd829dc`）又跑了第三次**：`cargo run -q -p taskflow --bin taskflow-golden-project /tmp/f7-audit`
→ 退出码 **0**，126 行，`[小结]` 与上一段**逐字节相同**（13 次调度 / SUCCEEDED 9 / Execution Record 13 条 / Evidence 28 条 / 对照失败 0 条）。
这次复跑是必要的：`2b8d8c8` 毕竟改了 `Cargo.toml`，“门禁中性”不能只靠 `Cargo.lock` 未变推断，必须连同真实运行一起重新取得。

口径说明：本表不写「终止 HEAD」——本节自身的提交会继续前移 HEAD，故只声明**每次验证发生时所在的具体 commit**。
可核事实（分两段，不合并表述）：

1. `b99378a`（证据来源 commit）→ `aad60a9` 为**纯文档区间**：
   `git diff --stat b99378a..aad60a9 -- '*.rs' '*.toml' 'modlattice/scripts/*' '.github/*'` 为空，
   即代码、依赖、门禁脚本与 CI 零变更，808 passed / 0 failed 与真实运行结论在该区间的任一 HEAD 上仍成立。
2. `2b8d8c8` 是该区间后**唯一**的非文档变更，仅给根 `Cargo.toml` 的 `[workspace.dependencies]` 加一条
   `criterion = "0.5"`（补上计划 §F1 清单漏项；M1 完成审计发现并登记，见 `F1-evidence.md` 结构事实与已知缺口第 4 项）。
   它对结论无影响且可核：该条**不被任何成员继承** → 不进入解析图，`Cargo.lock` 的 sha256 在加入前后与
   全量门禁复跑后均为 `789fb2a730bf7dcd5911bb8d991c79e83ae51e6aaf9e4c577143c3838a36834d`（未变），
   且 `cargo check --workspace --offline` 通过；在上述内容上重跑 `bash scripts/check.sh` 得退出码 0、
   **62 套件 / 808 passed / 0 failed**，与 `b99378a` 逐数字一致。

因此上述 808 passed / 0 failed 与真实运行结论在当前 HEAD 仍然成立。

---

## 10. 阶段 2 交付摘要（M2 出口）

> 计划锚点：`docs/plans/Modlattice 分阶段实现计划.md` §5 P2-1 ~ P2-8；
> 缓存计划文档：`阶段_2_需求理解与完整模型工程_0a839851.md`。
> 阶段 2 基线：M1 出口 HEAD（`cargo test --workspace` 808 passed / 0 failed、`scripts/check.sh` 六项全绿）。

### 10.1 交付矩阵

| 切片 | 主题 | 新 Capability | 新架构门禁 | 集成测试 | 证据文档 |
|---|---|---|---|---|---|
| P2-1 | Requirement 领域建模与最小 CRUD | 5（`requirement.model.{create,read,update}` + `requirement.element.{add,update}`） | 2（`requirement_vocabulary_stays_within_layer` + `deps-check` 域集） | `requirement_e2e.rs` | `P2-1-evidence.md` |
| P2-2 | 需求采集与文档解析 | 2（`requirement.source.import` + `requirement.structure.extract`） | 自屏蔽修正 | `requirement_source_e2e.rs`（14 例） | `P2-2-evidence.md` |
| P2-3 | 歧义/冲突/完整性 + 人机澄清 | 3（`requirement.analysis.detect` + `clarification.{open,resolve}`） | `clarification_items_do_not_leak_into_model_lifecycle` | `requirement_clarification_e2e.rs`（11 例） | `P2-3-evidence.md` |
| P2-4 | 需求 → 领域模型映射 | 1（`requirement.model.map`） | RequirementAssociation 自动补全 e2e | `requirement_mapping_e2e.rs`（8 例） | `P2-4-evidence.md` |
| P2-5 | 完整 Model Engineering 与五层模型 | — | `model_layer_purity_preserved`（`ModelLayer` 四 → 五值 + `may_reference`） | 五层集成回归 | `P2-5-evidence.md` |
| P2-6 | Model Mapping 基础能力 | 2（`model.mapping.apply` + `model.element.derive`） | `mapping_is_capability_entry_only` | `model_mapping_e2e.rs`（9 例） | `P2-6-evidence.md` |
| P2-7 | 语义验证与质量门禁 | 2（`model.validate.semantic` + `model.quality.gate`） + `ExtendedType` 8 类 | `type_registry_extension_is_backward_compatible` | `model_validation_e2e.rs`（9 例） | `P2-7-evidence.md` |
| P2-8 | TaskFlow 场景端到端（M1 移交件 R-16 关闭） | 2（`taskflow.requirement.model.create` + `taskflow.baseline.create`） | `taskflow_scenario_reuses_core_capabilities_no_second_entry` | `taskflow_scene_e2e.rs`（8 例：GP-11~14 + 3 装配契约） + `taskflow.requirement` 场景扩展 ModelType 注册 | `P2-8-evidence.md` |

**合计**：新增 Capability **17 行**（对齐计划文档 §Capability 命名矩阵阶段 2 全集），新增架构门禁 **7 条**（P2-1 内 2 + P2-3/5/6/7/8 各 1），新增类型系统扩展 `ExtendedType` 8 值，新增 `taskflow.requirement` 场景 ModelType。

### 10.2 阶段 2 三道门禁（收口 HEAD 复跑）

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | **1121 passed / 0 failed**（阶段 2 累计净增 +313，涵盖 Unit / Component / Integration / Contract / Architecture / Property 六层） |
| 六项工程门禁 | `bash scripts/check.sh` | fmt / clippy / test / check / doc / deps 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 阶段 2 相关 crate（modlattice-requirement / modlattice-schema / modlattice-runtime / taskflow）零告警 |

### 10.3 阶段 2 Golden Project 复跑（TaskFlow 场景端到端）

`cargo run -q -p taskflow --bin taskflow-golden-project /tmp/p2-final-run` → 退出码 **0**：

- MLT-IMPL-08 §11.3 GP-01 ~ GP-10 **全 PASS**（阶段 1 基线用例不回退）；
- §3.3 第 7 条差分证据（Domain Rules Beyond Schema）**10 例全 PASS**；
- 内联单测 + Integration：**29 lib tests + 14 golden_project tests + 10 domain_rules tests + 7 mcp_golden_project tests 全绿**；
- `[小结] 调度 13 次（SUCCEEDED 9），Execution Record 回读 13 条，Evidence 记录 28 条，对照断言失败 0 条`（与 M1 逐字节一致）；
- `taskflow.schemas::load()` 从 2 契约扩到 **3 契约**（`taskflow.project` / `taskflow.task` / `taskflow.requirement`），全部通过生产 `SchemaLoader` 加载 + Type Registry 闭合 + 摘要可复现。

阶段 2 场景端到端在 modlattice-runtime 侧另立 `taskflow_scene_e2e.rs`（8 例：GP-11 ~ GP-14 + 装配契约 3 例），与上述 TaskFlow bin 输出互补——前者验证核心 capability 装配链（`requirement.model.create` / `requirement.model.map` / `model.revision.create`）经场景 Handler 委派可通，后者验证阶段 1 主链在阶段 2 收口 HEAD 上仍**可复现**。

### 10.4 M2 达成条件对账

计划文档 §Test Plan 与 §P2-8 出口判据的 M2 达成条件全部满足：

- ✅ **P2-1 ~ P2-8 全 VERIFIED**：各片 `docs/implementation/P2-{n}-evidence.md` 字段齐备（IMPL-01 §8.3：`commit_id` / `crate` / `test_suite` / `execution_id` / `test_status` / `timestamp` / 失败详情）；
- ✅ **阶段 2 出口判据「需求到模型闭环可运行、验证分层齐备」**：采集（P2-2）→ 分析（P2-3）→ 建模（P2-1）→ 映射（P2-4）→ 五层（P2-5）→ 转换（P2-6）→ 验证分层（P2-7）→ 场景端到端（P2-8），全链路 capability 注册齐 + Integration 覆盖；
- ✅ **R-16 关闭**：M1 评审移交件（IMPL-01 §14 CH-001）在阶段 2 收口，架构门禁 `taskflow_scenario_reuses_core_capabilities_no_second_entry` 源码层锁定「无第二入口」纪律；
- ✅ **无领域语义新增**（计划文档 §8「不引入新领域语义」）：P2-8 只做端到端复用；`taskflow.requirement` 场景扩展是 ModelType 注册与契约投影，与 `requirement.spec` 12 段结构互补而非替代；
- ✅ **测试分层未破坏 F5 / F6 / F7 纪律**：跨 crate 集成用例仍走真实 `SqliteStore::open` 文件库、零 Mock；
- ✅ **能力目录一致性未破坏**（P2-1 显式纪律）：每片只注册本切片所属行，未落地的行不得提前注册（F6 已 VERIFIED 的能力目录一致性保持）。

### 10.5 阶段 2 已知缺口（显式登记不静默，移交后续）

| 缺口 | 归属 | 说明 |
|---|---|---|
| LLM 类文档解析入口预留但不实现 | 阶段 3 | P2-2 边界，Agent 编排留阶段 3 |
| Clarification Agent 参与入口预留（`ActorKind::AI_AGENT`） | 阶段 3 | P2-3 边界 |
| Clarification UI 交互 | 阶段 7 | P2-3 边界 |
| 完整模型转换 / 双向映射 | 阶段 4 | P2-6 边界 |
| Operation 元模型构造 | 阶段 3 或后续专项 | F4 已登记缺口保持 |
| Set 元素去重语义 / Duration 算术 / DomainType 与 TypeRegistry 联动 | 阶段 3 + P4 | P2-7 边界 |
| F5 已登记的 7 项缺口（多进程真实并发 / fsync / GC / Outbox 投递器 / 快照整库重开演练等） | 阶段 6 或专项 | 计划文档 §跟进 F2 |
| `text.rs` 上移到 kernel | P2-7 或 P2-8 收口项 | 计划文档 §跟进 F1，阶段 2 未落地，保留至阶段 3 |

### 10.6 阶段 3 入口契约（解锁）

阶段 2 VERIFIED 后进入阶段 3（智能体编排与人机协作）的入口前置：

- `ActorKind::AI_AGENT` 就位（P2-1），Agent 参与路径无需再改枚举；
- `ClarificationItem` 生命周期四态 + 决策端口（P2-3），Agent 编排接入点已钉；
- `ExtendedType` 8 类 + `TypeRegistry` 分文件（P2-7），语义级判定不再受类型形态限制；
- `model.mapping.apply` + `model.element.derive`（P2-6），双向映射的边侧原语已就位；
- **无第二入口纪律**（P2-8）：阶段 3 若引入 Agent 编排能力，也必须经 Capability 入口，不得旁路。

上述 8 项缺口与 5 项入口契约已在各片 `P2-{n}-evidence.md` §已知缺口 / §结论 登记，阶段 3 展开执行细节时以本 §10 为汇总索引，不重复罗列。

