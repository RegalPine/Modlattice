# MLT-BASE-04 Modlattice 端到端 Golden Project 基线案例

- **文档编号**：MLT-BASE-04
- **文档名称**：Modlattice 端到端 Golden Project 基线案例
- **所属体系**：Modlattice Specification Baseline
- **版本**：1.0.0
- **状态**：基线候选

---

## 1. 文档目的

本规范定义 Modlattice 首个端到端 Golden Project，用于验证产品核心价值链：

`Requirement → Model → Prototype → Project`

以及完整执行流程：

`Requirement Understanding → Model Engineering → Model Validation → Prototype Binding → Project Generation → Engineering Verification`

Golden Project 是 Modlattice 的标准验证样例，也是后续开发、测试、演示和回归验证的共同依据。

本规范不是要求 Modlattice 将示例业务固化为内置产品功能，而是使用一个具有代表性的业务系统检验平台的通用建模与工程生成能力。

## 2. Golden Project 定义

### 2.1 项目名称

**TaskFlow：轻量级任务管理系统**

项目目标是构建一个支持用户、项目、任务和任务状态管理的 Web 应用。

### 2.2 选择理由

选择任务管理系统作为首个 Golden Project，原因如下：

1. 业务概念容易理解。
2. 领域对象及关系具有代表性。
3. 能够验证需求原子化和追踪能力。
4. 能够验证 Schema 和模型结构。
5. 能够验证业务规则与状态约束。
6. 能够验证前后端工程生成。
7. 能够通过自动化测试验证生成结果。
8. 后续可逐步增加权限、协作、通知等复杂能力。

### 2.3 首期技术目标

首个 Golden Project 采用以下参考技术组合：

| 层次 | 技术选择 |
|---|---|
| 前端 | React + TypeScript |
| 构建工具 | Vite |
| UI | Radix UI |
| 后端 | Rust |
| HTTP | REST API |
| 数据库 | SQLite |
| 测试 | Vitest + Playwright + 后端测试 |
| 项目管理 | Cargo + npm |

以上技术组合是 Golden Project 的参考实现，不构成 Modlattice 唯一技术栈限制。

---

## 3. 原始需求文档

### 3.1 用户需求

以下内容作为 Golden Project 的原始输入：

#### TaskFlow 任务管理系统需求

我们需要开发一个简单的任务管理系统。

系统应允许用户创建项目，并在项目中创建和管理任务。

每个项目具有名称和描述。

每个任务具有标题、描述、负责人、优先级、截止日期和状态。

任务状态包括待处理、进行中、已完成。

用户可以查看项目下的所有任务，也可以按照状态筛选任务。

用户可以创建任务、修改任务、删除任务，并修改任务状态。

一个项目可以包含多个任务，一个任务只能属于一个项目。

任务标题不能为空，项目名称不能为空。

任务完成后应记录完成时间。

系统需要提供清晰的 Web 界面，支持常见桌面浏览器。

系统应当能够在本地运行，数据保存在本地数据库中。

### 3.2 输入约束

- 原始需求文本不得被解析结果覆盖。
- 需求解析必须保留原始文档引用。
- 未明确的业务规则不得由 Agent 擅自固化。
- 需求解释和用户确认结果必须分别保存。

---

## 4. 需求理解基线

### 4.1 原子需求

| Requirement ID | 需求内容 | 分类 | 优先级 |
|---|---|---|---|
| REQ-001 | 用户可以创建项目 | Functional | Must |
| REQ-002 | 项目具有名称 | Data | Must |
| REQ-003 | 项目具有描述 | Data | Should |
| REQ-004 | 用户可以在项目中创建任务 | Functional | Must |
| REQ-005 | 任务具有标题 | Data | Must |
| REQ-006 | 任务具有描述 | Data | Should |
| REQ-007 | 任务具有负责人 | Data | Should |
| REQ-008 | 任务具有优先级 | Data | Should |
| REQ-009 | 任务具有截止日期 | Data | Should |
| REQ-010 | 任务具有状态 | Data | Must |
| REQ-011 | 任务状态包括三种指定状态 | Constraint | Must |
| REQ-012 | 用户可以查看项目任务 | Functional | Must |
| REQ-013 | 用户可以按状态筛选任务 | Functional | Must |
| REQ-014 | 用户可以修改任务 | Functional | Must |
| REQ-015 | 用户可以删除任务 | Functional | Must |
| REQ-016 | 用户可以修改任务状态 | Functional | Must |
| REQ-017 | 完成任务时记录完成时间 | Business Rule | Must |
| REQ-018 | 一个项目可以包含多个任务 | Relationship | Must |
| REQ-019 | 一个任务只能属于一个项目 | Constraint | Must |
| REQ-020 | 任务标题不能为空 | Constraint | Must |
| REQ-021 | 项目名称不能为空 | Constraint | Must |
| REQ-022 | 系统提供 Web 界面 | Interface | Must |
| REQ-023 | 支持常见桌面浏览器 | Compatibility | Must |
| REQ-024 | 系统支持本地运行 | Deployment | Must |
| REQ-025 | 数据保存在本地数据库 | Persistence | Must |

