# MLT-ARCH-015：架构决策记录与技术 PoC 验证计划

**文档编号**：MLT-ARCH-015  
**文档名称**：架构决策记录与技术 PoC 验证计划  
**所属项目**：Modlattice  
**架构阶段**：Architecture Refinement  
**文档状态**：架构设计基线  
**版本**：1.0

---

## 1. 目标与范围

本规范汇总 Modlattice 架构细化阶段形成的关键架构决策，识别尚未冻结的技术选型、实现风险和验证任务，建立 Architecture Decision Record（ADR）与 Proof of Concept（PoC）治理机制。

本阶段的目标不是继续扩展架构设计，而是将 MLT-ARCH-001 至 MLT-ARCH-014 的架构方案转化为可验证、可实施的工程决策。

核心目标：

1. 明确已经确定的架构约束。
2. 区分架构决策、技术候选和待验证假设。
3. 建立 ADR 生命周期和变更机制。
4. 建立分层 PoC 验证计划。
5. 确定 P0 技术实现的进入条件。
6. 使用 Golden Project 验证端到端架构可行性。

本规范不代表所有候选技术已经完成验证，也不代表 Golden Project 已经实际生成和运行。

---

## 2. 决策治理原则

### 2.1 Architecture Decision First

重大架构选择必须记录决策依据、备选方案、影响范围和验证证据。

不得仅凭技术偏好或单个 Demo 的成功结果冻结基础架构。

### 2.2 Separate Constraints and Choices

必须区分三类内容：

| 类型 | 含义 | 治理方式 |
|---|---|---|
| Architecture Constraint | 必须遵守的架构约束 | 通过 ADR 或基线变更修改 |
| Technology Candidate | 可供选择的技术方案 | 通过 PoC 比较 |
| Implementation Detail | 具体实现细节 | 在实现设计中确定 |

### 2.3 Evidence-Based Decision

技术决策必须具备可复核证据：

- 测试代码。
- 测试报告。
- 性能数据。
- 兼容性结果。
- 安全验证结果。
- 资源使用数据。
- 实际工程生成结果。
- 运维和恢复测试记录。

未经验证的判断必须标记为假设或待验证事项。

### 2.4 Reversible Decisions

优先采用低成本、可替换的技术决策。

对影响领域模型、资产格式、Schema 语义和生成结果的基础决策，应采取更严格的兼容性和迁移治理。

### 2.5 Architecture Consistency

任何技术选择不得破坏以下不变量：

- Model First。
- Requirement Traceability。
- Agent Native。
- MCP Standardized。
- Schema Governed。
- Template Driven。
- Deterministic Generation。
- Incremental Evolution。
- Verifiable Delivery。

---

## 3. 当前架构基线

### 3.1 已确定的架构方向

| 编号 | 架构方向 | 基线 |
|---|---|---|
| A-001 | 产品核心定位 | AI-Native Model-Driven Software Engineering Platform |
| A-002 | 核心主链 | Requirement → Model → Prototype → Project |
| A-003 | 模型体系 | 五层模型体系 |
| A-004 | 领域内核 | Domain Kernel + Unified Model Runtime |
| A-005 | Schema 体系 | Meta-Model → Schema → Model Instance |
| A-006 | 模型仓库 | Model Repository 统一管理模型资产 |
| A-007 | 能力架构 | Capability Registry + Capability Executor |
| A-008 | Agent 架构 | Agent Runtime 可选，外部 Agent 优先 |
| A-009 | MCP 定位 | 标准化能力访问协议，不是产品主体 |
| A-010 | Prototype | 正式版本化工程原型资产 |
| A-011 | Generation | Mapping 驱动的工程生成 |
| A-012 | Workspace | 独立工程操作边界 |
| A-013 | Traceability | 资产、执行和 Evidence 统一追踪 |
| A-014 | Security | Principal + RBAC/ABAC + Approval + Audit |
| A-015 | Deployment | Shared Domain Core + Deployment Adapter |
| A-016 | System Architecture | Modular Monolith First |
| A-017 | Protocol | REST、CLI、MCP 共享 Capability |

以上属于架构方向基线，不意味着具体技术实现已经完成。

