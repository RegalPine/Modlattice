# MLT-FV-002：形式化语义规范

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-002 |
| 规范名称 | 形式化语义规范 |
| 英文名称 | Formal Semantics Specification |
| 所属系列 | MLT-FV |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-001 |
| 后续规范 | MLT-FV-003 |
| 适用产品 | Modlattice |
| 文档类型 | Technical Specification |

---

## 1. 概述

### 1.1 建设背景

MLT-FV-001 确立了 Modlattice 形式化验证总体架构。

形式化验证体系的核心前提是：模型必须具有明确、可计算、可解释的语义。

传统模型通常通过 Schema 描述结构，通过自然语言解释业务含义。

例如：

```yaml
entity:
  name: Order
  attributes:
    - name: status
      type: OrderStatus
```

上述定义能够描述实体和属性结构，但无法完整回答：

- Order 的业务含义是什么？
- OrderStatus 的合法取值是什么？
- 不同状态之间允许哪些转换？
- 哪些状态组合是不合法的？
- 状态转换必须满足什么条件？
- 如何证明某项业务不变量始终成立？

因此，Modlattice 需要建立统一的 Formal Semantics，使模型能够从结构描述升级为具有严格语义的形式化模型。

### 1.2 建设目标

本规范定义：

1. 形式化语义的基本概念。
2. 模型语义元模型。
3. 类型系统。
4. 值与表达式语义。
5. 实体与关系语义。
6. 约束语义。
7. 行为与状态语义。
8. 操作语义。
9. 模型解释与语义映射机制。
10. 语义一致性要求。
11. 语义版本管理。
12. 与验证引擎的映射规则。

### 1.3 核心定义

Formal Semantics 是对模型元素、模型关系、模型行为及模型约束进行数学化定义的机制。

它回答：

**一个模型元素在逻辑上代表什么，以及它在什么条件下成立。**

形式化语义不是模型的自然语言说明，也不是 JSON Schema 的另一种表达形式。

---

## 2. 基本设计原则

### 2.1 语义独立性

模型语义不能依赖某一种验证引擎。

Modlattice 必须拥有自己的中立语义定义。

Z3、Alloy、TLA+、Lean 只是语义的不同目标表示或验证执行工具。

### 2.2 语义明确性

每种模型元素必须具有明确的语义定义。

不允许同一个模型元素在不同验证引擎中具有未经声明的不同含义。

### 2.3 类型安全

所有表达式必须具有明确类型。

不允许未定义变量、非法类型转换和不合法操作参与正式证明。

### 2.4 可组合性

模型语义必须支持：

- 元素组合。
- 关系组合。
- 表达式组合。
- 约束组合。
- 状态组合。
- 行为组合。

### 2.5 可计算性

进入自动验证流程的语义必须能够转换为机器可处理的表达形式。

无法自动化处理的语义必须明确标记为人工验证或不支持自动证明。

### 2.6 开放性

语义体系必须支持未来扩展新的建模语言和领域模型。

扩展不得破坏已有语义的稳定性。

---

## 3. 形式化语义总体模型

### 3.1 核心语义结构

一个标准化模型的形式化语义定义为：