### 4.2 待澄清问题

以下问题不允许 Agent 擅自确定：

| ID | 问题 | 默认处理 |
|---|---|---|
| Q-001 | 是否需要登录和多用户隔离？ | MVP 暂不实现登录，标记为待确认 |
| Q-002 | 负责人是否必须关联系统用户？ | MVP 采用可选文本字段 |
| Q-003 | 优先级具体有哪些等级？ | 建议低、中、高，待确认 |
| Q-004 | 删除任务是否需要软删除？ | MVP 暂采用逻辑删除策略建议，需确认 |
| Q-005 | 截止日期是否允许早于当前日期？ | 暂不增加限制 |
| Q-006 | 任务是否允许从已完成重新打开？ | 作为可配置状态转换规则，待确认 |

### 4.3 需求基线

Golden Project 首次运行时，Agent 必须：

1. 解析原始需求。
2. 生成原子需求。
3. 分析歧义和冲突。
4. 输出待澄清问题。
5. 获取必要的用户决策。
6. 生成 Requirement Baseline。

未确认问题可以进入待决策清单，但不得将其推断结果标记为用户已确认。

---

## 5. 领域模型基线

### 5.1 核心领域对象

| 对象 | 说明 |
|---|---|
| Project | 项目 |
| Task | 任务 |
| TaskPriority | 任务优先级 |
| TaskStatus | 任务状态 |

### 5.2 Project

| 属性 | 类型 | 约束 |
|---|---|---|
| id | UUID | 必填、唯一 |
| name | String | 必填、非空 |
| description | String | 可选 |
| createdAt | DateTime | 必填 |
| updatedAt | DateTime | 必填 |

### 5.3 Task

| 属性 | 类型 | 约束 |
|---|---|---|
| id | UUID | 必填、唯一 |
| projectId | UUID | 必填 |
| title | String | 必填、非空 |
| description | String | 可选 |
| assignee | String | 可选 |
| priority | TaskPriority | 必填 |
| dueDate | Date | 可选 |
| status | TaskStatus | 必填 |
| completedAt | DateTime | 可选 |
| createdAt | DateTime | 必填 |
| updatedAt | DateTime | 必填 |

### 5.4 枚举定义

TaskStatus：

- TODO
- IN_PROGRESS
- DONE

TaskPriority：

- LOW
- MEDIUM
- HIGH

优先级枚举属于 Golden Project 的参考建模决策。若原始需求未得到用户确认，应在生成的模型中标记为待确认或采用可配置 Schema，而不能伪装成原始需求明确规定。

### 5.5 领域关系

```mermaid
erDiagram
    PROJECT ||--o{ TASK : contains

    PROJECT {
        uuid id PK
        string name
        string description
        datetime created_at
        datetime updated_at
    }

    TASK {
        uuid id PK
        uuid project_id FK
        string title
        string description
        string assignee
        string priority
        string status
        date due_date
        datetime completed_at
        datetime created_at
        datetime updated_at
    }
```

### 5.6 业务规则

**BR-001：项目名称约束**

Project.name 必须存在且不能为空。

**BR-002：任务标题约束**

Task.title 必须存在且不能为空。

**BR-003：任务归属约束**

每个 Task 必须关联且仅关联一个 Project。

**BR-004：任务状态约束**

Task.status 必须属于定义的 TaskStatus。

**BR-005：完成时间约束**

任务进入 DONE 状态时，系统应记录 completedAt。

**BR-006：状态回退约束**

从 DONE 返回其他状态时，是否清空 completedAt 必须由明确的状态策略决定，不能由生成器任意推断。

**BR-007：删除项目约束**

项目存在任务时，删除项目的行为必须遵守明确的级联或阻止删除策略。

