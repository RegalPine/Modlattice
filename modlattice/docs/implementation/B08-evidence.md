# B08 有界受理与 CLI／REST／Embedded／Remote MCP 证据

## 范围与当前结论

- 本批交付 RISK-LEDGER **R-3 的「REST／CLI／MCP 三协议实际接线与一致性比对」子项**、
  **R-003／R-006 的「三协议受理接线」**、**R-007 的「协议状态投影接线」**、
  **R-4 的「协议接线」**，以及 §291／§300／§308 要求的：持久有界受理（非内存队列）、
  异步 202 回执、四类预算、执行前/中取消、跨协议同一执行事实回读、REST 真实应用服务
  与 CLI 真调用/回读、stdio 与 Remote Streamable HTTP MCP、宿主 loopback 绑定。
- 基础 HEAD：`23566e5`（B07 出口的提交）。本批为**未提交工作树**结果，不声明外部
  CI／远端部署；Server（PostgreSQL 双租户）与真实 Worker 进程隔离仍属 B09／B10／B12。
- **不整条关闭 R-3／R-4／R-007**：见下「残余缺口」——phase5 真实 Worker Build/Test、
  `Execution NEEDS_RECOVERY` 的进程树侧确认、Server 同源托管与远端 TLS 属 B09／B10／B12。
- 工作树规模：11 个新增文件 + 若干已跟踪文件修改（`git status`）；不提交、不推送。

## B08 实施十条逐条落地

1. **异步入口持久化 ACCEPTED + 202（§1）**：`modlattice-runtime/src/dispatch.rs` 的
   `Dispatcher::accept(&AcceptCommand)` 在身份／载荷／admission 合格后，用**同一**
   `execution_id` 落一条 ACCEPTED 与任务输入引用，REST `POST /executions` 直接回 202
   回执；派发器复用该 id 走 ACCEPTED→PENDING→AUTHORIZED→RUNNING，不调用会二次 begin
   的旧同步 execute。`durable_dispatch.rs` 锁受理—派发复用同一 id。
2. **不写 executions／日志冒充、持久队列可重启回读（§2）**：原始任务输入不入
   `executions`／日志；受控内容存储（`repositories.content()`）保存重启所需正文引用
   与摘要，按租户保护。派发状态落 `0013` 迁移的 dispatch 表，`recover()` 进程重启后
   可回读 CLAIMED 并复位，不用内存队列冒充可靠受理（`assembly.rs` 测试 `recover()==0`）。
3. **许可先于 spawn、四类预算有界、控制独立保留容量（§3）**：`local_budget_limits()`
   给出 `max_in_flight_business/per_tenant`、`max_payload_bytes`、`max_queue_depth`
   与 `reserved_control_slots:2`；获取许可先于派发，HTTP 等待结束不释放仍执行的任务
   许可。`admission_limits.rs` 6 例锁业务／租户／载荷／排队四类越界与过载不伪造 ACCEPTED。
4. **执行前/中取消按合法迁移、CAS 决定竞争（§4）**：ACCEPTED 未调度取消先按合法迁移
   落 PENDING 再 REJECTED 并记 `CANCEL_BEFORE_EXECUTION_CODE`（「执行前取消」）；RUNNING
   取消进入 CANCEL_REQUESTED，只有 B09 确认进程树结束后才 CANCELLED（本批诚实不谎称）。
   超时映射 TIMED_OUT；竞争由 CAS 决定，禁止强行覆盖终态（`idempotency_races.rs`）。
5. **查询/取消回读真实执行与产物引用，跨协议一致（§5）**：`ExecutionAdmission::status`
   ／`cancel` 返回真实执行快照（11 态之一、correlation、父子、输入/输出摘要、错误码）。
   REST `ExecutionDetail`、CLI `execution inspect`、MCP 都投影**同一** `AdmissionStatus`
   字段集，`cli_rest_parity.rs` 实证 CLI 与 REST 回读同一 execution_id／能力／状态。
