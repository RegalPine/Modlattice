# MLT-ARCH-003：领域内核与统一模型运行时架构

- 产品：Modlattice
- 系列：Architecture Refinement
- 文档编号：MLT-ARCH-003
- 版本：1.0.0
- 状态：Draft
- 上游架构：MLT-ARCH-001、MLT-ARCH-002
- 规范基线：Specification Baseline 1.0

---

## 1. 设计目标

本规范定义 Modlattice Domain Kernel 与 Unified Model Runtime 的内部结构、职责边界、运行机制和核心交互契约。

设计目标：

1. 建立独立于 Agent 和 UI 的正式领域内核。
2. 建立统一模型实例管理机制。
3. 使不同类型模型遵循统一元模型和 Schema 约束。
4. 提供模型创建、读取、修改、验证和保存能力。
5. 支持跨模型关系和引用解析。
6. 支持模型版本、基线及变更追踪。
7. 为 Mapping、Prototype 和 Generator 提供稳定的模型访问能力。

核心原则：

**Agent 负责理解和提出模型变更，Domain Kernel 负责判断变更是否合法，Model Runtime 负责执行模型操作。**

## 2. 核心概念

### 2.1 Domain Kernel

Domain Kernel 是 Modlattice 核心领域规则的执行主体。

负责维护：
- 领域对象不变量。
- 模型身份规则。
- 模型关系规则。
- Schema 约束。
- 模型生命周期规则。
- 领域操作规则。
- 领域事件语义。

Domain Kernel 不负责：
- 自然语言理解。
- LLM 推理。
- MCP 协议处理。
- UI 状态管理。
- 具体数据库操作。
- 代码模板渲染。

### 2.2 Unified Model Runtime

Unified Model Runtime 是模型资产的统一运行环境。

负责：
- 加载模型。
- 解析模型表达。
- 识别模型类型。
- 解析 Schema。
- 构建模型对象。
- 执行模型操作。
- 解析模型关系。
- 执行结构验证。
- 序列化模型。
- 协调模型持久化。

### 2.3 Model Instance

Model Instance 是符合指定 Schema 的正式模型实例。

每个模型实例至少具有：

- model_id
- model_type
- schema_reference
- model_version
- revision
- content
- metadata
- lifecycle_state

模型实例不能仅以文件名或 JSON 对象身份进行识别。

### 2.4 Model Document

Model Document 是模型内容的一种序列化表达形式。

首期以 JSON 作为标准表达格式。

必须区分：

- Model Instance：领域意义上的模型资产。
- Model Document：模型的序列化表达。
- Model Schema：约束模型结构和语义的定义。
- Model Repository：模型资产的持久化管理机制。

JSON 文件本身不等于完整的 Model Instance。

## 3. Domain Kernel 架构

### 3.1 逻辑结构

```mermaid
flowchart TB
    APP["Application Services"]

    subgraph KERNEL["Domain Kernel"]
        CORE["Domain Core"]
        MODEL["Model Domain"]
        SCHEMA["Schema Domain"]
        REL["Relationship Domain"]
        LIFECYCLE["Lifecycle Domain"]
        POLICY["Domain Policy"]
    end

    subgraph RUNTIME["Unified Model Runtime"]
        LOADER["Model Loader"]
        RESOLVER["Type & Reference Resolver"]
        ENGINE["Model Operation Engine"]
        VALIDATOR["Validation Coordinator"]
        SERIALIZER["Serialization Engine"]
    end

    REPO["Model Repository Port"]
    EVENT["Domain Event Port"]

    APP --> CORE
    CORE --> MODEL
    CORE --> SCHEMA
    CORE --> REL
    CORE --> LIFECYCLE
    CORE --> POLICY

    APP --> LOADER
    LOADER --> RESOLVER
    RESOLVER --> ENGINE
    ENGINE --> VALIDATOR
    ENGINE --> SERIALIZER

    ENGINE --> REPO
    CORE --> EVENT
```

该图表示逻辑组件关系，不要求所有组件都作为独立进程或独立软件包。

### 3.2 Domain Core

Domain Core 提供统一领域规则入口。

主要职责：

- 领域对象创建。
- 领域对象身份验证。
- 领域不变量检查。
- 领域状态转换。
- 领域关系一致性维护。
- 领域事件产生。

### 3.3 Model Domain

Model Domain 管理模型资产的领域语义。

主要职责：

- Model Identity。
- Model Type。
- Model Metadata。
- Model Relationship。
- Model Lifecycle。
- Model Revision。
- Model Baseline。

### 3.4 Schema Domain

Schema Domain 管理 Schema 资产及其领域规则。

主要职责：

- Schema Identity。
- Schema Version。
- Schema Type。
- Schema Compatibility。
- Schema Lifecycle。
- Schema Reference。

Schema 的具体语法和类型执行机制由 MLT-ARCH-004 定义。

### 3.5 Relationship Domain

