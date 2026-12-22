# MLT-MODEL-03：建模语言适配器与原生语义保留架构

- **规范编号**：MLT-MODEL-03
- **规范名称**：建模语言适配器与原生语义保留架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01、MLT-MODEL-02

---

## 1. 建设目标

建立统一的建模语言适配体系，使 Modlattice 能够接入不同建模语言及其原生工具，同时保留原始模型的结构、语义、约束和版本信息。

本规范需要解决：

1. 不同建模语言如何统一接入。
2. 如何解析原生模型并建立可查询的语义索引。
3. 如何避免统一模型内核破坏原生语言语义。
4. 如何处理不同标准版本和扩展机制。
5. 如何识别解析不完整、语义丢失和格式转换风险。
6. 如何为跨模型映射及形式化验证提供可靠输入。

核心原则：

**统一适配接口，不统一消除语言差异；统一管理模型资产，不统一替代原生模型。**

## 2. 架构定位

语言适配器位于统一模型内核与外部建模语言之间。

### 2.1 逻辑架构

```text
                 Modlattice Platform
                         |
               Unified Model Kernel
                         |
                Language Adapter API
                         |
        +----------------+----------------+
        |                |                |
    UML Adapter     BPMN Adapter     SysML Adapter
        |                |                |
   Native UML       Native BPMN       Native SysML

        +----------------+----------------+
        |                                 |
 ArchiMate Adapter                    C4 Adapter
        |                                 |
 Native ArchiMate                   Native C4
```

语言适配器负责：

- 原生格式识别。
- 原生模型解析。
- 元模型加载。
- 类型与关系解析。
- 原生语义提取。
- 结构及语义验证。
- 语义投影。
- 序列化与导出。
- 解析保真度报告。

语言适配器不负责：

- 定义统一模型资产身份。
- 管理全局模型版本。
- 决定跨语言语义等价性。
- 自动裁决业务需求冲突。
- 宣布形式化证明成立。
- 直接执行项目代码生成。

## 3. 核心设计原则

### 3.1 Native Model First

原生模型是对应建模语言语义的主要来源。

Modlattice 的 Canonical Semantic Projection 是查询、关联和分析使用的语义投影，不是原生模型的替代品。

### 3.2 Semantic Preservation

适配器不得静默删除无法识别或无法表达的元素、属性、关系和约束。

任何不完整解析都必须产生明确的保真度状态和诊断信息。

### 3.3 Version Explicit

每个模型必须明确记录：

- Language Identity
- Standard Version
- Metamodel Version
- Adapter Version
- Source Format Version

上述版本不能混为一谈。

### 3.4 Loss-Aware Transformation

任何可能造成语义损失的转换，都必须能够报告损失位置、影响范围及其原因。

### 3.5 Traceable Extraction

从原生模型提取的每项语义，都应能够追溯至原始模型元素或原始内容位置。

## 4. 适配器核心对象

### 4.1 LanguageAdapter

统一语言适配器接口。

```rust
pub trait LanguageAdapter: Send + Sync {
    fn descriptor(&self) -> AdapterDescriptor;

    fn detect(
        &self,
        source: &ModelSource,
    ) -> DetectionResult;

    fn parse(
        &self,
        source: &ModelSource,
        context: &AdapterContext,
    ) -> Result<ParsedModel, AdapterError>;

    fn extract_semantics(
        &self,
        parsed: &ParsedModel,
        context: &AdapterContext,
    ) -> Result<SemanticProjection, AdapterError>;

    fn validate(
        &self,
        parsed: &ParsedModel,
        context: &AdapterContext,
    ) -> Result<AdapterValidationReport, AdapterError>;

    fn serialize(
        &self,
        parsed: &ParsedModel,
        options: &SerializationOptions,
    ) -> Result<SerializedModel, AdapterError>;
}
```

该接口定义统一能力边界。

具体 Adapter 可以提供额外的语言专属接口，但不得破坏统一生命周期和结果契约。

