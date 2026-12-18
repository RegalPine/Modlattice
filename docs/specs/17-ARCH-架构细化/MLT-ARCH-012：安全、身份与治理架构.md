# MLT-ARCH-012：安全、身份与治理架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-012  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范  
**基线遗留承接：** CONS-008（定义见 MLT-BASE-05 §13 / 优先级见 MLT-BASE-06 §13.2）  

---

## 1. 设计目标

本规范定义 Modlattice 的统一安全、身份、权限和治理架构，确保用户、AI Agent、MCP Client、CLI、REST API 以及内部服务在访问模型资产和执行工程操作时，具备明确的身份、授权边界和审计能力。

Modlattice 是 AI 原生模型驱动软件工程平台。其安全架构不仅需要保护模型仓库和工程 Workspace，还必须控制 Agent 的能力调用、Prototype 执行、工程文件修改以及外部命令运行。

核心安全目标：

1. 建立统一身份与主体模型。
2. 建立统一授权和权限决策机制。
3. 管理 Agent、MCP Client 和外部工具的访问权限。
4. 控制模型、Prototype、Workspace 和工程资产的访问边界。
5. 对生成、同步、删除和命令执行等高风险操作实施治理。
6. 建立统一审计和安全事件记录。
7. 支持 Local Edition 和 Server Edition 的安全模型一致性。

核心原则：

- Identity First：所有受保护操作必须具有明确主体身份。
- Least Privilege：默认只授予完成任务所需的最小权限。
- Explicit Authorization：授权必须有明确策略依据。
- Agent Is Not User：Agent 身份不能自动继承用户的全部权限。
- MCP Is Not Trust Boundary：MCP 协议本身不构成身份或授权机制。
- Human Governed：高风险操作必须保留必要的人类确认机制。
- Defense in Depth：安全控制不能依赖单一检查点。
- Auditable Execution：重要操作必须具备可追踪的审计记录。

## 2. 安全架构范围

### 2.1 保护对象

安全架构需要保护：

| 对象 | 保护目标 |
|---|---|
| User Identity | 用户身份及认证凭据 |
| Agent Identity | Agent 执行主体身份 |
| MCP Client | 外部能力访问主体 |
| Model Repository | 模型资产及历史版本 |
| Schema Registry | 元模型和 Schema |
| Prototype Registry | 工程原型及其执行资源 |
| Project Workspace | 工程文件和目录 |
| Generation Engine | 工程生成执行过程 |
| Execution Records | 执行上下文和历史记录 |
| Evidence Registry | 验证证据和审计材料 |
| Configuration | 系统和项目安全配置 |

### 2.2 安全边界

系统至少存在以下安全边界：

1. 用户与 Modlattice。
2. 外部 Agent 与 MCP Gateway。
3. MCP Gateway 与 Capability Executor。
4. Application Layer 与 Domain Layer。
5. Domain Layer 与 Infrastructure Layer。
6. Generator 与 Prototype 执行环境。
7. Workspace Runtime 与本地文件系统。
8. Modlattice 与外部命令、依赖和服务。

每个边界都必须具有明确的身份传递、权限检查和错误处理机制。

### 2.3 不在首期范围内的内容

P0 不要求：

- 自建完整企业级 IAM 产品。
- 自建通用身份联邦平台。
- 自建完整秘密管理平台。
- 实现复杂零信任网络基础设施。
- 建立独立安全运营中心。
- 为所有外部 Agent 提供统一的 LLM 推理服务。

可以通过标准协议和外部基础设施集成这些能力。

## 3. 总体安全架构

### 3.1 逻辑架构

