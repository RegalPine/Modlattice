# MLT-ARCH-009：Prototype Mapping 与工程生成引擎架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-009  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范

---

## 1. 设计目标

本规范定义 Modlattice 如何将经过验证的软件模型和 Implementation Model，通过 Prototype Mapping 转换为实际的软件工程项目。

这是 Modlattice 核心价值链的关键架构：

`Requirement → Model → Prototype → Project`

其中：

- Model 描述软件工程应该具有什么结构、语义和约束。
- Prototype 提供目标工程的技术结构、模板、依赖和生成能力。
- Prototype Mapping 定义模型语义如何映射到工程结构。
- Generator 根据确定的输入执行转换，创建实际项目。

本架构必须解决：

1. 模型元素如何映射到工程文件、目录和代码结构。
2. 模型约束如何转化为工程生成规则。
3. Prototype 如何参与生成计划。
4. 如何保证生成过程可追踪、可重复和可验证。
5. 如何避免 Agent 直接通过 Prompt 生成不可控工程。
6. 如何支持工程增量更新，而不覆盖用户已有修改。
7. 如何为后续 Project Workspace 和工程演进提供稳定基础。

核心原则：

- Model Driven：工程生成必须由正式模型驱动。
- Mapping Governed：映射规则必须显式定义和验证。
- Prototype Bound：生成必须绑定确定的 Prototype 版本。
- Deterministic Execution：相同输入和生成环境应得到可解释、可复现的结果。
- Traceable Artifact：生成产物必须能够追溯到输入模型。
- Safe Mutation：更新现有工程必须保护用户修改。

## 2. 核心概念与职责边界

### 2.1 Model Mapping

Model Mapping 是不同模型之间的语义转换。

例如：

- Requirement Model → Domain Model
- Domain Model → Software Model
- Software Model → Implementation Model

它解决的是：

> 一个模型中的语义如何转化为另一个模型中的语义？

### 2.2 Prototype Mapping

Prototype Mapping 是模型语义到具体工程实现结构的映射。

例如：

- Software Component → React Component。
- Domain Entity → TypeScript Type 或后端实体。
- API Operation → REST Endpoint。
- Model Relationship → 外键、引用或关联服务。
- UI Model → 页面、组件和交互结构。
- Deployment Model → 构建及运行配置。

它解决的是：

> 模型中的元素如何在某个确定的工程原型中实现？

### 2.3 Generation

Generation 是一次完整的工程生成活动。

它记录：

- 输入模型基线。
- Prototype 版本。
- Mapping 版本。
- Generator 版本。
- 生成策略。
- 目标 Workspace。
- 输出资产。
- 执行状态。
- 验证结果。

### 2.4 Project

Project 是生成后持续存在的软件工程资产。

它可以经历：

- 首次生成。
- 人工修改。
- 增量同步。
- 构建和测试。
- 版本提交。
- 再次生成。
- 工程交付。

Generation 是一次活动，Project 是持续存在的工程资产，二者不能混为一谈。

## 3. 总体架构

### 3.1 逻辑架构

```text
              Implementation Model
                       |
                       v
                Model Validator
                       |
                       v
                Input Baseline
                       |
                       v
                Prototype Resolver
                       |
                       v
               Mapping Resolver
                       |
                       v
                Generation Planner
                       |
                       v
                Generation Engine
                       |
          +------------+------------+
          |            |            |
          v            v            v
     Template      Code Rule     Asset Rule
      Engine        Engine        Engine
          |            |            |
          +------------+------------+
                       |
                       v
                Artifact Writer
                       |
                       v
                 Project Workspace
                       |
                       v
                Generation Report
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Generation Application Service | 生成用例入口 |
| Generation Precondition Checker | 检查生成前置条件 |
| Input Baseline Resolver | 固定生成输入 |
| Prototype Resolver | 解析 Prototype 版本 |
| Mapping Resolver | 解析映射规则 |
| Generation Planner | 构建生成计划 |
| Mapping Engine | 执行模型到工程的映射 |
| Template Engine | 渲染模板 |
| Code Rule Engine | 执行代码生成规则 |
| Asset Writer | 创建和更新文件 |
| Conflict Detector | 检测文件冲突 |
| Generation Recorder | 记录生成过程 |
| Generation Reporter | 输出结果和诊断信息 |

这些组件首期属于模块化单体内部组件。

## 4. Generation 输入契约

### 4.1 输入定义

生成请求不能仅包含自然语言描述。

正式生成请求至少需要：

```text
GenerationRequest
  project_id
  input_baseline_id
  prototype_id
  prototype_version
  mapping_version
  target_workspace
  generation_mode
  overwrite_policy
  execution_policy
