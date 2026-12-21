# MLT-FV-006：模型一致性证明规范
**Model Consistency Proof Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-006 |
| 规范名称 | 模型一致性证明规范 |
| 英文名称 | Model Consistency Proof Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-005 |
| 后续规范 | MLT-FV-007 |
| 核心领域 | Model Consistency、Constraint Satisfiability、Cross-Model Verification |

---

## 2. 规范目标

本规范定义 Modlattice 对模型一致性进行形式化描述、检测、证明、诊断和证据管理的统一机制。

核心目标：

1. 建立模型内部一致性的分类和形式化定义。
2. 建立跨模型一致性的统一描述机制。
3. 定义模型集合及模型之间的映射关系。
4. 将一致性规则转换为可执行的证明义务。
5. 支持约束集合的可满足性分析。
6. 支持跨模型冲突检测和根因诊断。
7. 支持增量一致性检查和变更影响分析。
8. 建立可追溯、可复现的一致性证明证据。

### 2.1 核心原则

模型一致性不是单纯的语法检查，也不是简单的模型间字段比较。

一致性必须建立在明确的语义、约束、映射关系和验证范围之上。

以下概念必须严格区分：

- 模型结构合法性。
- 模型类型合法性。
- 模型约束可满足性。
- 模型语义一致性。
- 跨模型映射一致性。
- 模型行为一致性。
- 形式化属性是否得到证明。

**模型结构合法，不代表模型约束可满足；约束可满足，也不代表所有业务属性均已得到证明。**

---

## 3. 术语定义

| 术语 | 定义 |
|---|---|
| Model Consistency | 模型一致性 |
| Internal Consistency | 模型内部一致性 |
| Cross-Model Consistency | 跨模型一致性 |
| Model Set | 模型集合 |
| Consistency Rule | 一致性规则 |
| Model Mapping | 模型映射 |
| Satisfiability | 可满足性 |
| Conflict | 模型冲突 |
| Unsat Core | 不可满足核心 |
| Consistency Proof | 一致性证明 |
| Consistency Evidence | 一致性证据 |
| Baseline | 模型基线 |
| Semantic Alignment | 语义对齐 |
| Consistency Coverage | 一致性检查覆盖范围 |

---

## 4. 模型一致性分类

Modlattice 必须支持以下一致性类型。

### 4.1 Structural Consistency

结构一致性。

检查模型结构是否符合所属建模语言和元模型定义。

包括：

- 必需元素是否存在。
- 元素关系是否符合元模型。
- 关系端点是否有效。
- 模型层次是否符合结构约束。
- 是否存在非法循环或不允许的结构。
- 是否存在重复标识。

结构一致性检查结果不能直接作为业务语义正确性的证明。

### 4.2 Type Consistency

类型一致性。

检查模型元素、属性、表达式及关系是否符合类型系统。

例如：

```text
Order.totalAmount : Decimal
Order.quantity    : Integer

Order.totalAmount = Order.quantity
```

如果语义环境不允许隐式类型转换，则该表达式属于类型不一致。

类型检查必须考虑：

- 基础类型。
- 复合类型。
- 类型兼容关系。
- 子类型关系。
- 泛型约束。
- 空值语义。
- 精度与单位。
- 显式和隐式类型转换。

### 4.3 Referential Consistency

引用一致性。

检查模型元素之间的引用是否有效。

包括：

- 引用目标存在。
- 引用目标身份唯一。
- 引用类型匹配。
- 引用关系符合基数约束。
- 引用目标属于允许的模型范围。
- 外部引用具有可解析的身份标识。

### 4.4 Constraint Consistency

约束一致性。

检查模型中的约束集合是否存在满足条件的解释。

设模型约束集合为：

\[
C(M)=\{c_1,c_2,\ldots,c_n\}
\]

如果存在解释 \(I\)，使得：

\[
I\models\bigwedge_{i=1}^{n}c_i
\]

则该约束集合是可满足的。

记为：

\[
SAT(C(M))=true
\]

如果不存在这样的解释，则：

\[
UNSAT(C(M))=true
\]

需要特别区分：

- SAT：至少存在一个满足约束的解释。
- UNSAT：不存在满足全部约束的解释。
- UNKNOWN：当前求解过程无法确定结果。

SAT 不意味着所有业务属性成立，也不意味着模型具有完整性。

### 4.5 Semantic Consistency

语义一致性。

检查模型表达是否符合其语义定义及语义环境。

包括：

