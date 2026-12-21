# MLT-FV-CORE-IMPL-002：公共契约与 FormalProperty Schema 规范

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-IMPL-002 |
| 文档名称 | 公共契约与 FormalProperty Schema 规范 |
| 英文名称 | Common Contracts and FormalProperty Schema Specification |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置文档 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-IMPL-001 |

---

## 1. 目标与范围

本规范定义形式化验证契约体系的第一批机器可读结构：

1. ObjectIdentity。
2. ContentHash。
3. ObjectVersion。
4. ObjectReference。
5. FormalProperty。
6. FormalProperty 关联对象引用规则。
7. Schema Registry 注册要求。
8. Schema 自动化验收要求。

本规范采用 JSON Schema Draft 2020-12。

### 1.1 设计原则

- 公共类型必须具有唯一的语义定义。
- 对象身份与对象版本分离。
- 对象引用默认绑定明确修订版本。
- 核心字段采用稳定命名。
- 未知字段默认拒绝，扩展字段必须进入明确命名空间。
- Schema 负责结构约束，跨对象业务规则由独立校验器执行。
- Schema 本身必须版本化，并能追溯至来源规范。

### 1.2 统一命名空间

逻辑命名空间：

`https://schemas.modlattice.dev/formal-verification/`

Schema 版本采用独立的 `$id`。

实际发布域名可在基础设施部署阶段调整，但已发布 Schema 的 `$id` 必须保持稳定，不能随部署环境变化。

## 2. 公共契约目录

```text
contracts/
└── formal-verification/
    ├── registry.yaml
    ├── common/
    │   ├── object-identity.schema.json
    │   ├── content-hash.schema.json
    │   ├── object-version.schema.json
    │   ├── object-reference.schema.json
    │   └── timestamps.schema.json
    └── property/
        └── formal-property.schema.json
```

## 3. ObjectIdentity Schema

### 3.1 语义定义

ObjectIdentity 用于标识 Modlattice 内部的领域对象。

身份由以下字段组成：

| 字段 | 类型 | 含义 |
|---|---|---|
| tenant_id | string | 租户标识 |
| project_id | string | 项目标识 |
| object_type | string | 对象类型 |
| object_id | string | 对象标识 |

身份约束：

\[
Identity=\langle tenant,project,type,id\rangle
\]

同一身份空间中，不允许存在重复对象身份。

### 3.2 Schema

文件：`common/object-identity.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/common/object-identity/1.0.0",
  "title": "ObjectIdentity",
  "description": "Stable identity of a Modlattice domain object.",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "tenant_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "project_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "object_type": {
      "type": "string",
      "pattern": "^[A-Z][A-Za-z0-9]*$"
    },
    "object_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    }
  },
  "required": [
    "tenant_id",
    "project_id",
    "object_type",
    "object_id"
  ]
}
```

### 3.3 业务约束

Schema 不能独立完成以下校验：

- `object_type` 是否已经注册。
- 对象是否属于指定租户。
- 对象是否属于指定项目。
- 对象 ID 是否唯一。
- 引用对象是否真实存在。

以上由 Object Registry 和 Reference Validator 负责。

## 4. ContentHash Schema

### 4.1 语义定义

ContentHash 用于标识对象内容的摘要。

哈希必须显式声明算法，禁止只存储没有算法信息的哈希字符串。

### 4.2 Schema

文件：`common/content-hash.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/common/content-hash/1.0.0",
  "title": "ContentHash",
  "description": "Cryptographic digest of canonicalized content.",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "algorithm": {
      "type": "string",
      "enum": [
        "SHA-256",
        "SHA-384",
        "SHA-512"
      ]
    },
    "value": {
      "type": "string",
      "pattern": "^[a-f0-9]+$"
    }
  },
  "required": [
    "algorithm",
    "value"
  ],
  "allOf": [
    {
      "if": {
        "properties": {
          "algorithm": {
            "const": "SHA-256"
          }
        }
      },
      "then": {
        "properties": {
          "value": {
            "minLength": 64,
            "maxLength": 64
          }
        }
      }
    },
    {
      "if": {
        "properties": {
          "algorithm": {
            "const": "SHA-384"
          }
        }
      },
      "then": {
        "properties": {
          "value": {
            "minLength": 96,
            "maxLength": 96
          }
        }
      }
    },
    {
      "if": {
        "properties": {
          "algorithm": {
            "const": "SHA-512"
          }
        }
      },
      "then": {
        "properties": {
          "value": {
            "minLength": 128,
            "maxLength": 128
          }
        }
      }
    }
  ]
}
```

