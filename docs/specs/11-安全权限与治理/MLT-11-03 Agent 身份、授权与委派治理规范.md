# MLT-11-03 Agent 身份、授权与委派治理规范

- **规范编号**：MLT-11-03
- **规范名称**：Agent 身份、授权与委派治理规范
- **所属系列**：MLT-11 安全、权限与治理规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent 的身份模型、生命周期、授权体系、权限委派和执行治理机制。

核心目标：

1. 为 Agent 建立独立于用户和服务的身份体系。
2. 明确 Agent 的身份、角色、能力和权限边界。
3. 建立用户向 Agent 授权的标准化委派机制。
4. 防止 Agent 权限继承、权限提升和跨项目越权。
5. 建立短期授权、凭证管理和授权撤销机制。
6. 将 Agent 自主等级、操作风险和正式授权统一纳入执行治理。
7. 确保 Agent 所有重要操作可以追踪和审计。

本规范重点解决 Agent 如何获得和使用权限，不负责定义 Agent 内部规划、推理和协作算法。

## 2. 设计原则

### 2.1 Independent Identity

Agent 必须具有独立身份，不能直接冒充用户或其他服务。

### 2.2 Explicit Delegation

Agent 代表用户执行操作时，必须存在明确的授权委派关系。

### 2.3 Least Privilege

Agent 只获得完成当前任务所需的权限。

### 2.4 Bounded Delegation

委派权限必须受原始授权范围约束，不得扩大。

### 2.5 Short-Lived Authorization

任务级授权应具有明确有效期限，避免长期权限积累。

### 2.6 No Implicit Trust

Agent 的内部身份、模型能力或推理结果不构成额外权限。

### 2.7 Revocable Delegation

授权可以被撤销、暂停和限制。

### 2.8 Auditable Execution

每次 Agent 权限使用必须能够追踪到 Agent、委派主体、任务和目标资源。

## 3. Agent 身份模型

### 3.1 Agent Principal

Agent Principal 是 Modlattice 中代表 Agent 执行主体的安全身份。

建议属性：

| 属性 | 说明 |
|---|---|
| agentId | Agent 稳定身份标识 |
| agentName | Agent 名称 |
| agentType | Agent 类型 |
| ownerId | 所属主体 |
| organizationId | 所属组织 |
| status | Agent 状态 |
| identityVersion | 身份配置版本 |
| createdAt | 创建时间 |
| updatedAt | 更新时间 |

### 3.2 Agent 类型

建议区分：

- Platform Agent：平台内置 Agent。
- Organization Agent：组织级 Agent。
- Project Agent：项目级 Agent。
- User Agent：用户个人 Agent。
- External Agent：外部 Agent。

类型用于表达管理归属和生命周期，不直接决定权限。

### 3.3 Agent Identity 与 Agent Configuration

Agent Identity 和 Agent Configuration 必须分离。

Identity 用于识别和授权。

Configuration 用于描述：

- Agent 职责。
- Agent 能力。
- 使用的模型。
- Prompt 配置。
- Tool 绑定。
- 执行策略。
- 上下文策略。

修改 Prompt 或模型配置不应改变 Agent 身份。

### 3.4 Agent 实例

同一 Agent 定义可以产生多个运行实例。

建议区分：

- Agent Definition。
- Agent Identity。
- Agent Instance。
- Agent Execution Context。

每次执行必须能够定位到具体 Agent Identity 和 Agent Instance。

### 3.5 Agent 身份唯一性

Agent ID 必须稳定且唯一。

不得使用 Agent 名称、Prompt 内容或模型名称作为身份标识。

## 4. Agent 身份生命周期

### 4.1 生命周期状态

建议定义：

- Registered。
- Active。
- Suspended。
- Disabled。
- Revoked。
- Retired。

### 4.2 状态说明

| 状态 | 说明 |
|---|---|
| Registered | 已注册，尚未正式启用 |
| Active | 可以在授权范围内执行任务 |
| Suspended | 暂时停止执行 |
| Disabled | 管理员禁用 |
| Revoked | 身份或相关信任被撤销 |
| Retired | 永久退出使用 |

### 4.3 身份创建

创建 Agent Identity 时应明确：

