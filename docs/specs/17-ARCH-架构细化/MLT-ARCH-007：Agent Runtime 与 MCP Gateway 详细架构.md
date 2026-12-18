# MLT-ARCH-007：Agent Runtime 与 MCP Gateway 详细架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-007  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范

---

## 1. 设计目标

本规范定义 Modlattice 中 Agent Runtime 与 MCP Gateway 的职责边界、组件结构、执行机制和安全约束。

Modlattice 面向 AI Agent 构建模型驱动软件工程能力。Agent 应当能够理解需求、发现领域能力、组织建模活动、调用 MCP Tools，并根据结构化结果持续推进工程生成。

但 Agent 不应直接成为模型、Schema、Prototype 或 Project 的权威管理主体。

核心架构原则：

1. Agent 负责智能决策与任务协调。
2. Modlattice 负责领域语义与资产管理。
3. MCP 是 Agent 访问 Modlattice 能力的标准化协议。
4. MCP Gateway 是协议适配与执行治理入口。
5. Agent 不得绕过正式领域能力直接修改资产。
6. 所有关键执行均应具有上下文、权限、记录和可追溯性。
7. 模型和工程生成必须遵循正式验证及前置条件。

## 2. 总体架构

### 2.1 逻辑架构

```text
              AI Agent / External Agent
                         |
                         v
                 Agent Integration
                         |
                  MCP Client Layer
                         |
                         v
                  MCP Gateway
                         |
              Capability Registry
                         |
                 Capability Executor
                         |
                Application Services
                         |
                    Domain Layer
                         |
        +----------------+----------------+
        |                |                |
   Model Runtime    Validation       Prototype Runtime
        |                |                |
        +----------------+----------------+
                         |
                 Repository Layer
                         |
                Metadata / Asset Store
```

Agent Runtime 可以由外部 Agent 提供，也可以由 Modlattice 提供可选的内置执行协调能力。

这一区分非常重要：

- Modlattice 不要求自研完整的大语言模型推理引擎。
- Modlattice 不应绑定单一 Agent 框架或模型供应商。
- Modlattice 必须掌握领域工具、执行上下文、权限、资产和工作流状态。
- 外部 Agent 可以通过 MCP 使用 Modlattice，而不需要依赖 Modlattice 内置 Agent Runtime。

### 2.2 核心组件

| 组件 | 职责 |
|---|---|
| Agent Adapter | 对接外部或内置 Agent |
| Agent Session Manager | 管理 Agent 会话与任务上下文 |
| Task Coordinator | 协调需求到工程的执行步骤 |
| Context Builder | 提供模型、Schema 和项目上下文 |
| Capability Discovery | 查询可用领域能力 |
| MCP Client | 连接 MCP Server |
| MCP Gateway | 提供 MCP 协议入口 |
| Tool Registry Adapter | 将 Capability 映射为 MCP Tools |
| Execution Policy | 控制工具执行策略 |
| Execution Monitor | 监控执行状态和结果 |

## 3. Agent Runtime 职责

### 3.1 定位

Agent Runtime 是可选的任务协调与 Agent 执行环境。

它负责：

- 维护任务上下文。
- 组织需求理解和建模过程。
- 发现适合的 Modlattice 能力。
- 规划能力调用顺序。
- 调用 MCP Tools。
- 分析结构化执行结果。
- 根据验证结果调整任务计划。
- 协调 Prototype 选择和工程生成。
- 管理需要人工参与的决策节点。

Agent Runtime 不负责：

- 定义正式领域模型语义。
- 取代 Model Runtime。
- 取代 Schema Runtime。
- 直接管理模型文件。
- 绕过 Validation Runtime。
- 直接生成未经约束的正式工程资产。

### 3.2 外部 Agent 优先

Modlattice 应优先采用开放集成架构。

外部 Agent 可以使用任意兼容的 Agent 框架，只要能够通过 MCP 访问 Modlattice 的正式能力。

