# MLT-FV-001：形式化验证总体架构规范

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-001 |
| 规范名称 | 形式化验证总体架构规范 |
| 英文名称 | Formal Verification Architecture Specification |
| 所属系列 | MLT-FV |
| 版本 | 1.1.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 适用产品 | Modlattice |
| 文档类型 | Architecture Specification |
| 前置规范 | MLT-ARCH 系列 |
| 后续规范 | MLT-FV-002～MLT-FV-014 |

---

## 1. 概述

### 1.1 建设背景

Modlattice 的核心产品流程是：

Requirement → Model → Prototype → Project

用户提交需求文档，由 AI Agent 理解需求，通过 MCP 工具调用建模能力，生成标准化模型，再利用 Prototype 和 Mapping 将模型转换为可运行工程。

随着模型复杂度、业务规则复杂度以及工程生成规模不断增加，仅依赖结构校验、静态分析和传统测试，已经无法充分保障整个工程生成过程的正确性。

尤其存在以下问题：

1. 模型结构正确不代表模型语义正确。
2. 单个模型正确不代表多个模型之间不存在冲突。
3. 模型满足需求不代表模型转换过程正确。
4. Mapping 配置正确不代表转换结果保持原有语义。
5. 项目能够成功构建不代表实现符合模型规范。
6. 测试通过不代表系统满足所有指定性质。

因此，Modlattice 需要建立独立的形式化验证体系。

### 1.2 建设目标

建立覆盖模型生命周期的形式化验证基础设施，使 Modlattice 能够：

- 定义模型的形式化语义。
- 将模型属性转换为可计算的逻辑命题。
- 自动生成证明义务。
- 调用专业形式化验证引擎。
- 检查模型之间的逻辑一致性。
- 验证模型转换的语义保持性质。
- 验证生成工程与模型规范的符合性。
- 保存可追溯、可复现、可独立检查的验证证据。

### 1.3 核心定位

Modlattice 是 AI Agent 驱动的模型工程平台。

形式化验证是其横向基础设施，而不是独立的定理证明产品。

Modlattice 不自行实现通用定理证明内核，而是建立统一的形式化语义、证明义务管理、验证引擎协调和证明证据管理能力。

核心原则：

**Modlattice 定义需要证明什么，专业验证引擎负责证明，独立检查机制负责确认证明结果可信。**

---

## 2. 设计原则

### 2.1 形式化语义优先

所有进入形式化验证流程的模型，必须具有明确的语义定义。

不能将自然语言描述、JSON Schema 或普通模型属性直接等同于形式化语义。

### 2.2 确定性内核与 AI 分离

AI Agent 可以：

- 理解需求。
- 提取形式化属性。
- 生成逻辑表达式。
- 创建证明义务。
- 生成证明脚本。
- 分析反例。
- 提出模型修正建议。

AI Agent 不可以：

- 自行宣布证明成功。
- 伪造验证引擎结果。
- 修改验证证据以改变结论。
- 绕过必要的验证流程。
- 将推测性结论标记为机器证明。

所有正式验证结论必须来自受控的验证执行过程。

### 2.3 验证与证明分级

不同模型采用不同强度的验证策略。

| 等级 | 名称 | 验证方式 |
|---|---|---|
| V0 | 结构验证 | Schema、类型、引用检查 |
| V1 | 逻辑验证 | 约束求解、一致性检查 |
| V2 | 模型验证 | 模型检查、状态空间分析 |
| V3 | 形式化证明 | 定理证明、机器检查 |
| V4 | 工程符合性证明 | 模型与实现之间的符合性验证 |

V0～V2 不应被描述为已经完成严格数学定理证明。

V4 也不代表对整个软件系统的绝对正确性证明，而是针对明确的模型与实现关系进行验证。

### 2.4 验证引擎可替换

形式化验证核心不依赖某一种特定工具。

不同验证引擎通过统一适配接口接入。

### 2.5 证明结果必须可追溯

所有证明结果必须关联：

- 模型标识。
- 模型版本。
- Model Baseline。
- 形式化属性版本。
- 证明义务标识。
- 验证引擎及版本。
- 验证配置。
- 输入摘要。
- 执行结果。
- 证明证据。

### 2.6 证明失败必须可解释

形式化验证不能只返回 PASS 或 FAIL。

