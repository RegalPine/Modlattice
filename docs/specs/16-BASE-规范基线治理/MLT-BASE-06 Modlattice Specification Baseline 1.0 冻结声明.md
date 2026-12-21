# MLT-BASE-06 Modlattice Specification Baseline 1.0 冻结声明

- **文档编号**：MLT-BASE-06
- **文档名称**：Modlattice Specification Baseline 1.0 冻结声明
- **所属体系**：Modlattice Specification Baseline
- **版本**：1.1.0
- **状态**：基线冻结声明
- **基线名称**：Modlattice Specification Baseline 1.0
- **冻结范围**：MLT-01 至 MLT-15、MLT-BASE-01 至 MLT-BASE-05

---

## 1. 冻结目的

本声明正式建立 Modlattice Specification Baseline 1.0。

冻结的目的：

1. 确定产品核心使命和边界。
2. 固定领域本体和核心术语。
3. 固定统一模型体系。
4. 固定 Agent、MCP 和 Modlattice 的职责边界。
5. 固定需求到工程生成的核心工作流。
6. 固定 Prototype 和 Project 的核心语义。
7. 固定 API、CLI、MCP 的架构分层。
8. 为后续代码实现建立稳定的规范依据。
9. 防止实现过程中出现产品定位漂移。
10. 建立正式的规范变更治理机制。

本冻结声明的核心目标不是结束产品演进，而是使后续实现建立在稳定、明确、可追踪的设计基础之上。

## 2. 基线组成

### 2.1 产品规范系列

| 系列 | 名称 | 文档数量 |
|---|---|---:|
| MLT-01 | 产品定位与战略规范 | 3 |
| MLT-02 | 产品需求与用户工作流规范 | 6 |
| MLT-03 | 领域本体与概念体系规范 | 4 |
| MLT-04 | 统一模型体系规范 | 6 |
| MLT-05 | 需求理解与需求建模规范 | 7 |
| MLT-06 | Agent 与 MCP 能力规范 | 6 |
| MLT-07 | 模型验证与转换规范 | 5 |
| MLT-08 | 原型模板与工程生成规范 | 5 |
| MLT-09 | 工程生命周期与增量演进规范 | 5 |
| MLT-10 | 产品交互与工作台规范 | 5 |
| MLT-11 | 安全、权限与治理规范 | 5 |
| MLT-12 | 系统架构与模块设计规范 | 5 |
| MLT-13 | 技术选型与实现规范 | 5 |
| MLT-14 | API、CLI、MCP 与扩展规范 | 5 |
| MLT-15 | 测试、质量与交付规范 | 5 |
| **合计** | | **77** |

### 2.2 基线治理文件

| 文档 | 名称 | 作用 |
|---|---|---|
| MLT-BASE-01 | 规范体系一致性审查与基线治理报告 | 整体规范审查 |
| MLT-BASE-02 | 统一领域术语与对象注册表 | 统一语义依据 |
| MLT-BASE-03 | 领域能力与 API/MCP 映射追踪矩阵 | 能力接口追踪 |
| MLT-BASE-04 | 端到端 Golden Project 基线案例 | 端到端验证 |
| MLT-BASE-05 | 跨规范一致性复核报告 | 跨文档一致性 |

以上文件与 MLT-01 至 MLT-15 共同构成 Specification Baseline 1.0。

## 3. 产品定位冻结

### 3.1 正式产品名称

**Modlattice**

### 3.2 正式英文定位

**AI-Native Model-Driven Software Engineering Platform**

### 3.3 正式中文定位

**AI 原生模型驱动软件工程平台**

### 3.4 产品使命

将自然语言需求转化为结构化、可验证、可追踪的软件模型，并通过可复用、可版本化的软件工程 Prototype，将模型实例化为可运行、可测试、可维护的软件工程。

### 3.5 核心价值主链

`Requirement → Model → Prototype → Project`

完整工作流：

`Requirement Understanding → Model Engineering → Model Validation → Prototype Binding → Project Generation → Engineering Verification → Project Evolution`

### 3.6 冻结原则

Modlattice 不应退化为：

- 普通 AI 代码生成器。
- 仅通过 Prompt 生成项目的工具。
- 单纯的 MCP Server。
- 单纯的 UML 建模工具。
- 只提供代码模板的脚手架工具。
- 与模型无关的通用 Agent 平台。

Modlattice 的核心资产必须包括正式模型、Schema、Mapping、Prototype、Generation Record 和 Project。

## 4. 核心设计原则冻结

以下原则构成 Modlattice 的设计约束：

