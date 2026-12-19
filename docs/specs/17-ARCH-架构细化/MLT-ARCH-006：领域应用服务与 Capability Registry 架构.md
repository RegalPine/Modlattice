# MLT-ARCH-006：领域应用服务与 Capability Registry 架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-006  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范  
**基线遗留承接：** CONS-001（定义见 MLT-BASE-05 §13 / 优先级见 MLT-BASE-06 §13.2）  

---

## 1. 设计目标

本规范定义 Modlattice 领域应用服务与 Capability Registry 的架构，明确领域能力如何被组织、执行、发现、授权和组合。

Modlattice 不应将所有业务逻辑堆积在 MCP Tool、CLI 命令或前端交互层中。核心领域能力必须由统一的应用服务承载，并通过不同接口适配器对外提供。

核心目标：

1. 将领域能力与外部交互协议分离。
2. 建立统一的应用服务执行入口。
3. 让 MCP、CLI、REST API 和内部 Workflow 共享相同的领域能力。
4. 支持 Agent 发现和调用正式能力。
5. 统一管理能力的输入、输出、权限、风险和执行约束。
6. 为后续 Agent Runtime、MCP Gateway 和 Workflow Engine 提供稳定基础。

核心架构原则：

- Domain Logic First：业务规则归属于领域层。
- Application Orchestration：跨领域操作由应用服务协调。
- Capability as Contract：能力必须具有正式契约。
- Adapter Independence：协议适配器不承载业务规则。
- Governed Execution：能力执行必须经过统一治理。
- Traceable Operation：能力执行必须能够追踪。

## 2. 领域能力架构

### 2.1 总体结构

```text
             External Consumers
                     |
       +-------------+-------------+
       |             |             |
      MCP           CLI          REST API
       |             |             |
       +-------------+-------------+
                     |
              Application Layer
                     |
           Capability Registry
                     |
             Application Services
                     |
                Domain Layer
                     |
       +-------------+-------------+
       |             |             |
   Model Core    Schema Core   Validation Core
       |             |             |
       +-------------+-------------+
                     |
             Infrastructure
                     |
       +-------------+-------------+
       |             |             |
   Repository    Event Store   Asset Store
```

Capability Registry 是能力元数据和发现机制，不是业务逻辑执行引擎。

Application Service 是正式执行入口。

Domain Layer 是领域规则的权威实现位置。

### 2.2 职责边界

| 层次 | 主要职责 | 不应承担的职责 |
|---|---|---|
| Interface Adapter | 接收外部请求、协议转换 | 业务规则 |
| Capability Registry | 能力注册、发现、契约管理 | 直接执行领域操作 |
| Application Service | 用例编排、事务协调、权限检查 | 取代领域模型 |
| Domain Layer | 领域对象、规则和不变量 | 协议处理 |
| Infrastructure | 数据库、文件、外部服务适配 | 决定领域语义 |

## 3. Application Service 设计

### 3.1 定义

Application Service 是 Modlattice 面向业务用例的执行单元。

它接收明确的输入，组织领域对象和领域服务完成业务操作，并返回结构化结果。

例如：

- CreateModelService
- UpdateModelService
- ValidateModelService
- AnalyzeRequirementService
- TransformModelService
- DiscoverPrototypeService
- GenerateProjectService
- VerifyProjectService

Application Service 应当表达完整的业务用例，而不是简单地将每个 Repository 方法包装成一个 Service。

### 3.2 核心职责

1. 请求上下文解析。
2. 身份与权限校验。
3. 输入契约校验。
4. 领域对象加载。
5. 领域服务调用。
6. 事务边界协调。
7. 执行记录创建。
8. 领域事件发布。
9. 结果结构化返回。

### 3.3 执行上下文

所有正式能力执行必须具有统一上下文。

```text
ExecutionContext
  execution_id
  correlation_id
  actor_id
  actor_type
  tenant_id
  project_id
  workspace_id
  workflow_id
  permission_context
  trace_context
  timestamp
```

字段要求：

