# MLT-FV-CORE-001：形式化验证统一元模型与核心契约规范

**Unified Formal Verification Metamodel and Core Contract Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 文档编号 | MLT-FV-CORE-001 |
| 文档名称 | 形式化验证统一元模型与核心契约规范 |
| 英文名称 | Unified Formal Verification Metamodel and Core Contract Specification |
| 所属产品 | Modlattice |
| 所属规范体系 | MLT-FV |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 上游规范 | MLT-FV-001 ～ MLT-FV-014 |
| 下游用途 | 技术架构、数据模型、API、MCP Tools、Agent Skill |

## 2. 规范目的

### 2.1 编制背景

MLT-FV 系列已经分别定义：

- 形式化语义。
- 形式化属性。
- 证明义务。
- 验证引擎。
- 模型一致性。
- 模型精化与转换。
- 行为和时序验证。
- 可信度与证据治理。
- 工程符合性。
- 验证覆盖与充分性。
- 风险分析与验证策略。
- 增量分析与变更影响。
- 生命周期与治理。

这些规范分别定义了独立领域，但要形成可实现的软件系统，还必须具备统一的基础元模型。

本规范建立跨规范的共同数据契约，避免各子系统独立定义相同概念，造成数据结构、状态、标识和接口不一致。

### 2.2 核心目标

1. 建立统一核心对象体系。
2. 建立统一对象身份与版本规则。
3. 建立统一对象关系。
4. 建立统一状态语义。
5. 建立统一验证结果契约。
6. 建立统一证据与基线契约。
7. 建立统一语义上下文。
8. 建立统一假设和公理管理。
9. 建立统一验证事件模型。
10. 建立跨规范引用与一致性规则。

### 2.3 规范边界

本规范定义共同契约，不重新定义各专项规范的算法。

| 内容 | 责任规范 |
|---|---|
| 形式化语义解释 | FV-002 |
| 属性定义与分类 | FV-003 |
| 证明义务生成与分解 | FV-004 |
| 引擎调度和适配 | FV-005 |
| 模型一致性算法 | FV-006 |
| 精化与转换证明 | FV-007 |
| 行为和时序验证 | FV-008 |
| 证据可信度评估 | FV-009 |
| 工程符合性 | FV-010 |
| 覆盖与充分性 | FV-011 |
| 风险分析与策略 | FV-012 |
| 增量验证 | FV-013 |
| 生命周期与审批 | FV-014 |
| 跨规范基础契约 | FV-CORE-001 |

## 3. 统一架构对象模型

### 3.1 核心对象分层

统一元模型划分为七个对象域。

| 对象域 | 核心对象 | 主要职责 |
|---|---|---|
| Model Domain | Model、ModelSet、ModelElement、ModelRelation | 表示被验证的模型 |
| Semantic Domain | SemanticDefinition、SemanticContext、SemanticEnvironment | 表示模型语义 |
| Property Domain | FormalProperty、PropertySet | 表示验证目标 |
| Obligation Domain | ProofObligation、ObligationSet | 表示可执行证明目标 |
| Execution Domain | VerificationTask、VerificationAttempt、VerificationEngine | 表示验证执行 |
| Evidence Domain | VerificationResult、ProofEvidence、Counterexample | 表示验证结论与证据 |
| Governance Domain | Baseline、Risk、Coverage、Adequacy、Approval、Lifecycle | 表示验证治理 |

### 3.2 总体关系

```mermaid
flowchart TD
    Project --> ModelSet
    ModelSet --> Model
    Model --> SemanticContext
    Model --> PropertySet
    PropertySet --> FormalProperty
    FormalProperty --> ObligationSet
    ObligationSet --> ProofObligation
    ProofObligation --> VerificationTask
    VerificationTask --> VerificationAttempt
    VerificationAttempt --> VerificationResult
    VerificationResult --> Evidence
    VerificationResult --> TrustAssessment
    ModelSet --> Baseline
    Baseline --> VerificationLifecycle
    VerificationLifecycle --> VerificationStrategy
    VerificationLifecycle --> Coverage
    VerificationLifecycle --> Adequacy
    VerificationLifecycle --> Approval
```

### 3.3 统一对象约束

所有核心对象必须：

- 具有全局唯一标识。
- 具有对象类型。
- 具有创建时间和更新时间。
- 具有所属 Project。
- 具有版本或不可变修订标识。
- 具有明确生命周期。
- 具有来源追踪信息。
- 具有访问控制上下文。

不要求所有对象采用相同物理存储结构。

## 4. 统一对象身份规范

