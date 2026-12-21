# MLT-FV-008：模型行为与时序性质验证规范
**Model Behavioral and Temporal Property Verification Specification**

## 1. 文档元数据

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-008 |
| 规范名称 | 模型行为与时序性质验证规范 |
| 英文名称 | Model Behavioral and Temporal Property Verification Specification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 所属系列 | MLT-FV：Formal Verification |
| 前置规范 | MLT-FV-001 ～ MLT-FV-007 |
| 后续规范 | MLT-FV-009 |
| 核心领域 | Behavioral Verification、Temporal Logic、State Space Exploration、Concurrency Verification |

---

## 2. 规范目标

本规范定义 Modlattice 对模型行为和时序性质进行形式化描述、验证、分析和证据管理的统一机制。

核心目标：

1. 建立行为模型的统一形式化基础。
2. 定义状态、事件、操作和状态转换。
3. 建立执行轨迹和行为路径模型。
4. 定义 Safety、Liveness 和 Termination 等行为性质。
5. 建立时序逻辑表达能力。
6. 支持状态空间探索和模型检查。
7. 支持死锁、活锁和不可达状态检测。
8. 支持并发行为及公平性分析。
9. 建立行为验证 Proof Obligation。
10. 通过专业模型检查引擎验证行为性质。

### 2.1 核心原则

静态结构合法，不代表模型行为正确。

单个状态合法，不代表状态转换序列合法。

某个执行路径满足要求，不代表所有可能路径都满足要求。

行为验证必须明确：

- 状态空间。
- 初始状态。
- 状态转换关系。
- 环境假设。
- 事件语义。
- 时间语义。
- 验证性质。
- 状态空间边界。
- 验证结果覆盖范围。

**行为验证必须区分存在性验证和全路径验证，也必须区分安全性、活性与终止性。**

---

## 3. 术语定义

| 术语 | 定义 |
|---|---|
| Behavioral Model | 行为模型 |
| State | 状态 |
| State Transition | 状态转换 |
| Transition System | 状态转换系统 |
| Event | 事件 |
| Action | 动作 |
| Execution Trace | 执行轨迹 |
| State Space | 状态空间 |
| Reachability | 可达性 |
| Safety Property | 安全性性质 |
| Liveness Property | 活性性质 |
| Termination | 终止性 |
| Deadlock | 死锁 |
| Livelock | 活锁 |
| Fairness | 公平性 |
| Temporal Logic | 时序逻辑 |
| Model Checking | 模型检查 |
| Counterexample Trace | 反例轨迹 |

---

## 4. 行为模型基础

### 4.1 行为模型定义

定义行为模型：

\[
BM=\langle S,S_0,A,T,L,E\rangle
\]

其中：

| 符号 | 含义 |
|---|---|
| S | 状态集合 |
| S₀ | 初始状态集合 |
| A | 动作集合 |
| T | 状态转换关系 |
| L | 状态标记或属性解释 |
| E | 环境与执行假设 |

状态转换关系：

\[
T\subseteq S\times A\times S
\]

