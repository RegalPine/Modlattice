---
poc: POC-05
主题: Agent & MCP 预研（rmcp 候选可用性 + 最小 Tool/输入 Schema + 进程内调用往返 + SDK 边界纪律）
结论状态: 待验证（预研 spike，ARCH-015 §14.1 未达全条件；对应 ADR 严禁 ACCEPTED）
关联规范: [MLT-ARCH-015 §11, MLT-ARCH-015 §5.3, MLT-ARCH-007, MLT-IMPL-07 §12, MLT-IMPL-03 §8, MLT-IMPL-02 §12, MLT-ARCH-015 §15 R-004/R-005]
关联 ADR: [MLT-ADR-006（PROPOSED）, MLT-ADR-013（DEFERRED）]
crate: poc/poc05-agent-mcp-spike/
测试: poc/poc05-agent-mcp-spike/tests/
commit: d1d5825
---

# POC-05 验证报告：Agent & MCP（预研 spike）

## 1. 验证目标（回指 ARCH-015 §11 / 计划 §C2）

**深度定位**：轻量预研，非出口必须项。只回答一个收窄问题——「Rust 侧是否存在可用的 MCP SDK，使最小 Tool + 输入 Schema + 调用往返成立，并且能在**类型形状**上阻止把 SDK 内部结构当领域模型」。**不建 MCP Server 产品件**（阶段 3 交付），不接真实 Agent 运行时、不接 HTTP/stdio 传输。

ARCH-015 §11.2 十项验证内容中，本组只覆盖 **4 项的最小切片**：

| §11.2 条目 | 本组覆盖 | 证据 |
|---|---|---|
| 3. MCP Tools | ✅ 最小 Tool ×2（`model.list` / `model.content_hash`） | `tests/roundtrip.rs` |
| 6. Input/Output Schema 映射 | ✅ 单向（领域参数类型 → JSON Schema → 线上） | `schema_is_generated_from_domain_param_type_in_one_direction` |
| 2. Capability Executor（统一入口方向） | ✅ 所有工具经单一 `CapabilityPort::invoke` | `src/lib.rs` 类型形状 + `tests/boundary.rs` |
| 10. 错误与审计关联（错误侧一半） | ✅ 11 类 L1 错误 → JSON-RPC 码唯一映射，领域码留存 | `tests/error_mapping.rs` |
| 1. Capability Registry / 4. Resources / 5. Prompts / 7. 身份与权限上下文 / 8. 高风险审批 / 9. 执行状态查询 | ❌ **完全未触碰**（能力清单是静态常量，审批与执行记录未建模） | — |

覆盖缺口即结论状态只能是「待验证」的直接原因：§11.3 七条验收标准中，**「高风险操作不能通过工具调用绕过审批」「每次工具调用具有可追踪身份与执行记录」两条无任何证据**，「Agent 能够读取执行结果并继续协调后续任务」只验证了单次往返。

## 2. 环境与工具链指纹（可复现前提，ARCH-015 §2.3）

- OS / arch：macOS (darwin 25.6.0) / aarch64，Apple M1，16 GiB
- rustc / cargo：1.99.1（stable，`poc/rust-toolchain.toml` 锁定），edition 2024，resolver 3
- 关键依赖实测版本（`Cargo.lock`）：**rmcp 3.16.0**（清单声明 `version = "3"`，features `server`,`client`,`macros`；本地缓存另有 3.10.0，实际解析 3.16.0）、schemars 1.2.3、tokio（dev-dependency，仅用于 `duplex` 与 `#[tokio::test]`）
- 复现命令：`bash poc/scripts/check.sh`（fmt → clippy `-D warnings` → test）、`cargo test -p poc05-agent-mcp-spike --release -- --ignored --nocapture`（往返粗测）、`bash poc/scripts/mcpbuild.sh`（feature 组合探针的冷编译/体积/依赖节点）、`cargo tree -p poc05-agent-mcp-spike -e normal -i reqwest`（传递依赖归因）

## 3. 验证内容与方法

代码分两层，边界用**目录 + 断言**双重锁死，而非只写在文档里：

