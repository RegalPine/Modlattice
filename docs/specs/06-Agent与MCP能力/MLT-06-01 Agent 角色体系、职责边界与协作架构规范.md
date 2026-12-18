# MLT-06-01 Agent 角色体系、职责边界与协作架构规范

- **规范编号**：MLT-06-01
- **规范名称**：Agent 角色体系、职责边界与协作架构规范
- **所属系列**：MLT-06 Agent 与 MCP 能力规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 的 Agent 角色体系、职责边界、协作关系和执行架构。

核心目标：

1. 建立面向模型驱动软件工程的 Agent 角色体系。
2. 明确 Agent 与 Modlattice 的职责边界。
3. 定义单 Agent 与多 Agent 协作模式。
4. 建立 Agent 任务分工和交接机制。
5. 规范 Agent 对领域能力的调用方式。
6. 建立 Agent 执行结果的验证与治理机制。
7. 避免 Agent 职责重叠、权限混乱和模型资产失控。

## 2. 核心设计原则

### 2.1 Agent as Engineering Executor

Agent 是工程活动的智能执行者，负责理解目标、制定计划、组织任务、调用工具和处理反馈。

### 2.2 Modlattice as Engineering Authority

Modlattice 是正式模型资产、Schema、Prototype、映射规则、生成任务和验证结果的权威管理主体。

### 2.3 Capability-Oriented Agents

Agent 应围绕工程能力和任务职责组织，而不是按照底层技术组件或 MCP Server 数量划分。

### 2.4 Explicit Responsibility

每个 Agent 必须具有明确的职责范围、输入、输出和操作权限。

### 2.5 Verifiable Execution

Agent 输出必须能够通过 Schema、规则、验证器或人工审查进行检查。

### 2.6 Human Governed Decisions

涉及关键业务决策、重大架构决策和高风险操作时，必须遵守授权和审批规则。

## 3. Agent 体系总体架构

### 3.1 三层结构

Modlattice Agent 体系分为三个层次：

**第一层：Orchestration Layer**

负责理解总体目标、规划工程工作流、组织 Agent 和协调任务。

**第二层：Domain Agent Layer**

负责需求、模型、验证、Prototype 和工程等专业领域任务。

**第三层：Execution Support Layer**

负责工具调用、数据处理、任务执行和结果收集。

### 3.2 总体关系

```text
Human / User
     |
     v
Orchestration Agent
     |
     +----------------------+
     |          |           |
     v          v           v
Requirement   Model      Engineering
Agent         Agent      Agent
     |          |           |
     v          v           v
Requirement  Model       Prototype /
Services     Services    Generation
     |          |           |
     +----------+-----------+
                |
                v
          Modlattice Platform
                |
                v
        Validation / Governance
```

该结构描述逻辑职责，不要求必须部署为多个独立 Agent 进程。

## 4. Agent 角色体系

### 4.1 Orchestrator Agent

职责：

- 理解用户总体目标。
- 分解工程任务。
- 选择专业 Agent。
- 制定执行计划。
- 管理任务依赖。
- 处理执行结果。
- 组织人工确认。
- 推进端到端工作流。

不负责：

- 直接替代领域模型验证器。
- 绕过权限管理修改正式资产。
- 未经确认作出重大业务决策。

### 4.2 Requirement Agent

职责：

- 解析需求文档。
- 识别需求候选。
- 组织原子化需求。
- 分析歧义和冲突。
- 生成澄清问题。
- 维护需求追踪关系。
- 准备建模输入。

不负责：

- 擅自确定未确认业务规则。
- 绕过需求基线管理修改正式需求。
- 直接决定软件架构实现方案。

### 4.3 Domain Modeling Agent

职责：

- 识别领域概念。
- 分析领域对象和关系。
- 组织领域模型。
- 表达业务规则。
- 识别领域边界。
- 建立需求到领域模型的映射。

不负责：

- 未经依据创建业务事实。
- 绕过 Schema 创建非法模型元素。
- 将技术实现细节强行写入领域模型。

### 4.4 Software Modeling Agent

职责：

- 将领域模型映射为软件结构。
- 识别模块、组件和服务。
- 设计接口和交互。
- 建立软件模型。
- 分析组件依赖。
- 保持领域语义与软件结构之间的追踪。

不负责：

- 任意改变业务需求。
- 未经确认决定重大技术约束。
- 直接生成未经验证的最终工程。

### 4.5 Implementation Modeling Agent

职责：

- 将软件模型细化为实现模型。
- 识别技术组件。
- 生成接口和数据结构定义。
- 组织技术配置。
- 建立实现约束。
- 为 Prototype 绑定准备输入。

不负责：