6. **AppState 持真实应用服务、CLI 真调用/回读、错误模型决定退出码（§6／§300）**：
   - REST `AppState` 注入真实 `DispatcherAdmission`（异步）、`CapabilityExecutionService`
     （同步）、`RequirementStore`（真实回读）、`TracePort`／`AuthPort`（宿主转调真实
     traceability／security）；未注入端点一律 503，绝不伪成功。5 个真实控制器
     `requirements/baselines/traces/approvals/auth` 覆盖真实 P0 工作流、不另造业务实现。
   - CLI（`modlattice-cli/src/rest_client.rs`）作为宿主 REST 的**阻塞式 HTTP 客户端**
     （依赖纪律：deps-check 禁 CLI 直接依赖 runtime/tokio，故经 §308 的共享可信入口
     走 REST，与浏览器/MCP 同一代码路径）。新增 `execution run`（POST `/executions`
     →202 回执）/`inspect`/`logs`/`cancel`；`main.rs` 按错误模型决定退出码：成功→
     `data` 渲染 stdout + 0，失败→`ErrorResponse` 渲染 stderr + `from_error_code`；
     无 `--base-url`/`MODLATTICE_URL` 或未接线端点→`RESOURCE_UNAVAILABLE`（10），
     非法 JSON 输入→`INVALID_ARGUMENT`（2）。未知命令由 clap 拒绝（非 0）。
7. **stdio 真实 initialize/tools/resources/prompts/call + 生命周期（§7）**：
   `protocol/transport.rs::run_stdio` 用 rmcp 真实 serve，stdout 仅 JSON-RPC、诊断走
   stderr，EOF／取消／shutdown 有处理（`stdio_process_flow.rs`）。
8. **Remote MCP Streamable HTTP，复用同一可信入口（§8）**：`protocol/http.rs` 复用
   rmcp 的 `StreamableHttpService` 挂载 axum，认证／Origin／租户／幂等走同一
   `ExecutionAdmission`；会话绑定主体。`remote_mcp_flow.rs` 证明 Remote 客户端与
   REST/CLI 对同一能力产生同一受理事实。
9. **Local/Server 非阻塞 listener、loopback、Host/Origin 校验、明确 CORS（§9）**：
   Local 宿主 `assembly.rs` 在同一 Tokio Runtime 内装配 REST + `/mcp`（默认 loopback、
   Host 校验、非 permissive）；绑定/启动失败返回非零（`main.rs`）。
10. **发现只展示授权的真实已发布契约（§10）**：`install_platform_capabilities` 安装
    requirement/model/prototype/engineering 能力；未实现的非 P0 入口（Local 的审批
    `ApprovalPort`、真实列表/日志）明确 503／不支持，本计划 P0 入口不借此宣布完成。

## 本次已执行命令与结果

