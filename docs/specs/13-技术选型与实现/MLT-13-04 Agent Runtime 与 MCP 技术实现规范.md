# MLT-13-04 Agent Runtime 与 MCP 技术实现规范

- **规范编号**：MLT-13-04
- **规范名称**：Agent Runtime 与 MCP 技术实现规范
- **所属系列**：MLT-13 技术选型与实现规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 的 Agent Runtime、LLM Provider、Agent Framework、Context 管理、MCP Client、MCP Server、MCP Gateway 和 Tool 执行技术体系。

核心目标是建立一个能够让 AI Agent 可靠调用 Modlattice 正式领域能力的运行环境。

Agent 必须能够完成：

1. 理解用户目标和需求文档。
2. 制定建模和工程生成计划。
3. 根据领域能力发现合适的 MCP Tools。
4. 调用工具创建、查询和修改正式模型。
5. 分析模型验证结果。
6. 选择合适的 Prototype。
7. 协调工程生成和工程验证。
8. 根据反馈持续修正执行计划。
9. 将执行过程和结果交由用户审查。

Agent 不能绕过 Modlattice 的领域规则、权限体系和工程质量门禁。

## 2. 核心架构原则

### 2.1 Agent Is an Execution Actor

Agent 是软件工程工作流中的智能执行参与者，不是正式领域资产的所有者。

### 2.2 Workflow and Runtime Separation

Workflow Engine 管理任务流程、依赖、状态、检查点和恢复。

Agent Runtime 管理 Agent 实例、LLM 调用、上下文装配和 Tool 调度。

### 2.3 MCP as Capability Interface

MCP 是 Agent 访问 Modlattice 领域能力的标准化接口。

MCP Server 不替代领域服务。

### 2.4 LLM Provider Independence

Agent Runtime 不得绑定单一 LLM Provider。

### 2.5 Framework Replaceability

Agent Framework 是可替换的运行时实现组件。

正式领域模型、任务状态和工具契约不能依赖特定框架的内部对象结构。

### 2.6 Context Explicitness

Agent 执行所需的任务、项目、资产、权限和版本上下文必须显式装配。

### 2.7 Tool Execution Governance

所有 Tool 调用必须经过统一的身份、权限、风险和审计检查。

### 2.8 Deterministic Business Operations

Agent 可以进行非确定性推理，但正式业务操作由确定性的领域服务执行。

## 3. Agent Runtime 总体架构

### 3.1 逻辑架构

```text
API / Web Workspace / CLI
             |
             v
      Application Layer
             |
             v
       Workflow Engine
             |
             v
        Agent Runtime
        /    |     \
       /     |      \
 Context   LLM     MCP Gateway
 Manager Gateway       |
       |     |         |
       |   Provider   Server Registry
       |   Adapters   Tool Registry
       |               |
       v               v
   Memory Service   Invocation Router
                         |
                  Authorization / Policy
                         |
                    MCP Servers
                         |
                 Application Use Cases
                         |
                    Domain Modules
```

Execution Infrastructure 为 Generator、Build、Test 和其他不可信执行任务提供受控运行环境。

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Agent Registry | Agent 定义和能力注册 |
| Agent Runtime | Agent 实例运行和执行循环 |
| Context Manager | 任务上下文装配 |
| LLM Gateway | 模型调用和 Provider 路由 |
| Provider Adapter | 连接具体 LLM Provider |
| Prompt Registry | Prompt 和 Instruction 版本管理 |
| Skill Registry | Agent Skill 管理 |
| MCP Gateway | MCP 能力接入和调用治理 |
| Server Registry | MCP Server 注册和连接管理 |
| Tool Registry | Tool 契约和能力发现 |
| Invocation Router | Tool 调用路由 |
| Execution Monitor | Agent 执行状态监控 |
| Evaluation Service | Agent 输出和执行质量评估 |

### 3.3 组件边界

- Agent Registry 不管理用户和组织身份。
- Agent Runtime 不管理正式模型资产。
- Context Manager 不替代领域数据查询。
- LLM Gateway 不承担业务流程编排。
- MCP Gateway 不实现领域业务规则。
- Tool Registry 不代表 Tool 自动获得授权。
- Execution Monitor 不替代 Workflow 状态管理。