| 关注点 | 做法 | 证据测试 |
|---|---|---|
| SDK 不外泄 | `src/lib.rs` 只暴露 [`ToolSpec`]（只读投影）与 [`CapabilityPort`]；`src/edge.rs` 是全 workspace 唯一 `use rmcp::` 之处 | `domain_layer_source_never_mentions_the_sdk`、`only_the_edge_crate_depends_on_rmcp` |
| 上游协议无关 | poc01/poc02/poc03 清单不得含 rmcp/axum/tauri/模板引擎 | `upstream_crates_stay_protocol_free` |
| Schema 映射方向 | 参数类型 `ModelRefParams` 由领域侧定义并 `derive(JsonSchema)`，SDK 反向生成线上 `inputSchema`；反向（线上 JSON 直接当领域模型）在本设计中不可表达 | `schema_is_generated_from_domain_param_type_in_one_direction` |
| 调用往返等价 | `tokio::io::duplex` 进程内 client↔server，断言 MCP 返回值 == 直接领域调用返回值 | `call_tool_returns_the_same_value_as_direct_domain_invocation` |
| 能力声明一致 | `tools/list` 远端名单 == 本地 `exported_tools()` 投影 | `tools_list_roundtrip_matches_domain_projection` |
| 错误不降级 | 11 个 L1 分类逐一映射到标准码，领域 `code`/`category`/`path` 保留在 `ErrorData.data` | `tests/error_mapping.rs`（4 项） |
| 真实领域动作 | 工具不是 echo：内部走 POC-02 `ModelInstance::parse` + 规范化内容哈希（64 位十六进制） | 同上往返测试 |

## 4. 结果与证据

### 4.1 测试运行

`bash poc/scripts/check.sh` → **门禁通过**（fmt + clippy `-D warnings` + 全 workspace 测试）。全 workspace 累计 **72 项通过 / 0 失败 / 3 忽略**（POC-04 后的 60 项基础上新增本组 12 项）。

POC-05 单 crate **12 项通过 / 0 失败 / 2 忽略**（忽略项为粗测，需 `--release --ignored` 显式运行）：

| 测试文件 | 通过数 | 内容 |
|---|---|---|
| `tests/roundtrip.rs` | 4 | 进程内 tools/list、tools/call 往返与 Schema 方向 |
| `tests/boundary.rs` | 4 | SDK 依赖边界（源码/清单双向断言） |
| `tests/error_mapping.rs` | 4 | 11 类映射完备性、服务端故障不降级、追溯字段留存 |
| `tests/perf_probe.rs` | 0（2 ignored，采集数据用） | 往返延迟粗测 |

### 4.2 §11.3 已验条目的断言证据

- **Agent 能发现正式能力**：`tools/list` 返回 `["model.content_hash","model.list"]`，与领域侧投影逐项相等 → 能力声明无丢失、无 SDK 侧私自增补。
- **Agent 能依据输入 Schema 构造请求**：`inputSchema` 为 `type=object`、`required=["name"]`、`properties.name.type=string`，全部由 `ModelRefParams` 派生（`schemars::schema_for!` 独立派生结果一致）。
- **不合法请求被核心服务拒绝**：请求未注册模型 → 客户端收到 `ErrorCode::RESOURCE_NOT_FOUND(-32002)`，且 `data.code == "MODEL_NOT_REGISTERED"`、`data.category == "NOT_FOUND"` → 拒绝发生在领域层而非协议层。
- **MCP 不绕过 Capability Executor**：`McpEdge` 只持有 `Box<dyn CapabilityPort>`，无 repository/DB/文件句柄可达路径；工具函数体只有 `self.port.invoke(...)` 一条出口。
- **错误映射唯一**：`to_error_data` 是唯一映射点，测试穷举 11 个分类（无 `_ =>` 兜底漏项风险），并锁死「Execution/Dependency/Internal 必须是 -32603，不得伪装成参数错误」。

### 4.3 §5.3 约束落地证据（不得把 SDK 内部结构当领域数据模型）