命令均在 `modlattice/` 下执行（HEAD `23566e5` 工作树）。

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-cli --test cli_process_flow` | 5 passed／0 failed | version 真成功；无宿主→RESOURCE_UNAVAILABLE(10)；不可达基址→10；非法 JSON 输入→INVALID_ARGUMENT(2)；未知命令非 0 |
| `cargo test -p modlattice-local --test cli_rest_parity` | 2 passed／0 failed | §308：CLI 子进程 `execution run` 得 202 + 真实 execution_id，REST `GET /executions/{id}` 回读同一事实；CLI inspect/cancel 同事实（取消→REJECTED）；未接线 `model inspect`→10 且不打印成功负载 |
| `cargo test -p modlattice-local --test rest_genuine_flow` | 2 passed／0 failed | §291／§6：POST 创建经共享同步入口真实写库→SUCCEEDED；GET 经 RequirementStore 真实仓储回读同一载荷、未知→404；auth 签发/校验/撤销转调真实 Authenticator |
| `cargo test -p modlattice-rest --test api_contract_flow` | 4 passed／0 failed | REST 契约（替身受理）：202 回执、错误映射、未装配端点不伪成功 |
| `cargo test -p modlattice-runtime --test durable_dispatch` | 6 passed／0 failed | §1／§2：受理→派发复用同一 id、持久可回读、重启 recover |
| `cargo test -p modlattice-runtime --test admission_limits` | 6 passed／0 failed | §3：四类预算越界、过载不伪造 ACCEPTED、控制保留容量 |
| `cargo test -p modlattice-runtime --test idempotency_races` | 4 passed／0 failed | §4：CAS 决定竞争、不强行覆盖终态 |
| `cargo test -p modlattice-mcp --test stdio_process_flow` | 2 passed／0 failed | §7：stdio 真实 initialize/tools/call + 生命周期 |
| `cargo test -p modlattice-mcp --test remote_mcp_flow` | 2 passed／0 failed | §8：Remote Streamable HTTP 与可信入口一致 |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | 见下「门禁」 | 无告警 |
| `python3 scripts/deps-check.py` | 通过 | CLI 新增 reqwest(blocking) 不违禁；tokio 仍仅在 mcp/rest/HOSTS |

## 门禁

`bash modlattice/scripts/check.sh` 六步全绿（fixtures／xref／fmt／clippy(-D
warnings)／test／check／doc／deps），退出码 0：`cargo test --workspace` **1993
passed／0 failed**。本批较 B07 净增 CLI 客户端与三协议一致性用例（`cli_process_flow`
5＋`cli_rest_parity` 2＋`rest_genuine_flow` 2＋`api_contract_flow` 4＋`durable_dispatch`
6＋`admission_limits` 6＋`idempotency_races` 4＋`stdio_process_flow` 2＋`remote_mcp_flow` 2）。

- 说明：本轮首次全量 `check.sh` 因宿主磁盘 100% 满（`target` 累积 48G 陈旧增量缓存）
  触发 rustc `No space left on device` IO 失败；`cargo clean` 清理可再生的构建缓存
  后重跑门禁。此为环境事件，与被测代码无关。

## 残余缺口（不得据本批关闭的项）

- **B09**：RUNNING 取消的 `CANCEL_REQUESTED→CANCELLED` 需真实进程树退出确认；
  `Execution NEEDS_RECOVERY` 的进程侧恢复、Linux Worker 文件隔离。
- **B10**：Server 同源托管 Web、远端 TLS／可信 TLS 终止、PostgreSQL 双租户一致性。
- **B12**：phase5 真实 Worker Build/Test 贯通 Requirement/Model Baseline 前置闸门链。
- **本批诚实保留的不支持项**：Local 审批 `ApprovalPort`（无跨进程来源）、`executions`
  真实分页列表与真实日志（属 B09 受控进程）端点恒 503——§10 允许非 P0/未实现入口明确
  不支持，但不借此宣布 B08 相关 P0 完成。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD（B07 出口提交），未留可与运行台账对账的执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `23566e5` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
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

## MCP 工具面验证轮取证（2026-12-23，纯测试/文档轮）

基础 HEAD：`51de8b1`（宿主可信侧委托解析与注入）。本轮**不改任何生产代码**，只为 B08 的 MCP
工具面补可执行覆盖，并把逼出的一条真实缺口登记为 RISK-LEDGER **R-17**（见
`docs/adr/RISK-LEDGER.md` §七）。下列数字均为本轮 `cargo test` 实测输出，不是推算。

### 33 = 30 同步 + 3 受理 的清单实测

三个互相独立的来源给出同一个数：

| 来源 | 取证方式 | 结果 |
|---|---|---|
| 领域侧常量 | `mcp_tool_surface_flow.rs::tool_surface_matches_runtime_catalogues_and_is_fully_touched` 枚举 9 个 runtime catalogue（requirement/model/modeling/consistency/prototype/engineering/formal/fsir/incremental）取 `id` 去重 | 恰 **30** 项 |
| 受理元工具 | 断言 `modlattice_mcp::gateway::TOOL_EXECUTION_{ACCEPT,STATUS,CANCEL}` 三个字面量逐项等于 wire 名 | `execution.accept/status/cancel` |
| 真实进程 | `mcp_stdio_surface_flow.rs` spawn `modlattice-local mcp-stdio` 子进程发 `tools/list` | 恰 **33** 个工具名 |

同一门禁用例还用 `std::include_str!` 断言 33 个工具名逐一以字面量出现在测试源里，于是
**新增第 34 个工具而未覆盖即 CI 红**（把「工具数膨胀」这条 R-005 纪律从口头变成断言）。

### 本轮新增/修改用例与结果

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-local --test mcp_tool_surface_flow` | **18 passed／0 failed** | 30 个同步工具全部经 `CapabilityExecutionService::execute` 实际调用：桶 1 零先决 11 例（adapter catalogue/detect/parse、validate.semantic、quality.gate、consistency.check、formalization.map、incremental.analyze、engineering.plan、prototype.discover、model.read）全绿；桶 1 另 1 例钉住幂等键策略（计划 §1.1 的负向断言，见下）；桶 2 三例（requirement 链／model 链／prototype 链）覆盖 20 个工具，与桶 1 去重后恰为 30 个同步工具。3 个受理元工具在本二进制内经 `inst.admission()` 的 accept→status→cancel 三态实调 + wire 名钉住（字面量门禁），其**帧级**调用见下一行；桶 3 两条诚实边界 |
| `cargo test -p modlattice-local --test mcp_stdio_surface_flow` | **1 passed／0 failed** | 真实 stdio 帧：33 工具面 + 同步分支帧（`model.adapter.catalogue`）+ 受理分支帧（accept→status→cancel）共用同一条 stdin/stdout |
| `cargo test -p modlattice-local --test mcp_admission_inert` | **2 passed／0 failed** | R-17 取证，见下小节 |
| `cargo test -p modlattice-local -p modlattice-mcp` | 全绿：local **63 passed**（lib 26＋cli_rest_parity 3＋host_http_flow 1＋admission_inert 2＋delegation_flow 2＋stdio_surface 1＋tool_surface 18＋rest_genuine 2＋rest_read_side 8；另 `src/main.rs` 单元目标 0 例、doctest 0 例）、mcp **129 passed**（lib 124＋remote 2＋stdio_process_flow 3） | 无回归；`stdio_process_flow` **用例数不变（HEAD 已 3 例，本轮仍 3 例）**，改动是在既有 `stdio_subprocess_initialize_tools_and_call_share_admission` 内 +2 处断言（stub registry 工具数 `==4` 的边界钉住、`sync.echo` 同步分支帧），净增 20 行 |
| `cargo fmt --check --all` / `cargo clippy --workspace --all-targets -- -D warnings` / `python3 scripts/deps-check.py` | 退出码均 0，clippy `Finished` 无告警（覆盖 mcp/rest/cli/runtime/taskflow/local/server），deps-check 报完整成员依赖禁令通过 | 门禁未破；`modlattice-mcp` 仍不依赖 runtime/local |
| `cargo test --workspace` | **2603 passed／0 failed／1 ignored**（219 个测试目标），命令退出码 0 | 本轮新增的 **21 例**（18＋1＋2，均在 `modlattice-local`）无回归；该跑次同时含 taskflow Golden Project 与全部跨 crate 真库用例。**那 1 例 ignored 与本批无关**：`crates/modlattice-mcp/src/protocol/transport.rs:8` 的 ```` ```ignore ```` 用法示意 doctest（既有），本批未新增也不豁免任何 `#[ignore]` 用例 |
| `python3 ../poc/scripts/xref-check.py` | ✓ 四向交叉引用全部可解析 | 本批新登记的 R-17 不破坏台账校验 |

