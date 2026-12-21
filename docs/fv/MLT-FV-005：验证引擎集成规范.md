# MLT-FV-005：验证引擎集成规范
（Verification Engine Integration Specification）

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-005 |
| 规范名称 | 验证引擎集成规范 |
| 英文名称 | Verification Engine Integration Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属体系 | Modlattice Formal Verification |
| 前置规范 | MLT-FV-001、MLT-FV-002、MLT-FV-003、MLT-FV-004 |
| 后续规范 | MLT-FV-006 |
| 规范类型 | 核心技术架构规范 |

## 2. 规范目标

### 2.1 建设目标

建立统一的验证引擎集成架构，使 Modlattice 能够调用专业形式化验证工具完成不同类型的验证任务。

本规范解决：

1. 如何抽象不同验证引擎的能力。
2. 如何定义统一的 Engine Adapter。
3. 如何将 Modlattice 形式化语义映射到外部验证工具。
4. 如何标准化验证任务输入与执行结果。
5. 如何管理不同引擎的能力边界。
6. 如何验证外部工具返回结果的可信性。
7. 如何保存证明工件、反例和执行日志。
8. 如何支持多引擎协作。
9. 如何管理引擎版本、兼容性和生命周期。
10. 如何防止外部引擎执行结果被错误解释。

### 2.2 核心定位

Modlattice 不以重新实现所有形式化验证算法为目标。

其职责是：

- 定义统一形式化语义。
- 识别需要验证的属性。
- 生成标准化证明义务。
- 将证明义务映射为引擎可理解的输入。
- 调度专业验证工具。
- 检查和解释执行结果。
- 管理验证证据及其可信边界。

专业验证引擎负责其擅长的求解、模型检查或定理证明工作。

### 2.3 架构原则

1. 引擎无关：核心领域模型不依赖具体引擎。
2. 能力驱动：引擎选择依据能力，而不是工具名称。
3. 语义显式：映射必须声明语义限制。
4. 输入可追溯：所有引擎输入关联原始证明义务。
5. 结果可检查：外部返回结果必须经过适配和校验。
6. 失败可解释：未知、超时、不支持和错误必须区分。
7. 安全隔离：外部工具运行在受控执行环境。
8. 可扩展：新增引擎不得破坏既有引擎契约。

## 3. 总体架构

### 3.1 架构分层

```mermaid
flowchart TB
    A[Formal Property] --> B[Proof Obligation]
    B --> C[Verification Orchestrator]

    C --> D[Capability Registry]
    C --> E[Engine Selection]
    C --> F[Verification Plan]

    F --> G[Semantic Translation Layer]
    G --> H[Engine Adapter Layer]

    H --> I[Z3 Adapter]
    H --> J[Alloy Adapter]
    H --> K[TLA+/TLC Adapter]
    H --> L[Lean Adapter]
    H --> M[Custom Adapter]

    I --> N[Execution Sandbox]
    J --> N
    K --> N
    L --> N
    M --> N

    N --> O[Result Normalizer]
    O --> P[Result Validator]
    P --> Q[Proof Evidence Manager]
```

### 3.2 架构组件

| 组件 | 职责 |
|---|---|
| Verification Orchestrator | 验证任务编排 |
| Capability Registry | 引擎能力注册 |
| Engine Selector | 引擎选择 |
| Verification Planner | 验证执行计划 |
| Semantic Translator | 形式化语义转换 |
| Engine Adapter | 外部工具适配 |
| Execution Sandbox | 安全执行环境 |
| Result Normalizer | 结果标准化 |
| Result Validator | 结果可信性检查 |
| Proof Evidence Manager | 证据登记与管理 |

### 3.3 组件边界

核心领域对象不允许直接依赖：

- Z3 API。
- Alloy API。
- TLC 内部类。
- Lean 内部实现。
- 特定操作系统的执行路径。
- 特定求解器的私有结果结构。

所有外部依赖必须通过适配层进入系统。

## 4. 验证引擎统一抽象

### 4.1 VerificationEngine

验证引擎是提供一种或多种形式化验证能力的执行组件。

