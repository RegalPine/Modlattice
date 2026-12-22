# MLT-MODEL-POC-14：形式化语义映射正确性与证明健全性验证规范

**文档编号**：MLT-MODEL-POC-14  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：形式化验证可信性规范  
**版本**：1.0  
**优先级**：P0  
**状态**：设计待实施

---

## 1. 建设目标

### 1.1 背景

MLT-MODEL-POC-13 已建立统一形式化语义中间表示 FSIR，并定义了原生模型到 FSIR、FSIR 到 Lean 4、SMT 和 TLA+ 的转换体系。

但存在一个必须解决的问题：

**如果原生模型到 FSIR 的转换本身存在错误，即使 Lean 证明成功，也可能只是证明了一个错误的形式化模型。**

例如：

- UML 中存在 Task 必须关联 Project 的约束；
- 形式化映射时遗漏了该约束；
- Lean 对剩余定义成功完成证明；
- 系统却错误地宣称 TaskFlow 的引用完整性已经得到证明。

这不是 Lean 的证明错误，而是形式化映射不健全。

因此，本规范建立贯穿整个形式化验证过程的可信性体系。

### 1.2 建设目标

1. 定义形式化语义映射正确性的数学基础；
2. 建立源模型语义与 FSIR 语义之间的对应关系；
3. 区分映射健全性和映射完备性；
4. 定义抽象与细化的正确性要求；
5. 定义 Lean、SMT、TLA+ 的可信边界；
6. 建立证明义务生成和验证规则；
7. 建立反例有效性检查机制；
8. 建立多后端结果裁决机制；
9. 将可信性证据关联到模型、映射、假设和工具链版本。

### 1.3 核心原则

- Soundness Before Completeness；
- Proof Does Not Repair Incorrect Formalization；
- Explicit Semantic Correspondence；
- Trust Boundary Transparency；
- Counterexample Validation；
- Assumption-Aware Verification；
- Reproducible Evidence；
- No Unsupported Proof Claims。

---

## 2. 可信验证体系本体

### 2.1 核心对象

| 对象 | 职责 |
|---|---|
| SourceSemantics | 原生模型的语义定义 |
| FormalSemantics | FSIR 中的形式化语义 |
| SemanticCorrespondence | 源语义与目标语义之间的对应关系 |
| FormalizationSoundness | 映射健全性声明 |
| FormalizationCompleteness | 映射完备性声明 |
| AbstractionRelation | 抽象模型与源模型的关系 |
| RefinementRelation | 细化模型与抽象模型的关系 |
| TrustBoundary | 可信计算边界 |
| ProofObligation | 证明义务 |
| VerificationCertificate | 验证证书或证据引用 |
| Counterexample | 反例 |
| TrustAssessment | 可信性评估 |

### 2.2 可信验证链

```text
Native Model
    |
    v
Source Semantics
    |
    v
Semantic Correspondence
    |
    v
Formalization Mapping
    |
    v
FSIR
    |
    v
Mapping Soundness Obligations
    |
    v
Backend Formalization
    |
    v
Proof / Solver / Model Checking
    |
    v
Result Validation
    |
    v
Trust Assessment
    |
    v
Verification Evidence
```

每一层必须具备独立的身份、版本和证据。

### 2.3 可信性分层

| 层次 | 验证内容 |
|---|---|
| T0 | 输入模型和元模型有效性 |
| T1 | 语义提取正确性 |
| T2 | 形式化映射正确性 |
| T3 | FSIR 内部一致性 |
| T4 | 后端转换正确性 |
| T5 | 后端执行和结果正确性 |
| T6 | 最终结论与原生模型的适用范围一致 |

T0 至 T6 是可信性检查层次，不是简单的成熟度等级。

上游缺少必要证据时，下游证明不能自动补足。

---

## 3. 形式化语义对应关系

### 3.1 基本定义

设：

- \(N\)：原生模型；
- \(\llbracket N \rrbracket\)：原生模型的语义解释；
- \(F\)：FSIR 模型；
- \(\llbracket F \rrbracket\)：FSIR 的语义解释；
- \(M\)：形式化映射；
- \(P\)：需要验证的性质。

映射过程：

\[
M : N \rightarrow F
\]

形式化验证的目标不是仅证明：

\[
\llbracket F \rrbracket \models P
\]

而是需要建立：

\[
\llbracket N \rrbracket \models P
\]

成立所需的语义对应关系。

