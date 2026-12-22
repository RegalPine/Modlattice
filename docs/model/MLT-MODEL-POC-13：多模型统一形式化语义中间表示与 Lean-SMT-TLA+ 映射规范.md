# MLT-MODEL-POC-13：多模型统一形式化语义中间表示与 Lean/SMT/TLA+ 映射规范

**文档编号**：MLT-MODEL-POC-13  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：形式化语义与中间表示技术规范  
**版本**：1.0  
**优先级**：P0  
**状态**：设计待实施

---

## 1. 建设目标

### 1.1 背景

Modlattice 需要支持 UML、BPMN、SysML、ArchiMate、C4 等不同建模语言的联合验证。

这些语言在表达对象、关系、行为、约束和系统结构时具有不同的语义基础。

例如：

- UML Class Diagram 主要表达类型、属性、操作和结构关系；
- UML State Machine 表达状态、事件和状态转换；
- BPMN 表达流程、事件、网关、参与者和 Token Flow；
- SysML 表达系统需求、结构、行为、约束及参数关系；
- ArchiMate 表达企业架构元素及其关系；
- C4 表达软件系统的分层架构视图。

如果将这些语言简单转换为统一节点和边结构，将产生语义信息丢失、行为抽象错误和验证结论失真的风险。

因此，需要建立统一形式化语义中间表示，使不同建模语言能够进入共同的形式化验证体系，同时保留原生语义及其适用范围。

### 1.2 建设目标

本规范定义：

1. 形式化语义中间表示的核心本体；
2. 原生模型到形式化语义的转换边界；
3. 静态结构、逻辑约束、状态行为和架构关系的统一表达；
4. Lean 4、SMT、TLA+ 后端映射机制；
5. 形式化映射的保真度和完整性评价；
6. 假设、抽象、语义缺口和不可表达内容的管理；
7. 形式化验证结果与原始模型的双向追踪；
8. 形式化语义变化后的证据失效管理。

### 1.3 核心原则

- Native Semantics First；
- Explicit Formalization；
- No Silent Semantic Loss；
- Semantics Before Proof；
- Backend Capability Awareness；
- Assumption Transparency；
- Traceable Formalization；
- Reproducible Verification。

### 1.4 核心架构原则

统一形式化语义中间表示不是新的建模语言，也不取代 UML、BPMN、SysML、ArchiMate 或 C4。

它是 Modlattice 内部用于组织形式化语义、验证任务和后端映射的中间层。

---

## 2. 形式化语义处理架构

### 2.1 总体架构

```text
Native Modeling Languages
          |
          v
   Native Model Assets
          |
          v
  Language Semantic Adapter
          |
          v
   Semantic Extraction
          |
          v
 Formalization Mapping
          |
          v
+-----------------------------+
| Formal Semantic IR (FSIR)   |
|                             |
| Type Semantics              |
| Structural Semantics        |
| Logical Constraints         |
| State Transition Semantics  |
| Process Semantics           |
| Architecture Semantics      |
| Temporal Properties         |
+-----------------------------+
          |
          v
  Formalization Validation
          |
          v
  Proof Obligation Generator
          |
          v
+-------------+-------------+
|             |             |
v             v             v
Lean 4        SMT          TLA+
Theorem       Constraint   State/Temporal
Proving       Solving      Model Checking
|             |             |
+-------------+-------------+
          |
          v
   Formal Result Assessment
          |
          v
    Evidence Collection
          |
          v
   Native Model Traceability
```

### 2.2 分层职责

| 层次 | 职责 |
|---|---|
| Native Model | 保存原生语言模型 |
| Semantic Extraction | 提取原生语义 |
| Formalization Mapping | 将原生语义映射到形式化概念 |
| FSIR | 统一管理形式化语义 |
| Obligation Generator | 生成验证义务 |
| Backend Adapter | 映射到特定验证后端 |
| Result Assessment | 解释后端结果 |
| Evidence Store | 保存可复现证据 |

### 2.3 关键边界

必须区分以下对象：

- Native Model：原生建模资产；
- Canonical Projection：用于统一查询和跨语言分析的规范化投影；
- Formal Semantic IR：形式化语义表达；
- Backend Representation：特定后端可执行的表示；
- Proof Evidence：实际执行和验证形成的证据。

