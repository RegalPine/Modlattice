# MLT-FV-ARCH-002 机器契约审计与一致性验证规范

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-ARCH-002 |
| 规范名称 | 机器契约审计与一致性验证规范 |
| 所属产品 | Modlattice |
| 所属体系 | Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-IMPL-001～005、MLT-FV-ARCH-001 |
| 文档类型 | Engineering Governance Specification |

---

## 1. 概述

### 1.1 目的

建立 MLT-FV 机器契约进入工程实现之前的统一审计机制。

审计对象包括：

- JSON Schema 文件。
- 公共数据类型和基础契约。
- 契约之间的引用关系。
- 领域对象结构和不变量。
- 状态机定义。
- 结果语义映射规则。
- 证明证据契约。
- 聚合策略。
- 契约版本和兼容性定义。
- 示例数据及测试样例。

审计的目标不是证明所有形式化验证结论正确，而是确认机器契约具备进入工程实现的必要质量。

### 1.2 审计原则

1. 以实际契约文件为审计依据。
2. 所有审计结果必须可复现。
3. 所有问题必须关联具体文件、路径和规则。
4. 未检查的项目不得标记为通过。
5. 示例通过不代表全部契约通过。
6. Schema 通过不代表领域语义正确。
7. 审计通过不代表形式化验证引擎正确。
8. 任何修改必须保留审计记录和版本差异。

### 1.3 审计结论边界

审计只回答：

> 当前机器契约是否满足进入工程实现阶段的要求？

不回答：

- 某个模型是否正确。
- 某个定理是否成立。
- 某个证明工件是否可信。
- 某个验证引擎是否绝对正确。
- 整个 Modlattice 产品是否达到生产就绪状态。

---

## 2. 审计对象与范围

### 2.1 审计对象分类

| 分类 | 对象 | 主要检查内容 |
|---|---|---|
| A | 公共契约 | 标识、版本、引用、公共字段 |
| B | 核心领域契约 | 对象结构、类型、必填字段 |
| C | 状态机契约 | 状态、转换、Guard、终态 |
| D | 结果契约 | 原始结果、规范化结果、领域结果 |
| E | 语义映射规则 | 查询语义、条件、结果映射 |
| F | 证据契约 | Manifest、哈希、签名、来源 |
| G | 聚合契约 | 聚合策略、依赖、冲突处理 |
| H | 治理契约 | Baseline、Gate、Approval、Audit |
| I | 示例与测试 | 正例、反例、边界值和异常场景 |

### 2.2 审计范围边界

本规范只审计已经定义的契约和规则。

如果某个领域概念尚未形成机器契约，应记录为设计缺口，不允许在审计过程中擅自创建新的领域定义。

---

## 3. 审计流程

### 3.1 总体流程

```mermaid
flowchart TD
    A[建立审计基线] --> B[收集契约清单]
    B --> C[文件与命名检查]
    C --> D[Schema 自身校验]
    D --> E[引用依赖检查]
    E --> F[对象结构一致性检查]
    F --> G[领域约束检查]
    G --> H[状态机检查]
    H --> I[结果语义检查]
    I --> J[证据与聚合检查]
    J --> K[版本兼容性检查]
    K --> L[测试样例验证]
    L --> M[生成审计报告]
    M --> N{是否满足准入条件}
    N -->|否| O[整改并重新审计]
    N -->|是| P[允许进入工程实现]
```

### 3.2 审计阶段

| 阶段 | 工作内容 | 输出 |
|---|---|---|
| Audit-00 | 建立审计基线 | Audit Manifest |
| Audit-01 | 文件清单与命名检查 | Inventory Report |
| Audit-02 | Schema 自身合法性检查 | Schema Report |
| Audit-03 | 引用及依赖闭包检查 | Dependency Report |
| Audit-04 | 对象结构一致性检查 | Object Contract Report |
| Audit-05 | 领域规则检查 | Domain Rule Report |
| Audit-06 | 状态机检查 | State Machine Report |
| Audit-07 | 结果语义检查 | Semantic Mapping Report |
| Audit-08 | 证据与聚合检查 | Evidence/Aggregation Report |
| Audit-09 | 版本兼容性检查 | Compatibility Report |
| Audit-10 | 测试样例验证 | Test Report |
| Audit-11 | 审计结论 | Audit Acceptance Report |

---

## 4. 审计基线与清单

### 4.1 Audit Manifest

每次审计必须创建唯一的 Audit Manifest。

至少包含：

