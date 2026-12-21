# MLT-FV-CORE-REVIEW-002：机器可读契约可实现性评估报告

| 文档属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-CORE-REVIEW-002 |
| 文档名称 | 机器可读契约可实现性评估报告 |
| 英文名称 | Machine-Readable Contract Feasibility Assessment |
| 所属体系 | Modlattice / Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 评估对象 | MLT-FV-CORE-001、MLT-FV-CORE-002 |

---

## 1. 评估目标

本报告评估 MLT-FV-CORE-001 和 MLT-FV-CORE-002 从规范文本转化为机器可读、可校验、可执行、可测试契约的可行性。

评估目标：

1. 识别尚未达到机器执行要求的抽象定义。
2. 确定 JSON Schema、状态机配置、结果映射规则的职责边界。
3. 明确核心对象的持久化和版本管理要求。
4. 确定契约测试和跨规范一致性测试策略。
5. 明确从规范到代码的可追溯关系。
6. 形成后续技术设计和实施顺序。

本报告不定义具体数据库产品、编程语言或验证引擎实现。

## 2. 总体评估结论

<badge color="success">总体可实现</badge>

CORE-001 和 CORE-002 的总体抽象方向具备工程可实现性，但目前属于规范级逻辑契约，尚不能直接作为完整的代码生成输入。

主要差距：

| 领域 | 当前状态 | 主要差距 | 处理优先级 |
|---|---|---|---|
| 对象元模型 | 基本明确 | 字段类型、必填规则、引用约束未完全形式化 | P0 |
| 对象身份 | 已定义 | 全局唯一性和租户边界需进一步约束 | P0 |
| 对象版本 | 已定义 | 修订关系和不可变记录策略需细化 | P0 |
| 状态机 | 基本明确 | 各转换的完整 Guard 尚未机器化 | P0 |
| 结果语义 | 基本明确 | 原始结果到统一结果的规则需结构化 | P0 |
| 结果聚合 | 原则明确 | 聚合策略缺少完整可执行配置 | P0 |
| 证据模型 | 基本明确 | Manifest、签名、来源和校验策略需细化 | P1 |
| 基线适用性 | 原则明确 | 变更影响与失效判定需要规则化 | P1 |
| 事件模型 | 基本明确 | 事件版本、幂等和事务边界需要细化 | P0 |
| API 契约 | 尚未定义 | 请求、响应、错误和权限模型尚未完整 | P1 |
| 自动化测试 | 尚未定义 | 需要建立规范级一致性测试 | P0 |

结论：

**不需要推翻 CORE-001 和 CORE-002，但必须建立一层机器可读契约模型，将规范文本中的概念和规则转换为具有明确类型、约束和执行语义的定义。**

## 3. 契约分层架构

建议建立五层契约体系。

```mermaid
flowchart TB
    A["规范层<br/>CORE-001 / CORE-002"]
    B["元模型层<br/>Object / Relation / Identity"]
    C["机器契约层<br/>JSON Schema / State Machine"]
    D["规则执行层<br/>Mapping / Aggregation / Guard"]
    E["验证测试层<br/>Contract Test / Consistency Test"]

    A --> B
    B --> C
    C --> D
    D --> E
    E --> A
```

### 3.1 规范层

职责：

- 定义领域概念。
- 定义对象关系。
- 定义业务和形式化语义。
- 定义架构约束。
- 定义规范性验收标准。

规范层仍以 Markdown 为主要载体。

### 3.2 元模型层

职责：

- 定义对象类型。
- 定义属性和数据类型。
- 定义对象之间的关系。
- 定义继承、组合和引用。
- 定义身份和版本规则。

该层是机器契约的统一语义来源。

### 3.3 机器契约层

采用 JSON Schema 表达：

- 对象字段。
- 数据类型。
- 必填字段。
- 枚举值。
- 嵌套结构。
- 条件约束。
- 引用关系的局部表达。

JSON Schema 不负责完整的跨对象业务状态判断。

### 3.4 规则执行层

负责：

- 状态转换。
- 转换前置条件。
- 结果归一化。
- SAT/UNSAT 语义映射。
- 子义务聚合。
- 多引擎结果冲突检测。
- 结果适用性评估。

该层必须具有明确的版本和确定性执行语义。

### 3.5 验证测试层

负责：

- Schema 校验。
- 状态转换测试。
- 结果映射测试。
- 聚合规则测试。
- 事件幂等测试。
- 跨规范一致性测试。
- 兼容性测试。

## 4. JSON Schema 设计评估

### 4.1 适用范围

JSON Schema 适合表达结构性契约：

