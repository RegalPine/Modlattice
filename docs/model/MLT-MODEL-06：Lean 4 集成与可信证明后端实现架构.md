# MLT-MODEL-06：Lean 4 集成与可信证明后端实现架构

- **规范编号**：MLT-MODEL-06
- **规范名称**：Lean 4 集成与可信证明后端实现架构
- **所属系列**：MLT-MODEL
- **版本**：1.0
- **状态**：设计基线
- **前置规范**：MLT-MODEL-01 至 MLT-MODEL-05

---

## 1. 建设目标

将 Lean 4 集成为 Modlattice 的首个重点定理证明后端，为模型不变量、状态转换、映射保持性和领域约束提供可机器检查的形式化证明能力。

建设目标：

1. 建立 Lean 4 后端适配器。
2. 建立 Modlattice 模型到 Lean 的形式化转换体系。
3. 建立形式化定义、定理和证明义务生成机制。
4. 支持 Agent 辅助生成证明草稿。
5. 使用 Lean 可信内核检查证明。
6. 保存可复现的证明工程和依赖环境。
7. 将证明结果绑定模型修订和形式化映射版本。
8. 建立证明失败分类及人工裁决机制。

核心原则：

**Agent 可以生成证明候选，但不能裁决证明成立；Lean 可以检查形式化命题，但不能自动保证形式化命题完整表达了原始模型的真实语义。**

## 2. Lean 在 Modlattice 中的定位

Lean 4 是定理证明后端，不是 Modlattice 的模型存储、语义内核或 Agent Runtime。

```text
                 Modlattice
                     |
             Formal Verification Core
                     |
             Lean Backend Adapter
                     |
             Lean Project Generator
                     |
              Lean Source Project
                     |
               Lean Compiler
                     |
              Kernel Checking
                     |
               Proof Evidence
```

Lean 负责：

- 类型检查。
- 定义检查。
- 定理证明检查。
- 归纳性质验证。
- 形式化映射性质验证。

Modlattice 负责：

- 模型语义提取。
- 形式化定义管理。
- 假设管理。
- 证明义务生成。
- Lean 项目生成。
- 证明执行协调。
- 证据保存。
- 证明结果治理。

## 3. 信任边界

### 3.1 信任架构

```text
Untrusted / Less Trusted
  |
  +-- AI Agent
  +-- Proof Candidate Generator
  +-- Prompt / Skill
  +-- External Model Input
  +-- Mapping Rule Draft
  |
  v
Lean Project Generation
  |
  v
Lean Toolchain
  |
  v
Trusted Kernel Checking
  |
  v
Verified Proof Artifact
  |
  v
Modlattice Evidence Governance
```

### 3.2 可信计算原则

1. Agent 生成的代码默认不可信。
2. 证明脚本能够执行不等于定理已经证明。
3. 定理声明能够通过解析不等于证明成立。
4. 只有对应定理的证明项通过可信检查，才能支持 PROVED。
5. 使用外部公理时必须明确记录。
6. 使用 `sorry`、未完成证明占位符或不安全扩展时，不得作为正式证明通过。
7. 证明检查结果必须绑定具体源文件和依赖环境。

Lean 的可信内核能够检查证明项，但系统仍需治理公理、可信扩展、构建环境和外部假设。

## 4. Lean 后端模块

建议建立以下逻辑模块：

| 模块 | 职责 |
|---|---|
| Lean Backend Adapter | 统一后端接口 |
| Lean Environment Manager | 管理 Lean 环境 |
| Lean Project Generator | 生成 Lean 项目 |
| Lean Definition Generator | 生成形式化定义 |
| Lean Theorem Generator | 生成定理声明 |
| Lean Proof Candidate Generator | 生成证明候选 |
| Lean Execution Manager | 管理执行 |
| Lean Result Parser | 解析检查结果 |
| Lean Evidence Collector | 收集证明证据 |
| Lean Reproducibility Manager | 管理可复现环境 |

上述为逻辑职责，初期不必拆分成独立 Rust crate。

## 5. Lean 项目结构

每个形式化验证任务应生成独立、可复现的 Lean 项目。

