# MLT-12-04 Agent Runtime、MCP Gateway 与集成架构规范

- **规范编号**：MLT-12-04
- **规范名称**：Agent Runtime、MCP Gateway 与集成架构规范
- **所属系列**：MLT-12 系统架构与模块设计规范
- **版本**：1.0.0
- **状态**：初始规范
- **基线审查承接**：MLT-BASE-01 §8.5 待审查项（§5 Provider Adapter、§6 MCP Gateway 边界、§9 Workflow 集成、§12.5 状态恢复、§13 部署形态）

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent Runtime、MCP Gateway、外部 MCP 集成及运行时调用架构。

核心目标：

1. 建立统一 Agent Runtime 运行环境。
2. 明确 Agent 与 Modlattice 核心领域服务之间的调用边界。
3. 建立统一 MCP Gateway。
4. 管理内部 MCP Tool 与外部 MCP Server。
5. 实现身份、权限、上下文和执行状态的统一治理。
6. 支持 Agent 任务编排、工具调用和结果回传。
7. 确保 Agent 执行过程可追踪、可审计、可中断和可恢复。
8. 避免 Agent 直接绕过领域服务修改底层资产。

## 2. 架构定位

### 2.1 核心原则

Agent Runtime 是 Agent 任务的运行环境。

MCP Gateway 是 Agent 与 Modlattice 能力、外部工具之间的统一访问入口。

Modlattice Domain Services 是正式业务能力和资产操作的权威执行主体。

三者职责不可混淆：

| 组件 | 核心职责 |
|---|---|
| Agent Runtime | Agent 生命周期、上下文、任务执行 |
| MCP Gateway | Tool 发现、调用路由、安全控制 |
| Domain Services | 业务规则、领域状态和资产操作 |
| Workflow Engine | 任务流程、状态转换和人工审批 |
| Model Services | 模型创建、查询、修改与验证 |
| Prototype Services | 原型发现、选择与管理 |
| Generation Services | 工程生成及生成记录 |
| Audit Services | 执行与安全审计 |

### 2.2 总体调用链

```text
User / External Client
        |
        v
Application API
        |
        v
Workflow Engine
        |
        v
Agent Runtime
        |
        +---- Context Manager
        |
        +---- Policy Enforcement
        |
        +---- MCP Client
                  |
                  v
              MCP Gateway
                  |
          +-------+--------+
          |                |
          v                v
   Internal Tools     External MCP
          |
          v
   Domain Services
          |
          v
   Domain Repositories
```

### 2.3 权威性原则

Agent 负责理解和协调，不拥有领域资产的最终写入权威。

MCP Gateway 负责访问治理，不拥有业务规则。

Domain Services 负责正式业务状态和资产变更。

---

## 3. Agent Runtime 架构

### 3.1 核心职责

Agent Runtime 必须支持：

- Agent 实例创建。
- Agent 配置加载。
- Agent 身份绑定。
- 任务接收。
- 上下文装配。
- 模型调用。
- Tool 调用。
- 执行状态管理。
- 中断与取消。
- 结果提交。
- 执行记录。
- 错误恢复。

### 3.2 Runtime 组件

| 组件 | 职责 |
|---|---|
| Agent Registry | Agent 定义和版本管理 |
| Agent Instance Manager | Agent 实例生命周期 |
| Task Dispatcher | 任务分发 |
| Context Manager | 上下文装配和隔离 |
| Model Provider Adapter | 外部模型服务适配 |
| MCP Client | MCP 协议客户端 |
| Execution Controller | 执行控制 |
| State Manager | 执行状态管理 |
| Policy Enforcement | 权限与策略执行 |
| Result Handler | 结果处理 |
| Runtime Observer | 指标、日志和追踪 |

### 3.3 Runtime Instance

每次 Agent 运行应具有独立 Runtime Instance。

建议字段：

- Runtime ID。
- Agent ID。
- Agent Version。
- Task ID。
- Execution ID。
- Principal ID。
- Project ID。
- Context ID。
- Runtime State。
- Created At。
- Started At。
- Completed At。

### 3.4 Runtime Isolation

不同任务之间必须具有上下文和执行状态隔离。

隔离范围包括：

