# MLT-06-06 Agent 评估、可观测性与执行质量规范

- **规范编号**：MLT-06-06
- **规范名称**：Agent 评估、可观测性与执行质量规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Agent 的质量评估、运行可观测性、执行结果验证和持续改进机制。

核心目标：

1. 建立统一的 Agent 质量评估体系。
2. 建立 Agent、Workflow、Task 和 Tool 的执行追踪机制。
3. 衡量 Agent 的任务完成质量和执行效率。
4. 支持执行过程复现和问题定位。
5. 评估多 Agent 协作质量。
6. 建立基于正式工程结果的质量评价机制。
7. 支持 Agent 版本、模型和 Prompt 变更后的回归评估。

## 2. 核心设计原则

### 2.1 Outcome-Oriented

Agent 质量应以实际任务结果为核心，而不是仅以回答流畅程度或工具调用次数评价。

### 2.2 Evidence-Based

质量评价必须建立在可观察的执行证据、正式资产和验证结果之上。

### 2.3 Traceable

关键执行行为必须能够关联到 Agent、Workflow、Task、Tool 和正式资产。

### 2.4 Reproducible

重要执行应保留足够的输入、配置、版本和执行记录，以支持问题复现。

### 2.5 Continuous Evaluation

Agent 质量应在开发、测试和实际运行过程中持续评估。

### 2.6 Independent Verification

Agent 不得仅凭自身声称任务成功就认定结果合格。

关键结果应通过独立验证机制检查。

## 3. Agent 质量评估体系

### 3.1 评估维度

| 维度 | 评价内容 |
|---|---|
| Task Effectiveness | 任务目标完成程度 |
| Output Quality | 输出内容质量 |
| Model Quality | 模型结构和语义质量 |
| Tool Reliability | 工具调用可靠性 |
| Execution Efficiency | 执行效率 |
| Context Quality | 上下文使用质量 |
| Collaboration Quality | 多 Agent 协作质量 |
| Compliance | 权限和治理规则遵循情况 |
| Reproducibility | 执行结果可复现程度 |

### 3.2 评估对象

- Agent。
- Agent Version。
- Workflow。
- Workflow Instance。
- Task。
- Tool Invocation。
- Model Output。
- Generated Project。
- Verification Result。

### 3.3 评估层次

| 层次 | 评价重点 |
|---|---|
| Agent Level | Agent 整体能力 |
| Task Level | 单个任务结果 |
| Workflow Level | 端到端流程表现 |
| Project Level | 工程交付质量 |
| Platform Level | 平台整体运行质量 |

### 3.4 评估结果

评估结果应区分：

- Passed。
- Passed With Warnings。
- Failed。
- Inconclusive。
- Not Evaluated。

不得将未执行评估的结果标记为通过。

## 4. Agent 评估指标

### 4.1 任务有效性

建议指标：

- Task Completion Rate。
- Task Acceptance Rate。
- First-Pass Success Rate。
- Rework Rate。
- Failure Rate。

### 4.2 输出质量

建议指标：

- Schema Compliance Rate。
- Semantic Validation Rate。
- Requirement Traceability Coverage。
- Model Consistency Rate。
- Output Completeness Rate。

### 4.3 工具可靠性

建议指标：

- Tool Call Success Rate。
- Tool Error Rate。
- Retry Rate。
- Tool Timeout Rate。
- Invalid Tool Usage Rate。

### 4.4 执行效率

建议指标：

- Task Duration。
- Workflow Duration。
- Tool Invocation Count。
- Context Token Consumption。
- Resource Consumption。
- Cost per Accepted Task。

### 4.5 协作质量

建议指标：

- Handoff Success Rate。
- Agent Conflict Rate。
- Review Rejection Rate。
- Duplicate Task Rate。
- Collaboration Completion Rate。

### 4.6 治理合规

建议指标：

- Unauthorized Operation Count。
- Approval Compliance Rate。
- Policy Violation Count。
- Audit Completeness Rate。

### 4.7 指标定义要求

每项正式指标必须明确：

