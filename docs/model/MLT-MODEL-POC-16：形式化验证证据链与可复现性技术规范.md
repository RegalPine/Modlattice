# MLT-MODEL-POC-16：形式化验证证据链与可复现性技术规范

**文档编号**：MLT-MODEL-POC-16  
**所属体系**：Modlattice / MLT-MODEL-POC  
**文档类型**：技术验证规范  
**版本**：1.0  
**优先级**：P0  
**状态**：设计待实施

---

## 1. 建设目标与范围

### 1.1 建设背景

Modlattice 已建立多建模语言集成、FSIR、Lean 4、SMT、TLA+ 和形式化验证失败诊断等技术架构。

形式化验证结果必须具备可信证据。

例如：

Lean 返回 PROVED，只能说明特定 Lean 环境接受了特定形式化表达中的证明项。要将其作为 Modlattice 模型的可信证明，还需要确认：

- 证明对应哪个需求和模型版本；
- 原生模型是否正确转换为 FSIR；
- 形式化映射是否完整；
- 使用了哪些假设和抽象；
- 是否存在未经批准的公理；
- Lean 版本和依赖是否一致；
- 证明文件是否可以重新构建；
- 证据是否被修改或替换。

因此，需要建立独立于后端的统一证据体系。

### 1.2 建设目标

1. 建立形式化验证证据本体；
2. 建立端到端证据关联；
3. 建立证据完整性和真实性校验；
4. 建立 Lean、SMT、TLA+ 证据采集标准；
5. 建立可复现执行环境；
6. 建立证据失效与版本变化管理；
7. 建立第三方独立验证机制；
8. 建立证据包导出和归档机制。

### 1.3 设计原则

- Evidence Is First-Class Asset；
- Evidence Must Be Version-Bound；
- Evidence Must Be Content-Addressed；
- Execution Must Be Reproducible；
- Trust Boundary Must Be Explicit；
- Historical Evidence Must Be Immutable；
- Proof Result Must Be Traceable；
- Reproducibility Must Be Independently Testable。

---

## 2. 证据链总体架构

### 2.1 端到端证据链

```text
Requirement
    |
    v
Requirement Revision
    |
    v
Native Model
    |
    v
Model Baseline
    |
    v
Language Adapter
    |
    v
Semantic Projection
    |
    v
Formalization Mapping
    |
    v
FSIR Revision
    |
    v
Assumptions & Abstractions
    |
    v
Proof Obligation
    |
    v
Backend Input
    |
    v
Backend Execution
    |
    v
Backend Result
    |
    v
Trust Assessment
    |
    v
Evidence Bundle
    |
    v
Reproducibility Verification
```

### 2.2 证据层次

| 层次 | 证据类别 | 证明内容 |
|---|---|---|
| E0 | Source Evidence | 原始需求和模型来源 |
| E1 | Model Evidence | 模型身份、版本和基线 |
| E2 | Mapping Evidence | 原生语义到 FSIR 的映射 |
| E3 | Formalization Evidence | FSIR 定义、假设和证明义务 |
| E4 | Backend Evidence | 后端输入、执行和结果 |
| E5 | Trust Evidence | 映射健全性及可信边界评估 |
| E6 | Reproduction Evidence | 独立重新执行和复现结果 |

证据层次不代表所有验证任务都必须生成相同数量的证明文件。每个任务必须声明适用层次和缺失证据。

### 2.3 证据关联

证据关联必须基于稳定 ID 和版本引用。

不得仅依赖：

- 文件名；
- 文件路径；
- 显示名称；
- 时间戳；
- Agent 对话内容。

---

## 3. 证据领域对象

### 3.1 Evidence

```text
Evidence
├── EvidenceId
├── EvidenceType
├── SubjectReference
├── SourceReference
├── ContentHash
├── MediaType
├── StorageReference
├── CreatedAt
├── Producer
├── ProducerVersion
├── IntegrityStatus
├── VerificationStatus
└── Metadata
```