ARCH-015 §5.3 末句约束，同时由 MLT-IMPL-07 §12（禁止 Capability Domain Crate 引入 MCP SDK/HTTP Server SDK/数据库驱动）、MLT-IMPL-03 §8（Domain Kernel 不直接依赖 Agent 或 MCP SDK）、MLT-IMPL-02 §12（capability 不依赖 MCP SDK）三处规范独立重申。本组把它转成**可执行断言**而非口号：

1. `ToolSpec`（领域侧）字段只有 `name/description/input_schema: serde_json::Value` —— 不出现任何 `rmcp::` 类型；SDK 的 `rmcp::model::Tool`（`Cow<str>` 名、`Arc<JsonObject>` schema）仅在 `exported_tools()` 内被解构，转换是单向的。
2. `CapabilityPort::invoke` 的参数是 `serde_json::Value`（中立），返回 `DomainResult<String>`（领域错误），**不接受 `RequestContext`/`Peer`/`Service` 等 SDK 句柄**。
3. 传输类型（`duplex`、`RunningService`、`RoleClient`）只出现在测试里，`src/` 内没有任何 transport 引用 → 阶段 3 换 stdio/HTTP 传输不改领域层。
4. 上述 1/2 由 `tests/boundary.rs` 读取源码文本断言（`!domain_src.contains("use rmcp")`、`!code_only.contains("rmcp::")`），3 由「poc05 是 workspace 中唯一声明 rmcp 的 crate」断言覆盖。

### 4.4 候选差异实测（三项非预期发现）

| # | 实测发现 | 影响 | 处置 |
|---|---|---|---|
| 1 | **计划里的「候选 `rmcp` / `rust-sdk` 择一」不成立**：`rust-sdk` 是 GitHub 仓库名（modelcontextprotocol/rust-sdk），其发布 crate 名就是 `rmcp`；本地 registry 只有 `rmcp` / `rmcp-macros`，无任何名为 `rust-sdk` 或含 `mcp` 前缀的替代 crate（ARCH-015 与 IMPL-01/02/03/07 也从未点名候选 crate） | 若按字面理解会误以为「SDK 候选已对比」，实际候选数=1 | 报告显式更正；真正的对比面改写为「rmcp vs 手写 JSON-RPC 2.0 基线」，两者均实测依赖重量（§4.5）并写入 ADR-006 的 Considered Options |
| 2 | **rmcp 的 `default` features 含 `base64`,`chrono`,`macros`,`server`,`skill-digest`**，而 `server` 已隐含 `transport-async-rw`+`schemars`+`uuid`+`pastey`；`client` 只额外引入 `serde_path_to_error`+`tokio-stream`（实测节点差恰为 +2） | 直接 `rmcp = "3"` 会静默带入 chrono 等非必需件；阶段 3 的 server crate 应显式 `default-features = false` | 本 spike 保留 default（贴近默认用法）并把差异量化（70 → 53 节点）留作阶段 3 收口项 |
| 3 | **HTTP/TLS 重栈不来自 MCP SDK**：rmcp `server,client,macros` 的 normal 依赖图中 `reqwest/hyper/rustls/http/h2/url/idna` 计数实测为 **0**；poc05 里出现的 reqwest 0.13.5 / rustls / aws-lc 全部来自 **POC-02 的 `jsonschema` 默认 feature**（`resolve-http` + `resolve-file` + `tls-aws-lc-rs`），`cargo tree -i reqwest` 归因链为 `reqwest ← jsonschema 0.49.9 ← poc02 ← poc05` | 本地优先产品若不禁用该 feature，将为「离线校验」背上整套 HTTP+TLS（含 aws-lc-sys C 构建） | 量化后写入 §4.5；作为**回灌 POC-02/ADR-003 的实测证据**登记（`jsonschema` 应评估 `default-features = false`），不在阶段 0 擅自改动已结论 crate |

### 4.5 候选对比矩阵

探针方法同 POC-04（`poc/scripts/mcpbuild.sh`：`$TMPDIR` 内只含 `fn main(){}` 的探针 crate，`--offline`，edition 2021；数值含 cargo 固定开销，仅供候选间**相对**对比）。