| 编号 | 原则 | 约束 |
|---|---|---|
| P-01 | Model First | 模型是需求与工程实现之间的正式中间资产 |
| P-02 | Requirement Traceability | 需求必须能够追踪到模型和工程资产 |
| P-03 | Agent Native | Agent 是平台的核心智能操作主体 |
| P-04 | MCP Standardized | MCP 是 Agent 访问平台能力的标准协议 |
| P-05 | Schema Governed | 模型必须遵守正式 Schema |
| P-06 | Template Driven | 工程生成依赖正式 Prototype |
| P-07 | Deterministic Generation | 相同基线和配置应产生可解释、可复现的结果 |
| P-08 | Incremental Evolution | 支持模型和工程持续演进 |
| P-09 | Verifiable Delivery | 生成结果必须经过工程验证 |

## 5. 领域本体冻结

### 5.1 权威术语来源

MLT-BASE-02《统一领域术语与对象注册表》作为领域术语的权威来源。

所有后续：

- 领域对象。
- 应用服务。
- API 资源。
- MCP Tool。
- CLI 命令。
- 数据库模型。
- 工程类型。

必须与统一术语注册表保持语义一致。

### 5.2 核心领域对象

冻结以下核心领域对象分类：

1. Requirement。
2. Model。
3. Schema。
4. Mapping。
5. Validation。
6. Prototype。
7. Generation。
8. Project。
9. Verification。
10. Agent。
11. Workflow。
12. Governance。
13. Audit。
14. Integration。

领域对象的具体属性、关系和生命周期以对应 MLT 规范为准。

### 5.3 关键语义边界

以下概念不得混用：

| 概念 | 正式含义 |
|---|---|
| Requirement | 原始需求资产 |
| Requirement Model | 结构化需求模型 |
| Model | 具有类型、身份和版本的模型资产 |
| Schema | 模型结构与语义约束定义 |
| Model Mapping | 模型之间的语义转换 |
| Prototype Mapping | 模型语义到工程结构的映射 |
| Validation | 对模型或定义的规则检查 |
| Verification | 对工程结果的符合性检查 |
| Prototype | 可版本化的工程原型资产 |
| Generation | 一次工程生成活动 |
| Project | 持续存在和演进的工程资产 |
| Revision | 变更记录 |
| Version | 可识别的版本 |
| Baseline | 正式冻结的资产快照 |

## 6. 统一模型体系冻结

### 6.1 五层模型体系

| 层级 | 名称 | 职责 |
|---|---|---|
| L1 | Requirement Model | 结构化表达需求 |
| L2 | Domain Model | 表达业务概念、关系和规则 |
| L3 | Software Model | 表达软件模块、服务和接口 |
| L4 | Implementation Model | 表达技术结构和实现约束 |
| L5 | Project Instance | 表达实际工程项目实例 |

### 6.2 正式模型主链

`Requirement Model → Domain Model → Software Model → Implementation Model → Project Instance`

### 6.3 Prototype 的位置

Prototype 是工程实例化过程中的独立资产。

它不属于五层模型体系，也不取代任何模型层次。

其职责是提供：

- 工程结构。
- 技术栈。
- 模型兼容性。
- Prototype Mapping。
- 模板资产。
- 生成规则。
- 验证规则。

### 6.4 模型表达冻结

首期统一模型表达采用 JSON。

但 JSON 仅是序列化表达，不是完整模型语义体系。

正式模型必须同时具备：

- 元模型约束。
- Schema。
- 类型系统。
- 元素身份。
- 关系语义。
- 版本管理。
- 验证规则。
- 追踪关系。

## 7. Agent 与 MCP 架构冻结

### 7.1 Agent 职责

Agent 负责：

- 需求理解。
- 歧义分析。
- 澄清协调。
- 建模规划。
- MCP Tool 调用。
- 验证结果分析。
- Prototype 选择建议。
- 生成流程协调。
- 变更影响分析。

### 7.2 Modlattice 职责

Modlattice 是领域权威主体，负责：

- 领域语义。
- Schema 管理。
- 模型资产。
- 模型验证。
- 模型转换。
- Prototype 管理。
- 工程生成。
- Project 管理。
- 权限和审计。
- 工程验证。

### 7.3 MCP 职责

MCP 是 Agent 访问 Modlattice 正式领域能力的标准化协议适配层。

MCP 不得成为独立的业务实现层。

### 7.4 架构约束

API、CLI、MCP 必须复用统一 Application Service 和 Domain Service。

禁止出现：

- API 一套业务规则。
- CLI 一套业务规则。
- MCP 另一套业务规则。

## 8. 工程生成体系冻结

### 8.1 生成主链