首期建议采用阻止删除非空项目的方式，避免意外丢失任务。

---

## 6. Software Model 基线

### 6.1 软件模块

| 模块 | 职责 |
|---|---|
| Project Management | 项目管理 |
| Task Management | 任务管理 |
| Task Query | 任务查询和筛选 |
| Persistence | 数据持久化 |
| Web Presentation | Web 界面 |
| Application API | HTTP 接口 |

### 6.2 API 资源

| 资源 | 方法 | 路径 |
|---|---|---|
| Projects | GET | /api/v1/projects |
| Project | POST | /api/v1/projects |
| Project | GET | /api/v1/projects/{id} |
| Project | PATCH | /api/v1/projects/{id} |
| Project | DELETE | /api/v1/projects/{id} |
| Tasks | GET | /api/v1/projects/{id}/tasks |
| Task | POST | /api/v1/projects/{id}/tasks |
| Task | GET | /api/v1/tasks/{id} |
| Task | PATCH | /api/v1/tasks/{id} |
| Task | DELETE | /api/v1/tasks/{id} |
| Task Status | PATCH | /api/v1/tasks/{id}/status |

### 6.3 查询能力

任务列表支持：

- 按项目查询。
- 按状态筛选。
- 按优先级筛选。
- 按负责人筛选。
- 按截止日期排序。

筛选能力中超出原始需求的部分属于可选扩展，不应自动提升为 Must 需求。

---

## 7. Implementation Model 基线

### 7.1 前端工程结构

```text
taskflow/
  apps/
    web/
      src/
        app/
        components/
        features/
          projects/
          tasks/
        services/
        routes/
        styles/
      package.json
      vite.config.ts
```

### 7.2 后端工程结构

```text
taskflow/
  apps/
    server/
      src/
        domain/
          project/
          task/
        application/
          project/
          task/
        infrastructure/
          persistence/
        interfaces/
          http/
        main.rs
      Cargo.toml
```

### 7.3 数据库结构

首期采用 SQLite。

核心表：

- projects
- tasks

要求：

- 主键稳定。
- 外键约束开启。
- 必填字段具有 NOT NULL 约束。
- 状态字段使用受控值。
- 时间字段使用统一格式。
- 删除策略必须与领域规则一致。

### 7.4 工程运行要求

生成项目至少提供：

- 前端开发启动命令。
- 后端开发启动命令。
- 数据库初始化命令。
- 数据库迁移机制。
- 单元测试命令。
- 集成测试命令。
- 生产构建命令。
- 项目 README。

---

## 8. Prototype 基线

### 8.1 Prototype 定义

Golden Project 必须绑定一个正式 Prototype 资产，而不是由 Agent 临时拼接代码片段。

Prototype 应包含：

- Manifest。
- 技术栈声明。
- 模型类型兼容声明。
- Prototype Mapping。
- 工程目录结构。
- 模板文件。
- 生成规则。
- 参数定义。
- 验证规则。
- 版本信息。

### 8.2 Prototype Manifest 示例

```yaml
id: taskflow-react-rust-sqlite
name: TaskFlow React Rust SQLite
version: 1.0.0

technology:
  frontend:
    framework: react
    language: typescript
    bundler: vite
  backend:
    language: rust
    http: rest
  database:
    engine: sqlite

capabilities:
  - project-management
  - task-management
  - rest-api
  - local-persistence

model_support:
  - domain-model
  - software-model
  - implementation-model

generation:
  strategy: template-driven
  incremental: true

verification:
  build: true
  unit_test: true
  integration_test: true
```

该 Manifest 为概念示例，正式字段和 Schema 必须遵循 MLT-08-02。

### 8.3 Prototype Mapping

| 模型元素 | 工程目标 |
|---|---|
| Domain Entity | Rust Domain Entity |
| Domain Attribute | Rust Struct Field |
| Domain Relationship | Domain Reference / Database Foreign Key |
| Enum | Rust Enum |
| Business Rule | Domain Validation |
| Application Service | Rust Application Service |
| API Resource | HTTP Handler |
| UI Module | React Feature Module |
| Persistence Entity | SQLite Table |
| Schema Constraint | Runtime / Database Constraint |

### 8.4 Mapping 原则

- 模型语义优先于模板默认值。
- 不允许通过模板静默改变模型约束。
- 映射缺失时必须报告。
- 无法映射的元素必须产生明确问题。
- 模型与工程之间必须保留追踪关系。

---

