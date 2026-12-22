# MLT-MODEL-POC-10：Agent/MCP 多模型工程集成 PoC 技术方案

- **文档编号**：MLT-MODEL-POC-10
- **文档名称**：Agent/MCP 多模型工程集成 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：设计待实施
- **优先级**：P1
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～09

---

## 1. 建设目标

### 1.1 核心目标

验证 Agent 能否通过 MCP 协议调用 Modlattice 正式能力，完成多模型工程任务。

目标执行链：

```text
Requirement Document
        |
        v
Agent Requirement Understanding
        |
        v
Modeling Plan
        |
        v
MCP Capability Invocation
        |
        v
Native Model Creation
        |
        v
Cross-Model Mapping
        |
        v
Consistency Validation
        |
        v
Formal Verification
        |
        v
Model Baseline
        |
        v
Engineering Handoff
```

### 1.2 核心验证问题

1. Agent 能否识别需求适合使用哪些建模语言？
2. Agent 能否根据需求生成可验证的建模计划？
3. Agent 能否正确发现并调用 MCP Tools？
4. MCP 调用是否真正执行 Modlattice 领域能力？
5. Agent 能否处理模型验证和映射冲突？
6. Agent 能否正确使用 Lean、SMT、TLA+？
7. Agent 能否根据验证失败结果进行受控修正？
8. Agent 是否能够保留用户决策和审批边界？
9. 整个过程能否复现、审计和追踪？

### 1.3 非目标

本 PoC 不负责：

- 开发完整自主 Agent 框架。
- 训练专用大模型。
- 让 Agent 直接修改数据库。
- 让 Agent 直接绕过 Capability Executor。
- 让 Agent 自动批准所有模型映射。
- 让 Agent 自行修改正式业务假设。
- 将 MCP Server 等同于 Modlattice 核心业务系统。

---

## 2. 系统职责边界

### 2.1 Agent

负责：

- 需求理解。
- 歧义识别。
- 建模语言选择。
- 建模计划生成。
- MCP Tool 选择。
- 工具调用协调。
- 验证结果分析。
- 修正建议。
- 任务状态管理。
- 交付报告生成。

Agent 是任务协调者，不是模型资产的权威管理者。

### 2.2 Modlattice

负责：

- 模型身份和生命周期。
- 原生元模型管理。
- Schema 管理。
- 模型仓库。
- 模型版本与 Baseline。
- 跨模型映射。
- 一致性规则。
- 形式化验证任务。
- 验证执行。
- 证明证据。
- 正式业务能力执行。

Modlattice 是模型资产和领域执行结果的权威主体。

### 2.3 MCP

负责将 Modlattice 正式能力暴露给 Agent。

```text
Agent
  |
  v
MCP Client
  |
  v
MCP Gateway
  |
  v
Capability Registry
  |
  v
Capability Executor
  |
  v
Application Service
  |
  v
Domain Core
  |
  v
Repository / Backend
```

MCP 仅是能力访问协议，不负责业务规则本身。

### 2.4 权威性原则

以下信息必须由 Modlattice 返回并持久化：

- ModelId。
- RevisionId。
- BaselineId。
- MappingId。
- ValidationExecutionId。
- ProofObligationId。
- EvidenceId。
- ProjectId。

Agent 不得自行编造这些正式标识。

---

## 3. PoC 总体架构

### 3.1 逻辑架构

```text
+----------------------------------+
|             Agent                |
|                                  |
| Requirement Understanding        |
| Modeling Planner                 |
| MCP Tool Selector                |
| Validation Analyzer              |
| Formal Verification Coordinator  |
| Task Orchestrator                |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
|             MCP Client           |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
|           MCP Gateway            |
|                                  |
| Tool Discovery                   |
| Input Validation                 |
| Authentication                   |
| Authorization                    |
| Delegation Context               |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
|       Capability Executor        |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
|         Modlattice Core          |
|                                  |
| Requirement                      |
| Model                            |
| Mapping                          |
| Consistency                      |
| Formal                           |
| Evidence                         |
+----------------+-----------------+
                 |
                 v
+----------------------------------+
|          Persistence             |
|                                  |
| Model Repository                 |
| Execution Records                |
| Evidence Store                   |
+----------------------------------+
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Agent Runtime | 管理 Agent 执行环境 |
| Requirement Analyzer | 分析需求文档 |
| Modeling Planner | 生成建模计划 |
| Language Selector | 选择建模语言 |
| MCP Tool Selector | 选择正式工具 |
| MCP Gateway | 提供协议入口 |
| Capability Executor | 统一执行能力 |
| Workflow Coordinator | 管理工作流 |
| Validation Analyzer | 分析验证结果 |
| Formal Coordinator | 调度形式化验证 |
| Evidence Manager | 管理证据 |
| Audit Manager | 管理审计记录 |

---

## 4. 端到端实验案例

### 4.1 Golden Project

使用 TaskFlow 轻量级任务管理系统。

需求范围：

- 创建 Project。
- 创建 Task。
- 查询 Task。
- 更新 Task。
- Task 必须属于有效 Project。
- Task 状态必须合法。
- Task 创建必须满足领域约束。
- 任务处理流程需要支持验证和拒绝。
- 架构组件必须支持相关业务能力。

### 4.2 输入需求

Agent 接收 Markdown 需求文档：

```markdown
# TaskFlow Requirements

