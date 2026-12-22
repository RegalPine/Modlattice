# MLT-MODEL-POC-11：TaskFlow 多模型形式化验证综合 Golden Project 技术方案

**文档编号**：MLT-MODEL-POC-11  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：综合技术验证方案  
**建议优先级**：P0  
**状态**：设计待实施  
**版本**：1.0

---

## 1. 目标与范围

### 1.1 建设目标

本 PoC 以 TaskFlow 轻量级任务管理系统为综合验证对象，将 MLT-MODEL-POC-02 至 POC-10 中定义的技术能力组合成一个可运行、可测试、可追溯、可复现的实验工程。

重点回答以下问题：

1. 不同建模语言能否在统一模型内核中共存，同时保留原生语义？
2. UML、BPMN、C4 之间能否建立可审查的语义映射？
3. 多模型之间的结构、语义和行为冲突能否被检测？
4. Lean 4、SMT、TLA+ 能否针对不同性质提供可信验证结果？
5. Agent 能否通过 MCP 协调整个多模型工程流程？
6. 模型、映射、验证任务和证明证据能否形成完整追踪链？
7. 模型变化、验证失败、工具中断和权限拒绝能否得到正确处理？

### 1.2 验证边界

本 PoC 不以实现完整商业化平台为目标。

| 范围 | 本阶段要求 |
|---|---|
| 统一模型内核 | 必须验证 |
| UML Adapter | 必须验证 |
| BPMN Adapter | 必须验证 |
| C4 Adapter | 必须验证 |
| 跨模型映射 | 必须验证 |
| 一致性验证 | 必须验证 |
| Lean 4 | 必须运行真实证明检查 |
| SMT | 必须运行真实约束求解 |
| TLA+ | 必须运行真实模型检查 |
| Agent/MCP | 必须验证端到端调用 |
| SysML、ArchiMate | 暂不要求完整实现 |
| 生产级多租户 | 不属于本阶段 |
| 完整工程代码生成 | 仅验证交接接口，不作为本阶段核心目标 |

### 1.3 核心验收原则

必须区分：

- 设计方案存在；
- 原型代码已经实现；
- 自动化测试已经运行；
- 验证后端真实执行；
- 验证结果具备可复现证据；
- 综合闭环通过验收。

任何阶段均不得仅凭文档、Agent 自述或模拟输出宣称验证成功。

---

## 2. Golden Project 需求基线

### 2.1 项目定义

项目名称：TaskFlow

项目目标：构建轻量级任务管理系统，支持项目管理、任务管理、任务状态流转及基础架构服务。

### 2.2 核心领域对象

#### Project

| 属性 | 类型 | 约束 |
|---|---|---|
| projectId | UUID | 全局唯一 |
| name | String | 非空 |
| description | String | 可选 |
| status | ProjectStatus | 必须为合法枚举 |
| createdAt | DateTime | 必须存在 |
| revision | Integer | 正整数 |

ProjectStatus：

- ACTIVE
- ARCHIVED

#### Task

| 属性 | 类型 | 约束 |
|---|---|---|
| taskId | UUID | 全局唯一 |
| projectId | UUID | 必须引用存在的 Project |
| title | String | 非空 |
| description | String | 可选 |
| status | TaskStatus | 必须为合法枚举 |
| createdAt | DateTime | 必须存在 |
| revision | Integer | 正整数 |

TaskStatus：

- CREATED
- IN_PROGRESS
- COMPLETED
- CANCELLED

### 2.3 核心业务规则

| 编号 | 规则 | 验证方式 |
|---|---|---|
| TF-BR-001 | Task 必须关联存在的 Project | 结构、语义、Lean |
| TF-BR-002 | Task 标题不能为空 | 结构、SMT |
| TF-BR-003 | Task 状态必须合法 | Schema、SMT |
| TF-BR-004 | Task ID 必须唯一 | Repository、SMT |
| TF-BR-005 | ARCHIVED Project 不允许创建新 Task | 语义、Lean |
| TF-BR-006 | COMPLETED Task 不允许直接回到 CREATED | 状态机、TLA+ |
| TF-BR-007 | 所有业务操作必须可追踪 | Traceability |
| TF-BR-008 | 并发更新不能静默覆盖其他修改 | Repository、TLA+ |

### 2.4 需求资产

需求输入至少包括：

