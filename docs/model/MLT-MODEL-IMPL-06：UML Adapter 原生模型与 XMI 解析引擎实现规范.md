# MLT-MODEL-IMPL-06：UML Adapter 原生模型与 XMI 解析引擎实现规范

- **文档编号**：MLT-MODEL-IMPL-06
- **文档名称**：UML Adapter 原生模型与 XMI 解析引擎实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～05

---

## 1. 建设目标

### 1.1 核心目标

实现 Modlattice 首个完整的 UML 原生语言 Adapter 基础能力。

重点包括：

1. UML 原生元模型对象体系；
2. XMI 输入检测和解析；
3. UML 元模型版本识别；
4. 原生元素身份管理；
5. UML 原生语义保留；
6. Canonical Projection；
7. UML 模型结构验证；
8. XMI 序列化；
9. UML 模型差异分析；
10. Adapter 测试与证据管理。

### 1.2 首期支持范围

| UML 能力 | 首期优先级 |
|---|---|
| Model / Package | P0 |
| Class / Interface | P0 |
| Property / Attribute | P0 |
| Operation / Parameter | P0 |
| Enumeration | P0 |
| Association | P0 |
| Generalization | P0 |
| Dependency | P1 |
| Component | P1 |
| Port / Connector | P1 |
| State Machine | P1 |
| Activity | P2 |
| Use Case | P2 |
| Deployment | P2 |
| Interaction / Sequence | P2 |
| Profile / Stereotype | P1 |

首期 P0 只代表受控子集，不代表 UML 完整标准实现。

### 1.3 非目标

本规范不负责：

- UML 全部图形布局编辑器；
- 完整 UML 行为执行引擎；
- 完整 OCL 求解器；
- SysML 元模型实现；
- UML 到 BPMN 的语义转换；
- 全部 UML Profile 的通用语义解释。

---

## 2. UML Adapter 总体架构

### 2.1 模块结构

```text
modlattice-language-uml
    |
    +-- uml-descriptor
    |
    +-- uml-xmi-detection
    |
    +-- uml-xmi-parser
    |
    +-- uml-native-model
    |
    +-- uml-metamodel
    |
    +-- uml-identity
    |
    +-- uml-validator
    |
    +-- uml-projector
    |
    +-- uml-serializer
    |
    +-- uml-diff
    |
    +-- uml-fixtures
```

以上为逻辑模块划分，初期可合并为一个 Cargo Crate，避免过早拆分。

### 2.2 数据流

```text
XMI File / Content
        |
        v
Input Detection
        |
        v
XMI Version Detection
        |
        v
UML Metamodel Resolution
        |
        v
XML Parsing
        |
        v
Native UML Model
        |
        +------> Native Validation
        |
        +------> Identity Resolution
        |
        v
Canonical Projection
        |
        v
Projection Validation
        |
        v
Model Repository
```

原始 XMI 内容必须独立保留，不能只保存解析后的对象。

---

## 3. UML 元模型版本治理

### 3.1 版本维度

必须独立记录：

- UML Specification Version；
- XMI Specification Version；
- UML Metamodel Version；
- Tool Exporter Version；
- Adapter Version；
- Projection Rule Version。

不得将 XMI 版本与 UML 版本视为同一版本。

### 3.2 版本识别

识别信息来源包括：

- XML Namespace；
- XMI Namespace；
- UML Namespace；
- Model Metadata；
- Exporter Metadata；
- 工具特定扩展。

### 3.3 版本解析结果

建议状态：

- EXACT_MATCH；
- COMPATIBLE；
- PARTIAL_COMPATIBLE；
- UNKNOWN_VERSION；
- UNSUPPORTED_VERSION；
- CONFLICTED_VERSION。

无法确认版本时不得默认使用最新元模型。

### 3.4 元模型注册

每个元模型版本应具有独立注册记录：

- MetamodelId；
- SpecificationVersion；
- Namespace；
- SchemaReference；
- SupportedFeatures；
- CompatibilityRules；
- ValidationRules。

历史 Revision 必须保留其原始元模型版本引用。

