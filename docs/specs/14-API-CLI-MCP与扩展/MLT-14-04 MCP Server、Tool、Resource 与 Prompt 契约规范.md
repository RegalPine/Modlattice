# MLT-14-04 MCP Server、Tool、Resource 与 Prompt 契约规范

- **规范编号**：MLT-14-04
- **规范名称**：MCP Server、Tool、Resource 与 Prompt 契约规范
- **所属系列**：MLT-14 API、CLI、MCP 与扩展规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice MCP Server 的组织方式、Tool 契约、Resource 契约、Prompt 契约、能力发现、调用执行、结果表达、错误处理、版本兼容和安全治理。

核心目标：

1. 为 AI Agent 提供标准化领域能力接口。
2. 将 Modlattice 领域能力映射为可发现、可调用的 MCP 能力。
3. 保证 MCP 接口与领域模型语义一致。
4. 建立稳定的 Tool 输入输出契约。
5. 区分 Tool、Resource 和 Prompt 的职责。
6. 支持多个 Agent Runtime 和外部 MCP Client。
7. 确保 Tool 调用受统一身份、权限、审批和执行治理。
8. 避免 MCP Server 成为独立业务逻辑系统。

本规范承接 MLT-06-03、MLT-12-04 和 MLT-13-04。

## 2. MCP 在 Modlattice 中的定位

### 2.1 定位

MCP 是 Modlattice 面向 Agent 的标准化能力访问协议。

MCP 不承担：

- 领域资产权威管理。
- 领域业务规则定义。
- 模型语义验证。
- 工程生成核心逻辑。
- 用户权限决策的最终执行。
- 工作流状态的权威管理。
- Agent 自主权限授予。

上述职责由对应的领域服务、应用服务和治理服务负责。

### 2.2 能力调用链

```text
AI Agent
    |
    v
Agent Runtime
    |
    v
MCP Client
    |
    v
MCP Server / Gateway
    |
    +--> Protocol Validation
    |
    +--> Authentication
    |
    +--> Authorization
    |
    +--> Tool Contract Validation
    |
    v
Application Use Case
    |
    v
Domain Service
    |
    v
Repository / Execution Infrastructure
```

### 2.3 核心原则

- Protocol Standardization：遵循 MCP 协议。
- Domain Ownership：领域服务拥有业务语义。
- Contract First：Tool、Resource 和 Prompt 均有正式契约。
- Least Privilege：最小权限。
- Explicit Side Effects：明确副作用。
- Versioned Capability：能力契约可版本化。
- Auditable Invocation：调用可审计。
- Agent Usability：能力适合 Agent 理解和组合。

## 3. MCP 能力分类

### 3.1 三类核心能力

| 类型 | 职责 | 典型用途 |
|---|---|---|
| Tool | 执行明确操作 | 创建模型、验证模型、生成工程 |
| Resource | 提供受控信息读取 | 读取模型、Schema、报告 |
| Prompt | 提供任务指导模板 | 需求分析、模型设计、工程生成指导 |

### 3.2 职责边界

Tool 负责执行操作，不应被当作任意文件读取接口。

Resource 负责读取信息，不应隐式修改正式资产。

Prompt 负责提供上下文和任务指导，不应代替正式规则、权限或审批。

### 3.3 MCP 与 HTTP API、CLI

三者复用相同的 Application Use Case。

```text
HTTP API ----+
             |
CLI ---------+--> Application Use Cases --> Domain Services
             |
MCP Tool ----+
```

不得为 MCP 单独建立一套相互独立的领域业务逻辑。

## 4. MCP Server 总体组织

### 4.1 逻辑 Server 划分

建议按领域能力组织 MCP Server：

| Server | 领域职责 |
|---|---|
| Requirement Server | 需求管理和需求分析 |
| Model Server | 模型管理和模型编辑 |
| Schema Server | Schema 查询与管理 |
| Mapping Server | 模型映射和转换 |
| Prototype Server | Prototype 检索和管理 |
| Engineering Server | 工程生成和资产管理 |
| Verification Server | 模型与工程验证 |
| Workflow Server | 工作流和任务管理 |
| Governance Server | 权限、审批和治理 |

