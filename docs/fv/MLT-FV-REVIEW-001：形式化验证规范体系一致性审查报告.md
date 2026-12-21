# MLT-FV-REVIEW-001：形式化验证规范体系一致性审查报告

**Formal Verification Specification System Consistency Review Report**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 文档编号 | MLT-FV-REVIEW-001 |
| 文档名称 | 形式化验证规范体系一致性审查报告 |
| 英文名称 | Formal Verification Specification System Consistency Review Report |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 审查对象 | MLT-FV-001 ～ MLT-FV-014 |
| 审查类型 | 架构级一致性审查 |
| 审查阶段 | 规范体系工程化准备阶段 |

## 2. 审查目标

本报告用于评估 MLT-FV 系列 14 份基础规范之间的整体一致性。

审查目标：

1. 检查规范职责是否存在重复或遗漏。
2. 检查核心概念和术语是否统一。
3. 检查核心元模型之间的关联是否一致。
4. 检查验证状态和结果语义是否一致。
5. 检查验证证据和基线关系是否一致。
6. 检查验证生命周期是否形成完整闭环。
7. 检查服务接口是否具有明确的职责边界。
8. 检查 Agent 权限和治理职责是否存在冲突。
9. 识别影响后续架构设计的高优先级问题。
10. 建立规范修订和冻结计划。

### 2.1 审查结论的证据等级

本报告区分：

- **已确认**：可以由当前已知规范定义直接确认。
- **待核验**：根据规范摘要发现潜在问题，需要对照完整正文。
- **建议修订**：为统一体系提出的目标设计，不代表原文已经如此定义。

本报告不将待核验事项直接判定为规范缺陷。

## 3. 规范体系职责审查

### 3.1 规范职责矩阵

| 规范 | 核心职责 | 应当拥有的定义 |
|---|---|---|
| FV-001 | 总体架构 | 验证系统总体组件和边界 |
| FV-002 | 形式化语义 | 类型、表达式、求值和语义环境 |
| FV-003 | 形式化属性 | 属性分类、表达和作用范围 |
| FV-004 | 证明义务 | Proof Obligation 生命周期 |
| FV-005 | 引擎集成 | 引擎能力、适配器和执行协议 |
| FV-006 | 模型一致性 | 模型集合一致性与冲突分析 |
| FV-007 | 精化与转换 | 精化关系和语义保持 |
| FV-008 | 行为验证 | 状态、转换、轨迹和时序性质 |
| FV-009 | 可信度与证据 | 证据完整性、独立检查和可信度 |
| FV-010 | 工程符合性 | 模型到工程产物的符合性验证 |
| FV-011 | 覆盖与充分性 | 验证范围覆盖和充分性评价 |
| FV-012 | 风险与策略 | 风险驱动的验证策略 |
| FV-013 | 增量验证 | 变更影响分析和增量验证 |
| FV-014 | 生命周期治理 | 门禁、审批、政策和治理审计 |

### 3.2 职责边界判断

总体职责划分具有合理性，但必须严格控制以下边界：

| 边界 | 主要责任规范 | 禁止混淆 |
|---|---|---|
| 语义定义与属性定义 | FV-002 / FV-003 | 语义定义不能替代属性声明 |
| 属性与证明义务 | FV-003 / FV-004 | 属性不能直接等同证明任务 |
| 证明义务与引擎任务 | FV-004 / FV-005 | 引擎任务不能成为属性本身 |
| 模型一致性与语义精化 | FV-006 / FV-007 | 一致性不能直接证明精化 |
| 行为性质与时序性质 | FV-008 | 不能只依赖静态约束检查 |
| 验证结果与证据可信度 | FV-005 / FV-009 | 引擎返回结果不能直接视为可信证明 |
| 可信度与充分性 | FV-009 / FV-011 | 证据可信不代表验证范围充分 |
| 覆盖与风险 | FV-011 / FV-012 | 高覆盖率不代表低风险 |
| 风险策略与增量验证 | FV-012 / FV-013 | 风险优先级不能替代变更影响分析 |
| 工程符合性与生命周期审批 | FV-010 / FV-014 | 工程检查通过不等于治理审批通过 |

