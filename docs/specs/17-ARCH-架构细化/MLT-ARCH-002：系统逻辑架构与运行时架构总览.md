# MLT-ARCH-002：系统逻辑架构与运行时架构总览

- 产品：Modlattice
- 系列：Architecture Refinement
- 文档编号：MLT-ARCH-002
- 版本：1.0.0
- 状态：Draft
- 上游规范：MLT-ARCH-001
- 基线：Specification Baseline 1.0

---

## 1. 设计目标

本规范定义 Modlattice 的系统逻辑架构、核心组件、运行时结构和组件协作关系。

架构必须支持以下完整过程：

`Requirement → Requirement Model → Domain Model → Software Model → Implementation Model → Prototype → Project Instance`

其中 Prototype 是工程实例化所依赖的独立原型资产，不属于五层模型体系。

系统架构需要解决五个核心问题：

1. 用户、Agent 和自动化系统如何访问 Modlattice。
2. 正式领域能力如何被统一执行。
3. 模型如何创建、验证、存储和转换。
4. Prototype 如何参与工程生成。
5. 生成后的 Project 如何持续演进。

## 2. 总体架构

Modlattice 采用分层、模块化单体和端口适配器相结合的架构方向。

### 2.1 逻辑架构图

```mermaid
flowchart TB
    subgraph EXP["Experience Layer"]
        UI["Desktop Workbench"]
        CLI["CLI"]
        HTTP["HTTP API"]
        MCP["MCP Adapter"]
    end

    subgraph APP["Application Layer"]
        REQAPP["Requirement Services"]
        MODELAPP["Model Services"]
        PROTOAPP["Prototype Services"]
        GENAPP["Generation Services"]
        PROJAPP["Project Services"]
        CAP["Capability Registry"]
        EXECUTOR["Capability Executor"]
        WF["Workflow Orchestrator"]
        AP["Application Ports"]
    end

    subgraph DOMAIN["Domain Layer"]
        REQ["Requirement"]
        MODEL["Model"]
        SCHEMA["Schema"]
        MAP["Mapping"]
        VALID["Validation"]
        PROTO["Prototype"]
        GEN["Generation"]
        PROJ["Project"]
        VERIFY["Verification"]
        GOV["Governance / Audit"]
        DP["Domain Ports"]
    end

    subgraph INFRA["Infrastructure Layer"]
        DB["Database Adapter"]
        FS["File System Adapter"]
        EXEC["Execution Sandbox"]
        BUILD["Build / Test Adapter"]
        EVENT["Event Infrastructure"]
    end

    UI --> APP
    CLI --> APP
    HTTP --> APP
    MCP --> CAP
    CAP --> AP
    EXECUTOR --> REQAPP
    EXECUTOR --> MODELAPP
    EXECUTOR --> PROTOAPP
    EXECUTOR --> GENAPP
    EXECUTOR --> PROJAPP
    WF --> EXECUTOR

    APP --> DOMAIN
    INFRA -. implements .-> DP
    INFRA -. implements .-> AP
```

该图表示源码依赖方向。领域与应用定义所需端口，基础设施适配器实现这些端口。运行时由组合入口注入适配器，调用通过端口完成。节点可以部署在同一进程。图中的分组箭头表示组内组件依赖对应层的公开契约。

### 2.2 系统架构原则

- 外部入口统一进入应用层。
- 应用层负责用例组织，不重新实现领域规则。
- 领域层拥有核心业务语义和不变量。
- Infrastructure 实现领域和应用所需的技术端口。
- Agent 通过 Capability Registry 访问能力。
- MCP Adapter 只负责协议转换和调用转发。
- Generator 不能绕过模型验证和 Prototype 约束。

## 3. 系统组件划分

### 3.1 Experience Components

| 组件 | 职责 |
|---|---|
| Desktop Workbench | 用户主要工作入口 |
| Requirement Workspace | 需求文档导入与管理 |
| Model Workspace | 模型浏览、编辑与验证 |
| Prototype Workspace | 原型发现、管理和配置 |
| Project Workspace | 工程生成与演进 |
| CLI | 命令行自动化入口 |
| HTTP API Adapter | 外部系统集成入口 |
| MCP Adapter | Agent 标准协议入口 |

这些组件只负责交互、参数接收、展示和请求适配。

### 3.2 Application Components

| 组件 | 职责 |
|---|---|
| Requirement Application | 需求导入、解析、澄清和需求建模用例 |
| Model Application | 模型创建、读取、修改和版本管理用例 |
| Schema Application | Schema 注册、发现和解析用例 |
| Mapping Application | 模型映射和转换用例 |
| Validation Application | 模型验证用例 |
| Prototype Application | Prototype 注册、选择和验证用例 |
| Generation Application | 工程生成计划与执行用例 |
| Project Application | 工程创建、差异分析和同步用例 |
| Verification Application | 构建、测试和交付验证用例 |
| Capability Registry | 可调用能力的登记、发现和授权 |
| Workflow Orchestrator | 多步骤任务编排和状态推进 |

