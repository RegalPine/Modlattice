# MLT-MODEL-POC-08：Lean 4 形式化验证后端 PoC 技术方案

- **文档编号**：MLT-MODEL-POC-08
- **文档名称**：Lean 4 形式化验证后端 PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：设计待实施
- **优先级**：P0
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～07

---

## 1. 建设目标

### 1.1 核心目标

通过真实 Lean 4 工程验证 Modlattice 的形式化证明能力，建立从建模资产到可信证明证据的完整链路：

```text
Native Models
     |
     v
Semantic Extraction
     |
     v
Formalization Mapping
     |
     v
Lean Definition Generation
     |
     v
Proof Obligation Generation
     |
     v
Proof Candidate Generation
     |
     v
Lean 4 Compilation
     |
     v
Lean Kernel Checking
     |
     v
Proof Evidence Collection
     |
     v
Formal Assessment
```

### 1.2 需要回答的关键问题

1. Rust 能否稳定管理 Lean 4 项目和执行过程？
2. UML、BPMN、C4 的受限语义能否转换成 Lean 定义？
3. 能否从模型约束生成可验证的定理？
4. Agent 能否生成证明候选并由 Lean 内核独立检查？
5. 证明失败后能否区分命题反驳、形式化错误和证明失败？
6. 能否复现历史证明结果？
7. 能否证明当前证据确实对应特定模型修订和形式化定义？

### 1.3 非目标

本 PoC 不尝试：

- 形式化全部 UML、BPMN、C4 语言规范。
- 将 Lean 4 用作所有模型验证任务的唯一后端。
- 允许 Agent 任意增加公理以使证明通过。
- 将 Lean 编译成功等同于原始模型正确。
- 以自然语言推理替代内核检查。
- 实现完整的通用定理自动证明系统。

---

## 2. 技术架构

### 2.1 技术选型

| 层次 | 技术候选 | 职责 |
|---|---|---|
| 核心平台 | Rust | 模型处理、任务管理、证据管理 |
| 形式化语言 | Lean 4 | 类型、定义、定理和证明 |
| 项目管理 | Lake | Lean 项目构建与依赖管理 |
| 数据序列化 | JSON | 任务和结果交换 |
| 内容校验 | SHA-256 | 输入、源码和证据完整性 |
| 持久化 | SQLite | 证明任务和执行记录 |
| 测试 | Rust Test + Lean Test | 平台与形式化定义测试 |

Lean 4 与 Lake 的实际版本必须在 PoC 开始时确定，并固定在项目配置中。不得使用未经记录的浮动工具链版本。

### 2.2 模块架构

```text
modlattice-formal-core
        |
        v
modlattice-formalization
        |
        v
modlattice-lean-generator
        |
        v
modlattice-lean-backend
        |
        +--------------------+
        |                    |
        v                    v
Environment Manager    Execution Manager
        |                    |
        +---------+----------+
                  |
                  v
          Lean 4 / Lake
                  |
                  v
          Result Parser
                  |
                  v
          Evidence Collector
                  |
                  v
          Formal Assessor
```

### 2.3 核心组件

| 组件 | 职责 |
|---|---|
| Formalization Core | 管理形式化领域对象 |
| Semantic Extractor | 提取模型语义 |
| Formalization Mapper | 定义模型到 Lean 的映射 |
| Lean Definition Generator | 生成 Lean 类型和定义 |
| Obligation Generator | 生成定理及证明义务 |
| Proof Candidate Manager | 管理 Agent 生成的证明候选 |
| Lean Project Generator | 创建 Lean 项目 |
| Environment Manager | 管理 Lean 工具链和依赖 |
| Execution Manager | 执行 Lean 构建和检查 |
| Result Parser | 解析执行结果 |
| Evidence Collector | 保存证明证据 |
| Reproducibility Manager | 管理可复现执行环境 |

---

## 3. 形式化领域对象

### 3.1 Formalization Mapping

定义模型语义如何转换成形式化表达。

```text
FormalizationMapping
├── MappingId
├── MappingVersion
├── SourceLanguage
├── SourceMetamodelVersion
├── SourceElementTypes
├── TargetFormalLanguage
├── TargetDefinitions
├── SemanticRules
├── Assumptions
├── Coverage
├── Limitations
└── Status
```