**审查判断：职责划分方向合理，需通过统一元模型和接口契约进一步固化。**

## 4. 核心术语一致性审查

### 4.1 必须统一的术语

建议建立全局术语注册表。

| 规范术语 | 统一英文标识 | 定义责任 |
|---|---|---|
| 形式化模型 | FormalModel | FV-002 |
| 语义定义 | SemanticDefinition | FV-002 |
| 形式化属性 | FormalProperty | FV-003 |
| 证明义务 | ProofObligation | FV-004 |
| 验证任务 | VerificationTask | FV-004 |
| 验证尝试 | VerificationAttempt | FV-004 |
| 验证引擎 | VerificationEngine | FV-005 |
| 验证请求 | VerificationRequest | FV-005 |
| 验证结果 | VerificationResult | FV-005 |
| 反例 | Counterexample | FV-004 |
| 证明证据 | ProofEvidence | FV-009 |
| 证据清单 | EvidenceManifest | FV-009 |
| 验证基线 | VerificationBaseline | FV-014 |
| 验证覆盖 | VerificationCoverage | FV-011 |
| 验证充分性 | VerificationAdequacy | FV-011 |
| 验证风险 | VerificationRisk | FV-012 |
| 验证策略 | VerificationStrategy | FV-012 |
| 变更影响 | ChangeImpact | FV-013 |
| 增量验证 | IncrementalVerification | FV-013 |
| 验证门禁 | VerificationGate | FV-014 |

### 4.2 需要重点检查的概念

#### 4.2.1 Verification 与 Validation

必须区分：

- Verification：检查对象是否满足规定的形式化性质或规范。
- Validation：检查对象是否满足预期业务需求和实际使用目的。

两者可能共享模型和证据，但不能直接互相替代。

#### 4.2.2 Proof 与 Verification Result

必须区分：

- 证明目标。
- 证明义务。
- 引擎执行结果。
- 机器可检查证明工件。
- 反例。
- 验证结论。

例如，SMT 求解器返回 UNSAT 可能支持某个逻辑蕴含结论，但必须同时检查查询构造、语义翻译和适用假设。

#### 4.2.3 Consistency 与 Satisfiability

必须区分：

- 结构一致性。
- 类型一致性。
- 引用一致性。
- 语义一致性。
- 约束可满足性。
- 行为一致性。

不能把所有一致性问题统一简化为 SAT/UNSAT。

#### 4.2.4 Coverage 与 Adequacy

必须区分：

- 覆盖率描述已检查对象及其范围。
- 充分性评价是否满足预定验证目标。
- 可信度描述验证结论及证据的可信程度。

三者必须独立记录。

## 5. 统一元模型审查

### 5.1 目标对象关系

建议采用以下统一关系：

```text
Project
  |
  +-- ModelSet
  |     |
  |     +-- Model
  |           |
  |           +-- ModelElement
  |           +-- ModelRelation
  |           +-- SemanticDefinition
  |
  +-- VerificationLifecycle
        |
        +-- VerificationBaseline
        |
        +-- FormalPropertySet
        |      |
        |      +-- FormalProperty
        |
        +-- ProofObligationSet
        |      |
        |      +-- ProofObligation
        |             |
        |             +-- VerificationTask
        |                    |
        |                    +-- VerificationAttempt
        |                           |
        |                           +-- VerificationResult
        |                                  |
        |                                  +-- ProofEvidence
        |                                  +-- Counterexample
        |
        +-- VerificationStrategy
        +-- VerificationRisk
        +-- VerificationCoverage
        +-- VerificationAdequacy
        +-- TrustAssessment
        +-- VerificationGate
        +-- ApprovalRecord
        +-- AuditRecord
```

该结构是建议的概念关系，不意味着所有对象必须存储为同一层级的实体。

### 5.2 关键关系约束

