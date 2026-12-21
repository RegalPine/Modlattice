# MLT-FV-010：增量形式化验证与变更影响分析规范

**Incremental Formal Verification and Change Impact Analysis Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-010 |
| 规范名称 | 增量形式化验证与变更影响分析规范 |
| 英文名称 | Incremental Formal Verification and Change Impact Analysis Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-009 |
| 核心领域 | Incremental Verification、Change Impact Analysis、Proof Reuse、Evidence Invalidation |

---

## 2. 规范目标

本规范定义 Modlattice 在模型持续演进过程中，如何识别变更影响、复用既有验证结果、执行增量验证，以及维护证明证据的有效性。

核心目标：

1. 建立模型变更识别机制。
2. 建立验证依赖关系图。
3. 建立变更影响分析模型。
4. 建立证明义务增量更新机制。
5. 建立已有证明的复用规则。
6. 建立证明证据失效机制。
7. 建立选择性重新验证机制。
8. 建立增量模型检查机制。
9. 建立验证缓存与结果索引机制。
10. 优化验证资源消耗，同时保证验证结论的可靠性。

### 2.1 核心问题

在 Modlattice 中，一个模型通常会经历：

```text
Model v1
   |
   v
Model v2
   |
   v
Model v3
   |
   v
Model v4
```

每次模型变化都可能影响：

- 形式化语义。
- 形式化属性。
- 证明义务。
- 语义转换。
- 验证引擎输入。
- 已有证明工件。
- 跨模型一致性。
- 模型精化关系。
- 工程生成结果。

如果每次变化都重新执行所有验证，会造成明显的资源浪费。

但如果直接复用历史验证结果，又可能产生错误的证明结论。

因此，本规范确立以下原则：

**只复用能够证明其适用条件仍然成立的验证结果；无法确认安全复用时，必须重新验证。**

---

## 3. 基本术语

| 术语 | 定义 |
|---|---|
| Incremental Verification | 增量验证 |
| Change Set | 变更集合 |
| Change Impact | 变更影响 |
| Dependency Graph | 验证依赖图 |
| Proof Reuse | 证明复用 |
| Proof Invalidation | 证明失效 |
| Re-verification | 重新验证 |
| Selective Verification | 选择性验证 |
| Verification Cache | 验证缓存 |
| Baseline Comparison | 基线比较 |
| Dependency Closure | 依赖闭包 |
| Proof Context | 证明上下文 |
| Semantic Fingerprint | 语义指纹 |
| Verification Delta | 验证增量 |
| Reuse Eligibility | 复用资格 |

---

## 4. 总体架构

### 4.1 架构组件

增量验证能力由以下组件构成：

| 组件 | 职责 |
|---|---|
| Change Detector | 检测模型及相关对象变更 |
| Baseline Manager | 管理模型基线 |
| Change Classifier | 对变更进行分类 |
| Dependency Graph Manager | 管理验证依赖关系 |
| Impact Analyzer | 分析变更影响范围 |
| Proof Reuse Manager | 判断证明是否可以复用 |
| Evidence Invalidation Manager | 管理证据失效 |
| Incremental Verification Planner | 生成增量验证计划 |
| Verification Cache | 存储可复用验证结果 |
| Verification Orchestrator | 执行验证任务 |
| Result Reconciler | 合并新旧验证结果 |

### 4.2 处理流程

```text
Model Change
     |
     v
Create Change Set
     |
     v
Compare Baselines
     |
     v
Classify Changes
     |
     v
Update Dependency Graph
     |
     v
Analyze Impact
     |
     v
Evaluate Proof Reuse
     |
     v
Build Verification Plan
     |
     +----------------------+
     |                      |
     v                      v
Reuse Valid Evidence    Re-verify
     |                      |
     +----------+-----------+
                |
                v
        Reconcile Results
                |
                v
        Update Evidence
                |
                v
        Publish New Baseline
```

### 4.3 架构约束

1. 变更分析必须基于明确的源基线和目标基线。
2. 验证依赖关系必须能够追踪。
3. 证明复用必须通过资格检查。
4. 证据失效必须具有明确原因。
5. 增量验证不得降低原有验证目标的严格程度。
6. 无法确定影响范围时必须扩大验证范围。
7. 增量结果必须形成新的验证记录。
8. 新基线不能直接继承所有旧基线的证明状态。

