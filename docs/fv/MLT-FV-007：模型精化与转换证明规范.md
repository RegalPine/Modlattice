# MLT-FV-007：模型精化与转换证明规范
**Model Refinement and Transformation Proof Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-007 |
| 规范名称 | 模型精化与转换证明规范 |
| 英文名称 | Model Refinement and Transformation Proof Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-006 |
| 后续规范 | MLT-FV-008 |
| 核心领域 | Model Refinement、Model Transformation、Semantic Preservation、Transformation Correctness |

---

## 2. 规范目标

本规范定义 Modlattice 中模型精化和模型转换的形式化语义、正确性条件、证明义务及证据管理机制。

核心目标：

1. 建立模型精化的形式化定义。
2. 建立模型转换的形式化定义。
3. 定义源模型与目标模型之间的语义关系。
4. 定义精化映射和抽象映射。
5. 建立模型转换正确性证明机制。
6. 验证转换过程中的约束保持。
7. 验证模型精化过程中的行为保持。
8. 支持多阶段模型转换链的正确性验证。
9. 支持 Prototype 模板和模型到工程项目生成过程的正确性检查。
10. 建立转换证明证据和版本追踪机制。

### 2.1 核心原则

模型转换成功，不代表模型转换正确。

目标模型结构合法，不代表源模型的语义被正确保持。

模型精化增加细节，不意味着可以任意改变源模型已经承诺的行为。

因此，Modlattice 必须区分：

- Transformation Execution：转换执行。
- Transformation Validation：转换结果验证。
- Transformation Correctness：转换正确性。
- Semantic Preservation：语义保持。
- Model Refinement：模型精化。
- Refinement Proof：精化证明。

**转换执行是工程操作；转换正确性是需要证明的形式化性质。**

---

## 3. 术语定义

| 术语 | 定义 |
|---|---|
| Source Model | 源模型 |
| Target Model | 目标模型 |
| Model Refinement | 模型精化 |
| Model Abstraction | 模型抽象 |
| Model Transformation | 模型转换 |
| Transformation Rule | 转换规则 |
| Transformation Function | 转换函数 |
| Refinement Mapping | 精化映射 |
| Abstraction Mapping | 抽象映射 |
| Semantic Preservation | 语义保持 |
| Transformation Correctness | 转换正确性 |
| Refinement Correctness | 精化正确性 |
| Commuting Diagram | 交换图 |
| Trace Refinement | 轨迹精化 |
| Transformation Contract | 转换契约 |
| Transformation Evidence | 转换证据 |

---

## 4. 模型精化与模型转换的边界

### 4.1 模型精化

模型精化是从抽象模型构造更具体模型的过程。

设：

\[
M_A
\]

为抽象模型，

\[
M_C
\]

为具体模型。

如果具体模型满足抽象模型的语义承诺，同时允许增加实现细节，则可以建立精化关系：

\[
M_C\sqsubseteq M_A
\]

这里的 \(\sqsubseteq\) 表示具体模型对抽象模型的精化关系。

精化可能增加：

- 结构细节。
- 属性约束。
- 数据类型信息。
- 状态转换细节。
- 操作契约。
- 技术实现约束。
- 环境假设。

精化不得无依据地破坏抽象模型已经承诺的必要性质。

### 4.2 模型抽象

模型抽象是将具体模型映射到更高层次的抽象模型。

设：

\[
\alpha:M_C\rightarrow M_A
\]

表示抽象映射。

抽象过程可能隐藏实现细节，但必须明确哪些信息被保留、哪些信息被舍弃。

### 4.3 模型转换

模型转换是依据明确的转换规则，将源模型转换为目标模型的过程：

\[
T:M_S\rightarrow M_T
\]

转换可以发生在：

- 相同建模语言内部。
- 不同建模语言之间。
- 不同抽象层次之间。
- 模型到代码之间。
- 模型到 Prototype 工程结构之间。

### 4.4 三者关系

| 维度 | 精化 | 抽象 | 转换 |
|---|---|---|---|
| 核心目标 | 增加具体性 | 提取共性 | 改变表示形式 |
| 输入 | 抽象模型 | 具体模型 | 源模型 |
| 输出 | 具体模型 | 抽象模型 | 目标模型 |
| 关键要求 | 保持抽象承诺 | 保持抽象语义 | 满足转换契约 |
| 证明重点 | Refinement Correctness | Abstraction Correctness | Transformation Correctness |