| 字段 | 说明 |
|---|---|
| audit_id | 审计唯一标识 |
| audit_version | 审计规范版本 |
| target_version | 被审计契约体系版本 |
| repository_revision | 仓库提交版本 |
| started_at | 审计开始时间 |
| completed_at | 审计完成时间 |
| auditor | 审计主体 |
| toolchain | 审计工具链版本 |
| contract_inventory_hash | 契约清单哈希 |
| audit_scope | 审计范围 |
| audit_status | 审计状态 |

审计过程中不得静默改变输入文件。

若文件发生变化，必须重新计算清单哈希，并将其视为新的审计输入。

### 4.2 文件清单

必须建立契约文件清单：

| 字段 | 说明 |
|---|---|
| contract_id | 契约标识 |
| contract_type | 契约类别 |
| contract_version | 契约版本 |
| file_path | 仓库相对路径 |
| schema_uri | Schema URI |
| schema_hash | 文件内容哈希 |
| dependencies | 依赖清单 |
| lifecycle_status | 生命周期状态 |

清单必须覆盖实际存在的全部正式契约文件。

### 4.3 文件命名检查

重点检查：

- 文件名与契约标识是否一致。
- 文件路径与 `$ref` 是否一致。
- 大小写是否一致。
- 公共类型是否存在重复定义。
- 同一契约是否存在多个未经声明的版本。
- 目录迁移后是否残留旧引用。

不得根据设计文档中的目录示意图直接认定实际文件存在。

---

## 5. Schema 审计规则

### 5.1 Schema 自身合法性

每个 Schema 必须检查：

1. JSON 语法合法。
2. `$schema` 声明符合约定。
3. `$id` 唯一且稳定。
4. Schema 使用的关键字受目标 Draft 支持。
5. 必填字段与属性定义一致。
6. 类型约束合理。
7. 枚举值定义完整。
8. 数组和对象约束明确。
9. 格式校验策略明确。
10. 未使用未经声明的自定义关键字。

### 5.2 引用完整性

所有 `$ref` 必须经过递归解析。

检查：

- 本地引用。
- 相对路径引用。
- 外部 URI 引用。
- 引用目标是否存在。
- 引用目标是否符合 Schema 规范。
- 引用版本是否明确。
- 引用依赖是否形成循环。
- 引用是否逃逸允许的契约目录。

循环引用必须区分合法递归数据结构与非法依赖循环，不能简单将所有循环引用视为错误。

### 5.3 公共类型一致性

重点审查以下公共类型及其实际文件路径：

- object-identity.schema.json
- object-version.schema.json
- object-reference.schema.json
- content-hash.schema.json

同时检查：

- 字段命名是否统一。
- ID 表达是否统一。
- 版本表达是否统一。
- 哈希算法是否显式声明。
- 时间格式是否一致。
- 公共引用是否错误地重复定义。

### 5.4 Schema 校验边界

Schema 可以检查：

- 对象字段。
- 数据类型。
- 枚举值。
- 基础条件约束。
- 数据格式。

Schema 不能单独保证：

- 对象引用真实存在。
- 两个字段具有业务一致性。
- 状态转换合法。
- 证明义务分解完整。
- SAT/UNSAT 解释正确。
- 证据内容与哈希对应。
- 证明工件有效。

上述内容必须由其他审计层检查。

---

## 6. 领域对象一致性审计

### 6.1 对象标识

所有正式领域对象必须具有稳定且唯一的身份标识。

检查：

- object_id 是否唯一。
- identity 是否统一。
- 引用是否使用正确的对象类型。
- 对象版本是否独立于契约版本。
- 历史对象能否追溯到原始版本。

### 6.2 对象关系

必须检查以下关系：

- FormalProperty 与 Model。
- ProofObligation 与 FormalProperty。
- ProofObligation 与 ProofDependency。
- VerificationTask 与 ProofObligation。
- VerificationAttempt 与 VerificationTask。
- VerificationResult 与 VerificationAttempt。
- ProofEvidence 与 VerificationResult。
- AggregationDecision 与聚合输入。

关系检查必须明确基数、可选性、生命周期约束和引用完整性。

### 6.3 核心不变量

至少验证：

1. VerificationResult 的 result_id 与 identity.object_id 一致。
2. VerificationAttempt 必须关联有效 VerificationTask。
3. ProofObligation 的依赖必须引用有效对象。
4. AggregationDecision 必须引用实际参与聚合的结果。
5. 已冻结 Baseline 不允许原地修改。
6. 不可变结果不能通过普通更新接口覆盖。
7. 对象版本变化必须产生明确的版本记录。

