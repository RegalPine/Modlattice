# MLT-MODEL-POC-07：跨模型一致性验证 PoC 技术方案

- **文档编号**：MLT-MODEL-POC-07
- **文档名称**：跨模型一致性验证 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：设计待实施
- **优先级**：P0
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～06

---

## 1. 目标与范围

### 1.1 PoC 目标

验证 Modlattice 是否能够建立 UML、BPMN、C4 多模型之间的联合一致性验证机制，实现：

1. 多模型关系图构建。
2. 跨模型一致性规则注册与管理。
3. 结构、语义和行为一致性检查。
4. 多模型冲突识别与分类。
5. 冲突追踪到原始模型元素及模型修订。
6. 一致性结果与证据持久化。
7. 为 Lean 4、SMT、TLA+ 后端提供统一验证任务输入。

### 1.2 非目标

本 PoC 不负责：

- 实现完整 UML、BPMN、C4 建模工具。
- 重新实现 POC-06 的语义映射引擎。
- 将不同建模语言转换成完全相同的元模型。
- 证明所有跨模型关系在数学意义上等价。
- 实现通用流程执行引擎。
- 代替 POC-08 的 Lean 4 证明后端。

### 1.3 验证范围

| 范围 | 优先级 |
|---|---|
| 模型关系图 | P0 |
| 一致性规则注册 | P0 |
| 结构一致性检查 | P0 |
| 语义一致性检查 | P0 |
| 冲突识别与追踪 | P0 |
| 证据管理 | P0 |
| 行为一致性分析 | P1 |
| 联合形式化任务生成 | P1 |
| 增量一致性分析 | P2 |

---

## 2. 核心设计原则

### 2.1 原生语义保留

每种建模语言保留自己的原生元模型和语义。

一致性验证通过明确的映射关系和规则建立跨模型联系，而不是通过统一元素类型强行消除差异。

### 2.2 关系驱动验证

一致性验证必须基于显式关系：

- 模型身份关系。
- 需求追踪关系。
- 语义映射关系。
- 结构映射关系。
- 行为关联关系。
- 细化关系。
- 约束关系。

不存在明确映射时，不得仅凭名称相似就判定模型一致。

### 2.3 证据驱动裁决

每个验证结论必须关联：

- 模型身份。
- 模型修订。
- 元素身份。
- 规则身份及版本。
- 映射定义及版本。
- 验证器版本。
- 执行记录。
- 结果证据。

### 2.4 不确定性显式表达

工具无法完成验证时，不能将其错误归类为模型不一致。

必须区分：

- INCONSISTENT：发现明确违反规则的证据。
- UNKNOWN：当前信息不足以确定。
- BLOCKED：缺少前置条件。
- FAILED：验证器执行失败。

---

## 3. 总体架构

### 3.1 逻辑架构

