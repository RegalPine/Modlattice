

# MLT-IMPL-03 Domain Kernel 与基础领域类型实现规范

- **项目名称**：Modlattice
- **规范编号**：MLT-IMPL-03
- **规范版本**：1.0
- **所属阶段**：Implementation Foundation
- **文档状态**：设计基线
- **上游规范**：MLT-IMPL-01、MLT-IMPL-02、MLT-ARCH-003、MLT-ARCH-005、MLT-ARCH-011、MLT-ARCH-012

---

## 1. 目标与范围

本规范定义 Modlattice Domain Kernel 的职责、基础领域类型、身份表达、错误体系、领域事件及执行上下文。

Domain Kernel 是 Modlattice 领域模型的基础，不是通用工具库，也不是所有业务模块的集中容器。

核心目标：

1. 建立稳定的领域身份体系。
2. 定义核心领域对象的基础表达。
3. 统一领域错误与领域事件契约。
4. 建立领域操作所需的基础上下文。
5. 为 Model、Schema、Prototype、Project 等领域模块提供基础类型。
6. 确保领域核心不依赖具体基础设施和协议。

本规范不实现具体 Model、Schema、Prototype 的完整业务对象；这些对象由后续规范定义。

## 2. Domain Kernel 的定位

Domain Kernel 位于领域核心最底层，为上层领域模块提供稳定的基础语义。

```text
                Application Layer
                        |
          +-------------+-------------+
          |             |             |
        Model         Schema      Capability
          |             |             |
          +-------------+-------------+
                        |
                  Domain Kernel
                        |
                 Rust Standard Library
```

Domain Kernel 不应承担：
- 数据库访问。
- 文件读写。
- HTTP 请求处理。
- MCP 协议实现。
- CLI 参数解析。
- UI 状态管理。
- Agent 推理和 Prompt 管理。
- 工程代码生成。

这些能力应由相应模块实现。

## 3. 核心领域对象分类

Modlattice 的核心资产包括：

| 对象 | 语义 | 所属领域 |
|---|---|---|
| Requirement | 用户需求及其结构化表达 | Requirement |
| Model | 规范化模型资产 | Model |
| Schema | 模型结构与语义约束 | Schema |
| Prototype | 软件工程原型资产 | Prototype |
| Project | 持续演进的软件工程资产 | Project |
| Execution | 一次受控能力执行记录 | Execution |
| Artifact | 可追踪的工程或模型产物 | Traceability |

Domain Kernel 仅定义上述对象所需的基础标识和通用契约，不直接实现全部对象。

## 4. 领域身份体系

### 4.1 身份设计原则

所有需要独立生命周期管理的领域对象必须拥有稳定身份。

身份必须满足：

- 创建后保持稳定。
- 不依赖对象显示名称。
- 不依赖数据库自增主键。
- 不因对象内容变化而改变。
- 能够跨 Revision、Version 和 Workspace 引用。
- 能够用于追踪、关联和权限判断。

名称、路径、标题和内容摘要均不能代替领域身份。

### 4.2 EntityId

建议使用强类型标识，而不是所有对象共享无差别的字符串。

概念示例：

```rust
pub struct EntityId(String);
```

实际实现应优先采用领域对象专属的 Newtype：

```rust
pub struct ModelId(EntityId);
pub struct SchemaId(EntityId);
pub struct PrototypeId(EntityId);
pub struct ProjectId(EntityId);
pub struct RequirementId(EntityId);
pub struct ExecutionId(EntityId);
pub struct ArtifactId(EntityId);
```

约束：
- 不允许将不同类型 ID 随意混用。
- ID 必须提供受控构造入口。
- 外部输入必须经过格式验证。
- ID 的序列化格式应稳定。
- 不允许通过对象名称推导身份。

具体 ID 编码方案由技术 PoC 确定。

### 4.3 WorkspaceId

Workspace 是工程资产和执行活动的操作边界。

`WorkspaceId` 用于标识 Workspace，不等同于 ProjectId。

一个 Workspace 可以管理多个 Project；一个 Project 的实际归属和跨 Workspace 共享规则必须由 Project 领域规范明确。

### 4.4 ActorId

Actor 表示发起领域操作的主体身份。

主体类型包括：

- USER
- AGENT
- SERVICE
- MCP_CLIENT
- SYSTEM
- CLI_CLIENT

