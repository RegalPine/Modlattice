# MLT-IMPL-01：工程实现基础阶段总体规划

**文档编号**：MLT-IMPL-01  
**文档名称**：工程实现基础阶段总体规划  
**所属项目**：Modlattice  
**阶段**：Implementation Foundation  
**文档状态**：规划基线  
**版本**：1.1（§7.7 两条移交阶段 2，见 §14 变更记录 CH-001）

---

## 1. 阶段背景

Modlattice 已完成两组正式设计工作：

- MLT-01 至 MLT-15：产品领域与系统规范。
- MLT-ARCH-001 至 MLT-ARCH-015：架构细化规范。

现阶段的主要任务是将规范和架构转化为可运行、可测试、可持续演进的软件系统。

本阶段不以代码数量或模块数量作为完成标准，而以建立可靠的工程实现基础为目标。

核心原则：

**先建立真实的领域内核，再建立模型运行时，最后贯通 Agent 到工程生成的完整主链。**

## 2. 阶段目标

### 2.1 总体目标

建立 Modlattice 的第一个可运行工程版本，具备：

1. 正式的 Rust 工程结构。
2. 清晰的领域模块边界。
3. 独立于 UI 和协议的 Domain Core。
4. 统一错误、身份和执行上下文。
5. Model Identity 和模型资产基础。
6. Schema 与 Model Runtime 最小实现。
7. SQLite Model Repository。
8. Revision、Version 和 Baseline。
9. Capability Registry 与 Executor。
10. TaskFlow 最小端到端验证基础。

### 2.2 阶段成果

阶段完成后应具备以下基础能力：

| 成果 | 具体内容 |
|---|---|
| 工程骨架 | 可构建、可测试的 Rust Workspace |
| 领域内核 | 核心领域对象与规则 |
| 模型基础 | Model Identity、Model Document |
| Schema Runtime | 结构校验和类型检查基础 |
| 模型仓库 | 模型持久化与查询 |
| 版本机制 | Revision、Version、Baseline |
| 能力执行 | Capability Registry、Executor |
| 测试体系 | 单元、集成和架构边界测试 |
| 验证案例 | TaskFlow 最小模型闭环 |

## 3. 工程实现原则

### 3.1 Specification First

正式规范是工程实现的业务依据。

代码不得自行创造与规范冲突的领域语义。发现规范缺失或存在歧义时，应记录问题，并通过正式决策更新规范。

### 3.2 Domain First

领域核心不依赖：

- REST Framework。
- MCP SDK。
- CLI Framework。
- Desktop Framework。
- 数据库实现。
- UI 组件。
- Agent 推理框架。

领域核心通过接口与外部基础设施协作。

### 3.3 Modular Monolith First

P0 使用模块化单体。

每个模块具有明确的：

- 领域职责。
- 公共接口。
- 内部实现。
- 依赖方向。
- 数据访问边界。
- 测试边界。

不因模块数量多而提前拆分微服务。

### 3.4 Testable by Design

核心领域行为必须能够脱离桌面端、网络和外部 Agent 独立测试。

### 3.5 Vertical Slice Delivery

每个阶段优先形成完整的纵向业务切片，而不是只建立大量空模块。

例如，模型创建必须贯通：

`Application Service → Domain Core → Repository → Persistence → Result`

### 3.6 Evidence-Based Implementation

每个关键实现阶段必须提供：

- 源代码。
- 自动化测试。
- 构建结果。
- 测试报告。
- 已知限制。
- 对应规范追踪关系。

不得把代码文件已经创建等同于功能实现完成。

---

## 4. 技术基础方向

以下是建议优先验证的技术方向，不代表所有依赖版本已经冻结。

| 领域 | 候选方向 | 决策状态 |
|---|---|---|
| 核心语言 | Rust | 优先方向 |
| 工程组织 | Cargo Workspace | 建议采用 |
| 序列化 | Serde + JSON | 优先方向 |
| 本地数据库 | SQLite | 架构基线候选 |
| 数据访问 | Rust SQLite 驱动及 Repository Adapter | 待 PoC |
| 错误处理 | 统一领域错误体系 | 必须实现 |
| 日志追踪 | 结构化日志与 tracing | 待验证依赖 |
| API | REST Adapter | 后续阶段接入 |
| MCP | MCP SDK Adapter | 后续阶段接入 |
| CLI | Rust CLI Adapter | 后续阶段接入 |
| 桌面端 | Tauri 等 | 后续验证 |

