# MLT-BASE-01 Modlattice 规范体系一致性审查与基线治理报告

- **文档编号**：MLT-BASE-01
- **文档名称**：Modlattice 规范体系一致性审查与基线治理报告
- **适用范围**：MLT-01 至 MLT-15
- **版本**：1.2.0
- **文档性质**：规范审查与基线治理文件
- **状态**：初始审查

---

## 1. 审查目标

本次审查不是简单检查文档是否存在，而是判断现有规范能否共同支撑 Modlattice 的产品实现。

审查重点：

1. 产品定位是否始终围绕需求到工程生成。
2. 核心领域对象是否具有统一语义。
3. 五层模型体系是否能够贯穿完整工程流程。
4. Agent 是否真正以模型为中心开展工作。
5. MCP 是否只是能力接入方式，而非产品核心。
6. Prototype 是否能够承担模型到工程的映射和实例化。
7. 工程生成是否具有确定性、可追踪性和增量演进能力。
8. 系统架构是否能够实现上述业务能力。
9. API、CLI、MCP 和扩展契约是否一致。
10. 测试、质量门禁和交付机制是否形成闭环。

## 2. 审查原则

### 2.1 产品目标优先

所有规范都必须服务于核心产品目标：

`Requirement → Model → Prototype → Project`

任何技术、架构或扩展能力都不能取代这一主链。

### 2.2 概念统一

同一领域对象在不同规范中必须具有一致的：

- 名称。
- 身份。
- 生命周期。
- 版本语义。
- 关系定义。
- 状态定义。
- 责任边界。

### 2.3 职责单一

不同规范可以引用同一概念，但不能在多个地方重复定义其权威规则。

### 2.4 可实现性

每一项关键规范要求都应能够映射到：

- 领域对象。
- 服务能力。
- API 或 MCP Tool。
- 持久化结构。
- 验证规则。
- 自动化测试。

### 2.5 可验证性

不能仅使用“支持”“具备”“能够”等描述作为验收条件。

关键要求必须具有可观察的行为和明确的验证方法。

---

## 3. 规范体系完整性审查

### 3.1 系列清单

| 系列 | 名称 | 当前判断 |
|---|---|---|
| MLT-01 | 产品定位与战略 | 已编制 |
| MLT-02 | 产品需求与用户工作流 | 已编制 |
| MLT-03 | 领域本体与概念体系 | 已编制 |
| MLT-04 | 统一模型体系 | 已编制 |
| MLT-05 | 需求理解与需求建模 | 已编制 |
| MLT-06 | Agent 与 MCP 能力 | 已编制 |
| MLT-07 | 模型验证与转换 | 已编制 |
| MLT-08 | 原型模板与工程生成 | 已编制 |
| MLT-09 | 工程生命周期与增量演进 | 已编制 |
| MLT-10 | 产品交互与工作台 | 已编制 |
| MLT-11 | 安全、权限与治理 | 存在文档缺口 |
| MLT-12 | 系统架构与模块设计 | 存在文档缺口 |
| MLT-13 | 技术选型与实现 | 已编制 |
| MLT-14 | API、CLI、MCP 与扩展 | 已编制 |
| MLT-15 | 测试、质量与交付 | 已编制 |
| MLT-FV | 形式化验证 | 已编制（独立轨道，未纳入 Baseline 1.0，口径裁决见 MLT-ADR-025） |
| MLT-MODEL | 多建模语言集成与统一模型内核 | 已编制（独立轨道，未纳入 Baseline 1.0，口径裁决见 MLT-ADR-029） |

### 3.2 已知缺失文档

| 编号 | 文档名称 | 优先级 |
|---|---|---|
| MLT-11-05 | 数据保护、审计与合规治理规范 | P0 |
| MLT-12-04 | Agent Runtime、MCP Gateway 与集成架构规范 | P0 |
| MLT-12-05 | 数据架构、部署拓扑与运行环境规范 | P0 |

上述三份文档应补齐后再冻结完整规范基线。

### 3.3 完整性结论

当前体系已经覆盖产品、需求、模型、Agent、工程生成、系统架构、接口、测试和交付等主要领域。

但文档数量完成不等于体系完整。

特别是安全治理、Agent Runtime 集成架构、数据架构和部署拓扑，仍需要形成正式规范。

---

## 4. 核心产品主链审查

### 4.1 产品主链

必须保持以下正式流程：

`Requirement → Requirement Model → Domain Model → Software Model → Implementation Model → Prototype → Project Instance`