### 3.2 关键边界

必须保持以下概念边界：

| 概念 | 职责 |
|---|---|
| Model Mapping | 模型语义转换 |
| Prototype Mapping | 模型到工程结构的映射 |
| Generation | 一次工程生成活动 |
| Project | 持续存在的工程资产 |
| Validation | 检查模型或数据是否符合规则 |
| Verification | 检查工程或系统是否满足要求 |
| Capability Registry | 能力元数据管理 |
| Capability Executor | 统一能力执行 |
| MCP Gateway | 协议接入与适配 |
| Prototype Registry | 工程原型资产管理 |

---

## 4. ADR 治理机制

### 4.1 ADR 结构

每项架构决策采用统一记录结构：

```text
ADR
├── ADR ID
├── Title
├── Status
├── Context
├── Decision Drivers
├── Considered Options
├── Decision
├── Rationale
├── Consequences
├── Risks
├── Validation Evidence
├── Related Documents
└── Supersedes / Superseded By
```

### 4.2 ADR 状态

| 状态 | 含义 |
|---|---|
| PROPOSED | 已提出，尚未批准 |
| ACCEPTED | 已正式接受 |
| REJECTED | 已明确拒绝 |
| DEFERRED | 暂缓决策 |
| SUPERSEDED | 已被新决策替代 |

ADR 状态必须明确，不允许将候选方案直接写为 ACCEPTED。

### 4.3 ADR 变更规则

1. 已接受 ADR 不允许无记录地修改。
2. 架构方向发生变化时必须创建新 ADR。
3. 新 ADR 应引用被替代的旧 ADR。
4. 领域语义、模型格式和资产身份发生变化时，必须分析历史资产兼容性。
5. ADR 必须关联受影响的规范和实现模块。
6. 重要决策必须经过相应 PoC 或明确记录免验证理由。

### 4.4 ADR 编号建议

统一使用：

`MLT-ADR-NNN`

建议首批 ADR：

| 编号 | 主题 |
|---|---|
| MLT-ADR-001 | 系统总体架构与模块化单体 |
| MLT-ADR-002 | 核心领域模型与资产身份 |
| MLT-ADR-003 | Schema 表达与运行时 |
| MLT-ADR-004 | 模型仓库与版本存储 |
| MLT-ADR-005 | Capability 与应用服务边界 |
| MLT-ADR-006 | Agent 与 MCP 接入架构 |
| MLT-ADR-007 | Prototype Package 与 Registry |
| MLT-ADR-008 | Prototype Mapping 与 Generation Engine |
| MLT-ADR-009 | Workspace 与增量同步 |
| MLT-ADR-010 | Traceability 与 Evidence |
| MLT-ADR-011 | 身份、安全与执行隔离 |
| MLT-ADR-012 | Local 与 Server 部署结构 |
| MLT-ADR-013 | REST、CLI 与 MCP 契约 |
| MLT-ADR-014 | 本地与服务端存储技术 |
| MLT-ADR-015 | 执行隔离与 Worker 技术 |

以下为阶段 1（Implementation Foundation）按 §4.3 变更治理新增的编号，由 `MLT-IMPL-01` §9.3 与《Modlattice 分阶段实现计划》§12.4 触发回写：

| 编号 | 主题 |
|---|---|
| MLT-ADR-016 | 执行模型：核心链全同步 trait 与 async 引入边界 |
| MLT-ADR-017 | 规范化序列化与内容摘要口径 |
| MLT-ADR-018 | Schema/Model 运行时执行组件归属与类型系统 interim 口径 |

B02 按根 `docs/adr/index.md` 的唯一编号登记补齐阶段 4 历史编号并收口双目录冲突；新主题经全局查重后登记如下：

| 编号 | 主题 |
|---|---|
| MLT-ADR-019 | Template Engine 选型（根目录历史记录保留） |
| MLT-ADR-020 | Generation Journal 内存承载历史记录（现由 ADR-009 JSONL 方向替代） |
| MLT-ADR-021 | rmcp 版本冻结（原实施目录 ADR-019） |
| MLT-ADR-022 | Embedded stdio 与 Remote MCP P0（原实施目录 ADR-020） |
| MLT-ADR-023 | 独立 model.revision.create 与模型实例／类型发现语义（B05 建档，ACCEPTED；三协议接线待 B08） |
| MLT-ADR-024 | 类型、生成前置、Ownership 与能力入口统一（B05 建档，ACCEPTED 限类型全集语义；生成前置与 Ownership 执行落地待 B06） |

