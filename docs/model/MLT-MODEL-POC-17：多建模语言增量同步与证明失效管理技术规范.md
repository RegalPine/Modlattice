# MLT-MODEL-POC-17：多建模语言增量同步与证明失效管理技术规范

**文档编号**：MLT-MODEL-POC-17  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：技术验证规范  
**版本**：1.0  
**优先级**：P0  
**状态**：设计待实施

---

## 1. 建设目标与范围

### 1.1 建设背景

Modlattice 的多建模语言体系包含：

- UML；
- BPMN；
- SysML；
- ArchiMate；
- C4；
- 统一模型内核；
- FSIR；
- Lean 4、SMT、TLA+ 验证后端。

在实际软件工程中，模型不会静态存在。

例如 TaskFlow 中：

1. UML Task 增加一个状态；
2. BPMN 流程增加一个审批活动；
3. C4 架构增加一个独立服务；
4. SysML Requirement 修改约束；
5. 跨模型映射规则发生变化。

这些变化可能影响部分模型关系、形式化性质和证明结果。

如果每次都全量执行：

- 模型解析；
- 跨模型映射；
- FSIR 生成；
- 一致性验证；
- Lean 证明；
- SMT 求解；
- TLA+ 模型检查；

将造成大量重复计算。

本规范建立基于依赖关系、语义影响和证据版本的增量工程机制。

### 1.2 建设目标

1. 建立统一模型变更事件；
2. 建立跨模型依赖图；
3. 建立元素级变更检测；
4. 建立映射影响分析；
5. 建立 FSIR 增量更新；
6. 建立证明义务依赖追踪；
7. 建立证明证据失效传播；
8. 建立增量同步与冲突处理；
9. 建立全量验证与增量验证的切换策略；
10. 建立增量计算正确性测试。

### 1.3 核心原则

- Change Must Be Explicit；
- Dependencies Must Be Traceable；
- Incremental Results Must Be Sound；
- Semantic Changes Must Not Be Hidden；
- Stale Evidence Must Not Be Reused as Current Evidence；
- Full Revalidation Must Remain Available；
- Incremental Computation Must Be Auditable。

---

## 2. 统一变更模型

### 2.1 ModelChange

ModelChange 表示一次正式模型变更。

```text
ModelChange
├── ChangeId
├── ModelId
├── PreviousRevisionId
├── NewRevisionId
├── BaselineId
├── ChangeType
├── ChangedElements
├── ChangedRelationships
├── ChangeSource
├── ChangeActor
├── ChangeTimestamp
├── ChangeSummary
└── ChangeHash
```

### 2.2 变更类型

| 类型 | 说明 |
|---|---|
| ELEMENT_ADDED | 元素新增 |
| ELEMENT_REMOVED | 元素删除 |
| ELEMENT_MODIFIED | 元素修改 |
| ELEMENT_MOVED | 元素结构位置变化 |
| RELATION_ADDED | 关系新增 |
| RELATION_REMOVED | 关系删除 |
| RELATION_MODIFIED | 关系修改 |
| PROPERTY_CHANGED | 属性变化 |
| CONSTRAINT_CHANGED | 约束变化 |
| METAMODEL_CHANGED | 元模型变化 |
| MAPPING_CHANGED | 映射规则变化 |
| ASSUMPTION_CHANGED | 假设变化 |
| PROPERTY_CHANGED | 形式化性质变化 |
| ENVIRONMENT_CHANGED | 执行环境变化 |

实际实现应将重复的 `PROPERTY_CHANGED` 细化为模型属性变化与形式化性质变化两个不同枚举值，避免歧义。

建议使用：

- MODEL_PROPERTY_CHANGED；
- FORMAL_PROPERTY_CHANGED。

### 2.3 变更来源

- USER_EDIT；
- AGENT_EDIT；
- IMPORT；
- MODEL_TRANSFORMATION；
- MAPPING_EXECUTION；
- SYSTEM_MIGRATION；
- EXTERNAL_SYNC。