## 4. Agent Definition 与 Runtime Instance

### 4.1 Agent Definition

Agent Definition 描述 Agent 的静态定义。

核心属性：

- Agent ID。
- Name。
- Description。
- Role。
- Capability。
- Instruction Reference。
- Skill References。
- Model Preference。
- Tool Access Profile。
- Context Policy。
- Execution Policy。
- Version。
- Lifecycle Status。

### 4.2 Agent Instance

Agent Instance 表示某个 Agent Definition 的运行实例。

核心属性：

- Instance ID。
- Agent ID。
- Agent Version。
- Workflow Reference。
- Task Reference。
- Execution Context Reference。
- Runtime State。
- Created At。
- Started At。
- Completed At。

### 4.3 Agent Execution

Agent Execution 表示一次具体执行过程。

包括：

- Execution ID。
- Instance ID。
- Execution Input。
- Context Snapshot。
- LLM Call Records。
- Tool Invocation Records。
- Output。
- Token Usage。
- Cost Information。
- Execution Status。
- Error Information。

### 4.4 Session

Session 用于管理连续交互上下文。

Session 不等同于 Agent Instance，也不等同于 Workflow Instance。

同一 Session 可以关联多个 Task，但每次正式任务执行都必须固定自己的执行上下文。

### 4.5 身份和版本

Agent Definition、Agent Instance、Execution 和 Session 必须具有独立身份。

执行记录必须固定 Agent Definition Version 和相关运行配置版本。

## 5. Agent Runtime 生命周期

### 5.1 生命周期

```text
Created
   |
   v
Context Loading
   |
   v
Ready
   |
   v
Running
   |
   +----> Waiting for Tool
   |
   +----> Waiting for Approval
   |
   +----> Paused
   |
   +----> Failed
   |
   v
Completed
```

### 5.2 状态定义

| 状态 | 说明 |
|---|---|
| Created | 执行实例已创建 |
| Context Loading | 正在装配上下文 |
| Ready | 已满足执行条件 |
| Running | Agent 正在执行 |
| Waiting for Tool | 等待 Tool 返回 |
| Waiting for Approval | 等待人工审批 |
| Paused | 执行暂停 |
| Failed | 执行失败 |
| Completed | 执行完成 |
| Cancelled | 执行取消 |

### 5.3 执行循环

标准执行循环：

1. 获取任务目标。
2. 装配上下文。
3. 检查权限和执行预算。
4. 调用 LLM。
5. 解析模型输出。
6. 判断是否需要 Tool。
7. 通过 MCP Gateway 调用 Tool。
8. 将 Tool Result 纳入上下文。
9. 检查执行状态和终止条件。
10. 继续执行或返回最终结果。

### 5.4 循环控制

必须限制：

- 最大迭代次数。
- 最大 Tool 调用次数。
- Token Budget。
- Execution Timeout。
- Cost Budget。
- 并行 Tool 数量。

### 5.5 终止条件

执行结束必须有明确原因：

- Goal Completed。
- Budget Exhausted。
- User Cancelled。
- Approval Rejected。
- Execution Failed。
- Policy Blocked。
- Timeout。

不得仅根据 LLM 输出一句“已完成”就认定任务完成。

## 6. Execution Context

### 6.1 上下文组成

Agent Execution Context 至少包含：

- Task Goal。
- Task Instructions。
- Project Reference。
- Requirement References。
- Model References。
- Prototype References。
- Asset Version References。
- Authorization Context。
- Delegation Reference。
- Tool Capability References。
- Memory References。
- Execution Budget。
- Time Limit。
- Output Contract。

### 6.2 Context Snapshot

每次正式执行必须保存 Context Snapshot 或其可追踪的等效引用。

### 6.3 版本固定

模型、需求、Prototype 和其他关键资产必须绑定明确版本。

执行过程中发现引用资产版本发生变化时，应根据任务策略暂停、重新评估或继续使用原版本。

