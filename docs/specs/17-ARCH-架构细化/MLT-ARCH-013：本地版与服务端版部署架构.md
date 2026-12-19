# MLT-ARCH-013：本地版与服务端版部署架构

**文档编号**：MLT-ARCH-013  
**文档名称**：本地版与服务端版部署架构  
**所属项目**：Modlattice  
**架构阶段**：Architecture Refinement  
**文档状态**：架构设计基线  
**版本**：1.0  
**基线遗留承接**：CONS-007（定义见 MLT-BASE-05 §13 / 优先级见 MLT-BASE-06 §13.2）  

---

## 1. 目标与范围

本规范定义 Modlattice 的本地版（Local Edition）与服务端版（Server Edition）的部署架构，明确两种部署形态的组件边界、运行方式、数据存储、工作区隔离、Agent/MCP 接入、安全治理和运维要求。

核心目标是：**一套领域内核、两种部署形态、统一能力语义。**

两种部署形态不应演变为两套独立产品，也不得因部署差异改变模型、Schema、Prototype、Mapping 和工程生成的领域语义。

### 1.1 版本定位

| 维度 | Local Edition | Server Edition |
|---|---|---|
| 目标用户 | 个人开发者、单机使用者 | 团队、组织、多用户 |
| 核心模式 | 本地优先 | 集中式服务 |
| 交互入口 | Desktop、CLI、外部 Agent | Web、CLI、外部 Agent |
| 数据管理 | 本地数据库与文件 | 集中式数据库与资产存储 |
| Workspace | 本地工程目录 | 用户/项目隔离工作区 |
| Agent 接入 | Embedded MCP、外部 Agent | Remote MCP、外部 Agent |
| 执行环境 | 本机受控进程 | 隔离执行 Worker |
| 身份治理 | 本地用户主体 | 用户、组织、租户和服务主体 |

### 1.2 架构范围

本规范覆盖：

- 部署拓扑与组件分布。
- Local Edition 和 Server Edition 的运行结构。
- 共享领域内核与部署适配层。
- 数据存储与资产管理。
- Workspace 隔离。
- Agent 和 MCP 接入。
- 工程生成、构建和测试任务执行。
- 身份、安全、配置、可观测性与运维。
- P0/P1 部署实施范围。

本规范不冻结具体桌面框架、Web 框架、数据库版本、容器运行时或云平台，相关技术选择由 MLT-ARCH-015 的 PoC 计划验证。

---

## 2. 部署架构原则

### 2.1 Shared Domain Core

两种部署形态必须共享：

- Domain Kernel。
- Unified Model Runtime。
- Schema Runtime。
- Requirement Intelligence。
- Model Engineering。
- Validation Runtime。
- Capability Registry 与 Capability Executor。
- Prototype Registry 与 Prototype Runtime。
- Mapping Runtime 与 Generation Engine。
- Project Runtime。
- Traceability 与 Verification。

部署形态只能改变基础设施适配方式，不得复制或分叉领域规则。

### 2.2 Deployment Adapter

部署差异通过适配器实现：

| 能力 | Local Adapter | Server Adapter |
|---|---|---|
| Metadata Store | SQLite | PostgreSQL 候选 |
| Asset Storage | 本地文件系统 | 文件/对象存储 |
| Workspace Provider | 本地目录 | 隔离工作区 |
| Identity Provider | 本地身份 | 组织身份服务 |
| Execution Provider | 本机受控进程 | 隔离 Worker |
| Secret Provider | 本地安全存储 | 服务端凭据系统 |
| Observability | 本地日志 | 集中式日志与指标 |

适配器实现基础设施接口，不得直接改变领域对象的含义。

### 2.3 Local-First

Local Edition 优先保证：

1. 本地可独立运行。
2. 核心模型资产由本地管理。
3. 不依赖远程服务即可完成基础建模和工程生成。
4. 外部 Agent 可通过标准 MCP 接入。
5. 网络不可用不影响本地核心能力。

