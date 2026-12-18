# MLT-BASE-05 Modlattice 跨规范一致性复核报告

- **文档编号**：MLT-BASE-05
- **文档名称**：Modlattice 跨规范一致性复核报告
- **所属体系**：Modlattice Specification Baseline
- **版本**：1.0.0
- **状态**：复核报告
- **复核范围**：MLT-01 至 MLT-15、MLT-BASE-01 至 MLT-BASE-04

---

## 1. 复核目的

本报告对 Modlattice 现有规范体系进行跨文档一致性检查，验证：

1. 产品使命与核心工作流是否一致。
2. 领域本体与统一模型体系是否一致。
3. 需求理解与模型工程是否形成连续流程。
4. Agent、MCP 与 Modlattice 的职责是否清晰。
5. 模型验证、Prototype 和工程生成是否形成完整约束链。
6. Project 生命周期是否支持持续演进。
7. API、CLI、MCP 是否映射至同一领域能力。
8. 安全、权限和审计是否覆盖关键操作。
9. 测试体系是否能够验证产品核心价值。
10. 所有关键能力是否具备可实现、可验证的规范依据。

本报告区分规范已定义、逻辑一致性已复核和实际工程已验证三种状态。

## 2. 复核范围

| 系列 | 复核主题 | 重点检查 |
|---|---|---|
| MLT-01 | 产品定位 | 产品使命和边界 |
| MLT-02 | 产品需求 | 用户工作流和验收 |
| MLT-03 | 领域本体 | 核心概念和对象 |
| MLT-04 | 统一模型 | 模型层次和元模型 |
| MLT-05 | 需求建模 | 需求解析与澄清 |
| MLT-06 | Agent 与 MCP | Agent 执行和能力访问 |
| MLT-07 | 模型验证 | 结构、语义和转换 |
| MLT-08 | Prototype | 原型和工程生成 |
| MLT-09 | Project | 生命周期和增量演进 |
| MLT-10 | 交互设计 | 工作台和模型编辑 |
| MLT-11 | 安全治理 | 身份、权限和审计 |
| MLT-12 | 系统架构 | 模块和运行架构 |
| MLT-13 | 技术实现 | 技术栈和实现约束 |
| MLT-14 | 接口体系 | API、CLI、MCP 和扩展 |
| MLT-15 | 质量交付 | 测试、质量和发布 |
| BASE-01 | 一致性治理 | 早期整改项 |
| BASE-02 | 术语注册 | 领域术语权威定义 |
| BASE-03 | 能力映射 | 领域能力和接口映射 |
| BASE-04 | Golden Project | 端到端验证案例 |

## 3. 产品使命一致性复核

### 3.1 正式产品定位

Modlattice 定位为：

**AI-Native Model-Driven Software Engineering Platform**

中文定位：

**AI 原生模型驱动软件工程平台**

核心使命：

将自然语言需求转化为结构化、可验证、可追踪的软件模型，并通过正式的软件工程 Prototype 将模型实例化为可运行、可测试、可维护的软件工程。

### 3.2 核心工作流

```text
Requirement
    |
    v
Requirement Understanding
    |
    v
Requirement Model
    |
    v
Domain Model
    |
    v
Software Model
    |
    v
Implementation Model
    |
    v
Prototype Binding
    |
    v
Project Generation
    |
    v
Engineering Verification
    |
    v
Project Evolution
```

### 3.3 复核结论

<badge color="success">逻辑一致</badge>

MLT-01、MLT-02、MLT-04、MLT-05、MLT-08 和 MLT-09 的核心职责能够构成完整产品工作流。

需要特别保持以下区分：

- Requirement 是需求资产。
- Requirement Model 是需求的结构化模型表达。
- Prototype 是工程原型资产。
- Project Instance 是模型体系中的第五层。
- Generation 是一次工程生成活动。
- Project 是生成后持续演进的工程资产。

不得将 Prototype 作为第五层模型，也不得将 Generation 和 Project 混为同一个对象。

## 4. 领域本体一致性复核

### 4.1 核心对象分组

