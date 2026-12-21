# MLT-FV-004：证明义务管理规范
（Proof Obligation Management Specification）

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-004 |
| 规范名称 | 证明义务管理规范 |
| 英文名称 | Proof Obligation Management Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属体系 | Modlattice Formal Verification |
| 前置规范 | MLT-FV-001、MLT-FV-002、MLT-FV-003 |
| 后续规范 | MLT-FV-005 |
| 规范类型 | 核心领域规范 |

## 2. 规范目标

### 2.1 建设目标

建立 Modlattice 形式化验证体系中的 Proof Obligation（证明义务）管理机制。

形式化属性描述系统需要满足什么性质；证明义务则将该性质转换为具有明确前提、目标、依赖和验证方法的可执行验证任务。

本规范解决：

1. 如何从形式化属性生成证明义务。
2. 如何将复杂证明目标拆分为可独立验证的子义务。
3. 如何描述证明义务的前置条件和目标命题。
4. 如何管理证明义务之间的依赖关系。
5. 如何将证明义务分配给不同验证引擎。
6. 如何调度、执行和管理证明任务。
7. 如何处理反例、超时、未知和不支持结果。
8. 如何建立证明义务与验证证据之间的关联。
9. 如何支持模型变更后的增量重新验证。
10. 如何由 Agent 协助生成和分析证明义务。

### 2.2 核心定位

Proof Obligation 是 Formal Property 与 Verification Engine 之间的核心桥接对象。

整体关系：

\[
FormalProperty
\rightarrow
ProofObligation
\rightarrow
VerificationTask
\rightarrow
ProofEvidence
\]

其中：

- Formal Property：声明需要成立的性质。
- Proof Obligation：明确需要证明的逻辑目标。
- Verification Task：实际执行验证的任务。
- Proof Evidence：记录验证过程和结果的证据。

这四类对象必须保持独立。

## 3. 核心设计原则

### 3.1 证明目标显式化

每个证明义务必须具有明确的目标命题，不能仅以自然语言任务描述代替。

### 3.2 证明前提显式化

所有前提、假设、公理及依赖定理必须明确记录。

### 3.3 分解过程可追溯

复杂证明义务可以分解为多个子义务，但必须保留父子关系和推导依据。

### 3.4 引擎无关

Proof Obligation 不绑定特定求解器或证明器。

Z3、Alloy、TLA+/TLC、Lean 等工具通过统一验证引擎适配层执行相应任务。

### 3.5 结果可信

证明义务完成不等于目标已经证明。只有验证结果满足规定的可信条件，才能产生有效证明证据。

### 3.6 增量验证

模型、属性或依赖发生变化时，应识别受影响的证明义务，避免无差别地重新执行全部任务。

### 3.7 确定性边界

Agent 可以协助生成证明义务，但正式证明义务必须通过语义检查和规则检查，不能将模型生成内容直接视为可信验证输入。

## 4. Proof Obligation 领域模型

### 4.1 基本定义

证明义务表示在给定上下文和前提条件下，需要证明或检查的目标命题。

定义：

