# MLT-MODEL-IMPL-07：BPMN Adapter 原生模型与流程语义解析引擎实现规范

- **文档编号**：MLT-MODEL-IMPL-07
- **文档名称**：BPMN Adapter 原生模型与流程语义解析引擎实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～06

---

## 1. 建设目标

### 1.1 核心目标

实现 BPMN 2.0 原生模型 Adapter，建立从 BPMN XML 到原生模型、规范化投影和流程语义分析的完整技术链。

主要目标：

1. BPMN XML 安全解析；
2. BPMN 2.0 元模型对象体系；
3. Process、Collaboration、Participant、Lane 建模；
4. Task、Event、Gateway 建模；
5. SequenceFlow、MessageFlow 建模；
6. Data Object 与 Data Association 建模；
7. BPMN DI 图形信息保留；
8. 原生元素身份管理；
9. 流程结构和控制流验证；
10. 受限 Token Flow 分析；
11. Canonical Projection；
12. BPMN XML 序列化和差异分析。

### 1.2 首期范围

| 能力 | 优先级 |
|---|---|
| Definitions | P0 |
| Process | P0 |
| Task | P0 |
| Start Event | P0 |
| End Event | P0 |
| Intermediate Event | P1 |
| Exclusive Gateway | P0 |
| Parallel Gateway | P0 |
| Inclusive Gateway | P1 |
| SequenceFlow | P0 |
| Collaboration | P1 |
| Participant | P1 |
| Lane | P1 |
| MessageFlow | P1 |
| DataObject | P1 |
| DataAssociation | P2 |
| SubProcess | P1 |
| Boundary Event | P1 |
| Event-Based Gateway | P2 |
| BPMN DI | P1 |
| Transaction / Compensation | P2 |
| Choreography | P2 |

首期 P0 为受控 BPMN 子集，不代表支持完整 BPMN 2.0 语义。

### 1.3 非目标

本规范不负责：

- 完整 BPMN 工作流执行引擎；
- 生产级任务调度；
- 外部消息中间件集成；
- 人工任务表单运行时；
- 完整业务规则引擎；
- 所有 BPMN 扩展规范的解释。

Modlattice 首期实现的是模型解析、结构验证和受限静态行为分析，不是完整流程执行平台。

---

## 2. BPMN Adapter 总体架构

### 2.1 模块结构

```text
modlattice-language-bpmn
    |
    +-- bpmn-descriptor
    |
    +-- bpmn-xml-detection
    |
    +-- bpmn-xml-parser
    |
    +-- bpmn-native-model
    |
    +-- bpmn-metamodel
    |
    +-- bpmn-identity
    |
    +-- bpmn-reference-resolver
    |
    +-- bpmn-validator
    |
    +-- bpmn-control-flow
    |
    +-- bpmn-token-analysis
    |
    +-- bpmn-projector
    |
    +-- bpmn-serializer
    |
    +-- bpmn-diff
```

### 2.2 数据流

```text
BPMN XML
    |
    v
Input Validation
    |
    v
Namespace / Version Detection
    |
    v
XML Parsing
    |
    v
Native BPMN Model
    |
    +---- Identity Resolution
    |
    +---- Structural Validation
    |
    +---- Reference Resolution
    |
    v
Control Flow Graph
    |
    v
Behavioral Analysis
    |
    v
Canonical Projection
    |
    v
Repository
```

### 2.3 语义边界

以下概念必须分离：

- XML 文档结构；
- BPMN 原生对象结构；
- 流程控制流；
- 消息交互关系；
- 数据关联；
- 图形布局；
- 执行语义。

不能因为两个 BPMN 元素在 XML 中相邻，就推断它们之间存在 SequenceFlow。

---

## 3. BPMN 元模型版本治理

### 3.1 版本信息

必须独立管理：

- BPMN Specification Version；
- BPMN XML Namespace；
- BPMN Metamodel Version；
- BPMN DI Version；
- Exporter Version；
- Adapter Version；
- Projection Rule Version。

### 3.2 版本识别

识别依据：

- Definitions Namespace；
- BPMN Model Namespace；
- BPMN DI Namespace；
- XSI Schema Location；
- Exporter Metadata；
- 工具扩展信息。