内置 Agent Runtime 的价值在于：

- 提供标准任务协调能力。
- 提供可复用的执行上下文。
- 提供受治理的 Workflow。
- 提供可观测的能力调用历史。
- 提供统一的人机协作入口。

它不是 Modlattice 产品成立的必要条件。

## 4. Agent Session 与 Task Context

### 4.1 Agent Session

Agent Session 表示一次 Agent 与 Modlattice 之间的交互上下文。

核心字段：

```text
AgentSession
  session_id
  actor_id
  actor_type
  agent_id
  project_id
  workspace_id
  status
  created_at
  updated_at
```

Session 主要用于关联交互，不等同于业务任务或领域资产。

### 4.2 Task Context

Task Context 表示 Agent 正在处理的业务目标和相关状态。

```text
TaskContext
  task_id
  session_id
  objective
  project_id
  workspace_id
  requirement_refs
  model_refs
  baseline_ref
  workflow_id
  current_stage
  pending_decisions
  execution_history
```

要求：

1. Task Context 应保存结构化任务状态。
2. 模型和需求引用使用稳定资产 ID。
3. 关键模型输入必须记录 Revision 或 Baseline。
4. 对话文本不能作为唯一任务状态存储。
5. Agent 可以更新任务计划，但正式资产变更必须经过领域能力执行。

### 4.3 上下文构建

Context Builder 根据当前任务提供必要信息：

- 任务目标。
- 已确认需求。
- 未解决的歧义。
- 当前模型及 Revision。
- 相关 Schema。
- 验证结果。
- Prototype 约束。
- 工程生成状态。
- 可调用能力目录。

上下文应遵循最小必要原则。

不应把整个模型仓库无差别地注入 Agent 上下文。

## 5. Agent 执行工作流

### 5.1 端到端流程

```text
User Requirement
       |
       v
Agent Understands Requirement
       |
       v
Discover Capabilities
       |
       v
Analyze and Clarify
       |
       v
Create Requirement Model
       |
       v
Build Domain Model
       |
       v
Validate Model
       |
       v
Build Software Model
       |
       v
Validate Software Model
       |
       v
Discover Prototype
       |
       v
Resolve Prototype Mapping
       |
       v
Create Generation Baseline
       |
       v
Generate Project
       |
       v
Build and Verify
       |
       v
Deliver Project
```

该流程是标准业务主链，不意味着所有任务都必须执行完全相同的步骤。

例如，用户只要求检查已有模型时，不需要启动工程生成阶段。

### 5.2 Agent 决策与领域执行分离

| 行为 | 责任主体 |
|---|---|
| 判断需求是否存在歧义 | Agent |
| 提出澄清问题 | Agent |
| 确认正式需求内容 | 用户或授权决策者 |
| 创建 Requirement Model | Modlattice Capability |
| 判断模型是否符合 Schema | Validation Runtime |
| 选择候选 Prototype | Agent |
| 检查 Prototype 是否可用 | Modlattice Capability |
| 执行工程生成 | Generator Runtime |
| 判断工程是否通过验收 | Verification Runtime |
| 汇总结果并提出下一步建议 | Agent |

Agent 可以提出决策，但不能伪造领域验证结果或用户确认。

### 5.3 人工确认节点

以下场景应支持人工确认：

- 影响领域边界的重大需求歧义。
- 重要业务规则的最终确认。
- 高风险模型删除或替换。
- Prototype 与技术约束存在冲突。
- 覆盖现有工程文件。
- 执行具有明显外部副作用的操作。
- 生成结果未满足关键验收条件。

是否必须确认由能力策略和权限配置决定。

## 6. MCP Gateway 架构

### 6.1 定位

MCP Gateway 是 Modlattice 对外提供 MCP 协议访问的标准化适配层。

它将 MCP 请求映射为正式 Capability 调用。

