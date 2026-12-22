# MLT-MODEL-POC-15：形式化验证失败诊断、反例分析与自动裁决机制规范

**文档编号**：MLT-MODEL-POC-15  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：形式化验证诊断与裁决技术规范  
**版本**：1.0  
**优先级**：P0  
**状态**：设计待实施

---

## 1. 建设目标

### 1.1 背景

Modlattice 已规划：

- 统一模型内核；
- UML、BPMN、C4 Adapter；
- 跨模型语义映射；
- FSIR 形式化语义中间表示；
- Lean 4 定理证明；
- SMT 约束求解；
- TLA+ 状态空间检查；
- 形式化映射可信性评估。

但验证系统不仅需要报告成功，还必须正确解释失败。

例如：

- Lean 证明未完成，不代表定理为假；
- SMT 返回 UNSAT，不代表整个业务需求错误；
- TLA+ 发现反例，不代表反例一定能映射到真实系统；
- 形式化映射缺失，不应被归类为业务模型不一致；
- 工具超时，不应被归类为证明失败；
- Agent 生成的修复方案，不代表修复已经得到验证。

因此，需要建立统一的诊断、反例分析和裁决体系。

### 1.2 建设目标

1. 定义统一验证失败分类体系；
2. 建立后端原始结果与领域诊断结果的分离机制；
3. 建立 Lean、SMT、TLA+ 专属诊断规则；
4. 建立反例有效性验证；
5. 建立根因分析和证据关联；
6. 定义 Agent 自动诊断与自动修复边界；
7. 建立人工裁决和审批机制；
8. 建立验证失败后的重新执行和证据失效管理；
9. 建立可审计的最终裁决报告。

### 1.3 核心原则

- Failure Is Not a Single State；
- Backend Result Must Be Preserved；
- Counterexample Must Be Validated；
- Diagnosis Must Be Evidence-Based；
- Repair Must Not Change Business Semantics Silently；
- Reverification Is Mandatory；
- Human Judgment for Semantic Decisions。

---

## 2. 统一诊断本体

### 2.1 核心对象

| 对象 | 职责 |
|---|---|
| ValidationFailure | 验证失败记录 |
| DiagnosticEvent | 单项诊断事件 |
| FailureClassification | 失败分类 |
| RootCause | 根因 |
| Counterexample | 反例 |
| CounterexampleAssessment | 反例有效性评估 |
| RepairProposal | 修复建议 |
| RepairExecution | 修复执行记录 |
| AdjudicationCase | 裁决案件 |
| AdjudicationDecision | 裁决决定 |
| ReverificationTask | 重新验证任务 |

### 2.2 对象关系

```text
Validation Execution
       |
       v
Backend Raw Result
       |
       v
Failure Classification
       |
       v
Diagnostic Events
       |
       v
Root Cause Analysis
       |
       +----------------+
       |                |
       v                v
Counterexample     Formalization Gap
       |                |
       v                v
Counterexample     Repair Proposal
Assessment              |
       |                |
       +----------------+
                |
                v
        Adjudication Case
                |
                v
        Approved Decision
                |
                v
        Reverification
                |
                v
        New Evidence
```

### 2.3 关键分离

必须区分：

1. Backend Execution Status；
2. Backend Result；
3. Failure Classification；
4. Diagnostic Assessment；
5. Root Cause Assessment；
6. Adjudication Decision；
7. Reverification Result。

不能使用一个 `FAILED` 字段表达所有信息。

---

## 3. 统一验证结果与失败状态

### 3.1 执行状态

建议统一执行状态：

- PENDING；
- RUNNING；
- SUCCEEDED；
- FAILED；
- TIMEOUT；
- CANCELLED；
- RESOURCE_EXHAUSTED；
- BLOCKED。

执行状态只描述任务运行情况，不代表命题真假。

### 3.2 形式化结果

统一结果：

- PROVED；
- DISPROVED；
- SAT；
- UNSAT；
- PROPERTY_VIOLATED；
- MODEL_CHECK_SUCCESS；
- UNKNOWN；
- INCONCLUSIVE；
- NOT_APPLICABLE。

各后端原生结果必须保留，不允许强行转换成一个不准确的统一状态。

### 3.3 诊断状态

- NOT_DIAGNOSED；
- DIAGNOSING；
- ROOT_CAUSE_IDENTIFIED；
- MULTIPLE_CAUSES_IDENTIFIED；
- NEEDS_REVIEW；
- DIAGNOSIS_INCONCLUSIVE；
- DIAGNOSIS_COMPLETED。

