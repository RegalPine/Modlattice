# MLT-MODEL-POC-03：UML Adapter PoC 技术方案

- **规范编号**：MLT-MODEL-POC-03
- **规范名称**：UML Adapter PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-POC-01、02
- **关联规范**：MLT-MODEL-03、04、05、06、07

---

## 1. PoC 目标

实现 Modlattice 首个 UML 建模语言适配器，验证 UML 原生模型的解析、语义提取、元素索引、模型映射和形式化准备能力。

本次 PoC 不追求完整实现 UML 2.5.1 全部元模型。

首期聚焦：

- Class Diagram。
- Class。
- Attribute。
- Operation。
- Parameter。
- Association。
- Generalization。
- Aggregation / Composition。
- Enumeration。
- State Machine。
- State。
- Transition。
- Trigger。
- Guard。
- Effect。

核心目标：

1. 识别 UML 模型来源及版本。
2. 解析 UML XMI。
3. 保留原始 XMI 内容。
4. 提取 UML 核心结构语义。
5. 建立稳定的 UML Element Identity。
6. 支持模型修订与元素追踪。
7. 建立 Canonical Semantic Projection。
8. 支持 UML 语义导出。
9. 为跨模型映射提供标准接口。
10. 为 Lean 形式化转换提供语义输入。

## 2. UML Adapter 架构

```text
              Native UML Model
                     |
                     v
               Format Detector
                     |
                     v
                Version Resolver
                     |
                     v
                  XMI Parser
                     |
                     v
              Native UML Model
                     |
          +----------+----------+
          |                     |
          v                     v
    Raw Content Store     Semantic Extractor
                                |
                                v
                       Canonical Projection
                                |
                    +-----------+-----------+
                    |           |           |
                    v           v           v
                 Indexing   Validation   Mapping
                    |           |           |
                    +-----------+-----------+
                                |
                                v
                         Model Repository
```

### 2.1 组件职责

| 组件 | 职责 |
|---|---|
| Format Detector | 识别 XMI/XML 格式 |
| Version Resolver | 识别 UML 和 XMI 版本 |
| XMI Parser | 解析 XML/XMI |
| Native Model Loader | 构建原生模型表示 |
| Semantic Extractor | 提取 UML 元素和关系 |
| Identity Resolver | 处理元素身份 |
| Projection Builder | 构建统一语义投影 |
| UML Validator | 执行 UML 结构验证 |
| UML Serializer | 导出原生表示 |
| Traceability Adapter | 保存元素来源信息 |

## 3. 技术选型

### 3.1 核心技术

| 技术 | 候选方案 | 用途 |
|---|---|---|
| Rust | Stable Rust | Adapter 实现 |
| XML | quick-xml | XML 解析 |
| XML DOM | roxmltree 或等效方案 | 只读树解析 |
| Serialization | Serde | 内部对象序列化 |
| Hash | SHA-256 | 内容完整性 |
| Storage | SQLite + 文件系统 | 模型存储 |
| Testing | Rust Test | 自动化测试 |

XML 解析库需要通过真实 UML XMI 样例评估。

不能仅根据能否读取 XML 判断工具是否适合 UML 解析。XMI 还涉及命名空间、引用、类型信息、嵌套元素和工具扩展。

### 3.2 输入格式

首期支持：

- UML XMI 2.x 常见表达。
- 明确声明版本的 UML XMI 样例。
- UML 模型工具导出的 XMI 文件。

需要区分：

- XMI 规范版本。
- UML 元模型版本。
- 工具导出格式版本。
- Modlattice Adapter 版本。

不能将它们合并为一个版本字段。

## 4. UML 原生模型表示

### 4.1 Native UML Model

```rust
pub struct NativeUmlModel {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub xmi_version: Option<String>,
    pub uml_version: Option<String>,
    pub exporter: Option<String>,
    pub elements: Vec<NativeUmlElement>,
    pub extensions: Vec<NativeExtension>,
}
```

原生模型表示必须保留：

- 原始 XMI 内容引用。
- 命名空间。
- 原生元素类型。
- 原生元素 ID。
- 工具扩展。
- 未支持元素。
- 来源位置。

不能只保存解析后得到的 Class 和 Association。

### 4.2 NativeUmlElement

```rust
pub struct NativeUmlElement {
    pub native_id: Option<String>,
    pub native_type: String,
    pub name: Option<String>,
    pub namespace: Option<String>,
    pub parent_native_id: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub references: Vec<NativeReference>,
}
```

