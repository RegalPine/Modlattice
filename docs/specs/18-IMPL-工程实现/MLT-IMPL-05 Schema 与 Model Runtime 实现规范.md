

# MLT-IMPL-05 Schema 与 Model Runtime 实现规范

- **项目名称**：Modlattice
- **规范编号**：MLT-IMPL-05
- **规范版本**：1.0
- **所属阶段**：Implementation Foundation
- **文档状态**：设计基线
- **上游规范**：MLT-IMPL-02、MLT-IMPL-03、MLT-IMPL-04、MLT-ARCH-003、MLT-ARCH-004、MLT-ARCH-006

---

## 1. 目标与范围

本规范定义 Modlattice Schema 与 Model Runtime 的初始实现边界。

核心目标是让模型从普通数据表达升级为具有正式语义、类型约束、引用关系和验证能力的工程资产。

Model Runtime 必须能够：

1. 加载 Schema。
2. 解析 Model Content。
3. 解析模型类型和字段定义。
4. 解析模型间引用。
5. 执行结构约束验证。
6. 执行基础语义约束验证。
7. 输出结构化验证结果。
8. 提供稳定的模型序列化和内容摘要输入。

本规范建立首期运行时基础，不追求一次性实现完整的通用建模语言编译器。

## 2. 核心概念与边界

### 2.1 Meta-Model

Meta-Model 定义建模语言本身的基本构造及其语义。

例如：
- Entity。
- Attribute。
- Relationship。
- Operation。
- Constraint。
- Reference。

Meta-Model 是 Schema 设计和解释的基础。

### 2.2 Schema

Schema 是某一类模型的结构和语义约束定义。

例如：
- Domain Model Schema。
- Requirement Model Schema。
- API Model Schema。
- Data Model Schema。
- UI Model Schema。

Schema 必须定义模型允许出现的结构、类型、关系和约束。

### 2.3 Model

Model 是 Schema 的实例化结果。

Model 必须遵守对应 Schema 的约束，但不应将 Schema 定义复制进每个 Model Content。

### 2.4 JSON Schema 的定位

首期可以借鉴 JSON Schema 的结构约束能力，或通过适配方式复用其部分验证能力。

但必须明确：

**JSON Schema 不等于 Modlattice Schema。**

Modlattice Schema 还需要支持：

- 领域对象类型。
- 模型间引用。
- 语义约束。
- 生命周期约束。
- 版本兼容性。
- 模型层级和类型体系。
- 跨模型一致性验证。

JSON Schema 只能作为结构验证的基础工具之一。

B05 投影口径（MLT-ADR-024 §Decision 5）：`TypeRef → JSON Schema 2020-12` 的投影必须保留
`$defs`、组合分支（`anyOf` 等）与格式策略，且**只允许内部片段引用**；禁止网络与任意文件
的外部 `$ref`，对外部提供的 `jsonSchema` 载体同样执行该闸门。投影与领域判定**已知不等价**
时必须显式注记（如 Set 去重按 canonical 值而非 JSON 值），不得假装两层结论永远相同。

## 3. 整体运行时架构

```text
                 Model Runtime
                       |
       +---------------+----------------+
       |               |                |
   Schema Layer    Parsing Layer    Validation Layer
       |               |                |
  Schema Loader    Model Parser     Validation Engine
  Schema Resolver  Type Resolver    Constraint Evaluator
       |               |                |
       +---------------+----------------+
                       |
                Reference Resolver
                       |
                Model Repository Port
```

核心组件：

| 组件 | 职责 |
|---|---|
| Schema Loader | 加载 Schema 定义 |
| Schema Resolver | 解析 Schema 身份与版本 |
| Model Parser | 解析模型内容 |
| Type Resolver | 解析模型类型和字段类型 |
| Reference Resolver | 解析跨模型引用 |
| Validation Engine | 组织验证过程 |
| Constraint Evaluator | 执行约束规则 |
| Serializer | 规范化序列化 |

组件之间通过明确接口协作，避免形成单一的超大 Runtime 类型。

## 4. Schema Definition

Schema Definition 是 Schema 的正式内容表达。

建议结构：

```text
SchemaDefinition
├── Identity
│   └── SchemaId
├── Metadata
│   ├── Name
│   ├── Description
│   ├── Version
│   └── Status
├── ModelType
├── TypeDefinitions[]
├── RelationshipDefinitions[]
├── ConstraintDefinitions[]
└── ExtensionDefinitions[]
```

### 4.1 Schema Identity

