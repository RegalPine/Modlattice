

# MLT-MODEL-02 统一模型内核与多元元模型体系架构

- **项目：** Modlattice
- **文档编号：** MLT-MODEL-02
- **版本：** 1.0
- **状态：** 架构设计基线
- **所属系列：** Multi-Model Integration & Formal Verification
- **前置文档：** MLT-MODEL-01、MLT-IMPL-04、MLT-IMPL-05、MLT-ARCH-003、MLT-ARCH-004、MLT-ARCH-011

---

## 1. 设计目标

本规范定义 Modlattice 统一模型内核（Unified Model Kernel）及多元元模型体系（Multi-Metamodel Architecture）。

需要解决的核心问题：

1. UML、BPMN、SysML、ArchiMate、C4 如何使用统一资产体系？
2. 不同建模语言的元模型如何独立管理？
3. 如何在不损失原生语义的前提下建立统一模型元素身份？
4. 如何管理跨语言模型关系？
5. 如何建立可供形式化验证使用的语义接口？
6. 如何支持不同元模型版本的并存、演进和兼容性检查？

本规范的核心决策是：

**统一模型资产生命周期，统一元模型管理基础设施，保留原生建模语言的类型系统、关系语义和行为语义。**

不建立一个试图取代 UML、BPMN、SysML、ArchiMate 和 C4 的通用元模型。

## 2. 核心架构决策

### ADR-MODEL-001：统一资产与原生元模型分离

采用两层模型体系：

- Unified Model Asset：统一资产管理。
- Native Language Model：各语言的原生模型表达。

统一资产层不负责定义全部建模语言的语义。

### ADR-MODEL-002：元模型独立注册

每种建模语言拥有独立的 Metamodel Definition、Metamodel Version 和 Metamodel Schema。

元模型必须能够独立加载、解析、验证和版本管理。

### ADR-MODEL-003：统一元素身份

所有可追踪模型元素必须具有稳定的 Element Identity。

统一身份不替代原生语言的元素类型。

### ADR-MODEL-004：跨模型关系独立管理

跨模型关联由 Model Relationship 管理，不将其强行塞入任意一种原生语言的关系体系。

### ADR-MODEL-005：形式化语义独立于模型存储

Formal Property、Proof Obligation 和 Proof Evidence 属于独立的形式化资产。

它们通过稳定身份和 Revision 关联模型，而不成为模型内容的隐式附属字段。

---

## 3. 总体架构

```text
┌───────────────────────────────────────────────┐
│                Model Asset Layer               │
│                                               │
│ Model / Element / Revision / Version / Baseline│
├───────────────────────────────────────────────┤
│               Metamodel Registry               │
│                                               │
│ Metamodel Definition / Version / Schema       │
├───────────────────────────────────────────────┤
│              Native Language Layer             │
│                                               │
│ UML | BPMN | SysML | ArchiMate | C4            │
├───────────────────────────────────────────────┤
│              Model Integration Layer           │
│                                               │
│ Relationship / Mapping / Traceability          │
├───────────────────────────────────────────────┤
│             Semantic Query Layer                │
│                                               │
│ Type Query / Relation Query / Constraint Query  │
├───────────────────────────────────────────────┤
│           Formal Semantics Interface            │
│                                               │
│ Property / Invariant / Obligation / Evidence    │
└───────────────────────────────────────────────┘
```

该架构分为六个逻辑层，但不要求实现为六个独立服务。

首期采用模块化单体和统一领域内核。

## 4. Unified Model Asset

### 4.1 定义

Unified Model Asset 是 Modlattice 中所有模型资产共享的生命周期管理对象。

它只表达模型资产的通用身份和管理信息，不试图表达具体建模语言的完整语义。

### 4.2 结构

