# MLT-MODEL-POC-06：跨建模语言语义映射 PoC 技术方案

- **规范编号**：MLT-MODEL-POC-06
- **规范名称**：跨建模语言语义映射 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-POC-02、03、04、05
- **关联规范**：MLT-MODEL-04、07

---

## 1. PoC 目标

验证 UML、BPMN、C4 三种建模语言之间的语义映射、关系追踪、映射执行和转换保真度管理能力。

核心目标：

1. 建立跨模型元素身份关联机制。
2. 支持不同建模语言元素之间的语义映射。
3. 区分 Identity Mapping、Semantic Mapping 和 Structural Mapping。
4. 支持一个元素映射多个目标元素。
5. 支持多个源元素共同映射到一个目标元素。
6. 支持映射规则版本化。
7. 支持映射执行计划和执行记录。
8. 识别映射冲突和语义缺口。
9. 建立映射保真度评价体系。
10. 为跨模型一致性验证和形式化证明提供映射证据。

本次 PoC 不追求自动实现所有语言之间的双向转换。

## 2. 核心设计原则

### 2.1 原生语义优先

UML、BPMN、C4 各自具有独立的元模型和语义。

不能为了统一查询而将不同语义强行归并成同一种对象。

例如：

- UML Class 不等于 C4 Component。
- BPMN Task 不等于 UML Class。
- BPMN SequenceFlow 不等于 UML Association。
- C4 Relationship 不等于 UML Dependency。
- UML State Machine 不等于 BPMN Process。

这些对象可能存在业务关联，但不能因此认定它们语义等价。

### 2.2 映射关系独立于原生模型

映射关系属于 Modlattice 的跨模型管理资产。

原生模型发生变化时，映射资产可以被影响分析、重新验证或标记失效，但不应直接修改源语言原生语义。

### 2.3 映射不等于转换

必须严格区分：

| 概念 | 含义 |
|---|---|
| Mapping | 建立源模型与目标模型之间的语义对应 |
| Transformation | 根据规则创建或修改目标模型 |
| Synchronization | 协调源模型和目标模型的变化 |
| Projection | 从原生模型提取特定语义视图 |
| Refinement | 将抽象模型细化为更具体模型 |

一次 Mapping 可以不创建任何目标模型。

一次 Transformation 必须记录实际产生的变更。

## 3. 总体架构

```text
        UML Model       BPMN Model       C4 Model
            |               |               |
            v               v               v
      UML Projection   BPMN Projection   C4 Projection
            |               |               |
            +---------------+---------------+
                            |
                            v
                   Cross-Model Registry
                            |
                            v
                     Mapping Planner
                            |
                            v
                     Rule Resolver
                            |
                            v
                     Mapping Executor
                            |
              +-------------+-------------+
              |             |             |
              v             v             v
         Identity       Semantic      Structural
          Mapping        Mapping        Mapping
              |             |             |
              +-------------+-------------+
                            |
                            v
                    Mapping Validator
                            |
                            v
                    Fidelity Assessor
                            |
                            v
                    Mapping Evidence
```

### 3.1 组件职责

| 组件 | 职责 |
|---|---|
| Cross-Model Registry | 管理模型间关系 |
| Mapping Definition Registry | 管理映射规则 |
| Mapping Planner | 生成映射执行计划 |
| Rule Resolver | 解析适用规则 |
| Mapping Executor | 执行映射 |
| Mapping Validator | 检查映射合法性 |
| Conflict Analyzer | 识别冲突 |
| Fidelity Assessor | 评价保真度 |
| Evidence Collector | 收集映射证据 |
| Impact Analyzer | 分析模型变化影响 |

## 4. 跨模型关系分类

### 4.1 Identity Mapping

表示不同模型中的元素实际上指向同一个领域对象或架构概念。

例如：

- UML Project Class。
- C4 Project Management Component。

只有在明确业务定义支持的情况下，才能建立身份映射。

名称相同不足以证明身份相同。

### 4.2 Traceability Mapping

表示需求、模型或工程对象之间存在追踪关系。

例如：

- Requirement → UML Class。
- Requirement → BPMN Task。
- Requirement → C4 Component。

追踪关系不表示语义等价。

### 4.3 Semantic Mapping

表示两个模型元素在明确语义范围内存在对应关系。

例如：

- BPMN UserTask 与 UML Operation。
- C4 Container 与 UML Deployment Node。

必须定义映射假设和语义范围。

### 4.4 Structural Mapping

表示元素结构之间存在可计算的对应关系。

例如：

- UML Package → C4 Component Group。
- UML Class → Code Element。
- BPMN Process → 流程结构投影。

结构相似不等于行为等价。

