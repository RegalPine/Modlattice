# Modlattice Architecture Refinement
## 架构细化系列总体规划

- 系列编号：MLT-ARCH
- 文档版本：1.0.0
- 阶段：Architecture Refinement
- 上游基线：Modlattice Specification Baseline 1.0
- 文档状态：规划稿

---

## 1. 阶段定位

Architecture Refinement 是 Modlattice 从规范设计进入工程实现之前的架构细化阶段。

本阶段将 MLT-01 至 MLT-15 的产品与技术规范转化为：

1. 可执行的系统架构。
2. 清晰的领域模块和代码边界。
3. 可实现的核心运行时。
4. 明确的数据存储与资产管理机制。
5. 可协作的 Agent 与 MCP 执行架构。
6. 可运行的 Prototype 与工程生成机制。
7. 可验证的端到端工程实施方案。

本阶段不重新定义产品定位，不重新设计领域本体，也不扩展新的产品能力体系。

## 2. 核心架构目标

架构必须围绕以下目标展开：

### 2.1 模型驱动

Model 是需求与最终工程之间的正式中间资产。

模型必须具有：
- 明确的类型和 Schema。
- 稳定的身份标识。
- 结构化的数据表达。
- 模型间关系与引用。
- 版本和基线。
- 验证结果。
- 需求追踪关系。

### 2.2 Agent Native

Agent 通过标准化能力接口参与整个工程过程。

Agent 负责：
- 需求理解。
- 建模规划。
- 模型创建与修改。
- 工具调用。
- 结果分析。
- Prototype 选择。
- 工程生成协调。
- 变更影响分析。

Agent 不直接取代领域内核，也不能绕过模型验证和工程生成规则。

### 2.3 MCP Standardized

MCP 是 Agent 访问 Modlattice 能力的标准化协议。

MCP Server 不实现一套独立领域逻辑，而是调用统一应用服务。

### 2.4 Prototype Driven

工程生成必须依赖正式 Prototype。

Prototype 必须包含：
- 技术栈声明。
- 工程结构。
- 模板资产。
- 模型映射规则。
- 生成配置。
- 兼容性要求。
- 验证规则。

### 2.5 Deterministic Generation

相同模型基线、Prototype 版本、生成配置和工具链版本，应产生可解释、可复现的工程生成结果。

### 2.6 Incremental Evolution

工程生成不是一次性代码输出。

系统必须支持模型变更、影响分析、工程差异识别、冲突处理和增量同步。

## 3. 架构设计边界

### 3.1 本阶段负责

- 系统逻辑架构。
- 运行时架构。
- 领域内核。
- 统一模型运行时。
- Schema 与类型系统。
- 模型仓库与版本管理。
- 应用服务和 Capability Registry。
- Agent Runtime 与 MCP Gateway。
- Prototype Registry。
- Mapping 与 Generator。
- Project Workspace。
- Traceability 与执行关联。
- 身份、安全和治理。
- 部署拓扑。
- API、CLI、MCP 适配。
- 技术决策和 PoC 计划。

### 3.2 本阶段不负责

- 重新定义产品需求。
- 扩充新的领域本体。
- 编写所有具体业务代码。
- 完成全部 UI 页面设计。
- 实现完整 Agent 算法。
- 开发完整 Prototype 生态。
- 宣称尚未执行的工程验证已经通过。

## 4. 文档目录

### MLT-ARCH-001：系统总体架构

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-001 | 架构细化阶段目标、范围与交付基线 |
| MLT-ARCH-002 | 系统逻辑架构与运行时架构总览 |

### MLT-ARCH-002：模型内核与模型运行时

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-003 | 领域内核与统一模型运行时架构 |
| MLT-ARCH-004 | 元模型、Schema 与类型系统运行时设计 |
| MLT-ARCH-005 | 模型仓库、版本与基线存储架构 |

### MLT-ARCH-003：领域服务与 Agent 集成

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-006 | 领域应用服务与 Capability Registry 架构 |
| MLT-ARCH-007 | Agent Runtime 与 MCP Gateway 详细架构 |

### MLT-ARCH-004：Prototype 与工程生成

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-008 | Prototype Registry 与工程原型运行时架构 |
| MLT-ARCH-009 | Prototype Mapping 与工程生成引擎架构 |
| MLT-ARCH-010 | Project Workspace 与增量同步架构 |

### MLT-ARCH-005：追踪、安全与部署

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-011 | Artifact Traceability 与执行关联模型架构 |
| MLT-ARCH-012 | 安全、身份与治理架构 |
| MLT-ARCH-013 | 本地版与服务端版部署架构 |

### MLT-ARCH-006：接口与技术决策

| 编号 | 文档名称 |
|---|---|
| MLT-ARCH-014 | 统一 API、CLI 与 MCP 适配架构 |
| MLT-ARCH-015 | 架构决策记录与技术 PoC 验证计划 |

**计划规模：15 份核心架构文档。**

## 5. 文档依赖关系

架构设计按照以下顺序推进：

1. 总体架构先确定系统分层、运行时组件和核心依赖。
2. 模型内核确定模型生命周期、Schema 执行和持久化机制。
3. 应用服务与 Agent 集成确定领域能力的统一访问方式。
4. Prototype 与工程生成确定模型如何转换为真实工程。
5. Traceability、安全和部署补齐工程运行保障。
6. API、CLI、MCP 适配与技术 PoC 完成架构落地准备。