```text
Requirement Baseline
       |
       v
Model Baseline
       |
       v
Model Validation
       |
       v
Prototype Selection
       |
       v
Prototype Mapping
       |
       v
Generation Plan
       |
       v
Generation Readiness
       |
       v
Authorization / Approval
       |
       v
Project Generation
       |
       v
Build / Test / Verification
       |
       v
Project Baseline
```

### 8.2 生成前置条件

正式生成必须具备：

1. 符合任务要求的 Requirement Baseline。
2. 已验证的 Model Baseline。
3. 已固定版本的 Prototype。
4. 完整且有效的 Prototype Mapping。
5. 明确的 Generation Plan。
6. 明确的目标工程和生成策略。
7. 通过权限与风险策略检查。
8. 必要时完成审批。

### 8.3 禁止事项

不得将任意 Prompt 直接交给代码生成模型，并将其输出视为正式 Project Generation。

生成过程必须使用正式模型、Prototype 和 Mapping。

## 9. Project 生命周期冻结

Project 是生成后持续存在的工程资产。

必须支持：

- 创建。
- 查询。
- 版本管理。
- 基线管理。
- 模型追踪。
- 变更影响分析。
- 差异比较。
- 增量同步。
- 工程验证。
- 交付。
- 归档。

人工修改必须纳入工程差异和冲突治理，不得在增量生成时被静默覆盖。

## 10. API、CLI 与 MCP 冻结

### 10.1 API

API 是稳定领域访问接口。

必须遵循统一资源模型、版本策略、错误语义和授权要求。

### 10.2 CLI

正式 CLI 命令根：

`modlattice`

CLI 用于：

- 用户交互。
- 项目管理。
- 自动化脚本。
- CI/CD。
- 本地工程操作。

### 10.3 MCP

MCP Tool 命名采用 `snake_case`，使用动词加对象的语义方式。

核心 Tool 领域包括：

- Requirement Tools。
- Model Tools。
- Schema Tools。
- Mapping Tools。
- Validation Tools。
- Prototype Tools。
- Engineering Tools。
- Governance Tools。
- Workflow Tools。

### 10.4 契约一致性

Capability ID 是领域能力的稳定标识。

API Path、CLI Command 和 MCP Tool Name 可以独立演进，但必须保留与 Capability ID 的映射。

## 11. 技术实现基线冻结

### 11.1 技术选型原则

技术选型遵循：

1. 领域语义优先。
2. 可测试性优先。
3. 可维护性优先。
4. Agent 与 MCP 集成能力优先。
5. 本地运行能力优先。
6. 工程生成可复现性优先。
7. 扩展性优先。

### 11.2 当前技术路线

以 MLT-13 为技术选型依据：

- 前端：React + TypeScript。
- 前端构建：Vite。
- UI：Radix UI。
- 模型可视化：React Flow 等适用组件。
- 后端：Rust 作为首选评估方向。
- 数据存储：Local Edition 优先 SQLite，Server Edition 优先评估 PostgreSQL。
- MCP：采用符合协议规范的 MCP 实现。
- 测试：单元、集成、契约、系统和端到端测试。

以上技术选择中，Rust 和具体基础设施仍需经过 PoC 验证。冻结的是选型原则和当前候选路线，不是禁止后续技术评估。

## 12. Golden Project 冻结

### 12.1 项目名称

TaskFlow：轻量级任务管理系统。

### 12.2 验证目标

验证：

- 需求导入。
- 需求解析。
- 需求澄清。
- 模型构建。
- Schema 验证。
- Prototype 发现。
- Prototype 验证。
- 工程生成。
- 工程构建。
- 自动化测试。
- 工程验证。
- 增量演进。
- 需求到工程追踪。

### 12.3 验证状态

Golden Project 已经定义为标准案例，但尚未取得实际工程执行证据。

不得将规范定义状态报告为工程验证通过。

## 13. 未完成事项与实施门禁

### 13.1 P0

| 编号 | 事项 | 状态 |
|---|---|---|
| AUD-001 | 数据保护与审计规范 | 已完成 |
| AUD-002 | Agent Runtime 与 MCP Gateway | 已完成 |
| AUD-003 | 数据架构与部署拓扑 | 已完成 |
| AUD-004 | 统一领域术语注册表 | 已完成 |
| AUD-005 | 领域能力接口映射 | 已完成 |
| AUD-006 | Golden Project 定义 | 已完成，待执行验证 |

### 13.2 冻结后优先实施事项

