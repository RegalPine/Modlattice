# MLT-MODEL-IMPL-04：多模型身份、元素身份与版本关联实现规范

- **文档编号**：MLT-MODEL-IMPL-04
- **文档名称**：多模型身份、元素身份与版本关联实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～03

---

## 1. 建设目标

### 1.1 核心目标

建立覆盖模型资产、原生元素、规范化投影、模型修订、基线及跨模型关联的统一身份体系。

必须支持：

1. ModelAsset 稳定身份。
2. Native Element 稳定身份。
3. Projection Element 独立身份。
4. Native Relationship 稳定身份。
5. Model Revision 不可变管理。
6. Baseline 多模型版本组合。
7. 身份迁移与身份冲突处理。
8. 历史映射和证明证据追踪。
9. 模型重构后的影响分析。
10. 版本兼容和历史恢复。

### 1.2 核心原则

- Identity Is Not Name；
- Identity Is Not Location；
- Revision Is Immutable；
- Baseline Is Explicit；
- Mapping Is Versioned；
- Historical Evidence Is Preserved；
- Identity Migration Is Auditable。

### 1.3 关键边界

必须区分：

| 对象 | 含义 |
|---|---|
| ModelId | 逻辑模型资产身份 |
| NativeElementId | 原生语言元素身份 |
| ProjectionElementId | 规范化投影元素身份 |
| NativeRelationshipId | 原生关系身份 |
| ProjectionRelationshipId | 投影关系身份 |
| RevisionId | 一次不可变模型修订身份 |
| BaselineId | 多个模型修订组成的固定基线身份 |
| MappingId | 映射定义身份 |
| MappingExecutionId | 一次映射执行身份 |

这些身份不可相互替代。

---

## 2. 身份体系总体架构

### 2.1 身份层次

```text
Model Identity
    |
    +-- ModelId
    |
    +-- Revision Identity
    |      |
    |      +-- RevisionId
    |
    +-- Native Identity
    |      |
    |      +-- NativeElementId
    |      +-- NativeRelationshipId
    |
    +-- Projection Identity
    |      |
    |      +-- ProjectionElementId
    |      +-- ProjectionRelationshipId
    |
    +-- Baseline Identity
    |      |
    |      +-- BaselineId
    |      +-- BaselineRevisionReference
    |
    +-- Mapping Identity
           |
           +-- MappingId
           +-- MappingVersion
           +-- MappingExecutionId
```

### 2.2 身份作用域

| 身份 | 唯一性范围 |
|---|---|
| ModelId | Modlattice 实例或租户范围 |
| RevisionId | Modlattice 实例或租户范围 |
| NativeElementId | ModelId 范围 |
| ProjectionElementId | ModelId 与 Projection 版本范围 |
| NativeRelationshipId | ModelId 范围 |
| ProjectionRelationshipId | Projection 版本范围 |
| BaselineId | Modlattice 实例或租户范围 |
| MappingId | Mapping Registry 范围 |

具体是否采用全局 UUID 或租户内 UUID，应由身份生成服务和部署模式共同确定。

---

## 3. ModelId 实现规范

### 3.1 定义

ModelId 表示一个逻辑模型资产。

模型内容、文件路径、模型名称和语言版本变化均不能自动改变 ModelId。