统一抽象：

\[
Engine=\langle ID,CAP,IN,OUT,EXEC,TRUST\rangle
\]

其中：

- ID：引擎标识。
- CAP：能力集合。
- IN：输入协议。
- OUT：输出协议。
- EXEC：执行契约。
- TRUST：可信性声明。

### 4.2 引擎基本信息

```yaml
engine:
  engine_id: "z3"
  display_name: "Z3 SMT Solver"

  category: "SMT_SOLVER"

  version:
    supported: "configured-version"
    compatibility_policy: "PINNED"

  capabilities:
    - "SMT_SOLVING"
    - "ARITHMETIC_REASONING"
    - "BOOLEAN_REASONING"
    - "MODEL_GENERATION"

  input_formats:
    - "SMT-LIB2"

  output_formats:
    - "SMT_RESULT"
    - "MODEL"
    - "UNSAT_CORE"

  execution:
    mode: "PROCESS"
    isolation: "SANDBOX_REQUIRED"

  trust:
    result_validation: "REQUIRED"
    artifact_verification: "CAPABILITY_DEPENDENT"

  status: "ENABLED"
```

版本信息必须来自实际安装和注册结果，不能使用示例占位符作为生产配置。

### 4.3 引擎分类

| 类别 | 主要职责 |
|---|---|
| SMT_SOLVER | 约束及逻辑求解 |
| MODEL_CHECKER | 状态空间和行为模型检查 |
| THEOREM_PROVER | 定理证明 |
| STATIC_ANALYZER | 静态代码性质分析 |
| CUSTOM_VALIDATOR | 专用模型规则验证 |

不同类别可以提供重叠能力，但不能因此视为语义等价。

## 5. 引擎能力声明

### 5.1 Capability Model

引擎必须声明自身支持的验证能力。

建议能力目录：

```text
STRUCTURAL_VALIDATION
TYPE_CHECKING
BOOLEAN_REASONING
INTEGER_ARITHMETIC
REAL_ARITHMETIC
ARRAY_REASONING
BIT_VECTOR_REASONING
RELATIONAL_REASONING
SATISFIABILITY_CHECKING
MODEL_GENERATION
COUNTEREXAMPLE_GENERATION
STATE_SPACE_EXPLORATION
INVARIANT_CHECKING
TEMPORAL_PROPERTY_CHECKING
LIVENESS_CHECKING
INDUCTIVE_REASONING
THEOREM_PROVING
PROOF_TERM_GENERATION
PROOF_ARTIFACT_EXPORT
CODE_PROPERTY_ANALYSIS
```

能力声明必须进一步描述适用的逻辑理论、数据类型、限制及执行配置。

### 5.2 能力描述结构

```yaml
capability:
  capability_id: "INVARIANT_CHECKING"

  supported:
    value: true

  scope:
    state_space: "FINITE"

  constraints:
    - "MODEL_MUST_BE_FINITE"

  limitations:
    - "NO_UNBOUNDED_STATE_SPACE_COMPLETENESS"

  evidence:
    counterexample: true
    proof_artifact: false
```

`true` 不能被理解为对该能力所有输入和所有规模均可保证成功。

### 5.3 能力等级

建议：

| 等级 | 含义 |
|---|---|
| NATIVE | 原生支持 |
| TRANSLATED | 通过语义转换支持 |
| LIMITED | 有明确范围限制 |
| EXPERIMENTAL | 实验性支持 |
| UNSUPPORTED | 不支持 |

能力等级必须与验证结果分离。

## 6. Engine Adapter 规范

### 6.1 设计目标

Engine Adapter 是 Modlattice 与外部验证工具之间的标准化适配组件。

每个适配器负责：

- 输入转换。
- 引擎调用。
- 执行状态管理。
- 输出解析。
- 结果标准化。
- 工件提取。
- 错误处理。

### 6.2 统一接口

建议定义：

```text
VerificationEngineAdapter

  describeCapabilities()

  checkCompatibility(request)

  translate(request)

  validateInput(input)

  execute(task)

  poll(taskId)

  cancel(taskId)

  normalizeResult(rawResult)

  extractArtifacts(rawResult)

  healthCheck()
```