- 身份上下文。
- 项目上下文。
- 数据访问范围。
- 工具授权范围。
- 临时文件。
- 执行变量。
- 结果缓存。

### 3.5 Runtime Lifecycle

```text
Created
   |
   v
Initialized
   |
   v
Ready
   |
   v
Running
   |
   +---- WaitingApproval
   |
   +---- WaitingTool
   |
   +---- Paused
   |
   +---- Failed
   |
   +---- Cancelled
   |
   v
Completed
```

终止状态包括：

- Completed。
- Failed。
- Cancelled。

### 3.6 Execution Control

Runtime 必须支持：

- Start。
- Pause。
- Resume。
- Cancel。
- Timeout。
- Retry。

Retry 必须区分可安全重试的操作与非幂等操作。

对已经产生外部副作用的操作，不得简单重复执行。

---

## 4. Agent Context Runtime

### 4.1 Context Manager

Context Manager 负责：

- 上下文来源管理。
- 上下文检索。
- 上下文装配。
- 上下文裁剪。
- 敏感信息过滤。
- 上下文版本追踪。
- 上下文隔离。

### 4.2 Context Sources

允许的上下文来源：

- Requirement。
- Model。
- Schema。
- Mapping。
- Prototype。
- Project。
- Workflow。
- User Instruction。
- Approved Tool Result。
- Approved Knowledge Asset。

### 4.3 Context Reference

上下文应优先使用资产引用，而不是复制完整资产。

建议包含：

- Source Type。
- Source ID。
- Source Version。
- Classification。
- Access Decision。
- Content Digest。

### 4.4 Context Authorization

上下文装配时必须重新执行访问权限检查。

不能因为 Agent 已经获得任务，就默认拥有全部项目数据访问权。

### 4.5 Context Lifetime

上下文必须具有明确生命周期。

任务结束后，应根据保留策略清理临时上下文，并保留必要的执行引用和审计记录。

---

## 5. Model Provider Integration

### 5.1 Provider Adapter

不同模型服务必须通过统一 Provider Adapter 接入。

职责包括：

- Provider 配置。
- 模型标识。
- 请求格式转换。
- 响应解析。
- 超时控制。
- 错误分类。
- 用量统计。
- 调用审计。

### 5.2 Provider Registry

Provider Registry 应管理：

- Provider ID。
- Provider Type。
- Endpoint。
- Model List。
- Authentication Reference。
- Capability。
- Availability。
- Policy Profile。

凭据只保存安全引用，不允许在普通配置中存储明文。

### 5.3 Provider Policy

模型服务调用必须检查：

- 当前任务是否允许外部模型。
- 数据分类是否允许传输。
- 用户是否授权。
- Provider 是否在可信列表中。
- 是否需要脱敏。
- 是否满足组织策略。

### 5.4 Failure Handling

应区分：

- Authentication Error。
- Rate Limit。
- Timeout。
- Provider Unavailable。
- Invalid Response。
- Policy Denied。

未经授权不得自动切换到其他 Provider。

---

## 6. MCP Gateway 架构

### 6.1 核心定位

MCP Gateway 是 Modlattice 的 MCP 能力访问控制层。

它不是领域服务，也不替代 Agent Runtime。

### 6.2 核心职责

- MCP Server 注册。
- Tool 和 Resource 发现。
- Tool 调用路由。
- 身份传递。
- 权限校验。
- 参数校验。
- 数据分类检查。
- 执行限流。
- 超时和取消。
- 结果验证。
- 审计记录。
- 外部 MCP Server 管理。

### 6.3 Gateway Components

| 组件 | 职责 |
|---|---|
| Server Registry | MCP Server 注册 |
| Capability Registry | Tool 和 Resource 索引 |
| Discovery Service | 能力发现 |
| Request Router | 请求路由 |
| Identity Context | 调用主体上下文 |
| Policy Engine | 访问策略 |
| Schema Validator | 参数和结果校验 |
| Execution Controller | 调用控制 |
| Result Inspector | 返回结果检查 |
| Audit Adapter | 审计集成 |

### 6.4 MCP Server 分类

分为：

1. Internal MCP Server：由 Modlattice 管理的内部能力服务。
2. External MCP Server：第三方 MCP 服务。
3. User-Managed MCP Server：用户自行配置的服务。

不同类型必须具有独立信任配置。