### 4.2 AdapterDescriptor

描述适配器身份及能力。

```rust
pub struct AdapterDescriptor {
    pub adapter_id: AdapterId,
    pub language_id: LanguageId,
    pub adapter_version: Version,
    pub supported_standard_versions: Vec<VersionRange>,
    pub supported_formats: Vec<FormatDescriptor>,
    pub capabilities: Vec<AdapterCapability>,
    pub maturity: AdapterMaturity,
}
```

适配器成熟度：

- EXPERIMENTAL
- PREVIEW
- STABLE
- DEPRECATED

成熟度表示适配器自身的产品状态，不代表解析结果的保真度。

### 4.3 AdapterContext

```rust
pub struct AdapterContext {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub language_id: LanguageId,
    pub standard_version: Version,
    pub metamodel_version: Version,
    pub adapter_version: Version,
    pub strict_mode: bool,
    pub extension_policy: ExtensionPolicy,
}
```

适配器必须使用明确版本上下文，不得默认使用未经记录的最新版元模型。

## 5. 原生模型与统一语义投影

### 5.1 双表示体系

Modlattice 应同时保留两种表示：

**Native Representation**

- 原始模型内容。
- 原生 AST 或等价解析结构。
- 原生元素类型。
- 原生关系。
- 原生约束。
- 原生扩展。
- 原始位置和来源信息。

**Canonical Semantic Projection**

- 统一元素引用。
- 统一关系索引。
- 可查询的语义属性。
- 跨模型关联。
- 语义提取结果。
- 来源追踪信息。

二者之间通过 Element Mapping 和 Provenance 关联。

### 5.2 表示关系

```text
Native Model
     |
     v
Native Parser
     |
     v
Native AST
     |
     +--------------------+
     |                    |
     v                    v
Native Validation   Semantic Extraction
                          |
                          v
                 Canonical Projection
                          |
                          v
                 Model Integration
                          |
                          v
                 Formal Semantics
```

Canonical Projection 不能反向推断出原生模型中未被保留的语义。

### 5.3 解析结果

```rust
pub struct ParsedModel {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub language_id: LanguageId,
    pub native_representation: NativeRepresentationRef,
    pub element_index: ElementIndex,
    pub relationship_index: RelationshipIndex,
    pub diagnostics: Vec<ParseDiagnostic>,
    pub fidelity_report: FidelityReport,
}
```

Native Representation 可以存储在独立文件或对象存储中，不要求所有语言都转换成同一种 AST 数据结构。

## 6. 适配生命周期

统一生命周期：

```text
Source Acquisition
       |
       v
Format Detection
       |
       v
Version Resolution
       |
       v
Native Parsing
       |
       v
Native Structure Validation
       |
       v
Semantic Extraction
       |
       v
Canonical Projection
       |
       v
Cross-Model Integration
       |
       v
Formal Verification
       |
       v
Serialization / Export
```

### 6.1 各阶段职责

| 阶段 | 职责 |
|---|---|
| Detection | 识别语言及文件格式 |
| Version Resolution | 解析标准及元模型版本 |
| Parsing | 生成原生解析结构 |
| Structural Validation | 检查原生结构完整性 |
| Semantic Extraction | 提取语言专属语义 |
| Projection | 生成统一查询投影 |
| Integration | 建立跨模型关系 |
| Formalization | 为形式化语义转换提供输入 |
| Serialization | 输出原生格式 |
| Export | 导出模型或交换格式 |

阶段执行结果应形成可追踪的处理记录。

任何阶段失败，都不得伪装成完整成功。

## 7. 语言专属适配规范

### 7.1 UML Adapter

主要支持：

- Class Diagram
- Object Diagram
- Component Diagram
- Sequence Diagram
- Activity Diagram
- State Machine Diagram
- Use Case Diagram
- Deployment Diagram

关键语义：