技术选型应优先考虑长期维护、跨平台能力、依赖规模、可测试性和实现复杂度。

---

## 5. 工程组织规划

### 5.1 工程根目录

建议采用：

```text
modlattice/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE
├── .gitignore
│
├── crates/
│   ├── modlattice-kernel/
│   ├── modlattice-common/
│   ├── modlattice-model/
│   ├── modlattice-schema/
│   ├── modlattice-repository/
│   ├── modlattice-capability/
│   ├── modlattice-application/
│   ├── modlattice-runtime/
│   ├── modlattice-storage-sqlite/
│   ├── modlattice-cli/
│   └── modlattice-server/
│
├── tests/
│   ├── architecture/
│   ├── integration/
│   └── golden-project/
│
├── examples/
│   └── taskflow/
│
├── docs/
│   ├── architecture/
│   ├── decisions/
│   ├── implementation/
│   └── testing/
│
└── scripts/
```

该目录是工程规划基线。具体 crate 是否拆分，应以实际依赖边界和代码规模为依据，避免为目录完整性制造空壳。

### 5.2 初始 Crate 职责

| Crate | 主要职责 |
|---|---|
| modlattice-kernel | 领域基础类型、标识和基础抽象 |
| modlattice-common | 通用非领域基础设施类型 |
| modlattice-model | Model、Revision、Version、Baseline |
| modlattice-schema | Meta-Model、Schema、类型系统和校验 |
| modlattice-repository | Repository Port 与持久化契约 |
| modlattice-capability | Capability Definition、Registry、Executor |
| modlattice-application | 应用服务与用例编排 |
| modlattice-runtime | 核心运行时装配 |
| modlattice-storage-sqlite | SQLite Repository Adapter |
| modlattice-cli | 命令行接入 |
| modlattice-server | 服务端接入 |

### 5.3 依赖方向

```text
modlattice-cli ───────────┐
modlattice-server ────────┤
                          v
                 modlattice-runtime
                          |
                          v
                 modlattice-application
                          |
             ┌────────────┴────────────┐
             v                         v
    modlattice-capability       Domain Crates
                                      |
                         ┌────────────┼────────────┐
                         v            v            v
                       model        schema       kernel

modlattice-storage-sqlite
          |
          v
modlattice-repository
```

补充约束：

- Domain Crates 不依赖 CLI、Server 或 UI。
- Repository Port 由领域或应用边界定义，具体归属在实现时保持唯一。
- SQLite Adapter 实现 Repository Port。
- Runtime 负责装配依赖，不承载领域业务规则。
- 禁止循环依赖。
- 公共依赖必须经过明确的依赖审查。

---

## 6. 实现阶段划分

本阶段划分为八个实施系列。

| 系列 | 名称 | 核心成果 |
|---|---|---|
| MLT-IMPL-01 | 工程实现基础规划 | 实施路线和治理基线 |
| MLT-IMPL-02 | Rust Workspace 与工程骨架 | 可构建工程结构 |
| MLT-IMPL-03 | Domain Kernel 与基础领域类型 | 领域内核 |
| MLT-IMPL-04 | Model Identity 与模型对象 | 模型资产基础 |
| MLT-IMPL-05 | Schema 与 Model Runtime | 模型运行时 |
| MLT-IMPL-06 | Model Repository 与版本机制 | 持久化和版本管理 |
| MLT-IMPL-07 | Capability Registry 与 Executor | 统一能力执行 |
| MLT-IMPL-08 | TaskFlow 最小闭环 | 可运行的端到端验证 |

每个系列均需要明确文档交付和代码交付的关系。

## 7. 各系列实施规划

### 7.1 MLT-IMPL-02：Rust Workspace 与工程骨架

目标：

- 创建 Cargo Workspace。
- 配置 Rust 工具链。
- 建立 Crate 结构。
- 统一依赖和版本管理。
- 建立格式化、Lint 和测试约定。
- 建立 CI 基础工作流。
- 建立架构依赖检查。

验收：

- Workspace 可以完整构建。
- 所有初始 Crate 可以独立编译。
- `cargo fmt --check` 通过。
- `cargo clippy` 基础检查通过。
- `cargo test` 能够执行。
- CI 能够重复执行相同检查。

### 7.2 MLT-IMPL-03：Domain Kernel 与基础领域类型