### 2.4 Modular Monolith First

P0 阶段采用模块化单体：

- 领域模块具有清晰边界。
- 应用服务通过明确接口协作。
- 基础设施通过 Port/Adapter 接入。
- 模块之间不允许任意访问内部存储。
- 不因未来可能的分布式部署而提前拆分微服务。

Server Edition 初期也应优先采用模块化单体，独立执行 Worker 可以作为受控运行进程存在。

### 2.5 Workspace Isolation

Workspace 是工程操作的安全边界。

本地部署必须限制工程操作的根目录；服务端部署必须隔离不同用户和项目的文件访问、执行权限及临时资产。

### 2.6 Security Boundary

部署边界不是安全授权的替代品。

所有部署形态均遵循 MLT-ARCH-012 的 Principal、Authorization、Agent Delegation、Risk Level、Approval 和 Audit 机制。

---

## 3. 总体部署拓扑

### 3.1 逻辑结构

```text
Experience Layer
├── Desktop Client
├── Web Client
├── CLI Client
└── External AI Agent
          |
          v
Access Layer
├── REST API Gateway
├── MCP Gateway
└── Local IPC Adapter
          |
          v
Application Layer
├── Requirement Application
├── Model Application
├── Schema Application
├── Prototype Application
├── Generation Application
├── Project Application
└── Verification Application
          |
          v
Domain Core
├── Domain Kernel
├── Unified Model Runtime
├── Schema Runtime
├── Validation Runtime
├── Prototype Runtime
├── Mapping Runtime
├── Generation Engine
├── Project Runtime
└── Traceability Runtime
          |
          v
Infrastructure Adapter Layer
├── Metadata Store
├── Asset Storage
├── Workspace Provider
├── Execution Provider
├── Identity Provider
├── Secret Provider
└── Observability Provider
```

### 3.2 组件部署原则

| 层次 | Local Edition | Server Edition |
|---|---|---|
| Experience | 桌面、CLI、外部 Agent | Web、CLI、外部 Agent |
| Access | 本地 REST/IPC、Embedded MCP | REST Gateway、Remote MCP |
| Application | 本地应用进程 | 服务端应用进程 |
| Domain | 本地共享领域内核 | 服务端共享领域内核 |
| Infrastructure | 本地适配器 | 服务端适配器 |
| Execution | 本机受控执行 | 隔离 Worker |

领域核心可以在两种部署中以不同宿主进程运行，但应保持相同的领域 API 和能力契约。

---

## 4. Local Edition 部署架构

### 4.1 部署目标

Local Edition 是 Modlattice 的本地独立运行形态，面向个人开发者和单机工程工作流。

核心能力应在本地完成：

- 需求解析和需求资产管理。
- 模型创建、修改、验证和版本管理。
- Schema 与 Prototype 管理。
- Model Mapping 和 Prototype Mapping。
- 工程生成与增量同步。
- 工程构建、测试和验证。
- 执行记录与证据追踪。

### 4.2 组件结构

```text
Local Machine
│
├── Desktop Experience
│   └── Desktop UI
│
├── Modlattice Core Process
│   ├── Application Services
│   ├── Domain Kernel
│   ├── Model Runtime
│   ├── Schema Runtime
│   ├── Prototype Runtime
│   ├── Mapping Runtime
│   ├── Generation Engine
│   └── Verification Runtime
│
├── Access Services
│   ├── Local REST Adapter
│   ├── Embedded MCP Server
│   └── CLI Adapter
│
├── Local Data
│   ├── SQLite Database
│   ├── Model Assets
│   ├── Prototype Packages
│   ├── Execution Records
│   └── Evidence Assets
│
└── Local Workspace
    ├── Project A
    └── Project B
```

### 4.3 进程模型

建议采用以下进程职责：