| 字段 | 含义 |
|---|---|
| execution_id | 当前执行的唯一标识 |
| correlation_id | 跨能力调用的关联标识 |
| actor_id | 发起者身份 |
| actor_type | USER、AGENT、SYSTEM 等 |
| tenant_id | 租户范围，可选 |
| project_id | 项目范围，可选 |
| workspace_id | 工作区范围，可选 |
| workflow_id | 工作流关联标识，可选 |
| permission_context | 授权决策上下文 |
| trace_context | 日志和链路追踪上下文 |
| timestamp | 执行开始时间 |

不适用的上下文字段允许为空，但不能通过伪造默认值掩盖缺失信息。

### 3.4 输入与输出契约

每个 Application Service 必须定义：

- Service ID
- Service Name
- Description
- Input Schema
- Output Schema
- Permission Requirement
- Execution Policy
- Error Contract
- Idempotency Policy
- Side Effect Declaration

输入和输出必须结构化。

不得把任意 Prompt 字符串作为所有领域服务的统一输入接口。

### 3.5 服务执行生命周期

```text
Request Received
      |
Context Resolution
      |
Authorization
      |
Input Validation
      |
Load Domain Objects
      |
Execute Domain Operation
      |
Persist Changes
      |
Publish Events
      |
Return Structured Result
```

每个阶段都必须能够产生可识别的执行状态和错误信息。

## 4. 领域能力分类

### 4.1 核心能力域

Modlattice 首期能力按领域划分：

| 能力域 | 职责 |
|---|---|
| Requirement Intelligence | 需求解析、分析、追踪和澄清 |
| Model Engineering | 模型创建、查询、修改和关系管理 |
| Schema Engineering | Schema 发现、检查和验证 |
| Model Mapping | 模型语义转换与映射 |
| Validation | 模型结构、语义和依赖验证 |
| Prototype Engineering | 工程原型发现、检查和验证 |
| Project Engineering | 工程生成、差异分析和项目管理 |
| Verification | 构建、测试和交付验证 |
| Governance | 权限、审计和执行治理 |

### 4.2 能力粒度

能力应以可理解、可复用的业务动作定义，而不是以底层函数或数据库操作定义。

不推荐：

```text
insert_model_record
update_model_json
execute_sql
write_file
```

推荐：

```text
create_model
inspect_model
validate_model
analyze_requirements
map_model
discover_prototype
generate_project
verify_project
```

能力粒度应满足：

1. 具有明确业务目的。
2. 输入和输出具有稳定契约。
3. 可以独立授权。
4. 可以被 Agent 理解和发现。
5. 可以被 Workflow 组合。
6. 可以独立测试和审计。

## 5. Capability Registry

### 5.1 定义

Capability Registry 是 Modlattice 正式领域能力的注册、查询、描述和治理目录。

它负责回答：

- 当前系统提供哪些能力？
- 每项能力适用于什么场景？
- 调用需要哪些输入？
- 输出是什么结构？
- 调用需要什么权限？
- 是否具有副作用？
- 是否支持异步执行？
- 是否允许 Agent 调用？

Registry 不负责执行能力，也不直接决定领域操作结果。

### 5.2 Capability Definition

每项能力必须具有正式定义。

```text
CapabilityDefinition
  capability_id
  name
  domain
  description
  version
  input_schema
  output_schema
  permission_requirements
  execution_policy
  side_effects
  idempotency_policy
  timeout_policy
  availability
  tags
```

### 5.3 Capability Identity

`capability_id` 是能力的稳定身份，不依赖展示名称或具体协议名称。

平台正式能力 ID 以 MLT-BASE-03 的 CAP 编号为准，例如：

```text
CAP-MOD-01  创建模型
CAP-MOD-02  获取模型
CAP-VAL-04  执行完整模型验证
CAP-PRO-03  搜索 Prototype
CAP-GEN-03  执行工程生成
```

命名规则：