```text
ModelAsset
├── Identity
│   └── ModelId
├── LanguageReference
│   ├── LanguageId
│   └── LanguageVersion
├── MetamodelReference
│   ├── MetamodelId
│   └── MetamodelVersion
├── Metadata
├── NativeContentReference
├── ElementIndex
├── Revision
├── Version
├── BaselineReference
├── SourceReference
└── Lifecycle
```

### 4.3 核心属性

| 属性 | 类型 | 说明 |
|---|---|---|
| model_id | ModelId | 稳定资产身份 |
| language_id | LanguageId | 建模语言 |
| language_version | Version | 语言版本 |
| metamodel_id | MetamodelId | 元模型身份 |
| metamodel_version | Version | 元模型版本 |
| current_revision_id | RevisionId | 当前修订 |
| content_digest | ContentDigest | 内容摘要 |
| lifecycle | ModelLifecycle | 资产生命周期 |
| created_at | DateTime | 创建时间 |
| updated_at | DateTime | 更新时间 |

### 4.4 原生内容管理

模型原生内容必须由对应语言适配器管理。

例如：

- UML 使用其原生元素和关系结构。
- BPMN 使用其流程、节点、流转关系和事件语义。
- SysML 使用需求、结构、行为及参数模型。
- ArchiMate 使用其元素、关系、视点和层次体系。
- C4 使用系统、容器、组件等架构表达。

原生内容可以采用 XML、JSON 或其他适当表达格式。

Modlattice 内部可以建立规范化表示，但必须能够明确关联原始内容和解析结果。

## 5. Native Metamodel Registry

### 5.1 目标

Metamodel Registry 是所有建模语言元模型定义的权威管理入口。

负责：

- 元模型注册。
- 元模型版本管理。
- 元模型依赖解析。
- 元模型查询。
- 元模型兼容性声明。
- 元模型生命周期管理。
- 元模型与适配器关联。

### 5.2 Metamodel Definition

建议定义：

```text
MetamodelDefinition
├── MetamodelIdentity
├── LanguageIdentity
├── Version
├── Namespace
├── ElementTypeDefinitions
├── RelationshipDefinitions
├── ConstraintDefinitions
├── SemanticDefinitions
├── ExtensionDefinitions
├── DependencyDefinitions
└── CompatibilityDeclaration
```

### 5.3 元模型版本

元模型版本必须与模型资产版本分离。

例如：

```text
ModelAsset Version: 1.2.0
Metamodel Version: 2.0
Adapter Version: 1.4.0
```

三者分别表达：

- Model Asset Version：模型资产的正式版本。
- Metamodel Version：模型遵循的元模型版本。
- Adapter Version：解析和处理该模型的适配器版本。

适配器升级不能自动改变模型所遵循的元模型版本。

### 5.4 元模型依赖

一个元模型可以引用其他元模型或共享语义定义。

例如，某种建模扩展可能依赖基础类型定义。

必须记录：

- Dependency ID。
- Dependency Version。
- Version Constraint。
- Dependency Kind。
- Resolution Status。

不允许依赖不明确的最新版元模型。

### 5.5 元模型生命周期

建议：

- DRAFT
- REGISTERED
- ACTIVE
- DEPRECATED
- DISABLED

ACTIVE 表示允许新模型使用，不代表所有旧版本都必须升级。

---

## 6. Model Element Kernel

### 6.1 定义

Model Element 是原生模型中的可识别建模对象。

统一内核为其提供身份、类型引用、来源和追踪能力。

### 6.2 结构

```text
ModelElement
├── ElementIdentity
├── ModelIdentity
├── NativeTypeReference
├── NativeContentReference
├── ParentReference
├── SourceLocation
├── RevisionReference
└── Metadata
```

### 6.3 Element Identity

建议字段：

| 字段 | 说明 |
|---|---|
| element_id | 全局稳定元素身份 |
| model_id | 所属模型 |
| native_id | 原生文件中的元素标识 |
| metamodel_type_id | 元模型类型 |
| revision_id | 所属修订 |
| source_locator | 原始内容位置 |

