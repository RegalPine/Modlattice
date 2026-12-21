# MLT-FV-013：形式化验证增量分析与变更影响规范

**Formal Verification Incremental Analysis and Change Impact Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-013 |
| 规范名称 | 形式化验证增量分析与变更影响规范 |
| 英文名称 | Formal Verification Incremental Analysis and Change Impact Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-012 |
| 核心领域 | Change Impact、Incremental Verification、Proof Reuse、Evidence Invalidation |

---

## 2. 规范目标

本规范定义 Modlattice 在模型、语义、属性、证明义务、转换规则和验证环境发生变化时，如何分析变化影响、确定需要重新验证的对象，并安全复用历史验证结果。

核心目标：

1. 建立统一的验证变更模型。
2. 建立模型变更与验证对象之间的追踪关系。
3. 建立变更影响传播机制。
4. 定义证明义务失效判定规则。
5. 定义历史证明和验证结果复用规则。
6. 建立增量验证任务生成机制。
7. 建立验证证据的有效性管理机制。
8. 支持跨 Baseline 的验证结果比较。
9. 降低重复验证成本，同时避免错误复用。
10. 保证增量验证结果具有完整的可信证据链。

### 2.1 核心问题

在模型工程中，模型并不是一次性完成的。

例如：

- 用户修改需求。
- 领域模型增加实体。
- 属性约束发生变化。
- 语义定义发生变化。
- 模型映射规则发生变化。
- Prototype 模板发生变化。
- 验证引擎升级。
- 历史假设失效。

这些变化可能影响部分或全部验证结论。

如果每次变更都重新执行全部验证任务，会造成资源浪费；如果简单复用历史结果，又可能将已经失效的证明当作当前有效结论。

因此，系统必须建立严格的变更影响分析和增量验证机制。

### 2.2 核心原则

**只有在能够证明验证目标、语义上下文、依赖条件和验证证据仍然适用时，才允许复用历史验证结果。**

不能确定是否有效时，必须标记为需要重新验证或待确认，而不是默认有效。

---

## 3. 基本术语

| 术语 | 定义 |
|---|---|
| Change Event | 变更事件 |
| Change Set | 变更集合 |
| Change Impact | 变更影响 |
| Impact Analysis | 影响分析 |
| Incremental Verification | 增量验证 |
| Full Verification | 全量验证 |
| Proof Reuse | 证明复用 |
| Result Reuse | 验证结果复用 |
| Evidence Invalidation | 证据失效 |
| Dependency Graph | 依赖图 |
| Verification Baseline | 验证基线 |
| Change Scope | 变更范围 |
| Affected Object | 受影响对象 |
| Revalidation | 重新验证 |
| Regression Verification | 回归验证 |
| Semantic Compatibility | 语义兼容性 |

---

## 4. 总体架构

### 4.1 架构组成

增量验证能力由以下组件组成：

| 组件 | 职责 |
|---|---|
| Change Detector | 检测模型及环境变化 |
| Change Normalizer | 规范化变更事件 |
| Change Repository | 保存变更历史 |
| Dependency Graph | 管理验证依赖关系 |
| Impact Analyzer | 分析变化影响 |
| Invalidation Analyzer | 判定验证结果和证据失效 |
| Reuse Evaluator | 评估历史结果复用条件 |
| Incremental Planner | 生成增量验证计划 |
| Verification Scheduler | 调度验证任务 |
| Evidence Manager | 管理验证证据 |
| Baseline Comparator | 比较不同验证基线 |
| Verification Auditor | 审计增量验证过程 |

### 4.2 逻辑流程

```text
Model / Semantic / Property Change
                |
                v
         Change Detection
                |
                v
         Change Normalization
                |
                v
       Dependency Graph Lookup
                |
                v
          Impact Analysis
                |
                v
       Evidence Invalidation
                |
                v
          Reuse Evaluation
                |
                v
       Incremental Plan Creation
                |
                v
        Verification Execution
                |
                v
         Evidence Validation
                |
                v
       New Baseline Establishment
```

### 4.3 与其他验证模块的关系