- TaskFlow 需求说明文档；
- 需求唯一标识；
- 功能需求；
- 业务规则；
- 非功能需求；
- 需求来源和版本；
- 待澄清问题；
- 用户确认记录。

每条需求应具有稳定的 RequirementId。

未确认的业务假设必须标记为待确认，不得由 Agent 自动转换为正式业务规则。

---

## 3. 综合架构与工程结构

### 3.1 综合架构

```text
                    Requirement Documents
                            |
                            v
                       Agent Runtime
                            |
                      MCP Gateway
                            |
                    Capability Executor
                            |
              +-------------+-------------+
              |             |             |
              v             v             v
        Model Service  Mapping Service  Formal Service
              |             |             |
              +-------------+-------------+
                            |
                     Model Repository
                            |
                    Unified Model Kernel
                            |
             +--------------+--------------+
             |              |              |
             v              v              v
         UML Adapter    BPMN Adapter    C4 Adapter
             |              |              |
             +--------------+--------------+
                            |
                   Consistency Engine
                            |
                  Formal Validation Planner
                            |
             +--------------+--------------+
             |              |              |
             v              v              v
           Lean 4          SMT            TLA+
             |              |              |
             +--------------+--------------+
                            |
                     Evidence Store
                            |
                      Baseline
                            |
                    Engineering Handoff
```

### 3.2 建议 Rust Workspace

```text
modlattice-poc/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   ├── model-kernel/
│   ├── model-storage/
│   ├── model-repository/
│   ├── model-uml/
│   ├── model-bpmn/
│   ├── model-c4/
│   ├── model-mapping/
│   ├── model-consistency/
│   ├── formal-core/
│   ├── formal-lean/
│   ├── formal-smt/
│   ├── formal-tla/
│   ├── evidence-store/
│   ├── capability-registry/
│   ├── capability-executor/
│   ├── mcp-gateway/
│   └── agent-workflow/
├── lean/
│   ├── lakefile.toml
│   ├── lean-toolchain
│   ├── Modlattice/
│   └── Main.lean
├── smt/
│   ├── taskflow/
│   └── fixtures/
├── tla/
│   ├── TaskFlow.tla
│   ├── TaskFlow.cfg
│   └── fixtures/
├── fixtures/
│   ├── requirements/
│   ├── uml/
│   ├── bpmn/
│   ├── c4/
│   └── invalid/
├── mappings/
├── consistency-rules/
├── test-data/
├── tests/
│   ├── unit/
│   ├── adapter/
│   ├── integration/
│   ├── formal/
│   ├── security/
│   └── e2e/
└── evidence/
    ├── executions/
    ├── proofs/
    ├── counterexamples/
    ├── consistency/
    ├── reproducibility/
    └── reports/
```

目录划分是 PoC 建议，后续可根据实际依赖关系调整，但领域边界和证据边界不得因此消失。

### 3.3 技术实现原则

1. Rust 负责模型内核、适配器、映射、执行协调和证据管理。
2. Lean 4 负责定理证明及内核检查。
3. SMT 求解器负责约束可满足性与反例搜索。
4. TLA+ 工具链负责状态空间和并发行为模型检查。
5. Agent 通过 MCP 调用正式领域能力。
6. 所有外部执行器必须通过受控 Adapter 接入。
7. 原生模型、规范化投影和形式化表示分别存储。

---

## 4. 输入资产与多模型样例

### 4.1 UML Class Model

至少包含：

- Project；
- Task；
- Project 与 Task 的关联；
- ProjectStatus；
- TaskStatus；
- 相关属性及类型。

必须保留：

- XMI 原始文档；
- XMI 元素 ID；
- UML 元模型版本；
- Adapter 版本；
- 解析位置；
- 未知扩展。

### 4.2 UML State Machine

Task 状态转换：

```text
CREATED
   |
   v
IN_PROGRESS
   |
   v
COMPLETED

CREATED ---------> CANCELLED
IN_PROGRESS -----> CANCELLED
```

禁止：

```text
COMPLETED -> CREATED
COMPLETED -> IN_PROGRESS
CANCELLED -> CREATED
```

上述禁止规则必须通过正式状态机约束定义，不能仅靠图形布局表达。

### 4.3 BPMN Process

Task 创建流程：

