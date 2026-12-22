# MLT-MODEL-POC-04：BPMN Adapter PoC 技术方案

- **规范编号**：MLT-MODEL-POC-04
- **规范名称**：BPMN Adapter PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-POC-01、02
- **关联规范**：MLT-MODEL-03、04、05、07

---

## 1. PoC 目标

实现 Modlattice 首个 BPMN 2.0 建模语言适配器，验证 BPMN 原生模型的解析、结构提取、流程语义分析、模型验证和语义投影能力。

核心目标：

1. 解析 BPMN 2.0 XML。
2. 识别 BPMN Definitions、Process、Collaboration 等顶层结构。
3. 提取 FlowNode、SequenceFlow 和 Participant。
4. 识别 Task、Event、Gateway、SubProcess。
5. 保留 BPMN 原生属性和扩展信息。
6. 构建可查询的流程图。
7. 执行基础结构和语义验证。
8. 实现基础 Token Flow 分析。
9. 识别部分不可达节点和潜在死锁。
10. 为跨模型行为映射和形式化验证提供输入。

本次 PoC 不实现完整 BPMN 执行引擎，不将静态模型分析冒充为真实流程执行。

## 2. 支持范围

### 2.1 首期支持元素

| 分类 | BPMN 元素 | 优先级 |
|---|---|---|
| 顶层 | Definitions | P0 |
| 顶层 | Process | P0 |
| 顶层 | Collaboration | P1 |
| 参与者 | Participant | P1 |
| 参与者 | Lane / LaneSet | P0 |
| 活动 | Task | P0 |
| 活动 | UserTask | P0 |
| 活动 | ServiceTask | P1 |
| 活动 | ScriptTask | P2 |
| 活动 | SubProcess | P1 |
| 事件 | StartEvent | P0 |
| 事件 | EndEvent | P0 |
| 事件 | IntermediateCatchEvent | P1 |
| 事件 | IntermediateThrowEvent | P1 |
| 网关 | ExclusiveGateway | P0 |
| 网关 | ParallelGateway | P0 |
| 网关 | InclusiveGateway | P1 |
| 流程关系 | SequenceFlow | P0 |
| 流程关系 | MessageFlow | P1 |
| 数据 | DataObject | P1 |
| 数据 | DataStoreReference | P2 |
| 扩展 | ExtensionElements | P0 |

P0 聚焦可构建和分析的基础流程。

### 2.2 暂不实现

- 完整 BPMN 引擎执行。
- 完整 DMN 决策执行。
- BPMN 图形布局编辑器。
- 所有事件定义及补偿语义。
- 全部厂商扩展的业务解释。
- 完整 BPEL 转换。

不支持的语义必须保留原生表达，并给出明确诊断。

## 3. 总体架构

```text
             BPMN 2.0 XML
                    |
                    v
              Format Detector
                    |
                    v
              Version Resolver
                    |
                    v
                 XML Parser
                    |
                    v
              Native BPMN Model
                    |
          +---------+----------+
          |                    |
          v                    v
     Raw Content Store    Semantic Extractor
                               |
                               v
                       Canonical Projection
                               |
                  +------------+------------+
                  |            |            |
                  v            v            v
              Flow Graph   Validator    Token Analyzer
                  |            |            |
                  +------------+------------+
                               |
                               v
                        Model Repository
                               |
                               v
                      Cross-Model Mapping
```

### 3.1 组件职责

| 组件 | 职责 |
|---|---|
| Format Detector | 识别 BPMN XML |
| Version Resolver | 识别 BPMN 版本和命名空间 |
| XML Parser | 解析 XML 结构 |
| Native Model Loader | 建立原生 BPMN 表示 |
| Semantic Extractor | 提取 BPMN 元素 |
| Flow Graph Builder | 构建流程有向图 |
| BPMN Validator | 执行结构和语义检查 |
| Token Analyzer | 分析基础 Token Flow |
| Projection Builder | 构建统一语义投影 |
| BPMN Serializer | 导出 BPMN 模型 |

## 4. BPMN 原生模型

### 4.1 NativeBpmnModel