不得只根据文件扩展名 `.bpmn` 判断版本。

### 3.3 版本状态

- EXACT_MATCH；
- COMPATIBLE；
- PARTIAL_COMPATIBLE；
- UNKNOWN_VERSION；
- UNSUPPORTED_VERSION；
- CONFLICTED_VERSION。

未知版本不能静默按最新版解析。

---

## 4. BPMN Native Model 对象体系

### 4.1 根对象

```rust
pub struct BpmnDefinitions {
    pub identity: NativeElementIdentity,
    pub name: Option<String>,
    pub target_namespace: Option<String>,
    pub processes: Vec<BpmnProcess>,
    pub collaborations: Vec<BpmnCollaboration>,
    pub signals: Vec<BpmnSignal>,
    pub messages: Vec<BpmnMessage>,
    pub errors: Vec<BpmnError>,
    pub extensions: Vec<BpmnExtension>,
    pub metadata: BpmnMetadata,
}
```

### 4.2 BPMN 元素分类

建议采用强类型枚举：

```rust
pub enum BpmnFlowElement {
    Task(BpmnTask),
    SubProcess(BpmnSubProcess),
    StartEvent(BpmnStartEvent),
    IntermediateEvent(BpmnIntermediateEvent),
    EndEvent(BpmnEndEvent),
    ExclusiveGateway(BpmnExclusiveGateway),
    ParallelGateway(BpmnParallelGateway),
    InclusiveGateway(BpmnInclusiveGateway),
    EventBasedGateway(BpmnEventBasedGateway),
}
```

不同事件和网关必须保留具体类型，不能统一退化成普通节点。

### 4.3 Process

BpmnProcess 至少包括：

- Process Identity；
- Name；
- IsExecutable；
- IsClosed；
- FlowElements；
- SequenceFlows；
- LaneSets；
- Properties；
- Artifacts；
- Extensions。

### 4.4 Collaboration

BpmnCollaboration 包括：

- Participants；
- MessageFlows；
- Conversations；
- Artifacts；
- CorrelationKeys；
- Extensions。

Collaboration 与 Process 不是同一概念。

### 4.5 Participant

Participant 表示 Collaboration 中的参与方。

必须保留：

- Participant Identity；
- Name；
- Process Reference；
- Participant Multiplicity；
- Interface References；
- Extensions。

### 4.6 Lane

Lane 用于组织流程元素，不能默认等同于独立执行参与者。

必须保留：

- Lane Identity；
- Name；
- Parent Lane；
- FlowNode References；
- Child Lanes；
- LaneSet。

### 4.7 Task

首期至少支持：

- Task；
- UserTask；
- ServiceTask；
- ScriptTask；
- BusinessRuleTask；
- ManualTask；
- SendTask；
- ReceiveTask。

即使部分任务类型尚无执行能力，也必须保留其原生类型。

### 4.8 Event

必须保留：

- StartEvent；
- IntermediateCatchEvent；
- IntermediateThrowEvent；
- BoundaryEvent；
- EndEvent。

Event Definition 包括：

- Message；
- Timer；
- Signal；
- Error；
- Escalation；
- Conditional；
- Link；
- Compensation；
- Terminate。

### 4.9 Gateway

至少区分：

- Exclusive Gateway；
- Parallel Gateway；
- Inclusive Gateway；
- Event-Based Gateway；
- Complex Gateway。

Gateway Type 直接影响控制流分析，不能统一成普通分支节点。

---

## 5. SequenceFlow 与 MessageFlow

### 5.1 SequenceFlow

SequenceFlow 是 Process 内部控制流关系。

必须包含：

- Flow Identity；
- SourceRef；
- TargetRef；
- ConditionExpression；
- IsImmediate；
- Name；
- Extensions。

### 5.2 MessageFlow

MessageFlow 表示参与者之间的消息交互关系。

必须包含：

- MessageFlow Identity；
- SourceRef；
- TargetRef；
- MessageRef；
- Name；
- Extensions。

### 5.3 严格区分

