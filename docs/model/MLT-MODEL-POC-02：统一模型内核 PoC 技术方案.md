# MLT-MODEL-POC-02：统一模型内核 PoC 技术方案

- **规范编号**：MLT-MODEL-POC-02
- **规范名称**：统一模型内核 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：待实施
- **关联规范**：MLT-MODEL-01、02、03、07、MLT-IMPL-02 至 08

---

## 1. PoC 目标

实现 Modlattice 统一模型内核最小可运行版本，验证多语言模型资产的统一管理能力。

本次 PoC 不实现 UML、BPMN 或 C4 的完整解析器，而是建立它们共同依赖的基础设施。

核心验证目标：

1. 统一管理不同建模语言的模型资产。
2. 保留各语言原生模型内容。
3. 管理模型身份、元素身份和修订版本。
4. 管理元模型及其版本引用。
5. 管理跨模型关系。
6. 支持模型基线创建与恢复。
7. 支持原生内容完整性检查。
8. 支持 SQLite 与文件系统协同存储。
9. 提供 Rust API 和自动化测试。
10. 为后续 Adapter、Mapping、Consistency 和 Lean 集成提供稳定基础。

## 2. 技术选型

| 技术 | 选择 | 用途 |
|---|---|---|
| 开发语言 | Rust | 核心实现 |
| Workspace | Cargo Workspace | 多模块管理 |
| 数据库 | SQLite | 元数据和关系存储 |
| 数据访问 | SQLx 或 rusqlite | 数据库访问，PoC 二选一 |
| 序列化 | Serde | 数据对象序列化 |
| JSON | serde_json | 元数据和索引 |
| XML | quick-xml | 后续原生 XML 处理 |
| 哈希 | SHA-256 | 内容完整性 |
| 错误处理 | thiserror | 领域错误 |
| 测试 | Rust Test | 自动化验证 |
| 异步 | Tokio（按需） | 后续执行任务集成 |

### 2.1 数据访问选择

PoC 初期建议优先采用 SQLx 或 rusqlite 之一，不应同时引入两个数据访问框架。

选择依据：

- 是否需要异步数据库访问。
- 事务处理能力。
- SQLite 迁移管理。
- 编译期 SQL 检查需求。
- 本地部署复杂度。
- 测试环境稳定性。

若首期核心运行时为同步本地服务，可优先评估 rusqlite；若希望从一开始统一异步执行模型，可评估 SQLx。

最终选择应记录在 PoC 结果报告中。

## 3. 工程结构

```text
modlattice-poc/
├── Cargo.toml
├── crates/
│   ├── model-kernel/
│   │   ├── src/
│   │   │   ├── identity.rs
│   │   │   ├── asset.rs
│   │   │   ├── element.rs
│   │   │   ├── revision.rs
│   │   │   ├── baseline.rs
│   │   │   ├── metamodel.rs
│   │   │   ├── relationship.rs
│   │   │   └── error.rs
│   │   └── Cargo.toml
│   ├── model-storage/
│   │   ├── src/
│   │   │   ├── database.rs
│   │   │   ├── content_store.rs
│   │   │   ├── schema.rs
│   │   │   └── migration.rs
│   │   └── Cargo.toml
│   ├── model-repository/
│   │   ├── src/
│   │   │   ├── repository.rs
│   │   │   ├── asset_repository.rs
│   │   │   ├── revision_repository.rs
│   │   │   ├── relationship_repository.rs
│   │   │   └── baseline_repository.rs
│   │   └── Cargo.toml
│   └── model-kernel-poc/
│       ├── src/
│       │   └── main.rs
│       └── Cargo.toml
├── examples/
│   └── taskflow/
├── migrations/
├── tests/
│   ├── asset_tests.rs
│   ├── revision_tests.rs
│   ├── baseline_tests.rs
│   ├── relationship_tests.rs
│   └── integrity_tests.rs
└── evidence/
```

模块拆分原则：

- model-kernel：纯领域类型和规则。
- model-storage：数据库与文件系统基础设施。
- model-repository：仓储接口和实现。
- model-kernel-poc：实验入口。

