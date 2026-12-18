# MLT-06-02 Agent 工作流编排、任务规划与执行规范

- **规范编号**：MLT-06-02
- **规范名称**：Agent 工作流编排、任务规划与执行规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 的 Agent 工作流编排、任务规划、执行调度和异常恢复机制。

核心目标：

1. 将用户目标转化为结构化工作流。
2. 建立工作流、任务和执行实例之间的关系。
3. 支持单 Agent 和多 Agent 任务编排。
4. 支持任务依赖、条件分支和并行执行。
5. 管理 Agent 执行状态与结果。
6. 支持检查点、暂停、恢复和重试。
7. 确保执行过程可追踪、可验证和可治理。

## 2. 核心概念

### 2.1 Workflow Definition

Workflow Definition 是可复用的工作流定义，描述流程阶段、任务类型、依赖关系和执行条件。

### 2.2 Workflow Instance

Workflow Instance 是基于 Workflow Definition 创建的一次实际执行实例。

### 2.3 Agent Task

Agent Task 是工作流中的基本执行单元，具有明确目标、输入、输出和执行责任。

### 2.4 Task Plan

Task Plan 是 Agent 根据用户目标和当前上下文生成的任务计划。

### 2.5 Execution Run

Execution Run 是一次实际执行过程，记录任务调用、工具调用、结果和状态。

### 2.6 Checkpoint

Checkpoint 是工作流在特定阶段保存的可恢复状态。

### 2.7 Handoff

Handoff 是不同 Agent、执行节点或人工参与者之间的结构化任务交接。

## 3. 工作流总体架构

### 3.1 逻辑结构

```text
User Goal
    |
    v
Goal Understanding
    |
    v
Task Planning
    |
    v
Workflow Definition
    |
    v
Workflow Instance
    |
    v
Task Scheduling
    |
    +--------------------+
    |         |          |
    v         v          v
 Agent A   Agent B    Agent C
    |         |          |
    +---------+----------+
              |
              v
       Result Collection
              |
              v
       Validation / Review
              |
              v
       Workflow Completion
```

### 3.2 职责分层

| 层次 | 职责 |
|---|---|
| Goal Layer | 理解用户目标 |
| Planning Layer | 生成任务计划 |
| Workflow Layer | 管理流程结构和状态 |
| Scheduling Layer | 调度任务和 Agent |
| Execution Layer | 执行任务及工具调用 |
| Validation Layer | 检查执行结果 |
| Governance Layer | 控制权限、审批和审计 |

### 3.3 设计约束

工作流编排不应与具体 Agent 模型供应商或 MCP Server 实现绑定。

工作流定义必须能够独立表达任务依赖和执行语义。

## 4. 目标理解与任务规划

### 4.1 目标输入

目标输入可以来自：

- 用户自然语言指令。
- 已有 Requirement Baseline。
- 项目执行请求。
- 模型变更请求。
- Prototype 生成请求。
- 工程验证请求。

### 4.2 目标结构化

目标应被转换为：

- Objective。
- Scope。
- Constraints。
- Input References。
- Expected Outputs。
- Acceptance Conditions。
- Authorization Requirements。

### 4.3 任务分解

Agent 应根据目标生成具有明确边界的子任务。

任务分解应满足：

- 目标明确。
- 输入可定位。
- 输出可验证。
- 依赖可识别。
- 责任可分配。
- 权限可检查。

### 4.4 计划质量

Task Plan 应说明：

- 任务为什么需要执行。
- 任务之间如何依赖。
- 哪些任务可以并行。
- 哪些任务需要人工确认。
- 哪些任务具有风险。
- 失败时如何恢复。

## 5. Workflow Definition

### 5.1 基本结构

Workflow Definition 至少包含：

- Workflow Definition ID。
- Name。
- Version。
- Description。
- Trigger。
- Input Schema。
- Task Definitions。
- Dependency Graph。
- Execution Policy。
- Output Schema。
- Completion Conditions。

### 5.2 工作流版本

Workflow Definition 必须支持版本管理。

已经启动的 Workflow Instance 应固定其使用的定义版本，避免执行过程中定义变化造成语义不一致。

### 5.3 工作流类型

- Requirement Workflow。
- Modeling Workflow。
- Validation Workflow。
- Prototype Workflow。
- Generation Workflow。
- Verification Workflow。
- End-to-End Engineering Workflow。

### 5.4 可复用性

常见工作流可以定义为标准模板。

Agent 可以选择模板并调整允许配置的参数，但不能绕过平台定义的关键安全约束。

## 6. Workflow Instance

### 6.1 实例属性

至少包括：

- Workflow ID。
- Definition Reference。
- Definition Version。
- Project Reference。
- Initiator。
- Input References。
- Execution Context。
- Current State。
- Start Time。
- Completion Time。

### 6.2 实例隔离