链式取证的具体结论：`requirement.source.import → structure.extract → model.create →
analysis.detect → finding.record → clarification.open → clarification.resolve(CLOSED) →
element.add → element.update → model.read → model.map` 与
`model.update(CONFIRMED) → baseline.freeze → model.baseline.create → element.derive →
mapping.apply(appliedCount≥1) → mapping.adjudicate(decisionDigest) → fsir.build(fsirDigest)`
两条链在真实 SQLite 上跑通，产出键逐条断言（非「只要不报错就算过」）。本轮另补一条
`prototype.register → prototype.discover` 链，使 `discover` 断言的是**非空命中**而非空数组。

### 契约纠偏（本轮实测推翻的 12 处直觉假设）

这些不是测试技巧，而是能力契约的既有事实，此前无任何文档记录：

1. `model.validate.semantic` 注册版本是 **1.1.0**（`SEMANTIC_VALIDATE_CONTRACT_VERSION`），1.0.0 未注册；
2. `requirement.spec.statement` 必须是**对象**（手写字符串被 schema 拒），故夹具改用领域构造器；
3. `requirement.element.add` 的 `payload` 与 `element.update` 的 `patch` 都必须含 `id`；
4. `requirement.finding.record` 要求 `extractionModelId`/`extractionRevisionId`，而 `structure.extract`
   只有在入参带 `sourceModelId`+`sourceRevisionId` 时才回产这两个 id；
5. `requirement.model.read` **不查库**，它是要求调用方回传 spec 的恒等投影（缺 spec 即诚实拒绝）；
6. `requirement.model.update` 需 `expectedRevision = 当前 revision`，`baseline.freeze` 取的是 CONFIRMED 后的 revisionId；
7. `model.baseline.create` 返回键是 **`baselineId`**（非 `baselineModelId`）；
8. `model.element.derive` 的 `derivationKind` 词表仅 **RENAME/WRAP/PROJECT**；
9. `prototype.discover` 会丢弃无 `latest_version` 的候选，故 register 必须 `set_latest_version`；
10. `model.validate.semantic` 的扩展类型词表全小写（number/duration/identifier/uri/list/set/map/domain-type），写 `STRING/INTEGER` 判 unknown；
11. `analysis.detect` 对「干净」spec 返回 0 findings，链式取证必须让 statement 含模糊词（如「尽快」）
    才有 Ambiguity finding 可继续走 finding/clarification 链——否则该链是静默空跑；