| 契约内容 | 是否适用 |
|---|---|
| 对象字段定义 | 是 |
| 数据类型 | 是 |
| 必填字段 | 是 |
| 枚举值 | 是 |
| 数组元素约束 | 是 |
| 嵌套对象结构 | 是 |
| 数值范围 | 是 |
| 条件字段约束 | 是 |
| 对象间复杂引用完整性 | 需要外部校验 |
| 状态转换合法性 | 不适合单独承担 |
| 逻辑结果聚合 | 不适合单独承担 |
| 事务一致性 | 不适合 |
| 证明正确性 | 不适合 |

### 4.2 版本建议

统一采用 JSON Schema Draft 2020-12。

Schema 文件应具有：

- `$schema`
- `$id`
- `title`
- `description`
- `type`
- `properties`
- `required`
- `$defs`

建议采用稳定的命名空间：

`https://schemas.modlattice.dev/formal-verification/`

实际发布域名应在产品基础设施设计阶段确认。

### 4.3 Schema 组织

```text
contracts/
└── formal-verification/
    ├── common/
    │   ├── identity.schema.json
    │   ├── version.schema.json
    │   ├── timestamp.schema.json
    │   └── reference.schema.json
    ├── model/
    │   ├── project.schema.json
    │   ├── model-set.schema.json
    │   └── model.schema.json
    ├── semantic/
    │   ├── semantic-definition.schema.json
    │   ├── semantic-context.schema.json
    │   └── semantic-environment.schema.json
    ├── property/
    │   └── formal-property.schema.json
    ├── obligation/
    │   └── proof-obligation.schema.json
    ├── execution/
    │   ├── verification-task.schema.json
    │   └── verification-attempt.schema.json
    ├── result/
    │   ├── verification-result.schema.json
    │   └── result-aggregation.schema.json
    ├── evidence/
    │   └── proof-evidence.schema.json
    └── governance/
        ├── baseline.schema.json
        ├── coverage.schema.json
        ├── adequacy.schema.json
        └── approval.schema.json
```

### 4.4 字段命名约束

统一使用：

- `snake_case`。
- 时间使用 ISO 8601 格式。
- 时间戳统一使用带时区的 UTC 表达。
- 标识符采用字符串。
- 哈希必须包含算法标识。
- 枚举使用大写下划线格式。
- 版本字段必须区分对象版本、契约版本和策略版本。

禁止同一概念在不同 Schema 中使用不同名称。

## 5. 状态机机器化评估

### 5.1 状态机配置模型

建议定义统一状态机描述结构：

```yaml
state_machine:
  machine_id: verification-attempt
  version: 1.0.0

  initial_state: CREATED

  states:
    - CREATED
    - INITIALIZING
    - RUNNING
    - SUCCEEDED
    - FAILED
    - TIMEOUT
    - CANCELLED
    - RESOURCE_EXHAUSTED
    - INTERRUPTED

  transitions:
    - id: start-initialization
      from: CREATED
      to: INITIALIZING
      event: INITIALIZATION_REQUESTED
      guard:
        - actor_has_execute_permission
        - execution_context_available

    - id: start-execution
      from: INITIALIZING
      to: RUNNING
      event: EXECUTION_STARTED
      guard:
        - engine_initialized
        - execution_resources_reserved

    - id: complete-execution
      from: RUNNING
      to: SUCCEEDED
      event: EXECUTION_COMPLETED
      guard:
        - engine_execution_completed
```

以上为配置结构示例，不代表全部转换规则已经冻结。

### 5.2 状态机引擎职责

状态机执行器必须负责：

1. 加载状态机定义。
2. 校验状态合法性。
3. 校验转换关系。
4. 执行 Guard。
5. 校验权限。
6. 检查对象版本。
7. 执行状态更新。
8. 产生审计事件。
9. 返回转换结果。

### 5.3 禁止事项

状态机引擎不得：

- 自行推断未经定义的状态。
- 跳过 Guard。
- 在并发冲突后强制覆盖状态。
- 将技术结果和审批状态合并。
- 通过配置热更新修改历史转换记录。

状态机定义本身必须版本化。

## 6. 结果语义机器化评估

### 6.1 结果映射独立于 Schema

JSON Schema 可以验证：

```text
logical_result = PROVED
```

是否属于合法枚举。

但它不能单独判断：

```text
raw_engine_result = UNSAT
```

是否足以支持 `PROVED`。

该判断必须由结果语义规则执行器完成。

### 6.2 结果映射规则模型

建议定义：

```yaml
mapping_rule:
  rule_id: implication-unsat-to-proved
  version: 1.0.0

  input:
    query_semantics: IMPLICATION_COUNTEREXAMPLE
    raw_result: UNSAT

  conditions:
    - semantic_translation_is_sound
    - assumptions_are_resolved
    - result_is_complete
    - result_is_applicable

  output:
    logical_result: PROVED

  evidence_requirements:
    - normalized_query
    - engine_result
    - semantic_context
    - proof_or_checkable_artifact

  failure_behavior:
    unresolved_condition: UNKNOWN
    invalid_evidence: REJECTED
```

