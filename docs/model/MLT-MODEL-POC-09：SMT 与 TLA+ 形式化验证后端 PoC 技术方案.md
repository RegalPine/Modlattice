# MLT-MODEL-POC-09：SMT 与 TLA+ 形式化验证后端 PoC 技术方案

- **文档编号**：MLT-MODEL-POC-09
- **文档名称**：SMT 与 TLA+ 形式化验证后端 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：设计待实施
- **优先级**：P1
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～08

---

## 1. 建设目标

### 1.1 核心目标

验证 Modlattice 能否将多建模语言中的不同性质分配给适当的形式化验证后端，并形成统一的执行、评估和证据管理机制。

本 PoC 重点验证：

1. SMT 后端：约束求解、可满足性分析和反例生成。
2. TLA+ 后端：状态转换系统、并发行为和时序性质检查。
3. Lean 4 后端：定义、定理、不变量及证明项检查。
4. 多后端任务规划和统一调度。
5. 多后端结果的语义区分和联合裁决。
6. 形式化结果与原始模型、映射和 Baseline 的追踪。

### 1.2 核心问题

| 问题 | 验证目标 |
|---|---|
| 如何选择后端 | 根据性质类型和语义能力选择 |
| 如何表达约束 | 建立统一形式化任务接口 |
| 如何产生反例 | 保存可解释、可追踪的反例 |
| 如何检查并发 | 使用状态空间和行为模型检查 |
| 如何组合后端 | 支持任务依赖和结果关联 |
| 如何处理结果差异 | 按后端语义和验证范围裁决 |
| 如何保证可信性 | 固定版本、输入、环境和证据 |

### 1.3 非目标

本 PoC 不负责：

- 重新实现 Lean 4 后端。
- 自研 SMT 求解器。
- 自研 TLA+ 模型检查器。
- 证明所有模型性质均可自动化。
- 将不同后端的结果简单投票。
- 将有限状态空间检查等同于一般数学证明。

---

## 2. 多后端职责边界

### 2.1 后端能力对比

| 能力 | Lean 4 | SMT | TLA+ |
|---|---|---|---|
| 类型与定义 | 强 | 依理论而定 | 有限模型表达 |
| 定理证明 | 强 | 部分自动证明 | 非主要用途 |
| 约束可满足性 | 可编码 | 强 | 可表达 |
| 反例搜索 | 需构造 | 强 | 强 |
| 状态转换 | 可编码 | 可编码 | 原生适合 |
| 并发行为 | 可编码 | 有限约束表达 | 原生适合 |
| 时序性质 | 需编码 | 依逻辑理论 | 原生支持 |
| 证明项检查 | 可信内核 | 求解器可信性需审查 | 检查器及执行环境需审查 |

### 2.2 选择原则

**Lean 4 适合回答：**

- 给定定义和假设，某个定理是否成立？
- 某个不变量是否可以从状态转换规则中推导？
- 某个形式化定义是否满足指定性质？

**SMT 适合回答：**

- 一组约束是否可满足？
- 两组约束是否存在冲突？
- 是否存在满足条件的变量赋值？
- 是否存在违反约束的反例？

**TLA+ 适合回答：**

- 系统是否可能进入非法状态？
- 某个状态是否可达？
- 并发操作是否可能发生冲突？
- 是否存在死锁或活性问题？
- 系统是否满足指定安全性和活性性质？

### 2.3 不得混用的概念

| 结果 | 正确解释 |
|---|---|
| SMT SAT | 找到了满足当前编码约束的模型 |
| SMT UNSAT | 当前约束集合不可满足 |
| SMT UNKNOWN | 求解器无法确定 |
| TLA+ Model Check Success | 在指定模型和检查范围内通过检查 |
| TLA+ Counterexample | 在当前模型中发现违反性质的行为 |
| Lean PROVED | 指定命题在给定定义、假设和可信边界内通过内核检查 |

SMT 的 SAT 不代表软件需求正确；UNSAT 也不自动证明业务模型错误。

TLA+ 的有限状态模型检查成功，不代表所有未建模状态、外部环境和无限状态行为均已验证。

---

## 3. 总体架构

### 3.1 逻辑架构