```text
                  External Actors
                        |
          +-------------+-------------+
          |             |             |
          v             v             v
        User          Agent        MCP Client
          |             |             |
          +-------------+-------------+
                        |
                        v
                 Identity Gateway
                        |
                        v
                 Authentication
                        |
                        v
                 Authorization
                        |
                        v
                Security Policy
                        |
                        v
                 Capability Gateway
                        |
                        v
                Capability Executor
                        |
          +-------------+-------------+
          |             |             |
          v             v             v
       Model         Prototype      Workspace
      Security        Security       Security
          |             |             |
          +-------------+-------------+
                        |
                        v
                 Audit & Governance
                        |
                        v
                 Security Evidence
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Identity Manager | 管理主体身份 |
| Authentication Service | 认证与凭据校验 |
| Authorization Service | 统一授权决策 |
| Policy Engine | 计算权限策略 |
| Security Context Builder | 构建安全上下文 |
| Credential Manager | 管理访问凭据 |
| Agent Security Manager | 管理 Agent 身份和委托权限 |
| MCP Security Adapter | 处理 MCP 接入安全 |
| Execution Guard | 控制高风险执行 |
| Workspace Security Guard | 约束工程文件访问 |
| Audit Service | 记录安全审计 |
| Security Event Handler | 处理安全事件 |

这些组件首期可以作为模块化单体中的内部模块实现。

## 4. 主体身份模型

### 4.1 Principal

Principal 是执行受保护操作的正式主体。

建议结构：

```text
Principal
  principal_id
  principal_type
  display_name
  lifecycle_status
  authentication_method
  created_at
```

主体类型：

- USER。
- AGENT。
- SERVICE。
- MCP_CLIENT。
- SYSTEM。
- CLI_CLIENT。

主体身份必须稳定，不依赖会话 ID 或显示名称。

### 4.2 User Identity

用户是系统中的最终责任主体。

用户可以：

- 创建和管理 Project。
- 创建和修改模型。
- 管理 Prototype。
- 授权 Agent。
- 执行生成和同步。
- 确认高风险操作。
- 查询审计记录。

用户权限必须受到 Project、Workspace 和系统策略的共同约束。

### 4.3 Agent Identity

Agent 是独立执行主体，不等于用户。

Agent 身份至少包括：

```text
AgentIdentity
  agent_id
  principal_id
  owner_user_id
  agent_type
  capability_scope
  lifecycle_status
  credential_ref
```

Agent 需要明确：

- 所属用户或组织。
- 允许访问的 Project。
- 允许调用的 Capability。
- 允许执行的操作类型。
- 授权有效期。
- 是否允许委托其他 Agent。

Agent 不得因为代表某个用户工作，就默认获得该用户全部权限。

### 4.4 MCP Client Identity

MCP Client 是访问 Modlattice MCP Gateway 的外部客户端。

应能够识别：

- Client 身份。
- Client 来源。
- 认证方式。
- 授权范围。
- 所属 Agent 或用户。
- 会话关联信息。

不能仅根据 MCP Tool 名称或请求参数判断客户端是否可信。

### 4.5 Service Identity

内部服务和外部集成组件应具有独立 Service Identity。

禁止所有内部组件共享一个无限制的系统身份。

系统内部调用也应保留原始用户或 Agent 的执行上下文。

## 5. 认证架构

### 5.1 Authentication 与 Authorization

两者必须分离：

- Authentication：确认请求主体是谁。
- Authorization：确认该主体是否可以执行目标操作。

认证成功不意味着拥有全部能力。

### 5.2 Local Edition

Local Edition 首期建议支持：

- 本地用户身份。
- 本地凭据保护。
- 桌面应用会话。
- 本地 CLI 认证。
- 本地 MCP Client 授权。

本地模式仍然需要身份和权限控制，不能默认所有本地进程都可信。

### 5.3 Server Edition

Server Edition 应支持：

- 用户认证。
- 组织或租户上下文。
- API Credential。
- MCP Client 认证。
- 可选 OIDC/OAuth 2.0 集成。
- 服务间身份认证。

具体协议和身份提供商需要在后续技术选型阶段确定。

### 5.4 凭据管理

凭据包括：

- 用户认证凭据。
- Agent Credential。
- MCP Client Credential。
- API Token。
- 外部服务访问凭据。

凭据必须：

1. 避免明文存储。
2. 限制读取权限。
3. 支持撤销。
4. 支持轮换。
5. 避免写入日志和模型内容。
6. 区分长期凭据和短期会话凭据。

## 6. Authorization 架构

### 6.1 统一授权模型

建议采用 RBAC 与 ABAC 结合的授权架构。

RBAC 用于表达角色和基础权限。

ABAC 用于表达主体、资源、操作和环境之间的上下文约束。

授权判断可以抽象为：

\[
Decision = Policy(Principal, Action, Resource, Context)
\]

其中：

- Principal：执行主体。
- Action：请求执行的操作。
- Resource：目标资源。
- Context：Project、Workspace、租户、风险级别等上下文。

### 6.2 RBAC

建议首期角色：

| 角色 | 主要权限 |
|---|---|
| SYSTEM_ADMIN | 系统管理 |
| PROJECT_OWNER | Project 管理 |
| PROJECT_EDITOR | 项目资产编辑 |
| PROJECT_VIEWER | 项目只读 |
| PROTOTYPE_ADMIN | Prototype 管理 |
| AGENT_OPERATOR | Agent 授权与管理 |
| AUDITOR | 审计查询 |

角色只是权限集合，不应直接替代资源级访问控制。

### 6.3 ABAC

建议使用以下属性：

**主体属性**

- principal_id。
- principal_type。
- owner_user_id。
- roles。
- agent_id。
- credential_scope。

**资源属性**

- resource_type。
- resource_id。
- project_id。
- workspace_id。
- sensitivity_level。
- lifecycle_status。

**操作属性**

- action。
- capability_id。
- risk_level。
- operation_type。

**环境属性**

- execution_id。
- session_id。
- source_client。
- authentication_strength。
- approval_status。

### 6.4 默认拒绝

授权规则必须遵循：

- 默认拒绝。
- 明确允许。
- 资源范围受限。
- 权限不得隐式扩张。
- 授权失效后立即阻止新操作。

### 6.5 权限检查位置

授权不能只在 MCP Gateway 检查一次。

至少需要：

1. 外部入口认证。
2. Capability 执行前授权。
3. 资源访问时授权。
4. 高风险操作执行前再次检查。
5. Workspace 文件操作时检查。

Domain 层仍应执行自身的业务约束，但不应自行复制完整的认证和授权系统。

## 7. Agent 委托与权限治理

### 7.1 委托模型

Agent 的权限应来自明确的授权或委托关系。

建议结构：

```text
AgentDelegation
  delegation_id
  principal_id
  agent_id
  owner_user_id
  project_scope
  capability_scope
  resource_scope
  risk_limit
  expires_at
  revocation_status
