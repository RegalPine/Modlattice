# MLT-FV-CORE-IMPL-004：验证结果与证明证据 Schema 规范

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-IMPL-004 |
| 文档名称 | 验证结果与证明证据 Schema 规范 |
| 英文名称 | Verification Result and Proof Evidence Schema Specification |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-IMPL-001～003 |

---

## 1. 目标与范围

本规范定义验证执行完成后的结果规范化、逻辑语义判定和证明证据管理契约。

本次交付：

1. RawEngineResult。
2. NormalizedResult。
3. ResultSemanticMapping。
4. VerificationResult。
5. Counterexample。
6. ProofEvidence。
7. EvidenceManifest。
8. EvidenceValidation。

核心处理链：

```text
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
        +------------------+
        |                  |
        v                  v
ProofEvidence        Counterexample
        |
        v
EvidenceManifest
        |
        v
EvidenceValidation
        |
        v
Trust Assessment
```

本规范不定义完整的证明工件检查器、可信内核或各验证引擎的原生输出格式。它们属于后续引擎适配和证据验证实现。

## 2. 核心设计原则

### 2.1 结果分层

必须区分：

| 层次 | 对象 | 表达内容 |
|---|---|---|
| L1 | RawEngineResult | 引擎实际返回的原始信息 |
| L2 | NormalizedResult | 统一后的引擎结果 |
| L3 | ResultSemanticMapping | 将引擎结果解释为逻辑语义的规则 |
| L4 | VerificationResult | Modlattice 领域验证结果 |
| L5 | EvidenceValidation | 证据完整性、真实性和有效性检查 |
| L6 | TrustAssessment | 对验证过程和结果可信度的评估 |

任何层次均不得绕过上一层直接伪造下一层结论。

### 2.2 结果不可混淆

以下概念必须独立：

- Execution Success：执行过程成功完成。
- SAT：指定查询存在满足模型。
- UNSAT：指定查询不存在满足模型。
- PROVED：在明确语义、假设和证明条件下，目标命题成立。
- DISPROVED：存在符合要求的有效反例。
- Evidence VALID：证据满足相应证据校验规则。

特别约束：

\[
SAT \not\Rightarrow PROVED
\]

\[
UNSAT \not\Rightarrow PROVED
\]

\[
EvidenceValid \not\Rightarrow ProofCorrect
\]

\[
ExecutionSucceeded \not\Rightarrow LogicalSuccess
\]

## 3. 契约目录

```text
contracts/
└── formal-verification/
    ├── result/
    │   ├── raw-engine-result.schema.json
    │   ├── normalized-result.schema.json
    │   ├── result-semantic-mapping.schema.json
    │   └── verification-result.schema.json
    └── evidence/
        ├── counterexample.schema.json
        ├── proof-evidence.schema.json
        ├── evidence-manifest.schema.json
        └── evidence-validation.schema.json
```

## 4. RawEngineResult

### 4.1 定义

RawEngineResult 保存验证引擎返回的原始执行结果。

它是引擎输出的事实记录，不是 Modlattice 对结果的逻辑解释。

必须保留：

- 原始引擎标识。
- 引擎版本。
- 适配器版本。
- 原始输出内容。
- 输出媒体类型。
- 原始输出摘要。
- 捕获时间。

原始结果必须尽可能保持不可变。

### 4.2 Schema

文件：`result/raw-engine-result.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/result/raw-engine-result/1.0.0",
  "title": "RawEngineResult",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "raw_result_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "attempt_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "engine_ref": {
      "$ref": "../execution/verification-engine-reference.schema.json"
    },
    "captured_at": {
      "type": "string",
      "format": "date-time"
    },
    "media_type": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "payload_encoding": {
      "type": "string",
      "enum": [
        "UTF8",
        "BASE64",
        "JSON"
      ]
    },
    "payload": {
      "type": "string",
      "maxLength": 100000000
    },
    "payload_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "exit_code": {
      "type": [
        "integer",
        "null"
      ]
    },
    "engine_status": {
      "type": [
        "string",
        "null"
      ],
      "maxLength": 128
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "raw_result_id",
    "attempt_ref",
    "engine_ref",
    "captured_at",
    "media_type",
    "payload_encoding",
    "payload",
    "payload_hash",
    "exit_code",
    "engine_status"
  ]
}
```

### 4.3 原始结果约束

1. payload 必须是实际捕获的引擎输出。
2. payload_hash 必须对应实际保存的 payload 字节。
3. BASE64 内容必须经过解码校验。
4. JSON 类型内容必须能够解析为合法 JSON。
5. 原始结果不得通过后续规范化操作覆盖。
6. 解析失败不能删除原始结果。
7. 引擎退出码不得直接解释为逻辑结论。

原始结果缺失时，应将结果标记为证据不完整，而不是伪造一个空的成功结果。