```text
             Formal Validation Task
                       |
                       v
              Property Classifier
                       |
                       v
              Backend Planner
                       |
          +------------+------------+
          |            |            |
          v            v            v
       Lean 4         SMT          TLA+
       Adapter       Adapter      Adapter
          |            |            |
          v            v            v
       Lean 4       Solver       TLC / Other
          |            |            |
          +------------+------------+
                       |
                       v
               Result Normalizer
                       |
                       v
               Evidence Collector
                       |
                       v
               Formal Assessor
                       |
                       v
               Unified Report
```

### 3.2 核心模块

| 模块 | 职责 |
|---|---|
| Formal Task Registry | 形式化任务注册 |
| Property Classifier | 性质分类 |
| Backend Capability Registry | 后端能力管理 |
| Backend Planner | 后端选择与组合 |
| SMT Adapter | SMT 输入生成及执行 |
| TLA+ Adapter | TLA+ 模型生成及执行 |
| Lean Adapter | 对接 POC-08 |
| Result Normalizer | 结果标准化 |
| Counterexample Analyzer | 反例分析 |
| Evidence Collector | 证据收集 |
| Formal Assessor | 统一评估 |
| Reproducibility Manager | 执行复现 |

---

## 4. 统一形式化任务模型

### 4.1 Formal Validation Task

```text
FormalValidationTask
├── TaskId
├── BaselineId
├── Property
│   ├── PropertyId
│   ├── PropertyType
│   ├── Expression
│   └── Scope
├── ModelReferences
├── MappingReferences
├── Assumptions
├── BackendConstraints
├── ResourceLimits
├── Dependencies
└── ExpectedEvidence
```

### 4.2 Property Type

建议定义：

- TYPE_PROPERTY
- STRUCTURAL_PROPERTY
- CONSTRAINT_PROPERTY
- SATISFIABILITY_PROPERTY
- INVARIANT_PROPERTY
- REACHABILITY_PROPERTY
- SAFETY_PROPERTY
- LIVENESS_PROPERTY
- TEMPORAL_PROPERTY
- REFINEMENT_PROPERTY
- THEOREM_PROPERTY
- EQUIVALENCE_PROPERTY

性质分类不等于后端选择。具体选择还必须考虑表达能力、求解能力、模型规模及可信要求。

### 4.3 Backend Capability

```text
BackendCapability
├── BackendId
├── BackendVersion
├── SupportedPropertyTypes
├── SupportedLogic
├── InputFormat
├── OutputFormat
├── MaxResourcePolicy
├── TrustProfile
└── Limitations
```

后端能力必须由实际适配器声明，并通过实验验证，不得仅依据工具宣传资料声明全部支持。

---

## 5. SMT 后端 PoC

### 5.1 目标

验证 Modlattice 能否将模型约束转换为 SMT-LIB 等标准输入，并调用实际求解器完成：

- SAT 检查。
- UNSAT 检查。
- 约束冲突分析。
- 反例生成。
- 部分模型约束验证。

### 5.2 技术候选

- SMT-LIB 2：统一输入表达。
- Z3：首期候选求解器。
- cvc5：替代候选及交叉验证。
- Rust：输入生成、执行管理和结果解析。

最终求解器选型需要通过兼容性、许可、性能和可信性实验确定。

### 5.3 约束转换

```text
Source Models
     |
     v
Constraint Extraction
     |
     v
Constraint Normalization
     |
     v
SMT-LIB Generation
     |
     v
Solver Execution
     |
     v
SAT / UNSAT / UNKNOWN
     |
     v
Model / Core / Evidence
```

### 5.4 TaskFlow 实验

约束：

1. 每个 Task 必须关联一个 Project。
2. Task 标题不能为空。
3. Task 状态必须属于合法集合。
4. Project 必须存在。
5. Task ID 必须唯一。

示例 SMT-LIB：

```lisp
(set-logic QF_LIA)

(declare-const projectId Int)
(declare-const taskProjectId Int)
(declare-const titleLength Int)

(assert (>= projectId 1))
(assert (= taskProjectId projectId))
(assert (> titleLength 0))

(check-sat)
(get-model)
```

该示例验证的是受限整数约束，不包含真实数据库状态和完整业务语义。