### 3.4 裁决状态

- OPEN；
- PENDING_REVIEW；
- APPROVED；
- REJECTED；
- DEFERRED；
- RESOLVED；
- REOPENED。

---

## 4. 统一失败分类

### 4.1 一级分类

| 分类 | 说明 |
|---|---|
| INPUT_INVALID | 输入模型无效 |
| MODEL_INCONSISTENT | 模型内部不一致 |
| MAPPING_INVALID | 形式化映射错误 |
| ASSUMPTION_GAP | 假设缺失或不成立 |
| FORMALIZATION_GAP | 形式化表达不完整 |
| PROPERTY_VIOLATION | 性质被有效反例违反 |
| PROOF_GAP | 证明未完成 |
| SOLVER_UNKNOWN | 求解器无法确定 |
| RESOURCE_TIMEOUT | 资源或时间限制 |
| BACKEND_ERROR | 后端异常 |
| ENVIRONMENT_ERROR | 工具链或环境错误 |
| EVIDENCE_INVALID | 证据不完整或不可验证 |
| VERSION_CONFLICT | 版本不一致 |
| PERMISSION_BLOCKED | 权限或审批阻断 |

### 4.2 二级分类

**INPUT_INVALID**
- PARSE_ERROR；
- SCHEMA_INVALID；
- METAMODEL_UNSUPPORTED；
- SOURCE_ASSET_MISSING。

**MODEL_INCONSISTENT**
- TYPE_CONFLICT；
- CARDINALITY_VIOLATION；
- REFERENCE_INVALID；
- STRUCTURAL_CONFLICT；
- CONSTRAINT_CONFLICT。

**MAPPING_INVALID**
- SOURCE_ELEMENT_MISSING；
- TARGET_ELEMENT_MISSING；
- TYPE_MAPPING_ERROR；
- RELATION_DIRECTION_ERROR；
- SEMANTIC_MAPPING_ERROR；
- BEHAVIOR_MAPPING_LOSS。

**ASSUMPTION_GAP**
- ASSUMPTION_UNCONFIRMED；
- ASSUMPTION_VIOLATED；
- ASSUMPTION_EXPIRED；
- ASSUMPTION_SCOPE_MISMATCH。

**FORMALIZATION_GAP**
- PROPERTY_NOT_FORMALIZED；
- SEMANTIC_OMISSION；
- ABSTRACTION_UNJUSTIFIED；
- UNSUPPORTED_SEMANTICS。

**PROOF_GAP**
- INCOMPLETE_PROOF；
- TACTIC_FAILURE；
- MISSING_LEMMA；
- INSUFFICIENT_INVARIANT；
- INDUCTION_GAP。

**BACKEND_ERROR**
- TOOL_CRASH；
- INVALID_OUTPUT；
- VERSION_INCOMPATIBLE；
- DEPENDENCY_FAILURE；
- PROTOCOL_FAILURE。

### 4.3 分类原则

一个验证任务可以存在多个诊断原因。

例如：

- 首要原因：MAPPING_INVALID；
- 次要原因：FORMALIZATION_GAP；
- 执行结果：Lean PROVED。

这种情况可能发生，因为 Lean 只证明了不完整的形式化定义。

因此，诊断不能只依据后端退出码。

---

## 5. Lean 4 失败诊断

### 5.1 诊断目标

Lean 4 主要诊断：

- 类型错误；
- 定义错误；
- 定理表达错误；
- 证明项不完整；
- 证明策略失败；
- 依赖或环境异常；
- 不可信公理或扩展。

### 5.2 诊断规则

| 情况 | 诊断分类 | 裁决方向 |
|---|---|---|
| 类型检查失败 | PROOF_GAP 或 INPUT_INVALID | 检查定义 |
| 未找到证明项 | PROOF_GAP | 继续证明 |
| Tactic 失败 | PROOF_GAP | 检查策略 |
| 依赖加载失败 | ENVIRONMENT_ERROR | 修复环境 |
| Lean 内核拒绝证明项 | EVIDENCE_INVALID 或 PROOF_GAP | 拒绝证明 |
| 命题存在有效否定证明 | PROPERTY_VIOLATION | 检查原命题 |
| `sorry` 存在 | EVIDENCE_INVALID | 不接受完整证明 |
| 未批准公理 | EVIDENCE_INVALID | 检查可信边界 |