| 属性 | SequenceFlow | MessageFlow |
|---|---|---|
| 所属语义 | 流程控制 | 消息交互 |
| 作用范围 | Process | Collaboration |
| 表达内容 | Token 路径 | 消息传递 |
| 是否控制同一流程内执行顺序 | 是 | 否 |
| 能否互相替代 | 否 | 否 |

禁止将 MessageFlow 加入同一 Process 的控制流图。

### 5.4 Reference Resolver

必须支持：

- 前向引用；
- 后向引用；
- 跨元素引用；
- 无效引用；
- 重复 ID；
- 跨 Process 引用检查；
- 跨 Collaboration 引用检查。

引用解析必须与 XML 节点读取分离。

---

## 6. BPMN XML 解析引擎

### 6.1 解析阶段

```text
Stage 1: Input Validation
Stage 2: XML Security Validation
Stage 3: Namespace Detection
Stage 4: Definitions Extraction
Stage 5: Process Extraction
Stage 6: Collaboration Extraction
Stage 7: Flow Element Extraction
Stage 8: Reference Resolution
Stage 9: Identity Resolution
Stage 10: Structural Validation
Stage 11: Control Flow Construction
Stage 12: Canonical Projection
```

### 6.2 Namespace 处理

必须根据 Namespace URI 判断 BPMN 类型，不能依赖固定 XML 前缀。

### 6.3 XML 安全

- 禁止外部实体解析；
- 限制文档大小；
- 限制 XML 嵌套深度；
- 限制解析时间；
- 限制元素数量；
- 限制引用数量；
- 防止路径穿越；
- 不执行任何 XML 扩展中的外部命令。

### 6.4 ExtensionElements

未知扩展必须保存：

- Namespace；
- 原始 XML；
- 所属元素；
- Source Location；
- 解析状态；
- Preservation Status。

无法理解扩展语义不代表可以删除扩展内容。

### 6.5 部分解析

允许产生 PARTIALLY_PARSED 结果。

但必须：

- 记录缺失元素；
- 标记受影响的控制流；
- 阻断依赖未解析语义的高等级验证；
- 不得宣称流程行为已完整分析。

---

## 7. BPMN 身份管理

### 7.1 原生 ID

优先使用 BPMN 原生 ID，但仍需映射到 Modlattice NativeElementId。

```text
BPMN XML ID
     |
     v
NativeElementId
     |
     v
ProjectionElementId
```

### 7.2 ID 稳定性

BPMN XML 重导出可能改变原生 ID。

因此：

- 不允许仅根据 XML ID 认定身份永远稳定；
- 必须保存历史 Identity Mapping；
- 重导入时执行身份连续性分析；
- 对不确定匹配保留歧义。

### 7.3 重复 ID

重复 ID 必须产生 IDENTITY_CONFLICT。

依赖冲突身份的流程分析不得标记为可信结果。

---

## 8. Control Flow Graph

### 8.1 定义

Control Flow Graph 是从 BPMN Process 中提取的控制流分析结构。

建议定义：

```rust
pub struct ControlFlowGraph {
    pub process_id: NativeElementId,
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<SequenceFlowEdge>,
    pub start_nodes: Vec<NativeElementId>,
    pub end_nodes: Vec<NativeElementId>,
}
```

### 8.2 图构建原则

- 仅使用 SequenceFlow 构建控制流边；
- 不将 MessageFlow 当作控制流；
- 保留 Gateway 类型；
- 保留 Event 类型；
- 保留 SubProcess 边界；
- 保留 Boundary Event 关联；
- 保留条件表达式。

### 8.3 图验证

检查：

- FlowNode 引用存在；
- SequenceFlow 端点存在；
- 端点类型合法；
- SequenceFlow 不跨越非法 Process 边界；
- 条件表达式可定位；
- 非法自循环；
- 孤立节点；
- 无效开始或结束结构。

不能将所有环路判定为错误，因为 BPMN 合法支持循环流程。

---

## 9. Token Flow 语义分析

### 9.1 建设目标

提供受限静态流程行为分析，为模型一致性和形式化验证提供语义输入。

不在首期构建完整 BPMN 执行引擎。

### 9.2 Token 状态