---

## 7. 状态机审计

### 7.1 基本检查

每个状态机必须具有：

- 状态集合。
- 初始状态。
- 终态定义。
- 转换集合。
- 转换源状态。
- 转换目标状态。
- Guard 条件。
- 权限要求。
- 转换副作用。
- 失败处理规则。

### 7.2 转换完整性

检查：

- 是否存在不可达状态。
- 是否存在没有定义退出条件的非终态。
- 是否存在非法转换。
- 是否存在缺少必要 Guard 的转换。
- 是否存在状态与逻辑结果混用。
- 是否存在执行状态与证据状态混用。
- 是否允许绕过必要生命周期阶段。

### 7.3 并发与幂等

验证：

- 状态转换是否支持对象版本检查。
- 重复命令是否具有明确行为。
- 并发转换是否可能产生状态覆盖。
- 转换失败是否留下可审计记录。
- 事件发布失败是否可恢复。

状态机审计通过不代表分布式并发实现已经正确，后者需要工程集成测试。

---

## 8. 结果语义审计

### 8.1 语义分层

必须分别审查：

1. RawEngineResult。
2. NormalizedResult。
3. ResultSemanticMapping。
4. VerificationResult。
5. EvidenceValidation。
6. AggregationDecision。

不得在层间直接复用含义不同的状态字段。

### 8.2 SAT/UNSAT 规则

每个 SAT/UNSAT 结果必须绑定 query_semantics。

必须覆盖：

| 查询语义 | SAT | UNSAT |
|---|---|---|
| MODEL_SATISFIABILITY | 存在满足模型 | 不存在满足模型 |
| PROPERTY_SATISFIABILITY | 存在满足属性的模型 | 不存在满足属性的模型 |
| PROPERTY_NEGATION_SATISFIABILITY | 存在满足否定属性的模型 | 不存在满足否定属性的模型 |
| IMPLICATION_COUNTEREXAMPLE | 存在反例候选 | 不存在反例候选 |
| REACHABILITY | 存在可达路径 | 未发现可达路径，须结合搜索完整性解释 |
| INVARIANT_VIOLATION | 存在违反候选 | 在适用搜索范围内未发现违反 |

以上是原始查询结果的解释边界，不代表直接生成领域 PROVED 或 DISPROVED。

### 8.3 关键反例审计

必须检查：

- SAT 是否被错误解释为证明成功。
- UNSAT 是否被错误解释为命题成立。
- TIMEOUT 是否被错误解释为命题不成立。
- BOUNDED_PASS 是否被提升为无界 PROVED。
- 不完整转换是否产生肯定性结论。
- 未解决假设是否被忽略。
- 无效反例是否被直接作为 DISPROVED。
- 证据缺失是否被错误地当作证据有效。

### 8.4 条件求值审计

映射条件必须支持：

- SATISFIED。
- NOT_SATISFIED。
- PENDING。
- UNKNOWN。
- ERROR。

必要条件未满足或尚未完成求值时，不允许生成肯定性结论。

每次映射必须保留条件判定及其解释记录。

---

## 9. 证据与聚合审计

### 9.1 证据审计

检查：

- Evidence 类型是否明确。
- Evidence 来源是否明确。
- 内容哈希算法是否明确。
- 规范化规则是否明确。
- 签名是否绑定内容哈希。
- 哈希字段是否从自身计算范围中排除。
- 证据校验状态是否独立。
- 证据撤销是否可追溯。
- 证据失效是否能够影响关联结果。

### 9.2 聚合审计

检查：

- AggregationPolicy 是否版本化。
- 聚合输入是否完整。
- 必要义务是否全部存在。
- 证明义务依赖图是否有效。
- 聚合过程是否有完整追踪。
- 冲突是否分类。
- 冲突是否具有处理规则。
- 聚合结论是否可以重放。

### 9.3 特殊策略审计

ANY_ACCEPTABLE 必须明确替代路径的业务含义、证明义务覆盖范围和选择条件。

QUORUM 必须明确其适用对象。不得使用引擎数量或多数结果来决定数学命题是否成立。

CUSTOM 必须满足：

- 可解析。
- 可校验。
- 可版本化。
- 可测试。
- 可追溯。
- 不得绕过核心安全约束。

---

## 10. 契约版本兼容性审计

### 10.1 版本维度

