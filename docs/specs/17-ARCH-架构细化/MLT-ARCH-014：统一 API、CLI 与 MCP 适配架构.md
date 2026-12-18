# MLT-ARCH-014：统一 API、CLI 与 MCP 适配架构

**文档编号**：MLT-ARCH-014  
**文档名称**：统一 API、CLI 与 MCP 适配架构  
**所属项目**：Modlattice  
**架构阶段**：Architecture Refinement  
**文档状态**：架构设计基线  
**版本**：1.0

---

## 1. 目标与范围

本规范定义 Modlattice 对外能力的统一接入架构，明确 REST API、CLI 和 MCP 三种接入方式的职责、接口边界、能力映射、执行模型、身份授权、错误处理和版本治理。

核心目标：

> 一套领域能力契约，多种协议适配方式，统一执行与治理。

Modlattice 不应分别实现三套业务逻辑。REST、CLI 和 MCP 都必须通过统一的 Application Service 与 Capability Executor 访问领域能力。

### 1.1 设计范围

包括：

- 统一 Capability 契约。
- REST API 架构。
- CLI 命令架构。
- MCP Tools、Resources、Prompts 架构。
- 三种接口的能力映射。
- 请求上下文和身份授权。
- 同步与异步执行。
- 统一错误与结果模型。
- 接口版本和兼容性。
- P0/P1 实施范围及验收标准。

不包括具体 HTTP 框架、CLI 参数解析库、MCP SDK 和序列化库的最终选型。

---

## 2. 核心架构原则

### 2.1 Capability First

对外接口首先表达领域能力，而不是围绕某种协议设计业务功能。

Capability 必须具备：

- 稳定的 `capability_id`。
- 明确的业务语义。
- Input Schema。
- Output Schema。
- 权限要求。
- 风险等级。
- 副作用声明。
- 幂等策略。
- 执行策略。
- 版本信息。

### 2.2 Protocol as Adapter

REST、CLI 和 MCP 是接入适配器，不是领域能力的独立实现。

```text
REST Client ──┐
CLI Client  ──┼──> Protocol Adapter
MCP Client  ──┘          |
                         v
                Capability Executor
                         |
                         v
                 Application Service
                         |
                         v
                    Domain Core
```

协议适配器负责协议解析、参数转换、身份上下文接入和结果序列化。

### 2.3 Shared Execution

三种接入方式共享：

- 参数校验规则。
- 权限检查。
- 风险评估。
- 幂等控制。
- 执行记录。
- 领域事务。
- 错误分类。
- 审计事件。

不得出现 REST 可以执行、MCP 无法执行同一正式能力，或不同入口产生不同领域结果的情况，除非存在明确的权限或部署限制。

### 2.4 Agent Native

MCP 必须为 AI Agent 提供清晰、可发现、可验证的能力契约。

但 Agent Native 不等于将所有领域对象和内部函数暴露给 Agent。对外工具必须围绕稳定业务任务设计，避免泄露内部实现细节。

### 2.5 Explicit Side Effects

所有可能修改模型、Prototype、Project 或文件系统的能力必须明确声明副作用。

高风险操作必须经过授权和审批，不允许通过协议适配器绕过治理机制。

---

## 3. 统一能力架构

### 3.1 Capability Registry

Capability Registry 负责注册、发现和描述领域能力，不负责执行。

每个 Capability Definition 至少包括：

| 字段 | 含义 |
|---|---|
| capability_id | 稳定能力标识 |
| name | 能力名称 |
| description | 能力业务说明 |
| domain | 所属领域 |
| input_schema | 输入结构 |
| output_schema | 输出结构 |
| version | 能力契约版本 |
| required_permissions | 所需权限 |
| risk_level | 风险等级 |
| side_effects | 副作用声明 |
| idempotency | 幂等策略 |
| execution_mode | 执行模式 |
| availability | 部署可用性 |

Capability Definition 是协议适配器生成接口描述的权威来源。

### 3.2 Capability Executor

Capability Executor 是所有协议入口的统一执行入口。