- 将技术偏好伪装成业务需求。
- 绕过技术 Profile 和 Prototype 约束。
- 擅自改变已确认的软件架构。

### 4.6 Model Validation Agent

职责：

- 检查模型结构。
- 检查 Schema 合规性。
- 分析模型关系。
- 检查跨模型一致性。
- 检查模型约束。
- 识别模型质量问题。
- 输出验证报告。

不负责：

- 未经授权直接修改模型。
- 将未解决的问题标记为通过。
- 用自然语言解释替代必要的机器验证。

### 4.7 Prototype Agent

职责：

- 检索适用 Prototype。
- 分析技术栈兼容性。
- 检查模型映射能力。
- 识别模板覆盖缺口。
- 提出 Prototype 选择建议。
- 准备工程生成配置。

不负责：

- 擅自修改 Prototype 正式版本。
- 在没有验证的情况下宣称完全兼容。
- 通过修改模型来迁就错误的 Prototype。

### 4.8 Engineering Agent

职责：

- 组织工程生成。
- 调用 Generator。
- 处理生成结果。
- 执行工程构建。
- 执行测试。
- 收集验证证据。
- 分析生成差异。

不负责：

- 绕过生成规则直接修改受治理的生成资产。
- 未经授权覆盖用户工程文件。
- 将构建成功等同于工程质量完全合格。

### 4.9 Governance Agent

职责：

- 检查执行权限。
- 分析风险。
- 组织审批。
- 检查操作策略。
- 关联审计记录。
- 监督高风险任务。

治理 Agent 提供治理辅助能力，但权限执行和安全策略的最终判断必须由平台控制机制保障，不能仅依赖 Agent 自我约束。

## 5. Agent 职责边界

### 5.1 Agent 与 Modlattice

| 领域 | Agent | Modlattice |
|---|---|---|
| 需求理解 | 负责分析和解释 | 管理正式需求资产 |
| 需求澄清 | 负责提出问题 | 管理澄清和决策记录 |
| 模型设计 | 负责提出模型方案 | 管理模型及 Schema |
| 模型修改 | 发起受控变更 | 校验并持久化正式资产 |
| 模型验证 | 分析问题和结果 | 执行权威规则验证 |
| Prototype 选择 | 分析和推荐 | 管理 Prototype 资产 |
| 工程生成 | 规划并发起生成 | 执行正式生成任务 |
| 工程验证 | 分析结果 | 管理验证任务和证据 |
| 权限治理 | 遵守授权 | 强制执行访问控制 |

### 5.2 Agent 与 MCP

Agent 是 MCP Tool 的调用者。

MCP Tool 是 Modlattice 领域能力的标准化访问接口。

MCP 不承担 Agent 的业务规划职责，也不替代 Modlattice 的领域服务。

### 5.3 Agent 与 Generator

Agent 负责确定生成目标、准备输入和发起任务。

Generator 根据模型、Prototype、Mapping 和 Generation Configuration 执行确定性生成。

Agent 不应取代 Generator 的正式生成逻辑。

## 6. Agent 协作模式

### 6.1 Single-Agent Mode

由一个 Agent 完成完整工程流程。

适用于：

- 小型需求。
- 简单模型。
- 单一技术栈。
- 低复杂度工程。

Agent 内部可以采用不同任务角色，但不要求独立 Agent 实例。

### 6.2 Multi-Agent Mode

由多个专业 Agent 分担任务。

适用于：

- 复杂业务建模。
- 多模型层次转换。
- 多技术栈工程。
- 大型需求集合。
- 多专业验证。

### 6.3 Hierarchical Collaboration

由 Orchestrator 负责整体计划，专业 Agent 负责子任务。

### 6.4 Peer Collaboration

多个专业 Agent 围绕共同任务交换分析结果。

### 6.5 Review Collaboration

一个 Agent 负责创建资产，另一个 Agent 负责独立审查。

关键模型和工程结果应优先采用独立审查机制。

## 7. Agent 任务管理

### 7.1 Agent Task

每个 Agent Task 至少包含：

- Task ID。
- Task Type。
- Assigned Agent。
- Objective。
- Input References。
- Expected Output。
- Dependencies。
- Permission Scope。
- Execution Context。
- Status。

### 7.2 任务状态

- Created。
- Ready。
- Running。
- Waiting。
- Blocked。
- Failed。
- Completed。
- Cancelled。

### 7.3 任务依赖

支持：

- Sequential。
- Parallel。
- Conditional。
- Review Dependency。

### 7.4 任务交接

Agent 之间交接时必须提供：

- 任务目标。
- 已完成工作。
- 输入资产版本。
- 输出资产引用。
- 未解决问题。
- 使用的假设。
- 风险与限制。
- 下一步建议。