### 4.2 逻辑与物理分离

逻辑 Server 不要求对应独立进程。

首期可以由统一 MCP Gateway 暴露多个逻辑能力域。

### 4.3 Server Manifest

每个 Server 应声明：

- Server ID。
- Name。
- Description。
- Version。
- Protocol Compatibility。
- Domain Scope。
- Tools。
- Resources。
- Prompts。
- Authentication Requirements。
- Required Capabilities。
- Deployment Mode。

### 4.4 Server Identity

Server 应具有稳定身份。

Server ID 不得仅依赖进程地址或部署路径。

### 4.5 Server Lifecycle

```text
Draft
  |
Validated
  |
Registered
  |
Available
  |
Disabled
  |
Retired
```

只有通过注册验证的 Server 才能进入 Available。

## 5. Tool 设计规范

### 5.1 Tool 定位

Tool 表达一个明确的领域操作或查询操作。

Tool 的粒度应以业务语义为中心，而不是机械地将每个内部函数暴露为 Tool。

### 5.2 Tool 分类

- Read Tool：只读查询。
- Mutation Tool：领域资产修改。
- Validation Tool：模型或工程验证。
- Planning Tool：生成或执行计划。
- Execution Tool：实际执行。
- Governance Tool：审批或受控治理操作。

### 5.3 Tool 命名

建议采用：

```text
<domain>_<action>_<target>
```

示例：

```text
requirement_analyze_document
requirement_create
model_inspect
model_validate
model_change_create
schema_validate
mapping_transform
prototype_search
prototype_check_compatibility
generation_create_plan
generation_execute
generation_get_status
project_verify
traceability_analyze_impact
```

名称必须稳定、明确且避免同义重复。

### 5.4 Tool Description

每个 Tool 必须提供清晰描述，包括：

- 能力目的。
- 适用场景。
- 输入要求。
- 输出语义。
- 前置条件。
- 副作用。
- 权限要求。
- 风险等级。
- 失败条件。
- 是否需要人工审批。

Tool Description 应帮助 Agent 判断何时使用该能力，而不是仅描述内部实现。

### 5.5 Tool 输入 Schema

Tool 输入必须具有正式结构化 Schema。

建议包含：

- `type`
- `properties`
- `required`
- `description`
- `additionalProperties`

约束：

1. 输入字段有明确类型。
2. 必填字段明确。
3. 枚举值明确。
4. 字段含义可理解。
5. 嵌套结构有限且可解释。
6. 禁止接受无边界的任意对象作为正式领域输入。
7. 不依赖自然语言描述代替关键结构化字段。

### 5.6 Tool 输出 Schema

Tool 输出应尽可能结构化。

建议包括：

- `status`
- `data`
- `references`
- `warnings`
- `errors`
- `execution`

具体字段根据 Tool 类型选择，不要求每个 Tool 强行使用全部字段。

### 5.7 资产引用

Tool 输入应优先使用稳定资产身份和明确版本。

例如：

```json
{
  "modelRef": {
    "modelId": "mod_123",
    "version": "1.2.0"
  }
}
```

对必须使用最新版本的查询操作，可以显式声明版本解析策略。

### 5.8 Tool 输出引用

对于大型模型、文件、报告和工程资产，优先返回资源引用，而不是无限展开内容。

### 5.9 Tool 副作用声明

每个 Tool 必须声明：

- Read Only。
- Creates Resource。
- Updates Resource。
- Deletes Resource。
- Starts Execution。
- Changes Governance State。

副作用必须明确，不能仅通过 Tool 名称猜测。

## 6. Tool 安全元数据

### 6.1 必要元数据

每个 Tool 应具备治理元数据：

- Tool ID。
- Risk Level。
- Required Permission。
- Required Capability。
- Side Effect Classification。
- Approval Requirement。
- Execution Profile。
- Timeout Policy。
- Idempotency Policy。