| 进程 | 职责 |
|---|---|
| Desktop Process | 用户界面、生命周期管理 |
| Core Process | 应用服务与领域能力 |
| MCP Server | 对外暴露 MCP 协议 |
| CLI Process | 命令行请求入口 |
| Execution Process | 受控执行生成、构建和测试任务 |

P0 可以将 Core、MCP 和 REST 运行在同一宿主进程中。Execution 是否独立进程，应结合权限隔离、崩溃恢复和跨平台能力进行 PoC。

桌面端可评估 Tauri 等方案，但不在本规范中冻结桌面技术选型。

### 4.4 本地数据存储

建议采用：

- SQLite：模型元数据、Schema 元数据、Revision、Version、Baseline、执行记录、Traceability 索引。
- 文件系统：Model Document、Prototype Package、项目文件和非结构化 Evidence。
- 本地安全存储：认证材料和凭据。
- 临时目录：Generation Plan、构建输出和临时工作资产。

数据库与文件系统之间的写入必须遵循 MLT-ARCH-005 定义的一致性策略。

不得将模型文件直接暴露给 Agent 作为任意写入目标。

### 4.5 启动与关闭

建议启动顺序：

1. 初始化应用配置。
2. 检查本地数据库及 Schema 版本。
3. 初始化领域内核和基础设施适配器。
4. 加载 Schema Registry。
5. 加载本地 Prototype Registry。
6. 初始化 Workspace Provider。
7. 注册 Capability。
8. 启动 REST、IPC 和 MCP 接入服务。
9. 对外报告就绪状态。

关闭时：

1. 停止接收新任务。
2. 等待可安全完成的执行任务。
3. 记录未完成任务状态。
4. 释放 Workspace 和临时资源。
5. 刷新持久化数据。
6. 关闭接入服务与核心进程。

异常退出后，必须能够识别未完成的 Execution，并通过恢复机制处理，不得将中断任务误标记为成功。

---

## 5. Server Edition 部署架构

### 5.1 部署目标

Server Edition 面向团队和组织，提供集中式资产管理、远程 Agent 接入、多人协作和统一治理能力。

重点能力：

- 多用户身份与组织管理。
- 项目级访问控制。
- 集中式模型与 Prototype 资产管理。
- Remote MCP 接入。
- 服务端工程生成和验证。
- 执行任务调度与隔离。
- 统一审计、日志和证据管理。

### 5.2 组件结构

```text
Server Environment
│
├── Client Access
│   ├── Web Client
│   ├── CLI Client
│   └── External AI Agent
│
├── Gateway
│   ├── REST Gateway
│   ├── MCP Gateway
│   └── Authentication Middleware
│
├── Modlattice Application
│   ├── Application Services
│   ├── Domain Kernel
│   ├── Model Runtime
│   ├── Schema Runtime
│   ├── Prototype Runtime
│   ├── Mapping Runtime
│   ├── Generation Engine
│   └── Verification Runtime
│
├── Execution Plane
│   ├── Task Dispatcher
│   ├── Execution Coordinator
│   └── Isolated Workers
│
└── Infrastructure
    ├── PostgreSQL Candidate
    ├── Asset Storage
    ├── Workspace Storage
    ├── Secret Provider
    ├── Identity Provider
    └── Observability
```

### 5.3 服务端进程职责

| 组件 | 职责 |
|---|---|
| API Gateway | 请求接入、认证、限流和路由 |
| MCP Gateway | MCP 协议处理、能力发现和调用 |
| Application Core | 业务用例协调 |
| Domain Core | 领域规则执行 |
| Task Dispatcher | 执行任务调度 |
| Execution Worker | 执行生成、构建和测试 |
| Storage Adapter | 数据和资产访问 |
| Identity Adapter | 用户、组织和服务身份集成 |

P0 不要求每个领域模块独立部署。应用核心可以作为单一服务部署，执行任务则通过受控 Worker 边界运行。

### 5.4 多租户边界

Server Edition 必须显式定义：

- Tenant。
- Organization。
- User。
- Project。
- Workspace。
- Execution。
- Asset Ownership。