`element_id` 不得依赖元素名称。

模型元素重命名不应导致身份丢失。

### 6.4 身份映射

对于原生格式没有稳定 ID 的模型，应由适配器建立身份映射策略。

身份映射应尽可能依赖：

- 原生持久化 ID。
- 原生模型命名空间。
- 模型来源。
- 结构位置。
- 已有身份映射记录。

结构位置只能作为辅助识别依据，不能保证元素身份永久稳定。

对于无法可靠识别的元素，应标记身份解析不确定，而不是静默创建错误关联。

## 7. Native Type System

### 7.1 设计原则

每种建模语言必须具有独立类型系统。

例如：

```text
UML
├── Class
├── Interface
├── Component
├── Activity
├── StateMachine
└── Association

BPMN
├── Process
├── Task
├── Event
├── Gateway
├── SequenceFlow
└── MessageFlow

ArchiMate
├── BusinessActor
├── BusinessProcess
├── ApplicationComponent
├── ApplicationService
└── TechnologyNode
```

以上只是示例，不是完整元模型定义。

### 7.2 统一类型引用

统一内核只管理类型身份：

```text
NativeTypeReference
├── language_id
├── metamodel_id
├── metamodel_version
└── type_id
```

不允许仅通过 `type_name` 推断完整类型语义。

### 7.3 类型关系

元模型可以声明：

- Inheritance。
- Specialization。
- Composition。
- Aggregation。
- Reference。
- Dependency。

这些关系必须具有所属元模型的语义定义。

不能把所有类型关系压缩成通用的父子关系。

## 8. Relationship Kernel

### 8.1 两种关系体系

必须区分：

1. Native Relationship：建模语言自身的关系。
2. Cross-Model Relationship：不同模型之间的关联。

Native Relationship 由对应语言适配器管理。

Cross-Model Relationship 由 Modlattice Integration Layer 管理。

### 8.2 跨模型关系对象

```text
ModelRelationship
├── RelationshipId
├── SourceElementId
├── TargetElementId
├── RelationshipKind
├── MappingDefinitionReference
├── SemanticClaim
├── Provenance
├── ValidationStatus
└── RevisionReference
```

### 8.3 关系类型

建议首期支持：

- TRACEABILITY。
- SEMANTIC_MAPPING。
- REFINEMENT。
- REALIZATION。
- DEPENDENCY。
- CORRESPONDENCE。
- PROJECTION。

具体含义和约束由关系类型定义，不允许只使用自由文本。

### 8.4 关系验证

关系建立后至少检查：

- 两端元素是否存在。
- 元素身份是否有效。
- 源和目标元模型是否符合映射定义。
- 关系方向是否合法。
- 映射版本是否兼容。
- 关系是否已被标记为过期。

有效关联不等于语义等价。

## 9. Model Semantic Interface

### 9.1 目标

建立统一语义查询接口，使上层能力能够理解不同语言中的元素和关系，而不直接依赖具体文件格式。

### 9.2 核心查询能力

建议支持：

- `resolve_element`
- `resolve_type`
- `get_native_relationships`
- `get_cross_model_relationships`
- `find_elements_by_type`
- `evaluate_constraint`
- `get_model_semantic_context`

### 9.3 查询结果

每个语义查询结果必须携带：

- Model ID。
- Revision ID。
- Metamodel ID。
- Metamodel Version。
- Native Element Type。
- Provenance。

这样才能避免在模型变更后继续使用旧查询结果。

### 9.4 语义投影

可以建立跨语言通用查询视图，例如：

- 所有系统组件。
- 所有业务流程。
- 所有需求及其实现追踪。
- 所有组件依赖。
- 所有具有形式化约束的模型元素。

语义投影只是查询视图，不是新的原生建模语言。

## 10. Formal Semantics Interface

### 10.1 定位

统一模型内核为形式化验证框架提供稳定语义接口。

但不要求每种建模语言直接实现 Lean 类型。

