# MLT-ARCH-001：架构细化阶段目标、范围与交付基线

- 产品：Modlattice
- 系列：Architecture Refinement
- 文档编号：MLT-ARCH-001
- 版本：1.0.0
- 状态：Draft
- 上游基线：MLT-BASE-06 Specification Baseline 1.0

---

## 1. 文档目的

本规范定义 Modlattice 架构细化阶段的目标、范围、设计约束、架构交付物和完成判据。

本阶段的核心任务不是重新描述产品应该具备什么功能，而是明确：

1. 系统由哪些可实现的软件组件构成。
2. 各组件承担什么职责。
3. 组件之间如何协作。
4. 核心领域能力如何执行。
5. 模型如何从需求逐步转化为工程资产。
6. 生成结果如何验证、追踪和持续演进。

架构设计必须能够直接指导后续代码仓库、模块、接口、数据结构和运行时实现。

## 2. 架构设计的核心目标

### 2.1 建立完整的软件工程转化链

Modlattice 必须实现：

`Requirement → Model → Prototype → Project`

具体执行过程：

`Requirement Ingestion`
→ `Requirement Understanding`
→ `Model Engineering`
→ `Model Validation`
→ `Prototype Resolution`
→ `Project Generation`
→ `Engineering Verification`
→ `Project Evolution`

每个阶段都必须产生明确的输入、输出、状态和执行记录。

不得将上述过程简化为 Agent 根据 Prompt 直接生成代码。

### 2.2 建立正式模型运行时

Model 不只是 JSON 文件或 Agent 输出结果。

模型运行时必须负责：

- 模型类型识别。
- Schema 解析。
- 模型实例化。
- 模型结构校验。
- 模型语义规则执行。
- 模型关系解析。
- 模型版本管理。
- 模型持久化。
- 模型变更追踪。

模型数据必须受正式 Schema 和领域规则约束。

### 2.3 建立统一领域能力执行机制

所有正式领域操作必须通过统一应用服务执行。

访问入口可以不同：

- Desktop UI。
- HTTP API。
- CLI。
- MCP Server。
- 内部自动化 Workflow。

但这些入口必须共享同一套应用服务和领域规则。

### 2.4 建立可验证的工程生成机制

工程生成必须具备明确的前置条件：

- 输入模型存在。
- 模型 Schema 有效。
- 模型验证通过。
- Prototype 已注册且可用。
- Prototype 兼容性满足要求。
- Mapping 规则完整。
- 生成配置明确。
- 工程目标位置已确定。

生成过程必须产生独立 Generation 记录。

## 3. 架构设计范围

### 3.1 系统核心架构

覆盖以下内容：

- 系统逻辑分层。
- 运行时组件。
- 组件依赖关系。
- 领域模块边界。
- 内部调用机制。
- 外部集成边界。

### 3.2 模型工程架构

覆盖：

- 元模型。
- Schema。
- 类型系统。
- 模型实例。
- 模型仓库。
- 版本和基线。
- 模型验证。
- 模型映射。

### 3.3 Agent 与 MCP 架构

覆盖：

- Agent Runtime。
- Agent Context。
- Workflow Orchestration。
- Capability Registry。
- MCP Gateway。
- MCP Tool Adapter。
- 权限检查。
- 执行审计。

### 3.4 Prototype 与工程生成架构

覆盖：

- Prototype Registry。
- Prototype Manifest。
- Template Asset。
- Prototype Mapping。
- Generator Runtime。
- Generation Plan。
- Generation Execution。
- Generation Result。
- Conflict Resolution。

### 3.5 工程项目架构

覆盖：

- Project Workspace。
- Project Instance。
- 工程文件资产。
- 模型与工程追踪。
- 增量同步。
- 构建与测试。
- 工程验证。

### 3.6 运行与治理架构

覆盖：

- 身份认证。
- 授权和委派。
- 安全执行。
- 沙箱。
- 审计。
- 本地部署。
- 服务端部署。
- 可观测性。