- 概念定义是否一致。
- 属性含义是否一致。
- 关系语义是否一致。
- 单位及量纲是否一致。
- 值域语义是否一致。
- 约束解释是否一致。
- 不同模型中的概念是否具有可证明的语义关联。

语义一致性不能仅依赖名称相同进行判断。

### 4.6 Behavioral Consistency

行为一致性。

检查模型行为是否满足定义的行为约束。

包括：

- 状态转换合法性。
- 操作前置条件。
- 操作后置条件。
- 状态不变量。
- 行为轨迹约束。
- 安全属性。
- 活性属性。
- 终止性要求。

行为一致性必须绑定行为语义及执行环境。

### 4.7 Cross-Model Consistency

跨模型一致性。

检查不同模型之间的语义关系、映射关系和约束是否保持一致。

例如：

- 业务需求模型与领域模型。
- 领域模型与 API 模型。
- API 模型与数据库模型。
- 业务流程模型与领域行为模型。
- 领域模型与代码结构模型。
- 逻辑模型与工程实现模型。

跨模型一致性必须建立显式映射，不能默认相同名称代表相同概念。

### 4.8 Temporal Consistency

时序一致性。

检查模型在时间维度上的状态、事件和约束是否一致。

包括：

- 时间顺序约束。
- 事件先后关系。
- 状态持续时间。
- 时序不变量。
- 并发事件约束。
- 时间窗口约束。
- 生命周期约束。

### 4.9 Version/Baseline Consistency

版本与基线一致性。

检查模型集合是否处于可比较的版本状态。

包括：

- 模型版本是否明确。
- 语义版本是否兼容。
- 映射版本是否有效。
- 依赖版本是否匹配。
- 基线是否完整。
- 验证证据是否对应当前基线。

任何一致性结论都必须绑定明确的模型版本和基线。

---

## 5. 一致性形式化定义

### 5.1 模型一致性上下文

定义模型一致性上下文：

