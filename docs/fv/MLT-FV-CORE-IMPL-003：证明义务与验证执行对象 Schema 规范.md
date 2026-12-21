# MLT-FV-CORE-IMPL-003：证明义务与验证执行对象 Schema 规范

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-IMPL-003 |
| 文档名称 | 证明义务与验证执行对象 Schema 规范 |
| 英文名称 | Proof Obligation and Verification Execution Object Schema Specification |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-IMPL-001、MLT-FV-CORE-IMPL-002 |

---

## 1. 目标与范围

本规范定义形式化验证过程中，从证明目标分解到验证引擎执行的机器契约。

本次交付以下 Schema：

1. ProofObligation。
2. ObligationDependency。
3. ObligationDecomposition。
4. VerificationTask。
5. VerificationAttempt。
6. VerificationEngineReference。
7. VerificationExecutionConfiguration。

核心关系：

```text
FormalProperty
      |
      v
ProofObligation
      |
      +------ ObligationDependency
      |
      +------ ObligationDecomposition
      |
      v
VerificationTask
      |
      v
VerificationAttempt
      |
      v
VerificationEngine
```

本规范不定义 VerificationResult 和 ProofEvidence 的最终契约。两者将在后续规范中定义。

## 2. 契约目录

```text
contracts/
└── formal-verification/
    ├── obligation/
    │   ├── proof-obligation.schema.json
    │   ├── obligation-dependency.schema.json
    │   └── obligation-decomposition.schema.json
    └── execution/
        ├── verification-task.schema.json
        ├── verification-attempt.schema.json
        ├── verification-engine-reference.schema.json
        └── verification-execution-configuration.schema.json
```

所有 Schema 均使用 JSON Schema Draft 2020-12，并引用 MLT-FV-CORE-IMPL-002 定义的公共契约。

## 3. ProofObligation

### 3.1 定义

ProofObligation 是一个可独立验证、具有明确前置条件和证明目标的证明义务。

它将 FormalProperty 转化为验证引擎能够处理的目标。

形式化表示：

\[
PO=\langle I,P,C,G,A,D,S\rangle
\]

其中：

- \(I\)：身份。
- \(P\)：所属 FormalProperty。
- \(C\)：证明上下文。
- \(G\)：证明目标。
- \(A\)：证明假设。
- \(D\)：依赖关系。
- \(S\)：生命周期状态。

### 3.2 ObligationKind

```text
INITIALIZATION
PRESERVATION
PRECONDITION
POSTCONDITION
FRAME_CONDITION
TERMINATION
SAFETY
LIVENESS
REACHABILITY
REFINEMENT
CONSISTENCY
TYPE_CORRECTNESS
TRANSFORMATION_CORRECTNESS
CONFORMANCE
CUSTOM
```

### 3.3 ObligationStatus

```text
DRAFT
OPEN
READY
IN_PROGRESS
DISCHARGED
REFUTED
UNKNOWN
BLOCKED
UNSUPPORTED
INVALIDATED
CANCELLED
ERROR
```

状态语义：

| 状态 | 含义 |
|---|---|
| DRAFT | 尚未完成定义 |
| OPEN | 已建立但尚未满足执行条件 |
| READY | 满足执行前置条件 |
| IN_PROGRESS | 正在验证 |
| DISCHARGED | 已获得满足判定条件的证明结果 |
| REFUTED | 已获得有效反例 |
| UNKNOWN | 结果不确定 |
| BLOCKED | 被依赖或前置条件阻塞 |
| UNSUPPORTED | 当前验证能力不支持 |
| INVALIDATED | 由于模型、假设或基线变化而失效 |
| CANCELLED | 已取消 |
| ERROR | 验证流程发生错误 |

DISCHARGED 不允许仅通过人工修改状态实现，必须存在符合策略的验证结果。

### 3.4 Schema