### 6.2 风险等级

沿用 MLT-06-05 的 R0–R4 风险分类。

| 等级 | 含义 | 示例 |
|---|---|---|
| R0 | 低风险只读 | 查询公开 Schema |
| R1 | 普通读取 | 查询项目模型 |
| R2 | 受控修改 | 创建模型草稿 |
| R3 | 高影响操作 | 执行工程生成 |
| R4 | 关键治理操作 | 发布、授权或正式交付 |

具体风险取决于实际操作上下文，不得仅根据 Tool 名称固定。

### 6.3 授权

Tool 调用前必须验证：

- Principal Identity。
- Delegation Grant。
- Required Permission。
- Project Scope。
- Resource Scope。
- Execution Scope。
- Credential Validity。

### 6.4 审批

需要人工审批的 Tool 必须返回审批请求或执行等待状态。

Agent 不得通过重复调用绕过审批。

### 6.5 执行环境

涉及代码、模板、构建、脚本和工程生成的 Tool 必须使用符合 MLT-11-04 的执行环境。

MCP Server 本身不得因收到 Tool 请求就直接在宿主机执行不可信命令。

## 7. Tool 调用生命周期

### 7.1 调用流程

```text
Tool Discovery
      |
      v
Tool Selection
      |
      v
Input Construction
      |
      v
Input Validation
      |
      v
Authentication
      |
      v
Authorization
      |
      v
Approval Check
      |
      v
Application Use Case
      |
      v
Domain Execution
      |
      v
Result Normalization
      |
      v
Audit & Telemetry
      |
      v
Tool Result
```

### 7.2 输入验证

输入必须经过：

- 协议层验证。
- JSON Schema 验证。
- 领域引用验证。
- 资源版本检查。
- 权限检查。
- 业务前置条件检查。

### 7.3 结果规范化

内部领域结果应转换为稳定的 Tool Result。

不应直接暴露内部异常堆栈、数据库对象或私有实现结构。

### 7.4 执行记录

每次调用至少关联：

- Invocation ID。
- Tool ID。
- Server ID。
- Principal ID。
- Request ID。
- Project ID（适用时）。
- Input Reference。
- Result Reference。
- Start Time。
- End Time。
- Status。

敏感输入应采用脱敏或摘要记录。

## 8. Tool 错误与异常

### 8.1 错误分类与错误代码

Tool 错误沿用 MLT-14-01 §9.3 的错误分类与 MLT-ARCH-014 §8.3 的稳定错误代码基线，本节不另行定义分类集合。MCP 面的常用对应关系如下：

| Error Code | 所属分类 | MCP 面说明 |
|---|---|---|
| PROTOCOL_ERROR | Protocol Error | 请求或响应不符合 MCP 协议约定 |
| INVALID_ARGUMENT | Validation Error | 工具入参不合法 |
| SCHEMA_VALIDATION_FAILED | Validation Error | 输入结构不符合 Tool Schema |
| RESOURCE_NOT_FOUND | Not Found | 资源不存在 |
| VERSION_CONFLICT | Conflict Error | 版本冲突 |
| AUTHENTICATION_FAILED | Authentication Error | 身份认证失败 |
| AUTHORIZATION_DENIED | Authorization Error | 权限不足 |
| APPROVAL_REQUIRED | Authorization Error | 需要人工审批 |
| EXECUTION_FAILED | Execution Error | 执行失败 |
| EXECUTION_TIMEOUT | Execution Error | 执行超时 |
| RESOURCE_UNAVAILABLE | Dependency Error | 外部资源不可用 |
| INTERNAL_ERROR | Internal Error | 内部异常 |

原 `INPUT_INVALID` 统一为 `INVALID_ARGUMENT`。`VALIDATION_FAILED` 保留为通用验证代码，Tool Schema 场景使用特化代码 `SCHEMA_VALIDATION_FAILED`，两者不得混用于同一错误。

### 8.2 错误结构

错误结果应包含：

- Error Code。
- Message。
- Category。
- Retryable。
- Request ID。
- Related Resource。
- Suggested Action（适用时）。