FV 轨道（MLT-PLAN-FV-001 FV-P0）经全局查重后新增：

| 编号 | 主题 |
|---|---|
| MLT-ADR-025 | FV 与平台权威口径对齐（FV-P0 建档，PROPOSED） |
| MLT-ADR-026 | FV 工程落点与存储收敛（FV-P0 建档，PROPOSED） |
| MLT-ADR-027 | FV 实现语言与技术选型冻结（FV-P3 FVP3-11 建档，ACCEPTED） |
| MLT-ADR-028 | FV 引擎适配落点与进程端口倒置（FV-P4 FVP4-04/05/06 建档，ACCEPTED） |

MODEL 轨道（MLT-PLAN-MODEL-001 MODEL-P0）经全局查重后新增：

| 编号 | 主题 |
|---|---|
| MLT-ADR-029 | MODEL 轨道与平台/FV 权威口径对齐（MODEL-P0 MDP0-03 建档，ACCEPTED） |
| MLT-ADR-030 | MODEL 轨道工程落点与 crate 归并原则（MODEL-P0 MDP0-04 建档，ACCEPTED） |

验收门禁治理（MLT-PLAN 主计划 §五 B12）经全局查重后新增：

| 编号 | 主题 |
|---|---|
| MLT-ADR-031 | 验收外部 job 记录路径补齐与分级闭合原则（B12 门禁治理建档，PROPOSED） |

根与实施目录共用唯一登记表，实施 ADR-006 为标明所属主记录的历史补充，不能作为第二份同编号主记录。历史 PoC 仍按其原始 PROPOSED／DEFERRED 分级；后续实施 ACCEPTED 必须单独关联 Implementation Evidence。Embedded 和 Remote 都属于现行完整 P0。缺 PG／Linux／Desktop 实测时对应维度保持 BLOCKED，不把选型声明当验证。

以上是 ADR 目录，不代表所有 ADR 已经逐项批准。

### 4.5 决策与证据台账

以下为首批待核验记录。各项正式状态须由决策负责人登记，现阶段没有关联证据的项目保留为 PROPOSED。

| ADR | 决策范围 | 状态 | 验证依据 |
|---|---|---|---|
| MLT-ADR-001 | 模块化单体与依赖方向 | PROPOSED | POC-01 模块依赖与独立测试 |
| MLT-ADR-003 | Schema 表达与运行时 | PROPOSED | POC-02 类型与约束样例 |
| MLT-ADR-004 | 仓库与版本存储 | PROPOSED | POC-03 提交、冲突和恢复 |
| MLT-ADR-005 | 能力执行边界 | PROPOSED | POC-01 调用链与契约测试 |
| MLT-ADR-008 | 映射与生成 | PROPOSED | POC-04 可复现生成 |
| MLT-ADR-009 | Workspace 增量同步 | PROPOSED | POC-06 中断与冲突场景 |

批准时补录负责人、日期、实际证据位置、结论和受影响文档。未执行的 PoC 保持待验证。架构方向约束继续由对应规范管理。

---

## 5. 技术选型候选矩阵

### 5.1 核心运行时

| 技术方向 | 候选方案 | 主要验证内容 |
|---|---|---|
| 核心语言 | Rust | 领域建模、运行时性能、跨平台 |
| 桌面宿主 | Tauri 等 | 生命周期、IPC、文件访问 |
| 服务端运行时 | Rust 服务端框架候选 | 并发、API、任务执行 |
| 序列化 | JSON | 模型表达与规范化 |
| Schema 基础 | JSON Schema 等 | 结构约束、兼容性和扩展 |
| CLI | Rust CLI 生态候选 | 命令结构、自动化输出 |

Rust 是值得优先验证的核心实现方向，但具体框架与依赖版本仍需 PoC 确认。

### 5.2 数据存储