映射必须明确：

- 支持哪些源模型元素。
- 保留哪些语义。
- 忽略哪些语义。
- 使用了哪些假设。
- 哪些性质可以被证明。
- 哪些性质无法表达。

状态：

- DRAFT
- PROPOSED
- VALIDATED
- ACTIVE
- DEPRECATED
- REJECTED

未经验证的映射不得直接用于正式证明结论。

### 3.2 Formal Definition

表示形式化定义。

```text
FormalDefinition
├── DefinitionId
├── Name
├── LeanModule
├── LeanDeclaration
├── SourceReferences
├── MappingReference
├── DefinitionHash
├── Assumptions
└── Status
```

### 3.3 Proof Obligation

```text
ProofObligation
├── ObligationId
├── PropertyId
├── BaselineId
├── FormalDefinitionReferences
├── Proposition
├── Assumptions
├── ProofStrategy
├── Backend
├── Status
└── EvidenceReferences
```

### 3.4 Proof Candidate

```text
ProofCandidate
├── CandidateId
├── ObligationId
├── Generator
├── LeanSource
├── SourceHash
├── GenerationContext
├── AttemptNumber
└── Status
```

Proof Candidate 只是待检查的证明候选，不是正式证明证据。

### 3.5 Proof Evidence

```text
ProofEvidence
├── EvidenceId
├── ObligationId
├── CandidateId
├── LeanVersion
├── LakeVersion
├── Toolchain
├── DependencyLock
├── SourceHash
├── BuildResult
├── KernelCheckResult
├── AssumptionAudit
├── ExecutionLog
└── CreatedAt
```

---

## 4. Lean 4 工程结构

### 4.1 项目目录

```text
formal/
├── lakefile.toml
├── lean-toolchain
├── lake-manifest.json
├── Modlattice.lean
├── Modlattice/
│   ├── Common/
│   │   ├── Identity.lean
│   │   ├── Result.lean
│   │   └── Relations.lean
│   ├── TaskFlow/
│   │   ├── Domain.lean
│   │   ├── Project.lean
│   │   ├── Task.lean
│   │   ├── StateMachine.lean
│   │   └── Properties.lean
│   ├── Mappings/
│   │   ├── UML.lean
│   │   ├── BPMN.lean
│   │   └── C4.lean
│   └── Proofs/
│       ├── TaskInvariant.lean
│       ├── Relationship.lean
│       └── CrossModel.lean
├── generated/
├── tests/
└── evidence/
```

### 4.2 项目生成原则

1. 每个正式证明任务固定 Lean 工具链版本。
2. 依赖版本必须锁定。
3. 生成代码与人工维护代码分离。
4. 每次生成记录源码 Hash。
5. 不覆盖用户维护的 Lean 文件。
6. 证明执行必须绑定模型 Baseline。
7. 历史证明环境必须能够重新构建或明确记录不可复现原因。

---

## 5. 模型语义到 Lean 的映射

### 5.1 映射流程

```text
Source Model
    |
    v
Native Semantic Extraction
    |
    v
Canonical Semantic Projection
    |
    v
Formalization Mapping
    |
    v
Lean Type / Structure / Definition
    |
    v
Property Generation
    |
    v
Theorem Generation
```

### 5.2 映射原则

- 类和对象可映射为结构体、类型或关系。
- 属性约束可映射为谓词。
- 枚举可映射为归纳类型。
- 关联关系可映射为函数、关系或集合约束。
- 状态机可映射为状态类型和转换关系。
- BPMN 流程可映射为受限的控制流或转换系统。
- C4 架构关系可映射为有向图及其约束。

不能因为两个模型元素名称相同，就自动生成相同 Lean 类型。

### 5.3 形式化覆盖

每个映射必须记录覆盖范围：

| 等级 | 含义 |
|---|---|
| F0 | 无形式化映射 |
| F1 | 仅身份或追踪映射 |
| F2 | 结构性质已形式化 |
| F3 | 语义性质已形式化 |
| F4 | 行为性质已形式化 |
| F5 | 明确范围内的形式化性质已通过证明 |

F5 不意味着整个源模型或整个建模语言已经被证明。

---

## 6. TaskFlow 形式化实验