文件：`obligation/proof-obligation.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/obligation/proof-obligation/1.0.0",
  "title": "ProofObligation",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "obligation_id": {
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
    "formal_property_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "description": {
      "type": "string",
      "maxLength": 10000
    },
    "obligation_kind": {
      "type": "string",
      "enum": [
        "INITIALIZATION",
        "PRESERVATION",
        "PRECONDITION",
        "POSTCONDITION",
        "FRAME_CONDITION",
        "TERMINATION",
        "SAFETY",
        "LIVENESS",
        "REACHABILITY",
        "REFINEMENT",
        "CONSISTENCY",
        "TYPE_CORRECTNESS",
        "TRANSFORMATION_CORRECTNESS",
        "CONFORMANCE",
        "CUSTOM"
      ]
    },
    "proof_context": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "semantic_context_ref": {
          "$ref": "../common/object-reference.schema.json"
        },
        "model_refs": {
          "type": "array",
          "items": {
            "$ref": "../common/object-reference.schema.json"
          },
          "uniqueItems": true
        },
        "baseline_ref": {
          "$ref": "../common/object-reference.schema.json"
        },
        "logic_type": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        }
      },
      "required": [
        "semantic_context_ref",
        "model_refs",
        "baseline_ref",
        "logic_type"
      ]
    },
    "goal": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "expression": {
          "type": "string",
          "minLength": 1,
          "maxLength": 50000
        },
        "expression_language": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "expected_semantics": {
          "type": "string",
          "enum": [
            "VALIDITY",
            "SATISFIABILITY",
            "UNSATISFIABILITY",
            "IMPLICATION",
            "INVARIANT_PRESERVATION",
            "REACHABILITY",
            "TEMPORAL_PROPERTY",
            "CUSTOM"
          ]
        }
      },
      "required": [
        "expression",
        "expression_language",
        "expected_semantics"
      ]
    },
    "assumptions": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "dependencies": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "decomposition_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "status": {
      "type": "string",
      "enum": [
        "DRAFT",
        "OPEN",
        "READY",
        "IN_PROGRESS",
        "DISCHARGED",
        "REFUTED",
        "UNKNOWN",
        "BLOCKED",
        "UNSUPPORTED",
        "INVALIDATED",
        "CANCELLED",
        "ERROR"
      ]
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "obligation_id",
    "identity",
    "revision",
    "formal_property_ref",
    "name",
    "obligation_kind",
    "proof_context",
    "goal",
    "assumptions",
    "dependencies",
    "status"
  ]
}
```

### 3.5 业务约束

- obligation_id 必须与 identity.object_id 一致。
- identity.object_type 必须为 ProofObligation。
- formal_property_ref 必须指向 FormalProperty。
- 所有模型引用必须属于当前项目或明确授权的外部项目。
- baseline_ref 必须指向固定版本基线。
- goal.expression 必须能够由指定 expression_language 解析。
- assumptions 必须能被解析为有效的语义假设。
- dependencies 必须形成合法依赖图。
- DISCHARGED 必须关联有效的验证结果。
- REFUTED 必须关联有效反例结果。

## 4. ObligationDependency

### 4.1 定义

ObligationDependency 描述两个证明义务之间的逻辑依赖。

依赖关系不是普通的对象引用，而是影响证明义务执行顺序和聚合结果的业务关系。

依赖类型：

```text
REQUIRES_DISCHARGED
REQUIRES_RESULT
REQUIRES_CONTEXT
REQUIRES_ASSUMPTION
REQUIRES_BASELINE
```

### 4.2 Schema

文件：`obligation/obligation-dependency.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/obligation/obligation-dependency/1.0.0",
  "title": "ObligationDependency",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "dependency_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "source_obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "target_obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "dependency_type": {
      "type": "string",
      "enum": [
        "REQUIRES_DISCHARGED",
        "REQUIRES_RESULT",
        "REQUIRES_CONTEXT",
        "REQUIRES_ASSUMPTION",
        "REQUIRES_BASELINE"
      ]
    },
    "required_result": {
      "type": [
        "string",
        "null"
      ],
      "enum": [
        "PROVED",
        "DISPROVED",
        "UNKNOWN",
        null
      ]
    },
    "description": {
      "type": "string",
      "maxLength": 5000
    }
  },
  "required": [
    "dependency_id",
    "source_obligation_ref",
    "target_obligation_ref",
    "dependency_type",
    "required_result"
  ]
}
```