### 5.5 冲突实验

增加矛盾约束：

```lisp
(assert (= projectId 1))
(assert (= taskProjectId 2))
(assert (= taskProjectId projectId))
(check-sat)
```

预期结果：UNSAT。

需要进一步判断：

- 是否由模型本身产生矛盾？
- 是否由映射规则引入矛盾？
- 是否由验证器错误生成约束？
- 是否由用户确认的业务假设导致冲突？

### 5.6 反例提取

对于 SAT 结果，应提取模型赋值。

对于违反性质的反例，应通过断言性质的否定构造搜索任务。

例如：

```text
Required Property:
Task belongs to an existing Project.

Counterexample Search:
Find a Task whose Project reference does not exist.
```

必须将变量赋值重新关联到原始模型元素和映射规则。

### 5.7 UNSAT Core

当求解器支持时，尝试提取 UNSAT Core。

用途：

- 识别互相冲突的约束。
- 定位产生冲突的模型元素。
- 为 Agent 提供冲突解释依据。

UNSAT Core 只代表求解器当前约束表达中的冲突子集，不一定是唯一的最小冲突集合。

---

## 6. TLA+ 后端 PoC

### 6.1 目标

验证 Modlattice 是否能够从 UML State Machine、BPMN 流程及相关业务规则中提取受限行为模型，并利用 TLA+ 进行状态空间检查。

重点包括：

- 状态转换。
- 状态不变量。
- 可达性。
- 安全性。
- 活性。
- 并发操作。
- 死锁。

### 6.2 技术候选

- TLA+：形式化行为描述。
- TLC：模型检查器。
- SANY：TLA+ 语法和语义分析工具。
- Rust：模型生成、执行和结果管理。

TLC 的实际版本及执行参数必须固定并记录。

### 6.3 模型结构

```text
BehaviorModel
├── Variables
├── Init
├── Next
├── Invariants
├── SafetyProperties
├── LivenessProperties
├── Constants
└── StateConstraints
```

### 6.4 TaskFlow 状态模型

首期状态：

```text
CREATED
IN_PROGRESS
COMPLETED
CANCELLED
```

转换关系：

```text
CREATED
   |
   +------> IN_PROGRESS
   |             |
   |             +------> COMPLETED
   |             |
   |             +------> CANCELLED
   |
   +------> CANCELLED
```

### 6.5 TLA+ 实验示例

```tla
---------------- MODULE TaskFlow ----------------

EXTENDS Naturals

CONSTANTS
    Created,
    InProgress,
    Completed,
    Cancelled

VARIABLES status

Statuses ==
    {Created, InProgress, Completed, Cancelled}

Init ==
    status = Created

StartTask ==
    /\ status = Created
    /\ status' = InProgress

CompleteTask ==
    /\ status = InProgress
    /\ status' = Completed

CancelTask ==
    /\ status \in {Created, InProgress}
    /\ status' = Cancelled

Next ==
    \/ StartTask
    \/ CompleteTask
    \/ CancelTask

TypeOK ==
    status \in Statuses

Spec ==
    Init /\ [][Next]_status

=================================================
```

该模型用于演示状态转换表达。正式实验必须配置常量、类型不变量和检查属性，并确认模型与 UML 原始状态机之间的映射。

### 6.6 安全性实验

检查：

- Task 状态始终属于合法集合。
- COMPLETED 不允许返回 CREATED。
- CANCELLED 不允许发生普通执行状态转换。
- 未满足业务前置条件的操作不能成功。

安全性一般表示系统永远不会进入某类非法状态。

### 6.7 活性实验

候选性质：

- 已开始且持续满足完成条件的 Task 最终能够完成。
- 已提交的有效操作最终得到处理。

活性性质必须明确公平性假设。

例如，在没有公平性条件时，系统可能一直选择其他可执行动作，导致某个 Task 永远得不到调度。

因此，不能仅通过增加一个最终性断言就宣称业务具备活性保障。

### 6.8 并发实验

构造两个并发操作：

- 操作 A：完成 Task。
- 操作 B：取消 Task。

分析：

