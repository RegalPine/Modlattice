

# MLT-IMPL-06 Model Repository 与版本机制实现规范

- **项目名称**：Modlattice
- **规范编号**：MLT-IMPL-06
- **规范版本**：1.0
- **所属阶段**：Implementation Foundation
- **文档状态**：设计基线
- **上游规范**：MLT-IMPL-02、MLT-IMPL-03、MLT-IMPL-04、MLT-IMPL-05、MLT-ARCH-003、MLT-ARCH-005、MLT-ARCH-011

---

## 1. 目标与范围

本规范定义 Modlattice 模型资产的持久化架构、Repository Port、SQLite Adapter、版本管理、事务和数据恢复机制。

Model Repository 是模型资产的权威持久化入口。所有模型创建、修订、版本发布和基线操作，都必须通过正式领域服务和 Repository 接口完成。

核心目标：

1. 建立领域无关的 Repository Port。
2. 实现 Model 与 Revision 的可靠持久化。
3. 区分当前模型状态、历史修订和正式版本。
4. 支持 Model Baseline。
5. 建立事务和并发控制。
6. 保证数据库记录与模型内容的一致性。
7. 支持模型历史查询和内容完整性验证。

本规范优先定义本地 SQLite 实现，不冻结未来服务端存储方案。

## 2. Repository 架构定位

Repository 的职责是将领域资产的持久化需求与具体存储实现隔离。

```text
              Application Service
                      |
                      v
               Repository Port
                      |
                      v
             Repository Adapter
                      |
               SQLite Adapter
                      |
                      v
                 SQLite DB
```

核心原则：

- Domain 定义资产语义。
- Repository Port 定义持久化契约。
- Adapter 实现具体存储技术。
- Application Service 组织事务用例。
- Repository 不拥有领域业务规则。

Repository 不是通用 SQL 执行器，也不是 Model Runtime 的替代品。

## 3. Repository Port

### 3.1 职责

Repository Port 必须支持：

- 创建 Model。
- 获取 Model。
- 查询 Model。
- 创建 Revision。
- 查询 Revision 历史。
- 发布 Version。
- 创建和读取 Baseline。
- 校验内容摘要。
- 支持并发控制。

### 3.2 接口设计原则

接口应以领域对象和领域操作为中心，而不是暴露数据库细节。

概念示例：

```rust
pub trait ModelRepository {
    fn get(&self, id: &ModelId)
        -> Result<Option<Model>, RepositoryError>;

    fn save(&self, model: &Model)
        -> Result<(), RepositoryError>;

    fn get_revision(
        &self,
        id: &ModelId,
        revision_id: &RevisionId,
    ) -> Result<Option<ModelRevision>, RepositoryError>;
}
```

该代码仅表达接口风格，实际实现还需考虑异步操作、事务上下文、并发版本和对象所有权。

### 3.3 接口边界

Repository Port 不得暴露：
- SQL 语句。
- SQLite Connection。
- 数据库事务对象。
- 数据库自增主键。
- 数据库专用查询表达式。

数据库实现不得反向改变领域对象的身份和语义。

## 4. 持久化对象分类

持久化对象至少包括：

| 对象 | 持久化目的 |
|---|---|
| Model | 模型身份及当前管理状态 |
| Model Revision | 不可变历史修订 |
| Model Version | 正式发布版本 |
| Model Baseline | 一组模型状态的固定集合 |
| Schema Definition | 模型结构和语义约束定义 |
| Validation Result | 模型验证证据 |
| Repository Metadata | 存储格式和迁移信息 |

Validation Result 是否与模型资产使用相同存储模块，可根据实际实现拆分，但必须保持可追踪关系。

## 5. SQLite 数据组织

首期建议采用 SQLite 作为本地持久化实现。

逻辑表结构：

```text
models
├── model_id
├── name
├── description
├── model_type
├── model_layer
├── status
├── current_revision_id
├── schema_id
├── created_at
├── updated_at
└── row_version

model_revisions
├── revision_id
├── model_id
├── revision_number
├── schema_id
├── schema_version
├── content
├── content_digest
├── change_summary
├── created_at
└── created_by

model_versions
├── version_id
├── model_id
├── version_label
├── source_revision_id
├── content_digest
├── published_at
└── published_by

model_baselines
├── baseline_id
├── name
├── description
├── created_at
└── created_by

model_baseline_members
├── baseline_id
├── model_id
├── revision_id
├── version_id
└── content_digest

schemas
├── schema_id
├── schema_version
├── definition
├── content_digest
└── status
```