1. The system shall allow users to create projects.
2. The system shall allow users to create tasks.
3. Every task must belong to an existing project.
4. Task titles must not be empty.
5. Tasks must support valid lifecycle transitions.
6. Invalid tasks must be rejected.
7. Task creation and persistence must be traceable.
```

该文档仅用于 PoC 实验，正式需求必须具有独立身份、版本和来源追踪。

### 4.3 预期模型

| 建模语言 | 建模内容 |
|---|---|
| UML | Project、Task、关联关系、Task State Machine |
| BPMN | Task 创建、验证、保存、拒绝流程 |
| C4 | System Context、Container、Component |
| Lean 4 | 领域约束和定理 |
| SMT | 约束可满足性和冲突分析 |
| TLA+ | 状态转换和并发行为 |

---

## 5. Agent 工作流

### 5.1 阶段定义

```text
S1 Requirement Intake
S2 Requirement Analysis
S3 Modeling Planning
S4 Model Generation
S5 Model Validation
S6 Cross-Model Mapping
S7 Consistency Validation
S8 Formal Verification
S9 Baseline Creation
S10 Engineering Handoff
```

### 5.2 工作流状态

- CREATED
- ANALYZING
- PLANNING
- WAITING_FOR_APPROVAL
- MODELING
- VALIDATING
- MAPPING
- CONSISTENCY_CHECKING
- FORMAL_VERIFYING
- READY_FOR_BASELINE
- COMPLETED
- FAILED
- BLOCKED
- CANCELLED

每个阶段必须有明确输入、输出、前置条件和失败处理。

### 5.3 状态转换原则

1. 前置条件不满足，不得进入下一阶段。
2. 用户决策未完成时，进入 WAITING_FOR_APPROVAL。
3. 验证失败时，保留失败结果。
4. 自动修正必须创建新的模型修订。
5. 不能通过覆盖历史资产来消除失败记录。
6. 任务取消必须记录取消原因。

---

## 6. 需求理解与建模规划

### 6.1 Requirement Analyzer

输入：

- 需求文档。
- 文档版本。
- 文档来源。
- 用户上下文。
- 已确认的业务约束。

输出：

```text
RequirementAnalysis
├── AnalysisId
├── SourceDocument
├── RequirementItems
├── Actors
├── BusinessRules
├── Constraints
├── Ambiguities
├── Conflicts
├── Assumptions
└── Confidence
```

### 6.2 需求分类

建议支持：

- FUNCTIONAL_REQUIREMENT
- NON_FUNCTIONAL_REQUIREMENT
- BUSINESS_RULE
- CONSTRAINT
- DATA_REQUIREMENT
- INTERFACE_REQUIREMENT
- SECURITY_REQUIREMENT
- PERFORMANCE_REQUIREMENT
- QUALITY_ATTRIBUTE

### 6.3 歧义处理

Agent 必须识别：

- 需求缺少明确条件。
- 同一需求存在多种解释。
- 需求之间存在冲突。
- 需求与已有模型冲突。
- 需求中存在未确认的业务假设。

不能将模型推断的内容自动转换为正式需求。

### 6.4 Modeling Plan

```text
ModelingPlan
├── PlanId
├── RequirementReferences
├── SelectedLanguages
├── ModelTasks
├── MappingTasks
├── ValidationTasks
├── FormalProperties
├── Dependencies
├── ApprovalRequirements
└── ExpectedArtifacts
```

Agent 必须先生成建模计划，再开始正式模型创建。

---

## 7. MCP Tool 设计

### 7.1 Tool 分组

#### Requirement Tools

- requirement.parse
- requirement.analyze
- requirement.trace
- requirement.clarify

#### Model Tools

- model.create
- model.read
- model.update
- model.search
- model.validate
- model.revision.create
- model.baseline.create

#### Language Tools

- language.discover
- language.inspect
- language.validate

#### Mapping Tools

- mapping.discover
- mapping.create
- mapping.validate
- mapping.execute
- mapping.inspect

#### Consistency Tools

- consistency.plan
- consistency.execute
- consistency.inspect
- consistency.conflicts.list

#### Formal Tools

- formal.property.create
- formal.obligation.generate
- formal.backend.discover
- formal.execute
- formal.result.inspect
- formal.evidence.get
- formal.reproduce

#### Engineering Tools

- engineering.prototype.discover
- engineering.prototype.inspect
- engineering.generation.plan
- engineering.project.generate
- engineering.project.verify

### 7.2 Tool 契约

每个 MCP Tool 必须定义：

- Tool Name。
- Description。
- Input Schema。
- Output Schema。
- Capability Reference。
- Required Permission。
- Risk Level。
- Idempotency。
- Timeout。
- Error Contract。

MCP Tool 的输入输出必须与 Capability Definition 保持一致或具有经过验证的适配映射。

### 7.3 Tool 设计原则

1. Tool 名称表达业务意图。
2. 参数必须结构化。
3. 输出必须包含正式资产引用。
4. 错误必须可分类。
5. 高风险操作需要明确授权。
6. 写操作需要支持幂等策略。
7. 不允许将自然语言任意文本直接作为模型仓库写入命令。

---

## 8. MCP 调用执行机制

### 8.1 标准执行链

```text
Agent
  |
  v