## 9. Golden MCP Workflow

### 9.1 需求处理阶段

```text
import_requirement_source
        |
        v
parse_requirements
        |
        v
analyze_requirements
        |
        v
clarify_requirements
        |
        v
create_requirement_baseline
```

预期产物：

- Requirement Source。
- Atomic Requirements。
- Ambiguity Report。
- Clarification Records。
- Requirement Baseline。

### 9.2 建模阶段

```text
discover_schemas
        |
        v
create_model
        |
        v
create_model_element
        |
        v
create_model_relationship
        |
        v
validate_model
        |
        v
create_model_baseline
```

预期产物：

- Domain Model。
- Software Model。
- Implementation Model。
- Schema References。
- Validation Report。
- Model Baseline。

### 9.3 Prototype 阶段

```text
discover_prototypes
        |
        v
inspect_prototype
        |
        v
validate_prototype
        |
        v
select_prototype
```

预期产物：

- Prototype Candidate List。
- Compatibility Report。
- Selected Prototype。
- Prototype Version Reference。

### 9.4 工程生成阶段

```text
create_generation_plan
        |
        v
check_generation_readiness
        |
        v
request_approval
        |
        v
generate_project
        |
        v
get_generation
        |
        v
get_generation_diff
```

如果风险策略判定无需人工审批，可以按授权策略继续执行；需要审批时必须取得有效批准。

预期产物：

- Generation Plan。
- Readiness Report。
- Approval Record（如适用）。
- Generation Record。
- Generated Project。
- Generation Diff。

### 9.5 工程验证阶段

```text
verify_project_build
        |
        v
verify_project_tests
        |
        v
verify_project
        |
        v
create_project_baseline
```

预期产物：

- Build Result。
- Test Result。
- Verification Report。
- Project Baseline。

---

## 10. Generation 前置条件

`generate_project` 必须验证：

| 条件 | 验证要求 |
|---|---|
| Requirement Baseline | 存在且符合当前任务要求 |
| Model Baseline | 存在且处于可生成状态 |
| Model Validation | 通过规定质量门禁 |
| Prototype | 已注册、有效且兼容 |
| Prototype Version | 固定版本 |
| Prototype Mapping | 完整且验证通过 |
| Generation Plan | 已创建并通过检查 |
| Target Project | 标识和目标位置明确 |
| Generation Strategy | 明确生成策略 |
| Authorization | 权限检查通过 |
| Approval | 需要审批时已完成 |

任何强制条件不满足时，生成必须被拒绝，并返回机器可读取的失败原因。

---

## 11. 生成结果验收

### 11.1 功能验收

| 测试 ID | 验收内容 | 预期结果 |
|---|---|---|
| GT-001 | 创建项目 | 成功创建 |
| GT-002 | 空项目名称 | 拒绝保存 |
| GT-003 | 创建任务 | 成功创建 |
| GT-004 | 空任务标题 | 拒绝保存 |
| GT-005 | 查询项目任务 | 返回正确任务 |
| GT-006 | 按状态筛选 | 返回匹配任务 |
| GT-007 | 修改任务 | 更新正确 |
| GT-008 | 修改任务状态 | 状态正确变化 |
| GT-009 | 完成任务 | 记录完成时间 |
| GT-010 | 查询不存在的任务 | 返回明确错误 |
| GT-011 | 删除任务 | 符合删除策略 |
| GT-012 | 删除非空项目 | 符合项目删除规则 |

### 11.2 工程验收

- 前端依赖安装成功。
- 后端依赖构建成功。
- 数据库初始化成功。
- 前后端可以启动。
- API 可正常访问。
- 单元测试通过。
- 集成测试通过。
- 核心浏览器流程通过。
- README 中的运行步骤可以复现。

### 11.3 模型追踪验收

每个核心生成文件必须能够追踪至：

`Project Artifact → Prototype Mapping → Implementation Model → Software Model → Domain Model → Requirement`

无法建立追踪关系的文件必须标记为模板基础设施文件、运行时文件或其他明确类别，不得伪造需求来源。

---

## 12. 增量演进验证

Golden Project 第二阶段增加一个需求：

> 任务应支持标签，用户可以为任务添加多个标签，并按照标签筛选任务。

验证流程：

1. 导入新增需求。
2. 建立新增 Requirement。
3. 分析影响范围。
4. 修改 Domain Model。
5. 验证模型。
6. 生成新 Model Revision。
7. 分析 Prototype Mapping。
8. 创建增量 Generation Plan。
9. 生成工程差异。
10. 执行冲突检查。
11. 执行增量同步。
12. 运行回归测试。
13. 创建新的 Project Baseline。