```text
              Model Baseline
                    |
                    v
          Model Relationship Graph
                    |
                    v
          Consistency Rule Registry
                    |
                    v
           Consistency Planner
                    |
          +---------+---------+
          |         |         |
          v         v         v
      Structural Semantic  Behavioral
      Validator  Validator Validator
          |         |         |
          +---------+---------+
                    |
                    v
             Conflict Analyzer
                    |
                    v
             Evidence Collector
                    |
                    v
          Consistency Assessment
                    |
          +---------+---------+
          |         |         |
          v         v         v
       Report   Formal Task  Impact Analysis
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Model Relationship Graph | 管理模型之间的显式关系 |
| Consistency Rule Registry | 管理一致性规则及版本 |
| Consistency Planner | 根据模型和规则生成验证计划 |
| Structural Validator | 检查结构和类型约束 |
| Semantic Validator | 检查跨模型语义约束 |
| Behavioral Validator | 检查行为及状态转换兼容性 |
| Conflict Analyzer | 识别、分类和聚合冲突 |
| Evidence Collector | 收集验证证据 |
| Consistency Assessor | 汇总验证结果 |
| Impact Analyzer | 分析模型变化对验证结果的影响 |

---

## 4. 模型关系图

### 4.1 定义

Model Relationship Graph 用于表达多个模型及其元素之间的跨模型关系。

建议定义：

```text
ModelRelationshipGraph
├── GraphId
├── BaselineId
├── Nodes
│   ├── ModelNode
│   └── ElementNode
├── Edges
│   ├── IdentityEdge
│   ├── TraceabilityEdge
│   ├── SemanticMappingEdge
│   ├── StructuralMappingEdge
│   ├── BehavioralEdge
│   └── RefinementEdge
└── GraphMetadata
```

### 4.2 节点身份

节点必须包含：

- NodeId
- ModelId
- RevisionId
- ElementId
- NativeLanguage
- NativeElementType

NodeId 不能依赖元素名称、文件路径或数组下标。

### 4.3 关系定义

| 关系 | 含义 |
|---|---|
| IDENTITY | 表示同一逻辑对象 |
| TRACEABILITY | 表示需求或实现追踪 |
| SEMANTIC_MAPPING | 表示语义映射 |
| STRUCTURAL_MAPPING | 表示结构映射 |
| BEHAVIORAL | 表示行为关联 |
| REFINEMENT | 表示细化关系 |
| PROJECTION | 表示视图投影关系 |

关系必须具有来源、目标、类型、定义版本、证据及有效状态。

### 4.4 关系有效性

关系状态：

- PROPOSED
- ACTIVE
- NEEDS_REVIEW
- INVALID
- STALE
- REJECTED
- SUPERSEDED

Agent 创建的映射关系默认处于 PROPOSED 状态。

只有经过规则验证或授权确认后，才能进入 ACTIVE。

模型修订发生变化时，应检查关系是否仍然有效。

---

## 5. 一致性验证层级

### 5.1 Identity Consistency

检查跨模型元素是否具有正确的身份关联。

例如：

UML 中的 Project 类与 C4 中的 Project Management 组件可能存在实现关联，但不能仅因名称相似就认定二者是同一对象。

### 5.2 Structural Consistency

检查结构约束：

- 元素类型兼容。
- 关系方向正确。
- 关联基数符合约束。
- 父子层级关系有效。
- 引用对象存在。
- 必需元素没有缺失。

### 5.3 Semantic Consistency

检查不同模型表达的业务语义是否存在冲突。

例如：

- BPMN 流程要求保存 Task。
- UML 领域模型要求 Task 必须关联有效 Project。
- C4 架构要求对应操作由已定义的后端组件负责。

需要验证三者是否在明确的映射和规则下兼容。

### 5.4 Behavioral Consistency

检查模型所表达的行为约束是否兼容。

例如：

- UML State Machine 定义 Task 状态转换。
- BPMN 定义 Task 创建、验证、保存和拒绝流程。

不能将 BPMN 活动直接等同于 UML 状态。

需要建立显式的行为关联规则，再检查允许的状态转换和流程路径是否存在冲突。

### 5.5 Formal Consistency

将明确的模型约束转换为形式化验证任务。

形式化验证的输入必须包括：

- 参与模型及修订。
- 映射关系及版本。
- 形式化属性。
- 前提假设。
- 语义转换定义。
- 验证范围。

形式化验证成功只对明确的形式化表达和假设范围负责，不代表所有原生模型语义都已被证明。

---

## 6. 一致性规则体系

### 6.1 Rule Definition

建议定义：

```text
ConsistencyRule
├── RuleId
├── RuleVersion
├── Name
├── Description
├── Category
├── SourceElementTypes
├── TargetElementTypes
├── Preconditions
├── Constraints
├── Severity
├── AutomationLevel
├── ValidatorType
├── FormalizationReference
└── Status
```

### 6.2 规则类别

| 类别 | 检查内容 |
|---|---|
| IDENTITY | 身份关联有效性 |
| TRACEABILITY | 需求追踪完整性 |
| STRUCTURAL | 结构关系有效性 |
| TYPE | 类型兼容性 |
| CARDINALITY | 关系基数 |
| SEMANTIC | 语义兼容性 |
| BEHAVIORAL | 行为兼容性 |
| REFINEMENT | 细化约束 |
| CONSTRAINT | 领域约束 |
| COVERAGE | 模型覆盖率 |
| VERSION | 版本有效性 |

### 6.3 规则严重程度

- CRITICAL：核心业务语义冲突。
- HIGH：重要架构或模型约束冲突。
- MEDIUM：模型结构或追踪缺陷。
- LOW：非关键一致性问题。
- INFO：提示或待确认事项。

### 6.4 自动化等级

| 等级 | 处理方式 |
|---|---|
| AUTO | 可确定性自动检查 |
| ASSISTED | 自动分析，人工确认 |
| MANUAL | 必须人工判断 |
| FORMAL | 需要形式化验证后端 |

Agent 不得自行将 MANUAL 规则转换成 AUTO。

---

## 7. TaskFlow 一致性实验

### 7.1 实验模型

使用三个模型：

1. UML Domain Model。
2. BPMN Process Model。
3. C4 Architecture Model。

所有模型必须属于同一个明确的 Baseline。

### 7.2 UML Domain Model

核心对象：

```text
Project
├── id
├── name
└── status

