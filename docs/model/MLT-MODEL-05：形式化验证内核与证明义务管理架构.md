# MLT-MODEL-05：形式化验证内核与证明义务管理架构

- **规范编号**：MLT-MODEL-05
- **规范名称**：形式化验证内核与证明义务管理架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01 至 MLT-MODEL-04

---

## 1. 建设目标

建立 Modlattice 统一的形式化验证基础设施，使 UML、BPMN、SysML、ArchiMate、C4 及 Modlattice 内部模型中的可形式化性质能够转换为机器可检查的数学命题。

核心目标：

1. 建立统一形式化验证领域模型。
2. 建立 Formal Property 与 Proof Obligation 管理机制。
3. 建立 Assumption、Invariant、Definition 和 Proof Strategy 管理机制。
4. 支持不同证明后端。
5. 统一管理证明执行状态和证明证据。
6. 区分证明失败、反例、未知和执行失败。
7. 支持证明结果与模型修订、映射规则和工程实现关联。
8. 为 Agent 提供正式的证明任务规划和结果分析能力。

核心原则：

**形式化验证必须以明确的数学定义为基础，以可信检查器的验证结果为依据，以可追溯的证明证据作为交付。**

## 2. 形式化验证体系定位

形式化验证不是普通模型校验的升级名称。

必须区分以下层次：

| 层次 | 名称 | 主要目标 |
|---|---|---|
| V0 | Syntax Validation | 检查语法是否合法 |
| V1 | Structural Validation | 检查模型结构约束 |
| V2 | Semantic Validation | 检查领域语义约束 |
| V3 | Behavioral Verification | 检查行为与状态性质 |
| V4 | Formal Proof | 对形式化命题进行数学证明 |

V0 至 V3 可以使用普通程序、规则引擎、模拟器和模型检查器实现。

V4 要求将目标性质表达为明确的数学命题，并由相应证明后端完成可信检查。

V4 不是简单的更高等级状态。不同验证方法的结论应独立记录。

例如：

- SMT 求解器返回 UNSAT，可能证明某个反例搜索问题无解。
- 模型检查器穷尽有限状态空间，可能证明指定范围内的安全性质。
- Lean 检查器接受一个定理证明，表明该形式化定理成立。

这些结果不能不加区分地归并为同一种证明。

## 3. 总体架构

```text
                 Model Assets
                      |
                      v
              Semantic Extraction
                      |
                      v
             Formalization Mapping
                      |
                      v
             Formal Verification Core
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
      Property    Assumption   Definition
      Registry    Registry     Registry
          |           |           |
          +-----------+-----------+
                      |
                      v
               Obligation Engine
                      |
                      v
               Proof Planner
                      |
          +-----------+-----------+
          |           |           |
          v           v           v
         Lean        SMT        TLA+
          |           |           |
          +-----------+-----------+
                      |
                      v
                Result Evaluator
                      |
                      v
                Evidence Store
                      |
                      v
               Proof Governance
```

### 3.1 核心子系统

| 子系统 | 职责 |
|---|---|
| Formal Property Registry | 管理待验证性质 |
| Assumption Registry | 管理证明假设 |
| Definition Registry | 管理形式化定义 |
| Formalization Engine | 将模型语义转换为形式化表示 |
| Obligation Engine | 生成证明义务 |
| Proof Planner | 选择证明策略及后端 |
| Proof Backend Manager | 管理不同证明后端 |
| Proof Result Evaluator | 统一解释后端结果 |
| Proof Evidence Store | 保存证明产物和证据 |
| Proof Governance | 管理证明审查、失效和裁决 |

## 4. Formal Property

### 4.1 定义

Formal Property 是针对模型、模型关系或工程行为提出的可形式化性质。

例如：

- 每个 Task 必须引用一个存在的 Project。
- 已归档 Project 不允许创建新 Task。
- Task 状态转换必须符合状态机定义。
- BPMN 流程在指定假设下不存在死锁。
- 某个模型映射必须保持指定不变量。

