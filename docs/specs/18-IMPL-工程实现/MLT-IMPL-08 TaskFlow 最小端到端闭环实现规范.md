

# MLT-IMPL-08 TaskFlow 最小端到端闭环实现规范

- **项目：** Modlattice
- **阶段：** Implementation Foundation
- **文档编号：** MLT-IMPL-08
- **版本：** 1.0
- **状态：** 实施基线
- **前置规范：** MLT-IMPL-01 至 MLT-IMPL-07、MLT-ARCH-001 至 MLT-ARCH-015

---

## 1. 目标与定位

本规范定义 Modlattice Implementation Foundation 阶段的端到端工程验证任务。

本阶段以 TaskFlow 轻量级任务管理系统为 Golden Project，验证前七个实施系列建立的工程基础是否能够协同工作。

核心目标不是完成一个功能丰富的任务管理产品，而是证明以下主链能够真实运行：

`Model Definition → Schema Resolution → Model Validation → Repository Persistence → Capability Execution → Evidence Recording`

同时验证：

- Rust Workspace 能够构建。
- Domain Kernel 能够独立运行。
- Model Identity 具有稳定语义。
- Schema 能够约束模型内容。
- Model Repository 能够持久化模型资产。
- Capability Registry 能够发现正式能力。
- Capability Executor 能够统一执行能力。
- Execution Record 能够关联模型变更和验证结果。

本阶段不要求完成完整 Agent、MCP、Prototype 和 Project Generator。

## 2. 最小闭环边界

### 2.1 必须实现的流程

```text
TaskFlow Model Definition
          |
          v
    Schema Resolver
          |
          v
     Model Parser
          |
          v
    Model Validator
          |
          v
    Model Repository
          |
          v
  Capability Registry
          |
          v
  Capability Executor
          |
          v
    Execution Record
          |
          v
     Evidence Store
```

以上流程表达模块职责关系。实际执行时，模型创建、验证和持久化由 Application Service 组织，通过统一 Capability Executor 暴露正式能力。

### 2.2 明确不纳入范围

- 完整 React 前端。
- 完整 Agent Runtime。
- MCP Server 产品化。
- Prototype Registry。
- 工程代码生成器。
- 多租户服务端。
- 分布式任务调度。
- 生产级权限管理控制台。

这些内容属于后续阶段，不得为了 Golden Project 而提前引入。

## 3. TaskFlow 领域范围

TaskFlow 是用于验证模型驱动工程链路的轻量级任务管理系统。

首期领域对象：

1. Project
2. Task

### 3.1 Project

Project 表示一个任务管理项目。

建议属性：

| 属性 | 类型 | 约束 |
|---|---|---|
| id | Identifier | 必填、唯一 |
| name | String | 必填 |
| description | String | 可选 |
| status | Enum | ACTIVE、ARCHIVED |
| created_at | DateTime | 必填 |
| updated_at | DateTime | 必填 |

### 3.2 Task

Task 表示项目中的任务。

建议属性：

| 属性 | 类型 | 约束 |
|---|---|---|
| id | Identifier | 必填、唯一 |
| project_id | Reference | 必须引用有效 Project |
| title | String | 必填 |
| description | String | 可选 |
| status | Enum | TODO、IN_PROGRESS、DONE |
| priority | Enum | LOW、MEDIUM、HIGH |
| created_at | DateTime | 必填 |
| updated_at | DateTime | 必填 |

### 3.3 领域规则

首期至少验证：

1. Task 必须属于一个 Project。
2. Project 不存在时，不能创建关联 Task。
3. Task 状态必须属于规定枚举。
4. Task 标题不能为空。
5. 已归档 Project 不接受新的 Task。
6. Task 更新必须保留稳定身份。
7. 领域规则不能仅依赖 JSON Schema 表达。

## 4. 模型资产设计

### 4.1 模型类型

建议定义：

- `taskflow.project`
- `taskflow.task`

二者属于 Domain Model。

模型必须具有：

- Model ID。
- Model Type。
- Model Layer。
- Schema ID。
- Schema Version。
- Metadata。
- Content。
- Revision 信息。

### 4.2 Model Identity

Project 和 Task 作为领域实体，应有各自稳定业务身份。

Modlattice Model ID 用于标识模型资产。

二者不得混淆：

- Task ID：标识业务任务。
- Model ID：标识 Modlattice 中的模型资产。

业务实体的变更不应导致 Model ID 随意变化。

### 4.3 Revision

每次模型内容发生正式变更时，创建新的 Model Revision。

约束：