## 5. NormalizedResult

### 5.1 定义

NormalizedResult 将不同验证引擎的原始输出转换为统一的中间结果。

它只负责描述引擎结果的标准化含义，不负责最终证明结论。

### 5.2 NormalizedStatus

```text
SAT
UNSAT
UNKNOWN
BOUNDED_PASS
COUNTEREXAMPLE_FOUND
INCONSISTENT
UNSUPPORTED
TIMEOUT
RESOURCE_EXHAUSTED
CANCELLED
ERROR
```

这些值是引擎结果分类，不是 FormalProperty 状态。

### 5.3 QuerySemantics

必须显式声明引擎执行的查询语义：

```text
MODEL_SATISFIABILITY
PROPERTY_SATISFIABILITY
PROPERTY_NEGATION_SATISFIABILITY
IMPLICATION_COUNTEREXAMPLE
REACHABILITY
INVARIANT_VIOLATION
TEMPORAL_MODEL_CHECKING
CUSTOM
```

例如，验证：

\[
\Gamma \models P
\]

可以转换为：

\[
\Gamma \land \neg P
\]

并检查是否 UNSAT。

只有在转换可靠、查询完整且假设成立的条件下，才能根据 UNSAT 形成 PROVED 结论。

### 5.4 Schema

文件：`result/normalized-result.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/result/normalized-result/1.0.0",
  "title": "NormalizedResult",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "normalized_result_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "raw_result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "normalizer_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "normalizer_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "normalized_at": {
      "type": "string",
      "format": "date-time"
    },
    "status": {
      "type": "string",
      "enum": [
        "SAT",
        "UNSAT",
        "UNKNOWN",
        "BOUNDED_PASS",
        "COUNTEREXAMPLE_FOUND",
        "INCONSISTENT",
        "UNSUPPORTED",
        "TIMEOUT",
        "RESOURCE_EXHAUSTED",
        "CANCELLED",
        "ERROR"
      ]
    },
    "query_semantics": {
      "type": "string",
      "enum": [
        "MODEL_SATISFIABILITY",
        "PROPERTY_SATISFIABILITY",
        "PROPERTY_NEGATION_SATISFIABILITY",
        "IMPLICATION_COUNTEREXAMPLE",
        "REACHABILITY",
        "INVARIANT_VIOLATION",
        "TEMPORAL_MODEL_CHECKING",
        "CUSTOM"
      ]
    },
    "query_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    },
    "counterexample_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    },
    "completeness": {
      "type": "string",
      "enum": [
        "COMPLETE",
        "BOUNDED",
        "PARTIAL",
        "UNKNOWN"
      ]
    },
    "bounds": {
      "type": [
        "object",
        "null"
      ],
      "additionalProperties": false,
      "properties": {
        "depth": {
          "type": [
            "integer",
            "null"
          ],
          "minimum": 0
        },
        "time_horizon": {
          "type": [
            "number",
            "null"
          ],
          "minimum": 0
        },
        "state_limit": {
          "type": [
            "integer",
            "null"
          ],
          "minimum": 1
        }
      },
      "required": [
        "depth",
        "time_horizon",
        "state_limit"
      ]
    },
    "diagnostics": {
      "type": "array",
      "items": {
        "type": "string",
        "maxLength": 5000
      }
    },
    "result_hash": {
      "$ref": "../common/content-hash.schema.json"
    }
  },
  "required": [
    "normalized_result_id",
    "raw_result_ref",
    "normalizer_id",
    "normalizer_version",
    "normalized_at",
    "status",
    "query_semantics",
    "query_ref",
    "counterexample_ref",
    "completeness",
    "bounds",
    "diagnostics",
    "result_hash"
  ]
}
```

### 5.5 规范化约束

- 原始结果与规范化结果必须一一建立来源追溯。
- 一个原始结果可以产生多个不同版本的规范化结果，但必须保留 Normalizer 版本。
- 规范化失败必须保留 RawEngineResult。
- 不得将 TIMEOUT 规范化为 UNSAT。
- 不得将 BOUNDED_PASS 规范化为无界证明。
- SAT 和 UNSAT 必须具有明确的 query_semantics。
- INCONSISTENT 不能与 UNSAT 无条件互换。

## 6. ResultSemanticMapping

### 6.1 定义

ResultSemanticMapping 是从 NormalizedResult 转换到 Modlattice 逻辑结果的显式规则。

它决定：

- 哪种查询语义可以映射。
- 哪种引擎状态可以映射。
- 必须满足哪些完整性条件。
- 必须满足哪些假设条件。
- 是否需要反例。
- 是否需要独立证明工件检查。
- 最终能够产生何种领域结论。

映射规则必须版本化，禁止在代码中散落不可追踪的 SAT/UNSAT 特判。

### 6.2 映射结果