| 维度 | 手写 JSON-RPC 基线 | rmcp（`default-features=false` + server + transport-async-rw） | rmcp + server | rmcp + server,client,macros（本组实跑） |
|---|---|---|---|---|
| 依赖内容 | serde_json + tokio(rt,macros,io-util) | 最小 server 面 | 含 default（chrono/base64/skill-digest） | 本 spike 组合 |
| normal 依赖节点 | **14** | 53 | 70 | 72 |
| 冷编译 / target 体积 | **6s / 62MiB** | 14s / 265MiB | 20s / 335MiB | 18s / 345MiB |
| 输入 Schema 自动派生 | ❌ 需自写 | ✅ | ✅ | ✅ |
| Tool 路由/参数解构宏 | ❌ 需自写 | ❌（`macros` 随 default 关闭，需手写 `ToolRouter` 注册） | ✅ | ✅ |
| 握手/生命周期/取消 | ❌ 全部自实现并跟随 MCP spec 演进 | ✅ | ✅ | ✅ |
| 进程内 transport | 自实现 | ✅ `transport-async-rw` | ✅ | ✅ |
| 客户端角色（供测试/编排） | ❌ | ❌ | ❌ | ✅ |
| HTTP/TLS 传递依赖 | 0 | 0 | 0 | 0（实测，见 §4.3-3） |
| 往返/列举延迟参考（release，进程内 duplex） | 未实现，无法测 | 未测 | 未测 | tools/call **49µs**（N=500）、tools/list 50µs（N=200）、本地 `exported_tools()` 投影 8µs |
| 版本成熟度 | — | 3.16.0（缓存另有 3.10.0，6 个月内多补丁迭代） | 同 | 同 |
| 维护方 | 自研 | 官方 modelcontextprotocol 组织 | 同 | 同 |

补充归因数据（同一探针方法）：`jsonschema 0.49` 默认 feature = **143 节点 / 38s / 701MiB**；`default-features = false` = **89 节点 / 16s / 401MiB**（-54 节点，HTTP/TLS 栈归零）。rmcp 组合相对手写基线的**独有节点为 58**（`comm -13` 去重实测，含 chrono/base64/digest 系），其中 **17 个来自 default features**（70 → 53 可由 `default-features = false` 回收）。poc05 在 workspace 内的 normal 节点合计 181（含经 poc02 传入的 jsonschema HTTP 栈）。

## 5. 选型结论 / 候选对比（状态：待验证）

- **可以给出的结论（机制层，非选型层）**：
  1. rmcp 3.16.0 在 `server+client+macros` 组合下可编译、可完成协议握手、可声明带 Schema 的最小 Tool 并成功往返（`tools/call` 返回值与直接领域调用逐字节相等）；
  2. 「领域类型 → JSON Schema → 线上」的单向映射在 SDK 下可自然表达，且反向不可表达 —— ARCH-015 §5.3 与 MLT-IMPL-07 §12 的边界约束在 Rust 类型层面**可落地、可自动化检查**；
  3. 领域错误分类可在不丢失追溯信息的前提下映射到 JSON-RPC 标准码（映射表唯一、11 类完备）。
