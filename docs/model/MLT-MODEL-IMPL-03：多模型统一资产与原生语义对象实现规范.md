# MLT-MODEL-IMPL-03：多模型统一资产与原生语义对象实现规范

- **文档编号**：MLT-MODEL-IMPL-03
- **文档名称**：多模型统一资产与原生语义对象实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～02

---

## 1. 建设目标

### 1.1 核心目标

建立多建模语言统一资产对象体系，使 Modlattice 能够统一管理不同建模语言的模型，同时保留其原生结构和语义。

必须支持：

1. 统一模型资产身份。
2. 原生模型内容管理。
3. 统一模型元素索引。
4. 原生元素语义保留。
5. 模型关系管理。
6. 原生扩展管理。
7. 统一投影管理。
8. 语义覆盖度管理。
9. 模型内容完整性校验。
10. 多语言模型之间的关联。

### 1.2 核心设计原则

**统一资产，不统一抹平语义。**

Modlattice 采用三个不同层次管理模型：

- Native Model：原生建模语言的真实模型内容。
- Canonical Projection：供统一查询、关联和通用操作使用的规范化投影。
- Formal Semantic IR：供形式化语义分析和后端验证使用的中间表示。

三者不得混为一体。

### 1.3 本规范边界

本规范定义：

- ModelAsset；
- NativeModel；
- CanonicalProjection；
- ModelElement；
- ModelRelationship；
- NativeExtension；
- SemanticCoverage；
- ModelContentReference；
- 对象之间的关联。

不负责：

- Revision 和 Baseline 的完整生命周期；
- 元模型注册；
- 语言 Adapter 具体解析；
- 跨语言映射规则；
- FSIR 完整实现；
- 形式化证明后端。

这些内容由后续规范负责。

---

## 2. 统一模型资产本体

### 2.1 核心对象

```text
ModelAsset
    |
    +-- NativeModel
    |      |
    |      +-- NativeElement
    |      +-- NativeRelationship
    |      +-- NativeExtension
    |      +-- NativeMetadata
    |
    +-- CanonicalProjection
    |      |
    |      +-- ModelElement
    |      +-- ModelRelationship
    |      +-- ProjectionMetadata
    |
    +-- ModelContentReference
    |
    +-- LanguageIdentity
    |
    +-- MetamodelReference
```

### 2.2 对象职责

| 对象 | 职责 |
|---|---|
| ModelAsset | 统一模型资产身份和管理边界 |
| NativeModel | 原生语言模型 |
| NativeElement | 原生模型元素 |
| NativeRelationship | 原生模型关系 |
| NativeExtension | 原生扩展和未知内容 |
| CanonicalProjection | 统一查询与关联投影 |
| ModelElement | 规范化元素索引 |
| ModelRelationship | 规范化关系索引 |
| ModelContentReference | 原生内容定位和完整性 |
| LanguageIdentity | 建模语言身份 |
| MetamodelReference | 元模型及版本引用 |

### 2.3 对象独立性

以下对象不能直接等同：

- ModelAsset 与文件；
- ModelElement 与 NativeElement；
- ModelRelationship 与 NativeRelationship；
- CanonicalProjection 与 NativeModel；
- CanonicalProjection 与 FSIR；
- LanguageIdentity 与 MetamodelReference；
- NativeExtension 与普通业务属性。

---

## 3. ModelAsset 统一资产对象

### 3.1 定义

ModelAsset 是 Modlattice 管理模型的正式领域对象。

一个 ModelAsset 表示一个具有稳定身份和生命周期的逻辑模型资产。

例如：

- TaskFlow UML Class Model；
- TaskFlow BPMN Process Model；
- TaskFlow C4 Architecture Model。

### 3.2 属性

