# MLT-06-05 Agent 权限、审批与安全执行规范

- **规范编号**：MLT-06-05
- **规范名称**：Agent 权限、审批与安全执行规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent 的身份、权限、授权委派、风险控制、人工审批和安全执行机制。

核心目标：

1. 建立 Agent 身份和权限管理体系。
2. 明确 Agent 自主执行的边界。
3. 支持基于任务和项目的最小权限授权。
4. 建立统一操作风险分级机制。
5. 规范人工审批和授权委派。
6. 防止未经授权的资产修改和工程操作。
7. 保证 Agent 执行过程可审计、可撤销和可追踪。

## 2. 安全设计原则

### 2.1 Platform-Enforced Authorization

权限必须由 Modlattice 平台强制执行。

不能仅依赖 Agent Prompt、模型自我约束或 Tool Description 控制操作权限。

### 2.2 Least Privilege

Agent 只获得完成当前任务所必需的最小权限。

### 2.3 Explicit Delegation

Agent 权限必须来源于明确授权。

Agent 不得自行扩大权限，也不得将自身权限无限转授给其他 Agent。

### 2.4 Human Accountability

重要业务决策和高风险操作必须能够追溯到具有授权资格的责任主体。

### 2.5 Risk-Based Control

控制强度应与操作风险匹配。

### 2.6 Default Deny

未明确授权的操作默认拒绝。

### 2.7 Separation of Duties

提出操作、批准操作和执行操作可以由不同主体承担。

高风险操作应避免同一 Agent 自行提出、自行批准并自行完成全部流程。

## 3. Agent 身份体系

### 3.1 身份类型

支持：

- Human Principal。
- Agent Principal。
- Service Principal。
- System Principal。

### 3.2 Agent Identity

每个正式注册的 Agent 应具有：

- Agent ID。
- Agent Name。
- Agent Type。
- Owner。
- Capability Set。
- Trust Status。
- Lifecycle Status。

### 3.3 身份验证

Agent 调用平台能力时必须提供可验证的身份凭据或受信任的调用上下文。

不得仅通过请求参数中的 Agent Name 确认身份。

### 3.4 身份生命周期

Agent Identity 状态：

- Registered。
- Active。
- Suspended。
- Revoked。
- Retired。

被撤销或停用的 Agent 不得继续执行需要授权的操作。

## 4. 权限模型

### 4.1 权限结构

采用基于角色与属性组合的权限控制模型。

核心组成：

- Principal。
- Role。
- Permission。
- Resource。
- Scope。
- Policy。
- Authorization Context。

### 4.2 权限维度

| 维度 | 说明 |
|---|---|
| Principal | 执行主体 |
| Resource | 操作对象 |
| Action | 操作类型 |
| Project | 项目范围 |
| Scope | 资源和操作范围 |
| Context | 执行上下文 |
| Risk | 操作风险等级 |

### 4.3 权限类型

- Read。
- Search。
- Analyze。
- Create。
- Update。
- Delete。
- Validate。
- Approve。
- Publish。
- Generate。
- Execute。
- Export。

### 4.4 项目级权限

权限默认限制在明确授权的 Project 范围内。

跨项目操作必须具有额外授权。

### 4.5 资产级权限

支持对以下资产进行权限控制：

- Requirement。
- Model。
- Schema。
- Mapping。
- Prototype。
- Generation Plan。
- Project。
- Verification Result。

### 4.6 权限继承

可以定义组织、项目、资源组和单个资产的权限继承关系。

显式拒绝规则优先于一般授权。

## 5. Agent 权限委派

### 5.1 委派定义

权限委派是授权主体将限定范围内的能力授予 Agent，使其代表授权主体执行特定任务。

### 5.2 委派内容

至少包含：

- Delegation ID。
- Grantor。
- Delegate。
- Project Scope。
- Resource Scope。
- Allowed Actions。
- Risk Ceiling。
- Validity Period。
- Delegation Constraints。

### 5.3 委派原则

