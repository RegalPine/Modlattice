# MLT-FV-014：形式化验证生命周期与治理规范

**Formal Verification Lifecycle and Governance Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-014 |
| 规范名称 | 形式化验证生命周期与治理规范 |
| 英文名称 | Formal Verification Lifecycle and Governance Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-013 |
| 核心领域 | Verification Lifecycle、Governance、Verification Gate、Baseline Governance、Release Approval |

---

## 2. 规范目标

本规范定义 Modlattice 形式化验证能力的完整生命周期、治理角色、阶段门禁、审批机制、验证基线、例外管理和发布准则。

核心目标：

1. 建立统一的形式化验证生命周期。
2. 定义各验证阶段的输入、处理活动和输出。
3. 建立 Verification Gate 阶段门禁机制。
4. 建立验证策略和验证政策管理机制。
5. 建立模型与验证基线治理机制。
6. 建立验证审批和责任分离机制。
7. 建立验证例外及豁免管理机制。
8. 建立验证审计和治理报告机制。
9. 建立形式化验证与工程生成、发布之间的治理关系。
10. 建立可持续演进的验证治理体系。

### 2.1 核心问题

前序规范已经定义了形式化验证所需的技术能力，但完整的验证系统还需要解决治理问题：

- 什么时候启动形式化验证？
- 哪些对象必须进入验证？
- 谁负责定义验证目标？
- 谁负责确认形式化语义？
- 谁负责审批验证策略？
- 哪些条件满足后才能进入下一阶段？
- 哪些验证结论可以支持工程生成？
- 哪些结论可以支持项目发布？
- 如何处理验证失败和验证例外？
- 如何保证审批、证据和责任可追踪？

### 2.2 核心原则

**形式化验证不仅是一个技术执行过程，也是一个具有明确责任、准入条件、证据要求和决策边界的工程治理过程。**

验证系统可以自动执行技术检查，但不能自动替代所有治理审批和业务风险决策。

---

## 3. 基本术语

| 术语 | 定义 |
|---|---|
| Verification Lifecycle | 验证生命周期 |
| Verification Phase | 验证阶段 |
| Verification Gate | 验证阶段门禁 |
| Verification Policy | 验证政策 |
| Verification Baseline | 验证基线 |
| Verification Approval | 验证审批 |
| Verification Exception | 验证例外 |
| Verification Waiver | 验证豁免 |
| Verification Governance | 验证治理 |
| Verification Authority | 验证决策权限 |
| Verification Audit | 验证审计 |
| Verification Release | 验证发布 |
| Verification Sign-off | 验证签署 |
| Governance Role | 治理角色 |
| Governance Evidence | 治理证据 |

---

## 4. 生命周期总体模型

### 4.1 生命周期定义

形式化验证生命周期表示从验证需求提出，到验证目标确定、模型准备、属性定义、证明执行、证据审查、充分性评估、工程决策和后续监控的完整过程。

定义：

