

# MLT-IMPL-07 Capability Registry 与 Executor 实现规范

- **项目：** Modlattice
- **阶段：** Implementation Foundation
- **文档编号：** MLT-IMPL-07
- **版本：** 1.0
- **状态：** 实施基线
- **前置规范：** MLT-IMPL-02、MLT-IMPL-03、MLT-IMPL-04、MLT-IMPL-05、MLT-IMPL-06、MLT-ARCH-006、MLT-ARCH-007、MLT-ARCH-012、MLT-ARCH-014

---

## 1. 目标与范围

本规范定义 Modlattice 统一能力注册、发现和执行机制，建立 Capability Registry 与 Capability Executor 的工程实现基础。

核心目标：

1. 为领域能力建立稳定、可识别、可版本化的正式定义。
2. 提供统一的能力注册、发现和解析机制。
3. 所有正式能力通过统一 Executor 执行。
4. 统一执行上下文、权限检查、风险控制、生命周期和执行记录。
5. 为 MCP、REST、CLI 和 Workflow 提供共享的能力调用入口。

本规范不负责：

- Agent 自主规划和推理。
- MCP 协议本身的实现。
- 业务领域规则的具体实现。
- 完整分布式任务调度系统。
- 通用脚本执行或任意代码执行平台。

## 2. 核心领域概念

必须严格区分以下对象：

| 概念 | 定义 |
|---|---|
| Capability | Modlattice 对外提供的正式业务能力 |
| Capability Definition | 能力的完整声明及契约 |
| Capability Registration | 能力在 Registry 中的注册记录 |
| Capability Registry | 能力定义的注册、发现和版本解析入口 |
| Capability Handler | 能力对应的实际执行实现 |
| Capability Executor | 统一执行入口及生命周期协调器 |
| Execution | 一次具体能力执行 |
| Execution Record | 执行过程的结构化记录 |
| Execution Evidence | 执行产生的实际证据 |

这些概念不能合并为一个普通函数注册表。

## 3. Capability Definition

### 3.1 身份

每项 Capability 必须具有稳定标识：

`capability_id`

建议使用领域命名空间：

- `requirement.analyze`
- `model.create`
- `model.validate`
- `schema.resolve`
- `prototype.discover`
- `engineering.generate`
- `project.verify`

Capability ID 一经正式发布，不应因实现类或 API 路径变化而改变。

### 3.2 定义结构

Capability Definition 至少包含：

| 字段 | 说明 |
|---|---|
| capability_id | 稳定能力标识 |
| name | 能力名称 |
| description | 能力语义说明 |
| category | 能力分类 |
| version | 能力契约版本 |
| input_schema | 输入契约 |
| output_schema | 输出契约 |
| risk_level | 风险等级 |
| permission_requirement | 权限要求 |
| execution_mode | 执行模式 |
| idempotency | 幂等策略 |
| timeout_policy | 超时策略 |
| status | 定义状态 |
| metadata | 扩展元数据 |

定义对象必须可序列化、可校验、可版本化。

### 3.3 分类

首期建议支持：

- REQUIREMENT
- MODEL
- SCHEMA
- MAPPING
- PROTOTYPE
- ENGINEERING
- PROJECT
- SYSTEM

分类用于发现和治理，不应代替能力本身的语义标识。

### 3.4 契约版本

Capability Version 用于管理能力接口契约，不等同于程序发布版本。

建议采用语义版本：

`MAJOR.MINOR.PATCH`

兼容性判断：

- MAJOR：不兼容变更。
- MINOR：向后兼容的能力扩展。
- PATCH：不改变契约语义的修订。

执行请求必须明确解析到具体能力版本，不能依赖不确定的默认版本。

## 4. Capability Registry

### 4.1 职责

Registry 是 Capability Definition 的正式管理入口，负责：

1. 注册能力定义。
2. 更新能力定义。
3. 注销或停用能力。
4. 查询能力详情。
5. 按条件发现能力。
6. 解析能力版本。
7. 检查定义和实现之间的关联状态。

Registry 不执行具体业务逻辑，也不负责授权决策。

### 4.2 注册规则

注册时必须检查：

- Capability ID 是否合法。
- 定义结构是否完整。
- 输入输出 Schema 是否有效。
- 版本是否冲突。
- 风险等级是否明确。
- 权限要求是否存在。
- 对应 Handler 是否可解析。

同一 Capability ID 和 Version 不允许静默覆盖。

正式发布的定义应视为不可变契约。修改契约时创建新版本。

### 4.3 生命周期

建议状态：

- DRAFT：草稿。
- REGISTERED：已注册。
- ACTIVE：可发现和执行。
- DEPRECATED：已弃用。
- DISABLED：已停用。

状态约束：

