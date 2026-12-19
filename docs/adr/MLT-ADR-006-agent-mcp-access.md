# MLT-ADR-006：Agent 与 MCP 接入架构

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-006 |
| Title | Agent 与 MCP 接入架构 |
| Status | PROPOSED（预研 spike 仅覆盖 ARCH-015 §11.2 十项中的 4 项最小切片，**不得推进 ACCEPTED**） |
| 决策负责人 | —（未批准，留阶段 3） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §11/§5.3、MLT-ARCH-007、MLT-ARCH-006、MLT-IMPL-07 §12、MLT-IMPL-03 §8、MLT-IMPL-02 §12、MLT-IMPL-01 §10.2 |
| 关联 POC | POC-05（预研 spike，非出口必须项） |

## Context

ARCH-015 §11 要求验证「AI Agent 能否通过 MCP 调用正式领域能力，完成需求理解、建模、验证和工程生成协调」，§11.2 列出 Capability Registry、Capability Executor、MCP Tools、MCP Resources、MCP Prompts、Schema 映射、身份与权限上下文、高风险审批、执行状态查询、错误与审计关联共 10 项，§11.4 把核心问题定为：Agent 是否真正调用了 Modlattice 的正式领域能力，而不是仅把 MCP 当作通用命令执行器或文件写入接口。

§5.3 同时给出硬约束：**不得将某个 MCP SDK 的内部数据结构作为 Modlattice 的领域数据模型**。该约束在 MLT-IMPL-07 §12（禁止 Capability Domain Crate 引入 MCP SDK、HTTP Server SDK 或数据库驱动）、MLT-IMPL-03 §8（Domain Kernel 不直接依赖 Agent 或 MCP SDK）、MLT-IMPL-02 §12（capability 不依赖 MCP SDK）三处被独立重申，是本 ADR 的主轴。

阶段 0 按分级原则（IMPL-01 §10.2 / 计划 §C2）对 POC-05 只做**轻量 spike**：证明候选 SDK 可用、最小 Tool 与输入 Schema 可往返、边界约束可在类型层落地，**不建 MCP Server 产品件**（阶段 3 交付）。

## Decision Drivers

领域边界不可被协议层绕过（R-004）、工具面必须按业务能力组织而非按 SDK 能力罗列（R-005）、Schema 与错误码的追溯信息不得跨边界丢失、依赖与构建成本、MCP 规范演进跟进成本、不越权裁决阶段 3 事项、不引入未验证既成事实（ARCH-000 §7 约束 8）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| rmcp 3.16.0（features `server`,`client`,`macros`） | modelcontextprotocol 官方 Rust SDK，仓库名 `rust-sdk`、发布 crate 名 `rmcp` | 实测可编译可往返；`#[tool]`/`ToolRouter` 自动从领域参数类型派生 `inputSchema`；`server` 隐含 `transport-async-rw`+`schemars`，**不引入任何 HTTP/TLS**（实测 reqwest/hyper/rustls 计数为 0）；进程内 `duplex` 即可测试 | 3.x 迭代快（本轮即遇到 `service::Running` → `RunningService<R, S>` 更名）；`default` features 含 chrono/base64/skill-digest，静默带入约 17 个依赖节点；宏层带来一定黑盒性 |
| 手写 JSON-RPC 2.0 基线 | 仅 serde_json + tokio，自行实现 MCP 帧与握手 | 依赖最薄（探针 crate **14 节点 / 6s / 62MiB**）、无外部锁定 | 需自行承担 MCP 规范演进（能力协商、取消、协议版本、stdio/SSE/Streamable-HTTP 帧）与 Resources/Prompts 重做；无阶段 0 证据；净节省为 58 个节点的直接函数 |
| 其他第三方 MCP Rust 客户端/服务端 | — | — | ❌ **不存在可选第二候选**：本地 registry 仅有 `rmcp`/`rmcp-macros`，无 `rust-sdk` crate（该名是仓库名），亦无其它含 `mcp` 的替代件；ARCH-015 与 IMPL-01/02/03/07 全文亦未点名任何候选 crate |
| 阶段 0 即定 SDK | 直接 ACCEPTED | 表面减少后续工作 | ❌ §11.2 十项中 6 项零证据（Registry/Resources/Prompts/身份权限/高风险审批/执行状态），违反 §14.1 与 §4.2，本 ADR 拒绝 |

