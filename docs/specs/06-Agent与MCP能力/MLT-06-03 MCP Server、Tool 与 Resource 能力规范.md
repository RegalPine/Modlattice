# MLT-06-03 MCP Server、Tool 与 Resource 能力规范

- **规范编号**：MLT-06-03
- **规范名称**：MCP Server、Tool 与 Resource 能力规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 通过 Model Context Protocol（MCP）向 AI Agent 提供领域能力的接口标准。

核心目标：

1. 建立 Modlattice MCP Server 能力架构。
2. 规范 MCP Server 的职责和边界。
3. 定义 Tool、Resource 和 Prompt 的使用原则。
4. 建立统一的输入输出 Schema。
5. 支持模型、需求、Prototype 和工程资产的标准化访问。
6. 建立错误处理、权限检查和审计机制。
7. 保证 MCP 接口可发现、可组合、可扩展和可兼容。

## 2. MCP 在 Modlattice 中的定位

### 2.1 基本定位

MCP 是 Modlattice 对外提供 Agent 能力的标准化访问协议。

它负责将平台领域能力暴露给 Agent，不负责定义或取代平台领域模型。

### 2.2 职责边界

| 层次 | 职责 |
|---|---|
| Agent | 理解目标、规划任务、调用能力 |
| MCP Client | 建立协议连接和调用请求 |
| MCP Server | 暴露领域能力接口 |
| Application Service | 编排领域用例 |
| Domain Service | 执行业务规则 |
| Repository | 管理领域资产持久化 |
| Modlattice Platform | 管理正式资产、版本、权限和治理 |

### 2.3 核心原则

- MCP 不直接承载核心业务规则。
- Tool 不应成为任意数据库操作入口。
- Resource 不应暴露未经授权的内部数据。
- Agent 不得通过 MCP 绕过平台权限控制。
- MCP 接口必须具有稳定语义和明确输入输出。
- MCP 调用必须能够关联工作流和任务。

## 3. MCP Server 架构

### 3.1 Server 定义

MCP Server 是一组面向特定领域能力的协议服务集合。

它负责：

- 协议连接管理。
- 能力注册与发现。
- Tool 调用分发。
- Resource 读取。
- Prompt 提供。
- 身份和权限上下文传递。
- 调用结果标准化。
- 错误映射。
- 审计信息关联。

### 3.2 Server 划分原则

MCP Server 应围绕领域边界划分，而不是机械地按照每个 Tool 单独建立 Server。

建议采用逻辑能力域划分：

| Server | 主要职责 |
|---|---|
| Requirement Server | 需求管理和需求分析 |
| Model Server | 模型创建、查询和修改 |
| Schema Server | Schema 发现、检查和验证 |
| Mapping Server | 需求与模型映射 |
| Prototype Server | Prototype 查询和管理 |
| Engineering Server | 工程生成和工程管理 |
| Verification Server | 模型及工程验证 |
| Governance Server | 权限、审批和审计能力 |

### 3.3 部署模式

支持：

- Embedded Server。
- Local Process Server。
- Remote Server。
- Gateway Aggregation。

逻辑 Server 与物理部署单元可以分离。

MVP 可以先采用少量 Server 实现多个逻辑能力域，不要求一开始就部署八个独立服务。

### 3.4 Server 版本

每个 Server 应具有：

- Server Name。
- Server Version。
- Protocol Compatibility。
- Capability Version。
- Authentication Requirements。
- Supported Transports。

Server 版本与具体 Tool 的业务语义版本应分别管理。

## 4. MCP 协议能力

### 4.1 Tools

Tool 用于执行具有明确业务语义的操作。

典型能力：

- 创建需求。
- 分析需求。
- 创建模型。
- 更新模型。
- 验证模型。
- 查询 Prototype。
- 创建生成计划。
- 生成工程。
- 验证工程。

Tool 应表达领域操作，而不是简单暴露底层数据库或文件系统接口。

### 4.2 Resources

Resource 用于向 Agent 提供可读取的上下文和信息。

典型资源：

- Requirement。
- Model。
- Model Schema。
- Prototype Manifest。
- Mapping Definition。
- Generation Report。
- Verification Report。
- Project Metadata。

Resource 应支持稳定 URI、内容类型和访问权限管理。

### 4.3 Prompts

Prompt 用于提供可复用的任务指引或上下文模板。

典型用途：

