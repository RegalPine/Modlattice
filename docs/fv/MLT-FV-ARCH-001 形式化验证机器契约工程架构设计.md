# MLT-FV-ARCH-001 形式化验证机器契约工程架构设计

| 属性 | 内容 |
|---|---|
| 规范编号 | MLT-FV-ARCH-001 |
| 规范名称 | 形式化验证机器契约工程架构设计 |
| 所属产品 | Modlattice |
| 所属体系 | Formal Verification |
| 版本 | 1.0.0 |
| 状态 | Draft |
| 优先级 | P0 |
| 前置规范 | MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-CORE-IMPL-001～005 |
| 文档类型 | Architecture Specification |

---

## 1. 概述

### 1.1 建设背景

MLT-FV 已经完成形式化验证领域基础规范和核心机器契约设计，明确了：

- 形式化验证核心对象及其关系。
- 对象状态机和状态转换规则。
- 引擎原始结果与领域验证结果之间的语义映射。
- 证明证据及其完整性验证。
- 证明义务与验证任务的结果聚合。
- 契约注册、版本和依赖管理。

下一阶段需要建立工程运行架构，使这些规范成为可加载、可校验、可执行、可追踪的工程资产。

本规范定义机器契约工程的整体技术架构，不重新定义形式化验证领域概念。

### 1.2 建设目标

建立一个独立于具体验证引擎的机器契约基础设施，实现：

1. 契约注册与版本管理。
2. Schema 解析和依赖解析。
3. 机器对象结构校验。
4. 领域约束校验。
5. 状态机驱动和状态转换校验。
6. 引擎结果规范化和语义映射。
7. 证明证据完整性验证。
8. 多证明义务结果聚合。
9. 事件审计和执行追踪。
10. CLI、API 及后续 Agent/MCP 调用能力。

### 1.3 非目标

本阶段不实现：

- Z3、Alloy、TLA+、Lean 等验证引擎本身。
- 完整的形式化语义解释器。
- 完整证明工件内核检查器。
- 完整的分布式任务调度系统。
- 完整的模型编辑器和可视化界面。
- 生产级可信执行环境。
- 未经验证的机器学习结果自动转化为形式化证明。

---

## 2. 架构原则

### 2.1 契约优先

机器契约是领域对象进入系统的正式边界。

所有领域对象、事件、执行结果和证据记录必须经过契约校验。

不允许业务模块自行定义与正式契约冲突的数据结构。

### 2.2 结构校验与语义校验分离

系统必须区分：

| 校验层 | 职责 |
|---|---|
| Schema Validation | 检查数据结构、字段类型和基础约束 |
| Reference Validation | 检查对象引用和依赖关系 |
| Domain Validation | 检查领域不变量和对象关系 |
| State Validation | 检查状态及状态转换是否合法 |
| Semantic Validation | 检查结果语义、查询语义和映射条件 |
| Evidence Validation | 检查证据完整性、来源和有效性 |
| Aggregation Validation | 检查聚合规则和结果推导是否合法 |

JSON Schema 校验通过不代表领域对象有效，更不代表形式化证明成立。

### 2.3 不可变结果

以下对象应采用不可变记录策略：

- VerificationAttempt 完成记录。
- VerificationResult。
- ProofEvidence 内容记录。
- AggregationDecision。
- Baseline。
- AuditEvent。

需要修正时创建新版本或新记录，不得直接覆盖历史结果。

### 2.4 引擎无关

核心契约工程不依赖特定验证引擎。

引擎通过统一适配接口接入，不能将某个引擎的原生数据结构作为核心领域对象。

### 2.5 可追溯

任何领域结论都必须能追溯至：

- 输入对象及其版本。
- 契约版本。
- 语义版本。
- 验证任务和执行尝试。
- 引擎及适配器版本。
- 结果映射规则。
- 证据记录。
- 聚合策略和聚合决策。

---

## 3. 总体架构

### 3.1 架构分层

采用六层架构。

| 层级 | 核心职责 |
|---|---|
| Interface Layer | CLI、API、Agent/MCP 接入 |
| Application Layer | 用例编排、任务协调、事务边界 |
| Domain Layer | 领域对象、领域规则、状态机和聚合逻辑 |
| Contract Infrastructure | 契约注册、Schema 解析、校验和版本管理 |
| Integration Layer | 验证引擎适配、证据存储、外部系统集成 |
| Persistence Layer | 对象存储、结果存储、事件和审计持久化 |