### 3.2 类型定义

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize
)]
pub struct ModelId(pub Uuid);
```

### 3.3 创建规则

- 创建模型资产时生成；
- 由系统身份服务统一生成；
- 不允许 Agent 自行编造正式 ModelId；
- 导入外部模型时生成新的 ModelId；
- 外部工具 ID 作为来源身份保存，不直接取代 ModelId。

### 3.4 稳定性

以下变化不改变 ModelId：

- 模型重命名；
- 文件移动；
- 原生内容修改；
- 元模型升级；
- Adapter 升级；
- Projection 重建；
- Revision 增加。

### 3.5 删除和恢复

逻辑删除不立即释放 ModelId。

恢复模型资产时必须恢复原有身份及其历史关联，不能生成一个新 ModelId 冒充原资产。

---

## 4. NativeElementId 原生元素身份

### 4.1 定义

NativeElementId 表示原生建模语言中一个逻辑元素的稳定身份。

例如：

- UML Class；
- UML Attribute；
- BPMN Task；
- BPMN Gateway；
- C4 Container。

### 4.2 身份生成优先级

1. 原生规范定义的稳定 ID；
2. 原生工具可持续保存的唯一标识；
3. 已建立的历史身份映射；
4. 通过结构差异分析确认的身份延续；
5. 人工确认的新旧身份关系。

### 4.3 禁止策略

不得仅使用以下内容作为永久身份：

- 元素名称；
- 元素类型；
- 文件路径；
- XML 节点位置；
- 行号；
- 数组下标；
- 父节点名称。

### 4.4 原生 ID 与内部 ID 分离

```rust
pub struct NativeElementIdentity {
    pub id: NativeElementId,
    pub model_id: ModelId,
    pub native_id: Option<String>,
    pub identity_origin: IdentityOrigin,
}
```

`native_id` 是原生语言提供的身份标识；`id` 是 Modlattice 管理的稳定身份。

两者不能混淆。

---

## 5. Identity Mapping 身份映射

### 5.1 定义

Identity Mapping 用于维护原生元素身份与 Modlattice 内部身份之间的关联。

### 5.2 IdentityOrigin

建议定义：

- NATIVE_STABLE_ID；
- TOOL_PERSISTED_ID；
- HISTORICAL_MAPPING；
- STRUCTURAL_MATCH；
- MANUAL_ASSIGNMENT；
- SYSTEM_GENERATED。

### 5.3 IdentityMapping 对象

```rust
pub struct IdentityMapping {
    pub id: IdentityMappingId,
    pub model_id: ModelId,
    pub native_id: Option<String>,
    pub internal_id: NativeElementId,
    pub origin: IdentityOrigin,
    pub confidence: IdentityConfidence,
    pub status: IdentityMappingStatus,
}
```

### 5.4 置信度

| 等级 | 说明 |
|---|---|
| VERIFIED | 有稳定原生身份或人工确认依据 |
| HIGH | 多个可靠特征一致 |
| MEDIUM | 结构匹配具有合理依据 |
| LOW | 仅有弱匹配证据 |
| UNKNOWN | 无法确认 |

置信度是身份匹配质量的描述，不是身份真实性的数学证明。

### 5.5 状态

- ACTIVE；
- AMBIGUOUS；
- NEEDS_REVIEW；
- INVALID；
- SUPERSEDED；
- REVOKED。

### 5.6 冲突处理

发现多个原生元素映射到同一内部身份时：

1. 暂停身份自动确认；
2. 保存冲突上下文；
3. 记录来源修订；
4. 生成冲突诊断；
5. 允许确定性规则消解；
6. 不确定时要求人工裁决。

禁止静默覆盖历史映射。

---

## 6. ProjectionElementId 实现规范

### 6.1 定义

ProjectionElementId 表示规范化投影中的元素身份。

它不同于 NativeElementId。

原因：

- 一个原生元素可能产生多个投影元素；
- 多个原生元素可能组合成一个投影概念；
- Projection 规则升级可能改变投影结构；
- 投影元素可能不具有原生元素的一一对应关系。

### 6.2 身份属性

```rust
pub struct ProjectionElementIdentity {
    pub id: ProjectionElementId,
    pub model_id: ModelId,
    pub projection_version: String,
    pub native_sources: Vec<NativeElementId>,
}
```

### 6.3 生命周期

Projection 重建时必须执行身份连续性分析：

- 语义和来源未变化：可保留身份；
- 语义拆分：创建新身份并记录派生关系；
- 语义合并：创建合并身份并记录来源；
- 无法确认：标记身份不确定；
- 规则变化：记录 Projection Version。

不得仅因重新解析就随机生成全部新身份。

### 6.4 派生关系

建议定义：

- DERIVED_FROM；
- SPLIT_FROM；
- MERGED_FROM；
- REPLACED_BY；
- SUPERSEDED_BY。

身份派生关系必须保留历史记录。

---

## 7. Relationship Identity

### 7.1 原生关系身份

NativeRelationshipId 对应原生语言中的关系。

例如：

- UML Association；
- BPMN SequenceFlow；
- BPMN MessageFlow；
- C4 Relationship。

### 7.2 投影关系身份

ProjectionRelationshipId 对应规范化投影中的关系。

两者不能直接等同。

### 7.3 关系身份连续性

关系端点发生变化时，不能默认认为原关系仍然有效。

必须根据原生语言语义判断：

- 仅属性修改；
- 方向修改；
- 端点修改；
- 类型修改；
- 关系删除；
- 新关系创建。

特别是 BPMN SequenceFlow 的端点改变，可能改变流程行为，应视为语义变更候选。

### 7.4 关系身份约束

- 关系身份不能仅由起点和终点计算；
- 同一端点之间允许存在多个不同关系；
- 关系方向必须独立保存；
- 关系类型变化必须记录；
- 删除后重建不得自动沿用旧身份。

---

## 8. RevisionId 与不可变修订

### 8.1 定义

Revision 表示某一逻辑模型在特定时刻的一次不可变内容状态。

### 8.2 Revision 对象

```rust
pub struct ModelRevision {
    pub id: RevisionId,
    pub model_id: ModelId,
    pub revision_number: u64,
    pub parent_revision_id: Option<RevisionId>,
    pub content_hash: ContentHash,
    pub metamodel_version: String,
    pub adapter_version: String,
    pub created_at: Timestamp,
}
```

### 8.3 不可变原则

Revision 创建后：

- 原始内容不可覆盖；
- Hash 不可修改；
- 父修订关系不可修改；
- 语言版本不可修改；
- 元模型版本不可修改；
- Adapter 版本不可修改。

需要修改内容时，必须创建新的 Revision。

### 8.4 Revision Number

revision_number 是 ModelId 范围内的递增序号。

不能将 revision_number 作为 RevisionId。

不能因为恢复历史版本而重复使用旧序号。

### 8.5 Revision Diff

支持：

- Byte Diff；
- Syntactic Diff；
- Structural Diff；
- Semantic Diff。

Diff 结果必须绑定源修订和目标修订。

### 8.6 修订状态

建议定义：

- CREATED；
- VALIDATED；
- REJECTED；
- SUPERSEDED。

状态变化必须保留执行记录，历史修订内容不能被删除或覆盖。

---

## 9. Baseline 多模型版本组合

### 9.1 定义

Baseline 表示某个工程验证范围内一组明确模型修订的固定组合。

例如 TaskFlow：

```text
TaskFlow Baseline B01
    |
    +-- Requirement Revision R03
    +-- UML Revision R05
    +-- BPMN Revision R04
    +-- C4 Revision R02
    +-- Mapping Version M07
    +-- FSIR Revision F03