```text
PROVED
DISPROVED
SATISFIABLE
UNSATISFIABLE
UNKNOWN
BOUNDED_PASS
NOT_APPLICABLE
UNSUPPORTED
ERROR
```

### 6.3 Schema

文件：`result/result-semantic-mapping.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/result/result-semantic-mapping/1.0.0",
  "title": "ResultSemanticMapping",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "mapping_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "mapping_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 64
    },
    "source_status": {
      "type": "string",
      "enum": [
        "SAT",
        "UNSAT",
        "UNKNOWN",
        "BOUNDED_PASS",
        "COUNTEREXAMPLE_FOUND",
        "INCONSISTENT",
        "UNSUPPORTED",
        "TIMEOUT",
        "RESOURCE_EXHAUSTED",
        "CANCELLED",
        "ERROR"
      ]
    },
    "query_semantics": {
      "type": "string",
      "enum": [
        "MODEL_SATISFIABILITY",
        "PROPERTY_SATISFIABILITY",
        "PROPERTY_NEGATION_SATISFIABILITY",
        "IMPLICATION_COUNTEREXAMPLE",
        "REACHABILITY",
        "INVARIANT_VIOLATION",
        "TEMPORAL_MODEL_CHECKING",
        "CUSTOM"
      ]
    },
    "target_result": {
      "type": "string",
      "enum": [
        "PROVED",
        "DISPROVED",
        "SATISFIABLE",
        "UNSATISFIABLE",
        "UNKNOWN",
        "BOUNDED_PASS",
        "NOT_APPLICABLE",
        "UNSUPPORTED",
        "ERROR"
      ]
    },
    "conditions": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "translation_validated": {
          "type": "boolean"
        },
        "assumptions_resolved": {
          "type": "boolean"
        },
        "completeness_required": {
          "type": "boolean"
        },
        "counterexample_required": {
          "type": "boolean"
        },
        "proof_artifact_required": {
          "type": "boolean"
        },
        "independent_check_required": {
          "type": "boolean"
        }
      },
      "required": [
        "translation_validated",
        "assumptions_resolved",
        "completeness_required",
        "counterexample_required",
        "proof_artifact_required",
        "independent_check_required"
      ]
    },
    "mapping_policy_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    },
    "description": {
      "type": "string",
      "minLength": 1,
      "maxLength": 10000
    }
  },
  "required": [
    "mapping_id",
    "mapping_version",
    "source_status",
    "query_semantics",
    "target_result",
    "conditions",
    "mapping_policy_ref",
    "description"
  ]
}
```

### 6.4 核心映射规则

| Query Semantics | 引擎结果 | 领域结果 | 必要条件 |
|---|---|---|---|
| IMPLICATION_COUNTEREXAMPLE | UNSAT | PROVED | 翻译可靠、假设已解决、查询完整，并满足证据要求 |
| IMPLICATION_COUNTEREXAMPLE | SAT | DISPROVED | 反例有效且符合目标语义 |
| PROPERTY_SATISFIABILITY | SAT | SATISFIABLE | 查询语义明确 |
| PROPERTY_SATISFIABILITY | UNSAT | UNSATISFIABLE | 查询语义明确 |
| MODEL_SATISFIABILITY | SAT | SATISFIABLE | 存在满足模型 |
| MODEL_SATISFIABILITY | UNSAT | UNSATISFIABLE | 当前模型约束不可满足 |
| REACHABILITY | SAT | SATISFIABLE | 目标状态可达且轨迹有效 |
| INVARIANT_VIOLATION | SAT | DISPROVED | 违规轨迹有效 |
| INVARIANT_VIOLATION | UNSAT | PROVED | 搜索范围完整且语义转换可靠 |
| TEMPORAL_MODEL_CHECKING | COUNTEREXAMPLE_FOUND | DISPROVED | 反例轨迹满足时序语义 |
| 任意有界查询 | BOUNDED_PASS | BOUNDED_PASS | 明确记录有界范围 |
| 任意查询 | UNKNOWN | UNKNOWN | 不确定性不可消除 |
| 任意查询 | TIMEOUT | UNKNOWN | 执行超时 |
| 任意查询 | UNSUPPORTED | UNSUPPORTED | 当前能力不支持 |

特别说明：

1. `MODEL_SATISFIABILITY + SAT` 只说明存在满足模型，不证明某个独立属性成立。
2. `MODEL_SATISFIABILITY + UNSAT` 只说明当前约束集合不可满足，不代表任意目标命题被证明。
3. `IMPLICATION_COUNTEREXAMPLE + UNSAT` 也不能无条件判定 PROVED，必须验证翻译和完整性。
4. 有界检查只能产生有界范围内的结论。
5. 证明工件检查要求由验证策略决定，不能把所有引擎结果统一假定为具有可检查证明工件。