## Decision

**本 ADR 不做 SDK 选型决策**，阶段 0 只固定以下三条已具备 spike 证据的机制性结论：

1. **MCP 接入必须是薄投影层，SDK 类型不得进入领域模型**：领域侧只允许持有中立的能力描述（`name`/`description`/`input_schema: serde_json::Value`）与单一能力入口 trait；SDK 的 Tool/请求/服务对象只在边缘模块出现，且该模块是 crate 内唯一 SDK 依赖点。此约束须以**可自动执行的源码/清单断言**守护，而不只写在规范里。
2. **Schema 映射方向唯一**：领域参数类型 → JSON Schema → 线上协议。反向（把线上 JSON 结构直接当作领域模型）必须在设计上不可表达，否则 §11.4 的「MCP 沦为通用命令执行器」将成为默认路径。
3. **错误映射表必须唯一且保留领域追溯字段**：L1 错误分类（MLT-14-01 §9.3，11 类）到 JSON-RPC 标准码的映射集中于单一函数，服务端故障（Execution/Dependency/Internal）不得降级为参数错误，领域错误码/分类/定位路径必须随 `ErrorData.data` 返回，以便追溯链跨协议边界不中断（MLT-ARCH-014 §8.3）。

**DEFERRED / PROPOSED 未裁决子项（全部留阶段 3）**：MCP SDK 选型与版本冻结；Capability Registry 正式实现（spike 中为静态数组）；MCP Resources 与 Prompts 的暴露方式；身份与权限上下文如何进入 tool 调用；高风险审批拦截点及其不可绕过性证明；执行状态查询与调用级 Execution Record/审计关联；stdio 与 Streamable-HTTP 传输选型及 Local/Remote 部署形态；工具名与能力名的映射规则（是否允许重命名/聚合）。

## Rationale

POC-05 `poc/poc05-agent-mcp-spike` 12 项测试全绿（`bash poc/scripts/check.sh` 门禁通过）：`tools/list` 远端声明与领域投影逐项相等；`tools/call` 返回值与直接领域调用**逐字节相等**（内部真实走 POC-02 模型解析 + 规范化内容哈希，非 echo）；未注册模型在客户端表现为 `-32002` 且保留 `MODEL_NOT_REGISTERED`/`NOT_FOUND`；11 类 L1 分类映射完备且唯一；`lib.rs` 无 `rmcp` 引用、全 workspace 仅一个 crate 声明 rmcp、上游 poc01/02/03 清单协议无关。

机制结论成立但覆盖面仅为 §11.2 的 4/10 项，尤其「高风险操作不能通过工具调用绕过审批」「每次工具调用具有可追踪身份与执行记录」两条 §11.3 验收标准**无任何证据**，故状态只能停留在 PROPOSED。

## Consequences

- 阶段 1 不引入 MCP SDK 依赖；`poc/poc05-agent-mcp-spike` 作为可弃预研不晋升 `modlattice/`，`McpEdge` 不得被当作产品骨架继承。
- 「SDK 类型只在边缘模块出现」的边界纪律在阶段 1 起即以**架构依赖测试**形式纳入门禁（与 POC-01/POC-05 的源码+清单断言同法），而非留待人工评审。
- 阶段 3 启动时须先补做 §11.2 未验 6 项，再评估是否推进 ACCEPTED；同时按实测结论取舍 `default-features = false`（可回收约 17 个依赖节点）。
- 本 ADR 与 MLT-ADR-013（REST/CLI/MCP 契约）互为耦合：能力口径必须三契约一致，任何一方先行冻结都会造成契约漂移。
- **可逆性**：**可逆**。未冻结 SDK 与版本，PoC 代码物理隔离；SDK 类型被限制在单一边缘模块，替换成本局限在该模块与 transport 层，领域投影设计可留存。