以下版本必须独立管理：

- contract_version
- object_version
- policy_version
- engine_version
- adapter_version
- aggregator_version
- semantic_version

不得使用单一版本号代表整个验证系统。

### 10.2 兼容性类型

| 类型 | 说明 |
|---|---|
| FULLY_COMPATIBLE | 完全兼容 |
| BACKWARD_COMPATIBLE | 对旧消费者兼容 |
| FORWARD_COMPATIBLE | 对新生产者兼容 |
| CONDITIONALLY_COMPATIBLE | 满足特定迁移条件时兼容 |
| INCOMPATIBLE | 不兼容 |
| UNDETERMINED | 无法确定 |

### 10.3 兼容性检查

至少检查：

- 字段删除。
- 字段类型变化。
- 必填字段变化。
- 枚举值变化。
- 默认值变化。
- 引用目标变化。
- 语义变化。
- 状态机变化。
- 聚合规则变化。
- 结果映射变化。

结构兼容不等于语义兼容。

任何语义变化都必须单独评估，并形成版本迁移记录。

---

## 11. 测试审计

### 11.1 测试分类

| 类型 | 验证目标 |
|---|---|
| Schema Positive Test | 合法对象能够通过 |
| Schema Negative Test | 非法对象能够被拒绝 |
| Reference Test | 引用能够正确解析 |
| Domain Invariant Test | 领域不变量成立 |
| State Transition Test | 状态转换符合定义 |
| Semantic Mapping Test | 原始结果映射正确 |
| Evidence Test | 证据校验边界正确 |
| Aggregation Test | 聚合规则正确 |
| Compatibility Test | 版本兼容性符合声明 |
| Regression Test | 修改没有引入已知问题 |

### 11.2 必须包含的边界测试

至少包括：

1. 缺失必填字段。
2. 未知枚举值。
3. 不存在的 `$ref`。
4. 非法对象引用。
5. 对象版本冲突。
6. 非法状态转换。
7. 重复状态转换命令。
8. SAT 缺少 query_semantics。
9. UNSAT 缺少 query_semantics。
10. TIMEOUT 被映射为 DISPROVED 的非法规则。
11. BOUNDED_PASS 被映射为 PROVED 的非法规则。
12. 必要映射条件为 PENDING。
13. 证据哈希不一致。
14. 签名无效。
15. 证明义务分解不完整。
16. 多引擎结果冲突。
17. QUORUM 用于证明多数投票。
18. 契约版本不兼容。
19. 已冻结 Baseline 被修改。
20. 聚合决策缺少输入追踪。

### 11.3 测试报告

测试报告必须包含：

- test_suite_id。
- test_case_id。
- target_contract。
- input_fixture_hash。
- expected_result。
- actual_result。
- test_status。
- toolchain_version。
- execution_time。
- failure_details。

测试通过率不能替代覆盖率和充分性评估。

---

## 12. 审计问题分级

### 12.1 严重级别

| 等级 | 名称 | 判定 |
|---|---|---|
| P0 | BLOCKER | 可能导致错误证明结论、数据损坏或核心契约不可执行 |
| P1 | MAJOR | 影响重要能力、互操作性或结果可信度 |
| P2 | MINOR | 不影响核心结论，但影响可维护性或一致性 |
| P3 | OBSERVATION | 改进建议或非阻断性观察 |

### 12.2 典型 P0 问题

- 核心 Schema 无法解析。
- 必要 `$ref` 缺失。
- SAT/UNSAT 缺少查询语义。
- TIMEOUT 被错误解释为命题不成立。
- 必要证明义务缺失仍然聚合为 PROVED。
- 证据哈希自引用或计算规则不明确。
- Agent 可以直接修改正式验证结论。
- 多引擎冲突通过多数投票生成证明结论。

### 12.3 问题记录

每个问题必须包含：

```text
finding_id
severity
category
file_path
json_pointer
rule_id
description
impact
reproduction_steps
recommended_action
status
```

整改状态：

- OPEN
- IN_PROGRESS
- FIXED
- VERIFIED
- ACCEPTED_RISK
- DEFERRED

ACCEPTED_RISK 不能用于豁免可能产生错误 PROVED 结论的 P0 问题。

---

## 13. 审计准入标准

### 13.1 工程实现准入

必须同时满足：