| 规范 | 本规范中的作用 |
|---|---|
| FV-001 | 验证总体架构基础 |
| FV-002 | 判断形式化语义变化 |
| FV-003 | 判断形式化属性变化 |
| FV-004 | 识别证明义务变化 |
| FV-005 | 调度验证引擎 |
| FV-006 | 处理模型一致性变化 |
| FV-007 | 处理模型精化和转换变化 |
| FV-008 | 处理行为及时间性质变化 |
| FV-009 | 判断证据可信性和有效性 |
| FV-010 | 处理工程符合性验证变化 |
| FV-011 | 重新计算覆盖率和充分性 |
| FV-012 | 根据变化后的风险调整验证策略 |

---

## 5. 变更模型

### 5.1 ChangeEvent

变更事件是增量验证的基本输入。

```text
ChangeEvent
 ├── change_id
 ├── change_type
 ├── change_source
 ├── target_object_id
 ├── target_object_type
 ├── previous_version
 ├── current_version
 ├── previous_hash
 ├── current_hash
 ├── change_timestamp
 ├── change_author
 ├── change_reason
 ├── change_scope
 ├── parent_change_id
 └── metadata
```

### 5.2 ChangeType

必须支持以下变更类型：

| 类型 | 标识 | 说明 |
|---|---|---|
| 新增 | CREATE | 新增对象 |
| 修改 | UPDATE | 修改已有对象 |
| 删除 | DELETE | 删除对象 |
| 重命名 | RENAME | 对象名称变化 |
| 移动 | MOVE | 对象位置变化 |
| 关系变化 | RELATION_CHANGE | 对象关联关系变化 |
| 语义变化 | SEMANTIC_CHANGE | 语义定义变化 |
| 配置变化 | CONFIG_CHANGE | 验证配置变化 |
| 环境变化 | ENVIRONMENT_CHANGE | 验证环境变化 |
| 版本变化 | VERSION_CHANGE | 依赖版本变化 |
| 假设变化 | ASSUMPTION_CHANGE | 假设变化 |
| 公理变化 | AXIOM_CHANGE | 公理变化 |

### 5.3 变更来源

ChangeSource：

- REQUIREMENT_CHANGE。
- MODEL_EDITOR。
- MODEL_IMPORT。
- AGENT_OPERATION。
- MCP_TOOL。
- TRANSFORMATION_ENGINE。
- PROTOTYPE_TEMPLATE。
- VERIFICATION_ENGINE。
- EXTERNAL_DEPENDENCY。
- MANUAL_ADMINISTRATION。

### 5.4 ChangeSet

ChangeSet 表示一次可分析的变更集合。

```text
ChangeSet
 ├── change_set_id
 ├── project_id
 ├── source_baseline
 ├── target_baseline
 ├── changes[]
 ├── change_dependencies[]
 ├── affected_modules[]
 ├── change_summary
 ├── created_at
 └── status
```

### 5.5 变更原子性

系统必须支持：

- 单对象变更。
- 多对象联合变更。
- 事务性变更。
- 跨模型变更。
- 跨模块变更。

多对象变更必须支持联合分析，避免只分析单个对象而遗漏变更之间的交互影响。

---

## 6. 变更分类与影响范围

### 6.1 结构变更

包括：

- 新增实体。
- 删除实体。
- 属性增删。
- 类型变化。
- 关系增删。
- 基数变化。
- 标识变化。

主要影响：

- 结构验证。
- 类型验证。
- 引用完整性。
- 模型一致性。
- 相关证明义务。

### 6.2 语义变更

包括：

- 类型语义变化。
- 表达式语义变化。
- 求值规则变化。
- 时间语义变化。
- 状态转换语义变化。
- 数值精度语义变化。
- 环境语义变化。

语义变更具有高传播风险。

如果无法证明旧语义与新语义在相关范围内等价，则依赖旧语义的证明结果不得直接复用。

### 6.3 属性变更

包括：

- 属性新增。
- 属性删除。
- 逻辑表达式修改。
- 作用域修改。
- 假设修改。
- 证明目标修改。
- 属性分类修改。

必须重新判断相关证明义务是否仍然适用。

### 6.4 证明义务变更

包括：

- 证明目标变化。
- 前提条件变化。
- 证明依赖变化。
- 证明分解结构变化。
- 引擎适配要求变化。

证明义务变化必须重新执行适用性检查。

### 6.5 行为变更

包括：

- 状态新增。
- 状态删除。
- 转换规则变化。
- 初始状态变化。
- 并发关系变化。
- 公平性配置变化。
- 时间约束变化。

行为变更可能影响状态空间和时序性质。

### 6.6 转换变更

包括：