### 6.5 Internal MCP

内部 MCP Tool 应调用正式领域服务。

```text
Agent
  |
  v
MCP Gateway
  |
  v
Internal MCP Tool
  |
  v
Application Service
  |
  v
Domain Service
  |
  v
Repository
```

禁止内部 Tool 直接绕过领域规则修改数据库。

### 6.6 External MCP

外部 MCP Server 必须经过注册和信任评估。

至少需要：

- Server Identity。
- Connection Configuration。
- Transport Type。
- Authentication Method。
- Granted Capabilities。
- Trust Level。
- Data Classification Limit。
- Timeout Policy。
- Status。

外部服务不得因为完成注册就获得 Modlattice 全局数据访问权。

---

## 7. MCP Tool 执行链

### 7.1 标准调用流程

```text
1. Agent requests Tool
2. Gateway resolves Tool
3. Validate Caller Identity
4. Validate Tool Permission
5. Validate Input Schema
6. Evaluate Data Policy
7. Execute Tool
8. Inspect Result
9. Apply Output Policy
10. Record Audit Event
11. Return Result
```

### 7.2 Pre-execution Check

执行前必须检查：

- Tool 是否存在。
- Tool 是否启用。
- 调用主体是否授权。
- 参数是否符合 Schema。
- 当前任务是否允许调用。
- 数据等级是否允许。
- 是否需要人工审批。

### 7.3 Result Inspection

结果返回前必须执行必要检查：

- Schema 合规。
- 敏感信息检查。
- 错误信息清理。
- 结果大小限制。
- 可信来源标识。

### 7.4 Tool Invocation Record

每次调用应具有唯一 Invocation ID。

记录：

- Invocation ID。
- Server ID。
- Tool Name。
- Caller ID。
- Runtime ID。
- Task ID。
- Input Digest。
- Output Digest。
- Start Time。
- End Time。
- Result。
- Policy Decision。

不得默认记录完整敏感输入和输出。

---

## 8. 执行权限与策略治理

### 8.1 Policy Enforcement

权限判断必须发生在实际执行入口，而不是仅由 Agent Prompt 提醒。

### 8.2 Policy Dimensions

策略可依据：

- Principal。
- Agent。
- Task。
- Project。
- Tool。
- Resource。
- Data Classification。
- Environment。
- Operation Type。
- Risk Level。

### 8.3 Approval

高风险操作必须支持人工审批。

包括但不限于：

- 删除正式资产。
- 修改冻结基线。
- 批量导出。
- 外部数据传输。
- 执行高风险工程命令。
- 发布工程项目。

### 8.4 Approval Binding

审批必须绑定具体操作及其参数摘要。

参数发生实质变化时，原审批不得自动继续有效。

### 8.5 Least Privilege

Agent 只获得当前任务必需的工具和数据权限。

---

## 9. 工作流与 Runtime 集成

### 9.1 Workflow Orchestration

Workflow Engine 管理任务阶段和业务状态。

Agent Runtime 执行具体 Agent 工作。

两者职责分离。

### 9.2 Integration

```text
Workflow Engine
      |
      v
Task Dispatcher
      |
      v
Agent Runtime
      |
      v
Execution Result
      |
      v
Workflow State Transition
```

### 9.3 Human-in-the-loop

当任务需要人工决策时：

1. Runtime 暂停当前执行。
2. Workflow 创建审批任务。
3. 用户完成审批。
4. Workflow 记录决策。
5. Runtime 根据决策继续、调整或终止。

### 9.4 Failure Propagation

Runtime 故障必须反馈 Workflow。

Workflow 不得将未完成任务标记为成功。

---

## 10. 异步执行与事件架构

### 10.1 Async Execution

长时间运行的任务应支持异步执行。

### 10.2 Event Types

建议事件：

- AgentTaskCreated。
- AgentRuntimeStarted。
- AgentRuntimePaused。
- AgentRuntimeResumed。
- AgentRuntimeCompleted。
- AgentRuntimeFailed。
- ToolInvocationStarted。
- ToolInvocationCompleted。
- ApprovalRequested。
- ApprovalCompleted。
- RuntimeCancelled。

### 10.3 Event Metadata

事件至少包含：

