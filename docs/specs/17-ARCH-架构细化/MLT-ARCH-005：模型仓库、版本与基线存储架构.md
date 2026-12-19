# MLT-ARCH-005：模型仓库、版本与基线存储架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-005  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范

---

## 1. 设计目标

模型仓库是 Modlattice 模型资产的权威持久化基础设施，负责管理模型身份、模型内容、模型关系、Schema 引用、变更历史和版本基线。

本架构需要满足：

1. 模型具有稳定身份，不依赖文件名或存储路径。
2. 模型内容与模型元数据能够一致地持久化。
3. 支持模型持续演进、历史追溯和版本恢复。
4. 支持多个模型之间的版本依赖冻结。
5. 支持 Agent 和人工用户并发操作。
6. 支持本地优先运行，并为未来服务端部署保留扩展空间。
7. 存储实现不向领域层泄漏数据库或文件系统细节。

核心原则：

- Repository 是模型资产的正式管理入口。
- 数据库负责结构化元数据和事务管理。
- 文件存储负责模型文档及其他资产内容。
- Revision、Version、Baseline 必须独立建模。
- 所有模型变更必须具有可追溯记录。
- 存储路径、数据库主键和内容哈希均不能替代 Model Identity。

## 2. 总体存储架构

### 2.1 逻辑架构

```text
Model Repository
       |
       v
Repository Application Service
       |
       +----------------------+
       |                      |
       v                      v
Metadata Repository     Asset Content Store
       |                      |
       v                      v
Structured Database     File System
       |                      |
       +----------+-----------+
                  |
                  v
        Consistency Coordinator
                  |
          +-------+-------+
          |               |
          v               v
    Change History   Recovery Tasks
```

模型仓库由以下部分组成：

| 组件 | 主要职责 | 首期要求 |
|---|---|---|
| Structured Metadata Store | 模型元数据、版本、关系和索引 | 必须 |
| Asset File Store | 模型文档和资产内容 | 必须 |
| Repository Service | 统一模型资产访问 | 必须 |
| Consistency Coordinator | 协调数据库和文件内容写入 | 必须 |
| History Store | Revision、操作记录和变更历史 | 必须 |
| Index/Cache | 查询加速和缓存 | 可选 |
| Recovery Service | 检测并修复不一致状态 | 必须具备基础能力 |

### 2.2 技术建议

| 部署形态 | 元数据数据库 | 资产存储 |
|---|---|---|
| Local Edition | SQLite | 本地文件系统 |
| Server Edition | PostgreSQL（候选） | 本地持久卷或对象存储 |

首期采用 SQLite + 文件系统。

PostgreSQL 和对象存储属于未来部署适配方向，不要求首期实现。

### 2.3 数据存储职责

**数据库存储：**

- Model 元数据。
- Model Type 和 Schema 引用。
- Revision 元数据。
- Version 元数据。
- Baseline 元数据及其成员。
- Model Relationship。
- 内容哈希、内容大小、内容格式和存储引用。
- 操作记录和恢复任务。
- 查询所需的结构化索引。

**文件系统存储：**

- Model Document。
- 大型模型内容。
- 模型关联的非结构化资产。
- 必要的内容快照文件。

数据库保存内容定位信息，不直接将文件系统路径作为模型身份。

## 3. Model Repository 设计

### 3.1 职责

Model Repository 是领域层访问模型资产的正式抽象。

它负责：

1. 根据稳定身份加载模型。
2. 保存模型及其元数据。
3. 创建模型 Revision。
4. 查询模型及其关联关系。
5. 加载指定历史版本内容。
6. 管理模型归档和删除。
7. 为 Baseline 提供确定性的版本读取能力。

Repository 不负责：

- 模型语义规则解释。
- Schema 编译。
- 模型业务约束验证。
- 模型之间的语义转换。
- 工程代码生成。

这些职责分别由 Model Runtime、Schema Runtime、Validation Runtime 和相关应用服务承担。

### 3.2 核心数据对象