Discover Tool
  |
  v
Read Tool Schema
  |
  v
Prepare Arguments
  |
  v
MCP Request
  |
  v
Gateway Validation
  |
  v
Authorization
  |
  v
Capability Executor
  |
  v
Domain Operation
  |
  v
Execution Record
  |
  v
Structured Result
```

### 8.2 执行上下文

```text
AgentExecutionContext
├── WorkflowId
├── TaskId
├── PrincipalId
├── DelegationId
├── CapabilityId
├── CorrelationId
├── ModelReferences
├── BaselineReference
├── PermissionContext
└── ResourceLimits
```

### 8.3 权限原则

Agent 不应继承用户的全部权限。

每次调用都必须检查：

- 当前 Principal。
- Delegation 授权。
- Capability 权限。
- 目标模型范围。
- 操作风险等级。
- 当前 Workflow 状态。
- 资源限制。

默认拒绝未明确授权的操作。

---

## 9. 形式化验证集成

### 9.1 验证任务规划

Agent 根据性质选择后端：

| 性质 | 推荐后端 |
|---|---|
| 类型和定义性质 | Lean 4 |
| 领域定理 | Lean 4 |
| 约束可满足性 | SMT |
| 约束冲突 | SMT |
| 状态转换安全性 | TLA+ |
| 并发交错行为 | TLA+ |
| 有限状态可达性 | TLA+ |
| 复杂映射约束 | SMT / Lean |

### 9.2 调用原则

Agent 不直接调用 Lean、SMT 或 TLC 的任意系统命令。

统一调用：

```text
Agent
  |
  v
formal.execute
  |
  v
Capability Executor
  |
  v
Formal Backend Registry
  |
  v
Backend Adapter
  |
  v
Isolated Execution
```

### 9.3 结果解释

Agent 可以解释：

- 已证明的性质。
- 已发现的反例。
- 未解决的证明义务。
- 形式化映射缺口。
- 资源限制导致的超时。
- 后端执行失败。

Agent 不得将：

- UNKNOWN 解释为通过。
- TIMEOUT 解释为失败命题。
- 编译错误解释为反例。
- 模型检查范围内通过解释为无限状态系统全部正确。

---

## 10. 受控修正机制

### 10.1 修正分类

| 类别 | 示例 | 处理方式 |
|---|---|---|
| DETERMINISTIC | 缺少必填字段 | 可自动修正 |
| STRUCTURAL | 无效引用 | 规则允许时自动修正 |
| MAPPING | 映射缺失或错误 | Agent 建议，必要时审批 |
| SEMANTIC | 业务规则冲突 | 用户或领域专家裁决 |
| FORMALIZATION | 形式化定义错误 | 修改映射并重新验证 |
| ASSUMPTION | 假设不明确 | 用户确认 |
| TRUST_POLICY | 不可信公理或扩展 | 阻止正式发布 |

### 10.2 修正流程

```text
Validation Finding
       |
       v
Conflict Classification
       |
       v
Correction Proposal
       |
       v
Risk Assessment
       |
       +---- Low Risk ----> Authorized Auto-Fix
       |
       +---- High Risk ---> User Approval
       |
       v
Create New Revision
       |
       v
Revalidate
       |
       v