依赖方向：

Interface → Application → Domain

Application 可以调用 Contract Infrastructure、Integration 和 Persistence 提供的抽象接口。

Domain 不直接依赖具体数据库、Schema 引擎、消息中间件或验证引擎。

### 3.2 核心组件

系统由以下组件组成：

| 组件 | 职责 |
|---|---|
| Contract Registry | 契约注册与生命周期管理 |
| Schema Resolver | Schema 引用和依赖解析 |
| Schema Validator | JSON Schema 结构校验 |
| Object Validator | 领域对象校验 |
| State Machine Engine | 状态机及状态转换执行 |
| Result Normalizer | 引擎原始结果规范化 |
| Semantic Mapping Engine | 查询语义与领域结果映射 |
| Evidence Validator | 证据校验和验证记录 |
| Aggregation Engine | 证明义务和任务结果聚合 |
| Audit/Event Publisher | 审计事件和领域事件发布 |

### 3.3 组件关系

```mermaid
flowchart TB
    CLI[CLI / API / Agent]
    APP[Application Services]

    REG[Contract Registry]
    RES[Schema Resolver]
    SCH[Schema Validator]
    OBJ[Object Validator]
    FSM[State Machine Engine]

    NORM[Result Normalizer]
    MAP[Semantic Mapping Engine]
    EVD[Evidence Validator]
    AGG[Aggregation Engine]

    ENG[Verification Engine Adapters]
    STORE[Persistence]
    AUDIT[Audit / Event Publisher]

    CLI --> APP

    APP --> REG
    REG --> RES
    RES --> SCH

    APP --> OBJ
    OBJ --> SCH
    APP --> FSM

    APP --> ENG
    ENG --> NORM
    NORM --> MAP
    MAP --> EVD
    EVD --> AGG

    APP --> STORE
    REG --> STORE
    AGG --> STORE
    FSM --> AUDIT
    APP --> AUDIT
```

---

## 4. 核心模块设计

### 4.1 Contract Registry

负责契约的注册、查询、版本管理和生命周期管理。

核心能力：

- registerContract
- getContract
- listContracts
- resolveContractVersion
- validateContractDependencies
- deprecateContract
- retireContract

契约注册信息至少包含：

| 字段 | 说明 |
|---|---|
| contract_id | 契约唯一标识 |
| contract_type | 契约类别 |
| contract_version | 契约版本 |
| schema_uri | Schema 定位符 |
| schema_hash | Schema 内容哈希 |
| dependencies | 契约依赖 |
| lifecycle_status | 生命周期状态 |
| registered_at | 注册时间 |
| registered_by | 注册主体 |

约束：

1. 已注册版本不可原地覆盖。
2. 契约内容变化必须生成新的版本。
3. 契约版本兼容性必须通过结构化兼容性分析。
4. 不能仅凭 SemVer 字符串判断兼容性。
5. 已被历史验证结果引用的契约版本不得物理删除。
6. 契约退役不影响历史记录读取和审计。

### 4.2 Schema Resolver

负责 Schema 引用解析。

核心能力：

- URI 规范化。
- 相对路径解析。
- `$ref` 递归解析。
- 依赖图构建。
- 循环依赖检测。
- Schema 缓存。
- 版本锁定。
- 未授权远程引用拦截。

必须建立 Schema 依赖闭包：

\[
D(S)=\{S\}\cup\bigcup_{r\in Ref(S)}D(r)
\]

Schema 只有在其全部必要依赖均可解析时，才允许进入正式注册状态。

禁止默认通过任意 HTTP 地址动态加载外部 Schema，避免供应链和 SSRF 风险。

### 4.3 Schema Validator

负责结构层校验。

基准规范：

- JSON Schema Draft 2020-12。
- JSON 作为交换格式。
- YAML 可用于人工维护的配置文件。
- Schema 文件本身必须进行元数据和版本检查。

校验结果统一为：

- VALID
- INVALID
- UNRESOLVED_REFERENCE
- UNSUPPORTED_SCHEMA
- VALIDATION_ERROR