- 转换规则变化。
- 转换顺序变化。
- 映射关系变化。
- 语义保持声明变化。
- Prototype 模板变化。

必须分析转换链中所有依赖该规则的验证对象。

### 6.7 验证环境变化

包括：

- 验证引擎升级。
- 引擎适配器升级。
- 证明检查器升级。
- 参数变化。
- 执行环境变化。
- 外部依赖变化。
- 运行时版本变化。

环境变化不一定导致所有历史证明失效，但必须进行兼容性和可信性判断。

---

## 7. 依赖图模型

### 7.1 定义

Dependency Graph 是连接模型对象、语义、属性、证明义务、验证任务和证据的有向依赖图。

\[
DG=(V,E)
\]

其中：

- \(V\)：依赖节点集合。
- \(E\)：依赖关系集合。

### 7.2 节点类型

必须支持：

- MODEL。
- MODEL_ELEMENT。
- MODEL_RELATION。
- SEMANTIC_DEFINITION。
- SEMANTIC_CONTEXT。
- FORMAL_PROPERTY。
- PROOF_OBLIGATION。
- VERIFICATION_TASK。
- VERIFICATION_RESULT。
- PROOF_EVIDENCE。
- ASSUMPTION。
- AXIOM。
- TRANSFORMATION。
- ENGINE_CONFIGURATION。
- PROTOTYPE_TEMPLATE。
- GENERATED_ARTIFACT。

### 7.3 依赖关系

支持：

- DEPENDS_ON。
- DERIVED_FROM。
- REFINES。
- TRANSFORMS_TO。
- PROVES。
- VALIDATES。
- ASSUMES。
- IMPORTS。
- REFERENCES。
- GENERATED_FROM。
- CHECKED_BY。

### 7.4 依赖边属性

每条依赖关系必须包含：

- dependency_id。
- source_node。
- target_node。
- dependency_type。
- dependency_scope。
- dependency_strength。
- validity_conditions。
- created_at。

### 7.5 依赖图完整性

必须检测：

- 悬空引用。
- 循环依赖。
- 缺失依赖。
- 过期依赖。
- 无法解析的外部依赖。

不能将依赖图中不存在某条边直接解释为不存在真实依赖。

依赖图完整性本身必须纳入验证和覆盖范围。

---

## 8. 变更影响分析

### 8.1 影响分析目标

识别变更对象直接或间接影响的验证对象。

影响分析必须支持：

- 直接影响。
- 间接影响。
- 传递影响。
- 联合影响。
- 潜在影响。
- 无法确定影响。

### 8.2 影响传播

假设变更对象为 \(v\)，受影响对象集合为：

\[
Affected(v)=Reachable(v,DG)
\]

其中 Reachable 表示根据依赖关系和传播策略可达的节点集合。

实际传播必须考虑依赖类型、方向、条件和对象语义。

不能对所有依赖边采用无差别传播。

### 8.3 影响级别

| 等级 | 标识 | 说明 |
|---|---|---|
| 直接影响 | DIRECT | 对象本身发生变化 |
| 强影响 | STRONG | 关键依赖直接受影响 |
| 传递影响 | TRANSITIVE | 通过依赖链传播 |
| 潜在影响 | POTENTIAL | 可能受影响但尚未确认 |
| 无影响 | NONE | 已证明不受影响 |
| 未知 | UNKNOWN | 当前无法判断 |

### 8.4 影响分析规则

1. 结构变化必须检查关联属性和证明义务。
2. 语义变化必须检查所有相关语义使用者。
3. 属性变化必须重新生成或核对对应证明义务。
4. 假设变化必须分析所有依赖该假设的结论。
5. 公理变化必须重新检查依赖该公理的证明。
6. 转换规则变化必须分析下游模型及生成工程。
7. 引擎变化必须分析受影响的执行结果和证据。
8. 环境变化必须检查结果复现条件。

### 8.5 影响分析不确定性

当系统无法确定某项依赖是否成立时，必须采用保守策略：

- 标记 UNKNOWN 或 POTENTIAL。
- 记录原因。
- 扩大影响范围或要求人工审查。
- 对关键对象安排重新验证。

不能将未知影响自动归类为 NONE。

---

## 9. 证据失效管理

### 9.1 Evidence Validity

验证证据的有效性必须绑定以下上下文：