```

### 9.2 Baseline 对象

```rust
pub struct ModelBaseline {
    pub id: BaselineId,
    pub name: String,
    pub model_revisions: Vec<BaselineRevisionReference>,
    pub created_at: Timestamp,
    pub content_hash: ContentHash,
}
```

### 9.3 固定性

Baseline 创建后不可静默修改。

增加或删除模型修订时必须创建新的 Baseline。

### 9.4 Baseline 内容

至少记录：

- ModelId；
- RevisionId；
- Content Hash；
- Metamodel Version；
- Adapter Version；
- Projection Version；
- Mapping Version；
- 必要的形式化资产版本；
- 创建者；
- 创建时间；
- 说明。

### 9.5 Baseline 一致性

创建前必须检查：

1. 所有引用的 Revision 存在；
2. 内容 Hash 正确；
3. 语言和元模型版本明确；
4. 跨模型关系引用有效；
5. Mapping 版本明确；
6. 不存在未解决的阻断性身份冲突。

Baseline 创建成功不代表模型一致性验证通过。

---

## 10. Mapping 与 Revision 关联

### 10.1 Mapping Definition

MappingId 表示映射定义身份。

Mapping Version 表示映射规则的具体版本。

### 10.2 Mapping Execution

每次执行必须记录：

- MappingExecutionId；
- MappingId；
- Mapping Version；
- Source Revision；
- Target Revision；
- BaselineId；
- 输入 Hash；
- 输出 Hash；
- 执行状态；
- 诊断信息；
- 执行证据。

### 10.3 映射失效

以下变化可能导致映射失效：

- 源模型语义变化；
- 目标模型语义变化；
- Mapping Rule 修改；
- Adapter 版本变化；
- 元模型版本变化；
- 身份映射变化；
- FSIR 规则变化。

必须根据依赖关系确定失效范围，不能仅依据文件更新时间判断。

---

## 11. 身份迁移与模型重构

### 11.1 身份迁移场景

- 原生工具重新生成 ID；
- UML Class 拆分；
- BPMN Task 合并；
- C4 Container 重构；
- 原生模型格式转换；
- 模型导入导出；
- Adapter 升级；
- Projection 规则升级。

### 11.2 Identity Migration

身份迁移必须记录：

- MigrationId；
- Source Revision；
- Target Revision；
- Old Identity；
- New Identity；
- Migration Type；
- Evidence；
- Confidence；
- Approval；
- Result。

### 11.3 自动迁移边界

允许自动处理：

- 有明确稳定原生 ID 的情况；
- 有确定规则且不存在身份冲突的情况；
- 已验证的格式转换映射。

需要人工确认：

- 一个旧元素对应多个新元素；
- 多个旧元素合并；
- 原生 ID 全部重建且缺少历史映射；
- 语义发生重大变化；
- 结构匹配存在多个候选。

### 11.4 历史身份

历史身份不能物理覆盖。

应通过身份迁移关系表达其生命周期。

---

## 12. 形式化证明与身份、版本的关联

### 12.1 证明适用范围

每项形式化验证必须绑定：

- BaselineId；
- 相关 Model Revision；
- Formalization Mapping Version；
- FSIR Revision；
- Property Version；
- Assumption Version；
- Abstraction Version；
- Backend Version；
- Execution Environment。

### 12.2 证明失效

当证明依赖对象发生变化时，必须重新评估证据有效性。

示例：

```text
UML Revision R05
       |
       v