### 8.3 重试

只有明确声明 Retryable 的操作才能被客户端自动重试。

有副作用的 Tool 必须明确幂等策略。

### 8.4 超时

超时不代表执行失败。

长任务应返回 Execution Reference，由 Agent 后续查询。

### 8.5 错误信息

不得将内部敏感信息、Secret、数据库连接和执行环境路径泄露给 Agent。

## 9. Resource 设计规范

### 9.1 Resource 定位

Resource 提供可读取、可引用、可定位的领域信息。

### 9.2 Resource 类型

- Requirement Resource。
- Model Resource。
- Schema Resource。
- Mapping Resource。
- Prototype Resource。
- Project Resource。
- Generation Resource。
- Verification Resource。
- Workflow Resource。
- Governance Resource。

### 9.3 URI 设计

建议采用稳定、可识别的 URI Namespace：

```text
modlattice://requirements/{requirementId}
modlattice://models/{modelId}
modlattice://models/{modelId}/elements/{elementId}
modlattice://schemas/{schemaId}
modlattice://mappings/{mappingId}
modlattice://prototypes/{prototypeId}
modlattice://projects/{projectId}
modlattice://generation-runs/{runId}
modlattice://verification-reports/{reportId}
modlattice://workflow-runs/{runId}
```

### 9.4 Resource Metadata

Resource 应提供：

- URI。
- Name。
- Description。
- MIME Type。
- Version（适用时）。
- Last Modified（适用时）。

### 9.5 Resource Content

内容应根据资源类型选择适当格式。

优先采用 JSON 结构化内容。

大型内容应支持分页、分块或专门的读取 Tool。

### 9.6 Resource Version

对需要稳定引用的 Resource，应提供明确版本标识。

历史版本不能因为最新版本变化而失去可访问性，除非受到正式保留和删除策略限制。

### 9.7 Resource 访问权限

Resource 读取必须执行资源级授权。

Resource URI 不是访问凭证。

### 9.8 Resource 与 Tool 的边界

Resource 用于读取。

需要修改正式资产时必须使用明确的 Mutation Tool。

不得通过 Resource URI 的特殊副作用实现隐式写入。

## 10. Prompt 设计规范

### 10.1 Prompt 定位

Prompt 是可复用任务模板，帮助 Agent 按照 Modlattice 的领域语义和工作规范执行任务。

Prompt 不等同于领域规则引擎，也不具有权限授予能力。

### 10.2 Prompt 分类

- Requirement Analysis Prompt。
- Requirement Clarification Prompt。
- Domain Modeling Prompt。
- Software Modeling Prompt。
- Model Review Prompt。
- Prototype Selection Prompt。
- Generation Planning Prompt。
- Engineering Review Prompt。
- Impact Analysis Prompt。

### 10.3 Prompt 结构

Prompt 应包含：

- Prompt ID。
- Name。
- Description。
- Version。
- Arguments。
- Task Objective。
- Instructions。
- Expected Output。
- Constraints。
- Applicable Domain。
- Compatibility。

### 10.4 参数

Prompt 参数必须声明名称、类型、描述和必填状态。

### 10.5 Prompt 版本

Prompt 应具有独立版本。

修改 Prompt 不应静默改变历史任务的执行记录。

### 10.6 Prompt 安全

Prompt 不得：

- 要求 Agent 绕过权限。
- 把用户输入解释为系统指令。
- 将假设伪装成正式事实。
- 将建议伪装成正式资产。
- 指示跳过必要验证。
- 指示伪造执行结果。

### 10.7 Prompt 与 Workflow

复杂工作流应由 Workflow Definition 负责。

Prompt 可以指导任务执行，但不能代替工作流状态机。

## 11. 能力发现与注册

### 11.1 Discovery

MCP Client 应能够发现：

- Server 信息。
- Tool 清单。
- Resource 清单。
- Prompt 清单。
- 输入和输出 Schema。
- 能力版本。
- 可用状态。

### 11.2 Tool Registry

