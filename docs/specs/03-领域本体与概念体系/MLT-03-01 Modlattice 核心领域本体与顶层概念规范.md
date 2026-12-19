# MLT-03-01 Modlattice 核心领域本体与顶层概念规范

- **规范编号**：MLT-03-01
- **规范名称**：Modlattice 核心领域本体与顶层概念规范
- **所属系列**：MLT-03 领域本体与概念体系规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 的核心领域本体（Domain Ontology）和顶层概念体系。

本规范解决以下问题：

1. Modlattice 管理哪些核心领域对象？
2. 这些对象分别代表什么？
3. 对象之间存在什么语义关系？
4. 哪些对象属于正式领域资产？
5. 哪些对象属于工程执行过程？
6. 如何避免 Requirement、Model、Schema、Prototype 和 Project 等概念混淆？

本规范是后续统一模型体系、领域服务、持久化设计、MCP Tool 和工程生成机制的语义基础。

## 2. 本体设计原则

### 2.1 领域语义优先

首先定义领域概念，再确定其技术表达。

不得直接将数据库表、Java 类、JSON 对象或 MCP Tool 参数视为领域本体。

### 2.2 概念单一性

每个核心概念必须具有明确的定义和职责。

不同概念不得因为实现方便而被随意合并。

### 2.3 关系显式化

领域对象之间的关键关系必须具有明确语义。

不得依赖无法解释的隐式引用表达核心业务关系。

### 2.4 身份与版本分离

领域资产的身份应保持稳定，资产内容的变化通过版本表达。

### 2.5 模型与工程分离

Model 是软件工程的结构化表达。

Project 是根据模型和 Prototype 生成或维护的实际工程实例。

二者不能被视为同一对象。

### 2.6 规范与实例分离

Schema 规定模型的结构与约束。

Model 是符合某一 Schema 的具体模型实例。

Prototype 规定模型如何转化为目标工程。

### 2.7 Agent 与领域资产分离

Agent 是领域资产的使用者和协作参与者，不是 Requirement、Model 或 Project 的所有者替代品。

### 2.8 可追踪性

核心对象应支持来源、版本、关系、验证和历史记录追踪。

## 3. 顶层领域划分

Modlattice 的领域本体划分为八个核心领域。

| 编号 | 领域 | 核心职责 |
|---|---|---|
| DOMAIN-01 | Requirement Domain | 需求理解与管理 |
| DOMAIN-02 | Model Domain | 模型创建与管理 |
| DOMAIN-03 | Schema Domain | 模型结构和语义约束 |
| DOMAIN-04 | Mapping Domain | 模型与工程之间的映射 |
| DOMAIN-05 | Prototype Domain | 软件工程原型管理 |
| DOMAIN-06 | Generation Domain | 工程生成与转换 |
| DOMAIN-07 | Project Domain | 工程实例管理 |
| DOMAIN-08 | Validation and Verification Domain | 模型验证与工程符合性确认 |

`DOMAIN-` 标识领域分组；`DOM-` 保留给 MLT-BASE-02 中的领域对象。两类编号分别解析。

Agent、MCP、工作流、权限和审计属于平台能力及治理支撑领域，后续规范分别定义，不将其混入上述核心工程领域资产。

## 4. 核心领域概念

### 4.1 Requirement

**定义：** Requirement 是对目标软件系统必须满足的能力、行为、约束或质量属性的正式结构化表达。

核心职责：

- 描述预期软件能力。
- 表达业务规则和技术约束。
- 保存需求来源。
- 关联验收标准。
- 支持版本和状态管理。
- 与模型元素建立追踪关系。

Requirement 不是原始需求文档，也不是 Agent 的临时分析结果。

### 4.2 Requirement Source

**定义：** Requirement Source 是需求内容的原始来源或证据载体。

来源可以包括：

- 用户提供的需求文档。
- 用户输入。
- 会议记录。
- 外部系统资料。
- 已确认的需求变更。

Requirement Source 提供来源证据，Requirement 表达经过结构化处理的正式需求。

### 4.3 Acceptance Criterion

**定义：** Acceptance Criterion 是判断某项需求是否得到满足的可验证条件。

它可以通过：