### 4.3 哈希计算规则

哈希计算必须使用规范化后的内容。

建议流程：

```text
Domain Object
    ↓
Canonical Serialization
    ↓
UTF-8 Encoding
    ↓
Cryptographic Hash
    ↓
ContentHash
```

禁止直接对不稳定的 JSON 文本计算内容哈希。

规范化规则至少包括：

- 对象键排序。
- 明确字符串编码。
- 明确数字序列化规则。
- 明确空值处理。
- 明确数组顺序语义。
- 排除非内容性运行时字段。

对于不同对象类型，应明确各自参与哈希的字段集合。

## 5. ObjectVersion Schema

### 5.1 语义定义

ObjectVersion 描述对象的某次不可变修订。

必须区分：

- object_id：对象身份。
- revision_id：修订身份。
- version_number：对象内部版本序号。
- contract_version：契约定义版本。

四者不得混用。

### 5.2 Schema

文件：`common/object-version.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/common/object-version/1.0.0",
  "title": "ObjectVersion",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "revision_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    },
    "version_number": {
      "type": "integer",
      "minimum": 1
    },
    "content_hash": {
      "$ref": "content-hash.schema.json"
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
    "parent_revision_id": {
      "type": [
        "string",
        "null"
      ],
      "maxLength": 128
    }
  },
  "required": [
    "revision_id",
    "version_number",
    "content_hash",
    "created_at",
    "created_by",
    "parent_revision_id"
  ]
}
```

### 5.3 版本约束

1. 同一对象的 `version_number` 必须单调递增。
2. 同一对象不能存在两个不同修订占用同一版本号。
3. 第一版对象的 `parent_revision_id` 必须为 null。
4. 后续修订必须引用已存在的父修订。
5. 父修订必须属于同一个对象。
6. 已发布修订不能原地覆盖。
7. 对象版本变化必须创建新 revision。

上述跨记录约束由 Version Manager 负责。

## 6. ObjectReference Schema

### 6.1 语义定义

ObjectReference 表示对一个领域对象及其特定修订的引用。

默认采用固定修订引用，避免同一验证结果因对象最新版本变化而产生隐式语义变化。

### 6.2 Schema

文件：`common/object-reference.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/common/object-reference/1.0.0",
  "title": "ObjectReference",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "identity": {
      "$ref": "object-identity.schema.json"
    },
    "revision_id": {
      "type": "string",
      "minLength": 1,
      "maxLength": 128
    }
  },
  "required": [
    "identity",
    "revision_id"
  ]
}
```

### 6.3 引用策略

定义两种引用语义：

| 类型 | 含义 | 使用场景 |
|---|---|---|
| PINNED_REFERENCE | 固定修订引用 | 验证结果、证明义务、证据、基线 |
| LATEST_REFERENCE | 最新版本引用 | 交互式查询和非确定性实时浏览 |

本 Schema 只实现 PINNED_REFERENCE。

LATEST_REFERENCE 如有需要，必须使用独立的引用结构，不能通过省略 `revision_id` 隐式表示。

## 7. 时间契约

### 7.1 时间格式

统一采用 RFC 3339 兼容的 ISO 8601 时间表达。

示例：

```text
2026-12-20T10:00:00Z
2026-12-20T18:00:00+08:00
```

系统内部应转换为统一时间基准进行比较和排序。

### 7.2 时间字段约束

- 创建时间不可因对象更新而改变。
- 修改时间仅适用于可变对象。
- 事件发生时间与记录时间分开保存。
- 验证执行开始和结束时间不能混用创建时间。
- 时间顺序的跨字段校验由业务校验器完成。

## 8. FormalProperty Schema

### 8.1 对象定义

FormalProperty 是 Modlattice 形式化验证体系中的形式化属性对象。

