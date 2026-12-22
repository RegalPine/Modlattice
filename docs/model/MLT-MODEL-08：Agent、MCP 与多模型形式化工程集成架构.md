# MLT-MODEL-08：Agent、MCP 与多模型形式化工程集成架构

- **规范编号**：MLT-MODEL-08
- **规范名称**：Agent、MCP 与多模型形式化工程集成架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01 至 MLT-MODEL-07

---

## 1. 建设目标

建立 Agent 驱动的多模型工程执行体系，使 AI Agent 能够基于需求文档组织 UML、BPMN、SysML、ArchiMate、C4 等模型的创建、转换、验证和形式化证明。

核心目标：

1. 支持 Agent 理解需求并规划多模型工程任务。
2. 支持多建模语言的自动选择与协同建模。
3. 支持模型创建、解析、更新和版本管理。
4. 支持跨模型映射与一致性验证。
5. 支持 Lean、SMT、TLA+ 等证明后端。
6. 支持验证失败分析、修复建议和重新验证。
7. 支持完整的需求到工程交付追踪。
8. 通过 MCP 向 Agent 暴露标准化领域能力。
9. 保证 Agent 操作具有权限边界、执行记录和证据。

核心定位：

**Agent 是多模型工程的智能协调者，Modlattice 是模型资产、领域规则、执行和验证结果的权威管理主体。**

## 2. 总体架构

```text
                  User Requirements
                         |
                         v
                   AI Agent Layer
                         |
              +----------+----------+
              |          |          |
              v          v          v
         Requirement  Modeling   Verification
         Intelligence  Planner    Planner
              |          |          |
              +----------+----------+
                         |
                         v
                    MCP Gateway
                         |
                         v
                 Capability Executor
                         |
       +-----------------+------------------+
       |                 |                  |
       v                 v                  v
  Model Engineering  Model Integration  Formal Verification
       |                 |                  |
       v                 v                  v
 Language Adapters   Mapping Engine    Proof Backends
       |                 |                  |
       +-----------------+------------------+
                         |
                         v
                 Model Repository
                         |
                         v
                Evidence & Traceability
                         |
                         v
                 Engineering Delivery
```

### 2.1 架构分层

| 层 | 职责 |
|---|---|
| Agent Layer | 理解、规划、决策和协调 |
| MCP Gateway | Agent 与 Modlattice 的标准化交互 |
| Capability Layer | 提供正式领域能力 |
| Model Engineering | 模型创建、解析、更新和管理 |
| Integration Layer | 跨模型映射与一致性 |
| Formal Layer | 形式化建模、证明义务和后端执行 |
| Repository Layer | 模型、版本和基线存储 |
| Evidence Layer | 追踪、执行记录和验证证据 |
| Delivery Layer | 生成工程成果和交付报告 |

## 3. Agent 职责模型

### 3.1 Agent 核心职责

Agent 负责：

- 需求理解与歧义识别。
- 建模语言选择。
- 建模任务分解。
- 模型创建与更新规划。
- 模型关系规划。
- 映射规则选择。
- 一致性验证范围规划。
- 形式化属性候选识别。
- Proof Obligation 组织。
- 验证结果分析。
- 冲突解释和修复建议。
- 工程交付协调。

Agent 不负责：

- 直接修改模型数据库。
- 绕过 Schema 验证。
- 伪造模型修订。
- 自行声明形式化证明通过。
- 修改可信证明后端的检查结果。
- 将未经批准的假设标记为正式需求。
- 将未执行的测试标记为通过。

### 3.2 Agent 与 Domain Core

Agent 不应直接依赖数据库表结构或内部 Repository 实现。

正式调用链：

```text
Agent
  |
  v
MCP Tool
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
Repository Port
```

所有正式领域操作均应经过统一 Capability Executor。

## 4. Agent 工作流程

### 4.1 端到端流程

```text
Requirement Input
       |
       v
Requirement Analysis
       |
       v
Ambiguity Resolution
       |
       v
Modeling Plan
       |
       v
Model Generation
       |
       v
Model Validation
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
Engineering Generation
       |
       v
Engineering Verification
       |
       v
Delivery
```

各阶段必须具有明确输入、输出和完成条件。

### 4.2 阶段定义