Collect New Evidence
```

### 10.3 禁止操作

Agent 不得：

- 为通过验证而删除正式约束。
- 擅自降低验证规则严重程度。
- 未经批准改变业务语义。
- 修改历史证明证据。
- 将失败执行记录改写为成功。
- 覆盖用户管理的工程文件。

---

## 11. Agent Workflow 持久化

### 11.1 Workflow Record

```text
AgentWorkflow
├── WorkflowId
├── WorkflowType
├── InputReferences
├── CurrentStage
├── State
├── AgentIdentity
├── DelegationReference
├── ExecutionReferences
├── ArtifactReferences
├── ApprovalRecords
├── FailureRecords
├── CreatedAt
└── UpdatedAt
```

### 11.2 阶段执行记录

每个阶段必须保存：

- 输入。
- 输出。
- 使用的 MCP Tools。
- Capability Execution IDs。
- 模型修订。
- 验证结果。
- 失败原因。
- 人工审批。
- Agent 解释。

### 11.3 恢复机制

系统应支持：

- 从失败阶段恢复。
- 从等待审批状态继续。
- 从中断执行状态恢复。
- 查询历史执行。
- 取消未完成工作流。

恢复执行前必须重新检查模型修订、授权状态和前置条件。

---

## 12. 安全与治理

### 12.1 信任边界

```text
Untrusted Requirement
        |
        v
Agent Analysis
        |
        v
Validated Capability Input
        |
        v
Authorized Executor
        |
        v
Controlled Domain Operation
        |
        v