### 4.5 Behavioral Mapping

表示不同语言中的行为结构存在对应关系。

例如：

- BPMN Process 与 UML State Machine。
- BPMN Gateway 与 UML Pseudostate。
- BPMN SequenceFlow 与 UML Transition。

必须处理并行、事件、状态和控制流差异。

### 4.6 Refinement Mapping

表示一个抽象模型被另一个更具体的模型细化。

例如：

- C4 Container → UML Component 集合。
- 业务流程 → BPMN 可执行流程。
- UML Class Model → 代码结构模型。

细化关系必须声明保留的性质和新增的实现约束。

## 5. Mapping Definition

### 5.1 数据结构

```rust
pub struct MappingDefinition {
    pub mapping_id: MappingId,
    pub name: String,
    pub source_language: LanguageIdentity,
    pub target_language: LanguageIdentity,
    pub mapping_kind: MappingKind,
    pub version: String,
    pub rules: Vec<MappingRule>,
    pub assumptions: Vec<MappingAssumption>,
    pub fidelity_contract: FidelityContract,
}
```

### 5.2 MappingKind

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

### 5.3 MappingRule

```rust
pub struct MappingRule {
    pub rule_id: String,
    pub source_selector: ElementSelector,
    pub target_selector: Option<ElementSelector>,
    pub conditions: Vec<MappingCondition>,
    pub actions: Vec<MappingAction>,
    pub postconditions: Vec<MappingCondition>,
}
```

规则必须具备：

- 唯一身份。
- 明确输入类型。
- 明确目标类型。
- 前置条件。
- 转换动作。
- 后置条件。
- 版本信息。
- 适用范围。

不得将自然语言 Prompt 作为唯一的映射规则定义。

## 6. Mapping Execution

### 6.1 执行流程

```text
Source Model
     |
     v
Resolve Revision
     |
     v
Load Mapping Definition
     |
     v
Check Preconditions
     |
     v
Build Execution Plan
     |
     v
Resolve Source Elements
     |
     v
Apply Mapping Rules
     |
     v
Generate Mapping Relations
     |
     v
Validate Mapping
     |
     v
Assess Fidelity
     |
     v
Persist Mapping Evidence
```

### 6.2 执行上下文

```rust
pub struct MappingExecutionContext {
    pub execution_id: ExecutionId,
    pub source_model: ModelReference,
    pub target_model: Option<ModelReference>,
    pub mapping_definition: MappingId,
    pub dry_run: bool,
    pub conflict_policy: ConflictPolicy,
}
```

执行必须绑定源模型和目标模型的明确 Revision。

不能只记录 Model ID 而忽略版本变化。

### 6.3 执行状态

- PENDING
- PLANNED
- RUNNING
- SUCCEEDED
- PARTIALLY_SUCCEEDED
- FAILED
- CANCELLED
- BLOCKED

SUCCEEDED 只表示映射执行过程成功完成，不代表语义等价已经得到证明。

## 7. 映射关系持久化

### 7.1 Mapping Relation

```rust
pub struct CrossModelMapping {
    pub mapping_id: MappingId,
    pub source: ModelElementReference,
    pub targets: Vec<ModelElementReference>,
    pub mapping_kind: MappingKind,
    pub mapping_rule_id: Option<String>,
    pub confidence: MappingConfidence,
    pub fidelity: MappingFidelity,
    pub status: MappingStatus,
}
```

### 7.2 基数支持

必须支持：

- 1:1。
- 1:N。
- N:1。
- N:M。

例如：

一个 BPMN Process 可以映射到多个 UML State 和 Transition。

多个 UML Class 也可能共同实现一个 C4 Component。

### 7.3 Mapping Status

- PROPOSED
- ACTIVE
- NEEDS_REVIEW
- INVALID
- STALE
- REJECTED
- SUPERSEDED

Agent 自动生成的候选映射默认是 PROPOSED。

未经验证或人工确认的映射不得自动升级为可信身份关系。

## 8. 三种语言之间的实验映射

### 8.1 UML 与 C4

实验目标：

验证软件架构模型与设计模型之间的结构映射。

| UML 元素 | C4 候选元素 | 映射类型 |
|---|---|---|
| Package | Component Group | Structural |
| UML Component | C4 Component | Semantic |
| Class | Code Element | Structural |
| Deployment Node | Container / Deployment Node | Semantic |
| Dependency | Relationship | Semantic |

注意：

UML Component 和 C4 Component 具有不同的定义边界。映射规则必须明确抽象层级和语义范围。

### 8.2 BPMN 与 UML

实验目标：

验证流程行为模型与状态行为模型之间的受限映射。