Token Analysis 至少需要表达：

- Token Identity；
- Current FlowNode；
- Process Instance Scope；
- SubProcess Scope；
- Execution Path；
- Parent Token；
- Lifecycle State。

### 9.3 网关语义

**Exclusive Gateway**

根据条件选择一条满足条件的路径。

若条件不可判定，必须标记 UNKNOWN，不得随意选择路径。

**Parallel Gateway**

允许多个分支并行激活。

必须处理并行分支的汇合条件，不能按普通顺序节点处理。

**Inclusive Gateway**

根据满足条件的一个或多个分支激活路径。

需要保留分支激活集合及汇合语义。

**Event-Based Gateway**

根据事件竞争结果决定路径。

不能用普通条件表达式替代事件语义。

### 9.4 分析范围

首期支持：

- 基础 SequenceFlow；
- Start / End Event；
- Exclusive Gateway；
- Parallel Gateway；
- 有限循环；
- 基础可达性；
- 有限路径探索。

高级 Event、Inclusive Gateway、复杂 SubProcess 等语义应按能力声明逐步开放。

### 9.5 分析结果

建议：

- TERMINATION_REACHABLE；
- DEADLOCK_DETECTED；
- POTENTIAL_DEADLOCK；
- NON_TERMINATING_PATH；
- PROPERTY_VIOLATION；
- UNKNOWN；
- UNSUPPORTED_SEMANTICS。

这些结果是静态分析结论，不等同于生产环境执行结果。

### 9.6 分析边界

必须显式记录：

- 已支持的 BPMN 元素；
- 未支持的 BPMN 元素；
- 外部消息假设；
- 条件表达式处理方式；
- 循环边界；
- 状态空间限制；
- 抽象策略。

状态空间受限时不能将 UNKNOWN 转换为“无死锁”。

---

## 10. BPMN DI 图形信息

### 10.1 图形对象

应独立保存：

- BPMNDiagram；
- BPMNPlane；
- BPMNShape；
- BPMNEdge；
- Bounds；
- Waypoints；
- Label；
- Layout Metadata。

### 10.2 语义与图形分离

BPMN DI 不属于流程控制流语义。

改变节点位置不能自动创建新的流程关系。

### 10.3 保留策略

即使首期不实现完整布局编辑，也必须保留原始 DI 信息，防止序列化时丢失图形布局。

---

## 11. Canonical Projection

### 11.1 映射规则

| BPMN 原生对象 | Canonical 类型 |
|---|---|
| Process | Process |
| Task | Activity |
| Event | Event |
| Gateway | Gateway |
| SequenceFlow | ControlFlow |
| MessageFlow | Interaction |
| Participant | Participant |
| Lane | OrganizationalLane |
| DataObject | DataObject |
| SubProcess | SubProcess |

### 11.2 投影约束

- 保留 BPMN Native Element ID；
- 保留 Process Scope；
- 保留 Gateway 类型；
- 保留 Event Definition；
- 保留条件表达式；
- 保留 SequenceFlow 和 MessageFlow 的区别；
- 保留 BPMN DI 来源；
- 记录 Projection Rule Version。

### 11.3 语义覆盖

投影必须标记：

- EXACT；
- LOSSLESS；
- PARTIAL；
- ABSTRACTED；
- UNSUPPORTED；
- UNKNOWN。

不能将 BPMN 流程控制语义全部压缩为普通 Relationship。

---

## 12. BPMN Validator

### 12.1 结构验证

- Definitions 完整性；
- Process 完整性；
- 元素身份唯一；
- 引用存在；
- SequenceFlow 端点合法；
- MessageFlow 端点合法；
- Participant 引用有效；
- Lane 引用有效；
- Event Definition 合法；
- Gateway 结构合法。

### 12.2 语义验证

- 控制流可达性；
- 不可达节点；
- 无效分支；
- Gateway 汇合问题；
- 不可达结束事件；
- 潜在死锁；
- 条件不完整；
- 循环结构问题。

### 12.3 验证分级

- V0：XML 语法；
- V1：BPMN 结构；
- V2：流程语义；
- V3：有限行为分析；
- V4：形式化证明。

