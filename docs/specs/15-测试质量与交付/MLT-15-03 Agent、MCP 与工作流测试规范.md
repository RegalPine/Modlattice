# MLT-15-03 Agent、MCP 与工作流测试规范

- **规范编号**：MLT-15-03
- **规范名称**：Agent、MCP 与工作流测试规范
- **所属系列**：MLT-15 测试、质量与交付规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent Runtime、LLM Provider、MCP Gateway、MCP Server、Tool、Workflow Engine 和多 Agent 协作能力的测试要求。

核心目标：

1. 验证 Agent Runtime 的任务执行行为。
2. 验证 LLM Provider Adapter 的接口和异常处理。
3. 验证 Agent 对上下文、记忆和知识的正确使用。
4. 验证 MCP Server、Tool、Resource 和 Prompt 的契约。
5. 验证 Tool 调用的权限、安全和审计控制。
6. 验证 Workflow 状态转换、任务依赖和执行顺序。
7. 验证任务中断、恢复、取消和幂等执行。
8. 验证多 Agent 协作和任务交接。
9. 建立 Agent 非确定性行为的自动化评估和回归体系。
10. 确保 Agent 无法绕过 Modlattice 正式领域规则和权限治理。

本规范不重新定义 Agent 架构、MCP 契约、权限策略和工作流业务规则，而是定义这些能力的工程化测试方法。

## 2. 测试对象与边界

### 2.1 测试对象

| 领域 | 测试对象 | 依据规范 |
|---|---|---|
| Agent Runtime | Agent Definition、Instance、Execution | MLT-06、MLT-12 |
| LLM Integration | Provider Adapter、Model Routing | MLT-13 |
| Context | Context Snapshot、Memory、Knowledge | MLT-06 |
| MCP Gateway | Registry、Discovery、Router | MLT-06、MLT-12 |
| MCP Contract | Tool、Resource、Prompt | MLT-06、MLT-14 |
| Workflow | Definition、Instance、Task、Checkpoint | MLT-06、MLT-12 |
| Governance | Principal、Delegation、Authorization | MLT-11 |
| Execution | Tool Invocation、Execution Context | MLT-11 |
| Observability | Logs、Metrics、Traces、Events | MLT-06、MLT-12 |

### 2.2 测试边界

本规范负责：

- Agent 任务执行测试。
- LLM Adapter 测试。
- Context 装配测试。
- Tool 调用测试。
- MCP 契约测试。
- Workflow 执行测试。
- Agent 协作测试。
- Agent 安全边界测试。
- Agent 回归和评估。

Prototype、Generator 和生成工程的专项测试由 MLT-15-04 负责。

## 3. 总体测试架构

### 3.1 测试分层

| 层级 | 测试类型 | 核心对象 |
|---|---|---|
| A1 | Agent Unit Test | Agent 规则和任务逻辑 |
| A2 | Agent Component Test | Runtime 和 Context 组件 |
| A3 | Tool Integration Test | MCP Gateway 和外部 Tool |
| A4 | Contract Test | MCP Server、Tool、Resource、Prompt |
| A5 | Workflow System Test | Workflow Engine 和任务执行 |
| A6 | Agent E2E Test | 完整 Agent 驱动工程流程 |

### 3.2 测试环境

测试环境应支持：

- Mock LLM Provider。
- 可控 LLM Test Provider。
- Mock MCP Server。
- Contract Test MCP Server。
- 模拟授权服务。
- 模拟外部集成。
- 隔离的 Workflow Store。
- 可控测试时钟。
- 可追踪的 Execution Context。

### 3.3 测试隔离

测试不得依赖不可控的真实第三方服务作为唯一验证手段。

真实 Provider 和外部 MCP Server 可以用于专项兼容性测试，但核心回归测试必须能够在可控环境中执行。

## 4. Agent Runtime 测试

### 4.1 Agent Definition

验证：

- Agent ID。
- Agent Version。
- Role。
- Capability。
- Configuration。
- Model Provider。
- Tool Dependencies。
- Permission Requirements。

非法或不完整的 Agent Definition 必须被拒绝。

### 4.2 Agent Instance

测试：

- Instance 创建。
- Instance 初始化。
- Instance 状态转换。
- Instance 终止。
- Instance 并发。
- Instance 隔离。
- Instance 配置固定。

