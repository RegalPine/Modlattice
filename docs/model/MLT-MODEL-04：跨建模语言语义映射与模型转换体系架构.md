# MLT-MODEL-04：跨建模语言语义映射与模型转换体系架构

- **规范编号**：MLT-MODEL-04
- **规范名称**：跨建模语言语义映射与模型转换体系架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01、MLT-MODEL-02、MLT-MODEL-03

---

## 1. 建设目标

建立 Modlattice 统一的跨建模语言映射与转换体系，使 UML、BPMN、SysML、ArchiMate、C4 等异构模型能够进行语义关联、结构转换、行为映射和一致性验证。

核心目标：

1. 建立统一的 Model Mapping 元模型。
2. 区分语义映射、结构映射、行为映射和投影。
3. 定义映射规则及其适用条件。
4. 支持单向、双向和多源映射。
5. 保留源模型与目标模型之间的追踪关系。
6. 识别转换过程中的语义损失。
7. 支持映射规则的形式化约束和验证。
8. 为 Agent 提供可发现、可执行、可审计的模型转换能力。

核心原则：

**映射不等于等价，转换不等于保真，结构相似不等于语义相同。**

## 2. 核心概念与边界

### 2.1 Model Mapping

Model Mapping 是两个或多个模型之间具有明确语义依据的映射关系。

例如：

- SysML Requirement → Modlattice Requirement Model。
- BPMN Process → Agent Workflow。
- UML Class → Domain Entity。
- ArchiMate Application Component → C4 Container。
- UML Component → C4 Component。

### 2.2 Model Transformation

Model Transformation 是依据映射规则生成或修改目标模型的过程。

转换必须产生：

- Transformation Plan。
- Transformation Execution。
- Target Model。
- Mapping Trace。
- Validation Result。
- Transformation Evidence。

### 2.3 五种关系必须区分

| 类型 | 含义 |
|---|---|
| Identity Link | 指向同一逻辑对象 |
| Traceability Link | 记录来源与追踪关系 |
| Semantic Mapping | 建立语义对应 |
| Structural Mapping | 建立结构对应 |
| Refinement | 将抽象模型细化为具体模型 |
| Projection | 提取特定视角或子集 |
| Transformation | 按规则生成目标模型 |

其中 Transformation 是执行活动，不是与其他关系完全同类的静态语义关系。

### 2.4 Mapping 与 Generation 的边界

Model Mapping 解决模型之间的转换。

Prototype Mapping 解决模型语义与工程实现结构之间的映射。

Project Generation 负责将映射结果和 Prototype 组合成可运行工程。

不得将三者合并为一个任意代码生成过程。

## 3. 总体架构

```text
                Model Assets
                     |
                     v
             Semantic Projection
                     |
                     v
              Mapping Registry
                     |
          +----------+----------+
          |          |          |
          v          v          v
      Rule Engine  Type Resolver  Constraint Engine
          |          |          |
          +----------+----------+
                     |
                     v
              Mapping Planner
                     |
                     v
             Transformation Engine
                     |
                     v
               Target Model
                     |
          +----------+----------+
          |          |          |
          v          v          v
       Traceability Validation Formalization
          |          |          |
          +----------+----------+
                     |
                     v
             Evidence Repository
```

### 3.1 架构组件

| 组件 | 职责 |
|---|---|
| Mapping Registry | 管理映射定义及版本 |
| Mapping Rule Engine | 执行映射规则 |
| Type Resolver | 解析源目标元模型类型 |
| Constraint Engine | 检查映射前置条件和后置条件 |
| Mapping Planner | 规划映射执行顺序 |
| Transformation Engine | 执行模型转换 |
| Traceability Manager | 维护源目标关系 |
| Mapping Validator | 检查映射有效性 |
| Formalization Adapter | 提取可形式化的映射性质 |
| Evidence Repository | 保存转换与验证证据 |

## 4. Mapping Definition

### 4.1 核心结构

```rust
pub struct MappingDefinition {
    pub mapping_id: MappingId,
    pub name: String,
    pub version: Version,
    pub source_scope: ModelScope,
    pub target_scope: ModelScope,
    pub mapping_kind: MappingKind,
    pub direction: MappingDirection,
    pub rules: Vec<MappingRule>,
    pub preconditions: Vec<MappingConstraint>,
    pub postconditions: Vec<MappingConstraint>,
    pub preservation_claims: Vec<PreservationClaim>,
    pub limitations: Vec<MappingLimitation>,
}
```