接口属于架构契约。具体语言接口、异步机制和序列化形式由实现技术架构决定。

### 6.3 适配器执行流程

```mermaid
sequenceDiagram
    participant O as Orchestrator
    participant A as Engine Adapter
    participant T as Translator
    participant E as External Engine
    participant V as Result Validator
    participant P as Evidence Manager

    O->>A: Submit Verification Task
    A->>A: Check Compatibility
    A->>T: Translate Formal Input
    T-->>A: Engine Input
    A->>A: Validate Input
    A->>E: Execute
    E-->>A: Raw Result
    A->>A: Normalize Result
    A->>V: Validate Result
    V-->>A: Validation Assessment
    A->>P: Register Evidence
    P-->>O: Evidence Reference
```

### 6.4 适配器隔离

一个引擎适配器的异常不得影响其他引擎的正常运行。

必须支持：

- 独立超时。
- 独立资源限制。
- 进程退出检测。
- 异常输出处理。
- 任务取消。
- 版本兼容性检查。

## 7. 语义转换规范

### 7.1 转换原则

Modlattice 使用统一形式化语义描述属性和证明义务，而不同验证引擎具有不同的表达能力。

因此需要建立：

\[
MLT\text{-}Formal
\rightarrow
Engine\text{-}Specific\ Language
\]

转换不得默认保持全部语义。

### 7.2 Semantic Mapping

每次转换必须声明：

- 源语义版本。
- 目标语言及版本。
- 类型映射。
- 操作符映射。
- 量词映射。
- 时间语义映射。
- 数值精度策略。
- 未支持表达式。
- 近似或抽象规则。
- 转换验证策略。

### 7.3 转换结果分类

| 类型 | 含义 |
|---|---|
| EXACT | 在声明语义范围内保持等价 |
| SOUND_APPROXIMATION | 保持规定方向的可靠性，但可能不完备 |
| INCOMPLETE_TRANSLATION | 存在未映射部分 |
| UNSUPPORTED | 无法转换 |

SOUND_APPROXIMATION 必须明确其可靠性方向。

例如：

- 过近似可能产生额外反例，但在适当条件下可用于证明安全性质。
- 欠近似可以发现具体可达行为，但未发现反例不能证明不存在其他反例。

不能将近似转换的结果直接解释为与原模型完全等价。

### 7.4 类型映射

| MLT 类型 | 可能的引擎表达 |
|---|---|
| Boolean | Bool |
| Integer | Int |
| Decimal | Real 或受约束的整数缩放表示 |
| Enumeration | 枚举或有限常量 |
| Record | 结构体、元组或关系 |
| Set | 集合或关系 |
| List | 序列或索引数组 |
| Map | 数组、关系或函数 |
| State | 状态变量或记录 |
| Reference | 标识符或关系 |

Decimal 映射必须明确精度和舍入语义。

如果目标引擎无法表达源类型的语义，应拒绝转换或显式声明近似。

### 7.5 转换审计

每次转换生成 Mapping Record：

```yaml
mapping_record:
  mapping_id: "MAP-001"

  source:
    obligation_id: "PO-ORDER-001"
    semantic_version: "1.0"

  target:
    engine_id: "z3"
    language: "SMT-LIB2"

  mapping:
    status: "EXACT"
    ruleset_version: "1.0.0"

  limitations: []

  artifacts:
    input_hash: "sha256:..."
```

以上摘要仅为字段示例，实际值必须由执行系统计算。

## 8. 专业验证引擎集成策略

### 8.1 Z3

<text weight="semibold">定位：SMT 约束求解引擎。</text>

<text weight="medium">适用场景</text>

- 布尔逻辑约束。
- 整数及实数算术。
- 线性约束。
- 部分非线性约束。
- 数组和位向量。
- 可满足性分析。
- 反例模型生成。

<text weight="medium">集成方式</text>