---

## 4. UML Native Model 对象体系

### 4.1 根对象

建议定义：

```rust
pub struct UmlModel {
    pub identity: NativeElementIdentity,
    pub name: Option<String>,
    pub packages: Vec<UmlPackage>,
    pub elements: Vec<UmlElement>,
    pub extensions: Vec<UmlExtension>,
    pub metadata: UmlModelMetadata,
}
```

### 4.2 UML Element

首期使用强类型枚举：

```rust
pub enum UmlElement {
    Class(UmlClass),
    Interface(UmlInterface),
    Enumeration(UmlEnumeration),
    DataType(UmlDataType),
    PrimitiveType(UmlPrimitiveType),
    Association(UmlAssociation),
    Generalization(UmlGeneralization),
    Dependency(UmlDependency),
    Component(UmlComponent),
    StateMachine(UmlStateMachine),
}
```

未知类型必须进入 UnknownElement 或保留原生 XML 片段，不能直接丢弃。

### 4.3 Class

UmlClass 至少包括：

- ElementIdentity；
- Name；
- Visibility；
- IsAbstract；
- IsActive；
- Attributes；
- Operations；
- Generalizations；
- Realizations；
- Stereotypes；
- TaggedValues；
- Extensions。

### 4.4 Attribute / Property

UmlProperty 至少包括：

- Property Identity；
- Name；
- Type Reference；
- Visibility；
- Multiplicity；
- Default Value；
- IsReadOnly；
- IsDerived；
- IsStatic；
- Aggregation；
- Stereotypes。

Multiplicity 应使用明确类型表示，不应使用简单字符串。

### 4.5 Operation / Parameter

UmlOperation 包括：

- Operation Identity；
- Name；
- Visibility；
- Parameters；
- Return Type；
- IsAbstract；
- IsStatic；
- IsQuery；
- Constraints。

UmlParameter 必须保留方向：

- IN；
- OUT；
- INOUT；
- RETURN。

### 4.6 Association

UmlAssociation 必须保留：

- 关联身份；
- Member Ends；
- End Types；
- Multiplicity；
- Navigability；
- Aggregation；
- Association Class；
- Qualifier。

不得简单转换成无方向的两个类之间的普通关系。

### 4.7 Generalization

必须保留：

- Specific Class；
- General Class；
- Generalization Set；
- IsDisjoint；
- IsCovering。

### 4.8 State Machine

建议保留：

- Region；
- Vertex；
- State；
- FinalState；
- Pseudostate；
- Transition；
- Trigger；
- Guard；
- Effect；
- State Invariant。

首期可先支持结构解析，复杂行为语义后续独立实现。

---

## 5. XMI 解析引擎

### 5.1 解析职责

XMI Parser 负责：

1. XML 安全解析；
2. Namespace 处理；
3. XMI 元素识别；
4. UML 类型识别；
5. 原生 ID 提取；
6. 引用关系提取；
7. Extension 保留；
8. Source Location 记录；
9. 结构化诊断输出。

### 5.2 解析阶段

```text
Stage 1: Input Validation
Stage 2: XML Namespace Analysis
Stage 3: XMI Metadata Extraction
Stage 4: UML Element Extraction
Stage 5: Reference Resolution
Stage 6: Native Object Construction
Stage 7: Identity Resolution
Stage 8: Native Validation
Stage 9: Canonical Projection
```

每个阶段必须有明确的输入、输出和失败状态。

### 5.3 解析策略

建议优先采用事件驱动 XML 解析，避免超大 XMI 文件一次性加载到内存。

候选技术：

- quick-xml；
- roxmltree；
- serde；
- 自定义 Namespace Resolver。

具体选型应通过实际样例和内存测试确认。

### 5.4 Namespace

不能假设 UML、XMI 命名空间前缀固定。

例如：

```xml
<uml:Model
    xmlns:uml="http://www.omg.org/spec/UML/..."
    xmlns:xmi="http://www.omg.org/spec/XMI/...">
</uml:Model>
```