| 领域 | 候选方案 | 主要验证内容 |
|---|---|---|
| Local Metadata | SQLite | 事务、并发、迁移 |
| Server Metadata | PostgreSQL | 多用户并发、租户隔离 |
| Model Assets | 文件系统 | 原子写入、哈希和恢复 |
| Server Assets | 对象存储或文件存储 | 一致性、扩展性 |
| Search Index | SQLite 索引起步 | 模型检索和关系查询 |

P0 不引入图数据库作为 Traceability 的必要依赖。

### 5.3 Agent 与 MCP

验证内容：

- MCP SDK 的成熟度与协议兼容性。
- Tools、Resources、Prompts 的暴露方式。
- Schema 转换和错误映射。
- Local 与 Remote MCP 部署。
- 认证、授权和调用审计。
- 工具发现与能力版本兼容。

不得将某个 MCP SDK 的内部数据结构作为 Modlattice 的领域数据模型。

### 5.4 工程生成

重点验证：

- Manifest 解析。
- Prototype Package 完整性。
- Mapping Rule 执行。
- 模板渲染。
- Generation Plan。
- Dry Run。
- 文件冲突检测。
- SAFE_UPDATE。
- Generation Journal。
- 可复现生成。

首期不追求通用编程语言编译器能力。

### 5.5 执行隔离

候选方向：

- 本地受控子进程。
- 服务端独立 Worker。
- 容器执行。
- 受限文件系统。
- 受限网络。
- 资源配额与超时控制。

PoC 必须覆盖恶意或异常输入、路径逃逸、任务中断和资源耗尽等情况，不能只验证正常构建成功。

---

## 6. PoC 总体计划

PoC 以架构风险和实现依赖为排序依据，不以技术新颖性为优先级。

建议分为六组：

| PoC 组 | 主题 | 主要目标 |
|---|---|---|
| POC-01 | Domain Core | 验证领域核心和模块边界 |
| POC-02 | Model & Schema Runtime | 验证模型表达、Schema 和运行时 |
| POC-03 | Repository & Traceability | 验证资产持久化、版本和追踪 |
| POC-04 | Prototype & Generation | 验证模型到工程的转换 |
| POC-05 | Agent & MCP | 验证 Agent 访问正式领域能力 |
| POC-06 | Workspace & Execution | 验证工程操作安全和可恢复性 |

六组 PoC 共同支撑端到端 Golden Project，而不是彼此孤立的技术 Demo。

---

## 7. POC-01：Domain Core

### 7.1 验证目标

验证 Rust 领域内核能否在不依赖具体 UI、HTTP、MCP 或数据库实现的情况下，提供统一领域能力。

### 7.2 验证内容

1. 定义 Domain Kernel。
2. 定义 Model、Schema、Prototype、Project 等核心领域对象。
3. 实现 Application Service 与 Domain Service。
4. 实现统一错误模型。
5. 实现领域事件。
6. 验证模块依赖边界。
7. 验证领域核心独立单元测试。

### 7.3 验收标准

- 领域核心不依赖 REST、CLI 或 MCP。
- 领域规则不直接依赖数据库。
- 应用服务能够组合多个领域能力。
- 领域错误具有稳定分类。
- 关键不变量可通过自动化测试验证。

---

## 8. POC-02：Model & Schema Runtime

### 8.1 验证目标

验证 Modlattice 模型体系能否通过正式 Schema 驱动，而不是通过硬编码 JSON 结构或自由文本 Prompt 实现。

### 8.2 验证内容

1. 定义 Meta-Model。
2. 定义 Schema Definition。
3. 定义 Model Instance。
4. 实现 JSON 解析和规范化序列化。
5. 实现类型检查。
6. 实现引用解析。
7. 实现结构约束和语义约束。
8. 实现 Schema 兼容性检查。
9. 实现模型版本与 Schema 版本绑定。

### 8.3 验收标准

- 同一 Schema 能够校验多个模型实例。
- 不合法结构能够给出可定位错误。
- 跨模型引用能够被解析和验证。
- Schema 版本变化不会静默改变历史模型语义。
- Model Identity 不依赖文件路径和显示名称。

---