### 5.3 关键裁决

以下推理不允许：

```text
Lean 编译失败
    |
    v
命题为假
```

正确处理：

```text
Lean 编译失败
    |
    v
读取错误位置和上下文
    |
    v
分类错误
    |
    +--> 类型定义错误
    +--> 证明策略不足
    +--> 环境问题
    +--> 形式化定义缺口
    |
    v
生成修复建议
    |
    v
重新执行
```

### 5.4 反驳命题的条件

只有获得有效的否定证明、符合语义要求的反例，或其他足以证明性质不成立的证据，才能将结果裁决为 DISPROVED。

不能以 Lean 未能找到证明作为反驳依据。

---

## 6. SMT 失败诊断

### 6.1 SAT

SAT 表示当前约束存在满足模型。

诊断时需要检查：

- 约束是否完整；
- 变量编码是否正确；
- 数据域是否正确；
- 是否遗漏关键约束；
- 是否存在与源模型不一致的抽象。

SAT 不等于业务系统已经满足需求。

### 6.2 UNSAT

UNSAT 表示当前约束集合不可满足。

可能原因：

- 需求确实冲突；
- 模型约束相互矛盾；
- 映射错误；
- 假设不兼容；
- 编码过度约束；
- 对象域设置错误。

不能直接删除导致 UNSAT 的约束来实现表面通过。

### 6.3 UNKNOWN

UNKNOWN 表示求解器无法确定当前问题的结果。

诊断需要检查：

- 求解器支持的理论；
- 约束复杂度；
- 非线性运算；
- 量词；
- 资源限制；
- 求解器策略。

### 6.4 UNSAT 冲突分析

建议流程：

1. 固定原始约束集合；
2. 提取可用的 Unsat Core；
3. 关联 FSIR 约束；
4. 追踪原始模型元素；
5. 分析假设和映射；
6. 生成冲突报告；
7. 提交必要的人工裁决。

Unsat Core 不一定是唯一或最小冲突集。

---

## 7. TLA+ 反例诊断

### 7.1 反例来源

TLC 可能报告：

- 不变量违反；
- 死锁；
- 时序性质违反；
- 状态空间异常；
- 模型定义错误。

### 7.2 反例解析

反例至少保存：

```text
Counterexample
├── CounterexampleId
├── BackendExecutionId
├── PropertyId
├── InitialState
├── TransitionTrace
├── ViolatingState
├── StateVariables
├── ModelHash
├── ConfigurationHash
├── SourceElementReferences
├── AssumptionReferences
└── AssessmentStatus
```

### 7.3 反例有效性分类

- VALID_SOURCE_COUNTEREXAMPLE；
- VALID_FORMAL_COUNTEREXAMPLE；
- ABSTRACT_COUNTEREXAMPLE；
- SPURIOUS_COUNTEREXAMPLE；
- UNMAPPABLE_COUNTEREXAMPLE；
- UNVERIFIED_COUNTEREXAMPLE。

### 7.4 反例映射

TLA+ 状态轨迹必须映射到 FSIR 的状态转换。

如果能够映射，再进一步检查是否能够映射到原生 UML State Machine 或 BPMN Process。

若不能映射回原生模型：

- 不得将其直接认定为真实系统缺陷；
- 应检查抽象是否引入额外行为；
- 应检查状态变量编码；
- 应检查假设；
- 必要时提高模型精度重新验证。

---

## 8. 根因分析机制

### 8.1 RootCause 对象

```text
RootCause
├── RootCauseId
├── Category
├── Description
├── AffectedModels
├── AffectedElements
├── MappingReferences
├── AssumptionReferences
├── EvidenceReferences
├── Confidence
├── DetectionMethod
└── ReviewStatus
```

### 8.2 根因分析步骤

1. 收集原始后端结果；
2. 检查执行环境；
3. 校验模型 Baseline；
4. 校验 FSIR 版本；
5. 校验映射版本；
6. 校验假设；
7. 分析性质定义；
8. 检查反例或证明失败位置；
9. 识别候选根因；
10. 生成诊断报告。

### 8.3 置信度

根因置信度应区分：

- EVIDENCE_CONFIRMED；
- STRONGLY_SUPPORTED；
- PROBABLE；
- SPECULATIVE；
- UNKNOWN。