- Model Baseline。
- Semantic Version。
- Property Version。
- Proof Obligation Version。
- Assumption Set。
- Axiom Set。
- Engine Version。
- Engine Adapter Version。
- Engine Configuration。
- Verification Parameters。
- Environment Fingerprint。
- Evidence Integrity Information。

### 9.2 证据状态

| 状态 | 说明 |
|---|---|
| VALID | 已确认当前适用 |
| CONDITIONALLY_VALID | 满足特定条件时适用 |
| STALE | 可能过期，尚未完成检查 |
| INVALIDATED | 已确认失效 |
| UNVERIFIED | 尚未检查 |
| REVOKED | 已撤销 |
| CORRUPTED | 完整性检查失败 |

### 9.3 证据失效条件

出现以下情况之一时，必须触发证据有效性检查：

- 验证目标发生变化。
- 关键前提发生变化。
- 语义上下文发生变化。
- 证明依赖发生变化。
- 证明工件完整性失败。
- 证据所绑定的 Baseline 不再匹配。
- 验证引擎发生不兼容变化。
- 假设或公理发生变化。
- 验证配置发生影响结论的变化。

### 9.4 失效传播

证据失效必须传播到依赖该证据的结论。

例如：

```text
Assumption Change
       |
       v
Proof Dependency
       |
       v
Proof Evidence
       |
       v
Verification Result
       |
       v
Coverage and Adequacy
       |
       v
Engineering Decision
```

### 9.5 失效与历史保留

证据失效不意味着删除历史证据。

系统必须保留：

- 原始证据。
- 原始验证结果。
- 失效原因。
- 失效时间。
- 受影响结论。
- 后续重新验证结果。

---

## 10. 历史结果复用

### 10.1 复用原则

历史验证结果只有在验证目标和证明上下文保持适用时才能复用。

结果复用必须是有条件的、可追踪的和可审计的。

### 10.2 ReuseEligibility

定义：

```text
ReuseEligibility
 ├── reuse_id
 ├── source_result_id
 ├── target_baseline
 ├── target_property
 ├── semantic_compatibility
 ├── dependency_compatibility
 ├── assumption_compatibility
 ├── engine_compatibility
 ├── environment_compatibility
 ├── evidence_integrity
 ├── reuse_decision
 ├── conditions[]
 └── assessment_evidence[]
```

### 10.3 复用判定

复用判定必须至少检查：

1. 目标属性是否等价或兼容。
2. 形式化语义是否兼容。
3. 证明前提是否保持。
4. 依赖证明是否仍然有效。
5. 假设集合是否保持。
6. 公理集合是否保持。
7. 证据完整性是否有效。
8. 验证引擎和配置是否兼容。
9. 目标 Baseline 是否满足复用条件。

### 10.4 复用决策

| 决策 | 标识 | 说明 |
|---|---|---|
| 可复用 | REUSABLE | 满足复用条件 |
| 条件复用 | CONDITIONAL | 满足明确条件时允许复用 |
| 需要重检 | REVALIDATE | 需要重新执行验证 |
| 禁止复用 | NOT_REUSABLE | 证明目标或上下文不兼容 |
| 无法判定 | UNKNOWN | 缺少必要信息 |

### 10.5 证明复用与结果复用的区别

必须区分：

**证明复用：**

复用已检查的证明工件或证明结构，但必须确认当前目标和上下文满足证明适用条件。

**结果复用：**

复用历史验证结果及其证据结论。必须验证原始结论仍然适用于目标 Baseline。

两者不得混淆。

### 10.6 复用限制

以下情况禁止直接复用：

- 证明目标已发生不兼容变化。
- 关键语义定义变化且未证明兼容。
- 关键假设失效。
- 证明依赖失效。
- 证据完整性失败。
- 原始结果为 UNKNOWN、ERROR 或不完整结果。
- 原始验证范围无法确定。
- 历史结果存在未解决的适用性争议。

---

## 11. 增量验证计划

### 11.1 IncrementalVerificationPlan

```text
IncrementalVerificationPlan
 ├── plan_id
 ├── source_baseline
 ├── target_baseline
 ├── change_set_id
 ├── impact_analysis_id
 ├── invalidated_results[]
 ├── reusable_results[]
 ├── revalidation_tasks[]
 ├── full_verification_tasks[]
 ├── deferred_tasks[]
 ├── risk_assessment
 ├── resource_budget
 ├── execution_order[]
 ├── exit_criteria
 └── status
```

### 11.2 计划生成步骤