规则执行必须支持：

- 规则匹配。
- 前置条件校验。
- 结果映射。
- 证据要求检查。
- 规则版本追踪。
- 映射失败解释。

### 6.3 规则冲突

同一输入匹配多个互相矛盾的规则时，必须拒绝自动映射，并产生规则冲突事件。

禁止采用规则加载顺序或任意优先级掩盖语义冲突。

## 7. 结果聚合机器化评估

聚合规则必须成为显式版本化策略。

建议结构：

```yaml
aggregation_policy:
  policy_id: all-required-obligations
  version: 1.0.0

  target_type: ProofObligation

  input_scope:
    required_children_only: true

  rules:
    - when:
        any_child: REFUTED
      result: REFUTED

    - when:
        all_children: DISCHARGED
      result: DISCHARGED

    - when:
        any_child: BLOCKED
      result: BLOCKED

    - when:
        any_child: UNKNOWN
      result: UNKNOWN

  fallback:
    result: IN_PROGRESS
```

该示例仅说明配置形式。

正式策略必须补充：

1. 多个条件同时满足时的优先级。
2. 子义务缺失的处理方式。
3. 子义务依赖关系。
4. 非必要子义务的排除方式。
5. 错误和取消状态的聚合方式。
6. 结果适用性检查。
7. 策略版本兼容规则。

聚合执行必须输出完整决策轨迹，而不仅是最终状态。

## 8. 事件契约机器化评估

建议统一事件 Schema：

```text
events/
├── object-created.schema.json
├── state-transitioned.schema.json
├── verification-started.schema.json
├── verification-completed.schema.json
├── result-normalized.schema.json
├── evidence-validated.schema.json
├── baseline-frozen.schema.json
└── gate-evaluated.schema.json
```

每个事件必须包含：

- event_id
- event_type
- event_version
- aggregate_type
- aggregate_id
- aggregate_version
- occurred_at
- recorded_at
- actor
- correlation_id
- causation_id
- payload

事件契约必须兼容版本升级和历史事件重放。

## 9. 持久化设计约束

本阶段不确定具体数据库，但应先确定持久化语义。

### 9.1 数据分类

| 数据类型 | 持久化策略 |
|---|---|
| 模型和属性定义 | 版本化存储 |
| 证明义务 | 版本化存储 |
| 任务和尝试 | 独立记录 |
| 验证结果 | 不可变记录 |
| 证明证据 | 内容寻址和不可变引用 |
| 基线 | 冻结版本 |
| 状态变化 | 审计事件 |
| 结果聚合 | 保存策略版本和输入引用 |
| Gate 与 Approval | 独立治理记录 |

### 9.2 不可变性

必须明确区分：

- 可修改的业务对象。
- 具有修订历史的对象。
- 不可变的执行记录。
- 不可变的结果记录。
- 不可变的审计事件。
- 可重新计算的派生评估。

禁止将所有对象统一设计成可覆盖的 CRUD 记录。

### 9.3 一致性边界

一次状态转换至少需要保证：

1. 状态变更与转换记录一致。
2. 状态变更与审计事件可靠关联。
3. 同一幂等请求不会重复产生副作用。
4. 聚合结果引用的输入记录真实存在。
5. 基线和证据引用不可被静默替换。

## 10. 自动化契约测试

### 10.1 测试分层

| 测试类别 | 验证目标 |
|---|---|
| Schema Validation | 对象结构合法性 |
| Enum Consistency | 枚举定义一致性 |
| State Machine Test | 状态转换合法性 |
| Guard Test | 前置条件正确性 |
| Result Mapping Test | 原始结果映射正确性 |
| Aggregation Test | 聚合规则正确性 |
| Applicability Test | 结果适用性判定 |
| Event Contract Test | 事件结构和版本 |
| Idempotency Test | 重复请求安全性 |
| Concurrency Test | 并发更新安全性 |
| Cross-Spec Test | 跨规范一致性 |
| Compatibility Test | 契约版本兼容性 |

### 10.2 必须覆盖的负向案例

- SAT 被错误映射为 PROVED。
- UNSAT 在错误查询语义下被映射为 PROVED。
- BOUNDED_PASS 被升级为无界证明。
- 无效证据被用于生成 PROVED。
- 必要子义务未完成但父义务被标记为 DISCHARGED。
- 多引擎结果冲突被多数投票消除。
- 旧基线结果被错误用于新基线。
- 已终结 Attempt 被重新启动。
- 相同幂等键对应不同请求内容。
- 并发更新覆盖较新版本。
- Approval 修改了技术验证结果。
- 事件重放产生重复副作用。