| 对象域 | 核心对象 |
|---|---|
| Requirement | Requirement、Requirement Source、Requirement Baseline |
| Model | Model、Model Element、Model Relationship、Model Revision、Model Baseline |
| Schema | Schema、Type Definition、Constraint |
| Mapping | Model Mapping、Prototype Mapping |
| Validation | Validation Rule、Validation Result、Validation Issue |
| Prototype | Prototype、Manifest、Prototype Version |
| Generation | Generation Plan、Generation、Generation Artifact |
| Project | Project、Project Artifact、Project Baseline |
| Verification | Verification Plan、Verification、Verification Evidence |
| Agent | Agent、Agent Task、Agent Execution |
| Workflow | Workflow Definition、Workflow Instance |
| Governance | Identity、Permission、Policy、Approval |
| Audit | Audit Event、Security Incident |

### 4.2 必须维持的语义边界

| 概念 A | 概念 B | 区别 |
|---|---|---|
| Requirement | Requirement Model | 原始需求与结构化表达 |
| Model | Schema | 模型实例与模型约束定义 |
| Model Mapping | Prototype Mapping | 模型间转换与模型到工程映射 |
| Validation | Verification | 模型正确性与工程结果符合性 |
| Prototype | Template | 完整工程原型资产与模板文件 |
| Generation | Project | 生成活动与持续存在的工程资产 |
| Revision | Version | 变更记录与发布版本 |
| Version | Baseline | 版本标识与正式冻结快照 |
| Agent | MCP Tool | 执行主体与被调用能力 |
| Workflow | Execution | 流程定义与一次实际执行 |

### 4.3 复核结论

<badge color="success">核心语义一致</badge>

BASE-02 已建立统一术语注册表。

后续代码实现应以 DOM 编号为领域语义依据，不应由数据库表名、API 路径或 Rust 类型名称反向决定领域本体。

## 5. 统一模型体系复核

### 5.1 五层模型

| 层级 | 名称 | 核心内容 |
|---|---|---|
| L1 | Requirement Model | 需求及验收条件 |
| L2 | Domain Model | 业务概念、规则和关系 |
| L3 | Software Model | 软件模块、服务和接口 |
| L4 | Implementation Model | 技术结构、部署和工程映射 |
| L5 | Project Instance | 实际工程项目实例 |

### 5.2 复核关系

```text
Requirement
    |
    v
Requirement Model
    |
    v
Domain Model
    |
    v
Software Model
    |
    v
Implementation Model
    |
    +-------- Prototype
    |              |
    v              v
        Generation
             |
             v
       Project Instance
```

Prototype 为工程实例化提供模板、技术约束和映射规则，不是模型层次。

### 5.3 复核结论

<badge color="success">结构一致</badge>

必须避免两个实现误区：

1. 将所有模型层次压缩成一个无类型 JSON 文档。
2. 将模型转换简化为普通代码模板替换。

首期采用 JSON 作为模型序列化表达，不意味着取消元模型、Schema、类型系统和语义验证。

## 6. Requirement 到 Model 的一致性复核

### 6.1 流程检查

| 阶段 | 输入 | 输出 | 对应规范 |
|---|---|---|---|
| 来源导入 | 文档、文本 | Requirement Source | MLT-05-01 |
| 需求识别 | Requirement Source | Atomic Requirement | MLT-05-02 |
| 需求规格化 | Atomic Requirement | Structured Requirement | MLT-05-03 |
| 完整性分析 | Structured Requirement | Analysis Report | MLT-05-04 |
| 需求澄清 | Ambiguity | Clarification Record | MLT-05-05 |
| 基线建立 | Confirmed Requirement | Requirement Baseline | MLT-05-06 |
| 建模准备 | Requirement Baseline | Modeling Input | MLT-05-07 |

### 6.2 关键约束

- 原始文档必须保留。
- 每项原子需求必须具有稳定身份。
- 需求推断必须与用户确认结果区分。
- 需求变更必须支持影响分析。
- 需求到模型的转换必须保留追踪关系。

### 6.3 复核结论

<badge color="success">流程一致</badge>

需求理解不能被简化为一次 LLM 文本摘要操作。