1. 两个操作能否同时成功？
2. 是否存在非法终态？
3. 是否存在状态覆盖？
4. 是否需要串行化？
5. 是否需要版本冲突检测？

这些问题适合通过状态空间探索识别潜在交错执行问题。

---

## 7. 多后端任务规划

### 7.1 规划原则

Backend Planner 根据以下维度选择：

- Property Type。
- 模型语义类型。
- 形式化表达能力。
- 输入完整性。
- 验证范围。
- 资源限制。
- 可信等级。
- 复现要求。

### 7.2 任务分配示例

| 验证目标 | 首选后端 | 可选辅助后端 |
|---|---|---|
| Task 必须关联 Project | Lean / SMT | Structural Validator |
| 一组业务约束是否冲突 | SMT | Lean |
| 状态转换是否合法 | TLA+ | Lean |
| 状态不变量可否推导 | Lean | TLA+ |
| 并发操作是否产生冲突 | TLA+ | SMT |
| 指定状态是否可达 | TLA+ | SMT |
| 数学定理证明 | Lean | SMT 辅助 |
| 复杂映射约束冲突 | SMT | Lean |

### 7.3 组合执行模式

- SINGLE_BACKEND：单后端执行。
- SEQUENTIAL：按依赖顺序执行。
- PARALLEL：多个独立后端并行执行。
- CROSS_CHECK：多个后端检查同一受限性质。
- ASSUME_GUARANTEE：不同模型分段验证并组合结果。

多后端组合必须明确各自的证明义务，不能因为多个工具给出相同结论就自动提高可信等级。

---

## 8. 结果标准化

### 8.1 Backend Result

```text
BackendResult
├── ExecutionId
├── BackendId
├── BackendVersion
├── ExecutionStatus
├── RawResult
├── NormalizedResult
├── Counterexamples
├── Diagnostics
├── Assumptions
└── EvidenceReferences
```

### 8.2 执行状态

- PENDING
- RUNNING
- SUCCEEDED
- FAILED
- TIMEOUT
- CANCELLED
- REJECTED

### 8.3 后端原始结果

SMT：

- SAT
- UNSAT
- UNKNOWN
- ERROR

TLA+：

- MODEL_CHECK_SUCCESS
- PROPERTY_VIOLATION
- DEADLOCK_FOUND
- INCONCLUSIVE
- ERROR

Lean：

- PROVED
- DISPROVED（仅有有效反例或否定证明时）
- UNKNOWN
- FAILED
- TIMEOUT

### 8.4 统一评估结果

继续沿用 MLT-MODEL-05 的：

- PROVED
- DISPROVED
- UNKNOWN
- INCONCLUSIVE
- TIMEOUT
- FAILED
- BLOCKED
- NOT_APPLICABLE

必须保留后端原始结果，不能只保存统一结果。

---

## 9. 多后端结果冲突裁决

### 9.1 裁决原则

不同后端结果不能通过多数投票决定正确性。

必须检查：

1. 是否使用相同模型 Baseline。
2. 是否使用相同形式化映射。
3. 是否使用相同假设。
4. 是否验证相同性质。
5. 是否采用相同状态空间和约束范围。
6. 是否存在抽象或近似。
7. 是否存在求解器能力差异。

### 9.2 结果差异案例

| Lean | SMT | TLA+ | 初步裁决 |
|---|---|---|---|
| PROVED | SAT | 通过 | 检查 SAT 是否只是满足约束，而非违反性质 |
| PROVED | 反例 | 通过 | 检查 Lean 假设和 SMT 反例范围 |
| PROVED | UNSAT | 通过 | 检查 SMT 是否验证了相互冲突的约束集合 |
| 未完成 | SAT | 反例 | 分别审查 SMT 模型和 TLA+ 行为轨迹 |
| TIMEOUT | UNKNOWN | 超时 | UNKNOWN / TIMEOUT |
| PROVED | UNSAT | 反例 | 优先检查形式化定义、假设和任务是否一致 |

### 9.3 裁决流程

```text
Backend Results
      |
      v
Compare Baseline
      |
      v
Compare Formalization
      |
      v
Compare Assumptions
      |
      v
Compare Property Scope
      |
      v
Analyze Counterexamples
      |
      v
Assess Trust Boundary
      |
      v
Formal Adjudication
```