```text
MCP Client
    |
    v
MCP Transport
    |
    v
MCP Gateway
    |
    +-- Protocol Handler
    |
    +-- Identity Resolver
    |
    +-- Capability Resolver
    |
    +-- Authorization Adapter
    |
    +-- Input Validator
    |
    +-- Capability Executor
    |
    +-- Result Mapper
    |
    v
MCP Response
```

Gateway 不直接访问模型文件或数据库。

### 6.2 MCP Gateway 职责

- 管理 MCP 连接和协议交互。
- 暴露正式注册的 Tools。
- 将 Tool 参数转换为 Capability Input。
- 传递身份和执行上下文。
- 执行工具调用前的安全检查。
- 调用 Capability Executor。
- 将结果映射为 MCP 标准响应。
- 记录工具调用状态和错误。

### 6.3 协议适配边界

MCP Tool 与 Capability 之间应有明确映射。

例如：

| Capability ID | MCP Tool |
|---|---|
| modlattice.requirement.analyze | analyze_requirements |
| modlattice.model.create | create_model |
| modlattice.model.inspect | inspect_model |
| modlattice.model.validate | validate_model |
| modlattice.mapping.transform | transform_model |
| modlattice.prototype.discover | discover_prototypes |
| modlattice.project.generate | generate_project |
| modlattice.project.verify | verify_project |

MCP Tool 名称可以根据协议和 Agent 使用体验调整，但不能因此改变领域语义。

## 7. MCP Tools 组织

### 7.1 Requirement Tools

负责需求理解和管理：

- parse_requirements
- analyze_requirements
- clarify_requirements
- trace_requirements

### 7.2 Model Tools

负责模型资产操作：

- create_model
- inspect_model
- search_models
- update_model
- compare_models
- archive_model

模型删除应具有独立权限和风险控制。

### 7.3 Schema Tools

负责 Schema 能力：

- discover_schemas
- inspect_schema
- validate_schema

### 7.4 Mapping Tools

负责模型转换：

- discover_mappings
- inspect_mapping
- transform_model
- validate_mapping_result

### 7.5 Prototype Tools

负责工程原型：

- discover_prototypes
- inspect_prototype
- validate_prototype
- resolve_prototype_mapping

### 7.6 Engineering Tools

负责工程生成与验证：

- generate_project
- inspect_generation
- compare_project
- build_project
- test_project
- verify_project

### 7.7 Tool 设计约束

每个 Tool 必须：

1. 对应正式 Capability。
2. 具有明确输入和输出 Schema。
3. 声明权限要求。
4. 声明副作用。
5. 返回结构化结果。
6. 提供可识别的错误码。
7. 记录执行关联 ID。

Tool 不得以一个任意 Prompt 参数取代全部领域输入。

## 8. MCP Resources 与 Prompts

### 8.1 Resources

Resources 用于向 Agent 提供可读取的上下文资源。

适合暴露：

- 模型描述。
- Schema 定义。
- Prototype Manifest。
- Project 元数据。
- Baseline 摘要。
- 验证报告。
- 工程生成报告。

Resources 应提供明确的 URI 和访问控制。

资源读取不应隐式触发模型修改或工程生成。

### 8.2 Prompts

Prompts 用于提供可复用的任务指引。

例如：

- Requirement Analysis Guide
- Domain Modeling Guide
- Model Validation Guide
- Prototype Selection Guide
- Project Generation Guide

Prompts 是 Agent 使用指引，不是领域规则的权威来源。

真正的结构约束和业务规则必须存在于 Schema、Domain Rules、Capability Contract 和 Validation Runtime 中。

### 8.3 Tools、Resources、Prompts 的边界

| MCP 能力 | Modlattice 对应职责 |
|---|---|
| Tools | 执行正式领域能力 |
| Resources | 提供可读取的领域资产和报告 |
| Prompts | 提供可复用的任务指引 |

## 9. 工程生成安全约束

工程生成是具有显著副作用的操作，必须采用严格执行条件。

### 9.1 生成前置条件