Task
├── id
├── projectId
├── title
└── status
```

关系：

```text
Project 1 -------- 0..* Task
```

Task 必须关联一个有效 Project。

### 7.3 UML State Machine

Task 状态：

```text
CREATED
    |
    v
IN_PROGRESS
    |
    v
COMPLETED

CREATED / IN_PROGRESS
    |
    v
CANCELLED
```

具体状态转换必须由正式领域规则定义。

### 7.4 BPMN Process Model

```text
Start
  |
  v
Create Task
  |
  v
Validate Task
  |
  +---- Invalid ----> Reject
  |
  v
Save Task
  |
  v
Return Result
  |
  v
End
```

该流程是简化的实验模型，不应被视为完整的生产流程定义。

### 7.5 C4 Architecture Model

建议包含：

```text
TaskFlow System
├── Frontend
│   └── Task UI
└── Backend
    ├── Task Management
    ├── Project Management
    └── Persistence
```

### 7.6 一致性规则实验

| 规则编号 | 验证内容 | 预期 |
|---|---|---|
| TC-001 | UML Task 必须关联 Project | 通过 |
| TC-002 | BPMN 创建 Task 必须存在领域模型对应对象 | 通过 |
| TC-003 | BPMN 保存操作必须存在实现组件映射 | 通过 |
| TC-004 | C4 组件依赖必须与 UML 架构依赖映射兼容 | 通过 |
| TC-005 | BPMN 流程必须覆盖必要的 Task 创建约束 | 通过 |
| TC-006 | 状态转换必须符合领域规则 | 通过 |
| TC-007 | 需求必须存在至少一个实现追踪路径 | 按需求基线判定 |

### 7.7 冲突注入实验

必须主动构造错误模型，以验证检测能力。

| 实验 | 修改 | 预期结果 |
|---|---|---|
| CE-001 | 删除 Task.projectId | INCONSISTENT |
| CE-002 | 删除 BPMN Save Task | INCONSISTENT |
| CE-003 | 删除 C4 Persistence 组件映射 | PARTIALLY_CONSISTENT 或 INCONSISTENT，取决于规则 |
| CE-004 | 引入非法 Task 状态转换 | INCONSISTENT |
| CE-005 | 删除必要的需求追踪关系 | INCONSISTENT |
| CE-006 | 使用不存在的模型修订 | BLOCKED |
| CE-007 | 使用未确认的语义映射 | UNKNOWN 或 BLOCKED |

每个实验必须保留修改前后的模型修订和实际检测结果。

---

## 8. 联合验证流程

### 8.1 执行流程

```text
1. Select Baseline
2. Load Models
3. Load Mapping Definitions
4. Build Relationship Graph
5. Resolve Consistency Rules
6. Generate Validation Plan
7. Execute Structural Validation
8. Execute Semantic Validation
9. Execute Behavioral Validation
10. Aggregate Conflicts
11. Collect Evidence
12. Assess Consistency
13. Generate Report
```

### 8.2 Baseline 约束

一次联合验证必须使用明确的 Baseline。

Baseline 应固定：

- UML Revision。
- BPMN Revision。
- C4 Revision。
- Mapping Definition Versions。
- Consistency Rule Versions。
- Schema Versions。

不得在同一次验证过程中静默混入不同模型修订。

### 8.3 验证计划

Consistency Plan 至少包含：

- PlanId。
- BaselineId。
- Rules。
- Required Models。
- Dependencies。
- Execution Order。
- Expected Evidence。
- Estimated Cost。
- Failure Policy。

### 8.4 验证结果

统一结果：

- CONSISTENT
- INCONSISTENT
- PARTIALLY_CONSISTENT
- UNKNOWN
- BLOCKED
- NOT_APPLICABLE

结果说明：

| 结果 | 含义 |
|---|---|
| CONSISTENT | 所有适用规则均通过 |
| INCONSISTENT | 存在明确违反规则的证据 |
| PARTIALLY_CONSISTENT | 部分规则通过，其他规则未完成或未知 |
| UNKNOWN | 当前证据不足以作出判断 |
| BLOCKED | 前置条件不满足 |
| NOT_APPLICABLE | 不适用于当前模型组合 |

验证器崩溃、超时和基础设施故障必须单独记录，不能直接判定为 INCONSISTENT。

---

## 9. 冲突分析与裁决

### 9.1 冲突分类

- MODEL_CONFLICT
- MAPPING_CONFLICT
- RULE_CONFLICT
- SEMANTIC_CONFLICT
- BEHAVIORAL_CONFLICT
- ASSUMPTION_CONFLICT
- VERSION_CONFLICT
- TRACEABILITY_GAP
- FORMALIZATION_CONFLICT
- UNSUPPORTED_SEMANTICS

### 9.2 Conflict Record

```text
ConsistencyConflict
├── ConflictId
├── ConflictType
├── RuleId
├── BaselineId
├── SourceElements
├── TargetElements
├── MappingReferences
├── EvidenceReferences
├── Severity
├── Assessment
└── ResolutionStatus
```

### 9.3 裁决原则

1. 明确反例优先于 Agent 的自然语言判断。
2. 映射错误不能直接归因于原始模型错误。
3. 假设不明确时，应先解决假设问题。
4. 规则本身存在矛盾时，应标记 RULE_CONFLICT。
5. 证据不足时保持 UNKNOWN。
6. 需要用户决定的业务语义不能由 Agent 擅自裁决。

### 9.4 冲突解决状态

- OPEN
- UNDER_INVESTIGATION
- NEEDS_USER_DECISION
- RESOLVED
- ACCEPTED_RISK
- DEFERRED
- REJECTED

解决冲突必须创建新的模型修订或规则版本，不得篡改历史验证证据。

---

## 10. 形式化验证接口

### 10.1 统一任务结构

建议定义：

```text
FormalValidationTask
├── TaskId
├── BaselineId
├── ModelReferences
├── MappingReferences
├── Properties
├── Assumptions
├── FormalizationMappings
├── BackendPreference
├── ResourceLimits
└── ExpectedEvidence
```

### 10.2 后端职责

| 后端 | 适用问题 |
|---|---|
| Lean 4 | 定义、定理、不变量、精确形式化性质 |
| SMT | 可满足性、约束冲突、有限逻辑约束 |
| TLA+ | 状态转换、并发行为、时序性质 |
| Structural Validator | 确定性结构约束 |

不能将所有一致性规则都强行转化为定理证明。

### 10.3 形式化验证状态

必须沿用 MLT-MODEL-05 的证明状态和结果分类。

特别注意：

- COUNTEREXAMPLE_FOUND：发现反例。
- ASSUMPTION_GAP：假设缺失。
- FORMALIZATION_GAP：模型到形式化表达不完整。
- PROOF_GAP：证明尚未完成。
- SOLVER_UNKNOWN：求解器无法确定。
- RESOURCE_TIMEOUT：资源或时间限制。
- BACKEND_ERROR：后端执行故障。

只有在适当的可信后端检查通过，并且形式化范围、假设及证据完整时，才能形成 PROVED 结论。

---

## 11. 证据与追踪

### 11.1 Evidence Record

每条证据至少包含：

- EvidenceId。
- ExecutionId。
- BaselineId。
- RuleId。
- RuleVersion。
- ModelRevisionReferences。
- ElementReferences。
- MappingReferences。
- ValidatorVersion。
- Result。
- EvidencePayload。
- CreatedAt。

### 11.2 反例追踪

反例必须能够追溯：

```text
Conflict
  |
  v
