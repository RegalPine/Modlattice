# MLT-FV-CORE-IMPL-001：形式化验证核心契约工程化实施方案

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-IMPL-001 |
| 文档名称 | 形式化验证核心契约工程化实施方案 |
| 英文名称 | Formal Verification Core Contract Engineering Implementation Plan |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置文档 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-REVIEW-002 |

---

## 1. 实施目标

将形式化验证核心规范转化为可被程序读取、校验、执行和测试的工程资产。

本阶段需要交付：

1. 核心契约工程目录。
2. 公共数据类型定义。
3. 核心对象 JSON Schema。
4. 状态机定义和执行器。
5. 结果语义映射规则。
6. 证明义务聚合规则。
7. 契约校验工具。
8. 自动化一致性测试。
9. 规范到契约的双向追溯机制。
10. 最小可运行示例。

本阶段的核心验收目标：

**给定一组符合规范的模型、属性、证明义务和引擎结果，系统能够校验对象结构、执行合法状态转换、解释原始验证结果、生成聚合结论，并输出完整的可追溯记录。**

## 2. 实施边界

### 2.1 本阶段必须实现

| 模块 | 实施范围 |
|---|---|
| Contract Registry | 契约注册和版本管理 |
| Common Types | 身份、版本、引用、时间、哈希 |
| Object Schemas | 核心对象结构校验 |
| State Machine | 状态定义、转换、Guard |
| Result Mapping | 原始结果语义映射 |
| Result Aggregation | 证明义务结果聚合 |
| Contract Validator | 结构和引用校验 |
| Consistency Tests | 跨规范一致性测试 |
| Audit Events | 状态变化和决策记录 |

### 2.2 本阶段暂不实现

- 完整形式化语义解释器。
- Z3、Alloy、TLA+、Lean 等引擎的完整适配。
- 完整证明工件检查器。
- 复杂分布式任务调度。
- 完整验证生命周期 UI。
- 生产级证据签名基础设施。
- 完整覆盖率和充分性分析算法。

这些能力应在核心契约通过验收后逐步接入。

## 3. 总体工程架构

```mermaid
flowchart TB
    A["Formal Verification Specifications"]
    B["Contract Registry"]
    C["Schema Validator"]
    D["State Machine Engine"]
    E["Result Semantic Engine"]
    F["Aggregation Engine"]
    G["Reference Validator"]
    H["Audit Event Manager"]
    I["Contract Test Suite"]

    A --> B
    B --> C
    B --> D
    B --> E
    B --> F
    C --> G
    D --> H
    E --> H
    F --> H
    C --> I
    D --> I
    E --> I
    F --> I
```

### 3.1 模块职责

**Contract Registry**

- 加载契约文件。
- 解析契约版本。
- 检查依赖关系。
- 提供契约查询接口。
- 管理兼容性策略。

**Schema Validator**

- 校验 JSON 结构。
- 校验类型和枚举。
- 校验必填字段。
- 校验条件约束。

**State Machine Engine**

- 加载状态机定义。
- 校验转换合法性。
- 执行 Guard。
- 检查权限。
- 检查对象版本。
- 产生状态变化记录。

**Result Semantic Engine**

- 接收原始引擎结果。
- 解释查询语义。
- 执行结果映射。
- 校验证据要求。
- 生成统一 VerificationResult。

**Aggregation Engine**

- 加载聚合策略。
- 解析证明义务依赖。
- 计算子义务结果。
- 检查结果冲突。
- 输出聚合决策轨迹。

**Audit Event Manager**

- 记录状态变化。
- 记录规则执行。
- 记录结果归一化。
- 记录聚合决策。
- 提供事件追溯。

## 4. 工程目录结构

建议独立建立核心契约模块：