租户隔离至少覆盖：

1. 模型与模型版本。
2. Prototype 与私有资产。
3. Project 和 Workspace。
4. Execution 输入、输出和日志。
5. Evidence 与 Artifact。
6. 凭据和配置。
7. API、MCP 和后台任务访问。

租户上下文必须由可信身份与授权机制构建，不得接受 Agent 自行声明并直接信任的 tenant_id。

P0 可以采用共享数据库、租户标识字段和强制访问策略，但必须确保所有数据访问入口执行租户范围检查。独立数据库或独立存储空间属于后续增强选项。

---

## 6. 共享核心与部署差异

### 6.1 必须共享的核心语义

以下对象及其行为在两种部署形态中保持一致：

- Requirement Model。
- Domain Model。
- Software Model。
- Implementation Model。
- Project Instance。
- Meta-Model 与 Schema。
- Revision、Version 和 Baseline。
- Prototype Definition 与 Prototype Version。
- Model Mapping 与 Prototype Mapping。
- Generation Plan 与 Generation Record。
- Artifact Traceability。
- Verification Result 与 Evidence。

### 6.2 必须隔离的部署能力

以下能力允许采用不同实现：

| 能力 | 差异原因 |
|---|---|
| 身份认证 | 本地身份与组织身份体系不同 |
| 数据存储 | 本地嵌入式与集中式数据库不同 |
| Workspace | 本地目录与服务端隔离空间不同 |
| Execution | 本地进程与远程 Worker 不同 |
| Secret Management | 本地凭据保护与服务端密钥系统不同 |
| Observability | 本地日志与集中式监控不同 |
| Deployment Lifecycle | 桌面启动与服务端运维不同 |

差异必须封装在 Infrastructure Adapter 或部署宿主中，不得泄漏为领域规则分支。

---

## 7. 数据与资产存储架构

### 7.1 数据分类

| 数据类别 | 典型内容 | Local | Server |
|---|---|---|---|
| Structured Metadata | 模型索引、版本、关系 | SQLite | PostgreSQL 候选 |
| Model Documents | JSON 模型文档 | 本地文件 | 文件/对象存储 |
| Schema Assets | Schema 定义及版本 | 本地文件 | 文件/对象存储 |
| Prototype Packages | 工程原型包 | 本地文件 | 文件/对象存储 |
| Project Artifacts | 工程文件 | Workspace | 隔离 Workspace |
| Execution Data | 执行状态与记录 | SQLite | 数据库 |
| Evidence | 测试报告、日志、校验结果 | 本地文件 | 文件/对象存储 |

### 7.2 存储抽象

应用层通过统一接口访问资产：

```text
MetadataRepository
AssetRepository
ModelRepository
PrototypeRepository
WorkspaceProvider
ExecutionRepository
EvidenceRepository
```

接口表达领域所需的存储能力，不暴露具体数据库或文件系统操作。

### 7.3 一致性与恢复

- 元数据与文件资产必须具有可关联的稳定身份。
- 文件写入必须经过完整性校验。
- 数据库与文件系统之间采用协调写入和恢复机制。
- 执行记录必须能够识别任务中断。
- 不允许以数据库记录存在作为文件资产完整的唯一依据。
- 备份必须覆盖数据库和必要资产，并保证可恢复的一致性。

---

## 8. Workspace 部署与隔离

### 8.1 Local Workspace

本地 Workspace 使用用户授权的工程根目录。

必须实施：

- 根目录范围限制。
- 路径规范化。
- 符号链接检查。
- 文件所有权识别。
- 用户修改保护。
- 删除候选审查。
- Generation Journal 与恢复机制。

### 8.2 Server Workspace

服务端 Workspace 必须按租户、项目和执行任务建立隔离边界。

至少应满足：