```text
Start
  |
  v
Receive CreateTask Request
  |
  v
Validate Project
  |
  +---- Invalid ----> Reject Request ----> End
  |
  v
Validate Task Data
  |
  +---- Invalid ----> Return Validation Error
  |                            |
  |                            v
  |                           End
  v
Create Task
  |
  v
Persist Task
  |
  v
Return Task
  |
  v
End
```

需要验证：

- 流程节点可达性；
- Sequence Flow 合法性；
- Gateway 分支；
- 结束事件；
- Task 创建前置条件；
- 数据对象与领域对象的引用关系。

本阶段只进行静态和受限行为分析，不实现 BPMN 流程执行引擎。

### 4.4 C4 Architecture

建议包含：

**System Context**

- User
- TaskFlow System

**Container**

- Web Application
- Backend API
- Database

**Component**

- Project Management
- Task Management
- Validation Service
- Persistence Adapter

每个架构元素必须有稳定身份和关系定义。

C4 的抽象层级不能直接等同于 UML Component 或 Class。

### 4.5 原生模型与统一投影

每个模型资产必须至少具有：

```text
ModelAsset
 ├── ModelIdentity
 ├── LanguageIdentity
 ├── MetamodelReference
 ├── NativeArtifact
 ├── CanonicalProjection
 ├── AdapterVersion
 ├── Revision
 └── ValidationMetadata
```

Canonical Projection 仅提供跨语言查询和分析所需的语义视图。

不得将投影视为原生模型的完整替代品。

---

## 5. 统一模型内核与存储验证

### 5.1 验证对象

至少实现：

- ModelAsset
- ModelElement
- ModelRelationship
- ModelRevision
- ModelBaseline
- MetamodelReference
- NativeArtifactReference
- ValidationResult

### 5.2 存储策略

建议首期：

- SQLite：模型元数据、元素索引、关系、版本、基线；
- 文件系统：原生模型和大型模型内容；
- SHA-256：内容完整性校验。

SQLite 外键必须显式启用。

### 5.3 必须验证的行为

1. 创建模型资产；
2. 创建不可变修订；
3. 读取历史修订；
4. 创建跨模型关系；
5. 创建多模型 Baseline；
6. 校验内容 Hash；
7. 检测文件对象缺失；
8. 检测孤儿内容对象；
9. 处理跨存储写入失败；
10. 检查并发修订冲突。

### 5.4 Baseline 规则

Baseline 必须固定：

- Requirement Revision；
- UML Revision；
- BPMN Revision；
- C4 Revision；
- Mapping Definition Revision；
- Consistency Rule Revision；
- Formalization Revision；
- 验证工具链版本。

Baseline 创建后不可静默改变。

模型发生变化时，必须创建新 Revision 和新 Baseline。

---

## 6. 跨模型映射实验

### 6.1 映射关系

本 PoC 至少验证以下映射：

| 来源 | 目标 | 映射目标 |
|---|---|---|
| Requirement | UML | 需求到结构和行为模型 |
| Requirement | BPMN | 需求到业务流程 |
| Requirement | C4 | 需求到架构能力 |
| UML Class | BPMN | 领域对象到流程数据 |
| UML State Machine | BPMN | 状态行为与流程活动的关系 |
| UML | C4 | 领域实现与架构组件追踪 |
| BPMN | C4 | 流程活动与架构组件追踪 |

### 6.2 映射类型

- IDENTITY
- TRACEABILITY
- SEMANTIC
- STRUCTURAL
- BEHAVIORAL
- REFINEMENT
- PROJECTION
- TRANSFORMATION

映射定义和映射执行结果必须分离。

### 6.3 映射结果

每次执行至少记录：

- MappingId；
- MappingDefinitionVersion；
- SourceModelId；
- SourceRevisionId；
- TargetModelId；
- TargetRevisionId；
- SourceElementIds；
- TargetElementIds；
- MappingRuleIds；
- Fidelity；
- Conflict；
- ExecutionId；
- EvidenceId。

### 6.4 保真度

| 等级 | 含义 |
|---|---|
| F0 | 未建立映射 |
| F1 | 具有追踪关系 |
| F2 | 结构映射 |
| F3 | 语义映射 |
| F4 | 行为一致性 |
| F5 | 在明确假设与范围内获得形式化验证 |

不得因为映射执行成功就自动赋予 F3、F4 或 F5。

---

## 7. 跨模型一致性验证