| 关系 | 约束 |
|---|---|
| ModelSet → Model | 一个集合包含一个或多个模型成员 |
| Model → SemanticDefinition | 模型必须引用适用的语义定义 |
| FormalProperty → Model | 属性必须具有明确作用范围 |
| FormalProperty → ProofObligation | 一个属性可以生成多个证明义务 |
| ProofObligation → VerificationTask | 一个证明义务可以产生多个执行任务 |
| VerificationTask → VerificationAttempt | 一项任务可以有多次执行尝试 |
| VerificationAttempt → VerificationResult | 每次尝试必须有明确结果状态 |
| VerificationResult → Evidence | 结果必须引用支持其结论的证据 |
| VerificationResult → Baseline | 正式结果必须绑定明确基线 |
| VerificationBaseline → ModelSet | 基线必须固定适用模型集合 |
| VerificationBaseline → Policy | 基线必须记录适用政策版本 |
| Adequacy → Coverage | 充分性评估必须引用覆盖结果 |
| Adequacy → TrustAssessment | 充分性评估必须考虑证据可信性 |
| VerificationGate → Approval | 需要审批的门禁必须关联授权记录 |

### 5.3 必须避免的模型问题

1. 一个对象同时承担属性、任务和结果三种职责。
2. 一个证明义务被多个引擎执行后，结果覆盖原始任务记录。
3. 一个证据脱离生成它的验证尝试。
4. 一个验证结果无法确定其语义版本。
5. 一个覆盖率无法确定分母来源。
6. 一个充分性结论无法确定使用的覆盖报告。
7. 一个审批无法确定其对应的基线。
8. 一个风险接受记录无法确定其有效范围。

## 6. 状态体系一致性审查

### 6.1 核心原则

不同对象必须拥有独立状态机。

禁止使用一个通用 Status 枚举表示所有生命周期对象。

### 6.2 状态域划分

| 对象 | 主要状态域 |
|---|---|
| FormalProperty | DRAFT、READY、PROVED、DISPROVED、UNKNOWN 等 |
| ProofObligation | CREATED、READY、IN_PROGRESS、DISCHARGED、OPEN 等 |
| VerificationTask | PENDING、RUNNING、COMPLETED、FAILED、CANCELLED |
| VerificationAttempt | CREATED、RUNNING、SUCCEEDED、FAILED、TIMEOUT |
| VerificationResult | PROVED、DISPROVED、UNKNOWN、BOUNDED_PASS、ERROR 等 |
| Evidence | CREATED、VALID、INVALID、EXPIRED、REVOKED |
| Baseline | DRAFT、FROZEN、APPROVED、INVALIDATED 等 |
| Coverage | NOT_COVERED、PARTIALLY_COVERED、COVERED 等 |
| Adequacy | ADEQUATE、INADEQUATE、CONDITIONALLY_ADEQUATE 等 |
| TrustAssessment | T0、T1、T2、T3、T4 等 |
| VerificationGate | PASS、FAIL、BLOCKED、CONDITIONAL_PASS 等 |
| Approval | PENDING、APPROVED、REJECTED、EXPIRED 等 |

### 6.3 状态转换约束

必须建立统一状态转换规则：

- `PROVED` 不得由 `UNKNOWN` 直接转换。
- `DISPROVED` 必须有明确反例或足以支持反驳的证据。
- `BOUNDED_PASS` 不得自动转换为无界 `PROVED`。
- `TIMEOUT` 不得解释为证明失败或证明成功。
- `ERROR` 不得解释为属性不成立。
- `COVERED` 不得解释为已证明。
- `ADEQUATE` 不得解释为所有属性均已证明。
- `PASS` 不得自动提升证据可信等级。
- `APPROVED` 不得在基线变化后自动沿用。
- `INVALIDATED` 不得通过普通状态更新恢复为有效。

### 6.4 待核验事项

必须逐一核对 FV-003、FV-004、FV-005、FV-009、FV-011 和 FV-014 的状态定义、转换条件和跨对象状态同步规则。

