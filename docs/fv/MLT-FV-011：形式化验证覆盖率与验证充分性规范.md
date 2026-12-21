# MLT-FV-011：形式化验证覆盖率与验证充分性规范

**Formal Verification Coverage and Verification Adequacy Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-011 |
| 规范名称 | 形式化验证覆盖率与验证充分性规范 |
| 英文名称 | Formal Verification Coverage and Verification Adequacy Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-010 |
| 核心领域 | Verification Coverage、Verification Adequacy、Coverage Analysis、Verification Gap Analysis |

---

## 2. 规范目标

本规范定义 Modlattice 如何度量形式化验证活动对模型及其属性的覆盖程度，并判断现有验证活动是否足以支持特定工程目标。

核心目标：

1. 建立统一的形式化验证覆盖率模型。
2. 建立模型元素覆盖度量。
3. 建立形式化属性覆盖度量。
4. 建立证明义务覆盖度量。
5. 建立语义覆盖度量。
6. 建立行为和状态空间覆盖度量。
7. 建立假设、公理和依赖覆盖度量。
8. 建立验证缺口识别机制。
9. 建立验证充分性评估机制。
10. 建立覆盖率报告和追踪机制。

### 2.1 核心问题

形式化验证活动完成后，需要回答：

- 模型中有多少元素经过验证？
- 有多少正式定义的属性经过验证？
- 有多少证明义务已经完成？
- 哪些语义结构尚未覆盖？
- 行为模型探索了多少状态和转换？
- 哪些假设没有得到验证？
- 哪些模型区域没有形式化表达？
- 当前验证范围是否满足预期目标？
- 是否存在未经验证但影响关键决策的模型部分？

本规范将这些问题统一纳入 Verification Coverage 和 Verification Adequacy。

### 2.2 基本原则

**覆盖率描述验证活动覆盖了什么；验证充分性判断这些验证是否足以支持指定目标。**

二者不能混为一谈。

高覆盖率不等于高正确性。

形式化验证充分性也不意味着现实系统绝对正确。

---

## 3. 基本术语

| 术语 | 定义 |
|---|---|
| Verification Coverage | 验证覆盖率 |
| Coverage Dimension | 覆盖维度 |
| Coverage Target | 覆盖目标 |
| Coverage Unit | 覆盖单元 |
| Coverage Criterion | 覆盖准则 |
| Coverage Evidence | 覆盖证据 |
| Coverage Gap | 覆盖缺口 |
| Coverage Analysis | 覆盖分析 |
| Verification Adequacy | 验证充分性 |
| Adequacy Criterion | 充分性准则 |
| Verification Scope | 验证范围 |
| Verification Exclusion | 验证排除项 |
| Coverage Traceability | 覆盖追踪 |
| Coverage Report | 覆盖率报告 |
| Verification Completeness | 验证完整性 |

---

## 4. 验证覆盖总体模型

### 4.1 覆盖对象

形式化验证覆盖率针对以下对象：

1. 模型元素。
2. 模型关系。
3. 形式化语义。
4. 形式化属性。
5. 证明义务。
6. 模型行为。
7. 状态空间。
8. 假设与公理。
9. 模型转换。
10. 工程生成约束。

### 4.2 覆盖模型

定义：