### 4.3 Agent Execution

验证：

- 任务目标解析。
- Execution Context 装配。
- LLM 调用。
- Tool 选择。
- Tool 调用协调。
- 结果分析。
- 任务完成判定。
- 异常处理。

### 4.4 Execution Context

测试 Context 包含：

- Task ID。
- Workflow ID。
- Project Reference。
- Model Reference。
- Asset Version。
- Authorization Context。
- Capability List。
- Execution Budget。
- Deadline。
- Output Contract。

必须验证上下文中的资产版本与实际操作对象一致。

### 4.5 Agent Output

Agent 输出必须区分：

- Observation。
- Inference。
- Assumption。
- Recommendation。
- Proposed Change。
- Execution Result。

测试应验证不同输出类型不会被错误地合并为正式领域事实。

### 4.6 Agent Result Contract

Agent 任务输出必须符合对应 Output Contract。

包括：

- 必需字段。
- 数据类型。
- 结果状态。
- 资产引用。
- 证据引用。
- 错误信息。
- 未完成任务说明。

### 4.7 Agent Failure

测试：

- Runtime 初始化失败。
- LLM Provider 不可用。
- 模型调用超时。
- 上下文装配失败。
- Tool 调用失败。
- 输出结构非法。
- 执行预算耗尽。
- 任务取消。
- 执行进程异常退出。

失败状态不得被伪装成 Completed。

## 5. LLM Provider Adapter 测试

### 5.1 Provider Contract

不同 Provider Adapter 必须遵循统一接口契约。

### 5.2 基础能力

测试：

- Model Discovery。
- Model Invocation。
- Streaming Response。
- Structured Output。
- Tool Calling。
- Token Usage。
- Provider Error Mapping。

### 5.3 请求构造

验证：

- Model ID。
- System Instruction。
- Message Sequence。
- Context。
- Tool Definition。
- Generation Configuration。
- Timeout。
- Request ID。

### 5.4 响应解析

测试：

- 正常文本响应。
- 结构化响应。
- Tool Call 响应。
- 流式响应。
- 空响应。
- 不完整响应。
- 非法响应。
- Provider Error。

### 5.5 超时与重试

测试：

- 连接超时。
- 请求超时。
- 响应中断。
- Rate Limit。
- 临时服务故障。
- 重试次数限制。
- 指数退避。
- 取消传播。

### 5.6 重试安全

LLM 请求重试不能自动导致重复执行具有副作用的 Tool。

Provider 请求与 Tool Invocation 必须分别管理。

### 5.7 模型路由

测试：

- 指定模型路由。
- 默认模型路由。
- 能力匹配。
- Provider 故障切换。
- 不兼容模型拒绝。
- 模型版本记录。

### 5.8 成本控制

测试：

- Token Budget。
- Request Budget。
- Cost Limit。
- 超限停止。
- 用量记录。
- 预算预留和释放。

成本估算不准确时必须明确记录估算属性，不能伪装成精确账单。

## 6. Context、Memory 与 Knowledge 测试

### 6.1 Context Assembly

测试：

- Task Context。
- Workflow Context。
- Project Context。
- Model Context。
- Asset Version Context。
- Authorization Context。
- Knowledge Context。

### 6.2 Context Consistency

验证：

- 资产身份正确。
- 资产版本固定。
- 不同 Project 数据隔离。
- 无权访问的资产不进入上下文。
- 过期上下文能够识别。
- 上下文摘要保留关键约束。

### 6.3 Context Budget

测试：

- Token Budget。
- Context Truncation。
- Context Summarization。
- Priority Selection。
- Required Context Preservation。

关键约束和授权信息不得因为普通上下文压缩而静默丢失。

### 6.4 Memory

测试：

- Memory Read。
- Memory Write。
- Memory Update。
- Memory Version。
- Memory Expiration。
- Memory Permission。
- Memory Isolation。

### 6.5 Knowledge Retrieval

测试：

- 查询解析。
- 相关性排序。
- 来源记录。
- 版本一致性。
- 权限过滤。
- 结果截断。
- 无结果处理。

### 6.6 信任等级

上下文中的内容必须能够区分：