Consistency Rule
  |
  v
Mapping Definition
  |
  v
Source Model Element
  |
  v
Target Model Element
  |
  v
Model Revision
```

如果无法追溯到原始模型元素，必须标记证据不完整。

### 11.3 历史证据

模型修订后：

- 原验证结果保留。
- 原证据不可修改。
- 失效结果标记 STALE。
- 新 Baseline 产生新的验证执行。
- 新旧结果可以进行差异比较。

---

## 12. 增量验证与缓存

### 12.1 影响分析

模型变化后，应识别：

1. 直接修改的模型元素。
2. 相关映射关系。
3. 依赖这些元素的规则。
4. 受影响的验证任务。
5. 需要重新执行的验证器。

### 12.2 缓存键

建议采用：

```text
ConsistencyCacheKey =
  Hash(
    BaselineRevisionSet,
    MappingVersions,
    RuleVersions,
    ValidatorVersion,
    AssumptionSet
  )
```

缓存命中不能绕过证据完整性检查。

### 12.3 缓存失效

以下变化必须使相关缓存失效：

- 模型修订变化。
- 映射版本变化。
- 规则版本变化。
- 验证器版本变化。
- 形式化假设变化。
- 元模型或 Schema 变化。

---

## 13. Rust 工程实现建议

### 13.1 模块结构

```text
crates/
├── modlattice-consistency-core/
├── modlattice-model-graph/
├── modlattice-consistency-rules/
├── modlattice-consistency-planner/
├── modlattice-consistency-structural/
├── modlattice-consistency-semantic/
├── modlattice-consistency-behavioral/
├── modlattice-consistency-conflict/
├── modlattice-consistency-evidence/
└── modlattice-consistency-poc/
```

### 13.2 核心领域类型

建议定义：

- ConsistencyRule
- ConsistencyRuleVersion
- ModelRelationshipGraph
- ModelRelationshipEdge
- ConsistencyPlan
- ConsistencyExecution
- ConsistencyFinding
- ConsistencyConflict
- ConsistencyAssessment
- ConsistencyEvidence
- FormalValidationTask

### 13.3 接口边界

```rust
trait ConsistencyValidator {
    fn validator_id(&self) -> &str;

