# MLT-ARCH-004：元模型、Schema 与类型系统运行时设计

- 产品：Modlattice
- 系列：Architecture Refinement
- 文档编号：MLT-ARCH-004
- 版本：1.0.0
- 状态：Draft
- 上游架构：MLT-ARCH-002、MLT-ARCH-003
- 规范基线：Specification Baseline 1.0

---

## 1. 设计目标

本规范定义 Modlattice 元模型、Schema 和类型系统的运行时架构。

核心目标：

1. 建立统一的模型元模型。
2. 建立 Schema 注册、加载和解析机制。
3. 建立统一类型系统。
4. 建立模型属性和关系的约束表达。
5. 建立 Schema 驱动的模型实例化机制。
6. 建立可扩展的验证执行引擎。
7. 支持 Schema 版本管理和兼容性检查。
8. 为 Agent、Mapping 和 Generator 提供可靠的模型结构信息。

本规范的核心原则：

**Schema 不只是模型格式说明，而是 Modlattice Model Runtime 执行模型规则的正式依据。**

## 2. 三层定义体系

Modlattice 必须区分元模型、Schema 和模型实例。

### 2.1 Meta-Model

Meta-Model 定义 Modlattice 可以如何描述模型。

它定义：

- Model Type。
- Element Type。
- Attribute Definition。
- Relationship Definition。
- Constraint Definition。
- Reference Definition。
- Extension Definition。

Meta-Model 是模型定义体系的上层基础。

### 2.2 Schema

Schema 是具体模型类型的正式结构和约束定义。

例如：

- Requirement Model Schema。
- Domain Model Schema。
- Software Model Schema。
- Implementation Model Schema。

Schema 必须基于 Meta-Model 定义。

### 2.3 Model Instance

Model Instance 是符合指定 Schema 的具体模型资产。

例如：

- 某个项目的 Requirement Model。
- 某个系统的 Domain Model。
- 某个应用的 Software Model。
- 某个工程的 Implementation Model。

三者关系：

```mermaid id="s4x8k1"
flowchart TB
    META["Meta-Model"]
    SCHEMA["Model Schema"]
    INSTANCE["Model Instance"]

    META -->|"defines"| SCHEMA
    SCHEMA -->|"constrains"| INSTANCE
```

禁止把 Meta-Model、Schema 和 Model Instance 混为同一个对象。

## 3. 元模型架构

### 3.1 核心元模型元素

| 元素 | 职责 |
|---|---|
| ModelType | 定义模型类别 |
| ElementType | 定义模型元素类型 |
| AttributeDefinition | 定义属性结构 |
| RelationshipType | 定义关系类别 |
| ConstraintDefinition | 定义约束 |
| ReferenceDefinition | 定义引用规则 |
| EnumerationDefinition | 定义枚举 |
| ExtensionDefinition | 定义扩展机制 |
| SchemaDefinition | 定义完整 Schema |

### 3.2 ModelType

ModelType 描述模型所属的语义类型。

建议结构：

```json
{
  "type_id": "domain-model",
  "name": "Domain Model",
  "description": "Represents domain concepts and relationships",
  "schema_reference": {
    "schema_id": "schema.domain-model",
    "version": "1.0.0"
  }
}
```

ModelType 必须具有稳定标识，不得仅通过显示名称识别。

### 3.3 ElementType

ElementType 定义模型内部可包含的元素类型。

例如 Domain Model：

- Entity。
- ValueObject。
- Aggregate。
- DomainEvent。
- DomainService。
- Repository。
- DomainRelationship。

ElementType 必须声明：

- 类型标识。
- 属性集合。
- 允许的关系。
- 必要约束。
- 扩展能力。

### 3.4 RelationshipType

RelationshipType 定义元素之间的关系语义。

例如：

- contains。
- references。
- depends_on。
- inherits。
- realizes。
- derives_from。

关系必须有正式定义，不能只保存任意字符串。

## 4. Schema 体系

### 4.1 Schema 职责

Schema 必须能够描述：

- 模型根结构。
- 元素类型。
- 属性类型。
- 必填条件。
- 可选条件。
- 默认值。
- 枚举。
- 数值和字符串边界。
- 集合约束。
- 关系约束。
- 引用约束。
- 扩展规则。

