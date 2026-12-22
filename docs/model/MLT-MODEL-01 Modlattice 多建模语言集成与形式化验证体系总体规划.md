

# MLT-MODEL-01 Modlattice 多建模语言集成与形式化验证体系总体规划

- **项目：** Modlattice
- **文档编号：** MLT-MODEL-01
- **版本：** 1.0
- **状态：** 设计基线
- **设计方向：** Multi-Model Integration & Formal Verification
- **关联体系：** MLT-01～MLT-15、MLT-ARCH、MLT-IMPL

---

## 1. 建设目标

### 1.1 建设背景

Modlattice 的核心目标是建立 AI 原生模型驱动软件工程平台。

随着建模范围扩展，单一模型语言无法完整表达软件工程、业务流程、系统架构、企业架构和系统工程中的全部问题。

需要集成以下建模语言及方法：

| 建模体系 | 核心领域 | 主要建模对象 |
|---|---|---|
| UML | 软件建模 | 类、对象、组件、交互、状态、部署 |
| BPMN | 业务流程建模 | 流程、活动、事件、网关、参与者 |
| SysML | 系统工程建模 | 需求、结构、行为、参数、约束 |
| ArchiMate | 企业架构建模 | 业务、应用、技术、战略、实现迁移 |
| C4 | 软件架构可视化 | Context、Container、Component、Code |

同时引入形式化方法，解决模型正确性、约束一致性、行为性质和跨模型映射可信度问题。

### 1.2 总体目标

建立统一的多建模语言工程体系，实现：

1. 多建模语言元模型管理。
2. 多建模语言模型解析与序列化。
3. 统一模型身份和资产管理。
4. 多模型语义关联。
5. 跨建模语言映射和转换。
6. 模型结构及语义一致性检查。
7. 形式化性质定义。
8. 证明义务生成。
9. 形式化证明执行。
10. 证明结果和证据管理。
11. AI Agent 驱动的建模和验证。
12. 模型到软件工程的持续演化。

最终形成：

`Requirement → Multi-Model → Formal Verification → Prototype → Project`

## 2. 核心设计原则

### 2.1 Native Semantics First

每种建模语言必须保留自己的原生语义。

UML 类与 SysML Block 即使具有相似结构，也不能直接认定为同一种对象。

BPMN Activity 与 UML Activity 也不能仅凭名称和图形相似就认定语义完全一致。

### 2.2 Unified Asset Management

所有模型可以使用统一的资产管理基础设施：

- Model Identity。
- Revision。
- Version。
- Baseline。
- Repository。
- Validation。
- Traceability。
- Execution Record。

统一资产管理不意味着统一元模型。

### 2.3 Explicit Semantic Mapping

跨语言映射必须显式声明：

- Source Metamodel。
- Target Metamodel。
- Source Element。
- Target Element。
- Mapping Rule。
- Preconditions。
- Postconditions。
- Information Loss。
- Validation Rule。

禁止使用仅根据名称、标签或图形形状进行的隐式语义转换。

### 2.4 Formal Verification First-Class

形式化验证必须是模型生命周期中的正式能力，而不是附加的测试工具。

模型可以拥有形式化属性、证明义务和证明结果。

但不能把普通结构验证、测试通过和数学证明混为一谈。

### 2.5 Incremental Verification

模型发生变更后，应能够识别受影响的约束、证明义务和证明结果。

没有受到影响的证明可以在前提条件满足时复用；受到影响的证明必须重新检查。

### 2.6 Agent-Assisted, Evidence-Governed

AI Agent 可以提出模型、映射和证明方案，但不能自行宣布证明成立。

证明结果必须来自受信任的验证后端，并具有可复核证据。

---

## 3. 总体架构

建议建立六层架构。