### 6.1 实验目标

验证以下领域性质：

1. Task 必须关联有效 Project。
2. Task 标题不能为空。
3. Task 状态必须属于合法状态集合。
4. 非法状态转换不能被允许。
5. BPMN 的保存活动必须满足对应领域前置条件。
6. 跨模型追踪关系必须符合明确的映射规则。

### 6.2 Lean 领域定义

以下为建议的最小实验代码：

```lean
namespace Modlattice.TaskFlow

inductive TaskStatus where
  | created
  | inProgress
  | completed
  | cancelled
  deriving DecidableEq, Repr

structure Project where
  id : Nat
  name : String
  deriving Repr

structure Task where
  id : Nat
  projectId : Nat
  title : String
  status : TaskStatus
  deriving Repr

def validTask
    (projects : List Project)
    (task : Task) : Prop :=
  task.title ≠ "" ∧
  projects.any (fun p => p.id == task.projectId) = true

end Modlattice.TaskFlow
```

该定义仅为 PoC 示例。实际项目应使用稳定领域身份、适当的数据类型和明确的语义定义，而不是将 `Nat` 直接作为生产环境的身份模型。

### 6.3 第一个证明义务

定义：

```lean
def belongsToProject
    (projects : List Project)
    (task : Task) : Prop :=
  projects.any (fun p => p.id == task.projectId) = true
```

目标性质：

```lean
theorem valid_task_belongs_to_project
    (projects : List Project)
    (task : Task)
    (h : validTask projects task) :
    belongsToProject projects task := by
  exact h.2
```

该证明验证的是形式化定义之间的逻辑关系。

它不能证明真实 SQLite 数据库中不存在孤儿 Task，也不能证明 Rust Repository 实现一定正确。

### 6.4 非空标题性质

```lean
theorem valid_task_has_nonempty_title
    (projects : List Project)
    (task : Task)
    (h : validTask projects task) :
    task.title ≠ "" := by
  exact h.1
```

### 6.5 状态转换定义

建议定义：

```lean
def allowedTransition
    (source target : TaskStatus) : Prop :=
  match source, target with
  | .created, .inProgress => True
  | .created, .cancelled => True
  | .inProgress, .completed => True
  | .inProgress, .cancelled => True
  | _, _ => False
```

实验目标：

```lean
theorem completed_cannot_return_to_created :
    ¬ allowedTransition
      .completed
      .created := by
  simp [allowedTransition]
```

这证明了当前定义中的状态转换约束。

它不自动证明 UML State Machine 文件与该定义完全一致。后者需要额外的形式化映射和一致性证明。

---

## 7. BPMN 与 C4 形式化实验

### 7.1 BPMN

首期只处理受限流程语义：

- Start Event。
- Task。
- Exclusive Gateway。
- Sequence Flow。
- End Event。

将流程抽取为有限转换系统：

```text
BPMN Model
    |
    v
Control Flow Graph
    |
    v
Transition System
    |
    v
Lean Definition
    |
    v
Reachability Property
```

可验证的性质包括：

- 指定节点是否可达。
- 是否存在禁止路径。
- 某些前置条件是否在保存操作之前成立。

对于并行网关、事件竞争、复杂消息交互和完整 Token Flow，必须明确支持范围。不能将简化图模型误认为完整 BPMN 执行语义。

### 7.2 C4

首期形式化对象：

- Software System。
- Container。
- Component。
- Dependency。
- Boundary。

可验证性质：

- 组件依赖的端点必须存在。
- 禁止的依赖方向不能出现。
- 指定业务能力必须具有实现组件映射。
- 架构边界约束必须成立。

例如：

```text
Frontend
    |
    v
Task Management
    |
    v
Project Management
    |
    v
Persistence
```

只有当依赖方向和层次规则被明确形式化后，才能针对这些规则生成证明义务。

---

## 8. 证明候选生成机制

### 8.1 生成流程

```text
Proof Obligation
      |
      v
Proof Strategy Selection
      |
      v
Agent Candidate Generation
      |
      v
Candidate Source Validation
      |
      v
Lean Compilation
      |
      v
Kernel Checking
      |
      v
Evidence Collection
```

### 8.2 Agent 职责

Agent 可以：

