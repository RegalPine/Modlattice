# MLT-MODEL-IMPL-01：多建模语言集成与形式化验证工程实施阶段总体规划

- **文档编号**：MLT-MODEL-IMPL-01
- **文档名称**：多建模语言集成与形式化验证工程实施阶段总体规划
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：实施规划，待执行
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-IMPL-01～08

---

## 1. 阶段定位

### 1.1 建设背景

Modlattice 已经完成多建模语言集成与形式化验证的核心架构设计，以及对应的 PoC 技术验证规范。

现阶段的主要问题不再是缺少设计文档，而是需要将设计转化为真正可运行的工程能力。

本阶段重点解决：

1. 如何将 UML、BPMN、C4 等原生建模语言接入统一模型体系。
2. 如何在保留原生语义的前提下建立统一模型资产。
3. 如何实现跨模型映射和一致性检查。
4. 如何将原生模型转换为 FSIR。
5. 如何通过 Lean 4、SMT、TLA+ 执行形式化验证。
6. 如何建立可信证明、反例分析和证据追踪。
7. 如何通过 Agent/MCP 组织完整的多模型工程流程。

### 1.2 产品定位

Modlattice：

**AI-Native Model-Driven Software Engineering Platform**

中文定位：

**AI 原生模型驱动软件工程平台**

本阶段继续遵循核心工程主链：

```text
Requirement
    |
    v
Model
    |
    v
Model Validation
    |
    v
Formal Verification
    |
    v
Prototype
    |
    v
Project Generation
    |
    v
Engineering Verification
```

### 1.3 阶段目标

建立能够实际运行的多建模语言集成与形式化验证基础设施。

最终交付：

- 多模型统一资产内核；
- 多语言 Adapter；
- 跨模型 Mapping Engine；
- Consistency Engine；
- FSIR Runtime；
- Lean 4 Backend；
- SMT Backend；
- TLA+ Backend；
- Formal Trust Assessment；
- Evidence Management；
- Agent/MCP Integration；
- TaskFlow 综合验证工程。

---

## 2. 实施原则

### 2.1 先建立运行基础，再增加语言

不采用同时开发所有建模语言的方式。

首先完成统一模型内核，再依次接入 UML、BPMN、C4。

### 2.2 原生语义与统一表示分离

必须保留：

- Native Model；
- Canonical Projection；
- FSIR；
- Backend Representation；
- Proof Evidence。

这些对象具有不同的语义职责，不能合并为单一数据结构。

### 2.3 先验证简单性质，再验证复杂行为

形式化验证采用渐进方式：

1. 类型和结构约束；
2. 逻辑约束；
3. 状态不变量；
4. 状态转换；
5. 流程行为；
6. 跨模型联合性质；
7. 形式化映射健全性。

### 2.4 真实执行优先

每个实施模块必须具有：

- 可编译代码；
- 自动化测试；
- 测试数据；
- 执行日志；
- 结果报告；
- 可追溯证据。

不能用接口定义、模拟返回值或设计文档代替真实功能。

### 2.5 可信边界优先

所有形式化结果必须明确：

- 证明对象；
- 形式化范围；
- 假设；
- 抽象；
- 后端；
- 执行环境；
- 证据完整性；
- 适用范围。

---

## 3. 总体工程架构

### 3.1 架构分层

```text
Experience Layer
    |
    +-- CLI
    +-- MCP Gateway
    +-- Agent Integration
    |
Application Layer
    |
    +-- Model Application
    +-- Mapping Application
    +-- Consistency Application
    +-- Formal Verification Application
    +-- Evidence Application
    |
Domain Layer
    |
    +-- Model Kernel
    +-- Metamodel
    +-- Language Integration
    +-- Model Mapping
    +-- FSIR
    +-- Formal Core
    +-- Trust Assessment
    |
Infrastructure Layer
    |
    +-- Model Repository
    +-- SQLite / File Storage
    +-- Lean Backend
    +-- SMT Backend
    +-- TLA+ Backend
    +-- Execution Runtime
```

### 3.2 核心模块