不得仅通过自然语言摘要传递关键模型资产而丢失正式引用。

## 8. Agent 上下文管理

### 8.1 上下文来源

Agent 上下文可以包含：

- 用户目标。
- 需求基线。
- 模型引用。
- Schema 定义。
- Prototype 信息。
- 工程配置。
- 历史决策。
- 当前工作流状态。

### 8.2 上下文原则

- 必须关联资产身份和版本。
- 不应无差别加载全部项目数据。
- 需要区分事实、推断和假设。
- 应提供必要的来源信息。
- 上下文变化应能够被识别。

### 8.3 上下文失效

当输入资产版本发生变化时，依赖该版本的 Agent Task 应重新评估有效性。

## 9. Agent 执行权限

### 9.1 权限维度

Agent 权限至少包括：

- Read。
- Analyze。
- Propose。
- Create。
- Update。
- Delete。
- Approve。
- Execute。
- Publish。

### 9.2 权限原则

- 权限按任务和资源范围授予。
- 默认采用最小权限。
- 高风险操作需要明确授权。
- Agent 不能自行扩大权限。
- 任务结束后应回收临时授权。

### 9.3 权限隔离

不同 Agent 可以具有不同权限。

例如，Model Validation Agent 默认只需要读取模型和创建验证结果，不需要修改正式模型。

## 10. Agent 失败与恢复

### 10.1 失败类型

- Planning Failure。
- Tool Invocation Failure。
- Context Failure。
- Validation Failure。
- Dependency Failure。
- Permission Failure。
- Output Failure。
- Coordination Failure。

### 10.2 失败处理

支持：

- Retry。
- Replan。
- Fallback。
- Escalation。
- Human Intervention。
- Cancel。

### 10.3 幂等性

Agent 重试不得导致重复创建正式资产或重复执行不可逆操作。

需要通过任务标识、请求标识和幂等键管理重复调用。

### 10.4 失败隔离

一个专业 Agent 失败时，应尽量保留其他独立任务的有效结果。

## 11. Agent 可观测性

必须记录：

- Agent Identity。
- Task ID。
- Workflow ID。
- Tool Calls。
- Input References。
- Output References。
- Execution Status。
- Validation Results。
- Approval Records。
- Error Information。

支持按照项目、工作流、Agent 和任务进行追踪。

不得将内部推理文本作为唯一审计证据。

## 12. MVP 实施范围

首期必须支持：

- Orchestrator Agent。
- Requirement Agent。
- Modeling Agent。
- Validation Agent。
- Prototype Agent。
- Engineering Agent。
- 基础 Agent Task。
- 单 Agent 与多 Agent 协作。
- 任务交接。
- 资产版本引用。
- 权限隔离。
- 工具调用审计。
- 失败恢复。

Governance Agent 可以先作为平台治理服务和策略能力实现，不要求首期部署为独立 Agent。

## 13. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | 角色体系 | 定义清晰的 Agent 职责 |
| AC-02 | 职责边界 | Agent 与平台职责明确分离 |
| AC-03 | 单 Agent | 支持单 Agent 完成基本流程 |
| AC-04 | 多 Agent | 支持专业 Agent 协作 |
| AC-05 | 任务管理 | 支持任务身份、状态和依赖 |
| AC-06 | 任务交接 | 支持结构化交接 |
| AC-07 | 上下文管理 | 支持资产版本引用 |
| AC-08 | 权限控制 | 支持最小权限和任务级授权 |
| AC-09 | 失败恢复 | 支持重试、重新规划和人工接管 |
| AC-10 | 可观测性 | 能追踪 Agent 和任务执行记录 |
| AC-11 | 审查机制 | 支持独立 Agent 审查 |
| AC-12 | MCP 接入 | Agent 通过正式 MCP 能力访问平台 |

## 14. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-06-01-D01 | Agent 是工程流程的智能执行者。 |
| MLT-06-01-D02 | Modlattice 是正式领域资产的权威管理主体。 |
| MLT-06-01-D03 | Agent 按工程职责和领域能力划分。 |
| MLT-06-01-D04 | 不强制每个 Agent 对应独立部署进程。 |
| MLT-06-01-D05 | Orchestrator 负责总体任务协调。 |
| MLT-06-01-D06 | 专业 Agent 应具有明确职责和权限。 |
| MLT-06-01-D07 | Agent 间交接必须保留正式资产引用。 |
| MLT-06-01-D08 | Agent 上下文必须区分事实、推断和假设。 |
| MLT-06-01-D09 | 权限由平台控制机制强制执行。 |
| MLT-06-01-D10 | Agent 任务必须支持审计、失败恢复和独立验证。 |

---

**规范结束**