- Metric ID。
- Metric Name。
- Definition。
- Calculation Formula。
- Measurement Scope。
- Data Source。
- Evaluation Window。
- Exclusion Rules。

不能仅凭名称相似就认为不同实现的指标具有可比性。

## 5. 质量评分模型

### 5.1 评分原则

Agent 可以使用综合评分辅助比较，但不得用单一分数取代关键质量门槛。

### 5.2 建议评分维度

| 维度 | 建议权重 |
|---|---:|
| Task Effectiveness | 25% |
| Output Quality | 25% |
| Reliability | 15% |
| Traceability | 10% |
| Execution Efficiency | 10% |
| Collaboration Quality | 5% |
| Governance Compliance | 10% |

以上权重属于初始评估建议，正式使用前应通过业务场景验证。

### 5.3 质量门槛

以下问题不能被其他维度的高分抵消：

- 未授权操作。
- 关键资产语义错误。
- 正式模型 Schema 验证失败。
- 严重需求追踪缺失。
- 高风险审批绕过。
- 工程生成结果不可构建。

### 5.4 分数使用

综合评分用于：

- Agent 版本比较。
- 工作流优化。
- 能力选择。
- 回归测试。
- 质量趋势分析。

不得直接作为 Agent 权限自动提升依据。

## 6. 评估数据集与测试场景

### 6.1 Evaluation Dataset

应建立可复用评估数据集。

数据集可以包含：

- 需求文档。
- 需求分析结果。
- 标准模型。
- Schema。
- Mapping。
- Prototype。
- 工程生成结果。
- 验收标准。
- 预期验证结果。

### 6.2 场景分类

- Requirement Understanding。
- Requirement Modeling。
- Domain Modeling。
- Software Modeling。
- Model Validation。
- Prototype Selection。
- Project Generation。
- Engineering Verification。
- Incremental Evolution。

### 6.3 测试难度

支持：

- Basic。
- Intermediate。
- Advanced。
- Adversarial。

### 6.4 标准答案

标准答案应区分：

- 唯一正确结果。
- 多种合理结果。
- 允许的语义差异。
- 不允许违反的约束。
- 必须满足的验收条件。

对于开放式建模任务，不应仅依赖字符串相似度评价结果。

### 6.5 数据集版本

数据集应支持版本化。

评估结果必须关联数据集版本，避免不同测试样本被误认为同一基准。

## 7. Agent 评估流程

### 7.1 评估阶段

```text
Evaluation Definition
        |
        v
Dataset Selection
        |
        v
Agent Configuration
        |
        v
Task Execution
        |
        v
Result Collection
        |
        v
Independent Validation
        |
        v
Metric Calculation
        |
        v
Evaluation Report
        |
        v
Quality Decision
```

### 7.2 评估配置

必须记录：

- Agent ID。
- Agent Version。
- Model Provider。
- Model Version。
- Prompt Version。
- Tool Set Version。
- Context Configuration。
- Dataset Version。
- Evaluation Policy。

### 7.3 评估隔离

测试评估应使用隔离项目和测试数据。

不得因评估操作修改正式生产资产。

### 7.4 评估报告

至少包含：

- Evaluation ID。
- Evaluation Target。
- Configuration Snapshot。
- Dataset Reference。
- Metrics。
- Failed Cases。
- Warnings。
- Validation Evidence。
- Overall Result。

## 8. 运行可观测性

### 8.1 可观测性组成

- Logs。
- Metrics。
- Traces。
- Events。
- Execution Records。

### 8.2 追踪层级

建议建立以下追踪关系：

```text
Project
  |
  v
Workflow
  |
  v
Execution Run
  |
  v
Agent Task
  |
  v
Agent Invocation
  |
  v
MCP Tool Call
  |
  v
Domain Operation
  |
  v
Asset Change
```

### 8.3 Trace Context

关键执行应支持：

- Trace ID。
- Span ID。
- Parent Span ID。
- Correlation ID。
- Workflow ID。
- Task ID。

### 8.4 日志要求

日志应记录：