- Revision 不可变。
- Revision 必须关联明确 Schema Version。
- Revision 必须具有内容摘要。
- Revision 创建必须检查预期当前版本。
- 原始 Revision 不得被覆盖。

## 5. Schema 基线

首期至少提供：

- `taskflow.project` Schema。
- `taskflow.task` Schema。

Schema 必须支持：

- 属性定义。
- 类型约束。
- 必填约束。
- 枚举约束。
- 引用约束。
- 版本信息。

验证分层：

| 层次 | 示例 |
|---|---|
| Syntax | JSON 是否可解析 |
| Structural | 必填属性和字段类型是否正确 |
| Semantic | 标题非空、业务状态合法 |
| Reference | project_id 是否引用有效 Project |

JSON Schema 可以承担部分结构验证，但不能代替 Modlattice 的语义和引用验证。

## 6. Application Service 用例

首期至少实现以下正式用例：

| 用例 | 职责 |
|---|---|
| CreateProject | 创建 Project 模型 |
| GetProject | 查询 Project 模型 |
| CreateTask | 创建 Task 模型 |
| GetTask | 查询 Task 模型 |
| UpdateTask | 更新 Task 并创建新 Revision |
| ValidateModel | 执行模型验证 |
| CreateModelRevision | 创建模型修订 |

Application Service 负责组织领域规则、Repository 和 Validation Runtime。

不得将完整业务用例放入 MCP Tool、CLI 命令或 Repository Adapter。

## 7. Capability 基线

首期至少注册以下能力：

| 能力示例名称 | 用途 | 风险等级 |
|---|---|---|
| model.create | 创建模型 | R1 |
| model.read | 查询模型 | R0 |
| model.validate | 验证模型 | R0 |
| model.revision.create | 创建修订 | R1 |
| model.discover | 发现模型 | R0 |

TaskFlow 领域能力：

| Capability ID | 用途 | 风险等级 |
|---|---|---|
| taskflow.project.create | 创建项目 | R1 |
| taskflow.project.get | 查询项目 | R0 |
| taskflow.task.create | 创建任务 | R1 |
| taskflow.task.update | 更新任务 | R1 |
| taskflow.task.get | 查询任务 | R0 |

每项 Capability 必须拥有正式 Definition、输入输出契约和 Handler。

风险等级是初始建议，最终执行权限仍由统一授权机制决定。

### 7.1 与能力基线的映射

上表点式名称为实施语义示例。平台能力注册使用 MLT-BASE-03 的 CAP 编号，并记录契约版本。以下对应关系供实施评审确认。实施专用能力须单独登记身份。

| 实施示例 ID | 基线候选 | 说明 |
|---|---|---|
| `model.create` | CAP-MOD-01 | 创建模型 |
| `model.read` | CAP-MOD-02 | 获取模型 |
| `model.validate` | CAP-VAL-04 | 执行完整验证 |
| `model.revision.create` | 待裁决 | 修订创建与正式版本发布语义不同，需确认是否新增能力 |
| `model.discover` | 待裁决 | 需明确是模型搜索还是类型发现 |
| `taskflow.*` | 实施专用能力 | 示例业务能力单独登记，不自动纳入平台能力矩阵 |

#### 7.1.1 B05 裁决结果（现行口径，MLT-ADR-023）

上表的两个「待裁决」已于 B05 给出结论并回写 `MLT-BASE-03`；上表保留为当时的评审入口记录，
不回写为「当时已结论」。

| 实施示例 ID | 矩阵结论 | 契约版本 | 结论要点 |
|---|---|---|---|
| `model.revision.create` | **新增 CAP-MOD-13**（创建模型修订） | 1.0.0 | 与 CAP-MOD-10 版本发布不得互代；修订创建不是版本发布的子步骤 |
| `model.discover` | **CAP-MOD-03**（搜索模型） | 1.0.0 | 只做模型实例分页检索；不返回类型字典 |
| `schema.types.discover` | **CAP-SCH-05**（查询模型类型） | 1.0.0 | 新增独立能力（§7 十项之外的第 11 项），与 `model.discover` 的权限、分类与返回形状互不包含 |

三项约束不得因映射已结论而放宽：① 已登记的 `CapabilityDefinition`（含 `provenance`）不原地
改写，正式映射只进矩阵；② 契约版本必须是具体值，注册表与 Handler 解析均不回落「最新」；
③ 运行时点分 ID 与 REST／CLI／MCP 投影名的对应关系只能在矩阵 §5.1／§6.1 里显式登记，
不得按名称相似度推断。

## 8. 最小执行流程