### 3.2 EvidenceBundle

```text
EvidenceBundle
├── BundleId
├── BundleVersion
├── ValidationTaskId
├── BaselineId
├── PropertyId
├── EvidenceReferences
├── TrustAssessmentReference
├── ReproductionManifestReference
├── BundleHash
├── SignatureReference
├── CreatedAt
└── Status
```

EvidenceBundle 是一次正式验证活动的完整证据集合，不是单个日志文件。

### 3.3 EvidenceRelationship

支持以下关系：

- DERIVED_FROM；
- GENERATED_BY；
- VALIDATES；
- PROVES；
- DISPROVES；
- MAPS_TO；
- REPRODUCES；
- SUPERSEDES；
- INVALIDATES；
- DEPENDS_ON。

### 3.4 Evidence Provenance

每项证据必须记录：

- 生产者；
- 生产工具；
- 工具版本；
- 输入对象；
- 输入版本；
- 生成时间；
- 执行上下文；
- 生成方式；
- 完整性信息。

生产者可以是 SYSTEM、BACKEND、ADAPTER、AGENT 或 USER。

Agent 生成的解释报告不能冒充后端原始证据。

---

## 4. 内容完整性与哈希机制

### 4.1 内容寻址

证据对象采用内容寻址方式。

建议首期使用 SHA-256。

```text
ContentHash = SHA256(CanonicalContent)
```

对于结构化 JSON，应明确规范化方式，例如固定字符编码、键排序和数字表示规则。

对于原始 XMI、BPMN XML、Lean 源文件等，应同时保留原始字节内容和必要的规范化表示，不能用规范化内容取代原始资产。

### 4.2 哈希用途

哈希用于：

- 检测内容变化；
- 校验证据包；
- 识别重复对象；
- 验证输入与输出关联；
- 支持独立复现。

哈希本身不证明内容真实，也不证明生产者可信。

### 4.3 证据包完整性

EvidenceBundle 应建立确定性的 Manifest：

```json
{
  "bundle_id": "bundle-example",
  "bundle_version": "1.0",
  "baseline_id": "baseline-example",
  "property_id": "property-example",
  "evidence": [
    {
      "evidence_id": "evidence-model",
      "type": "MODEL_BASELINE",
      "sha256": "..."
    },
    {
      "evidence_id": "evidence-formal",
      "type": "FORMALIZATION",
      "sha256": "..."
    },
    {
      "evidence_id": "evidence-backend",
      "type": "BACKEND_EXECUTION",
      "sha256": "..."
    }
  ]
}
```

以上为结构示例，实际字段以正式 Schema 为准。

### 4.4 数字签名

数字签名作为完整性和来源认证的增强机制。

建议分阶段：

- P0：内容哈希和 Manifest；
- P1：签名、密钥管理和签名验证；
- P2：可信时间戳、外部审计和长期归档增强。

签名只证明签名密钥对应的主体签署了特定内容，不自动证明该主体的结论正确。

---

## 5. Lean 4 证据规范

### 5.1 必须采集的证据

| 证据 | 内容 |
|---|---|
| Lean Source | 定义、定理和证明源码 |
| Lean Toolchain | Lean 版本 |
| Lake Manifest | 依赖锁定 |
| Lake Configuration | 构建配置 |
| Axiom Audit | 公理使用情况 |
| Proof Output | 编译和检查输出 |
| Execution Log | 执行日志 |
| Environment Manifest | 环境信息 |
| Source Hash | 源码哈希 |
| Build Result | 构建结果 |

### 5.2 可信证明条件

Lean 证明证据至少需要：

1. 证明项通过 Lean 内核检查；
2. 对应的源代码和依赖可定位；
3. 工具链版本明确；
4. 公理和可信扩展经过审计；
5. `sorry` 等未完成证明占位被检测；
6. 证明对象与目标定理关联明确；
7. 输入 FSIR 和映射版本固定。

### 5.3 Axiom 审计

必须区分：