应用服务是所有外部入口共享的业务用例执行入口。

### 3.3 Domain Components

领域模块按照 MLT-12-02 定义的领域边界组织。

| 领域模块 | 核心职责 |
|---|---|
| Requirement | 需求身份、属性、状态和追踪 |
| Model | 模型身份、实例和关系 |
| Schema | 元模型、类型和约束定义 |
| Mapping | 模型间语义转换 |
| Validation | 模型结构和语义检查 |
| Prototype | 工程原型资产及其生命周期 |
| Generation | 工程生成计划、执行和结果 |
| Project | 工程实例及生命周期 |
| Verification | 工程质量和交付验证 |
| Agent | Agent 身份、配置和执行上下文 |
| Workflow | 任务流程和状态 |
| Governance | 权限、策略和治理规则 |
| Audit | 操作与执行审计 |
| Integration | 外部系统和协议集成 |

领域模块不应因为运行时划分而被重复建模。

### 3.4 领域模块与运行时对应

§3.3 的 14 个模块是领域职责划分。运行时组件可协调多个模块，模块也可由多个组件使用。

| 领域模块 | 主要运行时或应用组件 |
|---|---|
| Requirement | Requirement Runtime / Application |
| Model、Schema、Validation | Model Runtime、Schema Runtime、Validation Runtime |
| Mapping、Prototype、Generation | Mapping Runtime、Prototype Runtime、Generator Runtime |
| Project、Verification | Project Runtime、Verification Runtime |
| Agent、Workflow | Agent Runtime、Workflow Orchestrator |
| Governance、Audit、Integration | 对应领域服务与适配组件，见 MLT-12-02 |

部署单元与代码模块可按实施阶段组合。依赖检查以模块公开契约为边界。

## 4. 核心运行时架构

### 4.1 Runtime 总览

```mermaid
flowchart TB
    subgraph CORE["Modlattice Core Runtime"]
        MR["Model Runtime"]
        SR["Schema Runtime"]
        RR["Requirement Runtime"]
        VR["Validation Runtime"]
        MAPR["Mapping Runtime"]
        PR["Prototype Runtime"]
        GR["Generator Runtime"]
        PJR["Project Runtime"]
        VFR["Verification Runtime"]
    end

    subgraph ORCH["Orchestration Runtime"]
        AR["Agent Runtime"]
        WR["Workflow Runtime"]
        CG["Capability Gateway"]
        MG["MCP Gateway"]
    end

    subgraph STORAGE["Asset & Persistence"]
        MS["Model Repository"]
        PS["Prototype Repository"]
        JS["Project Workspace"]
        ER["Execution Records"]
    end

    AR --> WR
    AR --> CG
    MG --> CG
    CG --> RR
    CG --> MR
    CG --> VR
    WR --> PR
    WR --> GR
    MR --> SR
    MR --> MS
    PR --> PS
    GR --> MAPR
    GR --> JS
    PJR --> JS
    VFR --> ER
```

### 4.2 Model Runtime

负责模型运行时操作：

- 模型实例加载。
- Schema 解析。
- 类型检查。
- 模型引用解析。
- 模型结构变更。
- 模型序列化。
- 模型关系查询。

Model Runtime 是模型数据的正式执行环境。

### 4.3 Requirement Runtime

负责需求资产的处理：

- 文档导入。
- 需求提取结果管理。
- 需求原子化。
- 需求分类。
- 需求关系维护。
- 需求模型生成准备。
- 需求与模型关联。

大语言模型负责辅助理解，Requirement Runtime 负责正式需求资产管理。

### 4.4 Validation Runtime

负责：

- Schema Validation。
- Structural Validation。
- Semantic Validation。
- Reference Validation。
- Cross-model Validation。
- Validation Report。

验证结果必须与被验证资产的版本关联。

### 4.5 Prototype Runtime

负责：

- Prototype Manifest 加载。
- Prototype 版本解析。
- 依赖检查。
- 兼容性检查。
- 模板资产索引。
- Mapping 规则发现。
- Prototype 完整性验证。

### 4.6 Generator Runtime

负责：

- Generation Plan 创建。
- 输入模型解析。
- Mapping 执行。
- Template 渲染。
- 文件生成。
- 生成冲突检测。
- Generation Result 记录。

Generator 必须是可独立测试的核心运行时，不得把全部生成逻辑放入 Agent Prompt。

### 4.7 Project Runtime

负责：

- Project Instance 创建。
- 工程目录管理。
- 工程资产索引。
- 模型与文件关联。
- 文件差异分析。
- 增量同步。
- 项目状态管理。