它描述需要验证的形式化命题及其上下文。

核心结构：

\[
FP=\langle I,V,N,T,S,F,L,C,A,D,R\rangle
\]

其中：

| 符号 | 属性 | 含义 |
|---|---|---|
| I | identity | 对象身份 |
| V | revision | 对象版本 |
| N | name | 属性名称 |
| T | property_type | 属性类型 |
| S | scope | 适用范围 |
| F | formalization_level | 形式化程度 |
| L | logic | 逻辑体系 |
| C | definition | 形式化定义 |
| A | assumptions | 假设集合 |
| D | dependencies | 依赖属性 |
| R | references | 关联对象 |

### 8.2 PropertyType

正式枚举：

```text
AXIOM
ASSUMPTION
DEFINITION
LEMMA
THEOREM
COROLLARY

STRUCTURAL
TYPE
CARDINALITY
REFERENTIAL
CONSISTENCY
COMPLETENESS

INVARIANT
PRECONDITION
POSTCONDITION
SAFETY
LIVENESS
TERMINATION

REFINEMENT
TRANSFORMATION
CONFORMANCE
GENERATION
RUNTIME
```

属性类型必须与 MLT-FV-003 保持一致。

注意：以上类型同时涵盖逻辑角色、结构性质、行为性质和工程性质。实现时必须保留其分类体系，不能把所有类型都当作同一层次的互斥概念。正式机器契约应采用分类字段表达，避免依赖单一枚举承载多维分类。

### 8.3 Scope

```text
ELEMENT
MODEL
BASELINE
MODEL_SET
TRANSFORMATION
PROJECT
RUNTIME
ENVIRONMENT
```

### 8.4 FormalizationLevel

```text
MACHINE_CHECKABLE
PARTIALLY_FORMALIZED
MANUALLY_REVIEWED
UNSUPPORTED
```

### 8.5 Logic

建议第一版支持：

```text
PROPOSITIONAL
FIRST_ORDER
LINEAR_INTEGER_ARITHMETIC
NONLINEAR_ARITHMETIC
TEMPORAL_LTL
TEMPORAL_CTL
TLA_PLUS
CUSTOM
```

逻辑体系标识不代表引擎已经支持该逻辑。

自定义逻辑必须提供稳定的逻辑定义引用。

### 8.6 Schema

文件：`property/formal-property.schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://schemas.modlattice.dev/formal-verification/property/formal-property/1.0.0",
  "title": "FormalProperty",
  "description": "Formal property definition used by the Modlattice verification system.",
  "type": "object",
  "additionalProperties": false,
  "properties": {
    "property_id": {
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
    "name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 256
    },
    "description": {
      "type": "string",
      "maxLength": 10000
    },
    "property_type": {
      "type": "string",
      "enum": [
        "AXIOM",
        "ASSUMPTION",
        "DEFINITION",
        "LEMMA",
        "THEOREM",
        "COROLLARY",
        "STRUCTURAL",
        "TYPE",
        "CARDINALITY",
        "REFERENTIAL",
        "CONSISTENCY",
        "COMPLETENESS",
        "INVARIANT",
        "PRECONDITION",
        "POSTCONDITION",
        "SAFETY",
        "LIVENESS",
        "TERMINATION",
        "REFINEMENT",
        "TRANSFORMATION",
        "CONFORMANCE",
        "GENERATION",
        "RUNTIME"
      ]
    },
    "scope": {
      "type": "string",
      "enum": [
        "ELEMENT",
        "MODEL",
        "BASELINE",
        "MODEL_SET",
        "TRANSFORMATION",
        "PROJECT",
        "RUNTIME",
        "ENVIRONMENT"
      ]
    },
    "formalization_level": {
      "type": "string",
      "enum": [
        "MACHINE_CHECKABLE",
        "PARTIALLY_FORMALIZED",
        "MANUALLY_REVIEWED",
        "UNSUPPORTED"
      ]
    },
    "logic": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "logic_type": {
          "type": "string",
          "enum": [
            "PROPOSITIONAL",
            "FIRST_ORDER",
            "LINEAR_INTEGER_ARITHMETIC",
            "NONLINEAR_ARITHMETIC",
            "TEMPORAL_LTL",
            "TEMPORAL_CTL",
            "TLA_PLUS",
            "CUSTOM"
          ]
        },
        "logic_definition_ref": {
          "$ref": "../common/object-reference.schema.json"
        }
      },
      "required": [
        "logic_type"
      ]
    },
    "definition": {
      "type": "string",
      "minLength": 1,
      "maxLength": 50000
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
    "model_refs": {
      "type": "array",
      "items": {
        "$ref": "../common/object-reference.schema.json"
      },
      "uniqueItems": true
    },
    "semantic_context_ref": {
      "$ref": "../common/object-reference.schema.json"
    },
    "status": {
      "type": "string",
      "enum": [
        "DRAFT",
        "TYPE_CHECKED",
        "READY",
        "IN_VERIFICATION",
        "PROVED",
        "DISPROVED",
        "UNKNOWN",
        "UNSUPPORTED",
        "INVALIDATED",
        "ERROR"
      ]
    },
    "extensions": {
      "type": "object"
    }
  },
  "required": [
    "property_id",
    "identity",
    "revision",
    "name",
    "property_type",
    "scope",
    "formalization_level",
    "logic",
    "definition",
    "assumptions",
    "dependencies",
    "model_refs",
    "semantic_context_ref",
    "status"
  ]
}
```