解析时必须根据 Namespace URI 判断语义，而不是只匹配 `uml` 或 `xmi` 前缀。

### 5.5 XMI Reference

必须支持：

- 同文档引用；
- 前向引用；
- 后向引用；
- 多元素引用；
- 无效引用诊断；
- 循环引用检测。

引用解析应与对象构造分离，避免 XML 出现顺序影响模型完整性。

### 5.6 未知元素

遇到未知元素时：

1. 保留原始片段；
2. 记录 Namespace；
3. 记录父节点；
4. 记录 Source Location；
5. 标记 UNSUPPORTED；
6. 提供扩展 Adapter 或后续处理入口。

不得静默忽略未知内容。

---

## 6. UML 身份管理

### 6.1 原生身份

优先使用 XMI ID。

但 XMI ID 可能被工具重新生成，不能直接将其作为 Modlattice 内部永久身份。

### 6.2 身份映射

使用 IMPL-04 定义的 Identity Mapping：

```text
XMI ID
  |
  v
NativeElementId
  |
  v
ProjectionElementId
```

### 6.3 缺少 XMI ID

处理顺序：

1. 查询历史 Identity Mapping；
2. 比较父子结构；
3. 比较元素类型；
4. 比较属性和关系；
5. 计算结构指纹；
6. 生成候选匹配；
7. 必要时人工裁决。

名称相同不能作为自动确认身份的唯一条件。

### 6.4 重复 XMI ID

同一模型内出现重复 XMI ID：

- 生成 IDENTITY_CONFLICT；
- 标记冲突元素；
- 禁止静默覆盖；
- 允许继续进行受限诊断；
- 对依赖该身份的映射和验证设置阻断条件。

---

## 7. UML 原生语义保留

### 7.1 原生模型与投影分离

必须保持：

```text
Original XMI
    |
    v
UML Native Model
    |
    v
Canonical Projection
```

Canonical Projection 不是 UML Native Model 的替代品。

### 7.2 保留内容

- Namespace；
- XMI ID；
- UML ID；
- Profile；
- Stereotype；
- TaggedValue；
- Extension；
- Diagram Information；
- Constraints；
- Comments；
- Unknown Elements；
- Tool-specific Metadata。

### 7.3 Profile

Profile 是 UML 扩展机制，不能将其全部转换为普通标签。

必须保留：

- Profile Identity；
- Stereotype Definition；
- Metaclass Extension；
- TaggedValue；
- Profile Reference；
- Profile Version。

无法解释的 Profile 语义必须标记为 UNKNOWN 或 UNSUPPORTED。

### 7.4 OCL

首期保留 OCL 表达式原文和关联位置。

后续建立独立的 OCL Parser、Type Checker 和 Solver 接口。

不得因为成功提取 OCL 字符串就宣称约束已得到验证。

---

## 8. Canonical Projection

### 8.1 首期映射

| UML 原生对象 | Canonical 类型 |
|---|---|
| Class | Entity |
| Interface | Interface |
| Property | Attribute |
| Operation | Operation |
| Parameter | Parameter |
| Enumeration | Enumeration |
| Association | Relationship |
| Generalization | Generalization |
| State | State |
| Transition | Transition |
| Component | Component |

### 8.2 Projection 规则

每条规则必须记录：

- RuleId；
- RuleVersion；
- Source Native Type；
- Target Canonical Type；
- Mapping Logic；
- Semantic Coverage；
- Unsupported Cases。

### 8.3 关系映射

UML Association 不能简单映射为普通有向边。

必须保留：

- 两端身份；
- Multiplicity；
- Navigability；
- Aggregation；
- Composition；
- Association Class；
- Qualifier。

### 8.4 Projection 完整性

Projection 必须能够反向追踪：

- 原生元素；
- 原生关系；
- 原始 Revision；
- Adapter Version；
- Projection Rule Version。

---

## 9. UML 模型验证

### 9.1 结构验证

首期验证：

- Model 根对象有效；
- 元素身份唯一；
- 引用目标存在；
- Type Reference 有效；
- Association End 合法；
- Generalization 关系有效；
- Multiplicity 合法；
- 包层级有效。