### 4.2 Mapping Kind

```rust
pub enum MappingKind {
    Identity,
    Traceability,
    Semantic,
    Structural,
    Behavioral,
    Refinement,
    Projection,
    Transformation,
}
```

### 4.3 Mapping Direction

- SOURCE_TO_TARGET
- TARGET_TO_SOURCE
- BIDIRECTIONAL
- MULTI_SOURCE_TO_ONE
- ONE_TO_MULTI_TARGET

双向映射不意味着两个方向能够无损互逆。

必须分别定义两个方向的规则、前置条件和保真度。

## 5. Mapping Rule

映射规则是转换行为的基本单元。

```rust
pub struct MappingRule {
    pub rule_id: RuleId,
    pub source_type: ElementTypeReference,
    pub target_type: ElementTypeReference,
    pub match_expression: RuleExpression,
    pub transformation_expression: RuleExpression,
    pub conditions: Vec<MappingConstraint>,
    pub priority: i32,
    pub status: RuleStatus,
}
```

规则至少包含：

1. 源类型。
2. 目标类型。
3. 匹配条件。
4. 转换表达式。
5. 适用约束。
6. 冲突优先级。
7. 规则版本。
8. 来源及依据。

映射规则必须具备可测试性，不能只存储自然语言描述。

Agent 可以辅助生成规则草稿，但正式注册前必须经过规则验证和授权审批。

## 6. 映射执行生命周期

```text
Mapping Request
      |
      v
Resolve Source Models
      |
      v
Resolve Target Metamodel
      |
      v
Resolve Mapping Definition
      |
      v
Check Preconditions
      |
      v
Build Transformation Plan
      |
      v
Execute Mapping Rules
      |
      v
Create Target Model
      |
      v
Build Traceability Links
      |
      v
Check Postconditions
      |
      v
Validate Target Model
      |
      v
Generate Evidence
```

### 6.1 执行前检查

必须确认：

- 源模型存在。
- 源模型修订明确。
- 源元模型版本可用。
- 目标元模型版本明确。
- 映射规则兼容。
- 所需语义可以提取。
- 映射前置条件满足。
- 调用者具有相应权限。

### 6.2 执行结果

每次映射执行应生成独立记录。

```rust
pub struct MappingExecution {
    pub execution_id: ExecutionId,
    pub mapping_id: MappingId,
    pub mapping_version: Version,
    pub source_revisions: Vec<ModelRevisionRef>,
    pub target_revision: Option<RevisionId>,
    pub status: MappingExecutionStatus,
    pub diagnostics: Vec<MappingDiagnostic>,
    pub traceability_ref: TraceabilityRef,
    pub evidence_ref: Option<EvidenceRef>,
}
```

执行状态：

- PENDING
- PLANNED
- RUNNING
- SUCCEEDED
- PARTIAL
- FAILED
- CANCELLED
- REJECTED

PARTIAL 表示部分转换结果可用，但不得标记为完整成功。

## 7. 典型跨语言映射体系

### 7.1 Requirement Model 与 SysML Requirement

映射：

```text
Requirement Model
       |
       v
SysML Requirement
       |
       +---- deriveReqt
       |
       +---- satisfy
       |
       +---- verify
```

重点：

- Requirement ID。
- Requirement Text。
- Requirement Derivation。
- Satisfy Relationship。
- Verify Relationship。
- Verification Case。

映射应保留需求身份和来源。

SysML Requirement 不能自动代表已经完成需求验证。

### 7.2 Requirement Model 与 UML Use Case

```text
Business Goal
      |
      v
Requirement
      |
      v
UML Use Case
      |
      v
Actor Interaction
```

映射关系应明确区分：

- 业务目标。
- 功能需求。
- 使用场景。
- 系统行为。

不能将每条 Requirement 直接机械转换为一个 Use Case。

### 7.3 Domain Model 与 UML Class

```text
Domain Entity
      |
      v
UML Class

Domain Value Object
      |
      v
UML Class / Data Type

Domain Relationship
      |
      v
UML Association
```

需要定义：

- 属性映射。
- 类型映射。
- 身份映射。
- 关系基数。
- 聚合与组合。
- 不变量。
- 领域行为。

UML Class Diagram 不一定包含完整领域行为，因此不能仅通过结构匹配宣称领域模型完整。

### 7.4 BPMN 与 UML Activity

映射候选：

