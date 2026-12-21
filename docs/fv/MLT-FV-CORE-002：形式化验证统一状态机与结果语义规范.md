# MLT-FV-CORE-002：形式化验证统一状态机与结果语义规范

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-002 |
| 文档名称 | 形式化验证统一状态机与结果语义规范 |
| 英文名称 | Unified State Machine and Result Semantics Specification |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-001 |
| 适用范围 | MLT-FV-001～014 |

---

## 1. 目的

本规范定义形式化验证体系中各核心对象的状态机、状态转换约束、结果语义、聚合规则及状态更新治理机制。

本规范解决以下问题：

1. 不同验证对象如何拥有独立且明确的生命周期。
2. 验证任务、执行尝试和逻辑结论如何分别表达。
3. 多个证明义务、多个验证引擎的结果如何聚合。
4. SAT、UNSAT、PROVED、DISPROVED 等结果如何根据查询语义解释。
5. 有界验证、部分验证和完整证明如何区分。
6. 证据有效性、可信度、覆盖率和验证充分性如何独立判定。
7. 基线变化后，既有验证结果如何失效或重新评估。
8. 并发执行、重试、取消和事件重放如何保持状态一致。

本规范不新增验证算法、验证引擎或新的验证能力。

## 2. 核心原则

### 2.1 多维状态原则

形式化验证不存在一个能够代表全部验证事实的通用状态。

必须区分：

- 对象生命周期状态。
- 验证任务执行状态。
- 单次执行状态。
- 逻辑验证结果。
- 证据完整性状态。
- 可信度评估状态。
- 覆盖率状态。
- 验证充分性状态。
- 风险状态。
- 治理审批状态。
- 结果适用性状态。

禁止通过一个 `status` 字段表达上述全部含义。

### 2.2 技术事实与治理决策分离原则

治理审批不能改变技术验证事实。

例如：

- 审批通过不能将 `DISPROVED` 改成 `PROVED`。
- 风险豁免不能将 `UNKNOWN` 改成 `PROVED`。
- 覆盖率达到 100% 不能自动产生逻辑证明。
- 证据签名有效不能证明证明过程本身正确。
- 工程构建成功不能自动产生形式化验证通过结论。

### 2.3 结果不可覆盖原则

一次验证尝试产生的原始结果必须保留。

后续重试、重新验证、人工审批或基线更新，不得原地修改历史执行记录。

应当通过新建执行记录、结果记录、评估记录或治理决策记录表达变化。

### 2.4 语义优先原则

引擎原始输出必须结合以下上下文解释：

- 查询类型。
- 目标逻辑。
- 证明义务。
- 语义定义版本。
- 语义环境。
- 假设和公理。
- 模型及基线。
- 引擎及其版本。
- 搜索边界和资源限制。

不得脱离上述上下文，将原始 SAT/UNSAT 直接转换为业务层证明结论。

## 3. 状态机统一模型

### 3.1 状态机定义

每类核心对象应具有独立状态机：