- Agent 类型。
- 所属主体。
- 管理责任人。
- 允许的执行环境。
- 初始能力范围。
- 默认权限。
- 生命周期策略。

### 4.4 身份启用

Agent 必须完成必要配置和安全检查后才能启用。

### 4.5 身份暂停

暂停后不得启动新的受保护任务。

正在执行的任务应按策略终止、暂停或进入安全检查点。

### 4.6 身份撤销

撤销后应：

- 撤销相关凭证。
- 使委派授权失效。
- 阻止新的 Tool 调用。
- 检查正在运行的任务。
- 保留历史执行记录。

### 4.7 身份变更

身份归属、权限和信任配置发生重要变化时，应形成版本或变更记录。

## 5. Agent 身份认证

### 5.1 认证目标

认证用于确认当前调用者确实是已注册 Agent，而不是仅凭请求声明其身份。

### 5.2 认证方式

建议支持：

- Workload Identity。
- 短期访问凭证。
- mTLS。
- OAuth 2.0 Client Credentials。
- 受控服务令牌。

具体方式根据本地、远程和企业部署模式选择。

### 5.3 Agent Credentials

凭证必须：

- 具有明确归属。
- 限定受众和用途。
- 具有有效期限。
- 支持撤销和轮换。
- 不暴露给不必要的 Agent 上下文。
- 不写入普通日志。

### 5.4 认证失败

认证失败不得降级为匿名高权限执行。

### 5.5 Agent Instance 认证

运行实例必须能够证明其所属 Agent Identity。

同一 Agent 的不同运行实例不能共享不受约束的长期高权限凭证。

## 6. Agent 权限模型

### 6.1 权限组成

Agent 的有效权限由以下因素共同决定：

1. Agent Identity。
2. Agent Role。
3. Agent Capability。
4. Owner Authorization。
5. Delegation Grant。
6. Project Membership。
7. Resource Policy。
8. Execution Context。
9. Risk Policy。

### 6.2 Agent Role

建议定义以下角色：

| 角色 | 职责 |
|---|---|
| Requirement Agent | 需求分析与需求建模 |
| Modeling Agent | 模型创建与修改 |
| Validation Agent | 模型验证与分析 |
| Prototype Agent | Prototype 发现和评估 |
| Engineering Agent | 工程生成与演进 |
| Governance Agent | 治理检查与审计分析 |
| Orchestrator Agent | 工作流协调 |

角色表达职责，不意味着自动获得对应领域全部操作权限。

### 6.3 Capability

Capability 表示 Agent 被允许执行的能力类别。

例如：

- requirement.analyze
- model.read
- model.create
- model.update
- model.validate
- prototype.discover
- prototype.inspect
- engineering.plan
- engineering.generate
- verification.execute

Capability 与 Permission 必须区分。

拥有某项 Capability 不代表拥有所有目标资源的访问权限。

### 6.4 Agent Permission

Agent Permission 应与 MLT-11-02 的 Permission 体系保持统一。

不建立独立且绕过平台授权的 Agent 权限系统。

### 6.5 权限默认值

新创建的 Agent 默认不拥有业务资产写入权限。

必须通过明确授权建立有效权限。

## 7. 用户向 Agent 的权限委派

### 7.1 Delegation Grant

Delegation Grant 是用户或其他授权主体向 Agent 授予有限操作权限的正式授权对象。

### 7.2 委派属性

建议包含：

| 属性 | 说明 |
|---|---|
| delegationId | 委派唯一标识 |
| grantor | 授权主体 |
| delegate | 被授权 Agent |
| scope | 授权资源范围 |
| permissions | 授权操作集合 |
| purpose | 授权目的 |
| taskId | 关联任务 |
| constraints | 额外限制 |
| validFrom | 生效时间 |
| expiresAt | 到期时间 |
| status | 委派状态 |
| approvedBy | 审批主体 |

### 7.3 委派范围

委派必须明确：

- Organization Scope。
- Project Scope。
- Resource Scope。
- Operation Scope。
- Time Scope。
- Risk Scope。

### 7.4 委派目的

委派必须关联明确任务或业务目的。

不允许以“Agent 需要工作”为理由无限制授权。

### 7.5 权限上限

Agent 获得的委派权限不得超过授权主体自身可合法委派的权限。

不能委派：