校验报告至少记录：

- schema_id
- schema_version
- schema_hash
- object_id
- validation_status
- violations
- validated_at

不得将校验器异常解释为对象有效。

### 4.4 Object Validator

负责结构校验之外的领域约束。

重点校验：

- 对象标识与业务主键一致性。
- 对象引用是否存在。
- 引用对象类型是否匹配。
- 对象版本是否匹配。
- 对象之间的关系是否满足领域约束。
- 必要字段之间的条件关系。
- 不可变对象的修改限制。
- 对象生命周期与当前操作是否兼容。

例如：

VerificationResult 的 result_id 必须与其 identity.object_id 保持一致。

这一规则属于领域对象校验，不能仅依靠 JSON Schema 解决。

### 4.5 State Machine Engine

负责领域对象状态转换。

支持：

- 状态定义加载。
- 转换规则加载。
- Guard 条件求值。
- 转换前置条件校验。
- 转换后置条件校验。
- 版本并发检查。
- 状态转换事件生成。

状态转换统一使用：

```text
TransitionCommand
  object_id
  object_version
  target_transition
  actor
  reason
  correlation_id
  idempotency_key
```

状态转换必须采用乐观并发控制。

如果对象版本已发生变化，应拒绝旧版本命令，不允许静默覆盖。

状态机引擎只负责状态合法性，不负责判断某项数学命题是否成立。

### 4.6 Result Normalizer

负责将不同验证引擎的原始输出转换为统一的 RawEngineResult 和 NormalizedResult。

主要工作：

1. 解析引擎返回内容。
2. 识别原始执行状态。
3. 识别原始查询语义。
4. 提取 SAT/UNSAT、反例、证明工件等结果。
5. 记录引擎版本和适配器版本。
6. 保留原始输出及其内容哈希。
7. 对无法识别的结果标记 UNKNOWN 或 ERROR。

不得在规范化阶段直接把引擎原始输出提升为 PROVED 或 DISPROVED。

### 4.7 Semantic Mapping Engine

负责将规范化结果映射为领域验证结果。

映射过程必须显式考虑：

- query_semantics。
- result_semantics。
- translation_soundness。
- assumptions。
- completeness。
- applicability。
- execution_status。
- evidence_requirements。

#### 4.7.1 条件求值模型

不得仅用简单 Boolean 表达复杂映射条件。

引入 ConditionEvaluation：

| 字段 | 说明 |
|---|---|
| condition_id | 条件标识 |
| condition_status | 条件判定状态 |
| evaluated_value | 条件结果 |
| explanation | 判定解释 |
| dependencies | 依赖项 |
| evaluated_at | 判定时间 |

condition_status：

- SATISFIED
- NOT_SATISFIED
- PENDING
- UNKNOWN
- ERROR

只有所有必要条件均明确满足时，才允许执行对应的肯定性结果映射。

#### 4.7.2 关键语义约束

- SAT 必须绑定查询语义。
- UNSAT 必须绑定查询语义。
- TIMEOUT 不得映射为 DISPROVED。
- BOUNDED_PASS 不得映射为无界 PROVED。
- 证据缺失不得被解释为证明成功。
- 查询语义不匹配时不得执行结果映射。
- 未解决的必要条件必须保留 UNKNOWN 或 BLOCKED 等适当状态。

### 4.8 Evidence Validator

负责证明证据及其来源验证。

校验职责：

- Schema Validation。
- Hash Integrity。
- Signature Verification。
- Provenance Validation。
- Proof Certificate Check。
- Kernel Check。
- Counterexample Validation。
- Translation Validation。
- Reproducibility Check。

不同验证能力必须独立声明。

例如，系统完成哈希校验，只能说明内容与登记的哈希一致，不能证明证明工件本身正确。

#### 4.8.1 Evidence 内容哈希

必须明确哈希规范化算法：

1. 定义待哈希内容的规范化格式。
2. 定义字段排序规则。
3. 定义字符编码。
4. 定义空值和数字序列化规则。
5. 定义哈希字段自身是否排除。
6. 定义签名字段是否参与哈希。
7. 定义哈希算法及其版本。

采用不包含自身哈希和签名字段的规范化内容计算内容哈希，避免自引用。