负责模型间关系和引用的正式管理。

包括：

- Parent-Child。
- Association。
- Dependency。
- Reference。
- Derivation。
- Traceability。

关系必须具有明确的语义类型，不允许把所有关联都处理成无类型 ID 引用。

## 4. 统一模型运行时架构

### 4.1 Runtime 组成

| 组件 | 职责 |
|---|---|
| Model Loader | 加载模型表达 |
| Model Parser | 解析模型文档 |
| Type Resolver | 识别模型类型 |
| Schema Resolver | 定位模型适用的 Schema |
| Reference Resolver | 解析跨模型引用 |
| Model Operation Engine | 执行模型操作 |
| Validation Coordinator | 协调模型验证 |
| Model Serializer | 序列化模型 |
| Model Repository Port | 提供持久化访问接口 |
| Model Change Tracker | 记录模型变更 |
| Domain Event Publisher | 发布领域事件 |

### 4.2 运行时执行原则

模型操作必须遵循：

`Load → Parse → Resolve → Validate → Execute → Validate → Persist → Publish`

具体步骤：

1. 加载目标模型及其元数据。
2. 解析模型表达。
3. 确认模型类型。
4. 定位 Schema 版本。
5. 解析必要引用。
6. 检查输入状态和操作权限。
7. 执行领域操作。
8. 检查变更后的结构和领域约束。
9. 持久化模型和 Revision。
10. 发布必要的领域事件。

如果任一强制检查失败，操作必须失败，不得产生部分成功的模型状态。

## 5. 模型统一身份机制

### 5.1 Model Identity

每个模型必须具有全局唯一且稳定的 `model_id`。

建议采用 UUID 或同等级别的唯一标识机制。

标识规则：

- 创建后不因模型重命名而变化。
- 不依赖文件路径。
- 不依赖模型显示名称。
- 模型移动或模块重组不改变身份。
- 删除后不得将旧身份分配给其他模型。

### 5.2 Model Type

`model_type` 标识模型所属类型。

例如：

- requirement
- domain
- software
- implementation

模型类型必须能够关联到正式 Schema 定义。

### 5.3 Schema Reference

模型必须明确记录其 Schema 引用。

逻辑结构：

```json
{
  "schema_ref": {
    "schema_id": "schema.domain-model",
    "version": "1.0.0"
  }
}
```

实际 Schema 标识和版本规则由 MLT-ARCH-004 细化。

## 6. 模型操作契约

### 6.1 核心操作

Model Runtime 至少提供以下操作：

| 操作 | 说明 |
|---|---|
| create | 创建模型 |
| load | 加载模型 |
| inspect | 获取模型结构和元数据 |
| update | 修改模型 |
| validate | 验证模型 |
| clone | 创建模型副本 |
| compare | 比较两个模型版本 |
| resolve | 解析模型引用 |
| serialize | 序列化模型 |
| save | 持久化模型 |
| delete | 按生命周期策略删除模型 |

所有操作必须经过统一领域规则。

### 6.2 Create

创建模型时必须检查：

- 模型类型是否注册。
- Schema 是否存在。
- Schema 版本是否可用。
- 初始内容是否符合约束。
- 创建主体是否具有权限。
- 模型身份是否唯一。

### 6.3 Update

更新操作必须明确：

- 目标模型。
- 当前 Revision。
- 变更内容。
- 变更主体。
- 变更原因。
- 变更来源。
- 预期目标版本。

不得默认无条件覆盖现有模型。

建议采用乐观并发控制：

`expected_revision == current_revision`

不一致时返回并发冲突，要求调用方重新加载和处理。

### 6.4 Delete

模型删除必须受到引用完整性和生命周期策略约束。

存在被其他正式资产引用的模型时，不得直接物理删除。

优先采用逻辑删除或归档机制。

## 7. 模型操作事务机制

### 7.1 操作原子性

一次模型修改必须具有原子性。

以下操作应处于统一的一致性边界：

- 当前模型内容更新。
- Revision 创建。
- 变更元数据记录。
- 必要的引用关系更新。

不能出现模型内容已经更新，但 Revision 丢失的情况。

### 7.2 领域事件

模型操作成功后可以产生：

- ModelCreated。
- ModelUpdated。
- ModelValidated。
- ModelRevisionCreated。
- ModelBaselineCreated。
- ModelArchived。

事件必须携带：

- event_id
- event_type
- aggregate_id
- revision
- occurred_at
- correlation_id
- actor_id

事件用于驱动后续追踪、索引、Workflow 和通知。

### 7.3 事件一致性

领域状态与待发布事件应采用可靠的一致性机制。

首期可以评估 Transactional Outbox，或在单体本地环境中采用具备恢复能力的持久化事件记录。

不得仅依赖内存事件总线承载不可丢失的关键业务事件。

## 8. 模型关系与引用解析

### 8.1 引用表达