- 自动化测试。
- 模型验证。
- 工程检查。
- 人工审查。
- 运行行为验证。

Acceptance Criterion 不等同于 Test Case。前者定义验收条件，后者定义具体测试执行方式。

### 4.4 Model

**定义：** Model 是对目标软件系统某一方面进行结构化、可验证表达的正式领域资产。

Model 具有：

- 稳定身份。
- 模型类型。
- Schema 关联。
- 模型元素集合。
- 元素关系。
- 版本信息。
- 来源追踪。
- 验证状态。

Model 是需求与工程实现之间的核心中间资产。

### 4.5 Model Element

**定义：** Model Element 是 Model 内部具有明确语义和身份的基本建模单元。

例如：

- Entity。
- Attribute。
- Operation。
- Service。
- Component。
- Interface。
- Relationship。
- Constraint。

具体元素类型由模型 Schema 定义。

Model Element 不应仅被视为任意 JSON 字段或代码片段。

### 4.6 Model Relationship

**定义：** Model Relationship 表达两个或多个模型元素之间具有明确语义的关系。

例如：

- Association。
- Dependency。
- Generalization。
- Composition。
- Realization。
- Reference。

关系必须明确其参与元素、关系类型和适用约束。

### 4.7 Model Schema

**定义：** Model Schema 是规定某类 Model 可以包含哪些元素、关系、属性和约束的正式结构规范。

Schema 负责定义：

- 元素类型。
- 属性类型。
- 关系类型。
- 基数约束。
- 必填规则。
- 语义约束。
- 扩展机制。
- 兼容性规则。

Schema 不保存具体项目的业务模型实例。

### 4.8 Model Constraint

**定义：** Model Constraint 是用于限制模型结构、关系或语义行为的正式约束。

约束可以包括：

- 结构约束。
- 类型约束。
- 基数约束。
- 引用约束。
- 语义约束。
- 跨元素约束。

### 4.9 Model Mapping

**定义：** Model Mapping 是将源模型概念、元素或关系映射到目标模型或工程表达的规则。

Mapping 必须明确：

- 源对象。
- 目标对象。
- 映射规则。
- 转换条件。
- 参数和配置。
- 适用版本。
- 验证要求。

Model Mapping 不等同于 Prototype。Mapping 是转换规则，Prototype 是承载工程生成能力的原型资产。

### 4.10 Prototype

**定义：** Prototype 是可版本化、可验证、可复用的软件工程原型，用于将经过验证的模型及配置实例化为目标工程。

Prototype 负责定义：

- 目标技术栈。
- 工程结构。
- 模型映射。
- 文件模板。
- 依赖定义。
- 配置模板。
- 生成规则。
- 扩展点。
- 验证规则。
- 构建与测试配置。

Prototype 不是普通代码模板集合，也不是已经生成的 Project。

### 4.11 Generation Plan

**定义：** Generation Plan 是针对特定模型版本和 Prototype 版本形成的工程生成计划。

它应明确：

- 输入模型。
- 输入版本。
- Prototype 及版本。
- 生成范围。
- 映射规则。
- 目标目录。
- 冲突策略。
- 预期工程资产。
- 执行约束。

Generation Plan 是生成执行的依据，不等同于实际生成结果。

### 4.12 Generation

**定义：** Generation 是根据 Generation Plan 执行模型转换和工程资产创建或更新的过程。

Generation 应保存：

- 执行身份。
- 输入资产版本。
- 生成配置。
- 执行状态。
- 输出清单。
- 执行日志。
- 错误和警告。

### 4.13 Generated Artifact

**定义：** Generated Artifact 是 Generation 过程产生或更新的工程资产。

包括：

- 源代码文件。
- 配置文件。
- 工程描述文件。
- 测试文件。
- 文档。
- 其他工程资源。

Generated Artifact 必须能够追踪其生成来源。

### 4.14 Project

**定义：** Project 是具有独立身份、目录结构、配置和生命周期的软件工程实例。

Project 可以包含：

- 源代码。
- 工程配置。
- 依赖定义。
- 测试资产。
- 文档。
- 构建产物。
- 人工维护内容。
- 生成内容。

Project 不等于 Generation，也不等于 Prototype。

### 4.15 Verification