Schema 必须具有独立且稳定的 SchemaId。

Schema 名称、版本标签和内容摘要不得替代 SchemaId。

### 4.2 Schema Version

Schema Version 用于区分 Schema 的正式定义版本。

Model Revision 必须明确引用所使用的 Schema 版本，不能只记录一个模糊的 Schema 名称。

### 4.3 Schema 生命周期

建议状态：

- DRAFT
- VALIDATING
- PUBLISHED
- DEPRECATED
- ARCHIVED

正式模型验证应优先使用已发布的 Schema。

已发布 Schema 不允许静默覆盖；修改必须产生新版本。

## 5. Meta-Model 与类型系统

### 5.1 类型系统目标

类型系统必须能够表达模型结构的基本语义，而不仅是 JSON 原始类型。

首期基础类型：

| 类型 | 语义 |
|---|---|
| String | 文本 |
| Integer | 整数 |
| Decimal | 精确数值 |
| Boolean | 布尔值 |
| Date | 日期 |
| DateTime | 日期时间 |
| Object | 结构化对象 |
| Array | 有序集合 |
| Enum | 有限枚举 |
| Reference | 对其他领域资产的引用 |

复杂领域类型可以在基础类型上扩展。

#### 5.1.1 类型全集与可声明形态（B05／MLT-ADR-024 收口）

上表的十类基础类型仍是**封闭词表**（ADR-018 已 ACCEPTED 结论不变）。MLT-ARCH-004 §5.2／
§5.4／§5.6 与 MLT-04-03 §5.2／§6 定义的扩展与组合形态不再是「未覆盖缺口」，而是
`TypeRef` 上**带结构参数的可声明形态**（共 13 个变体），且判定只有 schema 一份实现：

| 形态 | 必需结构参数 | 判定要点 |
|---|---|---|
| `Base`／`Array`／`Named` | Array 必须带元素类型 | 线形态逐字不变（旧契约字节与 canonical 摘要不得漂移） |
| `Number` | `min`／`max`／`integerOnly` | 有效数值 + 声明边界，不能只看能转成浮点；边界值本身不收 NaN／无穷，`min > max` **定义阶段即拒** |
| `Duration` | 无 | 完整受支持 ISO-8601 时段语法，不是前缀猜测 |
| `Identifier` | `rule`（UUID／ULID／业务编码含前缀与长度界） | 按声明规则校验，**不以非空文本代替** |
| `Uri` | `schemes` | RFC 3986 URI-reference；scheme 受声明列表限制 |
| `List`／`Set` | `of` + 基数上下界 | List 有序可重复；Set 按 ADR-017 canonical 值去重 |
| `Map` | `key` + `value` | 键在 JSON object 承载下不可表示为字符串时**定义阶段即拒** |
| `Record` | `fields` + `unknownFields` | 两者均为必填声明；未知字段策略不得「没写就等于放行」 |
| `Union` | `branches`（≥2）+ `discriminator` | 至少命中一个明确分支，并报告未命中分支的原因 |
| `Optional` | `of` + `nullable` + `absentAllowed` | 两轴分开：「允许 null」不等同于「可以缺省」 |

`DomainType` 不新增变体：它就是 `Named`，语义为「解析已注册定义**并执行其约束**」。
以上形态的判定**只能住在本 crate 的类型解析层**（§7.2）：能力 Handler、REST／CLI／MCP
投影均不得自写类型规则，只能委托或渲染结果（否则同一声明在不同入口结论分叉）。

### 5.2 字段定义

字段定义至少包含：

- Field Identity。
- Name。
- Type。
- Required。
- Description。
- Constraints。

字段必须具有稳定的内部身份，不能只依赖显示名称。

### 5.3 关系定义

Schema 应能够描述模型中的关系。

例如：

- Association。
- Composition。
- Aggregation。
- Dependency。
- Generalization。

关系类型应有明确语义，不能只以任意字符串表达。

## 6. Schema Loader 与 Resolver

### 6.1 Schema Loader

负责读取 Schema Definition，并构造内部 Schema 对象。

不负责：
- Schema 发布审批。
- Schema 持久化事务。
- 外部协议处理。

### 6.2 Schema Resolver

负责根据 SchemaId 和版本定位明确的 Schema 定义。

解析必须是确定性的。

禁止：
- 自动选择任意最新版本。
- 在版本缺失时静默回退。
- 将不兼容 Schema 当作兼容 Schema 使用。

当指定 Schema 版本不可用时，应返回明确错误。