- 分析证明目标。
- 选择证明策略。
- 生成 Lean 证明候选。
- 根据编译错误修订候选。
- 解释失败原因。
- 建议补充定义或假设。

Agent 不可以：

- 直接将证明标记为 PROVED。
- 未经批准增加领域公理。
- 删除无法证明的约束以获得成功结果。
- 伪造 Lean 执行日志。
- 将 Lean 编译失败解释成命题为假。

### 8.3 候选生成记录

每次尝试必须保存：

- 输入定理。
- Agent 模型及版本。
- Prompt 或任务上下文标识。
- 生成源码。
- 源码 Hash。
- 尝试次数。
- 编译结果。
- 错误信息。
- 修订来源。

即使后续尝试成功，之前失败的候选也应保留。

---

## 9. Lean 执行与可信边界

### 9.1 执行流程

```text
1. Resolve Lean Toolchain
2. Verify Project Manifest
3. Verify Dependencies
4. Generate Lean Source
5. Run Lake Build
6. Parse Build Result
7. Confirm Kernel-Checked Declarations
8. Audit Axioms and Trusted Extensions
9. Collect Evidence
10. Reproduce Build
```

### 9.2 可信边界

必须审查：

1. Lean 4 可信内核。
2. Lean 编译器及工具链。
3. 项目依赖。
4. 使用的公理。
5. `sorry` 和其他未完成证明。
6. `unsafe` 代码及可信扩展。
7. 自定义宏和代码生成器。
8. 构建环境。
9. 形式化映射本身。

特别注意：

- 证明项通过 Lean 内核检查，是证明可信性的核心基础。
- 使用未经审查的公理可能使定理失去预期意义。
- 依赖中的可信扩展和不透明定义需要审查。
- 形式化定义可能遗漏真实模型语义，因此内核通过不等于源模型正确。

### 9.3 禁止项

正式证明构建必须检查：

- 是否存在 `sorry`。
- 是否存在未批准的 `axiom`。
- 是否存在不符合可信策略的 `unsafe` 声明。
- 是否引用未经审核的外部证明依赖。
- 是否存在未记录的形式化假设。

发现禁止项时，必须阻止正式 PROVED 评估。

---

## 10. 证明失败分类与裁决

### 10.1 失败类型

| 类型 | 含义 | 裁决 |
|---|---|---|
| COUNTEREXAMPLE_FOUND | 存在有效反例 | 可判定相关命题不成立 |
| ASSUMPTION_GAP | 前提假设缺失 | 补充或确认假设 |
| FORMALIZATION_GAP | 源模型转换不完整 | 修正形式化映射 |
| PROOF_GAP | 证明尚未完成 | 更换策略或继续证明 |
| SOLVER_UNKNOWN | 求解器无法确定 | 保持未知 |
| RESOURCE_TIMEOUT | 资源或时间耗尽 | 调整资源或策略 |
| BACKEND_ERROR | Lean 执行故障 | 修复执行环境 |
| INVALID_FORMALIZATION | 形式化定义存在错误 | 修正定义 |
| TRUST_POLICY_VIOLATION | 违反可信策略 | 拒绝正式证明 |

### 10.2 关键裁决原则

**证明失败不等于命题为假。**

例如：

```text
Lean Compilation Error
    !=
Counterexample Found

Proof Timeout
    !=
Theorem Disproved

Unknown Result
    !=
Theorem Proved
```

只有具备有效反例或严格证明了命题的否定，才能形成 DISPROVED 结论。

### 10.3 证明裁决流程

```text
Lean Result
    |
    v
Execution Status
    |
    +---- Execution Error
    |          |
    |          v
    |      FAILED
    |
    +---- Timeout
    |          |
    |          v
    |       TIMEOUT
    |
    +---- Compilation Error
    |          |
    |          v
    |      Diagnose
    |
    +---- Kernel Check Success
               |
               v
       Trust Policy Audit
               |
         +-----+-----+
         |           |
       Passed      Failed
         |           |
         v           v
       PROVED      BLOCKED
```

如果失败原因是形式化映射错误，必须先修复映射并重新生成证明义务，不能直接要求 Agent 修改证明脚本绕过问题。

---

## 11. Rust 与 Lean 集成

### 11.1 调用模式