```text
┌───────────────────────────────────────────┐
│             Agent Interaction             │
│ Requirement Understanding / Modeling Agent│
├───────────────────────────────────────────┤
│          Modeling Language Layer           │
│ UML / BPMN / SysML / ArchiMate / C4        │
├───────────────────────────────────────────┤
│          Model Integration Layer           │
│ Mapping / Relationship / Transformation    │
├───────────────────────────────────────────┤
│           Semantic Model Kernel             │
│ Identity / Type / Constraint / Traceability │
├───────────────────────────────────────────┤
│        Formal Verification Framework        │
│ Proof Obligation / Solver / Proof Backend   │
├───────────────────────────────────────────┤
│         Repository & Evidence Layer         │
│ Model / Revision / Proof / Evidence         │
└───────────────────────────────────────────┘
```

### 3.1 Modeling Language Layer

负责各建模语言的原生表达和语义管理。

每种语言采用独立适配器，不允许将语言专有语义直接塞入统一内核。

### 3.2 Model Integration Layer

负责不同语言之间的关联、映射和转换。

重点不是把所有模型转换成一种语言，而是建立有明确语义边界的关联网络。

### 3.3 Semantic Model Kernel

负责跨语言共享的基础能力：

- 统一身份。
- 元模型引用。
- 模型元素引用。
- 关系索引。
- 约束管理。
- 版本与修订。
- 来源和追踪。
- 变更影响分析。

### 3.4 Formal Verification Framework

负责：

- Formal Property。
- Assumption。
- Invariant。
- Proof Obligation。
- Proof Strategy。
- Proof Backend。
- Proof Result。
- Proof Evidence。

### 3.5 Repository & Evidence Layer

统一保存模型资产、映射关系、验证结果、证明证据和执行记录。

---

## 4. 五大建模体系集成规划

### 4.1 UML 集成

<text>定位：软件系统结构与行为建模基础。</text>

重点支持：

| 模型类型 | 主要用途 |
|---|---|
| Class Diagram | 静态结构和领域类型 |
| Object Diagram | 对象实例关系 |
| Component Diagram | 软件组件结构 |
| Sequence Diagram | 交互行为 |
| Activity Diagram | 活动和控制流 |
| State Machine Diagram | 状态转换 |
| Use Case Diagram | 用户目标和系统功能 |
| Deployment Diagram | 运行部署结构 |

重点研究：

- UML 元模型。
- 类型和关系约束。
- 行为模型。
- OCL 约束。
- UML 与 Domain Model 的映射。
- UML 与代码结构的追踪。

### 4.2 BPMN 集成

<text>定位：业务流程和可执行工作流建模。</text>

重点支持：

- Process。
- Task。
- Event。
- Gateway。
- Sequence Flow。
- Message Flow。
- Participant。
- Lane。
- Data Object。
- Sub Process。

重点研究：

- BPMN 结构语义。
- Token Flow。
- 网关行为。
- 事件与异常路径。
- 流程死锁和不可达性。
- 流程正确性。
- BPMN 与 UML Activity 的映射。
- BPMN 与 Agent Workflow 的映射。

必须区分 BPMN 图形结构和 BPMN 执行语义。

### 4.3 SysML 集成

<text>定位：复杂系统工程与需求驱动建模。</text>

重点支持：

- Requirements。
- Structure。
- Behavior。
- Interfaces。
- Constraints。
- Parametrics。
- Verification Cases。

需要独立处理 SysML 不同版本的元模型差异，尤其应评估 SysML v1 与 SysML v2 的架构和语义区别。

重点研究：

- 需求追踪。
- 系统结构与行为关联。
- 参数约束。
- 系统属性。
- 需求验证。
- 形式化约束表达。

### 4.4 ArchiMate 集成

<text>定位：企业架构及业务、应用、技术之间的关联建模。</text>

重点支持：

- Strategy。
- Motivation。
- Business。
- Application。
- Technology。
- Physical。
- Implementation & Migration。

重点研究：

- Layer 与 Aspect。
- Element 类型体系。
- Relationship 类型体系。
- 视点与视图。
- 企业架构一致性。
- 业务能力到应用组件的映射。
- 架构迁移和实施规划。