```rust
pub struct NativeBpmnModel {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub bpmn_version: Option<String>,
    pub definitions_id: Option<String>,
    pub target_namespace: Option<String>,
    pub processes: Vec<NativeProcess>,
    pub collaborations: Vec<NativeCollaboration>,
    pub extensions: Vec<NativeExtension>,
}
```

必须保存：

- 原始 XML 内容引用。
- XML 命名空间。
- BPMN 元素 ID。
- 元素类型。
- 原始属性。
- 元素之间的引用。
- 扩展元素。
- DI 图形信息。
- 来源位置。

BPMN DI 与流程语义分开管理。图形布局变化不应被误判为流程行为变化。

### 4.2 NativeProcess

```rust
pub struct NativeProcess {
    pub native_id: String,
    pub name: Option<String>,
    pub is_executable: Option<bool>,
    pub flow_elements: Vec<NativeFlowElement>,
    pub lanes: Vec<NativeLane>,
}
```

`isExecutable` 只能说明 BPMN 模型的可执行性声明，不能证明模型已具备真实运行条件。

### 4.3 NativeFlowElement

```rust
pub struct NativeFlowElement {
    pub native_id: String,
    pub native_type: String,
    pub name: Option<String>,
    pub incoming: Vec<String>,
    pub outgoing: Vec<String>,
    pub properties: Vec<NativeProperty>,
    pub extension_elements: Vec<NativeExtension>,
}
```

### 4.4 SequenceFlow

```rust
pub struct NativeSequenceFlow {
    pub native_id: String,
    pub source_ref: String,
    pub target_ref: String,
    pub name: Option<String>,
    pub condition_expression: Option<String>,
}
```

必须检查 sourceRef 和 targetRef 是否指向合法的流程节点。

### 4.5 Gateway

```rust
pub enum GatewayKind {
    Exclusive,
    Parallel,
    Inclusive,
    EventBased,
    Complex,
    Unknown(String),
}
```

Gateway 的类型和行为不能仅通过入度、出度推断，必须保留 BPMN 原生类型。

## 5. Canonical BPMN Semantic Projection

### 5.1 设计原则

Canonical Projection 负责提供统一的流程结构查询接口。

它不取代 BPMN 原生语义，也不强迫所有 BPMN 元素映射成通用 Task。

### 5.2 Process

```rust
pub struct BpmnProcess {
    pub element_id: ElementId,
    pub name: Option<String>,
    pub is_executable: Option<bool>,
    pub nodes: Vec<ElementId>,
    pub flows: Vec<ElementId>,
}
```

### 5.3 FlowNode

```rust
pub struct BpmnFlowNode {
    pub element_id: ElementId,
    pub node_kind: BpmnNodeKind,
    pub name: Option<String>,
    pub incoming: Vec<ElementId>,
    pub outgoing: Vec<ElementId>,
}
```

### 5.4 SequenceFlow

```rust
pub struct BpmnSequenceFlow {
    pub element_id: ElementId,
    pub source: ElementId,
    pub target: ElementId,
    pub condition: Option<BpmnExpression>,
}
```

### 5.5 Participant

```rust
pub struct BpmnParticipant {
    pub element_id: ElementId,
    pub name: Option<String>,
    pub process_reference: Option<ElementId>,
}
```

Participant、Process 和 Lane 必须分别建模：

- Participant 表达 Collaboration 中的参与方。
- Process 表达流程定义。
- Lane 表达流程内部的职责划分。

不能将三者合并成一个 Actor 对象。

## 6. 流程图构建

### 6.1 Graph Model

构建有向图：

\[
G=(V,E)
\]

其中：

- \(V\)：FlowNode 集合。
- \(E\)：SequenceFlow 集合。

边的方向由 SequenceFlow 的 sourceRef 和 targetRef 决定。

### 6.2 Graph Index

```rust
pub struct BpmnFlowGraph {
    pub nodes: HashMap<ElementId, BpmnFlowNode>,
    pub edges: HashMap<ElementId, BpmnSequenceFlow>,
    pub incoming_index: HashMap<ElementId, Vec<ElementId>>,
    pub outgoing_index: HashMap<ElementId, Vec<ElementId>>,
}
```

