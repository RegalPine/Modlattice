# MLT-ARCH-010：Project Workspace 与增量同步架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-010  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范  
**基线遗留承接：** CONS-005（定义见 MLT-BASE-05 §13 / 优先级见 MLT-BASE-06 §13.2）  

---

## 1. 设计目标

本规范定义 Modlattice 如何管理生成后的软件工程项目，以及如何在模型持续变化的情况下，将模型变更安全地同步到实际工程。

Modlattice 不应将工程生成理解为一次性的文件输出。工程生成完成后，Project 将进入持续演进状态：

- 模型可能发生变化。
- Prototype 可能升级。
- Mapping 可能调整。
- Generator 可能修复或增强。
- 用户可能直接修改代码。
- 工程可能经历构建、测试和发布。

因此，Modlattice 必须建立 Project Workspace 管理机制，使模型资产与实际工程之间保持可追踪、可比较、可同步的关系。

核心目标：

1. 建立统一 Project Workspace 抽象。
2. 管理工程目录、文件和资产。
3. 建立模型与工程之间的持续关联。
4. 支持工程状态检测和变化识别。
5. 支持安全的增量生成与同步。
6. 保护用户对生成工程所做的人工修改。
7. 为工程构建、测试、验证和交付提供统一执行环境。

核心原则：

- Project First：生成后的工程是持续管理对象。
- Workspace Isolated：工程操作必须具有明确的工作区边界。
- Model Traceable：工程产物必须关联其模型来源。
- User Modification Preserved：用户修改不能被生成器静默覆盖。
- Incremental by Default：优先分析变化范围，避免无差别重新生成。
- Explicit Synchronization：模型变化与工程更新之间必须经过明确同步过程。

## 2. 核心概念

### 2.1 Project

Project 是 Modlattice 管理的软件工程资产。

它包含：

- Project Identity。
- Project Metadata。
- 模型基线引用。
- Prototype 引用。
- Mapping 引用。
- Workspace 引用。
- Generation History。
- Artifact Registry。
- Verification History。
- Project Lifecycle。

Project 具有独立身份，不依赖工程目录路径。

### 2.2 Project Workspace

Project Workspace 是 Project 的实际工程工作空间。

它提供：

- 工程文件访问。
- 目录结构管理。
- 文件状态检测。
- 生成产物更新。
- 工程差异分析。
- 构建和测试执行环境。
- 工程快照和恢复能力。

Workspace 是 Project 的工程操作边界，不是模型仓库。

### 2.3 Artifact

Artifact 是 Workspace 中具有明确身份和用途的工程资产。

包括：

- Source Code。
- Configuration。
- Documentation。
- Test Files。
- Build Scripts。
- Dependency Files。
- Static Assets。
- Deployment Resources。

并非所有文件都必须是 Generator 生成的。Workspace 必须区分生成资产、人工维护资产和外部资产。

### 2.4 Workspace Snapshot

Workspace Snapshot 是某一时刻 Workspace 的状态记录。

它可用于：

- 比较两次生成之间的文件变化。
- 识别用户修改。
- 生成恢复点。
- 记录工程验证时的输入状态。
- 支持问题诊断。

Snapshot 不必复制全部文件内容，可以通过元数据、内容哈希和必要的文件备份实现。

### 2.5 Generation Manifest

Generation Manifest 是某次生成活动的产物登记清单。

它记录：

- 生成活动身份。
- 输入 Baseline。
- Prototype 和 Mapping 版本。
- Generator 版本。
- 生成文件清单。
- 文件哈希。
- 模型来源。
- 规则来源。
- 生成时间。
- 文件所有权状态。

Manifest 是增量同步的重要依据。

## 3. 总体架构

### 3.1 逻辑架构

```text
                    Project Service
                          |
                          v
                  Workspace Manager
                          |
          +---------------+---------------+
          |               |               |
          v               v               v
    Workspace        Artifact         Snapshot
     Resolver        Registry         Manager
          |               |               |
          +---------------+---------------+
                          |
                          v
                   Workspace Runtime
                          |
          +---------------+---------------+
          |               |               |
          v               v               v
     File Scanner    Diff Analyzer    Change Detector
          |               |               |
          +---------------+---------------+
                          |
                          v
                  Synchronization Engine
                          |
             +------------+------------+
             |            |            |
             v            v            v
        Generation    Conflict      Recovery
         Adapter      Resolver       Manager
             |            |            |
             +------------+------------+
                          |
                          v
                   Project Workspace
```

### 3.2 组件职责