```

其中：

- `project_id`：目标 Project。
- `input_baseline_id`：固定的模型和依赖输入。
- `prototype_id`：明确的工程原型。
- `prototype_version`：明确的原型版本。
- `mapping_version`：明确的映射规则版本。
- `target_workspace`：目标工程目录。
- `generation_mode`：生成模式。
- `overwrite_policy`：文件冲突处理策略。
- `execution_policy`：生成执行约束。

### 4.2 前置条件

生成开始前必须检查：

1. Project 身份有效。
2. Baseline 存在且可解析。
3. Implementation Model 存在。
4. 相关 Schema 版本可用。
5. 必要模型验证通过。
6. Prototype 已发布。
7. Prototype 与模型兼容。
8. Mapping 完整且可执行。
9. Generator 版本明确。
10. Workspace 可访问。
11. 文件写入权限有效。
12. 覆盖策略明确。

前置条件不满足时，生成必须被拒绝，并返回具体失败项。

### 4.3 输入冻结

生成过程中不得隐式读取不断变化的最新模型。

所有模型输入应通过 Baseline 固定。

如果生成期间模型发生变化，不得影响当前 Generation 的输入。

后续生成需要使用新 Baseline 或显式确认的输入版本。

## 5. Prototype Mapping 架构

### 5.1 Mapping Definition

Mapping Definition 是 Prototype 中正式定义的模型到工程映射规则。

建议字段：

```text
PrototypeMapping
  mapping_id
  prototype_id
  prototype_version
  mapping_version
  source_model_types
  target_artifact_types
  rules
  dependencies
  validation_rules
```

Mapping 必须能够明确识别输入模型类型和输出工程资产类型。

### 5.2 Mapping Rule

每条映射规则至少包含：

```text
MappingRule
  rule_id
  source_selector
  target_selector
  transformation
  conditions
  dependencies
  priority
  conflict_policy
```

例如：

```yaml
rule:
  id: domain-entity-to-typescript
  source:
    model_type: domain.entity
  target:
    artifact_type: source_file
    path: src/domain/{{entity.name}}.ts
  transformation:
    type: template
    template: templates/domain/entity.ts.tpl
```

该示例仅用于表达规则结构，正式 Mapping Schema 需要由 Prototype 契约进一步定义。

### 5.3 Mapping 规则类型

首期建议支持：

| 类型 | 用途 |
|---|---|
| Direct Mapping | 直接属性映射 |
| Structural Mapping | 结构和层级转换 |
| Template Mapping | 模板渲染 |
| Conditional Mapping | 条件驱动映射 |
| Relationship Mapping | 关系映射 |
| Composite Mapping | 多模型组合映射 |

首期不要求引入通用图转换语言或复杂规则 DSL。

优先使用结构化声明与受控转换器。

### 5.4 Mapping 规则执行约束

1. 每条规则具有稳定 rule_id。
2. 输入来源必须明确。
3. 输出目标必须明确。
4. 规则之间的依赖必须可解析。
5. 规则冲突必须有明确策略。
6. 未匹配的关键模型元素必须报告。
7. 不得静默丢弃重要模型语义。
8. 不得依赖不可控的自然语言推断补齐映射。

### 5.5 Mapping 完整性

Mapping Resolver 必须检查：

- 必需模型类型是否覆盖。
- 关键属性是否被处理。
- 关键关系是否被映射。
- 输出文件路径是否冲突。
- 转换器是否存在。
- 模板是否存在。
- 规则依赖是否满足。
- 映射版本是否确定。

映射覆盖率可以用于诊断，但不能用一个简单百分比替代语义正确性判断。

## 6. Generation Planner

### 6.1 职责

Generation Planner 根据 Baseline、Prototype 和 Mapping 构建确定性的生成计划。

它负责：

1. 读取输入模型。
2. 解析模型依赖。
3. 展开映射规则。
4. 生成目标工程资产清单。
5. 解析文件路径。
6. 检查目标冲突。
7. 建立生成任务依赖关系。
8. 输出可检查的 Generation Plan。

### 6.2 Generation Plan

建议结构：

```text
GenerationPlan
  generation_id
  project_id
  input_baseline_id
  prototype_ref
  mapping_ref
  generator_version
  target_workspace
  planned_artifacts
  execution_order
  unresolved_items
  conflict_summary
  plan_hash