---

## 5. 变更模型

### 5.1 Change Set

Change Set 表示两个模型基线之间的变更集合。

定义：

\[
\Delta(M_a,M_b)=\{c_1,c_2,\ldots,c_n\}
\]

其中：

- \(M_a\)：源模型基线。
- \(M_b\)：目标模型基线。
- \(c_i\)：单项变更。

### 5.2 Change 元模型

```text
ChangeSet
 ├── change_set_id
 ├── source_baseline
 ├── target_baseline
 ├── changes[]
 ├── change_summary
 ├── created_by
 ├── created_at
 └── status

ModelChange
 ├── change_id
 ├── target_element
 ├── operation
 ├── before_snapshot
 ├── after_snapshot
 ├── change_type
 ├── semantic_impact
 ├── source
 └── metadata
```

### 5.3 变更操作

支持：

- CREATE。
- UPDATE。
- DELETE。
- MOVE。
- RENAME。
- REPLACE。
- REFACTOR。
- RELINK。
- REORDER。
- RECONFIGURE。

注意：RENAME、MOVE 等结构变更不一定是语义变更，必须根据模型语义和引用关系判断。

### 5.4 变更分类

| 类型 | 说明 |
|---|---|
| STRUCTURAL_CHANGE | 模型结构变化 |
| TYPE_CHANGE | 类型变化 |
| VALUE_CHANGE | 属性值变化 |
| CONSTRAINT_CHANGE | 约束变化 |
| SEMANTIC_CHANGE | 语义变化 |
| BEHAVIOR_CHANGE | 行为变化 |
| RELATIONSHIP_CHANGE | 关系变化 |
| REFERENCE_CHANGE | 引用变化 |
| ASSUMPTION_CHANGE | 假设变化 |
| AXIOM_CHANGE | 公理变化 |
| PROPERTY_CHANGE | 验证属性变化 |
| TRANSFORMATION_CHANGE | 转换规则变化 |
| ENVIRONMENT_CHANGE | 验证环境变化 |
| DEPENDENCY_CHANGE | 外部依赖变化 |

### 5.5 变更严重程度

| 级别 | 名称 | 说明 |
|---|---|---|
| C0 | METADATA_ONLY | 不影响模型语义的元数据变化 |
| C1 | LOCAL_CHANGE | 局部变化 |
| C2 | DEPENDENCY_CHANGE | 影响关联元素或依赖关系 |
| C3 | SEMANTIC_CHANGE | 影响形式化语义 |
| C4 | GLOBAL_CHANGE | 可能影响模型全局或证明基础 |

严重程度用于辅助规划，不直接决定是否可以复用证明。

---

## 6. 基线比较

### 6.1 Baseline Identity

每个模型基线必须具有唯一标识。

基线至少记录：

- Model ID。
- Model Version。
- Model Content Hash。
- Semantic Version。
- Formal Property Version。
- Dependency Snapshot。
- Assumption Snapshot。
- Axiom Snapshot。
- Transformation Version。

### 6.2 比较维度

Baseline Comparison 必须支持：

1. 元素存在性比较。
2. 元素属性比较。
3. 类型比较。
4. 关系比较。
5. 约束比较。
6. 语义比较。
7. 行为转换比较。
8. 依赖比较。
9. 假设和公理比较。
10. 形式化属性比较。

### 6.3 语义差异优先

结构差异不一定意味着语义差异。

例如：

- 元素重命名可能不影响语义。
- 元素位置变化通常不影响语义。
- 约束表达式的等价重写可能不影响语义。
- 属性类型变化可能影响语义。
- 新增默认值可能改变语义。
- 删除关系可能改变模型可满足性。

因此，必须提供语义差异识别能力。

### 6.4 Semantic Fingerprint

定义语义指纹：

\[
SF(M)=H(CanonicalSemanticRepresentation(M))
\]

其中：

- \(H\)：密码学哈希函数。
- CanonicalSemanticRepresentation：规范化语义表示。

语义指纹必须基于规范化语义表示，而不是直接基于源文件字节。

语义指纹只能用于识别规范化输入是否一致，不能单独证明两个模型在数学意义上语义等价。