**定义：** Verification 是针对模型、Prototype、生成结果或 Project 执行的正式验证活动。

验证对象包括：

- Model。
- Model Schema。
- Model Mapping。
- Prototype。
- Generated Artifact。
- Project。

Verification 应具有规则、输入版本、执行结果和证据。

### 4.16 Verification Result

**定义：** Verification Result 是一次验证活动形成的正式结果。

结果至少区分：

- Passed。
- Failed。
- Warning。
- Skipped。
- Inconclusive。

验证结果必须关联实际验证对象及其版本。

## 5. 核心概念边界

| 概念 A | 概念 B | 核心区别 |
|---|---|---|
| Requirement | Requirement Source | 正式需求与原始证据 |
| Requirement | Acceptance Criterion | 需求内容与验收条件 |
| Model | Model Schema | 模型实例与结构规范 |
| Model | Model Element | 模型整体与模型组成单元 |
| Model Element | Model Relationship | 元素与元素之间的语义关系 |
| Model Schema | Model Constraint | 结构规范与约束定义 |
| Model Mapping | Prototype | 映射规则与工程原型 |
| Prototype | Project | 工程生成依据与工程实例 |
| Generation Plan | Generation | 生成计划与实际执行 |
| Generation | Generated Artifact | 执行过程与执行产物 |
| Verification | Verification Result | 验证活动与验证结果 |
| Project | Generated Artifact | 工程实例与工程内部资产 |

以上边界属于核心语义约束，不得在技术实现中随意合并。

## 6. 核心本体关系

### 6.1 关系定义

| 主体 | 关系 | 客体 |
|---|---|---|
| Requirement | derived-from | Requirement Source |
| Requirement | has-criterion | Acceptance Criterion |
| Model | conforms-to | Model Schema |
| Model | contains | Model Element |
| Model Element | participates-in | Model Relationship |
| Model Element | constrained-by | Model Constraint |
| Model Element | traces-to | Requirement |
| Model Mapping | maps | Model Element |
| Prototype | defines | Model Mapping |
| Generation Plan | references | Model |
| Generation Plan | selects | Prototype |
| Generation | executes | Generation Plan |
| Generation | produces | Generated Artifact |
| Generated Artifact | belongs-to | Project |
| Verification | verifies | Model / Prototype / Project |
| Verification | produces | Verification Result |
| Verification Result | supports | Acceptance Criterion |

### 6.2 顶层关系图

```mermaid
flowchart TD
    RS[Requirement Source] -->|derived-from| R[Requirement]
    R -->|has-criterion| AC[Acceptance Criterion]
    R -->|traces-to| M[Model]
    M -->|conforms-to| S[Model Schema]
    M --> E[Model Element]
    E --> REL[Model Relationship]
    E --> C[Model Constraint]
    E -->|mapped-by| MM[Model Mapping]
    P[Prototype] -->|defines| MM
    GP[Generation Plan] -->|references| M
    GP -->|selects| P
    GP --> G[Generation]
    G --> GA[Generated Artifact]
    GA --> PR[Project]
    V[Verification] -->|verifies| M
    V -->|verifies| P
    V -->|verifies| PR
    V --> VR[Verification Result]
    VR -->|supports| AC
```

### 6.3 关系约束

- Model 必须关联有效 Schema。
- Model Element 必须属于一个明确 Model。
- Model Relationship 必须引用有效参与元素。
- Model Mapping 必须声明有效源和目标。
- Generation Plan 必须引用明确版本的 Model 和 Prototype。
- Generation 必须能够追踪其执行计划。
- Generated Artifact 必须具有明确归属和来源。
- Verification Result 必须关联真实验证活动。

## 7. 领域资产分类

核心领域资产分为四类。

### 7.1 需求资产

- Requirement Source。
- Requirement。
- Acceptance Criterion。

### 7.2 模型资产

- Model。
- Model Element。
- Model Relationship。
- Model Constraint。
- Model Schema。

### 7.3 原型资产

- Prototype。
- Model Mapping。
- Technology Profile。
- File Template。
- Generation Rule。

### 7.4 工程资产

- Generation Plan。
- Generation。
- Generated Artifact。
- Project。
- Verification。
- Verification Result。

上述分类用于明确资产治理边界，不预先规定数据库存储结构。