- 授权主体不拥有的权限。
- 不允许委派的权限。
- 被明确禁止的管理权限。
- 超出授权主体资源范围的权限。

### 7.6 委派链

支持必要的多级委派，但默认禁止无限级委派。

二次委派必须满足：

1. 原始授权明确允许。
2. 二次委派范围不超过原始授权。
3. 原始有效期不得被延长。
4. 原始风险限制必须保留。
5. 全部委派链可追踪。

MVP 默认只支持直接委派。

### 7.7 委派撤销

授权主体或具有相应管理权限的主体可以撤销委派。

撤销后应阻止新的受保护操作，并按策略处理正在执行的任务。

## 8. 有效权限计算

### 8.1 权限计算原则

Agent 有效权限不是多个权限集合的简单无条件合并。

应综合身份状态、授权主体权限、委派范围、资源策略、风险策略和执行上下文。

### 8.2 权限约束公式

对于一次具体操作：

```text
Effective Permission =
    Agent Identity Valid
    AND Agent Capability Allowed
    AND Delegation Valid
    AND Grantor Can Delegate
    AND Resource Access Allowed
    AND Operation Allowed
    AND Risk Policy Satisfied
    AND Context Constraints Satisfied
```

任意必要条件不满足时，拒绝操作。

### 8.3 权限动态检查

在任务执行期间，应根据风险和策略重新检查：

- Agent 状态。
- 委派有效性。
- 用户授权状态。
- 资源访问权限。
- Project 成员关系。
- 风险策略。
- 凭证有效性。

### 8.4 权限缓存

权限缓存必须考虑委派撤销、用户成员关系变更、角色变化和安全策略变化。

高风险操作不得仅依赖长时间缓存的授权结果。

## 9. 自主等级与风险治理

### 9.1 自主等级

沿用 MLT-02-05 和 MLT-06-05 的 L0–L4 体系：

| 等级 | 行为范围 |
|---|---|
| L0 | 仅观察和分析 |
| L1 | 提供建议，不执行正式变更 |
| L2 | 在授权范围内执行低风险操作 |
| L3 | 在受控条件下执行较复杂操作，必要时人工确认 |
| L4 | 在明确授权和强治理条件下自主完成任务 |

自主等级由项目、任务和操作策略共同确定。

### 9.2 风险等级

沿用 R0–R4：

- R0：可忽略风险。
- R1：低风险。
- R2：中等风险。
- R3：高风险。
- R4：严重风险。

### 9.3 自主等级与权限分离

自主等级不授予权限。

即使 Agent 处于 L4，也不能执行未授权操作。

### 9.4 高风险操作

以下操作应执行强化授权：

- 删除正式模型或工程资产。
- 覆盖用户修改。
- 批量修改多个 Project。
- 修改权限和安全策略。
- 发布正式 Release。
- 部署外部环境。
- 访问受限数据。
- 执行高风险脚本。

### 9.5 审批要求

审批必须绑定具体操作、目标资源、输入版本、风险等级和有效期限。

审批不能被解释为对后续所有相关操作的永久授权。

### 9.6 人工确认

Agent 必须能够识别需要人工确认的操作，并暂停相关执行流程。

不得通过拆分操作或改变 Tool 调用方式绕过审批。

## 10. Agent Token 与凭证委派

### 10.1 Token 类型

建议区分：

- Agent Identity Token。
- Delegation Token。
- Task Authorization Token。
- Service Access Token。

### 10.2 Token 语义

不同 Token 必须具有不同用途。

Agent 身份凭证不能自动替代用户授权委派凭证。

### 10.3 Delegation Token

Delegation Token 应绑定：

- Agent Identity。
- Grantor。
- Delegation ID。
- Scope。
- Audience。
- Expiration。
- Token ID。

### 10.4 Task Authorization Token

Task Authorization Token 用于限制特定任务执行期间的授权范围。

不得用于其他 Task 或不相关 Project。

### 10.5 Token 生命周期

应支持：

- 短期签发。
- 自动过期。
- 主动撤销。
- 凭证轮换。
- 重放防护。

### 10.6 Token 传播

跨服务传递授权上下文时，应采用可信的令牌交换或服务间认证机制。

不得通过普通请求参数传递可伪造的用户身份声明。

### 10.7 Token 安全