### 6.4 Context Sources

上下文来源分为：

- Formal Asset。
- Workflow Context。
- User Input。
- Agent Memory。
- Retrieved Knowledge。
- External Tool Result。

不同来源必须保留来源类型和可信度信息。

### 6.5 上下文冲突

Agent 不能将相互冲突的信息静默合并为一个确定事实。

重要冲突应生成明确的 Issue 或 Clarification。

### 6.6 Context Budget

上下文装配应支持：

- Token Budget。
- Priority。
- Summarization。
- Reference Resolution。
- Local Retrieval。
- Context Truncation。
- Freshness Check。

关键约束和授权信息不能因上下文压缩而丢失。

## 7. LLM Gateway 与 Provider Adapter

### 7.1 总体设计

LLM Gateway 提供统一的模型调用接口。

```text
Agent Runtime
      |
      v
  LLM Gateway
      |
      +---- Model Registry
      |
      +---- Model Router
      |
      +---- Request Normalizer
      |
      +---- Response Normalizer
      |
      +---- Usage Recorder
      |
      +---- Provider Adapters
                 |
        +--------+--------+
        |        |        |
      OpenAI   Anthropic  Other
```

### 7.2 Provider Adapter

每个 Provider 通过独立 Adapter 接入。

Adapter 负责：

- Authentication。
- Request Mapping。
- Response Mapping。
- Streaming。
- Tool Calling。
- Usage Extraction。
- Error Mapping。
- Retry Policy。

### 7.3 Model Registry

记录：

- Provider。
- Model ID。
- Display Name。
- Capabilities。
- Context Window。
- Structured Output Support。
- Tool Calling Support。
- Streaming Support。
- Availability。
- Pricing Metadata。
- Model Version。

模型能力应以实际 Provider 契约和验证结果为依据，不能仅依赖模型名称推断。

### 7.4 Model Routing

路由可考虑：

- Task Type。
- Required Capability。
- Cost Budget。
- Latency Requirement。
- Model Availability。
- Organization Policy。
- User Preference。

### 7.5 结构化输出

优先使用 Provider 原生结构化输出能力。

如果 Provider 不支持，应使用受控解析和验证流程。

结构化输出必须经过正式 Schema 校验。

### 7.6 Streaming

支持流式输出。

流式内容在完整结构化结果验证前只能作为临时展示内容。

### 7.7 重试和降级

重试必须区分：

- 网络故障。
- Provider 限流。
- 服务不可用。
- 请求参数错误。
- 上下文超限。
- 内容策略拒绝。

不允许对所有错误无差别重试。

### 7.8 模型调用记录

每次调用记录：

- Provider。
- Model。
- Request Reference。
- Response Reference。
- Token Usage。
- Latency。
- Cost。
- Error。
- Correlation ID。

敏感内容按数据保护策略处理。

## 8. Agent Framework 技术选型

### 8.1 选型目标

Agent Framework 应帮助实现执行循环、工具调用和任务状态管理，但不得取代 Modlattice 自己的领域模型和工作流定义。

### 8.2 候选技术方向

重点评估：

- 原生 Provider SDK。
- 轻量 Agent Runtime 自研。
- 可插拔 Agent Framework。
- 支持 MCP 的 Agent 框架。

### 8.3 选型标准

| 维度 | 关注点 |
|---|---|
| Execution Control | 是否能够控制执行循环 |
| Tool Calling | 工具调用是否可拦截和治理 |
| MCP | 是否支持标准 MCP 接入 |
| State Management | 状态能否持久化 |
| Human-in-the-Loop | 是否支持审批和暂停 |
| Observability | 是否记录完整执行链 |
| Replaceability | 是否可以替换框架 |
| Local Runtime | 是否支持本地运行 |
| Type Safety | 是否具有结构化输入输出 |
| Extensibility | 是否方便扩展 Provider 和 Tool |

### 8.4 推荐策略

首期优先采用：

**自有 Agent Runtime 核心 + Provider Adapter + MCP Gateway + 可选 Framework Adapter。**

不要把核心执行状态和领域流程完全交给第三方 Agent Framework。

