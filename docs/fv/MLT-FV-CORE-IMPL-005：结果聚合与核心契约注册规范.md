# MLT-FV-CORE-IMPL-005：结果聚合与核心契约注册规范

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-IMPL-005 |
| 文档名称 | 结果聚合与核心契约注册规范 |
| 英文名称 | Verification Result Aggregation and Contract Registry Specification |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-IMPL-001～004 |

---

## 1. 目标

本规范定义：

1. ProofObligation 结果聚合。
2. FormalProperty 结果聚合。
3. 多义务分解完整性检查。
4. 多引擎结果冲突处理。
5. Evidence 与 Trust 的聚合边界。
6. AggregationPolicy。
7. AggregationDecision。
8. Contract Registry。
9. 契约依赖关系和版本兼容性检查。

核心原则：

**聚合是基于明确逻辑规则和策略的判定过程，不是对多个结果进行简单投票或状态计数。**

## 2. 聚合对象模型

```text
FormalProperty
    |
    +---- ProofObligation A
    |          |
    |          +---- VerificationTask A1
    |          |          |
    |          |          +---- VerificationResult A1
    |          |
    |          +---- VerificationTask A2
    |                     |
    |                     +---- VerificationResult A2
    |
    +---- ProofObligation B
    |          |
    |          +---- VerificationTask B1
    |                     |
    |                     +---- VerificationResult B1
    |
    v
ObligationAggregation
    |
    v
PropertyAggregation
    |
    v
AggregationDecision
```

聚合必须保留完整的输入来源和依赖关系。

## 3. 聚合层次

### 3.1 Task Result Aggregation

对同一 VerificationTask 的多个 VerificationAttempt 进行结果整理。

必须区分：

- 首次执行。
- 重试执行。
- 不同引擎执行。
- 不同策略执行。
- 同一任务的补充执行。

重试不能覆盖之前的 Attempt。

### 3.2 ProofObligation Aggregation

将一个证明义务关联的验证结果汇总为该义务的结论。

例如，不变量：

\[
\forall s\in S,\quad P(s)
\]

至少需要验证：

\[
Init(s)\Rightarrow P(s)
\]

以及：

\[
P(s)\land T(s,s')\Rightarrow P(s')
\]

只有两个证明义务均满足相应证明条件，才能形成不变量成立的结论。

### 3.3 FormalProperty Aggregation

将一个属性的全部必要证明义务聚合为最终属性结论。

聚合前必须确认：

1. 属性分解计划完整。
2. 必要证明义务全部存在。
3. 依赖关系有效。
4. 所有结果绑定同一适用基线。
5. 所有必要结果满足对应证明策略。

## 4. AggregationPolicy

### 4.1 定义

AggregationPolicy 是可版本化的聚合规则集合。

每个策略必须明确：

- 适用聚合对象。
- 输入结果选择规则。
- 必要证明义务。
- 可选证明义务。
- 结果优先级。
- 冲突处理规则。
- 完整性要求。
- 证据要求。
- 适用性要求。
- 输出结果规则。

策略不得隐式依赖程序中的默认逻辑。

### 4.2 聚合模式

```text
ALL_REQUIRED
ANY_ACCEPTABLE
DEPENDENCY_GRAPH
QUORUM
CUSTOM
```

使用限制：

- ALL_REQUIRED：所有必要义务都必须满足要求。
- ANY_ACCEPTABLE：至少一个符合条件的候选证明路径即可成立，但必须有明确的逻辑替代关系。
- DEPENDENCY_GRAPH：根据证明义务依赖图进行聚合。
- QUORUM：仅用于明确允许采用仲裁或冗余确认的场景，不得用于数学证明结论的多数投票。
- CUSTOM：必须提供可审查的策略实现和版本。

### 4.3 Schema