不同项目、不同执行请求之间应保持独立的执行上下文。

工作流不得未经授权读取其他项目的私有资产。

### 6.3 实例关联

支持关联：

- Requirement Baseline。
- Model Version。
- Prototype Version。
- Generation Plan。
- Project。
- Verification Result。

关键资产引用必须固定身份和版本。

## 7. Agent Task 规范

### 7.1 任务结构

每个任务至少包含：

- Task ID。
- Workflow ID。
- Task Type。
- Objective。
- Assigned Agent。
- Input References。
- Expected Output。
- Dependencies。
- Permission Scope。
- Execution Policy。
- Status。

### 7.2 任务类型

- Analysis Task。
- Planning Task。
- Modeling Task。
- Validation Task。
- Transformation Task。
- Generation Task。
- Verification Task。
- Approval Task。
- Review Task。

### 7.3 任务粒度

任务应足够小，以便独立执行和验证。

但不应将简单操作过度拆分为大量 Agent Task，增加调度和上下文传递成本。

### 7.4 任务结果

任务完成时必须提供：

- Result Status。
- Output References。
- Validation Evidence。
- Execution Metadata。
- Warnings。
- Errors。

只有具备必要结果证据的任务才能进入 Completed 状态。

## 8. 任务依赖与调度

### 8.1 依赖类型

- Sequential Dependency。
- Parallel Dependency。
- Conditional Dependency。
- Approval Dependency。
- Review Dependency。

### 8.2 依赖图

任务依赖应形成可分析的有向图。

强依赖图原则上必须无环。

发现循环依赖时，应在执行前生成计划错误。

### 8.3 并行执行

允许在输入和权限互不冲突时并行执行任务。

并行任务应具备：

- 独立输入。
- 明确输出。
- 资源边界。
- 失败隔离机制。

### 8.4 条件分支

支持基于以下条件进行分支：

- 任务结果。
- 验证结果。
- 用户决策。
- 审批状态。
- 输入条件。
- 业务规则。

条件必须能够被解释和审计。

### 8.5 调度策略

调度可以考虑：

- 优先级。
- 任务依赖。
- Agent 能力。
- 资源限制。
- 权限范围。
- 执行成本。
- 风险等级。

## 9. Agent 分配与协作

### 9.1 Agent Capability

Agent 必须声明可执行的能力范围。

例如：

- Requirement Analysis。
- Domain Modeling。
- Software Modeling。
- Model Validation。
- Prototype Selection。
- Engineering Generation。

### 9.2 Agent Selection

任务分配应匹配：

- 任务类型。
- 所需能力。
- 输入格式。
- 权限要求。
- 可用资源。
- 执行约束。

### 9.3 多 Agent 协作

支持：

- Orchestrator 分配专业任务。
- 专业 Agent 并行执行。
- 独立 Agent 审查。
- 结果汇总。
- 冲突升级。

### 9.4 协作冲突

不同 Agent 给出不同结论时，应保留各自的依据和结果。

Orchestrator 可以组织比较和提出建议，但不得将未经验证的多数意见视为正式事实。

## 10. Handoff 任务交接

### 10.1 交接内容

必须包含：

- Source Task。
- Target Task。
- Handoff Reason。
- Completed Work。
- Input References。
- Output References。
- Unresolved Issues。
- Assumptions。
- Risks。
- Required Actions。

### 10.2 交接条件

- 上游任务达到允许交接的状态。
- 输出资产已持久化或具有可靠引用。
- 必要上下文已提供。
- 下游任务具备相应权限。

### 10.3 交接失败

交接失败时不得丢弃上游任务结果。

应支持重试、重新分配或人工接管。

## 11. 工作流状态管理

### 11.1 Workflow 状态

- Created。
- Ready。
- Running。
- Waiting。
- Paused。
- Blocked。
- Failed。
- Completed。
- Cancelled。

### 11.2 状态说明

| 状态 | 含义 |
|---|---|
| Created | 实例已创建 |
| Ready | 满足启动条件 |
| Running | 正在执行 |
| Waiting | 等待外部结果 |
| Paused | 主动暂停 |
| Blocked | 存在阻断条件 |
| Failed | 执行失败 |
| Completed | 满足完成条件 |
| Cancelled | 已取消 |

### 11.3 状态转换

状态转换必须受工作流规则约束。

不得通过简单修改状态字段跳过必要任务或审批。

### 11.4 完成条件

Workflow Completed 必须满足：

- 必需任务已完成。
- 关键输出已经持久化。
- 必要验证已经通过。
- 审批条件已经满足。
- 不存在未处理的阻断问题。

## 12. 检查点与恢复

### 12.1 Checkpoint 内容

至少包括：

- Workflow State。
- Completed Tasks。
- Pending Tasks。
- Input References。
- Output References。
- Execution Metadata。
- Dependency State。
- Approval State。

### 12.2 检查点策略