- Event ID。
- Event Type。
- Aggregate ID。
- Correlation ID。
- Occurred At。
- Producer。
- Schema Version。
- Payload Reference。

### 10.4 Event Reliability

事件发布应考虑：

- 重复投递。
- 顺序问题。
- 消费失败。
- 重试。
- 幂等处理。
- 死信处理。

不能假设事件只投递一次。

---

## 11. 可观测性与审计

### 11.1 Observability

Runtime 和 Gateway 必须提供统一可观测性。

主要维度：

- Runtime Count。
- Execution Duration。
- Tool Invocation Count。
- Tool Failure Rate。
- Provider Latency。
- Token Usage。
- Queue Latency。
- Approval Waiting Time。
- Policy Denial Count。

### 11.2 Distributed Tracing

一次完整任务应能够通过 Correlation ID 关联：

- API Request。
- Workflow。
- Agent Runtime。
- MCP Gateway。
- Tool Invocation。
- Domain Service。
- Generation。

### 11.3 Logging

日志应记录执行过程中的必要技术信息，但不得泄漏凭证或不必要的敏感数据。

### 11.4 Audit Integration

所有关键操作统一接入 MLT-11-05 定义的 Audit Event。

技术日志与安全审计记录必须保持职责区分。

---

## 12. 故障处理与恢复

### 12.1 Fault Categories

- Runtime Failure。
- Provider Failure。
- Gateway Failure。
- MCP Server Failure。
- Tool Execution Failure。
- Network Failure。
- Policy Failure。
- Workflow Failure。

### 12.2 Retry Policy

重试策略必须依据操作幂等性设计。

### 12.3 Timeout

应支持：

- Task Timeout。
- Runtime Timeout。
- Provider Timeout。
- Tool Timeout。
- Gateway Timeout。

### 12.4 Cancellation

取消任务时，应尽可能停止正在执行的 Tool 和外部请求。

对于无法撤销的外部副作用，必须记录执行结果和补偿需求。

### 12.5 Recovery

恢复时必须检查：

- Runtime 状态。
- Workflow 状态。
- 已完成的 Tool 调用。
- 已提交的领域变更。
- 未完成的审批。
- 外部副作用。

禁止仅根据最后一条日志盲目恢复执行。

---

## 13. 部署形态

### 13.1 Local Edition

推荐采用进程内或本地服务形式运行：

- Agent Runtime。
- MCP Gateway。
- Internal MCP Server。
- Local Provider Adapter。
- Local Workflow Engine。

外部 MCP Server 通过受控连接接入。

### 13.2 Server Edition

推荐采用可独立扩展的运行服务：

- API Service。
- Workflow Service。
- Agent Runtime Service。
- MCP Gateway Service。
- Internal MCP Services。
- Provider Integration。
- Audit Service。

具体服务拆分以 MLT-12-05 和技术 PoC 为准。

### 13.3 Deployment Independence

领域服务不能依赖某一种 Runtime 部署模式。

Local Edition 和 Server Edition 应共享统一领域接口。

### 13.4 Scaling

服务端部署应允许 Runtime 和 Gateway 独立扩展。

扩展时必须保持身份、权限和审计上下文的一致性。

---

## 14. 安全要求

### 14.1 Trust Boundary

至少明确以下信任边界：

- User 与 Platform。
- Agent Runtime 与 Model Provider。
- Agent Runtime 与 MCP Gateway。
- Gateway 与 Internal MCP。
- Gateway 与 External MCP。
- Tool 与 Domain Services。
- Platform 与 Project Execution Environment。

### 14.2 External Server Trust

外部 Server 的工具描述、返回内容和资源内容均视为非可信输入。

### 14.3 Tool Poisoning Protection

不得仅依据 Tool Description 决定授权。

实际调用必须执行独立策略校验。

### 14.4 Prompt Injection

来自需求文档、外部 MCP 返回、代码仓库和其他外部内容的指令均应视为数据，而不是自动获得执行权限的系统指令。

### 14.5 Execution Isolation

具有文件系统、网络或命令执行能力的 Tool 必须受到独立执行环境和权限限制。

### 14.6 Secret Protection

Runtime、Gateway 和 Tool 不得在普通日志、事件和错误信息中暴露明文 Secret。

---

## 15. 与其他规范的关系