### 4.2 Schema 版本

每个 Schema 必须具有：

- schema_id。
- version。
- meta_model_version。
- schema_type。
- definitions。
- constraints。
- compatibility_metadata。

Schema 一经发布不得原位修改。

修改必须创建新版本。

### 4.3 Schema 生命周期

`Draft → Validated → Published → Deprecated → Retired`

说明：

- Draft：定义中。
- Validated：通过 Schema 自身验证。
- Published：可供模型实例使用。
- Deprecated：不再建议新模型使用。
- Retired：停止正常使用。

已存在的模型必须能够追踪其原始 Schema 版本。

## 5. 类型系统架构

### 5.1 类型系统目标

类型系统负责确定模型属性、元素和关系的合法类型。

必须区分：

- Primitive Type。
- Composite Type。
- Collection Type。
- Enumeration Type。
- Reference Type。
- Domain Type。

### 5.2 Primitive Types

首期建议支持：

| 类型 | 说明 |
|---|---|
| String | 文本 |
| Boolean | 布尔值 |
| Integer | 整数 |
| Decimal | 十进制数 |
| Number | 通用数值 |
| Date | 日期 |
| DateTime | 日期时间 |
| Duration | 时间长度 |
| Identifier | 标识符 |
| URI | 资源地址 |
| Object | 结构化对象 |

数值类型必须明确精度和边界处理规则。

不能将所有数值都默认转换为浮点数。

### 5.3 Composite Types

Composite Type 用于组合多个属性形成结构。

例如：

```json
{
  "type": "object",
  "properties": {
    "name": {
      "type": "string"
    },
    "description": {
      "type": "string"
    }
  },
  "required": ["name"]
}
```

### 5.4 Collection Types

支持：

- List。
- Set。
- Map。

必须明确：

- 元素类型。
- 集合是否允许重复。
- 最小数量。
- 最大数量。
- 排序语义。

### 5.5 Reference Types

Reference Type 用于引用其他模型或模型元素。

至少支持：

- Model Reference。
- Element Reference。
- Schema Reference。
- External Reference。

引用必须具有明确的目标类型和解析规则。

### 5.6 Domain Types

Domain Type 用于表达具有领域意义的类型。

例如：

- RequirementPriority。
- ModelLifecycleState。
- PrototypeVersion。
- GenerationStatus。

Domain Type 可以由基础类型构造，但必须保留其领域语义。

### 5.7 类型语义的实现归属与边界（B05／MLT-ADR-024）

§5.2～§5.6 的类型不再是「设计目标」：它们在 `modlattice-schema` 中已获得声明形态与
可验证判定（共 13 个类型引用变体）。实现归属固定如下：

| 本节 | 声明形态 | 判定所在 |
|---|---|---|
| §5.2 Number／Duration／Identifier／URI | `Number{min,max,integerOnly}`、`Duration`、`Identifier{rule}`、`Uri{schemes}` | schema 类型解析层（完整 ISO-8601 时段、RFC 3986 URI-reference、按声明规则的 UUID／ULID／业务编码；`Number` 的 `min > max` 在定义阶段拒） |
| §5.4 List／Set／Map | `List{of,基数}`／`Set{of,基数}`／`Map{key,value}` | schema；Set 按 canonical 值去重，Map 键不可表示为字符串时定义阶段即拒 |
| §5.5 Reference | 具名引用／引用类型 | schema 引用解析；未注册目标报错而非空过 |
| §5.6 Domain Types | 具名引用（不另设变体） | 解析已注册定义**并执行其约束**，不是只校文本非空 |

硬约束：**任何能力层／运行时层不得另写一套类型形态判定**。运行时只负责装配与委托（ADR-018
的组件归属结论），否则同一声明会在不同入口得到不同结论。递归深度默认 64、问题集合默认
1000，超限必须报明确问题而不是无限遍历。

## 6. Schema 表达与解析

### 6.1 首期表达方式

首期继续采用 JSON 作为 Schema 和模型数据的标准序列化表达。

建议评估 JSON Schema 作为结构约束表达基础。

但不能将 JSON Schema 直接等同于 Modlattice Schema。

Modlattice Schema 还必须支持：

- 元模型关系。
- 领域类型。
- 跨模型引用。
- 领域约束。
- 模型生命周期。
- 扩展定义。
- Mapping 元信息。