### 4.8 Verification Runtime

负责调用外部工程工具完成：

- 工程结构检查。
- 依赖解析。
- 编译构建。
- 自动化测试。
- 静态质量检查。
- 结果收集。

实际构建和测试必须在受控执行环境中进行。

## 5. Agent 与 MCP 架构位置

### 5.1 职责划分

Agent Runtime 负责智能任务执行。

Capability Registry 负责正式领域能力登记与发现。

MCP Gateway 负责 MCP 协议接入。

Domain Runtime 负责业务规则和资产操作。

调用关系：

```mermaid
flowchart LR
    AGENT["AI Agent"]
    MCP["MCP Client"]
    GATEWAY["MCP Gateway"]
    CAP["Capability Registry"]
    APP["Application Services"]
    DOMAIN["Domain Runtime"]

    AGENT --> MCP
    MCP --> GATEWAY
    GATEWAY --> CAP
    CAP --> APP
    APP --> DOMAIN
```

### 5.2 强制约束

1. MCP Tool 不能直接访问数据库。
2. MCP Tool 不能直接修改模型文件。
3. Agent 不持有绕过授权机制的领域写入能力。
4. 所有修改操作必须通过应用服务。
5. 重要操作必须记录调用主体、输入、输出和执行结果。
6. 高风险操作可以要求人工审批。
7. MCP 协议层不应承担领域状态管理职责。

### 5.3 Agent 与确定性执行的边界

Agent 适合处理：

- 自然语言理解。
- 需求分类。
- 语义分析。
- 建模建议。
- 冲突解释。
- Prototype 推荐。
- 执行结果解释。

确定性运行时负责：

- Schema 校验。
- 类型检查。
- 引用完整性检查。
- 版本控制。
- Mapping 执行。
- 文件生成。
- 差异计算。
- 构建和测试结果收集。

不能把可确定执行的任务全部交给 LLM。

## 6. 核心执行流程

### 6.1 需求到模型

```mermaid
sequenceDiagram
    participant U as User
    participant R as Requirement Service
    participant A as Agent Runtime
    participant C as Capability Registry
    participant M as Model Runtime
    participant V as Validation Runtime

    U->>R: 导入需求文档
    R->>A: 创建需求理解任务
    A->>A: 分析需求和歧义
    A->>U: 提交澄清事项
    U->>A: 确认决策
    A->>C: 请求模型创建能力
    C->>M: 调用 Model Application
    M->>V: 验证模型
    V-->>M: 返回验证结果
    M-->>A: 返回模型资产
    A-->>U: 展示建模结果
```

模型创建后必须保留需求来源及其追踪关系。

### 6.2 模型到工程

```mermaid
sequenceDiagram
    participant U as User
    participant A as Agent Runtime
    participant V as Validation Runtime
    participant P as Prototype Runtime
    participant G as Generator Runtime
    participant W as Project Workspace
    participant Q as Verification Runtime

    U->>A: 请求工程生成
    A->>V: 检查模型基线
    V-->>A: 返回验证结果
    A->>P: 查询适配 Prototype
    P-->>A: 返回候选原型
    A->>U: 确认 Prototype 与配置
    U->>A: 确认生成
    A->>G: 创建 Generation Plan
    G->>P: 加载模板与 Mapping
    G->>W: 生成工程文件
    G-->>A: 返回 Generation Result
    A->>Q: 请求工程验证
    Q-->>A: 返回构建和测试结果
    A-->>U: 展示交付结果
```

任何验证失败都必须阻止不符合策略的后续操作，或进入明确标记的异常处理流程。

## 7. 统一执行上下文

所有应用服务和 Runtime 应支持统一执行上下文。

建议逻辑字段：

| 字段 | 说明 |
|---|---|
| execution_id | 本次执行标识 |
| correlation_id | 跨组件关联标识 |
| actor_id | 当前操作主体 |
| actor_type | User、Agent、System |
| tenant_id | 租户标识，可选 |
| project_id | 项目标识，可选 |
| workspace_id | 工作区标识，可选 |
| workflow_id | 工作流标识，可选 |
| permission_context | 授权上下文 |
| trace_context | 分布式或内部追踪信息 |
| timestamp | 执行时间 |

上下文必须由受信任的执行入口创建或验证，不允许调用方任意伪造授权信息。

## 8. 数据与资产存储架构

逻辑上区分三类存储。

### 8.1 Structured Data Store

保存：

- Requirement Metadata。
- Model Metadata。
- Schema Metadata。
- Version 和 Baseline。
- Mapping Metadata。
- Prototype Metadata。
- Generation Metadata。
- Project Metadata。
- Audit Records。

### 8.2 Asset File Store

保存：