| 阶段 | 主要输入 | 主要输出 |
|---|---|---|
| Requirement Analysis | 需求文档 | Requirement Model |
| Modeling Plan | Requirement Model | Modeling Plan |
| Model Generation | Modeling Plan | Native Model Assets |
| Model Validation | Native Models | Validation Results |
| Model Integration | Validated Models | Mapping Assets |
| Consistency Validation | Integrated Models | Consistency Report |
| Formal Verification | Formal Properties | Proof Evidence |
| Engineering Generation | Validated Models、Prototype | Project |
| Engineering Verification | Generated Project | Verification Report |
| Delivery | 全部正式资产 | Delivery Package |

### 4.3 阶段状态

- NOT_STARTED
- PLANNED
- READY
- RUNNING
- SUCCEEDED
- PARTIALLY_SUCCEEDED
- FAILED
- BLOCKED
- REQUIRES_REVIEW
- CANCELLED

阶段成功不意味着整个工程任务成功。

## 5. Modeling Planner

### 5.1 规划目标

根据需求内容、工程目标和用户选择，确定需要使用的建模语言及模型组合。

例如：

| 目标 | 建模语言 |
|---|---|
| 业务流程分析 | BPMN |
| 面向对象结构设计 | UML |
| 系统需求与工程约束 | SysML |
| 企业架构 | ArchiMate |
| 软件架构可视化 | C4 |

模型组合应依据实际需求选择，不要求每个项目都使用全部建模语言。

### 5.2 Modeling Plan

```rust
pub struct ModelingPlan {
    pub plan_id: ModelingPlanId,
    pub requirement_revision: ModelRevisionRef,
    pub selected_languages: Vec<LanguageReference>,
    pub model_tasks: Vec<ModelTask>,
    pub mapping_tasks: Vec<MappingTask>,
    pub consistency_tasks: Vec<ConsistencyTask>,
    pub formal_tasks: Vec<FormalTask>,
    pub dependencies: Vec<TaskDependency>,
    pub assumptions: Vec<AssumptionRef>,
}
```

### 5.3 规划约束

- 每个模型任务必须具有明确目标。
- 每个模型必须绑定明确的元模型版本。
- 每个跨模型映射任务必须声明来源和目标。
- 每个形式化任务必须具有明确性质。
- 规划必须识别未知信息和待确认问题。
- Agent 不得将推测内容伪装成用户批准的事实。

## 6. MCP 工具架构

### 6.1 MCP 定位

MCP 是 Agent 访问 Modlattice 能力的协议接口。

MCP Tool 不是独立领域服务，也不是业务规则实现主体。

所有 MCP Tool 必须映射到正式 Capability。

### 6.2 工具分组

**Requirement Tools**

- requirement.parse
- requirement.analyze
- requirement.clarify
- requirement.trace

**Model Tools**

- model.create
- model.read
- model.update
- model.search
- model.validate
- model.revision.create

**Language Tools**

- language.discover
- language.inspect
- language.parse
- language.export

**Mapping Tools**

- mapping.discover
- mapping.inspect
- mapping.plan
- mapping.execute
- mapping.validate

**Consistency Tools**

- consistency.plan
- consistency.execute
- consistency.report
- consistency.explain

**Formal Tools**

- formal.property.discover
- formalization.create
- proof.obligation.generate
- proof.execute
- proof.result.read
- proof.evidence.read

**Engineering Tools**

- engineering.prototype.discover
- engineering.prototype.inspect
- engineering.generate
- engineering.diff
- engineering.build
- engineering.test
- engineering.verify

### 6.3 MCP Tool 契约

每个 Tool 必须声明：

- Tool Identity。
- Description。
- Input Schema。
- Output Schema。
- Capability Reference。
- Risk Level。
- Permission Requirement。
- Execution Mode。
- Idempotency。
- Timeout。
- Version。
- Error Contract。

Tool 输出应提供正式资源引用，而不是仅返回难以追踪的自然语言文本。

## 7. Agent 执行上下文

### 7.1 Execution Context

```rust
pub struct AgentExecutionContext {
    pub execution_id: ExecutionId,
    pub principal: PrincipalRef,
    pub delegation: DelegationRef,
    pub project_id: Option<ProjectId>,
    pub requirement_revision: Option<ModelRevisionRef>,
    pub model_baseline: Option<BaselineRef>,
    pub task_id: AgentTaskId,
    pub correlation_id: CorrelationId,
    pub budget: ExecutionBudget,
    pub permissions: PermissionSet,
}
```

