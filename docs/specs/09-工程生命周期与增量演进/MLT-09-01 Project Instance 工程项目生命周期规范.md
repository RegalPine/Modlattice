# MLT-09-01 Project Instance 工程项目生命周期规范

- **规范编号**：MLT-09-01
- **规范名称**：Project Instance 工程项目生命周期规范
- **所属系列**：MLT-09 工程生命周期与增量演进规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice Project Instance 的领域定位、工程结构、生命周期、状态管理、工程资产组织及其与 Model、Prototype、Generation 之间的关系。

核心目标：

1. 建立统一的 Project Instance 定义。
2. 明确 Project 与 Generation 的边界。
3. 定义工程项目的身份和生命周期。
4. 建立工程资产与生成来源之间的追踪关系。
5. 支持工程在生成后持续独立演进。
6. 支持多个生成版本和工程工作状态并存。
7. 建立工程归档、恢复和退役机制。

## 2. 核心概念

### 2.1 Project

Project 是 Modlattice 管理的软件工程项目实体，代表一个具有明确目标、范围、技术结构和生命周期的软件工程。

### 2.2 Project Instance

Project Instance 是根据 Model、Prototype 和 Generation Configuration 创建的具体工程实例。

它是软件工程资产的管理主体，不等同于一次生成任务。

### 2.3 Project Workspace

Project Workspace 是 Project Instance 的工作空间，用于存放工程文件、开发过程数据和工作状态。

### 2.4 Project Artifact

Project Artifact 是 Project 内部的工程资产，包括源代码、配置、文档、测试、构建定义和资源文件。

### 2.5 Project Baseline

Project Baseline 是某一时刻工程状态的正式快照，记录工程资产和相关版本信息。

### 2.6 Project Lifecycle

Project Lifecycle 是 Project 从创建到归档或退役的完整过程。

## 3. Project 与核心领域对象的关系

### 3.1 关系定义

| 对象 | 与 Project 的关系 |
|---|---|
| Requirement | 描述工程需要实现的需求 |
| Model | 定义工程实现的正式模型输入 |
| Prototype | 提供工程结构和技术实现模板 |
| Mapping | 定义模型到工程资产的映射 |
| Generation | 记录工程生成业务活动 |
| Generation Run | 记录一次具体生成执行 |
| Artifact | 构成工程的实际资产 |
| Verification | 记录工程验证结果 |
| Delivery | 记录工程交付结果 |

### 3.2 核心关系

```text
Requirement
     |
     v
    Model
     |
     v
Prototype + Mapping
     |
     v
  Generation
     |
     v
Project Instance
     |
     +------ Project Artifact
     |
     +------ Project Baseline
     |
     +------ Verification
     |
     +------ Delivery
```

### 3.3 职责边界

- Model 描述工程应实现的结构和语义。
- Prototype 描述工程的技术实现方式。
- Generator 负责创建或更新工程资产。
- Project 管理生成后的工程实例及其持续演进。
- Verification 负责验证工程状态。
- Delivery 负责工程交付管理。

Project 不应直接承担 Model Schema 或 Prototype Mapping 的定义职责。

## 4. Project Identity

### 4.1 唯一身份

每个 Project Instance 必须具有稳定且全局唯一的 Project ID。

### 4.2 基础属性

Project 至少包含：

| 属性 | 说明 |
|---|---|
| projectId | 工程唯一身份 |
| projectKey | 人类可读工程标识 |
| name | 工程名称 |
| description | 工程描述 |
| projectType | 工程类型 |
| lifecycleStatus | 生命周期状态 |
| owner | 工程所有者 |
| organizationId | 所属组织 |
| createdAt | 创建时间 |
| updatedAt | 更新时间 |
| archivedAt | 归档时间 |

### 4.3 身份稳定性

Project ID 在工程名称、路径和技术栈变化时保持不变。

### 4.4 工程迁移

工程迁移到其他工作空间或存储位置，不应自动创建新的 Project ID。

### 4.5 工程分拆与合并

工程拆分或合并应创建明确的关联记录。

不得仅通过复制文件或目录改变工程身份关系。

## 5. Project 分类

### 5.1 按工程形态