- Lean 标准逻辑基础；
- 项目明确批准的公理；
- 项目自行定义的公理；
- 未批准公理；
- 不可信占位或逃逸机制。

不能仅因 Lean 编译通过，就认定所有证明都满足项目可信策略。

### 5.4 证明复现

复现流程：

```text
Evidence Bundle
      |
      v
Verify Hashes
      |
      v
Restore Lean Environment
      |
      v
Load Locked Dependencies
      |
      v
Build Lean Project
      |
      v
Kernel Check
      |
      v
Compare Target Theorem
      |
      v
Record Reproduction Evidence
```

复现成功必须确认重新检查的是同一个目标定理及其对应输入，而不只是整个项目构建成功。

---

## 6. SMT 证据规范

### 6.1 必须采集的证据

- SMT-LIB 输入；
- 约束集合版本；
- 变量与类型声明；
- Solver 名称和版本；
- Solver 配置；
- 资源限制；
- 求解结果；
- SAT Model 或 UNSAT Core（如果后端支持）；
- 执行日志；
- 环境信息；
- 输入和输出哈希。

### 6.2 SAT 复现

SAT 证据必须保存模型赋值。

复现时应：

1. 恢复原始约束；
2. 验证变量声明；
3. 验证赋值满足约束；
4. 检查约束与 FSIR 的对应关系；
5. 记录重新执行结果。

### 6.3 UNSAT 复现

UNSAT 证据必须绑定：

- 原始约束集合；
- 求解器版本；
- 求解器配置；
- 求解结果；
- 可用的 Unsat Core；
- 约束到模型元素的追踪关系。

不同求解器的 UNSAT 结果应独立记录。

### 6.4 UNKNOWN

UNKNOWN 必须保留为独立结果。

不得将 UNKNOWN 转换为：

- PROVED；
- DISPROVED；
- UNSAT；
- SAT。

复现得到不同结果时，应比较求解器版本、配置、资源限制和执行环境。

---

## 7. TLA+ 证据规范

### 7.1 必须采集的证据

- TLA+ Module；
- SANY 解析结果；
- TLC 版本；
- Model Configuration；
- CONSTANTS；
- VARIABLES；
- Initial State；
- Next Relation；
- Invariants；
- Temporal Properties；
- State Constraint；
- Symmetry Configuration；
- State Space Statistics；
- Counterexample Trace；
- Execution Log。

### 7.2 模型检查结果

必须区分：

- MODEL_CHECK_SUCCESS；
- PROPERTY_VIOLATED；
- DEADLOCK_FOUND；
- INCONCLUSIVE；
- TIMEOUT；
- BACKEND_ERROR。

### 7.3 有界与有限状态空间

TLC 的结果必须绑定实际检查的模型配置和状态空间范围。

如果通过 State Constraint、有限常量或其他配置限制了状态空间，证据必须明确记录这些限制。

不能把受限模型检查通过直接解释为所有可能规模、所有配置下的系统性质成立。

### 7.4 反例证据

反例至少包括：

- 初始状态；
- 状态变量；
- 状态转换序列；
- 违反性质的状态；
- 对应模型配置；
- 原始模型版本；
- FSIR 映射关系。

第三方复现时必须验证反例确实满足原始 TLA+ 规范和对应配置。

---

## 8. 可复现执行环境

### 8.1 Environment Manifest

```text
EnvironmentManifest
├── EnvironmentId
├── OperatingSystem
├── Architecture
├── RuntimeVersions
├── CompilerVersions
├── BackendVersions
├── DependencyLockReferences
├── EnvironmentVariables
├── ExecutionLimits
├── ContainerImageDigest
├── NetworkPolicy
└── EnvironmentHash
```

敏感环境变量不得以明文写入证据。

### 8.2 环境固定策略

优先固定：

- 工具版本；
- 依赖版本；
- 构建配置；
- 关键环境参数；
- 后端执行配置；
- 资源限制。

容器镜像摘要可以作为环境固定依据之一，但不能单独证明整个执行环境完整。