```

每个计划产物至少包含：

```text
PlannedArtifact
  artifact_id
  artifact_type
  target_path
  source_model_refs
  mapping_rule_refs
  template_ref
  dependencies
  content_strategy
```

### 6.3 计划预览

生成前应允许用户或 Agent 检查：

- 将创建哪些文件。
- 将更新哪些文件。
- 将保留哪些文件。
- 将删除哪些文件。
- 哪些模型元素尚未映射。
- 哪些文件存在冲突。
- 哪些操作需要确认。

首期建议支持 Dry Run。

Dry Run 只生成计划，不修改目标 Workspace。

## 7. Generation Engine

### 7.1 执行流程

```text
Receive Generation Request
          |
Validate Preconditions
          |
Resolve Input Baseline
          |
Resolve Prototype
          |
Resolve Mapping
          |
Build Generation Plan
          |
Validate Plan
          |
Apply Execution Policy
          |
Execute Mapping Rules
          |
Render Templates
          |
Generate Artifacts
          |
Write to Workspace
          |
Record Artifact Trace
          |
Run Post-generation Checks
          |
Finalize Generation
```

### 7.2 生成引擎职责

Generation Engine 负责：

- 解释 Generation Plan。
- 调用 Mapping Engine。
- 执行模板渲染。
- 生成目标文件内容。
- 处理生成依赖顺序。
- 协调文件写入。
- 记录执行状态。
- 生成报告。

它不负责：

- 定义领域模型语义。
- 决定未经确认的业务规则。
- 自行修改正式 Model。
- 任意执行 Agent 提供的 Shell 命令。
- 隐式覆盖已有用户文件。

### 7.3 模板引擎

模板引擎负责将结构化上下文渲染为目标文本文件。

必须支持：

- 确定性输入。
- 明确模板版本。
- 受控变量访问。
- 缺失变量检测。
- 输出编码规范。
- 模板错误诊断。

首期应避免让模板直接访问整个模型仓库或任意系统资源。

### 7.4 代码生成规则

对于需要复杂代码逻辑的产物，应优先采用受控 Generator Component，而不是将所有内容交给模板字符串。

例如：

- TypeScript Type Generator。
- REST API Generator。
- Database Schema Generator。
- React Component Generator。
- Project Configuration Generator。

Generator Component 必须具有明确输入输出契约，并能独立测试。

## 8. 文件生成与冲突管理

### 8.1 文件写入策略

生成器不得直接无条件覆盖目标文件。

应先计算目标文件状态：

| 状态 | 含义 |
|---|---|
| ABSENT | 文件不存在 |
| UNMODIFIED | 文件与上次生成版本一致 |
| USER_MODIFIED | 用户修改过 |
| GENERATED_MODIFIED | 生成器新版本与旧版本不同 |
| CONFLICTED | 生成结果与用户修改无法安全合并 |

### 8.2 覆盖策略

建议支持：

- CREATE_ONLY：只创建不存在的文件。
- SAFE_UPDATE：只更新可确认未被用户修改的文件。
- PREVIEW_ONLY：只预览变更。
- EXPLICIT_OVERWRITE：经明确授权后覆盖。
- MERGE_WHEN_SAFE：仅在存在可靠合并策略时合并。

首期默认采用 SAFE_UPDATE。

不得把 EXPLICIT_OVERWRITE 作为默认策略。

### 8.3 原子写入

单文件写入应采用：

1. 生成临时文件。
2. 校验输出内容。
3. 确认目标状态。
4. 执行原子替换（平台支持时）。
5. 记录写入结果。

多文件生成不能天然依赖文件系统事务。

应通过 Generation Journal 记录每个文件的写入状态，以便失败后恢复或回滚可逆操作。

### 8.4 与 Workspace 的写入契约

生成和增量同步共用 ARCH-010 的 Workspace 写入入口。Generation Plan 固定输入基线、原型、映射版本、目标快照和计划摘要。写入前登记操作 ID、预期文件摘要及目标摘要，并重新检查当前文件状态。

每次文件操作记录计划、写入和追踪提交结果。中断后按操作 ID 对账文件、Journal 和追踪记录；已完成的操作不重复写入。文件发生外部变化时保留当前内容并报告冲突。恢复无法确认结果时暂停该操作并交人工处理。

写入完成且追踪记录持久化后执行后置检查。生成状态与检查结论分别记录，检查失败不得标记工程验收通过。

### 8.5 删除文件

生成器不得因为新版本 Mapping 不再产生某文件，就直接删除用户文件。

删除必须满足：

- 文件属于受管理生成资产。
- 文件来源和历史状态明确。
- 文件没有用户修改，或已获得明确确认。
- 删除操作已经进入 Generation Plan。
- 删除行为被记录。

## 9. 增量生成与工程同步

### 9.1 增量生成目标

增量生成用于将新的模型和 Prototype 变化同步到已有 Project。

它不是简单地重新执行全部模板。

必须识别：

- 输入模型变化。
- Mapping 变化。
- Prototype 变化。
- Generator 变化。
- 工程文件变化。
- 上次生成结果。

### 9.2 增量计算依据

建议使用以下输入：

```text
IncrementalGenerationContext
  previous_generation_id
  previous_baseline_id
  current_baseline_id
  previous_prototype_version
  current_prototype_version
  previous_mapping_version
  current_mapping_version
  workspace_state
