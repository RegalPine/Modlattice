# MLT-15 系列规划：测试、质量与交付规范

- **系列编号**：MLT-15
- **系列名称**：测试、质量与交付规范
- **版本**：1.0.0
- **规划状态**：五份分篇规范已编制
- **文档数量**：5 份分篇规范，另含本规划文件

## 1. 系列定位

MLT-15 建立 Modlattice 的工程质量保障体系，定义测试策略、测试资产、自动化测试、持续集成、回归测试、质量度量和版本发布质量门禁。

本系列关注的是：

1. 如何证明 Modlattice 平台实现符合规范。
2. 如何确保核心领域逻辑正确。
3. 如何验证 Agent、MCP 和 Workflow 的协作行为。
4. 如何保证 Prototype 和 Generator 生成结果的质量。
5. 如何通过自动化测试和质量门禁控制版本发布。

## 2. 与其他规范系列的边界

| 关联系列 | 已定义职责 | MLT-15 的职责 |
|---|---|---|
| MLT-02 | 产品需求和验收标准 | 建立需求与测试的追踪机制 |
| MLT-06 | Agent 执行评估 | 建立 Agent 工程化测试方法 |
| MLT-07 | 模型验证和模型质量门禁 | 测试验证引擎及验证规则实现 |
| MLT-08 | Prototype 和工程生成 | 测试模板、映射和生成器实现 |
| MLT-09 | 工程验证和交付生命周期 | 建立平台测试、回归及发布质量体系 |
| MLT-11 | 安全、权限与治理 | 建立安全测试和质量证据机制 |
| MLT-12 | 系统架构 | 将架构约束转化为测试要求 |
| MLT-13 | 技术实现 | 定义技术栈对应的测试工程实践 |
| MLT-14 | API、CLI、MCP 和扩展契约 | 建立契约测试和兼容性回归 |

特别说明：

- MLT-07 定义模型本身是否满足模型规范；MLT-15 测试模型验证引擎是否正确执行这些规范。
- MLT-09 定义工程项目的验证和交付流程；MLT-15 测试这些流程及其平台实现是否可靠。
- MLT-06 定义 Agent 的质量评估维度；MLT-15 定义 Agent 实现、工具调用和工作流协作的测试方法。

## 3. 文档目录

### MLT-15-01《测试策略与质量工程体系规范》

**目标：** 建立 Modlattice 统一测试体系和质量工程基础。

主要内容：

1. 测试体系目标和质量原则。
2. 测试分层：Unit、Component、Integration、Contract、System、End-to-End。
3. 测试对象与测试范围。
4. 测试金字塔和测试组合策略。
5. 测试生命周期。
6. 测试资产管理。
7. 测试数据和测试环境。
8. 测试自动化与 CI 集成。
9. 缺陷分类、严重程度和生命周期。
10. 测试覆盖率与质量度量。
11. 测试报告和质量证据。
12. 测试准入、准出与质量门禁。

**核心产出：** 统一测试分类、测试流程、质量指标和测试门禁框架。

### MLT-15-02《领域模型、Schema 与核心服务测试规范》

**目标：** 保证 Modlattice 核心领域能力和基础服务的正确性。

主要内容：

1. Domain Model 测试策略。
2. Entity 和 Value Object 测试。
3. Aggregate 和领域不变量测试。
4. Domain Service 和 Domain Event 测试。
5. Schema Parser 和 Schema Validator 测试。
6. Model Serialization 和 Deserialization 测试。
7. Model Version、Revision 和 Baseline 测试。
8. Mapping 和 Transformation 测试。
9. Repository 和存储适配器测试。
10. 并发、事务和一致性测试。
11. 属性测试、边界测试和模糊测试。
12. 数据迁移和历史兼容性测试。

**核心产出：** 核心领域服务测试规范、模型测试数据集和基础回归测试集。

### MLT-15-03《Agent、MCP 与工作流测试规范》