\[
SM=\langle S,S_0,F,T,G,A,E\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| \(S\) | 合法状态集合 |
| \(S_0\) | 初始状态集合 |
| \(F\) | 终态集合 |
| \(T\) | 状态转换关系 |
| \(G\) | 转换前置条件 |
| \(A\) | 转换执行动作 |
| \(E\) | 转换产生的事件 |

状态转换定义：

\[
s_i \xrightarrow{event,guard} s_j
\]

只有满足转换条件和权限要求时，才能执行状态转换。

### 3.2 状态与结果分离

对象状态用于描述对象当前生命周期。

结果字段用于描述某次验证活动所得到的技术结论。

例如：

```text
VerificationTask
  execution_status = SUCCEEDED

VerificationAttempt
  execution_status = SUCCEEDED

VerificationResult
  logical_result = DISPROVED
  completeness = COMPLETE

ProofEvidence
  evidence_status = VALID

TrustAssessment
  trust_level = T3
```

该组合表示：

- 任务执行成功。
- 引擎正常完成计算。
- 目标属性被反例否定。
- 证据通过规定的有效性检查。
- 可信度评估达到 T3。

这不是一次成功证明，而是一次成功完成的反例发现。

## 4. 核心对象状态机

### 4.1 FormalProperty 状态机

属性状态：

| 状态 | 含义 |
|---|---|
| DRAFT | 草稿 |
| TYPE_CHECKED | 类型检查通过 |
| READY | 已满足验证准备条件 |
| IN_VERIFICATION | 正在验证 |
| PROVED | 在指定适用范围内已有有效证明 |
| DISPROVED | 在指定适用范围内已有有效反例 |
| UNKNOWN | 已验证但无法确定结论 |
| UNSUPPORTED | 当前验证体系不支持 |
| INVALIDATED | 原有结论已失效 |
| ERROR | 属性处理发生错误 |

主要转换：

```mermaid
stateDiagram-v2
    [*] --> DRAFT
    DRAFT --> TYPE_CHECKED
    TYPE_CHECKED --> READY
    READY --> IN_VERIFICATION
    IN_VERIFICATION --> PROVED
    IN_VERIFICATION --> DISPROVED
    IN_VERIFICATION --> UNKNOWN
    IN_VERIFICATION --> UNSUPPORTED
    IN_VERIFICATION --> ERROR
    PROVED --> INVALIDATED
    DISPROVED --> INVALIDATED
    UNKNOWN --> INVALIDATED
    INVALIDATED --> READY
    TYPE_CHECKED --> DRAFT
    READY --> DRAFT
```

约束：

1. `TYPE_CHECKED` 仅代表类型检查通过，不代表语义正确。
2. `READY` 表示验证前置条件满足，不代表已经执行验证。
3. `PROVED` 必须关联有效 VerificationResult。
4. `DISPROVED` 必须关联满足反例有效性要求的证据。
5. `UNKNOWN` 不等于验证失败，也不等于属性成立。
6. `INVALIDATED` 表示原有结论不再适用于当前模型或语义环境。
7. 任何属性定义、依赖、语义或适用基线发生实质变化，都必须重新评估原有结论。

FormalProperty 的 `PROVED` 和 `DISPROVED` 是属性在特定验证上下文中的结论，不是对属性对象本身永久有效的生命周期状态。

### 4.2 ProofObligation 状态机

证明义务状态：

| 状态 | 含义 |
|---|---|
| DRAFT | 草稿 |
| OPEN | 已建立，尚未开始处理 |
| READY | 依赖和上下文满足执行条件 |
| IN_PROGRESS | 正在执行 |
| DISCHARGED | 证明义务已完成 |
| REFUTED | 已发现有效反例 |
| UNKNOWN | 当前无法判定 |
| BLOCKED | 受到依赖或环境阻塞 |
| UNSUPPORTED | 不存在适用的验证能力 |
| INVALIDATED | 证明义务或其依据发生变化 |
| CANCELLED | 被合法取消 |
| ERROR | 处理发生错误 |

转换关系：

```mermaid
stateDiagram-v2
    [*] --> DRAFT
    DRAFT --> OPEN
    OPEN --> READY
    READY --> IN_PROGRESS
    OPEN --> BLOCKED
    READY --> BLOCKED
    BLOCKED --> READY
    IN_PROGRESS --> DISCHARGED
    IN_PROGRESS --> REFUTED
    IN_PROGRESS --> UNKNOWN
    IN_PROGRESS --> UNSUPPORTED
    IN_PROGRESS --> ERROR
    OPEN --> CANCELLED
    READY --> CANCELLED
    IN_PROGRESS --> CANCELLED
    DISCHARGED --> INVALIDATED
    REFUTED --> INVALIDATED
    UNKNOWN --> INVALIDATED
    INVALIDATED --> OPEN
```

约束：

- `DISCHARGED` 代表该证明义务已经按照其定义完成，不代表整个属性集合全部证明成功。
- `REFUTED` 代表该证明义务被有效反例否定。
- `BLOCKED` 不能被聚合为 `UNKNOWN`，两者分别表示存在明确阻塞和缺乏确定结论。
- `UNSUPPORTED` 表示能力不支持，不得伪装成验证失败。
- 证明义务被拆分时，父义务的状态必须根据子义务聚合规则计算。
- 依赖义务失效时，依赖其结论的父义务必须重新评估。

### 4.3 VerificationTask 状态机

任务状态：

| 状态 | 含义 |
|---|---|
| CREATED | 已创建 |
| PLANNED | 已完成执行计划 |
| READY | 满足执行条件 |
| QUEUED | 已进入执行队列 |
| RUNNING | 正在执行 |
| COMPLETED | 已完成全部计划执行 |
| PARTIALLY_COMPLETED | 仅完成部分执行 |
| BLOCKED | 执行受阻 |
| CANCELLED | 已取消 |
| FAILED | 任务执行失败 |

状态转换：

```mermaid
stateDiagram-v2
    [*] --> CREATED
    CREATED --> PLANNED
    PLANNED --> READY
    READY --> QUEUED
    QUEUED --> RUNNING
    RUNNING --> COMPLETED
    RUNNING --> PARTIALLY_COMPLETED
    RUNNING --> BLOCKED
    RUNNING --> FAILED
    CREATED --> CANCELLED
    PLANNED --> CANCELLED
    READY --> CANCELLED
    QUEUED --> CANCELLED
    RUNNING --> CANCELLED
    BLOCKED --> READY
    PARTIALLY_COMPLETED --> READY
```

任务状态不直接代表逻辑结果。

例如：

```text
Task = COMPLETED
Result = UNKNOWN
```

表示执行计划已经完成，但没有得到确定逻辑结论。

### 4.4 VerificationAttempt 状态机

每次执行尝试必须拥有独立记录。

状态：

| 状态 | 含义 |
|---|---|
| CREATED | 已创建 |
| INITIALIZING | 正在初始化 |
| RUNNING | 正在执行 |
| SUCCEEDED | 引擎执行流程正常结束 |
| FAILED | 执行失败 |
| TIMEOUT | 超时 |
| CANCELLED | 被取消 |
| RESOURCE_EXHAUSTED | 资源耗尽 |
| INTERRUPTED | 执行中断 |

转换：

```mermaid
stateDiagram-v2
    [*] --> CREATED
    CREATED --> INITIALIZING
    INITIALIZING --> RUNNING
    INITIALIZING --> FAILED
    RUNNING --> SUCCEEDED
    RUNNING --> FAILED
    RUNNING --> TIMEOUT
    RUNNING --> CANCELLED
    RUNNING --> RESOURCE_EXHAUSTED
    RUNNING --> INTERRUPTED
```

约束：

1. 一个 VerificationTask 可以拥有多个 VerificationAttempt。
2. 每个 Attempt 只能有一个最终执行状态。
3. 终态 Attempt 不允许恢复为 RUNNING。
4. 重试必须创建新的 Attempt。
5. 重试不能删除或覆盖原有 Attempt。
6. 引擎执行成功不代表逻辑目标成立。
7. 超时、资源耗尽和取消不得自动转换为 `DISPROVED`。
8. Attempt 的执行状态与 VerificationResult 的逻辑结果相互独立。

### 4.5 VerificationResult 状态与生命周期

VerificationResult 是不可变的结果记录，不采用可反复修改的通用状态机。

其生命周期分为：

```text
CREATED
  → NORMALIZED
  → VALIDATED
  → PUBLISHED
```

异常或未完成记录可以处于：

```text
REJECTED
INCOMPLETE
```

说明：

- `CREATED`：已接收引擎输出。
- `NORMALIZED`：已转换为统一结果结构。
- `VALIDATED`：已通过结果结构和语义校验。
- `PUBLISHED`：可供后续评估和治理流程引用。
- `REJECTED`：结果不符合规范，不能作为有效验证结论。
- `INCOMPLETE`：结果记录不完整，不能支持完整结论。

上述生命周期不等于逻辑结果。

一个 `VALIDATED` 的 VerificationResult 完全可能是 `UNKNOWN`、`DISPROVED` 或 `UNSUPPORTED`。

### 4.6 ProofEvidence 状态机

证据状态：

| 状态 | 含义 |
|---|---|
| DISCOVERED | 已发现 |
| COLLECTED | 已收集 |
| REGISTERED | 已登记 |
| VALIDATING | 正在校验 |
| VALID | 通过规定的证据有效性检查 |
| INVALID | 校验失败 |
| INCOMPLETE | 证据不完整 |
| EXPIRED | 超出有效期或适用条件 |
| REVOKED | 已撤销 |

证据状态转换：

```mermaid
stateDiagram-v2
    [*] --> DISCOVERED
    DISCOVERED --> COLLECTED
    COLLECTED --> REGISTERED
    REGISTERED --> VALIDATING
    VALIDATING --> VALID
    VALIDATING --> INVALID
    VALIDATING --> INCOMPLETE
    VALID --> EXPIRED
    VALID --> REVOKED
    INCOMPLETE --> VALIDATING
```

`VALID` 仅代表证据通过规定的完整性、来源、格式、签名或其他适用校验。

它不代表：

- 逻辑命题必然正确。
- 验证引擎没有缺陷。
- 语义转换必然正确。
- 假设和公理必然成立。
- 证明义务已经全部完成。

## 5. 统一结果语义

### 5.1 结果维度

每个正式验证结果应尽可能提供以下独立维度：

| 维度 | 字段 | 说明 |
|---|---|---|
| 逻辑结论 | logical_result | 验证目标的逻辑结果 |
| 执行状态 | execution_status | 引擎执行过程状态 |
| 完整性 | completeness | 结果覆盖范围是否完整 |
| 适用性 | applicability | 结果是否适用于当前对象和基线 |
| 证据状态 | evidence_status | 证据校验状态 |
| 可信度 | trust_level | 可信度评估等级 |
| 覆盖状态 | coverage_status | 目标覆盖情况 |
| 充分性 | adequacy_status | 证据是否足以支持验证目标 |
| 风险状态 | risk_status | 残余风险状态 |
| 治理状态 | governance_status | 审批和治理状态 |

各维度必须独立存储和计算。

### 5.2 logical_result

统一逻辑结果：

| 结果 | 含义 |
|---|---|
| PROVED | 目标命题在指定语义和假设下得到证明 |
| DISPROVED | 目标命题被有效反例否定 |
| SATISFIABLE | 指定查询存在满足模型 |
| UNSATISFIABLE | 指定查询不存在满足模型 |
| UNKNOWN | 引擎无法给出确定结论 |
| BOUNDED_PASS | 在明确的有限边界内通过检查 |
| NOT_APPLICABLE | 当前目标不适用 |
| UNSUPPORTED | 当前验证体系不支持该目标 |
| ERROR | 结果处理或验证过程发生错误 |

注意：

`SATISFIABLE` 和 `UNSATISFIABLE` 是查询层结果；`PROVED` 和 `DISPROVED` 是目标命题层结果。

二者不能无条件等价。

### 5.3 SAT/UNSAT 的语义解释

必须为每次 SAT/UNSAT 查询定义 `query_semantics`。

建议枚举：

| 查询语义 | 含义 |
|---|---|
| MODEL_SATISFIABILITY | 检查模型约束是否可满足 |
| PROPERTY_SATISFIABILITY | 检查属性本身是否存在满足实例 |
| PROPERTY_NEGATION_SATISFIABILITY | 检查属性的否定是否存在满足实例 |
| IMPLICATION_COUNTEREXAMPLE | 检查前提成立且结论不成立的反例 |
| REACHABILITY | 检查目标状态是否可达 |
| INVARIANT_VIOLATION | 检查不变量是否存在违反实例 |
| CUSTOM | 由引擎适配器定义并提供形式化说明 |

典型映射：

**模型一致性检查**

\[
SAT(M)\Rightarrow CONSISTENT
\]

\[
UNSAT(M)\Rightarrow INCONSISTENT
\]

该映射仅适用于查询确实表达模型约束可满足性，且语义转换满足要求的情况。

**属性蕴含检查**

目标：

\[
\Gamma \models P
\]

转换为反例查询：

\[
\Gamma \land \neg P
\]

则：

- 查询结果为 UNSAT：在给定假设和语义下，可将目标判定为 `PROVED`。
- 查询结果为 SAT：存在反例，可将目标判定为 `DISPROVED`。
- 查询结果为 UNKNOWN：目标结果为 `UNKNOWN`。

**可满足性检查**

\[
SAT(P)
\]

只能说明存在满足 P 的实例，不能直接说明 P 是定理。

\[
UNSAT(P)
\]

只能说明 P 在给定上下文下不可满足，不能直接说明某个其他目标命题成立。

所有映射必须保留原始查询、查询类型、原始输出及映射依据。

### 5.4 BOUNDED_PASS 的适用范围

`BOUNDED_PASS` 表示目标在明确声明的有限边界内未发现违反。

必须记录：

- 边界类型。
- 深度或范围。
- 状态空间限制。
- 搜索策略。
- 状态空间缩减方法。
- 公平性假设。
- 未探索空间。
- 引擎版本和配置。

禁止将：

```text
BOUNDED_PASS → PROVED
```

作为通用自动转换。

只有在另有可靠证明表明有限边界覆盖了目标要求的完整状态空间时，才可以按照对应证明规则生成更强结论，并保留该证明依据。

### 5.5 completeness

| 值 | 含义 |
|---|---|
| COMPLETE | 按照声明的目标范围完成 |
| BOUNDED | 仅在明确有限边界内完成 |
| PARTIAL | 仅完成部分目标或范围 |
| UNKNOWN | 无法确定完成程度 |

完整性必须绑定具体的目标范围。

`COMPLETE` 不代表目标已经证明，只代表规定的验证范围已完成。

## 6. 结果聚合规则

### 6.1 ProofObligation 聚合

当一个 ProofObligation 被拆分为多个子义务时，父义务不得简单采用“最后一个子义务结果”。

默认聚合规则：

| 子义务情况 | 父义务结果 |
|---|---|
| 全部满足且证明条件成立 | DISCHARGED |
| 至少一个有效子义务被反例否定 | REFUTED |
| 存在未解决的阻塞义务 | BLOCKED |
| 全部完成但至少一个结论未知 | UNKNOWN |
| 存在不支持的必要子义务 | UNSUPPORTED |
| 存在尚未处理的子义务 | OPEN 或 IN_PROGRESS |
| 存在关键执行错误 | ERROR |

补充规则：

1. 父义务只有在所有必要子义务完成后才能 DISCHARGED。
2. 不必要的诊断性子义务不得阻止父义务完成，但必须明确标记其角色。
3. 子义务之间存在依赖时，应按照依赖图进行拓扑聚合。
4. 父义务被 DISCHARGED 后，如果必要子义务失效，父义务必须进入 INVALIDATED。
5. 不能用多个 UNKNOWN 的平均值推导 PROVED。

### 6.2 多引擎结果聚合

多个引擎可能针对同一目标产生不同结果。

默认规则：

| 引擎结果 | 聚合处理 |
|---|---|
| 多个独立引擎均给出 PROVED，且上下文一致 | 可形成增强可信度的证明结论 |
| 多个引擎均给出 DISPROVED，且反例有效 | 可形成增强可信度的反例结论 |
| 一个 PROVED，另一个 UNKNOWN | 保留 PROVED，同时记录未解决的独立验证结果 |
| 一个 PROVED，另一个 DISPROVED | 标记 CONFLICT，需要调查 |
| 一个 SAT，另一个 UNSAT | 必须先检查查询语义和上下文是否一致 |
| 全部 UNKNOWN | UNKNOWN |
| 全部 UNSUPPORTED | UNSUPPORTED |
| 执行失败且没有有效结论 | ERROR 或 UNKNOWN，依具体失败语义决定 |

禁止采用简单多数投票决定逻辑正确性。

多个引擎可能共享相同的底层求解器、转换器、假设或实现缺陷。引擎数量不能直接代表独立可信度。

### 6.3 FormalProperty 结果聚合

FormalProperty 的最终结论必须基于：

- 所有必要 ProofObligation 的状态。
- 对应 VerificationResult。
- 结果适用性。
- 有效证据。
- 属性依赖。
- 语义环境。
- 当前基线。

建议规则：

```text
IF any required obligation is REFUTED
    property_result = DISPROVED
ELSE IF all required obligations are DISCHARGED
    AND all required results are applicable
    AND required evidence checks pass
    property_result = PROVED
ELSE IF any required obligation is BLOCKED
    property_result = BLOCKED
ELSE IF any required obligation is UNSUPPORTED
    property_result = UNSUPPORTED
ELSE IF any required obligation is UNKNOWN
    property_result = UNKNOWN
ELSE
    property_result = IN_PROGRESS or NOT_EVALUATED
```

其中，证据和可信度条件必须依据项目验证策略定义。若仅有证据校验通过，但缺少证明规则所要求的逻辑工件，不得生成 PROVED。

## 7. 结果适用性与基线

### 7.1 Applicability

结果适用性状态：

| 状态 | 含义 |
|---|---|
| APPLICABLE | 适用于当前目标和基线 |
| CONDITIONALLY_APPLICABLE | 仅在明确条件下适用 |
| STALE | 结果基于旧版本，尚未确认可复用 |
| INVALIDATED | 结果已失效 |
| NOT_APPLICABLE | 不适用于当前对象 |
| UNKNOWN | 无法确定适用性 |

### 7.2 适用性判定依据

至少比较：

- Model 内容哈希。
- ModelSet 版本。
- SemanticDefinition 版本。
- SemanticContext。
- FormalProperty 版本。
- Assumption 和 Axiom 集合。
- ProofObligation 版本。
- 验证引擎及版本。
- 转换器及版本。
- 验证配置。
- Baseline 标识及内容哈希。

任何影响证明语义或证明目标的变化，都必须重新评估适用性。

### 7.3 Baseline 状态

建议统一：

```text
DRAFT
FROZEN
SUPERSEDED
INVALIDATED
ARCHIVED
```

规则：

1. `FROZEN` 基线不可原地修改。
2. 变更必须创建新基线。
3. 新基线不自动使所有历史结果失效。
4. 系统必须通过变更影响分析确定结果是否仍然适用。
5. 无法证明结果可复用时，默认标记为 `STALE`。
6. 已经确认不再适用的结果标记为 `INVALIDATED`。
7. 历史结果必须保留原始基线引用。

## 8. 覆盖率与充分性状态

### 8.1 Coverage

Coverage 状态：

```text
NOT_IN_SCOPE
NOT_FORMALIZED
NOT_COVERED
PLANNED
IN_PROGRESS
COVERED
PARTIALLY_COVERED
BLOCKED
UNSUPPORTED
INVALIDATED
EXCLUDED
```

Coverage 必须绑定：

- 覆盖目标。
- 覆盖对象集合。
- 分母定义。
- 排除项。
- 统计时间点。
- 基线。
- 统计方法。

`COVERED` 不代表 `PROVED`。

例如，某属性已经执行验证但得到 DISPROVED，该属性可能属于已覆盖对象，但验证结论并未通过。

### 8.2 Adequacy

Adequacy 状态：

```text
NOT_ASSESSED
ADEQUATE
CONDITIONALLY_ADEQUATE
INADEQUATE
INSUFFICIENT_EVIDENCE
BLOCKED
INVALIDATED
```

充分性评估必须考虑：

- 验证目标完整性。
- 属性形式化程度。
- 证明义务覆盖情况。
- 验证深度。
- 语义可信程度。
- 证据完整性。
- 结果适用性。
- 未解决风险。
- 假设和公理的合理性。

覆盖率达到 100% 不自动意味着 ADEQUATE。

### 8.3 结果与覆盖率的独立性

以下组合均合法：

| logical_result | coverage_status | 解释 |
|---|---|---|
| PROVED | COVERED | 已覆盖且证明成立 |
| DISPROVED | COVERED | 已覆盖但存在反例 |
| UNKNOWN | COVERED | 已执行，但结论未知 |
| PROVED | PARTIALLY_COVERED | 某项属性已证明，但整体范围不完整 |
| BOUNDED_PASS | COVERED | 有界范围已覆盖，但不代表无界证明 |
| NOT_CHECKED | NOT_COVERED | 尚未执行验证 |

## 9. 可信度、风险和治理状态

### 9.1 TrustAssessment

TrustAssessment 状态：

```text
NOT_ASSESSED
PENDING
ASSESSING
ACCEPTED
CONDITIONALLY_ACCEPTED
REJECTED
EXPIRED
INVALIDATED
```

可信度等级与评估状态分开表达。

例如：

```text
trust_assessment_status = ACCEPTED
trust_level = T3
```

表示可信度评估被接受，等级为 T3。

`ACCEPTED` 不是逻辑证明结果，不能代替 PROVED。

### 9.2 RiskAssessment

风险评估状态：

```text
NOT_ASSESSED
ASSESSING
ASSESSED
TREATMENT_REQUIRED
ACCEPTED
REJECTED
EXPIRED
INVALIDATED
```

风险接受必须绑定：

- 风险对象。
- 风险等级。
- 残余风险。
- 接受理由。
- 接受人。
- 有效期限。
- 适用基线。
- 适用范围。

风险被接受不代表风险消失，也不代表技术验证通过。

### 9.3 Gate

Gate 状态：

```text
NOT_EVALUATED
PENDING
EVALUATING
PASS
CONDITIONAL_PASS
FAIL
BLOCKED
WAIVED
EXPIRED
INVALIDATED
```

约束：

- PASS 必须满足 Gate 对应策略。
- CONDITIONAL_PASS 必须包含明确条件。
- WAIVED 必须有授权豁免记录。
- FAIL 不得被人工直接改成 PASS。
- Gate 评估必须绑定当前 Baseline。
- 依赖条件发生变化时，Gate 必须重新评估。

### 9.4 Approval

Approval 状态：

```text
DRAFT
PENDING
APPROVED
REJECTED
REVOKED
EXPIRED
CANCELLED
```

Approval 必须关联：

- 审批主体。
- 审批对象。
- 审批范围。
- 审批依据。
- 审批时间。
- 有效期。
- 关联 Gate。
- 适用 Baseline。

审批状态不得改变任何 VerificationResult 的逻辑结论。

## 10. 统一转换控制机制

### 10.1 状态转换请求

所有正式状态变更必须通过统一转换请求：

```text
StateTransitionRequest
- transition_id
- object_type
- object_id
- expected_version
- from_state
- to_state
- event_type
- actor
- actor_type
- reason
- correlation_id
- idempotency_key
- occurred_at
- metadata
```

### 10.2 前置条件

每次转换必须校验：

1. 对象存在。
2. 当前状态与预期状态一致。
3. 目标状态属于合法转换集合。
4. 业务前置条件满足。
5. 操作主体拥有对应权限。
6. 依赖对象状态满足要求。
7. 对象版本未发生冲突。
8. 请求未被重复处理。

### 10.3 乐观并发控制

每个可变对象必须具有单调递增的 `version`。

更新采用条件写入：

```text
UPDATE object
SET state = new_state,
    version = version + 1
WHERE object_id = id
  AND state = expected_state
  AND version = expected_version
```

若更新数量为零：

```text
TRANSITION_CONFLICT
```

调用方必须重新读取状态并重新评估转换条件。

禁止在发生并发冲突后直接覆盖最新状态。

### 10.4 幂等性

所有可能被重试的状态转换请求必须提供 `idempotency_key`。

同一作用域内：

```text
same idempotency_key
+ same request fingerprint
→ return original outcome
```

如果相同幂等键对应不同请求内容：

```text
IDEMPOTENCY_KEY_CONFLICT
```

必须拒绝执行。

### 10.5 事件与状态更新

状态变化必须产生不可变审计事件。

建议事件类型：

```text
ObjectCreated
ObjectUpdated
StateTransitionRequested
StateTransitionAccepted
StateTransitionRejected
VerificationStarted
VerificationCompleted
VerificationFailed
VerificationCancelled
ResultNormalized
ResultValidated
EvidenceRegistered
EvidenceValidated
EvidenceInvalidated
BaselineFrozen
BaselineInvalidated
ApplicabilityChanged
TrustAssessed
CoverageCalculated
AdequacyAssessed
RiskAccepted
GateEvaluated
ApprovalGranted
ApprovalRevoked
```

事件至少包含：

```text
event_id
event_type
aggregate_type
aggregate_id
aggregate_version
occurred_at
recorded_at
actor
correlation_id
causation_id
payload
```

事件必须具备唯一标识，并保持可追踪的因果关系。

状态更新与事件持久化应采用事务性 Outbox 或等效机制，避免出现状态已更新但事件永久丢失的情况。

事件消费必须支持幂等处理。

## 11. 重试、取消和失效规则

### 11.1 重试

重试必须满足：

- 创建新的 VerificationAttempt。
- 保留原始执行记录。
- 记录重试原因。
- 记录与前一次尝试的关联。
- 记录配置差异。
- 记录是否改变引擎、版本或执行环境。

重试不得将原始失败结果改写为成功。

### 11.2 取消

取消必须区分：

- 任务取消。
- 执行尝试取消。
- 生命周期流程取消。
- 审批撤销。

取消不等于失败，也不等于逻辑结论为假。

已经完成的 VerificationAttempt 不得被改为 CANCELLED。

### 11.3 失效

以下变化可能导致结果失效：

- 模型结构或语义发生变化。
- 证明目标发生变化。
- 假设、公理或依赖发生变化。
- 语义定义或语义环境发生变化。
- 转换器发生影响语义的变化。
- 基线被替代或撤销。
- 证据被撤销或校验失败。
- 验证引擎被发现存在影响该结果的缺陷。

失效必须有原因、影响范围和关联事件。

不得通过简单修改 `logical_result` 来表示失效，应修改 `applicability` 或创建新的评估记录。

## 12. 权限控制

状态转换必须遵守 MLT-FV-CORE-001 的统一权限体系。

| 操作 | 最低权限要求 |
|---|---|
| 读取状态 | READ |
| 创建验证任务 | ANALYZE |
| 提交验证计划 | PROPOSE |
| 执行验证 | EXECUTE |
| 修改模型和属性 | MODIFY |
| 审核验证证据 | APPROVE |
| 最终验证签署 | SIGNOFF |
| 发布验证基线或门禁结论 | RELEASE |
| 审计状态变化 | AUDIT |

特别约束：

1. Agent 默认不得拥有 APPROVE、SIGNOFF 和 RELEASE。
2. Agent 可以提出状态转换建议，但不能越权完成治理审批。
3. 引擎只能提交执行结果，不能直接批准 Gate。
4. 证据管理服务不能自行修改逻辑结论。
5. 审批服务不能修改原始验证结果。
6. 所有人工干预必须保留操作者和原因。

## 13. 核心数据契约

### 13.1 VerificationResult

```json
{
  "result_id": "vr-001",
  "task_id": "vt-001",
  "attempt_id": "va-001",
  "property_id": "fp-001",
  "obligation_id": "po-001",
  "baseline_id": "vb-001",
  "query_semantics": "IMPLICATION_COUNTEREXAMPLE",
  "logical_result": "PROVED",
  "raw_engine_result": "UNSAT",
  "execution_status": "SUCCEEDED",
  "completeness": "COMPLETE",
  "applicability": "APPLICABLE",
  "evidence_status": "VALID",
  "trust_assessment_id": "ta-001",
  "coverage_status": "COVERED",
  "created_at": "2026-12-20T10:00:00Z"
}
```

说明：

- 示例仅展示逻辑蕴含检查的结果映射。
- `PROVED` 必须由对应查询语义和可靠映射规则产生。
- 该 JSON 是逻辑契约示例，不是最终 JSON Schema。
- `evidence_status`、`coverage_status` 等也可以由关联对象独立维护；若采用快照字段，必须注明快照时间和来源。

### 13.2 StateTransitionRecord

```json
{
  "transition_id": "st-001",
  "object_type": "VerificationTask",
  "object_id": "vt-001",
  "from_state": "RUNNING",
  "to_state": "COMPLETED",
  "expected_version": 3,
  "resulting_version": 4,
  "actor": "verification-orchestrator",
  "actor_type": "SYSTEM",
  "reason": "All planned attempts completed",
  "idempotency_key": "vt-001-complete-001",
  "correlation_id": "corr-001",
  "occurred_at": "2026-12-20T10:00:00Z"
}
```

### 13.3 ResultAggregation

```json
{
  "aggregation_id": "agg-001",
  "target_type": "ProofObligation",
  "target_id": "po-001",
  "aggregation_policy": "ALL_REQUIRED_OBLIGATIONS",
  "input_result_ids": [
    "vr-001",
    "vr-002"
  ],
  "logical_result": "PROVED",
  "completeness": "COMPLETE",
  "applicability": "APPLICABLE",
  "unresolved_count": 0,
  "conflict_count": 0,
  "policy_version": "1.0.0"
}
```

聚合结果必须能够追溯全部输入记录及策略版本。

## 14. 一致性约束

系统必须强制执行以下规则：

| 编号 | 约束 |
|---|---|
| C-001 | Attempt 的执行状态不得代替逻辑结果 |
| C-002 | Task 完成不得自动产生 PROVED |
| C-003 | SAT/UNSAT 必须绑定查询语义 |
| C-004 | BOUNDED_PASS 不得自动映射为无界 PROVED |
| C-005 | DISPROVED 必须关联有效反例或等效证据 |
| C-006 | PROVED 必须满足对应证明规则 |
| C-007 | Evidence VALID 不等于逻辑结论正确 |
| C-008 | Coverage 不得替代 Adequacy |
| C-009 | Coverage 不得替代逻辑证明 |
| C-010 | TrustAssessment 不得修改逻辑结果 |
| C-011 | RiskAcceptance 不得修改逻辑结果 |
| C-012 | Approval 不得修改逻辑结果 |
| C-013 | Gate 不得绕过必要验证条件 |
| C-014 | Baseline 冻结后不得原地修改 |
| C-015 | 失效结果必须保留历史记录 |
| C-016 | 重试必须创建新的 Attempt |
| C-017 | 终态 Attempt 不得重新进入执行状态 |
| C-018 | 状态转换必须通过前置条件和权限校验 |
| C-019 | 并发更新必须执行版本检查 |
| C-020 | 事件消费必须具备幂等性 |
| C-021 | 多引擎冲突不得通过多数投票消除 |
| C-022 | 聚合结果必须保留输入结果和策略版本 |
| C-023 | 依赖失效必须触发下游适用性重新评估 |
| C-024 | 状态变化必须产生可审计记录 |

## 15. 验收标准

### 15.1 状态机验收

- AC-001：所有核心对象均有明确状态集合。
- AC-002：每个状态转换均定义前置条件。
- AC-003：非法状态转换必须被拒绝。
- AC-004：终态对象不得通过普通更新恢复。
- AC-005：不同对象的状态不得混用。
- AC-006：状态转换支持权限校验。

### 15.2 结果语义验收

- AC-007：执行状态和逻辑结果可以独立表达。
- AC-008：SAT/UNSAT 必须能够追溯查询语义。
- AC-009：属性蕴含检查的 SAT/UNSAT 映射经过验证。
- AC-010：BOUNDED_PASS 不会被误判为无界证明。
- AC-011：UNKNOWN、UNSUPPORTED、ERROR 具有不同语义。
- AC-012：结果完整性与逻辑结论独立表达。

### 15.3 聚合验收

- AC-013：多个子义务可以按依赖关系聚合。
- AC-014：必要子义务未完成时，父义务不能 DISCHARGED。
- AC-015：多引擎结果冲突能够被检测。
- AC-016：引擎多数票不能直接决定逻辑正确性。
- AC-017：聚合结果可追溯全部输入结果。
- AC-018：聚合策略具备版本管理。

### 15.4 治理验收

- AC-019：Coverage 和 Adequacy 独立维护。
- AC-020：TrustAssessment 和逻辑结果独立维护。
- AC-021：风险接受不改变技术结论。
- AC-022：Gate 和 Approval 不改变技术结论。
- AC-023：基线变化能够触发结果适用性评估。
- AC-024：历史结果不可被新结果覆盖。

### 15.5 工程验收

- AC-025：状态更新支持乐观并发控制。
- AC-026：重复请求不会产生重复状态转换。
- AC-027：事件与状态更新具备一致性保障。
- AC-028：事件重放不会造成重复副作用。
- AC-029：重试产生新的 Attempt。
- AC-030：所有状态转换可以审计和追踪。

## 16. 冻结决策

本规范冻结以下架构决策：

| 决策编号 | 决策内容 |
|---|---|
| FV-CORE-ADR-001 | 所有核心对象使用独立状态机 |
| FV-CORE-ADR-002 | 状态、结果、评估和治理决策分离 |
| FV-CORE-ADR-003 | Attempt 是不可覆盖的单次执行记录 |
| FV-CORE-ADR-004 | SAT/UNSAT 必须依据查询语义解释 |
| FV-CORE-ADR-005 | 有界通过不得自动升级为无界证明 |
| FV-CORE-ADR-006 | 子义务和多引擎结果采用显式聚合策略 |
| FV-CORE-ADR-007 | 证据有效性不等于逻辑正确性 |
| FV-CORE-ADR-008 | 覆盖率与验证充分性独立管理 |
| FV-CORE-ADR-009 | 可信度、风险和审批不能修改逻辑结论 |
| FV-CORE-ADR-010 | 基线变化触发结果适用性评估 |
| FV-CORE-ADR-011 | 状态转换使用乐观并发控制 |
| FV-CORE-ADR-012 | 状态事件必须具备幂等性和审计能力 |

## 17. 后续实施边界

CORE-001 和 CORE-002 已经定义：

- 核心元模型。
- 对象关系。
- 状态和结果维度。
- 生命周期转换。
- 结果语义。
- 聚合规则。
- 证据和治理边界。
- 并发与事件治理机制。

下一步不应立即增加更多抽象概念或扩展新的验证能力。

建议进入机器可读契约落地评估：

1. 将核心对象定义转换为 JSON Schema。
2. 将状态转换规则定义为可执行状态机配置。
3. 将结果映射和聚合规则定义为可测试规则。
4. 建立跨规范引用与一致性检查。
5. 使用契约测试验证引擎适配器和结果归一化组件。
6. 评估数据库持久化、事件模型和 API 契约的实现边界。

这些工作应优先验证 CORE-001 和 CORE-002 的可实现性，不应预设必须继续创建新的 CORE 规范系列。

---

**规范结论：** MLT-FV-CORE-002 建立形式化验证体系的统一状态机和结果语义基线。任何后续验证模块、引擎适配器、Agent 工具和治理流程，都必须遵守本规范定义的状态隔离、结果解释、聚合和审计约束。