其中 Prototype 不是第五层模型，而是工程实例化所依赖的工程原型资产。

### 4.2 主链责任划分

| 阶段 | 主要责任 | 对应系列 |
|---|---|---|
| 需求采集 | 需求输入与文档解析 | MLT-05 |
| 需求理解 | 需求结构化、澄清与确认 | MLT-05 |
| 领域建模 | 领域概念与业务规则表达 | MLT-03、MLT-04 |
| 软件建模 | 软件结构与行为表达 | MLT-04 |
| 实现建模 | 面向技术实现的模型表达 | MLT-04 |
| 模型验证 | Schema、结构和语义验证 | MLT-07 |
| Prototype 选择 | 技术栈和原型匹配 | MLT-08 |
| 映射转换 | 模型到工程结构的映射 | MLT-07、MLT-08 |
| 工程生成 | 文件和工程结构实例化 | MLT-08 |
| 工程验证 | 构建、测试和运行 | MLT-09、MLT-15 |
| 工程演进 | 需求变更和增量生成 | MLT-09 |

### 4.3 审查结论

必须明确区分：

- Model 是软件工程的正式语义资产。
- Prototype 是工程生成的规则和模板资产。
- Generator 是执行生成规则的引擎。
- Project Instance 是实际生成和持续演进的工程项目。

不能将 Prototype、Model 和 Project 混合成同一个对象。

---

## 5. 核心领域对象一致性审查

### 5.1 核心对象

统一采用以下领域对象：

| 对象 | 核心职责 |
|---|---|
| Requirement | 表达需求及其约束 |
| Model | 表达结构化软件语义 |
| Schema | 定义模型结构和约束 |
| Mapping | 定义模型之间的转换关系 |
| Prototype | 定义工程实例化方式 |
| Generation | 记录工程生成过程 |
| Project | 管理实际工程实例 |
| Verification | 管理验证规则和验证结果 |
| Workflow | 管理跨步骤任务执行 |
| Agent | 执行理解、建模和协调任务 |
| Extension | 扩展正式平台能力 |

### 5.2 关键区分

#### Model 与 Schema

Schema 定义模型实例允许使用的结构、类型和约束。

Model 是符合某个 Schema 的具体实例。

#### Model Mapping 与 Prototype Mapping

Model Mapping 负责模型之间的语义转换。

Prototype Mapping 负责将模型语义映射到具体工程结构、文件和技术实现。

#### Generation 与 Project

Generation 是一次生成活动及其执行记录。

Project 是生成后持续存在、可以演进的工程资产。

#### Verification 与 Validation

Validation 重点检查模型或数据是否符合规则。

Verification 重点检查系统、工程或交付结果是否满足规定要求。

两者可以共享规则执行基础设施，但不能混淆其业务含义。

### 5.3 审查要求

上述对象必须在领域模型、API、持久化结构、MCP Tool 和测试体系中保持一致。

---

## 6. Agent 与 MCP 职责审查

### 6.1 Agent 的职责

Agent 负责：

- 理解需求。
- 识别歧义。
- 提出模型设计。
- 调用模型能力。
- 分析验证结果。
- 选择 Prototype。
- 组织工程生成。
- 解释工程变更。

Agent 不应成为正式领域资产的唯一存储主体。

### 6.2 Modlattice 的职责

Modlattice 负责：

- 管理正式模型。
- 管理 Schema。
- 管理模型版本。
- 执行模型验证。
- 管理 Mapping。
- 管理 Prototype。
- 执行工程生成。
- 管理 Project。
- 管理权限和审计。

### 6.3 MCP 的职责

MCP 是 Agent 访问 Modlattice 能力的标准化协议接口。

MCP 不负责替代：

- 领域服务。
- 权限治理。
- 模型存储。
- 工程生成引擎。
- 工作流状态管理。

### 6.4 关键审查结论

任何 Agent 都不能通过 Prompt 绕过正式领域服务，直接将任意代码写入正式 Project 并声称完成模型驱动生成。

---

## 7. 工程生成机制审查

### 7.1 生成前置条件

工程生成必须具有：

- 有效 Requirement Baseline。
- 有效 Model Baseline。
- 已通过必要验证的模型。
- 已选定 Prototype。
- 有效 Mapping。
- 完整 Generation Configuration。
- 明确的目标 Project。

### 7.2 生成过程

统一采用：