## 7. VerificationResult

### 7.1 定义

VerificationResult 是 Modlattice 对一次验证执行产生的不可变领域结果记录。

它将：

- 验证对象。
- 验证尝试。
- 原始结果。
- 规范化结果。
- 语义映射。
- 逻辑结论。
- 执行状态。
- 证据引用。

组合为一个可审计的结果对象。

### 7.2 结果维度

逻辑结果：

```text
PROVED
DISPROVED
SATISFIABLE
UNSATISFIABLE
UNKNOWN
BOUNDED_PASS
NOT_APPLICABLE
UNSUPPORTED
ERROR
```

执行状态：

```text
SUCCEEDED
FAILED
TIMEOUT
CANCELLED
RESOURCE_EXHAUSTED
INTERRUPTED
```

完整性：

```text
COMPLETE
BOUNDED
PARTIAL
UNKNOWN
```

适用性：

```text
APPLICABLE
CONDITIONALLY_APPLICABLE
STALE
INVALIDATED
NOT_APPLICABLE
UNKNOWN
```

证据状态：

```text
NOT_REQUIRED
PENDING
VALID
INVALID
INCOMPLETE
EXPIRED
REVOKED
```

可信度、覆盖率、充分性和风险状态不在 VerificationResult 中直接合并成单一字段，而应由相应的评估对象独立管理。

### 7.3 Schema

文件：`result/verification-result.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/result/verification-result/1.0.0",
  "title": "VerificationResult",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "result_id": {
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
    "attempt_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "task_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "formal_property_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "raw_result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "normalized_result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "mapping_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "logical_result": {
      "type": "string",
      "enum": [
        "PROVED",
        "DISPROVED",
        "SATISFIABLE",
        "UNSATISFIABLE",
        "UNKNOWN",
        "BOUNDED_PASS",
        "NOT_APPLICABLE",
        "UNSUPPORTED",
        "ERROR"
      ]
    },
    "execution_status": {
      "type": "string",
      "enum": [
        "SUCCEEDED",
        "FAILED",
        "TIMEOUT",
        "CANCELLED",
        "RESOURCE_EXHAUSTED",
        "INTERRUPTED"
      ]
    },
    "completeness": {
      "type": "string",
      "enum": [
        "COMPLETE",
        "BOUNDED",
        "PARTIAL",
        "UNKNOWN"
      ]
    },
    "applicability": {
      "type": "string",
      "enum": [
        "APPLICABLE",
        "CONDITIONALLY_APPLICABLE",
        "STALE",
        "INVALIDATED",
        "NOT_APPLICABLE",
        "UNKNOWN"
      ]
    },
    "evidence_status": {
      "type": "string",
      "enum": [
        "NOT_REQUIRED",
        "PENDING",
        "VALID",
        "INVALID",
        "INCOMPLETE",
        "EXPIRED",
        "REVOKED"
      ]
    },
    "evidence_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "counterexample_ref": {
      "oneOf": [
        {
          "$ref": "../common/object-reference.schema.json"
        },
        {
          "type": "null"
        }
      ]
    },
    "mapping_policy_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 64
    },
    "evaluated_at": {
      "type": "string",
      "format": "date-time"
    },
    "result_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "result_id",
    "identity",
    "revision",
    "attempt_ref",
    "task_ref",
    "obligation_ref",
    "formal_property_ref",
    "raw_result_ref",
    "normalized_result_ref",
    "mapping_ref",
    "logical_result",
    "execution_status",
    "completeness",
    "applicability",
    "evidence_status",
    "evidence_refs",
    "counterexample_ref",
    "mapping_policy_version",
    "evaluated_at",
    "result_hash"
  ]
}
```

### 7.4 领域约束

以下约束必须由 Result Validator 执行：

| 编号 | 约束 |
|---|---|
| RV-001 | result_id 必须与 identity.object_id 一致 |
| RV-002 | identity.object_type 必须为 VerificationResult |
| RV-003 | attempt_ref 必须与原始结果来源一致 |
| RV-004 | task_ref 必须与 Attempt 所属 Task 一致 |
| RV-005 | obligation_ref 必须与 Task 绑定的义务一致 |
| RV-006 | formal_property_ref 必须与义务所属属性一致 |
| RV-007 | mapping_ref 必须对应实际使用的映射规则 |
| RV-008 | PROVED 必须满足映射规则全部必要条件 |
| RV-009 | DISPROVED 必须有有效反例或等价证明依据 |
| RV-010 | BOUNDED_PASS 必须声明有界范围 |
| RV-011 | TIMEOUT 不得映射为 DISPROVED |
| RV-012 | FAILED 不得自动映射为 ERROR 以外的逻辑结论 |
| RV-013 | INVALIDATED 的结果不得继续用于当前有效基线 |
| RV-014 | 证据状态与逻辑结果必须分别判断 |
| RV-015 | 结果必须绑定固定版本的属性、义务和基线上下文 |