依赖关系：

`ARCH-001 → ARCH-002 → ARCH-003 → ARCH-004 → ARCH-005`

`ARCH-005 → ARCH-006 → ARCH-007`

`ARCH-006 → ARCH-008 → ARCH-009 → ARCH-010`

`ARCH-007 + ARCH-009 + ARCH-010 → ARCH-011`

`ARCH-007 + ARCH-011 → ARCH-012`

`ARCH-005 + ARCH-007 + ARCH-010 + ARCH-012 → ARCH-013`

`ARCH-006 + ARCH-007 + ARCH-008 + ARCH-009 → ARCH-014`

`ARCH-002 至 ARCH-014 → ARCH-015`

## 6. 关键架构交付物

本系列完成后，必须形成以下可用于工程实施的交付物：

| 交付物 | 内容 |
|---|---|
| 系统架构图 | 逻辑分层、运行时组件、依赖关系 |
| 模块边界图 | 领域模块、应用服务、适配器边界 |
| 核心运行时设计 | Model Runtime、Agent Runtime、Generator |
| 数据架构 | 核心实体、存储边界、版本与基线 |
| 能力注册模型 | Capability 定义、发现、执行与授权 |
| MCP 架构 | Server、Tool、Resource、执行上下文 |
| Prototype 架构 | Registry、Manifest、Mapping、兼容性 |
| Generation 架构 | 计划、执行、差异、冲突、结果 |
| Project 架构 | Workspace、工程文件、增量同步 |
| 追踪模型 | Requirement、Model、Artifact、Generation 关联 |
| 安全架构 | 身份、权限、委派、沙箱、审计 |
| 部署架构 | Local Edition、Server Edition |
| 接口架构 | API、CLI、MCP 统一适配 |
| 技术决策 | ADR、PoC、风险与选型结论 |

## 7. 架构约束

所有架构文档必须遵守以下约束：

1. 不得将 Modlattice 简化为 Prompt-to-Code 工具。
2. 不得将 MCP 设计成独立领域业务内核。
3. 不得让 Agent 绕过正式领域服务直接修改底层数据。
4. 不得将 Prototype 简化为代码模板目录。
5. 不得将 Model 与 Project 混为一体。
6. 不得把生成过程设计成不可追踪的黑盒。
7. 不得让不同接口实现重复的领域规则。
8. 不得将尚未验证的技术方案写成已经确定的事实。
9. 必须支持本地独立运行，并为服务端协作保留架构空间。
10. 必须确保需求、模型、原型、生成记录和工程资产之间可追踪。

## 8. 技术选型原则

本阶段可以提出技术建议，但必须区分：

- 已冻结的规范约束。
- 架构设计建议。
- 待 PoC 验证的技术决策。

优先评估：
- Rust：领域内核、模型运行时、生成引擎及本地服务。
- React + TypeScript：桌面工作台和交互界面。
- SQLite：Local Edition 的初期持久化方案。
- PostgreSQL：Server Edition 的候选存储方案。
- MCP：Agent 标准化能力访问。
- 文件系统：Prototype、Project 和生成产物的资产存储。

具体技术库、框架和部署组件以 MLT-ARCH-015 的 PoC 结果为准。

## 9. 完成判据

MLT-ARCH 系列完成时，必须满足：

- [ ] 系统组件和依赖边界明确。
- [ ] 核心领域模块具有可实现的模块边界。
- [ ] Model Runtime 的核心执行过程明确。
- [ ] Schema 和模型验证具有明确的运行时机制。
- [ ] 模型版本和基线具有明确的存储机制。
- [ ] Agent 只能通过受控能力访问领域服务。
- [ ] MCP Tool 与领域应用服务之间存在清晰映射。
- [ ] Prototype 能够被注册、发现、验证和选择。
- [ ] Mapping 能够将模型转换为工程结构。
- [ ] Generator 能够产生可追踪的工程生成记录。
- [ ] Project 能够支持增量演进。
- [ ] 全链路 Artifact Traceability 具有明确实现方案。
- [ ] 本地版与服务端版架构边界明确。
- [ ] API、CLI、MCP 共享统一领域能力。
- [ ] 关键技术选择具有 PoC 依据或明确待验证状态。

## 10. 阶段出口

本阶段的出口不是产品已经开发完成，而是获得一套能够直接指导工程仓库设计和核心模块实现的架构基线。

后续工程实施应以以下顺序展开：

`Architecture Baseline → Repository Foundation → Domain Kernel → Model Runtime → Capability Services → Agent & MCP → Prototype Runtime → Generator → Project Workspace → Golden Project Verification`

首个端到端工程验证目标仍然是 MLT-BASE-04 定义的 TaskFlow Golden Project。

只有当 TaskFlow 能够通过需求导入、Agent 建模、模型验证、Prototype 选择、工程生成、构建和测试形成真实闭环，才能认为 Modlattice 的核心产品主张得到初步工程验证。

---

**规划结论：** MLT-ARCH 以 15 份核心架构文档为边界，完成后进入工程仓库与核心运行时实现阶段。架构细化必须始终围绕 Requirement → Model → Prototype → Project 展开。