应尽可能提供：

- 失败属性。
- 相关约束。
- 反例。
- 冲突关系。
- 失败位置。
- 引擎诊断信息。
- 建议修复方向。

### 2.7 渐进式引入

不要求所有模型都必须执行复杂数学证明。

根据模型类型、业务风险、复杂度和用户要求，选择适当的验证级别。

---

## 3. 系统总体架构

### 3.1 架构定位

形式化验证体系采用分层架构，独立于模型 Repository、Agent 和工程生成器。

主要由以下部分构成：

1. Formal Semantics Layer
2. Formal Property Layer
3. Proof Obligation Layer
4. Verification Orchestration Layer
5. Verification Engine Layer
6. Proof Evidence Layer

### 3.2 总体架构图

```mermaid
flowchart TB
    REQ["Requirement Documents"]
    AGENT["AI Agent"]
    MODEL["Standardized Model"]
    PROTOTYPE["Prototype / Mapping"]
    PROJECT["Generated Project"]

    subgraph FV["Formal Verification Infrastructure"]
        SEM["Formal Semantics"]
        PROP["Formal Properties"]
        PO["Proof Obligation Manager"]
        ORCH["Verification Orchestrator"]

        subgraph ENGINES["Verification Engines"]
            SMT["SMT Solver"]
            MC["Model Checker"]
            TP["Theorem Prover"]
            CUSTOM["Custom Verifier"]
        end

        EVIDENCE["Proof Evidence Manager"]
        TRUST["Proof Result Checker"]
    end

    REQ --> AGENT
    AGENT --> MODEL
    MODEL --> PROTOTYPE
    PROTOTYPE --> PROJECT

    MODEL --> SEM
    SEM --> PROP
    PROP --> PO
    PO --> ORCH

    ORCH --> SMT
    ORCH --> MC
    ORCH --> TP
    ORCH --> CUSTOM

    SMT --> TRUST
    MC --> TRUST
    TP --> TRUST
    CUSTOM --> TRUST

    TRUST --> EVIDENCE
    EVIDENCE --> MODEL
    EVIDENCE --> PROJECT
```

### 3.3 架构分层职责

#### 3.3.1 Formal Semantics Layer

负责定义标准化模型的形式化语义。

主要职责：

- 类型语义。
- 关系语义。
- 属性语义。
- 行为语义。
- 状态语义。
- 约束语义。
- 模型解释规则。

该层不负责执行具体证明。

#### 3.3.2 Formal Property Layer

负责定义需要验证的形式化属性。

包括：

- Axiom。
- Invariant。
- Theorem。
- Precondition。
- Postcondition。
- Safety Property。
- Liveness Property。
- Consistency Property。

所有属性必须具有明确的作用对象、语义范围和依赖假设。

#### 3.3.3 Proof Obligation Layer

负责将形式化属性转换为可执行的证明任务。

主要职责：

- 证明义务创建。
- 证明义务分类。
- 前置条件管理。
- 目标命题管理。
- 依赖关系管理。
- 证明义务状态管理。
- 证明义务与模型版本关联。

#### 3.3.4 Verification Orchestration Layer

负责协调验证任务。

主要职责：

- 验证引擎选择。
- 任务分发。
- 执行环境管理。
- 超时控制。
- 资源限制。
- 结果归一化。
- 失败处理。
- 验证任务审计。

#### 3.3.5 Verification Engine Layer

提供专业验证能力。

初始规划支持：

| 引擎 | 主要职责 |
|---|---|
| Z3 | SMT 约束求解 |
| Alloy | 关系模型与结构约束分析 |
| TLA+ / TLC | 状态机与时序性质验证 |
| Lean 4 | 严格定理证明 |
| Custom Verifier | Modlattice 专用确定性验证器 |

验证引擎通过适配器接入，不允许业务模型直接依赖某一种引擎的内部数据结构。

#### 3.3.6 Proof Evidence Layer

负责管理验证结果及其可信证据。

主要职责：

- 证明结果保存。
- 证明证据关联。
- 输入摘要管理。
- 执行过程记录。
- 引擎版本记录。
- 证明复现。
- 证据完整性校验。
- 历史结果查询。

---

## 4. 与 Modlattice 现有架构的关系

