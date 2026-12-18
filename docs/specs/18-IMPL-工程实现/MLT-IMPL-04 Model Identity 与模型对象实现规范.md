

# MLT-IMPL-04 Model Identity 与模型对象实现规范

- **项目名称**：Modlattice
- **规范编号**：MLT-IMPL-04
- **规范版本**：1.0
- **所属阶段**：Implementation Foundation
- **文档状态**：设计基线
- **上游规范**：MLT-IMPL-02、MLT-IMPL-03、MLT-ARCH-003、MLT-ARCH-004、MLT-ARCH-005、MLT-ARCH-011

---

## 1. 目标与范围

本规范定义 Modlattice 核心模型资产的身份、对象结构、生命周期、修订、版本、基线及序列化规则。

Model 是 Modlattice 连接需求语义与软件工程实现的核心资产。它不是普通 JSON 文档，也不是数据库记录或代码生成输入参数。

核心目标：

1. 建立稳定的 Model Identity。
2. 明确 Model Metadata 与 Model Content 的边界。
3. 区分 Revision、Version 和 Baseline。
4. 定义模型生命周期和状态转换。
5. 建立模型与 Schema、Requirement、Project 的关联机制。
6. 为 Model Repository 和 Model Runtime 提供稳定对象契约。

本规范不负责定义完整 Schema 类型系统，也不负责模型持久化适配器的实现。

## 2. Model 的领域定位

Modlattice 的核心工程主链：

`Requirement → Model → Prototype → Project`

其中 Model 不是单一文档，而是具有身份、结构、语义、版本和追踪关系的正式领域资产。

Model 应具备：

- 独立身份。
- 明确类型。
- 关联 Schema。
- 可验证内容。
- 可追踪来源。
- 可演进修订。
- 正式版本。
- 基线归档。
- 可被 Agent 和领域能力访问。

### 2.1 Model 与其他资产的区别

| 对象 | 核心作用 |
|---|---|
| Requirement | 描述需要解决的问题和目标 |
| Model | 表达规范化的领域或软件语义 |
| Schema | 定义 Model 必须遵循的结构与语义规则 |
| Prototype | 提供工程实例化所需的工程原型 |
| Project | 承载持续演进的软件工程成果 |

Model 不包含 Prototype 的全部工程模板，也不直接等同于生成后的 Project。

## 3. Model 对象结构

Model 由四类信息组成：

1. Identity：身份信息。
2. Metadata：管理信息。
3. Content：模型语义内容。
4. Associations：外部关联关系。

概念结构：

```text
Model
├── Identity
│   └── ModelId
├── Metadata
│   ├── Name
│   ├── Description
│   ├── ModelType
│   ├── Status
│   ├── CreatedAt
│   └── UpdatedAt
├── Content
│   ├── SchemaReference
│   └── ModelPayload
└── Associations
    ├── RequirementReferences
    ├── ParentModelReferences
    └── RelatedModelReferences
```

上述结构是领域语义结构，不要求数据库采用完全相同的物理表结构。

## 4. Model Identity

### 4.1 身份规则

每个 Model 必须拥有唯一且稳定的 `ModelId`。

约束：

- 创建时分配。
- 生命周期内不可变。
- 不随名称修改而改变。
- 不随内容更新而改变。
- 不随 Schema 版本升级而改变。
- 不依赖文件路径或数据库主键。

ModelId 必须使用 MLT-IMPL-03 定义的强类型身份体系。

### 4.2 Identity 与名称的区别

| 属性 | 是否稳定 | 是否唯一 | 用途 |
|---|---|---|---|
| ModelId | 是 | 是 | 资产身份 |
| Name | 否 | 不保证全局唯一 | 人类识别 |
| Slug | 可变 | 按作用域约束 | 可读引用 |
| ContentDigest | 随内容变化 | 内容级别 | 完整性校验 |
| RevisionId | 每次修订独立 | 是 | 修订身份 |

禁止将 Name 或 Slug 作为 Model 的主身份。

## 5. Model Metadata

Model Metadata 描述模型的管理属性，不替代模型内容。

建议字段：

| 字段 | 类型 | 说明 |
|---|---|---|
| id | ModelId | 稳定身份 |
| name | ModelName | 模型名称 |
| description | Option<String> | 模型说明 |
| model_type | ModelType | 模型类型 |
| status | ModelStatus | 生命周期状态 |
| schema_id | SchemaId | 关联 Schema |
| created_at | Timestamp | 创建时间 |
| updated_at | Timestamp | 最近更新时间 |
| created_by | ActorId | 创建主体 |
| updated_by | ActorId | 最后修改主体 |

约束：

- Metadata 不应复制整个模型内容。
- 不应在 Metadata 中保存大量派生信息。
- 派生信息应明确计算来源和缓存策略。
- 关键元数据变更应产生可追踪修订。

## 6. ModelType 与模型层次