ActorId 只表达主体身份，不代表授权结果。

权限检查由安全与治理模块负责。

## 5. 核心值对象

Domain Kernel 可定义以下基础值对象：

| 类型 | 作用 |
|---|---|
| EntityId | 通用实体身份基础 |
| WorkspaceId | Workspace 身份 |
| ActorId | 操作主体身份 |
| CorrelationId | 跨操作关联标识 |
| ExecutionId | 执行活动身份 |
| Timestamp | 统一时间表达 |
| ContentDigest | 内容完整性摘要 |
| RevisionNumber | 修订序号基础类型 |

这些类型应具备：
- 明确的语义。
- 有效性约束。
- 可比较能力（适用时）。
- 稳定序列化能力。
- 可测试的构造与验证逻辑。

不得为了追求抽象而建立没有独立语义的包装类型。

## 6. 实体、值对象与领域事件

### 6.1 Entity

Entity 具有稳定身份，其属性可以随生命周期变化。

例如：
- Model
- Schema
- Prototype
- Project

Entity 相等性原则上由身份决定，而不是由全部属性决定。

### 6.2 Value Object

Value Object 由其值定义，不拥有独立生命周期身份。

例如：
- Model Name
- Version Label
- Content Digest
- Validation Severity

值对象应尽量不可变。

### 6.3 Domain Event

Domain Event 表示已经发生的领域事实。

事件示例：

- ModelCreated
- ModelUpdated
- ModelRevisionCreated
- SchemaPublished
- PrototypeRegistered
- ProjectGenerated

事件必须表达事实，不应将尚未发生的命令包装成事件。

例如：
- `CreateModel` 是命令。
- `ModelCreated` 是事件。

Domain Kernel 提供基础事件契约，具体事件由所属领域模块定义。

## 7. 领域错误体系

领域错误必须结构化表达。

建议区分：

| 错误类别 | 含义 |
|---|---|
| InvalidIdentity | 身份格式或值无效 |
| InvalidState | 对象当前状态不允许执行操作 |
| InvariantViolation | 违反领域不变量 |
| EntityNotFound | 指定实体不存在 |
| Conflict | 状态或版本冲突 |
| UnsupportedOperation | 当前领域对象不支持该操作 |

上述类型是 Domain Kernel 的内部错误类型，不直接作为对外错误分类使用。对外返回时必须映射为 MLT-14-01 §9.3 的错误分类和 MLT-ARCH-014 §8.3 的稳定错误代码。

错误设计要求：

1. 错误类型具有明确语义。
2. 不以日志字符串作为错误协议。
3. 不暴露数据库驱动内部错误。
4. 不将权限拒绝伪装成普通领域错误。
5. 基础设施错误由适配层转换为应用可理解的错误。
6. 对外错误响应由 API/MCP 等协议适配层负责映射。

Rust 实现可采用枚举表达领域错误，并通过统一错误接口支持上层组合。

## 8. ExecutionContext

ExecutionContext 用于描述一次受控操作所处的上下文。

建议字段：

| 字段 | 类型语义 | 说明 |
|---|---|---|
| execution_id | ExecutionId | 本次执行身份 |
| correlation_id | CorrelationId | 跨操作关联标识 |
| actor_id | ActorId | 发起操作的主体 |
| actor_type | ActorType | 主体类型 |
| workspace_id | WorkspaceId | Workspace 边界 |
| project_id | Option<ProjectId> | 可选 Project |
| workflow_id | Option<WorkflowId> | 可选工作流 |
| timestamp | Timestamp | 操作时间 |
| trace_context | TraceContext | 追踪上下文 |

设计约束：

- ExecutionContext 不等于授权上下文。
- Actor 身份不等于权限授予。
- 租户信息、委托关系和风险审批由安全治理模块进一步扩展。
- Domain Kernel 不直接依赖 Agent 或 MCP SDK。
- 不允许将完整 HTTP Request 或 CLI 参数对象塞入 ExecutionContext。

## 9. 时间与内容摘要

### 9.1 时间表达

领域时间应统一使用明确的时间语义。

至少区分：
- 创建时间。
- 更新时间。
- 业务生效时间。
- 执行时间。

推荐使用 UTC 时间作为内部标准，展示层负责本地化。

时间类型应避免依赖系统本地时区产生隐式差异。