### 7.1 验证维度

| 类型 | 检查内容 |
|---|---|
| Identity | 同一业务对象的身份关系 |
| Structural | 模型结构是否符合约束 |
| Type | 元素类型是否兼容 |
| Cardinality | 关系基数是否正确 |
| Semantic | 业务含义是否冲突 |
| Behavioral | 状态与流程行为是否兼容 |
| Traceability | 需求覆盖是否完整 |
| Version | 模型和映射版本是否匹配 |

### 7.2 TaskFlow 验证规则

**CONS-TF-001：需求追踪完整性**

每条已批准的核心业务需求，必须关联至少一个模型元素。

**CONS-TF-002：Task 所属关系**

UML 中 Task 必须关联 Project，且 BPMN 创建流程必须包含 Project 合法性检查。

**CONS-TF-003：状态一致性**

UML State Machine 与 BPMN 相关流程必须在定义的业务状态范围内兼容。

注意：流程活动与状态转换不是天然一一对应，规则必须明确其语义映射。

**CONS-TF-004：架构覆盖**

每个关键业务流程必须关联至少一个 C4 Component 或可识别的架构实现边界。

**CONS-TF-005：实现责任**

同一业务能力不能在模型中被无依据地分配给互相冲突的实现组件。

**CONS-TF-006：版本一致性**

参与联合验证的模型和映射必须属于同一个有效 Baseline。

### 7.3 一致性结果

- CONSISTENT
- INCONSISTENT
- PARTIALLY_CONSISTENT
- UNKNOWN
- BLOCKED
- NOT_APPLICABLE

工具执行失败不能直接判定为 INCONSISTENT。

### 7.4 冲突追踪

每个冲突必须尽可能关联：

- Source Model Element；
- Target Model Element；
- Mapping Rule；
- Consistency Rule；
- Revision；
- Baseline；
- 失败原因；
- 证据。

如果无法定位原始元素，必须明确标记定位缺口。

---

## 8. Lean 4、SMT 与 TLA+ 综合验证

### 8.1 后端选择原则

三个后端并非同一问题的不同实现，也不采用简单多数投票。

| 后端 | 主要验证目标 |
|---|---|
| Lean 4 | 定义、定理、逻辑性质及证明项检查 |
| SMT | 约束可满足性、反例搜索、逻辑约束冲突 |
| TLA+ | 状态转换、并发行为、安全性和活性 |

Formal Validation Planner 根据性质选择后端。

### 8.2 Lean 4 实验

至少形式化：

- Task 的有效状态；
- Task 必须关联有效 Project；
- ARCHIVED Project 不允许创建新 Task；
- 状态转换满足规定的合法性条件。

示意定义：

```lean
inductive TaskStatus
  | created
  | inProgress
  | completed
  | cancelled

structure Project where
  id : Nat
  archived : Bool

structure Task where
  id : Nat
  projectId : Nat
  status : TaskStatus

def validTask
  (projects : List Project)
  (task : Task) : Prop :=
  ∃ project ∈ projects,
    project.id = task.projectId
```

示意定理：

```lean
theorem valid_task_has_project
  (projects : List Project)
  (task : Task)
  (h : validTask projects task) :
  ∃ project ∈ projects,
    project.id = task.projectId := by
  exact h
```

该示例只证明形式化定义自身的逻辑性质。

它不代表真实数据库记录、Rust Repository 实现或生产系统已经得到证明。

正式实验必须增加：

1. 从模型提取形式化定义；
2. 明确映射规则；
3. 生成 Lean 定义；
4. 生成证明义务；
5. 使用固定 Lean 工具链编译；
6. 由 Lean 内核检查证明项；
7. 收集可复现证明证据。

### 8.3 SMT 实验

至少验证：

- Task 标题非空；
- Task 状态属于合法集合；
- Task 引用的 Project 存在；
- Project 与 Task 约束组合是否可满足；
- 唯一性约束；
- 业务约束冲突。

输入应采用可版本化的 SMT-LIB 表达。

实验结果区分：

- SAT：存在满足约束的模型；
- UNSAT：当前约束集合不可满足；
- UNKNOWN：求解器无法确定；
- TIMEOUT：达到资源限制；
- ERROR：执行错误。

SAT 不代表所有业务要求都正确。

