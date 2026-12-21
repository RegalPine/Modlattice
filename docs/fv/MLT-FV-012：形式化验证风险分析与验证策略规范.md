# MLT-FV-012：形式化验证风险分析与验证策略规范

**Formal Verification Risk Analysis and Verification Strategy Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-012 |
| 规范名称 | 形式化验证风险分析与验证策略规范 |
| 英文名称 | Formal Verification Risk Analysis and Verification Strategy Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-011 |
| 核心领域 | Verification Risk、Risk-Based Verification、Verification Strategy、Risk Acceptance |

---

## 2. 规范目标

本规范定义 Modlattice 如何识别、分析、评估和治理形式化验证风险，并根据风险水平制定验证策略。

核心目标：

1. 建立统一的形式化验证风险模型。
2. 定义模型、属性、证明义务和转换过程的风险分类。
3. 建立影响、发生可能性和不确定性的评估机制。
4. 建立风险优先级和风险分级规则。
5. 建立基于风险的验证策略选择机制。
6. 建立验证深度和验证强度配置机制。
7. 建立验证资源分配和优化机制。
8. 建立剩余风险评估与接受机制。
9. 将风险评估结果与覆盖率、可信度和充分性关联。
10. 建立风险变化追踪和审计机制。

### 2.1 核心问题

形式化验证并不是对所有模型对象平均分配相同的验证资源。

在复杂模型工程中，需要回答：

- 哪些模型元素最值得优先验证？
- 哪些属性必须进行机器可检查证明？
- 哪些证明义务可以使用轻量级检查？
- 哪些行为模型需要深入状态空间探索？
- 哪些模型转换需要独立验证？
- 哪些验证结果可信度不足以支持决策？
- 哪些未覆盖缺口可能造成严重后果？
- 如何在验证成本、时间和风险之间取得平衡？
- 哪些剩余风险可以接受？
- 谁具有接受剩余风险的权限？

### 2.2 基本原则

**验证资源应当优先投入高风险、高影响和高不确定性的验证目标。**

风险评估决定验证优先级，但不能代替验证结论。

风险低不代表模型正确，风险高也不代表模型一定错误。

---

## 3. 基本术语

| 术语 | 定义 |
|---|---|
| Verification Risk | 验证风险 |
| Risk Source | 风险来源 |
| Risk Event | 风险事件 |
| Risk Impact | 风险影响 |
| Likelihood | 发生可能性 |
| Uncertainty | 不确定性 |
| Risk Score | 风险评分 |
| Inherent Risk | 固有风险 |
| Residual Risk | 剩余风险 |
| Risk Treatment | 风险处置 |
| Risk Acceptance | 风险接受 |
| Risk Mitigation | 风险缓解 |
| Risk-Based Verification | 基于风险的验证 |
| Verification Strategy | 验证策略 |
| Verification Depth | 验证深度 |
| Verification Priority | 验证优先级 |
| Verification Budget | 验证资源预算 |
| Verification Plan | 验证计划 |
| Risk Owner | 风险责任人 |

---

## 4. 形式化验证风险总体模型

### 4.1 风险定义

形式化验证风险表示由于模型缺陷、语义缺陷、验证过程缺陷、验证证据缺陷或验证范围不足，导致验证结论无法可靠支持目标决策的可能性及其影响。

风险不仅包括模型本身存在错误，还包括验证过程未能发现错误的风险。

### 4.2 风险模型

定义：