| BPMN | UML Activity |
|---|---|
| Task | Action |
| Sequence Flow | Control Flow |
| Exclusive Gateway | Decision Node |
| Parallel Gateway | Fork / Join |
| Start Event | Initial Node |
| End Event | Activity Final Node |
| Sub Process | Structured Activity Node |

注意：

BPMN Event、Boundary Event、Message Flow、Compensation 等语义不一定存在一一对应的 UML Activity 元素。

转换时必须提供语义保持范围。

### 7.5 UML Component 与 C4 Component

映射：

```text
UML Component
      |
      v
C4 Component
```

映射条件：

- 均处于同一软件系统上下文。
- 组件具有可识别职责。
- 组件边界具有明确依据。
- 组件之间的关系可建立对应。

不能将所有 UML Component 无条件转换成 C4 Component。

### 7.6 ArchiMate Application 与 C4 Container

映射：

```text
ArchiMate Application Architecture
              |
              v
       Software System Context
              |
              v
          C4 Container
```

必须区分：

- Application Component。
- Application Service。
- Application Function。
- Application Interface。
- C4 Container。

这些概念并非天然等价。

映射需要依据部署、职责、技术边界和服务关系等条件建立。

### 7.7 SysML Structure 与 UML Component

可以建立结构对应，但必须保留 SysML 自身的 Block、Part、Port、Connector 等语义。

映射规则应明确：

- 哪些结构可转换。
- 哪些约束无法表达。
- 哪些接口需要额外映射。
- 哪些参数关系需要单独处理。

## 8. 映射保真度

### 8.1 Mapping Fidelity

| 等级 | 说明 |
|---|---|
| F0 | 无有效映射 |
| F1 | 身份或追踪对应 |
| F2 | 结构对应 |
| F3 | 指定范围内语义对应 |
| F4 | 指定范围内行为保持 |
| F5 | 在明确假设和语义模型下证明保持 |

F5 不是普遍意义上的跨语言完全等价，而是针对明确声明的语义范围和性质成立的证明结果。

### 8.2 Preservation Claim

每项保真度声明必须包含：

- 源语义范围。
- 目标语义范围。
- 映射规则版本。
- 适用假设。
- 排除范围。
- 验证方法。
- 证据引用。

例如：

“BPMN Parallel Gateway 转换为 UML Fork/Join，在指定控制流子集及相应执行假设下保持并行分支结构。”

这是一项有范围的声明，而不是对所有 BPMN 语义的普遍承诺。

## 9. 双向映射与同步

双向映射必须采用显式同步规则。

需要处理：

- Source Change。
- Target Change。
- Concurrent Change。
- Mapping Conflict。
- Unmapped Change。
- Identity Conflict。

建议采用：

1. 保存原始源模型。
2. 保存目标模型。
3. 保存映射基线。
4. 记录两侧修订。
5. 计算差异。
6. 执行冲突检测。
7. 根据规则进行同步。
8. 生成同步证据。

禁止简单采用最后写入覆盖策略。

对于无法自动裁决的冲突，进入人工决策流程。

## 10. 映射冲突与裁决

### 10.1 冲突类型

- TYPE_CONFLICT
- CARDINALITY_CONFLICT
- SEMANTIC_CONFLICT
- DIRECTION_CONFLICT
- CONSTRAINT_CONFLICT
- IDENTITY_CONFLICT
- VERSION_CONFLICT
- INFORMATION_LOSS
- AMBIGUOUS_MAPPING

### 10.2 裁决机制

```text
Mapping Conflict
       |
       v
Classify Conflict
       |
       v
Evaluate Mapping Rules
       |
       v
Check Semantic Constraints
       |
       +------ Automatically Resolvable
       |                   |
       |                   v
       |              Apply Rule
       |
       +------ Not Resolvable
                           |
                           v
                    Human Review
                           |
                           v
                    Record Decision
```

裁决结果：

- ACCEPT_SOURCE
- ACCEPT_TARGET
- ACCEPT_TRANSFORMED
- MERGE
- DEFER
- REJECT

人工裁决必须形成 Decision Record，包含操作者、理由、依据和关联修订。

## 11. 形式化映射验证

跨语言映射是形式化验证的重要对象。

### 11.1 映射性质

建议支持：

- Type Preservation。
- Reference Preservation。
- Structural Preservation。
- Invariant Preservation。
- Behavioral Preservation。
- Traceability Completeness。
- Transformation Determinism。