- DRAFT 不对外发现。
- REGISTERED 表示已登记，但尚未开放执行。
- ACTIVE 可以参与能力发现。
- DEPRECATED 可供兼容性查询，但不应默认推荐。
- DISABLED 禁止新执行。

已经产生的 Execution Record 不因能力停用而改变。

### 4.4 能力发现

Discovery 至少支持：

- capability_id。
- category。
- version。
- input_schema。
- output_schema。
- risk_level。
- execution_mode。
- status。

发现结果必须包含能力契约和执行限制。

不能只返回函数名称或字符串列表。

权限过滤应由授权服务结合调用主体和上下文完成，Registry 不得将“可发现”直接等同于“可执行”。

## 5. Capability Handler

Handler 是 Capability 的实际执行实现。

基本约束：

1. 一个正式 Capability 必须绑定明确的 Handler。
2. Handler 不得自行绕过统一执行入口。
3. Handler 应依赖 Application Service 或明确的领域服务。
4. Handler 不得依赖 MCP、REST 或 CLI SDK。
5. Handler 不应直接处理协议层身份和权限规则。
6. Handler 必须返回结构化结果。
7. Handler 的副作用应可追踪。

建议接口：

```rust
pub trait CapabilityHandler: Send + Sync {
    fn capability_id(&self) -> &str;

    async fn execute(
        &self,
        context: &ExecutionContext,
        input: CapabilityInput,
    ) -> Result<CapabilityOutput, CapabilityError>;
}
```

上述异步 Trait 形式仅为接口设计示例，具体实现方式、运行时和 Trait 依赖待 PoC 确认。

## 6. Capability Executor

### 6.1 职责

Executor 是正式能力的统一执行入口。

负责：

- 请求解析。
- 能力版本解析。
- 输入契约验证。
- 权限和风险检查。
- 幂等性检查。
- 执行上下文建立。
- Handler 调用。
- 生命周期管理。
- 执行结果记录。
- 证据关联。

所有正式入口必须经过 Executor。

### 6.2 执行请求

建议定义：

```rust
pub struct CapabilityExecutionRequest {
    pub capability_id: String,
    pub capability_version: String,
    pub input: serde_json::Value,
    pub idempotency_key: Option<String>,
}
```

实际调用还必须提供可信的 ExecutionContext。

调用方不得通过输入参数伪造 actor_id、权限上下文或风险审批结果。

### 6.3 执行结果

建议统一返回：

```rust
pub struct CapabilityExecutionResult {
    pub execution_id: ExecutionId,
    pub capability_id: String,
    pub capability_version: String,
    pub status: ExecutionStatus,
    pub output: Option<serde_json::Value>,
    pub error: Option<CapabilityError>,
}
```

执行结果必须能够关联对应的 Execution Record。

## 7. Execution 生命周期

### 7.1 状态定义

Execution 状态集合、状态语义与规范迁移以 MLT-ARCH-014 §8.1 为准，本节不重复定义。实现必须支持其中的全部状态，不得仅实现子集，也不得引入未定义状态。

Executor 在 PENDING 之后、RUNNING 之前必须完成执行前置与授权检查：

- 检查通过，进入 AUTHORIZED。
- 检查失败，进入 REJECTED，并记录拒绝原因。

授权检查失败应记录拒绝原因，但不能将其伪装成 Handler 执行失败。

RUNNING 之后的取消、超时与中断迁移按 MLT-ARCH-014 §8.1 约束执行，其中 NEEDS_RECOVERY 的恢复检查遵循 MLT-12-04 §12.5。

### 7.2 终态

终态为 MLT-ARCH-014 §8.1 定义的 SUCCEEDED、FAILED、CANCELLED、REJECTED、TIMED_OUT。

终态记录不可通过普通更新重新打开。

需要再次执行时，必须创建新的 Execution。

### 7.3 执行状态与验证状态

Execution 成功不代表工程验证通过。

例如：

- `model.validate` 返回成功，表示验证能力正常执行。
- ValidationResult 为 FAILED，表示模型未通过验证。
- `project.verify` 执行成功，也必须结合实际测试和验证证据判断项目是否符合要求。

必须区分执行成功与业务结果成功。

## 8. 权限与风险治理

### 8.1 授权原则

与 MLT-ARCH-012 保持一致：

- RBAC + ABAC。
- 默认拒绝。
- 最小权限。
- 显式授权。
- 高风险操作审批。
- 所有授权决策可追踪。

Executor 调用统一授权服务，不自行实现另一套权限体系。

### 8.2 Agent Delegation

Agent 不得自动继承用户全部权限。

Agent 执行能力必须具有明确 Delegation：

- 委托主体。
- 被委托 Agent。
- 授权能力范围。
- 资源范围。
- 有效期限。
- 风险限制。
- 审批信息。