```text
formal-project/
  lakefile.toml
  lean-toolchain

  Modlattice/
    Common/
      Identity.lean
      Types.lean
      Relations.lean

    Models/
      TaskFlow/
        Project.lean
        Task.lean
        Invariants.lean
        StateMachine.lean

    Mappings/
      DomainToUML.lean
      BPMNToActivity.lean

    Properties/
      ProjectInvariant.lean
      TaskLifecycle.lean
      MappingPreservation.lean

    Proofs/
      ProjectInvariantProof.lean
      TaskLifecycleProof.lean

    Main.lean

  manifest.json
  evidence/
    build.log
    proof-report.json
```

### 5.1 工程隔离

每个证明任务至少绑定：

- Lean 版本。
- Lake 版本及构建环境。
- 依赖版本。
- 源模型修订。
- 形式化定义版本。
- 假设集版本。
- 证明义务 ID。

禁止直接使用未锁定的外部依赖。

### 5.2 依赖管理

使用 `lean-toolchain` 和 Lake 依赖配置固定工具链与依赖。

需要保存：

- 工具链标识。
- 依赖版本。
- 依赖来源。
- 锁定文件。
- 构建配置。
- 证明产物哈希。

依赖升级必须重新构建并检查受影响的证明。

## 6. Modlattice 到 Lean 的转换

### 6.1 转换链路

```text
Native Model
     |
     v
Semantic Extraction
     |
     v
Formalization Mapping
     |
     v
Lean Definition Model
     |
     v
Lean Source Generation
     |
     v
Lean Compilation
     |
     v
Kernel Checking
     |
     v
Proof Evidence
```

### 6.2 形式化映射对象

建议定义：

```rust
pub struct LeanFormalization {
    pub formalization_id: FormalizationId,
    pub source_model: ModelRevisionRef,
    pub metamodel: MetamodelVersionRef,
    pub mapping_version: FormalizationMappingVersion,
    pub lean_project: LeanProjectRef,
    pub definitions: Vec<LeanDefinitionRef>,
    pub theorems: Vec<LeanTheoremRef>,
    pub assumptions: Vec<AssumptionRef>,
    pub fidelity_report: FormalizationFidelityReport,
}
```

### 6.3 转换边界

不是所有模型元素都必须转换成 Lean 类型。

适合形式化的对象：

- 实体身份约束。
- 属性类型约束。
- 集合和关系约束。
- 状态机。
- 转换规则。
- 前置条件和后置条件。
- 业务不变量。
- 模型映射保持性。

对于纯展示布局、颜色、图形坐标等内容，除非存在明确验证目标，否则不应强行形式化。

## 7. Lean 形式化模型设计

以 TaskFlow 为首个示范模型。

### 7.1 Project 与 Task

```lean
structure Project where
  id : Nat
  name : String
  archived : Bool

structure Task where
  id : Nat
  projectId : Nat
  title : String
```

此示例仅展示基础数据结构，实际系统应使用稳定身份类型，并与 Modlattice Model Element Identity 建立显式映射。

### 7.2 模型状态

```lean
structure TaskFlowState where
  projects : List Project
  tasks : List Task
```

### 7.3 不变量

```lean
def projectExists
    (state : TaskFlowState)
    (task : Task) : Prop :=
  ∃ project ∈ state.projects,
    project.id = task.projectId

def taskTitlesNonEmpty
    (state : TaskFlowState) : Prop :=
  ∀ task ∈ state.tasks,
    task.title ≠ ""
```

### 7.4 组合不变量

```lean
def validTaskFlow
    (state : TaskFlowState) : Prop :=
  (∀ task ∈ state.tasks,
    projectExists state task)
  ∧ taskTitlesNonEmpty state
```

实际建模时应根据正式领域规则补充身份唯一性、状态合法性和引用完整性。

## 8. 定理与证明生成

### 8.1 定理生成原则

定理生成分为两个步骤：

1. 从 Formal Property 生成形式化命题。
2. 为形式化命题提供证明实现。

不能将这两个步骤合并成 Agent 一次性输出的未经审查代码。

### 8.2 示例：有效 Task 必须关联 Project

```lean
theorem valid_task_has_project
    (state : TaskFlowState)
    (hvalid : validTaskFlow state)
    (task : Task)
    (htask : task ∈ state.tasks) :
    projectExists state task := by
  exact hvalid.1 task htask
```

