# MLT-10-04 Agent 协作界面与任务交互规范

- **规范编号**：MLT-10-04
- **规范名称**：Agent 协作界面与任务交互规范
- **所属系列**：MLT-10 产品交互与工作台规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent 协作界面、任务交互、执行监控、Tool 调用展示、人工确认和结果审查的交互要求。

核心目标：

1. 建立统一的 Agent 协作入口。
2. 让 Agent 任务与 Project、Requirement、Model、Prototype 和 Engineering 资产保持关联。
3. 支持从自然语言目标到结构化任务计划的交互。
4. 让 Agent 执行过程可观察、可审查、可恢复。
5. 区分 Agent 建议、任务计划、正式变更和执行结果。
6. 建立人工确认和风险审批交互。
7. 支持多 Agent 协作的过程透明性。
8. 避免产品退化为普通聊天机器人界面。

## 2. Agent 交互设计原则

### 2.1 Task-Centric

Agent 交互以任务为核心，不以聊天消息数量作为主要组织方式。

### 2.2 Context-Aware

Agent 应理解当前 Project、工作区、资产和版本上下文。

### 2.3 Action-Oriented

Agent 需要能够提出结构化计划并执行正式领域操作，而不只是回答问题。

### 2.4 Evidence-Driven

Agent 的重要结论应能够关联正式资产、工具结果和验证证据。

### 2.5 Human-Controlled

用户能够检查、暂停、取消、批准和恢复 Agent 任务。

### 2.6 Transparent Execution

用户可以理解 Agent 正在执行什么、使用什么能力以及产生了什么结果。

### 2.7 Permission-Bounded

界面不能通过交互方式绕过平台权限和审批控制。

### 2.8 Context Continuity

任务暂停、切换页面和重新打开后，应恢复任务上下文。

## 3. Agent 协作界面总体结构

### 3.1 基本布局

建议采用工作区内嵌 Agent Panel 与独立 Agent Workspace 相结合的模式。

```text
┌──────────────────────────────────────────────────────────────┐
│ Project / Workspace Context                                  │
├──────────────────────────────────────┬───────────────────────┤
│                                      │ Agent Assistant       │
│          Business Workspace          │                       │
│                                      │ Conversation          │
│          Requirement / Model /       │                       │
│          Prototype / Engineering     │ Task Plan             │
│                                      │                       │
│                                      │ Execution Status      │
│                                      │                       │
├──────────────────────────────────────┴───────────────────────┤
│ Task / Workflow / Approval / Activity                       │
└──────────────────────────────────────────────────────────────┘
```

### 3.2 Agent Panel

主要组成：

- Context Header。
- Conversation Area。
- Input Composer。
- Task Summary。
- Proposed Actions。
- Execution Status。
- Evidence References。

### 3.3 Agent Workspace

提供独立任务视图，用于处理复杂任务、多个任务和长时间工作流。

### 3.4 Panel 模式

支持：

- Docked Panel。
- Floating Panel。
- Expanded Workspace。
- Collapsed Panel。

布局状态属于用户界面偏好。

### 3.5 当前上下文

Panel 应展示当前上下文，例如：

- Project。
- Workspace。
- Model。
- Requirement。
- Prototype。
- Version / Baseline。

用户可以检查和调整允许调整的上下文。

## 4. Conversation 对话交互

### 4.1 对话定位

Conversation 是 Agent 任务的自然语言交互界面，不是正式领域资产的替代品。

### 4.2 消息类型

至少支持：

- User Message。
- Agent Message。
- System Notification。
- Task Plan。
- Action Proposal。
- Tool Activity。
- Approval Request。
- Execution Result。
- Error Message。
- Evidence Reference。

### 4.3 消息结构

重要消息应支持结构化内容，而不局限于纯文本。

例如：

- 任务目标。
- 影响范围。
- 输入资产。
- 输出资产。
- 执行状态。
- 验证结果。

### 4.4 消息关联

消息可以关联：

- Project ID。
- Task ID。
- Workflow ID。
- Asset ID。
- Execution Run ID。

### 4.5 对话历史

支持按任务和 Session 查看历史。

不能仅依靠消息上下文恢复正式任务状态。

### 4.6 用户输入

输入框支持自然语言目标、补充约束、文件或资产引用，以及明确的任务操作指令。

### 4.7 引用资产

用户可以从当前工作区引用模型、需求、Prototype、验证报告和工程文件。

引用必须保留稳定资产身份和版本信息。

### 4.8 对话与任务分离