首期采用受控子进程模式：

```text
Rust Application
      |
      v
Lean Execution Manager
      |
      v
Isolated Process
      |
      v
Lake / Lean
      |
      v
Structured Output
      |
      v
Result Parser
```

### 11.2 安全要求

- 不允许 Agent 提供任意系统命令。
- 不允许未经授权访问宿主机文件。
- 采用工作目录隔离。
- 配置 CPU、内存和执行时间限制。
- 对输出进行大小限制。
- 对源码和依赖进行 Hash 校验。
- 记录执行身份和授权上下文。
- 对不可信代码使用操作系统级隔离。

进程隔离不能仅依靠 Rust 工作目录限制实现。实际部署应评估容器、沙箱或其他操作系统级安全机制。

### 11.3 结果协议

建议统一输出：

```json
{
  "obligation_id": "obligation-001",
  "backend": "lean4",
  "execution_status": "SUCCEEDED",
  "kernel_check": "PASSED",
  "assessment": "PROVED",
  "source_hash": "sha256:...",
  "lean_version": "pinned-version",
  "evidence_id": "evidence-001"
}
```

以上是结果协议示例，不是实际执行结果。

### 11.4 Rust 接口

```rust
pub trait FormalProofBackend {
    fn backend_id(&self) -> &str;

    fn execute(
        &self,
        task: &FormalValidationTask,
    ) -> Result<BackendExecutionResult, BackendError>;

    fn collect_evidence(
        &self,
        execution_id: &ExecutionId,
    ) -> Result<ProofEvidence, EvidenceError>;
}
```

实际实现可以根据 Tokio、异步进程管理和执行取消能力调整接口形式。

---

## 12. 证明证据与可复现性

### 12.1 证据组成

正式证据至少包含：

- 模型 Baseline。
- 源模型修订。
- Formalization Mapping 版本。
- Formal Definition Hash。
- Proof Obligation。
- Lean 源码。
- Lean 工具链版本。
- Lake 依赖锁定文件。
- 构建日志。
- 内核检查结果。
- 公理审计结果。
- 执行环境信息。
- 最终评估结果。

### 12.2 证据完整性

证据应形成不可混淆的关联：

```text
Baseline
   |
   v
Formalization Mapping
   |
   v
Formal Definition
   |
   v
Proof Obligation
   |
   v
Lean Source
   |
   v
Kernel Check
   |
   v
Proof Evidence
```

### 12.3 复现要求

至少验证：

1. 相同工具链和依赖能够重新构建。
2. 相同输入能够重新执行。
3. 源码 Hash 一致。
4. 证明声明和依赖关系一致。
5. 新旧执行结果可以比较。

如果环境已经不可获得，应标记不可复现，而不是宣称历史证明仍然能够被当前环境独立复核。

---

## 13. MCP 与 Agent 集成

### 13.1 建议工具

| Tool | 功能 |
|---|---|
| formal.mapping.discover | 查询形式化映射 |
| formal.mapping.validate | 检查映射有效性 |
| formal.definition.generate | 生成 Lean 定义 |
| formal.obligation.generate | 生成证明义务 |
| formal.proof.candidate.create | 创建证明候选 |
| formal.proof.execute | 执行 Lean 检查 |
| formal.proof.inspect | 查询证明结果 |
| formal.evidence.get | 获取证明证据 |
| formal.proof.reproduce | 重新执行证明 |

### 13.2 权限边界

- 查询和检查：可按普通读取权限执行。
- 生成定义：需要模型和形式化资产写入权限。
- 执行证明：需要后端执行权限。
- 修改正式假设：需要授权。
- 批准公理：需要更高治理权限。
- 发布正式证明：必须通过可信策略审查。

Agent 不得直接修改正式证明状态。

---

## 14. 自动化测试

### 14.1 Lean 测试

| 编号 | 测试内容 |
|---|---|
| LT-001 | Task 类型定义 |
| LT-002 | Task 有效性定义 |
| LT-003 | Project 关联定理 |
| LT-004 | Task 标题非空定理 |
| LT-005 | 状态转换约束 |
| LT-006 | 非法状态转换反例 |
| LT-007 | BPMN 有限可达性 |
| LT-008 | C4 依赖关系约束 |
| LT-009 | 跨模型追踪约束 |
| LT-010 | 公理及未完成证明审查 |