变更来源必须与执行身份关联。

Agent 产生的模型变更必须能够追踪到对应工作流和授权上下文。

---

## 3. 模型依赖图

### 3.1 Dependency Graph

建立统一的 Model Dependency Graph。

节点包括：

- Requirement；
- Native Model；
- Model Element；
- Model Relationship；
- Mapping Definition；
- Mapping Execution；
- Canonical Projection；
- FSIR；
- Formal Property；
- Assumption；
- Abstraction；
- Proof Obligation；
- Backend Execution；
- Evidence；
- Prototype；
- Project Artifact。

### 3.2 依赖关系

| 关系 | 含义 |
|---|---|
| CONTAINS | 包含 |
| REFERENCES | 引用 |
| DERIVED_FROM | 派生自 |
| MAPS_TO | 映射到 |
| DEPENDS_ON | 依赖 |
| CONSTRAINED_BY | 受约束 |
| FORMALIZES | 形式化表达 |
| PROVES | 证明 |
| DISPROVES | 反驳 |
| GENERATED_FROM | 生成自 |
| VERIFIED_BY | 由其验证 |

### 3.3 依赖方向

所有依赖关系必须明确方向。

例如：

```text
Requirement
    |
    v
UML Model
    |
    v
Formalization Mapping
    |
    v
FSIR
    |
    v
Formal Property
    |
    v
Proof Obligation
    |
    v
Lean Execution
    |
    v
Proof Evidence
```

依赖图必须支持正向追踪和反向影响分析。

### 3.4 依赖图版本

每个依赖图快照必须绑定：

- BaselineId；
- GraphRevision；
- NodeSetHash；
- EdgeSetHash；
- DependencyRuleVersion。

依赖图发生变化时，应生成新的图版本，不允许直接修改历史快照。

---

## 4. 变更检测与语义差异

### 4.1 三层差异

模型变化必须区分：

1. Syntactic Diff；
2. Structural Diff；
3. Semantic Diff。

**Syntactic Diff**

识别文件内容、格式和序列化差异。

**Structural Diff**

识别模型元素、关系、属性和层次变化。

**Semantic Diff**

识别业务规则、行为、约束和模型含义变化。

不能仅通过文件哈希变化判断模型语义发生变化。

### 4.2 元素身份

增量分析必须依赖稳定 ElementId。

元素身份优先级：

1. 原生语言稳定 ID；
2. 已保存的身份映射；
3. 经过验证的历史差异匹配；
4. 人工身份裁决。

名称、文件路径、数组索引和行号不能作为永久身份。

### 4.3 变更分类示例

| 变更 | 结构影响 | 语义影响 |
|---|---|---|
| 修改显示名称 | 可能 | 通常无 |
| 修改 Task 状态 | 是 | 是 |
| 新增 BPMN Task | 是 | 是 |
| 修改 BPMN DI 坐标 | 是 | 通常无 |
| 修改 UML Association 基数 | 是 | 是 |
| 修改 C4 View 布局 | 是 | 通常无 |
| 修改形式化假设 | 可能 | 是 |

“通常无”不代表一定无影响，必须由适用语言和规则确定。

---

## 5. 增量影响分析

### 5.1 影响分析引擎

建议建设 Incremental Impact Analyzer。

输入：

- ModelChange；
- Previous Baseline；
- New Baseline；
- Dependency Graph；
- Mapping Registry；
- Formal Property Registry。

输出：

- Impacted Models；
- Impacted Elements；
- Impacted Mappings；
- Impacted FSIR；
- Impacted Properties；
- Impacted Obligations；
- Impacted Evidence；
- Revalidation Plan。

### 5.2 影响等级