该结构是逻辑持久化模型，不要求所有实体必须严格一表一对象。

### 5.1 关系约束

- Revision 必须关联有效 Model。
- Revision Number 在同一 Model 内唯一。
- Version 必须关联有效 Revision。
- Baseline Member 必须指向确定的模型状态。
- 同一 Schema 的正式版本不能被原地覆盖。
- Revision 内容摘要必须与实际内容一致。

### 5.2 索引要求

至少考虑：
- ModelId 唯一索引。
- RevisionId 唯一索引。
- ModelId + RevisionNumber 唯一索引。
- ModelId + VersionLabel 唯一索引。
- BaselineId + ModelId 唯一索引。
- SchemaId + SchemaVersion 唯一索引。

索引应基于真实查询场景建立，避免过度索引。

## 6. Revision 持久化机制

Revision 是不可变历史记录。

创建 Revision 时，应在同一事务中：

1. 验证 Model 当前状态。
2. 检查预期当前修订。
3. 分配下一个 Revision Number。
4. 计算规范化内容摘要。
5. 插入 Revision 记录。
6. 更新 Model 当前 Revision 指针。
7. 更新 Model 更新时间和并发版本。
8. 提交事务。

任何一步失败都必须回滚，不能出现当前指针指向不存在 Revision 的情况。

Revision 不允许通过普通更新操作覆盖原始内容。

## 7. Version 发布机制

Version 表示正式发布的模型版本。

发布前必须满足：

- 指定 Revision 存在。
- Revision 内容摘要校验通过。
- Schema 版本可解析。
- 必需验证规则通过。
- 发布主体具备相应权限。
- 当前模型状态允许发布。

发布过程必须在事务中完成。

已发布 Version 不允许修改其源 Revision 和内容摘要。

同一 Model 的 Version Label 必须具有明确唯一性规则。

## 8. Baseline 持久化机制

Baseline 固定一组模型状态。

创建 Baseline 时：

1. 校验每个成员 Model 存在。
2. 校验每个 Revision 或 Version 存在。
3. 校验引用的内容摘要。
4. 检查成员身份是否重复。
5. 固化成员集合。
6. 写入 Baseline 和成员记录。
7. 提交事务。

Baseline 创建后不得原地改变成员集合。

如果需要更新模型组合，应创建新的 Baseline。

## 9. 事务与一致性

### 9.1 事务边界

以下操作必须具备原子性：

- Model 创建及初始 Revision 创建。
- Revision 创建及当前指针更新。
- Version 发布。
- Baseline 创建及成员写入。
- Schema 发布及正式版本登记。

### 9.2 一致性原则

必须保证：

- 不存在孤立 Revision。
- 不存在无效 Version 引用。
- 不存在不完整 Baseline。
- 当前 Revision 指针始终有效。
- 摘要与内容一致。
- 事务失败不留下半完成资产。

### 9.3 文件与数据库协调

如果模型内容同时存储在文件系统和 SQLite 中，必须设计明确的写入与恢复协议。

首期优先考虑将模型规范化内容存储于 SQLite，减少双写复杂性。

对于大型附件、外部 Artifact 或工程文件，可使用文件系统或对象存储，并通过受控元数据引用。

禁止假设 SQLite 事务能够同时保证外部文件系统写入的原子性。

## 10. 并发控制

Model 更新必须支持乐观并发控制。

建议使用：

- `row_version`。
- 当前 Revision ID。
- 预期 Revision ID。

更新时必须确认调用方基于的模型状态仍然有效。

如果其他操作已创建新 Revision，应返回明确的 Conflict，而不是静默覆盖。

并发冲突必须包含：
- ModelId。
- Expected Revision。
- Actual Revision。
- 冲突类型。

具体冲突处理策略由 Application Service 决定。

## 11. 数据迁移与存储版本

数据库结构必须具备 Migration 机制。

要求：

- Migration 有稳定编号。
- Migration 按顺序执行。
- 执行结果可追踪。
- 重复执行不得造成数据损坏。
- 迁移失败必须保留可恢复状态。
- 关键迁移前应具备备份策略。

数据库 Schema Version 与业务 Schema Version 必须分离。

前者管理存储结构，后者管理模型语义定义。

