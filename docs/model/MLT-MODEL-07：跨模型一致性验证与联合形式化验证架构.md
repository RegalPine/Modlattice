# MLT-MODEL-07：跨模型一致性验证与联合形式化验证架构

- **规范编号**：MLT-MODEL-07
- **规范名称**：跨模型一致性验证与联合形式化验证架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01 至 MLT-MODEL-06

---

## 1. 建设目标

建立跨建模语言的一致性验证体系，使多个独立模型能够在统一的模型关系和形式化约束下进行联合验证。

主要目标：

1. 建立跨模型一致性规则体系。
2. 建立模型依赖与约束关系图。
3. 支持跨模型结构一致性检查。
4. 支持跨模型语义一致性检查。
5. 支持跨模型行为一致性验证。
6. 支持联合形式化验证。
7. 支持矛盾定位、反例分析和冲突裁决。
8. 建立跨模型验证证据链。
9. 支持模型修改后的增量一致性验证。

核心原则：

**单模型正确不代表模型体系正确；跨模型一致性必须建立在明确的映射关系、语义定义和约束假设之上。**

## 2. 核心概念

### 2.1 Model Consistency

Model Consistency 是多个模型在规定的语义范围内满足预期约束的状态。

例如：

- 需求模型中的功能在 UML 用例模型中具有对应表达。
- BPMN 流程中的关键操作与领域模型中的业务操作一致。
- UML 状态机与 BPMN 流程不存在禁止的状态转换冲突。
- SysML 需求与软件架构中的实现元素存在有效追踪。
- ArchiMate 应用架构与 C4 软件架构在约定边界内一致。

### 2.2 Joint Verification

Joint Verification 是将多个模型及其约束组合成一个联合验证问题。

联合验证可以发现：

- 单个模型无法发现的跨模型矛盾。
- 多个映射规则之间的冲突。
- 行为流程与状态约束之间的不一致。
- 需求与架构之间的覆盖缺口。
- 形式化假设之间的矛盾。

### 2.3 三种结果必须区分

| 结果 | 含义 |
|---|---|
| Individually Valid | 每个参与模型分别通过指定验证 |
| Cross-Model Consistent | 指定跨模型一致性规则得到满足 |
| Jointly Verified | 指定联合形式化性质通过对应验证 |

三者不能相互替代。

## 3. 总体架构

```text
                 Model Repository
                        |
                        v
               Model Relationship Graph
                        |
                        v
                Consistency Registry
                        |
             +----------+----------+
             |          |          |
             v          v          v
        Structural   Semantic   Behavioral
        Validator    Validator   Validator
             |          |          |
             +----------+----------+
                        |
                        v
                Consistency Engine
                        |
                        v
                Joint Verification
                        |
              +---------+---------+
              |         |         |
              v         v         v
             Lean      SMT       TLA+
              |         |         |
              +---------+---------+
                        |
                        v
                 Result Evaluation
                        |
                        v
                Conflict Resolution
                        |
                        v
                  Evidence Store
```

### 3.1 核心组件

| 组件 | 职责 |
|---|---|
| Model Relationship Graph | 管理模型间依赖和映射 |
| Consistency Registry | 管理一致性规则 |
| Consistency Planner | 规划检查范围 |
| Structural Validator | 验证结构关系 |
| Semantic Validator | 验证语义约束 |
| Behavioral Validator | 验证行为约束 |
| Consistency Engine | 执行一致性检查 |
| Joint Formalization Engine | 生成联合形式化表示 |
| Counterexample Analyzer | 分析反例 |
| Conflict Resolution | 管理冲突裁决 |
| Consistency Evidence Store | 保存验证证据 |

## 4. 跨模型关系图

### 4.1 定义

Model Relationship Graph 是描述多个模型、元素、映射规则和约束之间关联关系的图结构。

核心节点：

- Model Asset。
- Model Element。
- Mapping Definition。
- Formal Property。
- Consistency Rule。
- Proof Obligation。
- Evidence。

核心边：

- TRACEABLE_TO
- MAPS_TO
- REFINES
- REALIZES
- DEPENDS_ON
- CONSTRAINED_BY
- VERIFIED_BY
- DERIVED_FROM

### 4.2 关系示意

```text
Requirement Model
       |
       +------> SysML Requirement
       |               |
       |               +------> Verification Case
       |
       +------> UML Use Case
       |
       v
BPMN Process
       |
       v
UML Activity
       |
       v
Domain Model
       |
       v
UML Class
       |
       v
C4 Component
       |
       v
ArchiMate Application Architecture
```

此图表示候选追踪及映射关系，不表示上述节点天然等价或存在唯一转换路径。

## 5. 一致性规则体系

### 5.1 Consistency Rule