## 9. POC-03：Repository & Traceability

### 9.1 验证目标

验证模型资产持久化、版本管理、Baseline 和追踪关系能够可靠协作。

### 9.2 验证内容

1. SQLite 元数据仓库。
2. 文件系统模型资产存储。
3. Revision、Version、Baseline。
4. 乐观并发控制。
5. 文件哈希与完整性检查。
6. 数据库与文件写入协调。
7. TraceRelationship。
8. Execution Record。
9. Evidence Registry。
10. 备份与恢复。

### 9.3 验收标准

- 模型变更产生可追踪 Revision。
- Baseline 能够固定模型和 Schema 依赖。
- 并发更新冲突能够被识别。
- 数据库与文件不一致能够被检测。
- 追踪查询能够从 Requirement 找到对应 Model 和 Artifact。
- Evidence 能够关联执行活动与验证结果。

---

## 10. POC-04：Prototype & Generation

### 10.1 验证目标

验证正式模型能否通过 Prototype 和 Mapping 转化为可运行工程。

这是 Modlattice 最核心、风险最高的技术 PoC 之一。

### 10.2 验证内容

1. Prototype Manifest。
2. Prototype Package。
3. Prototype Registry。
4. Prototype Version。
5. Prototype Compatibility Checker。
6. Prototype Mapping Definition。
7. Mapping Rule Runtime。
8. Generation Planner。
9. Template Engine。
10. Artifact Writer。
11. Generation Journal。
12. 增量生成与冲突处理。

### 10.3 验收标准

- 相同输入 Baseline 和版本依赖能够产生一致生成计划。
- Mapping 能够明确解释模型元素到工程 Artifact 的关系。
- Dry Run 不修改目标 Workspace。
- SAFE_UPDATE 不无条件覆盖用户修改。
- 生成失败能够记录状态并恢复。
- 每个生成 Artifact 能够追踪到模型、Mapping 和 Prototype。
- 生成工程能够进入实际构建和测试阶段。

### 10.4 核心验证问题

PoC 必须回答：

**Modlattice 是否真正实现了模型驱动工程生成，而不是在模型外部再次调用 AI 直接编写项目代码？**

如果工程结构、代码内容和生成行为无法由 Model、Prototype、Mapping 和 Generator 的正式输入解释，则该 PoC 不通过。

---

## 11. POC-05：Agent & MCP

### 11.1 验证目标

验证 AI Agent 能否通过 MCP 调用正式领域能力，完成需求理解、建模、验证和工程生成协调。

### 11.2 验证内容

1. Capability Registry。
2. Capability Executor。
3. MCP Tools。
4. MCP Resources。
5. MCP Prompts。
6. Input/Output Schema 映射。
7. 身份与权限上下文。
8. 高风险审批。
9. 执行状态查询。
10. 错误与审计关联。

### 11.3 验收标准

- Agent 能发现正式能力。
- Agent 能依据输入 Schema 构造请求。
- 不合法请求被核心服务拒绝。
- MCP 不绕过 Capability Executor。
- 高风险操作不能通过工具调用绕过审批。
- Agent 能够读取执行结果并继续协调后续任务。
- 每次工具调用具有可追踪身份与执行记录。

### 11.4 核心验证问题

Agent 是否真正调用了 Modlattice 的正式领域能力，而不是仅把 MCP 当作通用命令执行器或文件写入接口？

---

## 12. POC-06：Workspace & Execution

### 12.1 验证目标

验证 Modlattice 能否安全地操作真实工程目录，并完成可恢复的生成、构建和测试任务。

### 12.2 验证内容

1. Workspace Root 管理。
2. 路径规范化。
3. 符号链接处理。
4. Artifact Ownership。
5. File Scanner。
6. Diff Analyzer。
7. Synchronization Plan。
8. SAFE_UPDATE。
9. Execution Provider。
10. 超时和取消。
11. 失败恢复。
12. 服务端隔离 Worker。

### 12.3 验收标准

- 无法访问未授权 Workspace。
- 路径逃逸能够被阻止。
- 用户修改文件不会被无条件覆盖。
- 任务执行过程能够审计。
- 超时和取消能够反映真实状态。
- 执行中断后可以识别和恢复。
- 服务端不同租户的执行资产互不可见。
- 不可信工程代码不会获得无约束宿主机访问权限。