### 12.1 增量验收

- 原有 Project 和 Task 功能不得丢失。
- 已有数据不得因结构变更而丢失。
- 标签模型必须符合新的模型基线。
- 生成器必须区分新增、修改和人工维护内容。
- 冲突必须显式报告。
- 回归测试必须覆盖原有核心能力。

---

## 13. Golden Project 证据体系

每次 Golden Project 执行必须保存以下证据：

| 证据编号 | 证据内容 |
|---|---|
| GP-E01 | 原始需求文档 |
| GP-E02 | 需求解析结果 |
| GP-E03 | 需求歧义与澄清记录 |
| GP-E04 | Requirement Baseline |
| GP-E05 | Domain Model |
| GP-E06 | Software Model |
| GP-E07 | Implementation Model |
| GP-E08 | Model Validation Report |
| GP-E09 | Prototype Manifest |
| GP-E10 | Prototype Compatibility Report |
| GP-E11 | Generation Plan |
| GP-E12 | Generation Execution Record |
| GP-E13 | Generated Project |
| GP-E14 | Build and Test Results |
| GP-E15 | Verification Report |
| GP-E16 | Project Baseline |
| GP-E17 | Requirement-to-Artifact Traceability |
| GP-E18 | Incremental Generation Evidence |

证据必须具有项目标识、版本、执行时间和关联执行记录。

---

## 14. Golden Project 通过标准

### 14.1 核心标准

| 维度 | 通过条件 |
|---|---|
| Requirement | 原始需求可解析且来源可追踪 |
| Clarification | 未确认事项不会被静默固化 |
| Model | 结构和语义符合 Schema |
| Validation | 关键验证规则执行成功 |
| Prototype | Manifest 和 Mapping 有效 |
| Generation | 正式生成流程可完成 |
| Build | 生成工程能够构建 |
| Test | 核心功能测试通过 |
| Verification | 验证结果有证据 |
| Traceability | 核心需求可追踪到工程资产 |
| Incremental | 新需求可增量演进且不破坏既有功能 |

### 14.2 不通过情形

以下任一情况发生，即判定 Golden Project 不通过：

1. Agent 直接根据 Prompt 生成工程，绕过正式模型。
2. 需求解析结果无法追踪原始来源。
3. 未确认的需求被伪装为已确认。
4. 模型无法通过 Schema 或关键语义验证。
5. Prototype 不具备正式 Manifest。
6. Mapping 缺失却继续正式生成。
7. 生成工程无法构建。
8. 核心测试失败。
9. 工程文件无法追踪其生成来源。
10. 增量生成破坏已有功能且没有冲突报告。

---

## 15. 与其他规范的关系

| 规范 | 关联内容 |
|---|---|
| MLT-04 | 五层统一模型体系 |
| MLT-05 | 需求解析与需求建模 |
| MLT-06 | Agent 与 MCP 执行 |
| MLT-07 | 模型验证和转换 |
| MLT-08 | Prototype 和工程生成 |
| MLT-09 | Project 生命周期和增量演进 |
| MLT-11 | 权限、审批和审计 |
| MLT-12 | 系统模块和集成架构 |
| MLT-13 | 工程技术栈 |
| MLT-14 | API、CLI 和 MCP 契约 |
| MLT-15 | 测试、质量和发布 |

---

## 16. 设计决策

| 编号 | 决策 |
|---|---|
| BASE-04-D01 | TaskFlow 是首个标准 Golden Project。 |
| BASE-04-D02 | Golden Project 用于验证平台能力，不构成产品业务边界。 |
| BASE-04-D03 | 原始需求、需求基线和模型基线必须独立保存。 |
| BASE-04-D04 | Prototype 必须作为正式资产参与工程生成。 |
| BASE-04-D05 | 工程生成必须基于验证通过的模型和映射。 |
| BASE-04-D06 | 生成工程必须具备构建和测试证据。 |
| BASE-04-D07 | 工程资产必须支持需求追踪。 |
| BASE-04-D08 | Golden Project 必须覆盖增量演进。 |
| BASE-04-D09 | 示例中的技术栈不构成平台唯一技术栈。 |
| BASE-04-D10 | Golden Project 通过状态必须由实际执行证据决定。 |

---

**文档结束**