### 4.1 Object Identity

统一对象标识采用：

```text
ObjectIdentity
  tenant_id
  project_id
  object_type
  object_id
```

其中：

| 字段 | 说明 |
|---|---|
| tenant_id | 租户标识 |
| project_id | 项目标识 |
| object_type | 对象类型 |
| object_id | 对象唯一标识 |

`object_id` 必须在所属项目内唯一；需要跨项目引用时，必须携带完整身份上下文。

### 4.2 对象标识要求

- 创建后不得因名称变化而改变。
- 不得将对象名称作为主键。
- 不得复用已经注销的对象标识。
- 不得将文件路径直接作为对象身份。
- 跨模型引用必须携带明确对象身份。
- 外部导入对象必须保留原始身份映射。

### 4.3 Version Identity

对象版本采用：

```text
ObjectVersion
  object_id
  revision_id
  version_number
  content_hash
  created_at
  created_by
  parent_revision_id
```

必须区分：

- 对象逻辑身份。
- 对象修订身份。
- 对象内容哈希。
- 发布版本。
- 验证基线。

内容相同不意味着对象身份相同；对象身份相同也不意味着内容未发生变化。

### 4.4 不可变修订

已提交的正式修订不得原地修改。

修改对象必须产生新修订，并保留前序修订关系。

## 5. 核心元模型定义

### 5.1 Project

```text
Project
  id
  name
  description
  tenant_id
  status
  created_at
  updated_at
```

职责：

- 组织模型和验证资源。
- 管理项目级策略。
- 提供权限和审计边界。
- 管理验证生命周期。

### 5.2 ModelSet

```text
ModelSet
  id
  project_id
  name
  members[]
  mapping_definitions[]
  semantic_context_id
  revision_id
```

约束：

- 成员必须具有明确版本。
- 集合必须声明适用语义上下文。
- 跨模型映射必须显式登记。
- 模型集合变化必须产生新修订。

### 5.3 Model

```text
Model
  id
  project_id
  language_id
  language_version
  metamodel_version
  semantic_definition_id
  revision_id
  elements[]
  relations[]
```

约束：

- Model 必须声明建模语言。
- 必须声明适用元模型版本。
- 不同建模语言不得仅凭相同名称推断语义相同。
- 语言扩展必须保留其原生语义信息。

### 5.4 SemanticDefinition

```text
SemanticDefinition
  id
  language_id
  version
  type_system
  expression_system
  logical_system
  behavioral_semantics
  evaluation_rules
  compatibility_rules
```

语义定义必须版本化。

### 5.5 SemanticContext

```text
SemanticContext
  id
  semantic_definition_ids[]
  environment_id
  assumption_set_id
  axiom_set_id
  configuration
```

约束：

- 每次正式验证必须绑定语义上下文。
- 语义上下文必须可追溯。
- 不得在验证执行过程中隐式改变语义定义。
- 上下文变化必须产生新的上下文版本。

### 5.6 FormalProperty

```text
FormalProperty
  id
  property_type
  scope
  expression
  semantic_context_id
  assumptions[]
  dependencies[]
  status
  revision_id
```

属性表达式必须能够关联：

- 使用的类型。
- 使用的变量。
- 使用的模型元素。
- 使用的逻辑系统。
- 使用的假设。
- 使用的语义定义。

### 5.7 ProofObligation

```text
ProofObligation
  id
  property_id
  obligation_type
  context_id
  assumptions[]
  goal
  dependencies[]
  decomposition_id
  status
```

一个属性可以产生多个证明义务。

证明义务必须能够追溯到原始属性及其语义上下文。

### 5.8 VerificationTask

```text
VerificationTask
  id
  obligation_id
  engine_id
  execution_profile_id
  priority
  resource_budget
  timeout
  status
```

VerificationTask 表示计划执行的验证工作，不代表已经执行。

### 5.9 VerificationAttempt

```text
VerificationAttempt
  id
  task_id
  attempt_number
  engine_version
  adapter_version
  execution_environment
  started_at
  finished_at
  execution_status
  raw_result_reference
```

每次重试必须生成新的 Attempt。

### 5.10 VerificationResult

```text
VerificationResult
  id
  attempt_id
  logical_result
  execution_status
  scope
  applicability
  conclusion
  limitation[]
  evidence_ids[]
  baseline_id
  semantic_context_id
  created_at
```

VerificationResult 必须区分执行状态与逻辑结论。

### 5.11 ProofEvidence

```text
ProofEvidence
  id
  evidence_type
  source_attempt_id
  baseline_id
  semantic_context_id
  content_hash
  artifact_reference
  validation_status
  provenance
  created_at
```