## 8. Counterexample

### 8.1 定义

Counterexample 是用于反驳目标性质的具体反例。

反例必须包含足以解释其语义的上下文，而不能只是引擎输出的一段错误字符串。

### 8.2 反例类型

```text
STATE
TRANSITION
EXECUTION_TRACE
TEMPORAL_TRACE
INPUT_ASSIGNMENT
MODEL_INSTANCE
CUSTOM
```

### 8.3 Schema

文件：`evidence/counterexample.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/evidence/counterexample/1.0.0",
  "title": "Counterexample",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "counterexample_id": {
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
    "result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "obligation_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "counterexample_type": {
      "type": "string",
      "enum": [
        "STATE",
        "TRANSITION",
        "EXECUTION_TRACE",
        "TEMPORAL_TRACE",
        "INPUT_ASSIGNMENT",
        "MODEL_INSTANCE",
        "CUSTOM"
      ]
    },
    "initial_state": {
      "type": [
        "object",
        "null"
      ]
    },
    "trace": {
      "type": "array",
      "items": {
        "type": "object",
        "additionalProperties": false,
        "properties": {
          "step": {
            "type": "integer",
            "minimum": 0
          },
          "state": {
            "type": [
              "object",
              "null"
            ]
          },
          "action": {
            "type": [
              "string",
              "null"
            ]
          },
          "timestamp": {
            "type": [
              "string",
              "null"
            ],
            "format": "date-time"
          }
        },
        "required": [
          "step",
          "state",
          "action",
          "timestamp"
        ]
      }
    },
    "violated_expression": {
      "type": "string",
      "minLength": 1,
      "maxLength": 50000
    },
    "explanation": {
      "type": "string",
      "maxLength": 10000
    },
    "source_artifact_ref": {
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
    "counterexample_id",
    "identity",
    "revision",
    "result_ref",
    "obligation_ref",
    "counterexample_type",
    "initial_state",
    "trace",
    "violated_expression",
    "explanation",
    "source_artifact_ref"
  ]
}
```

### 8.4 反例有效性

反例必须验证：

1. 初始状态符合模型定义。
2. 每个状态转换符合转换关系。
3. 反例满足执行环境和假设条件。
4. 反例确实违反目标性质。
5. 反例对应正确的模型和基线版本。

不能只凭引擎声称 COUNTEREXAMPLE_FOUND 就直接认定 DISPROVED。

## 9. ProofEvidence

### 9.1 定义

ProofEvidence 表示支持验证结论的证据对象。

证据分为不同类型：

```text
PROOF_CERTIFICATE
PROOF_TERM
KERNEL_CHECK_RESULT
COUNTEREXAMPLE
MODEL_INSTANCE
EXECUTION_TRACE
ENGINE_TRANSCRIPT
TRANSLATION_ARTIFACT
SEMANTIC_CHECK_RESULT
REPRODUCTION_PACKAGE
MANUAL_REVIEW
CUSTOM
```

不同证据具有不同的证明能力。

例如：

- ENGINE_TRANSCRIPT：证明引擎输出了某段内容。
- COUNTEREXAMPLE：提供候选反例。
- PROOF_CERTIFICATE：提供可检查的证明工件。
- KERNEL_CHECK_RESULT：提供检查器对证明工件的检查结果。
- MANUAL_REVIEW：提供人工审查记录。

证据类型不得互相替代。

### 9.2 Schema

文件：`evidence/proof-evidence.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/evidence/proof-evidence/1.0.0",
  "title": "ProofEvidence",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "evidence_id": {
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
    "evidence_type": {
      "type": "string",
      "enum": [
        "PROOF_CERTIFICATE",
        "PROOF_TERM",
        "KERNEL_CHECK_RESULT",
        "COUNTEREXAMPLE",
        "MODEL_INSTANCE",
        "EXECUTION_TRACE",
        "ENGINE_TRANSCRIPT",
        "TRANSLATION_ARTIFACT",
        "SEMANTIC_CHECK_RESULT",
        "REPRODUCTION_PACKAGE",
        "MANUAL_REVIEW",
        "CUSTOM"
      ]
    },
    "result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "attempt_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "artifact_media_type": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "artifact_uri": {
      "type": [
        "string",
        "null"
      ],
      "maxLength": 2048
    },
    "artifact_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "size_bytes": {
      "type": "integer",
      "minimum": 0
    },
    "producer": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "producer_type": {
          "type": "string",
          "enum": [
            "ENGINE",
            "ADAPTER",
            "CHECKER",
            "AGENT",
            "HUMAN",
            "SYSTEM"
          ]
        },
        "producer_id": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "producer_version": {
          "type": [
            "string",
            "null"
          ],
          "maxLength": 128
        }
      },
      "required": [
        "producer_type",
        "producer_id",
        "producer_version"
      ]
    },
    "created_at": {
      "type": "string",
      "format": "date-time"
    },
    "manifest_ref": {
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
    "evidence_id",
    "identity",
    "revision",
    "evidence_type",
    "result_ref",
    "attempt_ref",
    "artifact_media_type",
    "artifact_uri",
    "artifact_hash",
    "size_bytes",
    "producer",
    "created_at",
    "manifest_ref"
  ]
}
```