### 3.2 语义关系

建议定义：

\[
R(n,f)
\]

表示原生模型中的语义对象 \(n\) 与 FSIR 中的语义对象 \(f\) 存在经过确认的对应关系。

对于状态系统，进一步定义：

- \(S_N\)：原生模型状态空间；
- \(S_F\)：FSIR 状态空间；
- \(T_N\)：原生状态转换；
- \(T_F\)：FSIR 状态转换。

需要证明转换映射满足所声明的语义保持条件。

不能仅依赖元素名称相同或结构相似就建立 \(R\)。

### 3.3 性质保持

假设：

\[
\llbracket F \rrbracket \models P_F
\]

若要推出：

\[
\llbracket N \rrbracket \models P_N
\]

必须证明：

1. \(P_F\) 与 \(P_N\) 存在明确对应关系；
2. 映射保留了该性质所依赖的语义；
3. 抽象没有排除可能破坏该性质的行为；
4. 假设在实际适用范围内成立。

这是 Modlattice 可信验证结论的基本约束。

---

## 4. 映射健全性与完备性

### 4.1 映射健全性 Soundness

映射健全性表示形式化映射不会在声明范围内引入错误的语义结论。

以模型行为包含关系为例，设：

- \(Traces(N)\)：原生模型的合法行为轨迹；
- \(Traces(F)\)：FSIR 的合法行为轨迹。

若 FSIR 是原生模型的过度近似，且映射关系成立：

\[
Traces(N) \subseteq Traces(F)
\]

则对于安全性质 \(P\)，如果：

\[
\forall \tau \in Traces(F),\ P(\tau)
\]

可以推出：

\[
\forall \tau \in Traces(N),\ P(\tau)
\]

即在该抽象关系成立的前提下，FSIR 的安全性质可以传递到原生模型。

但对于活性性质，不能直接采用相同推导，因为过度近似可能引入原生系统中不存在的无限行为。

必须针对性质类别分别证明保持条件。

### 4.2 映射完备性 Completeness

映射完备性表示形式化表示能够保留源模型所要求的全部相关语义。

对于行为模型，理想情况下需要：

\[
Traces(N) = Traces(F)
\]

实际工程中不一定能够实现完全相等。

因此需要记录：

- 完全保真；
- 在指定性质范围内保真；
- 过度近似；
- 不足近似；
- 部分映射；
- 未映射。

### 4.3 两者的区别

| 类型 | 核心问题 | 典型风险 |
|---|---|---|
| Soundness | 证明结论是否能够传递回源模型 | 得出错误的正确性结论 |
| Completeness | 源模型相关语义是否全部保留 | 漏掉重要性质或行为 |
| Equivalence | 双方语义是否等价 | 将不同模型误认为完全相同 |
| Refinement | 一个模型是否符合另一个模型的约束 | 错误判断实现符合规范 |

### 4.4 工程要求

每个 FormalizationMapping 必须分别记录：

- SoundnessStatus；
- CompletenessStatus；
- EquivalenceStatus；
- RefinementStatus；
- SupportedPropertyClasses；
- UnsupportedPropertyClasses；
- AssumptionReferences；
- AbstractionReferences。

不得使用一个笼统的 `VALIDATED=true` 表示所有正确性属性均已满足。

---

## 5. 抽象与细化正确性

### 5.1 抽象模型

抽象用于降低复杂度，使模型能够被后端处理。

例如：

- 将具体数据库操作抽象为原子提交；
- 将复杂消息传输抽象为消息交付事件；
- 将无限对象集合限制为有限对象集合；
- 将复杂网络结构抽象为组件依赖图。

抽象必须说明所保留的性质类别。

### 5.2 过度近似与不足近似

**过度近似 Over-approximation**

抽象模型包含源模型的全部行为，也可能包含额外行为。

\[
Behaviors(N) \subseteq Behaviors(A)
\]

对于安全性质，过度近似模型检查通过可以支持源模型安全性结论，但仍需要验证映射关系和环境假设。

**不足近似 Under-approximation**

抽象模型只包含源模型行为的一部分。

\[
Behaviors(A) \subseteq Behaviors(N)
\]

发现一个有效的抽象模型反例，通常可以为源模型提供反例候选，但必须确认该行为能够映射回源模型。

抽象模型检查通过则不能据此证明源模型所有行为安全。

### 5.3 性质相关抽象

抽象有效性必须绑定性质类别。

例如：