---

## 13. Golden Project 端到端验证

### 13.1 验证目标

使用 TaskFlow 作为统一验证案例，验证整个 Modlattice 架构是否能够完成：

`Requirement → Model → Prototype → Project`

### 13.2 验证流程

```text
TaskFlow Requirement Document
            |
            v
Requirement Understanding
            |
            v
Requirement Model
            |
            v
Domain Model
            |
            v
Software Model
            |
            v
Implementation Model
            |
            v
Model Validation
            |
            v
Baseline Creation
            |
            v
Prototype Selection
            |
            v
Prototype Mapping
            |
            v
Generation Plan
            |
            v
Project Generation
            |
            v
Build & Test
            |
            v
Verification & Evidence
            |
            v
Incremental Evolution
```

### 13.3 验证内容

**阶段一：需求理解**

- 导入 TaskFlow 需求文档。
- 解析功能需求与非功能需求。
- 识别歧义和未决事项。
- 生成可追踪 Requirement Model。

**阶段二：模型工程**

- 创建 Domain Model。
- 创建 Software Model。
- 创建 Implementation Model。
- 完成 Schema 校验。
- 创建正式 Baseline。

**阶段三：工程原型**

- 发现并选择 Prototype。
- 验证 Prototype 兼容性。
- 验证 Prototype Mapping。
- 固定 Prototype 和 Mapping 版本。

**阶段四：工程生成**

- 生成 Generation Plan。
- 执行 Dry Run。
- 执行正式生成。
- 记录 Artifact Trace。
- 生成 Project Workspace。

**阶段五：工程验证**

- 执行构建。
- 执行自动化测试。
- 生成 Verification Result。
- 注册 Evidence。

**阶段六：工程演进**

- 增加一条需求。
- 重新分析影响范围。
- 生成变更模型。
- 比较前后 Baseline。
- 生成增量同步计划。
- 验证已有用户修改受到保护。

### 13.4 通过条件

只有满足以下条件，才能认定端到端 Golden Project 验证通过：

1. 需求、模型和工程之间具有正式追踪关系。
2. 模型通过正式 Schema 和领域规则校验。
3. Prototype 和 Mapping 具有固定版本。
4. 工程生成由正式 Generation Engine 执行。
5. 生成结果可复现或具备明确的差异解释。
6. 工程能够实际构建和测试。
7. Evidence 能够关联执行活动。
8. 增量生成能够保护用户修改。
9. 关键操作能够被审计。
10. 验证过程有完整、可复核的执行证据。

仅生成目录结构、示例代码或静态文件不构成端到端通过。

---

## 14. PoC 执行优先级

建议按依赖关系分阶段执行：

| 阶段 | PoC | 重点交付 |
|---|---|---|
| Phase 1 | POC-01 | Domain Core |
| Phase 2 | POC-02 | Model & Schema Runtime |
| Phase 3 | POC-03 | Repository & Traceability |
| Phase 4 | POC-04 | Prototype & Generation |
| Phase 5 | POC-05 | Agent & MCP |
| Phase 6 | POC-06 | Workspace & Execution |
| Phase 7 | Golden Project | 端到端验证 |

实际执行时允许 POC-05 与部分基础领域能力并行，但 Agent 接入不能替代领域核心和模型运行时的验证。

### 14.1 阶段退出条件

每一阶段结束时必须具备：

- PoC 源代码。
- 自动化测试。
- 验证报告。
- 已知限制。
- 风险清单。
- ADR 更新。
- 下一阶段进入条件。

未达到退出条件时，不得仅因计划时间到达而标记完成。

---

## 15. 技术风险清单