证据不得脱离生成上下文。

### 5.12 VerificationBaseline

```text
VerificationBaseline
  id
  project_id
  model_set_revision
  semantic_context_revision
  property_set_revision
  assumption_set_revision
  policy_revision
  content_hash
  status
  frozen_at
```

正式验证结果必须绑定 Baseline。

## 6. 统一结果契约

### 6.1 结果结构

所有验证引擎输出必须经过标准化，形成统一结果。

```text
VerificationResult
  identity
  task_reference
  attempt_reference
  logical_result
  execution_status
  result_scope
  completeness
  evidence_references[]
  limitation[]
  diagnostic[]
  baseline_reference
  semantic_context_reference
```

### 6.2 Logical Result

允许值：

| 值 | 含义 |
|---|---|
| PROVED | 指定证明目标在声明范围和假设下得到证明 |
| DISPROVED | 指定目标被有效反例或反驳证据否定 |
| SATISFIABLE | 存在满足指定约束的解 |
| UNSATISFIABLE | 指定约束集合不存在满足解 |
| UNKNOWN | 无法得出确定逻辑结论 |
| BOUNDED_PASS | 指定有限范围内通过 |
| NOT_APPLICABLE | 目标不适用于当前对象 |
| UNSUPPORTED | 当前验证能力不支持 |
| ERROR | 无法形成有效验证结论 |

`SATISFIABLE` 和 `UNSATISFIABLE` 是求解结果，不得在没有查询语义解释的情况下直接映射为 `PROVED` 或 `DISPROVED`。

### 6.3 Execution Status

| 值 | 含义 |
|---|---|
| PENDING | 尚未执行 |
| RUNNING | 执行中 |
| SUCCEEDED | 执行过程正常完成 |
| FAILED | 执行过程失败 |
| TIMEOUT | 超时 |
| CANCELLED | 被取消 |
| RESOURCE_EXHAUSTED | 资源耗尽 |

执行成功不等于逻辑证明成功。

### 6.4 Result Completeness

| 值 | 含义 |
|---|---|
| COMPLETE | 达到声明的完整验证范围 |
| BOUNDED | 仅在声明的有限范围内完成 |
| PARTIAL | 仅完成部分目标 |
| UNKNOWN | 无法确定完整程度 |

必须记录验证边界和未覆盖范围。

## 7. 统一状态管理规范

### 7.1 状态设计原则

不同对象维护独立状态机。

统一状态注册表必须记录：

- 状态名称。
- 所属对象类型。
- 状态含义。
- 合法前置状态。
- 合法后继状态。
- 触发事件。
- 必要权限。
- 状态进入条件。

### 7.2 状态不可混用

以下状态分别属于不同对象：

- PROVED：验证结论。
- DISCHARGED：证明义务状态。
- SUCCEEDED：执行尝试状态。
- VALID：证据状态。
- ADEQUATE：充分性评估状态。
- PASS：门禁状态。
- APPROVED：审批状态。

不能通过一个全局 `status` 字段替代以上语义。

### 7.3 状态转换

状态转换必须：

1. 检查对象当前状态。
2. 检查目标状态是否合法。
3. 检查执行主体权限。
4. 检查必要前置条件。
5. 记录状态转换事件。
6. 保留转换前后状态。
7. 记录关联基线和政策版本。

## 8. 假设与公理统一契约

### 8.1 Assumption

```text
Assumption
  id
  statement
  category
  source
  owner
  scope
  validity_period
  validation_status
  revision_id
```

假设必须声明来源、适用范围和责任主体。

### 8.2 Axiom

```text
Axiom
  id
  statement
  semantic_context_id
  justification
  scope
  revision_id
  approval_reference
```

公理是推理体系的基础声明，不应被自动视为经过验证的事实。

### 8.3 统一约束

- 所有假设和公理必须具有唯一标识。
- 所有证明结果必须能够追溯其使用的假设和公理。
- 假设失效必须触发依赖分析。
- 公理修改必须产生新修订。
- 未经授权不得将普通假设提升为公理。
- 假设和公理的变更必须能够触发增量验证。

## 9. 证据与基线统一契约

### 9.1 Evidence Manifest

```text
EvidenceManifest
  id
  baseline_id
  result_id
  evidence_items[]
  dependency_manifest[]
  environment_fingerprint
  manifest_hash
  signature
  created_at
```

### 9.2 证据完整性

必须验证：