### 9.4 裁决责任

- 自动化验证器：提供技术结果。
- Agent：分析差异、生成调查建议。
- Formal Assessor：按照规则形成评估。
- 用户或授权领域专家：裁决业务语义和未明确假设。
- 系统治理策略：控制正式证明的发布条件。

---

## 10. 反例统一表示

### 10.1 Counterexample

```text
Counterexample
├── CounterexampleId
├── BackendId
├── PropertyId
├── BaselineId
├── InitialState
├── StateSequence
├── VariableAssignments
├── ViolatedConstraint
├── SourceElementReferences
├── MappingReferences
└── EvidenceReference
```

### 10.2 反例追踪

TLA+：

```text
Counterexample Trace
    |
    v
State Transition
    |
    v
TLA+ Variable
    |
    v
Formalization Mapping
    |
    v
UML / BPMN Element
```

SMT：

```text
SAT Model
    |
    v
Variable Assignment
    |
    v
Constraint Reference
    |
    v
Source Model Element
```

如果反例无法映射回源模型元素，应标记为 FORMALIZATION_GAP 或 TRACEABILITY_GAP，不得直接判定原始模型存在缺陷。

---

## 11. 多后端证据管理

### 11.1 证据结构

```text
FormalEvidenceBundle
├── BundleId
├── BaselineId
├── PropertyId
├── FormalizationReferences
├── AssumptionSet
├── BackendExecutions
│   ├── LeanEvidence
│   ├── SMTEvidence
│   └── TLAEvidence
├── Counterexamples
├── Assessment
└── ReproducibilityManifest
```

### 11.2 SMT 证据

至少包括：

- SMT-LIB 源码。
- 求解器名称和版本。
- Logic。
- 输入约束 Hash。
- 求解结果。
- 模型赋值或 UNSAT Core（如果可用）。
- 执行日志。
- 资源限制。

### 11.3 TLA+ 证据

至少包括：

- TLA+ 源码。
- 工具版本。
- 模型配置。
- 常量和状态约束。
- 检查属性。
- 状态空间规模。
- 检查结果。
- 反例轨迹。
- 执行日志。

### 11.4 Lean 证据

沿用 POC-08 的证据结构。

---

## 12. Rust 工程实现建议

### 12.1 模块结构

```text
crates/
├── modlattice-formal-core/
├── modlattice-formal-planner/
├── modlattice-formal-backend/
├── modlattice-smt-adapter/
├── modlattice-tla-adapter/
├── modlattice-lean-adapter/
├── modlattice-counterexample/
├── modlattice-formal-assessor/
├── modlattice-formal-evidence/
└── modlattice-formal-poc/
```

### 12.2 统一接口

```rust
pub trait FormalBackend {
    fn backend_id(&self) -> &str;

    fn capabilities(&self) -> BackendCapabilities;

    fn execute(
        &self,
        task: &FormalValidationTask,
    ) -> Result<BackendExecutionResult, BackendError>;
}
```

具体实现需要根据不同后端的执行模型采用适当的异步任务管理机制。

### 12.3 执行隔离

SMT 和 TLA+ 输入均可能由 Agent 或外部模型生成。

必须：

- 对输入大小设置限制。
- 对执行时间设置限制。
- 对内存设置限制。
- 隔离临时工作目录。
- 限制外部文件访问。
- 记录工具版本和命令参数。
- 对异常输出进行安全解析。
- 禁止 Agent 直接构造任意宿主机命令。

---

## 13. 自动化测试

### 13.1 SMT 测试

| 编号 | 测试内容 |
|---|---|
| SMT-001 | 简单约束 SAT |
| SMT-002 | 矛盾约束 UNSAT |
| SMT-003 | UNKNOWN 结果处理 |
| SMT-004 | 模型赋值解析 |
| SMT-005 | UNSAT Core 提取 |
| SMT-006 | 错误输入处理 |
| SMT-007 | 执行超时 |
| SMT-008 | 反例追踪 |

### 13.2 TLA+ 测试