### 4.3 依赖语义

`source_obligation_ref` 表示当前依赖关系的发起方。

`target_obligation_ref` 表示被依赖的证明义务。

例如：

```text
PO-002
  |
  +---- requires discharged ----> PO-001
```

表示 PO-002 必须等待 PO-001 完成并达到要求的结果。

约束：

1. source 和 target 不得相同。
2. 两者必须属于兼容的项目和基线范围。
3. 必须防止非法循环依赖。
4. REQUIRES_DISCHARGED 不能被 UNKNOWN 满足。
5. REQUIRES_RESULT 必须定义明确的结果条件。
6. 依赖变更必须触发影响分析。

## 5. ObligationDecomposition

### 5.1 定义

ObligationDecomposition 表示一个父级证明义务被拆分成多个子义务的结构。

例如不变量证明：

\[
Init(s)\Rightarrow Inv(s)
\]

\[
Inv(s)\land T(s,s')\Rightarrow Inv(s')
\]

可以拆分为：

- 初始状态成立。
- 状态转换保持。

### 5.2 DecompositionStrategy

```text
MANUAL
RULE_BASED
SEMANTIC_DERIVED
ENGINE_GENERATED
AGENT_PROPOSED
```

AGENT_PROPOSED 只能表示 Agent 提出的分解方案，不能直接作为可信的证明分解结果。

### 5.3 Schema

文件：`obligation/obligation-decomposition.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/obligation/obligation-decomposition/1.0.0",
  "title": "ObligationDecomposition",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "decomposition_id": {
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
    "parent_obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "child_obligation_refs": {
      "type": "array",
      "minItems": 1,
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "strategy": {
      "type": "string",
      "enum": [
        "MANUAL",
        "RULE_BASED",
        "SEMANTIC_DERIVED",
        "ENGINE_GENERATED",
        "AGENT_PROPOSED"
      ]
    },
    "justification": {
      "type": "string",
      "minLength": 1,
      "maxLength": 10000
    },
    "completeness_claim": {
      "type": "string",
      "enum": [
        "PROVEN_COMPLETE",
        "CONDITIONALLY_COMPLETE",
        "NOT_ESTABLISHED"
      ]
    },
    "validation_result_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "decomposition_id",
    "identity",
    "revision",
    "parent_obligation_ref",
    "child_obligation_refs",
    "strategy",
    "justification",
    "completeness_claim",
    "validation_result_ref"
  ]
}
```

### 5.4 分解正确性

子义务全部完成不必然代表父义务成立。

只有在分解规则本身满足逻辑等价或可靠蕴含关系时，才允许据此聚合父义务。

因此：

- PROVEN_COMPLETE 必须有分解正确性依据。
- CONDITIONALLY_COMPLETE 必须列出条件。
- NOT_ESTABLISHED 不允许自动把父义务标记为 DISCHARGED。
- AGENT_PROPOSED 不能自动通过分解正确性校验。

## 6. VerificationEngineReference

### 6.1 定义

VerificationEngineReference 表示外部验证引擎的注册实例引用。

它不存储完整引擎能力定义，而是引用 Capability Registry 中的引擎实例。

### 6.2 Schema

文件：`execution/verification-engine-reference.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/execution/verification-engine-reference/1.0.0",
  "title": "VerificationEngineReference",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "engine_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "engine_name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "engine_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "adapter_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "adapter_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "capability_profile_ref": {
      "$ref": "../common/object-reference.schema.json"
    }
  },
  "required": [
    "engine_id",
    "engine_name",
    "engine_version",
    "adapter_id",
    "adapter_version",
    "capability_profile_ref"
  ]
}
```

引擎名称不能替代引擎版本。

验证结果必须能够追溯到实际执行引擎及其适配器版本。

