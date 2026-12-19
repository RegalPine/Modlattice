# MLT-BASE-02 Modlattice 统一领域术语与对象注册表

- **文档编号**：MLT-BASE-02
- **文档名称**：Modlattice 统一领域术语与对象注册表
- **所属体系**：Modlattice Specification Baseline
- **版本**：1.0.0
- **状态**：基线候选

---

## 1. 文档目的

本注册表是 Modlattice 的统一领域语义参考。

其目的：

1. 统一核心领域对象的正式名称。
2. 固定中英文术语及定义。
3. 明确领域对象的职责边界。
4. 明确对象之间的关系。
5. 统一 API、CLI、MCP、数据库和代码命名依据。
6. 防止不同规范和实现对同一概念产生不同解释。
7. 为后续领域能力映射和工程实现提供语义基础。

本注册表不重新设计领域模型，而是整合已有规范中的正式定义。

## 2. 术语管理原则

### 2.1 Canonical Naming

每个正式领域概念必须有唯一规范名称。

### 2.2 Semantic Consistency

同一个术语在不同系统组件中必须保持相同语义。

### 2.3 Explicit Boundary

相似概念必须通过定义和职责边界区分。

### 2.4 Stable Identity

领域对象必须具有独立身份，不得仅通过名称或路径识别。

### 2.5 Controlled Extension

新增正式领域术语必须经过领域模型评审。

### 2.6 Backward Compatibility

术语调整不得在没有迁移策略的情况下破坏现有资产和接口契约。

---

## 3. 核心领域对象注册表

### 3.1 业务输入与需求领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-001 | Requirement | 需求 | 描述业务目标、问题、能力或约束的正式需求资产 |
| DOM-002 | Requirement Source | 需求来源 | 需求所依据的原始文档、用户输入或外部材料 |
| DOM-003 | Requirement Item | 需求条目 | 从需求来源中识别、原子化和结构化的需求单元 |
| DOM-004 | Acceptance Criterion | 验收标准 | 判断需求或交付结果是否满足预期的可验证条件 |
| DOM-005 | Requirement Baseline | 需求基线 | 在特定范围和版本下正式确认的需求集合 |

### 3.2 模型领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-006 | Model | 模型 | 对领域、软件结构或工程实现进行形式化表达的正式资产 |
| DOM-007 | Model Element | 模型元素 | 构成模型的基本语义单元 |
| DOM-008 | Model Relationship | 模型关系 | 描述模型元素或模型之间语义联系的结构 |
| DOM-009 | Model Module | 模型模块 | 具有明确边界、可独立管理和组合的模型单元 |
| DOM-010 | Model Reference | 模型引用 | 指向其他模型或模型元素的受控引用 |
| DOM-011 | Model Revision | 模型修订 | 对模型内容进行的一次可追踪变更 |
| DOM-012 | Model Version | 模型版本 | 模型在特定演进阶段的正式版本标识 |
| DOM-013 | Model Baseline | 模型基线 | 被正式确认并用于后续活动的稳定模型版本集合 |

### 3.3 Schema 与类型系统

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-014 | Schema | 模型 Schema | 定义模型结构、类型、属性、关系和约束的正式规范 |
| DOM-015 | Schema Definition | Schema 定义 | 某一具体 Schema 的完整定义内容 |
| DOM-016 | Model Type | 模型类型 | 对模型类别及其语义范围的定义 |
| DOM-017 | Element Type | 元素类型 | 对模型元素类型及其允许属性的定义 |
| DOM-018 | Constraint | 约束 | 对结构、属性、关系或语义施加的限制条件 |

### 3.4 映射与转换领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-019 | Mapping | 映射 | 描述不同模型或工程表达之间对应关系的正式规则资产 |
| DOM-020 | Model Mapping | 模型映射 | 定义源模型与目标模型之间的语义对应关系 |
| DOM-021 | Prototype Mapping | 原型映射 | 定义模型语义如何映射为工程结构和实现内容 |
| DOM-022 | Transformation | 转换 | 按照映射规则执行的模型或数据转换过程 |
| DOM-023 | Transformation Result | 转换结果 | 转换过程产生的目标模型或派生内容 |