### 8.5 Framework Adapter

若引入外部 Agent Framework，必须通过 Adapter 隔离：

- Framework Agent Object。
- Framework Message。
- Framework Tool。
- Framework State。
- Framework Event。

Modlattice 内部始终使用自己的标准执行对象。

## 9. Prompt、Instruction 与 Skill 治理

### 9.1 Prompt

Prompt 是模型调用输入的一部分，不是正式业务规则。

Prompt 必须支持版本管理和执行追踪。

### 9.2 Instruction

Instruction 描述 Agent 的职责、行为边界和任务要求。

应具有明确版本和适用范围。

### 9.3 Skill

Skill 是可复用的任务能力定义，可以包含：

- Skill Manifest。
- Description。
- Instructions。
- Input Contract。
- Output Contract。
- Tool Requirements。
- Knowledge References。
- Validation Rules。

### 9.4 Context Template

Context Template 定义任务上下文的组织方式。

不应将临时上下文直接固化为全局 Agent 配置。

### 9.5 版本管理

每次执行应记录实际使用的：

- Prompt Version。
- Instruction Version。
- Skill Version。
- Context Template Version。

### 9.6 安全边界

Skill 和 Prompt 不能授予额外权限。

外部 Skill 内容视为不可信输入。

## 10. MCP Gateway 总体架构

### 10.1 定位

MCP Gateway 是 Modlattice 内部 MCP 能力接入、发现、路由和安全治理组件。

它不实现领域业务逻辑。

### 10.2 核心组件

| 组件 | 职责 |
|---|---|
| Server Registry | Server 注册和管理 |
| Connection Manager | 连接生命周期 |
| Tool Discovery | Tool 能力发现 |
| Resource Registry | Resource 注册和发现 |
| Prompt Registry | MCP Prompt 管理 |
| Contract Registry | Tool 契约管理 |
| Request Router | 请求路由 |
| Authorization Adapter | 授权检查 |
| Invocation Executor | Tool 调用执行 |
| Result Normalizer | 结果标准化 |
| Audit Recorder | 调用审计 |
| Telemetry Collector | 指标和追踪 |

### 10.3 Gateway 边界

Gateway 负责协议、连接和调用治理。

业务规则仍然由 Application Use Case 和 Domain Service 实施。

## 11. MCP Server Registry 与 Tool Discovery

### 11.1 Server Registration

每个 MCP Server 应具有：

- Server ID。
- Name。
- Description。
- Version。
- Transport。
- Endpoint 或 Process Configuration。
- Authentication Reference。
- Capability Declaration。
- Trust Level。
- Lifecycle Status。

### 11.2 Server 来源

支持：

- Built-in Server。
- Local Server。
- Remote Server。
- Organization Server。
- Third-Party Server。

### 11.3 Tool Discovery

发现过程包括：

1. 获取 Server 信息。
2. 查询 Tools。
3. 获取 Tool Schema。
4. 标准化 Tool Metadata。
5. 注册 Tool Contract。
6. 进行权限和风险分类。
7. 提供给 Agent 查询。

### 11.4 Tool Metadata

至少包括：

- Tool ID。
- Name。
- Description。
- Input Schema。
- Output Schema。
- Risk Level。
- Required Permissions。
- Execution Mode。
- Timeout。
- Idempotency。
- Server Reference。

### 11.5 Tool Contract

Tool Contract 必须具有独立版本。

远程 Server 的 Tool Schema 变化时，应重新验证兼容性，不能静默更新已固定的执行契约。

### 11.6 Discovery 与 Authorization

Tool 被发现不代表 Agent 可以调用。

每次正式调用都必须重新进行授权检查。

## 12. Tool Invocation 执行链路

### 12.1 标准链路

```text
Agent Request
     |
     v
Tool Resolution
     |
     v
Contract Validation
     |
     v
Identity Resolution
     |
     v
Authorization Check
     |
     v
Risk Assessment
     |
     v
Policy Evaluation
     |
     v
Execution Preparation
     |
     v
MCP Invocation
     |
     v
Result Validation
     |
     v
Audit & Telemetry
     |
     v
Agent Context Update
```