- 对 Task 状态合法性，忽略 UI 布局通常不会影响结论；
- 对界面可访问性，忽略 UI 布局就不再是合理抽象；
- 对数据库并发安全性，将所有操作抽象成单线程顺序执行会丢失关键语义。

### 5.4 Refinement

细化关系必须明确：

- 抽象状态；
- 具体状态；
- 状态映射；
- 操作对应；
- 前置条件；
- 后置条件；
- 不变量；
- 细化证明义务。

不能仅凭具体模型包含更多元素就认定它是抽象模型的有效细化。

---

## 6. Lean 4 可信边界

### 6.1 Lean 的保证范围

Lean 4 主要验证：

- 类型正确性；
- 命题与证明项之间的对应；
- 定理证明项的内核检查；
- 形式化定义内部的逻辑推导。

Lean 不能自动保证：

- 原生 UML 模型没有错误；
- BPMN 语义提取完整；
- FSIR 与原生模型等价；
- 业务需求没有遗漏；
- 形式化假设符合真实业务；
- 外部代码与 Lean 定义完全一致。

### 6.2 可信计算基

必须记录：

- Lean Kernel；
- Lean 工具链版本；
- Lake 构建环境；
- 依赖版本；
- 使用的公理；
- Trusted Extensions；
- 代码生成器；
- 外部输入；
- 构建与执行配置。

对于使用 `sorry`、额外公理或不透明可信扩展的证明，必须进行显式检查和标记。

### 6.3 证明证据

Lean 证明证据至少包含：

- TheoremId；
- FormalModelId；
- ObligationId；
- Lean Source Hash；
- Lean Version；
- Dependency Lock；
- Axiom Audit；
- Build Log；
- Kernel Checking Result；
- Evidence Hash。

### 6.4 证明结果

只有在可信配置下通过内核检查，才能将相应定理标记为 PROVED。

证明编译失败属于执行或证明缺口，不等于命题为假。

---

## 7. SMT 可信边界

### 7.1 SMT 的保证范围

SMT 主要用于：

- 约束可满足性；
- 约束冲突；
- 反例搜索；
- 特定理论下的逻辑推理。

其可信性依赖：

- SMT-LIB 表达正确；
- 使用的逻辑理论符合预期；
- 求解器实现和版本；
- 输入约束完整；
- 求解器结果状态正确解释。

### 7.2 SAT 解释

SAT 表示当前编码的约束存在满足模型。

它不意味着：

- 原生业务模型正确；
- 需求完整；
- 映射正确；
- 真实数据库存在对应记录。

SAT 模型必须关联到 FSIR 变量和源模型元素。

### 7.3 UNSAT 解释

UNSAT 表示当前编码约束集合不可满足。

它不意味着：

- 整个业务系统必然错误；
- 所有需求互相矛盾；
- 某一条指定业务规则必然错误。

必须通过约束追踪、分组分析或求解器支持的冲突解释能力进一步定位。

### 7.4 求解器可信性

建议分级：

- T0：求解器原始结果；
- T1：结果及输入完整性已核验；
- T2：关键结果具有独立验证证据；
- T3：使用独立求解器或可信检查器交叉验证。

不同等级必须明确展示，不能将所有结果统一描述为具有同等可信度。

---

## 8. TLA+ 可信边界

### 8.1 TLA+ 的保证范围

TLA+ 与 TLC 用于分析指定状态转换模型及其行为性质。

需要明确：

- 状态变量；
- Init；
- Next；
- 不变量；
- 时序性质；
- 常量约束；
- 状态空间边界；
- 公平性假设。

### 8.2 Model Checking 通过

通过表示在给定模型和检查范围内，工具未发现指定性质违反。

必须保留：

- TLA+ 模型 Hash；
- TLC 版本；
- 配置文件；
- 常量取值；
- 检查属性；
- 状态数量；
- 检查日志；
- 状态空间限制。

有限模型检查通过不能自动推广为无限状态系统的普遍定理。

### 8.3 反例

TLC 发现的反例必须包含：

- 初始状态；
- 状态转换序列；
- 违反的属性；
- 涉及的状态变量；
- 模型元素映射；
- 相关假设；
- 对应 Baseline。

只有能够映射回源模型语义的反例，才能升级为源模型层面的有效反例。

---

## 9. 多后端结果裁决

### 9.1 基本原则

Lean、SMT、TLA+ 的结果不能通过简单多数投票决定最终结论。

例如：