---

## 7. 验证依赖图

### 7.1 定义

Verification Dependency Graph 描述模型对象、形式化属性、证明义务、转换规则和证据之间的依赖关系。

定义：

\[
G_v=(V_v,E_v)
\]

其中：

- \(V_v\)：验证依赖节点。
- \(E_v\)：依赖边。

### 7.2 节点类型

支持：

- MODEL_ELEMENT。
- MODEL_BASELINE。
- SEMANTIC_DEFINITION。
- FORMAL_PROPERTY。
- PROOF_OBLIGATION。
- ASSUMPTION。
- AXIOM。
- LEMMA。
- TRANSFORMATION。
- ENGINE_CONFIGURATION。
- VERIFICATION_TASK。
- PROOF_ARTIFACT。
- EVIDENCE。

### 7.3 依赖边

支持：

| 关系 | 含义 |
|---|---|
| USES | 使用 |
| REFERENCES | 引用 |
| DERIVES_FROM | 派生自 |
| DEPENDS_ON | 依赖 |
| PROVES | 证明 |
| TRANSFORMS | 转换 |
| REFINES | 精化 |
| INVALIDATES | 使其失效 |
| VALIDATES | 验证 |

### 7.4 依赖图约束

1. 节点必须有唯一标识。
2. 边必须具有明确语义。
3. 依赖关系必须支持版本化。
4. 删除节点必须检查关联依赖。
5. 循环依赖必须显式检测。
6. 证明义务依赖必须满足 MLT-FV-004 的约束。
7. 依赖图更新必须保留历史快照。

### 7.5 依赖闭包

对目标节点 \(v\)，定义其传递依赖闭包：

\[
Deps^*(v)=\{u\mid u\leadsto v\}
\]

影响分析必须能够计算：

- 上游依赖闭包。
- 下游影响闭包。
- 共享依赖。
- 受影响证明义务。
- 受影响证据。

---

## 8. 变更影响分析

### 8.1 目标

Impact Analyzer 根据 Change Set 和 Verification Dependency Graph，识别哪些验证对象可能受到影响。

### 8.2 影响分类

| 分类 | 说明 |
|---|---|
| DIRECT_IMPACT | 直接修改的对象 |
| TRANSITIVE_IMPACT | 通过依赖关系传播的影响 |
| SEMANTIC_IMPACT | 语义层面影响 |
| PROOF_IMPACT | 证明义务影响 |
| EVIDENCE_IMPACT | 证据有效性影响 |
| ENVIRONMENT_IMPACT | 验证环境影响 |
| CROSS_MODEL_IMPACT | 跨模型影响 |

### 8.3 影响传播

设变更节点集合为 \(C\)，影响集合为：

\[
Impact(C)=Reachable_{G_v}(C)
\]

但不能简单地把所有可达节点都判定为必然失效。

必须结合依赖类型和影响规则，区分：

- 必须重新验证。
- 可能需要重新验证。
- 可以复用。
- 不受影响。
- 无法判断。

### 8.4 影响规则

示例：

| 变更 | 影响对象 | 默认处理 |
|---|---|---|
| 模型名称修改 | 元数据 | 不重新验证，需确认无语义影响 |
| 属性类型修改 | 类型检查及相关 PO | 重新验证 |
| 约束修改 | 一致性及相关 PO | 重新验证 |
| 假设修改 | 依赖该假设的 PO | 重新验证 |
| 公理修改 | 相关证明依赖闭包 | 重新验证 |
| 语义版本修改 | 依赖该语义的验证任务 | 重新验证或重新证明等价性 |
| 验证引擎版本修改 | 引擎相关证据 | 根据策略复核或重放 |
| 证明检查器版本修改 | 检查结果 | 按检查策略重新检查 |
| UI 展示变化 | 不涉及语义的模型对象 | 通常无需重新验证 |
| 转换规则修改 | 依赖该转换的验证结果 | 重新验证 |

### 8.5 影响不确定性

当系统无法证明某项变更不影响某个证明时，必须采用保守策略：

\[
UnknownImpact\Rightarrow Reverification
\]

不得将“未发现影响”解释为“证明一定有效”。

---

## 9. Proof Reuse

### 9.1 证明复用定义