职责：

1. 接收标准化 Capability Request。
2. 构建可信 Execution Context。
3. 校验输入 Schema。
4. 执行身份认证与权限检查。
5. 执行风险评估和审批检查。
6. 处理幂等与并发控制。
7. 调用 Application Service。
8. 记录 Execution Result。
9. 发布审计与领域事件。
10. 统一返回执行结果。

协议适配器不得绕过 Capability Executor 直接调用领域仓库或修改领域对象。

### 3.3 统一请求模型

```json
{
  "capability_id": "model.validate",
  "capability_version": "1.0",
  "input": {
    "model_id": "model-taskflow"
  },
  "context": {
    "project_id": "project-taskflow",
    "workspace_id": "workspace-taskflow"
  },
  "options": {
    "dry_run": true
  }
}
```

以上为逻辑结构示例。实际协议可以采用不同的外层格式，但必须能够映射到统一请求语义。

客户端提供的身份、租户和权限信息不得直接作为可信上下文。相关字段必须由认证与授权机制构建或验证。

### 3.4 统一执行上下文

沿用 MLT-ARCH-002 和 MLT-ARCH-006 的 ExecutionContext：

- execution_id。
- correlation_id。
- actor_id。
- actor_type。
- tenant_id。
- project_id。
- workspace_id。
- workflow_id。
- permission_context。
- trace_context。
- timestamp。

协议适配器只负责传递可信来源的上下文信息，最终上下文由核心服务构建。

---

## 4. REST API 架构

### 4.1 定位

REST API 面向：

- Web Client。
- Desktop Client。
- 第三方集成。
- 自动化系统。
- 远程 Agent 的非 MCP 接入场景。

REST API 是面向应用和集成的稳定接口，不应将领域内部对象直接暴露为数据库 CRUD。

### 4.2 API 分层

```text
HTTP Request
     |
     v
HTTP Router
     |
     v
Authentication Middleware
     |
     v
Request Validator
     |
     v
REST Controller
     |
     v
Capability Adapter
     |
     v
Capability Executor
     |
     v
Application Service
```

Controller 只负责 HTTP 请求和响应转换，不包含领域业务规则。

### 4.3 API 资源组织

建议按领域能力组织 API：

| API 领域 | 典型资源 |
|---|---|
| Requirement | Requirements、Analyses、Clarifications |
| Model | Models、Elements、Relationships、Revisions |
| Schema | Schemas、Schema Versions、Validation |
| Mapping | Mapping Definitions、Mapping Executions |
| Prototype | Prototypes、Versions、Compatibility |
| Generation | Generation Plans、Generation Executions |
| Project | Projects、Workspaces、Artifacts |
| Verification | Verification Runs、Results、Evidence |
| Execution | Executions、Logs、Events |

资源接口必须体现领域语义。例如，模型版本发布、Baseline 创建和工程生成不应被简化为普通资源的无约束更新操作。

### 4.4 API 路径与版本

建议采用显式主版本：

```text
/api/v1/requirements
/api/v1/models
/api/v1/schemas
/api/v1/prototypes
/api/v1/generations
/api/v1/projects
/api/v1/executions
/api/v1/verifications
```

版本号表示对外 API 契约版本，不等同于 Model Revision、Schema Version 或 Prototype Version。

### 4.5 同步与异步接口

查询和轻量操作可以同步完成。

长时间运行的操作应采用异步模式：

```text
POST /api/v1/generations
        |
        v
202 Accepted
        |
        v
GET /api/v1/executions/{execution_id}
        |
        v
GET /api/v1/executions/{execution_id}/result
```

HTTP 202 仅表示任务已被接受，不代表生成成功。

### 4.6 API 设计约束

- 输入和输出必须有正式 Schema。
- 分页、过滤和排序必须采用统一约定。
- 变更操作必须支持并发控制。
- 对有副作用的操作支持幂等键或明确的重复提交策略。
- 不得将内部数据库主键作为唯一领域身份。
- 错误响应使用统一错误模型。
- API 必须执行项目、租户和 Workspace 授权。
- 不允许通过通用 PATCH 绕过领域不变量。