| 属性 | 类型 | 必须 | 说明 |
|---|---|---|---|
| id | ModelId | 是 | 全局唯一身份 |
| name | String | 是 | 显示名称 |
| description | String | 否 | 描述 |
| language | LanguageIdentity | 是 | 原生语言 |
| metamodel | MetamodelReference | 是 | 元模型引用 |
| content_ref | ModelContentReference | 是 | 原生内容引用 |
| projection_ref | ProjectionReference | 否 | 投影引用 |
| status | ModelStatus | 是 | 资产状态 |
| created_at | Timestamp | 是 | 创建时间 |
| updated_at | Timestamp | 是 | 更新时间 |
| metadata | Metadata | 否 | 扩展元数据 |

### 3.3 ModelStatus

建议定义：

- ACTIVE；
- ARCHIVED；
- DEPRECATED；
- DELETED。

其中 DELETED 采用逻辑删除策略，不代表立即物理删除内容。

### 3.4 约束

1. ModelId 创建后不可修改。
2. 名称修改不能改变资产身份。
3. 文件路径变化不能改变资产身份。
4. 语言标识不能在不经过显式迁移的情况下改变。
5. 元模型升级不能静默改变已有模型语义。
6. 删除模型资产必须考虑 Revision、Baseline、Mapping、Evidence 等依赖。
7. 同一逻辑模型的历史版本必须保留可追踪关系。

---

## 4. NativeModel 原生模型对象

### 4.1 定义

NativeModel 是对应建模语言原生模型的领域表达。

其主要目标是保留原生语言定义的：

- 结构；
- 类型；
- 属性；
- 关系；
- 约束；
- 扩展；
- 命名空间；
- 版本信息；
- 原生标识。

### 4.2 设计原则

NativeModel 不要求所有语言共享相同的内部结构。

建议采用语言专属强类型对象：

```rust
pub enum NativeModel {
    Uml(uml::UmlModel),
    Bpmn(bpmn::BpmnModel),
    C4(c4::C4Model),
}
```

说明：

此枚举仅适用于当前首期内置语言集合。未来增加外部语言插件时，建议通过 Adapter Registry 和类型安全的语言专属载荷接口扩展，避免每增加一种语言就修改所有核心枚举。

### 4.3 原生模型内容保存

必须保留原始输入内容。

例如：

| 语言 | 原生输入 |
|---|---|
| UML | XMI/XML |
| BPMN | BPMN 2.0 XML |
| C4 | Structurizr DSL 或其他受支持表达 |
 
对于解析后的内部对象，必须保留：

- 原始内容 Hash；
- 内容类型；
- 编码；
- 语言版本；
- 元模型版本；
- 解析器版本；
- Adapter 版本；
- 原生元素标识；
- Source Location。

### 4.4 不允许的行为

- 解析时静默丢弃未知元素；
- 解析时将扩展内容转成普通字符串后丢失结构；
- 使用元素名称替代原生 ID；
- 将解析失败的部分模型标记为完整解析成功；
- 用 Canonical Projection 覆盖原始文件。

---

## 5. NativeElement 原生元素

### 5.1 定义

NativeElement 是 NativeModel 内部的原生语言元素。

例如：

- UML Class；
- UML Association；
- BPMN Process；
- BPMN ExclusiveGateway；
- C4 Container；
- C4 Component。

### 5.2 原生元素属性

| 属性 | 说明 |
|---|---|
| NativeElementId | 原生元素身份 |
| NativeType | 原生类型 |
| NativeParentId | 原生父元素 |
| NativeName | 原生名称 |
| NativeAttributes | 原生属性 |
| NativeReferences | 原生引用 |
| NativeExtensions | 扩展内容 |
| SourceLocation | 原始位置 |
| SourceIdentity | 原始标识来源 |

### 5.3 原生身份

身份映射优先级建议：

1. 原生语言提供的稳定 ID；
2. 原生工具提供的持久化身份；
3. 历史 Identity Mapping；
4. 经差异分析确认的身份映射；
5. 人工裁决。

名称、路径、行号、数组下标不得单独作为永久身份。

### 5.4 SourceLocation

建议支持：