### 4.2 核心结构

```rust
pub struct FormalProperty {
    pub property_id: PropertyId,
    pub name: String,
    pub description: String,
    pub subject: FormalSubject,
    pub property_kind: PropertyKind,
    pub formal_definition: FormalDefinitionRef,
    pub assumptions: Vec<AssumptionRef>,
    pub severity: PropertySeverity,
    pub status: PropertyStatus,
}
```

Property Kind：

- INVARIANT
- SAFETY
- LIVENESS
- REACHABILITY
- EQUIVALENCE
- REFINEMENT
- PRESERVATION
- CONSISTENCY
- TERMINATION
- CUSTOM

Property 必须明确适用的模型、修订、语言语义及形式化定义版本。

## 5. Formal Assumption

### 5.1 定义

Assumption 是证明成立所依赖的前提条件。

例如：

- 外部服务最终会响应。
- 消息传递不会永久丢失。
- 系统输入满足指定类型约束。
- 某个模型组件在验证期间保持不变。
- BPMN 外部事件具有指定触发条件。

### 5.2 核心结构

```rust
pub struct FormalAssumption {
    pub assumption_id: AssumptionId,
    pub description: String,
    pub formal_expression: FormalExpressionRef,
    pub source: AssumptionSource,
    pub scope: AssumptionScope,
    pub status: AssumptionStatus,
    pub review_required: bool,
}
```

Assumption Source：

- MODEL_DECLARATION
- REQUIREMENT
- DOMAIN_RULE
- ENVIRONMENT_CONTRACT
- USER_DECISION
- ENGINEERING_DECISION
- TOOL_GENERATED

禁止将 Agent 推测自动提升为已批准的用户假设。

### 5.3 假设治理

每个 Assumption 必须记录：

- 来源。
- 适用范围。
- 形式化表达。
- 审批状态。
- 版本。
- 失效条件。

如果某项假设被撤销或修改，依赖它的证明结果必须重新评估。

## 6. Formal Definition 与 Formalization Mapping

Formal Definition 是数学定义、逻辑表达式、状态转换系统或类型化结构的正式表示。

Formalization Mapping 负责将原生模型语义映射为形式化定义。

映射过程：

```text
Native Model
     |
     v
Semantic Projection
     |
     v
Formalization Mapping
     |
     v
Formal Definition
     |
     v
Proof Obligation
```

Formalization Mapping 必须记录：

1. 源模型身份。
2. 源模型修订。
3. 元模型版本。
4. 适配器版本。
5. 语义提取范围。
6. 形式化定义版本。
7. 被省略的语义。
8. 使用的假设。
9. 映射完整性声明。

必须建立 FORMALIZATION_GAP 诊断机制。

存在未处理的关键语义缺口时，不得将该性质报告为完整验证。

## 7. Proof Obligation

### 7.1 定义

Proof Obligation 是需要证明、反驳或检查的具体数学义务。

一个 Formal Property 可以产生多个 Proof Obligation。

例如：

Task 状态转换合法性可以拆分为：

- 初始状态合法。
- 每次转换满足状态转移规则。
- 不允许从终止状态进入禁止状态。
- 每个状态具有明确的合法后继条件。

### 7.2 核心结构

```rust
pub struct ProofObligation {
    pub obligation_id: ObligationId,
    pub property_ref: PropertyRef,
    pub formal_statement: FormalStatementRef,
    pub assumptions: Vec<AssumptionRef>,
    pub definitions: Vec<FormalDefinitionRef>,
    pub model_revision: ModelRevisionRef,
    pub mapping_version: Option<MappingVersionRef>,
    pub proof_strategy: Option<ProofStrategyRef>,
    pub status: ObligationStatus,
}
```

### 7.3 Obligation 类型

- THEOREM_PROOF
- COUNTEREXAMPLE_SEARCH
- SATISFIABILITY_CHECK
- INVARIANT_CHECK
- REFINEMENT_CHECK
- EQUIVALENCE_CHECK
- MODEL_CHECKING
- TYPE_CHECKING