- 采用 SMT-LIB2 作为标准交换格式。
- 通过独立进程或受控绑定调用。
- 标准化 SAT、UNSAT、UNKNOWN 等结果。
- 保存输入脚本、模型及必要诊断信息。

<text weight="medium">限制</text>

Z3 的 SAT 仅说明给定约束存在满足解；UNSAT 是否能够支持某个证明，取决于构造的查询是否正确。

不能将任意 UNSAT 结果解释为原始属性已证明。

### 8.2 Alloy Analyzer

<text weight="semibold">定位：关系建模与有限范围分析。</text>

<text weight="medium">适用场景</text>

- 实体和关系约束。
- 多重性与基数约束。
- 关系结构一致性。
- 有限范围反例搜索。
- 架构和领域结构分析。

<text weight="medium">集成方式</text>

- 将关系模型映射到 Alloy。
- 明确 Scope 配置。
- 记录搜索范围。
- 保存反例实例和分析结果。

<text weight="medium">限制</text>

有限 Scope 内未发现反例，不意味着在无限范围内不存在反例。

必须将搜索范围纳入证据。

### 8.3 TLA+/TLC

<text weight="semibold">定位：状态系统和时序性质模型检查。</text>

<text weight="medium">适用场景</text>

- 状态转换系统。
- 并发行为。
- 分布式协议。
- 状态不变量。
- 安全性质。
- 活性性质。

<text weight="medium">集成方式</text>

- 将模型转换为 TLA+ 规格。
- 通过 TLC 执行模型检查。
- 管理状态空间和约束配置。
- 保存反例轨迹。
- 记录公平性和时序假设。

<text weight="medium">限制</text>

TLC 的完整检查能力受到模型有限性、状态空间规模和配置的限制。

状态空间检查完成必须与证明无限状态系统的一般性质区分。

### 8.4 Lean 4

<text weight="semibold">定位：交互式及机器检查定理证明。</text>

<text weight="medium">适用场景</text>

- 数学性质。
- 复杂逻辑命题。
- 定义与定理关系。
- 归纳证明。
- 模型语义性质。
- 需要可检查证明项的关键结论。

<text weight="medium">集成方式</text>

- 生成或管理 Lean 声明。
- 建立受控项目和依赖环境。
- 编译并检查证明项。
- 保存证明源文件和依赖版本。
- 记录 Lean 版本及相关库版本。

<text weight="medium">限制</text>

Lean 中的定理证明只在其形式化定义、假设和公理体系内成立。

使用不可信公理、占位证明或不受允许的逃逸机制，会削弱证明结论的可信性。

正式证据必须检查相关公理依赖及项目构建环境。

### 8.5 引擎能力对比

| 引擎 | 约束求解 | 关系模型 | 状态检查 | 定理证明 |
|---|---|---|---|---|
| Z3 | 强 | 有限支持 | 非主要用途 | 非主要用途 |
| Alloy | 有限范围分析 | 强 | 有限范围分析 | 非主要用途 |
| TLA+/TLC | 受模型约束 | 非主要用途 | 强 | 非主要用途 |
| Lean 4 | 通过逻辑形式化表达 | 需自行建模 | 可形式化证明 | 强 |

以上是职责定位，不代表工具只能处理表格中的单一任务。

## 9. 统一输入协议

### 9.1 VerificationRequest

```yaml
verification_request:
  request_id: "VR-001"

  obligation:
    obligation_id: "PO-ORDER-001"
    obligation_version: "1.0.0"

  context:
    model_id: "order-domain"
    baseline_id: "BL-ORDER-001"
    semantic_version: "1.0"

  goal:
    language: "MLT-FORMAL"
    expression: "..."

  assumptions:
    - "ASSUME-ORDER-001"

  engine_requirement:
    capabilities:
      - "INVARIANT_CHECKING"

    selection: "AUTO"

  execution:
    timeout_seconds: 120
    memory_limit_mb: 2048

  evidence:
    required: true
    counterexample: true
    raw_output: true
```

### 9.2 输入检查

提交引擎前必须检查：