---

## 5. CLI 架构

### 5.1 定位

CLI 面向开发者和自动化工作流，重点提供：

- 本地工程管理。
- 模型操作。
- Schema 检查。
- Prototype 管理。
- 工程生成。
- 构建和测试。
- 执行状态查询。
- 自动化脚本集成。

CLI 是正式产品接口，不应只是 REST API 的薄包装，也不能建立独立领域实现。

### 5.2 命令结构

建议采用统一根命令：

```text
modlattice
├── init
├── requirement
│   ├── parse
│   ├── analyze
│   └── clarify
├── model
│   ├── create
│   ├── inspect
│   ├── validate
│   ├── compare
│   └── baseline
├── schema
│   ├── list
│   ├── inspect
│   └── validate
├── prototype
│   ├── list
│   ├── inspect
│   └── validate
├── mapping
│   ├── inspect
│   └── validate
├── generate
│   ├── plan
│   ├── run
│   └── diff
├── project
│   ├── inspect
│   └── sync
├── execution
│   ├── list
│   ├── inspect
│   ├── logs
│   └── cancel
└── verify
    ├── run
    └── report
```

命令分组体现领域能力，不应机械复制内部模块目录。

### 5.3 CLI 运行模式

CLI 支持两种运行模式：

**Embedded Mode**

- 直接连接本地 Core Runtime。
- 面向本地独立运行。
- 减少网络依赖。
- 仍通过 Capability Executor 执行正式能力。

**Remote Mode**

- 通过 REST API 连接 Server Edition。
- 采用服务端身份认证。
- 执行权限由服务端决定。
- 本地 CLI 不持有服务端领域资产的直接写入权限。

两种模式共享命令语义和输出结构。

### 5.4 自动化输出

CLI 至少支持：

- Human-readable。
- JSON。
- Markdown。

建议统一提供：

```text
--output human|json|markdown
```

自动化模式下必须保证：

- 标准输出与错误输出分离。
- 稳定退出码。
- 结构化错误。
- 可选静默交互。
- 非交互模式下不依赖人工输入。
- 高风险操作不能因 `--yes` 自动绕过安全策略。

CLI 的退出码应反映命令执行结果，而非仅表示命令是否成功启动。

### 5.5 CLI 配置与凭据

配置至少区分：

- 当前运行模式。
- Server Endpoint。
- 当前身份。
- Project Context。
- Workspace Context。
- 输出格式。
- 执行策略。

凭据必须通过安全存储管理，不得默认写入普通配置文件或命令历史。

---

## 6. MCP 适配架构

### 6.1 定位

MCP 是 Modlattice 面向 AI Agent 的标准化能力访问协议。

MCP 不承担：

- 领域模型定义。
- 模型仓库管理。
- 工程生成核心逻辑。
- 业务权限决策主体。
- Prototype 生命周期管理。
- 领域事务管理。

以上能力均由 Modlattice Domain Core 和 Application Services 提供。

### 6.2 MCP Gateway

```text
MCP Client
    |
    v
MCP Transport Adapter
    |
    v
Protocol Handler
    |
    v
MCP Identity Context
    |
    v
Tool/Resource Resolver
    |
    v
Capability Adapter
    |
    v
Capability Executor
    |
    v
Domain Application
```

MCP Gateway 负责协议解析、能力暴露、请求转换和响应适配。

### 6.3 MCP Tools

Tools 用于执行正式领域能力。

建议按领域分组：

| 工具组 | 代表能力 |
|---|---|
| Requirement Tools | parse、analyze、trace、clarify |
| Model Tools | create、inspect、update、search、compare |
| Schema Tools | discover、inspect、validate |
| Mapping Tools | discover、validate、transform、resolve |
| Prototype Tools | discover、inspect、validate、select |
| Generation Tools | plan、generate、diff |
| Project Tools | inspect、sync、artifact_search |
| Verification Tools | run、inspect、report |
| Execution Tools | status、logs、cancel |