### 10.3 一致性测试原则

测试必须从规范定义派生，而不是仅测试某个实现是否符合自身代码。

应建立：

```text
Specification
    ↓
Machine-readable Contract
    ↓
Executable Test Case
    ↓
Implementation
    ↓
Conformance Report
```

每条关键规范约束都必须具备对应测试用例或明确说明不可自动化的原因。

## 11. 规范与代码追溯关系

建立双向追溯：

| 规范对象 | 机器契约 | 测试 |
|---|---|---|
| CORE-001 ObjectIdentity | identity.schema.json | identity-contract-test |
| CORE-001 ObjectVersion | version.schema.json | version-contract-test |
| CORE-001 VerificationResult | verification-result.schema.json | result-contract-test |
| CORE-002 Attempt 状态机 | verification-attempt.yaml | attempt-state-test |
| CORE-002 SAT/UNSAT 映射 | result-mapping.yaml | result-mapping-test |
| CORE-002 聚合规则 | aggregation-policy.yaml | aggregation-test |
| CORE-002 幂等规则 | event-contract.yaml | idempotency-test |
| CORE-002 基线适用性 | applicability-policy.yaml | applicability-test |

每项契约必须包含来源规范编号和对应条款标识。

当规范发生变化时，系统应能够识别受影响的 Schema、规则和测试。

## 12. 推荐实施顺序

### Phase 1：契约基础

- 定义公共类型。
- 定义身份和版本结构。
- 定义公共引用结构。
- 定义核心对象 Schema。
- 建立 Schema 校验流水线。

验收：核心对象可以通过机器结构校验。

### Phase 2：状态机

- 定义状态机配置格式。
- 定义状态转换执行接口。
- 定义 Guard 规则。
- 定义权限检查接口。
- 实现并发版本检查。
- 实现幂等状态转换。

验收：核心对象状态转换可以通过自动化测试验证。

### Phase 3：结果语义

- 定义查询语义枚举。
- 定义引擎原始结果结构。
- 定义结果归一化契约。
- 定义 SAT/UNSAT 映射。
- 定义 BOUNDED_PASS 约束。
- 定义结果适用性规则。

验收：相同输入和相同规则版本得到确定且可追溯的映射结果。

### Phase 4：聚合与证据

- 定义证明义务聚合策略。
- 定义多引擎冲突策略。
- 定义 Evidence Manifest。
- 定义证据校验接口。
- 定义 Coverage 和 Adequacy 评估接口。

验收：结果聚合具有完整决策轨迹，证据和技术结论保持独立。

### Phase 5：事件与一致性

- 定义事件 Schema。
- 定义事务性事件发布机制。
- 建立事件重放测试。
- 建立跨规范一致性测试。
- 建立契约版本兼容性检查。

验收：从规范到契约、规则、测试和实现形成可追溯链。

## 13. 暂不进入的设计范围

以下内容不属于本次评估的直接实施目标：

1. 具体数据库表结构。
2. 具体 REST API 路径。
3. 具体消息中间件选型。
4. 具体验证引擎实现。
5. 具体 Agent 编排逻辑。
6. 具体 UI 和交互设计。
7. 生产级分布式部署架构。

这些内容应在技术架构设计阶段结合运行环境和产品整体架构决定。

## 14. 评估决策

| 决策编号 | 决策 |
|---|---|
| CORE-REVIEW-ADR-001 | CORE-001 和 CORE-002 保留为规范基线 |
| CORE-REVIEW-ADR-002 | 建立独立机器可读契约层 |
| CORE-REVIEW-ADR-003 | JSON Schema 采用 Draft 2020-12 |
| CORE-REVIEW-ADR-004 | 状态机使用独立版本化配置 |
| CORE-REVIEW-ADR-005 | 结果映射与聚合采用独立规则契约 |
| CORE-REVIEW-ADR-006 | 事件和状态转换必须可审计 |
| CORE-REVIEW-ADR-007 | 契约必须具备来源规范和测试追溯关系 |
| CORE-REVIEW-ADR-008 | 不在本阶段冻结数据库、消息中间件和 API 技术选型 |

## 15. 最终结论

MLT-FV-CORE-001 和 MLT-FV-CORE-002 已经具备进入机器可读契约设计的基础。

当前最重要的工作不是继续扩展形式化验证概念，而是将已经确定的模型和规则转化为可校验、可执行、可测试的工程资产。

建议下一阶段正式进入：

**MLT-FV-CORE-IMPL-001：形式化验证核心契约工程化实施方案。**

该方案应以有限范围的核心对象为起点，优先验证从规范、Schema、规则配置到自动化测试的完整闭环。

在核心契约通过一致性测试之前，不建议继续扩展形式化验证基础规范系列。