领域内核不得依赖 SQLite、文件系统或具体数据库驱动。

## 4. 核心领域对象

### 4.1 ModelAsset

模型资产是模型的稳定身份及其生命周期管理对象。

```rust
pub struct ModelAsset {
    pub model_id: ModelId,
    pub name: String,
    pub language: LanguageIdentity,
    pub metamodel: MetamodelReference,
    pub current_revision: Option<RevisionId>,
    pub lifecycle: ModelLifecycle,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

ModelAsset 不直接保存完整模型内容，而是通过 Revision 引用原生内容。

### 4.2 ModelId

模型身份独立于模型名称、文件名和存储路径。

```rust
pub struct ModelId(Uuid);
```

要求：

- 创建后不可变。
- 不因重命名而变化。
- 不因内容修改而变化。
- 不依赖本地文件路径。
- 不同项目中的模型不得因名称相同而视为同一模型。

### 4.3 LanguageIdentity

```rust
pub struct LanguageIdentity {
    pub language_id: String,
    pub language_version: String,
}
```

示例：

```text
uml / 2.5.1
bpmn / 2.0
c4 / 1.0
```

这里的版本值是语言或规范版本标识，不应与 Adapter 版本混淆。

### 4.4 MetamodelReference

```rust
pub struct MetamodelReference {
    pub metamodel_id: MetamodelId,
    pub version: String,
}
```

每个模型修订必须明确引用元模型版本。

不得默认使用随时间变化的 latest。

### 4.5 ModelElement

```rust
pub struct ModelElement {
    pub element_id: ElementId,
    pub model_id: ModelId,
    pub native_type: NativeTypeReference,
    pub parent_id: Option<ElementId>,
    pub source_location: Option<SourceLocation>,
    pub revision_id: RevisionId,
}
```

元素身份必须在所属模型范围内唯一。

原生内容无法提供稳定 ID 时，由 Adapter 建立身份映射，并记录身份稳定性和识别依据。

不能将 XML 行号、数组下标或显示名称直接视为永久身份。

### 4.6 ModelRevision

```rust
pub struct ModelRevision {
    pub revision_id: RevisionId,
    pub model_id: ModelId,
    pub revision_number: u64,
    pub content_hash: String,
    pub content_reference: ContentReference,
    pub metamodel: MetamodelReference,
    pub adapter_version: Option<String>,
    pub parent_revision: Option<RevisionId>,
    pub created_at: DateTime<Utc>,
}
```

Revision 是不可变的模型内容快照。

修改模型时必须创建新 Revision。

## 5. Revision 与 Baseline

### 5.1 Revision

Revision 表示单个模型资产的历史修订。

例如：

```text
TaskFlow UML
  |
  +-- Revision 1
  |
  +-- Revision 2
  |
  +-- Revision 3
```

### 5.2 Baseline

Baseline 表示一组模型在某个时间点形成的稳定组合。

例如：

```text
TaskFlow Baseline 1
  |
  +-- Requirement Revision 3
  +-- BPMN Revision 2
  +-- UML Revision 5
  +-- C4 Revision 1