形式化验证体系是对现有模型工程架构的能力扩展，不改变 Modlattice 的核心产品流程。

### 4.1 与模型系统的关系

模型系统继续负责：

- 模型定义。
- 模型存储。
- 模型版本。
- Baseline 管理。
- 模型查询。
- 模型变更。

形式化验证系统负责：

- 解释模型语义。
- 分析模型性质。
- 创建证明义务。
- 执行形式化验证。
- 管理证明证据。

Repository 不承担语义证明职责。

### 4.2 与 Validation 的关系

现有 `validate_model` 继续承担模型结构和基础规则验证。

形式化验证扩展更深层的逻辑分析能力。

两者不能合并成一个含义模糊的验证接口。

### 4.3 与 Verification 的关系

现有 `verify_project` 继续承担工程验证。

未来可扩展：

- 模型与代码符合性检查。
- 模型不变量与实现行为一致性检查。
- 生成转换语义保持检查。
- 关键业务属性的实现级验证。

### 4.4 与 Prototype / Mapping 的关系

Prototype 和 Mapping 继续承担模型到工程产物的转换职责。

形式化验证体系负责检查转换前置条件、转换规则以及必要的语义保持性质。

不得将普通模板渲染成功等同于转换正确性证明。

### 4.5 与 Agent 的关系

Agent 是验证体系的使用者和协调者，而不是可信证明执行主体。

Agent 通过平台提供的正式能力提交验证请求。

所有验证结论必须由验证服务产生并保存。

### 4.6 与 MCP 的关系

MCP 是外部能力访问协议，不是形式化验证体系的内部架构中心。

MCP Server 可以暴露验证能力，但内部必须通过统一领域服务执行。

---

## 5. 核心业务流程

### 5.1 模型形式化验证流程

```mermaid
flowchart TD
    A["Receive Model Baseline"] --> B["Load Formal Semantics"]
    B --> C["Resolve Formal Properties"]
    C --> D["Generate Proof Obligations"]
    D --> E["Select Verification Engine"]
    E --> F["Execute Verification"]
    F --> G{"Result"}
    G -->|Proved| H["Check Proof Evidence"]
    G -->|Counterexample| I["Analyze Counterexample"]
    G -->|Unknown| J["Mark Inconclusive"]
    G -->|Timeout| K["Mark Timeout"]
    H --> L["Persist Evidence"]
    I --> M["Agent Suggests Correction"]
    M --> N["Create New Model Revision"]
    N --> A
```

### 5.2 模型转换验证流程

```mermaid
flowchart TD
    A["Model Baseline"] --> B["Resolve Prototype"]
    B --> C["Resolve Mapping"]
    C --> D["Check Preconditions"]
    D --> E{"Preconditions Satisfied?"}
    E -->|No| F["Reject Transformation"]
    E -->|Yes| G["Execute Transformation"]
    G --> H["Generate Artifact"]
    H --> I["Verify Transformation Properties"]
    I --> J{"Verification Result"}
    J -->|Pass| K["Persist Transformation Evidence"]
    J -->|Fail| L["Reject or Quarantine Artifact"]
```

### 5.3 工程符合性验证流程

```mermaid
flowchart TD
    A["Model Baseline"] --> B["Formal Contract"]
    B --> C["Generated Project"]
    C --> D["Extract Implementation Behavior"]
    D --> E["Compare with Model Contract"]
    E --> F{"Conformance"}
    F -->|Satisfied| G["Persist Conformance Evidence"]
    F -->|Violated| H["Report Violation"]
    F -->|Unknown| I["Require Further Analysis"]
```

---

## 6. 形式化验证等级

### 6.1 V0：结构验证

验证内容：

- Schema 合规性。
- 必填属性。
- 类型正确性。
- 引用完整性。
- 关系合法性。
- 基础约束。

典型技术：Schema Validator、Type Checker。

### 6.2 V1：逻辑验证

验证内容：

- 约束可满足性。
- 逻辑表达式一致性。
- 规则冲突。
- 条件覆盖。
- 基础不变量。

典型技术：SAT / SMT Solver。

### 6.3 V2：模型验证

验证内容：

- 状态转换合法性。
- 状态空间性质。
- 安全性质。
- 活性性质。
- 并发行为。
- 有界模型反例搜索。