```

增量分析应生成变更集合：

- ADDED
- MODIFIED
- REMOVED
- UNCHANGED
- CONFLICTED

### 9.3 增量处理策略

| 情况 | 建议处理 |
|---|---|
| 新增模型元素 | 生成新增产物 |
| 模型属性变化 | 更新相关产物 |
| 模型关系变化 | 更新关联产物 |
| Mapping 规则变化 | 重新计算受影响产物 |
| Prototype 模板变化 | 重新评估关联产物 |
| 用户修改生成文件 | 保留修改并报告冲突 |
| 模型元素删除 | 生成删除候选，不自动删除文件 |

### 9.4 首期范围

首期支持：

- 生成前后文件清单比较。
- 变化产物识别。
- 用户修改检测。
- 安全更新。
- 冲突报告。

复杂语义合并和任意代码自动重构属于后续能力。

## 10. Generation Traceability

### 10.1 追踪目标

每个生成产物必须能够回答：

- 它来自哪个模型？
- 使用了哪个模型 Revision？
- 使用了哪条 Mapping Rule？
- 使用了哪个模板？
- 使用了哪个 Prototype 版本？
- 属于哪次 Generation？
- 是否被用户修改？

### 10.2 Artifact Generation Trace

建议结构：

```text
ArtifactGenerationTrace
  artifact_id
  project_id
  generation_id
  target_path
  source_model_refs
  source_revision_refs
  mapping_rule_refs
  template_ref
  prototype_version
  generated_hash
  generated_at
  ownership_status
```

### 10.3 追踪粒度

首期至少支持文件级追踪。

关键代码生成器应支持类型级或模型元素级追踪。

不要求首期实现完整的代码 AST 级追踪，但架构应允许后续扩展。

## 11. 可复现生成

### 11.1 可复现条件

可复现生成至少依赖：

- 相同输入 Baseline。
- 相同 Prototype Package。
- 相同 Mapping 版本。
- 相同 Generator 版本。
- 相同模板和转换器。
- 相同依赖锁定信息。
- 兼容的运行环境。
- 确定的生成策略。

### 11.2 生成指纹

建议定义 Generation Fingerprint：

```text
GenerationFingerprint
  input_baseline_hash
  prototype_package_hash
  mapping_hash
  generator_version
  dependency_lock_hash
  execution_policy_hash