### 10.2 Formal Semantic Context

建议包含：

```text
FormalSemanticContext
├── ModelReference
├── RevisionReference
├── MetamodelReference
├── SemanticDefinitions
├── Assumptions
├── Constraints
├── PropertyCandidates
└── Provenance
```

### 10.3 形式化转换

模型到形式化表达的转换应经过：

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
Proof Backend
```

Formalization Mapping 必须明确记录哪些原生语义被表达、哪些语义未表达以及所需假设。

不能因为模型成功转换成 Lean 定义，就认定原模型的全部语义已经得到证明。

### 10.4 证明关联

证明必须绑定：

- Model ID。
- Revision ID。
- Metamodel Version。
- Property ID。
- Formalization Mapping Version。
- Proof Backend Version。

只要关键前提发生变化，原有证明结果就必须重新评估有效性。

---

## 11. 模型存储架构

### 11.1 存储分层

建议区分：

| 存储对象 | 主要内容 |
|---|---|
| Model Asset Store | 模型资产元数据 |
| Native Content Store | 原生模型内容 |
| Metamodel Store | 元模型定义 |
| Element Index Store | 元素身份与索引 |
| Relationship Store | 跨模型关联 |
| Formal Asset Store | 形式化定义及证明资产 |
| Evidence Store | 验证和证明证据 |

首期可以统一使用 SQLite 和文件系统实现，但必须保持逻辑边界。

### 11.2 原生内容与索引

原生模型内容是语义来源之一。

Element Index 是为了查询和关联建立的派生数据。

当解析器或元模型升级时，必须允许重新构建索引。

不能将 Element Index 当作原生模型内容的唯一副本。

### 11.3 一致性要求

模型 Revision、索引版本和解析结果必须可追踪。

当索引构建失败时，不能将不完整索引标记为最新有效状态。

---

## 12. Rust 模块设计

建议初步模块结构：

```text
crates/
├── modlattice-model-kernel/
│   ├── asset/
│   ├── element/
│   ├── identity/
│   ├── revision/
│   ├── relationship/
│   └── provenance/
│
├── modlattice-metamodel/
│   ├── definition/
│   ├── registry/
│   ├── version/
│   ├── resolver/
│   └── compatibility/
│
├── modlattice-semantic/
│   ├── context/
│   ├── query/
│   ├── projection/
│   └── constraint/
│
├── modlattice-model-integration/
│   ├── relationship/
│   ├── mapping/
│   └── traceability/
│
└── modlattice-formal/
    ├── context/
    ├── property/
    └── obligation/
```

上述模块应先作为逻辑边界设计，是否拆分 Crate 以实现规模和依赖稳定性为依据。

### 12.1 依赖规则

1. Model Kernel 依赖 Domain Kernel。
2. Metamodel Registry 依赖 Model Kernel 的身份基础。
3. Language Adapter 依赖 Metamodel 和 Model Kernel。
4. Model Integration 依赖统一身份和元模型引用。
5. Formal Framework 依赖 Semantic Interface。
6. Model Kernel 不得依赖 Lean、SMT 或任何特定证明器。
7. Language Adapter 不得直接访问其他语言适配器的内部实现。

---

## 13. 核心接口示例

以下仅为领域接口草案。

```rust
pub struct MetamodelReference {
    pub metamodel_id: MetamodelId,
    pub version: MetamodelVersion,
}

pub struct NativeTypeReference {
    pub language_id: LanguageId,
    pub metamodel: MetamodelReference,
    pub type_id: String,
}

pub struct ModelElement {
    pub element_id: ElementId,
    pub model_id: ModelId,
    pub native_type: NativeTypeReference,
    pub revision_id: RevisionId,
}
```

统一模型资产接口：

```rust
pub trait ModelAssetRepository {
    async fn get(
        &self,
        model_id: &ModelId,
    ) -> Result<ModelAsset, ModelError>;