典型技术：Alloy、TLA+、模型检查器。

### 6.4 V3：形式化证明

验证内容：

- 定理证明。
- 不变量归纳证明。
- 逻辑推导。
- 函数性质。
- 证明依赖检查。

典型技术：Lean 4 等交互式定理证明器。

### 6.5 V4：工程符合性验证

验证内容：

- 模型与实现契约一致性。
- 模型转换语义保持。
- 生成代码关键性质。
- 实现行为与形式化规范一致。

技术可以组合：

- 程序验证。
- 静态分析。
- 测试生成。
- SMT。
- 定理证明。
- 运行时监测。

V4 的结果必须明确声明被验证的程序范围、环境假设和性质范围。

### 6.6 验证等级选择原则

| 模型类别 | 默认建议等级 |
|---|---|
| 简单数据模型 | V0 |
| 领域模型 | V0～V1 |
| 业务规则模型 | V1 |
| 工作流与状态机 | V2 |
| 安全关键模型 | V2～V3 |
| 核心算法模型 | V3 |
| 高风险工程生成 | V2～V4 |

等级是验证能力要求，不是自动保证正确性的标签。

---

## 7. 核心领域对象

### 7.1 Formal Specification

形式化规范。

描述模型需要满足的数学性质、逻辑约束和验证目标。

主要属性：

- Specification ID。
- Subject Reference。
- Semantic Version。
- Formal Language。
- Assumptions。
- Properties。
- Dependencies。

### 7.2 Formal Property

形式化属性。

描述一个可以被验证的命题。

主要类型：

- Axiom。
- Invariant。
- Theorem。
- Precondition。
- Postcondition。
- Safety。
- Liveness。
- Consistency。

### 7.3 Proof Obligation

证明义务。

表示一个尚需被验证或证明的目标。

主要属性：

- Obligation ID。
- Subject。
- Property Reference。
- Assumptions。
- Goal。
- Verification Method。
- Priority。
- Status。

### 7.4 Verification Task

验证任务。

描述一次具体的验证执行。

主要属性：

- Task ID。
- Obligation Reference。
- Input Baseline。
- Engine。
- Engine Version。
- Configuration。
- Execution Status。
- Result。
- Evidence Reference。

### 7.5 Proof Evidence

证明证据。

记录验证结论及其可检查依据。

主要属性：

- Evidence ID。
- Subject Reference。
- Obligation Reference。
- Result。
- Engine Provenance。
- Input Digest。
- Proof Artifact。
- Assumptions。
- Verification Timestamp。

### 7.6 Proof Dependency

证明依赖。

记录一个证明依赖的其他命题、假设、定义或引理。

必须能够追溯依赖变化对证明结果的影响。

---

## 8. 验证结果与状态管理

### 8.1 标准结果

| 状态 | 定义 |
|---|---|
| PROVED | 目标命题获得可检查的证明 |
| DISPROVED | 找到能够违反目标命题的反例 |
| SATISFIABLE | 约束存在满足解 |
| UNSATISFIABLE | 约束不存在满足解 |
| UNKNOWN | 引擎无法确定 |
| TIMEOUT | 超过执行时间限制 |
| UNSUPPORTED | 当前引擎不支持 |
| ERROR | 执行发生错误 |
| NOT_CHECKED | 尚未执行验证 |

不同验证方法必须遵循各自的结果语义。

例如，SATISFIABLE 不等于 PROVED；对于不变量验证，发现一个满足模型也不能证明所有状态都满足该不变量。

### 8.2 状态约束

1. Agent 不得直接创建 PROVED 结果。
2. UNKNOWN 不得自动转换为 PROVED。
3. TIMEOUT 不得自动转换为 PROVED。
4. DISPROVED 必须尽可能关联反例。
5. 所有 PROVED 结果必须具备对应的验证依据。
6. 输入模型发生变化时，原证明不得自动视为适用于新版本。
7. 证明结果必须绑定实际执行的引擎和配置。
8. 缺少必要假设时不得将条件性证明解释为无条件证明。

### 8.3 证明失效

以下变化可能导致既有证明失效：

- 模型定义变化。
- 形式化语义变化。
- 形式化属性变化。
- 依赖公理变化。
- 证明所依赖的引理变化。
- 验证引擎或其可信配置变化。