\[
VL=\langle P,G,B,E,A,R\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| P | Verification Phases |
| G | Verification Gates |
| B | Verification Baselines |
| E | Verification Evidence |
| A | Approval Records |
| R | Governance Rules |

### 4.2 生命周期阶段

| 阶段 | 标识 | 主要活动 |
|---|---|---|
| 验证启动 | INITIATION | 建立验证任务和责任 |
| 验证范围定义 | SCOPE_DEFINITION | 定义对象、目标和边界 |
| 模型准备 | MODEL_PREPARATION | 检查模型和语义 |
| 属性定义 | PROPERTY_DEFINITION | 定义形式化属性 |
| 验证规划 | VERIFICATION_PLANNING | 生成证明义务和策略 |
| 验证执行 | VERIFICATION_EXECUTION | 调用验证引擎 |
| 证据审查 | EVIDENCE_REVIEW | 检查证据和可信度 |
| 充分性评估 | ADEQUACY_ASSESSMENT | 评估覆盖和充分性 |
| 验证签署 | VERIFICATION_SIGNOFF | 审批验证结论 |
| 工程准入 | ENGINEERING_GATE | 决定是否允许后续工程活动 |
| 持续监控 | CONTINUOUS_MONITORING | 监控变化和失效 |

### 4.3 生命周期关系

```text
INITIATION
    |
    v
SCOPE_DEFINITION
    |
    v
MODEL_PREPARATION
    |
    v
PROPERTY_DEFINITION
    |
    v
VERIFICATION_PLANNING
    |
    v
VERIFICATION_EXECUTION
    |
    v
EVIDENCE_REVIEW
    |
    v
ADEQUACY_ASSESSMENT
    |
    v
VERIFICATION_SIGNOFF
    |
    v
ENGINEERING_GATE
    |
    v
CONTINUOUS_MONITORING
    |
    +----> Change Impact Analysis
                |
                v
          Incremental Verification
                |
                v
          New Verification Baseline
```

生命周期支持必要的回退、重审和重新执行。

不能把所有项目强制限定为单向线性流程。

---

## 5. 验证生命周期对象

### 5.1 VerificationLifecycle

```text
VerificationLifecycle
 ├── lifecycle_id
 ├── project_id
 ├── verification_object
 ├── lifecycle_profile
 ├── current_phase
 ├── current_gate
 ├── verification_policy
 ├── verification_baseline
 ├── verification_scope
 ├── verification_strategy
 ├── risk_profile
 ├── coverage_profile
 ├── adequacy_profile
 ├── trust_profile
 ├── approval_records[]
 ├── exception_records[]
 ├── audit_records[]
 ├── lifecycle_status
 ├── created_at
 └── updated_at
```

### 5.2 VerificationPhase

字段：

- phase_id。
- phase_type。
- phase_status。
- entry_criteria。
- required_activities。
- required_outputs。
- exit_criteria。
- responsible_role。
- approval_requirement。
- started_at。
- completed_at。

### 5.3 VerificationGate

字段：

- gate_id。
- gate_type。
- gate_policy。
- evaluation_scope。
- required_conditions。
- evaluation_result。
- blocking_findings。
- approval_records。
- decision。
- decided_at。

### 5.4 VerificationDecision

统一决策对象：

- decision_id。
- decision_type。
- decision_subject。
- decision_result。
- decision_reason。
- supporting_evidence。
- decision_policy。
- decision_authority。
- decision_timestamp。
- expiration_condition。

---

## 6. 验证生命周期阶段定义

### 6.1 阶段一：验证启动

目标：建立形式化验证的正式工作上下文。

输入：

- 项目标识。
- 待验证模型。
- 验证需求。
- 初始风险信息。
- 项目约束。

活动：

1. 创建 VerificationLifecycle。
2. 确定验证发起人。
3. 确定验证目标。
4. 识别关键业务和技术约束。
5. 初步识别验证风险。
6. 指定验证责任人。
7. 关联适用验证政策。

输出：

- VerificationLifecycle。
- VerificationInitiationRecord。
- InitialRiskAssessment。

准入条件：

- 项目和验证对象可识别。
- 验证目标具有明确来源。
- 责任主体明确。

### 6.2 阶段二：验证范围定义

目标：明确验证对象、边界和排除项。

活动：

1. 确定模型集合。
2. 确定形式化验证目标。
3. 确定属性范围。
4. 确定证明义务范围。
5. 确定验证环境。
6. 确定跨模型依赖。
7. 登记范围排除项。
8. 建立需求到验证目标的追踪关系。

输出：

- VerificationScope。
- VerificationTarget。
- ScopeExclusion。
- InitialTraceabilityMatrix。

准入条件：

- 关键验证对象已识别。
- 排除项具有理由。
- 范围具有明确版本和基线。

### 6.3 阶段三：模型准备

目标：确保模型具备进入形式化验证的基础条件。

活动：

- 模型结构检查。
- 类型检查。
- 引用完整性检查。
- 语义定义检查。
- 模型一致性分析。
- 模型依赖检查。
- 模型版本冻结。

输出：

- ModelValidationReport。
- SemanticDefinition。
- ModelBaseline。
- ModelReadinessAssessment。

禁止事项：

不能将模型结构检查通过解释为形式化证明完成。

### 6.4 阶段四：属性定义

目标：建立可执行、可追踪的形式化验证目标。

活动：

1. 定义 Formal Property。
2. 指定属性作用范围。
3. 指定形式化表达式。
4. 定义必要假设。
5. 定义公理依赖。
6. 识别属性间依赖。
7. 生成 Proof Obligation。
8. 检查形式化程度。

输出：

- FormalPropertySet。
- AssumptionRegister。
- AxiomRegister。
- ProofObligationSet。

关键属性缺失时不得进入完整验证规划阶段。

### 6.5 阶段五：验证规划

目标：生成风险驱动的验证策略和执行计划。

活动：

- 风险评估。
- 验证优先级分配。
- 验证深度选择。
- 引擎能力匹配。
- 证明义务分解。
- 资源预算。
- 证据要求定义。
- 验证任务排序。

输出：

- VerificationStrategy。
- VerificationPlan。
- VerificationBudget。
- VerificationSchedule。

规划必须符合 MLT-FV-005 和 MLT-FV-012。

### 6.6 阶段六：验证执行

目标：执行验证任务并产生可追踪结果。

活动：

- 结构验证。
- 类型验证。
- 约束求解。
- 模型一致性证明。
- 行为和时序验证。
- 精化与转换证明。
- 定理证明。
- 独立验证。

输出：

- VerificationResult。
- Counterexample。
- ProofArtifact。
- ExecutionLog。
- VerificationEvidence。

执行失败、超时或资源耗尽必须保留真实状态。

### 6.7 阶段七：证据审查

目标：检查验证结论的证据是否可信、完整和适用。

审查内容：

- 证据完整性。
- Baseline 一致性。
- 语义版本一致性。
- 验证引擎版本。
- 适配器版本。
- 参数和环境。
- 证明依赖。
- 假设和公理。
- 独立检查结果。
- 证据来源和审计记录。

输出：

- EvidenceReviewReport。
- TrustAssessment。
- EvidenceValidityAssessment。

本阶段遵循 MLT-FV-009。

### 6.8 阶段八：充分性评估

目标：判断现有验证活动是否足以支持指定决策。

评估内容：

- 目标覆盖率。
- 属性覆盖率。
- 证明义务覆盖率。
- 语义覆盖。
- 行为覆盖。
- 状态空间覆盖。
- 假设治理。
- 剩余风险。
- 证据可信度。
- 未解决缺口。

输出：

- VerificationAdequacyReport。
- CoverageReport。
- ResidualRiskReport。

必须区分：

- 已完成验证。
- 已经证明。
- 已覆盖但未证明。
- 未覆盖。
- 无法判断。

### 6.9 阶段九：验证签署

目标：由授权主体对验证结论和限制条件进行正式确认。

签署内容：

- 验证范围。
- 验证基线。
- 主要验证结论。
- 可信等级。
- 覆盖结果。
- 充分性结果。
- 未解决问题。
- 剩余风险。
- 风险接受记录。
- 结论适用条件。

输出：

- VerificationSignoff。
- VerificationDecision。
- VerificationReleaseCandidate。

签署不是对系统绝对正确性的保证，而是对特定基线、特定范围和特定证据条件下验证结论的正式确认。

### 6.10 阶段十：工程准入

目标：决定验证结果是否允许支持后续工程活动。

可能的工程活动：

- Prototype 转换。
- 项目初始化。
- 代码生成。
- 工程构建。
- 自动化测试。
- 运行时检查。
- 工程发布。

输出：

- EngineeringGateDecision。
- EngineeringConformanceReport。
- ApprovedBaseline。

工程准入必须结合 MLT-FV-010。

### 6.11 阶段十一：持续监控

目标：保持验证结论在后续生命周期中的适用性。

监控对象：

- 模型变更。
- 语义变更。
- 属性变更。
- 假设变化。
- 公理变化。
- 引擎变化。
- 证据失效。
- 风险变化。
- 工程运行反馈。

发生变化后，启动 MLT-FV-013 的变更影响分析和增量验证。

---

## 7. Verification Gate 门禁体系

### 7.1 门禁定义

Verification Gate 是验证生命周期阶段转换时必须满足的准入条件集合。

门禁结果必须具有可追踪的依据。

### 7.2 门禁分类

| 门禁 | 标识 | 检查内容 |
|---|---|---|
| 启动门禁 | GATE-INIT | 验证任务和责任明确 |
| 范围门禁 | GATE-SCOPE | 范围、基线和排除项明确 |
| 模型门禁 | GATE-MODEL | 模型和语义达到准备要求 |
| 属性门禁 | GATE-PROPERTY | 关键属性和假设定义完成 |
| 规划门禁 | GATE-PLAN | 策略、资源和证明义务准备完成 |
| 执行门禁 | GATE-EXECUTION | 强制验证任务完成 |
| 证据门禁 | GATE-EVIDENCE | 关键证据可信且有效 |
| 充分性门禁 | GATE-ADEQUACY | 充分性满足项目准则 |
| 签署门禁 | GATE-SIGNOFF | 授权主体完成签署 |
| 工程门禁 | GATE-ENGINEERING | 满足工程准入条件 |

### 7.3 门禁结果

| 结果 | 标识 | 说明 |
|---|---|---|
| 通过 | PASS | 满足门禁条件 |
| 有条件通过 | CONDITIONAL_PASS | 满足明确条件后允许继续 |
| 不通过 | FAIL | 存在阻断问题 |
| 阻塞 | BLOCKED | 缺少必要输入或依赖 |
| 未评估 | NOT_EVALUATED | 尚未执行检查 |
| 豁免通过 | WAIVED | 经过正式授权豁免 |

### 7.4 门禁规则

1. 门禁必须绑定明确策略版本。
2. 门禁必须绑定当前验证基线。
3. 门禁条件必须可审计。
4. CONDITIONAL_PASS 必须有条件和有效期限。
5. FAIL 不得自动转换为 PASS。
6. BLOCKED 不得解释为通过。
7. WAIVED 必须有正式豁免记录。
8. 关键安全门禁不得由 Agent 自行豁免。

### 7.5 门禁依赖

后续门禁不得在必要前置门禁未通过时直接执行。

特殊情况下允许并行开展非依赖活动，但不能提前签署或发布依赖未完成结果的结论。

---

## 8. 验证政策管理

### 8.1 VerificationPolicy

VerificationPolicy 是项目或组织定义的验证治理规则集合。

```text
VerificationPolicy
 ├── policy_id
 ├── policy_name
 ├── policy_version
 ├── applicable_scope
 ├── required_properties[]
 ├── minimum_verification_depth
 ├── minimum_trust_level
 ├── minimum_coverage_criteria
 ├── adequacy_criteria
 ├── risk_thresholds
 ├── required_engines[]
 ├── evidence_requirements[]
 ├── approval_requirements[]
 ├── exception_rules[]
 ├── release_conditions[]
 ├── effective_from
 ├── effective_until
 └── status
```

### 8.2 政策层级

支持：

- ORGANIZATION_POLICY。
- PROJECT_POLICY。
- DOMAIN_POLICY。
- MODEL_POLICY。
- VERIFICATION_CAMPAIGN_POLICY。

### 8.3 政策优先级

当多个政策同时适用时：

1. 识别所有适用政策。
2. 检查是否存在明确的优先级。
3. 检查要求是否冲突。
4. 采用已批准的冲突解决规则。
5. 无法解决时阻断相关门禁。

不得默认通过选择较宽松的政策解决冲突。

### 8.4 政策版本管理

政策发生变化时必须：

- 创建新版本。
- 保留旧版本。
- 记录生效范围。
- 评估在途验证任务。
- 评估已有验证签署。
- 决定是否需要重新验证。

不得静默修改已经用于签署的政策版本。

---

## 9. 验证基线治理

### 9.1 VerificationBaseline

验证基线是可复现验证结论的核心上下文。

必须包括：

- 模型集合及版本。
- 形式化语义版本。
- 属性集合版本。
- 证明义务版本。
- 假设集合。
- 公理集合。
- 转换规则版本。
- 验证引擎及适配器版本。
- 验证参数。
- 验证环境。
- 验证政策版本。
- 证据清单。

### 9.2 基线状态

| 状态 | 说明 |
|---|---|
| DRAFT | 草稿 |
| PREPARED | 已准备 |
| FROZEN | 已冻结 |
| APPROVED | 已批准 |
| SUPERSEDED | 已被新基线替代 |
| INVALIDATED | 已失效 |
| ARCHIVED | 已归档 |

### 9.3 基线冻结

冻结必须明确：

- 冻结范围。
- 对象版本。
- 内容哈希。
- 依赖版本。
- 语义版本。
- 政策版本。
- 冻结主体。
- 冻结时间。

### 9.4 基线变更

冻结后的基线不能原地修改。

必须通过新 Baseline 表达变更。

新基线建立后，历史基线继续保留。

### 9.5 基线与验证结果

每个正式验证结果必须绑定一个明确的验证基线，或者明确记录其适用的上下文组合。

不得将不同基线的结果混合成一个未经说明的统一验证结论。

---

## 10. 治理角色与责任

### 10.1 角色定义

| 角色 | 标识 | 主要职责 |
|---|---|---|
| 验证发起人 | VERIFICATION_SPONSOR | 提出验证目标和业务需求 |
| 模型负责人 | MODEL_OWNER | 对模型内容负责 |
| 语义负责人 | SEMANTIC_OWNER | 对语义定义负责 |
| 验证负责人 | VERIFICATION_LEAD | 对验证计划和执行负责 |
| 验证工程师 | VERIFICATION_ENGINEER | 执行验证活动 |
| 证据审查人 | EVIDENCE_REVIEWER | 审查验证证据 |
| 风险负责人 | RISK_OWNER | 管理风险及处置 |
| 审批人 | APPROVER | 批准相关治理决策 |
| 发布负责人 | RELEASE_AUTHORITY | 决定工程发布准入 |
| 审计人员 | AUDITOR | 检查治理过程和审计记录 |

一个用户可以承担多个角色，但对于需要独立审查的关键决策，必须遵守职责分离策略。

### 10.2 职责分离

以下事项应支持独立审查：

- 关键属性的定义与批准。
- 关键风险的评估与接受。
- 证明工件的生成与独立检查。
- 验证执行与证据审查。
- 例外申请与例外批准。
- 验证签署与工程发布批准。

是否必须由不同人员承担，由项目治理政策决定。

### 10.3 Agent 角色

Agent 可以承担：

- 验证分析助手。
- 属性建模助手。
- 证明义务生成助手。
- 验证策略规划助手。
- 证据整理助手。
- 风险分析助手。
- 审计报告生成助手。

Agent 不自动拥有组织审批权。

---

## 11. 验证审批与签署

### 11.1 ApprovalRequest

```text
ApprovalRequest
 ├── request_id
 ├── approval_type
 ├── lifecycle_id
 ├── baseline_id
 ├── policy_version
 ├── decision_subject
 ├── supporting_evidence[]
 ├── required_approvers[]
 ├── approval_deadline
 ├── status
 └── created_at
```

### 11.2 审批类型

- SCOPE_APPROVAL。
- MODEL_BASELINE_APPROVAL。
- STRATEGY_APPROVAL。
- EXCEPTION_APPROVAL。
- RISK_ACCEPTANCE_APPROVAL。
- ADEQUACY_APPROVAL。
- VERIFICATION_SIGNOFF。
- ENGINEERING_RELEASE_APPROVAL。

### 11.3 审批状态

- PENDING。
- APPROVED。
- REJECTED。
- WITHDRAWN。
- EXPIRED。
- SUPERSEDED。

### 11.4 签署条件

正式验证签署至少需要：

1. 明确的验证基线。
2. 明确的验证范围。
3. 明确的适用政策。
4. 关键验证任务完成。
5. 关键证据审查通过。
6. 充分性评估完成。
7. 未解决风险已披露。
8. 所有有效例外已登记。
9. 审批主体具有相应权限。

### 11.5 签署声明

验证签署必须明确声明：

- 结论针对哪个 Baseline。
- 结论覆盖哪些对象。
- 使用哪些形式化语义。
- 采用哪些验证策略。
- 达到什么验证深度。
- 证据可信等级是什么。
- 哪些属性已证明。
- 哪些属性尚未证明。
- 哪些风险仍然存在。
- 哪些条件限制结论适用范围。

---

## 12. 验证例外与豁免管理

### 12.1 VerificationException

例外表示在明确条件下偏离默认验证政策。

例外不意味着技术要求已经满足。

### 12.2 例外类型

- TEMPORARY_EXCEPTION。
- SCOPE_EXCEPTION。
- ENGINE_EXCEPTION。
- RESOURCE_EXCEPTION。
- EVIDENCE_EXCEPTION。
- POLICY_EXCEPTION。

### 12.3 VerificationWaiver

豁免表示经过正式授权，不执行特定的政策要求。

豁免必须具备：

- waiver_id。
- applicable_policy。
- waived_requirement。
- affected_scope。
- justification。
- impact_analysis。
- residual_risk。
- compensating_controls。
- approver。
- effective_period。
- review_condition。

### 12.4 豁免限制

以下要求原则上不得通过普通例外机制绕过：

- 法律或监管强制要求。
- 项目定义的不可豁免安全控制。
- 关键权限边界验证。
- 关键证据完整性要求。
- 必须执行的独立检查。

如果项目策略允许特定例外，也必须明确其授权主体和适用边界。

### 12.5 例外生命周期

```text
REQUESTED
    |
    v
IMPACT_ASSESSED
    |
    v
UNDER_REVIEW
    |
    +----> REJECTED
    |
    v
APPROVED
    |
    v
ACTIVE
    |
    v
EXPIRED / REVOKED / CLOSED
```

### 12.6 例外审计

所有例外必须保留：

- 申请记录。
- 审查意见。
- 审批记录。
- 补偿措施。
- 有效期。
- 复审结果。
- 撤销原因。

---

## 13. 验证发布治理

### 13.1 Verification Release

验证发布是指将指定 Baseline 的验证结论作为正式工程决策依据进行发布和归档。

### 13.2 发布条件

至少需要：

- 验证签署完成。
- 适用门禁通过。
- 证据完整。
- 充分性满足发布政策。
- 剩余风险符合接受条件。
- 有效例外全部登记。
- 审计信息完整。

### 13.3 发布状态

| 状态 | 说明 |
|---|---|
| DRAFT | 草稿 |
| CANDIDATE | 候选 |
| APPROVED | 已批准 |
| RELEASED | 已发布 |
| WITHDRAWN | 已撤回 |
| SUPERSEDED | 已被替代 |

### 13.4 发布撤回

以下情况可以触发撤回：

- 发现关键证明错误。
- 发现语义定义错误。
- 证据完整性失败。
- 关键假设失效。
- 验证结果与当前基线不一致。
- 风险超出批准范围。
- 发现未经授权的验证政策变更。

### 13.5 发布边界

验证发布不等同于软件产品发布。

验证发布只确认特定验证基线的结论和治理状态。

软件工程的构建、测试、运行和部署仍然需要遵循各自的工程准入要求。

---

## 14. 持续治理

### 14.1 持续监控对象

- 验证基线。
- 形式化语义。
- 形式化属性。
- 证明义务。
- 验证引擎。
- 证明工件。
- 证据有效性。
- 覆盖率。
- 充分性。
- 剩余风险。
- 政策版本。
- 例外状态。

### 14.2 治理事件

必须支持：

- BASELINE_CHANGED。
- POLICY_CHANGED。
- SEMANTIC_CHANGED。
- PROPERTY_CHANGED。
- PROOF_INVALIDATED。
- EVIDENCE_INVALIDATED。
- ENGINE_UPGRADED。
- RISK_ESCALATED。
- EXCEPTION_EXPIRED。
- APPROVAL_REVOKED。
- RELEASE_WITHDRAWN。

### 14.3 自动触发动作

根据事件类型执行：

- 风险重新评估。
- 影响分析。
- 证据失效分析。
- 增量验证计划生成。
- 门禁重新评估。
- 审批重新申请。
- 验证发布状态调整。

### 14.4 治理指标

建议监控：

- 验证目标覆盖率。
- 关键属性证明率。
- 证明义务完成率。
- 验证证据有效率。
- 验证充分性通过率。
- 风险接受数量和有效期。
- 例外数量及逾期率。
- 重新验证任务数量。
- 验证计划阻塞率。
- 证据失效事件数量。
- 审批周期。
- 增量验证复用率。

这些指标用于治理观察，不得通过单纯提高指标数值替代真实验证质量。

---

## 15. 治理审计

### 15.1 审计范围

必须支持：

- 生命周期阶段转换审计。
- 验证策略变更审计。
- 基线冻结审计。
- 验证任务执行审计。
- 证据审查审计。
- 风险接受审计。
- 例外审批审计。
- 验证签署审计。
- 发布撤回审计。
- Agent 操作审计。

### 15.2 AuditRecord

```text
AuditRecord
 ├── audit_id
 ├── event_type
 ├── actor_type
 ├── actor_id
 ├── action
 ├── target_type
 ├── target_id
 ├── previous_state
 ├── current_state
 ├── policy_version
 ├── baseline_id
 ├── evidence_refs[]
 ├── timestamp
 └── integrity_metadata
```

### 15.3 审计要求

1. 重要治理事件必须记录。
2. 记录必须能够追溯责任主体。
3. 记录必须绑定相关政策和基线。
4. 关键审批必须保存决策依据。
5. 不得通过普通业务操作删除历史审计记录。
6. 支持审计数据完整性检查。
7. 支持审计导出和归档。

---

## 16. 与 Modlattice 产品流程的集成

### 16.1 产品总体流程

Modlattice 的核心流程为：

用户需求文档 → AI Agent 理解需求 → MCP 工具调用 → 标准化模型 → 形式化验证 → Prototype 模板转换 → 可运行工程。

形式化验证作为横向能力贯穿模型形成、转换和工程生成过程。

### 16.2 需求理解阶段

验证治理关注：

- 需求来源。
- 需求完整性。
- 需求歧义。
- 关键约束。
- 需求到模型的追踪关系。

### 16.3 标准化模型阶段

验证治理关注：

- 元模型符合性。
- 结构一致性。
- 形式化语义。
- 关键属性。
- 跨模型关系。
- 证明义务。

### 16.4 Prototype 转换阶段

验证治理关注：

- 转换规则。
- 语义保持。
- 映射完整性。
- 转换正确性。
- 模板版本。
- 生成产物符合性。

### 16.5 工程生成阶段

验证治理关注：

- 生成工程与目标模型一致。
- 工程结构符合模板。
- 关键配置符合规范。
- 构建结果。
- 自动化测试结果。
- 运行时符合性。

### 16.6 工程决策

系统必须分别提供：

- Model Validation Status。
- Formal Verification Status。
- Evidence Trust Status。
- Verification Coverage Status。
- Verification Adequacy Status。
- Engineering Conformance Status。
- Residual Risk Status。
- Governance Approval Status。

不能使用一个笼统的 SUCCESS 字段替代上述状态。

---

## 17. 核心服务接口

### 17.1 生命周期管理

| 接口 | 职责 |
|---|---|
| create_verification_lifecycle | 创建验证生命周期 |
| initialize_verification | 启动形式化验证 |
| advance_verification_phase | 推进验证阶段 |
| rollback_verification_phase | 回退验证阶段 |
| get_verification_lifecycle | 查询生命周期 |
| close_verification_lifecycle | 关闭验证生命周期 |

### 17.2 阶段门禁

| 接口 | 职责 |
|---|---|
| create_verification_gate | 创建验证门禁 |
| evaluate_verification_gate | 评估门禁 |
| approve_verification_gate | 批准门禁 |
| reject_verification_gate | 拒绝门禁 |
| waive_verification_gate | 申请门禁豁免 |
| get_verification_gate_status | 获取门禁状态 |

### 17.3 政策管理

| 接口 | 职责 |
|---|---|
| create_verification_policy | 创建验证政策 |
| update_verification_policy | 更新验证政策 |
| version_verification_policy | 创建政策版本 |
| evaluate_policy_conflicts | 评估政策冲突 |
| apply_verification_policy | 应用验证政策 |
| get_applicable_policies | 获取适用政策 |

### 17.4 基线管理

| 接口 | 职责 |
|---|---|
| create_verification_baseline | 创建验证基线 |
| freeze_verification_baseline | 冻结验证基线 |
| approve_verification_baseline | 批准验证基线 |
| compare_verification_baselines | 比较验证基线 |
| invalidate_verification_baseline | 标记基线失效 |
| archive_verification_baseline | 归档验证基线 |

### 17.5 审批和例外

| 接口 | 职责 |
|---|---|
| request_verification_approval | 申请验证审批 |
| approve_verification_request | 批准验证申请 |
| reject_verification_request | 拒绝验证申请 |
| create_verification_exception | 创建验证例外 |
| approve_verification_exception | 批准验证例外 |
| revoke_verification_exception | 撤销验证例外 |
| create_verification_waiver | 创建验证豁免 |
| review_verification_waiver | 审查验证豁免 |

### 17.6 签署与发布

| 接口 | 职责 |
|---|---|
| assess_verification_readiness | 评估验证准备状态 |
| signoff_verification | 签署验证结论 |
| approve_verification_release | 批准验证发布 |
| publish_verification_baseline | 发布验证基线 |
| withdraw_verification_release | 撤回验证发布 |
| get_verification_release | 获取验证发布信息 |

### 17.7 治理与审计

| 接口 | 职责 |
|---|---|
| assign_verification_role | 分配验证角色 |
| evaluate_governance_permissions | 评估治理权限 |
| audit_verification_lifecycle | 审计验证生命周期 |
| generate_governance_report | 生成治理报告 |
| monitor_verification_governance | 监控验证治理 |
| get_verification_audit_trail | 获取验证审计记录 |

---

## 18. 非目标

本规范不负责：

1. 定义全部验证引擎的内部算法。
2. 替代 MLT-FV-002 的形式化语义定义。
3. 替代 MLT-FV-003 的属性定义。
4. 替代 MLT-FV-004 的证明义务管理。
5. 替代 MLT-FV-009 的证据可信度技术机制。
6. 替代 MLT-FV-012 的风险量化和策略选择。
7. 替代 MLT-FV-013 的增量验证算法。
8. 自动批准所有验证签署。
9. 自动接受所有剩余风险。
10. 保证工程或系统不存在任何缺陷。
11. 将验证发布等同于软件产品发布。
12. 将治理门禁通过等同于数学意义上的绝对正确性。

---

## 19. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持完整验证生命周期 |
| AC-002 | 支持生命周期阶段管理 |
| AC-003 | 支持阶段转换和回退 |
| AC-004 | 支持 Verification Gate |
| AC-005 | 支持门禁条件配置 |
| AC-006 | 支持门禁审批 |
| AC-007 | 支持验证政策管理 |
| AC-008 | 支持政策版本管理 |
| AC-009 | 支持政策冲突检测 |
| AC-010 | 支持验证基线管理 |
| AC-011 | 支持基线冻结 |
| AC-012 | 支持基线批准 |
| AC-013 | 支持基线失效和归档 |
| AC-014 | 支持治理角色管理 |
| AC-015 | 支持职责分离规则 |
| AC-016 | 支持验证审批 |
| AC-017 | 支持验证签署 |
| AC-018 | 支持验证例外 |
| AC-019 | 支持验证豁免 |
| AC-020 | 支持例外有效期 |
| AC-021 | 支持验证发布管理 |
| AC-022 | 支持验证发布撤回 |
| AC-023 | 支持持续治理监控 |
| AC-024 | 支持治理审计 |
| AC-025 | 支持 Agent 权限边界 |
| AC-026 | 支持风险和充分性关联 |
| AC-027 | 支持证据可信度关联 |
| AC-028 | 支持工程准入门禁 |
| AC-029 | 支持生命周期报告 |
| AC-030 | 支持治理报告 |
| AC-031 | 支持审批历史追踪 |
| AC-032 | 支持治理事件自动触发 |
| AC-033 | 不允许未授权主体签署关键验证结论 |
| AC-034 | 不允许未经授权绕过强制门禁 |
| AC-035 | 不允许通过删除历史记录消除失败或例外 |
| AC-036 | 不允许将验证发布解释为工程产品发布 |

### 19.1 必须通过的场景测试

**场景 A：完整验证生命周期**

- 创建验证任务。
- 定义验证范围。
- 准备模型和属性。
- 生成验证计划。
- 执行验证。
- 审查证据。
- 评估充分性。
- 完成签署和工程准入。
- 确认全过程具有完整的基线和审计记录。

**场景 B：模型门禁失败**

- 提供存在结构错误的模型。
- 执行模型准备阶段。
- 验证模型门禁失败。
- 确认不能进入正式验证签署阶段。

**场景 C：关键属性未证明**

- 创建关键属性。
- 执行验证并得到 UNKNOWN。
- 执行充分性评估。
- 确认不能将 UNKNOWN 解释为 PROVED。
- 确认门禁根据项目政策阻断或要求明确的条件处理。

**场景 D：证据失效**

- 建立已签署验证基线。
- 修改关键语义定义。
- 触发变更影响分析。
- 确认相关证据失效或进入待重新评估状态。
- 确认历史签署记录仍然保留。

**场景 E：风险接受审批**

- 创建 CRITICAL 剩余风险。
- 提交风险接受申请。
- 使用无权限主体执行批准。
- 确认审批被拒绝。
- 使用授权主体按策略完成审查。

**场景 F：验证例外**

- 对非强制验证要求申请例外。
- 提供影响分析和补偿措施。
- 完成审批。
- 验证例外有效期和撤销机制。
- 确认例外不会被解释为技术验证已经通过。

**场景 G：政策版本变化**

- 创建已批准的验证政策。
- 启动验证生命周期。
- 发布新政策版本。
- 检查在途任务和历史签署的适用性。
- 确认旧政策版本可追溯。

**场景 H：工程准入失败**

- 完成模型形式化验证。
- 设置工程符合性验证失败。
- 执行工程门禁。
- 确认不能仅凭模型验证通过就批准工程发布。

**场景 I：Agent 越权**

- 让 Agent 尝试批准关键风险接受。
- 让 Agent 尝试绕过强制门禁。
- 确认权限系统拒绝操作。
- 确认操作记录进入审计日志。

---

## 20. 架构决策记录

### ADR-FV-102：建立统一验证生命周期

决定：所有正式形式化验证活动必须关联 VerificationLifecycle。

理由：确保验证过程具有统一的阶段、状态和治理上下文。

### ADR-FV-103：采用阶段门禁机制

决定：生命周期阶段转换必须满足对应的 Verification Gate。

理由：避免未经检查的对象进入后续关键阶段。

### ADR-FV-104：验证政策采用版本化管理

决定：所有验证政策必须具有明确版本和生效范围。

理由：确保历史验证决策可以复现和审计。

### ADR-FV-105：验证基线不可原地修改

决定：冻结后的验证基线只能通过创建新基线进行演进。

理由：保护历史验证结论的可追溯性。

### ADR-FV-106：建立治理职责分离

决定：关键验证决策必须支持独立审查和授权。

理由：避免单一执行主体同时控制验证、证据和审批。

### ADR-FV-107：建立验证例外管理机制

决定：所有偏离验证政策的行为必须形成正式例外记录。

理由：防止非正式绕过验证要求。

### ADR-FV-108：验证签署必须绑定完整上下文

决定：正式签署必须绑定 Baseline、Scope、Policy、Evidence 和 Adequacy。

理由：避免验证结论被脱离原始条件使用。

### ADR-FV-109：验证发布与工程发布分离

决定：Verification Release 和 Software Release 必须保持不同的生命周期和决策边界。

理由：模型验证结论不能替代工程构建、测试和运行时符合性结果。

### ADR-FV-110：Agent 不具有默认治理审批权

决定：Agent 的自动化能力不构成组织治理授权。

理由：关键风险、例外和发布决策必须遵循明确权限体系。

---

## 21. 本规范冻结原则

1. 所有正式验证活动必须具有生命周期记录。
2. 生命周期必须具有明确阶段和转换条件。
3. 关键阶段转换必须经过门禁。
4. 验证政策必须版本化。
5. 冻结后的基线不得原地修改。
6. 验证结论必须绑定明确基线和范围。
7. 关键审批必须具有明确授权。
8. 风险接受必须独立于技术验证结论。
9. 例外和豁免必须有记录、依据和有效期。
10. 验证证据必须具有完整审计链。
11. 验证发布与软件发布必须分离。
12. Agent 不得自行突破治理权限。
13. 变更必须触发必要的影响分析和重新评估。
14. 所有治理结论必须可以追踪到其政策、证据和责任主体。

---

## 22. MLT-FV 系列第一阶段完成状态

MLT-FV-001 ～ MLT-FV-014 构成 Modlattice 形式化验证基础规范体系。

| 编号 | 规范名称 | 核心职责 |
|---|---|---|
| FV-001 | 形式化验证总体架构规范 | 总体架构 |
| FV-002 | 形式化语义规范 | 形式化语义 |
| FV-003 | 形式化属性规范 | 验证目标 |
| FV-004 | 证明义务管理规范 | Proof Obligation |
| FV-005 | 验证引擎集成规范 | 验证工具集成 |
| FV-006 | 模型一致性证明规范 | 模型一致性 |
| FV-007 | 模型精化与转换证明规范 | 精化和转换正确性 |
| FV-008 | 模型行为与时序性质验证规范 | 行为和时序验证 |
| FV-009 | 验证结果可信度与证据治理规范 | 证据可信性 |
| FV-010 | 形式化验证与工程符合性验证规范 | 工程符合性 |
| FV-011 | 验证覆盖率与验证充分性规范 | 覆盖和充分性 |
| FV-012 | 风险分析与验证策略规范 | 风险驱动验证 |
| FV-013 | 增量分析与变更影响规范 | 增量验证 |
| FV-014 | 生命周期与治理规范 | 验证治理 |

### 22.1 第一阶段的能力边界

第一阶段建立以下基础能力：

- 形式化模型语义表达。
- 形式化属性定义。
- 证明义务生成与管理。
- 专业验证引擎接入。
- 模型一致性验证。
- 模型精化与转换验证。
- 行为与时序验证。
- 验证结果可信度治理。
- 工程符合性验证。
- 覆盖率与充分性评估。
- 风险驱动验证策略。
- 增量验证和结果复用。
- 验证生命周期治理。

以上代表规范体系所定义的能力范围，不代表这些能力已经完成代码实现或通过工程验收。

### 22.2 第一阶段结束后的工作

不建议继续无边界扩张 MLT-FV 编号。

下一阶段应从规范编写转入规范工程化：

**第一项：规范一致性审查**

- 术语一致性。
- 元模型一致性。
- 状态机一致性。
- 接口命名一致性。
- 规范引用完整性。
- ADR 决策冲突检查。

**第二项：形式化定义严谨化**

重点审查：

- 语义求值规则。
- 类型系统。
- 时序逻辑。
- Hoare Logic。
- 语义保持。
- 精化关系。
- 证明义务逻辑。
- 可信等级和证据检查规则。

**第三项：核心元模型统一**

建立统一的：

- Formal Model Metamodel。
- Semantic Metamodel。
- Property Metamodel。
- Proof Metamodel。
- Verification Metamodel。
- Evidence Metamodel。
- Governance Metamodel。

**第四项：参考架构设计**

定义组件、接口、事件、存储、执行和安全边界。

**第五项：参考实现规划**

优先实现：

1. Formal Model Core。
2. Semantic Engine。
3. Property Engine。
4. Proof Obligation Manager。
5. Verification Orchestrator。
6. Engine Adapter。
7. Evidence Manager。
8. Coverage and Adequacy Analyzer。
9. Risk and Governance Manager。

---

## 23. 最终冻结声明

**MLT-FV-001 ～ MLT-FV-014 定义为 Modlattice 形式化验证基础规范第一阶段的完整范围。**

在第一阶段规范一致性审查完成前，不继续扩展同级别的泛化规范编号。

后续新增内容必须满足至少一个条件：

- 发现现有规范无法覆盖的明确能力缺口。
- 发现必须独立定义的专业验证领域。
- 发现现有规范存在无法通过修订解决的重大边界问题。

否则优先修订既有规范，而不是增加新的规范编号。

本系列的最终目标不是形成尽可能庞大的规范目录，而是建立一套能够支撑 Modlattice 模型理解、标准化建模、形式化验证、Prototype 转换和工程生成的可靠验证基础设施。