| 组件 | 职责 |
|---|---|
| Project Service | 管理 Project 生命周期 |
| Workspace Manager | 管理 Workspace |
| Workspace Resolver | 解析工作区位置和访问方式 |
| Workspace Runtime | 提供受控文件访问 |
| Artifact Registry | 管理工程资产身份与元数据 |
| Snapshot Manager | 管理工作区快照 |
| File Scanner | 扫描工程文件 |
| Change Detector | 识别工程变化 |
| Diff Analyzer | 计算文件差异 |
| Synchronization Engine | 协调模型与工程同步 |
| Conflict Resolver | 处理同步冲突 |
| Recovery Manager | 负责失败恢复 |
| Workspace Event Publisher | 发布工程状态事件 |

## 4. Project 生命周期

### 4.1 Project 状态

建议定义：

```text
CREATED
  |
  v
INITIALIZING
  |
  v
ACTIVE
  |
  +------> ARCHIVED
  |
  +------> DELETED
```

状态说明：

| 状态 | 含义 |
|---|---|
| CREATED | Project 已创建 |
| INITIALIZING | 正在初始化 Workspace |
| ACTIVE | 可正常使用 |
| ARCHIVED | 已归档 |
| DELETED | 已逻辑删除 |

删除不意味着立即物理清除所有工程文件。物理删除应遵循独立的数据保留与安全策略。

### 4.2 Project Metadata

建议结构：

```text
Project
  project_id
  name
  description
  lifecycle_status
  primary_model_id
  active_baseline_id
  prototype_ref
  mapping_ref
  workspace_id
  created_at
  updated_at
```

Project 可以关联多个模型，但必须明确哪个模型或模型集合构成工程生成的正式输入。

## 5. Workspace 管理架构

### 5.1 Workspace Identity

Workspace 应具有稳定身份：

```text
Workspace
  workspace_id
  project_id
  workspace_type
  storage_provider
  storage_location
  root_reference
  access_policy
  lifecycle_status
  created_at
```

`workspace_id` 不依赖本地目录路径。

同一个 Project 可以拥有不同用途的 Workspace，例如：

- 主开发工作区。
- 临时生成工作区。
- 验证工作区。
- 发布准备工作区。

首期可以只实现一个主 Workspace，但领域模型应保留多工作区扩展能力。

### 5.2 Workspace 类型

建议支持：

| 类型 | 说明 |
|---|---|
| LOCAL | 本地文件系统 |
| MANAGED | Modlattice 管理的存储空间 |
| REMOTE | 远程工程空间 |
| TEMPORARY | 临时执行空间 |

P0 重点支持 LOCAL 和 TEMPORARY。

REMOTE 属于后续扩展。

### 5.3 Workspace Root

Workspace Root 是所有文件操作的安全边界。

必须满足：

1. 所有文件操作经过 Workspace Runtime。
2. 禁止未经授权访问根目录之外的文件。
3. 对符号链接进行安全检查。
4. 规范化路径后再执行访问。
5. 拒绝路径穿越。
6. 对文件读写执行权限检查。

Workspace 路径不能直接由 Agent 任意指定并绕过权限验证。

### 5.4 Workspace 初始化

初始化流程：

```text
Create Project
     |
Create Workspace
     |
Resolve Storage Location
     |
Validate Access
     |
Initialize Directory Structure
     |
Create Initial Snapshot
     |
Register Workspace
     |
Activate Project
```

初始化失败时，Project 不应被标记为 ACTIVE。

## 6. Artifact Registry

### 6.1 设计目标

Artifact Registry 用于登记和管理 Project 工程资产。

它不要求替代文件系统，也不要求首期维护完整的源代码 AST。

其主要目标是建立文件与工程语义之间的稳定关系。

### 6.2 Artifact Identity

建议结构：

```text
Artifact
  artifact_id
  project_id
  workspace_id
  relative_path
  artifact_type
  ownership_type
  generation_status
  content_hash
  last_observed_hash
  last_generated_hash
  source_model_refs
  mapping_rule_refs
  last_generation_id
  created_at
  updated_at
```

Artifact ID 不应依赖文件路径。

文件重命名后，应尽可能通过历史关系保持身份连续性。

### 6.3 Ownership Type

建议定义：

| 类型 | 含义 |
|---|---|
| GENERATED | 由 Generator 管理 |
| USER_MANAGED | 用户自行维护 |
| SHARED | 生成器和用户共同维护 |
| EXTERNAL | 外部工具或依赖产生 |
| UNKNOWN | 尚未确定来源 |

OWNERSHIP 是工程同步的关键判断依据。