## 7. VerificationExecutionConfiguration

### 7.1 定义

执行配置定义一次验证任务所允许使用的执行参数和资源约束。

### 7.2 Schema

文件：`execution/verification-execution-configuration.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/execution/verification-execution-configuration/1.0.0",
  "title": "VerificationExecutionConfiguration",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "timeout_seconds": {
      "type": "integer",
      "minimum": 1,
      "maximum": 604800
    },
    "memory_limit_mb": {
      "type": "integer",
      "minimum": 64
    },
    "cpu_limit": {
      "type": "number",
      "exclusiveMinimum": 0
    },
    "max_retries": {
      "type": "integer",
      "minimum": 0,
      "maximum": 20
    },
    "execution_mode": {
      "type": "string",
      "enum": [
        "LOCAL",
        "SANDBOX",
        "REMOTE",
        "DISTRIBUTED"
      ]
    },
    "deterministic_execution": {
      "type": "boolean"
    },
    "seed": {
      "type": [
        "integer",
        "null"
      ]
    },
    "environment_profile_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "timeout_seconds",
    "memory_limit_mb",
    "cpu_limit",
    "max_retries",
    "execution_mode",
    "deterministic_execution",
    "seed",
    "environment_profile_ref"
  ]
}
```

执行约束：

- 超时不等于逻辑反例。
- 内存耗尽不等于证明失败。
- 重试必须创建新的 VerificationAttempt。
- 随机种子必须记录。
- 环境配置必须可追溯。
- 不允许 Agent 在执行期间擅自扩大资源权限。

## 8. VerificationTask

### 8.1 定义

VerificationTask 是面向调度系统的验证任务。

一个 ProofObligation 可以产生多个 VerificationTask，例如：

- 使用不同验证引擎验证。
- 使用不同求解策略验证。
- 先执行快速检查，再执行深度验证。
- 对同一目标执行独立交叉验证。

### 8.2 TaskStatus

```text
CREATED
PLANNED
READY
QUEUED
RUNNING
COMPLETED
PARTIALLY_COMPLETED
BLOCKED
CANCELLED
FAILED
```

### 8.3 Schema

文件：`execution/verification-task.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/execution/verification-task/1.0.0",
  "title": "VerificationTask",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "task_id": {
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
    "obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "task_type": {
      "type": "string",
      "enum": [
        "PROOF",
        "COUNTEREXAMPLE_SEARCH",
        "MODEL_CHECKING",
        "SAT_CHECK",
        "TYPE_CHECK",
        "CONSISTENCY_CHECK",
        "REFINEMENT_CHECK",
        "CUSTOM"
      ]
    },
    "engine_ref": {
      "$ref": "verification-engine-reference.schema.json"
    },
    "execution_configuration": {
      "$ref": "verification-execution-configuration.schema.json"
    },
    "priority": {
      "type": "integer",
      "minimum": 0,
      "maximum": 100
    },
    "status": {
      "type": "string",
      "enum": [
        "CREATED",
        "PLANNED",
        "READY",
        "QUEUED",
        "RUNNING",
        "COMPLETED",
        "PARTIALLY_COMPLETED",
        "BLOCKED",
        "CANCELLED",
        "FAILED"
      ]
    },
    "created_at": {
      "type": "string",
      "format": "date-time"
    },
    "created_by": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "task_id",
    "identity",
    "revision",
    "obligation_ref",
    "task_type",
    "engine_ref",
    "execution_configuration",
    "priority",
    "status",
    "created_at",
    "created_by"
  ]
}
```

### 8.4 Task 约束

- 一个任务必须绑定一个固定版本的 ProofObligation。
- 一个任务只能指定一个实际执行引擎实例。
- 多引擎协作应创建多个任务。
- 任务不可覆盖已发生的执行记录。
- 任务完成不代表证明义务完成。
- Task 状态与 ProofObligation 状态必须分离。

## 9. VerificationAttempt

### 9.1 定义

VerificationAttempt 表示 VerificationTask 的一次具体执行尝试。