Proof Reuse 是在新模型基线上复用历史验证结果或证明工件，而不是重新执行完整验证。

证明复用必须满足适用条件。

### 9.2 复用类型

| 类型 | 说明 |
|---|---|
| RESULT_REUSE | 复用历史验证结果 |
| ARTIFACT_REUSE | 复用历史证明工件 |
| LEMMA_REUSE | 复用已证明引理 |
| SUBGOAL_REUSE | 复用子证明结果 |
| CACHE_REUSE | 复用验证缓存 |
| CHECKER_REUSE | 复用已通过检查的工件 |

### 9.3 复用资格

定义：

\[
EligibleReuse(P,M_b)
\]

表示证明 \(P\) 是否可以在新基线 \(M_b\) 上复用。

至少需要检查：

1. 原始证明义务是否一致。
2. 证明上下文是否一致。
3. 模型语义是否一致。
4. 假设和公理是否一致。
5. 依赖闭包是否一致。
6. 语义转换是否一致。
7. 验证范围是否一致。
8. 证明工件是否完整。
9. 可信策略是否允许复用。

### 9.4 证明复用规则

**规则 PR-001：上下文一致**

只有当证明上下文与新上下文完全一致，或已经证明两者存在适用的等价关系时，才能直接复用。

**规则 PR-002：依赖闭包一致**

证明依赖的模型元素、假设、公理和引理必须仍然有效。

**规则 PR-003：目标一致**

新验证目标必须与历史证明目标相同，或者存在经过证明的目标蕴含关系。

**规则 PR-004：证据完整**

历史证明工件必须通过完整性检查。

**规则 PR-005：语义版本一致**

语义版本变化时，必须重新验证，或者证明旧语义与新语义之间的相关保持关系。

**规则 PR-006：范围一致**

不得将局部范围证明扩大为全模型证明。

**规则 PR-007：可信策略一致**

新的可信策略不得低于当前验证任务所要求的最低等级。

### 9.5 复用等级

| 等级 | 名称 | 说明 |
|---|---|---|
| R0 | NO_REUSE | 不允许复用 |
| R1 | RESULT_REUSE | 复用历史结果作为参考 |
| R2 | ARTIFACT_REUSE | 复用证明工件并重新检查 |
| R3 | PROOF_REUSE | 证明上下文和目标已证明适用 |
| R4 | DERIVATION_REUSE | 复用证明依赖和推导结构，并验证新的适用条件 |

R1 不得直接作为新基线的 PROVED 结论。

### 9.6 复用决策

```text
Proof Reuse Request
       |
       v
Check Baseline
       |
       v
Check Semantic Context
       |
       v
Check Assumptions
       |
       v
Check Dependency Closure
       |
       v
Check Artifact Integrity
       |
       v
Check Verification Scope
       |
       +---- All Conditions Valid ----> Reuse
       |
       +---- Conditions Changed ------> Re-verify
       |
       +---- Unknown -----------------> Conservative Re-verify
```

---

## 10. Proof Invalidation

### 10.1 定义

Proof Invalidation 表示历史证明不再满足当前模型基线或验证上下文的适用条件。

失效不意味着原证明在其历史上下文中错误，只意味着它不能直接支持当前验证结论。

### 10.2 失效类型

- MODEL_CHANGED。
- PROPERTY_CHANGED。
- SEMANTIC_CHANGED。
- ASSUMPTION_CHANGED。
- AXIOM_CHANGED。
- DEPENDENCY_CHANGED。
- TRANSFORMATION_CHANGED。
- ENGINE_CHANGED。
- CHECKER_CHANGED。
- ENVIRONMENT_CHANGED。
- EVIDENCE_CORRUPTED。
- TRUST_POLICY_CHANGED。

### 10.3 失效范围

支持：

- ELEMENT_LEVEL。
- PROPERTY_LEVEL。
- PROOF_OBLIGATION_LEVEL。
- MODEL_LEVEL。
- MODEL_SET_LEVEL。
- BASELINE_LEVEL。
- GLOBAL_LEVEL。

### 10.4 失效传播

失效必须沿证明依赖关系传播。

如果证明 \(P_2\) 依赖引理 \(P_1\)，而 \(P_1\) 失效，则 \(P_2\) 必须进入重新评估状态。