不同类型的 Obligation 应使用适合的后端和结果解释器。

## 8. Proof Strategy

Proof Strategy 是针对证明义务制定的求解策略。

包括：

- DIRECT_PROOF
- INDUCTION
- CONTRADICTION
- CASE_ANALYSIS
- SMT_SOLVING
- MODEL_CHECKING
- SYMBOLIC_EXECUTION
- REFINEMENT_CHECKING
- COMPOSITIONAL_PROOF

策略应声明：

- 适用条件。
- 所需定义。
- 所需假设。
- 推荐后端。
- 超时预算。
- 预期结果类型。

Agent 可以推荐 Proof Strategy，但不能直接决定证明成立。

## 9. 多证明后端架构

### 9.1 后端抽象

```rust
pub trait ProofBackend: Send + Sync {
    fn descriptor(&self) -> ProofBackendDescriptor;

    fn supports(
        &self,
        obligation: &ProofObligation,
    ) -> BackendCompatibility;

    fn execute(
        &self,
        request: &ProofRequest,
    ) -> Result<BackendExecution, BackendError>;

    fn collect_evidence(
        &self,
        execution: &BackendExecution,
    ) -> Result<ProofEvidence, EvidenceError>;
}
```

该接口是逻辑抽象。具体后端的执行协议和证据验证方式应独立实现。

### 9.2 Lean 4

主要用途：

- 定理证明。
- 类型化逻辑。
- 归纳证明。
- 不变量证明。
- 映射性质证明。
- 数学结构和领域性质证明。

核心能力：

1. 定义形式化模型。
2. 定义定理。
3. 构造证明。
4. 执行类型检查。
5. 保存证明源文件。
6. 保存 Lean 及依赖环境。
7. 验证证明产物。

Lean 是首期重点 PoC 后端。

必须使用可信检查流程，不能仅凭 Agent 声称已经证明。

### 9.3 SMT Solver

主要用途：

- 约束满足性。
- 反例搜索。
- 类型及算术约束。
- 不变量检查。
- 映射前后条件检查。

必须记录：

- SMT-LIB 输入。
- Solver 名称和版本。
- 求解参数。
- 逻辑理论。
- 返回状态。
- 模型或证明产物（若支持）。
- 结果可信验证方式。

SAT、UNSAT、UNKNOWN 不能直接与 Lean 的证明状态等同。

### 9.4 TLA+

主要用途：

- 并发系统。
- 分布式行为。
- 状态转换。
- 安全性质。
- 活性性质。
- 状态空间检查。

重点用于：

- BPMN 行为。
- Agent Workflow。
- Project Generation 状态机。
- 并发执行与事务流程。

### 9.5 后端选择

| 任务 | 优先考虑 |
|---|---|
| 数学定理与类型化不变量 | Lean 4 |
| 逻辑约束与可满足性 | SMT |
| 并发和分布式状态 | TLA+ |
| 有限状态空间穷举 | Model Checker |

后端选择应由 Obligation 的数学性质决定，而不是由工具可用性决定。

## 10. 统一证明状态

必须区分 Obligation 状态、Backend Execution 状态和最终 Proof Assessment。

### 10.1 Obligation 状态

- CREATED
- READY
- BLOCKED
- SCHEDULED
- IN_PROGRESS
- COMPLETED
- CANCELLED

### 10.2 Backend Execution 状态

- PENDING
- RUNNING
- SUCCEEDED
- FAILED
- TIMEOUT
- CANCELLED
- CRASHED

### 10.3 Proof Assessment

| 状态 | 含义 |
|---|---|
| PROVED | 指定形式化命题已通过可信证明检查 |
| DISPROVED | 已获得满足反例条件的有效反例 |
| UNKNOWN | 后端无法确定命题真伪 |
| INCONCLUSIVE | 证据不足以形成确定结论 |
| TIMEOUT | 在资源预算内未完成 |
| FAILED | 证明过程发生错误 |
| BLOCKED | 缺少必要定义或假设 |
| NOT_APPLICABLE | 当前命题不适用于该模型或范围 |