## 7. 验证结论统一模型

### 7.1 建议采用多维结果模型

不应使用单一 `success` 字段表达验证结果。

建议定义：

```text
VerificationConclusion
 ├── logical_result
 ├── execution_status
 ├── evidence_status
 ├── trust_level
 ├── coverage_status
 ├── adequacy_status
 ├── risk_status
 ├── governance_status
 ├── engineering_status
 └── applicability
```

### 7.2 维度解释

| 维度 | 回答的问题 |
|---|---|
| logical_result | 属性是否得到证明或反驳？ |
| execution_status | 验证任务是否成功执行？ |
| evidence_status | 支撑结论的证据是否有效？ |
| trust_level | 结论达到什么可信程度？ |
| coverage_status | 验证范围覆盖到什么程度？ |
| adequacy_status | 验证是否足以支持目标决策？ |
| risk_status | 剩余风险是否处于允许范围？ |
| governance_status | 必要审批和门禁是否完成？ |
| engineering_status | 生成工程是否满足符合性要求？ |
| applicability | 结论适用于哪个基线和环境？ |

### 7.3 结论一致性规则

例如：

- 逻辑证明成功，但证据检查失败：不得签署为可信证明。
- 覆盖率较高，但关键属性未覆盖：不得直接判定充分。
- 充分性满足，但工程构建失败：不得批准工程发布。
- 所有属性通过，但基线已经失效：必须重新评估结论适用性。
- 证据可信，但关键假设未经审查：不得隐瞒其限制。

## 8. 证据与基线一致性审查

### 8.1 证据链

必须建立如下追踪链：

```text
VerificationBaseline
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
TrustAssessment
       |
       v
VerificationSignoff
```

### 8.2 证据必须绑定的上下文

至少包括：

- Model Baseline。
- Semantic Version。
- Property Version。
- Proof Obligation Version。
- Engine Version。
- Adapter Version。
- Execution Parameters。
- Assumption Set。
- Axiom Set。
- Environment Fingerprint。
- Evidence Manifest。

### 8.3 基线变化处理

基线发生变化时，不能简单地将所有历史证据全部删除或全部判定失效。

必须通过依赖关系判断：

- 完全适用。
- 部分适用。
- 需要重新检查。
- 已经失效。
- 无法确定。

最终判断必须有明确的影响分析依据。

## 9. 风险、覆盖、充分性和可信度协同审查

### 9.1 四者关系

```text
VerificationRisk
       |
       v
VerificationStrategy
       |
       v
VerificationExecution
       |
       +------> VerificationCoverage
       |
       +------> VerificationEvidence
                       |
                       v
                 TrustAssessment
                       |
                       v
                AdequacyAssessment
                       |
                       v
                GovernanceDecision
```

### 9.2 必须保持的独立性

| 对象 | 不得替代 |
|---|---|
| 风险等级 | 验证结果 |
| 验证策略 | 验证充分性 |
| 覆盖率 | 证明率 |
| 可信度 | 正确性 |
| 充分性 | 绝对正确性 |
| 工程符合性 | 形式化证明 |
| 治理审批 | 技术验证 |

### 9.3 待核验重点

- FV-012 是否明确引用 FV-011 的覆盖和充分性定义。
- FV-013 是否能够继承 FV-012 的风险优先级。
- FV-009 是否为 FV-011 提供统一证据可信度接口。
- FV-014 是否避免重复定义 FV-009 的证据验证算法。
- FV-010 是否为工程准入提供独立结果维度。

## 10. 引擎与语义转换一致性审查

### 10.1 引擎调用边界

必须保持：

```text
Formal Model
     |
     v
Semantic Model
     |
     v
Formal Property
     |
     v
Proof Obligation
     |
     v
Verification Planner
     |
     v
Semantic Translator
     |
     v
Engine Adapter
     |
     v
Verification Engine
     |
     v
Result Normalizer
     |
     v
Result Validator
     |
     v
Verification Result
```

### 10.2 语义转换规则

必须明确区分：