- 委派范围不得超过授权主体本身权限。
- 委派必须具有明确有效期。
- 委派必须具有明确项目和资源范围。
- 不允许默认无限期授权。
- 不允许 Agent 自行扩展委派范围。

### 5.4 再委派

默认禁止 Agent 自主再委派权限。

确有需要时，必须由平台策略明确允许，并限制再委派深度和权限范围。

### 5.5 授权撤销

授权主体或具有管理权限的管理员可以撤销委派。

撤销后，后续操作必须重新执行授权检查。

正在运行的任务应根据风险策略停止、暂停或安全收尾。

## 6. Agent 自主执行等级

### 6.1 等级定义

| 等级 | 名称 | 执行范围 |
|---|---|---|
| L0 | Observe | 仅观察和读取 |
| L1 | Assist | 分析、建议和生成候选方案 |
| L2 | Controlled Execute | 在限定范围内执行低风险操作 |
| L3 | Delegated Execute | 在明确委派权限内执行多步骤任务 |
| L4 | Governed Autonomy | 在治理策略和授权边界内持续自主执行 |

### 6.2 等级约束

自主等级不是平台权限的替代品。

Agent 即使处于 L4，也不能执行超出授权范围的操作。

### 6.3 等级配置

自主等级应支持按以下维度配置：

- Agent。
- Project。
- Workflow。
- Task。
- Operation Category。

### 6.4 等级变化

提高自主等级必须有明确授权记录。

不能通过任务执行成功次数自动提升权限。

## 7. 操作风险分级

### 7.1 风险等级

| 等级 | 名称 | 说明 |
|---|---|---|
| R0 | Read Only | 只读操作 |
| R1 | Low Risk | 可逆的低影响操作 |
| R2 | Moderate Risk | 影响正式资产但可恢复 |
| R3 | High Risk | 影响重要基线、工程或共享资产 |
| R4 | Critical Risk | 具有重大、广泛或难以恢复的影响 |

### 7.2 风险判断

风险评估应考虑：

- 操作影响范围。
- 资产重要性。
- 是否可逆。
- 影响对象数量。
- 是否涉及外部系统。
- 是否涉及数据泄露。
- 是否影响正式交付。
- 是否影响生产环境。

### 7.3 风险评估责任

风险等级由平台策略或可信风险评估机制确定。

Agent 可以提供风险建议，但不得自行降低平台确定的风险等级。

### 7.4 默认风险控制

| 风险等级 | 默认控制 |
|---|---|
| R0 | 授权后直接执行 |
| R1 | 授权后执行，保留审计 |
| R2 | 限定范围授权，必要时确认 |
| R3 | 明确审批后执行 |
| R4 | 强审批、职责分离及额外保护 |

具体策略可按部署环境提高控制强度。

## 8. 人工审批机制

### 8.1 Approval Request

需要人工批准的操作必须创建正式审批请求。

审批请求至少包含：

- Approval ID。
- Requester。
- Target Operation。
- Target Resource。
- Resource Version。
- Risk Level。
- Impact Summary。
- Reason。
- Proposed Changes。
- Required Approver。
- Expiration Time。

### 8.2 审批状态

- Pending。
- Approved。
- Rejected。
- Expired。
- Cancelled。
- Revoked。

### 8.3 审批流程

```text
Agent Proposes Operation
          |
          v
Risk Assessment
          |
          v
Authorization Check
          |
          v
Approval Required?
       /       \
     Yes        No
      |          |
      v          |
Create Approval  |
      |          |
      v          |
Human Review     |
      |          |
      v          |
Approved?        |
   /   \         |
 Yes   No        |
  |     |        |
  v     v        |
Execute  Reject  |
  |              |
  +------<-------+
         |
         v
      Audit
```

### 8.4 审批绑定

审批必须绑定：

- 明确的操作。
- 明确的目标资产。
- 明确的资产版本。
- 明确的变更范围。
- 明确的有效期。

如果上述信息发生实质变化，原审批不得自动沿用。

### 8.5 审批主体

审批主体必须具有对应审批权限。

Agent 不得通过模拟用户身份完成审批。

### 8.6 审批超时

审批超时默认不代表批准。