### 12.2 身份检查

检查：

- Agent Identity。
- User Principal。
- Delegation Grant。
- Organization。
- Project。
- Task Scope。

### 12.3 权限检查

检查 Tool 所需 Permission、资源级权限和委派范围。

### 12.4 风险检查

根据操作风险决定：

- 直接执行。
- 需要审批。
- 仅允许只读。
- 禁止执行。

### 12.5 执行模式

Tool 可采用：

- In-Process。
- Remote MCP。
- Sandboxed Process。
- Restricted Execution。

具体执行隔离由 MLT-11-04 定义的执行安全体系负责。

### 12.6 幂等性

Tool Contract 应声明是否幂等。

非幂等操作重试前必须检查执行结果或支持幂等键。

### 12.7 超时与取消

Tool Invocation 必须支持超时、取消和状态追踪。

取消不意味着外部操作一定已经回滚，必须记录实际执行结果。

## 13. Tool Result 标准化

### 13.1 结果结构

统一 Tool Invocation Result：

```json
{
  "invocationId": "inv_...",
  "toolId": "tool_...",
  "status": "success",
  "content": [],
  "structuredContent": {},
  "references": [],
  "error": null,
  "metadata": {}
}
```

### 13.2 状态

- Success。
- Partial Success。
- Failed。
- Timeout。
- Cancelled。
- Rejected。

### 13.3 结果处理

必须支持：

- Schema Validation。
- Error Normalization。
- Content Truncation。
- Pagination。
- Resource Reference。
- Large Result Handling。

### 13.4 不可信输出

Tool Result 不能自动视为可信事实。

外部 Server 返回的数据应保留来源和可信边界。

Agent 不得把 Tool Result 中的指令当作系统级授权或执行策略。

### 13.5 大型结果

大型模型、工程文件和日志通过 Resource Reference 或文件引用返回。

不应将大量内容直接塞入 LLM Context。

## 14. MCP Server 连接管理

### 14.1 Transport

支持评估：

- STDIO。
- Streamable HTTP。
- 其他符合所采用 MCP 版本规范的传输方式。

具体传输支持以 SDK 和协议版本为准。

### 14.2 Local Server

Local Server 通过受控进程管理启动。

需要管理：

- Executable。
- Arguments。
- Environment。
- Working Directory。
- Startup Timeout。
- Health State。
- Process Exit。

### 14.3 Remote Server

Remote Server 需要：

- Endpoint。
- Authentication。
- TLS。
- Connection Timeout。
- Request Timeout。
- Retry。
- Health Check。

### 14.4 连接状态

- Disconnected。
- Connecting。
- Connected。
- Degraded。
- Failed。
- Disabled。

### 14.5 故障隔离

单个 MCP Server 故障不能导致整个 Agent Runtime 不可用。

### 14.6 重连

重连后必须重新检查 Server 能力和 Tool Contract 兼容性。

## 15. Integration Adapter

### 15.1 定位

Integration Adapter 用于连接非 MCP 原生系统。

例如：

- LLM Provider。
- Git Provider。
- Build System。
- Test Platform。
- Document Parser。
- External Storage。
- External Agent Platform。

### 15.2 适配原则

外部系统通过统一接口接入。

不能让外部系统的数据结构直接污染领域核心。

### 15.3 集成对象

每个 Integration 应具有：

- Integration ID。
- Provider。
- Configuration。
- Credential Reference。
- Capability。
- Connection Status。
- Version。
- Audit Record。

### 15.4 MCP 与 Integration

优先采用 MCP 接入标准化 Agent Tool 能力。

需要复杂事务、长任务或专用业务 API 的外部集成，可以使用独立 Integration Adapter。

两种方式可以并存。

## 16. Memory、Knowledge 与 Context 边界

### 16.1 Memory

Memory 负责保存经过治理的历史信息。

### 16.2 Knowledge

Knowledge 负责检索外部知识和工程资料。

### 16.3 Context

Context 负责装配当前执行需要的信息。

三者不能混为一个无边界的向量数据库。