- **不可以给出的结论**：是否采用 rmcp 作为阶段 3 的 MCP 接入实现、以及 MCP 契约的最终形态。缺证据的具体项：Resources/Prompts 暴露方式（§11.2-4/5）、身份与权限上下文如何进入 tool 调用（§11.2-7）、高风险审批如何在 Capability Executor 前置且不可被工具绕过（§11.2-8 / §11.3）、执行状态查询与调用审计记录（§11.2-9/§11.3）、stdio/Streamable-HTTP 传输与 Local/Remote 部署（§5.3）、协议版本兼容跟进成本。**故 `MLT-ADR-006` 保持 PROPOSED，`MLT-ADR-013` 保持 DEFERRED，严禁 ACCEPTED。**
- **倾向性参考（不作为决策）**：手写 JSON-RPC 基线虽把依赖压到 14 节点，但需自行承担 MCP 规范演进（握手、能力协商、取消、协议版本、SSE/Streamable-HTTP 帧）的全部跟进成本，且 §11.2 的 Resources/Prompts 要重做；rmcp 的净增量为 **58 个独有节点 / 冷编译 +12s**（其中 17 个节点可由 `default-features = false` 回收），且**不引入 HTTP/TLS**（除非显式开 transport feature），量级上远小于此前预估。真正值得阶段 3 优化的依赖包袱在 `jsonschema` 默认 feature（-54 节点可回收），不在 MCP SDK。
- **§11.4 核心问题（Agent 是否调用正式领域能力，而非把 MCP 当通用命令执行器/文件写入接口）**：本组给出**方向性正证据**——工具体内是真实领域服务调用（解析 + 规范化 + 内容哈希），且类型上拿不到存储/文件/进程能力；但「Agent 用它完成需求理解→建模→验证→生成协调」的完整链路未验证，须留阶段 3 与真实 Agent 运行时同测。

## 6. 已知限制（§14.1）

1. **仅进程内 `tokio::io::duplex` 往返**，未验证 stdio、Streamable-HTTP 两类真实传输，也未验证跨进程/跨机部署与断线重连、会话保持。
2. **无真实 Agent 客户端**：对端是同一 SDK 的 client 角色，测的是协议自洽而非模型/Agent 行为；不覆盖提示词效果、多轮协调、错误自愈。
3. **Capabilities 只做了 Tools 一类**：Resources（`list_resources`/`read_resource` 存在于 SDK trait，本组未实现未测）、Prompts（`#[prompt]` 系宏存在，本组未使用）零证据。
4. **身份与权限、高风险审批、执行记录/审计关联全部未建模**（§11.2-7/8/9/10 的后半）；`CapabilityPort::invoke` 当前不接收 `ExecutionContext`，与 MLT-IMPL-03 §8 的正式契约存在待补差距。
5. Capability Registry 是静态常量数组（`capabilities()` 返回 `&'static [&'static str]`），非 MLT-IMPL-07 的 Registry 实现；工具名与能力名 1:1 同名映射也是 spike 简化。
6. 依赖重量取自 edition 2021 探针 crate 的 `--offline` 冷编译，与 workspace 内实际构建存在固定开销差；节点数按 `-e normal` 去重统计，不含 dev/build 依赖（rmcp 的 dev 依赖差异未计）。
7. 延迟为单线程 `Instant` 粗测（非 criterion），未测并发调用、大参数、大返回值与内存峰值；49µs 只是进程内帧开销量级参考，**不构成 SLA**（绝对基线属 CONS-012）。
8. 版本未冻结（ARCH-000 §8）：清单写 `"3"`，实解析 3.16.0；rmcp 在 3.x 内迭代较快（缓存内即有 3.10.0→3.16.0），阶段 3 需重测 API 稳定性（本轮已遇到 `service::Running` → `RunningService<R, S>` 更名）。
9. 本组不产出任何可交付 MCP Server 件；`McpEdge` 是 spike 形状，不得被阶段 3 直接当作产品骨架继承。

## 7. 风险映射（对应 RISK-LEDGER 编号）