12. **缺幂等键的拒形不在预期位置**：`IdempotencyPolicy::RequestKey` 能力无键时，执行器不是
    返回一个「带 `error` 的结果」（§8.2 拒就是那个形状），而是直接**服务层
    `Err(ApplicationError { category: Validation, code: INVALID_ARGUMENT })`**，`path` 为
    `/idempotency_key`、消息逐字带上契约申报的 `REQUEST_KEY` 与「（§9.1）」（executor.rs L198-223）。
    而 MCP wire 层（`gateway.rs::resolve_sync_idempotency_key`）对无键调用会兜底生成一次性键，所以
    **该拒在 `tools/call` 帧路径上不会重现**——本轮把它固定在服务入口（`mcp_tool_surface_flow.rs::
    bucket1_request_key_tools_reject_missing_idempotency_key`）：缺键拒（且不掺 §8.2）→ 带同一稳定键
    首调不判复用且产输出→同键同载荷重放必须 `reused=true` 且指认同一 `execution_id`/`output_digest`，
    并以 `IdempotencyPolicy::None` 工具无键照常通过作对照。

### `execution.*` 受理期无授权、执行期无越权消费的取证

`mcp_admission_inert.rs` 把当前语义钉成断言（两条用例）：

- **真实 stdio 路径 + 零委托数据目录**：`execution.accept` 仍返回 `ACCEPTED`；由**第二个独立
  SQLite 连接**读回该行 —— `actor_type = System`（**不是** `McpClient`）而 `actor_id` 确实是
  稳定的 MCP 客户端身份，`handler_id = NULL`、无输出摘要、无 `completed_at`、按能力计数恰 +1、
  出现在 `list_unfinished`；随后 `execution.status` 回读 `ACCEPTED`、`execution.cancel` 后库内
  行转终止态且 `completed_at` 非空（回执与落库同一事实）。
- **同实例同 agent 同时刻的路径不对称**：委托表为空时，同步 `requirement.source.import` 被 §8.2
  拒（诊断含 §8.2/Delegation），而受理路径照样 `ACCEPTED` —— 证明缺口是路径级，不是输入级。
- **触发条件的反事实**：显式扮演 worker 消费者调用 `Dispatcher::dispatch_next()`，同一行零委托
  也从 `ACCEPTED` 直达 `AUTHORIZED→RUNNING`，推进全程委托表始终为空，且 `actor_type` 仍是 `System`。
- **一处对早期假设的更正**：`mcp-stdio` 子命令确实不启派发循环（`modlattice-local/src/main.rs:195-206`），
  但 `serve`（:182）与 `LocalHost::start`（`host.rs:92`）**已经在跑** `run_dispatch_loop` → `dispatch_next()`，
  推进后丢弃任务（`main.rs:180-181` 自陈「真正的进程级执行和终态收尾属 B09」）。故 R-17 的现状不是
  「完全惰性」，而是「无越权执行、但状态标签不实且推进不经授权」。

### 本轮未做与不声称

- 未跑 `cargo build --release` 的 release-stdio 手工复现清单（CI 不做 release 构建），帧级证据来自
  debug 二进制的真实 `mcp-stdio` 子进程；
- 未改 `AdmissionCommand`／`Dispatcher::accept`／`gateway.rs`，R-17 **OPEN**，修复切点与
  被否决方案已写进 `docs/adr/RISK-LEDGER.md` §七的 R-17 行（共享切点修，不得只在
  `gateway.rs` 加检查：那会破坏三协议同一 `DispatcherAdmission` 不变量，且
  `modlattice-rest/src/controllers/executions.rs` 同洞未修），触发点为 worker 派发消费者接线的同一提交；
- 本节不关闭 R-3／R-4／R-003／R-006／R-007，也不改变 B08 既有的关闭结论；
- **本节无 RUN-LEDGER 绑定**：本轮跑了上表逐条列出的定向用例、`cargo test --workspace`
  全量用例与 fmt／clippy／deps-check，但**未跑** `bash scripts/check.sh` 全量六步（该脚本
  会同时跑 fixtures／xref／doc／acceptance-manifest 并维护 `RUN-LEDGER.md`），故刻意不写
  `EXEC-…` 执行编号（不得拿未过完整门禁的结果冒充已绑定轮次）；
  上一轮 `EXEC-b7a8ef8-70077-162722` 的绑定仍只覆盖上方「执行身份绑定复补」节所列内容。