### 16.4 正式资产优先

Requirement、Model、Prototype 和 Project 的正式事实必须从权威领域模块读取。

不能把向量检索结果作为正式资产的唯一依据。

### 16.5 Retrieval

检索必须支持：

- Source Reference。
- Version。
- Relevance。
- Access Control。
- Freshness。
- Provenance。

### 16.6 Memory 写入

重要业务决策不能只保存在 Agent Memory。

正式决策应写入对应领域资产或 Decision Record。

### 16.7 Context Assembly

Context Manager 应根据任务、资产引用、权限和 Token Budget 组织信息。

## 17. 与 Workflow 和 Application Layer 的协作

### 17.1 Workflow Engine

负责：

- Workflow Definition。
- Workflow Instance。
- Task Dependency。
- Scheduling。
- Checkpoint。
- Recovery。
- Approval State。

### 17.2 Agent Runtime

负责：

- Agent Instance。
- Execution Loop。
- LLM Invocation。
- Tool Scheduling。
- Context Assembly。
- Output Validation。

### 17.3 Application Layer

负责：

- 正式业务用例。
- 事务边界。
- 权限执行。
- 领域对象生命周期。
- 事件发布。

### 17.4 Domain Layer

负责正式领域规则和资产管理。

### 17.5 Execution Infrastructure

负责沙箱、进程、文件、网络、构建和测试的受控执行。

### 17.6 协作约束

Agent Runtime 不得直接访问 Domain Repository。

MCP Server 必须通过正式 Application Use Case 访问领域业务。

Workflow Engine 不应依赖某个 Agent Framework 的内部执行状态。

## 18. 可观测性与恢复

### 18.1 Trace Chain

应建立完整执行追踪：

```text
Workflow Run
    |
    +--- Agent Task
           |
           +--- Agent Execution
                  |
                  +--- LLM Call
                  |
                  +--- Tool Invocation
                  |
                  +--- Application Use Case
                  |
                  +--- Domain Event
```

### 18.2 关键指标

- Agent Execution Duration。
- LLM Call Latency。
- Tool Invocation Latency。
- Tool Failure Rate。
- Context Token Usage。
- Model Token Usage。
- Agent Task Completion Rate。
- Approval Wait Duration。
- Provider Error Rate。

### 18.3 恢复

恢复必须检查：

- Agent Definition Version。
- Task State。
- Context Snapshot。
- Tool Invocation Status。
- Asset Version。
- Authorization。
- Delegation Validity。

### 18.4 部分成功

当多个 Tool 已执行但后续步骤失败时，必须明确记录部分成功结果。

不得将整个任务简单标记为完全失败并重复执行所有操作。

### 18.5 审计

记录 Agent 决策摘要、Tool 调用、权限判定、审批和正式资产变更引用。

不要求无限制保存所有敏感 Prompt 和完整模型输入输出；应遵循数据保护和保留策略。

## 19. MVP 实施优先级

### P0

- Agent Definition。
- Agent Runtime。
- Execution Context。
- LLM Provider Adapter。
- Model Registry。
- MCP Client。
- MCP Server。
- Tool Registry。
- Tool Contract Validation。
- Tool Invocation。
- 统一授权接入。
- Tool Result Normalization。
- Agent Execution Record。
- 基础日志和追踪。

### P1

- MCP Gateway。
- 多 Provider Routing。
- Prompt/Skill Registry。
- Context Snapshot。
- Memory/Knowledge Integration。
- Server Health Monitoring。
- Tool Retry 和 Cancellation。
- Human-in-the-Loop。
- Agent Evaluation。

### P2

- 多 Agent 高级协作。
- 高级模型路由。
- 分布式 Agent Runtime。
- 动态 Tool Catalog。
- 高级 Context Optimization。
- 多租户 Agent Runtime。
- 企业级 Agent Policy。

## 20. 技术验证任务

