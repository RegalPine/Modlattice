# MLT-FV-009：形式化验证结果可信度与证据治理规范
**Formal Verification Result Trustworthiness and Evidence Governance Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-009 |
| 规范名称 | 形式化验证结果可信度与证据治理规范 |
| 英文名称 | Formal Verification Result Trustworthiness and Evidence Governance Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-008 |
| 后续规范 | MLT-FV-010 |
| 核心领域 | Verification Trust、Evidence Integrity、Proof Checking、Reproducibility、Audit Governance |

---

## 2. 规范目标

本规范定义 Modlattice 如何判断形式化验证结果是否可信，以及如何管理验证证据的完整生命周期。

核心目标：

1. 建立统一的验证结果可信度模型。
2. 定义验证引擎、语义转换和证明工件的信任边界。
3. 建立独立证明检查机制。
4. 建立证据完整性和来源追踪机制。
5. 建立验证环境与依赖的可复现机制。
6. 建立假设、公理和可信计算基治理机制。
7. 定义验证证据的生命周期。
8. 建立结果审计和可信度报告。
9. 防止未经验证的结果被标记为已证明。
10. 支持跨引擎验证结果的可信度比较。

### 2.1 核心原则

形式化验证结果不是天然可信的。

即使某个验证引擎返回 PROVED，也必须考虑：

- 验证输入是否正确。
- 模型语义是否正确。
- 语义转换是否保持原意。
- 验证引擎是否可信。
- 证明工件是否完整。
- 证明检查器是否独立。
- 假设和公理是否合理。
- 证据是否对应当前模型基线。
- 验证过程是否可复现。

因此：

**验证结果的可信度取决于完整验证链条，而不是单个验证引擎返回的状态。**

---

## 3. 术语定义

| 术语 | 定义 |
|---|---|
| Verification Trust | 验证可信度 |
| Trust Level | 可信等级 |
| Trust Boundary | 信任边界 |
| Trusted Computing Base | 可信计算基 |
| Proof Artifact | 证明工件 |
| Proof Checker | 证明检查器 |
| Independent Checking | 独立检查 |
| Evidence Integrity | 证据完整性 |
| Evidence Provenance | 证据来源 |
| Reproducibility | 可复现性 |
| Assumption Governance | 假设治理 |
| Axiom Governance | 公理治理 |
| Verification Audit | 验证审计 |
| Evidence Lifecycle | 证据生命周期 |
| Attestation | 证明或可信声明 |
| Result Attestation | 验证结果可信声明 |

---

## 4. 可信度治理总体模型

### 4.1 可信度构成

定义验证可信度上下文：