Delegation 不能被普通 Execution 参数替代。

### 8.3 风险等级

| 等级 | 定义 | 示例 |
|---|---|---|
| R0 | 只读或低风险 | 查询模型 |
| R1 | 受控数据修改 | 创建草稿模型 |
| R2 | 重要资产变更 | 发布模型版本 |
| R3 | 高风险或不可逆操作 | 覆盖工程、执行外部副作用 |

风险等级必须由正式 Capability Definition 声明。

具体审批策略由治理与授权模块管理。

## 9. 幂等性与并发控制

### 9.1 幂等策略

建议支持：

- NONE：不保证幂等。
- REQUEST_KEY：通过请求幂等键识别重复请求。
- NATURAL_KEY：通过业务唯一标识识别重复操作。

同一个幂等键不能在不同输入内容下静默复用。

对于重复请求，应根据既有执行记录返回已有结果或明确冲突。

### 9.2 并发控制

首期至少支持：

- 单次 Execution 状态并发保护。
- 幂等键唯一约束。
- 关键领域对象乐观并发控制。
- 同一模型 Revision 的并发写入保护。

分布式锁和跨节点任务调度不纳入首期强制实现。

## 10. 超时、取消与重试

### 10.1 超时

每项 Capability 应声明合理的超时策略。

执行超时必须留下记录，不能简单丢弃运行结果。

### 10.2 取消

取消请求必须区分：

- 尚未开始：可直接取消。
- 正在执行：请求协作式取消。
- 已进入不可中断阶段：返回当前状态和限制。

不能承诺所有业务操作都可以安全中断。

### 10.3 重试

重试必须考虑：

- 操作是否幂等。
- 是否已经产生副作用。
- 原 Execution 状态。
- 是否存在可恢复检查点。
- 是否需要重新授权。

不得对所有失败操作进行无条件自动重试。

异步执行、重试队列和任务调度框架待后续 PoC。

## 11. Execution Record 与 Evidence

### 11.1 Execution Record

建议包含：

- execution_id。
- capability_id。
- capability_version。
- actor_id。
- actor_type。
- workspace_id。
- project_id。
- correlation_id。
- started_at。
- completed_at。
- status。
- error_code。
- input_digest。
- output_digest。
- idempotency_key。
- trace_context。

敏感输入不得未经处理直接写入日志。

### 11.2 Execution Evidence

Evidence 用于保存能够证明实际执行结果的证据。

例如：

- Schema Validation Report。
- Build Report。
- Test Report。
- Generation Manifest。
- Project Verification Report。

Execution Record 记录执行事实；Evidence 保存实际产物或证明材料。

两者通过 execution_id 关联。

没有实际测试报告，不能将项目标记为 TESTED；没有真实验证证据，不能标记为 VERIFIED。

## 12. Rust 模块结构

建议采用以下模块边界：

```text
crates/
├── modlattice-capability/
│   ├── definition/
│   ├── identity/
│   ├── registry/
│   ├── discovery/
│   ├── handler/
│   ├── executor/
│   ├── execution/
│   ├── idempotency/
│   └── error/
│
├── modlattice-application/
│   └── capability/
│       ├── registration_service.rs
│       ├── discovery_service.rs
│       └── execution_service.rs
│
└── modlattice-runtime/
    └── capability/
        ├── handler_resolver.rs
        └── execution_coordinator.rs
```

职责约束：

- `modlattice-capability`：定义能力契约、注册接口、执行接口和领域类型。
- `modlattice-application`：组织注册、发现和执行用例。
- `modlattice-runtime`：提供 Handler 解析和执行协调机制。
- `modlattice-storage-sqlite`：实现注册数据和执行记录的持久化适配器。
- MCP、REST、CLI：仅负责协议适配。

禁止在 Capability Domain Crate 引入 MCP SDK、HTTP Server SDK 或数据库驱动。

## 13. 关键接口建议

首期建议形成以下接口：

```rust
pub trait CapabilityRegistry {
    async fn register(
        &self,
        definition: CapabilityDefinition,
    ) -> Result<Registration, CapabilityError>;

    async fn discover(
        &self,
        query: CapabilityQuery,
    ) -> Result<Vec<CapabilityDescriptor>, CapabilityError>;

    async fn resolve(
        &self,
        id: &CapabilityId,
        version: &CapabilityVersion,
    ) -> Result<CapabilityDescriptor, CapabilityError>;
}
```

```rust
pub trait CapabilityExecutor {
    async fn execute(
        &self,
        context: ExecutionContext,
        request: CapabilityExecutionRequest,
    ) -> Result<CapabilityExecutionResult, CapabilityError>;
}
```