UNSAT 应结合求解器支持的解释能力、约束分组或最小冲突集分析，定位冲突来源。不能在不具备证明能力时声称获得了完整最小冲突核。

### 8.4 TLA+ 实验

至少建模：

- Task 状态；
- 合法状态转换；
- Project 生命周期；
- 并发更新；
- 乐观锁或 Revision 冲突；
- 状态不变量；
- 必要时的公平性和活性属性。

核心性质：

**Safety**

- 不允许非法状态转换；
- 不允许 Task 引用不存在的 Project；
- 不允许两个并发更新静默丢失已提交修改。

**Liveness**

在明确的公平性和环境假设下，允许的操作最终能够推进。

必须区分：

- 模型检查通过；
- 发现状态空间反例；
- 状态空间不完整；
- 资源耗尽；
- 工具错误。

TLA+ 模型检查结果不能直接证明真实分布式系统的所有运行行为。

### 8.5 后端结果统一

内部统一结果：

| 结果 | 含义 |
|---|---|
| PROVED | 在明确证明语义和可信边界内获得证明 |
| DISPROVED | 获得有效反例或有效否定证明 |
| UNKNOWN | 后端无法确定 |
| INCONCLUSIVE | 实验范围不足以得出结论 |
| TIMEOUT | 超过资源或时间限制 |
| FAILED | 后端执行失败 |
| BLOCKED | 前置条件不满足 |
| NOT_APPLICABLE | 性质不适用于该后端 |

后端原始结果必须保留，统一状态不能覆盖原始语义。

---

## 9. Agent/MCP 端到端工作流

### 9.1 工作流阶段

```text
REQUIREMENT_INTAKE
       |
       v
REQUIREMENT_ANALYSIS
       |
       v
MODELING_PLANNING
       |
       v
MODEL_GENERATION
       |
       v
MODEL_VALIDATION
       |
       v
CROSS_MODEL_MAPPING
       |
       v
CONSISTENCY_VALIDATION
       |
       v
FORMAL_VERIFICATION
       |
       v
BASELINE_CREATION
       |
       v
ENGINEERING_HANDOFF
```

每个阶段必须有持久化状态和执行记录。

### 9.2 MCP 工具范围

| 工具组 | 代表能力 |
|---|---|
| Requirement | requirement.parse、requirement.analyze |
| Model | model.create、model.read、model.validate |
| Language | language.import、language.inspect |
| Mapping | mapping.create、mapping.execute |
| Consistency | consistency.validate、consistency.report |
| Formal | formal.plan、formal.execute、formal.inspect |
| Evidence | evidence.read、evidence.verify |
| Engineering | engineering.handoff |

所有调用必须进入统一 Capability Executor。

### 9.3 Agent 职责边界

Agent 可以：

- 解析需求；
- 提出模型结构；
- 推荐映射；
- 规划验证任务；
- 分析冲突；
- 生成修正候选；
- 解释后端结果。

Agent 不可以：

- 伪造模型身份；
- 直接修改 Repository；
- 自行批准业务假设；
- 伪造 Lean 证明结果；
- 将 UNKNOWN 改为 PROVED；
- 静默覆盖用户模型；
- 绕过权限和风险控制。

### 9.4 权限与审批

必须验证：

1. 未授权调用被拒绝；
2. Agent Delegation 有明确授权范围；
3. 高风险模型修改需要审批；
4. 业务语义变化需要审批；
5. 证明任务不能绕过执行隔离；
6. 执行记录可以审计。

---

## 10. 故障注入与恢复

### 10.1 故障场景

| 编号 | 注入故障 | 预期结果 |
|---|---|---|
| FI-001 | 缺失跨模型映射 | 检测追踪缺口 |
| FI-002 | 错误元素映射 | 报告映射冲突 |
| FI-003 | 非法状态转换 | 检测行为违规 |
| FI-004 | 业务约束冲突 | SMT 返回相应结果 |
| FI-005 | 过期 Revision | 拒绝基于旧版本提交 |
| FI-006 | 无权限调用 | REJECTED |
| FI-007 | Lean 执行超时 | TIMEOUT |
| FI-008 | SMT 执行错误 | FAILED |
| FI-009 | TLA+ 发现反例 | DISPROVED 或对应后端原始反例状态 |
| FI-010 | 工作流中断 | 从持久化状态恢复 |
| FI-011 | 原生模型文件缺失 | 报告存储完整性错误 |
| FI-012 | 证明环境变化 | 复现性校验失败或重新验证 |