文件：`aggregation/aggregation-policy.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/aggregation/aggregation-policy/1.0.0",
  "title": "AggregationPolicy",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "policy_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "policy_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 64
    },
    "aggregation_scope": {
      "type": "string",
      "enum": [
        "TASK",
        "PROOF_OBLIGATION",
        "FORMAL_PROPERTY"
      ]
    },
    "aggregation_mode": {
      "type": "string",
      "enum": [
        "ALL_REQUIRED",
        "ANY_ACCEPTABLE",
        "DEPENDENCY_GRAPH",
        "QUORUM",
        "CUSTOM"
      ]
    },
    "required_obligation_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "optional_obligation_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "required_completeness": {
      "type": "string",
      "enum": [
        "COMPLETE",
        "BOUNDED",
        "PARTIAL",
        "ANY"
      ]
    },
    "require_applicable": {
      "type": "boolean"
    },
    "require_valid_evidence": {
      "type": "boolean"
    },
    "require_independent_check": {
      "type": "boolean"
    },
    "allow_bounded_result": {
      "type": "boolean"
    },
    "conflict_policy": {
      "type": "string",
      "enum": [
        "FAIL_CLOSED",
        "MARK_UNKNOWN",
        "REQUIRE_REVIEW",
        "CUSTOM"
      ]
    },
    "policy_description": {
      "type": "string",
      "maxLength": 10000
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "policy_id",
    "policy_version",
    "aggregation_scope",
    "aggregation_mode",
    "required_obligation_refs",
    "optional_obligation_refs",
    "required_completeness",
    "require_applicable",
    "require_valid_evidence",
    "require_independent_check",
    "allow_bounded_result",
    "conflict_policy",
    "policy_description"
  ]
}
```

### 4.4 策略约束

- required_obligation_refs 与 optional_obligation_refs 不得重叠。
- QUORUM 不得作为 PROVED 的默认聚合方式。
- allow_bounded_result 不得使 BOUNDED_PASS 自动升级为 PROVED。
- require_valid_evidence 必须指定适用的证据类型及校验要求。
- require_independent_check 必须明确独立检查对象和检查器。
- 策略一经用于产生聚合结果，必须记录其固定版本。

## 5. AggregationDecision

### 5.1 定义

AggregationDecision 是一次聚合过程的不可变决策记录。

必须包含：

- 聚合对象。
- 输入结果集合。
- 策略引用。
- 聚合算法版本。
- 决策结果。
- 决策原因。
- 冲突记录。
- 时间信息。
- 结果摘要。

### 5.2 DecisionStatus

```text
PROVED
DISPROVED
PARTIALLY_PROVED
UNKNOWN
BLOCKED
UNSUPPORTED
NOT_APPLICABLE
ERROR
```

### 5.3 Schema

文件：`aggregation/aggregation-decision.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/aggregation/aggregation-decision/1.0.0",
  "title": "AggregationDecision",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "decision_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "identity": {
      "$ref": "../common/object-identity.schema.json"
    },
    "revision": {
      "$ref": "../common/object-version.schema.json"
    },
    "aggregation_scope": {
      "type": "string",
      "enum": [
        "TASK",
        "PROOF_OBLIGATION",
        "FORMAL_PROPERTY"
      ]
    },
    "target_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "input_result_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "policy_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "policy_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 64
    },
    "aggregator_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "decision_status": {
      "type": "string",
      "enum": [
        "PROVED",
        "DISPROVED",
        "PARTIALLY_PROVED",
        "UNKNOWN",
        "BLOCKED",
        "UNSUPPORTED",
        "NOT_APPLICABLE",
        "ERROR"
      ]
    },
    "decision_reasons": {
      "type": "array",
      "items": {
        "type": "string",
        "maxLength": 5000
      }
    },
    "conflict_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "input_set_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "decided_at": {
      "type": "string",
      "format": "date-time"
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "decision_id",
    "identity",
    "revision",
    "aggregation_scope",
    "target_ref",
    "input_result_refs",
    "policy_ref",
    "policy_version",
    "aggregator_version",
    "decision_status",
    "decision_reasons",
    "conflict_refs",
    "input_set_hash",
    "decided_at"
  ]
}
```

## 6. 聚合规则

### 6.1 ProofObligation 聚合

默认采用 ALL_REQUIRED。