- Application Project。
- Service Project。
- Library Project。
- CLI Project。
- Desktop Application Project。
- Web Application Project。
- MCP Server Project。
- Multi-Module Project。

### 5.2 按工程架构

- Monolithic。
- Modular Monolith。
- Microservices。
- Client-Server。
- Distributed System。
- Hybrid Architecture。

### 5.3 按技术栈

Project 可以关联一个或多个 Technology Profile。

技术栈不应固化为 Project 类型的唯一分类依据。

### 5.4 分类扩展

分类体系应支持组织级和领域级扩展。

扩展分类不得改变基础 Project 身份和生命周期语义。

## 6. Project 结构模型

### 6.1 工程组成

Project Instance 至少由以下部分构成：

- Project Metadata。
- Project Workspace。
- Project Artifacts。
- Project Configuration。
- Model References。
- Prototype References。
- Generation Records。
- Project Baselines。
- Verification Records。
- Delivery Records。

### 6.2 工程目录

Project Workspace 可以包含：

```text
project/
├── .modlattice/
│   ├── project.yaml
│   ├── generation/
│   ├── baselines/
│   ├── mappings/
│   ├── traces/
│   └── verification/
├── src/
├── tests/
├── docs/
├── config/
├── resources/
└── build/
```

以上目录是建议组织方式，不是所有技术栈必须采用的固定目录结构。

### 6.3 Modlattice Metadata

`.modlattice/` 用于保存工程与 Modlattice 之间的管理信息。

其中可以保存：

- Project Identity。
- Model References。
- Prototype References。
- Generation Baselines。
- Artifact Registry。
- Mapping Traces。
- Verification References。

### 6.4 工程自主性

Project 应能够在 Modlattice 服务暂时不可用时继续进行正常开发。

工程的核心源代码和必要配置不应依赖实时连接 Modlattice 才能访问。

### 6.5 元数据损坏

Modlattice Metadata 损坏时，应支持从受信任的工程登记记录和备份中恢复。

不得直接根据文件目录推断所有历史模型和生成关系。

## 7. Project Lifecycle

### 7.1 生命周期阶段

Project 生命周期定义为：

```text
Draft
  |
  v
Initializing
  |
  v
Active
  |
  +------> Maintenance
  |             |
  |             v
  +--------> Active
  |
  v
Suspended
  |
  v
Archived
  |
  v
Retired
```

### 7.2 Draft

工程已创建，但尚未完成初始化。

允许配置工程属性、关联模型和选择 Prototype。

### 7.3 Initializing

工程正在执行初始化工作，包括目录创建、工程生成、初始验证和元数据登记。

### 7.4 Active

工程处于正常开发和演进状态。

允许生成、增量更新、验证和交付活动。

### 7.5 Maintenance

工程处于维护阶段。

允许修复缺陷、更新依赖、调整配置和实施受控变更。

### 7.6 Suspended

工程暂时停止常规活动。

恢复前应重新检查工程状态、依赖和权限。

### 7.7 Archived

工程已归档，主要用于历史保存和查询。

默认禁止普通写入操作。

### 7.8 Retired

工程已正式退役。

退役后不再接受正常开发和生成活动。

历史记录应按照治理策略保留。

## 8. 生命周期状态转换

### 8.1 状态转换表

| 当前状态 | 目标状态 | 条件 |
|---|---|---|
| Draft | Initializing | 初始化请求通过 |
| Initializing | Active | 初始化成功且必要验证通过 |
| Initializing | Draft | 初始化失败且允许重试 |
| Active | Maintenance | 进入维护流程 |
| Maintenance | Active | 维护完成 |
| Active | Suspended | 暂停请求获准 |
| Maintenance | Suspended | 暂停请求获准 |
| Suspended | Active | 恢复检查通过 |
| Active | Archived | 归档条件满足 |
| Maintenance | Archived | 归档条件满足 |
| Suspended | Archived | 归档审批通过 |
| Archived | Active | 恢复审批通过 |
| Archived | Retired | 退役审批通过 |

### 8.2 非法转换

不在状态转换表中的操作默认拒绝。

### 8.3 状态转换记录

每次状态转换应记录：