- 原始需求文档。
- 模型表达文件。
- Schema 文件。
- Prototype Manifest。
- Template Assets。
- Mapping Definitions。
- 工程生成文件。
- 验证报告。

### 8.3 Execution Workspace

用于执行：

- Agent Workflow。
- Generation Task。
- Build。
- Test。
- External Process。
- Sandboxed Commands。

数据库和文件系统之间必须维护一致的资产引用与完整性机制。

首期可以采用 SQLite + 文件系统实现本地存储，但具体事务协调、文件原子写入和恢复机制在后续存储架构中细化。

## 9. 部署形态

### 9.1 Local Edition

逻辑组件运行在本地环境：

- Desktop Workbench。
- Local Application Runtime。
- Model Runtime。
- Agent Runtime。
- MCP Server。
- SQLite。
- Asset File Store。
- Execution Sandbox。

核心功能不得依赖必须联网的远程平台服务。

### 9.2 Server Edition

允许将以下能力部署为共享服务：

- API Gateway。
- Application Runtime。
- Model Repository。
- Agent Runtime。
- Prototype Registry。
- Generation Workers。
- Project Storage。
- Identity and Governance。

服务端部署不改变领域语义和应用服务契约。

## 10. 模块化单体实施约束

首期采用模块化单体方向，但必须保证：

1. 领域模块有独立代码边界。
2. 模块之间通过公开接口交互。
3. 禁止随意访问其他模块的内部存储。
4. 共享类型必须放在明确的公共契约层。
5. Runtime 不得形成循环依赖。
6. 外部适配器不得直接调用基础设施实现细节。
7. 可独立测试的组件必须具备明确测试入口。
8. 后续可以按部署和负载需要拆分服务。

逻辑组件不等于独立微服务。

## 11. 可观测性与执行记录

关键执行操作必须具有统一可观测性。

记录至少包括：

- 执行标识。
- 操作主体。
- 能力名称。
- 输入资产及版本。
- 输出资产及版本。
- 开始和结束时间。
- 执行状态。
- 错误分类。
- 资源消耗。
- 关联工作流。
- 审计引用。

Agent 调用、模型修改、Prototype 选择、工程生成和工程验证必须能够串联追踪。

## 12. 关键错误处理原则

系统应区分：

- Validation Error：输入资产不符合规则。
- Authorization Error：调用主体无权执行。
- Capability Error：能力不存在或不可用。
- Runtime Error：运行时执行失败。
- Mapping Error：映射规则无法执行。
- Generation Conflict：生成结果与现有工程冲突。
- Infrastructure Error：数据库、文件系统或外部工具异常。
- Verification Failure：构建或测试未通过。

错误不得仅以自然语言文本返回，必须具有稳定错误标识和结构化上下文。

## 13. 架构验收标准

- [ ] 系统分层和依赖方向明确。
- [ ] 14 个领域模块具有清晰职责。
- [ ] Application Services 是统一用例执行入口。
- [ ] Model Runtime 与 Schema Runtime 职责明确。
- [ ] Agent Runtime 不直接承担领域数据管理。
- [ ] MCP Gateway 不直接访问数据库。
- [ ] Prototype Runtime 与 Generator Runtime 职责分离。
- [ ] Project Runtime 管理生成后的工程资产。
- [ ] Verification Runtime 能调用外部工程工具。
- [ ] 所有关键执行拥有统一关联标识。
- [ ] 本地部署能够覆盖核心闭环。
- [ ] 模块化单体具备明确的依赖约束。
- [ ] 能够支撑 TaskFlow Golden Project 端到端验证。

## 14. 后续架构依赖

| 后续文档 | 本文提供的基础 |
|---|---|
| MLT-ARCH-003 | Domain Layer 与 Model Runtime 总体职责 |
| MLT-ARCH-004 | Model Runtime 与 Schema Runtime 边界 |
| MLT-ARCH-005 | Structured Data Store 与 Asset File Store |
| MLT-ARCH-006 | Application Services 与 Capability Registry |
| MLT-ARCH-007 | Agent Runtime、MCP Gateway 与 Workflow |
| MLT-ARCH-008 | Prototype Runtime |
| MLT-ARCH-009 | Mapping Runtime 与 Generator Runtime |
| MLT-ARCH-010 | Project Runtime |
| MLT-ARCH-011 | Execution Context 与 Traceability |
| MLT-ARCH-012 | 身份、授权、审计和安全执行 |
| MLT-ARCH-013 | Local Edition 与 Server Edition |
| MLT-ARCH-014 | API、CLI 和 MCP Adapter |

---

**架构结论：** Modlattice 采用模块化单体作为首期架构方向，以统一领域内核和应用服务为核心，通过 Agent Runtime 与 MCP Gateway 提供智能化能力访问，通过 Prototype Runtime 和 Generator Runtime 实现模型到真实工程的确定性转化。