### 3.5 验证领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-024 | Validation | 验证 | 检查模型、数据或规则是否符合定义的约束 |
| DOM-025 | Validation Rule | 验证规则 | 用于执行模型或数据检查的正式规则 |
| DOM-026 | Validation Result | 验证结果 | 某次 Validation 执行产生的结果 |
| DOM-027 | Validation Issue | 验证问题 | Validation 发现的结构、语义或规则问题 |
| DOM-028 | Verification | 符合性确认 | 判断工程或交付结果是否满足规定要求的过程 |
| DOM-029 | Verification Result | 符合性确认结果 | 某次 Verification 执行产生的证据和结论 |

### 3.6 Prototype 与生成领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-030 | Prototype | 工程原型 | 可版本化、可验证、可复用的软件工程基础资产 |
| DOM-031 | Prototype Manifest | 原型清单 | 描述 Prototype 身份、版本、能力、依赖和配置的正式文件 |
| DOM-032 | Template | 模板 | Prototype 中用于生成文件或工程内容的模板资产 |
| DOM-033 | Generator | 生成器 | 根据模型、Prototype 和映射规则执行工程生成的组件 |
| DOM-034 | Generation | 生成活动 | 一次具有输入、配置、执行状态和结果记录的工程生成过程 |
| DOM-035 | Generation Plan | 生成计划 | 执行 Generation 前确定的输入、步骤、目标和配置 |
| DOM-036 | Generation Result | 生成结果 | 一次 Generation 产生的文件、变更和相关输出 |
| DOM-037 | Generation Record | 生成记录 | 对 Generation 的输入、执行、状态和结果进行追踪的记录 |

### 3.7 Project 工程领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-038 | Project | 工程项目 | 由 Modlattice 管理、持续演进的软件工程资产 |
| DOM-039 | Project Instance | 工程实例 | 基于模型和 Prototype 创建的具体工程项目实例 |
| DOM-040 | Project Baseline | 工程基线 | 特定时点被正式确认的工程状态 |
| DOM-041 | Project Revision | 工程修订 | 工程内容的一次可追踪变更 |
| DOM-042 | Project Artifact | 工程制品 | 工程生成、构建或交付过程中形成的文件和制品 |
| DOM-043 | Engineering Workspace | 工程工作区 | 用于工程生成、修改和验证的受控工作空间 |

### 3.8 Agent 与执行领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-044 | Agent | 智能体 | 执行需求理解、建模、分析和工程协调等任务的智能执行主体 |
| DOM-045 | Agent Definition | Agent 定义 | 描述 Agent 角色、能力、配置和策略的正式定义 |
| DOM-046 | Agent Instance | Agent 实例 | 某个 Agent Definition 在运行时创建的实例 |
| DOM-047 | Agent Runtime | Agent 运行时 | 管理 Agent 实例执行和生命周期的运行环境 |
| DOM-048 | Agent Task | Agent 任务 | 分配给 Agent 执行的明确任务单元 |
| DOM-049 | Agent Context | Agent 上下文 | Agent 当前执行所需的受控信息集合 |
| DOM-050 | Execution | 执行 | 一次具有身份、状态、过程和结果的运行活动 |
| DOM-051 | Execution Checkpoint | 执行检查点 | 用于恢复长时间运行任务的状态记录 |

### 3.9 Workflow 与 MCP 集成领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-052 | Workflow | 工作流 | 对任务阶段、状态转换和执行规则进行定义的正式流程 |
| DOM-053 | Workflow Instance | 工作流实例 | Workflow 的一次实际运行 |
| DOM-054 | MCP Server | MCP 服务端 | 通过 MCP 协议提供工具、资源等能力的服务端 |
| DOM-055 | MCP Tool | MCP 工具 | 通过 MCP 暴露的可调用操作能力 |
| DOM-056 | MCP Resource | MCP 资源 | 通过 MCP 暴露的可读取资源 |
| DOM-057 | MCP Gateway | MCP 网关 | 管理 MCP 能力发现、调用路由和访问治理的统一入口 |
| DOM-058 | Tool Invocation | 工具调用 | 对 MCP Tool 或其他受控工具的一次调用记录 |
| DOM-059 | Integration | 集成 | Modlattice 与外部系统、服务或工具之间的连接能力 |

### 3.10 治理与审计领域