但若 \(P_2\) 不依赖 \(P_1\)，不得无理由扩大失效范围。

### 10.5 失效记录

```text
ProofInvalidation
 ├── invalidation_id
 ├── proof_id
 ├── source_change_set
 ├── reason
 ├── affected_scope
 ├── dependency_path
 ├── invalidated_at
 ├── previous_status
 └── recommended_action
```

### 10.6 状态转换

```text
VALID
  |
  v
IMPACT_DETECTED
  |
  +----> REUSE_ELIGIBLE
  |
  +----> REVALIDATION_REQUIRED
  |
  +----> INVALIDATED
  |
  v
REVALIDATED
  |
  v
VALID
```

系统必须保留历史证明及其失效记录，不得直接删除。

---

## 11. 增量验证计划

### 11.1 Verification Delta

Verification Delta 表示目标基线相对于源基线需要新增或重新执行的验证任务集合。

定义：

\[
VD=V_{required}-V_{reusable}
\]

其中：

- \(V_{required}\)：目标基线所需验证任务。
- \(V_{reusable}\)：符合复用条件的验证任务。

### 11.2 计划模型

```text
IncrementalVerificationPlan
 ├── plan_id
 ├── source_baseline
 ├── target_baseline
 ├── change_set_id
 ├── impact_summary
 ├── reusable_tasks[]
 ├── revalidation_tasks[]
 ├── invalidated_evidence[]
 ├── skipped_tasks[]
 ├── risk_assessment
 ├── execution_order[]
 ├── estimated_cost
 └── status
```

### 11.3 任务分类

- REUSE。
- RECHECK。
- REVERIFY。
- FULL_VERIFY。
- SKIP。
- MANUAL_REVIEW。

### 11.4 任务优先级

建议优先级：

1. 语义和类型基础检查。
2. 直接受影响的证明义务。
3. 依赖于受影响证明的下游任务。
4. 跨模型一致性检查。
5. 行为及时序属性检查。
6. 工程符合性检查。
7. 其他低风险验证任务。

### 11.5 计划完整性

增量计划必须说明：

- 哪些任务重新执行。
- 哪些任务复用。
- 哪些任务被跳过。
- 跳过原因。
- 哪些证据失效。
- 哪些影响尚未确定。
- 是否存在未覆盖验证目标。

---

## 12. 增量模型检查

### 12.1 适用范围

增量模型检查主要针对：

- 状态机模型。
- 并发模型。
- 行为模型。
- 时序属性。
- 有限状态模型。
- 约束模型。

### 12.2 增量分析维度

支持：

- 状态空间差异分析。
- 转换关系差异分析。
- 初始状态差异分析。
- 状态标记差异分析。
- 公平性配置差异分析。
- 时序属性差异分析。
- 环境假设差异分析。

### 12.3 复用边界

如果模型新增状态或转换，历史状态空间探索结果通常不能直接证明新模型完整满足属性。

如果修改了时序属性，即使状态空间不变，也必须重新检查新属性。

如果改变公平性假设，依赖原公平性条件的活性结论必须重新评估。

### 12.4 有界验证

对于有限深度或有限状态范围的检查，必须记录：

- 探索深度。
- 状态空间范围。
- 状态数。
- 转换数。
- 截断条件。
- 未探索区域。

不得将历史有界验证结果直接扩展为新模型的无界结论。

---

## 13. 验证缓存

### 13.1 定义

Verification Cache 用于保存可复用的验证输入、结果、证明工件和依赖元数据。

### 13.2 缓存键

建议使用：

\[
K=H(
PO\_Fingerprint,
Context\_Fingerprint,
Semantic\_Version,
Engine\_Version,
Configuration
)
\]

实际缓存键还必须包含影响验证结果的其他依赖。

不能仅使用模型文件名、PO ID 或模型版本号作为缓存键。

### 13.3 缓存元数据

```text
VerificationCacheEntry
 ├── cache_key
 ├── proof_obligation_fingerprint
 ├── context_fingerprint
 ├── semantic_version
 ├── engine_version
 ├── checker_version
 ├── configuration_hash
 ├── assumptions_hash
 ├── dependencies_hash
 ├── result
 ├── artifact_refs[]
 ├── trust_level
 ├── created_at
 ├── last_accessed_at
 └── validity_status
```