Modlattice 的五层模型体系：

1. Requirement Model
2. Domain Model
3. Software Model
4. Implementation Model
5. Project Instance

建议使用明确的类型枚举表达：

```rust
pub enum ModelLayer {
    Requirement,
    Domain,
    Software,
    Implementation,
}
```

Project Instance 是工程实例，不应简单地伪装为普通 ModelLayer。

同时，ModelType 用于表达具体模型类别，例如：
- Requirement Specification
- Domain Entity Model
- Domain Relationship Model
- API Model
- Component Model
- Data Model
- UI Model
- Deployment Model
- Implementation Structure Model

`ModelLayer` 表达模型所在层次，`ModelType` 表达具体模型类型，两者不得混为一谈。

首期模型类型注册机制应保持可扩展，避免每增加一种模型就修改所有核心运行时逻辑。

## 7. Model Content

### 7.1 内容定位

Model Content 是模型真正承载的语义数据。

首期采用 JSON 作为标准交换表达，但必须满足：

- 由 Schema 约束结构。
- 由领域规则约束语义。
- 支持跨模型引用。
- 支持规范化序列化。
- 支持内容摘要。
- 支持版本演进。

JSON 仅是内容表达格式，不是模型语义体系本身。

### 7.2 内容边界

Model Content 不应直接混入：
- 数据库内部字段。
- UI 临时状态。
- Agent 推理过程。
- MCP 请求上下文。
- 生成器运行日志。
- 本地文件绝对路径等部署相关数据。

这些信息应分别由运行上下文、Execution、Artifact 或 Project 管理。

### 7.3 内容校验

每份正式 Model Content 必须关联明确 Schema。

验证至少包括：
1. JSON 结构合法性。
2. Schema 版本匹配。
3. 必填字段检查。
4. 类型约束。
5. 引用完整性。
6. 领域不变量检查。

未通过验证的内容不能直接进入正式发布状态。

## 8. Model Revision

Revision 表示 Model 内容或受管理元数据的一次正式修订。

建议结构：

```text
ModelRevision
├── RevisionId
├── ModelId
├── RevisionNumber
├── SchemaReference
├── Content
├── ContentDigest
├── ChangeSummary
├── CreatedAt
└── CreatedBy
```

### 8.1 Revision 规则

- 每个 Model 拥有独立修订序列。
- RevisionNumber 在同一 Model 内递增。
- Revision 创建后不可原地修改。
- 修改内容必须产生新的 Revision。
- Revision 必须能够追溯到创建主体。
- Revision 必须保存所依据的 Schema 身份和版本。

Revision 是模型变化的历史记录，不等同于 Git Commit，也不等同于发布版本。

## 9. Model Version

Version 表示经过正式发布的模型版本。

它与 Revision 的区别：

| 维度 | Revision | Version |
|---|---|---|
| 语义 | 一次修订 | 正式发布版本 |
| 创建频率 | 可较高 | 按发布需要 |
| 是否不可变 | 是 | 是 |
| 是否用于发布引用 | 非主要用途 | 是 |
| 是否必须经过验证 | 按修订策略 | 必须满足发布门槛 |

建议结构：

```text
ModelVersion
├── VersionId
├── ModelId
├── VersionLabel
├── SourceRevisionId
├── ContentDigest
├── PublishedAt
├── PublishedBy
└── ReleaseNotes
```

Version 必须引用一个确定的 Revision，不能只保存一个版本号字符串。

首期版本标签可以采用语义化版本风格，但是否强制 SemVer 由后续版本治理规范决定。

## 10. Model Baseline

Baseline 表示某一范围内被明确确认的模型状态集合。

Baseline 不等于单个 Model Version。

例如，一个 TaskFlow 工程可能同时冻结：
- Requirement Model Version。
- Domain Model Version。
- Software Model Version。
- API Model Version。
- Implementation Model Version。

建议结构：

```text
ModelBaseline
├── BaselineId
├── Name
├── Description
├── Members[]
│   ├── ModelId
│   ├── RevisionId
│   ├── VersionId
│   └── ContentDigest
├── CreatedAt
└── CreatedBy
```

Baseline 约束：

- 创建后不可静默改变成员集合。
- 每个成员必须指向明确模型状态。
- 成员内容必须能够验证完整性。
- Baseline 应能够用于生成活动的可复现输入。
- 后续变化应创建新的 Baseline，而不是覆盖旧基线。

## 11. Revision、Version、Baseline 的关系

```text
Model
  |
  +---- Revision 1
  |
  +---- Revision 2
  |
  +---- Revision 3
           |
           +---- Version 1.0
           |
           +---- Version 1.1

ModelBaseline
  |
  +---- Model A / Version 1.0
  |
  +---- Model B / Revision 5
  |
  +---- Model C / Version 2.0
```

必须保持以下语义：