五者不能混为一体。

---

## 3. Formal Semantic IR 核心本体

### 3.1 核心对象

FSIR 至少包含以下对象：

| 对象 | 说明 |
|---|---|
| FormalSemanticModel | 形式化语义模型 |
| SemanticContext | 语义上下文 |
| SemanticType | 类型定义 |
| SemanticEntity | 语义实体 |
| SemanticRelation | 语义关系 |
| SemanticState | 状态定义 |
| TransitionRelation | 状态转换关系 |
| ProcessSemantics | 流程语义 |
| LogicalConstraint | 逻辑约束 |
| TemporalProperty | 时序性质 |
| Assumption | 形式化假设 |
| Abstraction | 抽象定义 |
| FormalizationMapping | 形式化映射 |
| SemanticCoverage | 语义覆盖情况 |
| ProofObligation | 证明义务 |

### 3.2 FormalSemanticModel

FormalSemanticModel 是一次完整形式化语义资产。

建议属性：

```text
FormalSemanticModel
├── FormalModelId
├── SourceModelReferences
├── SourceBaselineId
├── SemanticContext
├── SemanticDefinitions
├── FormalizationMappings
├── Assumptions
├── Abstractions
├── SemanticCoverage
├── Version
├── ContentHash
└── Status
```

SourceModelReferences 必须包含源模型 ID 和 Revision ID。

FormalSemanticModel 不得只引用可变的模型名称或文件路径。

### 3.3 SemanticContext

SemanticContext 定义形式化语义的适用范围。

至少包含：

- Domain；
- SystemBoundary；
- Environment；
- Scope；
- TimeModel；
- StateModel；
- DataModel；
- ConcurrencyModel；
- RelevantAssumptions。

同一业务对象在不同上下文中可能具有不同的语义解释，因此形式化定义不能脱离上下文独立存在。

### 3.4 SemanticType

SemanticType 描述形式化语义中的类型。

支持：

- Primitive；
- Enumeration；
- Record；
- Sum Type；
- Reference；
- Collection；
- Function；
- State Type；
- Relation Type。

例如 TaskStatus：

```text
TaskStatus =
    CREATED
  | IN_PROGRESS
  | COMPLETED
  | CANCELLED
```

类型定义必须明确其来源及与原生模型类型的映射关系。

### 3.5 SemanticEntity

SemanticEntity 描述形式化语义中的对象。

建议结构：

```text
SemanticEntity
├── EntityId
├── SemanticTypeId
├── Properties
├── IdentityDefinition
├── SourceElementReferences
└── FormalizationMappingId
```

实体身份不能仅依赖名称。

### 3.6 SemanticRelation

SemanticRelation 表达实体之间的关系。

首期支持：

- ASSOCIATION；
- GENERALIZATION；
- DEPENDENCY；
- CONTAINMENT；
- OWNERSHIP；
- REFERENCE；
- TRACEABILITY；
- CAUSAL；
- TEMPORAL；
- TRANSITION。

关系类型只是形式化表达的分类，不意味着所有原生关系都可以直接映射成相同逻辑关系。

---

## 4. 多类语义表达体系

### 4.1 静态结构语义

静态结构语义用于描述：

- 对象存在；
- 类型约束；
- 属性约束；
- 关联关系；
- 基数；
- 继承；
- 组合；
- 唯一性；
- 引用完整性。

适用模型：

- UML Class Diagram；
- SysML Block Definition；
- C4 结构关系；
- ArchiMate 结构关系。

### 4.2 逻辑约束语义

逻辑约束用于描述：

- 前置条件；
- 后置条件；
- 不变量；
- 类型约束；
- 对象约束；
- 业务规则；
- 多对象约束。

建议表达形式：

\[
\forall x \in Task,\quad x.title \neq ""
\]

\[
\forall t \in Task,\quad
\exists p \in Project,\quad
t.projectId = p.id
\]

这些表达必须绑定实际类型、变量域和语义上下文，不能仅保存未经解析的数学字符串。

### 4.3 状态转换语义

状态转换定义：

\[
Transition \subseteq State \times Event \times State
\]