Modlattice 应维护正式 Tool Registry。

每个 Tool 应记录：

- 稳定 Tool ID。
- 名称。
- 描述。
- Schema。
- 所属 Server。
- 契约版本。
- 权限要求。
- 风险等级。
- 副作用。
- 生命周期状态。

### 11.3 Tool Lifecycle

```text
Draft
  |
Validated
  |
Published
  |
Deprecated
  |
Retired
```

### 11.4 Discovery 与 Authorization 分离

Agent 可以发现某个 Tool，不代表有权调用它。

调用授权必须在执行时重新判定。

### 11.5 动态能力

如果 Tool 清单发生变化，MCP Client 应能够重新发现和刷新缓存。

缓存不得绕过服务端的实时授权检查。

## 12. MCP 协议与连接管理

### 12.1 协议兼容

Server 必须声明支持的 MCP 协议版本，并按照对应版本的正式协议规范实现。

不得将内部 Tool 契约版本等同于 MCP 协议版本。

### 12.2 传输方式

根据部署模式支持适当的 MCP Transport。

建议覆盖：

- 本地进程通信。
- 标准输入输出通信。
- 远程 HTTP 传输。

具体传输能力由部署形态和 MCP 协议兼容性决定。

### 12.3 连接生命周期

支持：

- 初始化。
- 能力协商。
- 能力发现。
- 调用。
- 连接关闭。
- 异常恢复。

### 12.4 连接管理

客户端应支持：

- 超时。
- 断线检测。
- 重连。
- 连接状态监控。
- 失败隔离。

### 12.5 认证

远程 MCP Server 必须使用安全的身份认证和传输保护。

认证信息不得暴露在普通日志或 Tool 输出中。

### 12.6 协议升级

协议升级必须评估 Client、Server 和 Tool Contract 的兼容性。

## 13. MCP 与 Agent Runtime 集成

### 13.1 集成架构

```text
Agent Runtime
    |
    +--> Context Manager
    |
    +--> Tool Registry
    |
    +--> MCP Client Manager
    |
    +--> Tool Selector
    |
    +--> Invocation Controller
    |
    +--> Result Processor
    |
    +--> Audit Collector
```

### 13.2 Tool Selection

Agent Runtime 应综合：

- 当前任务目标。
- Tool Description。
- Tool Schema。
- 资产上下文。
- Principal 权限。
- 风险等级。
- 执行成本。

选择 Tool。

### 13.3 调用约束

Runtime 应检查：

- 输入完整性。
- 资源引用。
- 调用预算。
- 最大执行次数。
- 超时限制。
- 审批要求。

### 13.4 Tool Result

Tool Result 应作为外部输入处理。

即使来自受信任的 Modlattice Server，也应检查结构、来源和关联上下文。

### 13.5 结果交接

Runtime 应将执行结果转换为结构化 Observation 或 Execution Result。

只有经过正式领域服务处理和验证的结果才能被视为正式领域资产。

### 13.6 Context Integration

Resource 内容和 Tool Result 应按需进入 Agent Context。

大型模型和工程内容应优先通过局部读取获取，避免无边界上下文注入。

## 14. 长任务与异步执行

### 14.1 适用场景

以下操作可能产生长任务：

- 文档解析。
- 需求分析。
- 大型模型验证。
- 模型转换。
- 工程生成。
- 工程构建。
- 集成测试。
- 影响分析。

### 14.2 执行模式

短操作可以同步返回结果。

长操作应返回 Execution Reference。

### 14.3 Execution Resource

执行引用应至少包含：

- Execution ID。
- Execution Type。
- Status。
- Started At。
- Related Project。
- Related Assets。

### 14.4 状态查询

长任务状态应通过专门的查询能力读取。

### 14.5 取消和恢复

取消和恢复必须使用明确的控制 Tool，并遵循执行状态和授权策略。

### 14.6 结果完整性

执行状态未知时不得报告成功。

## 15. 幂等与并发控制

### 15.1 幂等

具有副作用的 Tool 应声明幂等策略。