接口仅确定领域职责，不预先冻结异步 Trait、对象安全、依赖注入和并发实现方案。

## 14. 与其他模块的关系

| 模块 | 关系 |
|---|---|
| Domain Kernel | 提供身份、上下文和基础领域类型 |
| Model Runtime | 提供模型加载、解析和验证能力 |
| Model Repository | 提供模型资产持久化 |
| Application Service | 承载正式业务用例 |
| Capability Registry | 管理能力定义和发现 |
| Capability Executor | 统一协调能力执行 |
| Agent Runtime | 通过能力入口调用正式能力 |
| MCP Gateway | 将 MCP Tool 映射到正式能力 |
| REST Adapter | 将 HTTP 请求映射到正式能力 |
| CLI Adapter | 将命令行操作映射到正式能力 |
| Workflow Runtime | 按工作流编排多个正式能力 |

### MCP 映射约束

MCP Tool 不是 Capability 本身。

MCP Tool 可以暴露一个正式 Capability，也可以组合适配多个底层操作，但必须遵循正式能力契约。

禁止：

- MCP Tool 直接操作 Repository。
- MCP Tool 自行绕过 Executor。
- MCP Tool 自行实现权限判定。
- 把所有 Repository CRUD 包装成所谓领域能力。
- 由 MCP Gateway 维护另一套独立的能力定义。

## 15. 实施优先级

### P0：首期必须实现

1. Capability Definition。
2. Capability ID 与版本。
3. Capability Registry 基础接口。
4. 注册、发现和版本解析。
5. Capability Handler。
6. 统一 Executor。
7. Execution Context 集成。
8. 基础输入输出契约验证。
9. 执行状态管理。
10. Execution Record。
11. SQLite 持久化适配。
12. 基础权限检查接口。
13. 幂等键基础支持。

### P1：后续增强

1. 高级能力发现和契约匹配。
2. 完整风险审批流程。
3. 异步执行与任务队列。
4. 协作式取消。
5. 高级重试策略。
6. 分布式并发控制。
7. 执行监控和运行时指标。
8. Evidence 生命周期管理。

## 16. 测试与验收标准

必须覆盖：

### Registry 测试

- 能力正常注册。
- 重复版本冲突。
- 能力停用。
- 版本解析。
- 不同类别能力发现。
- 非 ACTIVE 能力的发现与执行限制。

### Executor 测试

- 正常执行。
- 输入契约失败。
- Handler 不存在。
- 授权拒绝。
- 超时处理。
- 执行异常。
- 终态不可重复修改。
- 幂等键冲突。
- 并发执行保护。

### 安全测试

- Agent 无 Delegation 时拒绝执行。
- Delegation 超出范围时拒绝执行。
- 未授权主体不能执行高风险能力。
- 调用方不能伪造 ExecutionContext。
- 敏感输入不会无控制地进入日志。

### 集成测试

- Registry 与 SQLite Adapter 集成。
- Executor 与 Application Service 集成。
- Execution Record 持久化。
- Capability 执行结果与 Evidence 正确关联。

### 验收条件

1. 至少实现一项真实模型领域 Capability。
2. 能力注册、发现和执行均经过正式服务。
3. 所有执行都能关联 Execution ID。
4. 执行记录能够持久化和查询。
5. 授权失败不会进入 Handler。
6. MCP、CLI 等适配器不能绕过 Executor。
7. 关键状态迁移具有测试覆盖。
8. 不以 Mock 测试代替真实 SQLite 集成测试。

## 17. 与 MLT-IMPL-08 的衔接

下一阶段将以 TaskFlow Golden Project 建立最小端到端闭环。

建议优先实现以下 Capability：

- `model.create`
- `model.read`
- `model.validate`
- `model.revision.create`
- `model.discover`

随后通过统一 Executor 完成一次真实模型创建、验证和修订流程。

最终将能力执行结果、模型修订记录和验证证据关联起来，为后续工程生成能力提供基础。

## 18. 技术待验证事项

以下事项不能仅凭架构设计视为已经冻结：

- 异步 Trait 的具体实现方式。
- Tokio 等异步运行时的选择。
- Handler 注册和依赖注入方式。
- 动态能力装载是否需要支持。
- SQLite 执行记录存储结构。
- 执行取消与超时的实际语义。
- Capability 契约兼容性检查实现。
- 并发与幂等机制的具体数据库约束。

应通过最小 PoC 和集成测试确定。

---

**本规范结论：** Capability Registry 负责正式能力定义与发现，Capability Executor 负责统一执行治理，Handler 负责实际业务实现。三者共同构成 Modlattice 的统一能力执行基础。MCP、REST、CLI 和 Workflow 均通过这一基础调用能力，不得形成独立的业务执行通道。

