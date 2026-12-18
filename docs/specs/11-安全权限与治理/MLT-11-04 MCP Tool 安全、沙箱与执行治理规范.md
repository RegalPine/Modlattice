# MLT-11-04 MCP Tool 安全、沙箱与执行治理规范

- **规范编号**：MLT-11-04
- **规范名称**：MCP Tool 安全、沙箱与执行治理规范
- **所属系列**：MLT-11 安全、权限与治理规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 MCP Tool 调用安全、工具执行控制、沙箱隔离、命令执行、文件系统访问、网络访问和不可信代码运行机制。

核心目标：

1. 建立统一的 MCP Tool 安全执行模型。
2. 防止 Agent 通过 Tool 调用绕过平台授权。
3. 限制 Tool 对文件系统、网络、进程和系统资源的访问。
4. 为 Prototype、Generator、Build 和 Test 建立隔离执行环境。
5. 防止恶意模板、脚本、依赖和生成代码危害平台。
6. 建立执行前检查、执行中监控和执行后验证机制。
7. 确保工具调用和执行过程可追踪、可终止、可审计。

本规范定义安全执行约束，不规定 MCP 协议本身的全部实现细节。

## 2. 安全设计原则

### 2.1 Tool Is Not Authority

MCP Tool 是能力入口，不是权限授予机制。

Tool 可以被发现，不代表调用者有权使用。

### 2.2 Platform-Enforced Authorization

所有受保护 Tool 操作必须由平台可信组件执行授权检查。

### 2.3 Execution Isolation

不可信代码和高风险任务必须在隔离环境运行。

### 2.4 Explicit Resource Access

文件、网络、进程和系统资源访问必须明确授权。

### 2.5 Default Deny

未声明的执行能力默认禁止。

### 2.6 Resource Limits

每个执行任务必须具有资源配额和运行期限。

### 2.7 Reproducible Execution

重要执行必须记录输入、环境、依赖和执行结果。

### 2.8 Fail Safely

安全检查、隔离和授权机制失效时，不得自动降级为不受控执行。

## 3. MCP Tool 安全模型

### 3.1 Tool Security Metadata

每个正式 Tool 必须声明安全元数据：

| 属性 | 说明 |
|---|---|
| toolId | Tool 稳定标识 |
| name | Tool 名称 |
| requiredPermissions | 所需权限 |
| resourceScope | 目标资源范围 |
| riskLevel | 风险等级 |
| executionMode | 执行模式 |
| networkPolicy | 网络访问策略 |
| filesystemPolicy | 文件系统策略 |
| timeout | 执行超时 |
| resourceQuota | 资源配额 |
| approvalPolicy | 审批要求 |
| auditPolicy | 审计要求 |

### 3.2 Tool 分类

建议按能力划分：

- Read Tool。
- Write Tool。
- Transformation Tool。
- Generation Tool。
- Execution Tool。
- Administrative Tool。
- External Integration Tool。

### 3.3 Tool 风险等级

沿用 R0–R4：

| 等级 | 典型操作 |
|---|---|
| R0 | 查询公开元数据 |
| R1 | 读取已授权资产 |
| R2 | 创建或修改受控草稿 |
| R3 | 修改正式资产或执行工程操作 |
| R4 | 高影响删除、发布、部署或系统级操作 |

风险等级应由平台策略决定，不能由 Agent 自行声明。

### 3.4 Tool 发现与调用分离

Tool Discovery 仅返回能力描述。

Tool Invocation 必须重新执行身份、权限、资源和风险检查。

### 3.5 Tool 输入验证

必须验证：

- 参数结构。
- 数据类型。
- 字段范围。
- 资源身份。
- 版本引用。
- 路径。
- 数值边界。
- 业务约束。

不能把 LLM 生成的参数直接传递给高权限系统接口。

### 3.6 Tool 输出过滤

输出必须遵循调用主体的数据访问权限。

不得返回未授权项目的数据、凭证或内部安全信息。

### 3.7 Tool 错误处理

统一区分：

- Authentication Error。
- Authorization Error。
- Validation Error。
- Policy Violation。
- Execution Error。
- Timeout。
- Resource Exhausted。
- Sandbox Violation。
- Internal Error。

## 4. Tool 执行安全架构