| BPMN 元素 | UML 候选元素 | 映射类型 |
|---|---|---|
| Process | State Machine | Behavioral |
| Task | State / Activity | Semantic |
| SequenceFlow | Transition | Behavioral |
| ExclusiveGateway | Choice Pseudostate | Behavioral |
| ParallelGateway | Fork / Join | Behavioral |
| Event | Trigger / Event | Semantic |

必须明确：

- BPMN Token 语义。
- UML State Machine 状态语义。
- 并行执行和正交区域。
- 事件触发和条件表达式。
- SubProcess 与 Composite State。

不能默认所有 BPMN 流程都能无损转换为 UML State Machine。

### 8.3 BPMN 与 C4

实验目标：

验证业务流程与软件架构之间的实现追踪。

| BPMN 元素 | C4 候选元素 | 映射类型 |
|---|---|---|
| Process | Software System / Container | Traceability |
| ServiceTask | Component | Semantic |
| UserTask | Person / Component | Semantic |
| MessageFlow | Relationship | Semantic |
| DataObject | 架构数据组件候选 | Traceability |

映射关系必须基于职责和实现边界，不能单凭 Task 名称决定对应的软件组件。

## 9. Mapping Fidelity

### 9.1 保真度等级

| 等级 | 名称 | 含义 |
|---|---|---|
| F0 | Unmapped | 未建立映射 |
| F1 | Traceable | 具备可追踪关系 |
| F2 | Structurally Mapped | 结构对应 |
| F3 | Semantically Mapped | 明确范围内语义对应 |
| F4 | Behaviorally Consistent | 指定范围内行为一致 |
| F5 | Formally Verified | 在明确假设和语义范围内通过形式化验证 |

### 9.2 等级限制

F5 不能理解为整个源模型和目标模型完全等价。

F5 必须绑定：

- 源模型及修订。
- 目标模型及修订。
- 元模型版本。
- 映射规则版本。
- 形式化定义。
- 环境假设。
- 未覆盖语义。
- 证明证据。

### 9.3 保真度评估维度

- Element Coverage。
- Relationship Coverage。
- Structural Fidelity。
- Semantic Fidelity。
- Behavioral Fidelity。
- Assumption Coverage。
- Evidence Completeness。

缺少关键证据时不得升级保真度等级。

## 10. 映射冲突处理

### 10.1 冲突类型

- IDENTITY_CONFLICT
- TYPE_CONFLICT
- CARDINALITY_CONFLICT
- STRUCTURAL_CONFLICT
- SEMANTIC_CONFLICT
- BEHAVIORAL_CONFLICT
- ASSUMPTION_CONFLICT
- VERSION_CONFLICT
- TARGET_COLLISION
- UNSUPPORTED_MAPPING

### 10.2 处理策略

| 冲突类型 | 处理策略 |
|---|---|
| 身份冲突 | 停止自动确认，要求裁决 |
| 类型冲突 | 检查映射规则及元模型 |
| 基数冲突 | 调整映射基数或标记不支持 |
| 结构冲突 | 检查源目标结构 |
| 语义冲突 | 补充语义定义和假设 |
| 行为冲突 | 进行行为分析或形式化验证 |
| 假设冲突 | 重新确认假设来源 |
| 版本冲突 | 固定版本并重新计算 |
| 目标冲突 | 生成差异和人工处理方案 |

### 10.3 裁决原则

Agent 可以：

- 识别冲突。
- 提出解决建议。
- 生成候选映射。
- 执行无语义变化的确定性修复。

Agent 不得擅自：

- 改变领域概念身份。
- 删除业务语义。
- 修改行为模型。
- 将 LOSSY 映射升级为 EXACT。
- 将未知假设升级为已批准假设。

## 11. 模型演化与映射失效

### 11.1 失效条件

源模型发生变化时，需要检查：

- 被映射元素是否删除。
- 元素身份是否变化。
- 类型是否变化。
- 关系是否变化。
- 映射规则是否变化。
- 元模型版本是否变化。

### 11.2 映射状态更新

当映射依赖的模型修订发生变化时：

1. 创建新的模型修订。
2. 计算元素差异。
3. 定位受影响映射。
4. 标记相关映射为 STALE 或 NEEDS_REVIEW。
5. 重新执行映射验证。
6. 保存新的映射证据。

历史映射记录不得被覆盖。

## 12. Rust 模块设计

```text
crates/
  model-mapping/
    src/
      lib.rs
      definition.rs
      rule.rs
      registry.rs
      planner.rs
      executor.rs
      context.rs
      relation.rs
      fidelity.rs
      conflict/
        mod.rs
        analyzer.rs
        resolution.rs
      validation/
        mod.rs
        precondition.rs
        postcondition.rs
      impact/
        mod.rs
        analyzer.rs
      evidence/
        mod.rs
        collector.rs
```