每条转换至少包含：

- SourceState；
- Trigger；
- Guard；
- Action；
- TargetState；
- SourceElementReference。

例如：

\[
CREATED \rightarrow IN\_PROGRESS
\]

\[
IN\_PROGRESS \rightarrow COMPLETED
\]

不允许的转换应明确记录为禁止规则，不能仅因为当前没有定义某条转换就推断它在所有语义解释下均被禁止。

### 4.4 流程语义

流程语义用于表达：

- 活动执行；
- 事件触发；
- 分支选择；
- 并行分支；
- Token 流转；
- 消息交互；
- 子流程；
- 流程终止。

必须保留：

- 控制流语义；
- Token 语义；
- Gateway 类型；
- 参与者语义；
- 消息流语义；
- 数据依赖。

尤其不能将 Parallel Gateway 简单转换为普通顺序关系。

### 4.5 时序语义

TemporalProperty 用于描述随时间演化的性质。

首期建议支持：

- Safety；
- Liveness；
- Reachability；
- Eventuality；
- Mutual Exclusion；
- Deadlock Freedom；
- State Invariant。

时序逻辑表达必须明确采用的逻辑体系和时间语义。

例如，TLA+ 中的状态谓词和时序公式不能直接与普通一阶逻辑公式视为同一种对象。

### 4.6 架构语义

架构语义用于表达：

- 系统边界；
- 架构元素；
- 组件职责；
- 依赖方向；
- 部署关系；
- 接口关系；
- 业务能力到技术组件的分配。

C4 和 ArchiMate 的架构表达不能仅通过节点名称转换成 UML Class。

架构关系的方向、层次、视图和抽象级别必须保留。

---

## 5. 原生模型到 FSIR 的形式化映射

### 5.1 转换过程

```text
Native Model
    |
    v
Native Parser
    |
    v
Native Semantic Representation
    |
    v
Semantic Extraction
    |
    v
Formalization Mapping
    |
    v
FSIR Construction
    |
    v
Semantic Coverage Assessment
    |
    v
Formalization Validation
```

### 5.2 FormalizationMapping

建议对象：

```text
FormalizationMapping
├── MappingId
├── SourceLanguage
├── SourceMetamodelVersion
├── SourceElementTypes
├── TargetSemanticTypes
├── TransformationRules
├── Preconditions
├── Postconditions
├── Assumptions
├── Abstractions
├── CoveragePolicy
├── Fidelity
├── Version
└── Status
```

### 5.3 映射规则

每条映射规则必须明确：

1. 源元素类型；
2. 源元素版本；
3. 目标语义类型；
4. 转换规则；
5. 前置条件；
6. 后置条件；
7. 语义假设；
8. 抽象处理；
9. 未支持的语义；
10. 追踪关系。

### 5.4 映射状态

- PROPOSED；
- VALIDATED；
- ACTIVE；
- PARTIAL；
- NEEDS_REVIEW；
- INVALID；
- STALE；
- REJECTED；
- SUPERSEDED。

Agent 生成的映射默认 PROPOSED。

未经校验和批准，不得直接成为正式形式化映射。

### 5.5 语义覆盖率

SemanticCoverage 至少区分：

- EXACT；
- LOSSLESS；
- PARTIAL；
- ABSTRACTED；
- UNSUPPORTED；
- UNKNOWN。

覆盖率必须按语义类别计算，不能仅以元素数量作为完整性指标。

例如，BPMN 模型的节点全部成功转换，但并行 Token 语义未被表达，仍然属于行为语义覆盖不完整。

### 5.6 形式化保真度

建议采用以下等级：

| 等级 | 含义 |
|---|---|
| F0 | 无形式化映射 |
| F1 | 仅建立来源追踪 |
| F2 | 结构和类型映射 |
| F3 | 逻辑语义映射 |
| F4 | 行为语义映射 |
| F5 | 在明确假设与范围内完成形式化证明 |

F5 不能解释为原生建模语言所有语义均已得到证明。

---

## 6. FSIR 到 Lean 4 的映射

### 6.1 适用范围

Lean 4 首期用于：

- 类型和数据结构定义；
- 不变量；
- 逻辑约束；
- 函数性质；
- 关系性质；
- 定理证明；
- 形式化映射正确性证明。