```rust
pub struct ConsistencyRule {
    pub rule_id: RuleId,
    pub name: String,
    pub version: Version,
    pub scope: ConsistencyScope,
    pub participating_models: Vec<ModelSelector>,
    pub rule_kind: ConsistencyRuleKind,
    pub expression: ConsistencyExpression,
    pub severity: ConsistencySeverity,
    pub applicability: ApplicabilityCondition,
}
```

### 5.2 规则类型

- IDENTITY_CONSISTENCY
- TRACEABILITY_CONSISTENCY
- STRUCTURAL_CONSISTENCY
- TYPE_CONSISTENCY
- CARDINALITY_CONSISTENCY
- SEMANTIC_CONSISTENCY
- BEHAVIORAL_CONSISTENCY
- REFINEMENT_CONSISTENCY
- CONSTRAINT_CONSISTENCY
- COVERAGE_CONSISTENCY
- VERSION_CONSISTENCY

### 5.3 规则严重程度

- INFO
- WARNING
- ERROR
- CRITICAL

严重程度是治理策略，不代表数学证明结果。

## 6. 跨模型一致性检查层次

### 6.1 C0：Identity Consistency

检查不同模型之间的身份和引用是否正确。

例如：

- 需求 ID 是否具有稳定来源。
- UML 元素是否引用正确的需求。
- 映射关系是否引用存在的元素。
- 追踪关系是否指向有效修订。

### 6.2 C1：Structural Consistency

检查结构关系。

例如：

- BPMN Task 对应的领域操作是否存在。
- UML Component 是否有有效的父级架构边界。
- C4 Component 是否属于合法 Container。
- SysML Part 与相关结构定义是否匹配。

### 6.3 C2：Semantic Consistency

检查语义关系。

例如：

- 业务操作与领域操作是否表达相同业务意图。
- 需求与实现能力是否满足映射规则。
- ArchiMate Application Service 是否有对应软件能力。
- UML 类属性约束是否与领域模型一致。

### 6.4 C3：Behavioral Consistency

检查行为关系。

例如：

- BPMN 流程是否产生 UML 状态机不允许的状态。
- BPMN 分支是否违反业务不变量。
- Agent Workflow 是否可能绕过必要审批。
- 系统状态转换是否违反 SysML 约束。

### 6.5 C4：Formal Consistency

将明确范围内的模型语义转换为数学约束，检查联合性质。

例如：

\[
M_1 \land M_2 \land R_{12} \land A \models P
\]

其中：

- \(M_1\)、\(M_2\)：参与验证的形式化模型。
- \(R_{12}\)：跨模型映射和一致性约束。
- \(A\)：显式假设。
- \(P\)：需要验证的性质。

如果前提本身不可满足，必须首先识别模型体系中的矛盾，不能将矛盾前提下的逻辑推导误报为有效一致性结论。

## 7. 典型跨模型一致性规则

### 7.1 Requirement 与 SysML

规则：

- 每条关键需求应有明确追踪关系。
- 派生需求必须保留来源。
- Verification Case 必须引用目标需求。
- 已声明满足需求的模型元素必须具有有效映射。

需要区分：

需求被映射、需求被实现、需求被测试和需求被验证是不同状态。

### 7.2 BPMN 与 UML State Machine

规则：

- BPMN 操作必须符合相关状态机的前置条件。
- BPMN 流程不能产生状态机禁止的转换。
- 关键状态变化必须具有明确来源。
- 异常流程应检查状态恢复和补偿行为。

### 7.3 Domain Model 与 UML Class

规则：

- 领域实体身份映射正确。
- 关键属性类型一致。
- 关系基数符合领域约束。
- 领域不变量在 UML 表达中得到保留或显式标记。

### 7.4 ArchiMate 与 C4

规则：

- 软件系统边界与应用架构边界具有明确对应。
- C4 Container 必须具有明确的软件系统归属。
- 应用服务与容器职责不能被无依据地视为等价。
- 技术部署信息应有对应架构依据。

### 7.5 SysML 与工程模型

规则：

- 关键需求具有可追踪的实现对象。
- 接口约束与软件接口模型兼容。
- 参数约束与实际配置之间具有明确映射。
- 验证案例与实现修订绑定。

## 8. 联合形式化模型

### 8.1 联合模型定义

```rust
pub struct JointFormalModel {
    pub joint_model_id: JointModelId,
    pub participating_revisions: Vec<ModelRevisionRef>,
    pub formal_definitions: Vec<FormalDefinitionRef>,
    pub mapping_definitions: Vec<MappingVersionRef>,
    pub consistency_rules: Vec<ConsistencyRuleRef>,
    pub assumptions: Vec<AssumptionRef>,
    pub composition_strategy: CompositionStrategy,
}
```