### 8.7 属性分类修正要求

由于 MLT-FV-003 的 PropertyType 同时包含多个分类维度，正式实现时必须引入 `property_category`，避免将不同维度的分类混为一个互斥枚举。

建议结构：

```json
{
  "property_category": {
    "role": "THEOREM",
    "domain": "BEHAVIORAL",
    "kind": "INVARIANT"
  }
}
```

建议分类：

**role**

```text
AXIOM
ASSUMPTION
DEFINITION
LEMMA
THEOREM
COROLLARY
```

**domain**

```text
STRUCTURAL
TYPE
CONSISTENCY
BEHAVIORAL
REFINEMENT
TRANSFORMATION
ENGINEERING
RUNTIME
```

**kind**

```text
INVARIANT
PRECONDITION
POSTCONDITION
SAFETY
LIVENESS
TERMINATION
CARDINALITY
REFERENTIAL
COMPLETENESS
CONFORMANCE
GENERATION
```

该分类是对现有属性类型体系的结构化表达，不应直接删除 MLT-FV-003 中的原始分类。

正式发布前，必须通过分类映射表确定旧类型到新分类的兼容关系。

## 9. Schema 与业务校验边界

以下约束不能仅依赖 JSON Schema：

| 编号 | 业务约束 | 校验模块 |
|---|---|---|
| BR-001 | property_id 与 identity.object_id 一致 | Object Validator |
| BR-002 | identity.object_type 必须是 FormalProperty | Object Validator |
| BR-003 | revision 对应的对象必须存在 | Version Manager |
| BR-004 | revision_id 必须属于当前对象 | Version Manager |
| BR-005 | semantic_context_ref 必须有效 | Reference Validator |
| BR-006 | dependencies 不得形成非法循环 | Dependency Validator |
| BR-007 | assumptions 必须属于允许引用的对象类型 | Reference Validator |
| BR-008 | PROVED 必须有适用的有效验证结果 | Result Validator |
| BR-009 | DISPROVED 必须有关联反例证据 | Result Validator |
| BR-010 | READY 必须满足属性验证前置条件 | Property Lifecycle Validator |
| BR-011 | INVALIDATED 必须具有失效依据 | Lifecycle Validator |
| BR-012 | 逻辑类型必须与定义语法兼容 | Semantic Validator |

Schema 校验通过仅代表对象结构合法，不代表对象的领域语义完整或正确。

## 10. Schema Registry

### 10.1 注册文件

文件：`registry.yaml`

```yaml
registry:
  name: modlattice-formal-verification
  version: 1.0.0
  schema_dialect: https://json-schema.org/draft/2020-12/schema

namespaces:
  common:
    - id: common/object-identity/1.0.0
      file: common/object-identity.schema.json
    - id: common/content-hash/1.0.0
      file: common/content-hash.schema.json
    - id: common/object-version/1.0.0
      file: common/object-version.schema.json
    - id: common/object-reference/1.0.0
      file: common/object-reference.schema.json

  property:
    - id: property/formal-property/1.0.0
      file: property/formal-property.schema.json

source_specs:
  - MLT-FV-CORE-001
  - MLT-FV-CORE-002
  - MLT-FV-003
```