| 等级 | 名称 | 含义 |
|---|---|---|
| I0 | NO_IMPACT | 无相关影响 |
| I1 | PRESENTATIONAL | 仅表现层变化 |
| I2 | STRUCTURAL | 结构变化 |
| I3 | SEMANTIC | 语义变化 |
| I4 | FORMAL | 影响形式化性质 |
| I5 | TRUST_BOUNDARY | 影响证明健全性或可信边界 |

影响等级必须结合实际依赖关系确定，不能仅按文件变化类型硬编码。

### 5.3 影响传播规则

1. 从变更元素定位依赖节点；
2. 查询直接依赖；
3. 按依赖方向传播；
4. 应用影响规则；
5. 合并重复影响；
6. 识别不确定依赖；
7. 生成受影响资产集合；
8. 形成增量验证计划。

### 5.4 不确定影响

如果系统无法证明某项变化与某项性质无关，应保守处理。

- 无法确定影响范围：扩大验证范围；
- 依赖关系不完整：要求全量验证或人工审查；
- 元模型变化：评估所有依赖该元模型的资产；
- 映射健全性变化：重新评估相关证明结论。

---

## 6. 跨建模语言增量同步

### 6.1 同步类型

- ONE_WAY_SYNC；
- BIDIRECTIONAL_SYNC；
- MULTI_MODEL_SYNC；
- PROJECTION_REFRESH；
- MAPPING_REFRESH。

同步与模型转换不是同一个概念。

同步负责协调多个模型版本，不能默认改变模型语义。

### 6.2 同步对象

```text
SynchronizationTask
├── TaskId
├── SourceBaseline
├── TargetBaseline
├── MappingDefinition
├── ChangeSet
├── SyncPlan
├── ConflictSet
├── ApprovalReferences
├── ExecutionRecord
└── ResultBaseline
```

### 6.3 同步状态

- PENDING；
- PLANNED；
- NEEDS_REVIEW；
- APPROVED；
- RUNNING；
- SUCCEEDED；
- PARTIALLY_SUCCEEDED；
- CONFLICTED；
- FAILED；
- CANCELLED。

### 6.4 双向同步冲突

冲突类型：

- IDENTITY_CONFLICT；
- STRUCTURAL_CONFLICT；
- SEMANTIC_CONFLICT；
- VERSION_CONFLICT；
- MAPPING_CONFLICT；
- CONCURRENT_EDIT；
- TARGET_COLLISION；
- UNSUPPORTED_TRANSFORMATION。

不得默认采用最后写入者获胜。

### 6.5 同步裁决

确定性、无语义损失的更新可以根据授权规则自动执行。

以下情况必须审批：

- 业务语义改变；
- 状态机转换改变；
- 流程控制结构改变；
- 需求追踪关系改变；
- 假设或抽象改变；
- 多模型冲突无法确定唯一正确结果。

---

## 7. FSIR 增量更新

### 7.1 增量生成原则

FSIR 必须能够追踪到：

- 原生模型；
- 原生元素；
- Adapter 版本；
- Semantic Projection；
- Formalization Mapping；
- 假设；
- 抽象策略。

### 7.2 更新类型

- ELEMENT_PROJECTION_UPDATE；
- RELATION_PROJECTION_UPDATE；
- CONSTRAINT_UPDATE；
- STATE_TRANSITION_UPDATE；
- PROCESS_SEMANTICS_UPDATE；
- ASSUMPTION_UPDATE；
- ABSTRACTION_UPDATE；
- FULL_REGENERATION。

### 7.3 增量更新条件

仅在满足以下条件时允许增量更新：

1. 变更范围明确；
2. 元素身份稳定；
3. 依赖图完整；
4. 相关映射规则有效；
5. 不存在未处理的语义冲突；
6. 增量转换规则经过验证；
7. 能够确定未受影响部分的有效性。

### 7.4 全量重建条件

以下情况建议强制全量重建相关 FSIR：

- Adapter 语义提取规则改变；
- Metamodel 版本发生不兼容变化；
- Mapping Definition 发生全局语义变化；
- FSIR Schema 发生不兼容变化；
- 元素身份无法可靠匹配；
- 依赖图完整性无法保证。