### 6.2 类型映射

| FSIR | Lean 4 |
|---|---|
| Enumeration | inductive |
| Record | structure |
| Sum Type | inductive |
| Predicate | Prop |
| Function | Function |
| Universal Constraint | ∀ |
| Existential Constraint | ∃ |
| Logical Implication | → |

### 6.3 TaskFlow 示例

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
  title : String

def validTask
  (projects : List Project)
  (task : Task) : Prop :=
  task.title != "" ∧
  ∃ project ∈ projects,
    project.id = task.projectId
```

示例只展示部分业务语义。

正式实现还需要明确：

- ID 唯一性；
- Project 生命周期；
- 字符串空白处理；
- 数据库一致性；
- 并发提交；
- 外部环境假设。

### 6.4 证明义务生成

建议生成：

```text
ProofObligation
├── ObligationId
├── FormalModelId
├── PropertyId
├── LeanDefinitionReferences
├── AssumptionReferences
├── ExpectedTheorem
├── ProofStrategy
├── BackendVersion
└── Status
```

Lean 生成的定义和定理必须关联源模型元素。

### 6.5 可信边界

Agent 可以生成 Lean 代码和证明候选，但不能决定证明是否成立。

只有通过规定 Lean 工具链编译和内核检查的证明项，才能形成相应的证明证据。

必须记录：

- Lean 版本；
- Lake 版本；
- 依赖版本；
- 工程配置；
- 输入 Hash；
- 编译输出；
- 内核检查结果；
- 相关公理和可信扩展。

---

## 7. FSIR 到 SMT 的映射

### 7.1 适用范围

SMT 首期用于：

- 可满足性检查；
- 不变量约束；
- 类型和基数约束；
- 对象引用约束；
- 业务规则组合；
- 冲突检测；
- 反例搜索。

### 7.2 类型映射

| FSIR | SMT-LIB 方向 |
|---|---|
| Boolean | Bool |
| Integer | Int |
| Real | Real |
| Enumeration | Datatype 或受约束编码 |
| Record | Datatype 或字段关系 |
| Finite Set | Set 或有限编码 |
| Predicate | Bool Expression |
| Constraint | Assertion |

具体编码必须考虑目标求解器实际支持的理论。

### 7.3 TaskFlow 约束示例

```lisp
(declare-datatypes ()
  ((TaskStatus
    CREATED
    IN_PROGRESS
    COMPLETED
    CANCELLED)))

(declare-const taskTitle String)

(assert
  (not (= taskTitle "")))

(check-sat)
```

此示例仅验证标题非空约束在当前变量编码下的可满足性。

完整的 Project 引用、唯一性和跨对象关系需要进一步建立对象集合和约束。

### 7.4 反例处理

当求解器返回 SAT 时：

- 保存满足模型；
- 关联原始约束；
- 提取可解释的业务变量；
- 追踪到模型元素。

当返回 UNSAT 时：

- 保留原始约束集合；
- 使用可用的核心提取能力分析冲突；
- 不得无依据地声称找到了唯一最小冲突集。

UNKNOWN 和 TIMEOUT 必须保留为独立结果。

---

## 8. FSIR 到 TLA+ 的映射

### 8.1 适用范围

TLA+ 首期用于：

- 状态转换系统；
- 并发行为；
- 安全性；
- 活性；
- 可达性；
- 死锁；
- 状态不变量；
- 资源和操作顺序约束。

### 8.2 状态模型

FSIR 中的 State Definition、Transition Relation、Action 和 TemporalProperty 需要映射为 TLA+ 的状态变量、初始状态、Next 关系及性质。

### 8.3 TaskFlow 示例

```tla
---------------- MODULE TaskFlow ----------------

EXTENDS Naturals

CONSTANTS CREATED, IN_PROGRESS, COMPLETED, CANCELLED

VARIABLE status

Init ==
  status = CREATED

Next ==
  \/ status = CREATED
     /\ status' = IN_PROGRESS

  \/ status = CREATED
     /\ status' = CANCELLED

  \/ status = IN_PROGRESS
     /\ status' = COMPLETED

  \/ status = IN_PROGRESS
     /\ status' = CANCELLED