### 9.2 语义验证

首期候选：

- Generalization Cycle；
- Invalid Association；
- Invalid Multiplicity；
- Duplicate Identity；
- Unresolved Reference；
- Invalid Type Reference；
- Unsupported Profile Semantics。

### 9.3 验证等级

沿用 MLT-MODEL 的验证分级：

- V0 Syntax；
- V1 Structural；
- V2 Semantic；
- V3 Behavioral；
- V4 Formal Proof。

UML Adapter 解析成功最多只能说明解析阶段成功，不能自动提升为 V2 或 V4。

### 9.4 诊断输出

每个问题必须记录：

- DiagnosticId；
- ErrorCode；
- Severity；
- Element Identity；
- Source Location；
- Explanation；
- Recovery Hint。

---

## 10. XMI Serializer

### 10.1 序列化职责

支持：

- 原始内容原样返回；
- Native Model 修改后序列化；
- Namespace 管理；
- ID 引用生成；
- Extension 保留；
- 序列化诊断。

### 10.2 保真度

必须记录：

- BYTE_EXACT；
- SYNTACTIC；
- STRUCTURAL；
- SEMANTIC；
- VISUAL。

### 10.3 关键约束

- 不得将 Canonical Projection 直接当作完整 UML 模型输出；
- 未知扩展不能静默删除；
- XMI ID 变化必须记录；
- 无法保证语义等价时必须降低保真度；
- 序列化输出必须重新解析和验证。

---

## 11. UML Diff

### 11.1 Diff 类型

- Element Added；
- Element Removed；
- Element Modified；
- Element Renamed；
- Relationship Changed；
- Multiplicity Changed；
- Type Changed；
- Profile Changed；
- Extension Changed。

### 11.2 身份驱动 Diff

Diff 必须优先使用 NativeElementId 和 Identity Mapping。

不得只通过名称比较两个模型。

### 11.3 语义影响

例如：

```text
Class A
  |
  | Association 1..*
  |
Class B
```

修改为：

```text
Class A
  |
  | Association 0..1
  |
Class B
```

必须识别 Multiplicity 变化，并将其作为下游模型一致性、FSIR 和证明影响分析的输入。

---

## 12. 工程实现结构

建议初期：

```text
crates/
  language-uml/
    src/
      adapter.rs
      descriptor.rs
      detection.rs
      xmi/
        parser.rs
        namespace.rs
        reference.rs
        metadata.rs
      native/
        model.rs
        element.rs
        class.rs
        property.rs
        operation.rs
        association.rs
        generalization.rs
        state_machine.rs
        extension.rs
      identity/
        resolver.rs
        mapping.rs
      metamodel/
        registry.rs
        version.rs
      validation/
        structural.rs
        semantic.rs
      projection/
        projector.rs
        rules.rs
      serialization/
        serializer.rs
      diff/
        structural_diff.rs
        semantic_diff.rs
      diagnostics.rs
      lib.rs

    tests/
      parser_tests.rs
      identity_tests.rs
      projection_tests.rs
      validation_tests.rs
      serializer_tests.rs
      diff_tests.rs

    fixtures/
      valid/
      invalid/
      extensions/
      large/
      regression/
```

具体 Crate 是否继续拆分，依据模块耦合和实际构建复杂度决定。

---

## 13. 测试设计

### 13.1 Parser Tests

- 合法 XMI；
- Namespace 前缀变化；
- 多 Namespace；
- 前向引用；
- 循环引用；
- 缺失 ID；
- 重复 ID；
- 未知 UML 元素；
- 未知 Profile；
- 损坏 XML。

### 13.2 Native Model Tests

- Class；
- Interface；
- Property；
- Operation；
- Parameter；
- Enumeration；
- Association；
- Generalization；
- State Machine。

### 13.3 Identity Tests

- 重命名保持身份；
- XMI ID 重建；
- 元素移动；
- 结构变化；
- 多候选匹配；
- 拆分和合并；
- 冲突检测。