解析成功不等于流程正确。

有限 Token Flow 分析通过，也不能自动证明任意运行环境下的流程正确性。

---

## 13. BPMN Serializer

### 13.1 序列化职责

- Definitions 序列化；
- Process 序列化；
- FlowElement 序列化；
- Reference 重建；
- Extension 保留；
- BPMN DI 保留；
- Namespace 管理。

### 13.2 Round-trip

必须区分：

- 原始内容原样输出；
- 结构级重新序列化；
- 语义级重新序列化；
- 图形布局保留。

修改后必须重新解析输出文件并运行结构验证。

---

## 14. BPMN Diff 与影响分析

### 14.1 Diff 类型

- Process Added / Removed；
- Task Added / Removed / Modified；
- Event Changed；
- Gateway Changed；
- SequenceFlow Changed；
- MessageFlow Changed；
- Lane Changed；
- Participant Changed；
- Condition Changed；
- BPMN DI Changed。

### 14.2 语义影响

以下变化必须触发下游分析：

- SequenceFlow 端点变化；
- Gateway 类型变化；
- Event Definition 变化；
- Task 类型变化；
- Boundary Event 变化；
- SubProcess 结构变化；
- 条件表达式变化。

### 14.3 影响范围

Diff 结果应进入 MLT-MODEL-POC-17 定义的依赖图，为：

- Cross-Model Consistency；
- FSIR；
- Proof Obligation；
- Lean / SMT / TLA+；
- Prototype Mapping；

提供影响分析输入。

---

## 15. 工程实现结构

建议初期：

```text
crates/
  language-bpmn/
    src/
      adapter.rs
      descriptor.rs
      detection.rs

      xml/
        parser.rs
        namespace.rs
        metadata.rs
        references.rs
        extensions.rs

      native/
        definitions.rs
        process.rs
        collaboration.rs
        participant.rs
        lane.rs
        task.rs
        event.rs
        gateway.rs
        flow.rs
        data.rs
        subprocess.rs
        diagram.rs

      identity/
        resolver.rs
        mapping.rs

      control_flow/
        graph.rs
        builder.rs
        reachability.rs

      token_analysis/
        token.rs
        simulator.rs
        deadlock.rs
        termination.rs

      validation/
        structural.rs
        semantic.rs
        behavioral.rs

      projection/
        projector.rs
        rules.rs

      serialization/
        serializer.rs

      diff/
        structural.rs
        semantic.rs

      diagnostics.rs
      lib.rs

    tests/
      parser_tests.rs
      reference_tests.rs
      identity_tests.rs
      control_flow_tests.rs
      token_analysis_tests.rs
      projection_tests.rs
      serializer_tests.rs
      diff_tests.rs

    fixtures/
      valid/
      invalid/
      gateways/
      events/
      collaboration/
      extensions/
      diagram/
      large/
      regression/
```

---

## 16. 测试设计

### 16.1 Parser Tests

- 基础 Process；
- 多 Process；
- Collaboration；
- Participant；
- Lane；
- Task；
- Event；
- Gateway；
- SequenceFlow；
- MessageFlow；
- ExtensionElements；
- BPMN DI；
- 非法 XML；
- 未知 Namespace。

### 16.2 Control Flow Tests

- 简单顺序流程；
- Exclusive Gateway；
- Parallel Gateway；
- 循环流程；
- 多结束事件；
- 孤立节点；
- 无效 SequenceFlow；
- 不可达节点。

### 16.3 Token Analysis Tests

- 正常终止；
- 可达死锁；
- 并行分支汇合；
- 有限循环；
- 无限循环候选；
- 未判定条件；
- 不支持网关；
- 超出状态空间预算。

### 16.4 Identity Tests

- 重命名；
- XML ID 重建；
- Task 拆分；
- Task 合并；
- SequenceFlow 端点变化；
- 重复 ID；
- 多候选匹配。

### 16.5 Serializer Tests

- 原始内容保留；
- XML Namespace 正确；
- ID 引用完整；
- Extension 保留；
- BPMN DI 保留；
- 序列化后重新解析。

### 16.6 Golden Project