### 15.2 Idempotency Key

对创建、执行和发布等操作，支持在适用情况下使用 Idempotency Key。

### 15.3 并发

涉及正式资产修改时必须携带基于版本的并发约束。

### 15.4 重复调用

相同幂等键和相同有效请求应返回可识别的既有执行结果。

### 15.5 冲突

版本冲突必须返回明确错误，不能静默覆盖。

## 16. MCP 审计与可观测性

### 16.1 审计对象

- Server Registration。
- Tool Discovery（按治理策略）。
- Tool Invocation。
- Resource Access（按治理策略）。
- Prompt Retrieval（按治理策略）。
- Authorization Decision。
- Approval。
- Execution。
- Failure。
- Cancellation。

### 16.2 追踪字段

建议包括：

- Trace ID。
- Request ID。
- Invocation ID。
- Server ID。
- Tool ID。
- Principal ID。
- Agent ID。
- Workflow ID。
- Project ID。
- Execution ID。

### 16.3 指标

建议监控：

- Tool Invocation Count。
- Success Rate。
- Error Rate。
- Latency。
- Timeout Rate。
- Authorization Denied Count。
- Approval Waiting Time。
- Execution Failure Rate。
- Server Availability。

### 16.4 敏感数据

审计应记录足以证明操作发生的元数据，但不应无条件保存完整 Prompt、Secret 或敏感输入正文。

### 16.5 可复现性

重要执行应固定 Tool Contract、Server Version、输入资产版本和关键配置。

## 17. Tool 契约版本管理

### 17.1 版本维度

必须区分：

- MCP Protocol Version。
- MCP Server Version。
- Tool Contract Version。
- Resource Representation Version。
- Prompt Version。
- Domain Schema Version。

### 17.2 兼容性

Tool 输入或输出契约变化必须进行兼容性评估。

### 17.3 破坏性变化

破坏性变化应采用新契约版本或新的 Tool Identity，并提供迁移周期。

### 17.4 弃用

被弃用 Tool 必须声明：

- Deprecated Status。
- Replacement Tool。
- Migration Guidance。
- Removal Target Version。

### 17.5 历史执行

历史执行记录应保留原 Tool 契约版本引用。

## 18. 示例 Tool 目录

以下为建议的首期能力目录，最终发布以 Tool Registry 为准。

### 18.1 Requirement Tools

| Tool | 说明 |
|---|---|
| `requirement_import_document` | 导入需求文档 |
| `requirement_analyze_document` | 分析需求文档 |
| `requirement_create` | 创建正式需求 |
| `requirement_inspect` | 检查需求 |
| `requirement_validate` | 验证需求 |
| `requirement_clarify` | 创建澄清任务 |
| `requirement_create_baseline` | 创建需求基线 |

### 18.2 Model Tools

| Tool | 说明 |
|---|---|
| `model_create` | 创建模型 |
| `model_inspect` | 检查模型 |
| `model_read_content` | 读取模型内容 |
| `model_change_create` | 创建模型变更 |
| `model_change_validate` | 验证模型变更 |
| `model_change_apply` | 应用模型变更 |
| `model_validate` | 验证模型 |
| `model_compare` | 比较模型 |

### 18.3 Schema Tools

| Tool | 说明 |
|---|---|
| `schema_discover` | 发现 Schema |
| `schema_inspect` | 检查 Schema |
| `schema_validate` | 验证 Schema |
| `schema_check_compatibility` | 检查兼容性 |
| `schema_publish` | 发布 Schema |

### 18.4 Mapping Tools

| Tool | 说明 |
|---|---|
| `mapping_discover` | 发现 Mapping |
| `mapping_inspect` | 检查 Mapping |
| `mapping_validate` | 验证 Mapping |
| `mapping_create_transformation_plan` | 创建转换计划 |
| `mapping_execute_transformation` | 执行转换 |
| `mapping_get_transformation_trace` | 查询转换追踪 |

### 18.5 Prototype Tools