| ID | Canonical Term | 中文名称 | 定义 |
|---|---|---|---|
| DOM-060 | Principal | 安全主体 | 在系统中执行操作或接受授权的身份主体 |
| DOM-061 | Permission | 权限 | 对资源和操作进行授权的规则或许可 |
| DOM-062 | Policy | 策略 | 根据主体、资源、操作和环境决定是否允许执行的规则 |
| DOM-063 | Approval | 审批 | 对指定操作进行人工或受控授权确认的治理活动 |
| DOM-064 | Audit Event | 审计事件 | 对关键操作和安全活动进行记录的正式事件 |
| DOM-065 | Audit Record | 审计记录 | 持久化保存的审计事件及其证据 |
| DOM-066 | Data Classification | 数据分类 | 对数据敏感程度和保护等级进行定义 |
| DOM-067 | Security Incident | 安全事件 | 对系统或数据安全产生实际或潜在影响的事件 |

---

## 4. 五层模型体系注册

Modlattice 的模型体系由五个层次构成。

| 层次 | Canonical Term | 中文名称 | 核心作用 |
|---|---|---|---|
| L1 | Requirement Model | 需求模型 | 结构化表达需求、目标和验收约束 |
| L2 | Domain Model | 领域模型 | 表达业务概念、规则和领域关系 |
| L3 | Software Model | 软件模型 | 表达软件组件、接口、行为和结构 |
| L4 | Implementation Model | 实现模型 | 表达具体技术实现结构和工程映射 |
| L5 | Project Instance | 工程实例 | 承载实际生成和持续演进的工程 |

标准主链：

`Requirement → Requirement Model → Domain Model → Software Model → Implementation Model → Project Instance`

补充说明：

- Requirement 是需求资产，不等于 Requirement Model。
- Prototype 是工程生成依赖的原型资产，不属于五层模型体系。
- Schema 是模型定义和约束机制，不属于模型层次。
- Mapping 是转换规则资产，不属于模型层次。
- Generation 是生成活动，不属于模型层次。

---

## 5. 关键概念边界注册

### 5.1 Requirement 与 Requirement Model

| 维度 | Requirement | Requirement Model |
|---|---|---|
| 性质 | 需求资产 | 结构化模型 |
| 主要内容 | 业务需求和约束 | 需求元素及关系 |
| 主要来源 | 用户和需求文档 | 需求建模过程 |
| 作用 | 描述需要实现什么 | 为后续领域建模提供结构化依据 |

### 5.2 Model 与 Schema

- Model 是具体模型实例。
- Schema 定义模型允许的结构和语义。
- Model 必须符合适用的 Schema。
- Schema 不能代替具体 Model。

### 5.3 Model Mapping 与 Prototype Mapping

- Model Mapping：解决模型之间的语义对应。
- Prototype Mapping：解决模型到工程结构的映射。
- 两者可以共享部分转换基础设施，但必须保持独立的语义和版本管理。

### 5.4 Validation 与 Verification

- Validation：检查模型或数据是否符合定义的结构、规则和语义约束。
- Verification：检查工程或交付结果是否满足规定要求。
- 二者可以共享测试和规则执行基础设施，但不得在领域接口中混用。

### 5.5 Prototype 与 Template

- Prototype 是可复用的软件工程原型资产。
- Template 是 Prototype 内部或其依赖中的模板内容。
- 一个 Prototype 可以包含多个 Template。
- Template 不等于完整 Prototype。

### 5.6 Generation 与 Project

- Generation 是一次生成活动。
- Project 是持续存在的工程资产。
- Generation Result 是一次生成的输出。
- Generation 不等于 Project 的完整生命周期。
- Project 可以经历多次 Generation。

### 5.7 Generation 与 Verification

- Generation 负责产生工程内容。
- Verification 负责验证工程结果。
- Generation 成功不代表 Verification 通过。
- Verification 失败不得被转换为生成成功状态。

### 5.8 Agent 与 MCP

- Agent 是任务执行主体。
- MCP 是能力访问协议。
- MCP Tool 是可调用能力。
- MCP Server 是能力提供方。
- MCP Gateway 是访问治理入口。
- Agent 不等于 MCP Client，MCP Client 只是 Agent Runtime 的一种集成能力。

### 5.9 Workflow 与 Execution

- Workflow 是流程定义。
- Workflow Instance 是流程运行实例。
- Execution 是一次具体执行活动。
- 一个 Workflow Instance 可以包含多个 Execution。

### 5.10 Version、Revision 与 Baseline