### 10.2 注册约束

1. 每个 Schema 必须有唯一 `$id`。
2. 每个 Schema 必须注册文件位置。
3. 每个 Schema 必须登记来源规范。
4. 引用依赖必须能够解析。
5. 已发布版本不得静默修改。
6. 破坏性变化必须创建新版本。
7. Registry 必须能够检测重复 ID。

## 11. 自动化验收

### 11.1 正向测试

必须验证：

- 合法 ObjectIdentity。
- 合法 ContentHash。
- 合法 ObjectVersion。
- 合法 ObjectReference。
- 合法 FormalProperty。
- 合法嵌套引用。
- 合法扩展命名空间。

### 11.2 负向测试

必须验证：

- 缺失 tenant_id。
- 缺失 project_id。
- 非法 object_type。
- 非法哈希长度。
- 非法哈希字符。
- version_number 小于 1。
- revision_id 缺失。
- 缺失固定引用 revision_id。
- 非法 property_type。
- 非法 scope。
- 非法 formalization_level。
- 空 definition。
- 缺少 semantic_context_ref。
- 未声明的核心字段。

### 11.3 跨字段测试

必须验证：

- property_id 与 identity.object_id 不一致。
- identity.object_type 不是 FormalProperty。
- revision 引用不属于当前对象。
- semantic_context_ref 指向不存在的对象。
- dependencies 存在循环。
- PROVED 状态缺少有效结果。
- DISPROVED 状态缺少有效反例。

### 11.4 发布验收标准

| 编号 | 验收标准 |
|---|---|
| AC-001 | 所有 Schema 符合 Draft 2020-12 |
| AC-002 | 所有 `$id` 唯一 |
| AC-003 | 所有 `$ref` 可以解析 |
| AC-004 | 公共类型没有重复定义 |
| AC-005 | 所有核心字段具有明确类型 |
| AC-006 | 未知字段策略统一 |
| AC-007 | FormalProperty 通过正向测试 |
| AC-008 | FormalProperty 通过负向测试 |
| AC-009 | 跨字段约束有独立测试 |
| AC-010 | 所有 Schema 可追溯来源规范 |
| AC-011 | Schema 版本变更可以被检测 |
| AC-012 | Schema 校验与业务校验明确分离 |

## 12. 冻结决策

| 决策编号 | 决策内容 |
|---|---|
| FV-IMPL-002-ADR-001 | 采用 ObjectIdentity 统一对象身份 |
| FV-IMPL-002-ADR-002 | ObjectVersion 作为不可变修订记录 |
| FV-IMPL-002-ADR-003 | 默认使用固定修订引用 |
| FV-IMPL-002-ADR-004 | ContentHash 必须声明算法 |
| FV-IMPL-002-ADR-005 | Schema 采用 JSON Schema Draft 2020-12 |
| FV-IMPL-002-ADR-006 | 核心对象默认拒绝未声明字段 |
| FV-IMPL-002-ADR-007 | FormalProperty 独立维护属性状态 |
| FV-IMPL-002-ADR-008 | 属性分类采用多维结构化表达 |
| FV-IMPL-002-ADR-009 | 跨对象约束由业务校验器负责 |
| FV-IMPL-002-ADR-010 | Schema Registry 统一管理契约版本 |

## 13. 后续实施

下一项机器契约工作：

**MLT-FV-CORE-IMPL-003《ProofObligation 与验证执行对象 Schema 规范》**

计划定义：

- ProofObligation。
- ObligationDependency。
- ObligationDecomposition。
- VerificationTask。
- VerificationAttempt。
- VerificationEngineReference。
- 执行配置和资源约束。

完成后，再进入 VerificationResult、ResultAggregation 和 ProofEvidence Schema。

本规范的交付目标是建立公共类型和 FormalProperty 的机器契约基线，不代表完整形式化验证运行时已经实现。