| 对象 | 关键属性 | 说明 |
|---|---|---|
| ModelMetadata | model_id、name、model_type、status | 模型基本信息 |
| ModelContent | content_ref、content_hash、format | 模型实际内容 |
| ModelSchemaReference | schema_id、schema_version | 模型所依赖的 Schema |
| ModelRelationship | source_id、target_id、relationship_type | 模型之间的关系 |
| ModelRevision | revision_id、model_id、revision_number | 一次变更记录 |
| ModelVersion | version_id、model_id、version_label | 正式发布版本 |
| ModelBaseline | baseline_id、name、status | 多资产固定快照 |

### 3.3 Repository Port

领域层定义接口，基础设施层提供适配器。

建议接口：

```text
ModelRepository
  create(model)
  findById(model_id)
  findByType(model_type, query)
  update(model, expected_revision)
  archive(model_id)
  delete(model_id)
  findRevision(model_id, revision_id)
  listRevisions(model_id, query)
  loadContent(model_id, revision_id)
  saveContent(model_id, content)
  compare(model_id, revision_a, revision_b)
```

版本和基线采用独立接口：

```text
ModelVersionRepository
  createVersion(model_id, revision_id, version_label)
  findVersion(version_id)
  listVersions(model_id)

ModelBaselineRepository
  createBaseline(baseline)
  findBaseline(baseline_id)
  listBaselines(project_id)
  resolveBaseline(baseline_id)
```

接口应表达领域操作，不应直接暴露 SQL、文件路径或数据库事务对象。

## 4. Revision、Version 与 Baseline

三者是模型生命周期中不同层次的版本管理概念，不得混用。

### 4.1 Revision

Revision 表示模型的一次持久化变更。

主要属性：

- revision_id
- model_id
- revision_number
- parent_revision_id
- content_ref
- content_hash
- change_summary
- change_source
- actor_id
- created_at

规则：

1. 每次成功提交的模型变更创建一个 Revision。
2. Revision 在创建后不可原位修改。
3. Revision 必须关联确定的模型内容。
4. Revision 之间形成可追溯的演进关系。
5. Revision 不等同于用户可见的发布版本。
6. 无实际模型内容变化时，可由应用层决定是否创建新 Revision，但不得伪造内容变更记录。

### 4.2 Version

Version 表示经过确认并正式发布的模型版本。

主要属性：

- version_id
- model_id
- version_label
- revision_id
- release_status
- created_by
- created_at

规则：

1. Version 必须指向一个已存在的 Revision。
2. 一个 Revision 可以对应多个 Version 标识，但默认不鼓励无意义重复发布。
3. Version 创建后不可改变其指向的 Revision。
4. Version 标签不能替代内部稳定身份。
5. Version 不承担多模型一致性冻结职责。

版本号策略首期不强制采用语义化版本，但应支持用户定义标签。

### 4.3 Baseline

Baseline 表示一组模型及相关资产在特定时刻的固定版本集合。

它解决的问题是：

> 当多个模型共同构成一个可验证的工程输入时，如何保证后续读取仍然得到完全相同的资产组合？

主要属性：

- baseline_id
- name
- scope_type
- scope_id
- status
- created_by
- created_at
- description

Baseline Member：

- baseline_id
- asset_type
- asset_id
- revision_id 或 version_id
- content_hash
- schema_reference
- dependency_role

规则：

1. Baseline 创建时必须解析所有成员的确定版本。
2. Baseline 创建后，其成员集合不可原位修改。
3. 新增、移除或替换成员必须创建新的 Baseline。
4. Baseline 必须冻结必要的 Schema 和模型依赖。
5. Baseline 应支持完整性校验。
6. Baseline 不复制所有资产内容，而是通过不可变 Revision 和内容引用实现固定快照。
7. 对外部依赖，应记录版本或内容摘要；无法固定的依赖必须明确标记。

### 4.4 三者关系

```text
Model
  |
  +-- Revision 1
  +-- Revision 2
  +-- Revision 3
          |
          +-- Version 1.0
          +-- Version 1.1

Baseline A
  |
  +-- Model A / Revision 3
  +-- Model B / Revision 5
  +-- Schema X / Version 2
  +-- Prototype P / Version 1.2
```

Revision 记录变化，Version 标识发布，Baseline 冻结多资产组合。