### 7.2 上下文管理

上下文必须明确：

- 用户身份。
- Agent 身份。
- Delegation 范围。
- 当前项目。
- 当前模型基线。
- 当前任务。
- 可调用能力。
- 资源预算。
- 执行期限。

Agent 不得默认继承用户全部权限。

### 7.3 任务隔离

不同 Agent Task 的执行状态必须隔离。

多个任务并发操作同一模型时，必须使用版本冲突检测、事务控制或明确的写入协调策略。

## 8. 多模型协同建模

### 8.1 建模顺序

建议采用以下顺序：

1. Requirement Model。
2. SysML Requirement（需要系统工程需求时）。
3. BPMN Process。
4. Domain Model。
5. UML Structural Model。
6. UML Behavioral Model。
7. C4 Architecture。
8. ArchiMate Enterprise Architecture。

这是候选工作顺序，而不是固定依赖链。

实际项目可以按需要跳过某些模型，或调整建模顺序。

### 8.2 模型生成要求

每次模型生成必须：

- 选择正式元模型。
- 生成稳定元素身份。
- 保存原生模型内容。
- 保存来源和追踪信息。
- 执行结构验证。
- 执行必要的语义验证。
- 保存模型修订。
- 报告未知和未决事项。

Agent 生成内容必须通过 Modlattice 模型验证流程才能进入正式模型资产。

### 8.3 人机协作

需要用户确认的事项：

- 业务需求存在重大歧义。
- 关键架构边界尚未明确。
- 关键业务规则存在多个解释。
- 形式化假设影响验证结论。
- 自动修复会改变需求语义。
- 工程生成会覆盖用户维护的文件。

## 9. 形式化验证工作流

### 9.1 属性识别

Agent 可以从需求和模型中识别候选形式化属性：

- Safety。
- Liveness。
- Invariant。
- Reachability。
- State Transition Constraint。
- Refinement。
- Equivalence。
- Consistency。

候选属性必须经过正式化，不能直接将自然语言解释视为数学定义。

### 9.2 后端选择

| 验证任务 | 首选后端 |
|---|---|
| 定理与逻辑性质证明 | Lean 4 |
| 约束满足和反例搜索 | SMT |
| 并发和状态转换 | TLA+ |
| 有限状态空间探索 | Model Checker |

后端选择由任务性质、语义表达能力和可信边界决定。

### 9.3 Proof Workflow

```text
Formal Property
      |
      v
Formalization Mapping
      |
      v
Proof Obligation
      |
      v
Backend Selection
      |
      v
Backend Execution
      |
      v
Checker Result
      |
      v
Evidence Collection
      |
      v
Proof Assessment
```

### 9.4 结果裁决

| 结果 | Agent 可执行行为 |
|---|---|
| PROVED | 解释证明范围并关联证据 |
| DISPROVED | 分析反例并定位源模型 |
| UNKNOWN | 分析求解器或形式化限制 |
| TIMEOUT | 评估资源和证明策略 |
| FAILED | 分析后端错误 |
| BLOCKED | 补充必要前置条件 |
| INCONCLUSIVE | 请求进一步验证或人工裁决 |

Agent 不得自行将 UNKNOWN、TIMEOUT 或 FAILED 升级为 PROVED。

## 10. 验证失败与自动修复

### 10.1 失败分类

- MODEL_DEFECT
- MAPPING_DEFECT
- CONSISTENCY_DEFECT
- FORMALIZATION_DEFECT
- ASSUMPTION_GAP
- PROOF_GAP
- BACKEND_FAILURE
- RESOURCE_LIMIT
- REQUIREMENT_AMBIGUITY

### 10.2 修复策略

| 类型 | 推荐处理 |
|---|---|
| 模型结构错误 | 可提出局部修复 |
| 元模型不匹配 | 重新解析或调整模型 |
| 映射错误 | 修订映射规则 |
| 跨模型冲突 | 定位冲突并提出协调方案 |
| 形式化缺陷 | 修订形式化映射 |
| 假设缺失 | 请求确认或补充证据 |
| 证明超时 | 调整策略和预算 |
| 后端失败 | 修复执行环境 |

### 10.3 自动修复约束

允许自动修复：

- 不改变语义的格式错误。
- 可确定的引用修复。
- 符合明确规则的结构规范化。
- 不影响用户数据的派生索引重建。