### 8.3 可复现等级

| 等级 | 名称 | 定义 |
|---|---|---|
| R0 | TRACEABLE | 输入和执行记录可追踪 |
| R1 | CONTENT_VERIFIABLE | 证据内容和哈希可校验 |
| R2 | ENVIRONMENT_RESTORABLE | 关键执行环境可恢复 |
| R3 | EXECUTION_REPRODUCIBLE | 可以独立重新执行 |
| R4 | RESULT_REPRODUCIBLE | 可以复现相同语义结果及关键证据 |

R4 不要求所有日志字节完全一致。时间、路径、随机标识和并行调度可能导致非语义差异。

### 8.4 非确定性

若后端执行具有非确定性，必须记录：

- 随机种子（如果支持）；
- 并行执行参数；
- 搜索策略；
- 资源限制；
- 依赖版本；
- 实际结果。

无法保证完全确定性时，应声明复现范围，不得声称完全可重复。

---

## 9. 证据失效与版本管理

### 9.1 失效触发条件

以下变化可能导致证据失效：

- Requirement Revision；
- Model Revision；
- Metamodel Version；
- Adapter Version；
- Mapping Version；
- FSIR Version；
- Assumption Version；
- Abstraction Version；
- Property Version；
- Backend Version；
- Environment Version；
- Proof Configuration。

### 9.2 Evidence Status

- VALID；
- STALE；
- INVALIDATED；
- SUPERSEDED；
- REPRODUCIBILITY_FAILED；
- UNDER_REVIEW。

### 9.3 失效传播

```text
Model Revision Changed
        |
        v
Impact Analysis
        |
        v
Find Dependent Mappings
        |
        v
Find Dependent FSIR
        |
        v
Find Dependent Obligations
        |
        v
Find Dependent Evidence
        |
        v
Mark Affected Evidence STALE
        |
        v
Schedule Reverification
```

不能因为某个无关模型发生变化，就无差别地废弃所有证据。

失效传播必须依据真实依赖关系和性质影响范围。

### 9.4 历史证据

所有证据必须保留历史关联。

重新验证产生新 Evidence，不得覆盖旧 Evidence。

---

## 10. 第三方独立验证

### 10.1 独立验证目标

第三方应能够在不信任 Agent 解释和 Modlattice 前端显示结果的情况下，对证据进行检查。

### 10.2 验证步骤

1. 获取 EvidenceBundle；
2. 验证 Manifest；
3. 验证所有内容哈希；
4. 检查 Baseline 和版本关联；
5. 恢复工具链；
6. 检查映射与形式化定义；
7. 重新执行后端；
8. 核对证明或求解结果；
9. 检查可信边界；
10. 形成独立验证报告。

### 10.3 独立验证结果

- INDEPENDENTLY_REPRODUCED；
- INTEGRITY_VERIFIED；
- RESULT_MATCHED；
- RESULT_MISMATCHED；
- ENVIRONMENT_UNAVAILABLE；
- INSUFFICIENT_EVIDENCE；
- TRUST_BOUNDARY_UNACCEPTABLE。

结果可以同时包含多个维度，不能只用一个布尔值概括。

### 10.4 信任边界

第三方验证不能自动解决：

- 原始需求本身是否正确；
- 用户提供的模型是否真实反映现实；
- 形式化映射是否充分表达所有业务语义；
- 假设是否符合实际环境；
- 抽象是否适用于目标性质。

这些问题需要独立的语义审查和领域判断。

---

## 11. 证据存储与导出

### 11.1 存储架构

建议采用：

- SQLite：证据元数据、关联、状态和索引；
- 文件系统：源码、日志、模型、反例和报告；
- 内容寻址存储：去重和完整性校验；
- EvidenceBundle：可移植归档。

### 11.2 目录结构