## Risks

- **R-004**（Agent 越过领域边界）：越界的「存储/文件」一侧已被类型形状堵住，但权限上下文与审批未建模 → **部分缓解**，主体风险留阶段 3。
- **R-005**（MCP 工具设计失控 / 工具数量膨胀）：本组给出可核对约束——工具名与能力名 1:1、能力清单为领域侧常量、`tools/list` 与投影逐项相等 → 「以业务能力组织 Tools」不再是口头约定；但数量上限/废弃/审批治理零证据，**风险未缓解**。
- **R-002**（Schema 语义表达不足，`inputSchema` 一侧）：仅验证基本约束可稳定派生；`$defs`/`oneOf`/格式断言/Output Schema 保真度未测。
- **R-009**（技术抽象过早）：若阶段 3 确认只用单一 SDK，`ToolSpec` 投影层可能是一层薄壳，届时应删除。
- **R-10**（本次新增登记，MCP SDK 候选实际唯一）：`rust-sdk` 是仓库名而非 crate 名 → 锁定面比原计划预估更集中；缓解手段是边缘层隔离，而非虚假的「多候选已对比」。
- **R-4**（能力域口径多套并存）：`CapabilityPort` 与 MLT-IMPL-07 Registry/Executor、MLT-IMPL-03 §8 `ExecutionContext` 的对应关系**待裁决**，本 ADR 不择一。

## Validation Evidence

- 源代码：`poc/poc05-agent-mcp-spike/src/lib.rs`（`ToolSpec` + `CapabilityPort` + 内存桩能力）、`src/edge.rs`（唯一 SDK 引用点：`#[tool_router]`/`#[tool]`/`exported_tools`/`to_error_data`）。
- 自动化测试：`tests/roundtrip.rs`（4，进程内 tools/list、tools/call 与 Schema 方向）、`tests/boundary.rs`（4，SDK 依赖边界）、`tests/error_mapping.rs`（4，映射完备性与不降级）、`tests/perf_probe.rs`（2，`#[ignore]` 显式运行）。
- 复现命令：`bash poc/scripts/check.sh`、`cargo test -p poc05-agent-mcp-spike --release -- --ignored --nocapture`、`bash poc/scripts/mcpbuild.sh`、`cargo tree -p poc05-agent-mcp-spike -e normal -i reqwest`。
- 验证报告：`poc/reports/poc05-agent-mcp-spike.md`（含候选对比矩阵、依赖归因与三项实测非预期发现）。
- commit_id：d1d5825。
- 免验证理由：**不适用**（本 ADR 未 ACCEPTED，PROPOSED 本身即为「证据不足以裁决」的显式记录）。

## Related Documents

- 规范：MLT-ARCH-015 §11（PoC 目标/内容/验收/核心问题）与 §5.3（候选矩阵与 SDK 约束）、MLT-ARCH-007（Agent Runtime 与 MCP Gateway）、MLT-ARCH-006（Capability Registry）、MLT-IMPL-07 §12、MLT-IMPL-03 §8、MLT-IMPL-02 §12、MLT-IMPL-01 §10.2（阶段边界）。
- ADR：MLT-ADR-005（能力执行边界，本 ADR 的上游）、MLT-ADR-013（REST/CLI/MCP 契约，DEFERRED）、MLT-ADR-002（错误分类与身份）、MLT-ADR-010（追溯与 Evidence）。
- 风险：RISK-LEDGER R-004 / R-005 / R-002 / R-009 / R-10（本次新增）/ R-4（能力域口径）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 3 MCP Server 落地时，本记录须更新状态并补录证据，而非另造编号）