工具数量应受控，优先设计业务任务级工具，而不是为每个内部方法生成一个 MCP Tool。

### 6.4 MCP Resources

Resources 提供可读取的领域上下文和正式资产视图，例如：

- Schema Catalog。
- Model Summary。
- Model Revision。
- Prototype Manifest。
- Generation Report。
- Execution Report。
- Verification Evidence。

Resource 的读取也必须执行权限检查。

资源 URI 应稳定、可解析，并能够明确表达资产身份和版本。

### 6.5 MCP Prompts

Prompts 用于提供可复用的任务指引，例如：

- 需求分析工作流。
- 领域建模工作流。
- 模型验证工作流。
- Prototype 选择工作流。
- 工程生成工作流。
- 工程变更分析工作流。

Prompts 是 Agent 使用指导，不是领域规则的权威载体。关键规则必须由 Schema、Application Service 和 Domain Core 强制执行。

### 6.6 Tool Contract

每个 MCP Tool 必须声明：

- tool name。
- description。
- inputSchema。
- 输出结构。
- 可能的错误。
- 权限要求。
- 风险等级。
- 副作用。
- 执行模式。

工具描述必须明确其边界和执行后果，不能以模糊描述掩盖文件写入、工程修改或外部命令执行。

### 6.7 工程生成工具约束

`generate_project` 不得接受任意自然语言 Prompt 后直接生成代码。

必须具备：

1. 有效的 Project Model。
2. 明确的 Model Baseline。
3. 已发布且可用的 Prototype Version。
4. 已验证的 Prototype Mapping。
5. 模型验证结果。
6. 目标 Workspace。
7. 文件覆盖策略。
8. 当前调用主体的授权。
9. 所需风险审批。

生成前应优先提供 Generation Plan 或 Dry Run 能力。

---

## 7. 三种接口的能力映射

### 7.1 映射关系

| 领域能力 | REST API | CLI | MCP |
|---|---|---|---|
| 需求解析 | POST /requirements/parse | requirement parse | requirement_parse |
| 需求分析 | POST /requirements/analyze | requirement analyze | requirement_analyze |
| 模型创建 | POST /models | model create | model_create |
| 模型检查 | GET /models/{id} | model inspect | model_inspect |
| 模型验证 | POST /models/{id}/validate | model validate | model_validate |
| Baseline 创建 | POST /models/{id}/baselines | model baseline | model_create_baseline |
| Schema 发现 | GET /schemas | schema list | schema_discover |
| Prototype 发现 | GET /prototypes | prototype list | prototype_discover |
| Prototype 验证 | POST /prototypes/{id}/validate | prototype validate | prototype_validate |
| Generation Plan | POST /generations/plan | generate plan | generation_plan |
| 工程生成 | POST /generations | generate run | generate_project |
| 工程同步 | POST /projects/{id}/sync | project sync | project_sync |
| 执行查询 | GET /executions/{id} | execution inspect | execution_status |
| 工程验证 | POST /verifications | verify run | project_verify |

以上是逻辑映射示例，最终公开名称由统一 Capability Registry 派生和管理。

### 7.2 能力一致性要求

同一 Capability 在不同协议下必须保持：

- 相同输入业务语义。
- 相同领域校验规则。
- 相同权限要求。
- 相同风险等级。
- 相同副作用。
- 相同执行状态定义。
- 相同结果语义。

允许协议表达不同，但不允许业务行为不一致。

### 7.3 可用性差异

某些能力可能受到部署形态限制，例如：

- Local-only 文件系统能力。
- Server-only 多租户管理能力。
- 需要远程 Worker 的执行能力。

这种差异必须通过 Capability Availability 显式声明，不能让客户端依赖隐式失败来判断能力是否存在。

---

## 8. 统一执行、错误与结果模型

### 8.1 执行状态

本节是全系统 Execution 状态的唯一定义来源，共十一态。API、CLI、MCP 适配层与实现规范不得另行定义状态集合，只能使用本节状态。