该定理成立的依据是 `validTaskFlow` 的定义已经包含相应性质。

这属于定义展开后的直接证明，不代表系统已经验证了真实数据库中的所有 Task。

### 8.3 示例：归档 Project 不允许创建 Task

首先定义操作：

```lean
def canCreateTask
    (project : Project) : Prop :=
  project.archived = false
```

然后定义创建操作的前置条件：

```lean
def createTask
    (project : Project)
    (task : Task)
    (hallowed : canCreateTask project) : Task :=
  task
```

这里的 `createTask` 仅展示类型级约束设计，尚未实现完整状态变更。

正式实现必须将项目归档状态、Task 引用和状态更新全部纳入状态转换定义，再证明操作满足预期不变量。

不能通过只给函数添加一个证明参数，就声称真实业务操作已经得到验证。

## 9. Agent 与 Lean 的协作

Agent 负责：

- 分析待证明性质。
- 生成形式化定义草稿。
- 推荐证明策略。
- 生成 Lean 证明候选。
- 根据错误信息修改候选。
- 总结证明失败原因。

Lean 负责：

- 检查语法。
- 检查类型。
- 检查证明项。
- 报告构建和检查结果。

Modlattice 负责：

- 验证输入模型和修订。
- 管理正式定义。
- 审查形式化映射完整性。
- 管理证明执行。
- 保存可信证据。
- 决定是否接受证明结果。

Agent 的自动重试必须受到预算控制，不能无限循环生成代码。

## 10. 证明执行流程

```text
Create Proof Obligation
          |
          v
Resolve Formal Definitions
          |
          v
Resolve Assumptions
          |
          v
Generate Lean Project
          |
          v
Static Source Inspection
          |
          v
Execute Lean Build
          |
          v
Check Theorem Proofs
          |
          +------------------+
          |                  |
          v                  v
      Accepted           Rejected
          |                  |
          v                  v
    Collect Evidence    Classify Failure
          |                  |
          v                  v
   Validate Evidence    Agent / Human Review
          |                  |
          v                  v
    PROVED Result       New Obligation
```

### 10.1 重要检查

正式通过前必须确认：

- 目标定理确实存在。
- 目标定理有完整证明项。
- 目标定理不存在未完成证明占位符。
- 使用的公理已登记。
- 没有未经批准的可信逃逸机制。
- 构建环境符合锁定配置。
- 检查结果对应当前源文件。

只执行 `lake build` 而未确认目标定理及其依赖，不足以证明指定 Obligation 已经通过。

## 11. 证明结果与失败分类

| Lean 结果 | Modlattice 处理 |
|---|---|
| 定理通过内核检查 | PROVED 候选 |
| 目标定理不存在 | FAILED |
| 类型错误 | FORMALIZATION_OR_PROOF_ERROR |
| 证明项不完整 | INCOMPLETE_PROOF |
| 使用未批准公理 | TRUST_BOUNDARY_VIOLATION |
| 依赖无法解析 | ENVIRONMENT_ERROR |
| 编译超时 | TIMEOUT |
| Lean 进程异常 | BACKEND_ERROR |

PROVED 候选仍需经过 Modlattice 的证据绑定与可信度评估。

Lean 类型错误通常意味着当前证明构造不成立，不意味着数学命题已经被反驳。

要认定 DISPROVED，必须另行获得有效的反例或否定证明。

## 12. 可信证明证据

每个 Lean 证明证据必须包含：

```rust
pub struct LeanProofEvidence {
    pub obligation_id: ObligationId,
    pub property_id: PropertyId,
    pub model_revision: ModelRevisionRef,
    pub formalization_id: FormalizationId,
    pub lean_version: String,
    pub dependency_lock_hash: String,
    pub source_hash: String,
    pub theorem_name: String,
    pub build_result: BuildResult,
    pub checker_result: CheckerResult,
    pub axiom_report: AxiomReport,
    pub artifact_hash: String,
}
```

证据管理原则：

1. 源文件不可被事后静默修改。
2. 修改源文件必须生成新版本。
3. 证明产物必须能够关联到具体定理。
4. 依赖环境必须可以复现。
5. 证据哈希必须可验证。
6. 证明结果必须绑定模型修订和形式化映射版本。

## 13. Lean 安全检查