```text
modlattice-formal-verification/
├── README.md
├── VERSION
├── LICENSE
│
├── specifications/
│   ├── MLT-FV-CORE-001.md
│   ├── MLT-FV-CORE-002.md
│   └── MLT-FV-CORE-REVIEW-002.md
│
├── contracts/
│   ├── registry.yaml
│   ├── common/
│   │   ├── identity.schema.json
│   │   ├── version.schema.json
│   │   ├── reference.schema.json
│   │   └── hash.schema.json
│   │
│   ├── model/
│   │   ├── project.schema.json
│   │   ├── model-set.schema.json
│   │   └── model.schema.json
│   │
│   ├── semantic/
│   │   ├── semantic-definition.schema.json
│   │   └── semantic-context.schema.json
│   │
│   ├── property/
│   │   └── formal-property.schema.json
│   │
│   ├── obligation/
│   │   └── proof-obligation.schema.json
│   │
│   ├── execution/
│   │   ├── verification-task.schema.json
│   │   └── verification-attempt.schema.json
│   │
│   ├── result/
│   │   ├── verification-result.schema.json
│   │   └── aggregation-result.schema.json
│   │
│   ├── evidence/
│   │   └── proof-evidence.schema.json
│   │
│   └── governance/
│       ├── baseline.schema.json
│       ├── coverage.schema.json
│       └── adequacy.schema.json
│
├── state-machines/
│   ├── formal-property.yaml
│   ├── proof-obligation.yaml
│   ├── verification-task.yaml
│   ├── verification-attempt.yaml
│   └── proof-evidence.yaml
│
├── rules/
│   ├── result-mapping/
│   │   ├── implication.yaml
│   │   ├── satisfiability.yaml
│   │   └── bounded-verification.yaml
│   └── aggregation/
│       ├── obligation.yaml
│       └── property.yaml
│
├── src/
│   ├── registry/
│   ├── schema/
│   ├── state_machine/
│   ├── result/
│   ├── aggregation/
│   ├── reference/
│   └── audit/
│
├── tests/
│   ├── schema/
│   ├── state_machine/
│   ├── result_mapping/
│   ├── aggregation/
│   ├── consistency/
│   └── fixtures/
│
└── examples/
    ├── simple-model/
    ├── property-proof/
    └── counterexample/
```

该结构是逻辑模块划分，不要求每个目录都独立构建为一个软件包。

## 5. 技术选型原则

本阶段优先选择成熟、稳定、跨平台的契约技术。

| 领域 | 技术要求 | 选型原则 |
|---|---|---|
| 结构契约 | JSON Schema 2020-12 | 标准化、工具生态成熟 |
| 状态机配置 | YAML | 易于阅读和审查 |
| 规则配置 | YAML/JSON | 可版本化、可测试 |
| 契约序列化 | JSON | 便于跨语言交换 |
| 测试 | 自动化测试框架 | 支持数据驱动和负向测试 |
| 哈希 | SHA-256 或更强算法 | 明确算法标识 |
| 时间 | ISO 8601 | 统一时区语义 |
| 文档 | Markdown | 与规范体系保持一致 |

具体实现语言、运行时和持久化产品暂不冻结。

如果后续需要在 Rust、Java 或其他语言中实现，只要遵守同一套机器契约，均可保持协议兼容。

## 6. 第一阶段：公共契约实现

### 6.1 Identity

```json
{
  "tenant_id": "tenant-001",
  "project_id": "project-001",
  "object_type": "FormalProperty",
  "object_id": "fp-001"
}
```

约束：

- `tenant_id` 用于租户隔离。
- `project_id` 用于项目边界。
- `object_type` 必须注册。
- `object_id` 在所属身份空间内唯一。

### 6.2 ObjectVersion

```json
{
  "object_id": "fp-001",
  "revision_id": "rev-001",
  "version_number": 1,
  "content_hash": {
    "algorithm": "SHA-256",
    "value": "example-hash"
  },
  "created_at": "2026-12-20T10:00:00Z",
  "created_by": "user-001",
  "parent_revision_id": null
}
```

约束：

1. 对象版本递增。
2. 修订记录不可覆盖。
3. 内容哈希必须基于规范化序列化内容计算。
4. 父修订必须属于同一对象。
5. 对象版本和契约版本不得混用。

### 6.3 ObjectReference

```json
{
  "object_type": "FormalProperty",
  "object_id": "fp-001",
  "revision_id": "rev-001"
}
```

引用应尽可能绑定明确修订版本。

仅使用对象 ID 的引用必须明确表示引用当前版本还是动态版本。

## 7. 第二阶段：核心对象 Schema

优先实现以下七类对象：

1. FormalProperty
2. ProofObligation
3. VerificationTask
4. VerificationAttempt
5. VerificationResult
6. ProofEvidence
7. Baseline

每个 Schema 必须满足：