## 4. 架构设计分层

架构采用职责分层，而不是将每个技术组件都设计成独立服务。

### 4.1 Experience Layer

负责用户和外部自动化入口。

主要组成：

- Desktop Workbench。
- Model Editor。
- Requirement Workspace。
- Prototype Workspace。
- Project Workspace。
- CLI。
- HTTP API Adapter。
- MCP Adapter。

### 4.2 Application Layer

负责用例编排和应用操作。

主要职责：

- 接收用户或 Agent 请求。
- 执行用例流程。
- 管理事务边界。
- 协调领域服务。
- 触发异步任务。
- 生成执行结果。
- 管理应用级错误。

### 4.3 Domain Layer

负责 Modlattice 的正式领域规则。

主要领域模块：

- Requirement。
- Model。
- Schema。
- Mapping。
- Validation。
- Prototype。
- Generation。
- Project。
- Verification。
- Agent。
- Workflow。
- Governance。
- Audit。
- Integration。

领域层不依赖 UI、HTTP、MCP 等外部适配技术。

### 4.4 Infrastructure Layer

负责技术实现和外部资源访问。

主要组成：

- Database Adapter。
- File System Adapter。
- Model Repository Adapter。
- Execution Sandbox。
- Process Adapter。
- Build and Test Adapter。
- Event Infrastructure。
- Observability Infrastructure。

### 4.5 Architecture Dependency Rule

依赖方向：

`Experience → Application → Domain`

Infrastructure 为内层定义的接口提供实现。

具体约束：

1. Domain 不依赖 Experience。
2. Domain 不依赖 MCP SDK。
3. Domain 不依赖 HTTP Framework。
4. Application 不直接绑定具体 UI。
5. 外部接口通过 Adapter 进入 Application。
6. 文件系统和数据库通过受控 Repository 或 Gateway 访问。
7. 领域规则不得复制到不同 Adapter 中。

## 5. 核心运行时划分

架构细化阶段应重点确定以下运行时。

| Runtime | 核心职责 |
|---|---|
| Model Runtime | 模型实例化、解析、校验和关系处理 |
| Schema Runtime | Schema 加载、类型解析和约束执行 |
| Requirement Runtime | 需求解析、组织和需求模型管理 |
| Agent Runtime | Agent 任务规划、上下文与工具协作 |
| Workflow Runtime | 多步骤任务编排和状态管理 |
| MCP Gateway | MCP 协议接入与能力转发 |
| Prototype Runtime | 原型加载、解析、验证和兼容性检查 |
| Mapping Runtime | 模型到工程结构的映射 |
| Generator Runtime | 工程文件生成和执行记录 |
| Project Runtime | 工程项目管理、差异和增量同步 |
| Verification Runtime | 构建、测试和交付验证 |

上述 Runtime 是逻辑职责划分，不意味着必须分别部署为独立进程或微服务。

首期优先采用模块化单体架构，保持清晰模块边界和独立测试能力。

## 6. 核心资产生命周期

Modlattice 必须将以下资产视为正式管理对象：

| 资产 | 创建来源 | 生命周期 |
|---|---|---|
| Requirement | 文档、用户输入 | 采集、解析、澄清、确认、变更 |
| Model | Agent 或用户建模 | 创建、验证、版本化、冻结、演进 |
| Schema | 平台定义或扩展 | 注册、解析、版本化、废弃 |
| Mapping | 平台或 Prototype 定义 | 创建、验证、发布、升级 |
| Prototype | 原型开发者 | 注册、验证、发布、兼容性演进 |
| Generation | 工程生成请求 | 计划、执行、成功、失败、审计 |
| Project | 工程实例化 | 创建、构建、测试、演进、归档 |
| Verification | 验证任务 | 执行、报告、复核、归档 |

资产管理必须具有稳定标识、版本信息和必要的来源追踪。

## 7. 核心架构不变量

以下规则是后续架构设计必须保持的约束。

### 7.1 Model First

工程生成必须依赖正式模型。