ID 由能力矩阵分配，名称、协议路径和版本单独保存。文中的点式名称属于语义示例或历史别名，解析时须通过显式映射定位 CAP 编号。未登记能力应先提交基线评审，禁止自动推导正式 ID。契约版本变化不改变能力身份。

### 5.4 Registry 组件

| 组件 | 职责 |
|---|---|
| Capability Catalog | 保存能力定义 |
| Capability Loader | 加载内置和扩展能力 |
| Capability Validator | 校验能力契约 |
| Capability Resolver | 按 ID 或条件解析能力 |
| Capability Query Service | 提供发现和筛选 |
| Capability Policy Metadata | 保存权限与执行策略 |
| Capability Version Manager | 管理能力契约版本 |

首期可以使用本地注册表和数据库元数据实现，不要求独立部署注册中心。

## 6. 能力发现与查询

### 6.1 查询方式

支持：

- 按 capability_id 查询。
- 按 domain 查询。
- 按名称和关键词查询。
- 按输入输出类型筛选。
- 按权限要求筛选。
- 按 Agent 可用性筛选。
- 按执行方式筛选。

### 6.2 发现结果

发现结果至少包含：

```text
CapabilityDescriptor
  capability_id
  name
  description
  domain
  version
  input_schema
  output_schema
  required_permissions
  side_effects
  execution_mode
  availability
```

发现结果应足以让 Agent 判断是否需要调用某项能力，但不能泄漏内部密钥、敏感路径或不应公开的运行时信息。

### 6.3 发现与执行分离

能力被发现不代表调用者已获得执行授权。

执行时必须重新进行权限检查。

不能将 Capability Registry 返回的可见能力列表视为授权凭证。

## 7. 统一执行入口

### 7.1 Capability Executor

建议建立统一的 Capability Executor，作为应用服务的受治理执行入口。

```text
Capability Executor
      |
      +-- Resolve Capability
      |
      +-- Validate Input
      |
      +-- Check Authorization
      |
      +-- Apply Execution Policy
      |
      +-- Invoke Application Service
      |
      +-- Record Execution
      |
      +-- Normalize Result
```

Executor 负责统一执行控制，不应把所有业务逻辑集中在一个巨型执行类中。

### 7.2 执行模式

首期支持：

| 模式 | 说明 |
|---|---|
| Synchronous | 同步执行并返回结果 |
| Asynchronous | 创建任务并异步执行 |
| Streaming | 后续支持逐步返回执行进度 |

同步执行适用于模型查询、简单验证和轻量操作。

异步执行适用于工程生成、构建、测试等耗时任务。

### 7.3 执行状态

Execution 状态集合、状态语义、合法迁移与终态统一定义于 MLT-ARCH-014 §8.1，本节不另行定义状态，也不得与其冲突。

执行状态应由 Execution Record 管理。

不能仅依赖调用方是否收到响应来判断执行是否成功。

## 8. 权限与副作用治理

### 8.1 权限定义

每项能力应声明所需权限。

例如：

| Capability | 权限要求 |
|---|---|
| model.inspect | model:read |
| model.create | model:create |
| model.update | model:update |
| model.delete | model:delete |
| prototype.discover | prototype:read |
| project.generate | project:generate |
| project.verify | project:verify |

实际权限命名由 MLT-ARCH-012 统一治理。

### 8.2 副作用分类

| 类型 | 示例 |
|---|---|
| READ_ONLY | 查询模型 |
| MODEL_MUTATION | 修改模型 |
| ASSET_MUTATION | 创建或修改资产 |
| PROJECT_MUTATION | 生成或修改工程 |
| EXTERNAL_EXECUTION | 执行构建、测试或外部命令 |

能力必须声明副作用。

对于高风险能力，应要求额外的执行策略、权限和确认机制。

### 8.3 Agent 调用约束

Agent 可以：

- 发现能力。
- 读取能力契约。
- 根据契约组织参数。
- 请求执行能力。
- 分析结构化结果。
- 根据执行结果规划下一步操作。

Agent 不得：