### 6.4 文件来源识别

文件来源不能仅依靠文件名或目录位置推断。

应综合：

- Generation Manifest。
- 文件内容哈希。
- 历史 Artifact Record。
- Mapping Rule。
- 用户修改记录。
- 文件导入记录。

无法确认来源时，应采用保守策略，避免覆盖或删除。

## 7. Workspace Snapshot 与状态检测

### 7.1 Snapshot 内容

```text
WorkspaceSnapshot
  snapshot_id
  project_id
  workspace_id
  snapshot_type
  file_manifest
  workspace_hash
  generation_id
  created_at
```

每个文件记录：

```text
SnapshotFile
  relative_path
  file_type
  size
  content_hash
  modified_at
  ownership_type
```

### 7.2 Snapshot 类型

- INITIAL：初始工作区快照。
- PRE_GENERATION：生成前快照。
- POST_GENERATION：生成后快照。
- PRE_SYNC：同步前快照。
- MANUAL：人工创建快照。
- VERIFICATION：工程验证输入快照。

### 7.3 状态检测

File Scanner 应能够识别：

- 新增文件。
- 修改文件。
- 删除文件。
- 文件重命名候选。
- 文件类型变化。
- 内容哈希变化。

文件修改时间只能作为辅助信息，不能作为判断文件内容是否变化的唯一依据。

### 7.4 内容哈希

建议首期采用 SHA-256。

对于文本文件，可在明确规范化策略的情况下计算规范化内容哈希；原始内容哈希仍应保留，以避免换行符等差异被静默忽略。

二进制文件应采用原始字节哈希。

## 8. 工程变化识别

### 8.1 变化来源

Workspace 变化主要来自：

1. 用户直接修改文件。
2. Generator 更新文件。
3. 外部 IDE 或工具修改文件。
4. 依赖安装和构建产生文件。
5. 文件移动或重命名。
6. 工程外部同步操作。

Modlattice 必须尽可能识别变化来源，但不能假设所有变化都能准确归因。

### 8.2 Change Record

建议结构：

```text
WorkspaceChange
  change_id
  project_id
  workspace_id
  artifact_id
  change_type
  previous_hash
  current_hash
  detected_at
  detection_source
  attribution_status
```

`attribution_status` 可包括：

- CONFIRMED_GENERATOR。
- CONFIRMED_USER。
- EXTERNAL。
- UNKNOWN。

### 8.3 用户修改保护

如果文件内容与上次生成哈希不一致，应先判断是否存在用户修改。

对于来源无法确认的文件，应视为可能存在用户修改。

禁止生成器因为该文件仍位于生成目录中，就自动覆盖它。

## 9. 增量同步架构

### 9.1 同步定义

Synchronization 是模型和工程状态之间的协调过程。

它不等于重新生成全部工程，也不意味着工程变化必须反向修改模型。

同步的目标是：

> 识别模型与工程之间的差异，确定可安全执行的工程更新，并保留无法自动处理的人工修改。

### 9.2 同步方向

首期重点支持：

`Model → Project`

即模型变化驱动工程更新。

`Project → Model` 不作为默认同步方向。

未来可以支持受控的工程反向解析，但必须经过明确的模型转换、验证和人工确认。

### 9.3 Synchronization Context

建议结构：

```text
SynchronizationContext
  sync_id
  project_id
  workspace_id
  previous_baseline_id
  current_baseline_id
  previous_generation_id
  prototype_version
  mapping_version
  workspace_snapshot_id
  synchronization_policy
```

### 9.4 同步计划

同步执行前必须生成 Synchronization Plan：

```text
SynchronizationPlan
  sync_id
  affected_artifacts
  create_operations
  update_operations
  delete_candidates
  keep_operations
  conflicts
  required_confirmations
```

每个操作必须具备明确目标路径和来源依据。

### 9.5 同步操作类型

| 操作 | 说明 |
|---|---|
| CREATE | 创建新文件 |
| UPDATE | 更新已有文件 |
| KEEP | 保留当前文件 |
| DELETE_CANDIDATE | 提出删除候选 |
| CONFLICT | 存在无法自动解决的冲突 |
| SKIP | 当前策略明确跳过 |

DELETE_CANDIDATE 不等于 DELETE。

实际删除必须经过独立安全检查和授权。

## 10. 冲突处理

### 10.1 冲突类型