同一个对话可以产生多个任务。

每个任务必须拥有独立身份、状态和执行记录。

## 5. Agent Context 上下文交互

### 5.1 Context Header

展示当前 Agent 任务可访问的上下文范围。

### 5.2 上下文类型

包括：

- Project Context。
- Workspace Context。
- Asset Context。
- Workflow Context。
- Session Context。
- Knowledge Context。
- Execution Context。

### 5.3 上下文检查

用户可以查看 Agent 当前引用的正式资产和版本。

### 5.4 上下文添加

支持手动添加资产、模型、需求、文件和验证报告。

### 5.5 上下文移除

允许移除可选上下文，但不能绕过任务执行所必需的正式依赖。

### 5.6 上下文过期

当关联资产发生版本变化时，应提示：

- Context Is Current。
- Context Is Stale。
- Context Has Changed。
- Context Requires Refresh。

### 5.7 上下文刷新

刷新后应明确展示变化的资产和版本。

### 5.8 上下文边界

Agent 不能仅凭用户当前对话推断其拥有未授权资产的访问权。

权限检查由平台执行。

## 6. Task Planning 任务规划交互

### 6.1 任务创建

用户提交任务目标后，Agent 可以：

1. 分析目标。
2. 识别相关资产。
3. 检查约束和权限。
4. 识别未知信息。
5. 生成任务计划。
6. 请求用户补充信息或确认。
7. 创建正式任务。

### 6.2 Task Plan 展示

任务计划至少包含：

- Task Goal。
- Input Assets。
- Planned Steps。
- Expected Outputs。
- Dependencies。
- Required Tools。
- Validation Requirements。
- Approval Requirements。
- Estimated Scope。

### 6.3 计划编辑

用户可以在执行前：

- 修改目标。
- 调整步骤。
- 添加约束。
- 排除部分资产。
- 调整执行范围。
- 要求重新规划。

### 6.4 计划版本

计划变更应产生可识别的计划修订。

执行中的任务不能静默改变已确认的计划。

### 6.5 计划确认

根据自主等级和风险策略决定是否需要人工确认。

### 6.6 计划与执行分离

Task Plan 不代表执行已经发生。

计划创建、计划确认和任务执行必须有明确状态区分。

## 7. Execution Monitor 执行监控

### 7.1 执行概览

展示：

- Task ID。
- Workflow ID。
- Current Agent。
- Current Step。
- Execution Status。
- Started At。
- Duration。
- Progress。

### 7.2 任务状态

界面至少支持展示：

- Created。
- Ready。
- Running。
- Waiting。
- Paused。
- Failed。
- Completed。
- Cancelled。

### 7.3 步骤状态

支持：

- Pending。
- Running。
- Succeeded。
- Failed。
- Skipped。
- Blocked。
- Cancelled。

### 7.4 执行流程图

多步骤任务应提供可视化任务图。

节点展示执行状态，边展示任务依赖。

### 7.5 执行日志

展示重要事件、工具调用、验证结果和异常。

日志需要支持过滤、搜索和时间排序。

### 7.6 实时更新

执行状态应通过服务端事件或其他受控机制更新。

不得仅依赖客户端推测任务状态。

### 7.7 后台执行

用户离开页面后，后台任务继续按执行策略运行。

### 7.8 执行操作

根据权限和任务状态支持：

- Pause。
- Resume。
- Cancel。
- Retry。
- Inspect。
- Open Result。

### 7.9 任务终止

取消任务应展示取消结果和已经产生的部分资产。

取消不意味着自动回滚所有已提交变更。

## 8. Tool Call 透明性

### 8.1 Tool Activity

Agent 使用 MCP Tool 时，应在任务执行记录中产生对应活动。

### 8.2 展示字段

至少包括：

- Tool Name。
- Tool Description。
- Input Summary。
- Output Summary。
- Invocation Status。
- Duration。
- Authorization Result。
- Error Information。

### 8.3 输入展示

用户可以查看授权范围内的完整输入。

敏感字段应脱敏。

### 8.4 输出展示

展示工具输出摘要，并允许打开完整结果。

### 8.5 Tool 调用状态

支持：

- Pending。
- Running。
- Succeeded。
- Failed。
- Rejected。
- Timed Out。

### 8.6 工具调用与资产变化

Tool 调用本身不代表正式资产已经变更。

界面应展示其是否创建了 Draft、Revision 或其他正式资产。

### 8.7 错误展示

错误应包含可理解的原因、影响范围和恢复建议。