- 绕过 Capability Executor 直接访问 Repository。
- 绕过权限控制修改模型文件。
- 将未验证模型直接作为工程生成输入。
- 将能力发现结果当作永久授权。
- 通过任意命令调用替代正式领域能力。

## 9. Workflow 与能力组合

### 9.1 能力组合原则

Workflow 负责组合多个 Application Service 或 Capability。

例如：

```text
Analyze Requirement
       |
Create Requirement Model
       |
Create Domain Model
       |
Validate Domain Model
       |
Create Software Model
       |
Validate Software Model
       |
Discover Prototype
       |
Generate Project
       |
Verify Project
```

Workflow 负责流程状态、步骤依赖和失败处理，不应复制领域规则。

### 9.2 组合要求

- 明确输入输出依赖。
- 明确执行顺序。
- 支持步骤失败处理。
- 支持执行记录关联。
- 支持必要的人工确认。
- 支持恢复和重试。
- 对模型修改操作提供并发控制。

### 9.3 长事务

工程生成等耗时操作不应长期占用数据库事务。

采用任务状态和分阶段持久化：

1. 创建执行任务。
2. 固定输入 Baseline。
3. 执行工程生成。
4. 保存生成结果。
5. 执行验证。
6. 更新最终状态。

需要跨步骤补偿时，应使用明确的补偿操作，而不是假设整个 Workflow 能够进行数据库回滚。

### 9.4 跨组件执行约定

Workflow Orchestrator 持有步骤依赖与父任务状态。Capability Executor 持有每次调用的 Execution 状态，遵循 ARCH-014 §8.1。子执行关联父任务 ID，领域服务负责各自资产事务。

以生成任务为例，编排器固定输入基线后提交生成能力，记录子 Execution ID。生成完成后提交验证能力，分别保存生成结果与验证结论。调用重试须复用幂等键并核对输入；取消请求传递到仍运行的子执行，已提交资产按各模块恢复协议处理。

中断恢复时先查询子执行和持久化结果，再决定继续、重试或终止。父任务不得因子执行返回成功就将验证结论标为通过。验收需覆盖重复提交、子执行失败和恢复后继续。

## 10. 与 MCP、CLI 和 REST API 的关系

### 10.1 协议适配

```text
MCP Adapter --------+
CLI Adapter --------+----> Capability Executor
REST Adapter -------+
Internal Workflow --+
```

不同接口只负责：

- 协议解析。
- 参数映射。
- 身份上下文传递。
- 调用 Capability Executor。
- 返回协议对应的结果格式。

### 10.2 MCP

MCP Tool 是领域能力面向 Agent 的协议暴露形式。

例如：

```text
Capability:
  CAP-VAL-04

MCP Tool:
  validate_model
```

二者之间建立显式映射。

MCP Tool 的命名和参数格式可以受协议约束，但不能改变领域能力的语义。

### 10.3 CLI

CLI 是面向开发人员和自动化脚本的操作入口。

例如：

```bash
modlattice model inspect <model-id>
modlattice model validate <model-id>
modlattice prototype discover
modlattice project generate <project-id>
```

CLI 不直接实现领域业务逻辑。

### 10.4 REST API

REST API 适用于 UI、外部系统和服务间集成。

API Resource 和 Capability 不要求一一对应。一个 REST 操作可以组合多个能力，但必须通过正式应用服务执行。

## 11. 错误处理与执行记录

### 11.1 统一错误结构

建议统一错误信息：

```text
CapabilityError
  error_code
  category
  message
  details
  retryable
  execution_id
  correlation_id
```

错误分类：

- INVALID_INPUT
- CAPABILITY_NOT_FOUND
- SCHEMA_VALIDATION_FAILED
- AUTHORIZATION_DENIED
- REVISION_CONFLICT
- DOMAIN_RULE_VIOLATION
- EXECUTION_TIMEOUT
- DEPENDENCY_UNAVAILABLE
- INTERNAL_ERROR

错误信息必须可供 Agent 判断下一步操作，但不得暴露敏感内部信息。

### 11.2 执行记录