可以在以下阶段创建检查点：

- 阶段完成。
- 重要资产持久化。
- 用户审批完成。
- 工程生成完成。
- 验证阶段完成。

### 12.3 恢复机制

支持：

- Resume。
- Retry。
- Replan。
- Reassign。
- Rollback。
- Cancel。

### 12.4 恢复约束

恢复执行时必须检查输入资产版本是否仍然有效。

若依赖资产已发生变化，应重新执行影响分析。

### 12.5 幂等执行

对于可重试操作，应支持幂等标识。

对不可逆操作，应采用明确确认、执行记录和结果核查机制。

## 13. 异常处理

### 13.1 异常分类

- Planning Error。
- Agent Unavailable。
- Tool Error。
- Dependency Error。
- Validation Error。
- Permission Denied。
- Approval Timeout。
- Resource Exhaustion。
- Execution Timeout。
- Output Persistence Failure。

### 13.2 恢复策略

| 异常 | 建议处理 |
|---|---|
| Agent 不可用 | 重新分配 |
| Tool 调用失败 | 有限重试 |
| 依赖失败 | 阻塞下游任务 |
| 验证失败 | 修正或重新规划 |
| 权限不足 | 申请授权或停止 |
| 审批超时 | 提醒或暂停 |
| 资源不足 | 延迟或调整计划 |
| 持久化失败 | 保留执行状态并恢复写入 |

### 13.3 重试策略

重试必须设置次数和适用条件。

不可重试错误不得无限重复执行。

### 13.4 人工接管

当自动恢复无法解决问题时，应支持人工接管，并提供完整执行上下文。

## 14. 工作流审计与可观测性

必须记录：

- Workflow Definition。
- Workflow Instance。
- Task Execution。
- Agent Assignment。
- MCP Tool Invocation。
- Input and Output References。
- State Transition。
- Retry History。
- Approval Record。
- Validation Result。
- Error Information。

支持按照 Workflow、Task、Agent 和 Project 查询执行历史。

## 15. MCP 能力要求

建议提供：

- `create_workflow`
- `get_workflow`
- `start_workflow`
- `pause_workflow`
- `resume_workflow`
- `cancel_workflow`
- `create_task_plan`
- `create_agent_task`
- `assign_agent_task`
- `get_task_status`
- `get_workflow_execution`
- `create_checkpoint`
- `resume_from_checkpoint`
- `retry_task`
- `reassign_task`
- `get_workflow_report`

涉及状态变更和执行操作的工具必须执行权限检查。

## 16. MVP 实施范围

首期必须支持：

- Workflow Definition。
- Workflow Instance。
- Agent Task。
- 基本任务依赖。
- 顺序执行。
- 有限并行执行。
- Agent 分配。
- 任务交接。
- 工作流状态管理。
- 检查点。
- 暂停和恢复。
- 有限重试。
- 执行记录。
- 基本人工接管。

暂缓：

- 大规模分布式 Agent 调度。
- 复杂动态工作流自适应优化。
- 跨组织工作流协作。
- 自动化资源成本最优化。
- 高复杂度事件驱动工作流市场。

## 17. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | 目标规划 | 用户目标能够转换为结构化任务计划 |
| AC-02 | 工作流定义 | 支持可版本化 Workflow Definition |
| AC-03 | 工作流实例 | 支持独立执行实例 |
| AC-04 | 任务管理 | 支持任务身份、输入、输出和状态 |
| AC-05 | 任务依赖 | 支持顺序、并行和条件依赖 |
| AC-06 | Agent 分配 | 能根据能力和权限分配任务 |
| AC-07 | 任务交接 | 支持结构化 Handoff |
| AC-08 | 状态管理 | 支持完整工作流状态转换 |
| AC-09 | 检查点 | 支持执行状态持久化 |
| AC-10 | 恢复机制 | 支持暂停、恢复、重试和重新分配 |
| AC-11 | 幂等性 | 重试不会造成非预期重复操作 |
| AC-12 | 可观测性 | 可以查询完整执行记录 |

## 18. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-02-D01 | Workflow Definition 与 Workflow Instance 分离。 |
| MLT-06-02-D02 | Agent Task 是工作流的基本执行单元。 |
| MLT-06-02-D03 | 工作流必须支持版本固定。 |
| MLT-06-02-D04 | 任务依赖采用显式有向图表达。 |
| MLT-06-02-D05 | Agent 分配必须考虑能力和权限。 |
| MLT-06-02-D06 | 任务交接必须保留正式资产引用。 |
| MLT-06-02-D07 | 工作流状态转换必须受规则约束。 |
| MLT-06-02-D08 | 长时间执行必须支持检查点和恢复。 |
| MLT-06-02-D09 | 可重试操作必须考虑幂等性。 |
| MLT-06-02-D10 | 工作流执行必须具备完整审计和可观测性。 |

---

**规范结束**