Agent 生成的推断不能直接标记为 EVIDENCE_CONFIRMED。

---

## 9. Agent 自动诊断与修复

### 9.1 Agent 职责

Agent 可以：

- 解释后端错误；
- 分析 Lean 编译错误；
- 归纳 SMT 冲突；
- 提取 TLA+ 反例；
- 建立候选根因；
- 推荐修复策略；
- 生成修复候选；
- 发起重新验证。

Agent 不得：

- 修改原始需求并声称用户已确认；
- 自动删除业务约束；
- 自动改变状态机语义；
- 将未知假设标记为已批准；
- 伪造证明结果；
- 覆盖原始模型版本；
- 绕过正式执行和证据记录。

### 9.2 自动修复等级

| 等级 | 行为 | 权限 |
|---|---|---|
| R0 | 诊断与解释 | 自动 |
| R1 | 不改变语义的确定性修复 | 规则授权后自动 |
| R2 | 修改形式化表达或映射 | 审批后执行 |
| R3 | 修改业务需求、模型语义或假设 | 用户明确批准 |

### 9.3 修复流程

```text
Failure
   |
   v
Diagnosis
   |
   v
Root Cause
   |
   v
Repair Proposal
   |
   v
Risk Classification
   |
   +--> R0: Explain
   |
   +--> R1: Controlled Auto Repair
   |
   +--> R2: Approval Required
   |
   +--> R3: User Decision Required
   |
   v
New Model Revision
   |
   v
Reverification
   |
   v
New Evidence
```

修复不得覆盖历史 Revision。

---

## 10. 人工裁决机制

### 10.1 必须人工裁决的情况

- 业务需求互相冲突；
- 业务规则存在歧义；
- 状态机语义需要改变；
- 形式化假设需要用户确认；
- 抽象可能影响安全或关键性质；
- 映射存在多种合理解释；
- 反例是否属于真实业务缺陷无法自动判断；
- 修复可能改变用户工程资产。

### 10.2 AdjudicationCase

```text
AdjudicationCase
├── CaseId
├── FailureReferences
├── RootCauseCandidates
├── CounterexampleReferences
├── EvidenceReferences
├── DecisionOptions
├── RequiredApprovals
├── Decision
├── DecisionRationale
├── DecisionActor
├── DecisionTimestamp
└── FollowUpTasks
```

### 10.3 裁决选项

- ACCEPT_COUNTEREXAMPLE；
- REJECT_COUNTEREXAMPLE；
- CONFIRM_ASSUMPTION；
- REVISE_REQUIREMENT；
- REVISE_MODEL；
- REVISE_MAPPING；
- REVISE_FORMALIZATION；
- REJECT_REPAIR；
- REQUEST_MORE_EVIDENCE；
- DEFER_DECISION。

裁决必须包含理由和责任主体。

---

## 11. 重新验证与证据管理

### 11.1 重新验证条件

以下变化必须触发重新评估：

- 模型 Revision；
- Schema 或元模型版本；
- Adapter 版本；
- Formalization Mapping；
- FSIR 版本；
- Assumption；
- Abstraction；
- Formal Property；
- 后端版本；
- 执行环境；
- 证明策略。

### 11.2 证据关系

原始证据和新证据必须独立保存。

```text
Old Evidence
     |
     v
Impact Analysis
     |
     v
Reverification Task
     |
     v
New Execution
     |
     v
New Evidence
     |
     v
Evidence Comparison
```

### 11.3 历史证据

不得删除旧证据以制造当前验证通过的假象。

旧证据可以标记：

- VALID；
- STALE；
- INVALIDATED；
- SUPERSEDED；
- REPRODUCIBILITY_FAILED。

---

## 12. 综合诊断场景

以 TaskFlow 为例。

### 场景 A：Lean 证明失败

问题：Task 引用 Project 的证明未完成。

处理：

1. 检查 Lean 定义；
2. 检查 Task 与 Project 类型；
3. 检查前置条件；
4. 检查证明策略；
5. 确认是否存在形式化缺口；
6. 修复后重新执行。

禁止直接将结果判定为 Task 引用规则错误。

### 场景 B：SMT 返回 UNSAT

问题：Task 创建规则和 Project 归档规则产生冲突。

处理：

1. 获取约束集合；
2. 检查 UNSAT Core；
3. 追踪业务规则；
4. 检查映射与假设；
5. 识别真正冲突的约束；
6. 需要改变业务规则时提交人工裁决。