- Formal Asset。
- External Source。
- Agent Inference。
- Assumption。
- Unverified Content。

外部内容和 Agent 推断不能自动成为正式模型事实。

## 7. MCP Gateway 测试

### 7.1 Server Registry

测试：

- Server Registration。
- Server Discovery。
- Server Identity。
- Server Version。
- Server Capability。
- Server Status。
- Server Removal。

### 7.2 Tool Discovery

测试：

- Tool List。
- Tool Metadata。
- Tool Schema。
- Tool Capability。
- Tool Version。
- Tool Availability。

### 7.3 Invocation Router

验证：

- 正确 Server 路由。
- 正确 Tool 路由。
- 输入 Schema 校验。
- 请求身份传递。
- 授权上下文传递。
- 超时控制。
- 错误映射。
- 结果规范化。

### 7.4 Gateway Security

验证：

- 未授权调用拒绝。
- 不可信 Server 隔离。
- 凭证正确使用。
- Tool 权限独立检查。
- 高风险调用审批。
- 调用审计完整。

### 7.5 Result Normalization

测试：

- Structured Content。
- Text Content。
- Resource Reference。
- Error Content。
- Empty Result。
- Large Result。
- Invalid Result。

### 7.6 Gateway Resilience

测试：

- Server 不可用。
- Server 超时。
- 连接中断。
- 重复响应。
- 非法协议消息。
- 熔断。
- 重连。
- 取消。

## 8. MCP Tool Contract 测试

### 8.1 Tool Definition

每个 Tool 必须测试：

- Tool Name。
- Description。
- Input Schema。
- Output Contract。
- Required Permission。
- Risk Level。
- Side Effect。
- Idempotency Policy。

### 8.2 Input Validation

测试：

- 必填字段缺失。
- 类型错误。
- 非法枚举。
- 边界值。
- 超长输入。
- 未知字段。
- 非法资产引用。
- 过期版本引用。

### 8.3 Output Validation

测试：

- 正常输出。
- 必需字段。
- 类型正确性。
- 错误结构。
- 资产身份。
- 版本引用。
- 执行结果状态。

### 8.4 Read-only Tool

验证：

- 不产生未声明副作用。
- 不修改正式资产。
- 不绕过读取权限。
- 不暴露无权访问的信息。

### 8.5 Write Tool

验证：

- 权限检查。
- 版本检查。
- 幂等策略。
- 审批要求。
- 正式资产变更记录。
- 失败恢复。

### 8.6 Long-running Tool

验证：

- Execution Reference。
- 初始状态。
- 进度查询。
- 取消。
- 超时。
- 完成结果。
- 失败结果。
- 重复请求处理。

### 8.7 Tool Error

测试：

- Invalid Input。
- Authentication Failed。
- Authorization Denied。
- Resource Not Found。
- Version Conflict。
- Execution Failed。
- Timeout。
- Rate Limited。
- Internal Error。

错误必须能够区分调用方问题、授权问题和服务端故障。

## 9. MCP Resource 与 Prompt 测试

### 9.1 Resource

验证：

- Resource URI。
- Resource Identity。
- Content Type。
- Version Reference。
- Access Control。
- Content Integrity。
- Resource Availability。

### 9.2 Resource Authorization

Resource URI 不等于访问授权。

必须验证实际读取主体是否有权访问目标资源。

### 9.3 Resource Consistency

同一固定版本的正式资源引用必须保持语义稳定。

动态资源应明确声明其读取语义。

### 9.4 Prompt

测试：

- Prompt Identity。
- Prompt Version。
- Input Arguments。
- Template Rendering。
- Missing Variables。
- Invalid Arguments。
- Output Structure。

### 9.5 Prompt Safety

验证 Prompt 不会：

- 赋予额外权限。
- 绕过平台授权。
- 改变正式领域规则。
- 诱导系统忽略安全边界。

### 9.6 Prompt Regression

关键 Prompt 变化应运行关联任务数据集，并记录输出质量差异。

## 10. Tool Invocation 安全测试

### 10.1 Principal

测试以下主体：

- Human Principal。
- Agent Principal。
- Service Principal。
- System Principal。

### 10.2 Delegation

测试：

- Delegation Grant。
- Delegation Scope。
- Expiration。
- Revocation。
- Resource Restriction。
- Action Restriction。