| 编号 | 事项 | 优先级 |
|---|---|---|
| CONS-001 | Capability Registry 机器可验证实现 | P0 |
| CONS-002 | 统一 Error Catalog | P0 |
| CONS-003 | Golden Project 实际运行 | P0 |
| CONS-004 | Artifact Traceability | P0 |
| CONS-005 | Generation Conflict Policy | P0 |
| CONS-006 | Execution Correlation Model | P0 |
| CONS-007 | 本地版与服务端版能力矩阵 | P1 |
| CONS-008 | 第三方 MCP Server 信任模型 | P1 |
| CONS-009 | Prototype 兼容性矩阵 | P1 |
| CONS-010 | Agent Golden Task Dataset | P1 |
| CONS-011 | 统一版本关系视图 | P1 |
| CONS-012 | 性能基准 | P1 |

这些事项属于实施和验证工作，不应被误解为产品核心本体尚未确定。

## 14. 基线变更治理

### 14.1 变更类型

| 类型 | 定义 | 处理方式 |
|---|---|---|
| Editorial | 文本和排版修正 | 文档维护 |
| Clarification | 不改变语义的解释补充 | 规范修订 |
| Compatible | 向后兼容的能力扩展 | 影响分析后升级 |
| Breaking | 改变已有语义或契约 | 正式架构评审 |
| Strategic | 改变产品定位或核心边界 | 产品级决策 |

### 14.2 变更流程

```text
Change Proposal
      |
      v
Impact Analysis
      |
      v
Affected Specification Identification
      |
      v
Architecture Review
      |
      v
Approval
      |
      v
Specification Update
      |
      v
Baseline Version Update
      |
      v
Implementation Synchronization
```

### 14.3 变更要求

所有非 Editorial 变更必须：

- 有变更原因。
- 有变更提案。
- 标识受影响规范。
- 进行跨规范影响分析。
- 记录兼容性影响。
- 更新对应追踪矩阵。
- 形成新的基线版本。

### 14.4 版本策略

建议采用：

- Patch：文字修正和不改变语义的澄清。
- Minor：兼容性扩展。
- Major：核心语义或架构边界变化。

基线版本与单篇规范文档版本独立管理。

## 15. Specification Baseline 1.0 冻结声明

本声明确认：

1. MLT-01 至 MLT-15 构成 Modlattice 第一阶段完整规范体系。
2. MLT-BASE-01 至 MLT-BASE-05 构成统一基线治理文件。
3. 产品定位和核心使命正式冻结。
4. 统一领域术语注册表正式确立。
5. 五层模型体系正式冻结。
6. Prototype 与模型体系的关系正式冻结。
7. Agent、MCP 与 Modlattice 的职责边界正式冻结。
8. Requirement → Model → Prototype → Project 主链正式冻结。
9. API、CLI、MCP 的统一应用服务原则正式冻结。
10. 工程生成必须具备模型、Prototype 和 Mapping 前置条件。
11. Project 必须支持可追踪、可验证和增量演进。
12. 后续实现必须遵守本基线和变更治理流程。

> **MLT-FV 轨道**：MLT-FV（形式化验证）不在本 Baseline 1.0 冻结范围内，作为独立轨道按 §14 基线变更治理走独立冻结候选流程；权威口径裁决见 MLT-ADR-025。本文不复述其规则。

### 冻结声明

**Modlattice Specification Baseline 1.0 自本声明建立之日起，作为后续技术架构细化、代码实现、MCP 工具开发、Prototype 建设和工程生成能力实现的正式规范依据。**

本冻结仅表示设计基线稳定，不表示软件产品已经完成实现、测试或发布认证。

---

## 16. 后续工作阶段

规范体系完成后，工作重心从规范定义转向工程落地。

| 阶段 | 名称 | 核心目标 |
|---|---|---|
| Phase 1 | Architecture Refinement | 将规范转化为可实现的技术架构 |
| Phase 2 | Foundation Implementation | 实现领域内核、Schema 和资产管理 |
| Phase 3 | Agent & MCP Runtime | 实现 Agent 能力访问和执行治理 |
| Phase 4 | Prototype Engineering | 建立正式 Prototype 资产和映射 |
| Phase 5 | Generation Engine | 实现模型驱动工程生成 |
| Phase 6 | Golden Project Execution | 完成 TaskFlow 端到端验证 |
| Phase 7 | Incremental Evolution | 验证工程增量演进 |
| Phase 8 | Productization | 完成工作台、发布和交付 |

---

## 17. 变更记录

| 编号 | 版本 | 日期 | 变更内容 | 依据 |
|---|---|---|---|---|
| CH-001 | 1.0.0 → 1.1.0 | 2026-12-21 | §15 追加 MLT-FV 不在 Baseline 1.0 冻结范围的轨道声明（指针引用 §14 变更治理） | MLT-PLAN-FV-001 FVP0-10、MLT-ADR-025 |

---

**文档结束**