- MODEL_CHANGED：模型变化导致工程更新。
- USER_MODIFIED：目标文件存在人工修改。
- MAPPING_CHANGED：映射规则发生变化。
- PROTOTYPE_CHANGED：原型版本发生变化。
- PATH_COLLISION：多个产物指向相同路径。
- OWNERSHIP_UNKNOWN：文件归属无法确认。
- DELETION_CONFLICT：删除操作可能影响人工资产。
- EXTERNAL_CHANGE：外部工具修改了目标文件。

### 10.2 冲突解决策略

| 策略 | 说明 |
|---|---|
| KEEP_USER | 保留用户文件 |
| REGENERATE | 明确授权后重新生成 |
| MERGE | 使用可靠合并策略 |
| SKIP | 跳过当前文件 |
| MANUAL_RESOLUTION | 要求人工处理 |

默认采用 KEEP_USER 或 MANUAL_RESOLUTION。

不得将冲突解决权隐式交给 Agent。

### 10.3 冲突记录

```text
SynchronizationConflict
  conflict_id
  sync_id
  artifact_id
  conflict_type
  expected_hash
  actual_hash
  proposed_resolution
  resolution_status
  resolved_by
  resolved_at
```

冲突必须保留完整诊断信息。

## 11. Workspace Runtime 与工程工具

### 11.1 Workspace Runtime

Workspace Runtime 是所有工程文件操作的统一入口。

其职责包括：

- 路径解析。
- 文件读取。
- 文件写入。
- 文件删除。
- 文件移动。
- 目录创建。
- 文件扫描。
- 文件哈希。
- 权限检查。
- 文件锁和并发控制。

领域服务不得直接散布文件系统操作逻辑。

### 11.2 工程操作接口

建议定义内部接口：

```text
WorkspacePort
  resolve_workspace
  list_files
  read_file
  write_file
  move_file
  delete_file
  create_directory
  calculate_hash
  create_snapshot
  inspect_status
```

这些接口属于架构契约，不代表首期必须全部暴露为外部 API 或 MCP Tool。

### 11.3 并发访问

对同一个 Workspace 的生成和同步操作，应具备互斥或乐观并发控制机制。

至少保证：

- 同一 Project 不会发生未协调的并发生成。
- 文件更新前重新检查目标状态。
- Workspace 状态变化不会被旧计划静默覆盖。
- 操作失败可以识别已完成和未完成的步骤。

## 12. 恢复与一致性

### 12.1 恢复目标

Workspace 操作可能涉及多个文件，文件系统通常不提供跨文件事务。

因此必须通过执行记录和恢复机制实现可恢复性。

### 12.2 Workspace Journal

建议记录：

```text
WorkspaceJournal
  operation_id
  project_id
  workspace_id
  operation_type
  target_paths
  previous_state
  intended_state
  completed_steps
  execution_status
  recovery_status
```

### 12.3 恢复策略

- 单文件写入失败：清理临时文件并保留原文件。
- 多文件操作中断：根据 Journal 判断已提交步骤。
- 快照创建失败：禁止进入依赖该快照的同步阶段。
- 同步失败：尽可能恢复同步前状态。
- 恢复无法完成：标记 Workspace 为 NEEDS_RECOVERY，禁止继续执行破坏性操作。

### 12.4 恢复边界

恢复不应无条件回滚用户在操作期间产生的新修改。

恢复操作必须先重新检查文件状态，避免用历史快照覆盖新数据。

生成与同步通过统一 Workspace 写入入口协调。同步计划固定 `workspace_snapshot_id`、输入基线和计划摘要，每个操作关联 Workspace Journal 的操作 ID。生成记录通过该 ID 关联 Generation Journal。执行前复核文件摘要；同一 Workspace 的平台写入须串行协调。

文件写入成功后追踪提交失败时，恢复程序根据 Journal 对账并补记追踪。外部编辑造成摘要变化时停止该文件操作并保留现场。恢复只处理可确认归属的变更，未完成项标记为 NEEDS_RECOVERY，等待人工处理。

## 13. 与工程生命周期的集成

Workspace 应与以下工程活动协同：

| 活动 | Workspace 责任 |
|---|---|
| Project Initialization | 创建并登记工作区 |
| Generation | 提供生成目标和文件写入能力 |
| Incremental Generation | 检测变化并执行安全更新 |
| Build | 提供构建工作目录 |
| Test | 提供测试执行环境 |
| Verification | 提供可追踪的工程状态 |
| Delivery | 形成交付快照 |
| Evolution | 持续管理模型与工程差异 |

Workspace 本身不负责实现所有构建和测试逻辑，而是为 Project Engineering 提供统一的执行环境。

## 14. 安全与权限

### 14.1 访问控制

所有 Workspace 操作必须经过权限检查。

权限至少区分：