| 模块 | 核心职责 |
|---|---|
| model-kernel | 统一模型资产和身份 |
| model-storage | 模型持久化 |
| model-repository | 模型版本和基线 |
| metamodel | 元模型及 Schema |
| language-common | 语言适配器公共接口 |
| language-uml | UML Adapter |
| language-bpmn | BPMN Adapter |
| language-c4 | C4 Adapter |
| model-mapping | 跨模型映射 |
| model-consistency | 一致性验证 |
| formal-semantic-ir | FSIR |
| formalization-mapping | 形式化映射 |
| formal-obligation | 证明义务 |
| formal-backend-lean | Lean 4 |
| formal-backend-smt | SMT |
| formal-backend-tla | TLA+ |
| formal-trust-core | 可信性评估 |
| formal-diagnostics | 失败诊断 |
| formal-evidence | 证据管理 |
| incremental-verification | 增量验证 |
| verification-runtime | 验证调度和执行 |
| modlattice-mcp | MCP 接入 |

具体 Cargo Package 划分以实际 Workspace 设计和依赖验证为准，避免过早产生大量空壳 Crate。

---

## 4. 实施阶段划分

本阶段建议划分为八个实施阶段。

| 阶段 | 名称 | 核心交付 |
|---|---|---|
| M1 | Model Foundation | 统一模型内核 |
| M2 | Language Integration | UML、BPMN、C4 Adapter |
| M3 | Model Intelligence | Mapping、Consistency |
| M4 | Formal Semantic Runtime | FSIR、Formalization Mapping |
| M5 | Formal Backend | Lean、SMT、TLA+ |
| M6 | Trust & Evidence | 可信评估、诊断、证据 |
| M7 | Agent Integration | Agent、MCP、工作流 |
| M8 | Integrated Verification | TaskFlow 综合验收 |

### 4.1 M1：Model Foundation

目标：建立多模型资产的统一基础。

实施内容：

- Model Identity；
- Model Element；
- Model Relationship；
- Language Identity；
- Metamodel Reference；
- Model Revision；
- Model Baseline；
- Model Repository；
- Content Integrity；
- SQLite 与文件存储协调。

验收标准：

- 能够创建和读取模型资产；
- 能够保存原生模型内容；
- 能够创建不可变 Revision；
- 能够建立 Baseline；
- 能够检测内容完整性；
- 能够恢复历史模型版本。

### 4.2 M2：Language Integration

目标：接入第一批建模语言。

实施顺序：

1. UML Adapter；
2. BPMN Adapter；
3. C4 Adapter。

每种 Adapter 必须实现：

- Language Descriptor；
- Parser；
- Native Model；
- Canonical Projection；
- Element Identity Mapping；
- Reference Resolution；
- Structural Validation；
- Semantic Coverage；
- Diagnostic Reporting。

验收标准：

- 能够解析真实模型文件；
- 能够保留未知元素和扩展；
- 能够识别模型元素及关系；
- 能够报告不支持的语义；
- 能够完成结构验证。

### 4.3 M3：Model Intelligence

目标：建立跨语言模型关系和一致性验证。

实施内容：

- Mapping Definition；
- Mapping Rule；
- Mapping Planner；
- Mapping Executor；
- Mapping Validator；
- Model Relationship Graph；
- Consistency Rule Registry；
- Consistency Planner；
- Conflict Analyzer。

验收标准：

- 能够建立跨模型追踪关系；
- 能够执行确定性映射；
- 能够检测错误映射；
- 能够识别结构和语义冲突；
- 能够追踪映射源和目标版本。

### 4.4 M4：Formal Semantic Runtime

目标：建立统一形式化语义中间层。

实施内容：

- Formal Semantic Model；
- Semantic Type；
- Semantic Entity；
- Semantic Relation；
- Semantic State；
- Transition Relation；
- Logical Constraint；
- Temporal Property；
- Assumption；
- Abstraction；
- Formalization Mapping；
- Semantic Coverage。

验收标准：

- 能够从受支持的原生模型提取形式化语义；
- 能够记录原生模型与 FSIR 的对应关系；
- 能够识别未覆盖语义；
- 能够生成 Proof Obligation；
- 能够绑定模型版本和形式化版本。

### 4.5 M5：Formal Backend

目标：建立三个不同职责的形式化验证后端。

实施顺序：

1. Lean 4；
2. SMT；
3. TLA+。

Lean 4：

- 定义生成；
- 定理生成；
- 证明候选执行；
- Kernel Checking；
- 公理审计。

SMT：

- SMT-LIB 生成；
- 约束求解；
- SAT/UNSAT；
- UNKNOWN；
- Model Extraction。

TLA+：

- 状态机生成；
- 不变量检查；
- 死锁检查；
- 状态空间分析；
- Counterexample Trace。