ArchiMate 的架构关系语义不能简化为普通图数据库边关系。

### 4.5 C4 集成

<text>定位：软件架构多层级表达和沟通。</text>

重点支持：

- System Context。
- Container。
- Component。
- Code。

同时考虑 Deployment Diagram 及动态关系等扩展表达。

重点研究：

- C4 元素和关系。
- 不同抽象层级之间的包含与关联。
- 系统边界。
- 外部依赖。
- 架构视图生成。
- C4 与 UML Component、Deployment 的映射。

C4 应采用轻量级语义模型，不应为了统一而强制引入完整 UML 元模型。

---

## 5. 统一模型内核设计

建议采用：

**Unified Model Asset Kernel + Native Metamodel Registry**

### 5.1 统一模型资产

统一资产对象负责管理身份、生命周期和版本：

```text
ModelAsset
├── ModelIdentity
├── LanguageIdentity
├── MetamodelReference
├── Metadata
├── Revision
├── Version
├── Baseline
├── SourceReference
└── Traceability
```

### 5.2 原生模型内容

原生模型由对应语言的适配器负责解析。

例如：

```text
UML Model
├── Native Elements
├── Native Relationships
└── Native Constraints

BPMN Model
├── Process Elements
├── Flow Relationships
└── Execution Semantics

SysML Model
├── Requirements
├── Structural Elements
├── Behavioral Elements
└── Parametric Constraints
```

以上对象不能被一个通用 JSON Object 替代其语义定义。

### 5.3 统一元素身份

每个模型元素需要稳定身份：

- Element ID。
- Parent Model ID。
- Metamodel Element Type。
- Source Location。
- Revision Reference。

模型元素名称可以改变，但身份不应因重命名而改变。

### 5.4 统一关系

建议将跨模型关联作为独立对象：

`ModelRelationship`

至少包含：

- relationship_id。
- source_element_id。
- target_element_id。
- relationship_type。
- mapping_definition_id。
- confidence。
- validation_status。
- provenance。

confidence 只能表达推断置信程度，不能替代语义正确性证明。

---

## 6. 跨模型集成体系

### 6.1 集成关系分类

| 集成类型 | 定义 | 示例 |
|---|---|---|
| Identity Link | 身份关联 | 需求与模型元素关联 |
| Traceability Link | 追踪关系 | 需求到测试用例 |
| Semantic Mapping | 语义映射 | UML Class 到 Domain Entity |
| Structural Mapping | 结构映射 | C4 Component 到 UML Component |
| Behavioral Mapping | 行为映射 | BPMN Process 到 Workflow |
| Refinement | 精化关系 | 高层架构到详细设计 |
| Projection | 视图投影 | 统一模型生成 C4 视图 |

### 6.2 首批重点映射

建议优先研究：

| Source | Target | 映射目的 |
|---|---|---|
| Requirement Model | SysML Requirement | 需求工程 |
| Requirement Model | UML Use Case | 软件功能建模 |
| Requirement Model | ArchiMate Motivation | 企业目标关联 |
| Domain Model | UML Class | 软件领域建模 |
| BPMN | UML Activity | 流程与活动语义关联 |
| BPMN | Agent Workflow | 流程自动化 |
| UML Component | C4 Component | 软件架构表达 |
| ArchiMate Application | C4 Container | 企业应用到软件容器 |
| SysML Structure | UML Component | 系统与软件结构关联 |

每项映射都必须定义适用条件和信息损失。

### 6.3 映射规则

Mapping Definition 至少包括：

- mapping_id。
- source_metamodel。
- target_metamodel。
- source_version_range。
- target_version_range。
- source_constraints。
- transformation_rules。
- target_constraints。
- semantic_preservation_claim。
- information_loss_policy。
- verification_policy。

不得将映射成功等同于语义等价。

---

## 7. 形式化验证体系

形式化验证是本设计方向的重要组成部分。

### 7.1 验证层次