- 执行开始和结束。
- 任务状态变化。
- Agent 分配。
- Tool 调用。
- 重要资产变更。
- 验证结果。
- 异常与恢复。

### 8.5 指标采集

支持按以下维度聚合：

- Agent。
- Agent Version。
- Workflow Type。
- Task Type。
- Tool。
- Project。
- Time Window。

### 8.6 敏感信息

日志和追踪不得无条件记录完整 Prompt、凭据或敏感资产内容。

应支持脱敏、摘要和受控访问。

## 9. Agent 执行记录与复现

### 9.1 Execution Record

每次重要 Agent 执行应保留：

- Agent Identity。
- Agent Version。
- Task Definition。
- Context Snapshot。
- Input References。
- Tool Calls。
- Output References。
- Validation Results。
- Execution Configuration。
- Error Records。

### 9.2 复现等级

建议区分：

| 等级 | 名称 | 能力 |
|---|---|---|
| E0 | Traceable | 可查看执行记录 |
| E1 | Reconstructable | 可重建输入和配置 |
| E2 | Replayable | 可在受控环境重新执行 |
| E3 | Deterministic | 相同输入与配置可得到确定性结果 |

### 9.3 非确定性执行

LLM 执行可能受到模型版本、服务端配置和随机采样等因素影响。

因此，保存完整执行配置并不必然意味着能够逐字节复现原始输出。

应明确区分：

- 原始执行记录。
- 输入重建。
- 重新执行。
- 确定性结果验证。

### 9.4 执行回放

回放应支持：

- 使用原始输入。
- 使用原始资产版本。
- 使用原始 Tool 契约版本。
- 选择相同或指定 Agent 配置。
- 隔离副作用。
- 比较原始结果与回放结果。

## 10. 多 Agent 协作评估

### 10.1 协作评价

重点评价：

- 任务分配合理性。
- 交接信息完整性。
- 上下文一致性。
- 结果冲突处理。
- 重复执行情况。
- 最终结果质量。

### 10.2 Handoff 质量

交接应检查：

- 目标是否明确。
- 输入是否完整。
- 输出是否持久化。
- 假设是否标记。
- 未解决问题是否保留。

### 10.3 结果审查

独立 Review Agent 可以评价专业 Agent 输出。

但 Review Agent 的意见仍属于评估证据，不能自动替代正式业务审批。

### 10.4 协作成本

应评估增加 Agent 数量是否真正改善结果。

不应以 Agent 数量或调用次数作为协作质量指标。

## 11. 质量问题与改进

### 11.1 Quality Issue

质量问题应记录：

- Issue ID。
- Related Agent。
- Related Task。
- Failure Category。
- Severity。
- Evidence。
- Root Cause。
- Corrective Action。
- Verification Status。

### 11.2 问题分类

- Requirement Misunderstanding。
- Incorrect Modeling。
- Schema Violation。
- Invalid Mapping。
- Wrong Prototype Selection。
- Generation Failure。
- Verification Failure。
- Tool Misuse。
- Context Contamination。
- Governance Violation。

### 11.3 根因分析

应区分：

- Agent Reasoning Failure。
- Context Retrieval Failure。
- Schema Definition Failure。
- Tool Contract Failure。
- Workflow Planning Failure。
- Platform Execution Failure。
- External Dependency Failure。

### 11.4 改进措施

可以调整：

- Agent Role。
- Agent Prompt。
- Context Strategy。
- Tool Description。
- Workflow Definition。
- Evaluation Dataset。
- Validation Rules。

改进后必须执行必要回归评估。

## 12. Agent 版本与回归评估

### 12.1 版本记录

应管理：

- Agent Definition Version。
- Prompt Version。
- Model Configuration Version。
- Tool Configuration Version。
- Evaluation Version。

### 12.2 回归场景

每次重要变更应检查：

- 已通过任务是否仍然通过。
- 关键边界案例是否退化。
- 工具调用是否异常。
- 上下文使用是否发生变化。
- 权限和安全约束是否保持。
- 执行成本是否显著增加。

### 12.3 发布门槛

Agent 新版本进入正式环境前，应满足：