### 8.1 创建 Project

```text
CreateProject Request
       |
       v
Capability Executor
       |
       v
Authorization Check
       |
       v
Input Validation
       |
       v
CreateProject Application Service
       |
       v
Domain Rule Validation
       |
       v
Model Repository
       |
       v
Create Model Revision
       |
       v
Execution Record
```

预期结果：

- 创建唯一 Model ID。
- 创建首个 Revision。
- 关联正确 Schema。
- 持久化模型内容。
- 返回 Execution ID。

### 8.2 创建 Task

执行前必须检查：

1. Project 是否存在。
2. Project 是否处于 ACTIVE 状态。
3. Task 输入是否符合 Schema。
4. Task 业务规则是否成立。

成功后：

- 创建 Task Model。
- 保存 Project 引用。
- 创建首个 Revision。
- 保存 Execution Record。

### 8.3 更新 Task

更新必须提供：

- Model ID。
- 预期 Revision ID。
- 更新内容。

如果当前 Revision 已经变化，应返回并发冲突，而不是覆盖他人的修改。

成功更新必须创建新 Revision。

### 8.4 验证模型

验证操作必须返回结构化 ValidationResult。

至少包含：

- validation_id。
- model_id。
- revision_id。
- schema_id。
- schema_version。
- status。
- issues。
- executed_at。

Validation Status：

- PASSED
- FAILED
- PARTIAL
- NOT_EXECUTED

验证结果必须绑定具体 Revision，不能把旧 Revision 的验证结果应用于新 Revision。

## 9. Repository 持久化

首期采用 SQLite Adapter。

建议数据表：

| 表名 | 用途 |
|---|---|
| models | 模型资产主记录 |
| model_revisions | 不可变模型修订 |
| model_versions | 正式发布版本 |
| model_baselines | 基线 |
| schemas | Schema 定义 |
| validation_results | 模型验证结果 |
| capability_definitions | 能力定义 |
| capability_registrations | 能力注册状态 |
| executions | 执行记录 |
| execution_evidence | 执行证据关联 |

实际表结构以 Repository 实现设计为准。

关键要求：

- Revision 创建具有事务一致性。
- Revision 内容不可被静默修改。
- Execution ID 唯一。
- 幂等键具备必要的唯一约束。
- Migration 具有版本记录。
- Repository 集成测试使用真实 SQLite。

## 10. Execution Evidence

首期必须记录以下证据：

1. Model Creation Evidence。
2. Schema Validation Evidence。
3. Revision Creation Evidence。
4. Capability Execution Evidence。
5. Repository Persistence Evidence。

Evidence 应包含：

- evidence_id。
- evidence_type。
- execution_id。
- subject_id。
- subject_revision_id。
- artifact_reference。
- content_digest。
- created_at。

Evidence 可以是结构化记录、报告或文件引用。

仅存在 Execution Record，不代表已经具备验证证据。

## 11. 测试设计

### 11.1 单元测试

- Model Identity。
- Schema Type Resolver。
- Structural Validator。
- Semantic Validator。
- Reference Validator。
- Capability Definition。
- Execution State Machine。
- Idempotency Policy。
- Domain Rules。

### 11.2 集成测试

- SQLite Repository CRUD。
- Revision 原子创建。
- Schema 加载与解析。
- Capability Registry 注册和发现。
- Executor 与 Application Service 集成。
- Execution Record 持久化。
- Evidence 关联。

### 11.3 Golden Project 测试

至少执行以下场景：

| 编号 | 测试场景 | 预期结果 |
|---|---|---|
| GP-01 | 创建 Project | 成功 |
| GP-02 | 查询 Project | 返回正确模型 |
| GP-03 | 创建有效 Task | 成功 |
| GP-04 | 创建无效 Task | 验证失败 |
| GP-05 | 创建不存在 Project 的 Task | 引用验证失败 |
| GP-06 | 更新 Task | 新 Revision 创建 |
| GP-07 | 使用过期 Revision 更新 | 并发冲突 |
| GP-08 | 验证模型 | 返回结构化结果 |
| GP-09 | 重复幂等请求 | 不重复产生副作用 |
| GP-10 | 未授权执行 | 拒绝执行 |

### 11.4 与完整 Golden Project 的关系

本阶段仅验证模型运行时与能力执行基础。MLT-BASE-04 的完整 TaskFlow 还包含需求理解、原型绑定、工程生成及 Web 应用验收。