1. 获取源 Baseline。
2. 获取目标 Baseline。
3. 解析 ChangeSet。
4. 构建或更新依赖图。
5. 计算影响范围。
6. 判定证据失效。
7. 评估历史结果复用。
8. 识别新增证明义务。
9. 生成重新验证任务。
10. 生成必要的全量验证任务。
11. 依据风险排序。
12. 分配资源。
13. 生成执行计划。

### 11.3 计划任务类型

- REUSE_RESULT。
- RECHECK_EVIDENCE。
- REVALIDATE_PROPERTY。
- REGENERATE_PROOF_OBLIGATION。
- REBUILD_DEPENDENCY。
- RECHECK_SEMANTICS。
- RECHECK_TRANSFORMATION。
- RECHECK_BEHAVIOR。
- RECHECK_ENGINE_COMPATIBILITY。
- FULL_VERIFICATION。

### 11.4 增量验证退出条件

必须满足：

- 所有强制重新验证任务完成。
- 所有关键依赖已确认。
- 复用结果通过适用性检查。
- 关键证据有效。
- 未解决风险已记录。
- 覆盖率已重新计算。
- 验证充分性已重新评估。

未完成任务不得通过隐藏或删除方式满足退出条件。

---

## 12. 增量验证执行

### 12.1 执行模式

| 模式 | 标识 | 说明 |
|---|---|---|
| 顺序执行 | SEQUENTIAL | 按依赖顺序执行 |
| 并行执行 | PARALLEL | 执行无依赖冲突任务 |
| 混合执行 | HYBRID | 组合顺序与并行 |
| 选择性执行 | SELECTIVE | 只执行受影响任务 |
| 全量回退 | FULL_FALLBACK | 执行完整验证 |

### 12.2 执行约束

- 证明依赖必须先于依赖者完成。
- 关键语义检查未完成时不得执行依赖该语义的最终证明任务。
- 失效证据不能作为有效前提。
- 并行执行不得破坏 Baseline 一致性。
- 任务执行期间发生新变更时，必须检测计划是否过期。

### 12.3 执行状态

| 状态 | 说明 |
|---|---|
| PLANNED | 已计划 |
| READY | 可以执行 |
| RUNNING | 正在执行 |
| REUSED | 已复用 |
| PASSED | 验证通过 |
| FAILED | 验证失败 |
| BLOCKED | 依赖阻塞 |
| INVALIDATED | 执行期间失效 |
| CANCELLED | 已取消 |
| UNKNOWN | 无法确定 |

REUSED 不等同于本次重新执行 PASSED，报告必须区分两者。

---

## 13. 全量验证回退机制

### 13.1 回退条件

以下情况必须考虑回退全量验证：

- 依赖图不完整。
- 影响分析无法保证可靠性。
- 大范围语义变化。
- 关键证明依赖发生重构。
- 多项关键假设变化。
- 证据链完整性无法确认。
- 引擎或语义解释发生重大不兼容变化。
- 增量验证结果存在矛盾。
- 项目策略要求全量验证。

### 13.2 回退策略

系统必须记录：

- 回退触发原因。
- 影响分析结果。
- 原增量计划。
- 全量验证范围。
- 资源预算调整。
- 新验证结果。
- 回退后的证据状态。

### 13.3 不允许的行为

不能因为增量验证成本过高而直接跳过必要验证。

也不能仅为了获得更快的通过结果而缩小验证范围。

---

## 14. 基线比较

### 14.1 Baseline Comparison

必须支持任意两个可访问验证基线之间的比较。

比较对象包括：

- 模型结构。
- 模型语义。
- 属性集合。
- 证明义务。
- 证明依赖。
- 验证任务。
- 验证结果。
- 证据集合。
- 覆盖率。
- 可信度。
- 风险等级。
- 工程符合性结果。

### 14.2 比较结果

```text
BaselineComparison
 ├── comparison_id
 ├── source_baseline
 ├── target_baseline
 ├── structural_changes[]
 ├── semantic_changes[]
 ├── property_changes[]
 ├── proof_changes[]
 ├── evidence_changes[]
 ├── coverage_changes[]
 ├── trust_changes[]
 ├── risk_changes[]
 └── summary
```

### 14.3 结果差异

必须识别：

- 新增验证结论。
- 已失效结论。
- 保持有效的结论。
- 验证范围扩大。
- 验证范围缩小。
- 风险等级上升。
- 风险等级下降。
- 可信度变化。
- 覆盖率变化。