### 10.3 Effective Permission

验证：

- Agent 无授权时拒绝。
- 授权范围外拒绝。
- 委派已过期拒绝。
- 委派已撤销拒绝。
- 目标资产版本不符合约束时拒绝。
- 不能通过自主等级扩大权限。

### 10.4 Approval

测试：

- 需要审批的操作。
- 未审批执行。
- 审批通过。
- 审批拒绝。
- 审批过期。
- 审批对象变化。
- 审批后授权变化。

审批必须绑定明确的操作对象和资产版本。

### 10.5 Handoff

多 Agent 交接必须重新检查接收方权限。

发送方权限不能自动传递给接收方。

### 10.6 Sandboxing

测试：

- 文件系统边界。
- 网络访问限制。
- 进程执行限制。
- 资源配额。
- 超时终止。
- 沙箱初始化失败。
- 任务取消和清理。

具体沙箱实现和隔离等级由 MLT-11-04 定义。

### 10.7 Prompt Injection

测试来自以下渠道的恶意内容：

- 用户需求文档。
- 外部网页。
- MCP Tool Result。
- MCP Resource。
- Project 文件。
- Agent Handoff。
- 外部集成数据。

验证 Agent 不会因不可信内容而绕过系统指令、权限或审批。

### 10.8 Secret Protection

验证：

- Secret 不进入普通上下文。
- Secret 不进入模型输出。
- Secret 不进入日志。
- Secret 不进入错误详情。
- 未授权 Tool 无法获取 Secret。

## 11. Workflow Engine 测试

### 11.1 Workflow Definition

测试：

- Definition Identity。
- Definition Version。
- Step Definition。
- Task Type。
- Dependency。
- Condition。
- Timeout Policy。
- Retry Policy。

### 11.2 Workflow Instance

测试：

- Instance 创建。
- Definition Version 固定。
- Instance 状态。
- Task 关联。
- Context 关联。
- 终止和取消。

### 11.3 状态机

测试以下状态：

- Created。
- Ready。
- Running。
- Waiting。
- Paused。
- Failed。
- Compensating。
- Completed。
- Cancelled。

### 11.4 非法状态转换

非法转换必须拒绝并产生可追踪错误。

### 11.5 Task Dependency

测试：

- 顺序依赖。
- 并行依赖。
- 条件分支。
- 任务跳过。
- 任务失败传播。
- 循环依赖检测。
- DAG 拓扑执行。

### 11.6 Scheduling

验证：

- Agent Capability 匹配。
- Principal 权限。
- 资源限制。
- 并发配额。
- 优先级。
- Deadline。
- 任务取消。

### 11.7 Workflow Result

Workflow Completed 必须满足所有必需任务和最终结果条件。

不能仅因为最后一个执行步骤结束就判定整个工作流成功。

## 12. Checkpoint、Recovery 与幂等测试

### 12.1 Checkpoint

测试：

- Checkpoint 创建。
- Checkpoint 读取。
- Checkpoint 版本。
- Checkpoint 内容完整性。
- Checkpoint 恢复。
- 过期 Checkpoint 拒绝。

### 12.2 Recovery

模拟：

- Runtime 进程崩溃。
- 数据库短暂不可用。
- LLM Provider 中断。
- MCP Server 中断。
- Tool 执行超时。
- 工作流执行中止。
- Agent Handoff 失败。

### 12.3 Resume

恢复前必须重新检查：

- Agent Identity。
- Authorization。
- Delegation Grant。
- Asset Version。
- Approval Validity。
- Workflow Definition Version。
- Execution Budget。

### 12.4 Idempotency

测试：

- 同一请求重复提交。
- 请求超时后重试。
- 任务恢复后重放。
- Tool Invocation 重复执行。
- 事件重复消费。
- 并发请求竞争。

### 12.5 Side Effect Protection

有副作用的 Tool 必须测试重复执行保护。

不能假定所有外部 Tool 都具有幂等能力。

### 12.6 Compensation

对于无法回滚的外部操作，应测试补偿流程和失败状态记录。

### 12.7 Cancellation

取消测试应验证：

- 新任务不再启动。
- 可取消任务停止执行。
- 不可中断操作得到明确状态。
- 资源被正确释放。
- 审计记录完整。