- Lean PROVED；
- SMT UNKNOWN；
- TLA+ PROPERTY_VIOLATION。

必须先检查三个任务是否验证同一个性质、使用同一 Baseline、采用一致假设和相容抽象。

### 9.2 裁决矩阵

| Lean | SMT | TLA+ | 初步处理 |
|---|---|---|---|
| PROVED | SAT | 通过 | 检查性质是否不同或 SMT 编码是否只是寻找合法实例 |
| PROVED | UNSAT | 通过 | 检查约束集合是否过度约束 |
| PROVED | UNKNOWN | 通过 | 保留 Lean 和 TLA+ 各自范围内的结论 |
| PROVED | SAT | 反例 | 检查 TLA+ 性质、模型映射和 Lean 假设 |
| PROVED | UNSAT | 反例 | 检查 Baseline、形式化定义和约束编码 |
| FAILED | SAT | 通过 | Lean 失败不能推翻其他后端结果 |
| UNKNOWN | UNKNOWN | UNKNOWN | 不能形成肯定性结论 |
| TIMEOUT | SAT | 通过 | 仅对各自已完成的验证任务作结论 |

此表是初步分析指导，不是自动裁决算法。

### 9.3 裁决步骤

1. 比较源模型 Baseline；
2. 比较 Formalization Mapping 版本；
3. 比较 Assumption 集合；
4. 比较 Abstraction 关系；
5. 比较验证性质；
6. 比较后端执行范围；
7. 检查反例是否有效；
8. 必要时独立重新执行；
9. 形成裁决报告。

### 9.4 最终裁决状态

- TRUSTED_PROOF；
- TRUSTED_COUNTEREXAMPLE；
- PARTIALLY_TRUSTED；
- INCONCLUSIVE；
- ASSUMPTION_BLOCKED；
- FORMALIZATION_BLOCKED；
- BACKEND_UNVERIFIED；
- CONFLICT_REQUIRES_REVIEW。

最终裁决必须说明结论适用的模型范围和性质范围。

---

## 10. 自动化可信性测试

### 10.1 映射错误测试

至少构造：

1. 删除源模型中的关键约束映射；
2. 错误映射关系方向；
3. 遗漏状态转换；
4. 将并行流程错误转换为顺序流程；
5. 忽略对象基数；
6. 忽略架构依赖方向。

预期：可信性检查能够识别对应的语义缺口，或明确报告当前尚无能力检测。

### 10.2 证明边界测试

- Lean 中引入未经批准的公理；
- Lean 使用不允许的证明占位符；
- SMT 修改约束但保留旧证据；
- TLA+ 缩小状态空间却沿用旧结论；
- 后端版本变化但不更新执行记录；
- Agent 伪造 PROVED 状态。

预期：证据检查和状态治理拒绝不符合要求的可信性声明。

### 10.3 反例测试

至少验证：

- 原生模型反例；
- FSIR 反例；
- 后端反例；
- 无法映射回源模型的反例；
- 假设不满足导致的反例；
- 抽象引入的额外反例。

反例无法映射回原生模型时，必须标记为抽象层反例或待裁决反例。

---

## 11. 可信性评估模型

### 11.1 TrustAssessment

建议包含：

```text
TrustAssessment
├── AssessmentId
├── SourceBaselineId
├── FormalModelId
├── MappingVersions
├── AssumptionSet
├── AbstractionSet
├── ProofObligations
├── BackendExecutions
├── SoundnessEvidence
├── CompletenessAssessment
├── CounterexampleAssessment
├── TrustBoundary
├── OverallStatus
└── AssessmentReport
```

### 11.2 评估维度

| 维度 | 评价内容 |
|---|---|
| Input Integrity | 输入资产完整性 |
| Semantic Extraction | 原生语义提取 |
| Mapping Soundness | 映射健全性 |
| Mapping Coverage | 语义覆盖 |
| Assumption Validity | 假设有效性 |
| Abstraction Validity | 抽象适用性 |
| Backend Integrity | 后端执行可信性 |
| Evidence Integrity | 证据完整性 |
| Reproducibility | 复现能力 |

### 11.3 评估状态

- NOT_ASSESSED；
- PARTIALLY_ASSESSED；
- VERIFIED_WITHIN_SCOPE；
- BLOCKED；
- INCONCLUSIVE；
- INVALIDATED。

不得通过简单平均各项分数得出最终可信性结论。