| 状态 | 含义 | 终态 |
|---|---|---|
| ACCEPTED | 异步请求已被受理并回执，Execution 已创建 | 否 |
| PENDING | Execution 已创建，等待调度处理 | 否 |
| AUTHORIZED | 已通过执行前置与授权检查 | 否 |
| REJECTED | 未通过执行前置或授权检查 | 是 |
| RUNNING | 正在执行 | 否 |
| CANCEL_REQUESTED | 已请求取消，取消尚未完成 | 否 |
| CANCELLED | 已取消 | 是 |
| TIMED_OUT | 执行超时 | 是 |
| NEEDS_RECOVERY | 执行中断，需完成恢复检查后才能继续或终止 | 否 |
| SUCCEEDED | 执行成功 | 是 |
| FAILED | 执行失败 | 是 |

状态转换必须受执行状态机约束，未定义的迁移不得发生。规范迁移为：

```text
ACCEPTED
  └── PENDING
        ├── REJECTED
        └── AUTHORIZED
              ├── REJECTED
              └── RUNNING
                    ├── CANCEL_REQUESTED -> CANCELLED
                    ├── TIMED_OUT
                    ├── NEEDS_RECOVERY -> RUNNING
                    ├── SUCCEEDED
                    └── FAILED
```

同步执行可直接从 PENDING 开始，ACCEPTED 仅用于按 MLT-14-01 §11 受理的异步操作。ACCEPTED 与 PENDING 均表示尚未进入 RUNNING，同一实现不得用二者描述同一记录在同一时刻的状态。

NEEDS_RECOVERY 的恢复检查项与禁止事项遵循 MLT-12-04 §12.5；恢复检查完成后必须转入 RUNNING 或 FAILED，不得长期驻留。

SUCCEEDED、FAILED、CANCELLED、REJECTED、TIMED_OUT 为终态。终态记录不得通过普通更新重新打开；需要再次执行时必须创建新的 Execution。

授权检查失败必须记录为 REJECTED 并保留拒绝原因，不得伪装成 Handler 执行失败。

执行状态与业务验证状态必须分别判断：Execution 进入 SUCCEEDED 不代表工程验证通过，见 MLT-14-01 §11.5。

### 8.2 统一结果结构

```json
{
  "execution_id": "exec-001",
  "status": "SUCCEEDED",
  "capability_id": "model.validate",
  "result": {
    "valid": true,
    "issues": []
  },
  "metadata": {
    "correlation_id": "corr-001"
  }
}
```

不同协议可以使用不同外层响应格式，但核心结果结构应保持一致。

### 8.3 统一错误代码基线

错误分类由 MLT-14-01 §9.3 定义，本节不重复定义分类，只给出跨 API、CLI 与 MCP 的统一稳定错误代码（Error Code）基线及其所属分类。各协议适配层可以在此基础上增加专用代码，但同一语义不得采用不同代码。

| Error Code | 所属分类 | 含义 |
|---|---|---|
| INVALID_ARGUMENT | Validation Error | 参数不合法 |
| SCHEMA_VALIDATION_FAILED | Validation Error | 输入结构不符合 Schema |
| VALIDATION_FAILED | Validation Error | 通用验证未通过 |
| AUTHENTICATION_FAILED | Authentication Error | 身份认证失败 |
| AUTHORIZATION_DENIED | Authorization Error | 权限不足 |
| APPROVAL_REQUIRED | Authorization Error | 需要人工审批 |
| RESOURCE_NOT_FOUND | Not Found | 目标资产不存在或不可见 |
| VERSION_CONFLICT | Conflict Error | 版本或并发冲突 |
| INCOMPATIBLE_ASSET | Compatibility Error | Schema、Prototype 或 Mapping 不兼容 |
| RESOURCE_LIMIT_EXCEEDED | Rate Limit | 超出请求频率或资源配额 |
| RESOURCE_UNAVAILABLE | Dependency Error | 外部资源不可用 |
| EXECUTION_FAILED | Execution Error | 执行失败 |
| EXECUTION_TIMEOUT | Execution Error | 执行超时 |
| PROTOCOL_ERROR | Protocol Error | 协议层错误 |
| BUSINESS_RULE_VIOLATION | Validation Error | 领域业务约束未满足 |
| DEPENDENCY_NOT_SATISFIED | Dependency Error | 执行依赖的前置对象未满足 |
| INTERNAL_ERROR | Internal Error | 未预期内部错误 |