### 10.2 恢复原则

- 失败执行保留记录；
- 不完整证据不得升级为完整证据；
- 已提交的不可变 Revision 不得回滚覆盖；
- 恢复通过新的执行或修订完成；
- 失败原因必须分类；
- Agent 不得在恢复时隐式改变用户批准的业务规则。

---

## 11. 证据体系

### 11.1 证据链

```text
Requirement
    |
    v
Model Element
    |
    v
Mapping
    |
    v
Consistency Rule
    |
    v
Formal Property
    |
    v
Proof Obligation
    |
    v
Backend Execution
    |
    v
Evidence
    |
    v
Baseline
    |
    v
Engineering Handoff
```

### 11.2 证据对象

FormalEvidenceBundle 至少包含：

- EvidenceId；
- ObligationId；
- Backend；
- BackendVersion；
- EnvironmentFingerprint；
- InputHash；
- OutputHash；
- RawResult；
- NormalizedAssessment；
- ExecutionLog；
- CounterexampleReference；
- AssumptionSet；
- ModelBaselineId；
- Timestamp；
- ReproducibilityStatus。

### 11.3 证据可信性

必须区分：

1. Agent 生成的说明；
2. 工具执行日志；
3. 后端原始输出；
4. 后端验证结果；
5. 经核验的证据包；
6. 可独立复现的验证结果。

Agent 说明只能作为解释材料，不得代替后端证据。

### 11.4 证据完整性

建议采用内容 Hash 和不可变引用。

证据应绑定：

- 模型 Revision；
- Mapping Revision；
- Formalization Revision；
- 后端版本；
- 工具链版本；
- 执行配置；
- 假设集合。

缺少关键绑定时，证据必须标记为不完整。

---

## 12. 自动化测试

### 12.1 测试分类

| 测试类型 | 验证目标 |
|---|---|
| Unit | 领域对象、规则、状态机 |
| Adapter | UML/BPMN/C4 解析与保真 |
| Integration | Repository、Mapping、Consistency |
| Formal | Lean、SMT、TLA+ 真实执行 |
| E2E | Agent/MCP 完整工作流 |
| Security | 权限、隔离、输入攻击 |
| Reproducibility | 证据复现 |
| Performance | 规模和执行性能 |

### 12.2 核心测试集

至少覆盖：

- 三种语言有效样例导入；
- 未知元素保留；
- 元素身份稳定；
- 原生模型重新导出；
- 映射规则执行；
- 跨模型冲突检测；
- Lean 定理检查；
- SMT SAT/UNSAT；
- TLA+ 安全属性检查；
- TLA+ 反例定位；
- Agent 未授权调用；
- 工作流中断恢复；
- Baseline 版本固定；
- 证据包独立复现。

### 12.3 性能实验

建议模型规模：

| 规模 | 模型元素总数 |
|---|---:|
| Small | 100 |
| Medium | 1,000 |
| Large | 10,000 |

记录：

- 模型导入耗时；
- 解析耗时；
- 存储耗时；
- 映射耗时；
- 一致性检查耗时；
- 证明后端耗时；
- 内存占用；
- 证据存储增长。

必须记录硬件、操作系统、工具版本、配置和重复次数。

性能结果只对实际测试环境负责，不得预设生产性能结论。

---

## 13. 实施优先级

### P0：综合验证最小闭环

1. Rust Workspace；
2. 统一模型内核；
3. SQLite + 文件系统 Repository；
4. UML、BPMN、C4 最小 Adapter；
5. TaskFlow 原生模型样例；
6. 跨模型映射；
7. 一致性规则引擎；
8. Lean 4 真实证明执行；
9. SMT 真实约束求解；
10. TLA+ 真实模型检查；
11. 统一证据对象；
12. MCP 基础调用；
13. Golden Project 自动化测试。

### P1：可信度与工程能力增强

1. 多版本映射管理；
2. 复杂行为语义映射；
3. 反例自动追踪；
4. 多后端任务调度；
5. 证据独立复现；
6. 工作流中断恢复；
7. 权限审批；
8. 受控模型修正；
9. 性能优化。

### P2：扩展能力