- 文件；
- XML Path；
- 行号；
- 列号；
- DSL Source Range；
- 原生节点路径。

SourceLocation 是诊断定位信息，不是身份依据。

---

## 6. CanonicalProjection 规范化投影

### 6.1 定义

CanonicalProjection 是将 NativeModel 中受支持的语义映射到统一模型表达的结果。

它用于：

- 跨语言查询；
- 元素索引；
- 关系索引；
- 统一引用；
- Mapping；
- Consistency；
- Traceability；
- 后续形式化语义提取。

### 6.2 统一元素类型

首期建议提供：

- Entity；
- Attribute；
- Operation；
- Relationship；
- Process；
- Activity；
- Event；
- State；
- Transition；
- Component；
- Interface；
- Requirement；
- Constraint；
- View。

这些类型是统一查询概念，不代表它们在所有原生建模语言中具有完全相同的语义。

### 6.3 投影属性

| 属性 | 说明 |
|---|---|
| id | ProjectionElementId |
| model_id | ModelId |
| native_id | NativeElementId |
| canonical_type | 统一类型 |
| native_type | 原生类型 |
| name | 显示名称 |
| parent_id | 投影父元素 |
| attributes | 受支持的规范化属性 |
| semantic_coverage | 语义覆盖状态 |
| source_location | 原始位置 |

### 6.4 投影规则

1. 必须保留 NativeElementId 与 ProjectionElementId 的关联。
2. 一个原生元素允许映射为多个投影元素。
3. 多个原生元素允许组合成一个投影概念，但必须记录来源。
4. 投影必须记录规则版本。
5. 不支持的语义不得假装已经投影。
6. 投影重建不能修改 NativeModel。
7. 投影结果必须可以定位到原生元素。

### 6.5 投影保真度

采用以下等级：

| 等级 | 含义 |
|---|---|
| EXACT | 在明确范围内完全对应 |
| LOSSLESS | 保留所声明范围内的全部语义 |
| PARTIAL | 只覆盖部分语义 |
| ABSTRACTED | 经过明确抽象 |
| UNSUPPORTED | 无法支持 |
| UNKNOWN | 尚未确定 |

保真度必须绑定语言版本、元模型版本、Adapter 版本和投影规则版本。

---

## 7. ModelElement 统一元素索引

### 7.1 定义

ModelElement 是 CanonicalProjection 中的规范化元素对象。

它主要用于统一查询、索引、关系追踪和跨模型关联。

### 7.2 属性

```rust
pub struct ModelElement {
    pub id: ProjectionElementId,
    pub model_id: ModelId,
    pub native_id: NativeElementId,
    pub canonical_type: CanonicalElementType,
    pub native_type: String,
    pub name: Option<String>,
    pub parent_id: Option<ProjectionElementId>,
    pub semantic_coverage: SemanticCoverage,
    pub source_location: Option<SourceLocation>,
}
```

### 7.3 约束

- ProjectionElementId 在所属模型投影范围内唯一。
- NativeElementId 必须能够关联原生元素。
- 元素名称可以为空。
- 元素重命名不能导致身份变化。
- 元素删除和重建必须具有明确的身份生命周期。
- 父子关系必须符合对应投影规则。
- 投影必须记录生成版本和来源。

### 7.4 属性扩展

不建议将所有语言属性直接塞入固定字段。

建议分离：

- Core Attributes；
- Language-specific Attributes；
- Extension Attributes。

必须保留属性来源和类型信息，避免不同语言的同名字段被误认为同义字段。

---

## 8. ModelRelationship 统一关系索引

### 8.1 定义

ModelRelationship 表示 CanonicalProjection 中的规范化关系。

### 8.2 基本属性

| 属性 | 说明 |
|---|---|
| id | ProjectionRelationshipId |
| model_id | ModelId |
| source_element_id | 起点 |
| target_element_id | 终点 |
| canonical_type | 规范化关系类型 |
| native_type | 原生关系类型 |
| direction | 方向 |
| attributes | 关系属性 |
| native_relationship_id | 原生关系身份 |
| semantic_coverage | 语义覆盖 |
| source_location | 原始位置 |