### 7.2 Schema Governed

模型必须受 Schema 和领域语义规则约束。

### 7.3 Agent Controlled

Agent 通过授权的 Capability 执行领域操作，不直接绕过领域内核。

### 7.4 MCP as Adapter

MCP 是能力访问方式，不是领域业务主体。

### 7.5 Prototype Driven

工程生成必须绑定明确的 Prototype 版本。

### 7.6 Traceable Generation

每次生成都必须能够追踪输入模型、Prototype、Mapping、配置和输出资产。

### 7.7 Reproducible Execution

生成环境和关键执行参数必须记录，确保结果可解释、可复现。

### 7.8 Incremental Evolution

模型变更必须能够分析对现有工程的影响，不得默认覆盖用户已有代码。

### 7.9 Shared Domain Semantics

UI、API、CLI 和 MCP 必须共享领域语义和应用服务。

## 8. 架构实施策略

### 8.1 优先模块化单体

首期采用模块化单体作为默认架构候选。

原因：

- 核心领域模型尚处于工程验证阶段。
- Model Runtime 与 Generator 需要频繁协同演进。
- 减少分布式事务和服务治理复杂度。
- 保持本地独立运行能力。
- 为未来服务端部署保留拆分空间。

不以微服务数量作为架构先进性的衡量指标。

### 8.2 本地优先

首期必须保证 Local Edition 能够独立完成核心闭环：

- 需求导入。
- Agent 建模。
- 模型管理。
- Schema 验证。
- Prototype 管理。
- 工程生成。
- 工程验证。

服务端协作能力作为架构扩展目标。

### 8.3 核心能力优先

工程实现优先级：

1. Domain Kernel。
2. Model Runtime。
3. Schema Runtime。
4. Model Repository。
5. Application Services。
6. Capability Registry。
7. Agent Runtime。
8. MCP Gateway。
9. Prototype Runtime。
10. Mapping Runtime。
11. Generator Runtime。
12. Project Runtime。
13. Verification Runtime。

## 9. 架构交付标准

每份 MLT-ARCH 文档至少应包含：

1. 设计目标。
2. 职责边界。
3. 核心组件。
4. 组件关系。
5. 关键数据结构或接口。
6. 主要执行流程。
7. 状态和错误处理。
8. 安全与治理约束。
9. 与其他架构模块的依赖。
10. 实施优先级和验收标准。

对于暂时不能确定的技术实现，必须明确标记为待验证决策。

## 10. 阶段完成判据

MLT-ARCH 阶段完成后，应具备：

- 完整系统逻辑架构。
- 核心运行时组件定义。
- 清晰的领域模块边界。
- 核心模型数据和运行机制。
- 统一能力执行机制。
- Agent/MCP 集成方案。
- Prototype 与 Generator 实现方案。
- Project 增量演进方案。
- 安全、部署和接口架构。
- 技术 PoC 和 ADR 清单。

本阶段不以文档数量作为最终完成标准，而以架构是否能够指导真实工程实现作为判断依据。

## 11. 架构验证基准

所有关键架构设计必须能够回答以下问题：

**输入：** 一份包含任务管理业务需求的文档。

**过程：**
1. 导入需求文档。
2. Agent 识别需求并处理歧义。
3. 创建 Requirement Model。
4. 创建 Domain Model。
5. 创建 Software Model。
6. 验证模型结构和语义。
7. 选择适配的 Prototype。
8. 执行 Prototype Mapping。
9. 生成工程项目。
10. 构建并运行测试。
11. 将需求、模型、生成记录与工程文件建立追踪关系。

**输出：** 一个真实可运行、可测试、可继续演进的 TaskFlow 工程项目。

任何不能支撑上述流程的架构设计，都必须重新审查其必要性和设计边界。

---

**规范结论：** MLT-ARCH 阶段采用领域驱动、模块化单体、本地优先、模型驱动和 Prototype 驱动的架构方向。所有技术细节以架构验证和 PoC 结果为准。