### 7.5 增量一致性

增量生成结果必须与同一输入版本的全量生成结果进行对照验证。

形式上：

\[
FSIR_{incremental}(M', \Delta M)
\equiv
FSIR_{full}(M')
\]

其中等价关系必须针对明确的 FSIR 语义范围定义，不能只比较文件字节。

首期可采用：

- 元素集合一致；
- 关系集合一致；
- 约束集合一致；
- 状态转换关系一致；
- 假设和抽象一致；
- 追踪关系一致。

---

## 8. 证明义务增量管理

### 8.1 Proof Obligation Dependency

每个 Proof Obligation 必须记录其依赖：

- Formal Property；
- FSIR 元素；
- 约束；
- 状态转换；
- 假设；
- 抽象；
- 映射；
- 后端配置。

### 8.2 证明义务状态

- ACTIVE；
- NEEDS_REVIEW；
- INVALIDATED；
- STALE；
- REGENERATED；
- PROVED；
- DISPROVED；
- UNKNOWN；
- BLOCKED。

### 8.3 证明失效规则

| 变更 | 证明影响 |
|---|---|
| 无关显示属性变化 | 通常不影响 |
| 被证明元素结构变化 | 重新评估 |
| 被证明约束变化 | 重新验证 |
| Formal Property 变化 | 原证明不能直接复用 |
| Assumption 变化 | 重新评估 |
| Abstraction 变化 | 重新评估 |
| Mapping 变化 | 重新评估健全性 |
| Lean 依赖变化 | 检查证明可信性 |
| 后端配置变化 | 按复现策略重新执行 |

### 8.4 证明缓存

证明缓存可以减少重复执行，但缓存命中不等于自动获得新的证明证据。

缓存键至少应包含：

- Obligation Hash；
- FSIR Hash；
- Mapping Hash；
- Assumption Hash；
- Abstraction Hash；
- Backend Version；
- Backend Configuration；
- Trust Policy Version。

只有所有适用依赖一致，才允许复用既有结果。

### 8.5 证明复用条件

复用必须区分：

1. 证明对象完全相同；
2. 定理表达相同但源码变化；
3. 定理表达变化；
4. 形式化映射变化；
5. 可信环境变化。

只有经过明确的等价性检查和信任策略审核，才能复用历史证明证据。

---

## 9. 证据失效管理

### 9.1 证据状态

沿用 MLT-MODEL-POC-16：

- VALID；
- STALE；
- INVALIDATED；
- SUPERSEDED；
- REPRODUCIBILITY_FAILED；
- UNDER_REVIEW。

### 9.2 失效传播

```text
Model Change
     |
     v
Impact Analysis
     |
     v
Dependency Traversal
     |
     v
Mapping Assessment
     |
     v
FSIR Assessment
     |
     v
Property Assessment
     |
     v
Proof Obligation Assessment
     |
     v
Evidence Assessment
     |
     v
Incremental Revalidation
```

### 9.3 失效与删除

失效不是删除。

旧证据必须保留，记录：

- 失效原因；
- 触发变更；
- 受影响资产；
- 失效时间；
- 裁决依据；
- 后续替代证据。

### 9.4 证明状态回退

当模型变化导致原证明不再适用于当前 Baseline：

- 历史证明记录仍保留 PROVED；
- 当前验证视图不再将其作为当前有效证明；
- 当前 Proof Obligation 标记 STALE 或 INVALIDATED；
- 新的验证任务独立执行；
- 新结果与历史结果建立关联。

不能篡改历史记录，将曾经成功的证明改写成失败。

---

## 10. 增量验证调度

### 10.1 Incremental Verification Planner

调度器根据：

- 变更集合；
- 依赖图；
- 影响等级；
- 后端能力；
- 验证优先级；
- 资源限制；
- 证据有效性；

生成执行计划。

### 10.2 计划阶段

1. 读取新 Baseline；
2. 获取变更集合；
3. 分析影响范围；
4. 更新依赖图；
5. 识别失效映射；
6. 识别受影响 FSIR；
7. 识别受影响性质；
8. 生成 Proof Obligation；
9. 选择后端；
10. 生成执行计划。

### 10.3 后端调度

| 验证任务 | 推荐后端 |
|---|---|
| 类型与定义检查 | Lean 4 |
| 约束可满足性 | SMT |
| 状态不变量 | TLA+ |
| 并发行为 | TLA+ |
| 定理与归纳证明 | Lean 4 |
| 约束冲突分析 | SMT |
| 跨模型组合性质 | 根据性质选择多个后端 |

多个后端可以互补，但不能使用多数投票代替语义分析。

### 10.4 增量执行顺序

```text
Change Detection
       |
       v
Impact Analysis
       |
       v
Mapping Refresh
       |
       v
FSIR Update
       |
       v
Consistency Validation
       |
       v
Proof Obligation Generation
       |
       v
Backend Execution
       |
       v
Evidence Collection
       |
       v
Baseline Assessment
```

---

## 11. TaskFlow 实验设计

### 11.1 初始 Baseline

包含：

- Project；
- Task；
- Task State Machine；
- BPMN Create Task Process；
- C4 Backend Architecture；
- 对应 FSIR；
- Lean、SMT、TLA+ 验证任务。

### 11.2 变更场景

| 编号 | 变更 | 预期影响 |
|---|---|---|
| CH01 | 修改 Task 显示名称 | 评估表现层影响 |
| CH02 | 新增 Task 状态 | 状态机和相关性质重新评估 |
| CH03 | 修改 Task 状态转换 | 行为映射和 TLA+ 重新验证 |
| CH04 | BPMN 增加审批任务 | 流程映射和行为性质重新评估 |
| CH05 | UML Association 基数变化 | 结构约束和 SMT 重新验证 |
| CH06 | C4 新增独立服务 | 架构关系和追踪规则重新评估 |
| CH07 | 修改 Formalization Mapping | 相关 FSIR 和证明失效 |
| CH08 | 修改 Assumption | 相关证明和求解结果失效 |
| CH09 | 修改 Formal Property | 原证明不适用于新性质 |
| CH10 | 修改 Lean 工具链 | 重新评估证明复现性 |

### 11.3 核心测试

必须比较：

1. 增量生成 FSIR；
2. 相同新 Baseline 的全量生成 FSIR；
3. 增量验证结果；
4. 全量验证结果；
5. 证明失效集合；
6. 证据失效集合。

不能仅以增量执行时间更短作为成功标准。

### 11.4 正确性要求

在适用前提成立时：

\[
Result_{incremental}(B')
=
Result_{full}(B')
\]

这里的相等是指相同性质、相同假设、相同语义范围下的验证结论一致，而不是要求执行日志或计算过程相同。

若不能证明增量结果与全量结果具有足够的一致性，应自动扩大验证范围。

---

## 12. Rust 模块建议

```text
crates/
├── model-change-core/
├── model-diff-engine/
├── semantic-diff/
├── dependency-graph/
├── impact-analysis/
├── incremental-mapping/
├── incremental-fsir/
├── incremental-consistency/
├── proof-dependency/
├── proof-invalidation/
├── evidence-invalidation/
├── incremental-verification/
├── synchronization-engine/
└── verification-planner/
```

核心接口示意：

```rust
trait ImpactAnalyzer {
    fn analyze(
        &self,
        change: ModelChange,
        baseline: BaselineId,
    ) -> Result<ImpactReport>;
}

trait ProofInvalidationService {
    fn assess(
        &self,
        impact: ImpactReport,
    ) -> Result<InvalidationReport>;
}

trait IncrementalVerificationPlanner {
    fn create_plan(
        &self,
        impact: ImpactReport,
    ) -> Result<VerificationPlan>;
}
```

具体实现必须保证：

- 变更事件可审计；
- 依赖图版本化；
- 影响分析可复现；
- 证明失效有证据；
- 增量执行不能绕过正式 Executor；
- 历史模型和证据不可覆盖。

---

## 13. 测试与验收

### 13.1 P0

1. ModelChange 事件创建；
2. 稳定元素身份检测；
3. 结构差异识别；
4. 语义差异识别；
5. Dependency Graph 构建；
6. 直接和间接影响分析；
7. Mapping 失效传播；
8. FSIR 增量更新；
9. Proof Obligation 失效；
10. Evidence 失效；
11. 新 Baseline 下重新验证；
12. 增量结果与全量结果对照。

### 13.2 P1

- 双向模型同步；
- 并发编辑冲突；
- 证明缓存；
- 多后端并行调度；
- 增量任务恢复；
- 复杂模型依赖图；
- 变更影响可视化。

### 13.3 P2

- 大规模依赖图优化；
- 历史变更模式分析；
- 自适应增量策略；
- 基于执行成本的验证计划优化。

### 13.4 验收标准

1. 变更能够精确关联原始模型 Revision；
2. 变更影响可以追踪到模型、映射、FSIR 和证明义务；
3. 不受影响的资产能够保留有效状态；
4. 受影响的证明不能继续冒充当前有效证明；
5. 历史证据不可覆盖；
6. 增量 FSIR 与全量 FSIR 在声明范围内一致；
7. 增量验证与全量验证的结论一致；
8. 依赖不完整时能够回退全量验证；
9. 双向同步冲突不会静默覆盖；
10. 每次增量验证都能生成完整执行记录。

---

## 14. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-121 | 模型变更 | ModelChange 统一对象 |
| ADR-MODEL-POC-122 | 依赖管理 | 版本化依赖图 |
| ADR-MODEL-POC-123 | 差异识别 | 语法、结构、语义三层 Diff |
| ADR-MODEL-POC-124 | 影响分析 | 依赖驱动传播 |
| ADR-MODEL-POC-125 | FSIR 更新 | 条件式增量更新 |
| ADR-MODEL-POC-126 | 证明依赖 | Proof Obligation 依赖追踪 |
| ADR-MODEL-POC-127 | 证明缓存 | 严格依赖键 |
| ADR-MODEL-POC-128 | 证据失效 | 失效与历史保留分离 |
| ADR-MODEL-POC-129 | 增量正确性 | 与全量结果对照 |
| ADR-MODEL-POC-130 | 不确定影响 | 保守扩大验证范围 |

以上为候选 ADR，正式登记前需要核对已有 ADR 注册表。

---

## 15. 交付物

1. ModelChange Schema；
2. Dependency Graph Schema；
3. Semantic Diff Engine；
4. Impact Analysis Engine；
5. Incremental Mapping Engine；
6. Incremental FSIR Engine；
7. Proof Dependency Registry；
8. Proof Invalidation Engine；
9. Evidence Invalidation Engine；
10. Incremental Verification Planner；
11. TaskFlow Change Dataset；
12. 增量与全量验证对照报告。

---

## 16. 结论

MLT-MODEL-POC-17 建立模型持续演进条件下的增量同步和证明失效管理机制。

核心链路：

**Model Change → Dependency Analysis → Impact Assessment → Mapping Update → FSIR Update → Proof Invalidation → Incremental Verification → New Evidence**

必须坚持：

- 模型变化不等于所有证明失效；
- 无法证明不受影响时，不能默认保留证明有效性；
- 增量计算不能牺牲语义正确性；
- 历史证明仍然是历史事实，但不一定适用于当前 Baseline；
- 增量验证必须能够回退到全量验证；
- 增量结果必须与同一版本的全量结果进行正确性对照。

**文档状态：设计待实施，尚未形成实际增量计算和验证测试证据。**