必须重点检查：

- `sorry`。
- 未完成证明。
- `axiom`。
- `unsafe` 声明。
- 未批准的外部可信扩展。
- 未锁定依赖。
- 不可信构建脚本。
- 证明源文件与检查结果不一致。

注意：

并非所有 `axiom` 都是错误。数学证明可能需要明确公理，关键是必须登记其来源、范围和批准状态。

同样，Lean 的可信基础不应被简单概括为“编译成功就是绝对可信”。工具链、依赖、扩展和证据绑定均属于可信计算边界。

## 14. Rust 接口设计

建议定义：

```rust
pub trait LeanBackend {
    fn generate_project(
        &self,
        request: &LeanProjectRequest,
    ) -> Result<LeanProject, LeanError>;

    fn build(
        &self,
        project: &LeanProject,
    ) -> Result<LeanBuildResult, LeanError>;

    fn check_obligation(
        &self,
        project: &LeanProject,
        obligation: &ProofObligation,
    ) -> Result<LeanCheckResult, LeanError>;

    fn collect_evidence(
        &self,
        project: &LeanProject,
        result: &LeanCheckResult,
    ) -> Result<LeanProofEvidence, LeanError>;
}
```

所有执行必须经由统一 Capability Executor，应用超时、权限、隔离和审计策略。

## 15. 实施优先级

### P0：Lean 最小可信闭环

- Lean 环境管理。
- Lean 项目生成。
- 形式化定义生成。
- 定理声明生成。
- Lean 构建和检查。
- 目标定理定位。
- 证明结果解析。
- `sorry` 和未批准公理检查。
- 证明证据保存。
- TaskFlow 示例。

### P1：自动化证明能力

- Agent 证明候选生成。
- 错误分类。
- 有预算的自动修复。
- 归纳证明。
- 状态机性质。
- 映射保持性。
- 证明复用与增量检查。

### P2：可信验证增强

- 独立证据复核。
- 证明依赖图。
- 形式化映射完整性验证。
- 多模型联合证明。
- 可复现构建服务。
- 证明质量和复杂度分析。

## 16. PoC 验证计划

| 编号 | 验证目标 | 验收依据 |
|---|---|---|
| POC-LEAN-01 | 环境构建 | 固定 Lean 工具链可复现 |
| POC-LEAN-02 | 数据结构形式化 | TaskFlow 定义通过检查 |
| POC-LEAN-03 | 不变量证明 | 有效 Task 引用 Project 的定理通过 |
| POC-LEAN-04 | 失败识别 | 错误证明被正确分类 |
| POC-LEAN-05 | 公理治理 | 未批准公理不能通过正式验收 |
| POC-LEAN-06 | 证据绑定 | 证明证据关联模型修订和源文件 |
| POC-LEAN-07 | Agent 协作 | Agent 生成的错误证明不能被误判成功 |
| POC-LEAN-08 | 可复现性 | 锁定环境下能够重新检查证明 |

以上为待执行 PoC，不代表已经完成 Lean 工程验证。

## 17. 架构决策

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-027 | Lean 4 作为首期重点定理证明后端 |
| ADR-MODEL-028 | Agent 生成的证明候选默认不可信 |
| ADR-MODEL-029 | 正式证明必须通过可信内核检查 |
| ADR-MODEL-030 | Lean 工具链和依赖必须锁定 |
| ADR-MODEL-031 | 证明结果必须绑定目标定理及源文件 |
| ADR-MODEL-032 | 公理和可信扩展必须显式治理 |
| ADR-MODEL-033 | Lean 构建成功不自动代表指定证明义务通过 |
| ADR-MODEL-034 | 形式化映射完整性与定理证明结果分别评估 |

---

**本规范结论：**

Lean 4 应成为 Modlattice 形式化证明能力的首个重点实现后端。

系统的核心价值不是让 Agent 写出更多 Lean 代码，而是让每个正式证明都能够回答：

- 它对应哪个真实模型？
- 形式化表达覆盖了哪些语义？
- 使用了哪些假设和公理？
- 证明源文件是什么？
- 是否通过可信内核检查？
- 在相同环境下能否重新验证？

只有建立这一完整证据链，Lean 才能真正成为 Modlattice 可治理、可审计、可复现的工程验证能力。