每次正式能力执行应记录：

- execution_id
- capability_id
- capability_version
- actor_id
- actor_type
- input_summary
- output_summary
- execution_status
- start_time
- end_time
- error_code
- correlation_id

敏感参数和内容不得无条件写入日志。

对于模型变更和工程生成，应记录输入资产的 Revision 或 Baseline 引用。

## 12. P0 / P1 实施范围

### 12.1 P0

| 能力 | 要求 |
|---|---|
| Application Service | 核心用例服务化 |
| ExecutionContext | 统一上下文 |
| Capability Definition | 结构化能力契约 |
| Capability Registry | 本地注册、查询和加载 |
| Capability Executor | 统一执行入口 |
| Authorization Hook | 统一授权扩展点 |
| Error Contract | 统一错误结构 |
| Execution Record | 基础执行记录 |
| MCP Adapter | 映射正式领域能力 |
| CLI Adapter | 映射正式领域能力 |

### 12.2 P1

- 动态扩展能力注册。
- 能力版本兼容性管理。
- 高级能力搜索。
- 异步任务调度。
- 流式执行。
- 能力组合可视化。
- 分布式能力目录。
- 更细粒度的策略引擎。
- 第三方扩展能力沙箱。

## 13. 验收标准

1. 核心领域操作由 Application Service 承载。
2. MCP、CLI 和内部 Workflow 调用同一领域能力时，得到一致的领域语义。
3. 每项正式能力具有稳定身份和结构化契约。
4. Capability Registry 可以查询能力定义。
5. 能力发现和执行授权相互独立。
6. Capability Executor 能够统一执行控制。
7. 执行记录可以关联 Actor、Capability 和 Execution。
8. 高风险操作具有明确副作用声明。
9. Agent 无法绕过正式执行入口直接修改模型仓库。
10. Workflow 能组合多个能力并追踪执行结果。
11. 领域层不依赖 MCP、CLI 或 REST 协议。
12. 失败和冲突能够通过统一错误结构反馈。

### 13.1 Golden Project 验收

TaskFlow 至少验证以下能力：

- 需求分析能力。
- Requirement Model 创建能力。
- Domain Model 创建与检查能力。
- Schema 验证能力。
- Prototype 发现能力。
- Project 生成能力。
- Project 验证能力。

同一能力应分别通过 MCP 和内部调用执行，并验证其输入契约、权限和领域行为一致。

该案例属于待执行验收，不代表已完成运行验证。

## 14. 与后续架构文档的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-003 | 使用统一模型运行时 |
| MLT-ARCH-004 | 使用 Schema 与类型系统 |
| MLT-ARCH-005 | 使用模型仓库与版本基线 |
| MLT-ARCH-007 | 为 Agent Runtime 和 MCP Gateway 提供能力入口 |
| MLT-ARCH-009 | 为 Generator 提供统一应用能力 |
| MLT-ARCH-011 | 提供执行记录与关联标识 |
| MLT-ARCH-012 | 提供授权与治理扩展点 |
| MLT-ARCH-014 | 统一 API、CLI 和 MCP 的适配方式 |

## 15. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| 业务用例执行主体 | Application Service |
| 领域规则归属 | Domain Layer |
| 能力目录 | Capability Registry |
| 能力执行入口 | Capability Executor |
| 能力身份 | 稳定 capability_id |
| 能力契约 | 结构化 Input/Output Schema |
| 外部协议 | MCP、CLI、REST Adapter |
| 能力发现 | Registry 查询 |
| 能力授权 | 执行时重新检查 |
| 执行治理 | Execution Policy |
| 执行追踪 | Execution Record |
| 能力组合 | Workflow |
| 首期部署 | 模块化单体内的能力注册表 |

**最终架构原则：Modlattice 的领域能力必须先作为具有稳定身份、正式契约和治理约束的 Application Capability 存在，再通过 MCP、CLI、REST 和 Workflow 等不同入口提供服务。MCP 是能力访问协议，而不是领域能力本身。**