- 使用统一公共类型。
- 具有明确的 `$id`。
- 具有版本信息。
- 明确 required 字段。
- 限制未知字段的策略。
- 明确引用字段。
- 提供合法和非法测试样例。

建议采用严格校验策略，防止未知字段被静默接受。

对于扩展能力，应通过明确的 `extensions` 命名空间承载，避免随意增加核心字段。

### 7.1 FormalProperty 最小结构

```json
{
  "property_id": "fp-001",
  "identity": {
    "tenant_id": "tenant-001",
    "project_id": "project-001",
    "object_type": "FormalProperty",
    "object_id": "fp-001"
  },
  "revision": {
    "revision_id": "rev-001",
    "version_number": 1
  },
  "name": "Account balance invariant",
  "property_type": "INVARIANT",
  "scope": "MODEL",
  "formalization_level": "MACHINE_CHECKABLE",
  "definition": "balance >= 0",
  "status": "READY",
  "semantic_context_ref": {
    "object_type": "SemanticContext",
    "object_id": "sc-001",
    "revision_id": "rev-001"
  }
}
```

正式 Schema 应补齐属性分类、假设、依赖和适用基线等字段。

## 8. 第三阶段：状态机执行器

### 8.1 最小接口

```text
StateMachineEngine
  loadDefinition(machineId, version)
  getCurrentState(objectRef)
  validateTransition(request)
  evaluateGuards(request)
  checkPermission(request)
  checkVersion(request)
  executeTransition(request)
  getTransitionHistory(objectRef)
```

### 8.2 转换执行流程

```mermaid id="kwcfjp"
flowchart TD
    A["接收转换请求"] --> B["检查幂等键"]
    B --> C{"是否重复请求"}
    C -->|是| D["返回原处理结果"]
    C -->|否| E["加载对象和状态机"]
    E --> F["检查当前状态"]
    F --> G["检查目标状态和转换关系"]
    G --> H["执行 Guard"]
    H --> I["检查权限"]
    I --> J["检查对象版本"]
    J --> K{"所有检查通过"}
    K -->|否| L["拒绝转换并记录原因"]
    K -->|是| M["原子更新状态和版本"]
    M --> N["可靠记录审计事件"]
    N --> O["返回转换结果"]
```

### 8.3 转换结果

统一返回：

```json
{
  "transition_id": "st-001",
  "accepted": true,
  "from_state": "READY",
  "to_state": "IN_VERIFICATION",
  "resulting_version": 4,
  "event_id": "evt-001"
}
```

拒绝时必须返回稳定错误码：

```text
INVALID_TRANSITION
GUARD_FAILED
PERMISSION_DENIED
VERSION_CONFLICT
IDEMPOTENCY_KEY_CONFLICT
OBJECT_NOT_FOUND
STATE_MACHINE_NOT_FOUND
```

### 8.4 最小验收

- 合法转换成功。
- 非法转换被拒绝。
- Guard 失败时不更新状态。
- 权限不足时不更新状态。
- 版本冲突时不覆盖数据。
- 重复请求不会产生重复副作用。

## 9. 第四阶段：结果语义引擎

### 9.1 最小输入

```json
{
  "query_semantics": "IMPLICATION_COUNTEREXAMPLE",
  "raw_engine_result": "UNSAT",
  "completeness": "COMPLETE",
  "semantic_translation": "EXACT",
  "assumption_status": "RESOLVED",
  "evidence_status": "VALID",
  "applicability": "APPLICABLE"
}
```

### 9.2 最小输出

```json
{
  "logical_result": "PROVED",
  "mapping_rule_id": "implication-unsat-to-proved",
  "mapping_rule_version": "1.0.0",
  "decision_trace": [
    "QUERY_SEMANTICS_MATCHED",
    "TRANSLATION_SOUNDNESS_CONFIRMED",
    "ASSUMPTIONS_RESOLVED",
    "RESULT_COMPLETE",
    "EVIDENCE_REQUIREMENTS_SATISFIED"
  ]
}
```

以上仅是示例。实际实现必须区分证据校验通过与证明规则成立，不能仅根据 `evidence_status = VALID` 生成 PROVED。

### 9.3 映射错误处理

至少支持：