### 8.2 组合方式

根据模型性质采用不同组合方法：

- Conjunction：多个约束合取。
- Composition：多个状态转换系统组合。
- Refinement：抽象模型与细化模型关联。
- Product Construction：构造联合状态空间。
- Projection：提取局部验证范围。
- Assume-Guarantee：通过环境假设和组件保证进行组合验证。

不能将所有模型简单拼接为一个巨型公式。

### 8.3 组合边界

联合验证必须明确：

1. 每个模型的语义范围。
2. 模型之间的映射关系。
3. 共享状态和共享变量。
4. 环境假设。
5. 状态同步机制。
6. 未建模行为。
7. 验证范围和抽象级别。

## 9. Lean 联合证明

Lean 适合证明明确的跨模型逻辑性质。

示意：

```lean
structure Project where
  id : Nat
  archived : Bool

structure Task where
  projectId : Nat
  title : String

def ValidTask
    (projects : List Project)
    (task : Task) : Prop :=
  (∃ project ∈ projects,
    project.id = task.projectId)
  ∧ task.title ≠ ""
```

可以定义领域不变量：

```lean
def ValidTasks
    (projects : List Project)
    (tasks : List Task) : Prop :=
  ∀ task ∈ tasks,
    ValidTask projects task
```

如果 BPMN 到领域操作的映射定义为某个经过形式化的创建操作，则可以进一步证明：

- 创建操作满足领域不变量。
- 已归档项目不允许执行创建操作。
- 创建成功后产生的状态满足目标约束。

但 Lean 证明只针对上述形式化定义成立。

实际 BPMN 解析结果、领域实现和执行行为是否符合这些定义，需要另外建立语义映射和实现一致性证据。

## 10. SMT 与 TLA+ 联合验证

### 10.1 SMT

适用于：

- 类型约束组合。
- 属性约束冲突。
- 数值约束。
- 基数约束。
- 跨模型逻辑条件。
- 不可满足核心分析。

SMT 返回 UNSAT 只能说明指定编码和理论下不存在满足赋值。必须先确认前提本身一致，才能将其解释为目标性质成立的证据。

### 10.2 TLA+

适用于：

- BPMN 流程行为。
- UML 状态机。
- Agent Workflow。
- 并发执行。
- 分布式任务调度。
- 状态转换一致性。

可以将多个状态转换系统组合为联合状态机，检查：

- Safety。
- Liveness。
- Deadlock。
- Reachability。
- Invariant Preservation。

对于有限状态空间检查，必须声明状态空间边界及抽象假设。

## 11. 冲突与反例定位

### 11.1 冲突分类

- MODEL_CONFLICT
- MAPPING_CONFLICT
- SEMANTIC_CONFLICT
- BEHAVIORAL_CONFLICT
- ASSUMPTION_CONFLICT
- FORMALIZATION_CONFLICT
- VERSION_CONFLICT
- TRACEABILITY_GAP
- UNSATISFIABLE_CONSTRAINT_SET

### 11.2 反例结构

```rust
pub struct ConsistencyCounterexample {
    pub counterexample_id: CounterexampleId,
    pub obligation_id: ObligationId,
    pub participating_models: Vec<ModelRevisionRef>,
    pub involved_elements: Vec<ElementRef>,
    pub execution_trace: Option<ExecutionTraceRef>,
    pub violated_properties: Vec<PropertyRef>,
    pub backend_evidence: EvidenceRef,
}
```

反例必须能够追溯到具体模型元素。

对于状态机和流程模型，优先提供可读执行轨迹。

对于 SMT 约束冲突，优先提供变量赋值和约束定位。

对于 Lean 证明失败，不能将编译错误误当成反例。

### 11.3 反例裁决

```text
Counterexample
      |
      v
Validate Evidence
      |
      v
Locate Source Elements
      |
      v
Classify Conflict
      |
      +------------------+
      |                  |
      v                  v
Model Defect        Mapping Defect
      |                  |
      v                  v
Model Revision      Mapping Revision
      |                  |
      +---------+--------+
                |
                v
         Re-run Verification
```

如果反例来自不完整的形式化抽象，应首先修复形式化模型，不能直接判定原生模型错误。

## 12. 增量一致性验证

模型发生变化时，不必无条件重跑所有验证任务。

应建立依赖图：

```text
Model Revision
      |
      v
Changed Elements
      |
      v
Affected Relationships
      |
      v
Affected Mapping Rules
      |
      v
Affected Consistency Rules
      |
      v
Affected Proof Obligations
      |
      v
Incremental Verification
```

### 12.1 影响分析依据

- 元素新增、删除或修改。
- 关系变化。
- 元模型版本变化。
- 映射规则版本变化。
- 形式化定义变化。
- 假设变化。
- 证明后端或依赖环境变化。