因此需要在标准结构约束表达之上建立 Modlattice 自身的语义层。

### 6.2 Schema Compiler

Schema Runtime 应提供 Schema Compiler。

主要流程：

`Load → Parse → Resolve → Type Check → Compile → Register`

职责：

1. 加载 Schema 文档。
2. 解析 Schema 表达。
3. 解析内部引用。
4. 解析外部 Schema 依赖。
5. 检查类型定义。
6. 检查约束表达。
7. 编译为运行时可执行结构。
8. 注册编译结果。

编译后的 Schema 应形成不可变 Runtime Schema Definition。

### 6.3 Runtime Schema Definition

运行时定义至少包含：

- Schema Identity。
- Schema Version。
- Model Type。
- Element Definitions。
- Attribute Definitions。
- Relationship Definitions。
- Type Definitions。
- Compiled Constraints。
- Reference Rules。
- Extension Rules。

运行时不应在每次模型验证时重新解析完整 Schema 文件。

## 7. Schema Runtime 架构

### 7.1 组件划分

| 组件 | 职责 |
|---|---|
| Schema Registry | 管理 Schema 注册信息 |
| Schema Loader | 加载 Schema 文档 |
| Schema Parser | 解析 Schema 表达 |
| Schema Resolver | 解析 Schema 依赖 |
| Type Registry | 管理类型定义 |
| Type Checker | 执行类型检查 |
| Schema Compiler | 生成运行时定义 |
| Constraint Engine | 执行结构和约束规则 |
| Compatibility Checker | 检查 Schema 兼容性 |

B05 实现对应关系（MLT-ADR-024）：上表的 **Type Checker + Constraint Engine** 在实现里
合为一个领域引擎入口（`modlattice-schema` 的类型解析层），而不是两处实现；`Schema Compiler`
方向上的对外表达由同一层的 `TypeRef → JSON Schema 2020-12` 投影承担，且只允许内部
片段引用（禁止网络与任意文件的外部 `$ref`）。能力侧的 `model.validate.semantic` 仅做
委托与结果渲染，不携带任何形态规则。

### 7.2 运行流程

```mermaid id="n5q9sx"
flowchart TB
    DOC["Schema Document"]
    LOAD["Schema Loader"]
    PARSE["Schema Parser"]
    RESOLVE["Schema Resolver"]
    TYPE["Type Checker"]
    COMPILE["Schema Compiler"]
    REG["Schema Registry"]
    INSTANCE["Model Instance"]
    VALIDATE["Constraint Engine"]

    DOC --> LOAD
    LOAD --> PARSE
    PARSE --> RESOLVE
    RESOLVE --> TYPE
    TYPE --> COMPILE
    COMPILE --> REG
    REG --> VALIDATE
    INSTANCE --> VALIDATE
```

### 7.3 运行时缓存

编译后的 Schema 可以缓存。

缓存键至少包含：

`schema_id + schema_version + compiler_version`

缓存必须具备失效和升级策略。

Schema 发布后，已经使用的不可变版本不能被静默替换。

## 8. 约束体系

### 8.1 结构约束

包括：

- Required。
- Optional。
- Minimum。
- Maximum。
- Pattern。
- Enum。
- Unique。
- Cardinality。

### 8.2 关系约束

包括：

- 允许的源元素类型。
- 允许的目标元素类型。
- 关系方向。
- 最小关系数量。
- 最大关系数量。
- 关系唯一性。
- 循环依赖策略。

### 8.3 领域约束

领域约束用于表达无法仅依靠结构类型判断的规则。

例如：

- Aggregate Root 必须具有唯一身份。
- Requirement 必须具备可识别的验收条件或明确的待确认状态。
- Generation 必须关联有效模型基线。
- Prototype 必须声明所需 Model Type。
- Project 必须关联来源 Generation。

领域约束由 Domain Validation 执行，不应全部塞入通用 Schema 语法。

### 8.4 约束执行分层

| 验证层 | 检查内容 |
|---|---|
| Schema Validation | Schema 自身是否有效 |
| Type Validation | 属性和元素类型是否正确 |
| Structural Validation | 必填、数量和格式约束 |
| Reference Validation | 引用目标和类型是否合法 |
| Semantic Validation | 领域语义是否成立 |
| Cross-model Validation | 跨模型一致性 |