系统必须建立证明依赖关系，支持失效传播与重新验证。

---

## 9. 验证引擎集成架构

### 9.1 统一适配器

所有外部验证引擎必须通过统一适配器接入。

逻辑接口：

```text
VerificationEngine
    ├── engine_id()
    ├── supported_languages()
    ├── supported_properties()
    ├── validate_input()
    ├── execute()
    ├── collect_result()
    └── collect_evidence()
```

以上是逻辑接口定义，不限定具体编程语言及实现方式。

### 9.2 引擎注册

每个引擎必须声明：

- 引擎标识。
- 引擎版本。
- 支持的形式化语言。
- 支持的属性类型。
- 输入格式。
- 输出格式。
- 资源需求。
- 超时限制。
- 结果语义。
- 证据能力。

### 9.3 引擎选择

引擎选择应综合考虑：

1. 证明目标类型。
2. 形式化语言。
3. 模型规模。
4. 计算资源。
5. 证明要求。
6. 可复现性要求。

不得仅根据引擎名称或优先级进行选择。

### 9.4 执行隔离

外部验证引擎应在受控执行环境中运行。

需要支持：

- CPU 限制。
- 内存限制。
- 执行超时。
- 文件系统隔离。
- 网络访问限制。
- 输入输出边界控制。
- 任务审计。

---

## 10. 证明可信性架构

### 10.1 信任原则

形式化证明的可信性取决于：

- 形式化模型是否正确。
- 假设是否合理。
- 逻辑表达是否准确。
- 验证引擎是否可信。
- 证明检查器是否可信。
- 输入与输出是否完整。
- 证明结果是否对应实际版本。

因此，Modlattice 不得将引擎返回的单个 PASS 字符串直接当作充分的证明证据。

### 10.2 证明检查

对于支持独立证明检查的引擎，应优先采用：

- 独立证明检查器。
- 内核级证明检查。
- 证明证书验证。
- 受控执行记录。
- 输入摘要核验。

对于不支持独立证明证书的模型检查或约束求解引擎，应明确记录其可信执行边界，不能将普通结果文件冒充定理证明证书。

### 10.3 假设管理

所有证明必须显式记录必要假设。

例如：

```text
Assumptions:
    A1: Order state is well-formed.
    A2: State transition is atomic.
    A3: Authorization context is valid.
```

最终结论只能在对应假设成立的范围内解释。

### 10.4 可信计算基础

建立 Trusted Computing Base（TCB）记录。

至少覆盖：

- 形式化语义解释器。
- 证明检查器。
- 验证引擎。
- 结果解析器。
- 证明证据管理机制。

需要区分可信计算基础与普通业务组件。

---

## 11. 证明证据与版本管理

### 11.1 Baseline 绑定

每份正式证明必须关联具体 Model Baseline。

不能仅关联模型名称。

### 11.2 证据完整性

证明证据应记录：

- 原始输入摘要。
- 形式化规范摘要。
- 引擎版本。
- 执行参数。
- 假设集合。
- 证明义务。
- 验证结果。
- 证据文件摘要。

### 11.3 证明复现

系统应支持基于原始输入和执行配置重新运行验证。

复现结果应与历史结果进行比较。

需要注意：相同输入不保证不同版本引擎、不同运行环境下产生完全相同的执行轨迹。

### 11.4 证明链

建立以下追溯链：

```text
Requirement
    ↓
Model Baseline
    ↓
Formal Specification
    ↓
Formal Property
    ↓
Proof Obligation
    ↓
Verification Task
    ↓
Proof Evidence
    ↓
Prototype / Mapping
    ↓
Generated Project
    ↓
Conformance Evidence
```

证明链应支持从需求追踪到验证结论，也支持从验证结论反向定位其来源。

---

## 12. 与 AI Agent 的协作规范

### 12.1 Agent 职责

Agent 负责：

- 识别可形式化的需求。
- 提议形式化属性。
- 生成逻辑表达式。
- 创建证明义务。
- 选择建议验证方法。
- 调用验证工具。
- 分析验证失败。
- 提出模型修正建议。

### 12.2 验证服务职责

验证服务负责：

- 形式化输入检查。
- 证明义务管理。
- 验证引擎调用。
- 验证执行控制。
- 结果解析。
- 证据生成。
- 结果持久化。