### 8.8 Tool 权限

如果调用被权限策略拒绝，应明确展示拒绝原因和适用授权要求。

不得诱导用户通过不受控方式绕过权限。

## 9. Multi-Agent 多 Agent 协作界面

### 9.1 Agent Roster

展示任务参与的 Agent：

- Agent Name。
- Role。
- Current Status。
- Assigned Task。
- Capability Summary。

### 9.2 Agent Task Assignment

展示 Agent 与任务步骤的分配关系。

### 9.3 Handoff

展示：

- Source Agent。
- Target Agent。
- Handoff Reason。
- Input References。
- Expected Output。
- Handoff Status。

### 9.4 Agent Collaboration Graph

使用流程图展示任务分解、Agent 分工和结果汇总。

### 9.5 Agent Output Review

重要 Agent 输出应支持独立审查。

### 9.6 冲突意见

不同 Agent 的意见冲突时，应展示：

- 各自结论。
- 支持证据。
- 依据来源。
- 未解决的问题。

不能仅凭 Agent 数量决定结论正确性。

### 9.7 协作质量

展示任务完成情况、交接失败、重复执行和资源消耗等信息。

## 10. Proposed Change 变更建议交互

### 10.1 变更建议定位

Agent 对正式资产的修改首先形成 Proposed Change。

### 10.2 变更类型

包括：

- Requirement Change。
- Model Change。
- Mapping Change。
- Prototype Change。
- Engineering Change。
- Configuration Change。

### 10.3 变更预览

至少展示：

- Target Asset。
- Current Version。
- Proposed Version。
- Added。
- Modified。
- Removed。
- Impact Summary。
- Validation Result。

### 10.4 用户审查

支持：

- Accept。
- Reject。
- Partially Accept。
- Request Revision。
- Request Explanation。

### 10.5 变更应用

接受建议后，平台将其转换为正式领域变更操作。

### 10.6 变更失败

如果资产版本已经变化，必须重新检查变更适用性。

不得静默覆盖新版本。

### 10.7 批量变更

批量变更必须支持按对象查看和局部接受。

## 11. Human Approval 人工审批交互

### 11.1 审批入口

审批可以从以下位置进入：

- Agent Panel。
- Task Monitor。
- Approval Inbox。
- Project Activity。
- Asset Detail。

### 11.2 审批内容

展示：

- Request ID。
- Requester。
- Operation。
- Target Asset。
- Asset Version。
- Impact Scope。
- Risk Level。
- Evidence。
- Expiration。

### 11.3 审批操作

支持：

- Approve。
- Reject。
- Request Changes。

### 11.4 审批确认

高风险操作应采用清晰的二次确认交互。

### 11.5 审批与任务

审批结果必须与对应任务和执行步骤关联。

### 11.6 审批过期

审批超时后应明确标记 Expired。

超时不能自动解释为批准。

### 11.7 审批后执行

审批通过后，执行前仍需检查资产版本、权限和执行条件。

### 11.8 审批记录

审批意见、审批主体和时间必须保留。

## 12. Agent Result 结果交互

### 12.1 结果摘要

任务完成后展示：

- Outcome。
- Completed Steps。
- Created Assets。
- Modified Assets。
- Validation Results。
- Remaining Issues。
- Execution Evidence。

### 12.2 结果分类

区分：

- Informational Result。
- Proposed Change。
- Draft Asset。
- Formal Asset。
- Generated Artifact。
- Verification Result。

### 12.3 结果导航

每项结果应支持跳转到对应正式资产页面。

### 12.4 结果确认

需要人工确认的结果必须明确展示待确认状态。

### 12.5 结果导出

支持导出任务报告、执行记录和必要证据。

### 12.6 失败结果

失败任务也应保留执行摘要、失败步骤和已经产生的部分结果。

### 12.7 结果复用

后续任务可以引用历史任务结果，但必须检查其版本和有效性。

## 13. Task Recovery 任务恢复

### 13.1 恢复入口

用户可以从任务中心、Project Activity 或原工作区恢复任务。

### 13.2 恢复信息

展示：

- Last Execution State。
- Last Completed Step。
- Pending Step。
- Checkpoint。
- Context Snapshot。
- Pending Approval。
- Related Assets。

### 13.3 恢复前检查

恢复前检查：

- 任务状态是否允许恢复。
- 依赖资产是否变化。
- Agent 和 Tool 是否仍可用。
- 权限是否仍然有效。
- 审批是否过期。

### 13.4 恢复策略