关键可信性条件属于必要门槛，而非可以相互抵消的评分项。

---

## 12. Rust 模块设计

建议新增：

```text
crates/
├── formal-trust-core/
├── semantic-correspondence/
├── mapping-soundness/
├── mapping-completeness/
├── abstraction-validator/
├── refinement-validator/
├── backend-trust-assessment/
├── counterexample-validator/
└── trust-evidence/
```

模块职责：

| 模块 | 职责 |
|---|---|
| formal-trust-core | 可信性领域对象 |
| semantic-correspondence | 语义对应关系 |
| mapping-soundness | 映射健全性义务 |
| mapping-completeness | 映射覆盖与完备性分析 |
| abstraction-validator | 抽象关系检查 |
| refinement-validator | 细化关系检查 |
| backend-trust-assessment | 后端可信性评估 |
| counterexample-validator | 反例验证 |
| trust-evidence | 可信性证据 |

首期可以将部分模块合并实现，但必须保留明确的领域职责。

---

## 13. P0/P1/P2 实施优先级

### P0

- 可信性对象本体；
- Source Baseline 绑定；
- Formalization Mapping 版本；
- Soundness 与 Completeness 分离；
- Assumption 绑定；
- Abstraction 记录；
- Lean 可信边界；
- SMT 原始结果保留；
- TLA+ 状态空间范围记录；
- 反例来源追踪；
- TrustAssessment；
- 可信性测试集。

### P1

- 映射健全性自动证明；
- 抽象健全性验证；
- 细化证明；
- SMT 独立结果核验；
- 多后端冲突自动分析；
- 可信证据独立验证工具。

### P2

- 多种语义体系间的通用保真证明；
- 自动生成映射正确性定理；
- 可信编译链；
- 复杂系统组合证明；
- 更高级的形式化可信性分析。

---

## 14. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-094 | 可信性架构 | 分层可信验证 |
| ADR-MODEL-POC-095 | 映射正确性 | 健全性与完备性分离 |
| ADR-MODEL-POC-096 | 抽象验证 | 性质相关的抽象正确性 |
| ADR-MODEL-POC-097 | Lean 可信边界 | 内核检查与可信扩展审计 |
| ADR-MODEL-POC-098 | SMT 可信边界 | 原始结果与独立核验 |
| ADR-MODEL-POC-099 | TLA+ 可信边界 | 状态空间和模型范围显式记录 |
| ADR-MODEL-POC-100 | 反例可信性 | 源模型映射验证 |
| ADR-MODEL-POC-101 | 多后端裁决 | 不采用多数投票 |
| ADR-MODEL-POC-102 | 最终可信性评估 | 必要条件门禁 |

以上为候选 ADR，正式冻结前需核对 ADR 注册表。

---

## 15. 验收标准

本规范的技术 PoC 至少应证明：

1. 删除关键映射约束后，系统能够发现覆盖缺口或健全性证据不足；
2. Lean 定理证明通过时，能够检查公理和可信扩展；
3. SMT SAT/UNSAT 结果保留原始约束及执行信息；
4. TLA+ 结果明确绑定模型和状态空间范围；
5. 抽象模型反例能够区分源模型反例和抽象层反例；
6. 证明结果能够追溯到源模型 Revision；
7. 模型、映射、假设或工具链变化能够触发证据重新评估；
8. Agent 无法自行修改可信性评估结果；
9. 多后端冲突不会被简单多数投票消解；
10. 最终报告明确说明结论的适用范围和限制。

---

## 16. 最终结论

MLT-MODEL-POC-14 建立 Modlattice 形式化验证体系的可信性基础。

最重要的原则是：

**证明后端证明的是形式化表达中的命题，而 Modlattice 必须进一步证明或论证该形式化表达能够正确代表原生模型的目标语义。**

完整可信链：

`Native Model → Source Semantics → Semantic Mapping → FSIR → Mapping Soundness → Backend Verification → Evidence Validation → Trust Assessment`

Lean 4、SMT、TLA+ 可以提供不同类型的验证能力，但没有任何单一后端能够自动保证整条链路正确。

因此，Modlattice 的形式化验证能力不能只以成功生成多少证明、运行多少求解器或检查多少状态来衡量。

真正的衡量标准是：

- 结论是否正确；
- 语义映射是否可信；
- 假设是否透明；
- 反例是否有效；
- 证据是否可复现；
- 结论是否严格限定在已验证的范围内。

**文档状态：设计待实施。**