### 9.2 ContentDigest

ContentDigest 用于验证内容完整性和识别内容变化。

首期建议采用 SHA-256 作为候选算法。

需要区分：

- Entity Identity：对象是谁。
- Content Digest：内容是什么。
- Revision Identity：具体哪次修订。
- Version Identity：正式发布的版本。

内容变化不能导致 Entity Identity 变化。

摘要计算必须建立在规范化序列化内容之上，否则字段顺序等表达差异可能导致摘要不稳定。

## 10. Rust 模块组织

建议结构：

```text
crates/modlattice-kernel/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── identity/
    │   ├── mod.rs
    │   ├── entity_id.rs
    │   ├── model_id.rs
    │   ├── schema_id.rs
    │   ├── project_id.rs
    │   └── workspace_id.rs
    ├── context/
    │   ├── mod.rs
    │   └── execution_context.rs
    ├── value/
    │   ├── mod.rs
    │   ├── timestamp.rs
    │   └── content_digest.rs
    ├── error/
    │   ├── mod.rs
    │   └── domain_error.rs
    └── event/
        ├── mod.rs
        └── domain_event.rs
```

模块可根据实际类型数量调整，不要求为了目录结构而拆分微小文件。

## 11. 公共 API 示例

以下仅用于说明接口风格：

```rust
pub trait Identifiable {
    type Id;

    fn id(&self) -> &Self::Id;
}

pub trait DomainEvent {
    fn event_type(&self) -> &'static str;
}
```

公共 API 约束：
- 不暴露内部可变状态。
- 不将具体存储实现放入领域接口。
- 避免无必要的泛型和动态分发。
- 不预先设计没有真实调用场景的复杂继承式抽象。
- 接口应服务于真实领域行为，而不是仅追求形式统一。

## 12. 测试要求

Domain Kernel 必须覆盖：

1. 不同领域 ID 类型不能混用。
2. ID 格式验证。
3. ID 序列化与反序列化一致性。
4. 值对象相等性。
5. ExecutionContext 必填字段验证。
6. 时间表达的一致性。
7. ContentDigest 的确定性。
8. 领域错误分类。
9. 领域事件类型表达。
10. 公共 API 可用性。

对身份、摘要和序列化等关键基础类型，应增加属性测试或边界测试。

## 13. 实施优先级

### P0

- 建立领域身份基础类型。
- 实现 WorkspaceId、ActorId、CorrelationId、ExecutionId。
- 建立领域错误基础表达。
- 建立 ExecutionContext。
- 建立 Timestamp 和 ContentDigest。
- 建立基础单元测试。

### P1

- 补充领域事件契约。
- 完善各领域专属 ID 类型。
- 增加属性测试。
- 增加序列化兼容性测试。
- 建立公共 API 文档。

## 14. 验收标准

- [ ] Domain Kernel 不依赖基础设施模块。
- [ ] 核心身份类型具有强类型约束。
- [ ] Entity Identity 与 Content Digest 分离。
- [ ] Entity 与 Value Object 的语义明确。
- [ ] 领域错误采用结构化表达。
- [ ] ExecutionContext 不混入协议和授权实现。
- [ ] 时间语义明确。
- [ ] 领域事件表达已发生事实。
- [ ] 公共 API 受到可见性控制。
- [ ] 单元测试覆盖关键边界。
- [ ] Workspace 编译和质量门禁通过。

未取得实际测试证据前，不得将验收状态标记为通过。

## 15. 与下一规范的衔接

下一份规范：

**MLT-IMPL-04《Model Identity 与模型对象实现规范》**

重点定义：
- Model 的领域本体和对象结构。
- Model Identity 与 Model Metadata。
- Model Revision、Version、Baseline 的关系。
- Model 生命周期与状态转换。
- Model 内容表达和规范化序列化。
- Model 与 Schema 的关联。
- Model 与 Requirement 的追踪关系。
- Rust 领域对象实现与测试策略。

MLT-IMPL-04 必须继承本规范的强类型身份体系，不得重新引入以名称、路径或数据库主键代替 Model Identity 的设计。

---

**本规范结论：** Domain Kernel 负责稳定的领域身份、基础值对象、领域错误、事件契约和执行上下文。它为 Modlattice 各领域模块提供共同基础，但不承载具体业务模块和基础设施实现。