1. 请求结构完整。
2. 证明义务存在。
3. 属性版本有效。
4. Baseline 存在。
5. 语义版本兼容。
6. 假设引用有效。
7. 目标表达式有效。
8. 引擎能力满足要求。
9. 资源预算符合策略。
10. 证据策略明确。

### 9.3 输入不可变性

任务开始执行后，实际输入应形成不可变快照。

执行过程不得因原始模型或属性被修改而发生隐式变化。

## 10. 统一输出协议

### 10.1 VerificationResult

```yaml
verification_result:
  result_id: "VR-RESULT-001"

  request_id: "VR-001"
  obligation_id: "PO-ORDER-001"

  execution:
    engine_id: "z3"
    engine_version: "configured-version"
    status: "COMPLETED"

  result:
    status: "PROVED"
    confidence: null

  scope:
    baseline_id: "BL-ORDER-001"
    semantic_version: "1.0"

  artifacts:
    input_hash: "sha256:..."
    output_hash: "sha256:..."

  diagnostics: []
```

`confidence` 不作为形式化证明结果的替代指标。机器证明的成立与否必须依据正式逻辑语义及证据检查，而不是模型自评置信度。

### 10.2 标准结果状态

| 状态 | 含义 |
|---|---|
| PROVED | 已获得符合要求的证明结果 |
| DISPROVED | 已发现反例 |
| UNKNOWN | 无法确定 |
| UNSUPPORTED | 引擎不支持 |
| TIMEOUT | 超时 |
| ERROR | 执行异常 |

### 10.3 结果映射规则

引擎原始结果必须结合：

- 任务目标。
- 查询构造方式。
- 引擎语义。
- 搜索范围。
- 近似策略。
- 执行完整性。

进行解释。

不得只根据返回字符串映射为 PROVED。

## 11. 结果可信性验证

### 11.1 可信检查层次

建议分为：

| 等级 | 检查内容 |
|---|---|
| T0 | 原始执行输出完整性 |
| T1 | 输入和输出关联正确 |
| T2 | 结果语义映射正确 |
| T3 | 证明工件可独立检查 |
| T4 | 可信计算基础和依赖经过审计 |

等级表示证据检查深度，不应被理解为所有引擎均能提供同一种证明工件。

### 11.2 独立检查

对于能够输出可检查证明工件的引擎，应优先考虑独立检查。

对于主要提供模型检查结果的引擎，应检查：

- 输入模型。
- 搜索配置。
- 完整执行状态。
- 状态空间范围。
- 结果报告。
- 反例轨迹（如有）。

不能将缺少独立证明工件的工具强行描述为具有可独立检查的数学证明证书。

### 11.3 可信性声明

每个验证结果必须能够说明：

- 使用什么引擎。
- 在什么版本运行。
- 采用什么语义映射。
- 使用哪些假设。
- 验证了什么目标。
- 覆盖了什么范围。
- 有哪些限制。
- 是否存在独立检查工件。

## 12. 多引擎协作

### 12.1 协作目标

对于复杂属性，可以组合多个专业引擎完成验证。

例如：

```text
Formal Property
    |
    v
Proof Obligation
    |
    +--> Alloy：关系结构分析
    |
    +--> Z3：算术和约束求解
    |
    +--> TLA+/TLC：状态及行为分析
    |
    +--> Lean 4：关键逻辑定理证明
```

### 12.2 协作模式

| 模式 | 说明 |
|---|---|
| PARALLEL | 多个引擎并行验证 |
| SEQUENTIAL | 前一个引擎完成后再执行下一个 |
| PIPELINE | 一个引擎输出作为另一个引擎输入 |
| CROSS_CHECK | 多引擎验证相同目标 |
| FALLBACK | 主引擎不支持时切换备用引擎 |

### 12.3 结果组合

必须为每种组合模式定义逻辑规则。

例如：

- 所有必要子目标均证明，且组合规则有效，才能证明整体目标。
- 任一有效反例可以否定对应的全称安全性质。
- 多引擎结果冲突时必须进入结果冲突处理流程。
- UNKNOWN 不得通过其他无关任务的 PROVED 抵消。

### 12.4 语义一致性

多引擎协作前必须确保：