风险等级下降必须有新的控制或验证证据支持，不能仅由对象删除造成。

---

## 15. 增量验证与其他验证能力的关系

### 15.1 与一致性验证

模型变化后，需要重新分析受影响模型之间的约束和映射。

不能只验证被修改的模型本身。

### 15.2 与精化和转换验证

转换规则发生变化时，必须分析：

- 上游抽象模型。
- 精化映射。
- 下游模型。
- 转换后属性。
- 生成工程。

### 15.3 与行为验证

行为模型变化可能改变状态空间。

必须重新检查受影响的 Safety、Liveness、Termination 和 Reachability 属性。

### 15.4 与工程符合性验证

Prototype 模板变化可能影响生成工程。

必须识别受影响的生成产物、构建配置、测试结果和运行时符合性证据。

### 15.5 与覆盖率和充分性

增量验证完成后必须更新：

- 模型覆盖率。
- 属性覆盖率。
- 证明义务覆盖率。
- 行为覆盖率。
- 假设覆盖率。
- 验证充分性结论。

历史覆盖率不能直接当作当前 Baseline 的覆盖率。

---

## 16. 可靠性与安全要求

### 16.1 保守原则

无法确定历史结论是否仍然适用时，必须选择重新验证或全量验证。

### 16.2 基线一致性

一次增量验证计划必须绑定明确的源 Baseline 和目标 Baseline。

执行过程不能混合使用不同 Baseline 的模型对象和证据，除非已经通过明确的兼容性检查。

### 16.3 并发变更

如果验证期间发生新的模型变更：

1. 记录新的 ChangeEvent。
2. 判断当前计划是否仍然适用。
3. 对受影响任务进行失效标记。
4. 必要时取消执行。
5. 重新生成增量计划。

### 16.4 证据保护

历史证据必须保留原始版本和完整性信息。

不得通过覆盖历史证据来掩盖验证结论变化。

### 16.5 Agent 安全边界

Agent 可以建议复用，但不能绕过 ReuseEligibility 检查。

Agent 不能将 STALE、UNKNOWN、INVALIDATED 证据转换为 VALID。

---

## 17. 核心服务接口

### 17.1 变更检测

| 接口 | 职责 |
|---|---|
| detect_model_changes | 检测模型变化 |
| detect_semantic_changes | 检测语义变化 |
| detect_property_changes | 检测属性变化 |
| detect_environment_changes | 检测验证环境变化 |
| create_change_set | 创建变更集合 |
| normalize_change_events | 规范化变更事件 |

### 17.2 影响分析

| 接口 | 职责 |
|---|---|
| analyze_change_impact | 分析变更影响 |
| analyze_dependency_impact | 分析依赖影响 |
| trace_affected_objects | 追踪受影响对象 |
| analyze_semantic_compatibility | 分析语义兼容性 |
| analyze_proof_impact | 分析证明影响 |
| analyze_transformation_impact | 分析转换影响 |

### 17.3 证据有效性

| 接口 | 职责 |
|---|---|
| evaluate_evidence_validity | 评估证据有效性 |
| invalidate_verification_evidence | 标记证据失效 |
| validate_reuse_eligibility | 验证复用资格 |
| identify_invalidated_results | 识别失效结果 |
| trace_evidence_dependencies | 追踪证据依赖 |

### 17.4 增量验证

| 接口 | 职责 |
|---|---|
| create_incremental_plan | 创建增量验证计划 |
| optimize_incremental_plan | 优化增量验证计划 |
| execute_incremental_verification | 执行增量验证 |
| reuse_verification_result | 复用验证结果 |
| revalidate_affected_properties | 重新验证受影响属性 |
| fallback_to_full_verification | 回退全量验证 |
| compare_verification_baselines | 比较验证基线 |

### 17.5 报告

| 接口 | 职责 |
|---|---|
| generate_change_impact_report | 生成变更影响报告 |
| generate_incremental_verification_report | 生成增量验证报告 |
| get_evidence_validity_report | 获取证据有效性报告 |
| get_reuse_audit_report | 获取结果复用审计报告 |
| get_verification_regression_report | 获取验证回归报告 |

---

## 18. 报告模型

### 18.1 Change Impact Report

必须包含：