### 4.1 执行流程

```text
Agent Request
     |
     v
Tool Gateway
     |
     v
Identity Verification
     |
     v
Authorization Check
     |
     v
Input Validation
     |
     v
Risk Evaluation
     |
     v
Approval Check
     |
     v
Execution Policy
     |
     v
Sandbox / Domain Service
     |
     v
Output Validation
     |
     v
Audit & Result
```

### 4.2 Tool Gateway

Tool Gateway 负责：

- 调用主体识别。
- Tool 契约检查。
- 权限验证。
- 风险策略执行。
- 参数校验。
- 执行上下文创建。
- 审计关联。
- 输出安全检查。

### 4.3 Domain Service

Tool 不应直接实现复杂领域业务逻辑。

Tool 应调用经过授权和验证的领域服务。

### 4.4 Execution Context

每次执行必须创建独立 Execution Context。

建议包含：

- executionId。
- toolId。
- principalId。
- agentId。
- taskId。
- projectId。
- resourceScope。
- delegationId。
- policyVersion。
- deadline。
- resourceQuota。

### 4.5 执行状态

建议定义：

- Created。
- Validating。
- Authorized。
- Waiting Approval。
- Queued。
- Running。
- Completed。
- Failed。
- Timed Out。
- Cancelled。
- Terminated。

### 4.6 执行幂等性

可重试 Tool 必须明确幂等策略。

具有外部副作用的操作应使用幂等键或操作记录防止重复执行。

## 5. Tool 安全等级与执行模式

### 5.1 执行模式

建议定义：

| 模式 | 说明 |
|---|---|
| Inline | 轻量、无外部副作用的同步执行 |
| Isolated Process | 独立进程执行 |
| Sandboxed | 受限沙箱执行 |
| Remote Isolated | 远程隔离环境执行 |
| External Service | 外部服务执行 |

### 5.2 模式选择

执行模式应根据风险、资源和操作性质确定。

### 5.3 Read Tool

Read Tool 仍需执行资源授权和输出过滤。

### 5.4 Write Tool

Write Tool 必须执行资源级授权、版本检查和变更审计。

### 5.5 Execution Tool

涉及脚本、命令、构建和测试的 Tool 必须采用受控执行环境。

### 5.6 Administrative Tool

修改身份、权限、策略和治理配置的 Tool 必须具有专门权限和强化审计。

### 5.7 External Tool

外部服务调用应经过连接器策略和网络访问控制。

## 6. 沙箱总体架构

### 6.1 Sandbox

Sandbox 是用于隔离不可信代码、第三方组件和受限执行任务的安全环境。

### 6.2 隔离目标

- 平台核心服务。
- 用户工作站。
- 其他 Project Workspace。
- 其他 Agent Task。
- 内部数据库。
- 凭证存储。
- 宿主机系统。
- 外部网络。

### 6.3 沙箱类型

建议支持：

- Process Sandbox。
- Container Sandbox。
- Filesystem Sandbox。
- Network Sandbox。
- Remote Sandbox。

### 6.4 执行隔离等级

建议定义：

| 等级 | 说明 |
|---|---|
| S0 | 无额外隔离，仅允许可信内部只读操作 |
| S1 | 独立进程与资源限制 |
| S2 | 文件系统和环境隔离 |
| S3 | 容器级隔离及网络控制 |
| S4 | 强隔离执行环境，适用于高风险不可信代码 |

隔离等级不等同于风险等级 R0–R4。

### 6.5 沙箱生命周期

```text
Create
  |
  v
Configure
  |
  v
Validate
  |
  v
Execute
  |
  v
Collect Evidence
  |
  v
Terminate
  |
  v
Cleanup
```

### 6.6 沙箱复用

不同用户、Project 或不同信任等级的任务不得无条件共享执行环境。

复用环境必须验证隔离边界和残留数据清理。

### 6.7 沙箱失败

隔离初始化失败时，不得自动转为宿主机执行。

## 7. 文件系统安全

### 7.1 文件访问范围

执行环境只能访问明确授权的目录。

### 7.2 Workspace Isolation

不同 Project Workspace 必须隔离。

### 7.3 Temporary Directory

临时文件应位于受控目录，并在任务结束后按保留策略清理。