- Project ID。
- Previous Status。
- New Status。
- Trigger。
- Actor。
- Timestamp。
- Approval Reference。
- Reason。

### 8.4 状态与执行任务分离

Project Lifecycle Status 不等于 Generation Run Status 或 Verification Status。

一次生成失败不应直接把整个 Project 标记为 Failed。

## 9. Project 初始化

### 9.1 初始化输入

Project 初始化至少需要：

- Project Metadata。
- Source Model Reference。
- Prototype Reference。
- Mapping Reference。
- Generation Configuration。
- Target Workspace。

### 9.2 初始化步骤

1. 创建 Project Identity。
2. 创建 Draft Project。
3. 校验模型和原型输入。
4. 建立 Generation Plan。
5. 执行工程生成。
6. 登记工程资产。
7. 建立初始 Generation Baseline。
8. 执行必要验证。
9. 转换为 Active。

### 9.3 初始化失败

失败时应保留失败记录。

不能将未完成的工程标记为正常 Active。

### 9.4 重试

重试应复用原 Project Identity，但创建新的 Generation Run。

## 10. Project Workspace 管理

### 10.1 Workspace

一个 Project 可以关联一个或多个 Workspace。

### 10.2 Workspace 类型

- Primary Workspace。
- Development Workspace。
- Review Workspace。
- Generation Staging Workspace。
- Archived Workspace。

### 10.3 Workspace Identity

每个 Workspace 应具有独立身份。

### 10.4 Workspace 与 Project

Workspace 是工程工作空间，不是独立 Project。

### 10.5 Workspace 状态

建议包括：

- Available。
- Locked。
- ReadOnly。
- Syncing。
- Unavailable。
- Archived。

### 10.6 并发管理

多个 Workspace 可以关联同一 Project，但修改同一工程基线时必须具有明确的并发和合并策略。

### 10.7 本地工作空间

支持开发人员在本地文件系统中维护工程。

本地工作区与 Modlattice 管理记录之间可以采用显式同步方式。

## 11. Project 与 Model 的关系

### 11.1 Model Reference

Project 应保存其关联模型的身份和版本引用。

### 11.2 多模型关联

一个 Project 可以关联多个 Model Module 或 Model Package。

### 11.3 主模型与辅助模型

可以区分：

- Primary Model。
- Supporting Model。
- Reference Model。
- Derived Model。

### 11.4 模型变化

模型版本变化不意味着 Project 自动更新。

必须经过影响分析和增量生成流程。

### 11.5 模型失效

关联模型被弃用或失效时，应产生工程治理事件。

不能静默删除工程关联。

## 12. Project 与 Prototype 的关系

### 12.1 Prototype Binding

Project 应记录当前正式绑定的 Prototype 及其版本。

### 12.2 多 Prototype

一个 Project 可以由多个 Prototype 组合生成。

### 12.3 绑定变更

Prototype 版本升级需要兼容性检查和影响分析。

### 12.4 历史绑定

历史 Generation Baseline 必须保留生成时使用的 Prototype 版本。

### 12.5 Prototype 退役

Prototype 退役不意味着既有 Project 自动失效。

应评估后续维护和迁移策略。

## 13. Project 活动管理

### 13.1 活动类型

Project 可以关联以下活动：

- Requirement Update。
- Model Update。
- Generation。
- Incremental Generation。
- Verification。
- Build。
- Test。
- Dependency Update。
- Release。
- Archive。
- Restore。

### 13.2 Project Event

重要活动应形成 Project Event。

### 13.3 Event 属性

至少包含：

- Event ID。
- Project ID。
- Event Type。
- Actor。
- Related Assets。
- Timestamp。
- Result。
- Correlation ID。

### 13.4 事件与状态

事件记录不直接决定 Project 状态。

状态变化必须通过正式生命周期规则执行。

## 14. 工程归档、恢复与退役

### 14.1 归档条件

归档前应检查：

- 未完成任务。
- 未解决的关键冲突。
- 工程资产完整性。
- 当前基线。
- 关联模型和 Prototype。
- 交付和验证记录。

### 14.2 归档内容

归档应保留：

- Project Metadata。
- Artifact Manifest。
- Project Baselines。
- Generation History。
- Verification History。
- Model References。
- Prototype References。
- Audit Records。