```

### 7.2 权限上限

Agent 的有效权限不得超过委托主体允许授予的权限范围。

可以抽象为：

\[
P_{agent} \subseteq P_{delegation}
\]

其中有效权限还需要同时满足系统策略、资源策略和操作风险约束。

### 7.3 Agent 任务边界

Agent Session 必须绑定：

- Principal。
- Project。
- 授权范围。
- Execution Context。
- 任务目标。
- 允许调用的 Capability。

任务上下文变化不能自动扩大权限范围。

### 7.4 多 Agent 委托

首期不建议支持无限制的 Agent-to-Agent 权限传递。

如果支持子 Agent：

- 必须保留原始委托链。
- 子 Agent 权限不得超过父 Agent 的有效权限。
- 必须有明确的委托期限。
- 必须能够撤销。
- 必须记录实际执行主体。

## 8. MCP 安全架构

### 8.1 MCP 边界

MCP 是能力访问协议，不是安全信任边界。

MCP Gateway 负责：

- 客户端身份识别。
- 请求认证。
- Capability 解析。
- 授权检查。
- 参数 Schema 验证。
- 执行上下文构建。
- 调用结果过滤。
- 审计记录。

### 8.2 Tool 安全

每个 MCP Tool 必须具有：

- 稳定 Tool ID。
- 对应 Capability ID。
- 输入 Schema。
- 输出 Schema。
- 所需权限。
- 风险级别。
- 副作用说明。
- 执行限制。

MCP Tool 不能绕过 Capability Executor 直接访问底层仓库或文件系统。

### 8.3 Resource 安全

MCP Resources 应遵循资源级权限控制。

不能因为某个资源能够通过 URI 定位，就允许任意读取。

必须限制：

- Project 范围。
- 模型和文件访问范围。
- 敏感信息暴露。
- 资源读取量。
- 访问频率。

### 8.4 Prompt 安全

MCP Prompts 是任务指引，不是权限授予机制。

Prompt 中的文字不能修改系统权限策略，也不能覆盖用户授权范围。

### 8.5 请求参数治理

对所有 MCP 请求执行：

- Schema 验证。
- 长度限制。
- 深度限制。
- 参数范围检查。
- 不可信输入隔离。
- 敏感字段过滤。

不得将用户输入或模型字段中的命令直接执行。

## 9. 风险分级与操作审批

### 9.1 风险等级

建议定义：

| 等级 | 名称 | 示例 |
|---|---|---|
| R0 | READ | 查询模型、读取报告 |
| R1 | CONTROLLED_WRITE | 创建模型、修改普通属性 |
| R2 | PROJECT_MUTATION | 工程生成、增量同步 |
| R3 | PRIVILEGED_EXECUTION | 删除工程资产、执行外部命令、修改安全策略 |

风险等级应根据操作本身及目标资源确定，不能只根据调用者身份确定。

### 9.2 审批策略

建议：

| 风险等级 | 策略 |
|---|---|
| R0 | 正常授权 |
| R1 | 正常授权并记录审计 |
| R2 | 明确授权范围，必要时进行确认 |
| R3 | 强制检查权限，关键操作需要明确确认 |

对于特定部署环境，管理员可以进一步收紧策略。

### 9.3 Approval Record

建议结构：

```text
ApprovalRecord
  approval_id
  principal_id
  requested_action
  target_resource
  risk_level
  approval_status
  approved_by
  approval_scope
  expires_at
  created_at