`generate_project` 至少要求：

- 有效的 Project Model。
- 已确定的输入 Baseline。
- 已发布且可用的 Prototype。
- 已解析的 Prototype Mapping。
- 必要的模型验证通过。
- 明确的目标 Workspace。
- 明确的文件覆盖策略。
- 已通过权限检查。

缺少关键前置条件时必须拒绝执行，并返回具体原因。

### 9.2 禁止行为

MCP Tool 不得：

- 接收任意 Prompt 后直接生成正式项目。
- 忽略模型验证结果。
- 自动选择未经验证的 Prototype。
- 在没有授权的情况下覆盖用户文件。
- 将 Agent 的自然语言判断伪装为正式验证结果。
- 将不确定的需求自动写入为已确认需求。

### 9.3 生成输入冻结

工程生成开始前，应创建或引用确定的 Baseline。

执行记录至少保存：

- baseline_id
- prototype_id
- prototype_version
- mapping_version
- generator_version
- target_workspace
- generation_policy

保证后续能够解释生成结果使用了哪些输入。

## 10. 执行治理与安全

### 10.1 身份传递

MCP 请求必须能够建立调用者身份上下文。

建议区分：

- USER：人工用户。
- AGENT：AI Agent。
- SYSTEM：系统内部任务。
- SERVICE：外部服务。

身份缺失或无法验证时，不得默认获得高权限。

### 10.2 权限检查

每次 Tool 调用均须执行权限检查。

权限至少覆盖：

- 项目访问范围。
- 模型读取和修改。
- Schema 访问。
- Prototype 使用。
- 工程生成。
- 文件写入。
- 构建和测试执行。
- 资产删除。

Agent 身份不能天然继承用户全部权限。

### 10.3 工具风险分级

| 风险级别 | 示例 | 控制措施 |
|---|---|---|
| LOW | 查询模型、发现 Schema | 普通读取授权 |
| MEDIUM | 创建模型、修改模型 | 写入授权与 Revision |
| HIGH | 工程生成、覆盖文件 | 权限检查、策略校验和必要确认 |
| CRITICAL | 大规模删除、危险外部操作 | 强确认、严格授权和审计 |

风险级别是执行策略输入，不替代具体权限检查。

### 10.4 Prompt Injection 防护

从需求文档、模型内容、Prototype 文件和外部资源中读取的文本均视为不可信数据。

必须遵循：

1. 外部文本不能修改系统权限。
2. 模型内容不能自动成为执行指令。
3. 文档中的命令不能绕过 Capability Executor。
4. 外部资源不能改变工具授权策略。
5. 高风险操作必须根据正式执行策略处理。
6. Agent 应区分任务内容与可信系统指令。

### 10.5 敏感数据

MCP 返回内容应遵循最小必要原则。

不得无条件返回：

- 本地密钥。
- 环境变量。
- 用户凭据。
- 不相关文件内容。
- 内部存储路径。
- 未授权项目资产。

## 11. 本地与远程 MCP 部署

### 11.1 Local MCP Server

本地版适用于桌面开发环境。

建议：

- MCP Server 与 Modlattice 本地服务共享领域应用服务。
- 优先使用标准输入输出传输模式。
- 本地文件访问受到 Workspace 范围限制。
- 进程生命周期由桌面应用或外部 Agent 管理。
- 不因启动 MCP Server 自动授予任意本地文件权限。

### 11.2 Remote MCP Server

服务端版支持远程 Agent 接入。

需要：

- 身份认证。
- TLS 传输保护。
- 租户和项目隔离。
- 请求授权。
- 限流和超时控制。
- 审计与执行追踪。
- 远程资源访问控制。

### 11.3 统一领域能力

Local 和 Remote MCP Server 应共享相同的 Capability Definition 和 Application Service。

部署方式可以不同，但不能形成两套领域规则。

## 12. 可观测性与执行诊断

每次 MCP Tool 调用必须记录：