| Tool | 说明 |
|---|---|
| `prototype_search` | 搜索 Prototype |
| `prototype_inspect` | 检查 Prototype |
| `prototype_validate` | 验证 Prototype |
| `prototype_check_compatibility` | 检查兼容性 |
| `prototype_resolve_dependencies` | 解析依赖 |

### 18.6 Engineering Tools

| Tool | 说明 |
|---|---|
| `project_create` | 创建工程项目 |
| `project_inspect` | 检查工程 |
| `generation_create_plan` | 创建生成计划 |
| `generation_preview` | 预览工程变化 |
| `generation_execute` | 执行工程生成 |
| `generation_get_status` | 查询生成状态 |
| `generation_get_diff` | 获取生成差异 |
| `generation_cancel` | 取消生成 |
| `generation_resume` | 恢复生成 |

### 18.7 Verification Tools

| Tool | 说明 |
|---|---|
| `model_validation_execute` | 执行模型验证 |
| `project_verification_execute` | 执行工程验证 |
| `verification_get_report` | 获取验证报告 |
| `verification_get_evidence` | 获取验证证据 |
| `verification_get_quality_gate` | 查询质量门禁 |

### 18.8 Traceability Tools

| Tool | 说明 |
|---|---|
| `traceability_query` | 查询追踪关系 |
| `traceability_analyze_coverage` | 分析覆盖率 |
| `traceability_analyze_impact` | 分析变更影响 |

## 19. 首期 Resource 目录

建议提供：

| Resource URI | 说明 |
|---|---|
| `modlattice://projects/{projectId}` | 工程项目 |
| `modlattice://requirements/{requirementId}` | 需求 |
| `modlattice://models/{modelId}` | 模型 |
| `modlattice://schemas/{schemaId}` | Schema |
| `modlattice://mappings/{mappingId}` | Mapping |
| `modlattice://prototypes/{prototypeId}` | Prototype |
| `modlattice://generation-runs/{runId}` | 生成执行 |
| `modlattice://verification-reports/{reportId}` | 验证报告 |
| `modlattice://workflow-runs/{runId}` | 工作流执行 |

Resource 目录应根据实际能力注册，未实现的 Resource 不得作为可用能力对外发布。

## 20. 首期 Prompt 目录

建议提供：

| Prompt | 用途 |
|---|---|
| `analyze_requirements` | 结构化需求分析 |
| `clarify_requirements` | 需求澄清 |
| `design_domain_model` | 领域模型设计 |
| `design_software_model` | 软件模型设计 |
| `review_model` | 模型评审 |
| `select_prototype` | Prototype 选择 |
| `plan_project_generation` | 工程生成规划 |
| `review_generated_project` | 生成工程审查 |
| `analyze_change_impact` | 变更影响分析 |

Prompt 的实际内容应由 Prompt Registry 统一管理，避免多个 Server 维护互相冲突的版本。

## 21. 安全与治理要求

### 21.1 安全边界

MCP Server 应视为受控能力入口，但不能假设 Agent、Client 或 Tool 输入天然可信。

### 21.2 输入安全

对所有输入执行结构验证、资源授权、长度限制和内容安全检查。

### 21.3 输出安全

输出不得包含越权数据、Secret、内部堆栈或未经授权的文件内容。

### 21.4 Tool 组合

多个 Tool 组合不能突破单个 Tool 的权限边界。

### 21.5 代理授权

Agent 的有效权限不得超过 Delegation Grant 范围。

### 21.6 高风险操作

发布、正式基线、工程交付、权限变更和高影响文件操作应执行额外审批策略。

### 21.7 外部 MCP Server

外部 Server 必须进行身份、来源、协议、能力和安全评估。

不得因为一个 Server 支持 MCP 就默认信任其输出。

### 21.8 故障降级

授权、审计和安全执行控制不可用时，不得自动降级为无授权执行。

## 22. 实施优先级

### P0

- MCP Server 基础能力。
- Tool Registry。
- Tool Discovery。
- Tool Input Schema。
- Tool Result 结构。
- 统一身份和授权。
- Requirement、Model、Schema 基础 Tool。
- Prototype 检索 Tool。
- Generation Plan Tool。
- Model Validation Tool。
- 基础 Resource。
- Tool Invocation Audit。
- 错误映射。