跨模型引用必须具有明确目标身份。

建议结构：

```json
{
  "reference": {
    "target_model_id": "model-123",
    "target_element_id": "element-456",
    "relationship_type": "depends_on"
  }
}
```

### 8.2 Reference Resolver

负责：

1. 检查目标模型是否存在。
2. 检查目标元素是否存在。
3. 检查引用关系类型。
4. 检查引用是否允许跨模型或跨版本。
5. 检查循环依赖策略。
6. 返回结构化解析结果。

### 8.3 引用完整性

模型保存前必须执行必要的引用完整性检查。

外部模型暂时不可访问时，应区分：

- Invalid Reference。
- Unresolved Reference。
- External Reference Unavailable。

不能把所有解析失败都解释为模型无效。

## 9. 模型版本与 Revision 协作

Model Runtime 必须与模型版本管理机制集成。

明确区分：

- Revision：模型内容的一次变更记录。
- Version：模型发布或版本标识。
- Baseline：一组被确认的模型版本集合。

每次成功的模型变更必须产生可追踪 Revision。

版本发布和 Baseline 创建应由独立应用用例控制。

Model Runtime 不得将普通保存操作自动等同于发布版本。

具体存储机制由 MLT-ARCH-005 细化。

## 10. 错误处理

Model Runtime 应提供结构化错误。

| 错误代码 | 含义 |
|---|---|
| MODEL_NOT_FOUND | 模型不存在 |
| MODEL_TYPE_UNKNOWN | 未注册的模型类型 |
| SCHEMA_NOT_FOUND | Schema 不存在 |
| SCHEMA_VERSION_UNSUPPORTED | Schema 版本不可用 |
| MODEL_VALIDATION_FAILED | 模型验证失败 |
| MODEL_REFERENCE_INVALID | 引用无效 |
| MODEL_REFERENCE_UNRESOLVED | 引用无法解析 |
| MODEL_REVISION_CONFLICT | Revision 并发冲突 |
| MODEL_STATE_INVALID | 当前模型状态不允许该操作 |
| MODEL_PERSISTENCE_FAILED | 模型持久化失败 |

错误应包含必要的模型标识、属性路径、约束信息和执行关联标识，但不得泄露敏感内容。

## 11. 安全边界

1. Model Runtime 不接受未经授权的任意写入。
2. 模型内容必须经过 Schema 和领域规则检查。
3. Agent 不得直接修改模型仓库文件。
4. 外部文件导入必须经过格式解析和安全检查。
5. 模型引用解析必须遵守访问权限。
6. 模型修改必须记录执行主体。
7. Revision 和审计记录不得被普通模型更新操作覆盖。
8. 删除、覆盖和批量变更必须执行额外策略检查。

## 12. 首期实施范围

### P0：必须实现

- 统一 Model Identity。
- Model Type 注册。
- JSON Model Document 解析。
- Schema 关联。
- 模型创建、读取、更新和保存。
- Revision 记录。
- 基础引用解析。
- 结构验证集成。
- 乐观并发控制。
- 结构化错误。
- 基本领域事件。

### P1：后续实现

- 高级跨模型查询。
- 复杂派生关系。
- 大规模模型图分析。
- 多模型事务协调。
- 模型增量加载。
- 高级事件重放。

## 13. 验收标准

- [ ] Domain Kernel 不依赖 Agent 和 MCP SDK。
- [ ] Model Runtime 能够加载正式模型资产。
- [ ] 模型具有稳定身份和类型。
- [ ] 模型必须关联正式 Schema。
- [ ] 模型创建和更新经过约束验证。
- [ ] Revision 与模型变更保持一致。
- [ ] 并发修改能够检测冲突。
- [ ] 跨模型引用能够解析。
- [ ] 引用失效能够产生明确错误。
- [ ] 模型保存具备原子性。
- [ ] 领域事件能够可靠记录。
- [ ] Agent 无法绕过正式模型运行时直接写入。
- [ ] 支持 TaskFlow Golden Project 的模型创建与演进。

## 14. 后续架构依赖

| 文档 | 依赖内容 |
|---|---|
| MLT-ARCH-004 | Schema Resolver、类型系统、模型解析和约束执行 |
| MLT-ARCH-005 | Model Repository Port、Revision、Baseline 和事务机制 |
| MLT-ARCH-006 | Model Application 与 Domain Kernel 的调用关系 |
| MLT-ARCH-007 | Agent 对模型操作能力的受控访问 |
| MLT-ARCH-009 | Mapping Runtime 对模型读取和转换的依赖 |
| MLT-ARCH-011 | Revision、领域事件和执行追踪 |

---

**架构结论：** Domain Kernel 是 Modlattice 领域规则的权威主体，Unified Model Runtime 是正式模型资产的执行环境。Agent 只能通过受控应用能力操作模型，任何模型变更都必须经过身份、Schema、领域规则、版本和持久化机制的统一管理。