| 输入情况 | 聚合结果 |
|---|---|
| 所有必要目标均 PROVED | PROVED |
| 至少一个必要目标 DISPROVED | DISPROVED |
| 所有必要目标均已处理，但存在 UNKNOWN | UNKNOWN |
| 存在 BLOCKED 的必要目标 | BLOCKED |
| 存在 UNSUPPORTED 的必要目标 | UNSUPPORTED |
| 必要目标结果不完整 | PARTIALLY_PROVED 或 UNKNOWN |
| 存在未解决的关键冲突 | UNKNOWN |

以上规则必须以证明义务的逻辑结构为前提，不能仅依据状态字符串机械执行。

例如，一个证明义务如果采用多个可替代的证明策略，其聚合结构应显式建模为替代路径，而不能错误地将所有路径都当成必要义务。

### 6.2 FormalProperty 聚合

FormalProperty 的最终结论必须基于完整的证明义务分解。

\[
PropertyProved
\iff
DecompositionComplete
\land
\bigwedge_{i=1}^{n} RequiredPO_i.Proved
\]

该表达式是 ALL_REQUIRED 策略下的基本规则。

若存在已证明的反例：

\[
ValidCounterexample(P)
\Rightarrow
PropertyDisproved
\]

但前提是反例对当前属性语义有效，并且适用基线没有失效。

### 6.3 证明义务分解完整性

必须检查：

1. 属性是否具有明确的分解策略。
2. 分解策略是否覆盖所有必要证明条件。
3. 所有必要义务是否已经创建。
4. 义务依赖是否完整。
5. 依赖图是否存在环。
6. 所有义务是否属于同一适用基线。
7. 是否存在未处理的必要义务。
8. 是否存在被错误标记为可选的必要义务。

分解不完整时，禁止产生完整 PROVED 结论。

### 6.4 多引擎冲突

冲突分类：

```text
LOGICAL_RESULT_CONFLICT
QUERY_SEMANTICS_CONFLICT
MODEL_VERSION_CONFLICT
ASSUMPTION_CONFLICT
TRANSLATION_CONFLICT
COMPLETENESS_CONFLICT
EVIDENCE_CONFLICT
ENGINE_CAPABILITY_CONFLICT
```

处理流程：

```text
Detect Conflict
      |
      v
Classify Conflict
      |
      v
Compare Query Semantics
      |
      v
Compare Model and Baseline
      |
      v
Compare Assumptions
      |
      v
Compare Translation
      |
      v
Validate Evidence
      |
      v
Resolve or Mark UNKNOWN
```

禁止：

- 以 2:1 多数投票判定 PROVED。
- 忽略失败引擎。
- 删除不利结果。
- 把不同查询的结果直接比较。
- 把不同模型版本的结果混合聚合。

## 7. 证据聚合边界

证据聚合和逻辑结果聚合必须分开执行。

| 评估对象 | 负责回答的问题 |
|---|---|
| Logical Aggregation | 目标命题是否成立 |
| Evidence Aggregation | 需要的证据是否完整 |
| Trust Assessment | 证据和验证过程有多可信 |
| Coverage Assessment | 验证覆盖了哪些对象 |
| Adequacy Assessment | 验证是否足以支持目标 |
| Risk Assessment | 尚存哪些风险 |

最终 Gate 应综合这些评估对象，而不是让 Evidence VALID 替代 PROVED，也不能让 PROVED 自动替代工程符合性审批。

## 8. Contract Registry

### 8.1 定义

Contract Registry 是所有机器契约的统一注册和依赖管理机制。

注册信息包括：

- 契约标识。
- 契约名称。
- 契约版本。
- Schema URI。
- Schema 哈希。
- 契约类别。
- 依赖契约。
- 兼容性信息。
- 生命周期状态。

### 8.2 契约类别

```text
COMMON
MODEL
SEMANTIC
PROPERTY
OBLIGATION
EXECUTION
RESULT
EVIDENCE
AGGREGATION
GOVERNANCE
```

### 8.3 Contract Registry Schema