## 5. 模型内容存储

### 5.1 首期内容格式

首期统一采用 JSON 作为 Model Document 的标准持久化表达。

要求：

- UTF-8 编码。
- 明确的文档格式版本。
- 明确的 Schema 引用。
- 明确的模型身份。
- 可进行确定性序列化。
- 可进行结构和语义验证。

JSON 是首期序列化格式，不意味着模型领域语义等同于 JSON Schema。

### 5.2 内容规范化

为支持内容比较和完整性验证，应定义规范化序列化规则。

建议包括：

1. 对象属性顺序确定。
2. 字符串编码统一。
3. 数值表达规范化。
4. 不允许无意义的序列化差异影响内容比较。
5. 时间、日期和标识符采用明确格式。
6. 序列化规则本身具有版本标识。

内容哈希基于规范化后的字节计算。

建议首期使用 SHA-256。

### 5.3 内容引用

Content Reference 至少包含：

```text
content_ref
content_hash
content_format
content_size
storage_backend
storage_key
```

其中：

- `content_ref` 是内容记录的稳定引用。
- `content_hash` 用于完整性校验和重复内容识别。
- `storage_key` 是基础设施层内部定位信息。

不得使用 content_hash 作为 model_id。

### 5.4 存储策略

首期采用简单策略：

- 普通结构化模型文档：文件系统存储。
- 大型附件：独立文件存储，并在模型中保留引用。
- 高频查询元数据：数据库存储。
- 查询缓存：可选，必须可重建。

不在首期引入复杂的分布式内容寻址网络。

## 6. 数据一致性与事务协调

### 6.1 一致性问题

数据库与文件系统无法天然共享同一个 ACID 事务。

因此，不能简单地认为一次数据库事务就能保证模型内容与元数据同时成功。

必须设计可恢复的写入协议。

### 6.2 写入与提交协议

```text
1. 规范化内容，写入临时文件并校验摘要。
2. 数据库事务 T1 写入 PREPARED 修订及内容引用，提交 T1。
3. 将内容提交到不可变目标位置，确认内容持久化和摘要。
4. 数据库事务 T2 校验 current_revision == expected_revision，
   原子更新当前修订指针、修订状态为 COMMITTED，并写入 Outbox。
5. 提交 T2 后，事件发布器投递 Outbox 事件并记录投递结果。
```

T2 的比较与更新必须在同一事务内完成。并发冲突不得更新当前指针，未引用内容进入清理流程。首次创建使用“当前指针不存在”作为比较条件。读取正式版本只返回 COMMITTED 修订。

恢复程序按修订 ID 和内容摘要幂等处理。T1 后中断时检查临时或目标内容并继续提交，无法恢复时标记失败。内容已提交而 T2 未提交时重新检查并发条件。事件投递允许重复，消费者按事件 ID 去重。文件系统无法提供所需持久化保证时，须在 PoC 中记录限制。

### 6.3 写入状态

建议引入 Content Commit 状态：

| 状态 | 含义 |
|---|---|
| PREPARED | 临时内容已准备 |
| COMMITTED | 内容和元数据已确认提交 |
| FAILED | 写入失败 |
| RECOVERY_REQUIRED | 需要恢复任务处理 |

只有 COMMITTED 状态的 Revision 才能被正常读取为正式模型版本。

### 6.4 失败处理

| 故障情况 | 处理策略 |
|---|---|
| 临时文件写入失败 | 取消本次提交 |
| 内容校验失败 | 删除临时内容并记录失败 |
| 数据库事务失败 | 清理临时内容或标记待清理 |
| 文件正式提交失败 | 不发布 Revision，进入恢复流程 |
| 数据库提交成功但事件未发布 | 通过 Outbox 重试发布 |
| 内容文件丢失 | 标记资产异常，禁止静默返回空内容 |
| 元数据存在但内容缺失 | 标记为存储不一致，进入恢复或人工处理 |

数据库提交与文件提交的顺序必须由一致性协调器统一管理，禁止业务代码自行组合两套存储操作。

### 6.5 Outbox 与恢复机制

Outbox 用于记录尚未完成的事件发布任务。

恢复任务负责：