签名必须绑定明确的内容哈希和签名算法标识。

### 4.9 Aggregation Engine

负责多证明义务、多验证任务和多引擎结果的聚合。

聚合输入：

- FormalProperty。
- ProofObligation。
- VerificationResult。
- ProofEvidence。
- AggregationPolicy。
- DependencyGraph。

聚合输出：

- AggregationDecision。
- AggregationTrace。
- AggregationConflict。
- AggregatedResult。

#### 4.9.1 聚合基本原则

1. 聚合规则必须显式定义。
2. 必要证明义务缺失不能得出 PROVED。
3. 有效反例可以支持 DISPROVED。
4. 多引擎结果冲突不能通过多数投票解决。
5. 未解决的关键冲突不得产生肯定性结论。
6. 聚合决策必须保留完整输入和策略版本。

#### 4.9.2 策略限制

ANY_ACCEPTABLE 仅适用于明确允许替代性证明路径的场景。

QUORUM 仅可用于适当的非证明性共识或冗余执行策略，不能用于数学证明结论的多数表决。

CUSTOM 必须经过策略 Schema、语义约束和权限检查。

---

## 5. 运行时流程

### 5.1 契约注册流程

```mermaid
flowchart TD
    A[提交契约] --> B[解析元数据]
    B --> C[解析 Schema 依赖]
    C --> D{依赖完整?}
    D -->|否| E[拒绝注册]
    D -->|是| F[执行 Schema 自校验]
    F --> G{Schema 有效?}
    G -->|否| E
    G -->|是| H[计算内容哈希]
    H --> I[兼容性分析]
    I --> J{允许注册?}
    J -->|否| E
    J -->|是| K[注册不可变版本]
    K --> L[发布注册事件]
```

### 5.2 领域对象校验流程

```mermaid
flowchart TD
    A[接收对象] --> B[识别对象类型]
    B --> C[解析对应契约]
    C --> D[Schema 校验]
    D --> E{结构有效?}
    E -->|否| F[返回结构错误]
    E -->|是| G[领域约束校验]
    G --> H{领域有效?}
    H -->|否| I[返回领域错误]
    H -->|是| J[检查引用和版本]
    J --> K[生成校验报告]
```

### 5.3 验证结果处理流程

```mermaid
flowchart TD
    A[接收引擎输出] --> B[保存原始输出]
    B --> C[结果规范化]
    C --> D[查询语义识别]
    D --> E[语义映射]
    E --> F[条件求值]
    F --> G[证据校验]
    G --> H[生成 VerificationResult]
    H --> I[持久化结果]
    I --> J[发布结果事件]
```

### 5.4 聚合流程

```mermaid
flowchart TD
    A[接收聚合请求] --> B[加载聚合策略]
    B --> C[加载证明义务依赖图]
    C --> D[检查义务分解完整性]
    D --> E[收集验证结果]
    E --> F[检查结果语义]
    F --> G[检查证据要求]
    G --> H[识别结果冲突]
    H --> I[执行聚合规则]
    I --> J[生成 AggregationDecision]
    J --> K[保存决策及追踪记录]
```

---

## 6. 持久化架构

### 6.1 存储分类

| 存储类别 | 内容 | 数据特征 |
|---|---|---|
| Contract Store | Schema、契约元数据 | 不可变版本 |
| Domain Object Store | 模型、属性、证明义务 | 版本化 |
| Execution Store | Task、Attempt | 生命周期记录 |
| Result Store | VerificationResult | 不可变 |
| Evidence Store | 证明工件和证据 | 内容寻址 |
| Aggregation Store | 聚合决策和追踪 | 不可变 |
| Audit Store | 审计和事件 | 追加写入 |

### 6.2 存储抽象接口

架构阶段只定义抽象能力，不冻结数据库产品。

```text
ContractRepository
  register()
  findById()
  findByVersion()
  listVersions()

DomainObjectRepository
  save()
  findById()
  findByVersion()
  compareAndSet()

ExecutionRepository
  createTask()
  createAttempt()
  updateAttempt()

ResultRepository
  appendResult()
  findById()
  findByTask()

EvidenceRepository
  storeContent()
  findByHash()
  registerManifest()

AggregationRepository
  appendDecision()
  findDecision()

AuditRepository
  appendEvent()
  queryEvents()
```