文件：`registry/contract-registry-entry.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/registry/contract-registry-entry/1.0.0",
  "title": "ContractRegistryEntry",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "contract_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "contract_name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "contract_category": {
      "type": "string",
      "enum": [
        "COMMON",
        "MODEL",
        "SEMANTIC",
        "PROPERTY",
        "OBLIGATION",
        "EXECUTION",
        "RESULT",
        "EVIDENCE",
        "AGGREGATION",
        "GOVERNANCE"
      ]
    },
    "contract_version": {
      "type": "string",
      "pattern": "^[0-9]+\\.[0-9]+\\.[0-9]+$"
    },
    "schema_uri": {
      "type": "string",
      "format": "uri",
      "maxLength": 2048
    },
    "schema_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "dependencies": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "contract_id": {
            "type": "string",
            "minLength": 1,
            "maxLength": 128
          },
          "version_constraint": {
            "type": "string",
            "minLength": 1,
            "maxLength": 128
          }
        },
        "required": [
          "contract_id",
          "version_constraint"
        ]
      }
    },
    "lifecycle_status": {
      "type": "string",
      "enum": [
        "DRAFT",
        "ACTIVE",
        "DEPRECATED",
        "RETIRED"
      ]
    },
    "registered_at": {
      "type": "string",
      "format": "date-time"
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "contract_id",
    "contract_name",
    "contract_category",
    "contract_version",
    "schema_uri",
    "schema_hash",
    "dependencies",
    "lifecycle_status",
    "registered_at"
  ]
}
```

### 8.4 注册约束

1. contract_id 全局唯一。
2. 同一 contract_id 的不同版本不得覆盖。
3. ACTIVE 契约必须通过 Schema 自校验。
4. 依赖契约必须存在。
5. 依赖版本约束必须可解析。
6. 不允许循环依赖，除非未来规范明确支持并定义处理方式。
7. RETIRED 契约不得用于新对象创建。
8. 已有对象仍然可以引用其原始契约版本。
9. 契约哈希必须能够重新计算。
10. Registry 变更必须记录审计事件。

## 9. 版本兼容性

### 9.1 版本区分

必须分别管理：

- contract_version：Schema 契约自身版本。
- object_version：业务对象版本。
- policy_version：策略版本。
- engine_version：验证引擎版本。
- adapter_version：引擎适配器版本。
- aggregator_version：聚合实现版本。

这些版本不能混用。

### 9.2 兼容规则

| 变化类型 | 建议版本变化 |
|---|---|
| 文档描述修正且不改变语义 | PATCH |
| 增加可选字段且保持向后兼容 | MINOR |
| 增加新的可选枚举值 | MINOR，需评估旧消费者 |
| 删除字段 | MAJOR |
| 修改必填字段 | MAJOR |
| 修改字段语义 | MAJOR |
| 修改结果映射语义 | 独立策略版本变化，必要时伴随 MAJOR |

不能仅依据 SemVer 字符串判断兼容性，必须执行实际 Schema 差异检查和消费者兼容性测试。

## 10. 契约注册与校验流程

```text
Contract Submission
       |
       v
Parse Schema
       |
       v
Validate Draft Version
       |
       v
Resolve $ref
       |
       v
Validate Schema Structure
       |
       v
Check Contract Dependencies
       |
       v
Check Version Compatibility
       |
       v
Calculate Schema Hash
       |
       v
Register Immutable Revision
       |
       v
Publish Registry Event
```

失败时不得将契约状态设置为 ACTIVE。

## 11. 最小聚合示例

目标属性：

\[
P \equiv balance\geq 0
\]

证明义务：

- PO-001：初始状态满足余额非负。
- PO-002：每次合法转换保持余额非负。

输入：

| 证明义务 | 逻辑结果 | 完整性 | 适用性 |
|---|---|---|---|
| PO-001 | PROVED | COMPLETE | APPLICABLE |
| PO-002 | PROVED | COMPLETE | APPLICABLE |

分解检查：

- 两个必要义务均存在。
- 依赖关系完整。
- 基线一致。
- 结果语义映射均满足要求。
- 证据策略已满足。

聚合：

\[
PROVED\land PROVED=PROVED
\]

输出：

```json
{
  "aggregation_scope": "FORMAL_PROPERTY",
  "decision_status": "PROVED",
  "decision_reasons": [
    "Proof obligation decomposition is complete",
    "All required obligations are discharged",
    "All required results are applicable",
    "All required evidence conditions are satisfied"
  ]
}
```