1. SysML Adapter；
2. ArchiMate Adapter；
3. 更丰富的形式化语义映射；
4. 多模型联合证明优化；
5. 分布式执行；
6. 大规模模型性能优化。

---

## 14. 验收标准

### 14.1 功能验收

- 三种语言能够导入和保留原生模型；
- 统一模型内核能够管理模型、修订和基线；
- 跨模型映射具备来源、目标、规则和版本记录；
- 一致性引擎能够发现预设故障；
- Lean 4 能真实检查至少一组有效证明；
- SMT 能真实执行 SAT/UNSAT 实验；
- TLA+ 能真实执行模型检查并发现预设反例；
- Agent 能通过 MCP 完成核心工作流；
- 所有执行具备可追踪记录。

### 14.2 可信性验收

必须证明：

1. 未执行的证明不能标记 PROVED；
2. Lean 编译失败不能被解释为命题为假；
3. SMT UNKNOWN 不能被解释为 UNSAT；
4. TLA+ 状态空间不完整不能宣称完整系统已验证；
5. 映射成功不能自动升级为形式语义等价；
6. Agent 生成的证明候选不能作为可信证据；
7. 模型变化后旧证据能够被识别为过期；
8. 证据能够绑定确切模型和工具链版本。

### 14.3 综合验收门槛

综合 PoC 通过必须同时满足：

- P0 功能完成；
- 自动化测试真实执行；
- 关键故障注入场景得到预期结果；
- Lean、SMT、TLA+ 各自的结果语义正确；
- 证据链完整；
- 至少一个 Golden Project Baseline 可复现；
- 所有阻断问题有明确记录。

任何一项未满足，均不得宣布综合 PoC 全部通过。

---

## 15. ADR 候选

本文件提出以下新增决策候选，正式采纳前应与既有 ADR 注册表核对。

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-069 | 综合 Golden Project | TaskFlow |
| ADR-MODEL-POC-070 | 综合工程组织 | Rust Workspace |
| ADR-MODEL-POC-071 | 多语言样例管理 | 原生资产与投影分离 |
| ADR-MODEL-POC-072 | 综合 Baseline | 多模型版本固定 |
| ADR-MODEL-POC-073 | 联合映射验证 | 映射定义与执行分离 |
| ADR-MODEL-POC-074 | 多后端验证 | Lean、SMT、TLA+ 分工 |
| ADR-MODEL-POC-075 | 证据管理 | 证据包与环境指纹 |
| ADR-MODEL-POC-076 | 故障注入 | 标准化故障场景 |
| ADR-MODEL-POC-077 | 综合验收 | 真实执行与复现证据 |

---

## 16. 交付物与风险

### 16.1 交付物

1. Rust Workspace 源码；
2. UML/BPMN/C4 原生样例；
3. TaskFlow 需求基线；
4. 统一模型内核；
5. 跨模型映射定义；
6. 一致性规则集；
7. Lean 4 工程；
8. SMT 实验文件；
9. TLA+ 模型与配置；
10. MCP 工具及工作流；
11. 自动化测试报告；
12. 故障注入报告；
13. 证据包；
14. Golden Project 综合验收报告；
15. ADR 决策记录。

### 16.2 主要风险

| 风险 | 应对 |
|---|---|
| 不同建模语言语义差异过大 | 保留原生语义，限制映射范围 |
| Canonical Projection 丢失信息 | 原生模型作为权威资产 |
| 形式化映射存在遗漏 | 显式记录映射假设与范围 |
| Lean 证明义务难以自动生成 | 先支持有限、明确的性质 |
| SMT 与 TLA+ 结果被误读 | 保留原始后端结果 |
| Agent 生成错误模型 | 强制验证和审批 |
| 证据不可复现 | 固定工具链和环境指纹 |
| 综合工程范围过大 | 按 P0 闭环逐步实施 |

### 16.3 阶段结论

MLT-MODEL-POC-11 的核心不是简单展示多种建模语言和形式化工具，而是验证它们能否构成一条完整的模型工程可信链：

**需求可追踪、模型可管理、语义可映射、一致性可检查、性质可形式化、证明可复现、执行可审计。**

本方案完成后，设计层面的综合 PoC 规划具备完整结构。实际完成情况仍须由代码、自动化测试、Lean 内核检查、SMT/TLA+ 执行结果和证据包决定。

**文档状态：设计待实施，不代表综合 PoC 已实现或通过验收。**