### 14.3 恢复

归档工程恢复时，应检查：

- 权限。
- 工作空间。
- 依赖状态。
- 原模型和 Prototype 版本。
- 工程文件完整性。

### 14.4 退役

退役必须经过授权流程。

### 14.5 数据保留

退役不代表立即物理删除。

数据删除必须遵守独立的数据保留和删除治理规则。

## 15. Project 生命周期与 Agent 协作

### 15.1 Agent 职责

Agent 可以：

- 创建工程建议。
- 分析工程状态。
- 推荐生命周期操作。
- 生成初始化计划。
- 分析归档条件。
- 提出恢复建议。
- 分析工程风险。

### 15.2 权限限制

Agent 不得绕过 Project 生命周期规则。

### 15.3 人工确认

以下操作原则上应要求授权确认：

- Project 归档。
- Project 恢复。
- Project 退役。
- 工程身份合并或拆分。
- 大范围工程迁移。

### 15.4 执行记录

Agent 发起的生命周期操作必须记录 Agent Identity、Task ID 和执行结果。

## 16. MCP 能力要求

建议提供：

- `create_project`
- `get_project`
- `update_project_metadata`
- `list_projects`
- `get_project_lifecycle`
- `transition_project_state`
- `initialize_project`
- `get_project_workspaces`
- `create_project_workspace`
- `get_project_artifacts`
- `get_project_models`
- `get_project_prototypes`
- `get_project_events`
- `archive_project`
- `restore_project`
- `retire_project`

所有状态变更和生命周期操作必须执行权限检查。

## 17. MVP 实施范围

首期必须支持：

- Project Identity。
- Project Metadata。
- Project Instance。
- Project Workspace。
- Project Artifact Registry 引用。
- Model Reference。
- Prototype Reference。
- Generation History 引用。
- Project Lifecycle。
- 状态转换规则。
- Project Event。
- 基础归档和恢复。
- Project 与 Generation 解耦。
- Project 初始化流程。

暂缓：

- 多工作区复杂协同。
- 分布式工程同步。
- 多分支工程基线。
- 自动化工程拆分与合并。
- 复杂项目组合管理。
- 大规模项目组合治理。

## 18. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Project Identity | Project 具有稳定唯一身份 |
| AC-02 | Project Model | 能够关联正式模型版本 |
| AC-03 | Prototype Binding | 能够记录 Prototype 及版本 |
| AC-04 | Project Workspace | 支持工程工作空间管理 |
| AC-05 | Lifecycle | 支持完整生命周期状态 |
| AC-06 | State Transition | 非法状态转换被拒绝 |
| AC-07 | Initialization | 支持完整工程初始化 |
| AC-08 | Generation Separation | Project 与 Generation 独立管理 |
| AC-09 | Project Event | 关键工程活动可追踪 |
| AC-10 | Archive | 支持工程归档 |
| AC-11 | Restore | 支持工程恢复 |
| AC-12 | Retirement | 支持受控工程退役 |
| AC-13 | Audit | 生命周期操作具有审计记录 |

## 19. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-09-01-D01 | Project Instance 是生成后软件工程的正式管理主体。 |
| MLT-09-01-D02 | Project 与 Generation、Generation Run 分离。 |
| MLT-09-01-D03 | Project Identity 不依赖名称和工作空间路径。 |
| MLT-09-01-D04 | Project Lifecycle 与任务执行状态独立。 |
| MLT-09-01-D05 | Project 必须保留正式 Model 和 Prototype 版本引用。 |
| MLT-09-01-D06 | Project 可以关联多个模型和 Prototype。 |
| MLT-09-01-D07 | 模型或 Prototype 变化不得直接触发未经治理的工程更新。 |
| MLT-09-01-D08 | Project Workspace 与 Project Identity 分离。 |
| MLT-09-01-D09 | 工程应支持脱离 Modlattice 服务的正常开发。 |
| MLT-09-01-D10 | Project 生命周期状态转换必须受规则控制。 |
| MLT-09-01-D11 | 工程归档、恢复和退役必须保留历史记录。 |
| MLT-09-01-D12 | Agent 不得绕过工程生命周期治理规则。 |

---

**规范结束**