\[
\mathcal{S}(M)=
\langle
D,T,V,E,R,C,B,O
\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| D | Domain：模型所属领域 |
| T | Types：类型系统 |
| V | Values：值域 |
| E | Expressions：表达式系统 |
| R | Relations：关系系统 |
| C | Constraints：约束系统 |
| B | Behaviors：行为系统 |
| O | Operations：操作系统 |

该结构描述模型的形式化解释基础。

### 3.2 语义架构

```mermaid
flowchart TB
    MODEL["Standardized Model"]

    subgraph SEM["Formal Semantics"]
        DOMAIN["Domain Semantics"]
        TYPE["Type System"]
        VALUE["Value Semantics"]
        EXPR["Expression Semantics"]
        REL["Relation Semantics"]
        CONSTRAINT["Constraint Semantics"]
        BEHAVIOR["Behavior Semantics"]
        OPERATION["Operation Semantics"]
    end

    MODEL --> DOMAIN
    MODEL --> TYPE
    MODEL --> VALUE
    MODEL --> EXPR
    MODEL --> REL
    MODEL --> CONSTRAINT
    MODEL --> BEHAVIOR
    MODEL --> OPERATION

    DOMAIN --> INTERPRETER["Semantic Interpreter"]
    TYPE --> INTERPRETER
    VALUE --> INTERPRETER
    EXPR --> INTERPRETER
    REL --> INTERPRETER
    CONSTRAINT --> INTERPRETER
    BEHAVIOR --> INTERPRETER
    OPERATION --> INTERPRETER

    INTERPRETER --> SMT["SMT Representation"]
    INTERPRETER --> ALLOY["Alloy Representation"]
    INTERPRETER --> TLA["TLA+ Representation"]
    INTERPRETER --> LEAN["Lean Representation"]
```

### 3.3 语义定义与模型定义分离

标准化模型描述模型实例。

形式化语义定义模型元素的解释规则。

两者必须保持独立。

例如：

```yaml
model:
  entity: Order
  attribute:
    name: amount
    type: Decimal
```

其语义定义可能包括：

```yaml
semantic_definition:
  type: Decimal
  domain: finite_or_unbounded_decimal
  constraints:
    - amount >= 0
```

以上是示意性表达，正式实现必须使用统一的语义表达式体系，而不是允许任意自然语言字符串充当证明条件。

---

## 4. 语义元模型

### 4.1 Formal Model

Formal Model 表示具有完整形式化语义的标准化模型。

核心属性：

| 属性 | 说明 |
|---|---|
| model_id | 模型标识 |
| model_version | 模型版本 |
| semantic_version | 语义版本 |
| domain | 所属领域 |
| type_definitions | 类型定义 |
| value_definitions | 值域定义 |
| expressions | 表达式 |
| relations | 关系 |
| constraints | 约束 |
| behaviors | 行为 |
| operations | 操作 |

### 4.2 Semantic Definition

Semantic Definition 定义模型元素的解释规则。

核心属性：

- semantic_id。
- element_reference。
- semantic_kind。
- formal_expression。
- type_reference。
- assumptions。
- dependencies。

### 4.3 Semantic Context

Semantic Context 表示形式化语义解释时使用的上下文。

包括：

- 类型环境。
- 变量环境。
- 常量环境。
- 模型环境。
- 假设环境。
- 约束环境。

### 4.4 Semantic Environment

定义：

\[
\Gamma
\]

表示类型和变量上下文。

例如：

\[
\Gamma=
\{
order:Order,
amount:Decimal,
status:OrderStatus
\}
\]

表达式的合法性必须在明确的语义环境下判断。

---

## 5. 类型系统

### 5.1 类型系统目标

类型系统用于定义模型中所有值的合法范围，以及表达式之间允许的操作。

Modlattice 必须建立统一类型体系。

### 5.2 基础类型

| 类型 | 含义 |
|---|---|
| Boolean | 布尔类型 |
| Integer | 整数 |
| Decimal | 十进制定点或精确数值 |
| String | 字符串 |
| Date | 日期 |
| Time | 时间 |
| DateTime | 日期时间 |
| Duration | 时间间隔 |
| UUID | 唯一标识 |
| Binary | 二进制数据 |
| Unit | 单位类型 |

类型定义必须明确精度、范围、空值语义和运算规则。

例如，Decimal 不得在不同引擎中未经声明地从精确十进制转换为近似浮点数。

### 5.3 复合类型

支持：

- Record。
- Tuple。
- Enumeration。
- Set。
- List。
- Map。
- Option。
- Union。
- Reference。

### 5.4 枚举类型

定义：

\[
OrderStatus=
\{Created,Paid,Shipped,Cancelled\}
\]

枚举值集合必须封闭，除非显式声明为开放枚举。

### 5.5 可空类型

定义：

\[
Option(T)=Some(T)\cup\{None\}
\]

空值必须具有明确语义。

不能将 NULL、None、未定义属性和空字符串视为同一个值。

### 5.6 类型判断

使用类型判断形式：

\[
\Gamma\vdash e:T
\]

表示在环境 \(\Gamma\) 下，表达式 \(e\) 具有类型 \(T\)。

例如：

\[
\Gamma\vdash amount\geq 0:Boolean
\]

所有进入正式验证的表达式必须通过类型检查。

### 5.7 子类型

支持显式子类型关系：

\[
T_1 <: T_2
\]

表示 \(T_1\) 是 \(T_2\) 的子类型。

子类型关系必须满足声明的语义规则，不能仅根据名称或字段相似性推断。

---

## 6. 值域与表达式语义

### 6.1 值域

每种类型具有明确值域：

\[
Values(T)
\]

例如：

\[
Values(Boolean)=\{true,false\}
\]

\[
Values(OrderStatus)=
\{Created,Paid,Shipped,Cancelled\}
\]

### 6.2 表达式系统

Modlattice 必须提供受控表达式语言。

初始支持：

- Literal。
- Variable。
- Arithmetic。
- Comparison。
- Logical。
- Conditional。
- Set Operations。
- Quantifiers。
- Property Access。
- Function Application。

### 6.3 逻辑表达式

支持：

\[
\neg P
\]

\[
P\land Q
\]

\[
P\lor Q
\]

\[
P\Rightarrow Q
\]

\[
P\Leftrightarrow Q
\]

### 6.4 量词表达式

全称量词：

\[
\forall x\in D:P(x)
\]

存在量词：

\[
\exists x\in D:P(x)
\]

### 6.5 表达式求值

定义：

\[
\llbracket e\rrbracket_{\rho}
\]

表示表达式 \(e\) 在环境 \(\rho\) 下的求值结果。

例如：

\[
\llbracket amount\geq 0\rrbracket_{\rho}
\]

当环境中的 amount 为 100 时，结果为 true。

### 6.6 表达式安全

表达式系统必须：

1. 禁止未声明变量。
2. 禁止非法类型转换。
3. 禁止未定义函数。
4. 明确除零行为。
5. 明确溢出行为。
6. 明确空值传播规则。
7. 明确数值精度。
8. 禁止未受控外部副作用。

---

## 7. 实体与关系语义

### 7.1 实体语义

Entity 表示具有独立身份的领域对象。

定义：

\[
Entity(E)
\]

实体必须具备明确的身份语义。

两个实体即使属性相同，也不必然是同一个实体。

### 7.2 属性语义

实体属性定义为：

\[
Attribute(E,a,T)
\]

表示实体 E 具有类型为 T 的属性 a。

### 7.3 标识语义

实体标识必须满足唯一性约束：

\[
\forall x,y\in E:
id(x)=id(y)\Rightarrow x=y
\]

该性质需要明确适用的实体集合与标识作用域。

### 7.4 关系语义

支持：

- One-to-One。
- One-to-Many。
- Many-to-Many。
- Composition。
- Aggregation。
- Inheritance。
- Dependency。
- Association。

每种关系必须具有明确的基数、方向、生命周期和约束语义。

### 7.5 基数约束

例如：

\[
Order.customerCount=1
\]

表示每个订单必须关联一个客户。

对于多值关系：

\[
1\leq |Order.items|\leq N
\]

表示订单至少有一个明细，且最多 N 个明细。

### 7.6 关系一致性

所有关系必须满足：

- 目标类型正确。
- 关系引用有效。
- 基数约束成立。
- 生命周期规则明确。
- 双向关系保持一致。

---

## 8. 约束语义

### 8.1 约束定义

约束是对模型合法状态或合法行为的逻辑限制。

定义：

\[
Constraint(C)
\]

一个模型状态 \(s\) 合法，当且仅当其满足所有适用约束：

\[
Valid(s)\Leftrightarrow
\bigwedge_{c\in C}c(s)
\]

### 8.2 约束类型

| 类型 | 含义 |
|---|---|
| Type Constraint | 类型约束 |
| Cardinality Constraint | 基数约束 |
| Uniqueness Constraint | 唯一性约束 |
| Domain Constraint | 值域约束 |
| Referential Constraint | 引用约束 |
| Business Constraint | 业务约束 |
| Temporal Constraint | 时间约束 |
| Security Constraint | 安全约束 |

### 8.3 约束组合

支持：

- AND。
- OR。
- NOT。
- IMPLIES。
- IFF。

### 8.4 约束可满足性

约束集合：

\[
C=\{c_1,c_2,\ldots,c_n\}
\]

若存在状态 \(s\)，使得：

\[
\bigwedge_{i=1}^{n}c_i(s)=true
\]

则约束集合可满足。

若不存在这样的状态，则约束集合不可满足。

### 8.5 约束一致性

系统必须区分：

- 约束可满足性。
- 约束逻辑蕴含。
- 约束等价性。
- 约束冲突。
- 约束冗余。

不能将这些概念统一为一个简单的 Validation PASS。

---

## 9. 行为与状态语义

### 9.1 行为模型

行为模型描述系统在不同状态下允许执行的动作。

定义：

\[
B=\langle S,A,T\rangle
\]

其中：

- S：状态集合。
- A：动作集合。
- T：状态转换关系。

### 9.2 状态定义

例如：

\[
S_{Order}=
\{Created,Paid,Shipped,Cancelled\}
\]

### 9.3 状态转换

定义转换关系：

\[
T\subseteq S\times A\times S
\]

例如：

\[
(Created,pay,Paid)
\]

\[
(Paid,ship,Shipped)
\]

### 9.4 合法转换

状态转换必须满足：

1. 起始状态合法。
2. 目标状态合法。
3. 转换条件成立。
4. 相关业务约束成立。

### 9.5 状态不变量

定义：

\[
Invariant(s)
\]

表示状态 s 必须满足的不变量。

例如：

\[
Shipped(o)\Rightarrow Paid(o)
\]

### 9.6 转换保持性

对于每一个合法状态转换：

\[
Invariant(s)\land T(s,s')
\Rightarrow Invariant(s')
\]

这是后续证明体系中最重要的证明目标之一。

### 9.7 时序语义

对于具有时间和执行顺序要求的行为模型，必须支持时序语义。

初始规划支持：

- Always。
- Eventually。
- Next。
- Until。
- Eventually Always。

具体语义及其与 TLA+ 等目标语言的映射将在后续规范中进一步定义。

---

## 10. 操作语义

### 10.1 操作定义

操作表示模型中可执行的行为单元。

定义：

\[
Operation=
\langle Pre,Body,Post\rangle
\]

其中：

- Pre：前置条件。
- Body：操作行为。
- Post：后置条件。

### 10.2 Hoare Triple

采用 Hoare Logic 表达操作正确性：

\[
\{P\}\ C\ \{Q\}
\]

表示：

如果操作执行前满足 P，操作正常终止后满足 Q。

### 10.3 示例

订单支付操作：

前置条件：

\[
status=Created
\]

\[
amount>0
\]

操作：

\[
pay(order)
\]

后置条件：

\[
status'=Paid
\]

\[
paidAmount'=amount
\]

对应形式化表达：

\[
\{status=Created\land amount>0\}
\ pay(order)\
\{status'=Paid\land paidAmount'=amount\}
\]

### 10.4 操作安全

操作语义必须明确：

- 前置条件。
- 后置条件。
- 副作用。
- 状态变化。
- 异常行为。
- 终止行为。
- 并发行为。

不能将仅有输入输出声明的普通 API 定义自动视为完整操作语义。

---

## 11. 语义解释与求值机制

### 11.1 Semantic Interpreter

Modlattice 必须建立统一语义解释机制。

其核心职责：

1. 解析形式化语义。
2. 构建类型环境。
3. 检查表达式类型。
4. 解释模型关系。
5. 求值约束表达式。
6. 构建状态转换关系。
7. 生成中间语义表示。

### 11.2 语义解释过程

```mermaid
flowchart TD
    A["Standardized Model"] --> B["Semantic Parsing"]
    B --> C["Build Semantic Environment"]
    C --> D["Type Checking"]
    D --> E{"Semantic Valid?"}
    E -->|No| F["Semantic Error"]
    E -->|Yes| G["Build Intermediate Representation"]
    G --> H["Semantic Evaluation"]
    H --> I["Formal Property Analysis"]
    I --> J["Verification Backend"]
```

### 11.3 中间表示

定义统一的 Formal Semantic IR。

IR 必须：

- 与具体验证引擎解耦。
- 保持类型信息。
- 保持关系信息。
- 保持约束结构。
- 保持行为语义。
- 支持来源追踪。
- 支持语义版本管理。

### 11.4 IR 转换

不同验证引擎通过独立后端将 IR 转换为目标语言。

例如：

```text
Formal Semantic IR
    ├── Z3 Backend
    ├── Alloy Backend
    ├── TLA+ Backend
    └── Lean Backend
```

转换必须声明支持范围。

不支持的语义不得静默丢弃。

---

## 12. 语义一致性与完整性

### 12.1 类型一致性

所有模型元素必须符合其类型定义。

### 12.2 关系一致性

所有模型关系必须满足目标类型、基数和引用约束。

### 12.3 表达式一致性

所有表达式必须在其语义环境下具有合法类型。

### 12.4 约束一致性

约束之间必须能够进行可满足性分析。

### 12.5 行为一致性

状态转换必须符合状态空间和行为约束。

### 12.6 语义完整性

对于需要进行形式化验证的模型，必须明确标记：

- 已定义语义。
- 未定义语义。
- 近似语义。
- 有界语义。
- 不支持自动验证的语义。

不允许将不完整语义包装成完整证明能力。

---

## 13. 语义映射规范

### 13.1 映射目标

形式化语义必须能够映射到不同验证引擎。

### 13.2 映射原则

1. 保持语义含义。
2. 保持类型约束。
3. 保持逻辑运算语义。
4. 保持状态转换语义。
5. 显式处理不支持的特性。
6. 记录映射版本。
7. 支持来源追踪。

### 13.3 语义映射分类

| 映射类型 | 目标 |
|---|---|
| Type Mapping | 类型映射 |
| Expression Mapping | 表达式映射 |
| Relation Mapping | 关系映射 |
| Constraint Mapping | 约束映射 |
| Behavior Mapping | 行为映射 |
| Operation Mapping | 操作映射 |

### 13.4 语义保持

设：

- \(M\)：Modlattice 模型。
- \(IR\)：形式化中间表示。
- \(T\)：语义转换。
- \(\llbracket M\rrbracket\)：模型语义。

对于要求完整语义保持的转换，应满足：

\[
\llbracket M\rrbracket
\cong
\llbracket T(M)\rrbracket
\]

如果只能保证部分性质，则必须明确声明性质集合：

\[
P(T(M))=P(M)
\]

不得将仅保持部分性质的映射声明为完整语义等价。

---

## 14. 语义版本管理

### 14.1 版本独立性

模型版本与语义版本必须分开管理。

例如：

```yaml
model_version: 1.2.0
semantic_version: 1.0.0
```

### 14.2 语义兼容性

语义变更分为：

- 向后兼容的语义扩展。
- 语义解释调整。
- 语义行为变更。
- 不兼容语义变更。

### 14.3 语义变更影响

当语义定义变化时，系统必须识别：

1. 受影响模型。
2. 受影响属性。
3. 受影响证明义务。
4. 受影响证明证据。
5. 需要重新执行的验证任务。

### 14.4 语义冻结

已发布的正式语义版本不得被静默修改。

---

## 15. 失败与异常处理

### 15.1 类型错误

表达式不符合类型规则。

结果：SEMANTIC_TYPE_ERROR。

### 15.2 未定义语义

模型元素缺少必要语义定义。

结果：SEMANTIC_UNDEFINED。

### 15.3 语义冲突

不同定义之间存在无法兼容的解释。

结果：SEMANTIC_CONFLICT。

### 15.4 不支持的语义

目标验证引擎无法表达某项语义。

结果：SEMANTIC_UNSUPPORTED。

### 15.5 不完整映射

转换过程中部分语义无法保留。

结果：SEMANTIC_MAPPING_INCOMPLETE。

以上结果必须与形式化证明结果分开管理。

---

## 16. 安全与可信性要求

1. 形式化表达式必须经过解析与类型检查。
2. 禁止直接执行不受控表达式代码。
3. 禁止任意外部函数调用进入证明表达式。
4. 验证引擎映射必须可审计。
5. 语义解释器必须具有明确版本。
6. 语义转换必须记录来源。
7. 关键语义定义必须支持完整性校验。
8. 不允许 AI 修改已冻结语义定义而不产生新版本。
9. 不允许未声明的近似转换参与严格证明。
10. 所有形式化表达必须受到资源和复杂度限制。

---

## 17. 验收标准

### AC-01：统一语义模型

能够定义统一的 Formal Semantics 结构。

### AC-02：类型系统

能够表达基础类型、复合类型、枚举和可空类型。

### AC-03：类型检查

能够检查表达式类型合法性。

### AC-04：表达式语义

能够对受支持表达式执行确定性解释。

### AC-05：实体语义

能够描述实体身份、属性和值域。

### AC-06：关系语义

能够定义关系方向、基数和约束。

### AC-07：约束语义

能够定义并解释形式化约束。

### AC-08：行为语义

能够定义状态空间及状态转换。

### AC-09：操作语义

能够描述操作前置条件与后置条件。

### AC-10：中间表示

能够生成与验证引擎无关的 Formal Semantic IR。

### AC-11：语义映射

能够将受支持的 IR 子集映射到目标验证引擎。

### AC-12：语义版本管理

能够独立管理模型版本和语义版本。

### AC-13：语义追溯

能够追踪形式化表达式对应的原始模型元素。

### AC-14：错误识别

能够区分类型错误、语义缺失、语义冲突和映射不完整。

---

## 18. 架构决策

### ADR-FV-009：建立统一形式化语义元模型

决定：Modlattice 建立独立的 Formal Semantics 元模型。

理由：统一模型语义，避免各验证引擎产生不同解释。

### ADR-FV-010：采用显式类型系统

决定：所有正式验证表达式必须具有明确类型。

理由：建立类型安全的形式化表达基础。

### ADR-FV-011：建立 Formal Semantic IR

决定：通过中立 IR 隔离模型体系和验证引擎。

理由：支持多引擎扩展和语义映射治理。

### ADR-FV-012：区分结构定义与语义定义

决定：Schema 不等同于 Formal Semantics。

理由：避免将结构合法性误认为逻辑正确性。

### ADR-FV-013：支持状态与操作语义

决定：形式化语义必须覆盖静态结构和动态行为。

理由：支撑业务流程、状态机和工程行为验证。

### ADR-FV-014：采用独立语义版本

决定：语义版本独立于模型版本管理。

理由：确保语义演进不会破坏历史证明的可追溯性。

### ADR-FV-015：禁止静默语义降级

决定：任何不完整或近似语义映射必须显式声明。

理由：防止将不完整验证错误解释为严格证明。

---

## 19. 最终结论

本规范确立 Modlattice 的形式化语义基础。

其核心价值在于将标准化模型转换为具有明确数学含义的形式化对象。

Modlattice 不应只拥有描述模型的 Schema，还必须拥有解释模型的语义系统。

最终建立：

**Standardized Model → Formal Semantics → Formal Semantic IR → Verification Backend**

后续 MLT-FV-003 将在本规范的语义基础上，定义公理、定理、不变量、安全性质、活性性质及其他形式化属性。

本规范是 MLT-FV 系列后续证明体系设计的基础规范。