- 需求分析指导。
- 领域建模指导。
- 模型审查指导。
- Prototype 选择指导。
- 工程验证指导。

Prompt 不是业务规则执行器，也不能替代 Schema 和验证器。

### 4.4 能力发现

Agent 应能够发现：

- Server 信息。
- Tool 名称和描述。
- Tool 输入 Schema。
- Resource URI 模板。
- Resource MIME Type。
- Prompt 参数。

能力发现结果必须能够反映当前实际可用能力。

## 5. Tool 设计规范

### 5.1 Tool 基本结构

每个 Tool 必须具有：

- Tool Name。
- Description。
- Input Schema。
- Output Contract。
- Required Permissions。
- Side Effect Classification。
- Error Contract。
- Version Policy。

### 5.2 命名规范

使用领域动作语义命名。

推荐：

- `create_requirement`
- `analyze_requirement`
- `validate_model`
- `get_model`
- `create_model`
- `generate_project`
- `verify_project`

命名采用 `snake_case`。

避免：

- `do_action`
- `process_data`
- `execute_command`
- `run_sql`
- `update_record`

### 5.3 Tool 职责粒度

一个 Tool 应对应一个清晰的业务操作或查询能力。

不应：

- 将完整端到端工作流塞入单个无边界 Tool。
- 将简单字段修改拆成大量低价值 Tool。
- 通过万能 Tool 接收任意自然语言指令执行所有业务操作。

复杂操作应由工作流或 Application Service 编排。

### 5.4 读取与写入

建议区分：

- Read Tool。
- Analysis Tool。
- Mutation Tool。
- Execution Tool。
- Approval Tool。

工具描述应明确是否产生副作用。

### 5.5 破坏性操作

删除、覆盖、发布和正式工程生成等操作应明确风险等级。

高风险操作必须支持权限校验、授权和必要确认。

## 6. Tool 输入 Schema

### 6.1 基本要求

Tool 输入必须采用机器可验证的结构化 Schema。

至少明确：

- 字段名称。
- 字段类型。
- 必填属性。
- 默认值。
- 枚举范围。
- 格式约束。
- 字段说明。

### 6.2 输入原则

- 不接受含义模糊的万能字符串作为主要业务输入。
- 不重复要求 Agent 提交平台已经掌握的信息。
- 对大型模型采用引用和局部更新。
- 对正式资产操作必须明确身份和版本。
- 对可选参数提供明确默认语义。

### 6.3 版本绑定

涉及正式资产的操作应支持：

- Object ID。
- Version ID。
- Revision ID。
- Baseline ID。

需要修改时必须明确操作目标和并发控制策略。

### 6.4 示例

```json
{
  "model_id": "model-123",
  "expected_revision": "revision-008",
  "change_set": {
    "operation": "update_element",
    "element_id": "element-001"
  }
}
```

示例仅表达接口结构，不构成实际 ID 格式冻结。

## 7. Tool 输出规范

### 7.1 基本结构

输出应包含：

- Status。
- Result。
- References。
- Warnings。
- Errors。
- Execution Metadata。

### 7.2 结果类型

- Success。
- Partial Success。
- Accepted。
- Rejected。
- Failed。

异步任务应区分请求已接受和任务已经完成。

### 7.3 资产引用

正式资产应通过稳定引用返回：

- Asset ID。
- Asset Type。
- Version。
- Revision。
- URI。

不应仅返回大段自然语言作为唯一结果。

### 7.4 大型结果

对于大型模型、报告和工程结果，应返回摘要及资源引用。

支持分页、过滤和局部读取，避免一次性向 Agent 返回全部内容。

## 8. Resource 设计规范

### 8.1 Resource URI

Resource URI 应具有稳定、可识别的领域语义。

示例：

```text
modlattice://requirements/{requirementId}
modlattice://models/{modelId}
modlattice://schemas/{schemaId}/{version}
modlattice://prototypes/{prototypeId}/{version}
modlattice://projects/{projectId}
```

以上 URI 为建议格式，正式 URI 命名空间应在接口实现阶段统一冻结。

### 8.2 Resource 内容

应支持：

- JSON。
- Markdown。
- 纯文本。
- 必要的二进制资源。

结构化领域资产优先使用 JSON。

### 8.3 Resource 访问

Resource 读取必须检查：

- 调用主体。
- 项目权限。
- 资产权限。
- 版本可见性。
- 数据敏感级别。

### 8.4 Resource 与 Tool 区别