### 9.3 证据存储原则

证据可以存储于：

- 内容寻址对象存储。
- 本地受控文件系统。
- 受控数据库二进制存储。
- 外部证据仓库。

artifact_uri 必须由受控存储层解释和访问。

不得将未经授权的任意外部 URI 当作可信证据来源。

## 10. EvidenceManifest

### 10.1 定义

EvidenceManifest 是某次验证结果所引用证据集合的清单。

它用于建立：

- 证据完整性。
- 证据集合版本。
- 证据来源。
- 证据之间的关联。
- 证据集合的内容摘要。

### 10.2 Schema

文件：`evidence/evidence-manifest.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/evidence/evidence-manifest/1.0.0",
  "title": "EvidenceManifest",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "manifest_id": {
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
    "result_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "evidence_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "manifest_hash": {
      "$ref": "../common/content-hash.schema.json"
    },
    "canonicalization_profile": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "signature": {
      "oneOf": [
        {
          "type": "object",
          "additionalProperties": false,
          "properties": {
            "algorithm": {
              "type": "string",
              "minLength": 1,
              "maxLength": 128
            },
            "key_id": {
              "type": "string",
              "minLength": 1,
              "maxLength": 256
            },
            "value": {
              "type": "string",
              "minLength": 1
            },
            "signed_at": {
              "type": "string",
              "format": "date-time"
            }
          },
          "required": [
            "algorithm",
            "key_id",
            "value",
            "signed_at"
          ]
        },
        {
          "type": "null"
        }
      ]
    },
    "created_at": {
      "type": "string",
      "format": "date-time"
    }
  },
  "required": [
    "manifest_id",
    "identity",
    "revision",
    "result_ref",
    "evidence_refs",
    "manifest_hash",
    "canonicalization_profile",
    "signature",
    "created_at"
  ]
}
```

### 10.3 Manifest 规则

Manifest 哈希必须基于确定性规范化内容计算。

签名必须覆盖明确的 Manifest 字节表示或其摘要。

签名校验必须验证：

- 签名算法。
- 公钥或证书。
- 密钥有效期。
- 密钥撤销状态。
- 签名内容。
- 签名时间。
- 可信时间戳要求（如适用）。

仅存在 signature 字段不代表签名有效。

## 11. EvidenceValidation

### 11.1 定义

EvidenceValidation 表示一次针对证据或证据清单的独立检查。

它不等于逻辑证明结果。

### 11.2 ValidationStatus

```text
PENDING
VALID
INVALID
INCOMPLETE
UNSUPPORTED
ERROR
```

### 11.3 ValidationType

```text
HASH_INTEGRITY
SIGNATURE_VERIFICATION
SCHEMA_VALIDATION
PROOF_CERTIFICATE_CHECK
KERNEL_CHECK
COUNTEREXAMPLE_VALIDATION
TRANSLATION_VALIDATION
PROVENANCE_VALIDATION
REPRODUCIBILITY_CHECK
CUSTOM
```

### 11.4 Schema

文件：`evidence/evidence-validation.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/evidence/evidence-validation/1.0.0",
  "title": "EvidenceValidation",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "validation_id": {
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
    "evidence_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "validation_type": {
      "type": "string",
      "enum": [
        "HASH_INTEGRITY",
        "SIGNATURE_VERIFICATION",
        "SCHEMA_VALIDATION",
        "PROOF_CERTIFICATE_CHECK",
        "KERNEL_CHECK",
        "COUNTEREXAMPLE_VALIDATION",
        "TRANSLATION_VALIDATION",
        "PROVENANCE_VALIDATION",
        "REPRODUCIBILITY_CHECK",
        "CUSTOM"
      ]
    },
    "status": {
      "type": "string",
      "enum": [
        "PENDING",
        "VALID",
        "INVALID",
        "INCOMPLETE",
        "UNSUPPORTED",
        "ERROR"
      ]
    },
    "validator_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "validator_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "validation_policy_version": {
      "type": "string",
      "minLength": 1,
      "maxLength": 64
    },
    "validated_at": {
      "type": "string",
      "format": "date-time"
    },
    "diagnostics": {
      "type": "array",
      "items": {
        "type": "string",
        "maxLength": 5000
      }
    },
    "validation_report_hash": {
      "$ref": "../common/content-hash.schema.json"
    }
  },
  "required": [
    "validation_id",
    "identity",
    "revision",
    "evidence_ref",
    "validation_type",
    "status",
    "validator_id",
    "validator_version",
    "validation_policy_version",
    "validated_at",
    "diagnostics",
    "validation_report_hash"
  ]
}
```