1. Generation Request。
2. Input Resolution。
3. Model Validation。
4. Prototype Resolution。
5. Mapping Resolution。
6. Generation Planning。
7. Plan Validation。
8. Approval（适用时）。
9. Generation Execution。
10. Output Verification。
11. Build and Test。
12. Generation Record。

### 7.3 生成结果

生成结果必须区分：

- Generation Succeeded。
- Generation Partially Succeeded。
- Generation Failed。
- Verification Passed。
- Verification Failed。

不能将文件生成成功等同于工程交付成功。

### 7.4 增量生成

增量生成必须建立在历史 Generation Baseline 和文件所有权信息之上。

不能仅通过比较模型前后 JSON 差异决定是否覆盖工程文件。

---

## 8. 关键架构一致性审查

### 8.1 领域模块

MLT-12-02 定义的领域模块应保持统一：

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

### 8.2 核心架构约束

领域服务必须拥有业务规则的权威实现。

API、CLI、MCP 和 UI 应作为不同交互入口调用应用服务，不应各自重复实现领域规则。

### 8.3 事件与工作流

应区分：

- Domain Event：领域事实已经发生。
- Integration Event：跨系统传播的事件。
- Workflow Task：待执行的工作流任务。
- Agent Execution：Agent 的一次执行活动。
- Tool Invocation：一次具体工具调用。

### 8.4 数据一致性

应重点审查：

- Model Version 与 Baseline。
- Generation Record 与 Project。
- Workflow 状态与 Task 状态。
- Agent Execution 与 Tool Invocation。
- Audit Record 与正式领域操作。

### 8.5 架构待审查项

需要在 MLT-12-04 和 MLT-12-05 中正式明确：

- Agent Runtime 的部署和生命周期。
- MCP Gateway 的职责与隔离边界。
- Provider Adapter 的管理方式。
- 外部 MCP Server 的连接与信任模型。
- Workflow Persistence。
- Execution Checkpoint。
- 本地与服务端数据存储边界。
- 多租户或单用户部署模式。
- 备份、恢复和数据迁移。

---

## 9. API、CLI 与 MCP 一致性审查

### 9.1 统一领域能力

同一领域操作应有统一的应用服务语义。

例如：

- Create Model。
- Read Model。
- Validate Model。
- Create Generation Plan。
- Generate Project。
- Verify Project。

### 9.2 多入口原则

| 入口 | 主要使用者 | 职责 |
|---|---|---|
| UI | 人类用户 | 交互与人工审批 |
| API | 外部系统和客户端 | 程序化集成 |
| CLI | 开发者和自动化脚本 | 命令行操作 |
| MCP | Agent | 语义化工具访问 |

### 9.3 统一要求

不同入口必须遵守相同的：

- 身份认证。
- 权限检查。
- 参数语义。
- 领域约束。
- 版本规则。
- 错误语义。
- 审计要求。

MCP Tool 不得因为面向 Agent 而获得特殊的越权能力。

---

## 10. 测试与质量体系一致性审查

### 10.1 规范映射

| 领域 | 规范 | 验证重点 |
|---|---|---|
| 测试体系 | MLT-15-01 | 测试策略和门禁 |
| 领域服务 | MLT-15-02 | 领域不变量和 Schema |
| Agent/MCP | MLT-15-03 | 行为、契约和安全 |
| 生成与扩展 | MLT-15-04 | 生成正确性和兼容性 |
| CI/CD | MLT-15-05 | 发布质量和交付证据 |

### 10.2 关键质量闭环

每项正式能力都应具有：

`Requirement → Design → Implementation → Test → Evidence → Release`

### 10.3 质量审查要求

以下行为必须被测试：

- 非法模型无法进入正式生成流程。
- 未授权 Tool 无法修改正式资产。
- Agent 不能绕过审批。
- 生成器不能静默覆盖人工代码。
- 不兼容 Prototype 无法被错误使用。
- 工程失败不能被报告为成功。
- 发布制品必须绑定真实测试证据。

---

## 11. 发现的问题与整改清单

### 11.1 P0：基线冻结前必须处理

| 编号 | 问题 | 整改要求 |
|---|---|---|
| AUD-001 | MLT-11-05 缺失 | 补齐数据保护、审计与合规治理规范 |
| AUD-002 | MLT-12-04 缺失 | 补齐 Agent Runtime 与 MCP Gateway 架构 |
| AUD-003 | MLT-12-05 缺失 | 补齐数据架构、部署和运行环境 |
| AUD-004 | 领域对象缺少统一机器可读目录 | 建立领域术语与对象注册表 |
| AUD-005 | 领域能力到 API/MCP 映射尚未统一审查 | 建立能力契约追踪矩阵 |
| AUD-006 | 核心生成流程缺少端到端基线案例 | 建立完整 Golden Project 场景 |