- 输入目标具有相同语义。
- 假设集合一致或具有明确的包含关系。
- 模型 Baseline 一致。
- 转换规则已登记。
- 结果组合规则有效。

否则不能将不同引擎的结果合并成一个统一证明结论。

## 13. 执行环境与安全

### 13.1 执行隔离

外部验证引擎应运行在受控环境中。

支持的隔离方式可包括：

- 独立进程。
- 容器。
- 受限执行环境。
- 专用工作目录。

具体隔离方式由部署平台决定。

### 13.2 安全要求

1. 不可信模型不得直接执行任意系统命令。
2. 引擎进程必须具有明确的资源限制。
3. 外部依赖必须经过版本和来源管理。
4. 引擎输出必须进行结构化解析。
5. 临时文件必须进行生命周期管理。
6. 验证任务必须支持取消。
7. 外部引擎不得获得非必要系统权限。
8. 验证日志不得泄露不必要的敏感信息。
9. 引擎故障不得影响核心模型数据。
10. 证明证据必须具备完整性保护。

### 13.3 供应链治理

必须记录：

- 引擎发行版本。
- 下载或安装来源。
- 二进制摘要。
- 依赖版本。
- 许可证信息。
- 已知安全风险。
- 兼容性测试结果。

## 14. 引擎生命周期管理

### 14.1 生命周期状态

```text
DISCOVERED
    |
    v
INSTALLED
    |
    v
CONFIGURED
    |
    v
VALIDATED
    |
    v
ENABLED
    |
    v
DISABLED / DEPRECATED
    |
    v
REMOVED
```

### 14.2 生命周期要求

- 新引擎必须先完成能力声明。
- 必须完成适配器契约测试。
- 必须完成输入输出兼容性测试。
- 必须验证结果映射规则。
- 版本升级必须执行回归验证。
- 移除引擎前必须检查历史证据依赖。

### 14.3 版本策略

正式验证任务应固定实际引擎版本。

升级策略分为：

- PATCH：修复性更新。
- MINOR：兼容能力扩展。
- MAJOR：可能影响语义或执行行为的升级。

具体版本变化是否影响既有证据，需要结合工具变更、配置和可信性策略评估。

## 15. 可观测性与运维

### 15.1 监控指标

建议监控：

- 引擎调用次数。
- 各类结果数量。
- 平均执行时间。
- 超时比例。
- 资源使用情况。
- 引擎异常率。
- 任务排队时间。
- 证明义务积压数量。
- 反例产生数量。
- 结果验证失败数量。

### 15.2 诊断信息

每次执行至少记录：

- Trace ID。
- Task ID。
- Engine ID。
- 输入摘要。
- 执行参数。
- 启动时间。
- 完成时间。
- 退出状态。
- 原始输出引用。
- 标准化诊断。

### 15.3 故障处理

引擎不可用时：

1. 标记引擎健康状态。
2. 暂停向其提交新任务。
3. 保留已有任务记录。
4. 根据策略取消或恢复任务。
5. 检查是否存在兼容的备用引擎。
6. 无备用引擎时保留 UNKNOWN 或 ERROR。
7. 恢复后执行健康检查。

## 16. 推荐能力接口

建议通过统一接口提供以下操作：

| 操作 | 说明 |
|---|---|
| `register_engine` | 注册验证引擎 |
| `describe_engine` | 查询引擎能力 |
| `list_engines` | 获取可用引擎 |
| `validate_engine` | 验证引擎配置 |
| `check_compatibility` | 检查任务兼容性 |
| `plan_engine_execution` | 规划执行方案 |
| `execute_verification` | 执行验证 |
| `get_execution_result` | 获取验证结果 |
| `get_engine_artifacts` | 获取证明工件 |
| `cancel_engine_task` | 取消验证任务 |
| `health_check_engine` | 检查引擎健康状态 |

以上为逻辑能力定义，不规定必须采用特定 REST、CLI 或 MCP 协议。

## 17. 非目标

本规范不负责：