目标：

建立 Modlattice 的领域内核。

重点对象：

- DomainError。
- DomainResult。
- AssetId。
- ModelId。
- SchemaId。
- ProjectId。
- RevisionId。
- VersionId。
- BaselineId。
- DomainEvent。
- Domain Validation Result。

验收：

- 核心身份类型具有明确语义。
- 错误类型可分类和传播。
- 领域事件具有稳定结构。
- 不依赖数据库和协议框架。
- 核心类型具备序列化和测试能力。

### 7.3 MLT-IMPL-04：Model Identity 与模型对象

目标：

建立五层模型体系的最小可实现模型基础。

重点内容：

- Model Identity。
- Model Type。
- Model Element。
- Model Relationship。
- Model Document。
- Model Metadata。
- Model Reference。
- Model Revision Metadata。

验收：

- 模型身份稳定。
- 模型名称和路径不参与身份定义。
- 模型元素具备稳定身份。
- 关系能够引用正式元素。
- 模型内容可规范化序列化。

### 7.4 MLT-IMPL-05：Schema 与 Model Runtime

目标：

建立正式 Schema 驱动的模型运行时。

重点内容：

- Meta-Model Definition。
- Schema Definition。
- Type Definition。
- Constraint Definition。
- Schema Registry。
- Schema Resolver。
- Model Parser。
- Type Checker。
- Validation Engine。
- Model Serializer。

验收：

- Schema 可以被加载和解析。
- 模型实例可以依据 Schema 校验。
- 类型错误能够定位。
- 引用错误能够识别。
- 语义约束可以独立扩展。
- Schema 版本能够被模型引用。

### 7.5 MLT-IMPL-06：Model Repository 与版本机制

目标：

建立正式模型资产存储机制。

重点内容：

- ModelRepository Port。
- SQLite Adapter。
- Model Document Storage。
- Revision。
- Version。
- Baseline。
- Optimistic Concurrency。
- Content Hash。
- Repository Recovery。

验收：

- 模型可以创建、读取和更新。
- 更新能够产生 Revision。
- Version 能够引用指定 Revision。
- Baseline 能够固定模型及其依赖。
- 并发冲突可以检测。
- 数据库和文件资产不一致可以发现。

### 7.6 MLT-IMPL-07：Capability Registry 与 Executor

目标：

建立统一领域能力执行机制。

重点内容：

- Capability Definition。
- Capability Registry。
- Capability Input/Output Schema。
- Capability Executor。
- ExecutionContext。
- ExecutionRecord。
- Permission Check Port。
- Idempotency。
- Execution Result。
- Unified Error Mapping。

验收：

- 能力可以注册和发现。
- 输入参数可以依据 Schema 校验。
- 能力调用产生 Execution Record。
- 执行结果具有统一结构。
- 错误具有稳定分类。
- 适配器不能绕过统一执行入口。

### 7.7 MLT-IMPL-08：TaskFlow 最小闭环

目标：

通过真实工程运行验证此前实现。

首期范围：

1. 导入 TaskFlow 最小需求。
2. 创建 Requirement Model。（**由阶段 2 承接**，M1 评审判定，见 §14 CH-001）
3. 创建 Domain Model。
4. 加载 Schema。
5. 验证 Model。
6. 保存模型。
7. 创建 Revision。
8. 创建 Baseline。（Baseline **机制**仍属本阶段必须交付且已验证（§11 第 6 项）；其在 TaskFlow 示例内的**端到端场景**由阶段 2 承接，见 §14 CH-001）
9. 通过 Capability Executor 调用上述能力。
10. 输出完整执行记录。

本系列首先验证需求到模型的闭环，不要求一次性实现完整工程生成。

工程生成部分应在基础模型和仓库机制稳定后，作为下一阶段重点扩展。

本节第 2、8 两条的范围已经 M1 评审变更治理调整：阶段 1 交付的 TaskFlow Golden Project 只覆盖
Project 与 Task 两种 Domain Model（与《MLT-IMPL-08》§6/§7/§11.3 的场景集和其 §16（L567）「扩展
Requirement Model 和 Domain Model 属后续阶段」一致），Requirement Model 的创建与 Baseline 的
端到端场景归入阶段 2。该调整只改变**阶段划分**，不改变任何已冻结的领域语义、状态词表或对外契约：
`ModelLayer::Requirement`、`ModelBaseline` / `BaselineMember`、`VersionRepository` /
`BaselineRepository` 端口与 SQLite 实现均已在阶段 1 实现并持有测试证据（见 §14 CH-001）。
本处不回写则阶段 1 出口与 IMPL-08 出口互相矛盾；处置记录与影响分析见本文 §14 与《Modlattice 分阶段实现
计划》§4.1 F7 行。