## 7. Model Parser 与 Type Resolver

### 7.1 Model Parser

负责将 Model Content 解析为运行时可处理的结构。

解析过程应区分：

1. JSON 语法解析。
2. Model 基本结构识别。
3. Schema 绑定。
4. 类型解析。
5. 引用解析准备。

解析成功不代表模型已经通过语义验证。

### 7.2 Type Resolver

根据 Schema Definition 解析字段类型。

必须处理：
- 未知类型。
- 类型不匹配。
- 必填字段缺失。
- 非法枚举值。
- 集合元素类型错误。
- 不支持的类型扩展。

类型解析结果应保留足够的字段路径信息，便于错误定位。

B05 后本节的三条硬口径（MLT-ADR-024）：

1. **唯一领域引擎**：类型语义（包括扩展与集合形态）只在 `modlattice-schema` 的类型解析层
   实现一次；运行时／能力层的粗筛已全部迁回本层，Handler 只负责委托与结果渲染。
2. **有界递归**：引用深度上限默认 64，问题集合上限默认 1000；超限必须给出明确规则问题
   （含定位），不得无限遍历引用环，也不得静默截断后当作通过。
3. **可归因**：每条结论携带规则标识与版本，整体结论携带判定来源戳（见 §9.2 的 `Engine`）。

## 8. Reference Resolver

Reference Resolver 负责解析模型与其他领域资产之间的引用。

引用至少应区分：

- Model Reference。
- Requirement Reference。
- Schema Reference。
- Prototype Reference。
- Project Reference。

引用应基于稳定 ID，不应依赖显示名称或文件路径。

引用解析结果需要明确：
- 是否存在。
- 是否可访问。
- 是否版本匹配。
- 是否允许跨 Workspace 引用。
- 是否存在循环依赖。

权限拒绝和资源不存在必须保持不同错误语义，避免泄漏不可访问资源的信息。

首期可实现 Model Reference 和 Schema Reference 的基本解析，其余引用按领域模块逐步接入。

## 9. Validation Engine

### 9.1 验证层次

建议将验证分为四类：

| 层次 | 内容 |
|---|---|
| Syntax Validation | 内容格式合法 |
| Structural Validation | 符合 Schema 结构 |
| Semantic Validation | 满足领域语义规则 |
| Reference Validation | 引用完整、有效且符合约束 |

验证结果必须明确每一类验证的执行状态。

不能因为结构验证通过，就宣称整个模型有效。

### 9.2 Validation Result

建议结构：

```text
ValidationResult
├── ValidationId
├── ModelId
├── RevisionId
├── SchemaReference
├── Status
├── Issues[]
│   ├── Code
│   ├── Severity
│   ├── Message
│   ├── Location
│   └── RuleReference
├── StartedAt
└── CompletedAt
```

Severity：

- ERROR
- WARNING
- INFO

Status：

- PASSED
- FAILED
- PARTIAL
- NOT_EXECUTED

未执行的检查不能被记录为通过。

B05 补充（MLT-ADR-024 §Decision 5）：`ValidationResult` 必须携带**判定来源戳**，否则
历史结论无法回答「是谁、按哪版规则判的」（R-13 的可归因要求）：

```text
Engine
├── Dialect            JSON Schema 方言（声明层）
├── EngineVersion      实际执行判定的引擎／实现版本
├── SchemaVersion      被应用的 Schema 版本
└── Rules[]            规则清单（RuleId + RuleVersion），条数从实现实取而非文档常数
```

每条 `Issues[].RuleReference` 必须能回指到 `Rules[]` 中的实际条目；投影侧（如
`TypeRef → JSON Schema`）同样记录投影器标识与投影规则版本。

### 9.3 验证规则

验证规则应具有稳定身份和明确适用范围。

每条规则至少需要：
- Rule ID。
- Rule Type。
- Severity。
- Description。
- Evaluation Strategy。
- Version。

规则执行结果应可追踪。

## 10. 规范化序列化

Model Content 的摘要和持久化需要稳定的序列化结果。

首期必须解决：

- 对象键顺序稳定。
- 数值表达一致。
- 字符串编码一致。
- 空值与缺省值语义明确。
- Unicode 处理一致。
- 不将运行时临时字段混入内容。

建议采用经过验证的 JSON Canonicalization 实现作为候选方案。

具体实现应通过测试确认，不得直接假设普通 JSON 序列化输出具有确定性。

规范化内容用于：

1. ContentDigest。
2. Revision 内容校验。
3. 模型差异分析。
4. 生成输入复现。
5. 内容完整性检查。