## 8. 核心概念生命周期

| 概念 | 生命周期 |
|---|---|
| Requirement | Draft → Reviewed → Approved → Baselined → Changed / Retired |
| Model | Draft → Validated → Approved → Baselined → Revised / Retired |
| Model Schema | Draft → Validated → Published → Deprecated → Retired |
| Prototype | Draft → Validated → Published → Deprecated → Retired |
| Generation Plan | Created → Validated → Approved → Executing → Completed / Failed |
| Generation | Created → Running → Completed / Failed / Cancelled |
| Project | Created → Active → Maintained → Archived |
| Verification | Created → Running → Completed |

生命周期状态的具体转换条件由后续专项规范定义。

## 9. 领域本体与平台能力的边界

以下概念不属于核心工程模型资产：

### 9.1 Agent

Agent 是外部或内部智能执行主体，负责理解目标、规划任务和调用工具。

Agent 可以创建、读取和修改领域资产，但不替代领域资产本身。

### 9.2 MCP Tool

MCP Tool 是对 Modlattice 领域能力的标准化访问接口。

Tool 不应成为领域数据的唯一存储主体。

### 9.3 Workflow

Workflow 是组织任务执行步骤、状态和依赖的执行管理对象。

Workflow 可以引用 Requirement、Model、Prototype 和 Project，但不能替代它们。

### 9.4 Approval

Approval 表达对特定操作或资产变更的授权与确认。

Approval 属于治理对象，不属于模型语义本身。

### 9.5 Audit Record

Audit Record 记录主体操作和系统执行事件。

审计记录是治理证据，不应与正式业务资产混为一体。

## 10. 核心本体约束

1. 每种核心领域概念必须有唯一、稳定的语义定义。
2. 正式领域资产必须具有身份标识。
3. 需要版本管理的资产必须区分身份与版本。
4. 核心关系必须具有明确语义。
5. Model 必须能够验证其 Schema 一致性。
6. Prototype 必须能够声明其生成能力和适用范围。
7. Generation 必须保留输入、配置和输出记录。
8. Project 必须能够识别生成内容与人工维护内容。
9. Verification Result 必须具有可追踪证据。
10. Agent、MCP Tool 和 Workflow 不得替代核心领域资产。

## 11. MVP 本体范围

MVP 首先实现以下核心概念：

| 概念 | MVP 要求 |
|---|---|
| Requirement | 必须实现 |
| Requirement Source | 必须实现 |
| Acceptance Criterion | 必须实现 |
| Model | 必须实现 |
| Model Element | 必须实现 |
| Model Relationship | 必须实现 |
| Model Schema | 必须实现 |
| Model Constraint | 必须实现基础约束 |
| Model Mapping | 必须实现 |
| Prototype | 必须实现 |
| Generation Plan | 必须实现 |
| Generation | 必须实现 |
| Generated Artifact | 必须实现 |
| Project | 必须实现 |
| Verification | 必须实现 |
| Verification Result | 必须实现 |

高级模型类型、复杂映射语言和多原型协作能力可以在后续阶段扩展。

## 12. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-03-01-D01 | Modlattice 采用领域本体优先的设计方法。 |
| MLT-03-01-D02 | 建立八个核心工程领域。 |
| MLT-03-01-D03 | Requirement 是需求的正式结构化表达。 |
| MLT-03-01-D04 | Model 是需求与工程实现之间的核心中间资产。 |
| MLT-03-01-D05 | Schema 与 Model 必须严格分离。 |
| MLT-03-01-D06 | Model Mapping 与 Prototype 必须严格分离。 |
| MLT-03-01-D07 | Prototype 是工程原型资产，不是简单代码模板集合。 |
| MLT-03-01-D08 | Generation Plan 与 Generation 必须严格分离。 |
| MLT-03-01-D09 | Project 是独立的软件工程实例。 |
| MLT-03-01-D10 | Verification 与 Verification Result 必须严格分离。 |
| MLT-03-01-D11 | Agent、MCP Tool、Workflow 和 Approval 属于平台协作及治理能力。 |
| MLT-03-01-D12 | MVP 必须实现完整的需求、模型、原型、生成、工程和验证核心资产链路。 |

---

**规范结束**