---

## 8. 测试体系

### 8.1 测试分层

| 测试层级 | 目标 |
|---|---|
| Unit Test | 领域规则和算法 |
| Component Test | 单个模块行为 |
| Integration Test | 模块协作和存储 |
| Contract Test | Schema 与 Capability 契约 |
| Architecture Test | 模块依赖和边界 |
| Golden Project Test | 端到端行为 |

### 8.2 关键质量门禁

每个合并到主分支的实现至少满足：

- 可编译。
- 格式检查通过。
- 静态检查通过。
- 对应自动化测试通过。
- 关键领域规则具有测试覆盖。
- 没有未经批准的依赖边界破坏。

### 8.3 测试证据

测试结果必须关联：

- commit_id。
- crate/module。
- test_suite。
- execution_id。
- test_status。
- timestamp。
- 失败详情。

不得仅依赖开发者手工说明作为验收证据。

---

## 9. 工程治理

### 9.1 规范追踪

每个重要实现模块必须关联：

- MLT 领域规范。
- MLT-ARCH 架构规范。
- 对应 ADR。
- 测试用例。
- 实现状态。

### 9.2 实现状态

统一使用：

| 状态 | 含义 |
|---|---|
| NOT_STARTED | 尚未开始 |
| IN_DESIGN | 实现设计中 |
| IN_PROGRESS | 正在实现 |
| IMPLEMENTED | 已完成代码实现 |
| TESTED | 自动化测试通过 |
| VERIFIED | 验收证据完整 |
| BLOCKED | 存在阻塞 |

`IMPLEMENTED` 不等于 `TESTED`，`TESTED` 也不自动等于 `VERIFIED`。

### 9.3 变更治理

当实现过程中发现架构问题时：

1. 记录实际问题。
2. 分析受影响的领域规范。
3. 判断是否需要新增或更新 ADR。
4. 评估历史资产和接口兼容性。
5. 完成决策后再调整实现。
6. 同步更新追踪关系和测试。

禁止通过代码实现悄悄改变已经冻结的领域语义。

---

## 10. 阶段边界

### 10.1 本阶段必须完成

- 工程骨架。
- Domain Kernel。
- Model Identity。
- 基础 Model Runtime。
- Schema Runtime 最小能力。
- Model Repository。
- Revision、Version、Baseline。
- Capability Registry。
- Capability Executor。
- TaskFlow 最小模型闭环。

### 10.2 本阶段暂不要求

- 完整桌面 UI。
- 完整 Web UI。
- 完整 Agent Runtime。
- 全量 MCP Tools。
- 复杂多租户管理。
- 分布式 Worker 集群。
- 通用编程语言编译器。
- 全量 Prototype 生态。
- 完整工程生成和增量演进。

这些内容必须建立在已经验证的基础能力之上。

---

## 11. 阶段完成标准

满足以下条件，才可以宣布 Implementation Foundation 完成：

1. Rust Workspace 能够稳定构建。
2. 领域内核可以独立测试。
3. Model Identity 和核心模型对象已经实现。
4. Schema Runtime 可以完成基础模型校验。
5. SQLite Repository 可以管理模型资产。
6. Revision、Version 和 Baseline 机制可以实际运行。
7. Capability Executor 可以统一执行正式能力。
8. TaskFlow 最小模型闭环可以实际运行。
9. 关键测试具有可复核证据。
10. 实际实现与冻结规范不存在未处理的重大冲突。

---

## 12. 后续阶段衔接

Implementation Foundation 完成后，建议进入：

**Modlattice Core Engineering：核心工程能力实现阶段。**

重点扩展：

- Requirement Intelligence。
- 完整 Model Engineering。
- Model Mapping。
- Prototype Registry。
- Prototype Runtime。
- Prototype Mapping。
- Generation Engine。
- Workspace Synchronization。
- Artifact Traceability。
- Verification Runtime。
- Agent 与 MCP 集成。

后续阶段应以真实 TaskFlow 工程生成作为核心验收目标，逐步完成：