**目标：** 保证 Agent、MCP Gateway、Tool 和 Workflow 的协作行为可靠、可控、可复现。

主要内容：

1. Agent Runtime 测试。
2. Agent Task 和 Handoff 测试。
3. LLM Provider Adapter 测试。
4. Prompt 和 Context 测试。
5. MCP Server 和 Tool Contract 测试。
6. Tool Discovery 和 Invocation 测试。
7. 权限、委派和审批测试。
8. Workflow 状态机和任务依赖测试。
9. 幂等、重试、恢复和取消测试。
10. 多 Agent 协作测试。
11. 非确定性输出测试。
12. Mock、Stub、Replay 和 Evaluation Dataset。
13. Agent 回归测试和成本测试。
14. 安全边界和异常输入测试。

**核心产出：** Agent/MCP/Workflow 自动化测试体系和 Agent 行为回归测试集。

### MLT-15-04《Prototype、工程生成与扩展体系测试规范》

**目标：** 保证工程生成结果正确、稳定、安全，并确保扩展生态具备兼容性。

主要内容：

1. Prototype Manifest 测试。
2. Prototype Mapping 测试。
3. Template Rendering 测试。
4. Generation Plan 测试。
5. Generator 执行测试。
6. Generated Artifact 测试。
7. 确定性生成和可复现测试。
8. 增量生成与差异测试。
9. 人工修改保护测试。
10. Build、Unit Test 和 Integration Test 集成。
11. Extension Contract 测试。
12. Extension Compatibility 测试。
13. 第三方扩展安全测试。
14. Golden Project 和 Reference Prototype 测试。
15. 多技术栈生成回归测试。

**核心产出：** 工程生成测试体系、标准参考工程和 Prototype 回归测试集。

### MLT-15-05《持续集成、版本质量门禁与发布交付规范》

**目标：** 建立从代码提交到正式版本发布的自动化质量控制体系。

主要内容：

1. CI/CD 总体质量架构。
2. Pull Request 质量检查。
3. 自动化构建和测试流水线。
4. 静态分析和代码质量检查。
5. 依赖与供应链安全扫描。
6. 测试结果和质量证据汇总。
7. 版本回归策略。
8. 发布候选版本管理。
9. Release Quality Gate。
10. 版本兼容性和升级测试。
11. 安装、升级、回滚和恢复测试。
12. 发布包完整性和签名验证。
13. 发布说明和质量报告。
14. 发布后监控与问题反馈。
15. 质量趋势和持续改进。

**核心产出：** CI/CD 质量流水线、发布质量门禁和版本交付检查规范。

## 4. 系列之间的依赖关系

```text
MLT-15-01
测试策略与质量工程体系
       |
       +----------------------+
       |                      |
       v                      v
MLT-15-02               MLT-15-03
核心领域测试             Agent/MCP/Workflow 测试
       |                      |
       +----------+-----------+
                  |
                  v
             MLT-15-04
       Prototype/Generator/扩展测试
                  |
                  v
             MLT-15-05
       CI/CD、质量门禁与版本发布
```

MLT-15-05 汇总前四份规范的测试结果和质量证据，但不重新定义各领域的业务验证规则。

## 5. 测试体系总体结构

Modlattice 应建立六层测试体系：

| 层级 | 测试类型 | 主要目的 |
|---|---|---|
| L1 | Unit Test | 验证最小逻辑单元 |
| L2 | Component Test | 验证模块内部组件 |
| L3 | Integration Test | 验证模块和外部适配器协作 |
| L4 | Contract Test | 验证 API、MCP、Extension 等契约 |
| L5 | System Test | 验证完整平台系统行为 |
| L6 | End-to-End Test | 验证 Requirement 到 Project 的端到端链路 |

不同测试层级不应简单互相替代。

例如，端到端测试不能代替领域规则的单元测试，单元测试也不能证明跨模块工作流完整。

## 6. 核心质量原则

### 6.1 Specification-Driven Testing