建立五级验证体系：

| 等级 | 名称 | 验证内容 |
|---|---|---|
| V0 | Syntax Validation | 语法和格式 |
| V1 | Structural Validation | 元模型和结构约束 |
| V2 | Semantic Validation | 领域语义约束 |
| V3 | Behavioral Verification | 行为性质与状态空间 |
| V4 | Formal Proof | 数学命题和机器检查证明 |

各级验证不能互相替代。

例如：

- UML 文件能够解析，不代表 UML 模型语义正确。
- BPMN 流程没有结构错误，不代表流程不存在死锁。
- SysML 参数约束求解成功，不代表所有系统需求都已经满足。
- 单元测试通过，不代表系统具有形式化证明。

### 7.2 形式化对象

建议建立以下核心对象：

| 对象 | 职责 |
|---|---|
| Formal Property | 待证明性质 |
| Assumption | 证明前提 |
| Invariant | 不变量 |
| Definition | 形式化定义 |
| Proof Obligation | 证明义务 |
| Proof Strategy | 证明策略 |
| Proof Backend | 证明后端 |
| Proof Result | 证明结果 |
| Proof Evidence | 证明证据 |

### 7.3 证明义务

形式化证明不能只接收一句自然语言要求。

必须转换为明确命题。

例如，针对 TaskFlow：

前提：

- Project 状态为 ACTIVE。
- Task 创建操作通过授权。
- Task 输入满足基础结构约束。

性质：

> 每一个成功创建的 Task 都必须引用一个存在且处于 ACTIVE 状态的 Project。

可以表达为：

\[
\forall t,\quad
Created(t)\Rightarrow
\exists p,\ 
ProjectOf(t,p)\land Active(p)
\]

这是待形式化的性质示例，不能仅凭该公式宣称已经完成证明。

### 7.4 证明后端

建议建立统一 Proof Backend 接口。

首期评估：

| 工具 | 主要方向 |
|---|---|
| Lean 4 | 定理证明、类型化数学证明 |
| SMT Solver | 逻辑约束与可满足性 |
| TLA+ 工具链 | 状态转换、并发与系统行为 |
| Model Checker | 状态空间性质验证 |

其中 Lean 4 应作为首期重点 PoC，评估其在模型语义定义、映射性质和核心不变量证明方面的适用性。

不应强迫所有验证任务都使用 Lean。

### 7.5 证明结果状态

建议定义：

- NOT_STARTED
- OBLIGATION_GENERATED
- PROVING
- PROVED
- DISPROVED
- UNKNOWN
- TIMEOUT
- FAILED
- BLOCKED

必须区分：

- PROVED：证明后端成功检查证明。
- DISPROVED：已得到反例或反证。
- UNKNOWN：后端无法判定。
- TIMEOUT：超过资源或时间限制。
- FAILED：证明执行或证明检查发生错误。
- BLOCKED：缺少必要定义、假设或依赖。

UNKNOWN 绝不能解释为 PROVED。

### 7.6 证明可信度

证明结果必须记录：

- Proof ID。
- Property ID。
- Assumptions。
- Proof Obligation。
- Backend。
- Backend Version。
- Proof Artifact。
- Checker Result。
- Execution Environment。
- Resource Limits。
- Model Revision。
- Proof Timestamp。

只有可复核的证明产物经过可信检查，才能认定形式化证明成立。

AI Agent 生成的证明草稿不能作为证明成立的证据。

---

## 8. 跨模型形式化验证

这是 Modlattice 与普通多建模工具的重要区别。

### 8.1 结构一致性

例如：

C4 Component 与 UML Component 之间建立映射后，检查：

- 映射对象是否存在。
- 类型是否符合映射规则。
- 所属容器关系是否一致。
- 依赖关系是否遗漏。

### 8.2 需求追踪完整性

例如：

```text
Requirement
    |
    v
SysML Requirement
    |
    v
UML Class / Component
    |
    v
BPMN Process
    |
    v
Test Case
```