1. 用户只能访问获得授权的 Project Workspace。
2. Worker 只能访问当前任务明确授权的输入和输出。
3. 不同租户的工作区不得直接共享可写目录。
4. 临时工作区在任务完成后按保留策略清理。
5. 任务执行过程中不得任意访问宿主机文件系统。
6. 文件下载和导出必须经过授权检查。
7. Workspace 的路径不能作为资产身份。

### 8.3 隔离等级

| 等级 | 方式 | 定位 |
|---|---|---|
| L1 | 进程内路径约束 | 不足以作为服务端不可信代码执行的唯一边界 |
| L2 | 独立进程与受限文件访问 | 可作为受控任务的基础隔离 |
| L3 | 容器或等效沙箱 | 服务端高风险执行的候选方案 |
| L4 | 独立执行节点或强隔离环境 | 高安全等级部署的后续能力 |

Server Edition 不得仅依靠路径检查来防护不可信代码执行。具体隔离等级由执行风险和 PoC 结果确定。

---

## 9. Agent 与 MCP 部署

### 9.1 Local Edition

```text
External Agent
      |
      v
Local MCP Client
      |
      v
Embedded MCP Server
      |
      v
Capability Executor
      |
      v
Domain Application
```

Embedded MCP Server 负责协议适配，不承担领域规则。

本地 Agent 调用仍需经过身份识别、权限检查、风险评估和执行审计。

### 9.2 Server Edition

```text
External Agent
      |
      v
Remote MCP Endpoint
      |
      v
Authentication
      |
      v
MCP Gateway
      |
      v
Capability Executor
      |
      v
Domain Application
```

服务端 MCP 必须验证调用主体和授权范围。不能因为请求通过 MCP 协议到达，就默认其具有可信权限。

### 9.3 统一能力契约

两种部署形态应共享：

- capability_id。
- Input Schema。
- Output Schema。
- 权限声明。
- 风险等级。
- 幂等策略。
- 超时策略。
- 错误模型。
- Execution Record。

部署层只负责协议与运行环境适配。

---

## 10. 工程生成与执行架构

### 10.1 执行任务模型

工程生成、构建、测试和验证均应形成正式执行任务。

统一执行过程：

```text
Request
  |
  v
Authorization
  |
  v
Execution Plan
  |
  v
Resource Allocation
  |
  v
Task Execution
  |
  v
Result Collection
  |
  v
Evidence Registration
  |
  v
Execution Completion
```

每次执行必须具备稳定的 execution_id，并关联：

- actor_id。
- project_id。
- workspace_id。
- input_baseline_id。
- prototype_version。
- mapping_version。
- generator_version。
- execution_policy。
- output_artifacts。
- verification_result。

### 10.2 本地执行

Local Edition 可使用本机受控进程执行：

- 文件生成。
- 工程初始化。
- 依赖检查。
- 构建任务。
- 自动化测试。

所有命令必须由正式执行策略控制，不允许 Agent 将任意命令作为默认执行行为。

### 10.3 服务端执行

Server Edition 应将生成和构建任务交由隔离 Worker 执行。

Worker 应具备：

- 明确的输入资产。
- 独立的临时工作区。
- 受限的文件系统访问。
- 受限的网络访问。
- 资源配额与超时。
- 执行日志和退出状态。
- 输出资产校验。
- 任务清理和恢复机制。

容器、虚拟化或其他沙箱方案均为候选技术。P0 必须实现有效执行隔离，但具体实现由 PoC 确定。

### 10.4 同步与异步

轻量查询可以同步返回。

生成、构建和测试等耗时任务应支持异步执行：

- 接收任务并返回 execution_id。
- 查询任务状态。
- 获取执行结果。
- 取消可取消任务。
- 获取日志和 Evidence。
- 恢复中断任务。

不得将任务提交成功等同于任务执行成功。

---

## 11. 身份与安全部署

### 11.1 Local Edition

Local Edition 以本地用户主体为基础，支持：

- 本地用户身份。
- 本地 Agent 身份。
- 服务进程身份。
- MCP Client 身份。
- 显式 Agent Delegation。
- 本地审批与审计记录。