应根据策略暂停任务、取消请求或升级通知。

### 8.7 审批撤销

在操作尚未执行时，授权审批人可以撤销审批。

已完成操作应通过补偿、恢复或新版本变更处理，不能简单删除审计记录。

## 9. 安全执行机制

### 9.1 执行前检查

每次受保护操作执行前必须检查：

- Principal Identity。
- Permission。
- Delegation。
- Resource Scope。
- Risk Policy。
- Approval Status。
- Asset Version。
- Execution Constraints。

### 9.2 执行时检查

长时间运行任务应支持权限和授权状态重新检查。

授权撤销、项目访问失效或安全策略变化时，应触发相应控制。

### 9.3 执行后检查

执行完成后应记录：

- 实际操作。
- 影响资产。
- 资产版本变化。
- 执行主体。
- 授权依据。
- 审批记录。
- 执行结果。

### 9.4 安全执行边界

Agent 不应直接获得：

- 任意数据库管理权限。
- 任意文件系统访问权限。
- 未受限制的系统命令执行权限。
- 未授权的外部网络访问权限。
- 平台内部凭据和密钥。

需要相关能力时，应通过受控领域服务或隔离执行环境提供。

## 10. 工具调用安全

### 10.1 Tool Authorization

每次 MCP Tool 调用都必须执行独立授权检查。

不能因为 Agent 已经通过身份验证，就默认允许其调用全部 Tool。

### 10.2 Tool 风险声明

Tool 应声明：

- Operation Category。
- Side Effect。
- Risk Classification。
- Required Permissions。
- Approval Requirements。
- Idempotency Characteristics。

### 10.3 工具调用限制

平台应支持：

- 调用频率限制。
- 并发限制。
- 资源消耗限制。
- 超时控制。
- 调用次数限制。
- 项目范围限制。

### 10.4 Tool 结果验证

对于重要操作，平台应验证执行结果，而不是只依赖 Agent 声称执行成功。

## 11. 高风险工程操作控制

### 11.1 受控操作

重点控制：

- 正式模型基线发布。
- Schema 发布。
- Prototype 发布。
- 正式工程生成。
- 工程文件覆盖。
- 外部系统写入。
- 代码提交。
- 生产环境部署。

### 11.2 生成操作

正式工程生成应固定：

- Requirement Baseline。
- Model Baseline。
- Schema Version。
- Prototype Version。
- Mapping Version。
- Generation Configuration。

### 11.3 覆盖保护

覆盖现有工程前必须：

- 识别目标工程。
- 比较已有工程差异。
- 识别用户修改。
- 分析覆盖影响。
- 获取必要审批。

### 11.4 部署保护

涉及生产环境的操作应采用独立授权策略。

不得将工程生成权限自动等同于部署权限。

## 12. 沙箱与执行隔离

### 12.1 隔离原则

不可信代码和外部内容应在受控环境中处理。

### 12.2 隔离维度

- Project Isolation。
- Task Isolation。
- File System Isolation。
- Process Isolation。
- Network Isolation。
- Credential Isolation。

### 12.3 执行环境

根据任务类型提供受控执行环境。

例如：

- 模型解析环境。
- 工程生成环境。
- 构建测试环境。
- 外部工具执行环境。

### 12.4 资源约束

执行环境应支持 CPU、内存、磁盘、运行时间和网络访问限制。

### 12.5 清理

任务结束后应清理临时文件、临时凭据和不再需要的执行资源。

## 13. 审计与责任追踪

### 13.1 审计事件

至少记录：

- Agent Authentication。
- Permission Evaluation。
- Delegation Creation。
- Delegation Revocation。
- Approval Request。
- Approval Decision。
- Tool Invocation。
- Asset Mutation。
- Generation Execution。
- Security Policy Violation。

### 13.2 审计属性

每条审计记录应包括：

- Event ID。
- Principal。
- Agent ID。
- Operation。
- Resource Reference。
- Authorization Decision。
- Approval Reference。
- Timestamp。
- Correlation ID。
- Result。

### 13.3 审计完整性

审计记录应具备防篡改保护。