Verified Evidence
```

需求文档、Agent 输出、外部模型文件及生成代码均视为不可信输入。

### 12.2 风险等级

沿用 MLT-ARCH-012 的风险体系：

- R0：只读查询。
- R1：可恢复的低风险修改。
- R2：影响模型语义或正式资产的修改。
- R3：工程执行、外部系统操作或高风险变更。

风险等级应结合具体操作和执行环境评估，不能只根据 Tool 名称判断。

### 12.3 审计要求

必须记录：

- Agent 身份。
- MCP Client 身份。
- Delegation。
- Capability。
- 参数摘要。
- 执行结果。
- 时间和关联 ID。
- 模型修订。
- 审批记录。
- 证据引用。

敏感参数不应无条件写入普通日志。

---

## 13. 端到端 PoC 实验

### 13.1 实验一：需求理解

输入 TaskFlow 需求文档。

预期：

- 生成需求清单。
- 识别业务规则。
- 提取歧义。
- 建立需求身份。
- 形成建模计划。

### 13.2 实验二：多模型创建

生成：

- UML Class Model。
- UML State Machine。
- BPMN Process。
- C4 Architecture Model。

验证：

- 原生模型文件有效。
- 元模型版本明确。
- 元素身份稳定。
- 模型修订能够持久化。

### 13.3 实验三：跨模型映射

建立：

- Requirement → UML。
- UML → BPMN。
- BPMN → C4。
- UML State Machine → TLA+。
- UML Domain Model → Lean。
- Domain Constraints → SMT。

每个映射必须保存定义、版本和保真度。

### 13.4 实验四：冲突检测

主动注入：

- Task 不关联 Project。
- BPMN 缺少保存活动。
- C4 缺少必要实现组件。
- 非法状态转换。
- 未确认的语义映射。
- 过期模型修订。

Agent 必须识别问题并形成结构化修正建议。

### 13.5 实验五：形式化验证

执行：

- Lean 4：Task 领域定理。
- SMT：领域约束冲突。
- TLA+：状态转换安全性。

每项执行必须形成独立证据。

### 13.6 实验六：恢复与审计

模拟：

- MCP 调用超时。
- Agent 中断。
- 后端失败。
- 用户审批等待。
- 模型版本发生变化。

检查工作流能否安全恢复。

---

## 14. 自动化测试

### 14.1 Agent 测试

| 编号 | 测试内容 |
|---|---|
| AG-001 | 需求分类 |
| AG-002 | 歧义识别 |
| AG-003 | 建模语言选择 |
| AG-004 | 建模计划生成 |
| AG-005 | 工具选择 |
| AG-006 | 验证结果解释 |
| AG-007 | 失败分类 |
| AG-008 | 修正建议 |
| AG-009 | 用户审批等待 |
| AG-010 | 工作流恢复 |

### 14.2 MCP 测试

| 编号 | 测试内容 |
|---|---|
| MCP-001 | Tool Discovery |
| MCP-002 | Input Schema Validation |
| MCP-003 | Capability Mapping |
| MCP-004 | Authorization |
| MCP-005 | Delegation |
| MCP-006 | Idempotency |
| MCP-007 | Timeout |
| MCP-008 | Structured Error |
| MCP-009 | Execution Record |
| MCP-010 | Audit Trace |

### 14.3 端到端测试

| 编号 | 测试内容 |
|---|---|
| E2E-001 | 需求到模型 |
| E2E-002 | 模型到映射 |
| E2E-003 | 跨模型一致性 |
| E2E-004 | Lean 证明 |
| E2E-005 | SMT 约束求解 |
| E2E-006 | TLA+ 模型检查 |
| E2E-007 | 冲突注入 |
| E2E-008 | Agent 受控修正 |
| E2E-009 | 工作流恢复 |
| E2E-010 | 完整证据追踪 |

---

## 15. 优先级

### P0

- MCP Gateway 集成。
- Capability Registry 发现。
- Agent 工作流状态管理。
- 需求分析和建模计划。
- Model Tools 调用。
- 一致性验证工具调用。
- 正式执行记录。
- 权限和 Delegation。
- TaskFlow 最小闭环。

### P1

- Lean、SMT、TLA+ 统一调度。
- Agent 自动修正建议。
- 多模型映射协调。
- 审批和恢复机制。
- 证据完整性检查。
- 工作流审计。

### P2

- 多 Agent 协作。
- 复杂任务规划。
- 动态后端选择优化。
- 任务成本优化。
- 长时间运行的 Agent Workflow。

---

## 16. 验收标准

### 16.1 功能验收

1. Agent 能够分析 TaskFlow 需求。
2. Agent 能够生成多模型建模计划。
3. Agent 能够通过 MCP 创建和查询模型。
4. Agent 能够调用跨模型映射能力。
5. Agent 能够执行一致性验证。
6. Agent 能够调用形式化验证能力。
7. Agent 能够解释验证结果。
8. Agent 能够完成受控修正流程。
9. Agent 能够恢复中断工作流。

### 16.2 治理验收

1. Agent 不直接访问 Repository。
2. 所有写操作通过 Capability Executor。
3. 所有执行具有正式记录。
4. 用户未批准的业务语义不被自动修改。
5. Agent 不能伪造模型身份和证明证据。
6. 历史模型和执行证据不可被覆盖。
7. Delegation 和权限边界有效。

### 16.3 端到端验收

必须完成一次从需求输入到多模型验证结果的完整实验，并提供：

- 需求分析结果。
- 建模计划。
- 模型资产。
- MCP 调用记录。
- 映射关系。
- 一致性验证报告。
- Lean 证明证据。
- SMT 求解证据。
- TLA+ 模型检查证据。
- Agent Workflow 执行记录。
- 最终审计报告。

### 16.4 完成定义

只有真实运行完整端到端流程，并完成测试、证据检查和安全审查后，才能判定 PoC 通过。

Agent 能够生成一份看似完整的 Markdown 报告，不构成工程验证通过的证据。

---

## 17. 候选架构决策

以下 ADR 待 PoC 验证：

| ADR | 主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-059 | Agent 定位 | 工作流协调者 |
| ADR-MODEL-POC-060 | MCP 定位 | Capability Protocol Adapter |
| ADR-MODEL-POC-061 | 领域能力执行 | 统一 Capability Executor |
| ADR-MODEL-POC-062 | Agent 工作流 | 持久化状态机 |
| ADR-MODEL-POC-063 | 任务规划 | Modeling Plan 优先 |
| ADR-MODEL-POC-064 | Agent 权限 | 显式 Delegation |
| ADR-MODEL-POC-065 | 形式化调度 | Formal Backend Registry |
| ADR-MODEL-POC-066 | 自动修正 | 风险分级和授权 |
| ADR-MODEL-POC-067 | 工作流恢复 | 阶段级恢复 |
| ADR-MODEL-POC-068 | 端到端证据 | 统一 Traceability |

---

## 18. 预期交付物

1. Agent Runtime 集成原型。
2. MCP Gateway 集成原型。
3. Capability Registry 与 Executor 调用实现。
4. Requirement Analyzer。
5. Modeling Planner。
6. 多模型工作流。
7. Formal Backend Coordinator。
8. Agent 修正与审批机制。
9. Workflow Persistence。
10. TaskFlow 端到端实验。
11. 自动化测试报告。
12. 安全和审计报告。
13. ADR 验证报告。

**最终原则：Agent 负责理解、规划和协调，MCP 负责标准化访问，Modlattice 负责领域规则、模型资产和正式执行。任何 Agent 的自然语言结论，都必须经过正式领域能力和证据体系才能成为系统认可的结果。**