任务可以有多次尝试，但每次尝试必须独立记录。

\[
Task \rightarrow Attempt_1,Attempt_2,\ldots,Attempt_n
\]

### 9.2 AttemptStatus

```text
CREATED
INITIALIZING
RUNNING
SUCCEEDED
FAILED
TIMEOUT
CANCELLED
RESOURCE_EXHAUSTED
INTERRUPTED
```

### 9.3 Schema

文件：`execution/verification-attempt.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/execution/verification-attempt/1.0.0",
  "title": "VerificationAttempt",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "attempt_id": {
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
    "task_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "attempt_number": {
      "type": "integer",
      "minimum": 1
    },
    "status": {
      "type": "string",
      "enum": [
        "CREATED",
        "INITIALIZING",
        "RUNNING",
        "SUCCEEDED",
        "FAILED",
        "TIMEOUT",
        "CANCELLED",
        "RESOURCE_EXHAUSTED",
        "INTERRUPTED"
      ]
    },
    "engine_ref": {
      "$ref": "verification-engine-reference.schema.json"
    },
    "started_at": {
      "type": [
        "string",
        "null"
      ],
      "format": "date-time"
    },
    "finished_at": {
      "type": [
        "string",
        "null"
      ],
      "format": "date-time"
    },
    "duration_ms": {
      "type": [
        "integer",
        "null"
      ],
      "minimum": 0
    },
    "resource_usage": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "cpu_time_ms": {
          "type": [
            "integer",
            "null"
          ],
          "minimum": 0
        },
        "peak_memory_mb": {
          "type": [
            "number",
            "null"
          ],
          "minimum": 0
        }
      },
      "required": [
        "cpu_time_ms",
        "peak_memory_mb"
      ]
    },
    "failure_code": {
      "type": [
        "string",
        "null"
      ],
      "maxLength": 128
    },
    "failure_message": {
      "type": [
        "string",
        "null"
      ],
      "maxLength": 5000
    },
    "result_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    }
  },
  "required": [
    "attempt_id",
    "identity",
    "revision",
    "task_ref",
    "attempt_number",
    "status",
    "engine_ref",
    "started_at",
    "finished_at",
    "duration_ms",
    "resource_usage",
    "failure_code",
    "failure_message",
    "result_ref"
  ]
}
```

### 9.4 执行记录约束

1. 每次 Attempt 必须有唯一身份。
2. 同一 Task 的 attempt_number 必须唯一且递增。
3. Attempt 不允许覆盖。
4. 重试必须创建新 Attempt。
5. SUCCEEDED 只表示执行过程成功完成，不表示逻辑命题 PROVED。
6. TIMEOUT、RESOURCE_EXHAUSTED、INTERRUPTED 不得被映射为 DISPROVED。
7. result_ref 必须指向与该 Attempt 对应的 VerificationResult。
8. finished_at 不得早于 started_at。
9. duration_ms 应与实际执行时间一致。

## 10. 对象关系约束

### 10.1 主关系

```text
FormalProperty
      |
      | 1:N
      v
ProofObligation
      |
      | 1:N
      v
VerificationTask
      |
      | 1:N
      v
VerificationAttempt
      |
      | 0:1
      v
VerificationResult
```

### 10.2 依赖关系

```text
ProofObligation A
      |
      +------ depends on ------> ProofObligation B

ProofObligation A
      |
      +------ decomposed into -> ProofObligation A1
      |
      +-----------------------> ProofObligation A2
```

### 10.3 关键约束

- ProofObligation 绑定 FormalProperty 的固定修订。
- VerificationTask 绑定 ProofObligation 的固定修订。
- VerificationAttempt 绑定 VerificationTask 的固定修订。
- VerificationResult 绑定 VerificationAttempt 的固定修订。
- 引用链中的项目、租户和权限必须保持一致。
- 任何对象发生新修订，都不能自动修改已经创建的下游对象引用。

## 11. 最小业务示例

以账户余额非负不变量为例：

\[
Inv(account)\equiv account.balance\geq 0
\]