\[
VT=\langle I,S,E,P,C,A,R\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| I | Verification Input Integrity |
| S | Semantic Integrity |
| E | Engine Trust |
| P | Proof Artifact Integrity |
| C | Independent Checking |
| A | Assumption and Axiom Governance |
| R | Reproducibility |

可信度评估必须分析这些维度，不能只依据验证引擎名称或输出状态。

### 4.2 可信链

```text
Model Baseline
      |
      v
Semantic Definition
      |
      v
Formal Property
      |
      v
Proof Obligation
      |
      v
Semantic Translation
      |
      v
Verification Engine
      |
      v
Proof Artifact
      |
      v
Independent Checker
      |
      v
Evidence Validation
      |
      v
Trust Assessment
      |
      v
Verification Attestation
```

每个阶段必须记录输入、输出、版本和依赖关系。

### 4.3 信任边界

必须区分：

1. Modlattice 模型及语义定义。
2. Modlattice 验证编排系统。
3. 语义转换器。
4. 第三方验证引擎。
5. 证明检查器。
6. 外部执行环境。
7. 证据存储系统。
8. Agent 及外部自动化工具。

一个组件的成功执行不能自动证明其自身输出可信。

---

## 5. Verification Trust Level

### 5.1 等级定义

定义验证可信等级：

| 等级 | 名称 | 定义 |
|---|---|---|
| T0 | UNVERIFIED | 尚未建立有效验证证据 |
| T1 | STRUCTURALLY_CHECKED | 输入结构、类型和基本规则已检查 |
| T2 | ENGINE_VERIFIED | 专业验证引擎已完成验证并返回结果 |
| T3 | ARTIFACT_CHECKED | 证明工件经过独立检查 |
| T4 | REPRODUCIBLY_VERIFIED | 关键验证过程可在锁定环境中复现 |

### 5.2 等级约束

T0：

- 没有有效验证证据。
- 不允许声明已证明。

T1：

- 结构和类型检查已完成。
- 不代表形式化属性已证明。

T2：

- 验证引擎已完成相关验证。
- 结果必须绑定模型基线、语义版本和验证配置。
- 如果没有独立证明检查，不得宣称证明工件已独立验证。

T3：

- 证明工件已通过独立检查。
- 检查器及其信任边界必须明确。
- 必须记录公理和外部依赖。

T4：

- 满足 T3。
- 关键验证过程可以在锁定环境中复现。
- 证据、依赖和执行记录均可追溯。

### 5.3 等级不是简单的引擎排名

可信等级必须结合验证目标进行评估。

例如：

- Z3 返回 UNSAT，可以为特定蕴含证明提供证据，但不能自动获得 T3。
- TLC 完成有限状态模型检查，可以获得对应范围的模型检查证据，但不应伪装成通用定理证明。
- Lean 生成可检查证明项，可以进入独立检查流程，但仍需审查公理、定义和信任依赖。

### 5.4 可信等级与证明状态分离

Trust Level 和 Verification Status 是两个不同维度。

| 验证状态 | 可信等级 | 解释 |
|---|---|---|
| PROVED | T2 | 引擎完成证明，尚未独立检查 |
| PROVED | T3 | 证明工件已独立检查 |
| PROVED | T4 | 证明工件独立检查且环境可复现 |
| DISPROVED | T2 | 引擎发现反例，反例尚未独立复核 |
| UNKNOWN | T2 | 引擎执行完成，但无法确定结论 |
| ERROR | T0 | 验证失败，未形成有效结论 |

不得使用高可信等级掩盖 UNKNOWN、ERROR 或 UNSUPPORTED 状态。

---

## 6. Trusted Computing Base

### 6.1 定义

Trusted Computing Base（TCB）是形成验证可信结论所依赖的可信组件集合。

Modlattice 必须记录：

- 形式化语义实现。
- 语义转换器。
- 验证引擎。
- 证明检查器。
- 关键运行环境。
- 证据验证组件。
- 必要的密码学基础组件。

### 6.2 TCB 清单

```text
TrustedComputingBase
 ├── tcb_id
 ├── components[]
 │    ├── component_id
 │    ├── component_type
 │    ├── version
 │    ├── source
 │    ├── integrity_hash
 │    ├── trust_role
 │    ├── dependencies[]
 │    └── validation_status
 ├── configuration
 ├── trust_policy
 └── created_at
```

### 6.3 TCB 原则

1. TCB 必须尽可能小。
2. 关键组件必须具有明确版本。
3. 外部依赖必须可追踪。
4. 关键组件必须有完整性校验。
5. TCB 变化必须触发影响分析。
6. 不允许将未审查组件隐式纳入可信边界。

### 6.4 可信边界报告

每次高可信等级验证必须输出 TCB 摘要。

报告至少包括：

- 关键组件列表。
- 版本。
- 来源。
- 完整性状态。
- 外部依赖。
- 未验证依赖。
- 已知信任限制。

---

## 7. 证明工件管理

### 7.1 Proof Artifact 类型

支持：

- PROOF_TERM。
- PROOF_CERTIFICATE。
- UNSAT_CERTIFICATE。
- MODEL_CHECKING_CERTIFICATE。
- COUNTEREXAMPLE_TRACE。
- VERIFICATION_LOG。
- TRANSLATION_ARTIFACT。
- ENGINE_CONFIGURATION。
- EXECUTION_MANIFEST。

不同工件具有不同的可信语义，不能统一当作数学证明。

### 7.2 证明工件元模型

```text
ProofArtifact
 ├── artifact_id
 ├── artifact_type
 ├── proof_obligation_id
 ├── model_baseline
 ├── semantic_version
 ├── engine_id
 ├── engine_version
 ├── checker_id
 ├── checker_version
 ├── content_hash
 ├── signature
 ├── provenance
 ├── dependencies[]
 ├── created_at
 └── validation_status
```

### 7.3 工件完整性

必须使用密码学哈希检测工件内容变化。

完整性检查至少包括：

- 文件内容哈希。
- 元数据完整性。
- 工件类型一致性。
- 来源记录。
- 关联证明义务。
- 版本绑定。
- 依赖关系。

哈希能够检测内容变化，但不能单独证明工件内容正确。

### 7.4 工件签名

对于需要长期保存或跨系统传递的证明工件，可以使用数字签名。

签名必须关联：

- 签名主体。
- 签名算法。
- 密钥标识。
- 签名时间。
- 签名内容摘要。
- 密钥有效性信息。

签名只能证明特定主体对内容作出了签名，不代表签名内容的数学正确性。

---

## 8. 独立证明检查

### 8.1 基本要求

Modlattice 必须区分：

- 证明生成。
- 证明检查。
- 证明结果解释。

证明生成器负责构造证明工件。

独立检查器负责检查工件是否符合相应证明规则。

### 8.2 独立性分类

| 类型 | 定义 |
|---|---|
| SAME_ENGINE_CHECK | 同一引擎内部检查 |
| SEPARATE_CHECKER | 独立检查器 |
| DIFFERENT_IMPLEMENTATION | 不同实现进行交叉检查 |
| INDEPENDENT_ENGINE | 独立引擎验证 |
| HUMAN_REVIEW | 人工审查 |

不同检查方式具有不同的独立性和可信度。

### 8.3 Lean 4 证明检查

对于 Lean 证明工件，应检查：

- 证明项是否类型正确。
- 所依赖的定理是否存在。
- 公理依赖是否符合策略。
- 是否使用允许的信任逃逸机制。
- Lean 版本及依赖环境。
- 相关定义是否与模型语义一致。

证明项被 Lean 内核接受，并不意味着所有业务定义和外部假设都正确。

### 8.4 SMT 证明检查

对于 SMT 相关证明工件，必须区分：

- 原始求解结果。
- 求解器证明日志。
- 可独立检查的证明证书。
- 由独立求解器得到的交叉验证结果。

只有具备适用的独立检查机制，才能声明证明工件已经独立检查。

### 8.5 模型检查结果检查

对于 TLC、Alloy 等模型检查结果，应检查：

- 输入模型。
- 模型配置。
- 常量和约束。
- 状态空间范围。
- 探索完成状态。
- 反例或属性检查记录。
- 引擎版本。
- 搜索边界。

有限状态模型检查的完整执行记录，不等于任意无限状态定理的证明工件。

---

## 9. 语义转换可信度

### 9.1 转换可信等级

语义转换必须声明：

- EXACT_TRANSLATION。
- SOUND_TRANSLATION。
- INCOMPLETE_TRANSLATION。
- APPROXIMATE_TRANSLATION。
- UNSUPPORTED_TRANSLATION。

### 9.2 EXACT_TRANSLATION

只有在相关语义定义和转换关系得到证明时，才可以声明精确保留。

### 9.3 SOUND_TRANSLATION

必须明确可靠性方向。

例如，转换器保证目标语义满足某性质能够推出源语义满足该性质，则必须正式声明并证明该蕴含方向。

不能仅使用 SOUND 一词而不定义具体逻辑关系。

### 9.4 INCOMPLETE_TRANSLATION

转换器只支持源语义的一部分。

必须输出：

- 已转换部分。
- 未转换部分。
- 语义损失。
- 不支持的表达式。
- 验证结论适用范围。

### 9.5 APPROXIMATE_TRANSLATION

必须定义近似范围、误差边界和保持性质。

不能把近似转换结果包装为精确证明。

### 9.6 转换证明

语义转换本身也必须有 Proof Obligation。

至少包括：

- 类型保持。
- 表达式语义保持。
- 约束关系保持。
- 变量映射正确性。
- 数值精度和溢出语义。
- 空值语义。
- 时间和单位语义。

---

## 10. 假设与公理治理

### 10.1 Assumption Registry

所有验证假设必须登记。

```text
VerificationAssumption
 ├── assumption_id
 ├── name
 ├── description
 ├── formal_expression
 ├── source
 ├── scope
 ├── owner
 ├── justification
 ├── validation_status
 ├── dependencies[]
 ├── effective_version
 └── expiration_policy
```

### 10.2 假设分类

支持：

- ENVIRONMENT_ASSUMPTION。
- DOMAIN_ASSUMPTION。
- MODEL_ASSUMPTION。
- ENGINE_ASSUMPTION。
- SCHEDULING_ASSUMPTION。
- DATA_ASSUMPTION。
- SECURITY_ASSUMPTION。

### 10.3 假设治理要求

1. 假设必须有来源。
2. 假设必须有适用范围。
3. 假设必须有责任主体。
4. 假设必须有形式化表达或明确的非形式化说明。
5. 假设变化必须触发影响分析。
6. 未经验证的假设必须明确标记。
7. 不得将假设当作已证明结论。

### 10.4 公理治理

公理必须具有：

- 唯一标识。
- 正式定义。
- 引入原因。
- 适用语义域。
- 依赖范围。
- 信任等级。
- 审查记录。

必须识别可能影响证明可信度的公理组合。

特别需要关注：

- 相互矛盾的公理。
- 不必要的强公理。
- 隐式公理。
- 未审查的外部定理库。
- 可能导致逻辑退化的假设。

### 10.5 证明依赖闭包

每个证明结果必须能够追踪其依赖闭包：

\[
Deps(P)=\{d_1,d_2,\ldots,d_n\}
\]

依赖闭包至少包括：

- 模型定义。
- 语义定义。
- 公理。
- 假设。
- 引理。
- 外部定理。
- 验证器配置。
- 语义转换。

---

## 11. 证据来源与完整性

### 11.1 Evidence Provenance

每份证据必须能够追溯到产生它的过程。

来源链：

```text
Source Model
     |
     v
Model Baseline
     |
     v
Formal Property
     |
     v
Proof Obligation
     |
     v
Translation
     |
     v
Engine Execution
     |
     v
Proof Artifact
     |
     v
Independent Checking
     |
     v
Evidence Registration
```

### 11.2 Evidence Manifest

必须为完整验证活动生成证据清单。

```text
EvidenceManifest
 ├── manifest_id
 ├── verification_id
 ├── model_baselines[]
 ├── semantic_versions[]
 ├── property_refs[]
 ├── proof_obligation_refs[]
 ├── transformation_refs[]
 ├── engine_refs[]
 ├── checker_refs[]
 ├── assumption_refs[]
 ├── artifact_refs[]
 ├── dependency_refs[]
 ├── integrity_hash
 ├── signature
 └── created_at
```

### 11.3 证据完整性

必须检查：

- 必要工件是否存在。
- 工件之间的引用是否有效。
- 文件内容是否被修改。
- 工件是否对应当前基线。
- 证明依赖是否完整。
- 签名是否有效。
- 证据清单是否完整。

### 11.4 来源真实性与数学正确性分离

证据完整性不能替代证明正确性。

必须分别报告：

- Provenance Validity。
- Integrity Validity。
- Signature Validity。
- Proof Validity。
- Semantic Validity。

---

## 12. 可复现性规范

### 12.1 可复现定义

可复现性要求在明确的环境和输入条件下，能够重新执行验证过程并得到与原结论相容的结果。

必须记录：

- 模型基线。
- 属性版本。
- 语义版本。
- 引擎版本。
- 检查器版本。
- 依赖版本。
- 执行配置。
- 环境参数。
- 随机种子（如适用）。
- 外部数据快照。
- 时间及资源限制。

### 12.2 Reproducibility Manifest

```text
ReproducibilityManifest
 ├── manifest_id
 ├── input_snapshot
 ├── model_baseline
 ├── semantic_version
 ├── engine_version
 ├── checker_version
 ├── dependency_lock
 ├── runtime_environment
 ├── configuration
 ├── random_seed
 ├── resource_limits
 ├── external_inputs
 ├── artifact_hashes[]
 └── reproducibility_status
```

### 12.3 可复现状态

| 状态 | 说明 |
|---|---|
| REPRODUCIBLE | 已成功复现 |
| REPRODUCIBLE_WITH_VARIATION | 结果一致但执行细节存在允许差异 |
| NON_REPRODUCIBLE | 无法复现 |
| NOT_ATTEMPTED | 未执行复现 |
| PARTIALLY_REPRODUCIBLE | 部分验证过程已复现 |

### 12.4 非确定性验证

对于具有非确定性执行行为的验证引擎，必须明确：

- 随机种子。
- 并行度。
- 调度参数。
- 搜索顺序。
- 超时策略。
- 结果稳定性要求。

可复现性不要求所有运行日志逐字节相同，但必须明确哪些结果必须保持一致。

---

## 13. 证据生命周期

### 13.1 生命周期状态

```text
CREATED
   |
   v
REGISTERED
   |
   v
INTEGRITY_CHECKED
   |
   v
INDEPENDENTLY_CHECKED
   |
   v
TRUST_ASSESSED
   |
   v
ACTIVE
   |
   +----> INVALIDATED
   |
   +----> EXPIRED
   |
   +----> ARCHIVED
```

### 13.2 生命周期要求

| 阶段 | 要求 |
|---|---|
| CREATED | 证据产生 |
| REGISTERED | 登记证据元数据 |
| INTEGRITY_CHECKED | 完整性检查 |
| INDEPENDENTLY_CHECKED | 独立检查 |
| TRUST_ASSESSED | 可信等级评估 |
| ACTIVE | 可用于当前验证结论 |
| INVALIDATED | 依赖变化导致失效 |
| EXPIRED | 超过有效策略期限 |
| ARCHIVED | 归档保存 |

### 13.3 证据失效

失效原因包括：

- 模型版本变化。
- 语义版本变化。
- 证明依赖变化。
- 公理或假设变化。
- 验证引擎缺陷被确认。
- 检查器缺陷被确认。
- 证据完整性失败。
- 可信策略变化。

### 13.4 证据归档

归档证据必须保留：

- 原始工件。
- 元数据。
- 哈希和签名。
- 依赖清单。
- 验证报告。
- 失效原因。
- 历史可信等级。

归档不意味着证据仍然有效。

---

## 14. 验证审计

### 14.1 审计对象

必须支持审计：

- 验证任务创建。
- 模型基线锁定。
- 语义版本选择。
- 假设变更。
- 公理引入。
- 引擎选择。
- 转换执行。
- 证明生成。
- 独立检查。
- 可信等级变化。
- 证据失效。
- 人工审批。
- Agent 操作。

### 14.2 审计记录

```text
VerificationAuditRecord
 ├── audit_id
 ├── event_type
 ├── subject_id
 ├── actor
 ├── actor_type
 ├── operation
 ├── before_state
 ├── after_state
 ├── timestamp
 ├── correlation_id
 ├── evidence_refs[]
 ├── integrity_hash
 └── metadata
```

### 14.3 审计要求

1. 关键审计记录必须追加写入。
2. 不允许静默修改历史记录。
3. 重要状态变更必须有责任主体。
4. 审计记录必须关联证据。
5. 高风险操作必须记录授权信息。
6. 审计日志必须支持完整性验证。
7. 审计保留策略必须明确。

### 14.4 Agent 审计

Agent 生成的规则、假设、证明任务和证据解释必须标记为 Agent 产生。

Agent 的自然语言解释不能替代正式验证证据。

---

## 15. Verification Attestation

### 15.1 定义

Verification Attestation 是对某次验证活动的结构化可信声明。

它不等同于数学证明本身，而是对验证对象、验证结果、可信等级及证据范围的统一声明。

### 15.2 元模型

```text
VerificationAttestation
 ├── attestation_id
 ├── verification_id
 ├── model_baselines[]
 ├── property_refs[]
 ├── verification_status
 ├── trust_level
 ├── verified_scope
 ├── unverified_scope
 ├── assumptions[]
 ├── tcb_snapshot
 ├── evidence_manifest
 ├── checker_results[]
 ├── reproducibility_status
 ├── limitations[]
 ├── issuer
 ├── issued_at
 └── signature
```

### 15.3 声明要求

Attestation 必须明确：

- 验证了什么。
- 没有验证什么。
- 结论适用于哪个版本。
- 采用什么语义。
- 使用哪些假设。
- 由哪些引擎执行。
- 是否经过独立检查。
- 可信等级是多少。
- 是否具有可复现证据。

不得使用“模型绝对正确”“系统完全安全”等超出证明范围的声明。

---

## 16. 可信度评估机制

### 16.1 维度评估

可信度评估采用多维度报告：

| 维度 | 评价内容 |
|---|---|
| Input Integrity | 输入完整性 |
| Semantic Integrity | 语义正确性 |
| Translation Integrity | 转换可靠性 |
| Engine Trust | 引擎可信性 |
| Proof Integrity | 证明工件完整性 |
| Independent Checking | 独立检查 |
| Assumption Quality | 假设质量 |
| Reproducibility | 可复现性 |
| Provenance | 来源可信性 |

### 16.2 不采用简单平均分

上述维度具有不同的逻辑性质。

不能通过简单平均分掩盖关键缺陷。

例如：

- 证明工件完整性失败，不应被其他高分抵消。
- 语义转换不可靠，不应通过增加检查次数弥补。
- 关键假设未审查，不应获得无条件高可信等级。

### 16.3 阻断条件

以下情况必须阻断相应的可信声明：

1. 证明工件哈希校验失败。
2. 必要模型基线无法确定。
3. 关键语义转换缺少可靠性依据。
4. 证明依赖不完整。
5. 存在未声明的公理或假设。
6. 独立检查失败。
7. 验证输入与证据不匹配。
8. 已知引擎缺陷影响当前结果。

### 16.4 可信度报告

报告必须同时展示：

- Verification Status。
- Trust Level。
- Evidence Completeness。
- Semantic Translation Status。
- TCB Summary。
- Assumption Summary。
- Reproducibility Status。
- Known Limitations。

---

## 17. Agent 与自动化治理

### 17.1 Agent 职责

Agent 可以：

- 汇总验证证据。
- 生成可信度评估草案。
- 识别缺失依赖。
- 发现过期证据。
- 解释假设和公理。
- 推荐独立检查方案。
- 生成审计报告。
- 组织复现任务。

### 17.2 Agent 禁止行为

Agent 不得：

1. 修改证明工件以改变验证结论。
2. 删除失败的独立检查记录。
3. 隐藏未声明假设。
4. 将引擎结果包装成独立检查结果。
5. 将哈希有效解释为证明正确。
6. 将签名有效解释为数学正确。
7. 自行提升可信等级。
8. 将旧基线证据应用于新基线。
9. 生成虚假的验证来源。
10. 绕过可信度阻断条件。

### 17.3 自动化审批

可信等级提升可以由策略引擎自动判断，但必须记录：

- 原等级。
- 新等级。
- 满足条件。
- 检查证据。
- 策略版本。
- 决策时间。

涉及人工责任的信任审批必须保留人工确认记录。

---

## 18. 与 Modlattice 其他模块的关系

| 模块 | 关系 |
|---|---|
| Modeling Core | 提供模型和基线 |
| Semantic Engine | 提供形式化语义 |
| Formal Property | 提供验证目标 |
| Proof Obligation | 提供证明任务 |
| Verification Orchestrator | 组织验证流程 |
| Verification Engine Adapter | 提供引擎接入 |
| Proof Evidence Manager | 管理证明工件 |
| Trust Manager | 评估可信等级 |
| Artifact Checker | 独立检查证明工件 |
| Audit Service | 提供审计记录 |
| Agent Runtime | 组织可信度分析 |
| MCP Server | 对外提供可信度及证据查询能力 |

### 18.1 建议接口

| 接口 | 职责 |
|---|---|
| register_proof_artifact | 登记证明工件 |
| validate_evidence_integrity | 验证证据完整性 |
| check_proof_artifact | 独立检查证明工件 |
| get_trust_level | 获取可信等级 |
| assess_verification_trust | 评估验证可信度 |
| register_assumption | 登记验证假设 |
| register_axiom | 登记公理 |
| get_tcb_snapshot | 获取可信计算基快照 |
| create_evidence_manifest | 创建证据清单 |
| reproduce_verification | 复现验证过程 |
| issue_verification_attestation | 签发验证可信声明 |
| invalidate_evidence | 使证据失效 |
| get_verification_audit | 获取验证审计记录 |

---

## 19. 非目标

本规范不负责：

1. 证明所有第三方验证引擎不存在缺陷。
2. 消除所有形式化语义建模错误。
3. 证明现实世界假设天然正确。
4. 将数字签名等同于数学证明。
5. 将哈希校验等同于工件正确性。
6. 将独立检查等同于整个系统不存在缺陷。
7. 定义所有密码学算法。
8. 代替组织级安全认证体系。
9. 证明模型中没有表达的性质。
10. 以单一数字分数代表全部验证可信度。

---

## 20. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持统一验证可信度模型 |
| AC-002 | 支持 T0～T4 可信等级 |
| AC-003 | 可信等级与验证状态独立管理 |
| AC-004 | 支持 TCB 清单管理 |
| AC-005 | 支持证明工件登记 |
| AC-006 | 支持工件完整性校验 |
| AC-007 | 支持工件来源追踪 |
| AC-008 | 支持证明工件独立检查 |
| AC-009 | 支持公理依赖审查 |
| AC-010 | 支持假设登记与版本管理 |
| AC-011 | 支持语义转换可信度声明 |
| AC-012 | 支持证据清单生成 |
| AC-013 | 支持证据与模型基线绑定 |
| AC-014 | 支持验证环境锁定 |
| AC-015 | 支持验证过程复现 |
| AC-016 | 支持证据生命周期管理 |
| AC-017 | 支持证据失效检测 |
| AC-018 | 支持验证审计 |
| AC-019 | 支持 Verification Attestation |
| AC-020 | 支持可信度阻断规则 |
| AC-021 | 支持可信度报告 |
| AC-022 | 支持 Agent 操作审计 |
| AC-023 | 不允许使用简单平均分掩盖关键可信缺陷 |
| AC-024 | 不允许将哈希或签名有效解释为证明正确 |
| AC-025 | 不允许将未独立检查的工件标记为独立检查通过 |

验收测试至少应包含：

- 正常证明工件检查。
- 工件内容被篡改。
- 工件来源缺失。
- 证明依赖不完整。
- 假设发生变化。
- 公理依赖异常。
- 语义转换不可靠。
- 验证引擎版本变化。
- 独立检查失败。
- 证据无法复现。
- 旧基线证据被错误引用。
- 可信等级提升条件不满足。

---

## 21. 架构决策记录

### ADR-FV-061：验证可信度与证明状态分离

决定：Verification Status 和 Trust Level 必须作为独立维度管理。

理由：证明结果成立与证据可信程度是不同问题。

### ADR-FV-062：建立统一 TCB 清单

决定：所有高可信等级验证必须记录可信计算基。

理由：明确验证结论依赖的可信组件。

### ADR-FV-063：证明生成与证明检查分离

决定：证明生成器不能单独决定自身工件的独立检查状态。

理由：降低验证工具链的共同失效风险。

### ADR-FV-064：假设和公理纳入治理

决定：所有影响证明结论的假设和公理必须登记。

理由：避免隐藏前提导致结论被过度解释。

### ADR-FV-065：证据完整性与证明正确性分离

决定：完整性、来源真实性和数学正确性必须分别检查。

理由：文件未被修改不代表其内容正确。

### ADR-FV-066：证据与基线绑定

决定：所有有效证明证据必须绑定明确的模型基线和语义版本。

理由：防止历史证据被错误复用。

### ADR-FV-067：可复现性作为可信度维度

决定：高可信等级必须具有可复现性要求。

理由：保证验证过程可以被重新执行和审计。

### ADR-FV-068：可信度采用多维度阻断机制

决定：可信度评估不得使用简单加权平均代替关键条件检查。

理由：关键可信缺陷不能被其他正面指标抵消。

---

## 22. 本规范冻结原则

1. 验证状态与可信等级分离。
2. 验证可信度取决于完整验证链条。
3. 关键证明工件必须具备完整来源。
4. 独立检查必须与证明生成分离。
5. 假设和公理必须纳入治理。
6. 语义转换必须具有可信度声明。
7. 证据必须绑定模型基线和语义版本。
8. 哈希有效不代表数学正确。
9. 数字签名有效不代表数学正确。
10. 有效证据必须支持审计和复现。
11. 可信等级不能替代验证结果。
12. 所有可信声明必须明确适用范围和限制。

---

## 23. 后续规范

下一份规范：

**MLT-FV-010《增量形式化验证与变更影响分析规范》**

英文名称：

Incremental Formal Verification and Change Impact Analysis Specification

重点内容：

- Incremental Verification。
- Change Impact Analysis。
- Dependency Graph。
- Proof Reuse。
- Proof Invalidation。
- Incremental Model Checking。
- Selective Re-verification。
- Baseline Comparison。
- Verification Cache。
- Dependency Closure。
- Verification Cost Optimization。
- Incremental Evidence Management。