构建时必须检查：

- 节点身份唯一。
- 边身份唯一。
- source 节点存在。
- target 节点存在。
- 节点和边属于正确的 Process。
- 引用关系双向一致性。

### 6.3 图结构分析

首期支持：

- 节点入度和出度。
- 可达性分析。
- 连通性分析。
- StartEvent 和 EndEvent 检查。
- 孤立节点识别。
- 不可达节点识别。
- 环路识别。

环路不自动等于错误。BPMN 允许合法循环，必须结合节点和流程语义判断。

## 7. BPMN Gateway 语义

### 7.1 Exclusive Gateway

语义：

- 多条条件路径中选择适用路径。
- 默认流需要单独处理。
- 条件表达式的求值依赖表达式语言及运行上下文。

PoC 验证：

- Gateway 类型正确提取。
- 条件表达式保留。
- 默认流引用有效。
- 多个输出分支具有可追踪的条件信息。

不能仅因为有多个输出分支就断言运行时一定选择某一条路径。

### 7.2 Parallel Gateway

语义：

- 分支并行分发。
- 汇聚时需要满足相应同步语义。

PoC 验证：

- 并行分支识别。
- 汇聚节点识别。
- 基础同步结构分析。
- 不完整分支结构诊断。

### 7.3 Inclusive Gateway

语义：

- 一个或多个符合条件的分支可以被选择。
- 汇聚行为需要考虑实际激活分支。

该类型涉及更复杂的 Token 同步条件，首期可完成结构识别和受限场景分析，不应宣称支持完整执行语义。

### 7.4 Event-Based Gateway

首期识别原生类型及事件关联关系。

事件竞争和运行时选择机制作为 P1/P2 研究范围。

## 8. Token Flow 分析

### 8.1 目标

验证 BPMN 模型能否被转换为基础 Token Flow 分析对象。

本次 PoC 的 Token Analyzer 是静态分析组件，不是 BPMN 执行引擎。

### 8.2 基础 Token 模型

定义：

- Token：流程执行位置的抽象标记。
- Transition：Token 迁移规则。
- Gateway Rule：网关特定的迁移规则。
- Marking：当前 Token 分布。

基础状态：

\[
M:V\rightarrow \mathbb{N}
\]

表示每个节点当前 Token 数量。

### 8.3 分析范围

P0：

- StartEvent 初始 Token 抽象。
- 普通 Task 顺序迁移。
- EndEvent 终止状态。
- Exclusive Gateway 分支选择抽象。
- Parallel Gateway 分发与汇聚抽象。

P1：

- Inclusive Gateway。
- Boundary Event。
- Intermediate Event。
- SubProcess。

### 8.4 结果分类

- TERMINATION_REACHABLE
- DEADLOCK_DETECTED
- POTENTIAL_DEADLOCK
- NON_TERMINATING_PATH
- UNKNOWN
- UNSUPPORTED_SEMANTICS

必须区分：

- 结构上不可达。
- Token 分析发现的死锁。
- 由于抽象或未建模语义导致的未知。
- 真实引擎执行中的运行故障。

静态分析不能直接证明真实运行环境一定不会死锁。

## 9. BPMN 验证体系

### 9.1 结构验证

- 元素 ID 唯一。
- SequenceFlow 引用有效。
- FlowNode 引用一致。
- Process 内部引用边界正确。
- Lane 引用有效。
- Participant 引用有效。

### 9.2 语义验证

- StartEvent 和 EndEvent 结构检查。
- Gateway 分支结构检查。
- 默认流引用检查。
- 条件表达式存在性检查。
- SubProcess 引用检查。
- 不支持事件类型诊断。

### 9.3 行为验证

- 基础可达性。
- 基础终止性分析。
- 受限 Token Flow 分析。
- 特定结构的死锁检测。
- 并行分支同步分析。

验证报告：

```rust
pub struct BpmnValidationReport {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub findings: Vec<BpmnFinding>,
    pub coverage: BpmnAnalysisCoverage,
}
```

每个 Finding 必须包含：

- 规则 ID。
- 严重程度。
- 相关元素 ID。
- 问题说明。
- 修复建议。
- 分析覆盖范围。