验收标准：

- 后端真实执行；
- 结果解析正确；
- 后端错误与命题反驳严格区分；
- 输入输出及环境可追踪；
- 执行结果与证据绑定。

### 4.6 M6：Trust & Evidence

目标：建立形式化验证的可信性管理。

实施内容：

- Semantic Correspondence；
- Mapping Soundness；
- Abstraction Validation；
- Trust Assessment；
- Failure Classification；
- Counterexample Analysis；
- Adjudication Engine；
- Evidence Bundle；
- Reproduction Manager；
- Proof Invalidation。

验收标准：

- 证明结果能够关联原始模型；
- 能够识别未经批准的假设；
- 能够识别不完整的形式化映射；
- 能够追踪反例；
- 能够检测旧证明失效；
- 能够导出完整证据包；
- 能够复现指定验证任务。

### 4.7 M7：Agent Integration

目标：将模型和形式化验证能力暴露给 Agent。

实施内容：

- Capability Registry；
- MCP Gateway；
- Model Tools；
- Mapping Tools；
- Consistency Tools；
- Formal Tools；
- Evidence Tools；
- Agent Workflow；
- Delegation；
- Execution Audit。

验收标准：

- Agent 能够发现和调用正式能力；
- 所有操作经过统一 Executor；
- 权限和风险控制有效；
- Agent 不得伪造模型资产和证明结果；
- 工作流可恢复；
- 执行结果可审计。

### 4.8 M8：Integrated Verification

目标：通过 TaskFlow Golden Project 验证完整工程链。

实施流程：

```text
Requirements
    |
    v
Model Generation
    |
    v
UML / BPMN / C4
    |
    v
Cross-Model Mapping
    |
    v
Consistency Validation
    |
    v
FSIR
    |
    v
Lean / SMT / TLA+
    |
    v
Trust Assessment
    |
    v
Evidence Bundle
    |
    v
Prototype Binding
    |
    v
Project Generation
    |
    v
Build / Test / Verification
```

验收标准：

- 全链路真实执行；
- 模型、映射和证明可追踪；
- 失败场景能够正确诊断；
- 证据包完整；
- 能够复现；
- 工程生成结果通过实际构建与测试。

---

## 5. 工程依赖关系

### 5.1 依赖图

```text
Model Kernel
    |
    v
Language Integration
    |
    v
Model Mapping
    |
    v
Consistency Engine
    |
    v
FSIR
    |
    v
Formalization Mapping
    |
    +--------------------+
    |                    |
    v                    v
Lean Backend         SMT Backend
    |
    +--------------------+
                         |
                         v
                    TLA+ Backend
                         |
                         v
                   Trust Assessment
                         |
                         v
                    Evidence System
                         |
                         v
                    Agent / MCP
                         |
                         v
                  Golden Project
```

说明：该图展示逻辑依赖，并非要求三个后端必须串行运行。Lean、SMT、TLA+ 在满足各自前置条件后可以并行开发和执行。

### 5.2 不允许提前依赖的能力

- Adapter 不应直接依赖 Lean 实现。
- FSIR 不应依赖某一个特定后端的内部数据结构。
- Agent 不应直接依赖 Repository 实现。
- Evidence 不应依赖某一种后端日志格式。
- Mapping 不应以名称相同作为语义等价依据。

---

## 6. 工程目录规划

建议在现有 Modlattice Rust Workspace 中增加以下模块：

```text
modlattice/
├── Cargo.toml
├── crates/
│   ├── model-kernel/
│   ├── model-storage/
│   ├── model-repository/
│   ├── metamodel/
│   ├── language-common/
│   ├── language-uml/
│   ├── language-bpmn/
│   ├── language-c4/
│   ├── model-mapping/
│   ├── model-consistency/
│   ├── formal-semantic-ir/
│   ├── formalization-mapping/
│   ├── formal-obligation/
│   ├── formal-backend-lean/
│   ├── formal-backend-smt/
│   ├── formal-backend-tla/
│   ├── formal-trust-core/
│   ├── formal-diagnostics/
│   ├── formal-evidence/
│   ├── verification-runtime/
│   └── modlattice-mcp/
├── examples/
│   └── taskflow/
├── tests/
│   ├── integration/
│   ├── language/
│   ├── mapping/
│   ├── formal/
│   └── golden/
├── fixtures/
│   ├── uml/
│   ├── bpmn/
│   ├── c4/
│   └── taskflow/
├── evidence/
├── docs/
└── scripts/
```