## 11. Schema 兼容性与演进

Schema 版本升级必须评估对既有 Model 的影响。

至少区分：

- BACKWARD_COMPATIBLE
- FORWARD_COMPATIBLE
- BREAKING
- UNKNOWN

UNKNOWN 不得默认视为兼容。

Schema 迁移必须显式定义：
- Source Schema。
- Target Schema。
- Migration Rule。
- Migration Version。
- Migration Result。

迁移结果应产生新的 Model Revision，不得覆盖原始修订。

## 12. Rust 模块建议

```text
crates/modlattice-schema/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── definition/
    │   ├── schema_definition.rs
    │   └── schema_metadata.rs
    ├── identity/
    │   └── schema_id.rs
    ├── types/
    │   ├── type_definition.rs
    │   └── field_definition.rs
    ├── relationship/
    │   └── relationship_definition.rs
    ├── constraints/
    │   └── constraint_definition.rs
    ├── resolver/
    │   ├── schema_resolver.rs
    │   └── type_resolver.rs
    └── validation/
        ├── validation_result.rs
        └── validation_issue.rs
```

```text
crates/modlattice-runtime/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── loader/
    ├── parser/
    ├── resolver/
    ├── validation/
    └── serialization/
```

Schema 领域定义与 Runtime 执行机制应保持分离。

## 13. 依赖边界

- Schema 领域模块负责 Schema 的正式语义。
- Runtime 负责解析、执行和验证。
- Repository Port 提供资产读取能力。
- SQLite Adapter 负责实际持久化。
- Application Service 负责组织业务用例。

禁止 Runtime 直接操作 SQLite 数据库。

禁止 Schema Crate 依赖 MCP、REST、CLI 或 UI。

禁止将全部验证逻辑写进 Application Service。

## 14. 实施优先级

### P0

1. SchemaId 和 Schema Definition。
2. 基础类型系统。
3. Schema Loader。
4. Model Parser。
5. Type Resolver。
6. 基础结构验证。
7. Validation Result。
8. JSON 规范化序列化 PoC。

### P1

1. Reference Resolver。
2. 语义约束引擎。
3. Schema 兼容性分析。
4. Schema Migration。
5. 复杂关系约束。
6. 验证规则扩展机制。

## 15. 技术 PoC 要求

以下内容必须通过真实 PoC 验证后冻结：

| 验证项目 | 目标 |
|---|---|
| JSON Parsing | 解析性能与错误定位 |
| Type Resolution | 类型解析正确性 |
| JSON Validation | 结构约束覆盖度 |
| Canonicalization | 序列化确定性 |
| Reference Resolution | 跨模型引用正确性 |
| Schema Migration | 版本迁移可控性 |
| Large Model | 大模型资产处理能力 |

PoC 必须使用具有代表性的模型样例，不得只以空对象或简单字段作为验证依据。

## 16. 验收标准

- [ ] Schema 与 Model 的职责明确。
- [ ] SchemaId 和版本表达完整。
- [ ] 基础类型系统可表达核心模型结构。
- [ ] Model Parser 能区分语法解析与语义验证。
- [ ] Type Resolver 能识别类型错误。
- [ ] Validation Result 具有结构化问题定位。
- [ ] 引用使用稳定身份。
- [ ] Schema 缺失和版本不匹配不会静默回退。
- [ ] 规范化序列化具有确定性测试。
- [ ] Schema Migration 不覆盖原始 Revision。
- [ ] Runtime 不依赖具体数据库。
- [ ] 核心能力具有单元和集成测试。

所有验收结论必须由实际测试和 PoC 证据支持。

## 17. 与下一规范的衔接

下一份规范：

**MLT-IMPL-06《Model Repository 与版本机制实现规范》**

重点定义：
- Model Repository Port。
- SQLite Repository Adapter。
- Model、Revision、Version、Baseline 的持久化结构。
- 事务边界和并发控制。
- 数据库 Migration。
- 文件与数据库一致性。
- 内容摘要校验。
- 历史版本查询。
- Repository 测试与恢复策略。

MLT-IMPL-06 必须遵循本规范的 Schema 和 Model Runtime 契约，不能把数据库表结构作为领域对象定义的唯一来源。

---

**本规范结论：** Schema 定义模型的结构和语义规则，Model Runtime 负责解析、类型解析、引用解析与验证。JSON 是首期数据交换形式，但 Modlattice 必须保留独立的 Schema 语义体系和运行时能力。