Projection P03
       |
       v
FSIR F03
       |
       v
Proof Obligation O08
       |
       v
Lean Execution E12
       |
       v
Evidence EV12
```

当 UML Revision 从 R05 变为 R06 时，不能直接将 EV12 视为 R06 的证明。

### 12.3 历史证明保留

旧修订上的 PROVED 结果仍可作为历史事实保留。

但必须区分：

- 历史证明结果；
- 当前 Baseline 适用性；
- 当前证据有效性。

禁止通过修改历史记录让旧证明看起来适用于新模型。

---

## 13. 持久化设计

建议增加以下表：

| 表名 | 说明 |
|---|---|
| model_identities | 模型身份 |
| native_element_identities | 原生元素身份 |
| identity_mappings | 原生身份映射 |
| identity_migration_records | 身份迁移 |
| projection_element_identities | 投影元素身份 |
| native_relationship_identities | 原生关系身份 |
| projection_relationship_identities | 投影关系身份 |
| model_revisions | 模型修订 |
| revision_relations | 修订关系 |
| model_baselines | 基线 |
| baseline_revisions | 基线修订成员 |
| mapping_executions | 映射执行记录 |

### 13.1 数据库约束

至少需要：

- 主键；
- 外键；
- 复合唯一约束；
- 非空约束；
- 状态值约束；
- 修订序号唯一约束；
- 内容 Hash 索引。

SQLite 外键必须显式启用。

### 13.2 并发控制

同一 ModelId 并发创建 Revision 时，必须通过事务和唯一约束避免 revision_number 冲突。

不能依赖应用层读取最大序号后简单加一。

---

## 14. 核心应用服务

建议提供：

| 服务 | 职责 |
|---|---|
| ModelIdentityService | 模型身份管理 |
| ElementIdentityService | 原生元素身份管理 |
| IdentityMappingService | 身份映射 |
| IdentityMigrationService | 身份迁移 |
| RevisionService | 修订管理 |
| BaselineService | 基线管理 |
| RevisionDiffService | 修订差异 |
| MappingVersionService | 映射版本关联 |
| EvidenceValidityService | 证明证据有效性评估 |

这些服务应通过 Application Service 对外提供，不允许 Agent 直接操作身份表。

---

## 15. MCP Capability 建议

### 15.1 Model Identity

- `model.identity.get`
- `model.identity.resolve`
- `model.identity.mapping.inspect`
- `model.identity.conflict.list`

### 15.2 Revision

- `model.revision.create`
- `model.revision.get`
- `model.revision.diff`
- `model.revision.history`

### 15.3 Baseline

- `model.baseline.create`
- `model.baseline.get`
- `model.baseline.inspect`
- `model.baseline.compare`

### 15.4 Migration

- `model.identity.migration.plan`
- `model.identity.migration.validate`
- `model.identity.migration.execute`

执行身份迁移、创建正式 Revision 或 Baseline 必须经过权限和风险检查。

---

## 16. 测试设计

### 16.1 单元测试

至少包括：

- ModelId 稳定性；
- NativeElementId 唯一性；
- IdentityMapping 冲突；
- Projection 身份连续性；
- Revision 不可变；
- revision_number 并发分配；
- Baseline 固定性；
- Mapping Version 关联；
- 身份迁移记录；
- 历史证明版本绑定。

### 16.2 集成测试

以 TaskFlow 为基础，构造：

1. UML Class 重命名；
2. UML Class 拆分；
3. BPMN Task 修改；
4. BPMN SequenceFlow 端点改变；
5. C4 Container 重构；
6. Adapter 版本升级；
7. Projection 规则升级；
8. Mapping 规则升级；
9. Baseline 创建；
10. 旧证明在新 Baseline 上的有效性检查。

### 16.3 故障注入

必须覆盖：

- 重复原生 ID；
- 原生 ID 缺失；
- 多候选身份匹配；
- Revision 并发冲突；
- Baseline 引用不存在的 Revision；
- 内容 Hash 不一致；
- 身份迁移中断；
- 历史映射损坏；
- 旧证据错误关联新修订。

---

## 17. P0/P1/P2 实施优先级

### P0

- ModelId；
- NativeElementId；
- ProjectionElementId；
- NativeRelationshipId；
- RevisionId；
- BaselineId；
- IdentityMapping；
- Revision 不可变；
- Baseline 固定性；
- 内容 Hash 关联；
- 基础身份冲突检查。

### P1

- 身份迁移；
- Projection 身份连续性；
- Revision Diff；
- Mapping Version 关联；
- 多模型 Baseline；
- 历史证明有效性检查。

### P2

- 高级结构匹配；
- 半自动身份恢复；
- 大规模历史迁移；
- 跨工具身份同步；
- 身份冲突辅助决策。

---

## 18. 验收标准

### 18.1 身份验收

- 重命名不改变逻辑身份；
- 文件移动不改变逻辑身份；
- 原生身份与内部身份分离；
- Projection 身份与 Native 身份分离；
- 身份冲突不会静默覆盖。

### 18.2 版本验收

- Revision 不可变；
- Revision 序号无并发冲突；
- Baseline 固定；
- 多模型版本组合可追溯；
- 历史修订可以恢复。

### 18.3 证明关联验收

- 证明绑定准确的 Baseline；
- 证明绑定准确的模型修订；
- 依赖变化可以触发有效性重新评估；
- 历史证明不会冒充当前证明；
- 无法确认时必须标记 UNKNOWN 或 STALE。

### 18.4 工程质量验收

- 单元测试通过；
- 集成测试通过；
- 并发测试通过；
- 故障注入测试通过；
- 数据库约束测试通过。

所有结果必须由实际运行日志和证据确认。

---

## 19. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-017 | ModelId 与原生文件身份分离 |
| ADR-MODEL-IMPL-018 | 原生元素身份与投影身份分离 |
| ADR-MODEL-IMPL-019 | Identity Mapping 显式持久化 |
| ADR-MODEL-IMPL-020 | Revision 不可变 |
| ADR-MODEL-IMPL-021 | Baseline 固定多模型修订组合 |
| ADR-MODEL-IMPL-022 | 身份迁移采用审计式记录 |
| ADR-MODEL-IMPL-023 | 证明证据绑定精确 Baseline |
| ADR-MODEL-IMPL-024 | 身份冲突不得静默自动裁决 |

以上为候选 ADR，正式登记前应核对已有 ADR 注册表。

---

## 20. 交付物

1. 身份类型定义；
2. Identity Mapping 实现；
3. Identity Migration 实现；
4. Revision 管理实现；
5. Baseline 管理实现；
6. Revision Diff；
7. SQLite Schema；
8. 身份冲突诊断；
9. 并发测试；
10. 证明证据关联测试；
11. 工程实施报告；
12. ADR 记录。

---

## 21. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-05《多建模语言 Adapter 插件接口与注册机制实现规范》**

重点确定：

- LanguageAdapter Trait；
- Adapter Descriptor；
- Adapter Registry；
- Adapter Lifecycle；
- Parser/Serializer Contract；
- Native Model Type Registry；
- Adapter Version Compatibility；
- 插件隔离；
- 解析诊断；
- Round-trip Fidelity；
- UML、BPMN、C4 Adapter 的统一接入机制。

本规范完成后，Modlattice 将具备清晰的多语言扩展接口，可以在不改变统一模型内核的前提下逐步接入更多建模语言。