### 7.4 Path Validation

所有路径必须执行：

- 规范化。
- 相对路径检查。
- 路径穿越检查。
- 符号链接检查。
- 目录边界检查。
- 文件类型检查。

### 7.5 Path Traversal

必须阻止通过 `../`、编码路径、符号链接和其他路径技巧访问授权目录之外的文件。

### 7.6 文件写入

写入必须检查目标文件所有权、版本和冲突策略。

### 7.7 敏感文件

默认禁止执行环境读取：

- 凭证文件。
- 系统配置。
- 平台私有密钥。
- 其他 Project 的文件。
- 未授权用户目录。

### 7.8 文件删除

删除操作必须具有明确权限、目标范围和审计记录。

## 8. 命令与进程执行安全

### 8.1 命令执行控制

执行系统命令必须经过受控命令执行服务。

### 8.2 命令来源

命令可能来自：

- Prototype。
- Build Profile。
- Test Profile。
- Generator。
- 用户配置。
- Agent 提议。

所有来源都必须接受安全检查。

### 8.3 命令策略

支持：

- Allowed Commands。
- Denied Commands。
- Arguments Validation。
- Working Directory Restriction。
- Environment Restriction。
- Timeout。
- Resource Quota。

### 8.4 Shell 安全

默认优先使用结构化进程参数启动命令，避免不必要的 Shell 字符串拼接。

### 8.5 进程权限

执行进程应使用受限用户身份运行。

不得默认授予管理员权限或宿主机高权限。

### 8.6 子进程

子进程应继承受限执行策略。

不得通过创建子进程绕过命令限制。

### 8.7 进程终止

支持：

- 单进程终止。
- 进程组终止。
- 超时终止。
- 任务级强制终止。

### 8.8 环境变量

执行环境只允许获得必要环境变量。

敏感配置通过受控 Secret Reference 提供。

### 8.9 命令审计

记录命令来源、执行身份、工作目录、参数摘要、执行状态和结果。

敏感参数不得直接写入日志。

## 9. 网络访问安全

### 9.1 默认策略

沙箱默认禁止非必要外部网络访问。

### 9.2 网络策略

支持：

- Network Disabled。
- Allowlisted Destinations。
- Restricted Outbound。
- Controlled Proxy。
- Approved External Service。

### 9.3 网络目标验证

必须检查：

- 域名。
- IP 地址。
- 端口。
- 协议。
- DNS 解析结果。
- 重定向目标。

### 9.4 SSRF 防护

必须防止通过用户提供 URL 或 Agent 构造的 URL 访问：

- 本地回环地址。
- 私有网络地址。
- 云元数据服务。
- 内部管理接口。
- 未授权服务。

### 9.5 DNS Rebinding

对高风险网络访问，应避免仅在请求前进行一次域名解析验证。

### 9.6 外部依赖下载

依赖下载应通过受控仓库或受限网络策略完成。

### 9.7 网络凭证

不得向不可信目标传递内部服务凭证。

### 9.8 网络审计

记录目标、协议、执行主体、策略决策和访问结果。

## 10. 资源限制与拒绝服务防护

### 10.1 资源类型

至少管理：

- CPU。
- Memory。
- Disk。
- File Count。
- Process Count。
- Network Bandwidth。
- Execution Time。
- Output Size。

### 10.2 Resource Quota

每个执行任务应具有资源配额。

### 10.3 Timeout

所有可能阻塞的执行操作必须设置超时。

### 10.4 并发控制

支持：

- 用户级并发限制。
- Project 级并发限制。
- Agent 级并发限制。
- Tool 级并发限制。
- 平台级总量限制。

### 10.5 配额超限

超出配额时应终止或限制任务，并记录原因。

### 10.6 资源隔离

单个任务不得通过资源消耗影响其他用户和核心服务的稳定性。

## 11. Prototype 与模板执行安全

### 11.1 不可信来源

第三方 Prototype 和模板默认不具备执行信任。

### 11.2 解析与执行分离

Manifest、Mapping 和模板解析阶段不得隐式执行脚本。

### 11.3 模板引擎

模板引擎应限制表达能力。

默认不允许模板直接执行任意系统命令、读取任意文件或访问任意网络。

### 11.4 脚本资产