### 8.3 关系类型

首期可提供：

- CONTAINS；
- REFERENCES；
- ASSOCIATES；
- DEPENDS_ON；
- IMPLEMENTS；
- REALIZES；
- GENERALIZES；
- TRANSITIONS_TO；
- FLOWS_TO；
- COMMUNICATES_WITH；
- TRACES_TO。

### 8.4 原生关系保留

规范化关系不能代替原生关系。

例如：

- UML Association；
- BPMN SequenceFlow；
- BPMN MessageFlow；
- C4 Relationship。

这些关系即使可以映射到统一查询关系，也必须保留各自原生语义。

### 8.5 约束

1. 起点和终点必须可解析。
2. 关系方向必须明确。
3. 关系类型不能仅依赖名称推断。
4. 基数、导航性、条件和执行语义必须按原生语言保留。
5. 不同关系之间不能因为结构相似而自动认定等价。

---

## 9. NativeExtension 原生扩展对象

### 9.1 定义

NativeExtension 用于保留原生建模语言或工具提供的扩展内容。

例如：

- XML Namespace Extension；
- Vendor-specific Element；
- 自定义属性；
- 工具私有元数据；
- 未知关系；
- 未知语义节点。

### 9.2 属性

- ExtensionId；
- Namespace；
- ExtensionType；
- OwnerElementId；
- RawContent；
- ContentType；
- SourceLocation；
- PreservationStatus。

### 9.3 PreservationStatus

建议定义：

- PRESERVED；
- PARTIALLY_PRESERVED；
- UNSUPPORTED；
- INVALID；
- UNKNOWN。

### 9.4 核心约束

1. 未知扩展不得静默丢弃。
2. 能够原样保留的内容应保留原始字节或结构。
3. 不可解释的扩展不得被当成可信业务语义。
4. 扩展内容参与转换时必须记录转换规则。
5. 扩展内容变化必须触发相关投影影响分析。

---

## 10. ModelContentReference 原生内容引用

### 10.1 定义

ModelContentReference 是模型原生内容的统一引用对象。

它不等同于文件路径。

### 10.2 属性

| 属性 | 说明 |
|---|---|
| content_id | 内容身份 |
| content_hash | 内容 Hash |
| algorithm | Hash 算法 |
| storage_location | 存储位置 |
| media_type | 内容类型 |
| encoding | 编码 |
| size | 字节大小 |
| created_at | 存储时间 |

### 10.3 内容寻址

首期建议采用 SHA-256。

```text
Content
   |
   v
SHA-256
   |
   v
Content ID
   |
   v
Content Store
```

相同内容可以共享物理存储，但不同 ModelAsset 不因此共享逻辑身份。

### 10.4 完整性要求

- 读取时支持 Hash 校验；
- 内容写入后不可静默修改；
- 修改内容必须产生新的内容引用；
- 历史内容必须可追溯；
- 文件系统对象缺失必须报告；
- 孤儿内容应由受控清理流程处理。

---

## 11. LanguageIdentity 与 MetamodelReference

### 11.1 LanguageIdentity

建议包含：

- LanguageId；
- LanguageName；
- LanguageVersion；
- SpecificationReference；
- Vendor；
- LanguageFamily。

示例：

- UML；
- BPMN；
- C4。

### 11.2 MetamodelReference

建议包含：

- MetamodelId；
- MetamodelVersion；
- SpecificationVersion；
- SchemaReference；
- CompatibilityRange。

### 11.3 版本区分

必须分别管理：

1. Language Version；
2. Metamodel Version；
3. Adapter Version；
4. Projection Rule Version；
5. Native Model Revision。

这些版本不能合并成一个通用 Version 字段。

---

## 12. Rust 类型实现建议

### 12.1 身份类型