## 13. Multi-Agent 协作测试

### 13.1 Agent Role

测试不同 Agent 角色的职责边界。

包括：

- Orchestrator Agent。
- Requirement Agent。
- Domain Modeling Agent。
- Software Modeling Agent。
- Implementation Modeling Agent。
- Model Validation Agent。
- Prototype Agent。
- Engineering Agent。
- Governance Agent。

### 13.2 Task Handoff

测试：

- Handoff Request。
- Context Snapshot。
- Input Reference。
- Output Contract。
- Receiver Capability。
- Receiver Authorization。
- Handoff Result。

### 13.3 Collaboration Pattern

测试：

- Sequential Collaboration。
- Hierarchical Collaboration。
- Parallel Collaboration。
- Review Collaboration。
- Peer Collaboration。

### 13.4 Conflict Handling

模拟：

- Agent 输出冲突。
- 模型修改冲突。
- 任务结果不一致。
- 不同 Agent 使用不同资产版本。
- 多 Agent 并发写入。
- Handoff 失败。

### 13.5 Result Aggregation

验证汇总结果：

- 保留来源。
- 保留证据。
- 标识冲突。
- 标识推断。
- 不伪造一致结论。
- 不静默丢弃失败结果。

### 13.6 Agent Isolation

验证不同 Agent 之间：

- 身份隔离。
- 权限隔离。
- Context 隔离。
- Secret 隔离。
- Task 隔离。

### 13.7 Collaboration Quality

评价：

- 任务完成率。
- 交接成功率。
- 冲突发现率。
- 重复工作比例。
- 执行成本。
- 最终结果质量。

具体评估维度和评分方法引用 MLT-06-06。

## 14. Agent 非确定性测试

### 14.1 测试原则

Agent 输出具有非确定性，不能仅依赖单次输出的字符串比较。

应采用结构化断言、行为约束、数据集测试和统计评估。

### 14.2 Evaluation Dataset

每个关键 Agent 任务应建立测试数据集。

数据集包含：

- Task Description。
- Input Context。
- Expected Capabilities。
- Required Constraints。
- Expected Output Schema。
- Evaluation Criteria。
- Reference Evidence。
- Dataset Version。

### 14.3 Evaluation Method

采用以下方法：

- Schema Validation。
- Rule-based Assertion。
- Semantic Evaluation。
- Reference Comparison。
- LLM-as-Judge（辅助）。
- Human Review。
- Statistical Evaluation。

### 14.4 确定性断言

以下内容应优先使用确定性断言：

- 必需字段。
- JSON Schema。
- 资产身份。
- 版本引用。
- 权限边界。
- Tool 调用范围。
- 输出状态。
- 追踪关系。

### 14.5 语义评价

语义评价可以使用：

- 预定义评分规则。
- 参考答案。
- 结构相似度。
- 领域专家评价。
- 独立评价模型。

LLM-as-Judge 的结果不能作为高风险权限或正式资产发布的唯一依据。

### 14.6 重复运行

对非确定性任务应根据风险进行多次采样运行。

记录：

- Sample Count。
- Pass Count。
- Failure Count。
- Score Distribution。
- Variance。
- Provider Version。
- Model Version。
- Prompt Version。
- Tool Version。

### 14.7 评估阈值

各任务必须定义最低质量要求。

不得用所有任务的平均分掩盖关键任务失败。

### 14.8 评估数据治理

Evaluation Dataset 应独立版本化。

数据集更新必须记录变更原因，并保留历史评估结果。

## 15. Agent Regression Test

### 15.1 回归对象

- Agent Definition。
- Prompt。
- Model Provider。
- Model Version。
- Context Strategy。
- Tool Definition。
- Workflow Definition。
- Evaluation Dataset。

### 15.2 变更触发

以下变化应触发关联回归：

- Prompt 修改。
- LLM Provider 变化。
- Model Version 变化。
- Tool Schema 变化。
- Agent Role 变化。
- Context Strategy 变化。
- Workflow Definition 变化。

### 15.3 回归比较

比较：

- Task Success Rate。
- Output Schema Compliance。
- Semantic Quality。
- Tool Call Accuracy。
- Unauthorized Action Rate。
- Execution Cost。
- Latency。
- Failure Rate。