## 10. BPMN 身份与版本管理

优先使用原生 BPMN ID 关联 Modlattice ElementId。

如果元素缺失稳定 ID：

- 使用历史身份映射。
- 尝试结构差异匹配。
- 记录匹配置信度。
- 无法确定时要求人工裁决。

不能将 XML 节点路径、元素名称或数组位置当作永久身份。

BPMN 模型版本、BPMN 规范版本、XMI/XML 格式版本、Adapter 版本必须独立记录。

## 11. XML 安全与扩展处理

输入文件视为不可信数据。

必须测试：

- XML 外部实体攻击防护。
- 实体扩展限制。
- 超大 XML 文件。
- 深层嵌套。
- 超长属性。
- 重复 ID。
- 循环引用。
- 无效命名空间。
- 非法字符。
- 恶意扩展元素。

解析器应限制：

- 文件大小。
- 最大嵌套深度。
- 元素数量。
- 属性长度。
- 解析时间。

未知扩展应保留原始内容，但不能自动执行扩展中的脚本或表达式。

## 12. 导入与导出

### 12.1 导入流程

```text
BPMN XML
   |
   v
Format Detection
   |
   v
Version Resolution
   |
   v
XML Parsing
   |
   v
Native Model Construction
   |
   v
Reference Resolution
   |
   v
Semantic Extraction
   |
   v
Graph Construction
   |
   v
Validation
   |
   v
Repository Persistence
```

### 12.2 导出模式

- ORIGINAL：原始 XML。
- NORMALIZED：规范化 BPMN 表达。
- TRANSFORMED：修改后的 BPMN 表达。
- PARTIAL：明确声明支持范围的部分导出。

BPMN DI 图形布局必须单独验证，不得以流程语义保真替代视觉保真。

## 13. 跨模型映射准备

首期重点建立 BPMN 与 UML State Machine 的映射准备能力。

候选映射：

| BPMN | UML State Machine |
|---|---|
| Task | State / DoActivity 候选 |
| StartEvent | Initial Pseudostate 候选 |
| EndEvent | Final State 候选 |
| SequenceFlow | Transition 候选 |
| Condition Expression | Guard 候选 |
| Event Definition | Trigger 候选 |
| SubProcess | Composite State 候选 |

上述对应关系并非普遍等价。

必须考虑：

- BPMN Token 并行语义。
- UML State Machine 正交 Region。
- 事件触发差异。
- Gateway 分支和同步语义。
- SubProcess 生命周期。
- 数据和消息交互。

无法保持行为语义的映射应标记为 PARTIAL 或 LOSSY。

## 14. Rust 模块设计

```text
crates/
  language-bpmn/
    src/
      lib.rs
      detector.rs
      version.rs
      parser.rs
      native_model.rs
      native_element.rs
      identity.rs
      projection/
        mod.rs
        process.rs
        flow_node.rs
        sequence_flow.rs
        gateway.rs
        event.rs
        participant.rs
      graph/
        mod.rs
        builder.rs
        traversal.rs
        reachability.rs
      analyzer/
        mod.rs
        token_flow.rs
        deadlock.rs
        termination.rs
      validator/
        mod.rs
        structural.rs
        semantic.rs
        behavioral.rs
      serializer.rs
      diagnostics.rs
```

核心模块应保持职责分离：

- Parser 不负责业务语义判断。
- Projection Builder 不负责持久化。
- Validator 不修改原始模型。
- Token Analyzer 不负责真实流程执行。
- Serializer 不得静默删除未知元素。

## 15. 实验数据集

建立 TaskFlow BPMN 示例：

```text
Start
  |
  v
Create Project
  |
  v
Create Task
  |
  v
Validate Task
  |
  v
Exclusive Gateway
  |
  +---- Valid ----> Save Task ----> End
  |
  +---- Invalid --> Reject Task --> End
```

并行示例：

```text
Start
  |
  v
Parallel Gateway
  |
  +---- Notify User ----+
  |                     |
  +---- Update Audit ---+
                        |
                        v
                 Parallel Gateway
                        |
                        v
                       End
```