\[
VC=\langle S,T,D,U,E,G\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| S | Verification Scope |
| T | Coverage Targets |
| D | Coverage Dimensions |
| U | Coverage Units |
| E | Coverage Evidence |
| G | Coverage Gaps |

### 4.3 覆盖单元

Coverage Unit 是覆盖率计算的最小度量对象。

例如：

- 一个模型元素。
- 一条模型关系。
- 一个形式化属性。
- 一个证明义务。
- 一个行为状态。
- 一条状态转换。
- 一个语义规则。
- 一个假设。
- 一条模型转换规则。

每个覆盖单元必须具有唯一标识和明确的覆盖判定条件。

### 4.4 覆盖状态

| 状态 | 说明 |
|---|---|
| NOT_IN_SCOPE | 不属于当前验证范围 |
| NOT_FORMALIZED | 尚未形式化 |
| NOT_COVERED | 尚未覆盖 |
| PLANNED | 已规划验证 |
| IN_PROGRESS | 验证进行中 |
| COVERED | 已满足覆盖准则 |
| PARTIALLY_COVERED | 部分覆盖 |
| BLOCKED | 因依赖或环境问题阻塞 |
| UNSUPPORTED | 当前工具或语义不支持 |
| INVALIDATED | 原覆盖证据已失效 |
| EXCLUDED | 根据批准的范围规则排除 |

覆盖状态不等同于验证结果状态。

例如，一个属性即使被验证并得到 DISPROVED，也可能已经达到“已验证覆盖”，但它没有通过正确性要求。

因此必须分别记录：

- Coverage Status。
- Verification Status。
- Trust Level。

---

## 5. 覆盖维度

### 5.1 多维覆盖模型

Modlattice 必须支持以下覆盖维度。

| 维度 | 标识 | 说明 |
|---|---|---|
| 模型元素覆盖 | MODEL_ELEMENT | 模型元素是否纳入验证 |
| 模型关系覆盖 | MODEL_RELATION | 模型关系是否纳入验证 |
| 形式化属性覆盖 | FORMAL_PROPERTY | 形式化属性是否完成验证 |
| 证明义务覆盖 | PROOF_OBLIGATION | 证明义务是否得到处理 |
| 语义覆盖 | SEMANTIC | 语义规则是否经过验证 |
| 行为覆盖 | BEHAVIOR | 行为模型是否满足覆盖准则 |
| 状态空间覆盖 | STATE_SPACE | 状态空间探索覆盖情况 |
| 转换规则覆盖 | TRANSFORMATION | 模型转换规则覆盖情况 |
| 假设覆盖 | ASSUMPTION | 假设是否得到登记和审查 |
| 公理覆盖 | AXIOM | 公理是否纳入依赖治理 |
| 跨模型覆盖 | CROSS_MODEL | 模型间关系是否纳入验证 |
| 工程符合性覆盖 | ENGINEERING | 工程生成约束是否得到检查 |

### 5.2 覆盖维度独立性

各维度必须分别报告。

例如：

- 模型元素覆盖率达到 100%，不代表所有形式化属性都得到证明。
- 所有证明义务均已执行，不代表状态空间完整探索。
- 状态空间探索完成，不代表环境假设真实成立。
- 转换规则全部执行，不代表转换语义保持已经证明。

不得用单一覆盖率代替多维覆盖情况。

---

## 6. 覆盖目标管理

### 6.1 Coverage Target

Coverage Target 表示需要达到覆盖要求的对象集合。

```text
CoverageTarget
 ├── target_id
 ├── target_name
 ├── target_type
 ├── verification_scope
 ├── baseline_id
 ├── coverage_dimensions[]
 ├── coverage_criteria[]
 ├── exclusions[]
 ├── priority
 ├── owner
 └── status
```

### 6.2 覆盖目标来源

覆盖目标可以来自：

- 模型规范。
- 形式化属性。
- 证明义务。
- 业务需求。
- 架构约束。
- 安全策略。
- 工程符合性要求。
- 项目验证计划。

### 6.3 目标完整性

覆盖目标必须明确：

1. 目标对象。
2. 目标范围。
3. 覆盖维度。
4. 覆盖判定条件。
5. 预期证据。
6. 目标优先级。
7. 排除条件。
8. 责任主体。

未定义覆盖目标的对象不能被自动视为已覆盖。

### 6.4 覆盖范围冻结

正式验证前必须锁定覆盖范围。

范围变化必须创建新的 Coverage Baseline 或更新验证计划，并保留历史记录。

---

## 7. 模型元素覆盖

### 7.1 定义

Model Element Coverage 衡量纳入形式化验证范围的模型元素比例。

设：

- \(M_s\)：范围内模型元素集合。
- \(M_c\)：满足指定覆盖准则的模型元素集合。

则：

\[
C_m=\frac{|M_c|}{|M_s|}
\]

其中 \(M_c\subseteq M_s\)。

### 7.2 元素覆盖准则

一个模型元素达到 COVERED，必须满足指定准则，例如：

- 已纳入形式化语义。
- 已通过类型检查。
- 已参与相关约束检查。
- 已关联必要的形式化属性。
- 已形成可追踪的验证证据。

不同项目可以选择不同的准则，但必须明确声明。

### 7.3 关系覆盖

关系覆盖必须单独统计。

例如：

- 关联关系。
- 继承关系。
- 依赖关系。
- 组合关系。
- 引用关系。
- 精化关系。
- 转换关系。

仅覆盖关系两端的节点，不代表关系自身已得到验证。

### 7.4 元素分类统计

覆盖报告必须支持按元素类型分组：

- Entity。
- Attribute。
- Relationship。
- Constraint。
- Operation。
- State。
- Transition。
- Component。
- Interface。
- Requirement。

---

## 8. 形式化属性覆盖

### 8.1 定义

Formal Property Coverage 衡量目标范围内已经完成指定验证活动的形式化属性比例。

\[
C_p=\frac{|P_c|}{|P_s|}
\]

其中：

- \(P_s\)：范围内形式化属性集合。
- \(P_c\)：满足覆盖准则的属性集合。

### 8.2 属性覆盖状态

必须区分：

| 状态 | 覆盖解释 |
|---|---|
| PROVED | 已证明 |
| DISPROVED | 已得到反例 |
| UNKNOWN | 已尝试验证，但结论未知 |
| UNSUPPORTED | 工具或语义不支持 |
| NOT_CHECKED | 尚未验证 |
| INVALIDATED | 原有验证证据失效 |

其中，PROVED 和 DISPROVED 都可能满足“已执行验证”的覆盖准则，但只有 PROVED 满足相应证明目标。

### 8.3 属性覆盖率与证明通过率

必须分别计算：

\[
C_{execution}=
\frac{|P_{executed}|}{|P_s|}
\]

\[
C_{proved}=
\frac{|P_{proved}|}{|P_s|}
\]

\[
R_{proved}=
\frac{|P_{proved}|}{|P_{executed}|}
\]

其中：

- \(C_{execution}\)：验证执行覆盖率。
- \(C_{proved}\)：目标范围内的已证明比例。
- \(R_{proved}\)：已执行属性中的证明成功比例。

当分母为零时，必须报告 N/A，不能报告 0% 或 100%。

### 8.4 属性分类统计

必须支持按以下类别统计：

- INVARIANT。
- PRECONDITION。
- POSTCONDITION。
- SAFETY。
- LIVENESS。
- TERMINATION。
- REFINEMENT。
- CONFORMANCE。
- GENERATION。
- RUNTIME。

---

## 9. 证明义务覆盖

### 9.1 定义

Proof Obligation Coverage 衡量目标范围内的证明义务是否得到处理。

\[
C_{po}=
\frac{|PO_c|}{|PO_s|}
\]

其中：

- \(PO_s\)：范围内证明义务集合。
- \(PO_c\)：达到指定处理准则的证明义务集合。

### 9.2 覆盖判定

Proof Obligation 可以按不同程度统计：

1. 已生成。
2. 已完成语义检查。
3. 已分配验证引擎。
4. 已执行验证。
5. 已形成结果。
6. 已形成有效证据。
7. 已通过独立检查。

### 9.3 分层指标

必须支持：

\[
C_{generated}=
\frac{|PO_{generated}|}{|PO_{expected}|}
\]

\[
C_{executed}=
\frac{|PO_{executed}|}{|PO_{expected}|}
\]

\[
C_{evidenced}=
\frac{|PO_{evidenced}|}{|PO_{expected}|}
\]

其中，PO_expected 必须由明确的属性分解规则或验证策略产生。

如果无法证明证明义务集合完整，则报告必须注明其分母只是当前已识别的证明义务集合。

### 9.4 证明义务遗漏

系统必须识别：

- 未生成证明义务的形式化属性。
- 未处理的证明义务。
- 依赖缺失的证明义务。
- 未支持的证明义务。
- 已失效的证明义务。
- 没有证据关联的验证结果。

---

## 10. 语义覆盖

### 10.1 定义

Semantic Coverage 衡量形式化语义定义及其规则是否纳入验证。

### 10.2 语义覆盖对象

- 类型语义。
- 值域语义。
- 表达式语义。
- 逻辑语义。
- 关系语义。
- 约束语义。
- 状态语义。
- 转换语义。
- 时序语义。
- 操作语义。
- 单位和数值语义。
- 空值和异常语义。

### 10.3 语义覆盖率

\[
C_s=\frac{|S_c|}{|S_t|}
\]

其中：

- \(S_t\)：纳入目标的语义规则集合。
- \(S_c\)：满足指定覆盖准则的语义规则集合。

### 10.4 语义覆盖要求

语义覆盖必须区分：

- 已定义。
- 已实现。
- 已类型检查。
- 已验证。
- 已独立检查。
- 已建立语义保持证明。

仅仅存在语义定义，不代表语义已得到验证。

### 10.5 语义缺口

系统必须识别：

- 未定义语义。
- 未实现语义。
- 未支持语义。
- 语义转换不完整。
- 语义转换没有保持证明。
- 数值精度或溢出语义缺失。
- 时间、时区或单位语义不明确。

---

## 11. 行为与状态空间覆盖

### 11.1 行为覆盖

行为覆盖用于衡量行为模型中状态、转换及相关属性是否得到验证。

### 11.2 状态覆盖

\[
C_{state}=
\frac{|S_{visited}|}{|S_{eligible}|}
\]

其中：

- \(S_{visited}\)：实际探索到的状态集合。
- \(S_{eligible}\)：根据模型和探索策略定义的可探索状态集合。

如果状态空间无限，或无法确定完整状态空间，则不得宣称完整状态覆盖率。

### 11.3 转换覆盖

\[
C_{transition}=
\frac{|T_{visited}|}{|T_{eligible}|}
\]

转换覆盖必须记录：

- 已探索转换。
- 未探索转换。
- 被约简转换。
- 被约束排除的转换。
- 不可达转换。
- 探索边界。

### 11.4 路径覆盖

支持：

- STATE_COVERAGE。
- TRANSITION_COVERAGE。
- TRANSITION_PAIR_COVERAGE。
- BOUNDED_PATH_COVERAGE。
- TEMPORAL_PROPERTY_COVERAGE。

路径覆盖必须声明最大路径长度和路径生成策略。

### 11.5 时序属性覆盖

时序属性覆盖必须区分：

- 已定义时序属性。
- 已执行模型检查。
- 已完成指定范围探索。
- 已找到反例。
- 已证明属性。
- 受限范围内通过。

BOUNDED_PASS 不得被报告为无界证明。

### 11.6 状态空间约简

对于使用对称约简、部分顺序约简等技术的模型检查，必须记录：

- 约简算法。
- 适用条件。
- 保持的性质类别。
- 被排除状态或转换。
- 约简正确性依据。

约简后覆盖率必须说明其计算基于原始状态空间还是约简状态空间。

---

## 12. 假设与公理覆盖

### 12.1 假设覆盖

Assumption Coverage 衡量影响验证结论的假设是否得到识别和治理。

\[
C_a=
\frac{|A_{managed}|}{|A_{identified}|}
\]

其中：

- \(A_{identified}\)：已识别假设。
- \(A_{managed}\)：已登记并满足治理要求的假设。

该指标不代表假设真实成立。

### 12.2 假设审查状态

- IDENTIFIED。
- REGISTERED。
- REVIEWED。
- VALIDATED。
- ACCEPTED。
- REJECTED。
- EXPIRED。
- UNVERIFIED。

### 12.3 公理覆盖

公理覆盖必须报告：

- 已登记公理。
- 已审查公理。
- 未审查公理。
- 外部定理库依赖。
- 公理依赖闭包。
- 可能存在的逻辑风险。

### 12.4 隐式假设识别

系统应尽可能识别：

- 环境默认假设。
- 引擎默认配置。
- 隐式类型约束。
- 未声明的调度假设。
- 外部数据假设。
- 默认公平性假设。

不能因为某个假设没有被显式登记，就认定验证过程不依赖该假设。

---

## 13. 跨模型与转换覆盖

### 13.1 跨模型覆盖

Cross-Model Coverage 衡量模型间映射、关系和一致性约束是否得到验证。

重点包括：

- 模型映射覆盖。
- 共享元素覆盖。
- 引用关系覆盖。
- 约束映射覆盖。
- 跨模型一致性规则覆盖。
- 精化关系覆盖。

### 13.2 转换覆盖

Transformation Coverage 衡量模型转换规则是否得到验证。

必须区分：

- 转换规则已定义。
- 转换规则已执行。
- 转换结果已验证。
- 语义保持已证明。
- 转换链完整性已检查。

转换规则执行覆盖率不代表转换正确性。

### 13.3 转换链覆盖

对于多阶段转换：

```text
Business Model
      |
      v
Domain Model
      |
      v
Logical Model
      |
      v
Architecture Model
      |
      v
Project Model
      |
      v
Executable Project
```

必须分别报告：

- 阶段覆盖。
- 转换边覆盖。
- 语义保持覆盖。
- 端到端验证覆盖。

---

## 14. 验证覆盖率计算

### 14.1 基本计算

对于某个覆盖维度 \(d\)：

\[
C_d=\frac{N_{covered,d}}{N_{eligible,d}}
\]

其中：

- \(N_{covered,d}\)：满足覆盖准则的单元数。
- \(N_{eligible,d}\)：范围内符合计算条件的单元数。

### 14.2 权重覆盖率

对于不同重要程度的覆盖单元，可以采用加权指标：

\[
C_{weighted}=
\frac{\sum_{i=1}^{n}w_i c_i}
{\sum_{i=1}^{n}w_i}
\]

其中：

- \(w_i\)：覆盖单元权重。
- \(c_i\)：覆盖状态对应的度量值。

加权覆盖率只能作为辅助统计，不能替代逐项覆盖状态。

权重必须具有明确的业务或工程依据，不允许为了达到目标而随意调整权重。

### 14.3 排除项

排除项必须：

- 有明确理由。
- 有责任主体。
- 有审批记录。
- 有适用范围。
- 可被审计。

不得通过大量排除项制造虚假的高覆盖率。

### 14.4 未知分母

如果无法确定完整覆盖目标集合，必须报告：

- 已识别目标数量。
- 已覆盖数量。
- 未识别范围。
- 分母完整性状态。

不得将部分识别集合的 100% 覆盖描述为全模型 100% 覆盖。

---

## 15. Coverage Gap Analysis

### 15.1 定义

Coverage Gap 是目标覆盖集合中尚未满足指定覆盖准则的对象。

\[
Gap_d=T_d-C_d
\]

其中：

- \(T_d\)：目标覆盖单元集合。
- \(C_d\)：已覆盖单元集合。

### 15.2 缺口分类

| 类型 | 说明 |
|---|---|
| FORMALIZATION_GAP | 尚未形式化 |
| PROPERTY_GAP | 缺少形式化属性 |
| PROOF_GAP | 缺少证明义务或证明 |
| SEMANTIC_GAP | 语义未定义或未验证 |
| BEHAVIOR_GAP | 行为未覆盖 |
| STATE_SPACE_GAP | 状态空间探索不完整 |
| ASSUMPTION_GAP | 假设未治理 |
| TRANSFORMATION_GAP | 转换规则未覆盖 |
| EVIDENCE_GAP | 缺少有效证据 |
| TRUST_GAP | 证据可信等级不足 |
| DEPENDENCY_GAP | 验证依赖缺失 |

### 15.3 缺口元模型

```text
CoverageGap
 ├── gap_id
 ├── target_id
 ├── dimension
 ├── affected_units[]
 ├── gap_type
 ├── severity
 ├── root_cause
 ├── impact_scope
 ├── remediation
 ├── owner
 ├── status
 └── created_at
```

### 15.4 缺口严重程度

| 级别 | 名称 | 说明 |
|---|---|---|
| G0 | INFORMATIONAL | 信息性缺口 |
| G1 | LOW | 低风险缺口 |
| G2 | MODERATE | 中等风险缺口 |
| G3 | HIGH | 高风险缺口 |
| G4 | CRITICAL | 关键验证缺口 |

### 15.5 缺口修复策略

- 补充模型定义。
- 补充形式化属性。
- 生成证明义务。
- 增加验证规则。
- 补充独立检查。
- 扩大状态空间探索。
- 补充假设审查。
- 补充语义转换证明。
- 补充工程符合性验证。
- 调整验证范围并进行正式审批。

---

## 16. Verification Adequacy

### 16.1 定义

Verification Adequacy 表示当前验证活动是否满足指定验证目标和风险控制要求。

它不是单纯的覆盖率指标，而是综合判断：

- 覆盖目标是否完整。
- 必要属性是否已定义。
- 证明义务是否充分。
- 验证结果是否满足要求。
- 证据可信度是否达标。
- 关键假设是否合理。
- 未覆盖部分是否得到接受。
- 验证范围是否足以支撑目标声明。

### 16.2 充分性评估模型

定义：

\[
VA=\langle O,C,R,E,A,G,D\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| O | Verification Objectives |
| C | Coverage Results |
| R | Verification Results |
| E | Evidence Trust |
| A | Assumption Quality |
| G | Coverage Gaps |
| D | Decision Criteria |

### 16.3 充分性判定条件

只有同时满足适用的强制条件，才能判定 ADEQUATE。

必须检查：

1. 验证目标已定义。
2. 验证范围已冻结。
3. 关键模型元素已纳入验证。
4. 关键属性已形式化。
5. 强制证明义务已处理。
6. 关键验证结果满足要求。
7. 证据达到最低可信等级。
8. 关键假设已经审查。
9. 关键覆盖缺口已经解决或经过批准接受。
10. 证据对应当前模型基线。

### 16.4 充分性状态

| 状态 | 说明 |
|---|---|
| ADEQUATE | 满足既定充分性准则 |
| INADEQUATE | 不满足充分性准则 |
| CONDITIONALLY_ADEQUATE | 满足附加条件后可接受 |
| INSUFFICIENT_EVIDENCE | 证据不足 |
| NOT_ASSESSED | 尚未评估 |
| BLOCKED | 因依赖问题无法评估 |

### 16.5 条件充分性

CONDITIONALLY_ADEQUATE 必须明确：

- 未满足的条件。
- 风险。
- 适用范围。
- 批准主体。
- 有效期限。
- 后续整改要求。

不能将条件充分性直接解释为无条件充分。

### 16.6 充分性不等于正确性

ADEQUATE 表示满足事先定义的验证策略。

它不能证明：

- 所有需求都正确。
- 所有现实假设都真实。
- 模型覆盖了所有现实场景。
- 未定义的性质天然成立。
- 工程实现不存在任何缺陷。

---

## 17. 验证策略与充分性配置

### 17.1 Verification Adequacy Profile

不同项目需要不同的覆盖要求。

必须支持定义可配置的充分性配置文件。

```text
VerificationAdequacyProfile
 ├── profile_id
 ├── profile_name
 ├── objective
 ├── required_dimensions[]
 ├── minimum_coverage[]
 ├── mandatory_properties[]
 ├── mandatory_proof_obligations[]
 ├── minimum_trust_level
 ├── assumption_policy
 ├── exclusion_policy
 ├── gap_acceptance_policy
 ├── approval_policy
 └── version
```

### 17.2 配置原则

1. 必须支持项目级配置。
2. 必须支持模型类型级配置。
3. 必须支持风险级配置。
4. 必须支持关键属性强制验证。
5. 必须支持可信等级门槛。
6. 必须支持覆盖缺口审批。
7. 必须支持版本化管理。

### 17.3 示例配置

一个普通领域模型可以要求：

- 类型和结构覆盖。
- 引用完整性覆盖。
- 关键业务不变量验证。
- 关键属性证据达到 T2。

一个关键并发协议模型可以额外要求：

- Safety 属性。
- Liveness 属性。
- 死锁检查。
- 状态空间探索范围说明。
- 关键证明独立检查。
- 必要环境假设审查。

这些配置只是示例，不能作为所有项目的默认强制标准。

---

## 18. 覆盖追踪

### 18.1 追踪关系

必须支持以下关系：

```text
Requirement
    |
    v
Model Element
    |
    v
Formal Property
    |
    v
Proof Obligation
    |
    v
Verification Task
    |
    v
Verification Result
    |
    v
Proof Evidence
    |
    v
Coverage Unit
    |
    v
Adequacy Assessment
```

### 18.2 追踪完整性

系统必须识别：

- 没有模型映射的需求。
- 没有形式化属性的关键模型元素。
- 没有证明义务的形式化属性。
- 没有执行记录的证明义务。
- 没有证据的验证结果。
- 没有覆盖目标的验证活动。
- 已失效但仍被统计为覆盖的证据。

### 18.3 双向追踪

必须支持：

- 从需求查询验证覆盖情况。
- 从证明证据追溯需求来源。
- 从模型元素查询相关属性。
- 从属性查询证明义务。
- 从覆盖缺口追溯模型和工程影响。

---

## 19. 覆盖报告

### 19.1 报告元模型

```text
VerificationCoverageReport
 ├── report_id
 ├── model_baseline
 ├── verification_scope
 ├── adequacy_profile
 ├── dimension_results[]
 ├── property_coverage
 ├── proof_obligation_coverage
 ├── semantic_coverage
 ├── behavior_coverage
 ├── state_space_coverage
 ├── assumption_coverage
 ├── transformation_coverage
 ├── coverage_gaps[]
 ├── exclusions[]
 ├── trust_summary
 ├── adequacy_status
 ├── limitations[]
 └── generated_at
```

### 19.2 报告内容

必须包含：

1. 模型基线。
2. 验证目标。
3. 验证范围。
4. 各维度覆盖率。
5. 属性验证结果分布。
6. 证明义务处理情况。
7. 状态空间覆盖信息。
8. 假设和公理治理情况。
9. 覆盖缺口。
10. 排除项。
11. 可信度摘要。
12. 充分性结论。
13. 结论适用边界。

### 19.3 报告分级

支持：

- SUMMARY_REPORT。
- DETAILED_COVERAGE_REPORT。
- PROPERTY_COVERAGE_REPORT。
- PROOF_OBLIGATION_REPORT。
- SEMANTIC_COVERAGE_REPORT。
- BEHAVIOR_COVERAGE_REPORT。
- GAP_ANALYSIS_REPORT。
- ADEQUACY_REPORT。

### 19.4 报告真实性

报告必须区分：

- 已证明。
- 已执行但未证明。
- 已探索但有边界。
- 已登记但未验证。
- 未形式化。
- 未覆盖。
- 不适用。
- 已批准排除。

不得将上述状态合并成单一的“完成率”。

---

## 20. 与增量验证的关系

本规范与 MLT-FV-010 配合工作。

### 20.1 覆盖变化

模型变更后，覆盖率必须重新计算或增量更新。

例如：

- 新增模型元素可能扩大覆盖分母。
- 删除模型元素可能缩小覆盖分母。
- 新增形式化属性可能产生新的覆盖目标。
- 证明失效可能使原覆盖单元重新变为未覆盖。
- 假设变化可能导致相关覆盖证据失效。

### 20.2 增量覆盖

系统必须能够比较两个基线之间的覆盖变化：

\[
\Delta C=C(M_{new})-C(M_{old})
\]

但必须同时报告覆盖分母变化，避免因删除未覆盖对象而人为提高覆盖率。

### 20.3 覆盖证据失效

MLT-FV-010 判断证明是否可以复用。

MLT-FV-011 根据最终有效证据重新计算覆盖状态。

旧证据失效后，不得继续计入当前基线的有效覆盖数量。

---

## 21. Agent 与自动化治理

### 21.1 Agent 职责

Agent 可以：

- 识别潜在覆盖目标。
- 推荐形式化属性。
- 分析覆盖缺口。
- 生成覆盖报告草案。
- 推荐验证任务。
- 分析验证充分性风险。
- 追踪需求到证明证据。
- 比较不同基线的覆盖变化。

### 21.2 Agent 禁止行为

Agent 不得：

1. 为提高覆盖率而删除验证目标。
2. 将未执行验证标记为已覆盖。
3. 将 UNKNOWN 标记为 PROVED。
4. 将有界通过标记为无界证明。
5. 将未经审查的假设标记为已验证。
6. 隐藏未覆盖的关键模型元素。
7. 修改覆盖分母以制造虚假高覆盖率。
8. 未经授权批准关键覆盖缺口。
9. 将覆盖率直接解释为系统正确率。
10. 生成缺少证据支持的充分性结论。

### 21.3 自动化评估

Agent 可以生成 ADEQUACY_ASSESSMENT_DRAFT。

最终状态必须由规则引擎根据正式策略计算。

对于需要人工承担责任的风险接受和范围排除，必须保留授权审批记录。

---

## 22. 核心服务接口

### 22.1 Coverage Target Management

| 接口 | 职责 |
|---|---|
| create_coverage_target | 创建覆盖目标 |
| define_coverage_scope | 定义覆盖范围 |
| define_coverage_criteria | 定义覆盖准则 |
| register_coverage_exclusion | 登记覆盖排除项 |
| get_coverage_targets | 查询覆盖目标 |

### 22.2 Coverage Analysis

| 接口 | 职责 |
|---|---|
| analyze_model_coverage | 分析模型元素覆盖 |
| analyze_property_coverage | 分析属性覆盖 |
| analyze_proof_obligation_coverage | 分析证明义务覆盖 |
| analyze_semantic_coverage | 分析语义覆盖 |
| analyze_behavior_coverage | 分析行为覆盖 |
| analyze_state_space_coverage | 分析状态空间覆盖 |
| analyze_assumption_coverage | 分析假设覆盖 |
| analyze_transformation_coverage | 分析转换覆盖 |

### 22.3 Gap Analysis

| 接口 | 职责 |
|---|---|
| identify_coverage_gaps | 识别覆盖缺口 |
| classify_coverage_gaps | 分类覆盖缺口 |
| analyze_gap_impact | 分析缺口影响 |
| recommend_gap_remediation | 推荐缺口修复方案 |
| get_coverage_gap_report | 获取覆盖缺口报告 |

### 22.4 Adequacy Assessment

| 接口 | 职责 |
|---|---|
| create_adequacy_profile | 创建充分性配置 |
| assess_verification_adequacy | 评估验证充分性 |
| validate_adequacy_criteria | 检查充分性准则 |
| get_adequacy_report | 获取充分性报告 |
| approve_coverage_exclusion | 审批覆盖排除项 |

### 22.5 Reporting

| 接口 | 职责 |
|---|---|
| generate_coverage_report | 生成覆盖率报告 |
| compare_coverage_baselines | 比较不同基线覆盖情况 |
| get_coverage_traceability | 获取覆盖追踪关系 |
| get_verification_completeness | 获取验证完整性摘要 |

---

## 23. 与其他规范的关系

| 规范 | 关系 |
|---|---|
| MLT-FV-001 | 提供形式化验证总体架构 |
| MLT-FV-002 | 提供语义覆盖对象 |
| MLT-FV-003 | 提供形式化属性覆盖对象 |
| MLT-FV-004 | 提供证明义务覆盖对象 |
| MLT-FV-005 | 提供验证执行信息 |
| MLT-FV-006 | 提供模型一致性覆盖对象 |
| MLT-FV-007 | 提供精化和转换覆盖对象 |
| MLT-FV-008 | 提供行为和时序覆盖对象 |
| MLT-FV-009 | 提供可信证据及可信等级 |
| MLT-FV-010 | 提供变更和增量覆盖更新机制 |
| MLT-FV-011 | 统一覆盖率及充分性评估 |

---

## 24. 非目标

本规范不负责：

1. 证明所有模型都具有完整形式化表达。
2. 证明覆盖率 100% 就代表模型正确。
3. 证明所有状态空间都可以被完整探索。
4. 通过统一百分比替代各类覆盖维度。
5. 自动决定所有项目的充分性门槛。
6. 将验证执行完成等同于证明成功。
7. 将覆盖缺口数量等同于风险等级。
8. 将人工审查等同于机器证明。
9. 将假设登记等同于假设真实成立。
10. 保证现实系统行为完全包含于形式化模型。

---

## 25. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持多维验证覆盖模型 |
| AC-002 | 支持覆盖目标定义 |
| AC-003 | 支持覆盖范围冻结 |
| AC-004 | 支持模型元素覆盖统计 |
| AC-005 | 支持模型关系覆盖统计 |
| AC-006 | 支持形式化属性覆盖统计 |
| AC-007 | 支持证明义务覆盖统计 |
| AC-008 | 支持语义覆盖统计 |
| AC-009 | 支持行为覆盖统计 |
| AC-010 | 支持状态空间覆盖统计 |
| AC-011 | 支持假设和公理覆盖统计 |
| AC-012 | 支持跨模型覆盖统计 |
| AC-013 | 支持转换规则覆盖统计 |
| AC-014 | 支持覆盖缺口识别 |
| AC-015 | 支持覆盖缺口分类 |
| AC-016 | 支持覆盖缺口影响分析 |
| AC-017 | 支持验证充分性配置 |
| AC-018 | 支持充分性状态计算 |
| AC-019 | 支持可信等级门槛 |
| AC-020 | 支持覆盖证据追踪 |
| AC-021 | 支持覆盖排除项审批 |
| AC-022 | 支持覆盖报告生成 |
| AC-023 | 支持不同基线覆盖比较 |
| AC-024 | 支持证据失效后的覆盖更新 |
| AC-025 | 不允许将覆盖率等同于正确率 |
| AC-026 | 不允许将 UNKNOWN 统计为已证明 |
| AC-027 | 不允许将有限状态探索统计为无界证明 |
| AC-028 | 不允许通过缩小分母制造虚假高覆盖率 |
| AC-029 | 不允许缺少目标集合完整性说明 |
| AC-030 | 支持充分性判定的规则追溯 |

### 25.1 必须通过的场景测试

**场景 A：模型元素覆盖**

- 创建包含多个元素的模型。
- 指定部分元素纳入验证。
- 统计元素覆盖率。
- 识别未覆盖元素。
- 验证排除项是否经过审批。

**场景 B：属性覆盖**

- 创建多个形式化属性。
- 分别得到 PROVED、DISPROVED、UNKNOWN 和 NOT_CHECKED。
- 分别计算执行覆盖率、证明比例和通过率。
- 确认不同状态没有被混淆。

**场景 C：证明义务覆盖**

- 创建形式化属性。
- 生成关联证明义务。
- 执行部分证明义务。
- 识别未生成、未执行和无有效证据的任务。

**场景 D：状态空间覆盖**

- 执行有限深度状态空间探索。
- 记录已探索状态和转换。
- 识别探索边界。
- 确认不会将有界探索报告为完整状态空间覆盖。

**场景 E：假设覆盖**

- 创建多个验证假设。
- 仅登记部分假设。
- 识别未登记假设。
- 分别报告治理覆盖情况和真实性验证情况。

**场景 F：充分性评估**

- 定义充分性配置。
- 设置关键属性和可信等级要求。
- 存在未完成关键属性。
- 评估结果必须为 INADEQUATE 或其他不满足要求的状态。

**场景 G：增量覆盖**

- 在旧基线完成部分验证。
- 新增模型元素和属性。
- 计算新旧基线覆盖差异。
- 确认新增对象进入覆盖分母。
- 确认历史证据失效后不再计入有效覆盖。

**场景 H：覆盖率误导防护**

- 构造大量低风险已覆盖对象和少量关键未覆盖对象。
- 计算加权覆盖率。
- 验证系统仍能识别关键缺口。
- 确认不能仅凭整体百分比判定充分。

---

## 26. 架构决策记录

### ADR-FV-077：采用多维覆盖模型

决定：验证覆盖率必须分维度统计，不使用单一指标代替全部覆盖情况。

理由：不同覆盖维度代表不同验证能力。

### ADR-FV-078：覆盖状态与验证状态分离

决定：覆盖状态、验证结果状态和可信等级分别管理。

理由：验证执行、证明成功和证据可信是不同概念。

### ADR-FV-079：区分验证执行覆盖与证明通过率

决定：属性覆盖报告必须区分执行覆盖率、已证明比例和证明通过率。

理由：避免将已执行但失败或未知的任务包装成成功证明。

### ADR-FV-080：状态空间覆盖必须声明探索边界

决定：所有状态空间覆盖报告必须说明探索范围、深度和约简条件。

理由：防止有限探索被解释为完整证明。

### ADR-FV-081：覆盖率分母必须可追溯

决定：覆盖目标集合及排除项必须具有来源和审计记录。

理由：避免通过修改统计范围制造虚假覆盖率。

### ADR-FV-082：验证充分性采用策略驱动

决定：充分性必须根据项目配置和强制验证条件进行评估。

理由：不同模型、风险和工程目标具有不同验证要求。

### ADR-FV-083：关键缺口具有阻断能力

决定：关键验证缺口不能被整体覆盖率抵消。

理由：避免少数高风险未验证对象被大量低风险对象掩盖。

### ADR-FV-084：增量验证必须同步更新覆盖状态

决定：基线变化和证据失效必须触发覆盖状态重新计算或增量更新。

理由：确保覆盖报告始终对应当前模型基线。

---

## 27. 本规范冻结原则

1. 覆盖率和验证充分性是不同概念。
2. 验证覆盖必须采用多维模型。
3. 覆盖状态、验证状态和可信等级必须分离。
4. 覆盖目标集合必须可追溯。
5. 覆盖分母必须明确。
6. 未知状态不能被统计为已证明。
7. 有界探索不能被解释为无界证明。
8. 关键覆盖缺口不能被整体百分比抵消。
9. 充分性必须由明确策略决定。
10. 增量变更必须更新覆盖状态。
11. 所有充分性结论必须声明适用范围和限制。
12. 100% 覆盖不等于现实系统绝对正确。

---

## 28. 后续规范规划

下一份：

**MLT-FV-012《形式化验证风险分析与验证策略规范》**

英文名称：

Formal Verification Risk Analysis and Verification Strategy Specification

重点研究：

- Verification Risk Model。
- Property Criticality。
- Risk-Based Verification。
- Verification Strategy Selection。
- Verification Priority。
- Verification Depth。
- Verification Resource Allocation。
- Risk Acceptance。
- Verification Strategy Optimization。
- Residual Risk。
- Verification Decision Governance。

核心问题：

**面对大量模型、属性和证明义务，Modlattice 应当依据什么风险原则决定先验证什么、验证到什么程度、投入多少资源，以及哪些剩余风险可以被接受。**