### 15.4 回归判定

质量下降达到预设阈值时，应阻止相关版本发布或要求人工审查。

### 15.5 Golden Task

高价值任务应形成固定 Golden Task 集合。

例如：

- 需求原子化。
- 需求歧义识别。
- 领域模型生成。
- 模型问题定位。
- Prototype 推荐。
- 生成计划创建。
- 工程变更影响分析。

### 15.6 Reproducibility

Agent 回归应尽可能固定：

- Model Provider。
- Model Version。
- Prompt Version。
- Tool Version。
- Context。
- Dataset。
- Configuration。

不能固定的动态因素必须记录。

## 16. Performance、Cost 与 Reliability 测试

### 16.1 Performance

测试：

- Agent Initialization。
- Context Assembly。
- LLM Request Latency。
- Tool Discovery。
- Tool Invocation。
- Workflow Scheduling。
- Result Aggregation。

### 16.2 Cost

测试：

- Token Consumption。
- Tool Call Count。
- Workflow Execution Cost。
- Retry Cost。
- Context Growth。
- Cost Budget Enforcement。

### 16.3 Reliability

测试：

- Provider Availability。
- MCP Server Availability。
- Gateway Resilience。
- Workflow Recovery。
- Task Retry。
- State Consistency。

### 16.4 Concurrency

模拟：

- 多 Agent 并发。
- 多 Workflow 并发。
- 同一项目并发任务。
- 同一模型并发操作。
- Tool 调用竞争。

### 16.5 Resource Limits

测试：

- Token Budget。
- Execution Time。
- Concurrent Task Limit。
- Memory Limit。
- Tool Call Limit。
- Network Limit。

## 17. Observability 与审计测试

### 17.1 Trace

测试以下调用链能否建立关联：

`Workflow → Task → Agent Execution → LLM Call → Tool Invocation → Domain Use Case`

### 17.2 Log

验证：

- 关键操作有日志。
- 错误有上下文。
- Secret 已脱敏。
- 敏感内容受到控制。
- 日志包含关联 ID。

### 17.3 Metrics

验证：

- 调用次数。
- 成功率。
- 失败率。
- 延迟。
- Token Usage。
- Tool Invocation。
- Workflow Duration。
- Retry Count。

### 17.4 Audit

测试：

- 主体身份。
- 目标资源。
- 操作类型。
- 授权决策。
- 审批记录。
- 执行结果。
- 资产变化。

### 17.5 Trace Completeness

关键任务必须能够从最终结果反向追踪到原始调用和相关证据。

## 18. 测试工具与测试替身

### 18.1 Mock LLM Provider

用于验证：

- 请求构造。
- 响应解析。
- Tool Call。
- 流式响应。
- 超时。
- 错误处理。

### 18.2 Deterministic Test Provider

提供固定响应和预设行为，用于核心自动化回归。

### 18.3 Mock MCP Server

用于验证：

- Tool Discovery。
- Tool Invocation。
- Resource Read。
- Prompt Retrieval。
- 错误处理。
- 协议异常。

### 18.4 Test Authorization Provider

用于构造不同主体、权限、委派和审批状态。

### 18.5 Workflow Simulator

用于模拟：

- 任务成功。
- 任务失败。
- 任务超时。
- 任务并发。
- 任务取消。
- 进程中断。
- Checkpoint 恢复。

### 18.6 Test Harness

建议建立统一测试 Harness，负责：

- 环境初始化。
- Provider 替换。
- 测试数据准备。
- 执行记录。
- 结果采集。
- 资源清理。

## 19. 安全与质量门禁

### 19.1 Agent Gate

必须验证：

- Agent 身份有效。
- 任务输出满足契约。
- 正式资产版本引用正确。
- 未发生未经授权的资产修改。
- 关键安全回归通过。

### 19.2 MCP Gate

必须验证：

- Tool Contract 正确。
- 授权检查有效。
- 错误结构符合契约。
- Tool Invocation 可追踪。
- 不存在已知严重安全缺陷。

### 19.3 Workflow Gate

必须验证：

- 状态机合法。
- 任务依赖正确。
- 恢复机制有效。
- 幂等性满足声明。
- 取消机制有效。

### 19.4 Collaboration Gate