### 11.2 P1：工程实现前必须处理

| 编号 | 问题 | 整改要求 |
|---|---|---|
| AUD-007 | 版本对象较多，缺少统一版本关系图 | 建立版本关系规范化视图 |
| AUD-008 | 模型到工程文件的追踪粒度需明确 | 建立 Artifact Traceability |
| AUD-009 | Generation 与 Project 生命周期需形成统一状态模型 | 建立状态转换矩阵 |
| AUD-010 | 扩展执行和第三方 MCP Server 的信任模型需统一 | 建立运行信任分级 |
| AUD-011 | 本地版与服务端版部署边界需明确 | 建立部署能力矩阵 |
| AUD-012 | 人工修改与增量生成冲突策略需形成可执行规则 | 建立文件所有权和冲突策略 |

### 11.3 P2：实施过程中持续完善

| 编号 | 问题 | 整改要求 |
|---|---|---|
| AUD-013 | 性能指标尚缺少真实基准 | 建立 Benchmark |
| AUD-014 | 多技术栈 Prototype 兼容矩阵尚需实测 | 建立技术栈验证矩阵 |
| AUD-015 | Agent 评估数据集尚需建立 | 建立 Golden Task Dataset |
| AUD-016 | 质量指标需要真实项目数据校准 | 建立质量度量基线 |

---

## 12. 规范基线冻结策略

### 12.1 冻结条件

满足以下条件后，才能形成完整规范基线：

1. P0 文档缺口全部补齐。
2. 核心领域术语完成统一审查。
3. 产品主链无职责冲突。
4. Model、Prototype、Generation、Project 概念边界明确。
5. Agent 和 MCP 权限边界明确。
6. API、CLI 和 MCP 领域操作保持一致。
7. 核心端到端场景可以映射到正式规范。
8. 所有关键要求具有验收依据。

### 12.2 冻结内容

冻结对象包括：

- 产品定位。
- 产品边界。
- 核心领域本体。
- 五层模型体系。
- 需求建模规则。
- Agent/MCP 职责边界。
- 模型验证机制。
- Prototype 体系。
- 工程生成流程。
- Project 生命周期。
- 安全治理原则。
- 系统架构边界。
- 技术实现原则。
- API、CLI、MCP 契约。
- 测试与交付质量体系。

### 12.3 变更规则

冻结不意味着禁止演进。

规范变更必须：

- 明确变更原因。
- 分析影响范围。
- 识别关联规范。
- 更新版本。
- 更新验收标准。
- 更新测试依据。

不得通过追加孤立文档掩盖核心规范之间的矛盾。

---

## 13. 审查结论

当前 Modlattice 规范体系已经具备较完整的产品和工程设计框架。

但仍处于初始规范编制后的整合阶段，尚不应直接将全部文档视为冻结的工程基线。

建议采用以下推进顺序：

1. 补齐 MLT-11-05。
2. 补齐 MLT-12-04。
3. 补齐 MLT-12-05。
4. 建立统一领域术语和对象注册表。
5. 建立领域能力与 API/MCP 映射矩阵。
6. 建立完整端到端 Golden Project。
7. 执行跨规范一致性复核。
8. 发布 Modlattice Specification Baseline 1.0。

**最终审查原则：规范体系的完成标准不是文档数量，而是能否将一份需求可靠地转化为经过验证、可运行、可维护的软件工程。**

---

## 14. 变更记录

| 编号 | 版本 | 日期 | 变更内容 | 依据 |
|---|---|---|---|---|
| CH-001 | 1.0.0 → 1.1.0 | 2026-12-21 | §3.1 系列清单追加 MLT-FV 行，将形式化验证登记为独立轨道（未纳入 Baseline 1.0） | MLT-PLAN-FV-001 FVP0-10、MLT-ADR-025 |
| CH-002 | 1.1.0 → 1.2.0 | 2026-12-22 | §3.1 系列清单追加 MLT-MODEL 行，将多建模语言集成登记为独立轨道（未纳入 Baseline 1.0） | MLT-PLAN-MODEL-001 MDP0-02、MLT-ADR-029 |

---

**文档结束**