- Revision 记录变化。
- Version 表达正式发布。
- Baseline 固定一组模型状态。
- 三者不能合并为单一 `version` 字段。
- 任何工程生成活动必须能够追溯实际使用的模型状态。

## 12. Model 生命周期

建议状态：

| 状态 | 含义 |
|---|---|
| DRAFT | 草稿 |
| VALIDATING | 正在验证 |
| VALID | 验证通过 |
| PUBLISHED | 已发布 |
| DEPRECATED | 已弃用 |
| ARCHIVED | 已归档 |

建议状态转换：

```text
DRAFT
  |
  v
VALIDATING
  |
  +----> DRAFT
  |
  v
VALID
  |
  v
PUBLISHED
  |
  +----> DEPRECATED
  |
  v
ARCHIVED
```

说明：
- VALID 表示特定 Revision 的验证结果符合发布条件。
- PUBLISHED 表示正式版本已发布。
- DEPRECATED 表示不再推荐使用，但仍可追溯。
- ARCHIVED 表示停止日常使用，历史资产仍然保留。

状态转换必须由领域操作执行，不允许直接修改状态字段绕过规则。

## 13. Model 与其他领域资产的关联

### 13.1 Model 与 Requirement

Requirement Model 可以承载需求结构化结果。

其他层级的 Model 应能够追踪到其需求来源。

关系需要支持：
- Derived From
- Refines
- Satisfies
- Conflicts With
- Depends On

### 13.2 Model 与 Schema

每份 Model Revision 必须明确关联 Schema 及其版本。

Schema 更新不应静默改变已有 Revision 的语义。

### 13.3 Model 与 Project

Model 是 Project 工程生成的重要输入。

Project 必须记录：
- 使用的 Model Identity。
- 使用的 Revision 或 Version。
- 对应的 Schema 版本。
- 生成活动身份。

### 13.4 Model 与 Prototype

Model 不直接保存 Prototype 的全部实现细节。

模型到工程结构的转换通过 Prototype Mapping 完成。

## 14. Rust 模块建议

```text
crates/modlattice-model/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── identity/
    │   └── model_id.rs
    ├── entity/
    │   ├── model.rs
    │   └── model_metadata.rs
    ├── content/
    │   ├── model_content.rs
    │   └── content_digest.rs
    ├── revision/
    │   ├── revision.rs
    │   └── revision_number.rs
    ├── version/
    │   ├── model_version.rs
    │   └── version_label.rs
    ├── baseline/
    │   ├── model_baseline.rs
    │   └── baseline_member.rs
    ├── lifecycle/
    │   └── model_status.rs
    └── error/
        └── model_error.rs
```

具体文件拆分根据实际实现规模调整。

## 15. 实施优先级

### P0

1. ModelId 强类型身份。
2. Model Metadata。
3. Model Content 基础表达。
4. Model Revision。
5. ContentDigest。
6. Schema Reference。
7. 基础生命周期状态。
8. 单元测试。

### P1

1. Model Version。
2. Model Baseline。
3. Model 与 Requirement 的追踪关系。
4. Model 与 Project 的关联契约。
5. 版本发布规则。
6. 历史状态查询。

Version 与 Baseline 可以在后续阶段逐步实现，但其领域语义必须从一开始保持独立。

## 16. 验收标准

- [ ] ModelId 与名称彻底分离。
- [ ] Model Metadata 与 Content 分离。
- [ ] ModelType 与 ModelLayer 分离。
- [ ] Revision 创建后不可原地修改。
- [ ] Version 必须引用明确 Revision。
- [ ] Baseline 能固定多个模型状态。
- [ ] Revision、Version、Baseline 语义独立。
- [ ] Model Revision 明确 Schema 版本。
- [ ] Model 生命周期具有受控状态转换。
- [ ] 内容摘要具备确定性。
- [ ] 模型资产能够追踪来源和工程使用关系。
- [ ] 领域模块不依赖具体存储实现。
- [ ] 单元测试覆盖身份、版本和生命周期规则。

验收必须附带真实代码和测试证据。

## 17. 与下一规范的衔接

下一份规范：

**MLT-IMPL-05《Schema 与 Model Runtime 实现规范》**

重点定义：
- Schema Definition 与 Schema Identity。
- Meta-Model 和 Schema 的关系。
- Schema 类型系统。
- Schema Loader 与 Resolver。
- Model Parser 和 Type Resolver。
- Model Validation。
- 模型引用解析。
- 规范化序列化。
- Schema 兼容性和版本演进。
- Rust Runtime 组件边界及测试要求。

MLT-IMPL-05 应基于本规范建立的 Model 对象结构与 Revision 机制实现运行时，不得把 JSON Schema 直接等同于完整 Modlattice Schema。

---

**本规范结论：** Model 是拥有稳定身份、结构化内容、Schema 约束、修订历史和正式版本的领域资产。Revision、Version 与 Baseline 必须保持独立语义，确保模型能够被验证、追踪、复现和持续演进。