| 完整案例范围 | 本阶段覆盖 | 后续处理 |
|---|---|---|
| 项目和任务创建、查询 | GP-01 至 GP-03 覆盖基础模型操作 | 完整应用接口与页面另行验收 |
| 任务修改、状态变化 | GP-06 覆盖修订创建 | 完整状态策略及完成时间需单独验证 |
| 任务删除、列表筛选 | 本阶段未覆盖 | 后续完整案例验收 |
| 需求到工程生成及 Web 交付 | 本阶段未覆盖 | 原型、生成和交付阶段分别留存证据 |

阶段报告须列出已执行场景、未覆盖的完整案例需求和延期项。

## 12. 工程目录建议

在既有 Cargo Workspace 基础上增加 Golden Project 示例：

```text
modlattice/
├── crates/
│   ├── modlattice-kernel/
│   ├── modlattice-common/
│   ├── modlattice-model/
│   ├── modlattice-schema/
│   ├── modlattice-repository/
│   ├── modlattice-capability/
│   ├── modlattice-application/
│   ├── modlattice-runtime/
│   └── modlattice-storage-sqlite/
│
├── examples/
│   └── taskflow/
│       ├── Cargo.toml
│       ├── schemas/
│       │   ├── project.schema.json
│       │   └── task.schema.json
│       ├── src/
│       │   ├── domain/
│       │   ├── application/
│       │   ├── capabilities/
│       │   └── main.rs
│       └── tests/
│
└── tests/
    ├── architecture/
    ├── integration/
    └── golden-project/
```

TaskFlow 应作为独立示例工程依赖 Modlattice Core，不应将 TaskFlow 业务类型直接混入核心 Crate。

## 13. 实施顺序

建议按以下顺序推进：

| 阶段 | 实施内容 | 交付物 |
|---|---|---|
| P0-1 | Workspace 构建和模块依赖检查 | 可构建工程 |
| P0-2 | Domain Kernel 与 Identity | 稳定基础类型 |
| P0-3 | Schema 与 Model Runtime | 可执行验证 |
| P0-4 | SQLite Repository | 模型持久化 |
| P0-5 | Capability Registry | 能力注册和发现 |
| P0-6 | Capability Executor | 统一能力执行 |
| P0-7 | TaskFlow Application Service | 真实领域用例 |
| P0-8 | Golden Project 集成测试 | 端到端验证报告 |

不得通过跳过前置能力或伪造测试结果提前宣布闭环完成。

## 14. 验收标准

Implementation Foundation 阶段满足以下条件，才可以申请完成验收：

1. Cargo Workspace 能够正常构建。
2. Domain Core 不依赖协议和存储适配器。
3. Model Identity 具备稳定语义。
4. Schema Runtime 能够执行基础结构、语义和引用验证。
5. Repository 能够通过真实 SQLite 完成模型持久化。
6. Revision 机制通过并发冲突测试。
7. Capability Registry 能够注册和发现正式能力。
8. Capability Executor 能够统一执行真实业务用例。
9. Execution Record 能够持久化。
10. Evidence 能够关联实际验证结果。
11. TaskFlow Golden Project 的规定测试全部执行并生成报告。
12. 未通过的测试、未实现的功能和待 PoC 项目均有明确记录。

阶段验收必须依据实际构建日志、测试报告和执行证据，不接受仅依据设计文档宣布完成。

## 15. 阶段交付物

最终交付：

- Rust Workspace 工程。
- Domain Kernel。
- Model Identity 与 Model Object。
- Schema Runtime。
- SQLite Model Repository。
- Capability Registry。
- Capability Executor。
- TaskFlow Golden Project。
- 自动化测试。
- Golden Project 执行报告。
- 技术 PoC 记录。
- 未完成事项清单。

## 16. 后续阶段衔接

完成本阶段后，进入 **Modlattice Core Engineering**。

后续重点：

1. 完善模型语义和 Schema 系统。
2. 扩展 Requirement Model 和 Domain Model。
3. 建立 Model Mapping 能力。
4. 实现 Prototype Registry。
5. 实现 Prototype Mapping。
6. 实现工程生成引擎。
7. 建立 Project Workspace 和增量同步。
8. 接入 MCP Gateway。
9. 建立 Agent 驱动的需求到工程工作流。

最终目标仍然是：

`Requirement → Model → Prototype → Project`

TaskFlow 最小闭环只验证当前基础设施，不代表整个 Modlattice 产品能力已经完成。

---

**规范结论：** MLT-IMPL-08 是 Implementation Foundation 阶段的端到端验证规范。只有在真实代码构建、SQLite 持久化、Capability 执行和 Golden Project 测试均取得实际证据后，才能认定该阶段完成。