### 13.4 Projection Tests

- Native Element 追踪；
- 一对多映射；
- 多对一映射；
- Relationship 语义保留；
- Profile 保留；
- Projection Rule Version 关联。

### 13.5 Serializer Tests

- 原始内容保留；
- 修改后序列化；
- 重新解析；
- 未知扩展保留；
- Namespace 正确；
- ID 引用完整。

### 13.6 Performance Tests

至少测试：

- 100 Elements；
- 1,000 Elements；
- 10,000 Elements；
- 大量 Relationship；
- 深层 Package；
- 大量 Profile 和 Extension。

性能结论必须记录实际硬件、输入规模、执行环境和测量方法。

---

## 14. P0/P1/P2 实施优先级

### P0

- UML Descriptor；
- XMI Namespace 识别；
- XMI Parser；
- Model / Package；
- Class / Interface；
- Property；
- Operation；
- Association；
- Generalization；
- Native Identity；
- 基础 Structural Validation；
- Canonical Projection；
- Source Location；
- Golden Fixtures。

### P1

- Profile / Stereotype；
- State Machine；
- XMI Serializer；
- Semantic Diff；
- Identity Migration；
- 高级元模型版本兼容；
- Round-trip Tests。

### P2

- Activity；
- Sequence；
- Use Case；
- Deployment；
- OCL；
- UML Diagram Layout；
- 高级语义分析；
- 复杂 Profile 解释。

---

## 15. 验收标准

### 15.1 解析能力

- 支持范围内 XMI 可解析；
- Namespace 前缀变化不影响识别；
- 引用解析准确；
- 未知元素保留；
- 解析失败有结构化诊断。

### 15.2 语义保留

- 原生对象结构完整；
- UML 关系语义保留；
- Profile 和 Extension 不被静默丢弃；
- Native Model 与 Projection 分离。

### 15.3 身份管理

- XMI ID 与 NativeElementId 分离；
- 重命名不改变内部身份；
- 原生 ID 重建可检测；
- 冲突能够阻断自动确认。

### 15.4 工程质量

- Contract Tests 通过；
- Golden Fixtures 通过；
- Parser 和 Serializer 测试通过；
- Diff 测试通过；
- 性能数据有真实证据。

---

## 16. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-033 | UML Native Model 独立于 Canonical Projection |
| ADR-MODEL-IMPL-034 | UML 采用 Namespace URI 识别机制 |
| ADR-MODEL-IMPL-035 | UML 内部身份与 XMI ID 分离 |
| ADR-MODEL-IMPL-036 | UML 引用解析与对象构造分离 |
| ADR-MODEL-IMPL-037 | UML 未知元素采用保留式处理 |
| ADR-MODEL-IMPL-038 | UML Profile 和 Stereotype 独立保留 |
| ADR-MODEL-IMPL-039 | UML Projection 规则版本化 |
| ADR-MODEL-IMPL-040 | UML Round-trip 保真度分级 |

以上为候选 ADR，正式登记前应检查 ADR 注册表。

---

## 17. 交付物

1. UML Native Model 类型体系；
2. XMI Parser；
3. Namespace Resolver；
4. XMI Reference Resolver；
5. UML Metamodel Registry；
6. UML Identity Resolver；
7. UML Structural Validator；
8. UML Canonical Projector；
9. UML Serializer；
10. UML Diff；
11. Golden Fixtures；
12. 自动化测试报告；
13. 性能测试报告；
14. ADR 记录。

---

## 18. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-07《BPMN Adapter 原生模型与流程语义解析引擎实现规范》**

重点包括：

- BPMN 2.0 原生对象体系；
- XML 与 Namespace 解析；
- Process、Participant、Lane；
- Task、Event、Gateway；
- SequenceFlow 与 MessageFlow；
- BPMN DI；
- Token Flow 语义；
- 流程可达性与死锁分析；
- BPMN Canonical Projection；
- 流程语义验证。

BPMN 的实现不能简单复用 UML 的关系处理方式。它必须以流程控制流和 Token 语义为核心。