建议使用强类型封装：

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ModelId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectionElementId(pub Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProjectionRelationshipId(pub Uuid);
```

不得将所有 ID 都定义为普通 String，以避免不同对象身份混用。

### 12.2 核心资产对象

```rust
pub struct ModelAsset {
    pub id: ModelId,
    pub name: String,
    pub description: Option<String>,
    pub language: LanguageIdentity,
    pub metamodel: MetamodelReference,
    pub content_ref: ModelContentReference,
    pub status: ModelStatus,
}
```

### 12.3 投影对象

```rust
pub struct CanonicalProjection {
    pub model_id: ModelId,
    pub projection_version: String,
    pub source_content_hash: ContentHash,
    pub elements: Vec<ModelElement>,
    pub relationships: Vec<ModelRelationship>,
    pub coverage: SemanticCoverageReport,
}
```

### 12.4 语义覆盖对象

```rust
pub enum SemanticCoverage {
    Exact,
    Lossless,
    Partial,
    Abstracted,
    Unsupported,
    Unknown,
}
```

### 12.5 实现约束

以上代码为领域类型设计示例，不是完整可编译实现。

正式实现时还需要：

- 构造函数；
- 输入验证；
- 序列化版本；
- 错误类型；
- 不变量检查；
- 单元测试；
- 数据迁移策略。

---

## 13. 持久化设计

### 13.1 逻辑表结构

建议：

- model_assets；
- model_contents；
- model_projections；
- model_elements；
- model_relationships；
- native_extensions；
- language_descriptors；
- metamodel_descriptors。

Revision、Baseline 和历史版本相关表由 IMPL-04 和 Repository 规范进一步确定。

### 13.2 数据关系

```text
model_assets
    |
    +---- model_contents
    |
    +---- model_projections
               |
               +---- model_elements
               |
               +---- model_relationships
               |
               +---- native_extensions
```

### 13.3 存储策略

- SQLite 保存资产、索引、关系和元数据；
- 文件系统保存原生内容；
- 大型扩展内容可以采用独立内容对象；
- 投影内容可重新生成，但必须保存其版本和来源；
- 原生内容不得仅依赖投影重建。

### 13.4 一致性要求

数据库和文件系统不是同一事务系统。

因此必须实现：

1. 内容先写入临时对象；
2. 计算 Hash；
3. 校验内容；
4. 原子提交内容对象；
5. 提交数据库引用；
6. 记录操作 Journal；
7. 失败后执行补偿或恢复。

不能假设 SQLite 事务可以自动回滚文件系统操作。

---

## 14. 安全与完整性要求

### 14.1 原生内容安全

- XML 禁止不必要的外部实体解析；
- 限制文件大小；
- 限制嵌套深度；
- 限制解析时间；
- 检查压缩文件解压规模；
- 防止路径穿越；
- 不可信内容不得自动执行。

### 14.2 数据完整性

必须检查：

- ModelId 唯一；
- ElementId 唯一；
- RelationshipId 唯一；
- 引用完整；
- 父子关系有效；
- 内容 Hash 正确；
- 投影来源存在；
- 语言和元模型版本有效。

### 14.3 内容信任边界

模型文件、扩展内容和第三方工具导出数据均视为不可信输入。

解析成功不代表内容安全，也不代表语义正确。

---

## 15. 测试设计

### 15.1 单元测试

至少包括：

- ModelAsset 创建；
- ModelId 稳定；
- 元素身份唯一；
- 关系引用完整；
- 投影身份关联；
- 未知扩展保留；
- Semantic Coverage 正确；
- Content Hash 一致；
- 状态约束有效。

### 15.2 集成测试

采用 TaskFlow 三语言模型：

- UML Class Model；
- BPMN Process Model；
- C4 Architecture Model。

验证：

1. 三种模型能够独立保存。
2. 三种模型能够建立独立资产身份。
3. 原生内容能够恢复。
4. Canonical Projection 能够生成。
5. 投影元素可以回溯原生元素。
6. 未知扩展可以保留。
7. 不同语言模型不会发生身份冲突。
8. 内容损坏可以检测。

### 15.3 故障注入

必须测试：

- 文件写入失败；
- 数据库提交失败；
- 内容 Hash 不匹配；
- 投影生成中断；
- 原生内容丢失；
- 未知语言版本；
- 无效元模型版本；
- 非法元素引用；
- 重复身份；
- 恶意 XML 输入。

### 15.4 验收数据

建议覆盖：

- 100 个元素；
- 1,000 个元素；
- 10,000 个元素。

记录真实环境下的解析时间、投影时间、存储空间和内存占用。

这些规模属于 PoC 测试输入，不代表生产容量保证。

---

## 16. P0/P1/P2 实施优先级

### P0

- ModelAsset；
- NativeModel；
- NativeElement；
- NativeRelationship；
- ModelContentReference；
- CanonicalProjection；
- ModelElement；
- ModelRelationship；
- LanguageIdentity；
- MetamodelReference；
- 内容 Hash；
- 基础持久化；
- 完整性测试。

### P1

- NativeExtension；
- Semantic Coverage；
- Projection Rule Version；
- Source Location；
- 多语言扩展注册；
- 故障恢复；
- 内容对象清理。

### P2

- 大型模型索引优化；
- 增量投影；
- 多存储后端；
- 压缩内容存储；
- 高级扩展兼容机制。

---

## 17. 验收标准

### 17.1 数据模型验收

- 核心对象具有独立身份；
- 对象职责边界清晰；
- 原生内容与规范化投影分离；
- 关系引用有效；
- 版本信息不混淆。

### 17.2 原生语义验收

- 原生内容完整保存；
- 未知扩展不会静默丢失；
- 原生元素能够定位；
- 投影可以追溯到原生元素；
- 语义覆盖范围明确。

### 17.3 存储验收

- 内容 Hash 正确；
- 文件和数据库一致性有恢复机制；
- 历史内容不会被静默覆盖；
- 内容损坏可以检测。

### 17.4 质量验收

- 单元测试通过；
- 集成测试通过；
- 故障注入测试通过；
- 序列化和反序列化一致；
- 代码通过 Workspace 质量检查。

---

## 18. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-009 | ModelAsset 作为统一模型管理主体 |
| ADR-MODEL-IMPL-010 | NativeModel 与 CanonicalProjection 分离 |
| ADR-MODEL-IMPL-011 | 原生内容采用内容寻址存储 |
| ADR-MODEL-IMPL-012 | 统一元素索引不替代原生元素 |
| ADR-MODEL-IMPL-013 | 原生扩展必须保留 |
| ADR-MODEL-IMPL-014 | Semantic Coverage 显式管理 |
| ADR-MODEL-IMPL-015 | Language Version 与 Metamodel Version 分离 |
| ADR-MODEL-IMPL-016 | 投影规则版本独立管理 |

以上为候选 ADR，正式登记前必须检查现有 ADR 注册表。

---

## 19. 交付物

1. ModelAsset 领域类型；
2. NativeModel 语言专属对象接口；
3. CanonicalProjection 类型；
4. ModelElement 类型；
5. ModelRelationship 类型；
6. NativeExtension 类型；
7. ModelContentReference 类型；
8. LanguageIdentity 类型；
9. MetamodelReference 类型；
10. SQLite Schema；
11. 内容存储实现；
12. 单元测试；
13. 集成测试；
14. 故障恢复测试；
15. 实施报告。

---

## 20. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-04《多模型身份、元素身份与版本关联实现规范》**

重点确定：

- ModelId；
- NativeElementId；
- ProjectionElementId；
- RelationshipId；
- RevisionId；
- BaselineId；
- Identity Mapping；
- 身份迁移；
- 修订不可变；
- 多模型版本组合；
- 证明与版本关联。

特别需要解决一个问题：当 UML、BPMN、C4 模型分别独立演化时，如何保证跨模型引用不会因为重命名、重构或重新解析而失效。