### 12.3 Agent 与验证服务的边界

Agent 可以提出证明，但不能自行签发证明结果。

Agent 可以解释反例，但不能修改原始反例证据。

Agent 可以提出修正，但必须创建新的模型 Revision。

### 12.4 反例驱动修正

当验证引擎发现反例时：

1. 保存原始反例。
2. 关联对应证明义务。
3. 提供给 Agent 分析。
4. Agent 提出修正建议。
5. 用户或授权流程批准修改。
6. 创建新模型 Revision。
7. 重新生成证明义务。
8. 执行新一轮验证。

不得通过修改证明目标来掩盖原有模型缺陷。

---

## 13. 安全与治理要求

形式化验证体系必须具备以下安全能力：

1. 外部验证脚本执行隔离。
2. 防止恶意模型输入导致资源耗尽。
3. 防止验证结果伪造。
4. 防止证明证据被静默篡改。
5. 验证引擎版本治理。
6. 验证任务权限管理。
7. 敏感模型数据保护。
8. 证明证据访问审计。
9. 证明结果失效管理。
10. 外部引擎依赖与供应链安全管理。

形式化证明不能替代平台本身的安全治理。

---

## 14. 非目标与架构边界

本规范明确不要求：

1. Modlattice 自行实现 Lean、Z3 等证明内核。
2. 所有模型必须执行严格数学证明。
3. 所有业务需求必须转换成一阶逻辑。
4. 所有生成代码必须进行完整形式化验证。
5. Agent 直接负责证明结果可信性。
6. MCP 成为内部形式化验证核心。
7. 形式化验证替代传统测试。
8. 形式化验证自动保证需求完整性。
9. 形式化证明自动保证真实运行环境安全。
10. 通过单一引擎覆盖所有验证场景。

Modlattice 应通过组合验证技术建立工程可信度，而不是追求单一技术的全面覆盖。

---

## 15. 质量属性要求

| 质量属性 | 要求 |
|---|---|
| 可扩展性 | 能够接入新的验证引擎 |
| 可替换性 | 引擎实现不影响核心领域模型 |
| 可追溯性 | 验证结果关联具体 Baseline |
| 可复现性 | 支持重新执行验证 |
| 可解释性 | 失败结果能够关联原因 |
| 隔离性 | 外部引擎执行受到资源限制 |
| 一致性 | 验证结果遵循统一语义 |
| 可审计性 | 验证操作完整记录 |
| 可演进性 | 支持新增形式化语言与属性类型 |
| 可靠性 | 未完成验证不得错误标记为成功 |

---

## 16. 验收标准

本规范的架构验收必须满足以下要求：

### AC-01：职责分离

形式化验证能力独立于 Repository、Agent 和 Project Generator。

### AC-02：形式化语义

存在统一的形式化语义层设计。

### AC-03：证明义务

能够将形式化属性转换为独立管理的证明义务。

### AC-04：引擎适配

能够通过统一适配机制接入不同验证引擎。

### AC-05：结果标准化

不同引擎的执行结果能够映射到统一结果模型，同时保留引擎原生语义。

### AC-06：证据管理

证明结果能够关联模型版本、Baseline、引擎版本及输入摘要。

### AC-07：证明可信性

能够区分机器可检查证明、模型检查结果、约束求解结果和普通测试结果。

### AC-08：Agent 边界

Agent 无权伪造或直接签发 PROVED 结果。

### AC-09：反例处理

验证失败能够关联反例或诊断证据，并支持新 Revision 修正。

### AC-10：渐进式验证

能够根据验证等级选择合适的验证方式。

### AC-11：转换验证

架构支持独立验证 Model → Prototype/Mapping → Project 的转换性质。

### AC-12：工程符合性

架构支持模型规范与生成代码之间的符合性验证。

---

## 17. 后续规范规划

本规范建立总体架构，后续规范负责具体领域设计。