Agent 必须生成正式结构化资产，并通过应用服务提交和验证。

## 7. Agent、MCP 与 Modlattice 职责复核

### 7.1 职责矩阵

| 主体 | 正式职责 | 不承担的职责 |
|---|---|---|
| Agent | 理解需求、规划、决策协调、工具调用 | 取代领域权威和持久化规则 |
| MCP | 标准化能力访问协议 | 充当独立业务系统 |
| Modlattice | 领域规则、资产管理、验证、生成治理 | 依赖 Prompt 直接生成任意工程 |
| Prototype | 提供工程原型和映射 | 取代模型语义 |
| Generator | 执行受约束的工程生成 | 自行决定未定义业务规则 |

### 7.2 复核结论

<badge color="success">职责一致</badge>

Agent 应当是 Modlattice 的智能操作主体，但不是 Modlattice 的领域权威。

MCP 是 Agent 的标准化访问方式，不是 Modlattice 产品主体。

### 7.3 重要约束

MCP Tool 应具备：

- 稳定名称。
- 明确输入 Schema。
- 明确输出 Schema。
- Capability ID。
- 权限要求。
- 风险等级。
- 审计要求。
- 超时和取消策略。

Tool 的成功响应不能仅依赖自然语言描述，必须提供结构化结果。

## 8. Model Validation 与 Generation 一致性复核

### 8.1 核心约束链

```text
Model
  |
  v
Schema Validation
  |
  v
Semantic Validation
  |
  v
Mapping Validation
  |
  v
Prototype Validation
  |
  v
Generation Readiness
  |
  v
Generation
```

### 8.2 复核要求

- Schema Validation 检查结构。
- Semantic Validation 检查语义。
- Mapping Validation 检查转换和映射完整性。
- Prototype Validation 检查原型资产。
- Generation Readiness 检查生成前置条件。
- Generation 执行必须记录输入资产版本。
- Generation Result 必须具有可追踪输出。

### 8.3 Validation 与 Verification

| 维度 | Validation | Verification |
|---|---|---|
| 检查对象 | Model、Schema、Mapping | Project、Build、Test |
| 核心问题 | 模型是否符合规则 | 工程是否满足规定要求 |
| 典型结果 | Validation Report | Verification Report |
| 主要阶段 | 生成前及模型变更后 | 工程生成后及交付前 |

### 8.4 复核结论

<badge color="success">逻辑一致</badge>

生成器不得跳过模型验证，也不得把生成成功等同于工程交付成功。

## 9. Prototype 与 Project 一致性复核

### 9.1 Prototype 资产要求

正式 Prototype 至少包括：

- Prototype Identity。
- Manifest。
- Version。
- Compatibility。
- Mapping。
- Template Assets。
- Generation Rules。
- Verification Rules。

### 9.2 Project 资产要求

正式 Project 至少需要关联：

- Project Identity。
- Model Baseline。
- Prototype Version。
- Generation Records。
- Project Artifacts。
- Verification Evidence。
- Project Baseline。

### 9.3 增量演进约束

```text
Model Revision
     |
     v
Impact Analysis
     |
     v
Mapping Resolution
     |
     v
Generation Diff
     |
     v
Conflict Detection
     |
     v
Incremental Synchronization
     |
     v
Regression Verification
     |
     v
New Project Baseline
```

### 9.4 复核结论

<badge color="success">逻辑一致</badge>

增量生成必须区分：

- 自动生成文件。
- 用户人工维护文件。
- 用户修改过的生成文件。
- 模板基础设施文件。

不能简单采用全量覆盖策略。

## 10. API、CLI、MCP 一致性复核

### 10.1 统一架构

```text
        External Application
                |
                v
               API
                |
                v
User / Script -> CLI
                |
                v
Agent --------> MCP
                |
                v
        Application Services
                |
                v
          Domain Services
                |
                v
           Repositories
```

### 10.2 统一能力原则

- API 是稳定领域访问接口。
- CLI 是用户和自动化操作接口。
- MCP 是 Agent 能力访问接口。
- 三者复用同一应用服务。
- 三者共享领域错误语义。
- 三者共享授权和审计策略。