`native_id` 可能不存在，也可能在不同修订间发生变化，因此不能直接等同于 Modlattice ElementId。

### 4.3 NativeReference

```rust
pub struct NativeReference {
    pub reference_kind: String,
    pub target_native_id: String,
    pub target_namespace: Option<String>,
}
```

解析引用时必须处理：

- 本地 ID 引用。
- 跨元素引用。
- 命名空间引用。
- 无法解析引用。
- 重复 ID。
- 外部资源引用。

无法解析的引用必须保留诊断信息。

## 5. Canonical UML Semantic Projection

### 5.1 设计目标

建立适合 Modlattice 查询、映射和验证的 UML 语义投影。

投影不是替代 UML 元模型，也不代表全部 UML 语义都能被统一表达。

### 5.2 UML Class

```rust
pub struct UmlClass {
    pub element_id: ElementId,
    pub name: String,
    pub is_abstract: bool,
    pub attributes: Vec<UmlAttribute>,
    pub operations: Vec<UmlOperation>,
    pub generalizations: Vec<ElementId>,
}
```

### 5.3 UML Attribute

```rust
pub struct UmlAttribute {
    pub element_id: ElementId,
    pub name: String,
    pub type_reference: Option<UmlTypeReference>,
    pub lower: Option<u64>,
    pub upper: Option<u64>,
    pub is_read_only: bool,
    pub default_value: Option<String>,
}
```

### 5.4 UML Operation

```rust
pub struct UmlOperation {
    pub element_id: ElementId,
    pub name: String,
    pub parameters: Vec<UmlParameter>,
}
```

### 5.5 UML Association

```rust
pub struct UmlAssociation {
    pub element_id: ElementId,
    pub name: Option<String>,
    pub ends: Vec<UmlAssociationEnd>,
}
```

### 5.6 UML Association End

```rust
pub struct UmlAssociationEnd {
    pub element_id: ElementId,
    pub type_reference: ElementId,
    pub lower: Option<u64>,
    pub upper: Option<u64>,
    pub aggregation: AggregationKind,
    pub navigable: Option<bool>,
}
```

`AggregationKind`：

- NONE
- SHARED
- COMPOSITE

不能仅根据 UML 图形连线样式推断聚合语义，必须从原生模型属性中提取。

### 5.7 UML State Machine

```rust
pub struct UmlStateMachine {
    pub element_id: ElementId,
    pub name: Option<String>,
    pub regions: Vec<UmlRegion>,
}
```

State：

```rust
pub struct UmlState {
    pub element_id: ElementId,
    pub name: String,
    pub kind: UmlStateKind,
    pub entry_action: Option<String>,
    pub exit_action: Option<String>,
}
```

Transition：

```rust
pub struct UmlTransition {
    pub element_id: ElementId,
    pub source: ElementId,
    pub target: ElementId,
    pub trigger: Option<String>,
    pub guard: Option<String>,
    pub effect: Option<String>,
}
```

State Machine 还需要处理：

- Initial Pseudostate。
- Final State。
- Choice。
- Junction。
- Fork。
- Join。
- Region。
- Submachine State。

首期可以将部分复杂元素标记为 PARTIAL 或 UNSUPPORTED，但不得静默忽略。

## 6. 元素身份与稳定性

### 6.1 身份策略

优先级：

1. 原生模型中稳定且唯一的元素 ID。
2. 已建立的历史身份映射。
3. 基于模型修订差异的匹配。
4. 基于类型、父级、结构特征的候选匹配。
5. 人工确认。

名称和结构位置只能作为辅助信息。

### 6.2 Identity Mapping

```rust
pub struct UmlElementIdentityMapping {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub native_id: Option<String>,
    pub element_id: ElementId,
    pub identity_method: IdentityMethod,
    pub confidence: IdentityConfidence,
}
```

IdentityMethod：

- NATIVE_ID
- HISTORICAL_MAPPING
- STRUCTURAL_MATCH
- HEURISTIC_MATCH
- MANUAL_ASSIGNMENT

Confidence：

- HIGH
- MEDIUM
- LOW
- UNKNOWN

### 6.3 身份变化测试

构造以下变化：

- 修改 Class 名称。
- 修改 Attribute 类型。
- 移动 Package。
- 删除元素。
- 复制元素。
- 重新导出 XMI。
- 导出工具更换。

验证 Modlattice 是否能够识别身份延续、身份变化和无法确定的情况。