```text
evidence/
└── <bundle-id>/
    ├── manifest.json
    ├── source/
    │   ├── requirements/
    │   └── models/
    ├── mapping/
    ├── fsir/
    ├── assumptions/
    ├── obligations/
    ├── backends/
    │   ├── lean/
    │   ├── smt/
    │   └── tla/
    ├── environment/
    ├── trust/
    ├── reproduction/
    └── reports/
```

### 11.3 导出要求

证据包必须：

- 可独立复制；
- 有完整 Manifest；
- 包含必要的原始输入；
- 包含内容哈希；
- 包含版本信息；
- 声明缺失证据；
- 声明可信边界；
- 支持离线校验。

不得将敏感密钥、访问令牌或不必要的个人数据导出。

---

## 12. MCP 与 Agent 集成

### 12.1 建议工具

| MCP Tool | 职责 |
|---|---|
| evidence.bundle.create | 创建证据包 |
| evidence.bundle.inspect | 查看证据包 |
| evidence.integrity.verify | 验证证据完整性 |
| evidence.provenance.inspect | 查询证据来源 |
| evidence.reproduction.plan | 生成复现计划 |
| evidence.reproduction.execute | 执行受控复现 |
| evidence.status.inspect | 查询证据状态 |
| evidence.export | 导出证据包 |

### 12.2 Agent 权限

Agent 可以：

- 查询证据；
- 解释证据；
- 创建复现计划；
- 发起授权范围内的复现；
- 生成差异报告。

Agent 不得：

- 修改已封存的历史证据；
- 伪造哈希；
- 将未复现结果标记为已复现；
- 绕过后端执行器；
- 自行修改证据可信等级。

### 12.3 执行安全

第三方复现和后端执行应运行在受控环境中。

必须限制：

- CPU；
- 内存；
- 执行时间；
- 文件系统访问；
- 网络访问；
- 进程权限；
- 外部依赖获取。

不可信证据包不得自动执行其中的脚本。

---

## 13. TaskFlow 综合实验

### 13.1 实验对象

使用 TaskFlow Golden Project：

- Requirement Model；
- UML Class Model；
- UML State Machine；
- BPMN Process；
- C4 Architecture；
- FSIR；
- Lean Proof；
- SMT Constraints；
- TLA+ Specification。

### 13.2 实验任务

| 编号 | 实验 | 验收重点 |
|---|---|---|
| E01 | Requirement 到模型追踪 | 来源完整 |
| E02 | UML 到 FSIR | 映射可追踪 |
| E03 | BPMN 到 FSIR | 流程语义保留 |
| E04 | C4 到 FSIR | 架构语义保留 |
| E05 | Lean 定理证明 | 内核检查可复现 |
| E06 | SMT 约束验证 | SAT/UNSAT 可复现 |
| E07 | TLA+ 模型检查 | 结果与配置绑定 |
| E08 | 证据包完整性检查 | 哈希校验 |
| E09 | 修改模型 Revision | 失效传播正确 |
| E10 | 第三方独立复现 | 结果独立核验 |

### 13.3 故障注入

必须覆盖：

1. 修改模型文件但不更新哈希；
2. 替换 Lean 源文件；
3. 修改 Lake 依赖；
4. 移除必要映射；
5. 修改假设；
6. 替换 SMT 输入；
7. 修改 TLC 配置；
8. 删除反例轨迹；
9. 使用旧 Baseline 生成新报告；
10. 使用不同后端版本重新执行。

系统必须检测对应的完整性、版本或复现差异。

---

## 14. Rust 模块建议

```text
crates/
├── evidence-core/
├── evidence-manifest/
├── evidence-hash/
├── evidence-storage/
├── evidence-provenance/
├── evidence-bundle/
├── evidence-integrity/
├── evidence-trust/
├── evidence-reproduction/
├── evidence-invalidation/
├── evidence-export/
└── evidence-audit/
```

建议接口：