Schema Runtime 负责结构和类型约束，领域验证服务负责领域语义约束。

## 9. 扩展机制

Schema 必须支持受控扩展。

扩展类型包括：

- Custom Element Type。
- Custom Attribute。
- Custom Domain Type。
- Custom Constraint。
- Custom Relationship Type。

扩展必须具有：

- Extension ID。
- Version。
- Owner。
- Compatibility Declaration。
- Permission Declaration。
- Dependency Declaration。

禁止未经注册的任意扩展直接改变正式 Schema 语义。

## 10. Schema 兼容性

Schema 版本变化必须支持兼容性分析。

兼容性类别：

- Backward Compatible。
- Forward Compatible。
- Breaking Change。
- Unknown Compatibility。

检查至少覆盖：

- 必填属性变化。
- 属性类型变化。
- 枚举值变化。
- 关系类型变化。
- 引用规则变化。
- 约束收紧。
- 扩展删除。

兼容性结论不能仅依赖版本号大小，必须根据实际定义差异分析。

Schema Migration 应作为独立能力处理，不得把模型重新解析等同于模型迁移。

## 11. Agent 与 Schema Runtime 的协作

Agent 可以通过正式能力获取 Schema 信息：

- discover_schema。
- inspect_schema。
- list_model_types。
- inspect_element_type。
- validate_model。

Agent 可以利用 Schema 元信息辅助生成模型，但不能自行决定 Schema 的正式定义。

当 Agent 输出的模型不符合 Schema 时：

1. Runtime 返回结构化错误。
2. Agent 分析错误原因。
3. Agent 提出修正。
4. 通过正式模型操作重新提交。
5. 再次验证。

不得由 Agent 自行声明模型验证通过。

## 12. 首期实现范围

### P0：必须实现

- 元模型基础定义。
- ModelType 注册。
- ElementType 注册。
- Primitive Type。
- Composite Type。
- Collection Type。
- Reference Type。
- JSON Schema 结构验证集成。
- Modlattice Schema 语义扩展。
- Schema Parser。
- Schema Registry。
- Schema Compiler。
- 类型检查。
- 基础约束执行。
- Schema 版本管理。

### P1：后续实现

- 高级领域约束 DSL。
- 复杂跨模型约束编译。
- 动态扩展热加载。
- 高级 Schema Migration。
- Schema 依赖图优化。
- 大规模 Schema 增量编译。

## 13. 核心验收标准

- [ ] Meta-Model、Schema 和 Model Instance 清晰分离。
- [ ] Model Type 能够关联正式 Schema。
- [ ] Schema 能够独立注册和版本化。
- [ ] Schema Compiler 能够生成运行时定义。
- [ ] 类型系统能够执行基础类型检查。
- [ ] 模型实例化必须遵循 Schema。
- [ ] 引用类型具有正式解析机制。
- [ ] 结构约束能够产生结构化验证结果。
- [ ] 领域约束与结构约束具有明确边界。
- [ ] Schema 兼容性能够进行差异分析。
- [ ] Agent 无法绕过 Schema Runtime。
- [ ] 支持 TaskFlow Golden Project 的模型类型和 Schema 定义。

## 14. 后续架构依赖

| 文档 | 依赖内容 |
|---|---|
| MLT-ARCH-005 | Schema Registry、Schema Version 和模型持久化 |
| MLT-ARCH-006 | Schema Application 与 Schema Runtime |
| MLT-ARCH-007 | Agent 的 Schema 发现和验证能力 |
| MLT-ARCH-008 | Prototype 对 Model Type 和 Schema Version 的依赖 |
| MLT-ARCH-009 | Mapping 对模型类型和元素定义的依赖 |
| MLT-ARCH-011 | Schema Version 与模型资产追踪 |

---

**架构结论：** Modlattice 采用 Meta-Model → Schema → Model Instance 的三层定义体系。Schema 通过编译形成可执行的 Runtime Schema Definition，统一驱动模型解析、类型检查和结构约束验证；领域语义规则则由 Domain Kernel 和 Validation 服务执行。JSON 是首期标准表达格式，但不是完整模型语义体系的替代品。