TypeOK ==
  status \in {
    CREATED,
    IN_PROGRESS,
    COMPLETED,
    CANCELLED
  }

Spec ==
  Init /\ [][Next]_status

==================================================
```

该示例仅表达单个 Task 的有限状态转换。

完整模型还需要：

- Project 状态；
- 多 Task 集合；
- 并发操作；
- Revision；
- 操作提交；
- 安全性和活性属性；
- 适用的公平性假设。

### 8.4 状态空间约束

TLA+ 模型检查必须明确：

- 常量取值范围；
- 状态变量范围；
- 初始状态；
- Next 关系；
- 不变量；
- 状态空间限制；
- 公平性条件。

有限状态空间检查通过，只能支持所定义模型范围内的结论。

---

## 9. 多后端语义能力矩阵

| 语义类型 | Lean 4 | SMT | TLA+ |
|---|---|---|---|
| 类型定义 | 强 | 支持特定编码 | 有限编码 |
| 静态逻辑约束 | 强 | 强 | 可表达部分状态约束 |
| 对象不变量 | 强 | 强 | 强 |
| 关系约束 | 强 | 强 | 可建模 |
| 状态转换 | 可形式化 | 部分适用 | 强 |
| 并发行为 | 可形式化 | 部分适用 | 强 |
| 时序性质 | 可编码 | 有限适用 | 强 |
| 定理证明 | 强 | 不属于主要用途 | 不属于主要用途 |
| 可满足性 | 可构造证明 | 强 | 通过状态空间分析 |
| 反例轨迹 | 需专门构造 | 视求解能力而定 | 强 |

### 9.1 后端选择规则

Formal Validation Planner 应依据性质类型和后端能力选择执行方式。

不能因为某个后端已经集成，就强制所有性质都进入该后端。

### 9.2 联合验证

允许同一业务规则生成不同验证任务。

例如：

- Lean：证明状态转换函数保持状态合法性；
- SMT：检查约束集合是否存在满足解；
- TLA+：检查并发状态转换是否违反安全性。

这些结果具有互补性，不能简单通过多数票裁决。

---

## 10. 假设与抽象治理

### 10.1 Assumption

每个假设必须记录：

- AssumptionId；
- 内容；
- 来源；
- 提出主体；
- 适用范围；
- 批准状态；
- 版本；
- 失效条件；
- 依赖的验证义务。

假设状态：

- PROPOSED；
- CONFIRMED；
- REJECTED；
- EXPIRED；
- SUPERSEDED。

Agent 提出的假设默认 PROPOSED。

### 10.2 Abstraction

Abstraction 用于记录从原生模型到形式化语义时主动忽略或简化的内容。

例如：

- 忽略 UI 布局；
- 忽略具体部署网络拓扑；
- 将复杂消息机制抽象为原子操作；
- 将无限数据域限制为有限实验集合。

每项抽象必须明确：

1. 被抽象的原始语义；
2. 抽象后的语义；
3. 抽象理由；
4. 适用范围；
5. 可能影响的验证结论。

### 10.3 语义缺口

以下情况必须形成显式缺口：

- 原生语义无法映射；
- 语义定义不完整；
- 假设未经确认；
- 后端不支持所需逻辑；
- 抽象导致关键行为无法验证；
- 转换后无法证明必要的保真性质。

语义缺口不能通过默认值或 Agent 推测自动消除。

---

## 11. 形式化映射正确性

### 11.1 正确性问题

原生模型转换成 FSIR 后，必须回答：

- 转换是否遗漏语义？
- 是否引入额外行为？
- 是否改变原有约束？
- 是否保留状态转换？
- 是否保留关系方向和基数？
- 抽象是否影响待验证性质？

### 11.2 映射正确性分类

| 类型 | 说明 |
|---|---|
| Syntactic Correctness | 形式化表示语法有效 |
| Type Correctness | 类型映射合法 |
| Structural Preservation | 结构关系得到保留 |
| Constraint Preservation | 约束语义得到保留 |
| Behavioral Preservation | 行为关系得到保留 |
| Refinement Correctness | 抽象与细化关系成立 |

### 11.3 证明义务

建议支持：

- TYPE_PRESERVATION；
- STRUCTURE_PRESERVATION；
- CONSTRAINT_PRESERVATION；
- TRANSITION_PRESERVATION；
- TRACE_PRESERVATION；
- REFINEMENT_CORRECTNESS；
- ABSTRACTION_SOUNDNESS。

### 11.4 重要限制

如果源语言没有被完整形式化，不能仅凭目标 FSIR 上的定理证明就声称原生模型已经得到完整证明。

形式化证明的可信度依赖：

1. 源模型语义是否正确；
2. 形式化映射是否正确；
3. 假设是否有效；
4. 抽象是否保持目标性质；
5. 后端是否正确执行。

---

## 12. 变化管理与证据失效

以下变更必须执行影响分析：

- Native Model Revision；
- Metamodel Version；
- Adapter Version；
- Formalization Mapping Version；
- FSIR Definition Version；
- Assumption Version；
- Abstraction Version；
- Backend Version；
- Proof Strategy Version。

证据状态建议：

- VALID；
- STALE；
- INVALIDATED；
- REPRODUCIBILITY_FAILED；
- NEEDS_REVIEW。

证据失效不意味着原有证明历史被删除。

历史证据必须保留，以便审计和比较。

---

## 13. Rust 模块建议

建议新增：

```text
crates/
├── formal-semantic-ir/
├── formal-semantic-core/
├── formalization-mapping/
├── formalization-validator/
├── formalization-coverage/
├── formalization-obligation/
├── formal-backend-lean/
├── formal-backend-smt/
├── formal-backend-tla/
└── formal-evidence/
```

### 13.1 模块职责

| 模块 | 职责 |
|---|---|
| formal-semantic-ir | FSIR 数据类型 |
| formal-semantic-core | 语义上下文和核心规则 |
| formalization-mapping | 原生语义转换 |
| formalization-validator | 映射正确性检查 |
| formalization-coverage | 覆盖率和缺口管理 |
| formalization-obligation | 证明义务生成 |
| formal-backend-lean | Lean 4 代码与执行 |
| formal-backend-smt | SMT-LIB 生成与求解 |
| formal-backend-tla | TLA+ 模型生成与检查 |
| formal-evidence | 证据收集和验证 |

具体 Crate 拆分可以根据 PoC 实际复杂度调整，但不能让后端 Adapter 直接修改 FSIR 权威资产。

---

## 14. TaskFlow 综合实验

### 14.1 输入模型

- Requirement Model；
- UML Class Model；
- UML State Machine；
- BPMN Process；
- C4 Architecture。

### 14.2 FSIR 生成

从输入模型提取：

- Project 和 Task 类型；
- Project 与 Task 关联；
- Task 状态集合；
- 合法状态转换；
- Task 创建流程；
- Project 生命周期；
- Task 创建前置条件；
- C4 架构职责关系。

### 14.3 验证任务

**任务 FSIR-TF-001：Task 引用完整性**

使用 Lean 4 对形式化定义中的引用性质生成证明义务。

**任务 FSIR-TF-002：约束可满足性**

使用 SMT 检查 Task 约束集合是否存在满足解。

**任务 FSIR-TF-003：非法状态转换**

使用 TLA+ 检查状态转换不变量。

**任务 FSIR-TF-004：映射保真**

检查 UML State Machine 到 FSIR 的状态和转换覆盖。

**任务 FSIR-TF-005：流程行为一致性**

检查 BPMN 流程与 Task 创建业务规则之间的约束关系。

**任务 FSIR-TF-006：架构追踪**

检查核心流程活动是否能够关联 C4 架构组件。

### 14.4 故障注入

至少注入：

- 删除 Task 到 Project 的引用约束；
- 增加非法状态转换；
- 删除 BPMN Project 校验活动；
- 删除关键 C4 组件；
- 修改形式化映射规则；
- 更换未经验证的假设；
- 使用过期模型 Revision。

每个故障必须验证：

1. 是否检测到问题；
2. 是否识别问题类型；
3. 是否关联原始模型元素；
4. 是否正确选择后端；
5. 是否保留执行证据；
6. 是否触发相应证据失效。

---

## 15. 测试与验收

### 15.1 单元测试

覆盖：

- FSIR 对象；
- 类型系统；
- 语义关系；
- 假设管理；
- 抽象管理；
- 映射规则；
- 覆盖率计算；
- 证明义务生成。

### 15.2 映射测试

覆盖：

- UML → FSIR；
- BPMN → FSIR；
- C4 → FSIR；
- SysML → FSIR 的扩展接口；
- ArchiMate → FSIR 的扩展接口。

首期必须完成 UML、BPMN、C4 的实际测试。

SysML 和 ArchiMate 仅保留接口与扩展设计，不得将接口存在视为适配器已经实现。

### 15.3 后端测试

Lean：

- 有效证明通过；
- 错误证明候选被拒绝；
- 未知公理和可信扩展被记录；
- 工具链不匹配被识别。

SMT：

- SAT；
- UNSAT；
- UNKNOWN；
- TIMEOUT；
- 反例和约束追踪。

TLA+：

- 正常状态转换；
- 非法转换反例；
- 状态不变量；
- 并发场景；
- 状态空间限制。

### 15.4 综合验收

必须同时满足：

1. FSIR 可独立创建和版本化；
2. 三种语言能够产生正式语义映射；
3. 映射保留源元素追踪；
4. 语义缺口能够显式报告；
5. 假设与抽象能够独立管理；
6. Lean、SMT、TLA+ 能执行各自适用的验证任务；
7. 后端结果语义没有混淆；
8. 形式化映射变化能够触发证据影响分析；
9. Golden Project 能够复现关键验证过程。

---

## 16. P0/P1/P2 优先级

### P0

- FSIR 核心本体；
- SemanticContext；
- SemanticType；
- SemanticEntity；
- SemanticRelation；
- LogicalConstraint；
- State Transition；
- Assumption；
- Abstraction；
- FormalizationMapping；
- UML/BPMN/C4 映射；
- Lean/SMT/TLA+ 后端投影；
- 语义覆盖率；
- 源模型追踪；
- TaskFlow 综合验证。

### P1

- 复杂行为语义；
- 多模型联合语义；
- 映射正确性定理；
- 抽象健全性验证；
- SysML 形式化映射；
- ArchiMate 形式化映射；
- 多后端任务优化。

### P2

- 更丰富的时序逻辑；
- 多种形式化语义体系；
- 高级 refinement；
- 复杂系统组合证明；
- 自动化语义映射优化。

---

## 17. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-085 | FSIR 定位 | 形式化语义中间表示 |
| ADR-MODEL-POC-086 | 原生语义保留 | Native Model 权威 |
| ADR-MODEL-POC-087 | 形式化映射 | 独立版本化管理 |
| ADR-MODEL-POC-088 | 语义覆盖率 | 按语义类别计算 |
| ADR-MODEL-POC-089 | 后端映射 | Lean/SMT/TLA+ 独立投影 |
| ADR-MODEL-POC-090 | 假设治理 | 显式批准与版本化 |
| ADR-MODEL-POC-091 | 抽象治理 | 记录抽象范围和影响 |
| ADR-MODEL-POC-092 | 映射正确性 | 独立证明义务 |
| ADR-MODEL-POC-093 | 证据失效 | 依赖变化触发影响分析 |

正式登记前应核对 ADR 注册表，避免与已有决策重复。

---

## 18. 最终结论

MLT-MODEL-POC-13 定义 Modlattice 多建模语言与形式化验证之间的统一语义桥梁。

核心架构为：

**Native Model → Semantic Extraction → Formalization Mapping → FSIR → Proof Obligation → Backend Representation → Verification → Evidence**

其中最重要的设计边界是：

1. 统一形式化语义不等于统一原生元模型；
2. 形式化映射不等于语义等价；
3. 形式化表示有效不等于映射正确；
4. Lean 证明通过不等于源模型完整正确；
5. SMT 可满足不等于业务需求正确；
6. TLA+ 有限模型检查通过不等于真实系统所有行为均正确；
7. Agent 生成的形式化定义不等于可信验证结果。

本规范为设计方案，必须通过实际代码、后端执行、反例测试和可复现证据完成技术验证。

**文档状态：设计待实施。**