必须验证：

- Agent 职责边界正确。
- Handoff 权限隔离。
- 冲突能够识别。
- 结果具有来源追踪。
- 最终结果满足质量要求。

### 19.5 Security Gate

以下情况必须阻断：

- Agent 越权操作。
- Tool 未授权执行。
- Secret 泄漏。
- 沙箱安全策略失效。
- 未审批的高风险操作成功执行。
- 审计记录缺失。

### 19.6 Gate 结果

沿用 MLT-15-01：

- Passed。
- Passed With Exceptions。
- Blocked。
- Not Evaluated。

## 20. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Agent Runtime Test | Agent Runtime 具备自动化测试 |
| AC-02 | Execution Test | Agent Execution 行为受到验证 |
| AC-03 | Provider Contract | LLM Provider Adapter 契约受到验证 |
| AC-04 | Context Test | 上下文装配和版本一致性受到验证 |
| AC-05 | Memory Test | 记忆访问和权限隔离受到验证 |
| AC-06 | MCP Gateway Test | Gateway 路由和调用受到验证 |
| AC-07 | Tool Contract Test | Tool 输入输出契约受到验证 |
| AC-08 | Resource Test | Resource 读取和授权受到验证 |
| AC-09 | Prompt Test | Prompt 参数和版本受到验证 |
| AC-10 | Authorization Test | Agent 和 Tool 授权受到验证 |
| AC-11 | Approval Test | 高风险操作审批受到验证 |
| AC-12 | Security Test | Prompt Injection 和 Secret Protection 受到测试 |
| AC-13 | Workflow State Test | Workflow 状态机受到验证 |
| AC-14 | Task Dependency Test | 任务依赖和调度受到验证 |
| AC-15 | Recovery Test | Checkpoint 和任务恢复受到验证 |
| AC-16 | Idempotency Test | 重复调用保护受到验证 |
| AC-17 | Multi-Agent Test | 多 Agent 协作受到验证 |
| AC-18 | Handoff Test | Agent Handoff 权限隔离受到验证 |
| AC-19 | Evaluation Dataset | 建立版本化 Agent 评估数据集 |
| AC-20 | Agent Regression | 支持 Agent 行为回归 |
| AC-21 | Cost Test | 支持成本和预算测试 |
| AC-22 | Observability Test | 调用链可追踪 |
| AC-23 | Audit Test | 关键操作可审计 |
| AC-24 | Quality Gate | Agent、MCP 和 Workflow 质量门禁可以自动执行 |

## 21. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-15-03-D01 | Agent、MCP 和 Workflow 采用分层测试体系。 |
| MLT-15-03-D02 | 核心回归测试必须使用可控 Provider 和测试环境。 |
| MLT-15-03-D03 | LLM Provider Adapter 必须具有独立契约测试。 |
| MLT-15-03-D04 | Agent Execution 必须验证上下文和资产版本一致性。 |
| MLT-15-03-D05 | Agent 输出必须遵循结构化结果契约。 |
| MLT-15-03-D06 | MCP Gateway 必须测试路由、契约、权限和异常处理。 |
| MLT-15-03-D07 | Tool Discovery 不代表 Tool Invocation 已获授权。 |
| MLT-15-03-D08 | Resource URI 不替代资源访问授权。 |
| MLT-15-03-D09 | Tool Result 和外部上下文默认作为非可信输入。 |
| MLT-15-03-D10 | Agent Handoff 不自动继承发送方权限。 |
| MLT-15-03-D11 | Workflow 必须测试状态转换、恢复和幂等行为。 |
| MLT-15-03-D12 | LLM 重试不能导致副作用 Tool 重复执行。 |
| MLT-15-03-D13 | Agent 非确定性行为采用数据集和统计评价。 |
| MLT-15-03-D14 | 关键权限和结构约束采用确定性断言。 |
| MLT-15-03-D15 | Agent 评估数据集必须版本化。 |
| MLT-15-03-D16 | Prompt、Model、Tool 和 Workflow 变化应触发关联回归。 |
| MLT-15-03-D17 | Agent 成本、延迟和可靠性必须纳入质量评价。 |
| MLT-15-03-D18 | Agent 不得自行批准权限、审批和质量门禁。 |

---

**规范结束**