- Version：正式版本标识。
- Revision：一次变更记录。
- Baseline：被确认和引用的稳定状态。
- 三者必须保持独立语义。

---

## 6. 核心领域关系注册

| Source | Relationship | Target |
|---|---|---|
| Requirement Source | produces | Requirement |
| Requirement | structured_as | Requirement Model |
| Requirement Model | refined_into | Domain Model |
| Domain Model | transformed_into | Software Model |
| Software Model | refined_into | Implementation Model |
| Model | conforms_to | Schema |
| Model | contains | Model Element |
| Model Element | connected_by | Model Relationship |
| Model | references | Model |
| Model | transformed_by | Mapping |
| Model Mapping | transforms | Model |
| Prototype | defines | Prototype Mapping |
| Prototype | contains | Template |
| Implementation Model | instantiated_by | Prototype |
| Prototype Mapping | maps_to | Project Artifact |
| Generation | consumes | Model Baseline |
| Generation | uses | Prototype Version |
| Generation | produces | Generation Result |
| Generation | associated_with | Project |
| Project | contains | Project Artifact |
| Project | verified_by | Verification |
| Agent Task | executed_by | Agent Instance |
| Agent Instance | runs_in | Agent Runtime |
| Agent Runtime | invokes | MCP Tool |
| MCP Tool | exposed_by | MCP Server |
| MCP Gateway | governs | Tool Invocation |
| Workflow Instance | coordinates | Agent Task |
| Audit Event | records | Execution |
| Approval | authorizes | Operation |

关系表定义核心语义，不意味着所有关系都必须实现为独立数据库实体或单一外键。

---

## 7. 统一状态术语

以下状态术语可以作为跨领域状态设计的基础，但各对象必须根据自身生命周期选择适用状态。

| Canonical State | 中文名称 | 说明 |
|---|---|---|
| Draft | 草稿 | 尚未正式确认 |
| Pending | 待处理 | 等待下一步操作 |
| Validating | 验证中 | 正在执行验证 |
| Validated | 已验证 | 已通过规定验证 |
| Approved | 已批准 | 已获得必要授权 |
| Active | 生效中 | 正常使用 |
| Processing | 处理中 | 正在执行 |
| Completed | 已完成 | 正常完成 |
| Failed | 失败 | 执行未成功 |
| Rejected | 已拒绝 | 未通过审批或规则 |
| Suspended | 已暂停 | 暂时停止 |
| Archived | 已归档 | 已退出日常活动 |
| Deprecated | 已弃用 | 不建议继续使用 |
| Deleted | 已删除 | 已完成逻辑删除 |

不得要求所有领域对象使用同一个完整状态集合。

---

## 8. 统一命名规范

### 8.1 Domain Naming

正式领域对象采用单数 PascalCase：

- Requirement。
- Model。
- Schema。
- Mapping。
- Prototype。
- Generation。
- Project。
- Verification。

### 8.2 API Naming

API 资源采用复数名词或明确资源路径。

示例：

- `/requirements`
- `/models`
- `/schemas`
- `/mappings`
- `/prototypes`
- `/generations`
- `/projects`
- `/verifications`

### 8.3 MCP Tool Naming

MCP Tool 使用动作加对象的语义结构：

- `create_model`
- `validate_model`
- `transform_model`
- `discover_prototypes`
- `generate_project`
- `verify_project`

能力到 MCP Tool 名称的基线映射见 MLT-BASE-03。MLT-14-04 定义契约结构及适配规则，并引用该映射。新增或变更名称须同步评审映射与兼容性。

### 8.4 Database Naming

数据库物理命名采用统一的 snake_case 风格。

示例：

- `requirements`
- `model_versions`
- `prototype_mappings`
- `generation_records`
- `project_artifacts`
- `audit_events`

### 8.5 Code Naming

代码中的领域类型使用正式领域对象名称。

不得因数据库表名、API 路径或前端展示名称不同而产生语义分裂。

---

## 9. 禁止混用术语