### 场景 C：TLA+ 发现并发反例

问题：两个并发请求导致 Task 状态不一致。

处理：

1. 保存状态轨迹；
2. 映射到 FSIR；
3. 映射到 UML State Machine；
4. 检查是否遗漏并发约束；
5. 检查反例是否可在源模型语义下实现；
6. 形成有效缺陷或抽象层反例结论。

### 场景 D：形式化映射遗漏

问题：BPMN 流程包含 Project 校验活动，但 FSIR 没有对应约束。

处理：

1. 检查原生 BPMN 元素；
2. 检查 Mapping Definition；
3. 识别语义覆盖缺口；
4. 使依赖该映射的证明证据失效；
5. 修复映射；
6. 重新生成 FSIR；
7. 重新验证相关性质。

---

## 13. Rust 模块建议

```text
crates/
├── formal-diagnostics/
├── failure-classification/
├── root-cause-analysis/
├── counterexample-analysis/
├── counterexample-validation/
├── repair-planner/
├── repair-executor/
├── adjudication-engine/
├── reverification-planner/
└── diagnostic-evidence/
```

### 13.1 设计约束

- 诊断模块不得修改后端原始结果；
- Repair Executor 必须通过正式 Capability Executor；
- 人工裁决必须持久化；
- 自动修复必须创建新 Revision；
- 重新验证必须生成新 Execution；
- 历史证据不可覆盖。

---

## 14. 测试计划

### P0 测试

1. Lean 类型错误诊断；
2. Lean 证明不完整诊断；
3. Lean 未批准公理检测；
4. SMT SAT 解释；
5. SMT UNSAT 冲突分析；
6. SMT UNKNOWN 和 TIMEOUT；
7. TLA+ 不变量反例；
8. TLA+ 死锁反例；
9. 抽象层反例识别；
10. 形式化映射遗漏检测；
11. Agent 不允许伪造结果；
12. R2/R3 修复审批；
13. 修复后的重新验证；
14. 历史证据保留。

### P1 测试

- 多后端结果冲突；
- 自动根因关联；
- 反例最小化；
- 多模型联合故障；
- 复杂裁决工作流；
- 自动修复安全性。

### P2 测试

- 大规模反例分析；
- 复杂根因图；
- 历史故障模式学习；
- 诊断策略优化。

---

## 15. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-103 | 失败分类 | 分层诊断本体 |
| ADR-MODEL-POC-104 | 后端结果 | 原始结果不可覆盖 |
| ADR-MODEL-POC-105 | 反例有效性 | 独立验证后才能升级 |
| ADR-MODEL-POC-106 | 根因分析 | 证据驱动 |
| ADR-MODEL-POC-107 | Agent 修复 | R0-R3 风险等级 |
| ADR-MODEL-POC-108 | 人工裁决 | 语义变更必须审批 |
| ADR-MODEL-POC-109 | 重新验证 | 变化驱动的证据更新 |
| ADR-MODEL-POC-110 | 历史证据 | 不可覆盖、可审计 |

以上为 ADR 候选，正式登记前需要核对既有注册表。

---

## 16. 验收标准

MLT-MODEL-POC-15 技术验证至少满足：

1. 三种后端原始结果能够独立保存；
2. 证明失败与命题被反驳能够明确区分；
3. SAT、UNSAT、UNKNOWN、TIMEOUT 不被混淆；
4. TLA+ 反例能够进行状态轨迹分析；
5. 抽象反例和源模型反例能够区分；
6. 形式化映射遗漏能够形成诊断事件；
7. Agent 自动修复受风险等级控制；
8. 业务语义变更需要明确批准；
9. 重新验证生成新证据；
10. 历史证据可以审计和复现。

---

## 17. 最终结论

MLT-MODEL-POC-15 建立 Modlattice 形式化验证失败后的统一处理机制。

核心链路：

**Backend Result → Failure Classification → Diagnosis → Root Cause → Counterexample Assessment → Adjudication → Repair → Reverification → Evidence**

最重要的裁决原则：

- 证明失败不等于命题为假；
- 求解器无法确定不等于约束错误；
- 反例不一定能直接映射到真实系统；
- 形式化映射遗漏可能使成功证明失去源模型层面的可信性；
- Agent 的修复建议不等于业务决策；
- 所有语义修复都必须产生新的模型版本并重新验证。

**文档状态：设计待实施。**