```

Baseline 不等同于单个模型 Revision。

### 5.3 ModelBaseline

```rust
pub struct ModelBaseline {
    pub baseline_id: BaselineId,
    pub project_id: ProjectId,
    pub name: String,
    pub revisions: Vec<ModelRevisionReference>,
    pub created_at: DateTime<Utc>,
}
```

基线创建时必须保证：

- 所有引用的模型修订存在。
- 所有模型修订的内容完整。
- 所有元模型版本可识别。
- 基线记录创建后不可静默修改。

若需要更新基线，应创建新的 Baseline。

## 6. 原生内容存储

### 6.1 双层存储

采用 SQLite + 文件系统：

**SQLite 保存：**

- ModelAsset。
- ModelRevision。
- ModelElement。
- Metamodel。
- ModelRelationship。
- ModelBaseline。
- ContentReference。
- Audit Metadata。

**文件系统保存：**

- UML XMI 等原生内容。
- BPMN XML。
- C4 原生表达。
- 后续 SysML、ArchiMate 内容。
- 原生导出文件。

### 6.2 内容目录

```text
data/
├── database/
│   └── modlattice.db
├── objects/
│   └── sha256/
│       ├── ab/
│       │   └── abcd...
│       └── ef/
│           └── efgh...
├── exports/
└── backups/
```

对象路径由内容哈希确定。

内容文件写入后不允许原地修改。

### 6.3 ContentReference

```rust
pub struct ContentReference {
    pub algorithm: String,
    pub digest: String,
    pub size_bytes: u64,
    pub media_type: String,
    pub storage_key: String,
}
```

文件名不作为内容身份。

SHA-256 用于完整性检查，不等于真实性证明或访问授权。

## 7. SQLite 数据结构

### 7.1 model_assets

```sql
CREATE TABLE model_assets (
    model_id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    name TEXT NOT NULL,
    language_id TEXT NOT NULL,
    language_version TEXT NOT NULL,
    current_revision_id TEXT,
    lifecycle TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
```

### 7.2 model_revisions

```sql
CREATE TABLE model_revisions (
    revision_id TEXT PRIMARY KEY,
    model_id TEXT NOT NULL,
    revision_number INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    content_size INTEGER NOT NULL,
    media_type TEXT NOT NULL,
    storage_key TEXT NOT NULL,
    metamodel_id TEXT NOT NULL,
    metamodel_version TEXT NOT NULL,
    adapter_version TEXT,
    parent_revision_id TEXT,
    created_at TEXT NOT NULL,
    UNIQUE(model_id, revision_number),
    FOREIGN KEY(model_id)
        REFERENCES model_assets(model_id)
);
```

### 7.3 model_elements

```sql
CREATE TABLE model_elements (
    element_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    revision_id TEXT NOT NULL,
    native_type TEXT NOT NULL,
    parent_element_id TEXT,
    source_location TEXT,
    PRIMARY KEY(element_id, revision_id),
    FOREIGN KEY(model_id)
        REFERENCES model_assets(model_id),
    FOREIGN KEY(revision_id)
        REFERENCES model_revisions(revision_id)
);
```

元素身份应支持跨修订延续，但每个修订中的元素内容必须独立保存。

### 7.4 model_relationships

```sql
CREATE TABLE model_relationships (
    relationship_id TEXT PRIMARY KEY,
    relationship_kind TEXT NOT NULL,
    source_model_id TEXT NOT NULL,
    source_element_id TEXT NOT NULL,
    target_model_id TEXT NOT NULL,
    target_element_id TEXT NOT NULL,
    source_revision_id TEXT NOT NULL,
    target_revision_id TEXT NOT NULL,
    mapping_definition_id TEXT,
    provenance TEXT NOT NULL,
    created_at TEXT NOT NULL
);
```

关系有效性必须由应用服务验证两端元素和修订是否存在。

对于跨修订关系，应明确它绑定的是特定修订还是稳定元素身份；不得默认将旧修订关系继承到新修订。

### 7.5 model_baselines

```sql
CREATE TABLE model_baselines (
    baseline_id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    name TEXT NOT NULL,
    created_at TEXT NOT NULL
);
```

### 7.6 baseline_revisions

```sql
CREATE TABLE baseline_revisions (
    baseline_id TEXT NOT NULL,
    model_id TEXT NOT NULL,
    revision_id TEXT NOT NULL,
    PRIMARY KEY(baseline_id, model_id),
    FOREIGN KEY(baseline_id)
        REFERENCES model_baselines(baseline_id),
    FOREIGN KEY(revision_id)
        REFERENCES model_revisions(revision_id)
);
```

数据库外键约束必须显式启用，并在连接初始化时检查。

正式实现还需要为项目、元模型、关系和修订补充完整的外键及复合约束。

## 8. Repository API

建议提供以下接口：

```rust
pub trait ModelRepository {
    fn create_asset(
        &self,
        command: CreateModelAsset,
    ) -> Result<ModelId, RepositoryError>;

    fn get_asset(
        &self,
        model_id: ModelId,
    ) -> Result<Option<ModelAsset>, RepositoryError>;

    fn create_revision(
        &self,
        command: CreateModelRevision,
    ) -> Result<RevisionId, RepositoryError>;

    fn get_revision(
        &self,
        revision_id: RevisionId,
    ) -> Result<Option<ModelRevision>, RepositoryError>;

    fn create_baseline(
        &self,
        command: CreateBaseline,
    ) -> Result<BaselineId, RepositoryError>;

    fn get_baseline(
        &self,
        baseline_id: BaselineId,
    ) -> Result<Option<ModelBaseline>, RepositoryError>;
}
```

以上为领域接口示意。具体实现可采用同步或异步接口，但不得让领域对象依赖数据库实现。

## 9. 事务与内容一致性

SQLite 和文件系统不能共享普通数据库事务，因此必须设计跨存储写入协议。

建议流程：

1. 接收模型内容。
2. 计算 SHA-256。
3. 写入临时文件。
4. 校验写入内容。
5. 原子移动到内容对象目录。
6. 开启 SQLite 事务。
7. 创建 Revision 记录。
8. 更新 ModelAsset 当前修订。
9. 提交事务。
10. 记录执行结果。

异常情况：

| 异常 | 处理 |
|---|---|
| 临时文件写入失败 | 终止操作 |
| 哈希校验失败 | 删除临时文件 |
| 文件写入成功但数据库失败 | 保留待清理对象 |
| 数据库提交成功但文件丢失 | 标记内容完整性异常 |
| 重复写入相同内容 | 可复用相同内容对象 |

需要设计孤儿对象扫描、缺失对象检测和恢复任务。

不得在数据库事务失败时无条件删除可能已经被其他修订引用的内容对象。

## 10. 核心应用服务

首期实现：

- CreateModelAsset。
- GetModelAsset。
- CreateModelRevision。
- GetModelRevision。
- ListModelRevisions。
- CreateModelBaseline。
- GetModelBaseline。
- CreateModelRelationship。
- ValidateContentIntegrity。
- RestoreModelRevision。

### 10.1 CreateModelRevision 约束

- ModelAsset 必须存在。
- 新 Revision Number 必须唯一。
- 父修订必须属于同一模型。
- 元模型版本必须存在或处于允许使用的状态。
- 原生内容必须完成持久化。
- 当前修订更新必须具有并发冲突控制。

### 10.2 RestoreModelRevision

恢复历史修订不应直接修改历史数据。

正确做法：

```text
Revision 1
    |
Revision 2
    |
Revision 3
    |
    +---- Restore Revision 1
                 |
                 v
             Revision 4
```

Revision 4 的内容可以与 Revision 1 相同，但它是新的历史操作和修订记录。

## 11. TaskFlow 测试数据

建立以下实验资产：

| 模型 | 语言 | 测试内容 |
|---|---|---|
| Requirement | Modlattice Requirement Model | 需求条目 |
| Process | BPMN 2.0 | 创建任务流程 |
| Domain | UML | Project、Task |
| Architecture | C4 | 系统和容器 |

每个模型至少建立两个修订。

构造以下情况：

- 正常创建。
- 重命名。
- 原生内容修改。
- 新增元素。
- 删除元素。
- 元模型版本变化。
- 内容损坏。
- 错误关系引用。
- 恢复历史修订。
- 创建多模型基线。

## 12. 自动化测试

### 12.1 身份测试

- [ ] 模型创建后具有稳定身份。
- [ ] 模型重命名不改变 ModelId。
- [ ] 修订创建不改变 ModelId。
- [ ] 元素 ID 在模型修订范围内唯一。
- [ ] 不同模型之间不能错误共享元素身份。

### 12.2 版本测试

- [ ] 每次正式修改创建新 Revision。
- [ ] Revision Number 不重复。
- [ ] 历史修订不可变。
- [ ] 可以恢复指定历史修订。
- [ ] 基线引用固定修订。
- [ ] 模型当前修订更新存在并发控制。

### 12.3 存储测试

- [ ] 原生内容能够持久化。
- [ ] SHA-256 校验正确。
- [ ] 重复内容能够安全复用。
- [ ] 缺失文件能够检测。
- [ ] 数据库失败后可以清理孤儿对象。
- [ ] 文件损坏能够被识别。

### 12.4 关系测试

- [ ] 可以建立跨模型关系。
- [ ] 不存在的来源元素被拒绝。
- [ ] 不存在的目标元素被拒绝。
- [ ] 关系绑定修订明确。
- [ ] 删除或失效的元素不会留下未经处理的有效关系。

### 12.5 基线测试

- [ ] 可以创建多模型基线。
- [ ] 基线中的修订均存在。
- [ ] 基线创建后不可静默修改。
- [ ] 基线可完整读取。
- [ ] 基线引用的原生内容可校验。

## 13. 性能测试

首期以建立可测量的性能基线为目标，不预先宣称满足生产级性能。

测试数据规模：

| 场景 | 数据规模 |
|---|---:|
| 小型模型 | 100 Elements |
| 中型模型 | 1,000 Elements |
| 大型模型 | 10,000 Elements |
| 多模型项目 | 10 Models |
| 多修订项目 | 100 Revisions |

采集指标：

- 模型资产创建耗时。
- Revision 创建耗时。
- 内容读取耗时。
- 元素索引查询耗时。
- 关系查询耗时。
- Baseline 创建耗时。
- 数据库存储体积。
- 原生内容存储体积。
- 内存占用。

测试必须记录硬件、操作系统、数据库配置、数据集和测试轮次。

## 14. 安全与可靠性

- 内容对象采用不可变存储策略。
- 所有路径访问必须限制在工作区允许范围内。
- 不可信文件不得直接执行。
- 文件名不能直接决定物理存储路径。
- 数据库启用外键约束。
- 文件写入应具备异常恢复能力。
- 重要操作记录审计事件。
- 模型读取和修改遵循项目权限。
- 并发更新必须检测修订冲突。

## 15. PoC 交付物

必须交付：

1. Rust Workspace。
2. model-kernel。
3. model-storage。
4. model-repository。
5. SQLite Migration。
6. 内容对象存储。
7. TaskFlow 测试数据。
8. 自动化测试。
9. 性能测试报告。
10. 完整性测试报告。
11. 技术决策记录。
12. PoC 验收报告。

## 16. 验收门槛

PoC 通过必须满足：

- 所有核心身份测试通过。
- 所有版本和基线测试通过。
- 原生内容完整性测试通过。
- 跨模型关系测试通过。
- 存储异常恢复测试通过。
- 关键接口具备自动化测试。
- 测试报告包含真实执行结果。

若任一核心不变量未满足，则不能将 PoC 标记为 PASS。

## 17. 技术决策候选

| 决策编号 | 内容 |
|---|---|
| ADR-MODEL-POC-001 | 模型资产与原生内容分离存储 |
| ADR-MODEL-POC-002 | Revision 使用不可变快照 |
| ADR-MODEL-POC-003 | Baseline 由多个固定 Revision 组成 |
| ADR-MODEL-POC-004 | 内容对象使用 SHA-256 寻址 |
| ADR-MODEL-POC-005 | 统一内核不覆盖原生元模型 |
| ADR-MODEL-POC-006 | SQLite 管理元数据，文件系统管理原生内容 |
| ADR-MODEL-POC-007 | 历史修订恢复必须产生新修订 |
| ADR-MODEL-POC-008 | 跨模型关系必须绑定明确的来源和目标版本 |

以上为待 PoC 验证的决策候选，不应在实验完成前视为技术验证通过。

---

**本规范结论：**

统一模型内核的价值不是将所有建模语言转换成一种通用模型，而是为不同语言提供稳定的资产身份、版本管理、存储、追踪和治理基础。

只有当原生语义能够被完整保存，模型修订能够被准确追踪，跨模型关系能够被可靠管理，后续适配器和形式化验证才有可信的基础。