本地运行不代表不需要安全控制。涉及工程文件覆盖、外部命令执行和凭据读取的操作仍需风险治理。

### 11.2 Server Edition

Server Edition 增加：

- Tenant Identity。
- Organization Membership。
- Project-Level Authorization。
- Service Account。
- Remote Agent Identity。
- 集中式审批和审计。

所有访问必须关联可信租户上下文。

### 11.3 统一安全要求

两种部署形态必须共享 MLT-ARCH-012 定义的：

- Principal 类型。
- RBAC 与 ABAC 语义。
- 默认拒绝策略。
- Agent Delegation。
- 风险等级 R0—R3。
- 高风险操作审批。
- Prototype Package 完整性检查。
- Workspace 安全边界。
- Execution Guard。
- Audit Event。

---

## 12. 配置、可观测性与运维

### 12.1 配置管理

配置按以下类别管理：

| 类别 | 内容 |
|---|---|
| Application Config | 应用行为与功能开关 |
| Runtime Config | 运行时参数与资源限制 |
| Storage Config | 数据库和资产存储 |
| Security Config | 身份、权限和安全策略 |
| Execution Config | 命令、超时和执行隔离 |
| Integration Config | Agent、MCP 和外部服务 |
| Deployment Config | 本地或服务端部署参数 |

配置必须经过 Schema 校验，敏感值不得以明文写入普通配置文件或日志。

### 12.2 可观测性

统一记录：

- Application Log。
- Execution Log。
- Security Audit。
- Model Operation Event。
- Generation Event。
- Verification Event。
- Performance Metrics。

关键链路使用 execution_id、correlation_id 和 trace_context 关联。

### 12.3 备份与恢复

Local Edition：

- SQLite 数据库备份。
- 模型与 Prototype 资产备份。
- Workspace 按用户策略备份。
- 支持一致性恢复。

Server Edition：

- 数据库备份。
- 资产存储备份。
- 租户级恢复策略。
- Worker 任务状态恢复。
- 配置和凭据恢复策略。

### 12.4 升级与迁移

升级过程必须支持：

1. 当前版本识别。
2. 数据库 Schema Migration。
3. 模型 Schema 兼容性检查。
4. Prototype 版本兼容性检查。
5. 资产完整性检查。
6. 升级失败恢复。

应用升级不得静默修改已发布的 Model、Schema 或 Prototype 历史版本。

---

## 13. P0/P1 实施范围

### 13.1 P0：基础部署能力

本节 P0 表示部署架构的基础目标。MLT-IMPL-01 的首个实现阶段先验证本地模型与能力执行闭环。服务端部署、远程接入和完整生成链需在后续阶段分别验收，共享领域契约须在阶段间保持一致。

| 范围 | 要求 |
|---|---|
| 领域内核 | Local/Server 共享 |
| Local Edition | 独立本地运行 |
| Server Edition | 基础服务端部署 |
| 架构形态 | 模块化单体 |
| 本地存储 | SQLite + 文件系统 |
| 服务端存储 | PostgreSQL 候选 + 资产存储适配器 |
| MCP | Embedded 与 Remote 接入 |
| Workspace | 本地根目录限制、服务端隔离 |
| Execution | 统一任务记录与受控执行 |
| Security | 统一 Principal、Authorization、Audit |
| Recovery | 基础任务恢复与数据恢复 |
| Observability | 统一日志与执行关联 |

P0 不要求完整多区域部署、高可用集群或复杂微服务治理。

但服务端多用户访问、租户边界、Workspace 隔离和执行安全不能被推迟为可选项。

### 13.2 P1：增强部署能力

- 多组织和高级租户管理。
- OIDC/OAuth 集成。
- 分布式 Worker 调度。
- 高级执行沙箱。
- 对象存储和远程 Prototype Registry。
- 多节点部署与弹性扩展。
- 高可用和灾备。
- 集中式监控和告警。
- 远程 Workspace 生命周期管理。
- 细粒度配额和资源治理。