- 源 Baseline。
- 目标 Baseline。
- ChangeSet。
- 变更分类。
- 直接影响对象。
- 间接影响对象。
- 未知影响对象。
- 受影响属性。
- 受影响证明义务。
- 受影响证据。
- 风险变化。
- 建议验证范围。

### 18.2 Incremental Verification Report

必须包含：

- 增量计划。
- 复用结果。
- 重新验证任务。
- 全量验证任务。
- 验证执行状态。
- 验证结论。
- 证据有效性。
- 资源使用。
- 覆盖率变化。
- 可信度变化。
- 充分性结论。
- 剩余风险。

### 18.3 Proof Reuse Audit Report

必须包含：

- 原始证明标识。
- 原始 Baseline。
- 目标 Baseline。
- 复用资格评估。
- 语义兼容性。
- 依赖兼容性。
- 假设兼容性。
- 证据完整性。
- 复用条件。
- 最终决策。
- 审计主体。

---

## 19. 非目标

本规范不负责：

1. 保证所有模型变化都可以进行增量验证。
2. 保证历史证明一定可以复用。
3. 用哈希相同替代完整语义兼容性判断。
4. 仅根据文件差异确定所有语义影响。
5. 自动忽略无法识别的依赖。
6. 将 REUSED 等同于新执行的 PASSED。
7. 允许失效证据继续支撑当前结论。
8. 将增量验证等同于完整验证。
9. 以节省资源为理由降低强制验证要求。
10. 删除历史验证记录。

---

## 20. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持统一 ChangeEvent |
| AC-002 | 支持 ChangeSet |
| AC-003 | 支持多种变更类型 |
| AC-004 | 支持模型结构变化检测 |
| AC-005 | 支持语义变化检测 |
| AC-006 | 支持属性变化检测 |
| AC-007 | 支持证明义务变化检测 |
| AC-008 | 支持验证环境变化检测 |
| AC-009 | 支持统一依赖图 |
| AC-010 | 支持直接影响分析 |
| AC-011 | 支持传递影响分析 |
| AC-012 | 支持潜在影响和未知影响标记 |
| AC-013 | 支持证据失效分析 |
| AC-014 | 支持证据历史保留 |
| AC-015 | 支持历史结果复用评估 |
| AC-016 | 区分证明复用和结果复用 |
| AC-017 | 支持条件复用 |
| AC-018 | 不允许复用已确认失效的证据 |
| AC-019 | 支持增量验证计划生成 |
| AC-020 | 支持任务依赖排序 |
| AC-021 | 支持增量验证执行 |
| AC-022 | 支持全量验证回退 |
| AC-023 | 支持 Baseline 比较 |
| AC-024 | 支持覆盖率增量更新 |
| AC-025 | 支持可信度增量更新 |
| AC-026 | 支持风险重新评估 |
| AC-027 | 支持并发变更检测 |
| AC-028 | 支持增量验证审计 |
| AC-029 | 支持结果复用审计 |
| AC-030 | 支持变更影响报告 |
| AC-031 | 支持增量验证报告 |
| AC-032 | 支持 UNKNOWN 状态保守处理 |
| AC-033 | 支持验证计划失效和重新规划 |
| AC-034 | 支持跨 Baseline 证据适用性检查 |

### 20.1 必须通过的场景测试

**场景 A：局部属性修改**

- 创建模型及多个形式化属性。
- 修改其中一个属性。
- 分析受影响证明义务。
- 只重新验证受影响目标。
- 确认无关属性在复用资格验证通过后可以复用历史结果。

**场景 B：语义定义变化**

- 修改一个被多个属性引用的语义定义。
- 查询依赖图。
- 识别所有受影响证明义务。
- 原有相关证明证据不得未经兼容性检查直接复用。

**场景 C：假设变化**

- 创建一个被多个证明引用的假设。
- 修改该假设。
- 分析依赖链。
- 相关证明结果必须进入重新评估状态。

**场景 D：验证引擎升级**

- 创建历史验证结果。
- 升级验证引擎版本。
- 检查引擎兼容性。
- 对无法确认兼容性的结果要求重新验证或独立检查。

**场景 E：转换模板变化**

- 修改 Prototype 模板。
- 识别关联转换规则和生成工程。
- 重新验证受影响的转换和工程符合性目标。
- 保留未受影响的历史模型验证结论，但不得错误复用工程生成证据。

**场景 F：依赖图不完整**

- 删除或隐藏部分依赖关系。
- 触发变更影响分析。
- 系统必须识别依赖图完整性问题。
- 不能将未识别的受影响对象标记为 NONE。