```

审批必须绑定明确操作、目标资源和授权范围。

一次审批不能被解释为对未来所有类似操作的无限授权。

### 9.4 Agent 确认边界

Agent 可以提出执行请求和风险说明。

Agent 不得自行生成一个虚假的用户批准记录，也不能通过自然语言声明“用户已经同意”代替真实授权。

## 10. Prototype 与 Generator 安全

### 10.1 Prototype 信任等级

Prototype 是可执行工程资产，必须纳入供应链安全治理。

建议定义：

- UNVERIFIED：未验证。
- VALIDATED：已完成基础验证。
- TRUSTED：符合指定信任策略。
- REVOKED：已撤销使用资格。

状态必须由正式验证和治理流程产生。

### 10.2 Prototype Package 检查

至少检查：

- Package 完整性。
- Manifest 合法性。
- 文件路径合法性。
- 模板引用完整性。
- 脚本声明。
- 依赖来源。
- 外部下载行为。
- 版本和哈希。

### 10.3 Generator 执行限制

Generator 应限制：

- 文件系统访问范围。
- 网络访问。
- 外部命令执行。
- 运行时权限。
- 资源使用。
- 执行时长。

模板渲染和结构化转换应优先在受控运行时中执行。

### 10.4 依赖供应链

依赖管理至少需要：

- 明确依赖来源。
- 记录版本。
- 锁定依赖。
- 校验下载内容。
- 记录依赖清单。
- 支持安全扫描结果关联。

首期不需要自建完整软件供应链安全平台，但必须预留标准化集成能力。

## 11. Workspace 安全

### 11.1 Workspace 隔离

每个 Workspace 必须具备明确访问边界。

Workspace Runtime 负责执行文件访问权限检查。

任何模块不得通过拼接路径绕过 Workspace Root 限制。

### 11.2 文件操作权限

至少区分：

- READ_FILE。
- WRITE_FILE。
- CREATE_FILE。
- MOVE_FILE。
- DELETE_FILE。
- EXECUTE_COMMAND。
- RESTORE_SNAPSHOT。

### 11.3 命令执行隔离

构建、测试和 Prototype 脚本必须通过受控执行环境。

建议具备：

- 独立工作目录。
- 最小权限运行身份。
- 命令白名单或策略检查。
- 环境变量过滤。
- 网络访问限制。
- 超时控制。
- 资源限制。
- 执行日志。

Local Edition 不应把“本机运行”当作无限制执行的理由。

## 12. 数据保护

### 12.1 数据分类

建议定义：

| 分类 | 说明 |
|---|---|
| PUBLIC | 公开信息 |
| INTERNAL | 普通内部资产 |
| CONFIDENTIAL | 敏感工程和业务数据 |
| RESTRICTED | 凭据、密钥和高敏感数据 |

分类应应用于：

- 模型资产。
- 工程文件。
- Prototype Package。
- 执行日志。
- Evidence。
- 系统配置。

### 12.2 敏感信息处理

必须防止以下内容泄露：

- API Token。
- 密码。
- 私钥。
- 数据库连接凭据。
- 环境变量中的秘密。
- 用户敏感信息。

日志和 Agent Context Builder 不得默认收集全部敏感字段。

### 12.3 加密策略

建议：

- 传输过程中使用受保护的通信通道。
- 敏感凭据使用安全存储。
- 服务端部署支持静态数据加密。
- 本地部署使用操作系统提供的安全凭据存储能力。

具体加密算法、密钥管理方式和存储实现需要在技术选型阶段确认。

## 13. 审计与安全事件

### 13.1 Audit Event

建议结构：

```text
AuditEvent
  audit_id
  event_type
  principal_id
  actor_type
  action
  resource_ref
  project_id
  execution_id
  decision
  risk_level
  source_client
  timestamp
  result_status
  detail_ref