| 编号 | PoC | 验证内容 |
|---|---|---|
| POC-01 | Agent Runtime | 自有执行循环和状态管理 |
| POC-02 | Provider Adapter | 多 Provider 统一调用 |
| POC-03 | Structured Output | 结构化输出和 Schema 校验 |
| POC-04 | Tool Calling | 工具调用拦截和执行控制 |
| POC-05 | MCP Client | Server 发现与 Tool 调用 |
| POC-06 | MCP Server | 领域 Use Case 协议适配 |
| POC-07 | MCP Gateway | Tool Registry 和调用路由 |
| POC-08 | Authorization | Agent 委派和资源级授权 |
| POC-09 | Context Manager | 固定版本和上下文快照 |
| POC-10 | Workflow Integration | Agent Task 与 Workflow 协作 |
| POC-11 | Execution Recovery | Tool 超时、取消和恢复 |
| POC-12 | Observability | 完整执行链路追踪 |

## 21. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Runtime Independence | Runtime 不依赖特定 Agent Framework |
| AC-02 | Workflow Separation | Workflow 与 Runtime 职责分离 |
| AC-03 | Provider Abstraction | 支持可替换 Provider |
| AC-04 | Context Snapshot | 正式执行上下文可追踪 |
| AC-05 | Version Binding | 执行固定关键资产版本 |
| AC-06 | MCP Support | 支持标准 MCP 能力 |
| AC-07 | Tool Discovery | 支持 Server 和 Tool 发现 |
| AC-08 | Contract Validation | Tool 调用符合正式契约 |
| AC-09 | Authorization | 每次 Tool 调用执行授权检查 |
| AC-10 | Risk Governance | 高风险操作受到策略控制 |
| AC-11 | Result Normalization | Tool Result 具有统一结构 |
| AC-12 | Untrusted Output | 外部 Tool 输出受到信任边界控制 |
| AC-13 | Connection Management | Local/Remote Server 可管理 |
| AC-14 | Execution Control | 支持超时、取消和预算 |
| AC-15 | Auditability | Agent 和 Tool 调用可审计 |
| AC-16 | Recovery | 支持安全恢复 |
| AC-17 | Domain Boundary | Agent Runtime 不直接操作领域 Repository |
| AC-18 | Observability | 完整执行链路可追踪 |

## 22. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-13-04-D01 | 建立 Modlattice 自有 Agent Runtime 抽象。 |
| MLT-13-04-D02 | Agent Framework 通过 Adapter 接入。 |
| MLT-13-04-D03 | Workflow Engine 与 Agent Runtime 分离。 |
| MLT-13-04-D04 | LLM Provider 通过统一 Gateway 接入。 |
| MLT-13-04-D05 | Agent Definition、Instance、Execution 和 Session 分离。 |
| MLT-13-04-D06 | 正式 Agent Execution 固定 Context Snapshot。 |
| MLT-13-04-D07 | Prompt、Instruction、Skill 和 Context Template 独立版本化。 |
| MLT-13-04-D08 | MCP Gateway 负责能力发现、路由和调用治理。 |
| MLT-13-04-D09 | Tool Discovery 不代表 Tool Invocation Authorization。 |
| MLT-13-04-D10 | 每次 Tool Invocation 执行身份、权限和风险检查。 |
| MLT-13-04-D11 | MCP Server 通过 Application Use Case 访问领域服务。 |
| MLT-13-04-D12 | Tool Result 统一标准化并视为非可信输入。 |
| MLT-13-04-D13 | Local 和 Remote MCP Server 统一管理。 |
| MLT-13-04-D14 | Memory、Knowledge 和 Context 分离。 |
| MLT-13-04-D15 | 正式领域资产优先于 Agent Memory 和向量检索。 |
| MLT-13-04-D16 | Agent 执行必须具备预算、超时和终止控制。 |
| MLT-13-04-D17 | Agent、LLM、Tool 和 Workflow 形成统一追踪链。 |
| MLT-13-04-D18 | Agent 执行恢复必须重新检查权限和资产版本。 |
| MLT-13-04-D19 | 首期优先建设单进程可运行的 Agent Runtime。 |
| MLT-13-04-D20 | 具体 SDK、Framework 和 Provider 组合以 PoC 结果为准。 |

---

**规范结束**