| 风险编号 | 风险 | 影响 | 应对措施 |
|---|---|---|---|
| R-001 | 模型体系过度复杂 | 核心实现迟滞 | 从 Golden Project 最小模型集起步 |
| R-002 | Schema 语义表达不足 | 模型无法可靠验证 | 建立语义约束与类型系统 |
| R-003 | 模型与工程映射不稳定 | 生成质量不可控 | 固定 Mapping 契约并验证 |
| R-004 | Agent 越过领域边界 | 资产一致性受损 | Capability Executor 统一入口 |
| R-005 | MCP 工具设计失控 | 工具数量膨胀 | 以业务能力组织 Tools |
| R-006 | 增量生成覆盖用户代码 | 工程资产丢失 | Ownership、Diff 和 SAFE_UPDATE |
| R-007 | 数据库与文件不一致 | 资产损坏 | 协调写入、校验和恢复 |
| R-008 | 执行环境不安全 | 文件或系统风险 | Worker 隔离和命令治理 |
| R-009 | 技术抽象过早 | 开发复杂度增加 | Modular Monolith First |
| R-010 | Golden Project 只停留在文档 | 架构未经验证 | 真实构建、测试和 Evidence |

---

## 16. Architecture Refinement 阶段交付基线

### 16.1 文档交付

MLT-ARCH-001 至 MLT-ARCH-015 构成本轮架构细化文档集合：

| 编号范围 | 内容 |
|---|---|
| ARCH-001—002 | 总体架构与运行时 |
| ARCH-003—004 | 领域内核、模型和 Schema |
| ARCH-005—006 | 仓库、版本和能力执行 |
| ARCH-007—008 | Agent/MCP 与 Prototype |
| ARCH-009—010 | 工程生成与 Workspace |
| ARCH-011—012 | Traceability、安全与治理 |
| ARCH-013—014 | 部署与统一接入 |
| ARCH-015 | ADR 与 PoC 验证 |

### 16.2 阶段完成判定

本轮 Architecture Refinement 的文档设计工作在以下条件下视为完成：

- 15 份架构文档形成完整集合。
- 核心领域对象和边界保持一致。
- 运行时与部署结构已经定义。
- Agent、MCP、REST 和 CLI 的接入边界已经定义。
- 安全、执行和资产治理要求已经明确。
- 技术候选与待验证事项已经登记。
- PoC 路线与 Golden Project 验收标准已经建立。

这只表示架构文档设计阶段完成，不表示：

- 技术选型已经全部冻结。
- PoC 已经全部执行。
- Modlattice 已经完成代码实现。
- Golden Project 已经生成、构建和测试。
- 产品已经具备生产部署能力。

---

## 17. 下一阶段建议

Architecture Refinement 文档阶段完成后，建议进入：

**Modlattice Implementation Foundation：工程实现基础阶段。**

建议下一阶段不再继续无限扩展架构文档，而是建立可执行的工程实现基线。

优先顺序：

1. 建立 Rust Workspace 与模块化单体工程骨架。
2. 建立 Domain Core 和统一错误体系。
3. 建立 Model Identity、Schema 和 Model Runtime 最小实现。
4. 建立 SQLite Model Repository。
5. 实现 Revision、Version 和 Baseline。
6. 实现 Capability Registry 与 Capability Executor。
7. 选择 TaskFlow 最小模型集完成第一个可运行闭环。
8. 逐步接入 Prototype、Mapping 和 Generation。

阶段目标应是得到一个真实运行、具备自动化测试和可复核 Evidence 的最小端到端系统，而不是继续扩大抽象和文档数量。

---

## 18. 最终架构结论

Modlattice 的架构方向已经形成完整的设计基线：

- 以模型作为需求与工程实现之间的正式中间资产。
- 以 Schema 管理模型语义与约束。
- 以 Prototype 和 Mapping 驱动工程实例化。
- 以 Generation Engine 生成和演进工程。
- 以 Capability 统一领域能力。
- 以 MCP、REST 和 CLI 提供不同访问入口。
- 以 Traceability 和 Evidence 保证过程可追踪、结果可验证。
- 以统一领域核心支持 Local 与 Server 两种部署形态。

**最终主链：Requirement → Model → Prototype → Project。**

**最终架构原则：Model First、Agent Native、Schema Governed、Prototype Driven、Deterministic Generation、Incremental Evolution、Verifiable Delivery。**

Architecture Refinement 的下一步不应是继续增加抽象层，而应通过 ADR、PoC 和 Golden Project 将架构基线转化为可运行的软件系统。