### 12.2 证明失效

当模型修订影响证明依赖时，原有证明不能直接沿用。

应记录：

- INVALIDATED
- REVALIDATION_REQUIRED
- REUSE_CANDIDATE
- REUSE_ACCEPTED

REUSE_ACCEPTED 必须具备依赖等价性分析证据。

## 13. 统一验证报告

每次跨模型验证生成 Consistency Report。

建议包含：

- 验证任务 ID。
- 参与模型和修订。
- 适配器及元模型版本。
- 映射定义版本。
- 一致性规则版本。
- 验证范围。
- 假设集。
- 各层检查结果。
- 发现的冲突。
- 反例引用。
- 形式化证明结果。
- 证据引用。
- 未验证范围。
- 最终裁决。

报告必须分别显示模型单体检查、跨模型检查和联合证明结果。

不得仅给出一个绿色的“全部通过”标志而隐藏未验证范围。

## 14. Rust 工程结构建议

```text
crates/
  model-relationship-graph/
  consistency-core/
  consistency-rule/
  consistency-registry/
  consistency-planner/

  consistency-structural/
  consistency-semantic/
  consistency-behavioral/

  joint-formalization/
  joint-verification/
  counterexample-analysis/
  consistency-report/

  incremental-verification/
  verification-evidence/
```

核心对象：

- ModelRelationshipGraph
- ConsistencyRule
- ConsistencyExecution
- JointFormalModel
- JointVerificationRequest
- ConsistencyCounterexample
- ConsistencyReport
- VerificationImpactAnalysis

## 15. Agent 与 MCP 集成

建议提供：

- consistency.discover
- consistency.inspect
- consistency.plan
- consistency.validate
- consistency.execute
- consistency.report
- consistency.explain
- consistency.counterexample.read
- consistency.impact.analyze
- consistency.evidence.read

Agent 负责：

- 选择验证范围。
- 推荐一致性规则。
- 分析矛盾原因。
- 解释反例。
- 提出模型修改建议。

Modlattice 负责：

- 执行正式规则。
- 维护模型修订绑定。
- 组织联合验证。
- 保存结果和证据。
- 管理验证状态。

Agent 不得将推测性的冲突解释直接作为正式模型裁决。

## 16. 实施优先级

### P0：跨模型一致性基础

- Model Relationship Graph。
- Consistency Rule。
- Structural Consistency。
- Semantic Consistency。
- Consistency Report。
- 模型修订绑定。
- 冲突定位。
- TaskFlow 综合案例。

### P1：联合形式化验证

- Joint Formal Model。
- Lean 联合性质证明。
- SMT 约束联合检查。
- TLA+ 行为联合检查。
- 反例分析。
- 证明失效管理。

### P2：高级验证

- 增量联合验证。
- Assume-Guarantee。
- 大规模模型组合。
- 跨项目一致性检查。
- Agent 辅助冲突诊断。
- 证明依赖优化。

## 17. 验收标准

- [ ] 能够建立跨模型关系图。
- [ ] 一致性规则具有独立身份和版本。
- [ ] 支持结构、语义和行为一致性检查。
- [ ] 能区分单模型验证和联合验证。
- [ ] 联合验证明确声明假设和范围。
- [ ] 能定位冲突涉及的原生模型元素。
- [ ] 能保存反例及其来源。
- [ ] 能识别形式化抽象导致的虚假冲突。
- [ ] 模型变化能够触发影响分析。
- [ ] 证明失效具有明确状态。
- [ ] 验证报告能够说明未验证范围。
- [ ] Agent 不能绕过正式验证和裁决机制。

## 18. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-035 | 建立独立跨模型一致性验证子系统 |
| ADR-MODEL-036 | 一致性规则独立注册和版本化 |
| ADR-MODEL-037 | 单模型验证与联合验证分离 |
| ADR-MODEL-038 | 联合验证必须显式管理假设和范围 |
| ADR-MODEL-039 | 反例必须能够定位到原生模型元素 |
| ADR-MODEL-040 | 模型变更必须触发证明影响分析 |
| ADR-MODEL-041 | 形式化抽象缺口必须纳入冲突裁决 |
| ADR-MODEL-042 | 联合验证报告必须披露未验证范围 |

---

**本规范结论：**

Modlattice 应当将模型一致性视为一个独立的工程能力，而不是多个单模型验证结果的简单汇总。

真正可靠的多模型工程体系，必须能够证明或检查：需求、业务流程、领域结构、系统行为和软件架构之间，在明确的语义范围内保持一致。

验证结论必须附带模型修订、映射定义、假设、证明结果和证据，才能成为工程决策依据。