### 13.4 缓存命中规则

缓存命中后仍必须执行适用性检查。

必须确认：

- 输入一致。
- 语义一致。
- 假设一致。
- 依赖一致。
- 配置一致。
- 证据完整。
- 缓存未失效。

缓存命中不代表验证结论自动有效。

### 13.5 缓存失效

支持：

- TTL_EXPIRED。
- DEPENDENCY_CHANGED。
- SEMANTIC_CHANGED。
- ENGINE_VERSION_CHANGED。
- POLICY_CHANGED。
- ARTIFACT_CORRUPTED。
- MANUAL_INVALIDATION。

---

## 14. 结果合并与基线发布

### 14.1 Result Reconciliation

增量验证完成后，必须将：

- 本次新验证结果。
- 复用的有效证明。
- 重新检查的历史工件。
- 未执行的验证任务。
- 失效证据。

统一合并为目标基线的验证视图。

### 14.2 合并原则

1. 新结果必须绑定目标基线。
2. 复用结果必须具有复用依据。
3. 失效结果不得继续标记为当前有效。
4. 未执行任务必须明确显示。
5. 旧基线结果必须保留历史记录。
6. 合并不得改变原始证明工件。
7. 合并必须记录依赖关系。

### 14.3 Baseline Verification Snapshot

```text
BaselineVerificationSnapshot
 ├── snapshot_id
 ├── model_baseline
 ├── verification_coverage
 ├── active_proofs[]
 ├── reused_proofs[]
 ├── newly_verified_proofs[]
 ├── invalidated_proofs[]
 ├── pending_tasks[]
 ├── trust_summary
 ├── evidence_manifest
 └── created_at
```

### 14.4 发布条件

只有在满足目标基线的最低验证策略后，才能发布验证快照。

如果仍存在未完成的强制验证任务，必须标记为：

- PARTIALLY_VERIFIED。
- VERIFICATION_PENDING。

不得标记为 COMPLETE。

---

## 15. 性能与资源治理

### 15.1 优化目标

增量验证需要降低：

- 重复证明计算。
- 重复语义转换。
- 重复模型检查。
- 重复证据生成。
- 无必要的全量验证。
- 资源竞争。

### 15.2 调度策略

支持：

- DEPENDENCY_AWARE_SCHEDULING。
- PRIORITY_SCHEDULING。
- PARALLEL_EXECUTION。
- RESOURCE_AWARE_SCHEDULING。
- COST_AWARE_SCHEDULING。
- INCREMENTAL_BATCHING。

### 15.3 资源限制

每个增量验证计划必须支持：

- 最大并行任务数。
- 单任务超时。
- 总执行时限。
- 内存限制。
- CPU 限制。
- 临时存储限制。
- 引擎特定限制。

### 15.4 性能指标

| 指标 | 说明 |
|---|---|
| Reuse Ratio | 证明复用比例 |
| Reverification Ratio | 重新验证比例 |
| Cache Hit Rate | 缓存命中率 |
| Impact Analysis Time | 影响分析耗时 |
| Verification Time Saved | 节省的验证时间 |
| Evidence Reuse Rate | 证据复用比例 |
| Invalidated Proof Count | 失效证明数量 |
| Full Verification Avoidance | 全量验证避免比例 |

性能优化不得降低验证完整性和可信度要求。

---

## 16. 安全与治理

### 16.1 变更安全

Change Set 必须具有来源和责任主体。

对于关键模型、语义和公理变更，必须支持审批和审计。

### 16.2 证明复用安全

必须防止：

- 跨项目错误复用证明。
- 跨模型版本错误复用。
- 跨语义版本错误复用。
- 未授权读取证明缓存。
- 恶意修改缓存内容。
- 伪造复用资格。
- 利用缓存绕过验证策略。

### 16.3 Agent 权限

Agent 可以：

- 识别模型变更。
- 分析依赖关系。
- 生成增量验证计划。
- 推荐证明复用。
- 解释证据失效原因。

Agent 不得：