### 6.3 事务边界

以下操作必须具备明确的一致性策略：

- 状态转换与状态转换事件。
- 验证结果保存与结果发布。
- 聚合决策保存与审计记录。
- 契约注册与注册事件。

跨存储系统不假设天然具备分布式事务。

可采用事务 Outbox 等机制保证持久化记录与事件发布之间的最终一致性。

---

## 7. 事件与审计架构

### 7.1 统一事件结构

事件至少包含：

```text
event_id
event_type
event_version
aggregate_type
aggregate_id
aggregate_version
actor
occurred_at
correlation_id
causation_id
payload
```

### 7.2 核心事件

- ContractRegistered
- ContractDeprecated
- ObjectValidated
- StateTransitioned
- VerificationTaskCreated
- VerificationAttemptStarted
- VerificationAttemptCompleted
- VerificationResultPublished
- EvidenceRegistered
- EvidenceValidated
- AggregationCompleted
- AggregationConflictDetected
- BaselineFrozen
- VerificationGateEvaluated

### 7.3 幂等要求

事件消费和命令执行必须支持幂等。

幂等键应结合操作类型、业务对象和请求标识生成。

重复请求不得重复创建逻辑上相同的结果记录。

### 7.4 审计要求

审计记录至少支持：

- 操作主体。
- 操作时间。
- 操作对象。
- 操作原因。
- 操作前后版本。
- 关联任务。
- 关联结果。
- 关联策略。
- 操作来源。

审计日志不得允许普通 Agent 或业务调用方修改。

---

## 8. 安全架构

### 8.1 权限分层

| 主体 | 允许操作 | 禁止操作 |
|---|---|---|
| Agent | 提交模型、提出验证请求、读取结果 | 直接伪造证明结论 |
| Contract Administrator | 注册和管理契约 | 修改历史契约版本 |
| Verification Operator | 创建任务、调度引擎 | 擅自提升结果可信度 |
| Evidence Validator | 执行证据校验 | 修改原始证据内容 |
| Aggregation Service | 执行聚合规则 | 绕过策略生成结论 |
| Governance Approver | 执行授权审批 | 修改历史证明结果 |
| Auditor | 查询审计和追溯 | 修改业务记录 |

### 8.2 关键安全边界

Agent 不得直接：

- 将 UNKNOWN 修改为 PROVED。
- 将 UNSUPPORTED 修改为 PROVED。
- 将无效证据修改为有效证据。
- 修改已经发布的 VerificationResult。
- 提升 TrustAssessment 等级。
- 绕过必要证明义务。
- 修改已冻结 Baseline。
- 修改已经注册的历史契约版本。

所有具有治理影响的操作必须经过权限和策略校验。

### 8.3 外部输入安全

必须防护：

- 恶意 Schema。
- 恶意 `$ref`。
- 超大对象和递归深度攻击。
- 不可信证明工件。
- 引擎输出注入。
- 路径穿越。
- 外部资源访问。
- 哈希算法降级。
- 事件重放。

---

## 9. 错误模型与可观测性

### 9.1 错误分类

| 错误类别 | 示例 |
|---|---|
| CONTRACT_ERROR | 契约缺失、版本不兼容 |
| SCHEMA_ERROR | Schema 无效、字段缺失 |
| REFERENCE_ERROR | 引用不存在、循环依赖 |
| DOMAIN_ERROR | 领域约束违反 |
| STATE_ERROR | 非法状态转换 |
| SEMANTIC_ERROR | 查询语义不明确 |
| EVIDENCE_ERROR | 证据缺失或校验失败 |
| AGGREGATION_ERROR | 聚合条件不完整 |
| ENGINE_ERROR | 引擎执行异常 |
| SECURITY_ERROR | 权限拒绝、输入攻击 |
| PERSISTENCE_ERROR | 持久化失败 |
| INTERNAL_ERROR | 未预期的内部错误 |

错误记录必须包含错误分类、错误代码、上下文、关联对象和可恢复性标识。

### 9.2 可观测性

系统至少提供：

- 结构化日志。
- 分布式追踪。
- 核心指标。
- 契约注册和解析统计。
- 对象校验成功率。
- 状态转换失败率。
- 引擎执行异常率。
- 证据校验失败率。
- 聚合冲突数量。
- 结果处理延迟。
- 事件积压情况。