\[
PO=\langle I,T,C,A,G,D,M,E,R\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| \(I\) | 证明义务唯一标识 |
| \(T\) | 证明义务类型 |
| \(C\) | 证明上下文 |
| \(A\) | 前提条件和假设 |
| \(G\) | 目标命题 |
| \(D\) | 依赖集合 |
| \(M\) | 验证方法 |
| \(E\) | 执行配置 |
| \(R\) | 执行结果和证据引用 |

证明义务的核心是：

\[
\Gamma\vdash G
\]

其中 \(\Gamma\) 是证明上下文，包含必要定义、假设、公理和已经建立的前提。

该表达式表示在给定上下文中需要证明目标，而不意味着系统已经证明目标成立。

### 4.2 领域对象

| 对象 | 职责 |
|---|---|
| ProofObligation | 证明义务主体 |
| ProofContext | 证明上下文 |
| ProofGoal | 目标命题 |
| ProofAssumption | 前提和假设 |
| ProofDependency | 证明依赖 |
| ProofDecomposition | 证明分解关系 |
| VerificationTask | 验证执行任务 |
| VerificationAttempt | 单次执行记录 |
| Counterexample | 反例 |
| ProofEvidence | 证明证据 |

### 4.3 对象关系

```mermaid
classDiagram
    class FormalProperty {
        property_id
        property_version
        formal_expression
    }

    class ProofObligation {
        obligation_id
        obligation_type
        status
        priority
    }

    class ProofContext {
        context_id
        semantic_version
        assumptions
    }

    class ProofGoal {
        goal_id
        expression
        goal_kind
    }

    class ProofDependency {
        dependency_id
        dependency_type
    }

    class VerificationTask {
        task_id
        engine_type
        status
    }

    class VerificationAttempt {
        attempt_id
        started_at
        completed_at
        result
    }

    class ProofEvidence {
        evidence_id
        evidence_type
        integrity_hash
    }

    FormalProperty "1" --> "*" ProofObligation
    ProofObligation "1" --> "1" ProofContext
    ProofObligation "1" --> "1" ProofGoal
    ProofObligation "1" --> "*" ProofDependency
    ProofObligation "1" --> "*" VerificationTask
    VerificationTask "1" --> "*" VerificationAttempt
    VerificationAttempt "0..*" --> "*" ProofEvidence
```

## 5. 证明义务分类

### 5.1 结构证明义务

验证模型结构是否满足规定约束。

典型任务：

- 元素引用有效性。
- 类型兼容性。
- 关系基数约束。
- 模型结构一致性。
- 必需元素完整性。

### 5.2 类型证明义务

验证表达式和模型对象是否符合形式化类型系统。

典型任务：

- 表达式类型正确。
- 函数参数类型兼容。
- 返回类型满足预期。
- 类型转换合法。
- 引用类型约束成立。

### 5.3 一致性证明义务

验证多个属性、模型或模型元素之间不存在违反规定的逻辑冲突。

典型任务：

- 属性集合可满足性。
- 跨模型引用一致性。
- 业务规则之间的一致性。
- 状态约束之间的一致性。

### 5.4 不变量证明义务

验证不变量在初始状态成立，并且被所有允许的状态转换保持。

至少包含：

- Initial State Obligation。
- Inductive Preservation Obligation。

### 5.5 操作契约证明义务

验证操作满足其前置条件和后置条件。

包括：

- Precondition Validation。
- Postcondition Verification。
- Frame Condition Verification。
- Termination Verification（需要完全正确性时）。

### 5.6 安全性质证明义务

验证系统无法进入规定禁止的状态。

例如：

\[
\forall s\in ReachableStates,\ \neg Unauthorized(s)
\]

### 5.7 活性性质证明义务

验证在明确的环境及公平性假设下，期望事件最终发生。

### 5.8 精化证明义务

验证具体模型是否满足抽象模型的行为约束。

### 5.9 转换证明义务

验证模型转换过程是否满足输入条件、输出条件和规定的语义保持要求。

### 5.10 工程符合性证明义务

验证生成工程是否满足模型约束和工程契约。

工程构建成功、单元测试通过和形式化符合性证明属于不同证据类别。

## 6. Proof Obligation 元模型

### 6.1 标准定义

```yaml
proof_obligation:
  obligation_id: "PO-ORDER-001"
  name: "订单发货状态必须具有支付记录"

  source:
    property_id: "PROP-ORDER-001"
    property_version: "1.0.0"

  type: "INVARIANT_PRESERVATION"

  target:
    model_id: "order-domain"
    baseline_id: "BL-ORDER-001"

  context:
    semantic_version: "1.0"
    definitions:
      - "Order"
      - "OrderStatus"
      - "PaymentState"

  assumptions:
    - assumption_id: "ASSUME-ORDER-001"

  goal:
    expression: >
      forall o: Order.
      Shipped(o) implies Paid(o)
    language: "MLT-FORMAL"

  dependencies: []

  decomposition:
    strategy: "STANDARD_INVARIANT"

  verification:
    preferred_engine: "AUTO"
    required_capability:
      - "INVARIANT_CHECKING"

  priority: "HIGH"
  status: "DRAFT"
```

### 6.2 必需字段

| 字段 | 必需 | 说明 |
|---|---|---|
| obligation_id | 是 | 唯一标识 |
| name | 是 | 证明义务名称 |
| source | 是 | 来源属性 |
| type | 是 | 义务类型 |
| target | 是 | 验证对象及 Baseline |
| context | 是 | 形式化上下文 |
| assumptions | 是 | 假设集合，可为空 |
| goal | 是 | 目标命题 |
| dependencies | 是 | 依赖集合，可为空 |
| decomposition | 是 | 分解策略 |
| verification | 是 | 验证策略 |
| priority | 是 | 执行优先级 |
| status | 是 | 当前状态 |

### 6.3 标识规则

建议格式：

```text
PO-{DOMAIN}-{SEQUENCE}
```

例如：

```text
PO-ORDER-001
PO-ORDER-002
PO-TRANSFORM-001
PO-PROJECT-001
```

证明义务的标识应稳定，不应因为重新执行而变化。

不同版本通过独立版本字段管理。

## 7. 从属性生成证明义务

### 7.1 生成原则

一个 Formal Property 可以产生一个或多个 Proof Obligation。

\[
P\rightarrow\{PO_1,PO_2,\ldots,PO_n\}
\]

生成过程必须保留：

- 来源属性。
- 属性版本。
- 目标表达式。
- 形式化上下文。
- 假设集合。
- 依赖关系。
- 分解规则。
- 生成规则版本。

### 7.2 不变量生成规则

对于：

\[
Inv(s)
\]

至少生成两个证明义务。

**PO-INIT：初始成立**

\[
\forall s\in S_0,\ Inv(s)
\]

**PO-PRESERVE：转换保持**

\[
\forall s,s',\
Inv(s)\land T(s,s')
\Rightarrow Inv(s')
\]

如果两个证明义务均成立，则可以依据归纳原理证明所有可达状态满足 Inv。

前提是状态系统定义、初始状态集合和转换关系完整且语义明确。

### 7.3 操作契约生成规则

对于：

\[
\{Pre\}\ Op\ \{Post\}
\]

可以生成：

1. 前置条件有效性义务。
2. 操作执行路径上的后置条件义务。
3. 帧条件义务。
4. 异常路径义务。
5. 终止性义务（如果要求完全正确性）。

不同义务的适用性必须由操作语义决定，不能机械地对所有操作生成相同任务。

### 7.4 安全性质生成规则

对于：

\[
\Box\neg BadState
\]

可以根据状态系统生成：

- 初始状态安全义务。
- 状态转换安全保持义务。

对于有限状态系统，可以使用模型检查验证所有可达状态。

对于无限状态系统，则需要适用的归纳不变量、抽象或其他证明方法。

### 7.5 活性性质生成规则

对于：

\[
\Diamond Goal
\]

生成时必须明确：

- 系统状态空间。
- 执行轨迹语义。
- 环境假设。
- 公平性条件。
- 终止或进展条件。

不得将普通不变量检查结果直接作为活性性质证明。

## 8. 证明义务分解机制

### 8.1 分解目标

复杂证明义务可能无法直接交由单一引擎完成，需要分解为多个可验证子义务。

\[
PO\rightarrow\{PO_1,PO_2,\ldots,PO_n\}
\]

分解必须保持逻辑关系。

### 8.2 分解策略

| 策略 | 说明 |
|---|---|
| PROPERTY_DECOMPOSITION | 按属性逻辑结构拆分 |
| DOMAIN_DECOMPOSITION | 按领域对象拆分 |
| STATE_DECOMPOSITION | 按状态空间拆分 |
| CONTROL_FLOW_DECOMPOSITION | 按执行路径拆分 |
| DEPENDENCY_DECOMPOSITION | 按依赖关系拆分 |
| ENGINE_DECOMPOSITION | 按验证引擎能力拆分 |
| REFINEMENT_DECOMPOSITION | 按模型精化层次拆分 |

### 8.3 分解正确性

分解后的子义务必须能够共同支持父义务。

例如：

\[
PO_1\land PO_2\Rightarrow PO
\]

或者存在明确的其他逻辑组合规则。

系统必须记录：

- 父义务。
- 子义务。
- 分解规则。
- 子义务之间的组合关系。
- 分解规则的适用条件。

禁止仅凭子义务全部完成，就自动认定父义务成立。

### 8.4 分解停止条件

当证明义务满足以下条件之一时，可以停止继续分解：

- 可以直接交由某个引擎执行。
- 已达到规定的最小验证粒度。
- 继续分解不再降低验证复杂度。
- 需要专业证明器内部处理。

分解不是越细越好，应避免生成大量没有独立验证价值的子义务。

## 9. 证明上下文管理

### 9.1 ProofContext

证明上下文定义证明义务成立所依赖的逻辑环境。

其内容包括：

- 类型定义。
- 模型定义。
- 语义规则。
- 公理。
- 假设。
- 已证明定理。
- 外部环境约束。
- 依赖版本。

### 9.2 假设管理

每个假设必须具有：

- 唯一标识。
- 假设表达式。
- 来源。
- 适用范围。
- 可信等级。
- 有效期限或失效条件。
- 是否经过独立验证。

假设来源可分为：

- FORMAL_AXIOM。
- DOMAIN_ASSUMPTION。
- ENVIRONMENT_ASSUMPTION。
- EXTERNAL_CONTRACT。
- USER_APPROVED_ASSUMPTION。

### 9.3 假设审计

高关键性证明义务必须支持假设审查。

系统应明确展示：

1. 哪些假设被用于证明。
2. 哪些结论依赖这些假设。
3. 假设是否得到独立验证。
4. 假设变化会影响哪些证明义务。

假设不能被隐藏在验证引擎配置中。

### 9.4 上下文一致性

同一个证明义务的上下文必须保持语义一致。

如果两个依赖证明使用不同的语义版本、不同模型 Baseline 或互不兼容的假设集合，系统必须执行兼容性检查。

## 10. 证明依赖图

### 10.1 定义

证明义务依赖图：

\[
G_{PO}=(V,E)
\]

其中：

- \(V\)：证明义务集合。
- \(E\)：证明义务之间的依赖关系。

### 10.2 依赖类型

| 类型 | 含义 |
|---|---|
| REQUIRES | 前置依赖 |
| USES_LEMMA | 使用已证明引理 |
| USES_THEOREM | 使用已证明定理 |
| SUBGOAL_OF | 属于父义务的子目标 |
| REFINES | 精化依赖 |
| SUPPORTS | 为其他义务提供支持 |

### 10.3 依赖规则

普通证明义务依赖图必须无环。

系统应支持：

- 拓扑排序。
- 依赖完整性检查。
- 依赖状态传播。
- 依赖变更检测。
- 受影响义务识别。

如果依赖项未完成，当前义务可以进入 BLOCKED 状态，不得绕过必要依赖执行正式证明。

### 10.4 依赖状态传播

当依赖义务发生以下变化时，必须重新评估下游义务：

- PROVED 变为 INVALIDATED。
- 属性版本发生变化。
- 证明上下文发生变化。
- 依赖表达式发生变化。
- 证据可信等级发生变化。

依赖状态传播应保留历史记录。

## 11. 验证引擎分配

### 11.1 引擎选择原则

Proof Obligation 不直接绑定具体引擎，而是声明所需能力。

引擎选择由 Verification Orchestration 负责。

### 11.2 能力匹配

| 验证引擎 | 适用证明任务 |
|---|---|
| Z3 | SMT 约束、算术及逻辑可满足性 |
| Alloy Analyzer | 关系模型及有限范围反例搜索 |
| TLA+/TLC | 状态系统、并发及有限状态模型检查 |
| Lean 4 | 定理、逻辑推导及机器检查证明 |
| Static Analyzer | 静态代码属性及部分实现约束 |
| Custom Validator | Modlattice 自定义模型规则 |

具体支持范围以引擎适配器声明的能力为准。

### 11.3 引擎分配依据

至少考虑：

- 义务类型。
- 表达式语言。
- 语义能力。
- 模型规模。
- 状态空间特征。
- 资源预算。
- 可信要求。
- 证据输出能力。

### 11.4 多引擎验证

关键证明义务可以采用多个引擎交叉验证。

但必须明确：

- 多个引擎是否验证同一命题。
- 是否采用相同假设。
- 结果是否具有独立性。
- 是否存在共同的语义实现缺陷。
- 最终结论采用何种组合规则。

多个工具返回相同结果，不自动等于独立证明。

## 12. 执行任务管理

### 12.1 VerificationTask

证明义务进入执行阶段后生成 VerificationTask。

任务应记录：

- Task ID。
- Proof Obligation ID。
- 引擎标识。
- 引擎版本。
- 输入摘要。
- 执行配置。
- 资源预算。
- 超时时间。
- 重试策略。
- 执行状态。

### 12.2 执行状态

| 状态 | 说明 |
|---|---|
| PENDING | 等待执行 |
| BLOCKED | 被依赖项阻塞 |
| READY | 可以执行 |
| RUNNING | 正在执行 |
| COMPLETED | 执行结束 |
| CANCELLED | 已取消 |
| FAILED | 执行失败 |

COMPLETED 仅表示执行结束，不代表证明目标成立。

### 12.3 VerificationAttempt

一次任务可以有多次执行尝试。

例如：

```text
PO-ORDER-001
  ├── Attempt-001: TIMEOUT
  ├── Attempt-002: UNKNOWN
  └── Attempt-003: PROVED
```

历史尝试不得被覆盖。

最终状态必须根据当前有效尝试、依赖关系和证据策略计算，不能简单采用最后一次执行的字符串结果。

### 12.4 资源管理

执行配置至少支持：

- CPU 限制。
- 内存限制。
- 执行时间限制。
- 最大状态空间或搜索范围。
- 并发任务数量。
- 取消机制。
- 重试次数。

超时和资源不足应保留为执行状态或结果诊断，不得伪装为验证失败或证明成功。

## 13. 结果分类与完成条件

### 13.1 验证结果

| 结果 | 含义 |
|---|---|
| PROVED | 在声明范围内得到有效证明 |
| DISPROVED | 存在违反目标的反例 |
| UNKNOWN | 当前方法无法确定 |
| TIMEOUT | 超过执行时间限制 |
| UNSUPPORTED | 当前引擎不支持 |
| ERROR | 执行异常 |
| NOT_CHECKED | 尚未执行 |

### 13.2 SMT 结果映射

SMT 求解器通常返回 SAT、UNSAT 或 UNKNOWN。

这些结果必须结合具体验证目标解释。

例如：

要证明：

\[
\Gamma\models P
\]

可以尝试检查：

\[
\Gamma\land\neg P
\]

- 如果该公式 UNSAT，则在相应逻辑语义和假设下，支持证明 \(\Gamma\models P\)。
- 如果该公式 SAT，则存在满足上下文但违反 P 的模型，构成反例。
- 如果该公式 UNKNOWN，则无法确定。

如果原始任务是检查：

\[
\Gamma\land P
\]

那么 SAT 只表示约束存在满足解，并不表示 P 已被证明为必然成立。

### 13.3 父子义务完成条件

父义务完成必须满足：

1. 所有必要子义务达到规定状态。
2. 子义务结果符合分解规则。
3. 依赖项有效。
4. 证明上下文一致。
5. 证据组合规则成立。

任何一个必要子义务为 UNKNOWN、TIMEOUT 或 UNSUPPORTED，都不能直接将父义务标记为 PROVED。

## 14. 反例与失败管理

### 14.1 Counterexample

反例用于说明目标命题在当前前提和模型下不成立。

建议结构：

```yaml
counterexample:
  counterexample_id: "CEX-ORDER-001"
  obligation_id: "PO-ORDER-001"

  source:
    baseline_id: "BL-ORDER-001"

  violation:
    target_expression: "Shipped(o) implies Paid(o)"
    violated_condition: "Shipped(o) = true"

  trace:
    - state: "CREATED"
    - state: "SHIPPED"

  variable_assignments:
    paymentState: "UNPAID"

  engine:
    name: "TLC"
    version: "configured-version"
```

以上示例用于展示反例结构，实际反例必须由验证执行产生。

### 14.2 反例处理

Agent 可以：

- 分析反例路径。
- 解释违反的业务约束。
- 定位关联模型元素。
- 提出模型修复建议。
- 建议新增或修改属性。

修复后必须产生新的模型版本或 Baseline，并重新执行受影响的证明义务。

### 14.3 失败分类

- LOGIC_FAILURE：目标命题不成立。
- CONTEXT_FAILURE：证明上下文不完整或不一致。
- TYPE_FAILURE：类型检查失败。
- DEPENDENCY_FAILURE：依赖未满足。
- ENGINE_FAILURE：验证引擎执行失败。
- RESOURCE_FAILURE：资源限制导致无法完成。
- CONFIGURATION_FAILURE：执行配置错误。

不同失败类型应使用不同的诊断和恢复策略。

## 15. 增量证明与变更影响分析

### 15.1 建设目标

当模型或属性发生变化时，只重新执行受影响的证明义务。

### 15.2 变更来源

- 模型元素变化。
- 属性表达式变化。
- 语义定义变化。
- 假设变化。
- 依赖定理变化。
- 验证引擎升级。
- 验证配置变化。
- Prototype 或 Mapping 变化。

### 15.3 影响分析

建立以下关联：

\[
ModelElement
\rightarrow FormalProperty
\rightarrow ProofObligation
\rightarrow VerificationTask
\]

通过依赖图和输入摘要识别受影响范围。

### 15.4 增量执行策略

| 变化类型 | 处理策略 |
|---|---|
| 注释变化 | 通常无需重新验证 |
| 非相关元素变化 | 保留原证据，执行适用性检查 |
| 属性表达式变化 | 必须重新验证 |
| 语义版本变化 | 必须重新评估并重新验证 |
| 假设变化 | 重新评估全部受影响义务 |
| 依赖证明失效 | 传播失效并重新调度 |
| 引擎重大升级 | 执行兼容性与可信性评估 |

### 15.5 证据复用

证据复用必须满足：

- 输入语义一致。
- Baseline 或已证明等价的输入一致。
- 假设集合一致。
- 依赖集合一致。
- 引擎及验证规则兼容。
- 证据完整性可验证。

仅仅因为两个模型名称相同，不允许复用证明结果。

## 16. Agent 协作规范

### 16.1 Agent 职责

Agent 可以：

1. 从 Formal Property 生成候选 Proof Obligation。
2. 建议证明义务类型。
3. 建议证明分解策略。
4. 分析证明依赖。
5. 建议验证引擎。
6. 解释执行结果。
7. 分析反例。
8. 提出修复建议。
9. 生成验证报告。

### 16.2 Agent 权限边界

Agent 不得：

- 跳过属性类型检查。
- 修改形式化表达式却保留原始版本标识。
- 隐藏必要假设。
- 绕过证明依赖。
- 将执行结束直接标记为 PROVED。
- 修改验证引擎的原始输出。
- 删除失败记录。
- 将反例解释为无关异常而自动关闭证明义务。

### 16.3 Agent 工作流

```mermaid
flowchart TD
    A[Formal Property] --> B[Agent分析属性]
    B --> C[生成Proof Obligation]
    C --> D[上下文检查]
    D --> E[分解与依赖分析]
    E --> F[生成执行计划]
    F --> G[验证服务调度]
    G --> H[专业验证引擎]
    H --> I[结果与证据]
    I --> J{验证结果}
    J -->|PROVED| K[登记有效证据]
    J -->|DISPROVED| L[反例分析]
    J -->|UNKNOWN| M[补充分析或更换策略]
    J -->|ERROR| N[故障诊断]
    L --> O[Agent提出修复建议]
    M --> F
    N --> F
```

## 17. 安全与可信计算要求

1. 证明任务必须具有唯一标识。
2. 所有任务输入必须具有内容摘要。
3. 验证引擎必须运行在受控环境。
4. 任务执行必须具备资源隔离。
5. 外部工具输出必须经过格式和完整性检查。
6. 验证结果必须保留原始输出。
7. 证明义务及其依赖变化必须记录审计事件。
8. 高风险证明任务必须支持独立复核。
9. 证明执行与 Agent 自然语言解释必须分离。
10. 不可信证明工件不得直接进入可信证据库。

## 18. 与 Modlattice 其他模块的关系

| 模块 | 交互关系 |
|---|---|
| Model Management | 提供模型、版本及 Baseline |
| Formal Semantics | 提供统一语义及解释规则 |
| Formal Property | 提供待证明性质 |
| Proof Obligation | 分解和管理证明目标 |
| Verification Orchestration | 调度和执行验证任务 |
| Verification Engine | 执行实际验证 |
| Proof Evidence | 保存结果与证明材料 |
| Prototype/Mapping | 提供转换规则及验证目标 |
| Project Generation | 提供工程符合性验证对象 |
| Agent Runtime | 协助属性分析、任务生成和结果解释 |
| MCP Server | 对外提供证明义务管理能力 |

### 18.1 推荐能力接口

建议提供以下领域操作：

| 操作 | 说明 |
|---|---|
| `generate_obligations` | 从属性生成证明义务 |
| `validate_obligation` | 检查证明义务定义 |
| `decompose_obligation` | 分解证明义务 |
| `resolve_dependencies` | 解析依赖关系 |
| `plan_verification` | 生成验证计划 |
| `submit_verification` | 提交验证任务 |
| `get_obligation_status` | 查询义务状态 |
| `get_counterexample` | 获取反例 |
| `analyze_proof_impact` | 分析变更影响 |
| `invalidate_obligations` | 使受影响义务失效 |

接口属于能力设计，不意味着这些接口已经完成代码实现。

## 19. 非目标

本规范不负责：

1. 定义完整形式化语义体系。
2. 定义 Formal Property 的全部分类。
3. 实现具体定理证明器。
4. 实现 SMT 求解算法。
5. 定义所有验证引擎的内部协议。
6. 实现完整 CI/CD 工作流。
7. 直接生成工程代码。
8. 代替人工对领域假设进行确认。

这些能力由其他规范和专业引擎负责。

## 20. 验收标准

| 编号 | 验收要求 | 优先级 |
|---|---|---|
| AC-001 | 建立统一 ProofObligation 元模型 | P0 |
| AC-002 | 每个证明义务必须关联来源属性 | P0 |
| AC-003 | 每个证明义务必须具有明确目标命题 | P0 |
| AC-004 | 支持显式证明上下文和假设集合 | P0 |
| AC-005 | 支持结构、类型、一致性和不变量证明义务 | P0 |
| AC-006 | 支持操作契约证明义务 | P0 |
| AC-007 | 支持安全和活性证明义务 | P0 |
| AC-008 | 支持从不变量生成初始成立和转换保持义务 | P0 |
| AC-009 | 支持证明义务分解和父子关系管理 | P0 |
| AC-010 | 分解规则必须能够说明子义务如何支持父义务 | P0 |
| AC-011 | 支持依赖图和循环依赖检测 | P0 |
| AC-012 | 支持验证引擎能力匹配 | P0 |
| AC-013 | 支持执行任务和多次执行尝试管理 | P0 |
| AC-014 | 区分执行状态和证明结果 | P0 |
| AC-015 | 支持反例保存及追溯 | P0 |
| AC-016 | 支持证明义务增量失效和重新执行 | P0 |
| AC-017 | 支持模型 Baseline 与证据绑定 | P0 |
| AC-018 | Agent 无法直接伪造或签发 PROVED | P0 |
| AC-019 | 支持任务输入摘要和执行审计 | P1 |
| AC-020 | 支持多引擎交叉验证及结果组合规则 | P1 |

## 21. 架构决策记录（ADR）

### ADR-FV-023：证明义务独立于形式化属性

**决策：** Formal Property 与 Proof Obligation 使用独立领域对象。

**理由：** 一个属性可能需要多个不同类型的证明任务；证明义务也需要独立管理执行状态和证据。

### ADR-FV-024：证明义务必须显式声明目标

**决策：** 所有机器验证任务必须具有明确的目标命题。

**理由：** 避免将模糊任务描述直接提交给验证引擎。

### ADR-FV-025：证明分解必须具有逻辑依据

**决策：** 子义务只有在存在有效组合规则时，才能共同支持父义务。

**理由：** 防止错误的任务拆分造成虚假的证明完成状态。

### ADR-FV-026：证明上下文必须显式管理

**决策：** 假设、公理、定义和依赖定理必须纳入 ProofContext。

**理由：** 保证证明结论的前提透明且可追溯。

### ADR-FV-027：执行状态与验证结果分离

**决策：** VerificationTask 的执行状态与 ProofObligation 的证明结论分别管理。

**理由：** 任务执行成功不等于证明目标成立。

### ADR-FV-028：支持多次验证尝试

**决策：** 一个证明义务允许具有多个不可覆盖的 VerificationAttempt。

**理由：** 保留不同引擎、配置和资源条件下的执行历史。

### ADR-FV-029：增量证明采用依赖影响分析

**决策：** 根据模型元素、属性、上下文及证明依赖确定重新验证范围。

**理由：** 在保持可信性的同时减少重复验证成本。

### ADR-FV-030：验证引擎采用能力声明式分配

**决策：** Proof Obligation 描述所需能力，由验证编排层选择实际引擎。

**理由：** 降低证明义务与具体工具之间的耦合。

## 22. 后续规范

下一份规范：

**MLT-FV-005《验证引擎集成规范》（Verification Engine Integration Specification）**

重点定义：

1. 验证引擎统一抽象模型。
2. Engine Adapter 架构。
3. 验证能力声明与能力匹配。
4. 统一输入和输出协议。
5. Z3、Alloy、TLA+/TLC、Lean 4 集成边界。
6. 引擎执行隔离与资源治理。
7. 证明工件及反例标准化。
8. 引擎结果可信性检查。
9. 多引擎协作和结果组合。
10. 引擎版本、兼容性和生命周期管理。

**本规范冻结原则：Proof Obligation 是形式化属性通向实际验证执行的标准化桥梁。任何证明结论都必须能够追溯到明确的属性、目标命题、证明上下文、依赖关系和验证证据。执行任务完成不等于证明成立，子义务完成也不自动等于父义务成立。**