```text
UNSUPPORTED_QUERY_SEMANTICS
AMBIGUOUS_RESULT_MAPPING
UNSOUND_TRANSLATION
UNRESOLVED_ASSUMPTION
INCOMPLETE_RESULT
INVALID_EVIDENCE
STALE_RESULT
MAPPING_RULE_CONFLICT
```

### 9.4 最小映射测试

| 查询语义 | 原始结果 | 预期结论 |
|---|---|---|
| IMPLICATION_COUNTEREXAMPLE | UNSAT | 满足其他证明条件时 PROVED |
| IMPLICATION_COUNTEREXAMPLE | SAT | 反例有效时 DISPROVED |
| IMPLICATION_COUNTEREXAMPLE | UNKNOWN | UNKNOWN |
| MODEL_SATISFIABILITY | SAT | CONSISTENT |
| MODEL_SATISFIABILITY | UNSAT | INCONSISTENT |
| PROPERTY_SATISFIABILITY | SAT | SATISFIABLE |
| PROPERTY_SATISFIABILITY | UNSAT | UNSATISFIABLE |
| 有界状态空间检查 | 无违反且边界完成 | BOUNDED_PASS |

## 10. 第五阶段：聚合引擎

### 10.1 最小功能

- 加载聚合策略。
- 获取子义务集合。
- 校验依赖关系。
- 检查必要性和可选性。
- 计算子义务状态。
- 应用聚合规则。
- 生成决策轨迹。
- 保存策略版本和输入引用。

### 10.2 最小接口

```text
AggregationEngine
  loadPolicy(policyId, version)
  validateDependencies(obligationSet)
  aggregateObligation(parentId)
  aggregateProperty(propertyId)
  explainAggregation(aggregationId)
```

### 10.3 最小测试场景

1. 所有必要子义务 DISCHARGED。
2. 至少一个必要子义务 REFUTED。
3. 存在 UNKNOWN 子义务。
4. 存在 BLOCKED 子义务。
5. 存在 UNSUPPORTED 子义务。
6. 存在未完成子义务。
7. 依赖图存在环。
8. 子义务版本失效。
9. 多引擎结果冲突。

### 10.4 聚合确定性

相同的：

- 输入对象版本。
- 子义务集合。
- 结果集合。
- 聚合策略版本。
- 适用性信息。

必须产生相同的聚合结论和等价决策轨迹。

聚合过程不得依赖不确定的数据库返回顺序或任务完成先后顺序。

## 11. 第六阶段：契约一致性测试

建立独立的 Contract Test Suite。

### 11.1 Schema 测试

验证：

- 合法对象通过。
- 非法类型拒绝。
- 缺少必填字段拒绝。
- 非法枚举拒绝。
- 不支持的字段拒绝或进入明确扩展空间。
- 引用格式合法。

### 11.2 状态机测试

验证：

- 状态集合一致。
- 初始状态唯一性符合定义。
- 转换关系合法。
- 不存在未定义目标状态。
- 终态规则一致。
- 权限规则完整。

### 11.3 语义测试

验证：

- SAT/UNSAT 查询语义映射。
- BOUNDED_PASS 边界保护。
- UNKNOWN 不被升级。
- 证据校验不替代证明。
- 结果适用性检查。
- 映射冲突检测。

### 11.4 跨规范测试

建立规则：

```text
CORE-001 Object Definition
    ↔ JSON Schema

CORE-002 State Definition
    ↔ State Machine Configuration

CORE-002 Result Semantics
    ↔ Result Mapping Rules

CORE-002 Aggregation Rules
    ↔ Aggregation Policies

CORE-001/002 Acceptance Criteria
    ↔ Automated Tests
```

当规范枚举发生变化时，测试必须检测到对应 Schema 和状态机定义是否同步。

## 12. 端到端示例

### 12.1 输入

假设模型定义了一个账户余额不为负数的属性：

```text
FormalProperty:
  property_id = fp-001
  definition = balance >= 0
  property_type = INVARIANT
```

系统生成证明义务：

```text
ProofObligation:
  po-001: Initial balance >= 0
  po-002: Transition preserves balance >= 0
```

### 12.2 执行

```text
VerificationTask:
  vt-001
```

生成两个 Attempt：

```text
Attempt va-001:
  query = initial-state check
  raw_result = UNSAT

Attempt va-002:
  query = transition-preservation counterexample
  raw_result = UNSAT
```