Resource 负责读取和提供上下文。

Tool 负责执行操作。

不能因为某个操作可以通过 URI 表达，就将其伪装成 Resource 读取。

## 9. Prompt 设计规范

### 9.1 Prompt 定位

Prompt 是面向 Agent 的可复用指导模板。

### 9.2 Prompt 分类

- Requirement Analysis Prompt。
- Domain Modeling Prompt。
- Software Modeling Prompt。
- Model Review Prompt。
- Prototype Selection Prompt。
- Engineering Verification Prompt。

### 9.3 Prompt 约束

Prompt 必须说明：

- 任务目标。
- 输入要求。
- 输出要求。
- 约束条件。
- 不确定性处理。
- 工具使用建议。

Prompt 不应包含无法验证的正式业务规则。

### 9.4 Prompt 版本

Prompt 必须支持版本管理。

工作流执行时应记录使用的 Prompt 版本，以便复现分析过程。

## 10. 错误处理规范

### 10.1 错误分类

Agent Tool 调用的错误分类沿用 MLT-14-01 §9.3，错误代码沿用 MLT-14-04 §8.1，本节不再维护独立的分类列表。此前使用的写法与统一口径的对应关系如下：

| 原有写法 | Error Code | 所属分类 |
|---|---|---|
| Invalid Input | INVALID_ARGUMENT | Validation Error |
| Schema Violation | SCHEMA_VALIDATION_FAILED | Validation Error |
| Resource Not Found | RESOURCE_NOT_FOUND | Not Found |
| Version Conflict | VERSION_CONFLICT | Conflict Error |
| Permission Denied | AUTHORIZATION_DENIED | Authorization Error |
| Business Rule Violation | BUSINESS_RULE_VIOLATION | Validation Error |
| Dependency Not Satisfied | DEPENDENCY_NOT_SATISFIED | Dependency Error |
| Execution Failed | EXECUTION_FAILED | Execution Error |
| Resource Exhausted | RESOURCE_LIMIT_EXCEEDED | Rate Limit |
| Internal Error | INTERNAL_ERROR | Internal Error |

其中 `BUSINESS_RULE_VIOLATION` 与 `DEPENDENCY_NOT_SATISFIED` 已登记入 MLT-ARCH-014 §8.3 的统一错误代码基线。

### 10.2 错误结构

应尽可能提供：

- Error Code。
- Error Message。
- Error Category。
- Target Reference。
- Retryable。
- Suggested Action。
- Correlation ID。

### 10.3 错误语义

错误信息应区分：

- 请求格式错误。
- 业务规则拒绝。
- 权限拒绝。
- 版本冲突。
- 执行过程失败。

不得将业务拒绝统一包装为技术异常。

### 10.4 重试规则

只有明确标记为可重试的错误才允许自动重试。

涉及写入的 Tool 必须考虑幂等性。

## 11. 权限与安全

### 11.1 身份识别

每次 MCP 请求都应具有可信的调用主体身份。

不得仅凭 Agent 自报的身份字段授予权限。

### 11.2 权限检查

检查维度包括：

- Principal。
- Project。
- Resource。
- Operation。
- Scope。
- Risk Level。

### 11.3 最小权限

Tool 只应暴露完成任务所需的最小能力。

### 11.4 敏感数据

Resource 和 Tool 输出应遵守数据访问策略。

不得将内部凭据、密钥或其他敏感数据无条件暴露给 Agent。

### 11.5 高风险操作

以下操作应采用更严格的授权机制：

- 删除正式资产。
- 发布 Schema。
- 发布 Prototype。
- 创建正式基线。
- 执行正式工程生成。
- 覆盖已有工程。
- 发布或部署工程。

具体审批等级由 MLT-06-05 定义。

## 12. MCP 调用上下文与追踪

### 12.1 调用上下文

建议关联：

- Principal ID。
- Agent ID。
- Workflow ID。
- Task ID。
- Project ID。
- Correlation ID。
- Trace ID。

### 12.2 调用记录

每次调用应记录：

- Tool Name。
- Tool Version。
- Input Metadata。
- Output Status。
- Execution Duration。
- Error Information。
- Side Effect Information。

### 12.3 数据最小化

审计日志不应无条件复制完整敏感输入和输出。

可以采用摘要、引用和受控存储方式。

### 12.4 链路追踪

支持从用户目标追踪到：