- 检查未完成的内容提交。
- 检查孤立临时文件。
- 检查元数据与内容引用一致性。
- 重试可自动恢复的操作。
- 将无法恢复的操作提交人工处理。

恢复过程必须幂等。

## 7. 并发控制与冲突处理

### 7.1 乐观并发控制

模型更新必须携带 `expected_revision`。

```text
update(
  model_id,
  new_content,
  expected_revision
)
```

提交时检查：

```text
expected_revision == current_revision
```

不满足时返回 Revision Conflict，不允许静默覆盖。

### 7.2 多 Agent 并发

多个 Agent 同时修改一个模型时：

1. 每个 Agent 基于明确 Revision 读取模型。
2. 修改时提交预期 Revision。
3. 只有符合当前 Revision 的提交可以成功。
4. 冲突方重新加载最新模型。
5. 由 Agent 或人工决定重新应用、合并或放弃修改。

首期不要求自动进行任意 JSON 文档的语义合并。

### 7.3 外部文件变更

如果模型文件被外部工具直接修改：

- 必须检测内容哈希变化。
- 不得自动覆盖已提交 Revision。
- 外部变更必须经过重新导入和验证流程。
- 未经确认的文件变更不能自动成为正式模型 Revision。

Model Repository 是模型资产的权威写入入口。

## 8. 查询与索引

### 8.1 首期查询维度

至少支持：

| 查询维度 | 用途 |
|---|---|
| model_id | 精确定位 |
| model_type | 按模型类型查询 |
| schema_id / version | 按 Schema 查询 |
| project_id | 项目范围查询 |
| revision_id | 历史版本查询 |
| tags | 标签过滤 |
| relationship | 关系遍历 |
| status | 生命周期过滤 |
| updated_at | 时间范围查询 |

### 8.2 索引原则

1. 高频结构化查询使用数据库索引。
2. 关系查询通过显式关系记录实现。
3. 文件内容查询不依赖遍历文件系统。
4. 缓存必须能够通过数据库和文件内容重建。
5. 索引不得成为资产的权威来源。

全文搜索和向量检索属于后续能力。

首期不将向量数据库设为核心依赖，也不允许通过向量相似度替代模型身份和精确关系查询。

## 9. 生命周期、删除与归档

### 9.1 归档

归档表示模型不再参与常规活动，但仍然可以被历史查询和 Baseline 引用。

归档模型：

- 不允许普通更新。
- 可以读取历史内容。
- 保留 Revision 和 Version。
- 可以在授权后恢复为活动状态。

### 9.2 删除

删除必须考虑历史引用。

规则：

1. 被 Baseline 引用的 Revision 不得直接物理删除。
2. 被其他模型引用的资产必须先处理依赖关系。
3. 普通删除优先采用逻辑删除或回收状态。
4. 物理删除必须经过依赖检查和授权。
5. 删除操作必须记录审计信息。

### 9.3 内容清理

只有在确认不存在有效 Revision、Version、Baseline 或其他资产引用时，才允许清理底层内容文件。

内容清理应采用独立的 Garbage Collection 任务，不与普通模型更新混合执行。

## 10. 备份与恢复

### 10.1 备份范围

必须同时备份：

- 元数据数据库。
- 模型内容文件。
- Revision 和 Version 历史。
- Baseline 及其成员。
- Schema 和必要的依赖资产。
- 必要的执行与审计记录。

只备份数据库或只备份文件系统都不能视为完整备份。

### 10.2 恢复要求

恢复后必须执行：

1. 数据库完整性检查。
2. 内容文件存在性检查。
3. 内容哈希校验。
4. Revision 引用完整性检查。
5. Baseline 成员解析检查。
6. Schema 依赖检查。

恢复失败必须提供明确的资产级诊断信息。

## 11. 安全与权限

模型仓库必须支持以下权限边界：

- 模型读取。
- 模型创建。
- 模型更新。
- 模型归档。
- 模型删除。
- Revision 查询。
- Version 发布。
- Baseline 创建。
- Baseline 读取。

权限检查由应用服务和统一授权体系执行，Repository Adapter 不得成为绕过权限控制的公共入口。