语言适配模块只负责提供原生语义和投影，不负责管理跨模型映射生命周期。

## 13. 实验数据集

以 TaskFlow 为统一案例。

### 13.1 UML 模型

- Project。
- Task。
- Task 状态。
- Project 与 Task 关联。
- Task State Machine。

### 13.2 BPMN 模型

- Create Project。
- Create Task。
- Validate Task。
- Save Task。
- Reject Task。
- Notify User。

### 13.3 C4 模型

- TaskFlow Software System。
- Web Application。
- Backend API。
- Task Management Component。
- Project Management Component。
- Notification Component。

### 13.4 预期映射

```text
Requirement
    |
    +------> BPMN Process
    |            |
    |            +------> UML State Machine
    |
    +------> UML Class Model
    |
    +------> C4 Architecture
                     |
                     +----> Container
                     |
                     +----> Component
```

每个映射必须保存明确的来源和目标身份。

## 14. 自动化测试

### 14.1 映射基础测试

- [ ] 建立 1:1 映射。
- [ ] 建立 1:N 映射。
- [ ] 建立 N:1 映射。
- [ ] 建立 N:M 映射。
- [ ] 检查无效源元素。
- [ ] 检查无效目标元素。
- [ ] 验证映射规则版本。

### 14.2 语义测试

- [ ] UML Class 与 C4 Code Element 映射。
- [ ] UML Component 与 C4 Component 映射。
- [ ] BPMN Process 与 UML State Machine 映射。
- [ ] BPMN SequenceFlow 与 UML Transition 映射。
- [ ] BPMN Task 与 C4 Component 建立追踪。
- [ ] 不等价语义得到明确诊断。

### 14.3 冲突测试

- [ ] 身份冲突。
- [ ] 类型冲突。
- [ ] 基数冲突。
- [ ] 语义冲突。
- [ ] 版本冲突。
- [ ] 目标元素碰撞。
- [ ] 假设冲突。

### 14.4 演化测试

- [ ] 修改源模型后识别映射失效。
- [ ] 修改目标模型后识别映射失效。
- [ ] 修改规则后重新执行映射。
- [ ] 保留历史映射记录。
- [ ] 保留历史映射证据。

## 15. 性能测试

测试规模：

- 100 个跨模型映射。
- 1,000 个跨模型映射。
- 10,000 个跨模型映射。

测量：

- 映射规则解析耗时。
- 源元素匹配耗时。
- 目标元素解析耗时。
- 映射执行耗时。
- 冲突检测耗时。
- 影响分析耗时。
- 映射持久化耗时。

记录实际环境、模型规模、规则复杂度和执行结果。

## 16. PoC 交付物

1. Mapping Definition。
2. Mapping Rule Registry。
3. Mapping Planner。
4. Mapping Executor。
5. Cross-Model Mapping Repository。
6. Mapping Validator。
7. Conflict Analyzer。
8. Fidelity Assessor。
9. Mapping Impact Analyzer。
10. TaskFlow 三语言映射样例。
11. 自动化测试。
12. 映射证据报告。
13. 性能测试报告。
14. PoC 技术结论。

## 17. 验收标准

必须满足：

- 能管理不同语言模型之间的映射关系。
- 能支持多种映射基数。
- 能执行版本化映射规则。
- 能记录源目标修订。
- 能识别映射冲突。
- 能计算映射覆盖率。
- 能区分结构映射与语义映射。
- 能识别模型演化造成的映射失效。
- 能保存映射执行证据。
- 能明确声明语义损失和未覆盖范围。

所有验收结果必须来自真实实现和可重复测试。

## 18. 架构决策候选

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-POC-027 | Mapping 与 Transformation 分离 |
| ADR-MODEL-POC-028 | 跨模型映射作为独立领域资产管理 |
| ADR-MODEL-POC-029 | 映射关系支持多源多目标基数 |
| ADR-MODEL-POC-030 | 映射规则必须版本化 |
| ADR-MODEL-POC-031 | 映射保真度必须有明确证据 |
| ADR-MODEL-POC-032 | 源模型演化触发映射影响分析 |

以上决策均为候选，待 PoC 实验确认。

---

**本规范结论：**

跨建模语言集成的关键不是统一对象类型，而是建立能够表达语义差异、映射依据、映射范围、转换损失和验证证据的正式机制。

Modlattice 应将跨模型映射作为独立的领域资产进行管理，使不同建模语言既能协同工作，又不牺牲各自的原生语义。