特别约束：

- TIMEOUT 不等于 DISPROVED。
- UNKNOWN 不等于 PROVED。
- FAILED 不等于命题为假。
- BLOCKED 不代表模型有错误。
- DISPROVED 必须具有有效反例或相应的否定证明依据。

## 11. 证明失败与裁决机制

证明失败必须进行分类，而不是直接要求 Agent 重试。

### 11.1 失败分类

| 类型 | 说明 | 推荐处理 |
|---|---|---|
| COUNTEREXAMPLE_FOUND | 发现有效反例 | 分析模型或性质 |
| ASSUMPTION_GAP | 缺少必要假设 | 补充或修订假设 |
| FORMALIZATION_GAP | 原生语义未完整形式化 | 修订形式化映射 |
| PROOF_GAP | 证明策略不足 | 更换证明策略 |
| SOLVER_UNKNOWN | 求解器无法确定 | 选择其他方法或缩小问题 |
| RESOURCE_TIMEOUT | 资源或时间耗尽 | 评估复杂度和预算 |
| BACKEND_ERROR | 后端执行异常 | 修复工具链 |
| MODEL_INVALID | 模型本身不满足前置约束 | 修复模型 |
| SPECIFICATION_AMBIGUITY | 性质定义存在歧义 | 返回需求或规范澄清 |

### 11.2 裁决流程

```text
Proof Execution
       |
       v
Result Classification
       |
       +------------------+
       |                  |
       v                  v
Counterexample       No Conclusion
       |                  |
       v                  v
Validate Counterexample  Diagnose Cause
       |                  |
       v                  v
Model / Property       Assumption /
Review                 Formalization /
                       Strategy Review
       |                  |
       +--------+---------+
                |
                v
         Decision Record
                |
                v
         New Obligation
         or Accepted Result
```

### 11.3 裁决责任

| 情况 | 责任主体 |
|---|---|
| 证明策略调整 | Agent / 技术负责人 |
| 形式化定义修改 | 模型设计者 |
| 假设修改 | 假设责任人 |
| 需求歧义裁决 | 需求责任人 |
| 反例有效性确认 | 验证系统及审查人员 |
| 重大性质豁免 | 经授权的治理责任人 |

不得通过修改性质或增加未经批准的假设，将失败结果包装成成功。

## 12. Proof Evidence

### 12.1 证据组成

Proof Evidence 至少包括：

- Property ID。
- Obligation ID。
- Model ID。
- Model Revision。
- Metamodel Version。
- Formalization Mapping Version。
- Assumption Set。
- Definition Set。
- Proof Backend。
- Backend Version。
- Backend Configuration。
- Proof Source。
- Checker Result。
- Execution Log。
- Artifact Hash。
- Timestamp。

### 12.2 证据可信度

必须区分：

1. Agent 生成的证明草稿。
2. 后端执行输出。
3. 后端证明产物。
4. 独立可信检查器接受的证明证据。

只有符合对应后端可信检查要求的证据，才能支持 PROVED 状态。

对于 Lean，重点保存证明源文件、依赖锁定信息、编译环境和检查结果。

对于 SMT 和模型检查器，应根据后端能力记录可独立验证的证明或反例产物；如果后端不能提供相应的可验证证据，则应明确标记其保证级别。

## 13. 证明结果与模型生命周期

证明结果必须绑定具体模型修订。

例如：

```text
Model A
  |
  +-- Revision 1
  |      |
  |      +-- Proof Result: PROVED
  |
  +-- Revision 2
         |
         +-- Proof Result: NOT_STARTED
```

Revision 2 不得自动继承 Revision 1 的 PROVED。

允许在明确的变更影响分析后复用证明结果，但必须重新确认：

- 相关模型内容未改变。
- 假设未改变。
- 形式化定义未改变。
- 映射规则未改变。
- 证明环境仍然兼容。