不能为了追求自动匹配率而将错误匹配标记为确定身份。

## 7. UML 语义验证

### 7.1 结构验证

首期规则：

- 重复原生 ID 检查。
- 必要元素属性检查。
- 类型引用有效性检查。
- Association End 引用检查。
- Generalization 目标检查。
- State Transition 端点检查。
- Multiplicity 合法性检查。

### 7.2 语义验证

候选规则：

- 继承关系不得形成非法循环。
- 组合关系约束必须满足适用的元模型语义。
- State Transition 必须引用有效状态。
- 同一 State Machine 中的元素归属必须明确。
- 需要完整语义分析的约束应标记为 PARTIAL。

### 7.3 验证结果

- VALID
- INVALID
- PARTIAL
- UNSUPPORTED
- UNKNOWN

验证结果必须附带规则版本、元素来源和诊断信息。

## 8. XMI 导出与往返保真度

### 8.1 核心原则

原生内容优先保存。

如果 Adapter 无法完整重建输入文件，不能通过重新生成一个简化 XMI 并覆盖原文件的方式假装完成无损往返。

### 8.2 保真度维度

| 维度 | 说明 |
|---|---|
| Byte Fidelity | 字节级一致 |
| Syntactic Fidelity | XML/XMI 结构一致 |
| Structural Fidelity | UML 元素结构一致 |
| Semantic Fidelity | UML 语义一致 |
| Visual Fidelity | 图形布局一致 |

首期主要验证 Structural Fidelity 和 Semantic Fidelity。

### 8.3 导出模式

- ORIGINAL：返回原始文件。
- NORMALIZED：输出规范化表达。
- TRANSFORMED：输出经过模型修改的表达。
- PARTIAL：仅输出明确支持的子集。

每次导出必须记录模式和保真度声明。

## 9. UML 与 Lean 的形式化接口

### 9.1 转换范围

首期只处理具有明确数学语义的结构：

- Class。
- Attribute。
- Association。
- Multiplicity。
- Generalization。
- 简单 State Machine。
- 明确表达的不变量。

不要求将 UML 图形布局、注释和全部行为动作转换为 Lean。

### 9.2 形式化映射

示例：

UML：

```text
Project
  id: ProjectId

Task
  id: TaskId
  project: Project [1]
  title: String
```

形式化目标：

- 每个 Task 有且只有一个 Project 引用。
- Task 标题满足非空约束。
- Project 身份唯一。

Lean 目标示意：

```lean
structure Project where
  id : Nat

structure Task where
  id : Nat
  projectId : Nat
  title : String

def HasProject
    (projects : List Project)
    (task : Task) : Prop :=
  ∃ project ∈ projects,
    project.id = task.projectId

def ValidTask
    (projects : List Project)
    (task : Task) : Prop :=
  HasProject projects task ∧
  task.title ≠ ""
```

此示例只演示形式化目标。实际映射必须记录 UML Multiplicity、类型、约束和未覆盖语义。

### 9.3 Formalization Mapping

必须保存：

- UML Model ID。
- UML Revision ID。
- Metamodel Version。
- Adapter Version。
- UML Element IDs。
- 形式化定义。
- 属性映射。
- 未表达语义。
- 假设。
- 生成器版本。

Lean 证明成功不代表整个 UML 模型已经被证明正确。

## 10. Rust 模块设计

```text
crates/
  language-uml/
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
        class.rs
        association.rs
        state_machine.rs
      validator/
        mod.rs
        structural.rs
        semantic.rs
      serializer.rs
      diagnostics.rs
      formalization/
        mod.rs
        lean_mapping.rs
```

核心接口：

```rust
pub trait LanguageAdapter {
    fn detect(
        &self,
        input: &ModelInput,
    ) -> DetectionResult;

    fn parse(
        &self,
        input: &ModelInput,
    ) -> Result<NativeModel, AdapterError>;

    fn project(
        &self,
        model: &NativeModel,
    ) -> Result<SemanticProjection, AdapterError>;

    fn validate(
        &self,
        model: &NativeModel,
    ) -> ValidationReport;

    fn export(
        &self,
        model: &NativeModel,
        options: ExportOptions,
    ) -> Result<ModelOutput, AdapterError>;
}
```

此接口为 PoC 候选，需要与 MLT-MODEL-03 的统一 Adapter 契约对齐，避免形成第二套不兼容接口。

## 11. 实验数据集

TaskFlow UML 模型：

**Class Diagram**