\[
VR=\langle I,L,U,S,C,T,R,E\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| I | Risk Identification |
| L | Likelihood |
| U | Uncertainty |
| S | Severity |
| C | Consequence |
| T | Risk Treatment |
| R | Residual Risk |
| E | Risk Evidence |

### 4.3 风险分析对象

必须支持对以下对象开展风险分析：

- Model。
- Model Element。
- Model Relationship。
- Formal Property。
- Proof Obligation。
- Verification Task。
- Verification Engine。
- Semantic Translation。
- Model Transformation。
- Behavioral Model。
- State Space。
- Assumption。
- Axiom。
- Proof Evidence。
- Generated Project。
- Verification Scope。

### 4.4 风险与正确性分离

必须明确：

- 风险评估不是证明。
- 风险降低不是缺陷消除。
- 低风险不是 PROVED。
- 高风险不是 DISPROVED。
- 风险接受不是技术正确性确认。
- 验证完成不代表剩余风险为零。

---

## 5. 风险分类体系

### 5.1 模型风险

MODEL_RISK：

- MODEL_INCOMPLETENESS：模型不完整。
- MODEL_INCONSISTENCY：模型内部或跨模型不一致。
- MODEL_AMBIGUITY：模型表达存在歧义。
- MODEL_ABSTRACTION_LOSS：抽象导致重要信息丢失。
- MODEL_VERSION_DRIFT：模型版本漂移。
- MODEL_TRACEABILITY_GAP：模型追踪关系缺失。

### 5.2 语义风险

SEMANTIC_RISK：

- SEMANTIC_DEFINITION_ERROR：语义定义错误。
- SEMANTIC_INTERPRETATION_ERROR：语义解释错误。
- SEMANTIC_TRANSLATION_ERROR：语义翻译错误。
- TYPE_SEMANTIC_MISMATCH：类型语义不一致。
- NUMERIC_PRECISION_ERROR：数值精度错误。
- TIME_SEMANTIC_ERROR：时间语义错误。
- ENVIRONMENT_SEMANTIC_MISMATCH：环境语义不一致。

### 5.3 属性与证明风险

PROPERTY_PROOF_RISK：

- PROPERTY_OMISSION：关键属性遗漏。
- PROPERTY_FORMALIZATION_ERROR：属性形式化错误。
- PROOF_OBLIGATION_OMISSION：证明义务遗漏。
- PROOF_ASSUMPTION_ERROR：证明假设错误。
- PROOF_DEPENDENCY_ERROR：证明依赖错误。
- PROOF_INCOMPLETENESS：证明不完整。
- PROOF_ARTIFACT_INVALIDITY：证明工件无效。

### 5.4 引擎风险

ENGINE_RISK：

- ENGINE_IMPLEMENTATION_DEFECT：验证引擎缺陷。
- ENGINE_ADAPTER_DEFECT：引擎适配器缺陷。
- ENGINE_CONFIGURATION_ERROR：引擎配置错误。
- ENGINE_VERSION_INCOMPATIBILITY：引擎版本不兼容。
- ENGINE_RESOURCE_LIMITATION：引擎资源限制。
- ENGINE_RESULT_INTERPRETATION_ERROR：引擎结果解释错误。

### 5.5 行为验证风险

BEHAVIOR_RISK：

- STATE_SPACE_INCOMPLETENESS：状态空间探索不完整。
- STATE_SPACE_EXPLOSION：状态空间爆炸。
- BOUNDARY_CONFIGURATION_ERROR：探索边界配置错误。
- FAIRNESS_ASSUMPTION_ERROR：公平性假设错误。
- DEADLOCK_UNDETECTED：死锁未被发现。
- LIVENESS_UNVERIFIED：活性属性未验证。
- CONCURRENCY_INTERLEAVING_OMISSION：并发交错遗漏。

### 5.6 转换与工程风险

TRANSFORMATION_ENGINEERING_RISK：

- TRANSFORMATION_RULE_ERROR：转换规则错误。
- SEMANTIC_PRESERVATION_FAILURE：语义保持失败。
- PROTOTYPE_TEMPLATE_DEFECT：Prototype 模板缺陷。
- GENERATED_PROJECT_DIVERGENCE：生成工程与模型不一致。
- BUILD_CONFIGURATION_DEFECT：构建配置缺陷。
- RUNTIME_CONFORMANCE_GAP：运行时符合性缺口。

### 5.7 治理风险

GOVERNANCE_RISK：

- UNMANAGED_ASSUMPTION：假设未治理。
- UNREVIEWED_AXIOM：公理未经审查。
- EVIDENCE_TAMPERING：证据被篡改。
- UNAUTHORIZED_RISK_ACCEPTANCE：未经授权接受风险。
- VERIFICATION_SCOPE_MANIPULATION：人为操纵验证范围。
- AUDIT_TRAIL_INCOMPLETENESS：审计记录不完整。

---

## 6. 风险元模型

### 6.1 VerificationRisk

```text
VerificationRisk
 ├── risk_id
 ├── title
 ├── description
 ├── risk_category
 ├── risk_source
 ├── affected_objects[]
 ├── triggering_conditions[]
 ├── likelihood
 ├── impact
 ├── uncertainty
 ├── inherent_risk
 ├── controls[]
 ├── mitigation_actions[]
 ├── residual_risk
 ├── risk_owner
 ├── status
 ├── evidence_refs[]
 ├── created_at
 └── updated_at
```

### 6.2 RiskSource

表示风险来源。

字段：

- source_id。
- source_type。
- source_reference。
- source_version。
- source_description。
- affected_scope。
- confidence。

### 6.3 RiskEvent

表示可能发生的风险事件。

字段：

- event_id。
- risk_id。
- event_description。
- preconditions。
- possible_consequences。
- detection_method。
- mitigation_method。

### 6.4 RiskControl

表示已有风险控制措施。

字段：

- control_id。
- control_type。
- description。
- implementation_status。
- effectiveness_evidence。
- responsible_party。

控制措施不能仅因被登记就被认定有效，必须具有适用的实施或验证证据。

### 6.5 RiskTreatment

表示风险处置方案。

字段：

- treatment_id。
- risk_id。
- treatment_strategy。
- action_items。
- owner。
- deadline。
- expected_residual_risk。
- status。

### 6.6 RiskAssessment

表示一次具体风险评估。

字段：

- assessment_id。
- target_id。
- assessment_method。
- assessment_scale。
- likelihood。
- impact。
- uncertainty。
- evidence_refs。
- assessor。
- assessed_at。
- assessment_version。

不同时间、不同评估方法产生的结果必须保留历史记录。

---

## 7. 风险评估模型

### 7.1 评估维度

风险评估至少包含：

1. 发生可能性。
2. 影响严重程度。
3. 不确定性。
4. 现有控制措施的有效性。
5. 风险暴露范围。

### 7.2 发生可能性

Likelihood 采用五级分类。

| 等级 | 标识 | 说明 |
|---|---|---|
| 1 | RARE | 极少发生 |
| 2 | UNLIKELY | 不太可能 |
| 3 | POSSIBLE | 可能发生 |
| 4 | LIKELY | 很可能发生 |
| 5 | ALMOST_CERTAIN | 极有可能发生 |

评估必须依据历史记录、工程数据、模型复杂度、工具成熟度或专家判断。

没有数据支持时，必须标记为 ESTIMATED，而不能伪装成统计概率。

### 7.3 影响严重程度

Impact 采用五级分类。

| 等级 | 标识 | 说明 |
|---|---|---|
| 1 | NEGLIGIBLE | 可忽略影响 |
| 2 | MINOR | 轻微影响 |
| 3 | MODERATE | 中等影响 |
| 4 | MAJOR | 重大影响 |
| 5 | CATASTROPHIC | 灾难性影响 |

影响可以来自：

- 业务损失。
- 数据完整性破坏。
- 安全边界失效。
- 关键流程不可用。
- 系统架构错误。
- 生成工程不可运行。
- 合规要求不满足。

影响等级应根据项目适用的风险政策定义，不允许直接把通用等级解释为某个固定货币损失。

### 7.4 不确定性

Uncertainty 采用三级分类：

| 等级 | 标识 | 说明 |
|---|---|---|
| 1 | LOW | 依据充分 |
| 2 | MEDIUM | 存在部分未知因素 |
| 3 | HIGH | 依据不足或模型认知不足 |

高不确定性意味着风险评估可信度较低。

不得通过降低可能性评分掩盖高不确定性。

### 7.5 基础风险评分

可使用以下初步评分模型：

\[
R_0=L\times I
\]

其中：

- \(L\)：发生可能性。
- \(I\)：影响严重程度。

基础分值范围为 1～25。

该模型用于初步排序，不代表经过校准的真实概率或期望损失。

### 7.6 不确定性修正

系统可以采用不确定性修正系数：

\[
R_u=R_0\times K_u
\]

建议：

| 不确定性 | 系数 |
|---|---:|
| LOW | 1.0 |
| MEDIUM | 1.1 |
| HIGH | 1.2 |

修正后的分值仅用于辅助排序。

不得将其解释为统计意义上的风险概率。

### 7.7 风险分级

| 分值 | 风险等级 | 标识 |
|---|---|---|
| 1～4 | LOW | LOW |
| 5～9 | MODERATE | MODERATE |
| 10～15 | HIGH | HIGH |
| 16～25 | CRITICAL | CRITICAL |

当存在影响等级为 5 的风险时，即使基础评分较低，也必须触发关键风险审查。

### 7.8 风险评估完整性

每个风险评分必须附带：

- 评估方法。
- 评估依据。
- 评估人员或规则版本。
- 不确定性说明。
- 适用范围。
- 评估时间。

没有足够依据时，风险等级应标记为 PROVISIONAL。

---

## 8. 风险优先级

### 8.1 优先级模型

验证优先级不应仅由风险分值决定。

还必须考虑：

- 关键属性等级。
- 验证依赖关系。
- 变更影响范围。
- 验证成本。
- 风险暴露时间。
- 验证任务是否阻塞其他任务。

### 8.2 Verification Priority

定义：

\[
VP=\langle R,C,D,B,U\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| R | Risk Level |
| C | Criticality |
| D | Dependency Impact |
| B | Blocking Impact |
| U | Uncertainty |

### 8.3 优先级分类

| 优先级 | 标识 | 说明 |
|---|---|---|
| P0 | IMMEDIATE | 必须立即处理 |
| P1 | VERY_HIGH | 最高优先级 |
| P2 | HIGH | 高优先级 |
| P3 | NORMAL | 正常优先级 |
| P4 | LOW | 低优先级 |

### 8.4 强制优先规则

以下情况必须至少进入 P1：

- 关键安全不变量未经验证。
- 关键权限边界没有形式化约束。
- 核心模型转换缺少必要的语义保持验证。
- 关键证明依赖存在未审查公理。
- 关键验证结果的证据可信度低于规定门槛。
- 验证证据与当前基线不一致。

如果风险可能造成不可接受的严重后果，必须进入 P0，并触发阻断策略。

### 8.5 依赖优先级

如果一个高风险证明义务依赖另一个未完成的证明义务，应优先分析依赖链。

系统应支持：

- 依赖拓扑排序。
- 关键路径分析。
- 依赖阻塞识别。
- 依赖风险传播。
- 依赖完成状态追踪。

---

## 9. 基于风险的验证策略

### 9.1 策略模型

Verification Strategy 根据风险等级、属性类型、模型规模、验证目标和可用引擎选择适当的验证方法。

定义：

\[
VS=\langle T,D,E,C,P,A\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| T | Verification Target |
| D | Verification Depth |
| E | Verification Engine Set |
| C | Coverage Criteria |
| P | Evidence Policy |
| A | Approval Requirements |

### 9.2 策略类型

| 策略 | 标识 | 适用情况 |
|---|---|---|
| 轻量验证 | LIGHTWEIGHT | 低风险结构和类型检查 |
| 标准验证 | STANDARD | 一般模型约束和属性验证 |
| 深度验证 | DEEP | 高风险属性和复杂模型 |
| 独立验证 | INDEPENDENT | 关键结论需要独立检查 |
| 组合验证 | COMBINED | 多种验证方法联合 |
| 持续验证 | CONTINUOUS | 持续变更的关键模型 |

### 9.3 风险与策略映射

| 风险等级 | 最低建议策略 |
|---|---|
| LOW | LIGHTWEIGHT 或 STANDARD |
| MODERATE | STANDARD |
| HIGH | DEEP |
| CRITICAL | DEEP + INDEPENDENT，必要时 COMBINED |

该映射是最低策略建议，不代表所有项目必须采用相同配置。

属性关键程度、监管要求和验证目标可以提高策略等级。

### 9.4 策略选择因素

策略选择器必须考虑：

1. 属性类型。
2. 语义可表达程度。
3. 引擎能力。
4. 证明义务复杂度。
5. 模型规模。
6. 状态空间规模。
7. 证据可信等级。
8. 运行资源。
9. 预计验证成本。
10. 验证目标所要求的结论强度。

### 9.5 多引擎策略

可以使用：

- 单引擎验证。
- 多引擎并行验证。
- 不同引擎顺序验证。
- 独立实现交叉验证。
- 证明工件独立检查。
- 模型检查与定理证明组合。

多引擎结果不能仅通过简单多数投票决定。

不同引擎可能采用不同语义、范围和假设，必须先确认结果可比较。

---

## 10. 验证深度模型

### 10.1 定义

Verification Depth 描述验证活动的严谨程度、覆盖范围和证据要求。

### 10.2 验证深度等级

| 等级 | 标识 | 内容 |
|---|---|---|
| D0 | BASIC | 基础结构检查 |
| D1 | STRUCTURAL | 结构和类型验证 |
| D2 | CONSTRAINT | 约束与逻辑验证 |
| D3 | BEHAVIORAL | 行为和状态空间验证 |
| D4 | FORMAL_PROOF | 机器可检查形式化证明 |
| D5 | INDEPENDENT_ASSURANCE | 独立检查及强化可信性验证 |

### 10.3 D0：基础结构检查

包括：

- 模型格式检查。
- 必填字段检查。
- 引用存在性检查。
- 基础结构完整性检查。

D0 不构成形式化证明。

### 10.4 D1：结构和类型验证

包括：

- 类型一致性。
- 关系约束。
- 元模型符合性。
- 引用完整性。
- 基数约束。

### 10.5 D2：约束和逻辑验证

包括：

- 约束可满足性。
- 不变量检查。
- 前置条件和后置条件。
- 逻辑蕴含。
- 模型一致性分析。

### 10.6 D3：行为验证

包括：

- 状态空间探索。
- Safety 检查。
- Liveness 检查。
- 死锁检测。
- 可达性分析。
- 并发行为分析。

必须声明状态空间边界和探索条件。

### 10.7 D4：形式化证明

包括：

- 机器可检查证明。
- 证明依赖检查。
- 证明项验证。
- 定理和引理依赖审查。
- 形式化语义一致性检查。

### 10.8 D5：独立可信性验证

包括：

- 独立证明检查器。
- 独立引擎交叉验证。
- 语义翻译检查。
- 完整依赖审查。
- 关键假设审查。
- 证据完整性检查。
- 复现或重放。

D5 不是数学意义上的绝对正确性保证。

### 10.9 深度与可信等级关系

Verification Depth 与 MLT-FV-009 的 Trust Level 是不同维度。

例如：

- D4 不自动意味着 T4。
- D5 也不自动意味着所有证明假设正确。
- T4 表示可信检查成熟度较高，不意味着验证目标范围无限。
- 深度提高不代表覆盖目标自动扩大。

系统必须分别记录：

- verification_depth。
- trust_level。
- coverage_results。
- verification_results。

---

## 11. 风险驱动的验证任务生成

### 11.1 生成流程

```text
Risk Identification
       |
       v
Risk Assessment
       |
       v
Risk Classification
       |
       v
Priority Assignment
       |
       v
Strategy Selection
       |
       v
Verification Depth Selection
       |
       v
Proof Obligation Planning
       |
       v
Verification Task Generation
       |
       v
Execution and Evidence
       |
       v
Residual Risk Assessment
```

### 11.2 任务生成规则

系统应根据：

- 风险等级。
- 属性类别。
- 验证依赖。
- 验证深度。
- 引擎能力。
- 覆盖目标。
- 证据要求。

自动生成验证任务计划。

### 11.3 任务分组

支持：

- RISK_CRITICAL_TASKS。
- PROPERTY_VERIFICATION_TASKS。
- SEMANTIC_VERIFICATION_TASKS。
- BEHAVIOR_VERIFICATION_TASKS。
- TRANSFORMATION_VERIFICATION_TASKS。
- INDEPENDENT_CHECK_TASKS。
- EVIDENCE_REVALIDATION_TASKS。

### 11.4 任务阻断

如果关键验证任务未完成，系统可以根据策略阻断：

- 模型基线冻结。
- Prototype 转换。
- 工程生成。
- 工程发布。
- 验证结论签发。

阻断范围必须由项目策略明确配置。

---

## 12. 验证资源分配

### 12.1 资源类型

验证资源包括：

- CPU 时间。
- 内存。
- 并行执行配额。
- 引擎执行时间。
- 人工审查时间。
- 独立验证资源。
- 存储空间。
- 外部工具和服务配额。

### 12.2 资源预算

Verification Budget 必须支持：

```text
VerificationBudget
 ├── budget_id
 ├── project_id
 ├── cpu_budget
 ├── memory_budget
 ├── execution_time_budget
 ├── parallelism_limit
 ├── human_review_budget
 ├── storage_budget
 ├── engine_quotas[]
 ├── priority_policy
 └── approval_policy
```

### 12.3 资源分配原则

1. 优先保障 P0 和 P1 任务。
2. 保障关键证明依赖。
3. 避免低价值任务长期占用资源。
4. 保留独立验证资源。
5. 记录资源耗用。
6. 对资源耗尽的任务保留失败或中断状态。
7. 不得将超时或资源耗尽解释为验证通过。

### 12.4 优化目标

在给定预算 \(B\) 下，选择验证任务集合 \(X\)，使风险降低效果最大化：

\[
\max_X \sum_{i\in X} \Delta R_i
\]

约束：

\[
\sum_{i\in X} Cost_i\leq B
\]

其中：

- \(\Delta R_i\)：任务预期风险降低量。
- \(Cost_i\)：任务资源成本。
- \(B\)：可用预算。

该优化模型属于资源规划工具，不得把预期风险降低量当作已实现的风险降低。

### 12.5 资源优化边界

系统不得仅依据历史执行速度降低关键任务的验证深度。

任何对强制验证要求的调整都必须经过策略审批。

---

## 13. 风险处置

### 13.1 处置类型

| 类型 | 标识 | 说明 |
|---|---|---|
| 风险消除 | AVOID | 消除风险来源 |
| 风险降低 | MITIGATE | 降低发生可能性或影响 |
| 风险转移 | TRANSFER | 将部分责任或影响转移 |
| 风险接受 | ACCEPT | 在明确条件下接受风险 |
| 持续监控 | MONITOR | 保留风险并持续监控 |

### 13.2 风险消除

例如：

- 删除错误转换规则。
- 修正语义定义。
- 消除不必要的外部依赖。
- 重新设计不合理的模型约束。

### 13.3 风险降低

例如：

- 增加形式化属性。
- 增加证明义务。
- 增加独立验证。
- 扩大状态空间探索。
- 增加证据检查。
- 改进语义映射。

### 13.4 风险转移

风险转移不能免除 Modlattice 对验证结果准确描述的责任。

外部工具供应商、验证服务或项目团队承担相应责任时，仍然必须记录其能力和信任边界。

### 13.5 风险接受

风险接受必须具备：

- 风险标识。
- 接受理由。
- 影响分析。
- 剩余风险等级。
- 适用范围。
- 有效期限。
- 接受主体。
- 审批记录。
- 后续监控要求。

关键风险必须遵循项目定义的升级审批机制。

Agent 不得代替有权主体批准风险接受。

---

## 14. 剩余风险管理

### 14.1 定义

Residual Risk 是实施风险控制措施后仍然存在的风险。

\[
R_{residual}=f(R_{inherent},Controls,Evidence)
\]

风险控制效果必须具有证据支持。

不能仅因为风险处置任务标记为 COMPLETED，就认定风险已经降低。

### 14.2 剩余风险评估

必须重新评估：

- 发生可能性。
- 影响严重程度。
- 不确定性。
- 控制措施有效性。
- 新增风险。
- 未覆盖范围。

### 14.3 剩余风险状态

| 状态 | 说明 |
|---|---|
| OPEN | 尚未处置 |
| MITIGATING | 正在降低风险 |
| ACCEPTED | 已授权接受 |
| MONITORING | 持续监控 |
| RESOLVED | 风险来源已消除并有证据 |
| REOPENED | 已关闭风险重新出现 |
| EXPIRED | 风险接受期限已过 |

### 14.4 风险接受有效期

风险接受必须支持有效期限。

出现以下情况时必须重新评估：

- 模型发生重大变化。
- 语义版本变化。
- 引擎或适配器版本变化。
- 假设发生变化。
- 验证证据失效。
- 项目风险政策变化。
- 接受期限到期。

### 14.5 剩余风险报告

报告必须说明：

1. 固有风险。
2. 已采取控制措施。
3. 控制有效性证据。
4. 剩余风险。
5. 未解决问题。
6. 风险接受记录。
7. 适用范围。
8. 后续监控要求。

---

## 15. 风险与覆盖率、可信度、充分性的关系

### 15.1 与 MLT-FV-009 的关系

可信度不足可能增加验证结论被误用的风险。

例如：

- 引擎版本未知。
- 语义翻译缺少验证。
- 证明工件无法独立检查。
- 证据与当前基线不匹配。

这些情况必须进入风险分析。

### 15.2 与 MLT-FV-011 的关系

覆盖缺口可能成为风险来源。

例如：

- 关键属性未覆盖。
- 状态空间探索边界不足。
- 关键假设未登记。
- 重要转换规则未验证。

但是，覆盖率不能直接作为风险分值。

必须结合影响、可能性和不确定性进行评估。

### 15.3 风险与充分性判定

风险策略可以规定：

- CRITICAL 风险未解决时不得判定 ADEQUATE。
- HIGH 风险必须具有明确的缓解措施。
- 未验证关键属性必须阻断充分性判定。
- 已接受风险必须明确说明充分性结论的条件和限制。

具体门槛由项目级 Adequacy Profile 定义。

---

## 16. 风险变化与持续监控

### 16.1 触发事件

以下变化应触发风险重新评估：

- 模型新增或删除元素。
- 形式化属性发生变化。
- 证明义务依赖变化。
- 语义定义变化。
- 验证引擎升级。
- 验证适配器变化。
- 状态空间边界变化。
- 假设变化。
- 证据失效。
- Prototype 模板变化。
- 工程生成链变化。

### 16.2 风险传播

风险可以通过依赖关系传播。

例如：

```text
Semantic Translation Defect
          |
          v
Formal Model Interpretation
          |
          v
Proof Obligation
          |
          v
Verification Result
          |
          v
Trust Assessment
          |
          v
Engineering Decision
```

上游语义风险可能影响下游所有相关证明结论。

系统必须支持依赖图上的风险影响分析。

### 16.3 风险重评估

风险变化必须记录：

- 原始评估。
- 新评估。
- 变化原因。
- 关联变更。
- 受影响验证结果。
- 处置措施。
- 审批记录。

---

## 17. 风险分析报告

### 17.1 报告元模型

```text
VerificationRiskReport
 ├── report_id
 ├── project_id
 ├── model_baseline
 ├── verification_scope
 ├── assessment_policy
 ├── risk_summary
 ├── risk_register[]
 ├── risk_distribution
 ├── critical_risks[]
 ├── priority_tasks[]
 ├── mitigation_actions[]
 ├── residual_risks[]
 ├── accepted_risks[]
 ├── coverage_gaps[]
 ├── trust_findings[]
 ├── resource_plan
 ├── limitations[]
 └── generated_at
```

### 17.2 报告内容

至少包含：

1. 风险评估范围。
2. 风险识别方法。
3. 风险分类。
4. 风险分级。
5. 风险优先级。
6. 风险缓解措施。
7. 验证策略。
8. 验证深度。
9. 资源分配计划。
10. 剩余风险。
11. 风险接受情况。
12. 关联覆盖缺口。
13. 证据可信度。
14. 结论限制。

### 17.3 风险分布

必须支持按以下维度统计：

- 风险类别。
- 风险等级。
- 模型对象。
- 形式化属性。
- 验证引擎。
- 项目阶段。
- 责任主体。
- 风险状态。

---

## 18. Agent 与自动化治理

### 18.1 Agent 可以执行的操作

Agent 可以：

- 识别潜在风险。
- 推荐风险分类。
- 根据配置提出初步风险评分。
- 分析风险依赖。
- 推荐验证优先级。
- 推荐验证策略。
- 推荐验证深度。
- 制定资源计划草案。
- 识别风险缓解措施。
- 生成剩余风险报告。
- 提醒风险接受期限。

### 18.2 Agent 禁止行为

Agent 不得：

1. 将估计概率伪装成统计概率。
2. 未经证据降低风险等级。
3. 为节省资源降低强制验证深度。
4. 将 UNKNOWN 解释为低风险。
5. 将资源耗尽解释为验证成功。
6. 自动接受关键剩余风险。
7. 删除风险历史记录。
8. 隐藏验证策略降级。
9. 将风险处置完成等同于风险消除。
10. 将低风险结论解释为模型正确性证明。

### 18.3 自动策略调整

Agent 可以提出策略调整建议。

涉及以下内容时必须经过规则校验和授权：

- 降低验证深度。
- 删除强制验证任务。
- 缩小验证范围。
- 降低证据可信等级要求。
- 接受 HIGH 或 CRITICAL 剩余风险。

---

## 19. 核心服务接口

### 19.1 Risk Identification

| 接口 | 职责 |
|---|---|
| identify_verification_risks | 识别验证风险 |
| register_verification_risk | 登记风险 |
| classify_verification_risk | 分类风险 |
| analyze_risk_sources | 分析风险来源 |
| analyze_risk_dependencies | 分析风险依赖 |

### 19.2 Risk Assessment

| 接口 | 职责 |
|---|---|
| assess_verification_risk | 评估验证风险 |
| calculate_risk_score | 计算风险评分 |
| classify_risk_level | 判定风险等级 |
| assign_verification_priority | 分配验证优先级 |
| compare_risk_assessments | 比较风险评估 |

### 19.3 Strategy Planning

| 接口 | 职责 |
|---|---|
| create_verification_strategy | 创建验证策略 |
| select_verification_depth | 选择验证深度 |
| generate_risk_based_plan | 生成风险驱动计划 |
| allocate_verification_resources | 分配验证资源 |
| optimize_verification_schedule | 优化验证计划 |

### 19.4 Risk Treatment

| 接口 | 职责 |
|---|---|
| create_risk_treatment | 创建风险处置方案 |
| execute_risk_mitigation | 执行风险缓解 |
| assess_residual_risk | 评估剩余风险 |
| request_risk_acceptance | 申请风险接受 |
| approve_risk_acceptance | 审批风险接受 |
| monitor_verification_risk | 监控验证风险 |

### 19.5 Reporting

| 接口 | 职责 |
|---|---|
| generate_risk_report | 生成风险报告 |
| get_verification_risk_register | 获取风险登记表 |
| get_risk_priority_queue | 获取风险优先级队列 |
| analyze_risk_impact | 分析风险影响 |
| compare_residual_risk | 比较剩余风险 |

---

## 20. 非目标

本规范不负责：

1. 提供适用于所有行业的统一风险概率。
2. 将通用风险评分解释为真实统计概率。
3. 证明低风险对象不存在缺陷。
4. 代替专业安全、隐私和合规风险评估。
5. 代替项目管理中的全部风险管理活动。
6. 自动批准所有风险接受。
7. 自动降低强制验证要求。
8. 将资源优化结果解释为验证正确性。
9. 仅凭风险评分判断证明是否成立。
10. 将风险接受解释为技术问题已经解决。

---

## 21. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持统一验证风险模型 |
| AC-002 | 支持模型风险识别 |
| AC-003 | 支持语义风险识别 |
| AC-004 | 支持属性与证明风险识别 |
| AC-005 | 支持引擎风险识别 |
| AC-006 | 支持行为验证风险识别 |
| AC-007 | 支持转换和工程风险识别 |
| AC-008 | 支持治理风险识别 |
| AC-009 | 支持风险来源追踪 |
| AC-010 | 支持可能性评估 |
| AC-011 | 支持影响评估 |
| AC-012 | 支持不确定性评估 |
| AC-013 | 支持风险分级 |
| AC-014 | 支持关键风险强制升级 |
| AC-015 | 支持验证优先级计算 |
| AC-016 | 支持风险驱动策略选择 |
| AC-017 | 支持 D0～D5 验证深度配置 |
| AC-018 | 支持风险与可信等级关联 |
| AC-019 | 支持风险与覆盖缺口关联 |
| AC-020 | 支持验证任务自动规划 |
| AC-021 | 支持验证资源预算 |
| AC-022 | 支持风险处置记录 |
| AC-023 | 支持剩余风险重新评估 |
| AC-024 | 支持风险接受审批 |
| AC-025 | 支持风险接受有效期 |
| AC-026 | 支持风险变化重新评估 |
| AC-027 | 支持风险依赖传播 |
| AC-028 | 支持风险报告生成 |
| AC-029 | 支持风险历史审计 |
| AC-030 | 不允许未经授权接受关键风险 |
| AC-031 | 不允许将 UNKNOWN 解释为低风险 |
| AC-032 | 不允许将资源耗尽解释为验证通过 |
| AC-033 | 不允许未经批准降低强制验证深度 |
| AC-034 | 不允许删除风险历史以改善风险统计 |

### 21.1 必须通过的场景测试

**场景 A：关键属性风险识别**

- 创建具有安全约束的模型。
- 定义关键安全属性。
- 不执行该属性验证。
- 系统必须识别关键验证缺口并提升风险优先级。

**场景 B：语义翻译风险**

- 创建模型语义到验证引擎的映射。
- 将映射标记为未经验证。
- 分析受影响的证明义务。
- 系统必须识别语义风险传播。

**场景 C：状态空间不完整风险**

- 设置有限探索深度。
- 执行状态空间探索。
- 存在未探索状态。
- 系统必须识别探索边界并评估相关风险。

**场景 D：验证策略选择**

- 创建不同风险等级的验证对象。
- 分别设置 LOW、MODERATE、HIGH、CRITICAL。
- 选择相应验证策略。
- 确认关键对象不会因默认轻量策略而跳过必要验证。

**场景 E：验证资源不足**

- 设置有限资源预算。
- 创建多个验证任务。
- 使关键任务与普通任务竞争资源。
- 验证资源调度优先保障关键任务。
- 资源不足时不得将未执行任务标记为成功。

**场景 F：剩余风险评估**

- 创建固有风险。
- 添加风险控制措施。
- 提供控制有效性证据。
- 重新评估剩余风险。
- 确认风险降低具有明确依据。

**场景 G：风险接受**

- 创建 HIGH 或 CRITICAL 风险。
- 提交风险接受申请。
- 验证权限和审批规则。
- 未经授权不得进入 ACCEPTED 状态。
- 期限到期后必须重新评估。

**场景 H：风险变化传播**

- 修改关键语义定义。
- 识别相关模型、属性和证明义务。
- 重新评估关联风险。
- 确认旧风险结论不会无条件继续有效。

---

## 22. 架构决策记录

### ADR-FV-085：采用统一验证风险模型

决定：所有形式化验证风险必须使用统一风险模型登记。

理由：不同验证环节的风险需要统一追踪和治理。

### ADR-FV-086：风险评估采用多维度模型

决定：风险评估综合可能性、影响和不确定性。

理由：单一风险分值无法完整表达风险性质。

### ADR-FV-087：关键风险具有强制升级机制

决定：涉及关键安全属性、语义可信性和证明完整性的风险必须进入强制审查流程。

理由：关键风险不能被普通平均评分掩盖。

### ADR-FV-088：采用风险驱动验证策略

决定：验证方法和资源投入应根据风险、属性类别和目标要求进行选择。

理由：不同验证对象需要不同验证强度。

### ADR-FV-089：定义独立验证深度模型

决定：使用 D0～D5 表示验证深度，并与 MLT-FV-009 的 T0～T4 可信等级分离。

理由：验证深度与结果可信度不是同一概念。

### ADR-FV-090：风险评分不代表统计概率

决定：基础风险评分仅作为风险排序和策略辅助工具。

理由：缺少真实概率数据时，不能将主观评分伪装为统计结论。

### ADR-FV-091：剩余风险必须重新评估

决定：风险控制措施完成后必须依据有效证据重新评估剩余风险。

理由：措施完成不代表风险自动消失。

### ADR-FV-092：关键风险接受必须授权

决定：Agent 不得自行批准关键风险接受。

理由：风险接受涉及工程责任和治理权限。

---

## 23. 本规范冻结原则

1. 风险评估与形式化证明必须分离。
2. 风险评分必须具有明确依据。
3. 风险等级不能代替验证结果。
4. 验证优先级必须考虑风险和依赖关系。
5. 验证策略必须支持风险驱动。
6. 验证深度与可信等级必须分别管理。
7. 关键风险不能被整体平均分掩盖。
8. 验证资源不足不得导致虚假通过。
9. 风险缓解必须具有有效性证据。
10. 剩余风险必须重新评估。
11. 关键风险接受必须经过授权。
12. 风险变化必须触发关联验证策略重新评估。

---

## 24. 后续规范规划

下一份：

**MLT-FV-013《形式化验证增量分析与变更影响规范》**

英文名称：

Formal Verification Incremental Analysis and Change Impact Specification

重点研究：

- Model Change Detection。
- Semantic Change Analysis。
- Property Impact Analysis。
- Proof Dependency Impact。
- Evidence Invalidation。
- Incremental Verification。
- Verification Reuse。
- Proof Reuse。
- Change-Based Verification Planning。
- Baseline Comparison。
- Regression Verification。

核心问题：

**当模型、语义、属性、转换规则或验证环境发生变化时，Modlattice 如何准确识别受影响的证明义务，复用仍然有效的验证结果，并避免重复执行不必要的验证任务。**