假设两个查询均表达相应义务的反例搜索，且语义转换、假设和证据要求均得到确认。

### 12.3 结果归一化

```text
vr-001:
  logical_result = PROVED

vr-002:
  logical_result = PROVED
```

### 12.4 聚合

```text
po-001 = DISCHARGED
po-002 = DISCHARGED

fp-001 = PROVED
```

### 12.5 输出

系统生成：

- 属性验证结果。
- 证明义务聚合记录。
- 引擎执行记录。
- 证明证据引用。
- 结果映射决策轨迹。
- 当前基线适用性记录。
- 审计事件。

该示例证明的是契约工程闭环，不代表系统已经具备真实的数学证明能力。实际证明能力取决于后续引擎适配和证据检查实现。

## 13. 交付物与验收

| 交付物 | 验收条件 |
|---|---|
| Contract Registry | 可以加载并检查契约版本 |
| Common Schemas | 公共类型校验通过 |
| Core Object Schemas | 七类核心对象校验通过 |
| State Machine Definitions | 核心状态转换完整 |
| State Machine Engine | 状态转换测试通过 |
| Result Mapping Rules | 关键语义映射测试通过 |
| Aggregation Policies | 聚合测试通过 |
| Contract Validator | 可输出结构校验报告 |
| Audit Event Model | 状态变化可追溯 |
| Contract Test Suite | P0 一致性测试通过 |
| End-to-End Example | 示例完整运行 |

### 13.1 发布门槛

核心契约发布必须满足：

1. 所有 P0 Schema 校验通过。
2. 所有 P0 状态转换测试通过。
3. 所有 P0 结果映射测试通过。
4. 所有 P0 聚合测试通过。
5. 负向测试没有已知未处理的高风险错误。
6. 规范、Schema、规则和测试具备追溯关系。
7. 不存在未解释的规范与机器契约冲突。

## 14. 风险与控制

| 风险 | 影响 | 控制措施 |
|---|---|---|
| 规范抽象不完整 | Schema 反复修改 | 先实现最小对象集合 |
| 结果语义不明确 | 错误证明结论 | 强制查询语义和映射规则 |
| 状态机过度通用 | 领域状态混乱 | 每类对象独立定义 |
| 聚合策略存在歧义 | 结果不确定 | 明确优先级和决策轨迹 |
| 证据校验过度简化 | 可信度虚高 | 证据状态与逻辑结论分离 |
| 契约版本失控 | 兼容性破坏 | Registry 和兼容性测试 |
| 测试仅验证实现自身 | 错误规则被固化 | 从规范验收标准派生测试 |
| 提前绑定技术栈 | 架构调整成本高 | 当前阶段保持实现语言中立 |

## 15. 冻结决策

| 决策编号 | 决策 |
|---|---|
| FV-IMPL-ADR-001 | 采用独立契约工程模块 |
| FV-IMPL-ADR-002 | JSON Schema 作为结构契约格式 |
| FV-IMPL-ADR-003 | 状态机采用独立版本化定义 |
| FV-IMPL-ADR-004 | 结果语义采用显式映射规则 |
| FV-IMPL-ADR-005 | 聚合采用显式版本化策略 |
| FV-IMPL-ADR-006 | 契约测试从规范验收标准派生 |
| FV-IMPL-ADR-007 | 核心执行记录和结果记录不可覆盖 |
| FV-IMPL-ADR-008 | 暂不冻结数据库、消息中间件和实现语言 |
| FV-IMPL-ADR-009 | 核心契约通过验收后再进入下一阶段架构设计 |

## 16. 实施完成判定

本方案实施完成的标志不是目录创建完毕，也不是 JSON 文件可以通过语法解析。

必须完成以下闭环：

```text
Formal Specification
    ↓
Machine-readable Contract
    ↓
Contract Validation
    ↓
State Transition
    ↓
Result Interpretation
    ↓
Result Aggregation
    ↓
Audit and Traceability
    ↓
Automated Conformance Test
```

**最终判定：** 核心契约工程化实施方案通过验收后，Modlattice 才具备将形式化验证基础规范作为软件接口和执行规则使用的工程基础。

本阶段不等于完整形式化验证系统已经实现，也不等于任何模型已经获得数学正确性证明。