可以定义覆盖率和完整性约束。

但追踪链存在，不代表需求已经被正确实现。

### 8.3 行为一致性

例如：

BPMN Process 中的流程状态变化，需要与 UML State Machine 的状态变化保持指定关系。

应明确：

- 状态对应关系。
- 事件对应关系。
- 转换条件。
- 不可达状态。
- 死锁条件。
- 行为精化关系。

### 8.4 语义保持

跨模型转换若声称保持语义，必须提供明确的语义定义及保持条件。

建议使用：

\[
Semantics(M_s)\models P
\]

和

\[
Semantics(T(M_s))\models P'
\]

来表达源模型与目标模型之间的性质关系。

具体证明是否成立，取决于映射定义和证明义务，不能仅凭转换程序运行成功得出结论。

---

## 9. Agent 与 MCP 集成

Agent 在多建模体系中的职责：

1. 识别需求所属建模领域。
2. 推荐适当建模语言。
3. 创建和修改模型。
4. 识别跨模型关联。
5. 生成映射候选。
6. 创建验证任务。
7. 生成形式化性质候选。
8. 调用证明后端。
9. 分析反例和证明失败。
10. 根据证据提出模型修订建议。

建议能力分组：

```text
modeling.language.discover
modeling.metamodel.inspect
modeling.model.parse
modeling.model.create
modeling.model.validate

modeling.mapping.discover
modeling.mapping.create
modeling.mapping.validate
modeling.mapping.transform

formal.property.define
formal.obligation.generate
formal.proof.execute
formal.proof.inspect
formal.proof.verify

modeling.traceability.analyze
modeling.consistency.check
```

MCP 仅作为 Agent 访问上述能力的接口。

不能让 Agent 直接绕过 Modlattice 的模型仓库和证明证据管理机制。

---

## 10. Rust 工程模块规划

建议在现有 Workspace 基础上逐步增加：

```text
crates/
├── modlattice-model-kernel/
├── modlattice-metamodel/
├── modlattice-language/
├── modlattice-language-uml/
├── modlattice-language-bpmn/
├── modlattice-language-sysml/
├── modlattice-language-archimate/
├── modlattice-language-c4/
├── modlattice-model-integration/
├── modlattice-model-mapping/
├── modlattice-model-consistency/
├── modlattice-formal/
├── modlattice-proof-obligation/
├── modlattice-proof-backend/
├── modlattice-proof-lean/
├── modlattice-proof-evidence/
└── modlattice-traceability/
```

这是一份逻辑模块规划，不代表每个模块都必须立即拆成独立 Crate。

拆分应以稳定的依赖边界、独立测试需求和实际代码规模为依据。

### 10.1 依赖约束

- Language Adapter 可以依赖统一模型内核。
- Model Kernel 不得依赖任何特定建模语言。
- Mapping 不得直接修改源模型资产。
- Formal Core 不得依赖特定证明器 SDK。
- Lean Adapter 不得成为所有模型运行时的强制依赖。
- Proof Evidence 必须能够关联 Model Revision。
- UI、MCP 和 CLI 不得直接调用证明器内部接口。

---

## 11. 实施阶段规划

建议分为八个系列。

| 系列 | 名称 | 主要成果 |
|---|---|---|
| MLT-MODEL-01 | 总体规划 | 多模型集成总体基线 |
| MLT-MODEL-02 | 统一模型内核 | 统一身份、元模型和元素体系 |
| MLT-MODEL-03 | 建模语言适配架构 | UML/BPMN/SysML/ArchiMate/C4 |
| MLT-MODEL-04 | 跨模型映射体系 | Mapping、Transformation、Refinement |
| MLT-MODEL-05 | 形式化验证内核 | Property、Invariant、Proof Obligation |
| MLT-MODEL-06 | Lean 与证明后端 | Lean PoC、证明执行和证据 |
| MLT-MODEL-07 | 跨模型一致性验证 | 结构、语义、行为和追踪 |
| MLT-MODEL-08 | Agent 与工程集成 | MCP、Agent、端到端案例 |