不得将 UNKNOWN、TIMEOUT、UNSUPPORTED 等正常业务结果统一计为系统错误。

---

## 10. 部署架构与 MVP

### 10.1 部署形态

第一阶段采用模块化单体架构。

原因：

- 核心契约和领域模型尚处于工程落地阶段。
- 需要优先验证领域边界和契约执行逻辑。
- 避免过早引入分布式一致性和运维复杂度。

模块必须保持清晰边界，为后续拆分服务保留接口。

### 10.2 MVP 组件范围

P0 必须实现：

1. Contract Registry。
2. Schema Resolver。
3. Schema Validator。
4. Object Validator。
5. State Machine Engine。
6. Result Normalizer。
7. Semantic Mapping Engine。
8. 基础 Evidence Validator。
9. Aggregation Engine。
10. 持久化和审计能力。

### 10.3 MVP 暂缓内容

- 多节点分布式调度。
- 多租户复杂治理。
- 完整证明内核检查。
- 自动化可信执行环境。
- 高级证明策略优化。
- 复杂可视化分析。
- 全量外部引擎生态。

### 10.4 工程交付物

```text
modlattice-formal-verification/
├── specifications/
│   ├── core/
│   └── architecture/
├── contracts/
│   ├── common/
│   ├── model/
│   ├── semantic/
│   ├── property/
│   ├── obligation/
│   ├── execution/
│   ├── result/
│   ├── evidence/
│   └── governance/
├── state-machines/
├── rules/
│   ├── result-mapping/
│   └── aggregation/
├── src/
│   ├── domain/
│   ├── application/
│   ├── contract-infrastructure/
│   ├── integration/
│   ├── persistence/
│   └── interfaces/
├── tests/
│   ├── contract/
│   ├── domain/
│   ├── state-machine/
│   ├── semantic/
│   ├── evidence/
│   ├── aggregation/
│   └── integration/
└── examples/
```

该目录为逻辑结构建议，不代表已经创建或通过构建验证。

---

## 11. 前置契约审计清单

进入代码实现前，必须完成以下审计。

| 编号 | 审计事项 | 验收要求 |
|---|---|---|
| AUD-001 | 全部 Schema 文件清单 | 文件、标识和版本一致 |
| AUD-002 | 全部 `$ref` 引用 | 递归解析无缺失 |
| AUD-003 | 公共 Schema 命名 | 文件名和引用路径一致 |
| AUD-004 | Object Identity | 主键一致性由领域校验实现 |
| AUD-005 | Result Semantic Mapping | 支持 PENDING、UNKNOWN、ERROR |
| AUD-006 | Evidence 哈希规范 | 规范化、排除字段和算法明确 |
| AUD-007 | AggregationPolicy | ANY_ACCEPTABLE、QUORUM 的适用边界明确 |
| AUD-008 | 契约版本兼容性 | 有结构化兼容性检查 |
| AUD-009 | 状态机配置 | 状态、转换、Guard 可解析和可测试 |
| AUD-010 | 示例数据 | 所有示例通过对应校验 |
| AUD-011 | 证据验证边界 | 结构校验与密码学、证明检查分离 |
| AUD-012 | 结果映射 | SAT/UNSAT 与查询语义绑定 |

上述事项均属于待执行审计，不能因为已有设计文档就认定审计通过。

---

## 12. 架构决策记录

### FV-ARCH-ADR-001：采用模块化单体

决定：第一阶段采用模块化单体。

理由：优先验证领域和契约边界，避免提前承担分布式系统成本。

### FV-ARCH-ADR-002：JSON Schema Draft 2020-12

决定：机器对象结构契约采用 JSON Schema Draft 2020-12。

理由：具备标准化结构校验能力，适合作为跨语言契约基础。

### FV-ARCH-ADR-003：结构校验与领域校验分离

决定：Schema Validator 和 Object Validator 独立。

理由：结构正确不代表领域语义正确。

### FV-ARCH-ADR-004：状态机独立执行

决定：状态转换由独立 State Machine Engine 管理。

理由：避免业务服务散落状态判断逻辑。