必须经过审批：

- 修改业务规则。
- 改变状态机语义。
- 修改需求约束。
- 修改正式假设。
- 改变跨模型映射含义。
- 覆盖用户维护的工程文件。

每次修复必须形成独立变更记录，并重新执行受影响的验证任务。

## 11. Agent 任务编排

### 11.1 Workflow Engine

建议使用显式状态机管理 Agent 工程任务，而不是仅依靠对话上下文维持流程状态。

核心对象：

- Agent Task。
- Workflow Definition。
- Workflow Instance。
- Task Dependency。
- Execution Record。
- Approval Request。
- Verification Result。

### 11.2 编排模式

- Sequential：顺序执行。
- Parallel：独立任务并行。
- Conditional：条件分支。
- Review Gate：人工审查。
- Retry：受预算限制的重试。
- Compensation：失败后的补偿操作。

### 11.3 关键控制

- 同一模型写操作需要冲突控制。
- 证明任务可以并行，但必须绑定相同的目标基线。
- 后续任务必须检查前置任务状态。
- 重试不得重复执行非幂等操作。
- 取消任务不得留下未登记的部分变更。
- 工作流必须支持恢复和审计。

## 12. 证据与可追溯性

### 12.1 统一追踪链

```text
Requirement
    |
    v
Requirement Model
    |
    v
SysML / BPMN / UML / ArchiMate / C4
    |
    v
Model Mapping
    |
    v
Consistency Validation
    |
    v
Formal Property
    |
    v
Proof Obligation
    |
    v
Proof Evidence
    |
    v
Prototype
    |
    v
Generated Project
    |
    v
Build / Test / Verification Evidence
```

### 12.2 证据类型

- Requirement Evidence。
- Model Evidence。
- Mapping Evidence。
- Consistency Evidence。
- Formal Proof Evidence。
- Generation Evidence。
- Build Evidence。
- Test Evidence。
- Delivery Evidence。

### 12.3 证据绑定

所有证据必须绑定：

- Project ID。
- Model ID。
- Model Revision。
- Model Baseline。
- Metamodel Version。
- Adapter Version。
- Mapping Version。
- Formalization Version。
- Backend Version。
- Execution ID。
- Artifact Hash。

证明证据与工程测试证据必须严格区分。

## 13. TaskFlow 综合案例

### 13.1 需求

TaskFlow 系统支持：

- 创建项目。
- 创建任务。
- 更新任务状态。
- 归档项目。
- 禁止在已归档项目中创建任务。

### 13.2 多模型资产

| 建模语言 | 主要内容 |
|---|---|
| Requirement Model | 功能需求与业务约束 |
| SysML | 系统需求与验证案例 |
| BPMN | 创建任务业务流程 |
| UML Class | Project、Task |
| UML State Machine | Task 生命周期 |
| C4 | 系统、容器和组件架构 |
| ArchiMate | 业务能力与应用架构 |

### 13.3 Agent 执行过程

1. 读取需求文档。
2. 建立 Requirement Model。
3. 识别归档约束。
4. 规划 BPMN 和 UML 模型。
5. 建立领域对象与架构模型。
6. 创建跨模型映射。
7. 执行一致性验证。
8. 识别形式化性质。
9. 生成 Lean Proof Obligation。
10. 调用 Lean 后端。
11. 保存证明证据。
12. 选择经过验证的 Prototype。
13. 生成工程。
14. 执行构建与测试。
15. 生成交付报告。

### 13.4 交付条件

必须分别报告：

- 需求建模状态。
- 单模型验证状态。
- 跨模型一致性状态。
- 形式化证明状态。
- Prototype 验证状态。
- 工程生成状态。
- 构建测试状态。

任何一项未完成，都必须明确显示。

## 14. 安全与治理

Agent 工程操作遵循以下原则：

1. 默认拒绝未授权操作。
2. Agent 必须使用明确 Delegation。
3. 高风险操作需要审批。
4. 正式模型修改必须创建修订。
5. 证明结果必须来自可信后端。
6. 用户修改文件不得被静默覆盖。
7. 工程生成必须支持 Dry Run。
8. 所有执行必须保留审计记录。
9. 外部模型和工具输出视为不可信数据。
10. 形式化假设不能通过自动推测获得批准。

## 15. Rust 工程模块建议