每个系列再定义具体实施规范，避免在总体规划阶段过度冻结技术细节。

---

## 12. PoC 验证计划

建议首先开展六项 PoC。

| PoC | 目标 | 核心问题 |
|---|---|---|
| POC-01 | UML 解析 | 原生模型解析与语义保留 |
| POC-02 | BPMN 验证 | 流程语义与行为检查 |
| POC-03 | 多模型映射 | UML、BPMN、C4 关联 |
| POC-04 | Lean 证明 | 模型性质到形式化命题 |
| POC-05 | 跨模型证明 | 映射正确性和语义保持 |
| POC-06 | 增量证明 | 模型变更后的证明影响分析 |

### 12.1 首个综合验证案例

建议建立：

**TaskFlow Model Integration & Verification Case**

模型组成：

- Requirement Model：任务创建和管理需求。
- SysML Requirement：系统需求及验证关系。
- BPMN：任务创建业务流程。
- UML Class：Project、Task 领域结构。
- UML State Machine：Task 状态生命周期。
- C4：TaskFlow 软件架构。
- ArchiMate：业务能力与应用架构关联。

形式化性质：

1. 每个 Task 必须引用存在的 Project。
2. 已归档 Project 不允许创建新 Task。
3. Task 状态转换必须满足规定的状态机规则。
4. 成功执行的创建操作必须满足领域不变量。
5. 指定跨模型映射必须满足其结构和语义约束。

该案例既用于验证多建模集成，也用于验证 Lean 等证明后端的实际价值。

---

## 13. 风险与边界

| 风险 | 应对措施 |
|---|---|
| 统一模型导致语义丢失 | 保留原生元模型 |
| 多语言版本不兼容 | 建立版本化 Metamodel Registry |
| 自动映射产生错误 | 显式映射规则和验证 |
| AI 生成错误模型 | 结构、语义和形式化分级验证 |
| 证明成本过高 | 按性质重要性选择证明等级 |
| 证明结果无法复核 | 保存证明产物及检查环境 |
| 增量验证结果过期 | 绑定 Revision 和依赖指纹 |
| 语言范围无限扩张 | 以 Golden Case 和工程价值控制范围 |

特别注意：

**不能把形式化证明能力变成所有模型的强制准入条件。**

不同模型有不同的语义成熟度和可形式化程度。Modlattice 必须允许模型处于“结构验证通过，但形式化证明尚未建立”的状态。

---

## 14. 阶段验收目标

本方向完成基础阶段时，应当具备：

1. 统一模型资产管理。
2. 原生元模型注册能力。
3. 至少两种建模语言的真实解析与验证。
4. 跨语言模型关联能力。
5. 版本化 Mapping Definition。
6. 形式化性质和证明义务管理。
7. 至少一个可运行的证明后端。
8. 可复核的 Proof Evidence。
9. 模型变更与证明结果关联。
10. TaskFlow 综合案例的实际验证报告。

不得以接口定义完成代替真实实现，也不得以证明任务成功启动代替证明通过。

---

## 15. 设计基线结论

Modlattice 的多建模语言集成体系采用：

**Unified Model Asset Kernel + Native Metamodels + Explicit Semantic Mapping + Formal Verification Framework**

其核心边界为：

- 统一管理模型资产。
- 独立保留各语言语义。
- 显式定义跨语言映射。
- 分级执行模型验证。
- 使用证明后端验证形式化性质。
- 将模型、映射、证明和证据纳入统一生命周期。

最终形成面向 AI Agent 的多建模语言工程平台，使 UML、BPMN、SysML、ArchiMate 和 C4 不再是彼此孤立的建模工具，而是能够通过统一模型资产和语义关联体系协同工作的建模能力。

**核心目标：让模型不仅能够被创建、转换和展示，而且能够被验证、推理、证明和追踪。**