脚本必须具有明确用途、来源、权限和执行条件。

### 11.5 Extension

第三方 Extension 应声明能力范围和执行要求。

### 11.6 完整性验证

Prototype 资产应验证版本、来源和内容完整性。

### 11.7 执行审批

高风险脚本和扩展必须经过额外安全检查和必要审批。

### 11.8 安全隔离

Prototype 代码、模板辅助程序和生成器扩展必须在符合其风险等级的执行环境中运行。

## 12. Generator、Build 与 Test 安全

### 12.1 Generator

Generator 应遵循最小权限，只能访问当前 Generation Run 的授权资源。

### 12.2 Build

Build 应在独立执行环境中完成。

### 12.3 Test

Test 运行环境不得默认获得生产环境访问权限。

### 12.4 Dependency

构建依赖应使用固定版本和锁文件。

### 12.5 Dependency Integrity

应验证依赖来源和完整性，支持漏洞检查和供应链风险评估。

### 12.6 Generated Code

生成代码应作为潜在不可信代码进行处理。

### 12.7 Runtime

运行生成工程时应采用独立运行配置，避免与 Modlattice 核心服务共享高权限环境。

### 12.8 执行结果

Build/Test 成功不代表执行环境安全，安全检查结果必须独立记录。

## 13. Secret 与凭证执行保护

### 13.1 Secret Reference

执行配置只保存 Secret Reference，不保存明文凭证。

### 13.2 Secret 注入

凭证应通过受控机制注入执行环境。

### 13.3 最小暴露

仅向需要的进程提供必要凭证。

### 13.4 生命周期

支持凭证轮换、撤销和过期。

### 13.5 输出脱敏

日志、错误信息、测试报告和 Tool 输出应进行敏感信息过滤。

### 13.6 Secret Exfiltration

执行环境应限制凭证向未经授权网络目标和文件路径传输。

## 14. 执行审计与可观测性

### 14.1 Execution Record

每次重要执行应建立正式执行记录。

### 14.2 审计字段

至少包括：

- executionId。
- toolId。
- principalId。
- agentId。
- taskId。
- projectId。
- targetResources。
- policyVersion。
- sandboxProfile。
- startTime。
- endTime。
- exitStatus。
- securityEvents。

### 14.3 运行日志

支持结构化日志、资源指标和执行追踪。

### 14.4 安全事件

应记录：

- 未授权文件访问。
- 未授权网络访问。
- 命令策略违反。
- 资源配额超限。
- 沙箱异常。
- 凭证访问异常。
- 执行超时。
- 强制终止。

### 14.5 证据保留

重要执行应保存必要的输入版本、执行环境和输出证据。

### 14.6 日志保护

执行主体不能任意修改或删除平台安全审计记录。

## 15. 执行取消、恢复与清理

### 15.1 取消操作

支持用户、管理员和安全策略发起取消。

### 15.2 强制终止

安全事件发生时应支持强制终止相关进程和执行环境。

### 15.3 执行恢复

恢复前必须重新检查：

- Agent 身份。
- Delegation Grant。
- Tool 权限。
- Resource Scope。
- Sandbox Policy。
- 任务输入版本。
- 执行环境完整性。

### 15.4 临时资源清理

任务结束后清理临时文件、进程和无效凭证。

### 15.5 清理失败

清理失败必须形成安全事件，并阻止不安全环境被无条件复用。

## 16. 安全执行策略管理

### 16.1 Execution Profile

建议建立统一 Execution Profile，定义：

- Isolation Level。
- Filesystem Policy。
- Network Policy。
- Process Policy。
- Resource Quota。
- Secret Policy。
- Timeout。
- Audit Policy。

### 16.2 Profile 绑定

Tool、Prototype、Generator、Build 和 Test 可以绑定不同 Profile。

### 16.3 Profile 版本

正式执行应固定 Profile 版本。

### 16.4 策略变更

策略变更应评估对已有执行任务的影响。

### 16.5 紧急策略

平台应支持全局暂停执行、禁用指定 Tool、禁用 Prototype 和限制网络访问。

### 16.6 策略执行主体

安全策略必须由受信任的 Gateway、执行管理器或沙箱基础设施执行。

不得依赖 Agent 自我约束。