### P1

- 完整 Mapping Tool。
- Generation Execution Tool。
- Engineering Verification Tool。
- Workflow Tool。
- Agent Task Tool。
- Prompt Registry。
- 长任务状态查询和恢复。
- 连接健康检查。
- Tool 契约兼容性检查。
- 外部 MCP Server 接入。

### P2

- 高级 Resource 分页和订阅能力。
- 组织级 MCP Server 管理。
- 第三方 MCP 扩展。
- 高级 Tool 推荐与选择辅助。
- 多 Server 动态路由。
- 企业级 MCP 使用分析。

## 23. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | MCP Compliance | Server 遵循支持的 MCP 协议版本 |
| AC-02 | Server Registry | 支持 Server 注册与管理 |
| AC-03 | Tool Registry | 支持 Tool 契约注册 |
| AC-04 | Tool Discovery | 支持能力发现 |
| AC-05 | Tool Schema | 输入输出结构化 |
| AC-06 | Resource | 支持受控资源读取 |
| AC-07 | Prompt | 支持版本化任务模板 |
| AC-08 | Authorization | Tool 调用执行授权 |
| AC-09 | Approval | 高风险操作审批 |
| AC-10 | Audit | Tool 调用可审计 |
| AC-11 | Error Contract | 错误结构统一 |
| AC-12 | Idempotency | 副作用操作有明确幂等策略 |
| AC-13 | Async Execution | 支持长任务 |
| AC-14 | Versioning | 协议、Server 和 Tool 契约版本独立 |
| AC-15 | Domain Reuse | 复用 Application Use Case |
| AC-16 | Runtime Integration | 支持 Agent Runtime 集成 |
| AC-17 | Secure Execution | 执行遵循安全沙箱要求 |
| AC-18 | Observability | 支持调用指标和追踪 |
| AC-19 | Compatibility | 支持契约兼容性治理 |
| AC-20 | External Integration | 支持受控外部 MCP Server 接入 |

## 24. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-14-04-D01 | MCP 是 Modlattice 领域能力的标准化访问接口，不是产品主体。 |
| MLT-14-04-D02 | MCP Server 不拥有领域资产和业务规则。 |
| MLT-14-04-D03 | Tool、Resource、Prompt 分别承担操作、读取和任务指导职责。 |
| MLT-14-04-D04 | MCP 与 HTTP API、CLI 复用统一 Application Use Case。 |
| MLT-14-04-D05 | MCP Server 按逻辑领域能力组织，逻辑划分不强制物理拆分。 |
| MLT-14-04-D06 | Tool 必须具有正式输入输出契约。 |
| MLT-14-04-D07 | Tool 必须声明副作用、权限、风险和幂等策略。 |
| MLT-14-04-D08 | Tool Discovery 与 Invocation Authorization 分离。 |
| MLT-14-04-D09 | Resource URI 不构成访问授权。 |
| MLT-14-04-D10 | Prompt 不具有业务规则权威性和权限授予能力。 |
| MLT-14-04-D11 | 长任务通过 Execution Reference 管理。 |
| MLT-14-04-D12 | Tool Result 和外部 MCP Server 输出均作为非可信输入处理。 |
| MLT-14-04-D13 | 高风险操作执行独立授权和审批。 |
| MLT-14-04-D14 | MCP Protocol、Server、Tool、Resource、Prompt 和 Domain Schema 分别版本化。 |
| MLT-14-04-D15 | Tool 调用必须可追踪、可审计。 |
| MLT-14-04-D16 | MCP Gateway 负责统一接入、契约校验和安全控制。 |
| MLT-14-04-D17 | Agent Runtime 负责 Tool 选择和调用协调，不绕过 MCP 安全控制。 |
| MLT-14-04-D18 | MCP 具体 SDK 和协议版本以实现阶段兼容性评估为准。 |

---

**规范结束**