普通 Agent 不得修改或删除正式安全审计记录。

### 13.4 责任区分

应能够区分：

- 谁提出操作。
- 谁批准操作。
- 谁实际执行操作。
- 哪个系统实施操作。
- 操作影响了哪些资产。

## 14. 安全异常与应急控制

### 14.1 异常类型

- Unauthorized Access。
- Privilege Escalation。
- Delegation Violation。
- Approval Bypass。
- Tool Abuse。
- Context Leakage。
- Sensitive Data Exposure。
- Sandbox Escape。
- Suspicious Execution。

### 14.2 应急控制

支持：

- Suspend Agent。
- Revoke Delegation。
- Disable Tool。
- Cancel Workflow。
- Suspend Project Execution。
- Revoke Credentials。
- Isolate Execution Environment。

### 14.3 事件处理

发生重大安全事件时，应保留必要证据和执行上下文。

恢复操作必须经过授权。

## 15. MCP 能力要求

建议提供：

- `get_agent_identity`
- `get_agent_permissions`
- `request_permission`
- `create_delegation`
- `revoke_delegation`
- `evaluate_operation_risk`
- `create_approval_request`
- `get_approval_status`
- `approve_operation`
- `reject_operation`
- `get_authorization_result`
- `get_security_audit`
- `suspend_agent`
- `revoke_agent_access`

审批、授权和安全管理工具必须执行独立身份验证和权限检查。

## 16. MVP 实施范围

首期必须支持：

- Agent Identity。
- Project 级权限。
- 基本角色权限控制。
- Tool 调用授权。
- 最小权限原则。
- Agent 自主执行等级。
- R0–R4 风险分级。
- 基本审批请求。
- 审批状态管理。
- 资产版本绑定审批。
- 授权撤销。
- 基本安全审计。
- 高风险操作保护。

暂缓：

- 跨组织复杂授权联盟。
- 自动化动态信任评分。
- 多级复杂委派网络。
- 高级策略自动优化。
- 分布式零信任策略联邦。

## 17. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Agent 身份 | 每个受控 Agent 具有可验证身份 |
| AC-02 | 权限检查 | Tool 调用执行平台授权检查 |
| AC-03 | 最小权限 | Agent 权限限定在任务和项目范围 |
| AC-04 | 权限委派 | 支持有限范围、有限期限委派 |
| AC-05 | 自主等级 | 支持 L0–L4 执行等级 |
| AC-06 | 风险分级 | 支持 R0–R4 风险分类 |
| AC-07 | 人工审批 | 支持正式审批请求和状态管理 |
| AC-08 | 审批绑定 | 审批绑定明确资产版本和操作范围 |
| AC-09 | 撤销机制 | 支持权限、委派和审批撤销 |
| AC-10 | 高风险保护 | 正式生成、覆盖和部署受到控制 |
| AC-11 | 执行隔离 | 支持受控执行环境 |
| AC-12 | 审计追踪 | 能识别操作提出者、批准者和执行者 |

## 18. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-05-D01 | Agent 权限由 Modlattice 平台强制执行。 |
| MLT-06-05-D02 | Agent 采用最小权限和默认拒绝原则。 |
| MLT-06-05-D03 | 权限委派必须明确范围、期限和责任主体。 |
| MLT-06-05-D04 | Agent 自主等级不替代平台权限控制。 |
| MLT-06-05-D05 | 操作风险采用 R0–R4 分级。 |
| MLT-06-05-D06 | 高风险操作必须执行明确审批策略。 |
| MLT-06-05-D07 | 审批必须绑定操作、资产版本和变更范围。 |
| MLT-06-05-D08 | 审批超时不得解释为批准。 |
| MLT-06-05-D09 | MCP Tool 调用必须独立执行授权检查。 |
| MLT-06-05-D10 | 代码生成、工程覆盖和生产部署必须分别授权。 |
| MLT-06-05-D11 | 不可信代码应在隔离执行环境中运行。 |
| MLT-06-05-D12 | 安全事件和授权决策必须保留审计记录。 |

---

**规范结束**