- Project。
- Task。
- Project 与 Task 的关联。
- Task 状态属性。
- Task 标题属性。
- Task 与 Project 的 Multiplicity。

**State Machine**

- CREATED。
- IN_PROGRESS。
- COMPLETED。
- CANCELLED。

**Transitions**

- CREATED → IN_PROGRESS。
- IN_PROGRESS → COMPLETED。
- CREATED → CANCELLED。
- IN_PROGRESS → CANCELLED。

异常样例：

- 不存在的 Association End 类型。
- 重复元素 ID。
- 非法 Multiplicity。
- 缺失 Transition 目标。
- Generalization 循环。
- 不支持的扩展元素。

## 12. 自动化测试

### 12.1 解析测试

- [ ] 正确识别支持的 UML XMI。
- [ ] 正确提取 Class。
- [ ] 正确提取 Attribute。
- [ ] 正确提取 Association。
- [ ] 正确提取 Generalization。
- [ ] 正确提取 State Machine。
- [ ] 正确处理命名空间。
- [ ] 正确处理元素引用。
- [ ] 对不支持元素给出诊断。

### 12.2 身份测试

- [ ] 原生稳定 ID 可以映射到 ElementId。
- [ ] 修改名称不会自动创建错误的新身份。
- [ ] 无法确定身份时明确报告。
- [ ] 不同模型元素不会错误合并。

### 12.3 验证测试

- [ ] 能识别重复 ID。
- [ ] 能识别非法关系。
- [ ] 能识别非法 Multiplicity。
- [ ] 能识别 Generalization 循环。
- [ ] 能识别无效状态转换引用。

### 12.4 保真度测试

- [ ] 原始内容可完整保存。
- [ ] ORIGINAL 导出与原始内容一致。
- [ ] NORMALIZED 导出可重新解析。
- [ ] 已支持语义能够保持。
- [ ] 未支持扩展不会静默丢失。

### 12.5 形式化测试

- [ ] 能生成指定范围内的 Lean 定义。
- [ ] 定理绑定模型修订。
- [ ] 形式化映射记录语义缺口。
- [ ] 修改相关 UML 元素后能识别证明失效。
- [ ] Lean 失败状态能够正确分类。

## 13. 性能测试

测试规模：

- 100 个 UML 元素。
- 1,000 个 UML 元素。
- 10,000 个 UML 元素。

测量：

- XMI 解析耗时。
- 元素提取耗时。
- 身份映射耗时。
- 结构验证耗时。
- 投影构建耗时。
- 内存占用。
- 导出耗时。

记录真实执行环境和测试数据，不预设未经验证的性能指标。

## 14. PoC 交付物

1. UML Adapter Rust 实现。
2. XMI Parser。
3. Native UML Model。
4. Canonical UML Projection。
5. Element Identity Mapping。
6. UML Validator。
7. UML Exporter。
8. TaskFlow UML 样例。
9. Lean 形式化映射示例。
10. 自动化测试。
11. 保真度测试报告。
12. 性能报告。
13. PoC 技术结论。

## 15. 验收标准

PoC 通过必须满足：

- 能解析规定范围的 UML XMI。
- 能保存完整原始模型内容。
- 能提取规定范围的 UML 核心元素。
- 能建立稳定且可解释的元素身份映射。
- 能发现预设结构错误。
- 能输出语义投影。
- 能执行保真度测试。
- 能为明确范围的 UML 属性生成 Lean 形式化输入。
- 所有关键结论具有可重复执行的测试证据。

## 16. 架构决策候选

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-POC-009 | UML 原生内容与语义投影分离 |
| ADR-MODEL-POC-010 | XMI 作为首期 UML 交换格式候选 |
| ADR-MODEL-POC-011 | 原生 ID 不直接等同于 Modlattice ElementId |
| ADR-MODEL-POC-012 | 未知 UML 元素必须保留来源信息 |
| ADR-MODEL-POC-013 | UML 形式化映射独立于 UML Adapter |
| ADR-MODEL-POC-014 | UML 往返保真度必须分维度评价 |

以上决策均须以实际样例和测试结果确认。

---

**本规范结论：**

UML Adapter 的核心不是将 XMI 转换成一组 Rust Struct，而是建立能够保留原生模型语义、支持版本演化、可追踪、可验证并可向形式化系统提供可靠语义输入的语言适配层。

只有完成原生内容保留、身份管理、语义提取和保真度验证，UML 才能成为 Modlattice 可信的正式模型资产。