| 编号 | 测试内容 |
|---|---|
| TLA-001 | 状态模型解析 |
| TLA-002 | 状态不变量检查 |
| TLA-003 | 非法状态反例 |
| TLA-004 | 状态可达性 |
| TLA-005 | 死锁检测 |
| TLA-006 | 并发交错执行 |
| TLA-007 | 活性性质 |
| TLA-008 | 状态空间限制 |

### 13.3 多后端测试

| 编号 | 测试内容 |
|---|---|
| FB-001 | 单后端调度 |
| FB-002 | 顺序执行 |
| FB-003 | 并行执行 |
| FB-004 | 交叉验证 |
| FB-005 | 不同结果裁决 |
| FB-006 | 假设差异检测 |
| FB-007 | 证据关联 |
| FB-008 | 历史结果复现 |

---

## 14. 优先级

### P0

- SMT Adapter 最小实现。
- TLA+ Adapter 最小实现。
- SAT / UNSAT 结果解析。
- TLA+ 状态不变量检查。
- 统一 Formal Task。
- 统一 Evidence。
- TaskFlow 约束与状态实验。

### P1

- 反例统一追踪。
- 多后端任务规划。
- 多后端交叉验证。
- 活性检查。
- UNSAT Core 分析。
- 多后端结果裁决。

### P2

- 增量模型检查。
- 大规模状态空间优化。
- 复杂 SMT 理论支持。
- 多求解器交叉比较。
- 证明任务成本优化。

---

## 15. 验收标准

### 15.1 SMT 验收

1. 能够生成有效 SMT 输入。
2. 能够调用实际求解器。
3. 能够区分 SAT、UNSAT、UNKNOWN 和 ERROR。
4. 能够保存模型赋值或冲突证据。
5. 能够追踪约束来源。

### 15.2 TLA+ 验收

1. 能够生成或加载 TLA+ 模型。
2. 能够调用实际模型检查器。
3. 能够检查指定不变量。
4. 能够发现预设非法状态。
5. 能够保存状态轨迹。
6. 能够区分安全性与活性问题。

### 15.3 多后端验收

1. 能够按性质选择适当后端。
2. 能够关联同一 Baseline 下的多个执行。
3. 能够识别假设和形式化范围差异。
4. 能够解释后端结果不一致的原因。
5. 不通过投票决定证明结论。
6. 能够形成完整的证据包。

### 15.4 完成定义

必须有真实 SMT 求解器执行记录、真实 TLA+ 模型检查结果、反例数据、多后端裁决案例及自动化测试报告。

设计完成、示例代码生成或单纯工具调用成功均不代表 PoC 通过。

---

## 16. 候选架构决策

以下 ADR 待 PoC 验证：

| ADR | 主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-049 | SMT 标准输入 | SMT-LIB |
| ADR-MODEL-POC-050 | SMT 首期求解器 | Z3 候选 |
| ADR-MODEL-POC-051 | SMT 交叉验证 | cvc5 候选 |
| ADR-MODEL-POC-052 | 行为形式化 | TLA+ |
| ADR-MODEL-POC-053 | TLA+ 检查器 | TLC |
| ADR-MODEL-POC-054 | 后端任务规划 | Capability Registry 驱动 |
| ADR-MODEL-POC-055 | 统一结果 | 原始结果与评估结果分离 |
| ADR-MODEL-POC-056 | 反例表示 | 统一 Counterexample 对象 |
| ADR-MODEL-POC-057 | 多后端裁决 | 基于范围、假设和证据 |
| ADR-MODEL-POC-058 | 多后端证据 | Evidence Bundle |

---

## 17. 预期交付物

1. SMT Adapter 原型。
2. TLA+ Adapter 原型。
3. Lean Adapter 集成测试。
4. SMT-LIB 约束样例。
5. TaskFlow TLA+ 状态模型。
6. 安全性和活性检查样例。
7. SAT/UNSAT 及反例实验记录。
8. 多后端任务调度原型。
9. 多后端结果裁决报告。
10. 统一证据包样例。
11. ADR 验证报告。

**最终原则：Lean 4、SMT 和 TLA+ 不是相互替代的证明工具，而是具有不同语义能力和可信边界的验证后端。Modlattice 必须依据验证性质选择后端，并保留原始结果、假设、范围和证据。**