异常样例：

- 缺失 StartEvent。
- 缺失 EndEvent。
- SequenceFlow 指向不存在的节点。
- Gateway 默认流无效。
- 非法 Lane 引用。
- 不可达节点。
- 无法完成同步的并行结构。
- 未支持的事件定义。

## 16. 自动化测试

### 16.1 解析测试

- [ ] 解析 BPMN Definitions。
- [ ] 解析 Process。
- [ ] 解析 Task。
- [ ] 解析 StartEvent 和 EndEvent。
- [ ] 解析 SequenceFlow。
- [ ] 解析 Exclusive Gateway。
- [ ] 解析 Parallel Gateway。
- [ ] 解析 Lane。
- [ ] 解析 ExtensionElements。
- [ ] 保留未知元素。

### 16.2 图结构测试

- [ ] 构建正确的有向图。
- [ ] 正确构建入度和出度索引。
- [ ] 检查无效引用。
- [ ] 检测孤立节点。
- [ ] 检测不可达节点。
- [ ] 识别合法循环。

### 16.3 Token Flow 测试

- [ ] 普通顺序流程。
- [ ] Exclusive Gateway 分支。
- [ ] Parallel Gateway 分发。
- [ ] Parallel Gateway 汇聚。
- [ ] 可达终止状态。
- [ ] 特定死锁结构。
- [ ] 不支持语义返回 UNKNOWN 或 UNSUPPORTED。

### 16.4 安全测试

- [ ] 外部实体攻击。
- [ ] 超大文件。
- [ ] 深层嵌套。
- [ ] 重复 ID。
- [ ] 循环引用。
- [ ] 恶意扩展内容。

## 17. 性能测试

测试规模：

- 100 个流程节点。
- 1,000 个流程节点。
- 10,000 个流程节点。

测量：

- XML 解析耗时。
- 语义提取耗时。
- 图构建耗时。
- 可达性分析耗时。
- Token 分析耗时。
- 内存占用。
- 导入和导出耗时。

测试报告应记录运行环境、输入文件大小、节点数、边数、分析覆盖范围及重复实验结果。

## 18. PoC 交付物

1. BPMN Adapter Rust 实现。
2. BPMN XML Parser。
3. Native BPMN Model。
4. Canonical BPMN Projection。
5. Flow Graph Builder。
6. BPMN Validator。
7. Token Flow Analyzer。
8. 基础死锁和可达性分析。
9. TaskFlow BPMN 样例。
10. 异常和安全测试集。
11. 自动化测试报告。
12. 性能测试报告。
13. PoC 结论和限制清单。

## 19. 验收标准

必须满足：

- 能解析规定范围的 BPMN 2.0 XML。
- 能保留原始 BPMN 内容及扩展信息。
- 能提取核心流程元素。
- 能正确构建 SequenceFlow 图。
- 能验证基础结构和引用约束。
- 能执行限定范围的可达性分析。
- 能执行限定范围的 Token Flow 分析。
- 能识别分析能力边界并输出 UNKNOWN 或 UNSUPPORTED。
- 能提供 UML State Machine 映射所需的语义信息。
- 所有结论具备可重复的实验和测试证据。

## 20. 架构决策候选

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-POC-015 | BPMN 2.0 XML 作为首期交换格式 |
| ADR-MODEL-POC-016 | BPMN 原生语义与流程图投影分离 |
| ADR-MODEL-POC-017 | BPMN DI 与流程语义分离管理 |
| ADR-MODEL-POC-018 | Token Analyzer 与流程执行引擎分离 |
| ADR-MODEL-POC-019 | Gateway 必须保留原生类型和分支语义 |
| ADR-MODEL-POC-020 | 行为分析必须声明覆盖范围和抽象假设 |

以上决策均为候选，待 PoC 实验确认。

---

**本规范结论：**

BPMN Adapter 不应只是 XML 转换器，而应是具备流程结构理解、语义保留和行为分析能力的建模语言适配器。

尤其需要严格区分流程图结构检查、Token Flow 静态分析和真实流程引擎执行。三者具有不同的语义范围和证据等级，不能互相替代。