- Class、Property、Operation。
- Association、Aggregation、Composition。
- Generalization、Dependency、Realization。
- Message、Lifeline、Interaction。
- State、Transition、Guard、Action。
- Activity、Control Flow、Object Flow。

扩展要求：

1. 保留 UML 原生元素类型。
2. 支持模型元素之间的稳定引用。
3. 识别 UML Profile 和 Stereotype。
4. 保留 Tagged Value。
5. 支持 OCL 约束关联。
6. 不将图形布局信息误认为完整模型语义。

OCL 约束必须区分语法解析、约束执行和形式化证明，不能将三者视为同一能力。

### 7.2 BPMN Adapter

重点支持 BPMN 2.0 相关模型结构。

主要元素：

- Process
- Task
- Event
- Gateway
- Sequence Flow
- Message Flow
- Participant
- Lane
- Data Object
- Sub Process

关键语义：

- Token Flow。
- Gateway 分支与汇聚。
- Message Interaction。
- Event Trigger。
- Boundary Event。
- Compensation。
- Sub Process。
- Data Association。

适配器必须保留：

1. Flow Node 类型。
2. Sequence Flow 和 Message Flow 的区别。
3. Event 类型及触发定义。
4. Gateway 类型和条件表达式。
5. Process 与 Collaboration 的关系。
6. Execution-relevant 属性。

不能将 BPMN 图形简化为普通有向图后，就宣称完整保留 BPMN 行为语义。

### 7.3 SysML Adapter

SysML 必须明确区分不同版本体系。

重点覆盖：

- SysML v1 系列。
- SysML v2 系列。

主要语义：

- Requirement。
- Block Definition。
- Internal Block。
- Activity。
- State Machine。
- Sequence。
- Interface。
- Constraint。
- Parametric。
- Verification Case。

SysML v1 与 v2 不应被视为仅有文件格式差异的两个版本。

适配器需要维护独立的元模型定义和语义提取规则。

SysML v2 的文本化和 API 化模型能力应纳入后续适配设计。

### 7.4 ArchiMate Adapter

重点支持 ArchiMate 原生概念体系。

主要层次：

- Strategy
- Motivation
- Business
- Application
- Technology
- Physical
- Implementation & Migration

主要概念：

- Element
- Relationship
- Layer
- Aspect
- View
- Viewpoint

关键约束：

1. 保留元素所属层次。
2. 保留关系原生类型。
3. 保留关系方向。
4. 维护合法关系约束。
5. 区分模型视图与底层模型元素。
6. 保留跨层关系的原生语义。

不能将所有关系统一映射成普通 Dependency。

### 7.5 C4 Adapter

C4 主要支持软件架构抽象层次：

- System Context
- Container
- Component
- Code

同时支持：

- Deployment View。
- Dynamic View。
- Person。
- Software System。
- Relationship。
- Boundary。

C4 的适配策略应保持轻量。

不能强制将 C4 的全部元素转换成 UML Class 或 UML Component。

C4 的抽象层次是重要语义，必须保留。

## 8. 解析保真度与语义损失管理

### 8.1 Fidelity 状态

| 状态 | 含义 |
|---|---|
| EXACT | 在声明范围内精确保留 |
| LOSSLESS_WITH_EXTENSIONS | 已知语义无损，扩展内容被保留 |
| PARTIAL | 仅支持部分结构或语义 |
| LOSSY | 已发生明确语义损失 |
| UNSUPPORTED | 无法处理 |
| UNKNOWN | 当前无法判断保真度 |

EXACT 必须说明其适用范围，不能代表所有外部工具行为及所有语义均已完整保留。

### 8.2 诊断类型

- UNKNOWN_ELEMENT
- UNKNOWN_ATTRIBUTE
- UNSUPPORTED_RELATIONSHIP
- UNRESOLVED_REFERENCE
- UNSUPPORTED_CONSTRAINT
- SEMANTIC_EXTRACTION_GAP
- SERIALIZATION_LOSS
- VERSION_MISMATCH
- EXTENSION_NOT_RECOGNIZED