## 12. Repository 查询能力

首期查询能力包括：

- 按 ModelId 查询。
- 按名称和类型过滤。
- 按生命周期状态过滤。
- 查询 Revision 历史。
- 查询 Version 列表。
- 查询 Baseline。
- 查询 Schema 版本。
- 分页查询。

查询结果应明确排序规则，避免依赖数据库默认返回顺序。

Repository 不应提供无限制动态 SQL 接口。

## 13. 错误处理

建议定义以下错误类别：

| 错误 | 含义 |
|---|---|
| NotFound | 资产不存在 |
| AlreadyExists | 唯一约束冲突 |
| Conflict | 并发状态冲突 |
| IntegrityViolation | 数据完整性异常 |
| SerializationFailure | 序列化或反序列化失败 |
| MigrationFailure | 数据迁移失败 |
| StorageFailure | 底层存储故障 |

上述错误类别属于 Repository 的内部错误类型，对外暴露前必须映射到 MLT-14-01 §9.3 的错误分类和 MLT-ARCH-014 §8.3 的稳定错误代码。

基础设施错误应保留必要诊断信息，但不能将 SQLite 原始错误直接暴露为领域 API。

## 14. Rust 模块建议

```text
crates/modlattice-repository/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── model_repository.rs
    ├── schema_repository.rs
    ├── baseline_repository.rs
    ├── transaction.rs
    ├── query.rs
    └── error.rs
```

```text
crates/modlattice-storage-sqlite/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── connection.rs
    ├── migration.rs
    ├── model/
    │   ├── model_repository.rs
    │   └── revision_repository.rs
    ├── schema/
    │   └── schema_repository.rs
    ├── baseline/
    │   └── baseline_repository.rs
    └── transaction.rs
```

具体模块划分应以实际实现规模为准。

## 15. 测试与恢复要求

必须建立以下测试：

1. Model 创建和读取。
2. Revision 原子创建。
3. Revision 不可变性。
4. Version 发布规则。
5. Baseline 完整性。
6. 并发更新冲突。
7. 内容摘要校验。
8. 事务回滚。
9. 数据库 Migration。
10. 数据库重启后资产恢复。
11. 损坏或缺失内容的识别。
12. Repository 接口一致性。

应使用真实 SQLite 测试环境完成集成验证，不能只通过 Mock Repository 证明持久化正确。

## 16. 实施优先级

### P0

- Repository Port。
- SQLite 连接与 Migration。
- Model 持久化。
- Revision 持久化。
- Revision 原子更新。
- 内容摘要校验。
- 基础查询。
- 集成测试。

### P1

- Version 发布。
- Baseline 管理。
- Schema Repository。
- 并发冲突增强。
- 备份和恢复机制。
- 大型 Artifact 外部存储支持。

## 17. 验收标准

- [ ] Repository Port 与 SQLite Adapter 分离。
- [ ] 领域模块不依赖 SQLite。
- [ ] Model 与 Revision 可以可靠持久化。
- [ ] Revision 不可被原地覆盖。
- [ ] Revision 创建具有事务原子性。
- [ ] Version 明确引用 Revision。
- [ ] Baseline 固定确定的模型状态集合。
- [ ] 并发更新具有明确冲突处理。
- [ ] 内容摘要可以独立校验。
- [ ] 数据库 Migration 可追踪。
- [ ] 数据库重启后资产能够恢复。
- [ ] 事务失败不会留下不完整记录。
- [ ] SQLite 集成测试通过。

验收状态必须由实际运行证据确认。

## 18. 与下一规范的衔接

下一份规范：

**MLT-IMPL-07《Capability Registry 与 Executor 实现规范》**

重点定义：
- Capability 的领域身份和定义。
- Capability Registry。
- Capability Discovery。
- Capability Executor。
- 统一执行请求与结果。
- ExecutionContext 集成。
- 权限和风险控制接口。
- 幂等性与执行状态。
- 执行审计和错误处理。
- Rust 实现及测试策略。

MLT-IMPL-07 必须将 Capability 作为正式领域能力管理，而不是将 REST、MCP 或 CLI 方法简单注册为工具名称。

---

**本规范结论：** Model Repository 是模型资产的权威持久化入口。通过 Repository Port、SQLite Adapter、不可变 Revision、正式 Version、固定 Baseline 和事务一致性机制，建立可追溯、可恢复、可复现的模型资产基础。