- EXACT。
- SOUND_APPROXIMATION。
- INCOMPLETE_TRANSLATION。
- UNSUPPORTED。

尤其需要明确：

1. 近似转换是否保持目标性质。
2. 近似转换是否可能引入假阳性或假阴性。
3. 转换是否丢失类型和精度信息。
4. Decimal 是否存在精度变化。
5. 有限状态模型是否遗漏无限状态行为。
6. 引擎原生语义与 Modlattice 语义是否完全一致。

### 10.3 多引擎协作

多引擎交叉验证不能自动认定为独立验证。

如果多个引擎共享相同语义翻译器、同一错误模型或共同依赖，则可能存在共同失效。

独立性必须作为可信度评估的显式因素。

## 11. Agent 与治理权限审查

### 11.1 Agent 可以执行

- 模型语义分析。
- 属性建议。
- 证明义务生成。
- 引擎选择建议。
- 验证任务调度。
- 反例分析。
- 风险识别。
- 覆盖缺口分析。
- 报告生成。
- 变更影响建议。

### 11.2 Agent 不得默认执行

- 修改已批准的验证政策。
- 自行批准关键风险接受。
- 自行批准关键豁免。
- 修改冻结基线。
- 伪造或删除证据。
- 将 UNKNOWN 改写为 PROVED。
- 将 BOUNDED_PASS 改写为完整证明。
- 绕过强制门禁。
- 自行签署关键验证结论。
- 自行批准工程发布。

### 11.3 权限模型

建议区分：

- READ。
- ANALYZE。
- PROPOSE。
- EXECUTE。
- MODIFY。
- APPROVE。
- SIGNOFF。
- RELEASE。
- AUDIT。

所有高风险操作必须同时检查主体身份、授权范围、对象基线和政策约束。

## 12. 当前审查问题清单

以下为第一轮架构级审查提出的问题，尚需完整正文核验。

| 编号 | 问题 | 涉及规范 | 优先级 | 处理建议 |
|---|---|---|---|---|
| REV-001 | 核心元模型是否具有唯一规范来源 | FV-001～014 | P0 | 建立统一元模型 |
| REV-002 | 状态枚举是否存在重复和语义冲突 | FV-003～014 | P0 | 建立状态注册表 |
| REV-003 | VerificationResult 是否具有统一结构 | FV-004、005、009 | P0 | 统一结果契约 |
| REV-004 | Baseline 与 Evidence 的关联是否完整 | FV-009、014 | P0 | 建立基线证据绑定规则 |
| REV-005 | 可信度与充分性是否被错误合并 | FV-009、011 | P0 | 独立结果维度 |
| REV-006 | 有界证明与无界证明是否明确区分 | FV-004、005、008 | P0 | 统一证明范围声明 |
| REV-007 | 语义近似转换的可靠性边界是否完整 | FV-002、005、007 | P0 | 建立转换可信规则 |
| REV-008 | 工程符合性是否与形式化证明分离 | FV-007、010、014 | P0 | 统一工程准入契约 |
| REV-009 | 增量验证是否继承原始证明上下文 | FV-009、013 | P0 | 建立证据继承规则 |
| REV-010 | 风险策略与验证覆盖是否联动 | FV-011、012 | P1 | 建立风险覆盖映射 |
| REV-011 | 生命周期门禁是否重复定义验证技术规则 | FV-005、009、014 | P1 | 将治理和技术规则分层 |
| REV-012 | Agent 权限是否与审批角色一致 | FV-012～014 | P0 | 建立统一权限矩阵 |
| REV-013 | 验证接口是否存在命名和职责重叠 | FV-001～014 | P1 | 建立接口注册表 |
| REV-014 | 假设和公理是否具有统一登记与失效机制 | FV-002～014 | P0 | 建立假设公理注册表 |
| REV-015 | 形式化语义定义是否具备完整可执行规则 | FV-002、005 | P0 | 开展语义严谨化审查 |

## 13. 修订策略

### 13.1 不建议立即重写 14 份规范