```text
crates/
  agent-integration/
  agent-context/
  agent-planner/
  agent-workflow/
  agent-task/

  mcp-gateway/
  mcp-tool-registry/
  mcp-capability-adapter/

  modeling-planner/
  modeling-orchestrator/

  model-integration/
  consistency-engine/
  joint-verification/

  formal-orchestrator/
  proof-backend/
  proof-evidence/

  agent-governance/
  agent-audit/
  engineering-delivery/
```

模块边界以实际依赖和职责为准，不应为了目录数量而过度拆分。

## 16. 实施优先级

### P0：Agent 多模型基础闭环

- Agent Execution Context。
- Modeling Plan。
- MCP Gateway。
- Capability Executor 集成。
- UML、BPMN、C4 适配器调用。
- Model Validation。
- Mapping 与 Consistency Workflow。
- 任务状态管理。
- 执行审计。

### P1：形式化验证集成

- Formal Property Discovery。
- Proof Obligation Generation。
- Lean Backend。
- SMT Backend。
- TLA+ Backend。
- 证明结果解释。
- 失败分类和裁决。
- Evidence Binding。

### P2：智能工程治理

- 多 Agent 协作。
- 增量联合验证。
- 自动修复建议。
- Proof Strategy Optimization。
- 证明复用。
- 跨项目模型复用。
- 高级审批和策略管理。

## 17. 验收标准

- [ ] Agent 能够根据需求生成 Modeling Plan。
- [ ] 能够选择合适的建模语言。
- [ ] 能够通过 MCP 调用正式领域能力。
- [ ] 能够创建并管理多语言模型资产。
- [ ] 能够组织跨模型映射。
- [ ] 能够执行跨模型一致性验证。
- [ ] 能够创建形式化性质和 Proof Obligation。
- [ ] 能够调用 Lean 等可信后端。
- [ ] 能够区分证明失败与命题被反驳。
- [ ] 能够定位反例涉及的模型元素。
- [ ] 能够管理人工审批和自动修复边界。
- [ ] 能够建立完整需求到工程交付追踪链。
- [ ] 能够生成可审计的工程交付报告。

## 18. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-043 | Agent 作为多模型工程协调者 |
| ADR-MODEL-044 | MCP 作为标准化能力访问协议 |
| ADR-MODEL-045 | 所有正式操作经过 Capability Executor |
| ADR-MODEL-046 | Modeling Plan 作为多模型任务执行依据 |
| ADR-MODEL-047 | Agent 不得自行裁决正式证明结果 |
| ADR-MODEL-048 | 自动修复必须遵循语义影响和权限边界 |
| ADR-MODEL-049 | 多模型工程采用显式 Workflow 状态管理 |
| ADR-MODEL-050 | 全过程建立统一可追溯证据链 |

---

## 19. MLT-MODEL 系列完成声明

MLT-MODEL 系列八份主体规范已经形成完整设计体系：

| 编号 | 规范名称 |
|---|---|
| MLT-MODEL-01 | 多建模语言集成与形式化验证体系总体规划 |
| MLT-MODEL-02 | 统一模型内核与多元元模型体系架构 |
| MLT-MODEL-03 | 建模语言适配器与原生语义保留架构 |
| MLT-MODEL-04 | 跨建模语言语义映射与模型转换体系架构 |
| MLT-MODEL-05 | 形式化验证内核与证明义务管理架构 |
| MLT-MODEL-06 | Lean 4 集成与可信证明后端实现架构 |
| MLT-MODEL-07 | 跨模型一致性验证与联合形式化验证架构 |
| MLT-MODEL-08 | Agent、MCP 与多模型形式化工程集成架构 |

### 系列总体架构结论

Modlattice 的多模型工程体系应具备以下完整能力：

1. 统一管理多种建模语言资产。
2. 保留各建模语言的原生语义。
3. 建立模型之间的可追溯映射。
4. 检查多个模型之间的一致性。
5. 将明确的模型语义转换为形式化表示。
6. 使用 Lean、SMT、TLA+ 等后端验证不同性质。
7. 通过 Agent 和 MCP 组织完整建模与验证流程。
8. 将验证证据与最终工程交付绑定。

**系列设计完成不等于功能实现完成。** 所有能力仍需通过 Rust 实现、后端集成、Golden Project、实际构建和测试逐步验证。