表示在状态 \(s\) 下执行动作 \(a\)，可以转换到状态 \(s'\)。

记为：

\[
s\xrightarrow{a}s'
\]

### 4.2 状态定义

State 必须能够描述行为模型在某个执行时刻的有效状态。

状态可以包含：

- 业务对象属性。
- 领域状态。
- 流程节点。
- 系统变量。
- 资源状态。
- 事件处理状态。
- 并发执行状态。
- 环境状态。

状态必须具有明确的语义解释和类型定义。

### 4.3 初始状态

初始状态集合：

\[
S_0\subseteq S
\]

初始状态必须满足：

- 类型约束。
- 初始不变量。
- 必要环境条件。
- 资源初始化要求。

如果模型只允许单一初始状态，可以声明：

\[
S_0=\{s_0\}
\]

多初始状态模型必须明确不同初始状态的含义和选择条件。

### 4.4 状态转换

状态转换必须声明：

- Source State。
- Target State。
- Trigger。
- Guard。
- Action。
- Effect。
- Preconditions。
- Postconditions。
- Invariants。

转换规则：

\[
T(s,a,s')
\]

必须满足其对应的转换契约。

### 4.5 非确定性转换

允许一个状态和动作存在多个合法目标状态。

\[
T(s,a,s_1)\land T(s,a,s_2)
\]

不意味着模型错误。

系统必须区分：

- 确定性状态转换。
- 非确定性状态转换。
- 环境驱动转换。
- 外部事件驱动转换。

非确定性必须具有明确的语义来源。

---

## 5. 执行轨迹

### 5.1 轨迹定义

有限执行轨迹：

\[
\tau=s_0,a_0,s_1,a_1,\ldots,s_n
\]

满足：

\[
s_0\in S_0
\]

且每一步均满足：

\[
T(s_i,a_i,s_{i+1})
\]

无限执行轨迹：

\[
\tau=s_0,a_0,s_1,a_1,\ldots
\]

必须满足每个相邻状态之间存在合法转换。

### 5.2 轨迹分类

支持：

- FINITE_TRACE。
- INFINITE_TRACE。
- COMPLETE_TRACE。
- PARTIAL_TRACE。
- FAIR_TRACE。
- UNFAIR_TRACE。
- COUNTEREXAMPLE_TRACE。

### 5.3 轨迹约束

轨迹必须明确：

- 初始状态。
- 转换序列。
- 动作及事件。
- 环境假设。
- 终止条件。
- 观察点。
- 相关模型版本。

### 5.4 轨迹来源

轨迹来源包括：

- 模型检查引擎生成。
- 仿真引擎生成。
- 测试执行采集。
- 人工构造。
- 外部运行环境采集。

不同来源的轨迹必须分别标识，不能将仿真轨迹当作形式化反例。

---

## 6. 行为性质分类

### 6.1 Safety Property

安全性性质描述系统永远不应该发生的情况。

其核心表达为：

\[
\Box P
\]

表示性质 P 在所有相关执行时刻都成立。

典型示例：

- 已支付订单不得再次支付。
- 已关闭账户不得继续执行交易。
- 未授权用户不得访问受保护资源。
- 同一资源不能被两个互斥操作同时独占。
- 余额不得低于业务允许的下限。

Safety 违反通常可以通过有限反例前缀展示。

### 6.2 Liveness Property

活性性质描述系统最终应该能够发生的情况。

典型表达：

\[
\Diamond P
\]

表示最终某个状态满足 P。

典型示例：

- 已提交订单最终得到处理结果。
- 已接受的任务最终得到执行或明确失败结果。
- 已发起的审批最终进入完成或拒绝状态。
- 满足条件的请求最终获得响应。

活性验证必须明确环境和公平性假设。

### 6.3 Termination

终止性描述执行过程最终结束。

定义：

\[
Terminates(M)
\]

表示在指定的执行条件下，相关执行最终达到终止状态。

必须区分：

- 所有执行均终止。
- 存在一条执行能够终止。
- 特定任务最终终止。
- 在时间上界内终止。

这些是不同的验证目标。

### 6.4 Reachability

可达性描述某个状态或性质是否可能被执行路径到达。

\[
EF(P)
\]

表示存在一条执行路径，最终到达满足 P 的状态。

不可达性需要证明：

\[
AG(\neg P)
\]

在适用的状态转换语义下成立。

### 6.5 Deadlock Freedom

死锁表示系统处于非终止状态，但没有可执行的合法转换。

定义：

\[
DeadlockFree(M)
\]

要求所有相关可达非终止状态至少存在一个合法后继状态。

必须将正常终止状态与死锁状态区分。

### 6.6 Livelock

活锁表示系统持续执行，但没有取得所要求的有效进展。

例如：

- 两个流程不断相互重试。
- 资源竞争不断发生但没有任务完成。
- 状态持续变化却始终无法满足目标性质。

活锁检测必须依赖明确的进展属性。

---

## 7. 时序逻辑

### 7.1 逻辑体系

Modlattice 必须区分：

- Propositional Logic。
- First-Order Logic。
- Linear Temporal Logic（LTL）。
- Computation Tree Logic（CTL）。
- CTL*。
- TLA+ Specification Language。

具体逻辑的语义和能力必须由相应语义定义和引擎适配器提供。

### 7.2 LTL

LTL 用于描述单条执行轨迹上的时序性质。

常用算子：

| 算子 | 含义 |
|---|---|
| X P | 下一状态 P 成立 |
| F P | 最终 P 成立 |
| G P | 始终 P 成立 |
| P U Q | P 持续成立，直到 Q 成立 |
| P R Q | Q 持续成立，直到 P 释放约束 |

典型表达：

始终禁止非法支付：

\[
G(\neg IllegalPayment)
\]

提交后最终处理：

\[
G(Submitted\rightarrow F(Processed\lor Rejected))
\]

### 7.3 CTL

CTL 用于描述状态转换树上的路径量化性质。

路径量词：

- A：所有路径。
- E：存在路径。

常用算子：

| 算子 | 含义 |
|---|---|
| AX P | 所有下一状态满足 P |
| EX P | 存在下一状态满足 P |
| AF P | 所有路径最终满足 P |
| EF P | 存在路径最终满足 P |
| AG P | 所有路径始终满足 P |
| EG P | 存在路径始终满足 P |
| A[P U Q] | 所有路径上 P 直到 Q |
| E[P U Q] | 存在路径上 P 直到 Q |

### 7.4 逻辑适用边界

LTL 与 CTL 的路径语义不同，不能仅根据表面相似的表达式进行替换。

每个时序属性必须记录：

- Logic Type。
- Formula。
- Semantic Version。
- State Model。
- Path Interpretation。
- Fairness Assumptions。
- Verification Scope。

### 7.5 TLA+ 表达

对于并发系统，可以采用 TLA+ 描述状态变量、初始状态、Next 关系和时序性质。

示意：

```text
VARIABLES status

Init ==
  status = "CREATED"

Next ==
  \/ status = "CREATED" /\ status' = "PROCESSING"
  \/ status = "PROCESSING" /\ status' = "COMPLETED"

Spec ==
  Init /\ [][Next]_status
```

该示例仅用于说明建模形式，实际模型还必须定义完整的状态变量、类型约束和业务转换。

---

## 8. 行为不变量

### 8.1 定义

行为不变量是所有相关可达状态都必须满足的性质。

\[
\forall s\in Reachable(S_0,T):
Inv(s)
\]

### 8.2 证明条件

不变量验证通常需要证明：

**初始成立：**

\[
\forall s_0\in S_0:Inv(s_0)
\]

**转换保持：**

\[
Inv(s)\land T(s,a,s')
\Rightarrow Inv(s')
\]

如果模型状态空间有限，也可以通过模型检查进行穷举验证。

### 8.3 典型业务不变量

订单状态：

```text
Inv-Order-001:
  status = PAID
  => paidAt != null
```

账户余额：

```text
Inv-Account-001:
  balance >= minimumAllowedBalance
```

资源占用：

```text
Inv-Resource-001:
  exclusiveOwnerCount <= 1
```

以上表达式必须根据具体领域语义定义空值、并发更新和事务边界。

---

## 9. 公平性与进展

### 9.1 公平性定义

公平性用于约束执行调度，避免模型因为无限期忽略某个持续可执行的动作而产生不合理结论。

必须区分：

- Weak Fairness。
- Strong Fairness。
- Unconstrained Scheduling。

### 9.2 Weak Fairness

如果动作持续保持可执行，则最终应得到执行。

必须基于具体动作和状态转换语义定义。

### 9.3 Strong Fairness

如果动作无限多次保持可执行，则最终应得到执行。

其假设比弱公平性更强。

### 9.4 公平性约束

公平性不是默认真理。

必须明确：

- 哪些动作适用公平性。
- 公平性类型。
- 环境是否满足公平性。
- 公平性是否影响活性证明。
- 公平性是否来自实际运行机制。

不能通过随意增加公平性假设来消除真实系统中的活性问题。

---

## 10. 并发行为验证

### 10.1 并发模型

并发模型必须能够描述：

- 多执行主体。
- 共享状态。
- 独立状态。
- 同步事件。
- 竞争条件。
- 原子操作。
- 资源锁定。
- 消息传递。

### 10.2 并发正确性

必须支持检查：

- Race Condition。
- Deadlock。
- Starvation。
- Mutual Exclusion。
- Atomicity。
- Ordering Constraint。
- Message Delivery。
- State Consistency。

### 10.3 交错执行

并发行为可能存在多个合法执行交错。

验证不能只检查某一条预设执行序列。

必须根据模型的并发语义分析所有相关交错，或采用有明确边界的抽象和状态空间缩减技术。

### 10.4 部分顺序约束

当两个动作相互独立且不影响彼此可观察结果时，可以研究部分顺序约简。

任何状态空间缩减都必须声明：

- 缩减策略。
- 保持的性质类别。
- 适用假设。
- 完整性边界。

不得默认状态空间缩减对所有时序性质都保持等价。

---

## 11. 状态空间探索

### 11.1 状态空间定义

定义：

\[
SS=\langle S,S_0,T,P\rangle
\]

其中 P 为需要验证的属性集合。

### 11.2 探索策略

支持：

- BREADTH_FIRST。
- DEPTH_FIRST。
- SYMBOLIC_EXPLORATION。
- BOUNDED_EXPLORATION。
- PARTIAL_ORDER_REDUCTION。
- INVARIANT_GUIDED。
- CONSTRAINT_GUIDED。

### 11.3 状态空间限制

必须明确：

- 状态数量限制。
- 搜索深度。
- 时间预算。
- 内存预算。
- 变量范围。
- 循环处理策略。
- 状态合并策略。
- 环境约束。

### 11.4 有限探索边界

有界探索没有发现反例，不代表无限状态空间中不存在反例。

例如：

\[
NoCounterexample_{\leq k}
\]

只能表示在指定深度 k 范围内没有发现反例。

不能将其报告为无条件 PROVED。

### 11.5 状态空间缩减

允许采用：

- Symmetry Reduction。
- Partial Order Reduction。
- State Abstraction。
- Cone of Influence Reduction。
- Constraint Simplification。

必须记录缩减策略和正确性依据。

---

## 12. 死锁、活锁与不可达状态

### 12.1 死锁检测

检查所有可达非终止状态是否具有合法后继状态。

报告必须包含：

- 死锁状态。
- 到达路径。
- 阻塞条件。
- 涉及动作。
- 涉及资源。
- 相关假设。

### 12.2 活锁检测

必须通过目标进展属性和无限执行轨迹分析。

不能简单将“状态持续变化”判断为活锁。

### 12.3 不可达状态

对目标状态 P：

\[
AG(\neg P)
\]

如果成立，可以证明在指定模型和验证范围内 P 不可达。

不可达状态分析可以发现：

- 无效流程分支。
- 不可触发事件。
- 冗余状态。
- 错误条件组合。
- 设计遗漏。

### 12.4 终止状态

必须明确：

- 正常终止状态。
- 异常终止状态。
- 系统停止状态。
- 等待状态。
- 死锁状态。

不能将所有没有后继转换的状态统一认定为死锁。

---

## 13. Behavioral Property 元模型

### 13.1 元模型

```text
BehavioralProperty
 ├── property_id
 ├── name
 ├── description
 ├── model_id
 ├── property_kind
 ├── logic_type
 ├── formula
 ├── scope
 ├── fairness_assumptions[]
 ├── environment_assumptions[]
 ├── semantic_version
 ├── verification_level
 ├── dependencies[]
 ├── severity
 └── evidence_policy
```

### 13.2 Property Kind

支持：

- SAFETY。
- LIVENESS。
- TERMINATION。
- REACHABILITY。
- DEADLOCK_FREEDOM。
- INVARIANT。
- MUTUAL_EXCLUSION。
- EVENTUAL_RESPONSE。
- ORDERING。
- TIMING。
- FAIRNESS。
- NON_INTERFERENCE。

### 13.3 Scope

支持：

- ELEMENT。
- STATE_MACHINE。
- BEHAVIOR_MODEL。
- MODEL。
- MODEL_SET。
- PROCESS。
- SYSTEM。
- RUNTIME。
- ENVIRONMENT。

### 13.4 形式化状态

行为性质必须沿用 MLT-FV-003 的统一形式化状态：

- MACHINE_CHECKABLE。
- PARTIALLY_FORMALIZED。
- MANUALLY_REVIEWED。
- UNSUPPORTED。

未完成形式化的性质不得直接进入机器证明流程。

---

## 14. 行为验证工作流

### 14.1 标准流程

```text
Load Behavioral Model
        |
        v
Validate State Model
        |
        v
Resolve Initial States
        |
        v
Resolve Transition Relations
        |
        v
Load Environment Assumptions
        |
        v
Load Behavioral Properties
        |
        v
Generate Proof Obligations
        |
        v
Build State Space
        |
        v
Select Model Checking Engine
        |
        v
Execute Model Checking
        |
        v
Analyze Counterexamples
        |
        v
Validate Verification Results
        |
        v
Register Evidence
        |
        v
Generate Behavioral Report
```

### 14.2 前置条件

必须具备：

1. 有效行为模型。
2. 明确初始状态。
3. 完整的状态转换定义。
4. 有效状态类型。
5. 必要状态不变量。
6. 明确的环境假设。
7. 明确的验证属性。
8. 可执行的语义解释。

缺少必要条件时，应返回验证准备失败，不得将未执行检查标记为通过。

---

## 15. 验证引擎集成

### 15.1 TLA+/TLC

主要适用于：

- 并发系统。
- 状态转换系统。
- 分布式协议。
- 状态不变量。
- 活性性质。
- 公平性约束。

TLC 的验证结果必须绑定模型配置、常量、状态约束和探索范围。

### 15.2 Alloy

主要适用于：

- 有限关系状态。
- 结构行为关系。
- 有限状态转换。
- 可达性分析。
- 模型结构反例。

有限 Scope 必须明确。

### 15.3 Z3

主要适用于：

- 状态转换约束。
- 路径约束。
- 状态不变量。
- 有界模型检查。
- 算术和逻辑约束。

对于有界模型检查，必须明确展开深度和编码方式。

### 15.4 Lean 4

主要适用于：

- 归纳不变量证明。
- 状态转换正确性。
- 安全性质定理。
- 终止性证明。
- 行为语义定理。

Lean 证明必须关联完整的形式化定义及其公理依赖。

### 15.5 引擎能力选择

系统必须依据属性类型和语义能力选择验证引擎。

不能将不支持无限状态证明的有限模型检查结果包装成无限状态定理证明。

---

## 16. 验证结果模型

### 16.1 状态

行为验证结果采用：

| 状态 | 说明 |
|---|---|
| PROVED | 性质在声明范围内得到证明 |
| DISPROVED | 存在有效反例 |
| UNKNOWN | 当前无法确定 |
| BOUNDED_PASS | 指定有界范围内未发现反例 |
| PARTIALLY_VERIFIED | 部分验证范围完成 |
| NOT_CHECKED | 尚未执行 |
| UNSUPPORTED | 当前引擎或语义不支持 |
| ERROR | 验证过程发生错误 |

### 16.2 反例轨迹

Counterexample 必须包含：

- 反例 ID。
- 目标属性。
- 初始状态。
- 状态序列。
- 动作序列。
- 失败状态。
- 失败位置。
- 环境假设。
- 模型基线。
- 引擎信息。
- 反例有效性状态。

### 16.3 结果解释

必须区分：

- 找到反例。
- 没有找到反例。
- 在有界范围内未找到反例。
- 证明成功。
- 引擎不支持。
- 验证过程未完成。

不能将“没有找到反例”直接解释为 PROVED。

---

## 17. 行为验证证据

### 17.1 证据结构

```text
BehaviorVerificationEvidence
 ├── evidence_id
 ├── model_id
 ├── model_baseline
 ├── semantic_version
 ├── initial_state_definition
 ├── transition_definition
 ├── behavioral_properties[]
 ├── environment_assumptions[]
 ├── fairness_assumptions[]
 ├── verification_configuration
 ├── engine_id
 ├── engine_version
 ├── exploration_scope
 ├── verification_results[]
 ├── counterexamples[]
 ├── artifact_hashes[]
 ├── status
 └── created_at
```

### 17.2 证据失效

以下变化可能导致证据失效：

- 初始状态变化。
- 状态变量变化。
- 状态转换变化。
- 环境假设变化。
- 公平性约束变化。
- 时序性质变化。
- 语义版本变化。
- 验证配置变化。
- 证明依赖变化。

### 17.3 证据复用

复用必须检查模型版本、语义、假设、验证配置及相关依赖。

只允许在可证明不受变更影响的范围内复用。

---

## 18. Agent 协作与治理

### 18.1 Agent 职责

Agent 可以：

- 从需求中识别行为实体。
- 推荐状态机。
- 推荐状态转换。
- 提取安全和活性性质。
- 生成时序逻辑候选。
- 组织模型检查任务。
- 解释反例轨迹。
- 推荐行为模型修正方案。

### 18.2 Agent 权限限制

Agent 不得：

1. 擅自改变行为模型语义。
2. 删除失败的转换路径。
3. 隐藏反例。
4. 修改公平性假设以掩盖问题。
5. 将 BOUNDED_PASS 标记为 PROVED。
6. 将单条执行轨迹当作全部路径验证。
7. 将仿真结果冒充模型检查证明。
8. 在没有授权的情况下修改基线。

### 18.3 反例驱动改进

建议采用：

```text
Counterexample
      |
      v
Behavior Analysis
      |
      v
Root Cause Classification
      |
      v
Correction Proposal
      |
      v
Approval
      |
      v
Model Revision
      |
      v
New Baseline
      |
      v
Re-verification
```

---

## 19. 与 Modlattice 其他模块的关系

| 模块 | 关系 |
|---|---|
| Modeling Core | 提供行为模型和状态元素 |
| Semantic Engine | 提供状态及行为语义 |
| Formal Property | 定义安全性、活性和时序属性 |
| Proof Obligation | 管理行为证明义务 |
| Verification Orchestrator | 调度行为验证任务 |
| TLA+/TLC Adapter | 执行状态空间模型检查 |
| Alloy Adapter | 执行有限关系模型检查 |
| Z3 Adapter | 执行约束求解和有界模型检查 |
| Lean Adapter | 执行定理证明 |
| Agent Runtime | 组织行为分析和反例解释 |
| MCP Server | 对外提供行为验证能力 |

### 19.1 建议接口

| 接口 | 职责 |
|---|---|
| define_behavior_model | 定义行为模型 |
| define_state | 定义状态 |
| define_transition | 定义状态转换 |
| define_behavioral_property | 定义行为性质 |
| define_temporal_property | 定义时序性质 |
| validate_behavior_model | 验证行为模型结构 |
| explore_state_space | 探索状态空间 |
| verify_safety | 验证安全性 |
| verify_liveness | 验证活性 |
| verify_termination | 验证终止性 |
| detect_deadlock | 检测死锁 |
| detect_livelock | 检测活锁 |
| analyze_reachability | 分析状态可达性 |
| analyze_counterexample | 分析反例 |
| get_behavior_evidence | 获取行为验证证据 |

---

## 20. 非目标

本规范不负责：

1. 定义所有业务流程建模语言。
2. 替代具体建模语言的状态机语法。
3. 重新实现 TLA+/TLC。
4. 重新实现 Alloy、Z3 或 Lean。
5. 将仿真等同于模型检查。
6. 将有限状态检查等同于无限状态证明。
7. 保证所有现实环境行为均已被建模。
8. 自动推断所有公平性假设。
9. 自动消除所有并发问题。
10. 替代运行时监控和生产环境观测。

---

## 21. 验收标准

| 编号 | 验收要求 |
|---|---|
| AC-001 | 支持定义统一行为模型 |
| AC-002 | 支持定义状态集合和初始状态 |
| AC-003 | 支持定义状态转换 |
| AC-004 | 支持确定性和非确定性转换 |
| AC-005 | 支持有限及无限轨迹语义 |
| AC-006 | 支持定义行为不变量 |
| AC-007 | 支持 Safety Property |
| AC-008 | 支持 Liveness Property |
| AC-009 | 支持 Termination Property |
| AC-010 | 支持 Reachability 检查 |
| AC-011 | 支持 LTL 属性表达 |
| AC-012 | 支持 CTL 属性表达 |
| AC-013 | 支持公平性假设 |
| AC-014 | 支持并发行为模型 |
| AC-015 | 支持状态空间探索 |
| AC-016 | 支持死锁检测 |
| AC-017 | 支持活锁分析 |
| AC-018 | 支持不可达状态分析 |
| AC-019 | 支持反例轨迹生成 |
| AC-020 | 支持有界验证结果区分 |
| AC-021 | 支持 TLA+/TLC 引擎集成 |
| AC-022 | 支持行为验证证据管理 |
| AC-023 | 支持模型变更后的证据失效 |
| AC-024 | 支持行为验证报告 |
| AC-025 | 不允许将有限探索结果冒充无限状态证明 |

验收测试至少应覆盖：

- 正常状态转换。
- 非法状态转换。
- 安全属性违反。
- 活性无法保证。
- 正常终止。
- 死锁。
- 活锁。
- 不可达状态。
- 并发竞争。
- 公平性影响。
- 有界检查和完整证明的区别。
- 反例轨迹可复现性。

---

## 22. 架构决策记录

### ADR-FV-054：建立统一行为模型

决定：行为验证采用统一的状态转换模型作为基础抽象。

理由：不同建模语言需要共享一致的验证接口，但保留各自的语义适配。

### ADR-FV-055：Safety 与 Liveness 分离

决定：安全性与活性必须作为独立性质管理。

理由：两者的逻辑结构、证明方法和反例形式不同。

### ADR-FV-056：时序逻辑显式声明

决定：每个时序性质必须声明逻辑类型和语义版本。

理由：LTL、CTL 和 TLA+ 具有不同的语义模型。

### ADR-FV-057：有限探索结果独立标记

决定：有界验证结果必须使用独立状态。

理由：有限范围内未发现反例不能推出全局性质成立。

### ADR-FV-058：公平性必须显式建模

决定：公平性不得作为隐式默认假设。

理由：活性结论可能依赖执行调度和环境行为。

### ADR-FV-059：反例作为一等验证产物

决定：反例轨迹必须作为可追溯验证证据保存。

理由：反例不仅用于判定失败，也是模型诊断的重要依据。

### ADR-FV-060：并发验证采用专业引擎

决定：并发和时序模型优先采用具备相应语义能力的专业验证引擎。

理由：不能将普通约束求解简单等同于完整并发模型检查。

---

## 23. 本规范冻结原则

1. 行为验证必须具有明确的初始状态和转换关系。
2. 必须区分存在路径与所有路径。
3. 必须区分 Safety、Liveness 和 Termination。
4. 时序逻辑必须声明类型和语义版本。
5. 公平性必须显式定义。
6. 状态空间缩减必须声明适用边界。
7. 有界验证不得冒充完整证明。
8. 反例轨迹必须保存并可追溯。
9. 行为证据必须绑定模型基线。
10. 仿真、测试和形式化模型检查必须保持结果类型分离。

---

## 24. 后续规范

下一份规范：

**MLT-FV-009《形式化验证结果可信度与证据治理规范》**

英文名称：

Formal Verification Result Trustworthiness and Evidence Governance Specification

重点内容：

- Verification Result Trust Model。
- Evidence Integrity。
- Proof Artifact Validation。
- Engine Trust Boundary。
- Independent Checking。
- Assumption Governance。
- Verification Reproducibility。
- Evidence Lifecycle。
- Result Confidence。
- Verification Audit。
- Trust Level Classification。
- Formal Verification Governance。