| 编号 | 名称 | 核心职责 |
|---|---|---|
| MLT-FV-001 | 形式化验证总体架构规范 | 总体架构与边界 |
| MLT-FV-002 | 形式化语义规范 | 类型、逻辑、状态语义 |
| MLT-FV-003 | 形式化属性规范 | 公理、定理、不变量 |
| MLT-FV-004 | 证明义务管理规范 | Proof Obligation |
| MLT-FV-005 | 验证引擎集成规范 | 引擎适配与协调 |
| MLT-FV-006 | 模型一致性证明规范 | 模型间一致性 |
| MLT-FV-007 | 模型精化与转换证明规范 | Mapping 语义保持 |
| MLT-FV-008 | 模型行为与时序性质验证规范 | 行为/时序性质与状态空间预算 |
| MLT-FV-009 | 形式化验证结果可信度与证据治理规范 | 结果可信度、证据与追溯 |
| MLT-FV-010 | 增量形式化验证与变更影响分析规范 | 增量验证与依赖图 |
| MLT-FV-011 | 形式化验证覆盖率与验证充分性规范 | 覆盖率与充分性度量 |
| MLT-FV-012 | 形式化验证风险分析与验证策略规范 | 风险与验证策略 |
| MLT-FV-013 | 形式化验证增量分析与变更影响规范 | 增量分析细化（与 MLT-FV-010 合并治理，见 MLT-PLAN-FV-001 C13） |
| MLT-FV-014 | 形式化验证生命周期与治理规范 | 生命周期门禁与治理 |

---

## 18. 架构决策

### ADR-FV-001：形式化验证采用独立基础设施

决定：形式化验证作为 Modlattice 的独立横向基础设施。

理由：避免验证职责散落在 Agent、Repository 和 Generator 中。

### ADR-FV-002：采用统一形式化语义层

决定：建立独立于具体验证引擎的中立语义模型。

理由：避免模型体系绑定特定数学工具。

### ADR-FV-003：采用 Proof Obligation 驱动机制

决定：所有正式证明任务必须通过证明义务管理机制组织。

理由：实现验证目标的显式化、标准化和可追溯。

### ADR-FV-004：采用多引擎架构

决定：支持 SMT、模型检查和定理证明等不同验证技术。

理由：不同问题需要不同的形式化方法。

### ADR-FV-005：证明结果必须具有证据

决定：正式证明结果必须绑定具体输入、属性、假设和验证过程。

理由：保证证明结论能够被独立检查。

### ADR-FV-006：Agent 不属于可信证明内核

决定：Agent 负责生成和协调证明任务，验证服务负责执行和确认结果。

理由：防止生成式 AI 的非确定性影响证明可信性。

### ADR-FV-007：采用分级验证策略

决定：根据模型风险和验证目标选择 V0～V4 验证等级。

理由：控制验证成本，避免形式化证明成为普通模型工程的使用障碍。

### ADR-FV-008：将模型转换正确性纳入长期目标

决定：将 Mapping 和生成过程的语义保持验证纳入 Modlattice 形式化验证体系。

理由：保证形式化验证覆盖模型到工程产物的核心价值链。

---

## 19. 最终架构结论

Modlattice 形式化验证体系的核心不是增加一个 Proof 命令，也不是简单接入 Lean 或 Z3。

真正需要建立的是：

1. 具有明确语义的模型。
2. 可以机器表达的形式化属性。
3. 可以独立管理的证明义务。
4. 可以组合的专业验证引擎。
5. 可以检查的证明结果。
6. 可以追溯的证明证据。
7. 覆盖模型转换和工程生成的验证链。

最终形成：

**Requirement → Model → Formal Semantics → Proof Obligations → Verification → Prototype / Mapping → Project → Conformance Evidence**

Modlattice 应当以此为基础，逐步实现从 AI 驱动模型生成到可验证工程生成的技术演进。

**本规范确立 Modlattice 形式化验证体系的总体架构基线。后续所有 MLT-FV 规范必须遵循本规范定义的架构边界、职责划分、可信性原则和验证分级机制。**

---

## 20. 变更记录

| 编号 | 版本 | 日期 | 变更 | 依据 |
|---|---|---|---|---|
| CH-001 | 1.0.0 → 1.1.0 | 2026-12-21 | §17 后续规范规划表的 FV-008~012 名称对齐实际交付文件标题，新增 FV-013/FV-014 两行；元数据「后续规范」范围 012 → 014 | 承接 MLT-PLAN-FV-001 §9.1 REV-016 / §10 C14 的 FV-P0 定向修订；能力定义与架构边界未变，仅校正规划表与实际系列的一致性 |