- 绕过复用资格检查。
- 将历史结果直接提升为新基线证明。
- 删除失效证据。
- 修改证明依赖关系以规避验证。
- 隐藏未重新验证的属性。
- 将未知影响解释为无影响。

---

## 17. 核心服务接口

### 17.1 Change Management

| 接口 | 职责 |
|---|---|
| create_change_set | 创建变更集合 |
| compare_baselines | 比较模型基线 |
| classify_changes | 分类变更 |
| get_change_details | 获取变更详情 |

### 17.2 Impact Analysis

| 接口 | 职责 |
|---|---|
| analyze_change_impact | 分析变更影响 |
| get_affected_properties | 获取受影响属性 |
| get_affected_proof_obligations | 获取受影响证明义务 |
| get_affected_evidence | 获取受影响证据 |
| get_dependency_closure | 获取依赖闭包 |

### 17.3 Proof Reuse

| 接口 | 职责 |
|---|---|
| evaluate_proof_reuse | 评估证明复用资格 |
| reuse_proof_artifact | 复用证明工件 |
| reuse_verified_lemma | 复用已证明引理 |
| get_reuse_decision | 获取复用决策 |

### 17.4 Incremental Verification

| 接口 | 职责 |
|---|---|
| create_incremental_plan | 创建增量验证计划 |
| execute_incremental_plan | 执行增量验证计划 |
| reverify_affected_properties | 重新验证受影响属性 |
| reconcile_verification_results | 合并验证结果 |
| publish_verification_snapshot | 发布验证快照 |

### 17.5 Evidence Management

| 接口 | 职责 |
|---|---|
| invalidate_proof_evidence | 使证明证据失效 |
| validate_reused_evidence | 验证复用证据 |
| get_invalidation_history | 获取失效历史 |
| get_incremental_evidence_report | 获取增量证据报告 |

---

## 18. 与其他规范的关系

| 规范 | 依赖关系 |
|---|---|
| MLT-FV-001 | 使用形式化验证总体架构 |
| MLT-FV-002 | 使用形式化语义版本 |
| MLT-FV-003 | 管理形式化属性变化 |
| MLT-FV-004 | 管理证明义务及其依赖 |
| MLT-FV-005 | 调度增量验证引擎任务 |
| MLT-FV-006 | 处理模型一致性变化 |
| MLT-FV-007 | 处理精化和转换变化 |
| MLT-FV-008 | 处理行为及时序模型变化 |
| MLT-FV-009 | 管理证据可信度和失效 |
| MLT-FV-010 | 定义增量验证和变更影响 |

---

## 19. 非目标

本规范不负责：

1. 重新定义形式化语义。
2. 重新定义证明义务体系。
3. 保证所有模型变化都能被自动分析。
4. 保证所有证明都可以复用。
5. 将缓存命中视为证明成立。
6. 将结构相似视为语义等价。
7. 将局部证明扩展为全局证明。
8. 将有限状态探索结果扩展为无限状态证明。
9. 以性能优化替代验证完整性。
10. 自动批准所有高风险模型变更。

---

## 20. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持 Change Set 创建 |
| AC-002 | 支持模型基线比较 |
| AC-003 | 支持结构及语义变更分类 |
| AC-004 | 支持验证依赖图 |
| AC-005 | 支持上游和下游依赖分析 |
| AC-006 | 支持变更影响传播 |
| AC-007 | 支持直接及间接影响识别 |
| AC-008 | 支持证明复用资格评估 |
| AC-009 | 支持证明工件复用 |
| AC-010 | 支持证明依赖闭包检查 |
| AC-011 | 支持假设和公理变更检测 |
| AC-012 | 支持证明失效管理 |
| AC-013 | 支持失效影响传播 |
| AC-014 | 支持增量验证计划生成 |
| AC-015 | 支持选择性重新验证 |
| AC-016 | 支持验证缓存 |
| AC-017 | 支持缓存完整性校验 |
| AC-018 | 支持缓存失效机制 |
| AC-019 | 支持增量模型检查 |
| AC-020 | 支持新旧验证结果合并 |
| AC-021 | 支持目标基线验证快照 |
| AC-022 | 支持复用过程审计 |
| AC-023 | 不允许未经资格检查直接复用证明 |
| AC-024 | 不允许将未知影响判定为无影响 |
| AC-025 | 不允许将未完成验证的基线标记为完整验证 |
| AC-026 | 支持增量验证性能指标 |