`Workflow → Agent Task → MCP Call → Domain Operation → Asset Change`

## 13. 能力版本与兼容性

### 13.1 版本层次

分别管理：

- MCP Protocol Version。
- Server Version。
- Tool Contract Version。
- Domain Schema Version。

四者不得混为一体。

### 13.2 兼容性原则

- 增加可选输入字段原则上保持兼容。
- 修改必填字段需要明确版本策略。
- 改变 Tool 业务语义必须视为兼容性变更。
- 删除 Tool 必须提供弃用周期。
- 资源 URI 语义变化必须明确迁移策略。

### 13.3 弃用管理

Tool 或 Resource 弃用应提供：

- Deprecated 标记。
- 替代能力。
- 迁移说明。
- 计划移除版本。

### 13.4 能力发现一致性

Server 声明的能力必须与实际可调用能力一致。

不得发布无法执行或未实现的 Tool。

## 14. 推荐领域 Tool 目录

### 14.1 Requirement Tools

- `create_requirement`
- `get_requirement`
- `update_requirement`
- `analyze_requirement`
- `evaluate_requirement_readiness`
- `create_requirement_baseline`

### 14.2 Model Tools

- `create_model`
- `get_model`
- `update_model`
- `search_model`
- `compare_model_versions`
- `validate_model`

### 14.3 Schema Tools

- `discover_schema`
- `get_schema`
- `validate_schema`
- `inspect_schema_compatibility`

### 14.4 Mapping Tools

- `create_model_mapping`
- `get_model_mapping`
- `analyze_mapping`
- `validate_mapping`

### 14.5 Prototype Tools

- `discover_prototypes`
- `get_prototype`
- `validate_prototype`
- `analyze_prototype_compatibility`

### 14.6 Engineering Tools

- `create_generation_plan`
- `generate_project`
- `get_generation_status`
- `compare_generated_project`
- `build_project`

### 14.7 Verification Tools

- `verify_model`
- `verify_project`
- `get_verification_report`

具体 Tool 集合应由领域需求驱动，不要求首期全部实现。

## 15. MVP 实施范围

首期必须支持：

- MCP Server 基础能力。
- Tool 注册与发现。
- Resource 读取。
- Prompt 提供。
- 结构化输入输出 Schema。
- 统一错误结构。
- 身份和权限上下文。
- 基本调用审计。
- 资产版本引用。
- 幂等和重试约束。
- Tool 版本管理。

暂缓：

- 大规模 Server 动态编排。
- 跨组织 Tool 市场。
- 复杂远程能力代理网络。
- 自动化第三方 Server 信任评估平台。

## 16. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Server 架构 | MCP Server 具有明确领域边界 |
| AC-02 | Tool 发现 | Agent 能发现 Tool 及输入 Schema |
| AC-03 | Tool 调用 | 支持结构化领域操作 |
| AC-04 | Resource | 支持受控资产读取 |
| AC-05 | Prompt | 支持版本化 Prompt |
| AC-06 | 输入验证 | Tool 输入经过 Schema 验证 |
| AC-07 | 输出契约 | 返回结构化结果和资产引用 |
| AC-08 | 错误处理 | 具有统一错误语义 |
| AC-09 | 权限控制 | 每次调用执行身份和权限检查 |
| AC-10 | 版本管理 | 支持 Server 和 Tool 兼容性管理 |
| AC-11 | 审计追踪 | 能关联工作流、任务和调用记录 |
| AC-12 | 幂等控制 | 写入和执行操作具有重复调用保护 |

## 17. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-03-D01 | MCP 是 Modlattice 领域能力的标准化访问接口。 |
| MLT-06-03-D02 | MCP 不替代领域服务和业务规则。 |
| MLT-06-03-D03 | MCP Server 按逻辑领域能力组织。 |
| MLT-06-03-D04 | Tool 表达明确的领域操作。 |
| MLT-06-03-D05 | Resource 用于受控读取正式资产。 |
| MLT-06-03-D06 | Prompt 仅提供可复用任务指导。 |
| MLT-06-03-D07 | Tool 输入和输出必须具有结构化契约。 |
| MLT-06-03-D08 | 正式资产操作必须支持身份和版本引用。 |
| MLT-06-03-D09 | MCP 调用必须执行权限检查和审计。 |
| MLT-06-03-D10 | 协议版本、Server 版本、Tool 契约版本和领域 Schema 版本独立管理。 |

---

**规范结束**