### 11.5 校验约束

不同 ValidationType 必须执行不同的检查逻辑。

例如：

| 校验类型 | 检查目标 |
|---|---|
| HASH_INTEGRITY | 证据内容是否与摘要一致 |
| SIGNATURE_VERIFICATION | 数字签名是否有效 |
| SCHEMA_VALIDATION | 对象是否符合指定 Schema |
| PROOF_CERTIFICATE_CHECK | 证明工件是否符合检查器要求 |
| KERNEL_CHECK | 证明工件是否通过指定内核检查 |
| COUNTEREXAMPLE_VALIDATION | 反例是否满足模型语义 |
| TRANSLATION_VALIDATION | 语义转换是否符合可信要求 |
| PROVENANCE_VALIDATION | 证据来源链是否完整 |
| REPRODUCIBILITY_CHECK | 是否能够按要求复现 |

不同校验结果不能简单合并成一个 VALID 就代表所有维度都有效。

## 12. 结果与证据关联规则

### 12.1 允许的逻辑结果

| 逻辑结果 | 证据要求 |
|---|---|
| PROVED | 必须满足对应证明策略规定的证据要求 |
| DISPROVED | 必须具有有效反例或等价反驳依据 |
| SATISFIABLE | 应具有满足模型或模型实例证据 |
| UNSATISFIABLE | 应具有对应查询的求解依据 |
| UNKNOWN | 必须记录不确定性原因 |
| BOUNDED_PASS | 必须记录验证边界 |
| NOT_APPLICABLE | 必须记录不适用理由 |
| UNSUPPORTED | 必须记录能力缺失 |
| ERROR | 必须记录错误来源 |

### 12.2 PROVED 的最低判定条件

对于基于反例搜索的证明：

\[
\Gamma\models P
\]

可转换为：

\[
\Gamma\land\neg P
\]

当且仅当以下条件全部满足，才允许根据 UNSAT 形成 PROVED：

1. 查询语义为 IMPLICATION_COUNTEREXAMPLE。
2. 原始查询与规范化查询一致。
3. 语义转换达到要求的可靠等级。
4. 假设和公理已按策略解决。
5. 查询完整性满足目标要求。
6. 适用基线与验证目标一致。
7. 结果语义映射规则有效。
8. 证明策略要求的证据已完成检查。
9. 没有未解决的关键冲突。

如果证明策略要求独立证明工件检查，而引擎未提供符合要求的工件，则不能仅凭 UNSAT 产生满足该策略的 PROVED 结论。

### 12.3 DISPROVED 的最低判定条件

必须：

1. 存在具体反例。
2. 反例对应当前 FormalProperty 和 ProofObligation。
3. 反例满足模型语义。
4. 反例确实违反目标性质。
5. 反例未被无效假设或错误转换制造。
6. 反例所依据的基线仍然适用。

### 12.4 结果冲突

多个引擎结果不一致时：

- 不得使用多数投票确定证明结论。
- 必须保留各引擎独立结果。
- 必须检查查询、假设、语义和范围是否一致。
- 未解决冲突时，结果应为 UNKNOWN 或 ERROR，并记录冲突。
- 只有在策略允许且具备充分依据时，才可选择某个结果作为最终结论。

## 13. 端到端结果示例

目标：

\[
P \equiv balance\geq 0
\]

执行查询：

\[
Init(s)\land balance(s)<0
\]

求解器返回 UNSAT。

结果链：

```text
ATTEMPT-001
    |
    v
RAW-RESULT-001
    |
    v
NORMALIZED-RESULT-001
    |
    | status = UNSAT
    | query_semantics = IMPLICATION_COUNTEREXAMPLE
    v
SEMANTIC-MAPPING-001
    |
    | translation_validated = true
    | assumptions_resolved = true
    | completeness = COMPLETE
    v
VERIFICATION-RESULT-001
    |
    | logical_result = PROVED
    v
PROOF-EVIDENCE-001
    |
    v
EVIDENCE-VALIDATION-001
```

这只是结果契约的示例。只有实际执行、语义检查和证据校验均完成，才能形成真实结论。

## 14. 自动化验收

### 14.1 Schema 验收

| 编号 | 验收标准 |
|---|---|
| AC-001 | 所有 Schema 符合 Draft 2020-12 |
| AC-002 | 所有 `$id` 唯一 |
| AC-003 | 所有 `$ref` 可解析 |
| AC-004 | 所有公共引用符合 IMPL-002 |
| AC-005 | 所有对象必填字段完整 |
| AC-006 | 未知字段策略一致 |
| AC-007 | 正向与负向样例均通过测试 |