### 10.3 复核发现

BASE-03 已建立主要领域能力映射，但当前映射仍然属于逻辑设计层面。

需要在实施阶段补充：

1. 完整 API Schema。
2. 完整 MCP Tool Input/Output Schema。
3. CLI 参数和退出码规范。
4. 领域错误码注册表。
5. 能力 ID 与接口契约的自动校验机制。

这些属于详细契约实现，不构成当前产品定位和架构本体的冲突。

## 11. 安全与治理一致性复核

### 11.1 核心安全链

```text
Identity
   |
   v
Authentication
   |
   v
Authorization
   |
   v
Policy Evaluation
   |
   v
Risk Assessment
   |
   v
Approval (when required)
   |
   v
Execution
   |
   v
Audit
```

### 11.2 重点风险

| 风险 | 必须采用的控制 |
|---|---|
| Agent 越权 | Agent Identity 与 Capability Authorization |
| MCP Tool 滥用 | Tool Permission 与风险分级 |
| 文件系统越权 | Workspace Boundary 与 Path Validation |
| 命令执行风险 | Sandbox 与执行策略 |
| 敏感数据泄漏 | 数据分类与脱敏 |
| 工程覆盖 | Generation Diff 与审批 |
| 第三方扩展风险 | 来源验证与权限隔离 |
| 审计缺失 | 不可静默绕过的审计记录 |

### 11.3 复核结论

<badge color="success">原则一致</badge>

正式实施必须将 MLT-11 的治理要求落实到具体 Application Service、MCP Gateway 和工程执行环境。

仅在 API 层增加认证，不足以构成完整安全体系。

## 12. Golden Project 一致性复核

### 12.1 覆盖情况

| 能力 | Golden Project 覆盖 |
|---|---|
| 需求导入 | 是 |
| 需求解析 | 是 |
| 需求澄清 | 是 |
| 需求基线 | 是 |
| Domain Model | 是 |
| Software Model | 是 |
| Implementation Model | 是 |
| Schema Validation | 是 |
| Prototype Discovery | 是 |
| Prototype Validation | 是 |
| Generation Planning | 是 |
| Project Generation | 是 |
| Build | 是 |
| Test | 是 |
| Verification | 是 |
| Project Baseline | 是 |
| Incremental Evolution | 是 |
| Requirement Traceability | 是 |

### 12.2 发现的验证边界

TaskFlow 当前属于规范定义的 Golden Project，不是已经运行并验收通过的软件工程。

因此：

- 不得报告虚构的构建成功率。
- 不得报告虚构的测试通过率。
- 不得将设计覆盖率当作实际能力覆盖率。
- 不得将模拟 Agent Tool 调用当作正式 MCP 集成测试。

### 12.3 复核结论

<badge color="warning">案例定义完成，实际验证待实施</badge>

Golden Project 已具备实施和验收所需的业务输入、模型基线、Prototype 约束及测试目标。

## 13. 跨规范问题清单

本次复核将问题划分为三类。

### 13.1 P0：实施前必须明确

| 编号 | 问题 | 处理要求 |
|---|---|---|
| CONS-001 | Capability ID 与接口契约尚未形成机器可验证注册表 | 建立统一 Capability Registry |
| CONS-002 | API、CLI、MCP 的完整错误语义尚未形成统一注册表 | 建立 Error Catalog |
| CONS-003 | Golden Project 尚未实际执行 | 完成端到端运行验证 |
| CONS-004 | 模型到工程文件的追踪粒度尚未完全确定 | 建立 Artifact Traceability |
| CONS-005 | 生成与人工修改冲突规则尚未全部固化 | 建立 Conflict Resolution Policy |
| CONS-006 | Generation、Workflow、Agent Execution 状态尚需统一关联 | 建立 Execution Correlation Model |

### 13.2 P1：实现阶段必须完成