- WORKSPACE_READ。
- WORKSPACE_WRITE。
- WORKSPACE_DELETE。
- WORKSPACE_EXECUTE。
- WORKSPACE_SNAPSHOT。
- WORKSPACE_RESTORE。
- WORKSPACE_EXPORT。

### 14.2 文件安全

必须防范：

- 路径穿越。
- 符号链接逃逸。
- 非授权目录访问。
- 恶意文件覆盖。
- 临时文件残留。
- 不可信压缩包路径注入。
- 并发写入竞争。

### 14.3 命令执行

构建、测试和其他命令执行必须使用受控执行环境。

命令来源、参数、工作目录、环境变量、超时和资源限制都应明确。

Agent 不得通过 Workspace Runtime 获得无限制的本地系统执行权限。

## 15. P0 / P1 实施范围

### 15.1 P0

| 能力 | 要求 |
|---|---|
| Project Registry | Project 身份与生命周期 |
| Workspace Registry | 工作区登记与解析 |
| Local Workspace | 本地文件系统支持 |
| Temporary Workspace | 临时生成工作区 |
| Workspace Runtime | 统一文件操作入口 |
| Artifact Registry | 文件级资产登记 |
| Generation Manifest | 生成资产清单 |
| File Scanner | 文件扫描与哈希 |
| Snapshot Manager | 基础快照 |
| Change Detector | 文件变化检测 |
| Diff Analyzer | 文件级差异分析 |
| Synchronization Plan | 同步计划 |
| Conflict Detector | 冲突识别 |
| Workspace Journal | 操作恢复记录 |

### 15.2 P1

- 多 Workspace 管理。
- 远程 Workspace。
- 高级文件重命名识别。
- 复杂代码合并。
- 多人协作同步。
- 工程反向模型解析。
- 高级快照压缩与去重。
- 分布式 Workspace 管理。
- 高级 IDE 集成。

## 16. Golden Project 验收标准

以 TaskFlow 为验证案例：

1. 创建 Project 和 LOCAL Workspace。
2. 初始化工程目录。
3. 首次生成后建立 Generation Manifest。
4. 登记生成文件及其模型来源。
5. 创建 POST_GENERATION Snapshot。
6. 人工修改一个生成文件。
7. 新增一个用户自行维护文件。
8. 修改 Task 模型并创建新 Baseline。
9. 执行增量同步预览。
10. 识别受影响文件。
11. 保留人工修改文件。
12. 更新无人工修改且受影响的生成文件。
13. 对无法安全合并的文件报告冲突。
14. 验证用户文件未被删除。
15. 验证 Workspace Journal 和 Artifact Trace 完整。

这些是后续需要实际执行的验收项目，不能仅凭架构设计认定已经通过。

## 17. 与其他架构规范的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-003 | 使用统一模型运行时和模型引用 |
| MLT-ARCH-005 | 使用模型版本与 Baseline |
| MLT-ARCH-006 | 通过应用服务管理 Project 用例 |
| MLT-ARCH-007 | 为 Agent 和 MCP 提供受控工程能力 |
| MLT-ARCH-008 | 使用 Prototype Registry |
| MLT-ARCH-009 | 接收 Generation Plan 和 Generation Manifest |
| MLT-ARCH-011 | 提供 Artifact Traceability 的工程侧数据 |
| MLT-ARCH-012 | 遵循身份、权限和审计约束 |
| MLT-ARCH-013 | 支持本地与服务端部署 |
| MLT-ARCH-014 | 通过统一 API、CLI 和 MCP 暴露工程能力 |

## 18. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| Project Identity | 独立稳定标识 |
| Workspace Identity | 独立稳定标识 |
| 首期 Workspace | LOCAL + TEMPORARY |
| 文件操作入口 | Workspace Runtime |
| 工程资产管理 | Artifact Registry |
| 文件变化检测 | 内容哈希与历史记录 |
| 生成资产来源 | Generation Manifest |
| 快照机制 | Workspace Snapshot |
| 同步方向 | 首期 Model → Project |
| 同步策略 | 计划驱动、增量执行 |
| 冲突默认策略 | KEEP_USER / MANUAL_RESOLUTION |
| 文件删除 | 候选机制与显式授权 |
| 操作恢复 | Workspace Journal |
| 多工作区 | 架构预留，P1 实施 |

**最终架构原则：Project 是持续演进的软件工程资产，Workspace 是工程操作边界，Artifact Registry 是工程资产追踪入口。模型变化不能直接覆盖工程，必须经过差异分析、同步计划、冲突检查和受控执行。**