存储层还应保证：

- 防止路径穿越。
- 防止任意文件覆盖。
- 限制内容文件大小。
- 校验文件格式和编码。
- 防止不可信模型内容被当作可执行代码。
- 对敏感资产执行必要的访问控制。

## 12. P0 / P1 实施范围

### 12.1 P0：首期必须实现

| 能力 | 要求 |
|---|---|
| Model Metadata | 基础模型元数据持久化 |
| Model Content | JSON 文件存储 |
| Model Repository | 统一领域接口 |
| Revision | 不可变变更记录 |
| Version | 基础发布版本 |
| Baseline | 固定资产版本集合 |
| Content Hash | SHA-256 完整性校验 |
| Optimistic Concurrency | expected_revision |
| Consistency Recovery | 基础恢复任务 |
| Relationship Query | 基础模型关系查询 |
| Backup / Restore | 完整备份恢复 |
| Audit | 关键操作记录 |

### 12.2 P1：后续增强

- PostgreSQL Adapter。
- 对象存储 Adapter。
- 高级全文检索。
- 向量检索。
- 高级内容去重。
- 更完善的模型差异与合并。
- 自动化垃圾回收。
- 大型模型内容分块。
- 跨节点存储恢复。
- 更细粒度的历史资产权限管理。

## 13. 验收标准

架构实现至少满足以下要求：

1. 能创建、读取和更新模型。
2. Model Identity 不依赖文件名和路径。
3. 每次正式变更都能生成可追溯 Revision。
4. Version 能稳定指向指定 Revision。
5. Baseline 能冻结多个模型及 Schema 的具体版本。
6. 历史 Revision 内容不可被原位覆盖。
7. 使用过期 expected_revision 更新模型时能够检测冲突。
8. 数据库与文件系统发生写入异常时能够检测并恢复。
9. 内容哈希能够检测文件内容损坏。
10. 归档和删除不会破坏有效 Baseline。
11. 备份恢复后能够完成资产完整性检查。
12. Repository 接口不依赖特定数据库和文件系统实现。

### 13.1 Golden Project 验收

TaskFlow 案例至少验证：

- Project Model 和 Task Model 的创建与持久化。
- 多次模型修改形成 Revision 历史。
- 正式 Version 指向确定 Revision。
- Baseline 冻结 Project、Task、Schema 等依赖。
- Baseline 创建后，后续模型修改不改变旧 Baseline 的解析结果。
- 两个 Agent 基于同一 Revision 并发更新时能够检测冲突。
- 模拟文件写入失败和数据库事务失败，验证恢复机制。

这些是待执行的验收项目，不代表 Golden Project 已经通过实际测试。

## 14. 与其他架构文档的关系

| 文档 | 依赖关系 |
|---|---|
| MLT-ARCH-003 | 使用统一 Model Runtime 和 Model Identity 定义 |
| MLT-ARCH-004 | 使用 Meta-Model、Schema 和类型系统定义 |
| MLT-ARCH-006 | 为领域应用服务提供 Repository 能力 |
| MLT-ARCH-009 | 为工程生成提供稳定的模型和基线输入 |
| MLT-ARCH-010 | 为 Project Workspace 提供资产持久化基础 |
| MLT-ARCH-011 | 为 Artifact Traceability 提供 Revision 和内容引用 |
| MLT-ARCH-012 | 依赖统一身份、授权和审计机制 |

## 15. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| 首期元数据存储 | SQLite |
| 首期内容存储 | 本地文件系统 |
| 首期模型文档格式 | JSON |
| 模型身份 | 独立稳定 model_id |
| 内容完整性 | SHA-256 |
| 变更历史 | 不可变 Revision |
| 发布版本 | 独立 Version |
| 多资产冻结 | 独立 Baseline |
| 并发控制 | Optimistic Concurrency |
| 数据一致性 | 协调写入与可恢复机制 |
| 服务端数据库 | PostgreSQL，待 PoC |
| 对象存储 | P1 候选 |

**最终架构原则：模型仓库不仅是模型文件的存放位置，而是 Modlattice 模型资产身份、历史演进、版本发布和跨资产基线的权威管理基础设施。**