- 文件或数据是否存在。
- 哈希是否匹配。
- 来源是否可信。
- 生成上下文是否完整。
- 引擎和适配器版本是否明确。
- 证据是否属于当前基线。
- 证据是否已被撤销或失效。

### 9.3 证据状态

| 状态 | 含义 |
|---|---|
| CREATED | 已生成 |
| PENDING_VALIDATION | 等待验证 |
| VALID | 检查有效 |
| INVALID | 检查无效 |
| EXPIRED | 超出有效期限 |
| REVOKED | 被撤销 |
| UNVERIFIABLE | 无法验证 |

`VALID` 仅表示证据通过对应完整性和有效性检查，不等于证明内容必然正确。

## 10. 验证事件模型

### 10.1 Event Envelope

所有核心领域事件采用统一外层结构：

```text
VerificationEvent
  event_id
  event_type
  aggregate_type
  aggregate_id
  project_id
  baseline_id
  occurred_at
  actor
  correlation_id
  causation_id
  payload
  schema_version
```

### 10.2 事件类型

至少支持：

| 事件 | 含义 |
|---|---|
| ModelBaselineCreated | 模型基线创建 |
| PropertyDefined | 属性定义 |
| ObligationGenerated | 证明义务生成 |
| VerificationTaskCreated | 验证任务创建 |
| VerificationStarted | 验证开始 |
| VerificationCompleted | 验证完成 |
| VerificationResultRecorded | 结果登记 |
| EvidenceCreated | 证据生成 |
| EvidenceValidated | 证据验证 |
| BaselineInvalidated | 基线失效 |
| RiskAssessed | 风险评估 |
| CoverageUpdated | 覆盖更新 |
| AdequacyAssessed | 充分性评估 |
| GateEvaluated | 门禁评估 |
| ApprovalRecorded | 审批记录 |

### 10.3 事件治理

- 事件必须具有唯一标识。
- 事件必须能够关联因果链。
- 事件不能通过重复消费产生重复业务结果。
- 事件结构必须版本化。
- 事件记录必须保留审计要求。
- 事件不得直接替代领域对象的权威状态。

## 11. 统一核心接口契约

### 11.1 基础接口

| 接口 | 职责 |
|---|---|
| get_object | 获取核心对象 |
| get_object_revision | 获取指定修订 |
| create_object | 创建对象 |
| create_object_revision | 创建新修订 |
| get_object_relationships | 查询对象关系 |
| validate_object_contract | 验证对象契约 |
| get_object_history | 查询对象历史 |

### 11.2 验证接口

| 接口 | 职责 |
|---|---|
| create_verification_baseline | 创建验证基线 |
| freeze_verification_baseline | 冻结验证基线 |
| define_formal_property | 定义形式化属性 |
| generate_proof_obligations | 生成证明义务 |
| create_verification_task | 创建验证任务 |
| execute_verification | 执行验证 |
| get_verification_result | 查询验证结果 |
| validate_verification_result | 检查结果结构与适用性 |
| get_verification_evidence | 获取证据 |
| validate_verification_evidence | 验证证据 |

### 11.3 一致性接口

| 接口 | 职责 |
|---|---|
| validate_metamodel_consistency | 元模型一致性检查 |
| validate_state_transition | 状态转换合法性检查 |
| validate_result_consistency | 结果一致性检查 |
| validate_baseline_consistency | 基线一致性检查 |
| validate_evidence_consistency | 证据一致性检查 |
| validate_traceability | 追踪关系完整性检查 |

### 11.4 接口原则

- 所有写操作必须明确权限。
- 所有执行操作必须声明适用基线。
- 所有查询必须具有明确作用域。
- 所有长时间任务必须支持状态查询。
- 所有重要操作必须产生审计事件。
- 接口不得绕过对象生命周期规则。
- MCP Tools 只暴露适合 Agent 调用的受控能力，不直接暴露内部存储操作。

## 12. 跨规范映射规则

| 统一契约对象 | 对应专项规范 |
|---|---|
| SemanticDefinition | FV-002 |
| FormalProperty | FV-003 |
| ProofObligation | FV-004 |
| VerificationTask | FV-004、FV-005 |
| VerificationEngine | FV-005 |
| VerificationResult | FV-005 |
| ModelSet | FV-006 |
| RefinementMapping | FV-007 |
| BehaviorModel | FV-008 |
| ProofEvidence | FV-009 |
| EngineeringConformance | FV-010 |
| VerificationCoverage | FV-011 |
| VerificationAdequacy | FV-011 |
| VerificationRisk | FV-012 |
| VerificationStrategy | FV-012 |
| ChangeImpact | FV-013 |
| VerificationBaseline | FV-014 |
| VerificationLifecycle | FV-014 |
| VerificationGate | FV-014 |