支持从有效检查点恢复，或在必要时重新规划。

### 13.5 重新执行

重新执行应明确其与原执行记录的关系。

不得覆盖原有 Execution Run。

### 13.6 部分结果

恢复界面必须说明此前已经完成的变更和不可自动回滚的操作。

## 14. Agent 记忆与执行记录展示

### 14.1 记录类型

区分：

- Conversation History。
- Task History。
- Workflow History。
- Tool Invocation History。
- Decision Records。
- Context Snapshots。
- Audit Records。

### 14.2 记录来源

展示信息来自正式资产、用户输入、Tool 返回还是 Agent 推断。

### 14.3 历史检索

支持按 Project、Task、Agent、时间和资产过滤。

### 14.4 信息失效

过期上下文应标记，不得作为当前正式事实展示。

### 14.5 敏感信息

对敏感上下文、凭证和个人数据进行权限控制和脱敏。

## 15. Agent 工作区的可用性要求

### 15.1 信息密度

复杂任务应优先使用结构化信息卡片、任务图和分层详情。

### 15.2 长任务体验

长任务需要提供明确进度、当前阶段和等待原因。

### 15.3 中断体验

任务等待人工确认或外部依赖时，应说明等待原因和用户可执行操作。

### 15.4 可追踪性

用户应能够从任务结果追溯到任务计划、执行步骤、Tool 调用和输入资产。

### 15.5 可恢复性

用户离开页面后应能够重新定位并继续处理任务。

### 15.6 通知

重要事件应通过统一通知中心提醒，包括：

- Approval Required。
- Task Failed。
- Task Completed。
- Execution Blocked。
- Context Stale。
- Validation Failed。

## 16. MVP 范围

### P0

- Agent Panel。
- Conversation。
- Context Header。
- Task Creation。
- Task Plan Preview。
- Task Monitor。
- Tool Activity。
- Proposed Change Review。
- Approval Request。
- Task Result。

### P1

- Multi-Agent Roster。
- Workflow Graph。
- Context Inspector。
- Task Recovery。
- Execution History。
- Agent Evaluation。

### P2

- 高级 Agent 协作分析。
- 可视化任务规划编辑器。
- 自定义 Agent 工作区。
- 高级上下文治理视图。
- 多任务资源协调视图。

## 17. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Agent Panel | 提供统一协作入口 |
| AC-02 | Context Awareness | 展示任务上下文 |
| AC-03 | Task Creation | 支持从自然语言创建任务 |
| AC-04 | Task Planning | 支持结构化计划审查 |
| AC-05 | Execution Monitor | 支持执行状态监控 |
| AC-06 | Tool Transparency | 支持查看 Tool 调用活动 |
| AC-07 | Multi-Agent | 支持多 Agent 任务展示 |
| AC-08 | Proposed Change | 支持变更建议审查 |
| AC-09 | Human Approval | 支持人工审批 |
| AC-10 | Task Result | 支持结构化结果展示 |
| AC-11 | Task Recovery | 支持检查点恢复 |
| AC-12 | Context Freshness | 支持上下文过期识别 |
| AC-13 | Auditability | 关键操作可追踪 |
| AC-14 | Permission | Agent 操作遵循平台授权 |
| AC-15 | Result Traceability | 结果可追踪到正式资产和证据 |

## 18. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-10-04-D01 | Agent 交互以 Task 为核心，不以聊天消息为核心。 |
| MLT-10-04-D02 | Agent Panel 与独立 Agent Workspace 并存。 |
| MLT-10-04-D03 | Agent 任务必须关联明确的 Project 和资产上下文。 |
| MLT-10-04-D04 | Task Plan 与 Task Execution 分离。 |
| MLT-10-04-D05 | MCP Tool 调用必须具备可观察的执行记录。 |
| MLT-10-04-D06 | Agent 建议与正式资产变更严格区分。 |
| MLT-10-04-D07 | 高风险操作通过正式审批机制控制。 |
| MLT-10-04-D08 | 多 Agent 协作结果必须可审查和追踪。 |
| MLT-10-04-D09 | 任务恢复必须检查上下文、资产版本和权限。 |
| MLT-10-04-D10 | 任务取消不自动意味着已提交变更回滚。 |
| MLT-10-04-D11 | 任务结果必须关联正式资产和执行证据。 |
| MLT-10-04-D12 | Agent 不得绕过领域服务直接修改正式资产。 |
| MLT-10-04-D13 | 对话历史不能替代正式任务和审计记录。 |

---

**规范结束**