```

该指纹用于判断两次生成的输入条件是否一致。

不能仅依赖 Generation ID 判断生成结果是否可复现。

### 11.3 非确定性来源

可能导致结果不一致的因素包括：

- 未锁定依赖版本。
- 动态下载外部资源。
- 系统时间或随机数。
- 环境变量差异。
- 未版本化的模板。
- 不同平台的换行符和路径格式。

生成器应尽可能消除这些影响，并在无法消除时记录环境差异。

## 12. 安全与执行治理

### 12.1 执行边界

Generator 只能在明确授权的 Workspace 中写入。

必须限制：

- 文件系统访问范围。
- 命令执行范围。
- 网络访问。
- 外部进程权限。
- 资源消耗。
- 执行超时。

### 12.2 不可信内容

需求文档、模型字段、模板内容和外部依赖均可能包含不可信数据。

不得将其中的文本自动解释为系统命令。

如果 Prototype 需要执行脚本，必须经过明确的执行策略检查。

### 12.3 审计

至少记录：

- Generation ID。
- Actor。
- 输入 Baseline。
- Prototype 和 Mapping 版本。
- Generator 版本。
- Workspace。
- 文件写入结果。
- 覆盖和删除操作。
- 失败原因。
- 人工确认记录。

## 13. P0 / P1 实施范围

### 13.1 P0

| 能力 | 要求 |
|---|---|
| Generation Request | 正式生成输入契约 |
| Preconditions | 生成前置条件检查 |
| Baseline Resolver | 固定输入模型版本 |
| Prototype Resolver | 固定 Prototype 版本 |
| Mapping Resolver | 加载正式映射规则 |
| Mapping Engine | 基础映射执行 |
| Template Engine | 受控模板渲染 |
| Generation Planner | 生成计划 |
| Dry Run | 生成前预览 |
| Artifact Writer | 安全文件写入 |
| Conflict Detector | 文件冲突检测 |
| Generation Journal | 执行过程记录 |
| Artifact Trace | 文件级生成追踪 |
| Generation Report | 结构化结果报告 |

### 13.2 P1

- 高级增量分析。
- 类型级追踪。
- 语义代码合并。
- 高级生成缓存。
- 多语言 Generator。
- 多目标工程生成。
- 复杂 Mapping 组合。
- 高级生成性能优化。
- 分布式生成执行。
- 可视化 Mapping 编辑器。

## 14. 验收标准

1. 生成请求必须绑定输入 Baseline。
2. 生成请求必须绑定明确 Prototype 和 Mapping 版本。
3. 模型验证不通过时不得正常生成。
4. Mapping 必须明确输入和输出。
5. 生成前能够输出 Generation Plan。
6. Dry Run 不修改目标 Workspace。
7. 生成结果能够追踪到模型 Revision 和 Mapping Rule。
8. 文件写入不会无条件覆盖用户修改。
9. 删除操作必须经过独立安全检查。
10. 生成失败能够通过 Generation Journal 诊断。
11. 相同输入条件能够生成可比较的结果。
12. 用户修改与生成器变化能够被区分。
13. Agent 不能通过任意 Prompt 绕过正式生成流程。
14. 生成过程能够提供结构化报告。

### 14.1 Golden Project 验收

TaskFlow 案例至少验证：

- 使用已确认的 Implementation Model。
- 创建固定 Baseline。
- 解析 React + TypeScript + Vite Prototype。
- 装载对应 Mapping。
- 生成完整工程计划。
- Dry Run 检查目标文件清单。
- 正式生成工程。
- 执行构建和测试。
- 修改模型后进行增量生成。
- 人工修改生成文件后触发冲突检测。
- 检查 Artifact Trace。
- 使用相同 Baseline 和版本信息重现生成结果。

上述内容是待执行的工程验收要求，尚不能据此宣称 Golden Project 已经生成或通过测试。

## 15. 与后续架构文档的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-003 | 消费统一模型运行时 |
| MLT-ARCH-004 | 使用 Schema 和类型系统 |
| MLT-ARCH-005 | 使用 Revision、Version 和 Baseline |
| MLT-ARCH-006 | 通过 Application Service 暴露生成能力 |
| MLT-ARCH-007 | 通过 Agent 和 MCP 调用生成能力 |
| MLT-ARCH-008 | 使用 Prototype Runtime 和 Package |
| MLT-ARCH-010 | 向 Project Workspace 写入和同步工程资产 |
| MLT-ARCH-011 | 建立 Artifact Traceability |
| MLT-ARCH-012 | 依赖执行权限、隔离和审计 |
| MLT-ARCH-014 | 对外提供统一生成 API、CLI 和 MCP 接口 |

## 16. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| 生成输入 | Model Baseline |
| 原型输入 | 明确 Prototype Version |
| 映射输入 | 明确 Mapping Version |
| 生成计划 | 独立 Generation Plan |
| 生成执行 | Generator Runtime |
| 模板渲染 | 受控 Template Engine |
| 代码生成 | 可测试 Generator Component |
| 生成预览 | Dry Run |
| 文件更新 | 默认 SAFE_UPDATE |
| 文件删除 | 显式计划与安全检查 |
| 冲突检测 | 基于生成历史和文件状态 |
| 追踪粒度 | 首期文件级 |
| 可复现性 | Generation Fingerprint |
| 增量生成 | 基于模型、映射和工程变化分析 |

**最终架构原则：Prototype Mapping 定义模型语义如何落地为工程结构，Generator 负责按照确定的输入和规则执行转换。工程生成必须是一个可规划、可验证、可追踪、可恢复的正式工程活动，而不是 Agent 根据 Prompt 临时编写一批代码。**