    async fn get_revision(
        &self,
        revision_id: &RevisionId,
    ) -> Result<ModelRevision, ModelError>;
}
```

元模型解析接口：

```rust
pub trait MetamodelResolver {
    async fn resolve(
        &self,
        reference: &MetamodelReference,
    ) -> Result<MetamodelDefinition, MetamodelError>;
}
```

语义查询接口：

```rust
pub trait SemanticQuery {
    async fn resolve_element(
        &self,
        element_id: &ElementId,
        revision_id: &RevisionId,
    ) -> Result<SemanticElement, SemanticError>;
}
```

实际异步 Trait 形式、对象安全、错误体系和序列化实现待 PoC 验证。

---

## 14. 形式化设计约束

统一模型内核本身也应具有可验证的不变量。

### 14.1 身份唯一性

对于同一模型资产中的两个不同元素：

\[
e_1 \ne e_2 \Rightarrow id(e_1)\ne id(e_2)
\]

### 14.2 元模型引用有效性

任何有效模型修订都必须引用一个明确的元模型版本：

\[
ValidRevision(r)\Rightarrow
Exists(MetamodelRef(r))
\]

### 14.3 元素所属关系

任何已登记元素必须归属于有效模型修订：

\[
Registered(e)\Rightarrow
Exists(ModelRevision(e))
\]

### 14.4 跨模型关系有效性

\[
ValidRelationship(r)\Rightarrow
Exists(Source(r))\land Exists(Target(r))
\]

### 14.5 证明版本绑定

\[
Proved(p)\Rightarrow
BoundToRevision(p)
\land
CheckerAccepted(p)
\]

上述公式是待建立形式化定义的设计不变量。它们尚未在 Lean 中完成编码和证明，不得视为已证明性质。

---

## 15. 测试与验收标准

### 15.1 单元测试

- Model Identity 唯一性。
- Element Identity 稳定性。
- Metamodel Version 解析。
- Native Type Reference。
- Model Relationship 验证。
- Semantic Context 版本绑定。

### 15.2 集成测试

- 元模型注册和解析。
- 多版本元模型共存。
- 原生内容解析与元素索引。
- 元素身份映射恢复。
- 跨模型关系持久化。
- 模型修订后索引重建。
- 形式化上下文绑定模型 Revision。

### 15.3 验收条件

1. 不同建模语言可以使用统一 Model Asset 管理。
2. 各语言原生类型系统独立存在。
3. 元模型能够独立版本化。
4. 模型元素拥有稳定身份。
5. 原生关系与跨模型关系严格区分。
6. 语义查询能够返回来源和版本。
7. 形式化上下文能够绑定模型修订。
8. 模型内容和派生索引能够分别管理。
9. 关键不变量具有自动化测试。
10. 至少选择一个不变量完成 Lean PoC，验证从模型定义到证明证据的关联流程。

---

## 16. 待 PoC 决策

以下事项不在本规范中提前冻结：

- 原生模型内容是否统一采用 JSON 中间表示。
- 元素索引是否采用独立关系数据库。
- 元模型定义采用何种序列化语言。
- Metamodel Registry 是否支持动态插件。
- 元素身份恢复算法。
- 复杂元模型继承和扩展机制。
- 语义查询是否引入图查询引擎。
- Lean 与统一语义接口的具体桥接方式。

必须通过真实 UML、BPMN 或其他模型样本验证后确定。

---

## 17. 规范结论

Modlattice 的统一模型内核不是通用建模语言的替代品，而是多种原生建模语言的共同资产管理、身份管理、版本管理和语义关联基础设施。

其核心结构为：

**Unified Model Asset + Native Metamodel Registry + Native Type System + Cross-Model Relationship + Semantic Interface + Formal Semantics Interface**

该架构使不同建模语言能够在保持各自语义的前提下协同工作，并为形式化验证提供稳定、可追踪和可复核的模型语义基础。