```rust
trait EvidenceRepository {
    fn create(&self, evidence: Evidence) -> Result<EvidenceId>;
    fn get(&self, id: EvidenceId) -> Result<Evidence>;
    fn verify_integrity(&self, id: EvidenceId) -> Result<IntegrityReport>;
    fn list_by_subject(&self, subject: SubjectRef) -> Result<Vec<Evidence>>;
}

trait ReproductionExecutor {
    fn plan(&self, bundle: BundleId) -> Result<ReproductionPlan>;
    fn execute(&self, plan: ReproductionPlan) -> Result<ReproductionResult>;
}
```

以上为接口设计示意，具体异步模型、错误类型和对象生命周期需在实现阶段确定。

---

## 15. 测试与验收

### 15.1 P0

- Evidence 和 EvidenceBundle 创建；
- Manifest 生成；
- SHA-256 完整性校验；
- 证据与 Baseline 绑定；
- Lean 证据采集；
- SMT 证据采集；
- TLA+ 证据采集；
- 工具版本记录；
- 历史证据不可覆盖；
- 版本变化触发失效；
- 证据包离线校验；
- 基本复现流程。

### 15.2 P1

- 数字签名；
- 第三方独立复现；
- 依赖环境恢复；
- 非确定性执行差异分析；
- 多后端证据对比；
- 增量失效传播；
- 证据包长期归档。

### 15.3 P2

- 外部可信时间戳；
- 多机构证据互认；
- 透明审计日志；
- 高可用证据仓库；
- 大规模证据检索。

### 15.4 验收标准

1. 每项正式验证结果可追踪到模型 Baseline；
2. 每项证明可追踪到目标性质和证明义务；
3. 后端原始输入、输出和版本完整保存；
4. 证据内容修改能够被检测；
5. 历史证据不会被覆盖；
6. 证据失效可以传播到相关验证结果；
7. Lean 证明能够独立重新检查；
8. SMT 和 TLA+ 结果能够按原配置重新执行；
9. 复现失败能够形成独立报告；
10. Agent 不能自行提升证据可信等级。

---

## 16. ADR 候选

| ADR | 决策主题 | 候选方向 |
|---|---|---|
| ADR-MODEL-POC-111 | 证据本体 | Evidence 与 EvidenceBundle 分离 |
| ADR-MODEL-POC-112 | 内容完整性 | SHA-256 内容寻址 |
| ADR-MODEL-POC-113 | 证据版本 | 不可变历史证据 |
| ADR-MODEL-POC-114 | Lean 证据 | 内核检查与公理审计 |
| ADR-MODEL-POC-115 | SMT 证据 | 保存原始约束和求解模型 |
| ADR-MODEL-POC-116 | TLA+ 证据 | 保存模型配置与状态轨迹 |
| ADR-MODEL-POC-117 | 环境复现 | Environment Manifest |
| ADR-MODEL-POC-118 | 复现等级 | R0-R4 |
| ADR-MODEL-POC-119 | 证据失效 | 依赖驱动失效传播 |
| ADR-MODEL-POC-120 | 独立验证 | 可移植证据包 |

以上均为候选 ADR，正式登记前需要核对现有 ADR 注册表。

---

## 17. 交付物

1. Evidence Domain Model；
2. EvidenceBundle Schema；
3. Evidence Manifest Schema；
4. Lean Evidence Collector；
5. SMT Evidence Collector；
6. TLA+ Evidence Collector；
7. Environment Manifest；
8. Evidence Integrity Verifier；
9. Evidence Reproduction Engine；
10. Evidence Invalidation Engine；
11. TaskFlow Evidence Golden Dataset；
12. 自动化测试与实验报告。

---

## 18. 结论

MLT-MODEL-POC-16 将形式化验证结果从一次性工具输出提升为可追踪、可校验、可复现的正式工程资产。

必须坚持以下原则：

**证明结果必须绑定输入版本，可信结论必须绑定形式化映射，复现结果必须绑定执行环境，历史证据必须保持不可变。**

形式化证明的可信性不能仅依赖 Lean、SMT 或 TLA+ 的成功状态，而必须由完整的证据链和明确的信任边界共同支撑。

**文档状态：设计待实施，尚未形成实际运行和复现证据。**