**场景 G：增量验证期间再次变更**

- 启动增量验证任务。
- 在执行期间修改模型。
- 系统检测新 ChangeEvent。
- 受影响任务必须重新评估，不能继续使用过期计划得出当前基线结论。

**场景 H：全量回退**

- 创建大规模语义变化。
- 使影响分析无法可靠限定范围。
- 系统触发全量验证回退策略。
- 确认未通过缩小验证范围规避验证成本。

---

## 21. 架构决策记录

### ADR-FV-093：建立统一变更事件模型

决定：所有影响形式化验证结论的变更必须形成可追踪的 ChangeEvent。

### ADR-FV-094：使用依赖图进行影响传播

决定：通过明确的验证依赖关系进行变更影响分析。

### ADR-FV-095：未知影响采用保守策略

决定：无法证明无影响时，不得将对象标记为 NONE。

### ADR-FV-096：证据失效必须显式管理

决定：证据失效必须形成独立状态和审计记录，不得仅通过删除历史记录处理。

### ADR-FV-097：证明复用与结果复用分离

决定：Proof Reuse 和 Verification Result Reuse 使用不同的适用性检查规则。

### ADR-FV-098：增量验证必须绑定双基线

决定：每个增量验证计划必须绑定源 Baseline 和目标 Baseline。

### ADR-FV-099：增量验证必须支持全量回退

决定：无法保证增量分析可靠性时，必须允许回退全量验证。

### ADR-FV-100：复用结果必须保留来源证据

决定：复用历史结论时必须保留原始结果、原始证据和复用判定记录。

### ADR-FV-101：验证计划必须响应并发变化

决定：执行期间发生的新变化必须触发计划有效性检查。

---

## 22. 本规范冻结原则

1. 变更必须可追踪。
2. 影响分析必须基于明确依赖。
3. 未知影响不得解释为无影响。
4. 语义变化必须进行兼容性分析。
5. 证据失效必须显式登记。
6. 历史结果复用必须通过适用性检查。
7. 证明复用和结果复用必须分离。
8. 增量验证必须绑定明确的源和目标 Baseline。
9. 增量验证必须支持全量回退。
10. 并发变更必须触发计划有效性检查。
11. 复用结果必须保留来源和证据链。
12. 增量验证不得降低强制验证要求。

---

## 23. MLT-FV 系列阶段性规划

MLT-FV-001 ～ MLT-FV-013 已建立形式化验证的主要基础能力：

| 规范 | 核心主题 |
|---|---|
| FV-001 | 形式化验证总体架构 |
| FV-002 | 形式化语义 |
| FV-003 | 形式化属性 |
| FV-004 | 证明义务管理 |
| FV-005 | 验证引擎集成 |
| FV-006 | 模型一致性证明 |
| FV-007 | 模型精化与转换证明 |
| FV-008 | 模型行为与时序性质验证 |
| FV-009 | 验证可信度与证据治理 |
| FV-010 | 形式化验证与工程符合性验证 |
| FV-011 | 验证覆盖率与充分性 |
| FV-012 | 验证风险分析与验证策略 |
| FV-013 | 增量分析与变更影响 |

### 23.1 下一阶段建议

下一份建议：

**MLT-FV-014《形式化验证生命周期与治理规范》**

英文名称：

Formal Verification Lifecycle and Governance Specification

重点定义：

- Verification Lifecycle。
- Verification Phase。
- Verification Gate。
- Verification Baseline Governance。
- Verification Approval。
- Verification Policy。
- Verification Audit。
- Verification Release Criteria。
- Verification Exception Management。
- Verification Governance Roles。

### 23.2 系列收束建议

MLT-FV-014 完成后，建议将 MLT-FV 系列第一阶段标记为基础规范体系完成。

后续不再为了扩大编号而持续增加泛化规范，而是进入：

1. 规范交叉审查。
2. 元模型统一。
3. 术语和状态统一。
4. 接口契约统一。
5. 形式化定义严谨化。
6. 规范冲突检查。
7. 参考实现规划。
8. 验证引擎集成设计。

后续如发现真实缺口，再通过独立扩展规范解决，不预先制造无边界的规范系列。

**最终目标：让 Modlattice 的形式化验证能力成为可治理、可追踪、可复现、可审计，并能够真正支撑模型工程决策的基础设施。**