证明复用应产生独立的 Reuse Assessment，而不是简单复制旧状态。

## 14. Rust 模块结构建议

```text
crates/
  formal-core/
  formal-property/
  formal-definition/
  formal-assumption/
  formalization/
  proof-obligation/
  proof-planner/
  proof-backend-api/

  proof-lean/
  proof-smt/
  proof-tla/

  proof-execution/
  proof-assessment/
  proof-evidence/
  proof-governance/
```

核心领域对象：

- FormalProperty
- FormalDefinition
- FormalAssumption
- FormalizationMapping
- ProofObligation
- ProofStrategy
- ProofExecution
- ProofAssessment
- ProofEvidence
- ProofDecisionRecord

各对象必须具有独立身份、版本和生命周期。

## 15. 安全与治理要求

形式化验证执行可能涉及不可信输入和外部工具。

必须落实：

1. 后端执行隔离。
2. 资源和时间预算。
3. 文件系统访问限制。
4. 依赖版本锁定。
5. 证明产物完整性校验。
6. 执行记录不可随意覆盖。
7. 后端配置变更审计。
8. 证明结果与人工裁决分离。
9. 不可信 Agent 不得直接修改可信证明证据。
10. 证明后端异常不得使模型仓库进入不一致状态。

形式化证明执行应通过统一 Capability Executor 管理，遵循既有身份、授权、风险和审计架构。

## 16. 实施优先级

### P0：证明内核

- Formal Property。
- Formal Definition。
- Formal Assumption。
- Proof Obligation。
- Proof Assessment。
- Proof Evidence。
- 统一状态机。
- 模型修订绑定。
- 证明失败分类。
- Lean 4 最小 PoC。

### P1：多后端支持

- SMT 后端。
- TLA+ 后端。
- 反例分析。
- 证明复用。
- 映射性质验证。
- 证明依赖图。
- 自动化 Proof Planner。

### P2：高级形式化能力

- 组合式证明。
- 多模型联合证明。
- 证明策略推荐。
- 证明复杂度分析。
- 增量证明。
- 可信证据独立复核。

## 17. 验收标准

- [ ] Formal Property 可独立注册和版本管理。
- [ ] Assumption 具有明确来源及审批状态。
- [ ] Proof Obligation 可追踪到模型修订。
- [ ] 支持多种 Proof Strategy。
- [ ] Lean 证明产物经过可信检查。
- [ ] 后端状态与最终证明结论分离。
- [ ] UNKNOWN、TIMEOUT、FAILED 不得标记为 PROVED。
- [ ] DISPROVED 必须有相应的有效证据。
- [ ] 证明失败具备分类和裁决流程。
- [ ] 证明结果变更具有完整审计记录。
- [ ] 形式化缺口不能被静默忽略。
- [ ] Agent 无权自行批准未经验证的证明结论。

## 18. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-019 | 建立独立形式化验证内核 |
| ADR-MODEL-020 | Formal Property 与 Proof Obligation 分离 |
| ADR-MODEL-021 | Assumption 必须显式管理 |
| ADR-MODEL-022 | 多证明后端采用统一适配接口 |
| ADR-MODEL-023 | 后端执行状态与证明结论分离 |
| ADR-MODEL-024 | 证明结果必须绑定具体模型修订 |
| ADR-MODEL-025 | 证明失败必须经过分类与裁决 |
| ADR-MODEL-026 | PROVED 必须具备可信检查证据 |

---

**本规范结论：**

Modlattice 的形式化验证能力应当成为正式模型工程基础设施，而不是 Agent 的附加工具。

系统不仅需要回答“是否证明成功”，还必须回答：

- 证明的究竟是什么？
- 依赖哪些假设？
- 使用什么数学定义？
- 由哪个后端完成？
- 证据是否经过可信检查？
- 失败意味着什么？
- 哪些模型修改会使证明失效？

只有这些问题都能够得到明确回答，形式化证明才真正具备工程价值。