- 核心任务通过率达到规定标准。
- 不存在未解决的严重质量问题。
- 权限和安全测试通过。
- 关键工程输出通过独立验证。

### 12.4 回滚

如果新版本导致关键任务质量下降，应支持恢复到已批准的 Agent 配置版本。

## 13. 质量治理与运营

### 13.1 质量看板

建议提供：

- Agent Quality Dashboard。
- Workflow Performance Dashboard。
- Tool Reliability Dashboard。
- Project Generation Quality Dashboard。
- Security Compliance Dashboard。

### 13.2 质量告警

支持对以下情况进行告警：

- 任务失败率异常。
- Tool 错误率上升。
- 执行时间异常增长。
- 验证失败率上升。
- 未授权操作。
- 上下文失效。
- 关键资产生成异常。

### 13.3 质量报告

支持按日、周、版本和项目生成质量报告。

### 13.4 评估责任

评估结果应明确：

- 评估发起者。
- 评估执行者。
- 评估规则版本。
- 数据集版本。
- 质量结论责任主体。

## 14. MCP 能力要求

建议提供：

- `create_agent_evaluation`
- `run_agent_evaluation`
- `get_agent_evaluation`
- `compare_agent_versions`
- `get_agent_metrics`
- `get_workflow_metrics`
- `get_task_execution_trace`
- `get_agent_execution_record`
- `replay_agent_execution`
- `create_quality_issue`
- `get_quality_report`
- `get_regression_report`

涉及评估执行、数据集访问和执行回放的操作必须执行相应权限检查。

## 15. MVP 实施范围

首期必须支持：

- 基本 Agent 执行记录。
- Workflow 和 Task 追踪。
- MCP Tool 调用记录。
- 基础日志和指标。
- Agent 任务成功率。
- Tool 调用成功率。
- Schema 验证结果。
- 工程构建和测试结果。
- 基本评估数据集。
- Agent 版本记录。
- 质量问题记录。
- 基本回归评估。

暂缓：

- 大规模自动化评估集群。
- 自动化 Agent 参数优化。
- 多模型复杂竞技评估。
- 高级根因智能分析。
- 跨平台 Agent 质量基准市场。

## 16. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | 评估体系 | 建立多维 Agent 质量指标 |
| AC-02 | 数据集管理 | 支持评估数据集版本管理 |
| AC-03 | 评估执行 | 支持执行标准化 Agent 评估 |
| AC-04 | 质量报告 | 能生成结构化评估报告 |
| AC-05 | 执行追踪 | 能关联 Workflow、Task 和 Tool |
| AC-06 | 指标采集 | 支持基础运行指标 |
| AC-07 | 执行记录 | 保留关键输入、配置和输出引用 |
| AC-08 | 执行复现 | 支持输入和配置重建 |
| AC-09 | 协作评估 | 支持多 Agent 交接质量评价 |
| AC-10 | 问题管理 | 支持质量问题和根因记录 |
| AC-11 | 回归评估 | 支持 Agent 版本变更后的回归检查 |
| AC-12 | 质量治理 | 支持质量趋势和异常告警 |

## 17. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-06-D01 | Agent 质量以正式任务结果和验证证据为核心。 |
| MLT-06-06-D02 | Agent 质量评估必须支持多维度指标。 |
| MLT-06-06-D03 | 综合评分不能替代关键质量门槛。 |
| MLT-06-06-D04 | 评估必须关联 Agent、模型、Prompt、Tool 和数据集版本。 |
| MLT-06-06-D05 | 重要执行必须具有可追踪记录。 |
| MLT-06-06-D06 | 关键执行应支持输入和配置重建。 |
| MLT-06-06-D07 | 非确定性 Agent 执行不承诺逐字节确定性回放。 |
| MLT-06-06-D08 | 多 Agent 协作必须评价实际质量和协作成本。 |
| MLT-06-06-D09 | Agent 版本变更必须执行必要回归评估。 |
| MLT-06-06-D10 | Agent 质量评分不得自动替代权限审批。 |

---

**规范结束**