令牌不得进入 Prompt、模型内容、普通日志或生成工程。

## 11. Agent 与 MCP Tool 授权

### 11.1 Tool 调用授权

每次 MCP Tool 调用都必须经过授权检查。

### 11.2 授权输入

至少包括：

- Agent Principal。
- Task Identity。
- Delegation Grant。
- Tool Identity。
- Target Resource。
- Requested Operation。
- Risk Context。

### 11.3 Tool 权限匹配

Agent 必须同时满足 Tool 所需能力、资源访问权限和当前任务授权范围。

### 11.4 Tool 输出权限

返回结果不得超过 Agent 当前被允许访问的数据范围。

### 11.5 Tool 链式调用

一个 Tool 的输出不能自动为后续 Tool 建立授权。

后续操作必须独立执行权限检查。

### 11.6 外部 Tool

外部 Tool 应遵循独立身份、凭证和访问策略。

不允许 Agent 将内部高权限凭证无条件传递给外部 Tool。

## 12. Agent 协作与权限隔离

### 12.1 多 Agent 身份

不同 Agent 必须保持独立身份。

### 12.2 任务交接

Agent Handoff 应传递：

- Task ID。
- Workflow ID。
- Required Context。
- Asset References。
- Required Capabilities。
- Delegation Reference。
- Constraints。

### 12.3 权限重新评估

接收任务的 Agent 必须重新验证自身权限。

发送 Agent 的权限不能自动继承给接收 Agent。

### 12.4 跨组织协作

不同组织的 Agent 协作必须通过明确授权和受控数据共享完成。

### 12.5 权限隔离

一个 Agent 不能仅凭与另一个 Agent 属于同一工作流，就读取后者拥有的全部上下文和资产。

### 12.6 协作审计

应记录任务交接主体、接收主体、共享资产、权限检查结果和执行结果。

## 13. Agent 安全策略管理

### 13.1 Policy 类型

- Identity Policy。
- Capability Policy。
- Delegation Policy。
- Task Policy。
- Resource Access Policy。
- Risk Policy。
- Execution Policy。

### 13.2 Policy 版本

策略应具有稳定身份、版本、生效时间和适用范围。

### 13.3 策略优先级

安全策略应遵循明确的组合规则。

显式拒绝和强制性安全约束不得被普通允许策略覆盖。

### 13.4 策略更新

策略更新应评估对正在运行任务的影响。

### 13.5 紧急撤销

平台应支持紧急撤销 Agent 身份、委派关系和相关执行凭证。

### 13.6 治理记录

所有重要策略变更均应记录发起主体、审批主体、变更内容和生效时间。

## 14. Agent 异常与安全事件处理

### 14.1 异常行为

包括：

- 超出委派范围调用 Tool。
- 高频异常调用。
- 重复尝试访问拒绝资源。
- 跨 Project 数据访问。
- 非预期文件访问。
- 尝试读取 Secret。
- 未授权网络访问。
- 绕过人工审批。
- 异常权限提升行为。

### 14.2 事件处理

应支持：

1. 检测。
2. 风险分类。
3. 阻断。
4. 暂停 Agent。
5. 撤销委派。
6. 撤销凭证。
7. 检查影响范围。
8. 保留审计证据。
9. 恢复或终止任务。

### 14.3 运行中任务

Agent 被暂停或撤销时，系统必须检查相关执行任务。

涉及文件写入、工程生成或外部操作的任务应按照安全恢复策略处理。

### 14.4 异常恢复

恢复任务前应重新检查身份、权限、委派、资源版本和风险策略。

## 15. 核心数据对象

建议建立以下领域对象：

| 对象 | 职责 |
|---|---|
| Agent Identity | Agent 稳定身份 |
| Agent Instance | Agent 运行实例 |
| Agent Credential | Agent 身份凭证 |
| Agent Role Assignment | Agent 角色分配 |
| Agent Capability Grant | Agent 能力授权 |
| Delegation Grant | 用户向 Agent 的授权委派 |
| Delegation Token | 委派凭证 |
| Task Authorization | 任务级授权 |
| Agent Policy | Agent 安全策略 |
| Authorization Decision | 授权决策结果 |
| Agent Security Event | Agent 安全事件 |

上述对象应复用 MLT-03 的身份、版本、关系和审计基础定义。