## 17. MCP 能力要求

建议提供：

| Tool | 职责 |
|---|---|
| `inspect_tool_security` | 查询 Tool 安全属性 |
| `evaluate_tool_execution` | 评估执行条件 |
| `validate_execution_request` | 验证执行请求 |
| `create_execution_context` | 创建执行上下文 |
| `create_sandbox` | 创建隔离环境 |
| `inspect_sandbox` | 查询沙箱状态 |
| `terminate_execution` | 终止执行 |
| `inspect_execution_policy` | 查询执行策略 |
| `validate_prototype_security` | 验证 Prototype 安全性 |
| `inspect_dependency_risk` | 查询依赖风险 |
| `inspect_execution_evidence` | 查询执行证据 |

上述能力由平台安全服务和执行管理服务提供。

Agent 可以请求执行和查询结果，但不能自行修改平台强制安全策略。

## 18. MVP 实施优先级

### P0

- Tool Identity。
- Tool Permission Check。
- Input Validation。
- Execution Context。
- Execution Timeout。
- Resource Quota。
- Workspace Isolation。
- Path Validation。
- Process Isolation。
- Secret Protection。
- Execution Audit。
- Safe Termination。

### P1

- Container Sandbox。
- Network Egress Control。
- Prototype Security Validation。
- Dependency Integrity。
- Advanced Command Policy。
- Sandbox Reuse Governance。
- Security Event Detection。

### P2

- Strong Isolation Runtime。
- Remote Sandbox。
- Advanced Supply Chain Security。
- Runtime Behavior Monitoring。
- Automated Execution Risk Assessment。
- Enterprise Sandbox Policy Management。

## 19. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Tool Authorization | Tool 调用必须经过授权 |
| AC-02 | Input Validation | Tool 输入执行结构和业务验证 |
| AC-03 | Execution Context | 每次执行具有独立上下文 |
| AC-04 | Risk Control | Tool 风险由平台评估 |
| AC-05 | Sandbox | 不可信执行具有隔离环境 |
| AC-06 | Filesystem Isolation | 执行环境只能访问授权文件 |
| AC-07 | Path Security | 防止路径穿越 |
| AC-08 | Process Security | 命令和进程受到控制 |
| AC-09 | Network Control | 默认限制非必要外部网络访问 |
| AC-10 | Resource Quota | 执行具有资源配额 |
| AC-11 | Secret Protection | 凭证不会无条件暴露给执行任务 |
| AC-12 | Prototype Security | Prototype 执行前经过安全检查 |
| AC-13 | Dependency Security | 支持依赖来源和完整性检查 |
| AC-14 | Execution Audit | 重要执行具有完整审计记录 |
| AC-15 | Safe Termination | 支持取消、强制终止和清理 |
| AC-16 | Fail Safely | 沙箱失效不能降级为不受控执行 |

## 20. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-11-04-D01 | MCP Tool 是能力接口，不是权限授予机制。 |
| MLT-11-04-D02 | 所有受保护 Tool 调用必须经过统一安全网关。 |
| MLT-11-04-D03 | Tool 发现与 Tool 调用授权严格分离。 |
| MLT-11-04-D04 | 每次执行创建独立 Execution Context。 |
| MLT-11-04-D05 | 执行模式依据风险和操作性质选择。 |
| MLT-11-04-D06 | 不可信代码必须在受控隔离环境中执行。 |
| MLT-11-04-D07 | 沙箱初始化失败时禁止降级为宿主机执行。 |
| MLT-11-04-D08 | 文件系统访问采用明确授权和路径边界检查。 |
| MLT-11-04-D09 | 命令执行采用受控进程管理机制。 |
| MLT-11-04-D10 | 外部网络访问默认受限。 |
| MLT-11-04-D11 | 执行任务必须具有资源配额和超时限制。 |
| MLT-11-04-D12 | Prototype、Generator、Build 和 Test 遵循统一执行安全策略。 |
| MLT-11-04-D13 | Secret 通过受控引用和注入机制提供。 |
| MLT-11-04-D14 | 重要执行必须具有可追踪的安全审计记录。 |
| MLT-11-04-D15 | 执行恢复前必须重新检查身份、授权和环境状态。 |

---

**规范结束**