| 禁止混用 | 正确区分 |
|---|---|
| Requirement = Requirement Model | 需求资产与需求模型 |
| Model = Schema | 模型实例与模型定义 |
| Mapping = Transformation | 映射规则与转换执行 |
| Model Mapping = Prototype Mapping | 模型语义映射与工程映射 |
| Validation = Verification | 模型验证与工程符合性确认 |
| Prototype = Template | 工程原型与模板 |
| Generation = Project | 生成活动与工程资产 |
| Generation Result = Project | 生成输出与持续工程 |
| Agent = MCP Tool | 执行主体与调用能力 |
| MCP Server = MCP Gateway | 能力提供方与访问治理入口 |
| Workflow = Execution | 流程定义与执行活动 |
| Version = Revision | 版本与变更记录 |
| Version = Baseline | 版本标识与稳定状态 |
| Audit Event = Application Log | 安全审计事件与技术日志 |

---

## 10. 注册表治理

### 10.1 Registration

新增领域术语必须提供：

- Canonical Term。
- 中文名称。
- 定义。
- 领域归属。
- 对象类型。
- 关联对象。
- 使用范围。
- 与现有术语的区别。

### 10.2 Change Control

术语修改必须记录：

- 变更原因。
- 原定义。
- 新定义。
- 影响规范。
- API 影响。
- MCP 影响。
- 数据迁移要求。
- 兼容性策略。

### 10.3 Deprecation

废弃术语必须：

- 标记 Deprecated。
- 提供替代术语。
- 明确迁移期限。
- 保留历史追踪。

### 10.4 Ownership

领域术语由 Modlattice 领域模型治理职责统一维护。

不同子系统可以提出修改建议，但不得私自定义相互冲突的正式术语。

---

## 11. 基线一致性要求

后续规范和实现必须遵守：

1. 同一领域对象只能有一个正式 Canonical Term。
2. API、CLI、MCP 和代码必须映射到注册表中的正式概念。
3. 数据库物理结构不得改变领域对象语义。
4. 领域关系不得只依赖名称约定。
5. 不得将 Prototype 纳入五层模型体系。
6. 不得将 Generation 与 Project 合并。
7. 不得将 Validation 和 Verification 合并。
8. 不得将 MCP 当作 Modlattice 的产品主体。
9. 不得让 Agent 成为正式资产的最终权威管理主体。
10. 新增对象必须经过领域注册评审。

---

## 12. 设计决策

| 编号 | 决策 |
|---|---|
| BASE-02-D01 | 建立统一 Canonical Term 注册机制。 |
| BASE-02-D02 | 核心领域对象采用稳定 DOM 编号。 |
| BASE-02-D03 | 正式对象使用单数 PascalCase。 |
| BASE-02-D04 | 需求资产与需求模型保持独立。 |
| BASE-02-D05 | Model 与 Schema 保持独立。 |
| BASE-02-D06 | Model Mapping 与 Prototype Mapping 保持独立。 |
| BASE-02-D07 | Validation 与 Verification 保持独立。 |
| BASE-02-D08 | Prototype 与 Template 保持独立。 |
| BASE-02-D09 | Generation 与 Project 保持独立。 |
| BASE-02-D10 | Agent 与 MCP Tool 保持主体和能力边界。 |
| BASE-02-D11 | Workflow 与 Execution 保持定义和运行边界。 |
| BASE-02-D12 | Version、Revision 和 Baseline 保持独立。 |
| BASE-02-D13 | 后续 API、CLI、MCP 和代码实现必须遵循本注册表。 |
| BASE-02-D14 | 新增正式领域概念必须经过统一治理。 |

---

## 13. 规范权威与引用分工

| 主题 | 定义来源 | 其他规范的职责 |
|---|---|---|
| 领域术语与 DOM 身份 | MLT-BASE-02 | 各领域规范引用对象定义并补充领域属性 |
| 能力与接口映射 | MLT-BASE-03 | MLT-14 定义协议契约，ARCH-014 定义适配架构；实现记录映射和版本 |
| Schema 类型的领域语义 | MLT-04-03 | ARCH-004 细化运行时解析与执行，MLT-13-02 描述后端技术实现 |
| Execution 状态 | MLT-ARCH-014 §8.1 | ARCH-011 记录执行关联及历史事件，其他规范引用状态机 |
| 工程架构与实现 | MLT-12、MLT-13 | ARCH 系列细化组件协作和运行时设计，IMPL 系列定义阶段交付与验证 |

规范修订须记录受影响的引用和兼容性。遇到定义冲突时，依据本表定位责任文档并提交变更评审。新增主题尚无定义来源时，先登记待决策项。

**文档结束**