该示例中的 JSON 是结果语义示意，不是经过实际验证的运行产物。

## 12. 自动化验收

| 编号 | 验收标准 |
|---|---|
| AC-001 | AggregationPolicy Schema 通过校验 |
| AC-002 | AggregationDecision Schema 通过校验 |
| AC-003 | ContractRegistryEntry Schema 通过校验 |
| AC-004 | 不同聚合层次具有独立策略 |
| AC-005 | 必要义务缺失时不能 PROVED |
| AC-006 | 全部必要义务满足条件时可产生 PROVED |
| AC-007 | 有效反例可产生 DISPROVED |
| AC-008 | UNKNOWN 不得自动升级为 PROVED |
| AC-009 | BOUNDED_PASS 不得自动升级为无界 PROVED |
| AC-010 | 多引擎冲突不得采用多数投票 |
| AC-011 | 不同基线结果不得直接混合 |
| AC-012 | 不同查询语义结果不得直接比较 |
| AC-013 | Evidence 和 Logical Result 独立聚合 |
| AC-014 | Trust、Coverage、Adequacy、Risk 独立管理 |
| AC-015 | 聚合决策记录完整输入引用 |
| AC-016 | 聚合决策绑定策略版本 |
| AC-017 | 聚合输入集合摘要可重新计算 |
| AC-018 | Registry 拒绝无效 Schema |
| AC-019 | Registry 检测缺失依赖 |
| AC-020 | Registry 检测循环依赖 |
| AC-021 | Registry 检查契约版本兼容性 |
| AC-022 | Registry 支持不可变版本注册 |
| AC-023 | 旧版本契约可以继续解析 |
| AC-024 | 所有注册与退役行为均可审计 |

## 13. 冻结决策

| 决策编号 | 决策内容 |
|---|---|
| FV-IMPL-005-ADR-001 | 结果聚合分为 Task、ProofObligation、FormalProperty 三个层次 |
| FV-IMPL-005-ADR-002 | 聚合必须由显式 AggregationPolicy 驱动 |
| FV-IMPL-005-ADR-003 | 必要义务采用明确的逻辑组合关系 |
| FV-IMPL-005-ADR-004 | 证明义务分解完整性是 PROVED 的必要条件 |
| FV-IMPL-005-ADR-005 | 多引擎冲突禁止多数投票 |
| FV-IMPL-005-ADR-006 | Evidence、Trust、Coverage、Adequacy、Risk 独立评估 |
| FV-IMPL-005-ADR-007 | AggregationDecision 不可覆盖 |
| FV-IMPL-005-ADR-008 | Contract Registry 统一管理契约版本和依赖 |
| FV-IMPL-005-ADR-009 | 已注册契约版本不可原地修改 |
| FV-IMPL-005-ADR-010 | 契约兼容性必须通过自动化测试验证 |

## 14. 第一阶段工程化交付完成判定

至此，MLT-FV 核心机器契约工程化设计覆盖：

| 规范 | 交付内容 |
|---|---|
| IMPL-001 | 工程化实施基线 |
| IMPL-002 | 公共基础契约 |
| IMPL-003 | 核心领域对象契约 |
| IMPL-004 | 结果与证明证据契约 |
| IMPL-005 | 聚合与注册契约 |

整体闭环：

```text
Contract Registry
       |
       v
Common Contracts
       |
       v
FormalProperty
       |
       v
ProofObligation
       |
       v
VerificationTask
       |
       v
VerificationAttempt
       |
       v
RawEngineResult
       |
       v
NormalizedResult
       |
       v
ResultSemanticMapping
       |
       v
VerificationResult
       |
       v
ProofEvidence
       |
       v
EvidenceValidation
       |
       v
AggregationDecision
       |
       v
FormalProperty Result
```

**阶段验收边界：**

完成以上规范设计不等于完成实际工程实现。只有全部 Schema 可解析、引用可解析、正反向样例通过、状态机和映射测试通过、聚合测试通过，才能认定机器契约工程基线实现完成。

实际数学正确性仍需要真实验证引擎、可信语义转换和独立证据检查来证明。