### 11.2 Hoare-style 规范

对于映射函数：

\[
T : M_s \rightarrow M_t
\]

可以定义：

\[
\{P(M_s)\}\ T\ \{Q(M_t)\}
\]

其中：

- \(P\)：源模型前置条件。
- \(T\)：映射转换。
- \(Q\)：目标模型后置条件。

例如，若源模型中每个 Task 都关联有效 Project，则目标模型转换后也必须满足相应引用约束。

但必须注意：前置条件成立、转换规则执行和后置条件检查，是三个不同的验证步骤。

### 11.3 Lean 形式化方向

可将映射规则抽象为：

```lean
structure ModelMapping
    (Source Target : Type) where
  transform : Source → Target
  precondition : Source → Prop
  postcondition : Target → Prop
  preservation :
    ∀ source,
      precondition source →
      postcondition (transform source)
```

该结构只是一个形式化示意。

实际系统还需要处理部分映射、错误结果、多源映射、版本约束和未表达语义，不能直接将所有映射简化为全函数。

### 11.4 证明边界

Lean 证明只能证明形式化定义及假设下的性质。

要将证明结果关联到实际模型转换，还必须验证：

1. Lean 中的源模型表示与实际源模型一致。
2. Lean 中的转换函数与实际执行规则一致。
3. 目标模型序列化与形式化目标表示一致。
4. 相关版本、规则和假设均被固定。
5. 实际执行产生的证据能够关联对应转换。

如果这些关联尚未建立，只能称为映射规则的形式化性质证明，不能宣称实际转换执行已被证明正确。

## 12. Mapping 与 Agent 集成

Agent 可使用以下能力：

- mapping.discover
- mapping.inspect
- mapping.plan
- mapping.validate
- mapping.execute
- mapping.diff
- mapping.synchronize
- mapping.explain
- mapping.evidence.read

Agent 负责：

- 分析用户目标。
- 选择候选映射。
- 解释映射限制。
- 提交转换请求。
- 分析执行结果。
- 处理需要人工决策的冲突。

Modlattice 负责：

- 提供正式映射定义。
- 检查版本兼容性。
- 执行确定性规则。
- 维护转换记录。
- 管理追踪关系。
- 保存验证证据。

Agent 不得将未经验证的语义猜测直接写入正式模型。

## 13. 实施优先级

### P0：基础映射能力

- Mapping Definition。
- Mapping Rule。
- Mapping Registry。
- Mapping Planner。
- Transformation Engine。
- Mapping Execution。
- Traceability。
- Mapping Diagnostics。
- 单向结构映射。
- 转换后结构验证。

### P1：高级语义映射

- 行为映射。
- 双向同步。
- 冲突检测。
- 映射保真度评估。
- 形式化映射契约。
- Lean 证明 PoC。
- 跨版本映射。

### P2：智能映射

- Agent 辅助规则生成。
- 映射候选推荐。
- 自动冲突分析。
- 映射质量评估。
- 大规模模型增量转换。

## 14. 验收标准

- [ ] 映射定义具有独立身份和版本。
- [ ] 映射规则可以独立验证。
- [ ] 转换执行可以重复追踪。
- [ ] 支持源模型和目标模型修订绑定。
- [ ] 不同映射类型具有明确语义。
- [ ] 映射损失能够显式报告。
- [ ] 转换后目标模型必须重新验证。
- [ ] 双向映射具备冲突检测机制。
- [ ] 映射保真度具有明确声明范围。
- [ ] 形式化证明与实际执行证据分离。
- [ ] Agent 不得绕过 Mapping Registry 执行正式转换。

## 15. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-012 | Mapping Definition 独立管理 |
| ADR-MODEL-013 | Mapping Rule 必须版本化 |
| ADR-MODEL-014 | 映射关系与转换执行记录分离 |
| ADR-MODEL-015 | 映射保真度必须声明语义范围 |
| ADR-MODEL-016 | 双向映射不默认具有可逆性 |
| ADR-MODEL-017 | 转换后必须执行目标模型验证 |
| ADR-MODEL-018 | 形式化证明必须关联实际映射实现的证据链 |

---

**本规范结论：**

Modlattice 的跨语言集成不应以建立一张简单的类型转换表为目标，而应形成具有版本、规则、约束、执行记录、追踪关系和形式化性质的模型映射体系。

映射规则是可治理的正式资产，转换执行是可审计的工程活动，形式化证明是具有明确适用范围的验证证据。