1. 实现 Z3、Alloy、TLC 或 Lean。
2. 定义所有形式化逻辑语言。
3. 定义 Formal Property 元模型。
4. 定义 Proof Obligation 的生成规则。
5. 定义模型转换正确性的完整证明方法。
6. 定义生成工程的全部符合性检查。
7. 代替外部工具自身的安全审计。

## 18. 验收标准

| 编号 | 验收要求 | 优先级 |
|---|---|---|
| AC-001 | 建立统一 VerificationEngine 抽象 | P0 |
| AC-002 | 支持引擎能力声明与注册 | P0 |
| AC-003 | 建立统一 Engine Adapter 契约 | P0 |
| AC-004 | 支持引擎能力匹配和兼容性检查 | P0 |
| AC-005 | 建立统一验证请求结构 | P0 |
| AC-006 | 建立统一结果标准化结构 | P0 |
| AC-007 | 支持形式化语义转换及映射记录 | P0 |
| AC-008 | 转换必须声明精确性和近似限制 | P0 |
| AC-009 | 支持 Z3 适配器 | P0 |
| AC-010 | 支持 Alloy 适配器 | P1 |
| AC-011 | 支持 TLA+/TLC 适配器 | P1 |
| AC-012 | 支持 Lean 4 适配器 | P1 |
| AC-013 | 支持独立执行和资源隔离 | P0 |
| AC-014 | 支持引擎原始结果及标准化结果保存 | P0 |
| AC-015 | 支持结果语义和可信性检查 | P0 |
| AC-016 | 支持反例及证明工件提取 | P0 |
| AC-017 | 支持多引擎协作及组合规则 | P1 |
| AC-018 | 支持引擎版本和兼容性管理 | P0 |
| AC-019 | 支持引擎健康检查与故障隔离 | P1 |
| AC-020 | 引擎异常不得直接影响模型数据完整性 | P0 |

## 19. 架构决策记录（ADR）

### ADR-FV-031：采用统一验证引擎抽象

**决策：** 所有专业验证工具通过统一 VerificationEngine 接入。

**理由：** 防止 Modlattice 核心架构与具体工具深度耦合。

### ADR-FV-032：采用能力声明式引擎选择

**决策：** 根据验证任务需要的能力选择引擎。

**理由：** 工具名称无法充分表达实际支持的逻辑理论和验证范围。

### ADR-FV-033：采用独立语义转换层

**决策：** 形式化语义转换不放在引擎适配器内部作为不可见逻辑处理。

**理由：** 保证语义映射可追踪、可审查、可复用。

### ADR-FV-034：执行与结果可信性检查分离

**决策：** 引擎执行完成后必须经过结果标准化和可信性检查。

**理由：** 外部工具输出不能未经检查就成为正式证明结论。

### ADR-FV-035：支持专业工具组合

**决策：** 允许多个专业验证引擎协同完成复杂证明任务。

**理由：** 不同形式化工具具有不同优势，不能要求单一工具覆盖全部验证场景。

### ADR-FV-036：引擎版本固定与可审计

**决策：** 正式验证记录必须绑定实际引擎版本和相关依赖。

**理由：** 保证历史验证结果可复现和可解释。

### ADR-FV-037：外部验证引擎必须隔离执行

**决策：** 外部验证工具必须在受控环境运行。

**理由：** 降低不可信模型、脚本及第三方工具对系统的安全影响。

## 20. 后续规范

下一份规范：

**MLT-FV-006《模型一致性证明规范》（Model Consistency Proof Specification）**

重点定义：

1. 多模型一致性语义。
2. 模型内部一致性。
3. 跨模型一致性。
4. 结构约束与逻辑约束。
5. 模型集合可满足性。
6. 冲突约束识别及反例生成。
7. 领域模型与业务规则一致性。
8. 架构模型之间的依赖一致性。
9. 增量一致性验证。
10. 一致性证明证据管理。

**本规范冻结原则：Modlattice 通过统一的验证引擎抽象、能力声明、语义转换和结果可信性检查，协调专业验证工具完成形式化验证。外部引擎是验证能力提供者，而不是 Modlattice 形式化语义和证明结论的最终管理者。**