该目录为目标结构建议。实际实施应依据 MLT-IMPL 已有工程骨架增量演进，不应重复创建已经存在的基础模块。

---

## 7. 技术选型与约束

### 7.1 核心技术

| 领域 | 技术方向 |
|---|---|
| 核心实现 | Rust |
| 数据序列化 | Serde |
| JSON | serde_json |
| XML | quick-xml 等候选解析库 |
| 数据库 | SQLite |
| 内容存储 | 文件系统 |
| 内容校验 | SHA-256 |
| 形式化证明 | Lean 4 |
| 约束求解 | SMT-LIB 2、Z3 候选 |
| 模型检查 | TLA+、TLC |
| 接口协议 | MCP |
| 测试 | Rust Test、集成测试 |
| 工程验证 | Golden Project |

### 7.2 技术选型原则

- 优先选择成熟、可维护的技术组件。
- 不为尚未验证的需求引入复杂依赖。
- 统一抽象与后端适配器分离。
- 外部工具通过受控进程接口或明确协议接入。
- 后端执行必须支持资源限制和取消。
- 所有关键依赖必须锁定版本。

### 7.3 形式化工具边界

Lean 4、SMT、TLA+ 不是互相替代的工具。

- Lean 4 负责指定数学命题及其证明项的内核检查。
- SMT 负责逻辑约束求解和模型提取。
- TLA+ 负责状态转换系统及其性质的模型检查。

统一的是任务、结果和证据管理接口，而不是后端语义。

---

## 8. 实施交付标准

每个模块必须交付：

1. 源代码；
2. 模块 README；
3. 领域类型定义；
4. 对外接口；
5. 错误类型；
6. 单元测试；
7. 集成测试；
8. 测试数据；
9. 执行日志；
10. 质量报告；
11. 相关 ADR；
12. 未解决问题清单。

对于形式化后端，还必须提供：

- 后端版本；
- 输入文件；
- 输出文件；
- 执行参数；
- 环境 Manifest；
- 结果解析；
- 证据关联；
- 复现指令。

---

## 9. 阶段质量门禁

### Gate 1：基础模型能力

要求：

- Model Identity 稳定；
- Revision 不可变；
- Repository 可用；
- Baseline 正确；
- 存储完整性通过。

### Gate 2：语言接入能力

要求：

- 三种 Adapter 可运行；
- 原生语义保留；
- 未知元素处理正确；
- 结构验证通过。

### Gate 3：模型智能能力

要求：

- Mapping 可执行；
- 冲突可检测；
- 一致性规则可运行；
- 追踪关系完整。

### Gate 4：形式化运行能力

要求：

- FSIR 可生成；
- 三个后端至少各有一组真实运行用例；
- 结果状态正确；
- 输入输出可追踪。

### Gate 5：可信验证能力

要求：

- 映射健全性评估；
- 反例分析；
- 失败诊断；
- 证据完整性；
- 证明失效管理。

### Gate 6：综合工程能力

要求：

- Agent/MCP 正式调用；
- TaskFlow 端到端执行；
- 工程生成；
- 构建和测试；
- 证据包完整；
- 可复现。

任何 Gate 未满足，不得宣称该阶段已经通过。

---

## 10. 实施优先级

### P0：必须实现

- Model Kernel；
- Repository；
- UML/BPMN/C4 最小 Adapter；
- Mapping；
- Consistency；
- FSIR；
- Lean 4；
- SMT；
- TLA+；
- 基础 Trust Assessment；
- Evidence Bundle；
- MCP Gateway；
- TaskFlow Golden Project。

### P1：重点完善

- 增量同步；
- 证明失效；
- 高级反例分析；
- 资源治理；
- 多后端调度；
- 独立证据复现；
- 自动修复审批。

### P2：后续扩展

- SysML；
- ArchiMate；
- 更多形式化后端；
- 大规模模型分析；
- 分布式验证；
- 企业级证据签名与可信时间戳。

---

## 11. 实施风险

| 风险 | 影响 | 应对 |
|---|---|---|
| 原生语义丢失 | 模型转换错误 | 保留 Native Model 和未知扩展 |
| 统一抽象过度 | 语言语义失真 | 限定 Canonical Projection 范围 |
| FSIR 过于复杂 | 后端实现困难 | 分层增加语义能力 |
| 形式化映射不健全 | 证明结论不可信 | 引入 Soundness Obligations |
| 后端结果误判 | 错误验收 | 统一结果状态与裁决规则 |
| 证明证据失效 | 错误复用历史结果 | 绑定 Baseline 和依赖 Hash |
| Agent 越权 | 模型资产损坏 | Executor、Delegation、审批 |
| 工程范围失控 | 长期无法交付 | Golden Project 和阶段 Gate |