## 16. MCP 能力要求

建议提供：

| Tool | 职责 |
|---|---|
| `register_agent_identity` | 注册 Agent 身份 |
| `get_agent_identity` | 查询 Agent 身份 |
| `update_agent_status` | 更新 Agent 状态 |
| `create_delegation_grant` | 创建授权委派 |
| `inspect_delegation_grant` | 查看委派详情 |
| `revoke_delegation_grant` | 撤销委派 |
| `create_task_authorization` | 创建任务级授权 |
| `evaluate_agent_permission` | 评估 Agent 权限 |
| `inspect_agent_capabilities` | 查询 Agent 能力 |
| `inspect_agent_assignments` | 查询 Agent 权限分配 |
| `suspend_agent` | 暂停 Agent |
| `revoke_agent_credentials` | 撤销 Agent 凭证 |

这些能力应由平台治理服务实现，并通过受控接口开放。

普通业务 Agent 不应拥有注册任意高权限 Agent 或修改平台安全策略的权限。

## 17. MVP 实施优先级

### P0

- Agent Identity。
- Agent Lifecycle。
- Agent Credential。
- Agent Capability。
- Direct Delegation。
- Project-Level Scope。
- Task-Level Authorization。
- Delegation Expiration。
- Delegation Revocation。
- Tool-Level Authorization。
- Authorization Audit。

### P1

- Multi-Agent Delegation。
- Risk-Based Authorization。
- Short-Lived Token Exchange。
- Agent Security Event。
- Dynamic Permission Re-evaluation。
- Advanced Policy Management。

### P2

- Delegation Chain。
- Enterprise Workload Identity。
- Advanced Agent Behavior Detection。
- Cross-Organization Agent Governance。
- Automated Delegation Risk Assessment。

## 18. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Agent Identity | Agent 具有独立稳定身份 |
| AC-02 | Identity Lifecycle | 支持完整身份生命周期 |
| AC-03 | Agent Authentication | Agent 调用可以验证身份 |
| AC-04 | Capability Control | Agent 能力与权限分离 |
| AC-05 | Delegation | 支持明确用户授权委派 |
| AC-06 | Delegation Scope | 委派具有资源、操作和时间范围 |
| AC-07 | No Privilege Expansion | Agent 不得扩大原始权限 |
| AC-08 | Task Authorization | 支持任务级授权 |
| AC-09 | Revocation | 支持委派和凭证撤销 |
| AC-10 | Tool Authorization | 每次 Tool 调用执行授权 |
| AC-11 | Agent Handoff | 多 Agent 交接重新检查权限 |
| AC-12 | Risk Governance | 自主等级与风险策略共同生效 |
| AC-13 | Audit | Agent 权限使用可以审计 |
| AC-14 | Security Response | 支持异常暂停和凭证撤销 |
| AC-15 | Cross-Project Isolation | Agent 不得越权访问其他项目 |

## 19. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-11-03-D01 | Agent 必须拥有独立于 User 和 Service 的身份。 |
| MLT-11-03-D02 | Agent Identity 与 Agent Configuration 分离。 |
| MLT-11-03-D03 | Agent Capability 与 Permission 分离。 |
| MLT-11-03-D04 | Agent 代表用户操作必须通过正式 Delegation Grant。 |
| MLT-11-03-D05 | Agent 有效权限受授权主体权限和委派范围双重约束。 |
| MLT-11-03-D06 | MVP 采用直接委派，不默认支持多级委派。 |
| MLT-11-03-D07 | Agent 默认不具有正式业务资产写入权限。 |
| MLT-11-03-D08 | 自主等级不构成权限授予。 |
| MLT-11-03-D09 | 高风险操作需要独立授权和必要审批。 |
| MLT-11-03-D10 | Agent 使用短期、可撤销的任务级授权凭证。 |
| MLT-11-03-D11 | 每次 MCP Tool 调用必须执行独立权限检查。 |
| MLT-11-03-D12 | 多 Agent 任务交接不得自动继承发送方权限。 |
| MLT-11-03-D13 | Agent 异常时支持身份暂停、委派撤销和凭证撤销。 |
| MLT-11-03-D14 | Agent 权限管理统一纳入平台安全治理体系。 |

---

**规范结束**