\[
CC=\langle MS,B,S,E,R,A\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| MS | Model Set |
| B | Baseline |
| S | Semantic Environment |
| E | Constraints |
| R | Consistency Rules |
| A | Assumptions |

定义一致性判断：

\[
Consistent(CC)
\]

其含义是：在指定模型集合、基线、语义环境、约束、规则和假设的条件下，满足规定范围内的一致性要求。

### 5.2 结构合法与约束可满足

定义：

\[
WF(M)
\]

表示模型结构良好，即满足其元模型和结构规则。

定义：

\[
SAT(C(M))
\]

表示模型约束集合可满足。

二者不能混淆。

可能出现：

| 结构状态 | 约束状态 | 解释 |
|---|---|---|
| 合法 | SAT | 结构合法且约束可满足 |
| 合法 | UNSAT | 结构合法但约束冲突 |
| 非法 | SAT | 结构不合法，即使部分约束可满足也不能视为有效模型 |
| 非法 | UNSAT | 结构和约束均存在问题 |

模型进入完整一致性验证前，必须先通过必要的结构和类型检查。

### 5.3 一致性与属性证明的区别

假设模型包含约束：

\[
C=\{c_1,c_2,c_3\}
\]

求解：

\[
SAT(c_1\land c_2\land c_3)
\]

得到 SAT，仅能证明存在满足这些约束的解释。

如果需要证明属性 \(P\)，则必须单独建立：

\[
C\models P
\]

可通过检查：

\[
C\land\neg P
\]

是否不可满足来验证。

因此：

\[
SAT(C)\not\Rightarrow C\models P
\]

同样：

\[
UNSAT(C)
\]

说明当前约束集合无法共同成立，但不直接说明哪个约束存在错误。

### 5.4 跨模型一致性

设：

\[
MS=\{M_1,M_2,\ldots,M_n\}
\]

模型之间存在映射：

\[
\Phi=\{\phi_{ij}\}
\]

跨模型一致性要求在映射规则和共享语义下，不同模型之间的相关约束能够共同成立。

\[
CrossConsistent(MS,\Phi,S)
\]

必须明确：

- 哪些模型参与验证。
- 哪些元素参与映射。
- 映射关系的方向。
- 映射关系的语义。
- 适用的约束。
- 未参与验证的模型和元素。

---

## 6. Model Set 元模型

### 6.1 定义

Model Set 是参与一次一致性验证的模型集合。

模型集合不只是模型文件的列表，而是具有明确版本、语义环境、映射关系和依赖约束的验证对象。

### 6.2 元模型结构

```text
ModelSet
 ├── id
 ├── name
 ├── description
 ├── members[]
 │    ├── model_id
 │    ├── model_version
 │    ├── baseline_id
 │    ├── role
 │    └── required
 ├── mappings[]
 ├── shared_semantics
 ├── assumptions[]
 ├── constraints[]
 ├── consistency_rules[]
 ├── dependency_graph
 └── metadata
```

### 6.3 模型成员

ModelSetMember 必须包含：

| 属性 | 说明 |
|---|---|
| model_id | 模型标识 |
| model_version | 模型版本 |
| baseline_id | 模型基线 |
| role | 模型在集合中的角色 |
| required | 是否为必要成员 |
| semantic_version | 语义版本 |
| inclusion_scope | 纳入验证的范围 |

模型成员必须引用已存在且可解析的模型版本。

### 6.4 模型集合约束

必须满足：

1. 模型标识唯一。
2. 每个成员具有确定版本。
3. 基线引用有效。
4. 语义环境明确。
5. 映射关系可解析。
6. 依赖关系无非法循环。
7. 必要成员不可静默缺失。
8. 集合范围必须明确。

---

## 7. Consistency Rule 元模型

### 7.1 定义

Consistency Rule 用于描述模型或模型集合必须满足的一致性要求。

```text
ConsistencyRule
 ├── rule_id
 ├── name
 ├── description
 ├── scope
 ├── kind
 ├── formal_expression
 ├── severity
 ├── assumptions[]
 ├── dependencies[]
 ├── semantic_version
 ├── evidence_policy
 └── metadata
```

### 7.2 Scope

支持：

- ELEMENT
- MODEL
- MODEL_SET
- BASELINE
- MODEL_MAPPING
- TRANSFORMATION
- PROJECT
- RUNTIME
- ENVIRONMENT

### 7.3 Kind

支持：

- STRUCTURAL
- TYPE
- REFERENTIAL
- CARDINALITY
- CONSTRAINT
- SEMANTIC
- BEHAVIORAL
- TEMPORAL
- CROSS_MODEL
- VERSION
- BASELINE

### 7.4 Severity

支持：

| 等级 | 说明 |
|---|---|
| CRITICAL | 关键一致性要求 |
| ERROR | 必须满足 |
| WARNING | 存在风险 |
| INFO | 信息性规则 |

Severity 只表达规则的重要程度，不代表证明强度。

### 7.5 规则表达式

规则表达式必须符合 MLT-FV-002 定义的形式化语义。

例如：

```text
rule_id: CR-ORDER-001
scope: MODEL
kind: CONSTRAINT
severity: ERROR

formal_expression:
  forall order in Orders:
    order.totalAmount >= 0
```

规则必须经过类型检查和语义检查，才能进入形式化验证流程。

---

## 8. 跨模型映射规范

### 8.1 映射原则

跨模型一致性验证必须建立显式映射。

映射不允许仅依据：

- 名称相同。
- 属性名称相同。
- 数据类型相同。
- 文件路径相同。
- 代码标识相似。

这些信息可以作为映射候选发现的依据，但不能直接构成语义等价证明。

### 8.2 Model Mapping 元模型

```text
ModelMapping
 ├── mapping_id
 ├── source_model
 ├── target_model
 ├── source_elements[]
 ├── target_elements[]
 ├── direction
 ├── cardinality
 ├── identity_alignment
 ├── semantic_relation
 ├── transformation_rule
 ├── assumptions[]
 ├── mapping_version
 └── evidence
```

### 8.3 映射方向

支持：

- SOURCE_TO_TARGET
- TARGET_TO_SOURCE
- BIDIRECTIONAL

双向映射不自动代表双向语义等价。

### 8.4 映射基数

支持：

- ONE_TO_ONE
- ONE_TO_MANY
- MANY_TO_ONE
- MANY_TO_MANY

必须明确映射关系的基数约束。

### 8.5 语义关系

支持：

| 关系 | 含义 |
|---|---|
| EQUIVALENT | 语义等价 |
| REFINES | 精化 |
| ABSTRACTS | 抽象 |
| INCLUDES | 包含 |
| SUBSET_OF | 子集关系 |
| REPRESENTS | 表示 |
| DERIVES_FROM | 派生 |
| TRANSFORMS_TO | 转换 |
| ASSOCIATED_WITH | 关联，但不声明语义等价 |

只有具备相应证明义务和证据的映射，才能标记为已证明的语义等价或精化关系。

### 8.6 身份对齐

跨模型身份对齐必须使用明确的身份映射策略。

支持：

- GLOBAL_ID。
- MODEL_LOCAL_ID。
- EXPLICIT_MAPPING。
- COMPOSITE_ID。
- NATURAL_KEY。

自然键匹配只能产生候选映射，不能自动证明两个对象是同一实体。

---

## 9. 模型冲突分类

一致性验证必须能够识别并分类冲突。

| 冲突类型 | 说明 | 示例 |
|---|---|---|
| DIRECT_CONTRADICTION | 直接矛盾 | 同一对象同时要求状态为启用和禁用 |
| TYPE_CONFLICT | 类型冲突 | API 返回 String，领域模型要求 Decimal |
| CARDINALITY_CONFLICT | 基数冲突 | 一个模型允许多个关联对象，另一个要求唯一 |
| IDENTITY_CONFLICT | 身份冲突 | 两个不同实体被错误映射为同一对象 |
| TEMPORAL_CONFLICT | 时间冲突 | 两个状态转换具有互斥的时间约束 |
| SEMANTIC_CONFLICT | 语义冲突 | 相同术语在不同模型中具有不同定义 |
| VERSION_DRIFT | 版本漂移 | API 模型和数据库模型基于不同版本 |
| MISSING_REFERENCE | 引用缺失 | 目标模型引用了不存在的元素 |
| COVERAGE_GAP | 覆盖缺口 | 必要模型或映射未纳入验证 |
| ASSUMPTION_CONFLICT | 假设冲突 | 两个模型使用互斥的环境假设 |

### 9.1 冲突诊断

冲突诊断至少应提供：

- 冲突标识。
- 冲突类型。
- 关联模型。
- 关联元素。
- 关联规则。
- 相关约束。
- 证明义务。
- 诊断信息。
- 影响范围。
- 置信度或证据强度。
- 推荐处理方向。

推荐处理方向不能被视为自动修复授权。

### 9.2 Unsat Core

当约束求解器返回 UNSAT 时，应尽可能提取不可满足核心。

设：

\[
C=\{c_1,c_2,\ldots,c_n\}
\]

若子集：

\[
U\subseteq C
\]

本身不可满足，则 U 是一个不可满足子集。

如果 U 的任意真子集均可满足，则称其为最小不可满足子集。

必须注意：

- Unsat Core 不一定是最小不可满足子集。
- Unsat Core 只说明其中约束共同导致不可满足。
- 不应自动判定其中某一条规则错误。
- 不同求解器返回的冲突核心可能不同。
- 必须保留约束与原始模型元素之间的来源关系。

---

## 10. 一致性验证工作流

### 10.1 标准流程

```text
Discover Models
      |
      v
Lock Model Baselines
      |
      v
Create Model Set
      |
      v
Resolve Model Mappings
      |
      v
Load Semantic Context
      |
      v
Collect Consistency Rules
      |
      v
Construct Constraint System
      |
      v
Generate Proof Obligations
      |
      v
Select Verification Engines
      |
      v
Execute Verification
      |
      v
Normalize and Validate Results
      |
      v
Analyze Conflicts
      |
      v
Register Evidence
      |
      v
Generate Consistency Report
```

### 10.2 阶段定义

| 阶段 | 核心工作 | 输出 |
|---|---|---|
| 模型发现 | 确认模型范围 | Model Candidates |
| 基线锁定 | 确定模型版本 | Baseline Snapshot |
| 集合建立 | 建立模型集合 | ModelSet |
| 映射解析 | 建立跨模型映射 | Mapping Set |
| 语义加载 | 加载语义环境 | Semantic Context |
| 规则收集 | 获取一致性规则 | Consistency Rules |
| 约束构造 | 构造统一约束系统 | Constraint System |
| 证明义务生成 | 生成一致性证明任务 | Proof Obligations |
| 引擎选择 | 选择适用验证引擎 | Verification Plan |
| 执行验证 | 执行证明和求解 | Verification Results |
| 冲突分析 | 分析不一致原因 | Conflict Report |
| 证据登记 | 保存验证证据 | Consistency Evidence |
| 报告生成 | 汇总验证结论 | Consistency Report |

### 10.3 前置条件

一致性验证启动前必须满足：

1. ModelSet 已创建。
2. 必要模型成员已解析。
3. 所有模型版本已锁定。
4. 基线可访问。
5. 语义环境已确定。
6. 必要映射关系已定义。
7. 一致性规则已加载。
8. 验证范围已明确。

无法满足前置条件时，应返回相应的验证准备失败结果，不得伪造一致性结论。

---

## 11. 一致性证明义务

一致性证明必须通过 MLT-FV-004 的 Proof Obligation 机制实现。

### 11.1 证明义务类型

| 类型 | 目标 |
|---|---|
| PO-STRUCTURAL | 结构合法性 |
| PO-TYPE | 类型兼容性 |
| PO-REFERENCE | 引用有效性 |
| PO-CARDINALITY | 基数约束 |
| PO-CONSTRAINT-SAT | 约束可满足性 |
| PO-SEMANTIC | 语义一致性 |
| PO-BEHAVIORAL | 行为一致性 |
| PO-TEMPORAL | 时序一致性 |
| PO-CROSS-MODEL | 跨模型一致性 |
| PO-VERSION | 版本兼容性 |
| PO-MAPPING | 映射关系正确性 |

### 11.2 证明目标示例

设业务模型：

\[
M_B
\]

领域模型：

\[
M_D
\]

API 模型：

\[
M_A
\]

数据库模型：

\[
M_{DB}
\]

定义映射：

\[
\phi_{BD}:M_B\rightarrow M_D
\]

\[
\phi_{DA}:M_D\rightarrow M_A
\]

\[
\phi_{DDB}:M_D\rightarrow M_{DB}
\]

一致性验证需要分别检查：

1. 业务概念是否正确映射为领域概念。
2. 领域属性是否正确映射为 API 属性。
3. 领域属性是否正确映射为数据库字段。
4. 数据类型和单位是否兼容。
5. 约束是否在映射过程中得到保持。
6. 身份标识是否保持一致。
7. 相关行为约束是否存在冲突。

不能仅因三个模型存在对应字段就宣称一致。

---

## 12. 验证引擎适配

一致性验证引擎必须遵循 MLT-FV-005。

### 12.1 Z3

适用场景：

- 约束可满足性。
- 整数和实数算术。
- 布尔逻辑。
- 数组约束。
- 位向量。
- 部分类型和属性约束。

适用限制：

- SAT 仅说明存在满足当前编码约束的解释。
- UNSAT 仅说明当前编码约束不可共同满足。
- 必须审查语义转换是否保持原模型语义。
- 浮点数、Decimal 和单位语义必须明确建模。

### 12.2 Alloy

适用场景：

- 关系模型一致性。
- 身份和关联约束。
- 基数约束。
- 有限范围模型分析。
- 跨模型关系结构检查。

适用限制：

有限 Scope 内未发现反例，不代表无限范围内不存在反例。

### 12.3 TLA+/TLC

适用场景：

- 状态转换一致性。
- 并发模型。
- 时序属性。
- 状态不变量。
- 行为轨迹冲突。

适用限制：

必须明确状态空间、模型配置、状态约束和公平性假设。

### 12.4 Lean 4

适用场景：

- 一致性定理证明。
- 映射关系证明。
- 语义保持证明。
- 精化关系证明。
- 可复核的证明项。

适用限制：

必须审查定理依赖、公理、信任边界和证明环境。

### 12.5 多引擎协作

允许采用：

- PARALLEL。
- SEQUENTIAL。
- PIPELINE。
- CROSS_CHECK。
- FALLBACK。

不同引擎的结果必须分别保留，不能因为多个引擎返回相似结果就忽略它们各自的语义假设和验证范围。

---

## 13. 一致性结果模型

### 13.1 领域状态

ConsistencyStatus 定义：

| 状态 | 含义 |
|---|---|
| CONSISTENT | 指定范围内所有必要一致性要求均已通过 |
| INCONSISTENT | 已确认至少存在一项一致性要求不成立 |
| PARTIALLY_CONSISTENT | 部分范围已验证且通过，但其他范围未完成或未覆盖 |
| UNKNOWN | 当前无法确定一致性 |
| NOT_CHECKED | 尚未执行一致性检查 |
| ERROR | 验证过程发生错误，无法形成有效结论 |

### 13.2 原始求解结果与领域结果分离

求解器状态：

- SAT。
- UNSAT。
- UNKNOWN。
- ERROR。

领域一致性状态：

- CONSISTENT。
- INCONSISTENT。
- PARTIALLY_CONSISTENT。
- UNKNOWN。
- NOT_CHECKED。
- ERROR。

二者不能直接等同。

例如：

| 求解结果 | 可能的领域解释 |
|---|---|
| SAT | 当前约束子集可满足 |
| UNSAT | 当前约束子集存在不可满足冲突 |
| UNKNOWN | 当前无法判断 |
| ERROR | 当前求解过程失败 |

只有在必要检查范围完整、语义转换可信、所有强制规则通过且证据有效的情况下，才能给出 CONSISTENT。

### 13.3 部分一致性

PARTIALLY_CONSISTENT 必须明确：

- 已验证模型集合。
- 已验证规则集合。
- 已验证映射集合。
- 已完成证明义务。
- 未完成证明义务。
- 未覆盖模型。
- 未覆盖元素。
- 未覆盖约束。
- 未完成的验证任务。
- 部分结论的适用范围。

不得将部分一致性报告简化为全局一致性结论。

### 13.4 结果数据结构

```text
ConsistencyResult
 ├── id
 ├── model_set_id
 ├── baseline_id
 ├── status
 ├── verified_scope
 ├── unverified_scope
 ├── rule_results[]
 ├── proof_obligations[]
 ├── solver_results[]
 ├── conflicts[]
 ├── coverage
 ├── assumptions[]
 ├── semantic_version
 ├── evidence_refs[]
 ├── created_at
 └── metadata
```

---

## 14. 一致性证据管理

### 14.1 证据要求

一致性证据必须关联：

- ModelSet。
- Model Baseline。
- Model Mapping。
- Consistency Rules。
- Semantic Environment。
- Proof Obligations。
- Verification Engine。
- Engine Version。
- Solver Configuration。
- Verification Result。
- Assumptions。
- Evidence Timestamp。

### 14.2 证据可信度

一致性证据必须区分：

1. 结构检查结果。
2. 类型检查结果。
3. 求解器结果。
4. 模型检查结果。
5. 机器检查证明。
6. 人工审查结果。

人工审查结果不能伪装成机器证明。

求解器返回 SAT/UNSAT，也不能自动等价为对原始模型语义的完整证明。

### 14.3 证据有效性

证据失效条件：

- 模型基线变化。
- 模型语义变化。
- 映射规则变化。
- 一致性规则变化。
- 关键假设变化。
- 验证器实现发生影响结果的变化。
- 证明依赖发生变化。
- 证据完整性校验失败。

失效证据不得继续支持当前版本的 CONSISTENT 结论。

---

## 15. 增量一致性检查

### 15.1 目标

避免每次模型变更都重新执行全部验证。

系统应支持基于模型变更和依赖图进行增量一致性检查。

### 15.2 变更影响范围

变更类型包括：

- 元素新增。
- 元素删除。
- 属性变更。
- 类型变更。
- 关系变更。
- 约束变更。
- 映射变更。
- 语义变更。
- 基线变更。

### 15.3 增量验证流程

```text
Model Change
     |
     v
Change Detection
     |
     v
Dependency Analysis
     |
     v
Affected Rule Discovery
     |
     v
Affected PO Discovery
     |
     v
Evidence Validity Check
     |
     v
Incremental Verification
     |
     v
Result Aggregation
     |
     v
New Consistency Baseline
```

### 15.4 增量验证约束

1. 必须记录变更前后的模型版本。
2. 必须记录影响分析依据。
3. 未受影响的证明结果可以复用，但必须验证其依赖未变化。
4. 无法确认影响范围时必须扩大验证范围。
5. 旧基线证据不得自动覆盖新基线。
6. 增量验证结果必须标记实际覆盖范围。

---

## 16. 业务模型到工程模型一致性示例

以下为设计示意，用于说明 Modlattice 的跨模型一致性机制。

### 16.1 模型集合

| 模型 | 职责 |
|---|---|
| Business Requirement Model | 描述业务需求 |
| Domain Model | 描述领域概念和业务规则 |
| API Model | 描述系统对外接口 |
| Database Model | 描述持久化结构 |
| Process Model | 描述业务流程和行为 |

### 16.2 示例业务概念

业务需求：

```text
订单必须具有唯一编号。
订单金额不得为负数。
已支付订单不能再次支付。
```

领域模型：

```text
Order
 ├── id: UUID
 ├── totalAmount: Decimal
 └── status: OrderStatus

OrderStatus
 ├── CREATED
 ├── PAID
 └── CANCELLED
```

API 模型：

```text
CreateOrderRequest
 ├── orderId: string
 └── totalAmount: number

PayOrderRequest
 └── orderId: string
```

数据库模型：

```text
orders
 ├── id: UUID PRIMARY KEY
 ├── total_amount: DECIMAL
 └── status: VARCHAR
```

流程模型：

```text
CREATED
   |
   v
PAYMENT
   |
   v
PAID
```

### 16.3 一致性规则

规则一：订单身份映射。

\[
API.orderId \leftrightarrow Domain.Order.id
\]

需要证明身份映射规则正确。

规则二：订单金额映射。

\[
API.totalAmount
\rightarrow
Domain.Order.totalAmount
\]

\[
Domain.Order.totalAmount
\rightarrow
DB.orders.total\_amount
\]

必须检查：

- 类型兼容。
- 精度兼容。
- 单位一致。
- 空值语义一致。
- 数值范围一致。

规则三：金额约束。

\[
\forall o\in Orders:
o.totalAmount\geq 0
\]

该约束必须在相关模型中保持。

规则四：支付状态。

\[
status(o)=PAID
\Rightarrow
\neg CanPay(o)
\]

该规则必须结合流程模型的状态转换语义进行验证。

### 16.4 验证结果

可能出现：

| 检查项 | 结果 |
|---|---|
| 订单身份映射 | PROVED |
| 金额类型兼容 | PROVED |
| 金额约束 | PROVED |
| 支付状态约束 | UNKNOWN |
| 数据库字段精度 | NOT_CHECKED |

最终结果不能标记为全局 CONSISTENT。

如果上述未完成项目属于必要检查范围，则应报告 PARTIALLY_CONSISTENT 或 UNKNOWN，并明确具体原因。

---

## 17. Agent 协作与权限边界

### 17.1 Agent 职责

Agent 可以：

- 发现模型。
- 推荐 ModelSet。
- 推荐跨模型映射。
- 生成一致性规则候选。
- 解释冲突。
- 推荐修复方案。
- 组织验证任务。
- 汇总验证报告。

### 17.2 Agent 禁止行为

Agent 不得：

1. 未经授权修改原始模型。
2. 将未经证明的映射标记为已证明。
3. 将 UNKNOWN 转换为 CONSISTENT。
4. 静默忽略冲突。
5. 删除失败的证明记录。
6. 隐藏未覆盖范围。
7. 修改验证结果以满足预期。
8. 将模型生成成功描述为一致性证明成功。

### 17.3 自动修复边界

自动修复必须遵循：

```text
Conflict Detection
      |
      v
Root Cause Analysis
      |
      v
Repair Proposal
      |
      v
Human / Policy Approval
      |
      v
Model Modification
      |
      v
New Baseline
      |
      v
Re-verification
```

修复后必须建立新的模型基线，并重新验证受影响的证明义务。

---

## 18. 与 Modlattice 其他模块的关系

| 模块 | 关系 |
|---|---|
| Modeling Core | 提供模型及元模型 |
| Semantic Engine | 提供形式化语义 |
| Validation Engine | 提供结构和规则验证 |
| Formal Property | 提供需要满足的形式化属性 |
| Proof Obligation | 提供证明义务 |
| Verification Orchestrator | 调度验证任务 |
| Verification Engine Adapter | 连接专业验证引擎 |
| Mapping Engine | 提供跨模型映射 |
| Prototype Engine | 消费经过验证的模型和映射 |
| Agent Runtime | 组织一致性验证工作流 |
| MCP Server | 对外暴露一致性验证能力 |

### 18.1 建议接口

| 接口 | 职责 |
|---|---|
| create_model_set | 创建模型集合 |
| get_model_set | 查询模型集合 |
| define_model_mapping | 定义模型映射 |
| validate_model_mapping | 检查映射有效性 |
| define_consistency_rule | 定义一致性规则 |
| check_consistency | 执行一致性验证 |
| analyze_conflicts | 分析模型冲突 |
| get_consistency_report | 获取一致性报告 |
| analyze_consistency_impact | 分析变更影响 |
| get_consistency_evidence | 获取一致性证据 |

### 18.2 MCP 工具边界

MCP Server 可以将上述能力暴露为工具，但 MCP 本身不承担一致性求解和证明责任。

实际证明由一致性服务及专业验证引擎完成。

---

## 19. 非目标

本规范不负责：

1. 定义完整的建模语言语法。
2. 替代 MLT-FV-002 的语义定义。
3. 替代 MLT-FV-003 的属性定义。
4. 替代 MLT-FV-004 的证明义务管理。
5. 重新实现 Z3、Alloy、TLC 或 Lean。
6. 自动决定所有模型冲突的业务优先级。
7. 自动修改模型并直接发布。
8. 证明所有未建模的现实世界事实。
9. 将有限范围验证解释为无限范围证明。
10. 保证所有跨模型转换天然保持语义。

---

## 20. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持定义 ModelSet |
| AC-002 | 支持模型版本和 Baseline 锁定 |
| AC-003 | 支持至少九种一致性分类 |
| AC-004 | 支持定义 ConsistencyRule |
| AC-005 | 支持一致性规则的类型检查 |
| AC-006 | 支持显式 ModelMapping |
| AC-007 | 支持映射方向和基数定义 |
| AC-008 | 支持映射语义关系定义 |
| AC-009 | 支持跨模型身份对齐 |
| AC-010 | 支持构造统一约束集合 |
| AC-011 | 支持约束 SAT/UNSAT/UNKNOWN 结果 |
| AC-012 | 能区分结构合法性与约束可满足性 |
| AC-013 | 能区分 SAT 与属性证明 |
| AC-014 | 支持生成一致性 Proof Obligation |
| AC-015 | 支持关联专业验证引擎 |
| AC-016 | 支持冲突分类和诊断 |
| AC-017 | 支持 Unsat Core 及来源追溯 |
| AC-018 | 支持 PARTIALLY_CONSISTENT 结果 |
| AC-019 | 支持验证范围和覆盖率报告 |
| AC-020 | 支持增量一致性检查 |
| AC-021 | 支持证据与 Baseline 绑定 |
| AC-022 | 支持模型变更后的证据失效 |
| AC-023 | 支持一致性报告生成 |
| AC-024 | Agent 不得擅自修改模型或覆盖验证结果 |

验收时必须使用具有实际冲突、类型不匹配、身份映射错误、版本漂移和部分覆盖的测试模型集进行验证。

---

## 21. 架构决策记录

### ADR-FV-038：一致性作为独立验证领域

决定：模型一致性必须作为独立验证领域管理。

理由：结构检查、属性证明和跨模型约束求解具有不同的语义与生命周期。

### ADR-FV-039：模型集合必须显式定义

决定：一致性验证必须基于明确的 ModelSet。

理由：避免隐式模型发现导致验证范围不确定。

### ADR-FV-040：跨模型映射必须显式声明

决定：禁止仅凭名称和类型相同推断语义等价。

理由：结构相似不意味着语义相同。

### ADR-FV-041：SAT 不等于属性证明

决定：必须严格区分约束可满足性与属性蕴含证明。

理由：存在满足模型不代表所有业务性质成立。

### ADR-FV-042：部分验证不得声明全局一致

决定：部分验证只能生成有明确范围的部分一致性结论。

理由：防止将未验证部分隐式视为通过。

### ADR-FV-043：一致性证据绑定 Baseline

决定：所有一致性结论必须关联模型基线及语义版本。

理由：保证结论可追溯和可复现。

### ADR-FV-044：冲突诊断与模型修复分离

决定：冲突分析不自动授予模型修改权限。

理由：模型修复属于独立的变更治理过程。

### ADR-FV-045：一致性验证采用多引擎架构

决定：根据验证问题选择专业引擎，不绑定单一求解器。

理由：不同一致性问题具有不同的逻辑表达和求解特征。

---

## 22. 本规范冻结原则

以下原则作为后续设计和实现的约束：

1. 一致性结论必须明确模型集合。
2. 一致性结论必须明确模型版本和 Baseline。
3. 一致性结论必须明确语义环境。
4. 跨模型一致性必须具有显式映射。
5. 一致性规则必须具有明确的形式化表达和验证范围。
6. SAT 不等于所有属性已被证明。
7. UNSAT 不直接确定具体错误约束。
8. 部分检查不等于全局一致。
9. 所有证明结果必须保留来源和证据。
10. 模型修复与一致性验证必须分离。

---

## 23. 后续规范

下一份规范：

**MLT-FV-007《模型精化与转换证明规范》**

英文名称：

Model Refinement and Transformation Proof Specification

重点内容：

- Model Refinement。
- Model Transformation。
- Semantic Preservation。
- Refinement Mapping。
- Transformation Correctness。
- Source-to-Target Consistency。
- Transformation Proof Obligation。
- Prototype Mapping Verification。
- 转换结果的形式化证据管理。