### 20.1 必须通过的场景测试

**场景 A：无语义影响的元数据修改**

- 修改模型显示名称。
- 生成 Change Set。
- 识别为元数据变化。
- 确认相关语义指纹不变。
- 在策略允许的条件下复用原有证明。

**场景 B：约束修改**

- 修改一个形式化约束。
- 识别受影响的 Proof Obligation。
- 传播至相关证明依赖。
- 重新验证受影响属性。
- 保留未受影响的有效证据。

**场景 C：假设修改**

- 修改某个环境假设。
- 找出依赖该假设的证明。
- 使相关证明进入重新评估。
- 不影响不依赖该假设的证明。

**场景 D：语义版本修改**

- 修改语义定义版本。
- 识别依赖旧语义的验证结果。
- 禁止未经证明的直接复用。
- 重新验证或建立语义保持关系。

**场景 E：缓存命中**

- 使用相同验证输入发起任务。
- 查询缓存。
- 验证输入、上下文、配置和依赖。
- 通过检查后复用有效结果。

**场景 F：缓存污染**

- 修改缓存中的证明工件。
- 执行完整性校验。
- 识别工件异常。
- 禁止复用并记录审计事件。

**场景 G：跨基线复用**

- 在旧基线完成证明。
- 创建新基线。
- 对比证明上下文和依赖闭包。
- 只有满足复用条件时才能将结果纳入新基线验证快照。

---

## 21. 架构决策记录

### ADR-FV-069：以变更集合驱动增量验证

决定：所有增量验证必须以明确的 Change Set 为输入。

理由：建立可审计的模型变更与验证关系。

### ADR-FV-070：建立统一验证依赖图

决定：模型、属性、证明义务和证据必须纳入统一依赖关系管理。

理由：支持精确影响分析和证明失效传播。

### ADR-FV-071：证明复用必须经过资格评估

决定：禁止依据历史 PROVED 状态直接复用证明。

理由：确保历史证明仍然适用于新上下文。

### ADR-FV-072：影响不确定时采取保守策略

决定：无法证明不受影响的验证对象必须重新评估或验证。

理由：避免遗漏潜在语义影响。

### ADR-FV-073：证明失效不删除历史证据

决定：失效只改变证据当前有效性，不删除历史记录。

理由：保证验证过程可追溯。

### ADR-FV-074：缓存结果必须进行上下文校验

决定：缓存命中后仍然必须检查模型、语义、依赖和配置。

理由：防止错误复用。

### ADR-FV-075：增量结果必须形成新基线快照

决定：增量验证完成后统一生成目标基线的验证快照。

理由：确保新基线验证状态完整、一致。

### ADR-FV-076：性能优化不得降低证明可信度

决定：所有证明复用和缓存优化必须满足 MLT-FV-009 的证据治理要求。

理由：避免以执行效率牺牲形式化验证可信性。

---

## 22. 本规范冻结原则

1. 增量验证以 Change Set 为起点。
2. 验证依赖图是变更影响分析的基础。
3. 结构变化和语义变化必须区分。
4. 证明复用必须经过严格资格检查。
5. 未知影响不得解释为无影响。
6. 证明失效不代表历史证明错误。
7. 历史证据必须保留。
8. 缓存命中不代表验证结论天然有效。
9. 新基线必须具有独立的验证快照。
10. 增量验证不得降低原有验证目标的严格程度。

---

## 23. 后续规范规划

下一份：

**MLT-FV-011《形式化验证覆盖率与验证充分性规范》**

英文名称：

Formal Verification Coverage and Verification Adequacy Specification

重点研究：

- Verification Coverage Model。
- Model Element Coverage。
- Formal Property Coverage。
- Proof Obligation Coverage。
- Semantic Coverage。
- State Space Coverage。
- Assumption Coverage。
- Verification Gap Analysis。
- Verification Adequacy。
- Coverage Traceability。
- Coverage Report。
- Verification Completeness Criteria。

该规范将解决一个关键问题：

**已经完成的验证究竟覆盖了模型的哪些部分，还有哪些性质没有被验证，以及当前验证结果是否足以支持预期的工程决策。**