- MCP Request ID。
- execution_id。
- correlation_id。
- actor_id。
- capability_id。
- tool_name。
- project_id。
- 执行状态。
- 开始和结束时间。
- 错误码。

日志中不得直接记录所有完整输入和输出内容。

对于长时间执行的工程任务，应提供可查询的任务状态和阶段性结果。

## 13. P0 / P1 实施范围

### 13.1 P0

| 能力 | 要求 |
|---|---|
| MCP Gateway | 基础 MCP 协议入口 |
| Tool Registry Adapter | Capability 到 Tool 映射 |
| Tool Contract | 输入输出 Schema |
| Identity Context | 调用者身份传递 |
| Authorization Hook | 执行授权检查 |
| Capability Executor | 统一执行入口 |
| Execution Record | 调用记录 |
| Model Tools | 基础模型操作 |
| Schema Tools | Schema 发现和验证 |
| Requirement Tools | 需求分析和追踪 |
| Prototype Tools | 原型发现和检查 |
| Engineering Tools | 受治理的生成和验证入口 |
| Resource Exposure | 基础领域资源读取 |

内置 Agent Runtime 不属于 P0 必须自研的部分。

### 13.2 P1

- 内置 Agent Session Manager。
- 高级 Task Coordinator。
- 多 Agent 协作。
- Agent 任务恢复。
- MCP Prompts 管理。
- 资源订阅和通知。
- 更完善的远程身份认证。
- 工具调用策略可视化。
- 流式执行进度。
- Agent 执行评估。

## 14. 验收标准

1. 外部 Agent 能通过 MCP 发现正式领域能力。
2. Tool 调用能够映射到 Capability。
3. MCP Gateway 不直接操作模型文件和数据库。
4. Agent 不能绕过应用服务修改模型资产。
5. 每次 Tool 调用都有身份和执行上下文。
6. Tool 调用执行时重新检查授权。
7. 模型验证失败时，工程生成不能绕过前置条件。
8. 工程生成必须绑定明确 Baseline 和 Prototype 版本。
9. Tool 返回结果具有结构化状态和错误信息。
10. MCP Resources 不会隐式执行修改操作。
11. 外部文本不能提升权限或改变执行策略。
12. Local 与 Remote 部署使用一致的领域能力定义。

### 14.1 Golden Project 验收

TaskFlow 至少验证以下完整调用链：

```text
Agent
  |
  +-- analyze_requirements
  |
  +-- create_model
  |
  +-- validate_model
  |
  +-- discover_prototypes
  |
  +-- resolve_prototype_mapping
  |
  +-- generate_project
  |
  +-- verify_project
```

测试还应覆盖：

- 缺少权限时的调用拒绝。
- 错误 Schema 输入。
- 过期 Revision 更新。
- 未验证模型触发工程生成。
- 未确认文件覆盖操作。
- MCP 连接中断后的任务状态查询。

以上均为架构验收要求，实际运行结果需要后续测试确认。

## 15. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| Agent 模式 | 外部 Agent 优先，内置 Runtime 可选 |
| Agent 职责 | 理解、规划、协调和结果分析 |
| MCP 职责 | 标准化能力访问协议 |
| MCP Gateway | 协议适配与执行治理 |
| Tool 对应关系 | MCP Tool 映射正式 Capability |
| 领域执行入口 | Capability Executor |
| 领域资产管理 | Modlattice Domain Services |
| MCP Resources | 只读领域上下文 |
| MCP Prompts | 可复用任务指引 |
| 工程生成 | Baseline + Prototype + Mapping 驱动 |
| 安全机制 | 身份、授权、风险策略和审计 |
| 首期 Agent 策略 | 不绑定特定 Agent 框架 |

**最终架构原则：Agent 是 Modlattice 的智能使用者和任务协调者，MCP 是标准化访问通道，Modlattice 才是模型语义、领域能力、工程原型和生成结果的权威管理主体。**