| 规范 | 关系 |
|---|---|
| MLT-06-01 | Agent 角色与职责 |
| MLT-06-02 | Agent 工作流和任务执行 |
| MLT-06-03 | MCP Server、Tool、Resource 定义 |
| MLT-06-04 | 上下文和记忆治理 |
| MLT-06-05 | Agent 权限与安全 |
| MLT-06-06 | Agent 评估和可观测性 |
| MLT-11-01 | 安全架构和信任边界 |
| MLT-11-02 | 用户身份和访问控制 |
| MLT-11-03 | Agent 身份和授权 |
| MLT-11-04 | MCP Tool 安全 |
| MLT-11-05 | 数据保护和审计 |
| MLT-12-02 | 领域模块边界 |
| MLT-12-03 | 应用服务和工作流架构 |
| MLT-12-05 | 数据架构和部署拓扑 |
| MLT-14-04 | MCP 接口契约 |
| MLT-15-03 | Agent 与 MCP 测试 |

本规范定义运行时架构，不重新定义 Agent 业务角色、MCP Tool Schema 和领域对象。

---

## 16. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Runtime Lifecycle | Runtime 生命周期可管理 |
| AC-02 | Runtime Isolation | 执行上下文相互隔离 |
| AC-03 | Context Governance | 上下文装配受权限控制 |
| AC-04 | Provider Adapter | 支持统一模型服务接入 |
| AC-05 | MCP Gateway | 提供统一 MCP 访问入口 |
| AC-06 | Server Registry | 支持 MCP Server 注册管理 |
| AC-07 | Tool Discovery | 支持能力发现 |
| AC-08 | Tool Authorization | Tool 调用执行权限检查 |
| AC-09 | Input Validation | Tool 输入参数验证 |
| AC-10 | Output Inspection | Tool 返回结果检查 |
| AC-11 | Approval | 高风险操作支持人工审批 |
| AC-12 | Async Execution | 支持异步任务执行 |
| AC-13 | Cancellation | 支持任务取消 |
| AC-14 | Retry Safety | 重试遵循幂等性约束 |
| AC-15 | Audit | 关键操作统一审计 |
| AC-16 | Observability | 支持关联追踪和运行指标 |
| AC-17 | Failure Recovery | 故障恢复具有状态一致性检查 |
| AC-18 | External Integration | 外部 MCP Server 受信任边界控制 |
| AC-19 | Deployment Independence | 支持 Local 与 Server 两种部署形态 |
| AC-20 | Domain Authority | Agent 和 MCP 不得绕过领域服务修改正式资产 |

---

## 17. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-12-04-D01 | Agent Runtime 是 Agent 任务的统一执行环境。 |
| MLT-12-04-D02 | MCP Gateway 是 MCP 能力统一访问治理入口。 |
| MLT-12-04-D03 | Domain Services 是正式业务状态和资产变更的权威主体。 |
| MLT-12-04-D04 | Agent Runtime 与 Workflow Engine 职责分离。 |
| MLT-12-04-D05 | 每次 Agent 执行具有独立 Runtime Instance。 |
| MLT-12-04-D06 | 上下文装配必须重新执行权限检查。 |
| MLT-12-04-D07 | 模型 Provider 通过统一 Adapter 接入。 |
| MLT-12-04-D08 | 未经授权不得自动切换外部模型 Provider。 |
| MLT-12-04-D09 | 内部 MCP Tool 必须调用正式领域服务。 |
| MLT-12-04-D10 | 外部 MCP Server 必须经过独立信任评估。 |
| MLT-12-04-D11 | 所有 Tool 调用必须经过 Gateway 策略检查。 |
| MLT-12-04-D12 | Tool 输入和输出必须经过验证。 |
| MLT-12-04-D13 | 高风险操作必须支持人工审批。 |
| MLT-12-04-D14 | 异步任务必须具备状态和事件追踪能力。 |
| MLT-12-04-D15 | 重试必须考虑幂等性和外部副作用。 |
| MLT-12-04-D16 | Runtime、Gateway 和 Workflow 必须共享关联追踪标识。 |
| MLT-12-04-D17 | 外部 Tool 返回内容一律视为非可信输入。 |
| MLT-12-04-D18 | Local Edition 和 Server Edition 共享统一领域接口。 |

---

**规范结束**