以 TaskFlow 为基础构建流程：

```text
Start
  |
Create Task
  |
Validate Task
  |
Exclusive Gateway
  |
  +---- Valid ----> Save Task ----> End
  |
  +---- Invalid --> Return Error -> End
```

验证：

- 控制流结构；
- Gateway 分支；
- 条件表达式；
- 可达性；
- 终止路径；
- 与 UML 类模型的关系映射。

此案例只作为测试模型，不代表已经运行或通过测试。

---

## 17. P0/P1/P2 实施优先级

### P0

- BPMN Descriptor；
- XML Namespace 识别；
- Definitions；
- Process；
- Task；
- Start / End Event；
- Exclusive Gateway；
- Parallel Gateway；
- SequenceFlow；
- Reference Resolver；
- Native Identity；
- Control Flow Graph；
- 基础结构验证；
- Canonical Projection；
- Golden Fixtures。

### P1

- Collaboration；
- Participant；
- Lane；
- MessageFlow；
- Intermediate Event；
- Boundary Event；
- SubProcess；
- Inclusive Gateway；
- BPMN DI；
- Token Flow；
- 基础可达性和死锁分析；
- Serializer；
- Semantic Diff。

### P2

- Event-Based Gateway；
- Complex Gateway；
- Choreography；
- Compensation；
- Transaction；
- 高级数据关联；
- 完整事件语义；
- 高级形式化分析。

---

## 18. 验收标准

### 18.1 原生解析

- BPMN 支持范围内文件可解析；
- Namespace 识别正确；
- Reference 解析完整；
- 原生 ID 稳定映射；
- 未知扩展可保留。

### 18.2 流程语义

- SequenceFlow 和 MessageFlow 严格区分；
- Gateway 类型完整保留；
- Control Flow Graph 正确；
- Token Flow 分析具有明确范围；
- UNKNOWN 不被误判为正确。

### 18.3 图形保留

- BPMN DI 可保留；
- 布局变化不改变流程语义；
- 序列化不会静默丢失图形信息。

### 18.4 工程质量

- Adapter Contract Tests 通过；
- Golden Fixtures 通过；
- XML 安全测试通过；
- 性能数据有真实证据；
- 所有不支持的语义均可诊断。

---

## 19. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-041 | BPMN 原生模型独立于 Canonical Projection |
| ADR-MODEL-IMPL-042 | BPMN Namespace URI 驱动版本识别 |
| ADR-MODEL-IMPL-043 | SequenceFlow 与 MessageFlow 独立建模 |
| ADR-MODEL-IMPL-044 | BPMN Control Flow Graph 独立于 XML 结构 |
| ADR-MODEL-IMPL-045 | BPMN Gateway 保留原生语义 |
| ADR-MODEL-IMPL-046 | BPMN DI 与流程语义分离 |
| ADR-MODEL-IMPL-047 | Token Flow 采用受限静态分析 |
| ADR-MODEL-IMPL-048 | 未支持的流程语义显式标记 |

以上为候选 ADR，正式登记前应核对 ADR 注册表。

---

## 20. 交付物

1. BPMN Native Model 类型体系；
2. BPMN XML Parser；
3. Namespace Resolver；
4. Reference Resolver；
5. BPMN Identity Resolver；
6. BPMN Structural Validator；
7. Control Flow Graph Builder；
8. Token Flow Analyzer；
9. BPMN Canonical Projector；
10. BPMN Serializer；
11. BPMN Diff；
12. Golden Fixtures；
13. 自动化测试报告；
14. 性能测试报告；
15. ADR 记录。

---

## 21. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-08《C4 Adapter 原生模型与架构关系解析引擎实现规范》**

重点包括：

- C4 原生对象体系；
- Structurizr DSL 解析；
- Software System、Container、Component、Code；
- Person 与 Software System；
- Architecture Relationship；
- Workspace 与 View；
- DSL 身份与内部身份映射；
- C4 Canonical Projection；
- 架构依赖图；
- C4 与 UML、ArchiMate 的关联基础。

C4 Adapter 应保持轻量架构描述语言的特点，不能将其强制扩展成完整 UML 元模型。