证明目标：

\[
Init(s)\Rightarrow Inv(s)
\]

\[
Inv(s)\land T(s,s')\Rightarrow Inv(s')
\]

形成两个证明义务：

| ProofObligation | 类型 | 目标 |
|---|---|---|
| PO-INIT | INITIALIZATION | 初始状态满足不变量 |
| PO-PRESERVE | PRESERVATION | 状态转换保持不变量 |

对应任务：

| Task | ProofObligation | 引擎 |
|---|---|---|
| TASK-001 | PO-INIT | Z3 |
| TASK-002 | PO-PRESERVE | Z3 |

执行过程：

```text
FormalProperty: FP-BALANCE-NONNEGATIVE
        |
        +--- PO-INIT
        |      |
        |      +--- TASK-001
        |              |
        |              +--- ATTEMPT-001
        |
        +--- PO-PRESERVE
               |
               +--- TASK-002
                       |
                       +--- ATTEMPT-002
```

只有在两个义务都取得符合语义映射规则的有效证明结果，并且分解完整性成立时，才能将父属性评估为 PROVED。

本示例描述对象关系，不构成真实求解器执行或证明结果。

## 12. 自动化验收

### 12.1 Schema 验收

- AC-001：所有 Schema 符合 Draft 2020-12。
- AC-002：所有 `$id` 唯一。
- AC-003：所有 `$ref` 可以解析。
- AC-004：所有枚举与 MLT-FV-CORE-002 一致。
- AC-005：核心字段具有明确类型。
- AC-006：未知字段策略一致。
- AC-007：所有 Schema 具备正向测试。
- AC-008：所有 Schema 具备负向测试。

### 12.2 业务验收

- AC-009：ProofObligation 必须绑定 FormalProperty。
- AC-010：ProofObligation 必须具有明确证明目标。
- AC-011：依赖图必须检测循环。
- AC-012：分解关系必须检测父子关系有效性。
- AC-013：未证明完整的分解不能自动完成父义务。
- AC-014：VerificationTask 必须绑定固定版本义务。
- AC-015：VerificationAttempt 必须绑定固定版本任务。
- AC-016：重试必须产生新 Attempt。
- AC-017：执行失败不能直接映射为逻辑反例。
- AC-018：任务状态与证明义务状态必须独立。
- AC-019：所有执行记录可追溯引擎和适配器版本。
- AC-020：所有跨对象引用必须验证租户和项目范围。

## 13. 冻结决策

| 决策编号 | 决策内容 |
|---|---|
| FV-IMPL-003-ADR-001 | ProofObligation 是独立领域对象 |
| FV-IMPL-003-ADR-002 | 证明义务与 FormalProperty 一对多 |
| FV-IMPL-003-ADR-003 | 依赖关系独立建模 |
| FV-IMPL-003-ADR-004 | 分解关系独立建模 |
| FV-IMPL-003-ADR-005 | 分解完整性必须具有可追溯依据 |
| FV-IMPL-003-ADR-006 | VerificationTask 与 ProofObligation 分离 |
| FV-IMPL-003-ADR-007 | VerificationAttempt 不可覆盖 |
| FV-IMPL-003-ADR-008 | 每次重试创建新 Attempt |
| FV-IMPL-003-ADR-009 | 执行成功不等于逻辑证明成功 |
| FV-IMPL-003-ADR-010 | 多引擎协作通过多个 Task 表达 |

## 14. 下一阶段

下一份规范：

**MLT-FV-CORE-IMPL-004《VerificationResult 与 ProofEvidence Schema 规范》**

重点定义：

- VerificationResult。
- RawEngineResult。
- NormalizedResult。
- ResultSemanticMapping。
- ProofEvidence。
- Counterexample。
- EvidenceManifest。
- EvidenceValidation。

本规范完成后，机器契约体系将覆盖：

需求属性 → 证明义务 → 执行任务 → 执行尝试 → 验证结果 → 证据。

本规范定义的是契约，不代表对应调度器、验证引擎或证明检查器已经实现。