正式规范应能够映射到测试要求和验收标准。

### 6.2 Traceability

测试必须能够追踪到：

`Requirement → Design → Implementation → Test Case → Test Result`

### 6.3 Automation First

重复性、确定性和高频测试优先自动化。

### 6.4 Risk-Based Testing

根据业务影响、变更范围、安全风险和失败成本安排测试优先级。

### 6.5 Evidence-Based Quality

质量结论必须具有测试结果和可追踪证据。

### 6.6 Regression Protection

已有能力不得因后续修改而发生未授权退化。

### 6.7 Deterministic Core

核心领域逻辑、Schema、Mapping 和 Generator 应优先保证确定性。

### 6.8 Non-Deterministic Evaluation

对 LLM 和 Agent 的非确定性行为，应采用数据集、断言、评分和统计评估，不强求逐字节一致。

### 6.9 Security by Testing

安全测试应贯穿身份、授权、MCP、扩展、文件访问和执行环境。

### 6.10 Quality Gate Enforcement

质量门禁由自动化系统执行，不依赖人工阅读报告后自行判断。

## 7. 全系列统一测试资产

建议建立以下测试资产体系：

| 测试资产 | 说明 |
|---|---|
| Test Strategy | 测试策略 |
| Test Plan | 测试计划 |
| Test Case | 测试用例 |
| Test Suite | 测试套件 |
| Test Dataset | 测试数据集 |
| Test Fixture | 测试夹具 |
| Test Environment | 测试环境 |
| Test Execution | 测试执行记录 |
| Test Result | 测试结果 |
| Test Evidence | 测试证据 |
| Defect Record | 缺陷记录 |
| Regression Baseline | 回归基线 |
| Quality Report | 质量报告 |
| Quality Gate | 质量门禁 |

测试资产应具备稳定身份、版本、来源和关联关系。

## 8. MVP 实施建议

### P0：基础测试能力

- 统一测试分类和测试管理规则。
- 核心领域单元测试。
- Schema 和 Model 测试。
- API 和 MCP 契约测试。
- Workflow 状态机测试。
- Prototype 和 Generator 基础测试。
- CI 自动构建和测试。
- Pull Request 质量检查。
- 基础测试报告。

### P1：完整自动化测试

- 跨模块集成测试。
- Agent 行为回归测试。
- Golden Project 测试。
- 增量生成回归测试。
- 安全自动化测试。
- 多版本兼容性测试。
- 测试覆盖率和质量趋势分析。

### P2：高级质量工程

- 基于风险的智能测试选择。
- 变更影响驱动的增量测试。
- 大规模 Agent Evaluation。
- 模糊测试和属性测试自动化。
- 故障注入和韧性测试。
- 自动化质量趋势分析。

## 9. 规范编制顺序

| 顺序 | 规范编号 | 名称 | 状态 |
|---|---|---|---|
| 1 | MLT-15-01 | 测试策略与质量工程体系规范 | 待编制 |
| 2 | MLT-15-02 | 领域模型、Schema 与核心服务测试规范 | 待编制 |
| 3 | MLT-15-03 | Agent、MCP 与工作流测试规范 | 待编制 |
| 4 | MLT-15-04 | Prototype、工程生成与扩展体系测试规范 | 待编制 |
| 5 | MLT-15-05 | 持续集成、版本质量门禁与发布交付规范 | 待编制 |

## 10. 系列冻结原则

1. MLT-15 仅包含以上五份核心规范。
2. 不再为普通测试类型无限拆分独立系列。
3. 各领域测试规范引用已有领域规范，不重复定义领域业务规则。
4. 测试方法和工具可以演进，但测试资产和质量证据必须可追踪。
5. 不将测试覆盖率等同于软件质量。
6. 不允许仅凭 Agent 自评判定工程质量。
7. 正式版本发布必须经过质量门禁。
8. 质量门禁必须能够被自动化执行和审计。

---

**系列规划结束**