```

### 13.2 必须审计的操作

至少包括：

- 用户登录和认证失败。
- Agent 授权和撤销。
- MCP Client 授权和撤销。
- 权限策略变更。
- 模型创建、修改和删除。
- Schema 发布。
- Prototype 发布和撤销。
- 工程生成和同步。
- 文件删除和覆盖。
- 外部命令执行。
- 高风险审批。
- Evidence 导出。
- Workspace 恢复。

### 13.3 审计记录要求

审计记录应：

- 具有稳定 ID。
- 记录实际主体。
- 关联执行上下文。
- 记录授权决策。
- 具备完整性保护。
- 限制修改和删除。
- 支持按 Project、Principal 和 Execution 查询。

审计记录与普通业务日志应分开管理。

### 13.4 安全事件

首期建议识别：

- AUTHENTICATION_FAILURE。
- AUTHORIZATION_DENIED。
- INVALID_CREDENTIAL。
- REPEATED_ACCESS_FAILURE。
- UNAUTHORIZED_WORKSPACE_ACCESS。
- PROTOTYPE_INTEGRITY_FAILURE。
- UNSAFE_COMMAND_REQUEST。
- SENSITIVE_DATA_EXPOSURE。
- POLICY_VIOLATION。

事件处理策略可以包括拒绝操作、撤销会话、暂停 Agent 或要求管理员检查。

## 14. Local Edition 与 Server Edition

### 14.1 统一安全模型

两个版本共享：

- Principal。
- Permission。
- Policy。
- Security Context。
- Approval。
- Audit Event。
- Execution Guard。

部署差异不应导致领域权限语义分裂。

### 14.2 Local Edition

重点：

- 本地用户身份。
- 本地 Agent 和 MCP Client 授权。
- OS Credential Store。
- Workspace 文件系统隔离。
- 本地命令执行治理。
- 本地审计记录。

### 14.3 Server Edition

重点：

- 多用户和多租户身份。
- 组织级权限。
- 外部身份提供商。
- 服务间身份认证。
- 远程 Workspace 隔离。
- 集中审计。
- 管理员策略治理。

### 14.4 隔离原则

Server Edition 中：

- Tenant 是数据隔离边界。
- Project 是业务资源边界。
- Workspace 是工程操作边界。
- Principal 是操作责任主体。

不得仅依靠前端隐藏资源实现数据隔离。

## 15. 安全上下文

### 15.1 SecurityContext

所有受保护 Capability 执行都必须具有统一 SecurityContext。

```text
SecurityContext
  principal_id
  principal_type
  authenticated
  credential_ref
  roles
  permission_scope
  project_scope
  workspace_scope
  delegation_ref
  risk_limit
  approval_ref
  correlation_id