`INVALID_ARGUMENT` 取代此前在 MCP 契约中使用的同义写法 `INPUT_INVALID`，后者不得再作为新代码引入。`SCHEMA_VALIDATION_FAILED` 是 `VALIDATION_FAILED` 在 Schema 场景下的特化代码，两者并存但不得混用于同一错误。

错误信息应包含稳定错误代码和可操作的上下文，但不得暴露密钥、内部路径或敏感运行信息。

---

## 9. 身份、权限与风险控制

### 9.1 统一身份语义

沿用 MLT-ARCH-012 的 Principal：

- USER。
- AGENT。
- SERVICE。
- MCP_CLIENT。
- SYSTEM。
- CLI_CLIENT。

协议适配器负责建立可信身份入口，授权由统一安全组件执行。

### 9.2 权限检查

每次 Capability 执行至少检查：

1. 主体是否有效。
2. 主体是否有权调用该 Capability。
3. 是否拥有目标 Project 访问权。
4. 是否拥有目标 Model 或 Prototype 访问权。
5. 是否拥有 Workspace 操作权限。
6. 是否满足风险等级要求。
7. 是否需要审批。
8. 是否符合租户隔离约束。

### 9.3 风险等级

沿用统一风险分类：

| 等级 | 含义 | 示例 |
|---|---|---|
| R0 | 只读 | 查询模型、查看报告 |
| R1 | 受控写入 | 创建模型、更新草稿 |
| R2 | 工程变更 | 生成工程、同步文件 |
| R3 | 特权执行 | 执行高风险命令、访问敏感凭据 |

协议不能降低 Capability 的风险等级。

CLI 的自动确认参数、MCP Tool 的调用方式或 REST 请求头都不能绕过风险审批。

---

## 10. 版本与兼容性治理

### 10.1 版本体系

必须区分：

| 版本对象 | 含义 |
|---|---|
| API Version | REST 对外接口版本 |
| Capability Version | 能力输入输出契约版本 |
| MCP Contract Version | MCP 工具暴露契约版本 |
| CLI Version | CLI 产品版本 |
| Model Schema Version | 模型结构定义版本 |
| Prototype Version | 工程原型版本 |

各版本独立演进，但必须有明确兼容关系。

### 10.2 契约兼容性

- 新增可选输入字段通常可作为兼容扩展。
- 删除字段或改变字段含义属于不兼容变更。
- 输出结构变化必须考虑旧客户端。
- 能力语义变化必须提升契约版本或采用兼容迁移。
- 不允许仅修改工具描述而改变实际业务行为。
- 废弃能力应提供迁移窗口和替代能力。

### 10.3 能力发现

客户端应能发现：

- 可用 Capability。
- Capability Version。
- 输入输出 Schema。
- 权限要求。
- 风险等级。
- 部署可用性。
- 兼容状态。

Agent 不应依靠猜测工具名称或拼接内部 API 路径来调用领域能力。

---

## 11. 可观测性与审计

三种协议必须共享同一套执行追踪机制。

每次请求应关联：

- request_id。
- execution_id。
- correlation_id。
- actor_id。
- actor_type。
- capability_id。
- capability_version。
- protocol_type。
- project_id。
- tenant_id（适用时）。
- execution_status。
- timestamp。

审计记录必须能够回答：

- 谁发起了操作？
- 通过什么协议进入？
- 调用了什么能力？
- 操作了哪些资产？
- 使用了什么权限上下文？
- 是否需要审批？
- 最终执行结果是什么？