| 编号 | 问题 | 处理要求 |
|---|---|---|
| CONS-007 | 本地版与服务端版能力边界 | 建立部署能力矩阵 |
| CONS-008 | 第三方 MCP Server 信任模型 | 建立集成信任策略 |
| CONS-009 | 多技术栈 Prototype 兼容性 | 建立兼容性测试矩阵 |
| CONS-010 | Agent Golden Task 数据集 | 建立可重复评估集 |
| CONS-011 | 模型和工程版本关系 | 建立统一版本视图 |
| CONS-012 | 性能基准 | 建立基准测试 |

### 13.3 P2：持续优化

| 编号 | 问题 | 处理要求 |
|---|---|---|
| CONS-013 | Agent 质量指标校准 | 基于实际使用数据迭代 |
| CONS-014 | 真实项目交付质量指标 | 建立质量反馈机制 |
| CONS-015 | Prototype 生态治理 | 建立扩展认证机制 |
| CONS-016 | 跨项目模型复用 | 建立共享模型资产机制 |

---

## 14. 基线一致性判定

### 14.1 逻辑一致性

| 复核维度 | 判定 |
|---|---|
| 产品定位 | 通过 |
| 领域本体 | 通过 |
| 统一模型体系 | 通过 |
| 需求建模流程 | 通过 |
| Agent 与 MCP 边界 | 通过 |
| 验证与生成关系 | 通过 |
| Prototype 资产体系 | 通过 |
| Project 生命周期 | 通过 |
| API、CLI、MCP 分层 | 通过 |
| 安全与治理原则 | 通过 |
| 测试与交付原则 | 通过 |
| Golden Project 设计 | 通过 |

### 14.2 工程验证状态

| 验证项目 | 状态 |
|---|---|
| 规范文档覆盖 | 已完成主要系列 |
| 术语一致性 | 已建立基线 |
| 能力映射 | 已建立逻辑矩阵 |
| API 契约完整性 | 待详细实现 |
| MCP 契约完整性 | 待详细实现 |
| CLI 契约完整性 | 待详细实现 |
| Golden Project 实际运行 | 待实施 |
| 工程增量生成 | 待实施 |
| 自动化质量门禁 | 待实施 |

### 14.3 最终判定

**Modlattice 规范体系在核心产品定位、领域本体、模型体系、Agent/MCP 职责和工程生成主链方面具备一致的设计基础。**

但当前状态只能判定为：

**Specification Design Baseline Ready for Implementation**

不能判定为：

- Production Ready。
- Implementation Complete。
- Golden Project Verified。
- Release Certified。

---

## 15. 冻结前必须遵守的实施约束

1. 不得改变五层模型体系的基本定义，除非经过正式架构变更。
2. 不得将 Prototype 合并进模型层次。
3. 不得让 MCP 成为独立于领域服务的业务实现。
4. 不得绕过模型验证直接正式生成工程。
5. 不得将生成成功等同于工程验证通过。
6. 不得静默覆盖人工维护的工程内容。
7. 不得丢失需求到工程资产的追踪关系。
8. 不得将 LLM 推断当作用户确认。
9. 不得将规范设计状态报告为实际实现状态。
10. 所有正式实现必须遵守对应规范和基线变更流程。

---

## 16. 设计决策

| 编号 | 决策 |
|---|---|
| BASE-05-D01 | 以 MLT-BASE-02 作为统一领域术语依据。 |
| BASE-05-D02 | 以 MLT-04 定义的五层体系作为统一模型依据。 |
| BASE-05-D03 | 以 MLT-BASE-03 作为领域能力与接口映射依据。 |
| BASE-05-D04 | 以 MLT-BASE-04 作为端到端 Golden Project 依据。 |
| BASE-05-D05 | 规范逻辑一致性与实际工程验证状态必须分开管理。 |
| BASE-05-D06 | CONS-001 至 CONS-006 纳入冻结前整改清单。 |
| BASE-05-D07 | CONS-007 至 CONS-012 纳入实施阶段整改清单。 |
| BASE-05-D08 | CONS-013 至 CONS-016 纳入持续改进清单。 |
| BASE-05-D09 | 后续实现不得偏离 Requirement → Model → Prototype → Project 核心主链。 |
| BASE-05-D10 | 规范冻结后，任何核心语义变化必须通过正式变更流程。 |

---

**文档结束**