---

## 12. 阶段冻结与变更管理

本规划批准后，建议冻结以下内容：

1. MLT-MODEL-IMPL 阶段范围；
2. 八个实施阶段；
3. 工程核心模块边界；
4. 三种首期建模语言；
5. FSIR 统一形式化中间层；
6. Lean、SMT、TLA+ 三类后端；
7. TaskFlow Golden Project；
8. 六个阶段质量 Gate。

以下内容保留实施期间决策空间：

- Rust 第三方依赖；
- Crate 细分；
- XML 解析器；
- 数据库访问实现；
- 后端进程通信方式；
- 性能参数；
- 具体测试规模。

所有影响核心语义、可信边界和模型身份的变更必须提交 ADR。

---

## 13. 下一步实施计划

建议按以下顺序继续形成实施规范：

| 编号 | 文档名称 | 目标 |
|---|---|---|
| MLT-MODEL-IMPL-02 | 多模型统一内核工程结构与模块边界实现规范 | 确定 Workspace 和 Crate 依赖 |
| MLT-MODEL-IMPL-03 | 多模型统一资产与原生语义对象实现规范 | 实现 Model Asset 和 Native Model |
| MLT-MODEL-IMPL-04 | 多模型身份、元素身份与版本关联实现规范 | 实现 Identity 和 Revision |
| MLT-MODEL-IMPL-05 | 多建模语言元模型注册与 Adapter 公共接口实现规范 | 实现语言注册和 Adapter Contract |
| MLT-MODEL-IMPL-06 | UML Adapter 工程实现规范 | 接入 UML/XMI |
| MLT-MODEL-IMPL-07 | BPMN Adapter 工程实现规范 | 接入 BPMN |
| MLT-MODEL-IMPL-08 | C4 Adapter 工程实现规范 | 接入 C4 |
| MLT-MODEL-IMPL-09 | 跨模型映射引擎工程实现规范 | 实现 Mapping Engine |
| MLT-MODEL-IMPL-10 | 跨模型一致性验证引擎工程实现规范 | 实现 Consistency Engine |
| MLT-MODEL-IMPL-11 | FSIR 核心类型与语义运行时实现规范 | 实现 FSIR |
| MLT-MODEL-IMPL-12 | Lean 4 后端工程实现规范 | 实现 Lean Adapter |
| MLT-MODEL-IMPL-13 | SMT 后端工程实现规范 | 实现 SMT Adapter |
| MLT-MODEL-IMPL-14 | TLA+ 后端工程实现规范 | 实现 TLA+ Adapter |
| MLT-MODEL-IMPL-15 | 形式化映射健全性与可信评估工程实现规范 | 实现 Trust Assessment |
| MLT-MODEL-IMPL-16 | 形式化失败诊断与反例裁决工程实现规范 | 实现诊断和裁决 |
| MLT-MODEL-IMPL-17 | 形式化验证证据链与复现工程实现规范 | 实现 Evidence |
| MLT-MODEL-IMPL-18 | 多模型增量同步与证明失效工程实现规范 | 实现 Incremental Verification |
| MLT-MODEL-IMPL-19 | 多模型 Agent/MCP 工程集成实现规范 | 实现 Agent 工作流 |
| MLT-MODEL-IMPL-20 | TaskFlow 多模型形式化验证端到端工程验收规范 | 完成综合验证 |

---

## 14. 最终决策

本阶段正式采用以下实施路线：

**统一模型内核 → 原生语言 Adapter → 跨模型映射 → 一致性验证 → FSIR → Lean/SMT/TLA+ → Trust Assessment → Evidence → Agent/MCP → Golden Project。**

不允许跳过统一模型内核直接开发多个语言 Adapter。

不允许将形式化验证简化为单纯调用外部证明器。

不允许将后端成功执行等同于原生模型已经得到证明。

不允许将设计完成等同于工程验收通过。

**MLT-MODEL-IMPL-01 是实施阶段总体规划，不是实现完成报告。**

后续以实际代码、自动化测试、执行证据和综合验收报告作为工程完成依据。