`Requirement → Model → Prototype → Project`

---

## 13. 最终结论

MLT-IMPL 阶段采用规范驱动、领域优先、模块化单体和纵向切片交付方式。

第一目标不是实现一个拥有大量 API 和工具的空壳平台，而是建立一个能够正确表达、存储、验证和追踪模型资产的真实系统。

**工程实现顺序：**

`Rust Workspace → Domain Kernel → Model Identity → Schema Runtime → Model Repository → Capability Executor → TaskFlow Model Closure`

只有基础模型闭环经过实际运行和验证，Modlattice 才真正从架构设计进入工程实现。

---

## 14. 变更记录

本节按《MLT-BASE-06》§14 基线变更治理登记对本规划的偏离。变更类型取 BASE-06 §14.1 词表
（Editorial / Clarification / Compatible / Breaking / Strategic）；非 Editorial 变更必须逐项
填写 BASE-06 §14.3 要求的七个字段。

### CH-001：§7.7 首期范围第 2、8 两条的阶段归属调整

| 字段 | 内容 |
|---|---|
| 编号 / 日期 | CH-001 / 2026-12-19（M1 评审） |
| 变更类型 | **Compatible**（只调阶段划分，不改语义与契约；按 BASE-06 §14.2 走完提案→影响分析→受影响规范→评审→规范更新→版本更新全链） |
| 变更原因 | 阶段 1 交付时出现三套文本对同一段范围的不同要求：本文 §7.7 第十条要求示例闭环包含 Requirement Model 与 Baseline；《MLT-IMPL-08》§6/§7/§11.3 无对应条目且 §16（L567）把 Requirement / Domain Model 扩展列为后续阶段；《Modlattice 分阶段实现计划》F7 段明令「领域对象仅 Project + Task」并以 IMPL-08 §14 为出口。F7 按 IMPL-08 范围交付后，该冲突于出口对账时暴露（RISK-LEDGER R-16），需评审而非由实现单方面解释 |
| 受影响规范 | MLT-IMPL-01 §7.7（本节）、§11 第 6 项（**不变**，仍要求三机制可实际运行）；《Modlattice 分阶段实现计划》§4.1 F7 行、§5 阶段 2 任务表、§13.2 M1；MLT-IMPL-08（**不改文本**，仅回指其 §16 既有口径）；docs/adr/RISK-LEDGER.md R-16 |
| 跨规范影响分析 | 代码侧零影响：`ModelLayer::Requirement` 已存在且不被示例使用（F3 内联 `generic_channel_carries_out_of_vocabulary_status` 证明通用创建通道不绑业务词表）；Baseline 机制在 F3 领域层与 F5 `sqlite_repository.rs::baseline_freezes_member_revisions` / `baseline_membership` 已持有证据，仅无能力入口与示例场景；因此不需要新增能力、表结构或端口，也不需要重跑已绿的八 crate 测试以外的基线 |
| 兼容性影响 | 向后兼容：不删除任何已交付能力与测试；阶段 1 出口判定由「§11 十条 + §14 十二条」保持不变，仅是 §7.7 的两条不再计入阶段 1 缺项。已发布的 F7 证据文档不回溯重写，只在原表上追加裁决结果 |
| 追踪矩阵更新 | F7-evidence.md 的 §7.7 表（第 2、8、9 项）与 §11 表（第 10 项由「有条件通过」改为「通过」）；GOLDEN-PROJECT-REPORT.md §0 / §7；分阶段计划 §4.1 F7 行与 §13.2 M1 行；RISK-LEDGER R-16 改为已裁决 |
| 新基线版本 | 本文 1.0 → **1.1** |
| 阶段 2 承接项 | ① `taskflow.requirement` 类型注册与 Requirement Model 创建用例；② TaskFlow 示例内的 Baseline 场景（含对应 GP 断言与验收表重跑）；已写入《Modlattice 分阶段实现计划》§5 阶段 2 任务表 |
| 证据 | 裁决前事实：`modlattice/docs/implementation/F7-evidence.md`（`commit_id=b99378a`、`execution_id=EXEC-b99378a-68707-153426`、808 passed / 0 failed）与 `GOLDEN-PROJECT-REPORT.md` §7；裁决本身属文档变更，无代码变更，故不需重新取测试证据（门禁已在最终 HEAD 复跑为绿，见报告 §9） |