```

SecurityContext 应由可信入口和服务端组件构建。

不能允许 Agent 在普通请求参数中自行声明拥有更高权限。

### 15.2 上下文传递

SecurityContext 应在以下链路中保持一致：

`MCP Gateway → Capability Executor → Application Service → Domain Service → Infrastructure Adapter`

每一层都只能缩小或验证权限范围，不得自行扩大授权。

### 15.3 上下文失效

出现以下情况时，应拒绝后续受保护操作：

- Credential 被撤销。
- Agent 委托过期。
- Project 权限被收回。
- Workspace 授权失效。
- Approval 超时。
- Principal 被禁用。

## 16. P0 / P1 实施范围

### 16.1 P0

| 能力 | 要求 |
|---|---|
| Principal Model | 统一主体身份 |
| Local Authentication | 本地认证 |
| Agent Identity | Agent 独立身份 |
| MCP Client Identity | MCP 客户端身份 |
| RBAC | 基础角色权限 |
| ABAC Context | Project 和 Workspace 资源约束 |
| Authorization Service | 统一授权入口 |
| Security Context | 统一安全上下文 |
| Agent Delegation | 明确授权范围 |
| Capability Permission | 能力级权限 |
| Risk Classification | 操作风险分级 |
| Approval Record | 高风险审批记录 |
| Workspace Guard | 文件访问限制 |
| Execution Guard | 命令执行限制 |
| Audit Event | 核心操作审计 |
| Credential Protection | 凭据保护 |

### 16.2 P1

- OIDC/OAuth 2.0 完整集成。
- 多租户身份治理。
- 高级 ABAC Policy Engine。
- Agent 委托链管理。
- 外部密钥管理系统集成。
- Prototype 供应链扫描。
- 高级沙箱执行。
- 安全事件自动响应。
- 集中审计分析。
- 细粒度数据分类。
- 高级安全策略可视化。

## 17. Golden Project 验收标准

以 TaskFlow 为验证案例：

1. 用户能够通过受支持的本地认证方式访问系统。
2. Agent 使用独立身份调用 Capability。
3. 未授权 Agent 无法访问指定 Project。
4. Agent 只能调用委托范围内的 Capability。
5. MCP Client 未认证时无法访问受保护 Tool。
6. 未发布 Prototype 不能用于正式生成。
7. Generator 不能写入 Workspace Root 之外的路径。
8. 文件删除必须经过独立授权检查。
9. 高风险命令执行受到执行策略约束。
10. 用户修改文件不会因 Agent 请求而被无条件覆盖。
11. 审计记录能够识别真实执行主体。
12. Agent 授权撤销后，后续请求被拒绝。
13. Approval 过期后不能继续执行对应高风险操作。
14. 敏感凭据不会出现在普通日志和生成产物中。
15. 权限拒绝、执行失败和高风险审批都能关联 Execution Record。

这些是待实际执行的验收标准，不代表安全能力已经完成渗透测试或安全认证。

## 18. 与其他架构规范的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-002 | 提供系统分层和运行时结构 |
| MLT-ARCH-006 | 通过 Capability Executor 执行授权能力 |
| MLT-ARCH-007 | 提供 Agent Runtime 和 MCP Gateway |
| MLT-ARCH-008 | 提供 Prototype Package 和执行边界 |
| MLT-ARCH-009 | 约束 Generation Engine 的文件操作 |
| MLT-ARCH-010 | 约束 Workspace 访问和恢复 |
| MLT-ARCH-011 | 提供 Execution、Evidence 和 Audit 关联 |
| MLT-ARCH-013 | 定义部署环境中的安全边界 |
| MLT-ARCH-014 | 统一 API、CLI 和 MCP 访问安全 |

## 19. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| 主体模型 | 统一 Principal |
| Agent 身份 | 独立主体 |
| MCP 身份 | 独立客户端身份 |
| 认证与授权 | 分离设计 |
| 授权模式 | RBAC + ABAC |
| 默认策略 | Default Deny |
| Agent 权限 | 显式委托、最小权限 |
| MCP 安全 | Gateway + Capability 双重约束 |
| 高风险操作 | 风险分级与审批 |
| Prototype 安全 | Package 验证与受控执行 |
| Workspace 安全 | 根目录边界和统一 Runtime |
| 命令执行 | 受控执行环境 |
| 审计 | 统一 Audit Event |
| Local/Server | 共享安全语义 |
| 首期身份设施 | 本地身份与基础授权 |
| 企业身份集成 | 后续扩展 |

**最终架构原则：Modlattice 必须始终明确谁在执行、代表谁执行、能够操作什么资源，以及为什么允许执行。Agent 和 MCP 都不能成为绕过身份、授权、审批和审计机制的通道。**