应当优先通过统一基础模型和契约解决跨文档问题。

修订顺序：

1. 建立术语注册表。
2. 建立统一元模型。
3. 建立状态注册表。
4. 建立结果契约。
5. 建立证据和基线契约。
6. 建立引擎接口契约。
7. 建立治理权限矩阵。
8. 对照各规范逐一修订。
9. 执行跨规范一致性检查。
10. 形成冻结版本。

### 13.2 修订优先级

**P0：必须解决**

- 元模型统一。
- 语义严谨性。
- 状态一致性。
- 结果可信度。
- 证据和基线关系。
- 关键假设治理。
- Agent 权限边界。

**P1：架构设计前解决**

- 接口命名统一。
- 事件模型统一。
- 增量验证依赖。
- 风险策略与覆盖联动。
- 生命周期门禁契约。

**P2：实现阶段完善**

- 指标和报告统一。
- 引擎运行性能策略。
- 细粒度审计展示。
- 运营监控和治理分析。

## 14. 审查验收标准

| 编号 | 验收标准 |
|---|---|
| AC-001 | 14 份规范具有统一术语表 |
| AC-002 | 核心元模型不存在互相矛盾的定义 |
| AC-003 | 核心对象具有明确唯一职责 |
| AC-004 | 所有状态具有独立定义 |
| AC-005 | 状态转换规则明确 |
| AC-006 | VerificationResult 具有统一契约 |
| AC-007 | 结果与证据具有明确关联 |
| AC-008 | 验证结果与基线具有明确关联 |
| AC-009 | 覆盖率和充分性保持独立 |
| AC-010 | 可信度和正确性保持独立 |
| AC-011 | 有界验证与无界验证明确区分 |
| AC-012 | 语义转换具有明确可信边界 |
| AC-013 | 假设和公理具有统一治理方式 |
| AC-014 | 风险策略和验证任务能够追踪 |
| AC-015 | 增量验证具有证据失效规则 |
| AC-016 | 工程符合性与形式化证明明确分离 |
| AC-017 | Agent 权限具有统一规则 |
| AC-018 | 审批与风险接受具有明确授权 |
| AC-019 | 核心接口不存在未解释的职责重复 |
| AC-020 | 生命周期门禁能够引用技术验证结果 |
| AC-021 | 跨规范引用全部有效 |
| AC-022 | 规范修订具有版本和变更记录 |

## 15. 审查阶段结论

当前可以确认：

- MLT-FV 系列已经覆盖形式化验证基础领域的主要能力。
- 规范职责划分总体合理。
- 后续工作的重点应从增加规范数量转向统一核心契约。
- 元模型、状态、结果、证据和基线是架构设计前必须统一的对象。
- 形式化语义严谨化是技术实现之前的重要工作。

当前不能确认：

- 14 份完整正文已经不存在术语冲突。
- 所有元模型定义已经完全一致。
- 所有接口定义已经能够直接组合。
- 全部状态转换已经闭合。
- 全部形式化语义规则已经具备可执行性。

以上事项必须在完整正文逐条审查后才能关闭。

---

## 16. 下一阶段规划

建议下一阶段不再新增 MLT-FV 编号，而是建立统一基础契约文档。

下一份文档：

**MLT-FV-CORE-001《形式化验证统一元模型与核心契约规范》**

建议内容：

1. 全局术语注册表。
2. 统一核心元模型。
3. 核心对象身份和版本规则。
4. 统一状态注册表。
5. VerificationResult 统一结构。
6. Evidence 与 Baseline 统一契约。
7. Semantic Context 统一契约。
8. Assumption 与 Axiom 统一契约。
9. Verification Engine 统一调用契约。
10. Verification Event 统一事件模型。
11. 跨规范对象关系约束。
12. 元模型一致性验收规则。

该文档应成为后续架构设计和代码实现的统一基础，而不是再增加一份平行的形式化验证能力规范。

**冻结建议：先完成 MLT-FV-CORE-001，再启动形式化验证技术架构设计。**