### 8.3 未知元素处理

未知元素默认采用保留策略：

1. 保存原生内容。
2. 记录未知元素类型。
3. 记录源位置。
4. 尽可能保留相关属性和子结构。
5. 标记语义提取不完整。
6. 阻止未经授权的有损导出。

禁止静默忽略未知元素。

## 9. Round-trip Fidelity

Round-trip 指：

```text
Native Source
      |
      v
    Parse
      |
      v
  Internal Representation
      |
      v
   Serialize
      |
      v
  Exported Source
```

必须区分：

- Byte-level Fidelity：字节级完全一致。
- Syntactic Fidelity：语法结构等价。
- Structural Fidelity：模型结构等价。
- Semantic Fidelity：相关语义等价。
- Visual Fidelity：图形布局及展示接近。

不同语言和格式不一定支持所有保真度等级。

首期不要求所有格式实现字节级往返一致，但必须明确声明实际支持等级。

对于未经修改的原生模型，可优先采用原始内容保留策略，避免无意义的重新序列化。

## 10. 稳定身份与来源追踪

每个解析元素应关联：

- Element ID
- Model ID
- Revision ID
- Native Element ID
- Native Type
- Source Location
- Adapter Version
- Extraction Provenance

身份映射原则：

1. 优先使用原生稳定 ID。
2. 不使用元素名称作为唯一身份。
3. 不将文件位置作为长期稳定身份。
4. 对缺少稳定 ID 的语言采用显式身份映射策略。
5. 无法可靠识别元素连续性时标记 IDENTITY_UNCERTAIN。

模型修订之间的元素对应关系应通过独立的 Identity Mapping 机制管理。

## 11. 适配器能力注册

Adapter 必须声明可支持的能力。

建议能力：

- FORMAT_DETECTION
- NATIVE_PARSING
- NATIVE_SERIALIZATION
- SEMANTIC_EXTRACTION
- STRUCTURAL_VALIDATION
- SEMANTIC_VALIDATION
- EXTENSION_PRESERVATION
- ROUND_TRIP
- FORMAL_SEMANTIC_EXPORT

每项能力需要包含：

- 支持的语言版本。
- 支持的元模型版本。
- 适配器版本。
- 功能成熟度。
- 已知限制。
- 测试覆盖范围。

能力声明只代表功能实现情况，不代表当前模型已经成功完成该能力对应的处理。

适配器注册应接入既有 Capability Registry，但语言适配器本身与业务 Capability 仍然保持不同的领域身份。

## 12. Rust 工程结构建议

```text
crates/
  model-kernel/
  metamodel/
  language/
  language-api/

  language-uml/
  language-bpmn/
  language-sysml/
  language-archimate/
  language-c4/

  model-parser/
  semantic-extraction/
  semantic-projection/
  model-integration/

  model-fidelity/
  model-diagnostics/
  model-traceability/
  formal-semantics/
```

建议统一接口：

```rust
pub trait SemanticExtractor {
    fn extract(
        &self,
        model: &ParsedModel,
        context: &ExtractionContext,
    ) -> Result<SemanticProjection, ExtractionError>;
}

pub trait NativeSerializer {
    fn serialize(
        &self,
        model: &ParsedModel,
        options: &SerializationOptions,
    ) -> Result<SerializedModel, SerializationError>;
}

pub trait FidelityAnalyzer {
    fn analyze(
        &self,
        source: &ModelSource,
        parsed: &ParsedModel,
    ) -> FidelityReport;
}
```

以上为建议接口，具体 crate 拆分及第三方解析库选型必须通过 PoC 确定。

## 13. 形式化验证接口

语言适配器是形式化验证的数据来源之一，不是证明后端。

适配器需要向 Formal Semantics Interface 提供：

- 原生模型版本。
- 元模型版本。
- 原生元素引用。
- 提取出的语义定义。
- 约束及表达式。
- 提取范围。
- 未支持语义。
- 语义来源及追踪关系。