---

## 14. Golden Project 部署验收

以 TaskFlow 轻量级任务管理系统作为部署验证案例。

### 14.1 Local Edition 验收

1. 在本地完成 Modlattice 启动。
2. 创建并保存 TaskFlow 模型资产。
3. 完成模型验证与 Baseline 固定。
4. 加载指定 Prototype。
5. 生成 TaskFlow 工程。
6. 执行构建和自动化测试。
7. 记录 Generation、Execution 和 Evidence。
8. 修改需求并执行增量生成。
9. 验证用户修改文件不会被无条件覆盖。
10. 模拟中断并检查恢复能力。

### 14.2 Server Edition 验收

1. 创建两个独立测试租户。
2. 分别创建 TaskFlow 项目。
3. 验证用户只能访问授权项目。
4. 验证模型、Prototype 和 Evidence 的租户隔离。
5. 通过 Remote MCP 调用模型能力。
6. 提交工程生成任务。
7. 验证 Worker 的输入、输出和执行隔离。
8. 检查执行日志和审计记录。
9. 模拟执行失败并验证状态恢复。
10. 验证跨租户访问被拒绝。

### 14.3 验收状态说明

上述内容属于设计验收要求，不代表已经完成部署或实际运行测试。

实际验收必须形成测试记录、执行日志和可复核 Evidence。

---

## 15. 架构约束与待决策事项

### 15.1 必须遵守的架构约束

1. Local 与 Server 必须共享 Domain Core。
2. 部署差异通过 Adapter 实现。
3. P0 优先模块化单体，不提前微服务化。
4. Local Edition 必须支持离线核心工作流。
5. Server Edition 必须实施租户和 Workspace 隔离。
6. 服务端不可信代码执行必须具有有效隔离边界。
7. MCP 只是协议接入层，不是领域能力主体。
8. Generation、Build 和 Test 必须形成可追踪 Execution。
9. 部署形态不得改变模型、Schema、Prototype 和 Mapping 语义。
10. 具体技术选型必须经过 PoC，不得将候选方案误写为冻结决策。

### 15.2 待 PoC 决策

| 决策项 | 候选方向 | 验证重点 |
|---|---|---|
| Desktop Framework | Tauri 等 | 跨平台、进程管理、文件访问 |
| Local Core Runtime | Rust 宿主进程等 | 运行效率、接口边界 |
| Local Database | SQLite | 并发、事务、迁移 |
| Server Database | PostgreSQL | 多用户、并发与租户访问 |
| Asset Storage | 文件系统/对象存储 | 一致性、完整性、恢复 |
| Execution Isolation | 进程隔离/容器/沙箱 | 安全、性能、跨平台 |
| Task Scheduling | 进程内调度/独立 Worker | 可靠性、恢复和扩展 |
| Remote MCP | HTTP 传输方案 | 认证、会话和并发 |

---

## 16. 与后续架构规范的关系

- **MLT-ARCH-014《统一 API、CLI 与 MCP 适配架构》**：进一步定义不同接入协议如何共享 Capability 契约，以及本地和远程部署中的 API 边界。
- **MLT-ARCH-015《架构决策记录与技术 PoC 验证计划》**：将本规范及前序架构文档中的候选技术、待决策事项和风险转化为正式 ADR 与 PoC 验证任务。

本规范定义部署结构和边界，不替代接口规范与技术选型验证。

---

## 17. 架构结论

Modlattice 采用统一领域核心与多部署适配架构。

Local Edition 以本地独立运行、离线核心能力和个人工程工作流为目标；Server Edition 以组织协作、集中资产管理、租户隔离和受控远程执行为目标。

两者共享同一套模型语义、Schema、Capability、Prototype、Mapping、Generation 和 Traceability 体系。

**最终架构方向：Shared Domain Core + Deployment Adapter + Local-First + Modular Monolith + Isolated Execution。**