模型转换可能同时构成精化，也可能只是表示形式转换。

不能默认所有模型转换都是精化。

---

## 5. 统一形式化模型

### 5.1 模型语义

依据 MLT-FV-002，定义模型语义：

\[
\llbracket M\rrbracket_{\mathcal S}
\]

表示模型 M 在语义环境 \(\mathcal S\) 下的解释。

对于状态行为模型，可以进一步定义：

\[
Traces(M)
\]

表示模型允许的行为轨迹集合。

对于静态模型，可以定义：

\[
States(M)
\]

表示模型允许的状态集合。

不同模型类型必须选择适用的语义解释，不能将所有模型统一假设为状态机。

### 5.2 转换函数

定义转换：

\[
T_{\theta}:M_S\rightarrow M_T
\]

其中：

- \(M_S\)：源模型。
- \(M_T\)：目标模型。
- \(T\)：转换定义。
- \(\theta\)：转换配置和参数。

转换函数必须声明：

- 输入模型类型。
- 输出模型类型。
- 输入前置条件。
- 输出后置条件。
- 转换规则。
- 适用语义版本。
- 允许的信息损失。
- 确定性要求。
- 失败行为。

### 5.3 转换正确性

定义转换契约：

\[
TC=\langle Pre,Post,Inv,A\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| Pre | 转换前置条件 |
| Post | 转换后置条件 |
| Inv | 转换过程中必须保持的不变量 |
| A | 转换假设 |

转换正确性至少要求：

\[
Pre(M_S)\land A
\Rightarrow
Post(M_S,T(M_S))
\]

如果转换过程具有状态，则还必须验证过程不变量和终止要求。

转换函数的执行成功只能说明产生了输出，不能替代上述正确性证明。

---

## 6. Model Refinement 规范

### 6.1 精化关系

精化关系必须绑定：

- 抽象模型。
- 具体模型。
- 两者的语义环境。
- 精化映射。
- 精化约束。
- 假设集合。
- 验证范围。

定义：

\[
Refines(M_C,M_A,\rho)
\]

其中 \(\rho\) 为精化映射。

### 6.2 静态精化

对于静态约束模型，设：

\[
C_A
\]

为抽象模型约束，

\[
C_C
\]

为具体模型约束。

若：

\[
C_C\models C_A
\]

则具体模型在相关语义映射下满足抽象模型约束。

如果两者变量空间不同，必须通过显式映射建立相应的语义解释，不能直接比较表达式文本。

### 6.3 行为精化

对于行为模型，设：

\[
Traces(M_A)
\]

为抽象模型允许的轨迹，

\[
Traces(M_C)
\]

为具体模型允许的轨迹。

在适用的轨迹映射 \(\rho\) 下，具体模型的可观察行为应满足抽象模型的行为承诺。

一种常见的精化条件是：

\[
\rho(Traces(M_C))
\subseteq
Traces(M_A)
\]

该条件表达具体模型的可观察轨迹必须被抽象模型允许。

必须注意：

- 该定义适用于具有明确轨迹语义的模型。
- 内部状态可以通过映射隐藏。
- 观察事件必须有明确的定义。
- 环境假设必须一致。
- 公平性和活性要求必须单独处理。

### 6.4 精化与活性

仅验证轨迹包含关系，通常不足以证明活性。

例如，具体模型可能通过永远不执行某个操作而满足安全约束，却无法满足最终完成要求。

因此，活性精化必须单独检查：

- 进展条件。
- 公平性假设。
- 终止性。
- 最终状态可达性。
- 事件最终发生条件。

不能将安全性质通过解释为全部行为精化正确。

### 6.5 精化层次

Modlattice 支持以下精化层次：

| 层次 | 描述 |
|---|---|
| CONCEPTUAL_REFINEMENT | 概念模型精化 |
| DOMAIN_REFINEMENT | 领域模型精化 |
| LOGICAL_REFINEMENT | 逻辑模型精化 |
| INTERFACE_REFINEMENT | 接口模型精化 |
| DATA_REFINEMENT | 数据模型精化 |
| BEHAVIORAL_REFINEMENT | 行为模型精化 |
| ARCHITECTURAL_REFINEMENT | 架构模型精化 |
| IMPLEMENTATION_REFINEMENT | 实现模型精化 |

层次是模型工程的组织维度，不代表必须按照固定顺序逐层转换。

---

## 7. Refinement Mapping 规范

### 7.1 元模型

```text
RefinementMapping
 ├── mapping_id
 ├── abstract_model
 ├── concrete_model
 ├── mapping_direction
 ├── abstract_elements[]
 ├── concrete_elements[]
 ├── state_mapping
 ├── observation_mapping
 ├── invariant_mapping
 ├── behavior_mapping
 ├── assumptions[]
 ├── mapping_contract
 ├── semantic_version
 └── evidence_refs[]
```

### 7.2 映射类型

支持：

- STATE_MAPPING。
- ELEMENT_MAPPING。
- ATTRIBUTE_MAPPING。
- RELATION_MAPPING。
- OPERATION_MAPPING。
- EVENT_MAPPING。
- OBSERVATION_MAPPING。
- DATA_MAPPING。

### 7.3 映射约束

必须验证：

1. 映射源和目标均存在。
2. 映射类型合法。
3. 映射基数符合声明。
4. 映射关系符合语义规则。
5. 必要信息没有被无依据地丢弃。
6. 映射后的约束能够被正确解释。
7. 映射方向明确。
8. 映射版本可追溯。

### 7.4 映射正确性

映射必须具备明确的正确性条件。

例如：

\[
\forall x\in D_C:
P_C(x)\Rightarrow P_A(\rho(x))
\]

其中：

- \(D_C\)：具体模型的有效状态域。
- \(P_C\)：具体模型约束。
- \(P_A\)：抽象模型约束。
- \(\rho\)：精化映射。

实际证明必须根据模型语义选择适用的映射定义。

---

## 8. Model Transformation 规范

### 8.1 转换分类

| 类型 | 说明 |
|---|---|
| MODEL_TO_MODEL | 模型到模型 |
| MODEL_TO_CODE | 模型到代码 |
| MODEL_TO_SCHEMA | 模型到 Schema |
| MODEL_TO_API | 模型到 API 定义 |
| MODEL_TO_DATABASE | 模型到数据库结构 |
| MODEL_TO_PROJECT | 模型到可运行工程 |
| MODEL_NORMALIZATION | 模型规范化 |
| MODEL_RESTRUCTURING | 模型结构重组 |
| MODEL_MIGRATION | 模型迁移 |

### 8.2 Transformation 元模型

```text
ModelTransformation
 ├── transformation_id
 ├── name
 ├── description
 ├── source_language
 ├── target_language
 ├── source_semantic_version
 ├── target_semantic_version
 ├── transformation_version
 ├── rules[]
 ├── parameters[]
 ├── preconditions[]
 ├── postconditions[]
 ├── invariants[]
 ├── assumptions[]
 ├── determinism
 ├── information_loss_policy
 ├── execution_policy
 └── evidence_policy
```

### 8.3 转换规则

TransformationRule 必须具有：

- Rule ID。
- 输入模式。
- 输出模式。
- 适用条件。
- 转换表达式。
- 前置条件。
- 后置条件。
- 保持约束。
- 失败条件。
- 优先级。
- 冲突处理策略。

转换规则不得依赖未声明的隐式上下文。

### 8.4 确定性

转换必须声明确定性类型：

| 类型 | 含义 |
|---|---|
| DETERMINISTIC | 相同输入和配置产生相同结果 |
| NON_DETERMINISTIC | 允许产生多个合法结果 |
| CONTEXT_DEPENDENT | 结果依赖明确声明的外部上下文 |

对于非确定性转换，必须定义：

- 允许的结果集合。
- 结果合法性条件。
- 选择策略。
- 随机性或外部因素。
- 可复现性要求。

### 8.5 信息损失

转换必须声明信息处理方式：

- LOSSLESS。
- LOSSY.
- PARTIALLY_LOSSLESS。
- APPROXIMATE。
- UNKNOWN。

信息损失声明必须说明：

- 哪些元素被保留。
- 哪些元素被删除。
- 哪些属性被降级。
- 哪些约束被近似。
- 哪些语义无法表达。
- 哪些信息可以恢复。

LOSSLESS 不能仅根据输出文件结构判断，必须依据语义保持条件判断。

---

## 9. Semantic Preservation 语义保持

### 9.1 基本定义

设源模型和目标模型的语义分别为：

\[
\llbracket M_S\rrbracket_{\mathcal S_S}
\]

\[
\llbracket M_T\rrbracket_{\mathcal S_T}
\]

转换正确性必须通过语义关系连接两者。

定义语义对应关系：

\[
R_{ST}
\]

用于描述源模型与目标模型解释之间的关系。

### 9.2 语义保持条件

根据转换目标，支持以下语义保持类型：

| 类型 | 说明 |
|---|---|
| EXACT_PRESERVATION | 精确保留语义 |
| REFINEMENT_PRESERVATION | 满足精化关系 |
| PROPERTY_PRESERVATION | 保留指定属性 |
| BEHAVIOR_PRESERVATION | 保留可观察行为 |
| STRUCTURAL_PRESERVATION | 保留指定结构关系 |
| APPROXIMATE_PRESERVATION | 在明确误差范围内近似保持 |
| NO_PRESERVATION_CLAIM | 不声明语义保持 |

必须明确选择一种或多种语义保持目标。

### 9.3 精确保留

对于语义相同且存在双向解释关系的转换，可以要求：

\[
\llbracket M_S\rrbracket
\cong
\llbracket M_T\rrbracket
\]

其中 \(\cong\) 必须由对应语义域定义。

不能在不同语义域中未经定义就直接使用相等关系。

### 9.4 属性保持

若只要求保持指定属性集合：

\[
P=\{p_1,p_2,\ldots,p_n\}
\]

则必须逐项证明：

\[
\forall p_i\in P:
M_S\models p_i
\Rightarrow
M_T\models p_i
\]

如果目标模型还需要保持属性的否定、双向等价或其他关系，必须明确声明对应的证明目标。

### 9.5 近似保持

近似转换必须定义：

- 误差度量。
- 误差边界。
- 适用域。
- 允许偏差。
- 误差传播规则。
- 误差证据。

不能使用“基本一致”“大致保持”等不可验收表述替代形式化条件。

---

## 10. Transformation Correctness Proof

### 10.1 证明目标

转换正确性至少包含：

1. 输入有效性。
2. 转换规则合法性。
3. 转换执行符合规则。
4. 输出结构合法性。
5. 输出语义符合目标定义。
6. 约束保持。
7. 必要行为保持。
8. 信息损失符合声明。
9. 转换过程满足安全约束。
10. 证据与转换版本绑定。

### 10.2 Hoare 风格转换契约

定义：

\[
\{Pre\}\ T\ \{Post\}
\]

表示当转换前置条件成立时，转换执行完成后应满足后置条件。

对于转换过程中的不变量：

\[
Inv(M_i)
\]

要求在所有适用的中间状态中保持。

必须区分：

- 部分正确性：如果转换终止，则输出满足后置条件。
- 完全正确性：转换终止，且输出满足后置条件。

### 10.3 转换正确性分解

一个转换可以分解为：

\[
T=T_n\circ T_{n-1}\circ\cdots\circ T_1
\]

对于每个阶段：

\[
T_i:M_i\rightarrow M_{i+1}
\]

必须分别定义其转换契约。

只有在阶段间契约正确衔接的情况下，才能组合得到整体转换结论。

### 10.4 交换图

对于源模型、目标模型及其语义解释，可以使用交换图描述语义保持：

```text
Source Model  --------T--------> Target Model
     |                                |
     | Interpret                      | Interpret
     v                                v
Source Semantics ---R------------> Target Semantics
```

交换图成立的含义是：

先进行模型转换再解释目标模型，与先解释源模型再通过语义关系映射，在指定意义下保持一致。

具体交换条件必须根据语义域和映射类型给出，不能仅凭图形结构认定证明成立。

---

## 11. Proof Obligation 生成规范

本规范依赖 MLT-FV-004。

### 11.1 证明义务分类

| 类型 | 证明目标 |
|---|---|
| PO-TRANSFORM-PRE | 转换前置条件 |
| PO-TRANSFORM-POST | 转换后置条件 |
| PO-TRANSFORM-INV | 转换过程不变量 |
| PO-TRANSFORM-TERMINATION | 转换终止性 |
| PO-TRANSFORM-TYPE | 类型保持 |
| PO-TRANSFORM-STRUCTURE | 结构保持 |
| PO-TRANSFORM-CONSTRAINT | 约束保持 |
| PO-TRANSFORM-SEMANTIC | 语义保持 |
| PO-REFINEMENT | 精化关系 |
| PO-REFINEMENT-MAPPING | 精化映射正确性 |
| PO-TRACE-REFINEMENT | 轨迹精化 |
| PO-INFORMATION-LOSS | 信息损失符合声明 |
| PO-COMPOSITION | 多阶段转换组合正确性 |

### 11.2 证明义务依赖

转换证明义务必须记录：

- 源模型版本。
- 目标模型版本。
- 转换规则版本。
- 转换配置。
- 语义环境。
- 假设集合。
- 前置条件。
- 后置条件。
- 相关映射。
- 证明依赖。

如果转换规则发生变化，依赖于旧规则的证明结果必须重新评估。

### 11.3 证明结果

证明结果必须区分：

- PROVED。
- DISPROVED。
- UNKNOWN。
- UNSUPPORTED。
- INVALIDATED。
- ERROR。

这些状态必须遵循 MLT-FV-003 和 MLT-FV-004 的统一状态定义。

---

## 12. 多阶段转换链验证

### 12.1 转换链模型

定义转换链：

\[
TC=\langle M_0,T_1,M_1,T_2,\ldots,T_n,M_n\rangle
\]

其中：

\[
M_{i+1}=T_i(M_i)
\]

### 12.2 组合正确性

若每个转换阶段都满足适用的转换契约，并且阶段间语义关系可以正确组合，则可以建立整体转换链的正确性结论。

但不能简单认为：

\[
Correct(T_1)\land Correct(T_2)
\Rightarrow Correct(T_2\circ T_1)
\]

必须检查：

- 第一阶段后置条件是否满足第二阶段前置条件。
- 中间语义映射是否兼容。
- 假设是否一致。
- 误差是否累积。
- 信息损失是否可接受。
- 转换顺序是否影响语义。

### 12.3 组合证明

每个阶段必须提供：

- 阶段输入基线。
- 阶段输出基线。
- 转换契约。
- 阶段证明证据。
- 下一阶段依赖条件。

整体转换链必须建立组合证明记录。

---

## 13. Prototype 模板与工程生成验证

### 13.1 核心场景

Modlattice 的核心工作流之一是：

```text
Requirements
     |
     v
AI Agent Understanding
     |
     v
Standardized Model
     |
     v
Formal Verification
     |
     v
Prototype Template
     |
     v
Project Generation
     |
     v
Build / Test / Runtime Validation
```

本规范重点负责模型向 Prototype 模板以及工程结构转换过程的正确性。

### 13.2 模板映射

Prototype Mapping 必须明确：

- 源模型元素。
- 目标模板组件。
- 目标文件或模块。
- 参数映射。
- 类型映射。
- 约束映射。
- 生成规则。
- 版本依赖。
- 语义保持声明。

### 13.3 工程生成验证层次

| 层次 | 检查内容 |
|---|---|
| G0 | 生成规则和模板结构检查 |
| G1 | 目标文件和项目结构检查 |
| G2 | 类型及接口一致性 |
| G3 | 业务约束和模型映射保持 |
| G4 | 构建与静态工程验证 |
| G5 | 测试和运行时行为验证 |

这些层次是工程验证能力分级，不代表所有层次都属于形式化证明。

尤其需要区分：

- 构建成功不等于业务正确。
- 测试通过不等于完整形式化证明。
- 模板映射成功不等于语义保持。
- 生成项目可运行不等于满足所有需求。

### 13.4 生成结果追踪

必须能够从目标工程追溯到：

- 源模型元素。
- 转换规则。
- Prototype 模板。
- 模板版本。
- 转换参数。
- 证明义务。
- 验证证据。
- 生成基线。

---

## 14. 验证引擎适配

### 14.1 Z3

适用：

- 转换前后约束等价性或蕴含关系。
- 类型约束。
- 算术约束。
- 数据映射约束。
- 信息损失边界。

### 14.2 Alloy

适用：

- 结构转换。
- 关系映射。
- 基数保持。
- 模型结构精化。
- 有限范围的映射正确性分析。

### 14.3 TLA+/TLC

适用：

- 状态机精化。
- 行为轨迹映射。
- 并发模型转换。
- 状态不变量保持。
- 时序性质验证。

### 14.4 Lean 4

适用：

- 精化关系定理。
- 转换正确性定理。
- 语义保持证明。
- 映射组合正确性。
- 形式化证明项检查。

### 14.5 引擎选择原则

引擎选择必须基于：

- 模型语义类型。
- 证明目标。
- 表达能力。
- 语义转换可信程度。
- 求解范围。
- 证据要求。

不能为了支持某个引擎而改变原模型的真实语义。

---

## 15. Transformation Evidence 证据管理

### 15.1 证据结构

```text
TransformationEvidence
 ├── evidence_id
 ├── source_model_id
 ├── source_baseline
 ├── target_model_id
 ├── target_baseline
 ├── transformation_id
 ├── transformation_version
 ├── transformation_config
 ├── refinement_mapping
 ├── semantic_environment
 ├── proof_obligations[]
 ├── verification_results[]
 ├── assumptions[]
 ├── information_loss_report
 ├── engine_versions[]
 ├── artifact_hashes[]
 ├── status
 └── created_at
```

### 15.2 证据有效性

以下变化可能使证据失效：

- 源模型变化。
- 目标模型变化。
- 转换规则变化。
- 模板变化。
- 语义版本变化。
- 精化映射变化。
- 假设变化。
- 验证器版本变化且影响证明结果。
- 证明依赖变化。

### 15.3 证据复用

只有在以下条件满足时，才能复用已有证明：

1. 相关输入基线未发生变化。
2. 转换规则及其依赖未发生影响结果的变化。
3. 语义环境保持兼容。
4. 证明义务未发生变化。
5. 证据完整性验证通过。

---

## 16. 安全与治理

转换引擎和代码生成工具可能执行外部程序或产生可执行文件，因此必须满足：

1. 转换规则来源可信。
2. 转换模板具有版本和完整性校验。
3. 不允许未经授权加载任意转换插件。
4. 转换执行环境必须隔离。
5. 外部命令必须遵循权限策略。
6. 模型内容不得直接作为可执行命令。
7. 生成文件必须具有来源记录。
8. 转换失败不得破坏源模型。
9. 目标工程覆盖操作必须获得授权。
10. 转换证据不得由待验证的转换程序单方面伪造。

对于高可信等级的证明，应尽可能采用独立检查机制。

---

## 17. 与 Modlattice 其他模块的关系

| 模块 | 关系 |
|---|---|
| Modeling Core | 提供源模型和目标模型 |
| Semantic Engine | 提供模型语义 |
| Formal Property | 定义精化及转换性质 |
| Proof Obligation | 管理转换证明义务 |
| Verification Orchestrator | 调度证明任务 |
| Verification Engine Adapter | 连接专业验证引擎 |
| Model Mapping Engine | 提供跨模型映射 |
| Prototype Engine | 提供工程模板和转换规则 |
| Project Generator | 执行工程生成 |
| Agent Runtime | 组织转换和验证工作流 |
| MCP Server | 对外暴露转换验证能力 |

### 17.1 建议接口

| 接口 | 职责 |
|---|---|
| define_transformation | 定义模型转换 |
| validate_transformation | 验证转换规则 |
| execute_transformation | 执行模型转换 |
| define_refinement_mapping | 定义精化映射 |
| verify_refinement | 验证模型精化 |
| verify_semantic_preservation | 验证语义保持 |
| verify_transformation_correctness | 验证转换正确性 |
| analyze_information_loss | 分析转换信息损失 |
| verify_transformation_chain | 验证多阶段转换链 |
| get_transformation_evidence | 获取转换证据 |
| analyze_transformation_impact | 分析转换变更影响 |

执行转换和验证转换必须是不同的操作能力，不能将 `execute_transformation` 的成功返回视为正确性证明。

---

## 18. 非目标

本规范不负责：

1. 定义所有建模语言的转换语法。
2. 实现具体模型转换引擎。
3. 定义所有 Prototype 模板。
4. 自动决定抽象模型的业务正确性。
5. 保证所有转换均可实现精确保留。
6. 将生成代码等同于形式化证明。
7. 将测试通过等同于完整行为精化证明。
8. 替代 MLT-FV-006 的跨模型一致性验证。
9. 替代具体编程语言的编译器和运行时验证。
10. 将转换过程中的所有信息损失视为错误。

---

## 19. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持定义源模型和目标模型 |
| AC-002 | 支持模型精化关系 |
| AC-003 | 支持模型抽象关系 |
| AC-004 | 支持定义 Refinement Mapping |
| AC-005 | 支持定义 Model Transformation |
| AC-006 | 支持转换前置条件和后置条件 |
| AC-007 | 支持转换过程不变量 |
| AC-008 | 支持转换确定性声明 |
| AC-009 | 支持转换信息损失声明 |
| AC-010 | 支持结构保持验证 |
| AC-011 | 支持类型保持验证 |
| AC-012 | 支持约束保持验证 |
| AC-013 | 支持语义保持验证 |
| AC-014 | 支持行为精化验证 |
| AC-015 | 支持轨迹精化证明 |
| AC-016 | 支持转换 Proof Obligation 生成 |
| AC-017 | 支持多阶段转换链验证 |
| AC-018 | 支持转换证明证据管理 |
| AC-019 | 支持证据与源模型、目标模型基线绑定 |
| AC-020 | 支持 Prototype Mapping 验证 |
| AC-021 | 支持工程生成结果追溯 |
| AC-022 | 能区分转换执行成功与转换正确性 |
| AC-023 | 能区分构建成功、测试通过和形式化证明 |
| AC-024 | 支持转换规则变更后的证据失效分析 |
| AC-025 | 支持转换执行和证明验证的权限隔离 |

验收测试至少应包含：

- 保持语义的正确转换。
- 破坏约束的错误转换。
- 类型不兼容转换。
- 信息损失超出声明的转换。
- 行为精化失败。
- 多阶段转换契约不兼容。
- Prototype 模板版本变化。
- 证明证据失效。
- 非确定性转换。
- 转换成功但语义错误的场景。

---

## 20. 架构决策记录

### ADR-FV-046：精化与转换分离

决定：模型精化与一般模型转换必须作为不同的语义概念管理。

理由：转换不一定具有精化含义，精化必须满足额外的语义约束。

### ADR-FV-047：转换执行与正确性验证分离

决定：转换执行成功不得直接产生正确性证明结论。

理由：程序能够执行并不代表其结果符合转换契约。

### ADR-FV-048：精化必须具有显式映射

决定：所有精化证明必须声明 Refinement Mapping。

理由：不同抽象层次不能仅依据结构相似性进行比较。

### ADR-FV-049：语义保持目标必须明确

决定：转换必须声明精确保留、精化保持、属性保持或近似保持等目标。

理由：避免用模糊的“保持一致”替代可验证条件。

### ADR-FV-050：多阶段转换采用契约组合

决定：转换链必须通过阶段契约和语义映射组合建立正确性结论。

理由：单个阶段正确不自动保证整体转换链正确。

### ADR-FV-051：Prototype 工程生成纳入转换验证

决定：模型到 Prototype 工程的生成过程必须支持转换规则验证和来源追踪。

理由：工程生成是 Modlattice 核心价值链的重要组成部分。

### ADR-FV-052：证明证据与转换版本绑定

决定：转换证明必须绑定源模型、目标模型、转换规则和语义版本。

理由：保证证明结论可复现。

### ADR-FV-053：信息损失必须显式声明

决定：转换必须声明信息损失类型及适用范围。

理由：不同建模语言和工程目标之间不一定存在完全等价的表达能力。

---

## 21. 本规范冻结原则

1. 模型精化与模型转换必须分开定义。
2. 转换执行成功不代表转换正确。
3. 精化必须具有明确的抽象模型、具体模型和映射关系。
4. 转换必须定义前置条件和后置条件。
5. 语义保持必须有明确的证明目标。
6. 约束保持和行为保持必须分别验证。
7. 多阶段转换必须具备可组合的阶段契约。
8. 信息损失必须明确声明。
9. Prototype 模板转换必须支持来源追踪。
10. 证明证据必须绑定具体模型和转换基线。

---

## 22. 后续规范

下一份规范：

**MLT-FV-008《模型行为与时序性质验证规范》**

英文名称：

Model Behavioral and Temporal Property Verification Specification

重点内容：

- Behavioral Model。
- State Transition System。
- Execution Trace。
- Safety Property。
- Liveness Property。
- Temporal Logic。
- State Space Exploration。
- Deadlock Detection。
- Fairness。
- Concurrent Model Verification。
- TLA+/TLC 集成。
- 行为验证证据管理。