    fn validate(
        &self,
        context: &ConsistencyContext,
        plan: &ConsistencyPlan,
    ) -> Result<ValidatorResult, ValidatorError>;
}
```

具体接口需结合实际 Rust 类型、异步执行和错误体系确定。

验证器不得直接修改模型仓库中的原始模型资产。

### 13.4 持久化建议

首期可沿用 SQLite：

- consistency_rules
- consistency_rule_versions
- model_relationship_graphs
- model_relationship_edges
- consistency_plans
- consistency_executions
- consistency_findings
- consistency_conflicts
- consistency_evidence
- consistency_cache

实际表结构应通过数据库迁移实现，并设置必要的外键、唯一约束及索引。

---

## 14. 自动化测试

### 14.1 单元测试

| 编号 | 测试内容 |
|---|---|
| CT-001 | 模型关系图构建 |
| CT-002 | 跨模型元素身份关联 |
| CT-003 | 规则注册与版本解析 |
| CT-004 | 结构一致性检查 |
| CT-005 | 语义一致性检查 |
| CT-006 | 行为一致性检查 |
| CT-007 | 冲突分类 |
| CT-008 | 证据追踪 |
| CT-009 | Baseline 固定 |
| CT-010 | 缓存失效 |

### 14.2 集成测试

必须覆盖：

- UML + BPMN。
- UML + C4。
- BPMN + C4。
- UML + BPMN + C4。

### 14.3 故障测试

至少覆盖：

- 映射缺失。
- 映射版本失效。
- 模型修订不存在。
- 规则冲突。
- 语义转换失败。
- 验证器超时。
- 证据存储失败。
- 缓存数据过期。

### 14.4 测试通过条件

所有测试必须提供真实执行记录。

测试用例预期结果不能代替实际测试结果。

---

## 15. 性能实验

### 15.1 数据规模

| 规模 | 模型数量 | 元素总数 |
|---|---:|---:|
| Small | 3 | 100 |
| Medium | 10 | 1,000 |
| Large | 30 | 10,000 |

### 15.2 测量指标

- Relationship Graph Build Time。
- Rule Resolution Time。
- Structural Validation Time。
- Semantic Validation Time。
- Behavioral Validation Time。
- Conflict Detection Time。
- Evidence Persistence Time。
- Memory Consumption。
- Incremental Validation Ratio。

性能结果必须记录运行环境、硬件、数据规模、规则数量及实际执行结果。

不得在 PoC 完成前宣称具备生产级性能。

---

## 16. 优先级

### P0：核心闭环

- Model Relationship Graph。
- Consistency Rule Registry。
- Consistency Planner。
- Structural Validator。
- 基础 Semantic Validator。
- Conflict Analyzer。
- Evidence Collector。
- TaskFlow 三模型实验。
- 自动化测试。

### P1：增强能力

- Behavioral Validator。
- 联合形式化任务生成。
- 反例追踪增强。
- 复杂关系规则。
- 跨模型影响分析。

### P2：优化能力

- 增量验证。
- 缓存优化。
- 大规模模型图优化。
- 并行验证调度。
- 可视化冲突分析。

---

## 17. 验收标准

### 17.1 功能验收

1. 能够构建 UML、BPMN、C4 模型关系图。
2. 能够注册、解析和执行一致性规则。
3. 能够识别预设的模型冲突。
4. 能够区分模型冲突、映射冲突、规则冲突和假设冲突。
5. 能够将冲突追溯到模型元素和修订。
6. 能够生成统一的一致性报告。
7. 能够持久化执行记录和证据。

### 17.2 质量验收

1. 不破坏原生模型语义。
2. 不通过名称相似性直接认定身份一致。
3. 不将 UNKNOWN 误判为 CONSISTENT。
4. 不将验证器执行失败误判为 INCONSISTENT。
5. 不允许 Agent 伪造验证证据。
6. 历史验证结果不可被新修订覆盖。

### 17.3 证据要求

验收材料至少包括：

- 源代码版本。
- 自动化测试报告。
- 冲突注入实验记录。
- 验证执行日志。
- 一致性报告样本。
- 证据追踪样本。
- 性能实验记录。
- 已知限制清单。

---

## 18. 候选架构决策

以下 ADR 为待 PoC 验证的候选决策，不代表已经正式批准。

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-033 | 一致性关系图 | 独立跨模型图 |
| ADR-MODEL-POC-034 | 规则管理 | 版本化 Rule Registry |
| ADR-MODEL-POC-035 | 验证器架构 | 插件化 Validator |
| ADR-MODEL-POC-036 | 一致性结果 | 六类显式状态 |
| ADR-MODEL-POC-037 | 冲突管理 | Conflict 独立领域对象 |
| ADR-MODEL-POC-038 | 证据追踪 | Evidence 与 Finding 分离 |
| ADR-MODEL-POC-039 | 联合验证输入 | 统一 Formal Validation Task |
| ADR-MODEL-POC-040 | 增量验证 | 基于依赖图的影响分析 |

---

## 19. 风险与待验证问题

| 风险 | 处理方式 |
|---|---|
| 不同语言语义无法直接比较 | 使用显式映射及受限验证规则 |
| 规则过度复杂 | 首期采用声明式规则与专用验证器 |
| Agent 产生错误映射 | PROPOSED 状态及人工审核 |
| 形式化表达不完整 | 显式记录假设和形式化覆盖范围 |
| 行为语义过度简化 | 限制支持范围，必要时返回 UNKNOWN |
| 多模型版本不一致 | 使用不可变 Baseline |
| 证据不可复现 | 固定版本、环境和执行输入 |

---

## 20. 完成定义

MLT-MODEL-POC-07 只有在实际实现并完成以下工作后，才能判定完成：

1. 关系图能够加载真实 UML、BPMN、C4 实验模型。
2. 规则引擎能够执行 P0 一致性检查。
3. 能够检测预设冲突。
4. 冲突能够追溯至原始模型元素。
5. 执行证据能够持久化并复核。
6. 自动化测试真实运行通过。
7. 已知限制和未支持语义得到明确记录。

**本规范只定义 PoC 技术方案，不代表相关功能已经实现或通过测试。**