### 14.2 Rust 测试

| 编号 | 测试内容 |
|---|---|
| RT-001 | Lean 工具链发现 |
| RT-002 | Lean 项目生成 |
| RT-003 | Lean 子进程执行 |
| RT-004 | 编译结果解析 |
| RT-005 | 超时处理 |
| RT-006 | 进程异常处理 |
| RT-007 | 源码 Hash 校验 |
| RT-008 | 证明证据保存 |
| RT-009 | 证明复现 |
| RT-010 | 不可信代码隔离策略 |

### 14.3 负向测试

必须主动构造：

- 错误定理。
- 缺失定义。
- 类型不匹配。
- 错误证明候选。
- 未完成证明。
- 未批准公理。
- 非法依赖。
- 错误模型映射。
- 执行超时。
- 后端异常。

验证系统是否能够正确分类和拒绝不可信结果。

---

## 15. 优先级

### P0

- Lean 4 工具链固定。
- Lake 项目创建。
- Rust 子进程调用。
- Lean 定义生成。
- Proof Obligation 管理。
- 证明候选执行。
- Kernel Check 结果解析。
- TaskFlow 基础定理。
- 证明证据持久化。
- 失败分类。

### P1

- BPMN 受限流程形式化。
- C4 架构约束形式化。
- Agent 自动证明候选。
- 公理审计增强。
- 证明复现管理。
- MCP 工具集成。

### P2

- 复杂定理自动化。
- 多策略证明搜索。
- 证明依赖图。
- 增量证明。
- 证明性能优化。

---

## 16. 验收标准

### 16.1 工程验收

- Rust 能够创建 Lean 项目。
- Rust 能够启动并管理 Lean 执行。
- 能够解析 Lean 构建结果。
- 能够保存源码和执行证据。
- 能够重新执行历史证明任务。

### 16.2 形式化验收

- 至少完成 TaskFlow 两项基础定理证明。
- 至少构造一项有效反例实验。
- 至少完成一项跨模型形式化约束实验。
- 能够识别未完成证明和未批准公理。
- 能够区分命题反驳与证明执行失败。

### 16.3 可信性验收

- 证明结果经过 Lean 内核检查。
- 证明输入与模型 Baseline 绑定。
- 形式化映射覆盖范围明确。
- 证明环境和依赖可追溯。
- 不存在未经批准的可信边界扩张。
- 历史证明证据不可被覆盖。

### 16.4 完成条件

必须有真实 Lean 构建日志、测试结果、证明源码、反例记录和证据文件。

仅生成 Lean 文件、仅获得编译成功或仅由 Agent 宣称证明成功，均不能判定 PoC 通过。

---

## 17. 候选架构决策

以下 ADR 待 PoC 验证：

| ADR | 主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-041 | Lean 集成方式 | 受控子进程 |
| ADR-MODEL-POC-042 | Lean 项目管理 | Lake |
| ADR-MODEL-POC-043 | 模型形式化映射 | 独立版本化资产 |
| ADR-MODEL-POC-044 | 证明候选 | Agent 生成、内核检查 |
| ADR-MODEL-POC-045 | 证明证据 | 不可变执行证据 |
| ADR-MODEL-POC-046 | 可信边界 | 内核检查与依赖审计 |
| ADR-MODEL-POC-047 | 证明失败分类 | 多原因显式分类 |
| ADR-MODEL-POC-048 | 复现机制 | 固定工具链与依赖 |

---

## 18. 预期交付物

1. Rust Lean Backend 原型。
2. Lean 4 TaskFlow 工程。
3. UML 形式化映射实验。
4. BPMN 受限语义形式化实验。
5. C4 架构约束形式化实验。
6. Proof Obligation 样例。
7. Proof Candidate 样例。
8. Lean 内核检查日志。
9. 失败分类实验报告。
10. 证明证据及复现报告。
11. ADR 验证结果。

**最终原则：Modlattice 可以借助 Agent 生成定义和证明候选，但正式证明结论必须来自受信任的 Lean 检查流程。Agent 的语言解释、代码生成成功和 Lean 证明成功是三个不同层次的事实。**