形式化处理链：

```text
Native Model
     |
     v
Semantic Extraction
     |
     v
Formalization Mapping
     |
     v
Formal Representation
     |
     v
Proof Obligation
     |
     v
Lean / SMT / TLA+ / Model Checker
     |
     v
Proof Result + Evidence
```

必须明确：

1. 解析成功不等于语义完整。
2. 语义提取成功不等于形式化完整。
3. 形式化表达成功不等于命题成立。
4. Lean 类型检查通过只证明对应形式化命题，不自动证明原生模型的全部语义。
5. 形式化映射的假设、遗漏和适用范围必须进入证明证据。

如果适配器无法完整表达某个原生约束，必须产生 FORMALIZATION_GAP，不能将其静默忽略。

## 14. 实施优先级

### P0：适配框架和最小闭环

- LanguageAdapter API。
- Adapter Registry。
- 版本识别和元模型绑定。
- Native Representation。
- Canonical Semantic Projection。
- 元素身份与来源追踪。
- Fidelity Report。
- UML 最小子集。
- BPMN 最小子集。
- C4 最小子集。

目标：验证统一适配架构，而非一次性实现全部语言标准。

### P1：语言语义深化

- UML OCL。
- BPMN 行为语义。
- SysML v1/v2 适配。
- ArchiMate 完整关系语义。
- C4 动态及部署视图。
- 扩展机制。
- Round-trip 增强。
- 形式化语义导出。

### P2：生态扩展

- 外部建模工具连接器。
- 多格式交换。
- 模型差异分析。
- 语言版本迁移。
- 高级语义转换。
- 大规模模型增量解析。

## 15. PoC 验证计划

| PoC | 验证目标 | 通过条件 |
|---|---|---|
| POC-ML-01 | UML 解析 | 关键元素、关系和来源可追踪 |
| POC-ML-02 | BPMN 解析 | Flow Node 与流程关系语义保留 |
| POC-ML-03 | C4 解析 | 抽象层次和关系语义保留 |
| POC-ML-04 | 未知扩展 | 未知内容不被静默丢弃 |
| POC-ML-05 | Round-trip | 声明范围内达到预定保真度 |
| POC-ML-06 | 跨语言提取 | 不同语言可通过统一接口查询 |
| POC-ML-07 | 形式化接口 | 语义提取结果可追踪至原生元素 |

PoC 通过必须提供实际测试数据、执行日志、测试报告和问题记录。

## 16. 验收标准

- [ ] 五种建模语言具有独立 Adapter 边界。
- [ ] 标准版本与 Adapter 版本独立管理。
- [ ] Native Representation 与 Canonical Projection 分离。
- [ ] 未知元素和扩展内容具有保留策略。
- [ ] 解析诊断和保真度可查询。
- [ ] 元素身份能够追溯至原生内容。
- [ ] 原生关系不会被错误地统一降级。
- [ ] 序列化能够报告语义损失。
- [ ] 适配器能够向形式化验证提供带来源的语义信息。
- [ ] 不能将语义提取成功直接标记为 PROVED。

## 17. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-006 | 每种建模语言拥有独立 Adapter |
| ADR-MODEL-007 | Native Representation 是原生语义保留基础 |
| ADR-MODEL-008 | Canonical Projection 不替代原生模型 |
| ADR-MODEL-009 | 标准版本、元模型版本和 Adapter 版本分离 |
| ADR-MODEL-010 | 语义损失必须显式报告 |
| ADR-MODEL-011 | 形式化语义提取必须保留原生来源追踪 |

上述决策作为本规范设计基线，具体实现仍需通过 PoC 验证。

---

**本规范结论：**

Modlattice 应建立以原生语义为中心的多语言适配体系。统一内核提供身份、版本、索引、关联和验证基础设施；语言适配器负责原生解析及语义提取；形式化验证体系负责将明确范围内的语义转换为可检查的数学命题。

任何统一化都不能以静默丢失原生语义为代价。