### 14.2 语义验收

| 编号 | 验收标准 |
|---|---|
| AC-008 | RawEngineResult 保留原始输出 |
| AC-009 | 原始输出摘要可以独立重算 |
| AC-010 | NormalizedResult 记录规范化器版本 |
| AC-011 | SAT/UNSAT 必须绑定 QuerySemantics |
| AC-012 | ResultSemanticMapping 必须版本化 |
| AC-013 | 不允许无条件 SAT/UNSAT 映射为 PROVED |
| AC-014 | BOUNDED_PASS 不得升级为无界 PROVED |
| AC-015 | TIMEOUT 不得映射为 DISPROVED |
| AC-016 | 反例必须通过语义校验 |
| AC-017 | 证据校验与逻辑结论独立 |
| AC-018 | VerificationResult 不可覆盖 |
| AC-019 | 结果必须追溯到 Attempt 和 Task |
| AC-020 | 多引擎冲突必须保留完整记录 |

### 14.3 可信性验收

| 编号 | 验收标准 |
|---|---|
| AC-021 | Manifest 哈希能够重算 |
| AC-022 | 签名可以独立验证 |
| AC-023 | 证据校验结果绑定 Validator 版本 |
| AC-024 | 证明工件校验能够追溯到指定检查器 |
| AC-025 | 反例校验能够追溯到指定模型版本 |
| AC-026 | 证据来源链完整 |
| AC-027 | 证据失效能够触发关联结果重评估 |
| AC-028 | 不允许通过 Agent 操作直接提升证据有效性 |

## 15. 冻结决策

| 决策编号 | 决策内容 |
|---|---|
| FV-IMPL-004-ADR-001 | 原始引擎输出必须独立保存 |
| FV-IMPL-004-ADR-002 | 引擎结果必须经过规范化 |
| FV-IMPL-004-ADR-003 | 逻辑结果必须通过显式语义映射产生 |
| FV-IMPL-004-ADR-004 | QuerySemantics 是 SAT/UNSAT 解释的必要条件 |
| FV-IMPL-004-ADR-005 | VerificationResult 是不可变领域记录 |
| FV-IMPL-004-ADR-006 | Counterexample 是独立证据对象 |
| FV-IMPL-004-ADR-007 | ProofEvidence 与 VerificationResult 分离 |
| FV-IMPL-004-ADR-008 | EvidenceManifest 统一管理证据集合 |
| FV-IMPL-004-ADR-009 | EvidenceValidation 独立于逻辑证明结果 |
| FV-IMPL-004-ADR-010 | 多引擎结果冲突禁止多数投票 |
| FV-IMPL-004-ADR-011 | 证明结果必须绑定固定版本模型和基线 |
| FV-IMPL-004-ADR-012 | 证据和结果均必须保留来源追溯 |

## 16. 实施注意事项

本规范定义的是数据结构和语义约束，以下能力仍需独立实现：

1. 引擎原始输出捕获。
2. 各引擎规范化器。
3. ResultSemanticMapping 执行器。
4. 反例语义检查器。
5. 证明工件检查器。
6. Manifest 规范化和哈希计算器。
7. 数字签名和密钥管理。
8. 证据来源验证器。
9. 结果冲突检测器。
10. 结果失效与重评估机制。

### 16.1 Schema 的技术边界

JSON Schema 可以验证：

- 字段结构。
- 字段类型。
- 枚举。
- 必填项。
- 字符串和数值范围。
- 部分条件组合。

JSON Schema 不能证明：

- 哈希值确实对应实际文件内容。
- 数字签名真实有效。
- 证明工件在数学上正确。
- 反例真实违反目标性质。
- SAT/UNSAT 结果与业务语义一致。
- 证据来源链真实可信。

这些必须由独立执行组件完成。

## 17. 下一阶段

下一份规范：

**MLT-FV-CORE-IMPL-005《结果聚合与核心契约注册规范》**

重点定义：

- ProofObligation 结果聚合。
- FormalProperty 结果聚合。
- 多义务分解完整性判定。
- 多引擎结果冲突处理。
- Evidence 与 Trust 条件的聚合边界。
- AggregationPolicy。
- AggregationDecision。
- Contract Registry 完整注册与依赖校验。

完成 IMPL-005 后，核心机器契约的第一阶段范围将形成闭环：

```text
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
VerificationResult
      |
      v
ProofEvidence
      |
      v
Result Aggregation
```

**阶段完成标准：** 不仅能够描述验证对象，还必须能够通过机器契约表达执行过程、结果语义、证据来源和聚合决策。通过 Schema 测试只表示契约结构符合要求，不表示形式化验证能力已经通过实际数学正确性验证。