### FV-ARCH-ADR-005：结果规范化与语义映射分离

决定：Result Normalizer 和 Semantic Mapping Engine 独立。

理由：引擎原始输出与领域结论具有不同语义层级。

### FV-ARCH-ADR-006：证据独立验证

决定：Evidence Validator 独立于结果映射和聚合。

理由：证据有效性不能替代逻辑正确性。

### FV-ARCH-ADR-007：聚合规则显式化

决定：聚合必须由版本化 AggregationPolicy 驱动。

理由：避免隐式业务逻辑或多数投票生成证明结论。

### FV-ARCH-ADR-008：不可变结果记录

决定：验证结果、聚合决策和审计事件采用追加式记录。

理由：保证历史结论可追溯。

### FV-ARCH-ADR-009：存储技术暂不冻结

决定：本规范不强制选择具体数据库、消息中间件或对象存储。

理由：先稳定领域存储接口和一致性要求。

### FV-ARCH-ADR-010：先实现单机闭环

决定：MVP 优先完成契约注册、对象校验、状态转换、结果映射、证据校验和聚合闭环。

理由：以可验证的最小工程闭环作为后续扩展基础。

---

## 13. 架构验收标准

| 编号 | 验收标准 | 优先级 |
|---|---|---|
| AC-001 | 核心组件职责和依赖边界明确 | P0 |
| AC-002 | 契约可注册、查询和版本化 | P0 |
| AC-003 | Schema 引用可递归解析 | P0 |
| AC-004 | 无效 Schema 能被拒绝 | P0 |
| AC-005 | 领域对象校验独立于 Schema 校验 | P0 |
| AC-006 | 状态机支持合法性检查和并发控制 | P0 |
| AC-007 | 引擎结果能够规范化 | P0 |
| AC-008 | 查询语义参与结果映射 | P0 |
| AC-009 | 证据能够独立校验 | P0 |
| AC-010 | 聚合过程可追溯 | P0 |
| AC-011 | 不允许多数投票生成证明结论 | P0 |
| AC-012 | 核心记录支持不可变和版本化 | P0 |
| AC-013 | 关键操作支持幂等 | P0 |
| AC-014 | 关键操作具有审计记录 | P0 |
| AC-015 | Agent 权限受到约束 | P0 |
| AC-016 | 错误分类和可观测性规范明确 | P1 |
| AC-017 | MVP 与后续扩展边界明确 | P0 |
| AC-018 | 前置契约审计清单完整 | P0 |

---

## 14. 实施路线图

建议按以下顺序推进：

| 阶段 | 工作内容 | 主要交付物 |
|---|---|---|
| Phase 0 | 前置契约审计 | Contract Audit Report |
| Phase 1 | 工程骨架和公共类型 | Domain Foundation |
| Phase 2 | 契约注册与 Schema 校验 | Contract Infrastructure |
| Phase 3 | 领域对象和状态机 | Domain Runtime |
| Phase 4 | 结果规范化与语义映射 | Result Processing |
| Phase 5 | 证据校验 | Evidence Runtime |
| Phase 6 | 结果聚合 | Aggregation Runtime |
| Phase 7 | 持久化、事件和审计 | Persistence & Audit |
| Phase 8 | 一致性测试与端到端验收 | MVP Acceptance Report |

每个阶段必须通过自身验收标准后才能进入下一阶段。

设计完成、代码编译通过、测试通过和形式化证明成立是不同层次的结论，不得相互替代。

---

## 15. 最终架构决议

本规范冻结以下架构方向：

1. 采用模块化单体作为第一阶段实现形态。
2. 以机器契约作为系统数据边界。
3. 采用结构校验、领域校验和语义校验分层架构。
4. 采用独立状态机执行器。
5. 采用结果规范化与语义映射分离架构。
6. 采用独立证据验证组件。
7. 采用显式、可追溯的聚合引擎。
8. 验证结果、证据和聚合决策采用不可变记录策略。
9. 数据库、消息中间件和具体语言暂不冻结。
10. 在进入正式代码实现前，必须完成第 11 章的契约审计。

**阶段结论：MLT-FV 核心契约设计阶段结束，正式进入机器契约工程化架构阶段。**

本规范只冻结工程架构，不代表任何组件已经实现或通过工程验收。