1. 正式契约清单完整。
2. 核心 Schema 自身校验通过。
3. 核心 `$ref` 依赖完整。
4. 核心领域对象不变量明确。
5. 状态机不存在未解决的 P0 问题。
6. SAT/UNSAT 结果语义边界明确。
7. 证据哈希和签名规则明确。
8. 聚合规则不存在证明多数投票。
9. 版本管理和兼容性策略明确。
10. 核心正反例测试具备可执行定义。
11. 所有 P0 问题已经关闭。
12. 所有 P1 问题均有明确处理计划和责任主体。

### 13.2 审计状态

- NOT_STARTED
- IN_PROGRESS
- BLOCKED
- PASSED
- PASSED_WITH_CONDITIONS
- FAILED

PASSED_WITH_CONDITIONS 只能用于不影响核心安全和正确性边界的问题。

### 13.3 审计通过的含义

审计通过只意味着：

机器契约具备进入工程实现阶段的必要条件。

不意味着：

- 机器契约已在实际系统中部署。
- 所有代码已实现。
- 验证引擎已正确集成。
- 所有证明结果可信。
- 整个系统已经达到生产验收标准。

---

## 14. 审计交付物

审计完成后必须形成：

| 编号 | 交付物 | 内容 |
|---|---|---|
| ART-001 | Contract Inventory | 全部契约文件清单 |
| ART-002 | Audit Manifest | 审计输入基线 |
| ART-003 | Schema Audit Report | Schema 检查结果 |
| ART-004 | Dependency Report | `$ref` 依赖闭包 |
| ART-005 | Domain Audit Report | 领域约束检查 |
| ART-006 | State Machine Report | 状态机审计 |
| ART-007 | Semantic Mapping Report | 结果语义审计 |
| ART-008 | Evidence Audit Report | 证据规范审计 |
| ART-009 | Aggregation Audit Report | 聚合策略审计 |
| ART-010 | Compatibility Report | 契约版本兼容性 |
| ART-011 | Test Report | 测试执行结果 |
| ART-012 | Finding Register | 问题登记清单 |
| ART-013 | Audit Acceptance Report | 最终准入结论 |

所有交付物必须关联同一审计基线。

---

## 15. 架构决策记录

### FV-ARCH-ADR-001：审计先于代码实现

决定：正式工程实现前执行机器契约审计。

### FV-ARCH-ADR-002：审计输入必须冻结

决定：审计期间固定仓库提交版本和契约清单哈希。

### FV-ARCH-ADR-003：审计规则机器可执行

决定：可自动化的检查必须形成可重复执行的规则和测试。

### FV-ARCH-ADR-004：审计结论分层

决定：Schema、领域、状态机、语义、证据和聚合分别出具结论。

### FV-ARCH-ADR-005：P0 问题阻断准入

决定：任何未解决的 P0 问题均阻断工程实现准入。

### FV-ARCH-ADR-006：审计报告不可覆盖

决定：审计报告和问题处理记录采用版本化追加方式保存。

---

## 16. 验收标准

| 编号 | 验收标准 | 优先级 |
|---|---|---|
| AC-001 | 审计对象分类完整 | P0 |
| AC-002 | 审计流程明确 | P0 |
| AC-003 | 审计基线可复现 | P0 |
| AC-004 | Schema 审计规则完整 | P0 |
| AC-005 | 引用依赖审计规则完整 | P0 |
| AC-006 | 领域不变量审计规则完整 | P0 |
| AC-007 | 状态机审计规则完整 | P0 |
| AC-008 | 结果语义审计规则完整 | P0 |
| AC-009 | 证据和聚合审计规则完整 | P0 |
| AC-010 | 版本兼容性审计规则完整 | P0 |
| AC-011 | 正反例测试要求明确 | P0 |
| AC-012 | 问题分级和整改流程明确 | P0 |
| AC-013 | 工程准入条件明确 | P0 |
| AC-014 | 审计交付物完整 | P0 |
| AC-015 | 审计结论边界明确 | P0 |

---

## 17. 阶段决议

本规范建立 MLT-FV 机器契约工程化之前的审计制度。

后续工作遵循以下顺序：

1. 获取实际机器契约仓库和文件。
2. 建立审计基线。
3. 执行 Schema、引用、领域和语义审计。
4. 形成问题清单。
5. 完成 P0 问题整改。
6. 重新执行审计。
7. 通过工程准入后冻结技术选型。
8. 开始工程骨架和核心组件实现。

**重要说明：本规范定义审计方法和准入标准，不是实际审计报告。当前尚未对具体仓库文件执行检查，因此不产生 PASSED 或 FAILED 结论。**