专项规范可以扩展自己的领域对象，但不得破坏统一身份、版本、状态和引用规则。

## 13. 安全与权限契约

统一权限至少包含：

| 权限 | 说明 |
|---|---|
| READ | 读取对象 |
| ANALYZE | 执行分析 |
| PROPOSE | 提交建议 |
| EXECUTE | 执行验证 |
| MODIFY | 修改可编辑对象 |
| APPROVE | 审批 |
| SIGNOFF | 验证签署 |
| RELEASE | 发布 |
| AUDIT | 审计 |

Agent 默认不具备 APPROVE、SIGNOFF 和 RELEASE 权限。

高风险操作必须执行授权检查，并记录操作主体、目标对象、基线和策略版本。

## 14. 元模型一致性约束

### 14.1 全局约束

- 所有引用必须能够解析。
- 所有对象类型必须注册。
- 所有对象修订必须唯一。
- 所有正式结果必须绑定验证上下文。
- 所有正式证据必须绑定生成来源。
- 所有正式验证结论必须绑定基线。
- 所有状态必须属于其对象状态域。
- 所有跨规范关系必须遵守本规范。

### 14.2 一致性检查分类

| 检查类别 | 检查内容 |
|---|---|
| Identity | 对象身份唯一 |
| Reference | 引用有效 |
| Version | 版本关系合法 |
| Semantic | 语义上下文一致 |
| State | 状态转换合法 |
| Result | 结果契约完整 |
| Evidence | 证据来源和内容完整 |
| Baseline | 基线依赖完整 |
| Permission | 操作主体授权有效 |
| Traceability | 全链路可追踪 |

### 14.3 一致性检查失败处理

发现不一致时：

- 不得自动修复正式证明证据。
- 不得静默忽略引用错误。
- 不得自动修改冻结基线。
- 必须生成诊断记录。
- 必须保留问题对象和依赖关系。
- 必须明确阻断或降级受影响的验证结论。

## 15. 验收标准

| 编号 | 验收标准 |
|---|---|
| AC-001 | 建立统一核心对象分类 |
| AC-002 | 建立统一对象身份模型 |
| AC-003 | 建立统一对象版本模型 |
| AC-004 | 建立统一核心对象关系 |
| AC-005 | 建立统一语义上下文 |
| AC-006 | 建立统一属性契约 |
| AC-007 | 建立统一证明义务契约 |
| AC-008 | 建立任务与执行尝试分离机制 |
| AC-009 | 建立统一验证结果契约 |
| AC-010 | 区分逻辑结果和执行状态 |
| AC-011 | 建立独立对象状态域 |
| AC-012 | 建立状态转换约束 |
| AC-013 | 建立假设和公理契约 |
| AC-014 | 建立统一证据契约 |
| AC-015 | 建立证据与基线关联 |
| AC-016 | 建立统一事件结构 |
| AC-017 | 建立统一核心接口目录 |
| AC-018 | 建立跨规范映射 |
| AC-019 | 建立统一权限契约 |
| AC-020 | 建立元模型一致性检查规则 |
| AC-021 | 建立跨规范追踪机制 |
| AC-022 | 明确专项规范的扩展边界 |

## 16. 后续实施要求

本规范批准后，后续工作应按以下顺序推进：

1. 将统一对象模型转换为正式元模型定义。
2. 建立机器可读的 Schema。
3. 建立统一状态注册表。
4. 建立 VerificationResult Schema。
5. 建立 Evidence Manifest Schema。
6. 建立统一事件 Schema。
7. 建立核心接口契约。
8. 对 FV-001～014 执行逐项一致性修订。
9. 建立自动化元模型一致性测试。
10. 完成架构评审后冻结基础契约。

本规范中的结构化定义属于规范级逻辑契约，尚不代表已经完成具体数据库表、JSON Schema、OpenAPI 或代码实现。

## 17. 冻结原则

1. 统一对象身份规则不得由专项规范自行覆盖。
2. 统一结果语义不得由具体引擎自行覆盖。
3. 证据必须保留来源和上下文。
4. 基线必须具备不可变修订机制。
5. 对象状态必须相互独立。
6. 专项规范可以扩展，不得破坏基础契约。
7. 任何基础契约变更必须执行跨规范影响分析。
8. 机器可读 Schema 必须与本规范保持一致。

**本规范是 MLT-FV 系列的统一基础契约，不是新的验证能力规范。**