协议日志和领域审计事件应保持边界：前者记录接入过程，后者记录正式领域行为。

---

## 12. P0/P1 实施范围

### 12.1 P0

| 能力 | 实施要求 |
|---|---|
| Capability Registry | 正式能力注册与发现 |
| Capability Executor | 统一执行入口 |
| REST | 基础版本化 API |
| CLI | Embedded 与基础 Remote 模式 |
| MCP | Tools、Resources、Prompts 基础支持 |
| Contract | 统一 Input/Output Schema |
| Security | 统一身份和权限检查 |
| Execution | 同步与异步执行模型 |
| Error | 统一错误分类 |
| Observability | 请求、执行和审计关联 |
| Compatibility | 基础契约版本治理 |

P0 不要求构建复杂 API 管理平台，也不要求自研 Agent 推理引擎。

### 12.2 P1

- 高级 Capability Discovery。
- 更完善的 MCP Resource 与 Prompt 管理。
- CLI 插件机制。
- API 限流和高级配额。
- Capability Deprecation 管理。
- 远程执行任务高级调度。
- 多版本协议兼容代理。
- 外部身份与授权集成。
- 第三方扩展 Capability 注册机制。

---

## 13. Golden Project 验收标准

以 TaskFlow 作为统一接口验收案例。

### 13.1 能力一致性

1. 通过 REST 创建 TaskFlow 模型。
2. 通过 CLI 查询同一模型。
3. 通过 MCP 获取模型信息。
4. 通过不同入口执行模型验证。
5. 比较三种入口的验证结果和错误语义。
6. 验证权限不足时三种入口均被拒绝。

### 13.2 工程生成

1. 通过 CLI 生成 Generation Plan。
2. 通过 MCP 获取 Prototype 信息。
3. 通过 REST 提交正式生成任务。
4. 查询统一 Execution 状态。
5. 获取生成 Artifact 和 Evidence。
6. 验证重复请求的幂等策略。
7. 验证用户修改文件不会被无条件覆盖。

### 13.3 自动化能力

1. CLI JSON 输出可被脚本解析。
2. CLI 退出码能够反映真实执行结果。
3. MCP Tool Schema 与 Capability Schema 一致。
4. REST API 的契约版本可被客户端发现。
5. 三种入口产生统一的审计和执行关联记录。

上述均为待执行验收要求，不代表已经通过实际运行验证。

---

## 14. 架构约束

1. Capability Registry 是能力元数据的权威来源。
2. Capability Executor 是统一执行入口。
3. REST、CLI 和 MCP 不得复制领域业务规则。
4. MCP Tools 必须围绕正式业务能力设计。
5. MCP Resources 必须执行读取授权。
6. MCP Prompts 不能替代 Schema 和领域约束。
7. CLI 不得拥有绕过 Capability Executor 的特殊写入路径。
8. API 不得将内部数据 CRUD 直接暴露为业务能力。
9. 所有高风险操作必须执行统一审批与审计。
10. 所有长时间运行任务必须具有 Execution Record。
11. 协议版本和领域资产版本必须独立治理。
12. 不同协议的同一 Capability 必须保持一致业务语义。

---

## 15. 与后续规范的关系

本规范依赖：

- MLT-ARCH-006：领域应用服务与 Capability Registry 架构。
- MLT-ARCH-007：Agent Runtime 与 MCP Gateway 详细架构。
- MLT-ARCH-012：安全、身份与治理架构。
- MLT-ARCH-013：本地版与服务端版部署架构。

下一份 MLT-ARCH-015 将汇总架构决策、技术候选、风险和验证任务，建立正式 ADR 与 PoC 计划。

---

## 16. 架构结论

Modlattice 对外接口采用统一 Capability 驱动架构。

REST 面向应用集成，CLI 面向开发者与自动化工作流，MCP 面向 AI Agent。三种入口共享 Capability Registry、Capability Executor、Application Service 和 Domain Core。

**最终架构方向：Capability First + Protocol as Adapter + Shared Execution + Agent Native + Unified Governance。**