| 风险 | 本组证据 | 残留 |
|---|---|---|
| R-004 Agent 越过领域边界（台账落点 ADR-005，缓解 POC-01/05） | 用「边缘层唯一 SDK 引用点 + 单一能力入口 + 无存储句柄」把越界做成类型上不可表达，并以源码/清单断言锁死 —— 机制可落地的直接证据 | 权限上下文与审批未建模，越权路径只堵住了「存储/文件」这一侧；留阶段 3 |
| R-005 MCP 工具设计失控（工具数量膨胀，落点 ADR-006） | 工具名 == 能力名 1:1（`tool_name_for`）、能力清单为领域侧常量、`tools/list` 与领域投影逐项相等 → 「以业务能力组织 Tools」可被自动核对，且 SDK 无私自增补路径 | 工具数量上限/废弃/审批治理零证据；MLT-IMPL-07 正式 Registry 未接入 |
| R-002 Schema 语义表达不足（MCP `inputSchema` 一侧） | 领域参数类型可经 schemars 1.2.3 稳定派生 `type`/`required`/`properties` | 派生仅触及基本约束；`$defs`/`oneOf`/格式断言/Output Schema 在 SDK 下的保真度未测（与 POC-02 `SchemaValidator` 抽象同因） |
| R-009 技术抽象过早 | 用可替换 trait + 中立 `serde_json::Value` 承载 Schema，未把 SDK 结构写入领域模型 | `ToolSpec` 投影若最终只需单 SDK，可能是一层薄壳；阶段 3 决定是否降级为直接依赖 |
| R-010 Golden Project 只停留在文档 | 未触及（本组不产出可构建工程、不接真实 Agent） | 端到端仍悬空 |
| R-4 能力域口径多套并存（计划 §14） | 本组只证明「单一入口 trait」可表达，未定义正式 Capability 描述（版本/风险等级/幂等性） | `CapabilityPort` 与 MLT-IMPL-07 Registry/Executor、MLT-IMPL-03 §8 `ExecutionContext` 的对应关系**待裁决**，本组不择一 |
| 新增观察（建议登记为 R-10）MCP SDK 候选实际唯一 | 本地 registry / crates.io 镜像内无 `rust-sdk` 等第二候选，ARCH-015 与 IMPL-01/02/03/07 全文亦未点名候选 crate | 锁定面集中；缓解手段为边缘层隔离 + `ToolSpec` 中立投影，而非虚假的「多候选已对比」 |

## 8. ADR 更新说明

- `docs/adr/MLT-ADR-006-agent-mcp-access.md`：新建，状态 **PROPOSED**。记录候选真实数量为 1（+ 手写基线）、本组三条机制结论，并逐项列出留给阶段 3 的未验证据（Resources/Prompts/身份审批/执行记录/传输与部署）；明确禁止在阶段 3 证据齐备前推进 ACCEPTED。
- `docs/adr/MLT-ADR-013-rest-cli-mcp-contract.md`：新建，状态 **DEFERRED**。REST/CLI 侧阶段 0 无代码证据，仅登记错误码映射表可作为契约对齐的起点（`to_error_data` 唯一映射点）。
- `docs/adr/RISK-LEDGER.md`：R-004 / R-005 / R-002 / R-009 / R-4 行补 POC-05 证据；新增 **R-10（MCP SDK 候选实际唯一）** 登记项；`jsonschema` 默认 feature 携带 HTTP/TLS 作为新测事实回灌 R-002 / ADR-003 后续项。
- `docs/adr/index.md`、`poc/POC-RESULTS.md`、`poc/reports/README.md`：POC-05 行状态保持 **待验证**（对应 PROPOSED/DEFERRED），不置为已结论。

## 9. 下一阶段进入条件 / 后续验证计划（§14.1）

阶段 3 启动 POC-05 完整验证的前置条件：

1. POC-03 的 Repository / Execution Record / Evidence Registry 端口已定为正式实现（工具调用要产生可追踪执行记录，§11.3 第 7 条）；
2. MLT-IMPL-03 §8 的 `ExecutionContext` 与 MLT-IMPL-07 的 Capability Registry/Executor 契约确定（`invoke` 签名需带上下文与身份）；
3. MLT-ARCH-012 / ADR-011 的身份与权限口径给出（§11.2-7）；
4. 高风险操作清单与审批语义（ARCH-006/007）明确，才能测「审批不可绕过」（§11.3 第 5 条）。

后续验证计划（阶段 3）：stdio + Streamable-HTTP 双传输实跑与断线恢复；Resources / Prompts 暴露方式；同一 Capability 在 REST / CLI / MCP 三契约下的 Schema 与错误码一致性测试；身份上下文注入 + 审批拦截点不可绕过性的负面用例；工具调用的执行记录与审计写入（对接 POC-03 Outbox）；`default-features = false` 精确取用后的依赖/体积复测；rmcp 版本升级回归与替换成本评估（保留 `ToolSpec` 投影层为迁移面）。
