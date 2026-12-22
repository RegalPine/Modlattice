# MLT-MODEL-IMPL-02：多模型统一内核工程结构与模块边界实现规范

- **文档编号**：MLT-MODEL-IMPL-02
- **文档名称**：多模型统一内核工程结构与模块边界实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-IMPL-01、MLT-IMPL-02、MLT-IMPL-03、MLT-IMPL-04、MLT-IMPL-05、MLT-IMPL-06

---

## 1. 建设目标

### 1.1 目标

建立 Modlattice 多建模语言集成与形式化验证工程的 Rust Workspace 结构，确保：

1. 核心领域模型具有稳定的模块边界。
2. 原生建模语言可以独立接入。
3. 存储、解析、映射、验证和形式化后端相互隔离。
4. 各类 Adapter 可以独立开发和测试。
5. MCP、CLI 和其他接口复用相同的应用服务。
6. 后续增加 SysML、ArchiMate 等语言时，不需要重构核心内核。
7. Lean、SMT、TLA+ 不侵入模型内核。

### 1.2 核心设计原则

- Domain Core First；
- Dependency Inversion；
- Native Semantics Preservation；
- Adapter Isolation；
- Explicit Capability Boundaries；
- Backend Independence；
- Testable Architecture；
- Incremental Extensibility。

### 1.3 非目标

本规范不负责：

- 定义全部模型领域对象；
- 实现具体 UML、BPMN、C4 解析器；
- 定义 FSIR 的完整类型体系；
- 实现 Lean、SMT、TLA+ 后端；
- 设计 Agent 工作流；
- 实际生成完整工程代码。

上述内容分别由后续专项规范负责。

---

## 2. 总体工程结构

### 2.1 Rust Workspace

采用 Cargo Workspace 管理多模块工程。

建议结构：

```text
modlattice/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   ├── model-kernel/
│   ├── model-identity/
│   ├── model-metamodel/
│   ├── model-storage/
│   ├── model-repository/
│   ├── model-validation/
│   ├── language-common/
│   ├── language-uml/
│   ├── language-bpmn/
│   ├── language-c4/
│   ├── model-mapping/
│   ├── model-consistency/
│   ├── formal-semantic-ir/
│   ├── formalization-mapping/
│   ├── formal-obligation/
│   ├── formal-backend-common/
│   ├── formal-backend-lean/
│   ├── formal-backend-smt/
│   ├── formal-backend-tla/
│   ├── formal-trust-core/
│   ├── formal-diagnostics/
│   ├── formal-evidence/
│   ├── verification-runtime/
│   ├── modlattice-application/
│   ├── modlattice-mcp/
│   └── modlattice-cli/
├── examples/
│   └── taskflow/
├── fixtures/
│   ├── uml/
│   ├── bpmn/
│   ├── c4/
│   └── taskflow/
├── tests/
│   ├── integration/
│   ├── language/
│   ├── mapping/
│   ├── consistency/
│   ├── formal/
│   └── golden/
├── scripts/
├── docs/
└── evidence/
```

此目录是目标工程结构，不要求首期一次性创建所有 Crate。

### 2.2 Workspace 配置

根目录 `Cargo.toml` 建议：

```toml
[workspace]
resolver = "3"
members = [
    "crates/model-kernel",
    "crates/model-identity",
    "crates/model-metamodel",
    "crates/model-storage",
    "crates/model-repository",
    "crates/model-validation",
    "crates/language-common",
    "crates/language-uml",
    "crates/language-bpmn",
    "crates/language-c4",
    "crates/model-mapping",
    "crates/model-consistency",
    "crates/formal-semantic-ir",
    "crates/formalization-mapping",
    "crates/formal-obligation",
    "crates/formal-backend-common",
    "crates/formal-backend-lean",
    "crates/formal-backend-smt",
    "crates/formal-backend-tla",
    "crates/formal-trust-core",
    "crates/formal-diagnostics",
    "crates/formal-evidence",
    "crates/verification-runtime",
    "crates/modlattice-application",
    "crates/modlattice-mcp",
    "crates/modlattice-cli",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "Apache-2.0"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
uuid = { version = "1", features = ["v4", "serde"] }
sha2 = "0.10"
```

说明：

- Rust Edition 和 Resolver 需要通过实际工具链验证。
- 依赖版本应在工程初始化时锁定。
- 不允许每个 Crate 随意使用不同版本的公共依赖。
- 以上配置为实施模板，不代表已经创建或编译通过。

---

## 3. Crate 职责划分

### 3.1 Model Kernel

**Package：** `modlattice-model-kernel`

职责：

- 统一模型基础对象；
- 模型元素抽象；
- 模型关系抽象；
- 模型元数据；
- 模型内容引用；
- 模型通用生命周期；
- 通用领域错误。

不负责：

- 具体语言解析；
- 数据库访问；
- 文件系统操作；
- 外部证明器执行；
- MCP 协议。

### 3.2 Model Identity

**Package：** `modlattice-model-identity`

职责：

- ModelId；
- ElementId；
- RelationshipId；
- RevisionId；
- BaselineId；
- Identity Mapping；
- Identity Validation。

约束：

身份不能依赖名称、显示标签、文件名或数组下标。

### 3.3 Model Metamodel

**Package：** `modlattice-model-metamodel`

职责：

- Language Descriptor；
- Metamodel Descriptor；
- Metamodel Version；
- Element Type Definition；
- Relationship Type Definition；
- Schema Reference；
- 元模型注册信息。

元模型描述与实际模型实例分离。

### 3.4 Model Storage

**Package：** `modlattice-model-storage`

职责：

- SQLite 持久化；
- 文件内容存储；
- Hash 计算；
- 内容读取；
- 内容完整性检查；
- 数据库迁移；
- 存储事务协调。

不负责模型业务规则。

### 3.5 Model Repository

**Package：** `modlattice-model-repository`

职责：

- Model Asset CRUD；
- Revision 管理；
- Baseline 管理；
- 模型关系持久化；
- Repository 查询；
- 版本冲突检测。

Repository 负责持久化抽象的实现，不负责语言语义解释。

### 3.6 Model Validation

**Package：** `modlattice-model-validation`

职责：

- 通用结构校验；
- 身份完整性校验；
- 引用完整性校验；
- Schema 校验；
- Validation Report。

语言专属语义规则由对应 Adapter 或语言领域模块提供。

### 3.7 Language Common

**Package：** `modlattice-language-common`

职责：

- Adapter Trait；
- Parser Contract；
- Native Model Contract；
- Projection Contract；
- Diagnostic Model；
- Language Registration；
- Round-trip Fidelity；
- Semantic Coverage。

它是语言适配器的公共契约，不承担语言本身的语义。

### 3.8 Language Adapter

| Package | 职责 |
|---|---|
| modlattice-language-uml | UML/XMI 解析与语义保留 |
| modlattice-language-bpmn | BPMN XML 解析与流程语义 |
| modlattice-language-c4 | C4 模型解析与架构语义 |

每个 Adapter 独立维护：

- Native Model；
- Parser；
- Serializer；
- Element Identity；
- Reference Resolver；
- Semantic Extractor；
- Canonical Projection；
- Validation Rules。

禁止将不同语言的原生语义直接放入 Model Kernel。

### 3.9 Model Mapping

**Package：** `modlattice-model-mapping`

职责：

- Mapping Definition；
- Mapping Rule；
- Mapping Planner；
- Mapping Executor；
- Mapping Result；
- Mapping Conflict；
- Mapping Fidelity；
- Mapping Provenance。

不负责直接修改原始模型内容。

### 3.10 Model Consistency

**Package：** `modlattice-model-consistency`

职责：

- Model Relationship Graph；
- Consistency Rule；
- Consistency Planner；
- Structural Validator；
- Semantic Validator；
- Behavioral Validator；
- Conflict Analyzer；
- Consistency Report。

不承担形式化证明器的具体执行。

### 3.11 Formal Semantic IR

**Package：** `modlattice-formal-semantic-ir`

职责：

- Formal Semantic Model；
- Semantic Type；
- Semantic Entity；
- Semantic Relation；
- Semantic State；
- Transition Relation；
- Logical Constraint；
- Temporal Property；
- Assumption；
- Abstraction。

不依赖 Lean、SMT、TLA+ 的具体实现。

### 3.12 Formalization Mapping

**Package：** `modlattice-formalization-mapping`

职责：

- 原生语义到 FSIR 的映射；
- Mapping Coverage；
- Semantic Correspondence；
- Formalization Validation；
- Mapping Soundness Obligations。

### 3.13 Formal Obligation

**Package：** `modlattice-formal-obligation`

职责：

- Proof Obligation；
- Obligation Dependency；
- Property Scope；
- Verification Strategy；
- Obligation Lifecycle。

不直接执行外部后端。

### 3.14 Formal Backend Common

**Package：** `modlattice-formal-backend-common`

职责：

- Backend Capability；
- Backend Request；
- Backend Result；
- Execution Context；
- Backend Diagnostics；
- Backend Version；
- Backend Status。

三个后端必须实现统一的执行契约，但允许保留各自专有结果。

### 3.15 Formal Backend Adapters

| Package | 主要职责 |
|---|---|
| modlattice-formal-backend-lean | Lean 4 项目、定义、证明候选和内核检查 |
| modlattice-formal-backend-smt | SMT-LIB、求解、模型提取 |
| modlattice-formal-backend-tla | TLA+、SANY、TLC、状态轨迹 |

禁止在 Model Kernel 中直接调用任何后端命令。

### 3.16 Trust、Diagnostics 与 Evidence

| Package | 职责 |
|---|---|
| modlattice-formal-trust-core | 证明可信性和适用范围评估 |
| modlattice-formal-diagnostics | 失败分类、根因分析、反例分析、裁决 |
| modlattice-formal-evidence | 证据包、来源、完整性和复现 |

Trust Assessment 不得自行伪造后端执行结果。

Evidence 不得仅依据自然语言说明生成 PROVED 证据。

### 3.17 Application 与 Runtime

**Package：** `modlattice-verification-runtime`

职责：

- 验证任务调度；
- 后端执行编排；
- 资源限制；
- 取消和超时；
- 执行状态管理。

**Package：** `modlattice-application`

职责：

- Model Use Cases；
- Mapping Use Cases；
- Consistency Use Cases；
- Formal Verification Use Cases；
- Evidence Use Cases；
- 统一应用服务。

**Package：** `modlattice-mcp`

职责：

- MCP Tools；
- MCP Resources；
- MCP Prompts；
- 协议输入输出转换；
- Capability 调用。

**Package：** `modlattice-cli`

职责：

- 本地工程命令；
- 模型管理；
- 验证执行；
- 证据检查；
- 工程诊断。

---

## 4. 模块依赖规则

### 4.1 基本依赖方向

```text
CLI / MCP
    |
    v
Application
    |
    v
Domain Core
    |
    v
Domain Ports
    ^
    |
Infrastructure Adapters
```

### 4.2 允许的依赖

| 模块 | 可以依赖 |
|---|---|
| model-kernel | model-identity |
| model-metamodel | model-identity、model-kernel |
| model-storage | 存储基础库 |
| model-repository | model-kernel、model-identity、存储接口 |
| language-common | model-kernel、model-metamodel |
| language-uml | language-common、model-kernel |
| language-bpmn | language-common、model-kernel |
| language-c4 | language-common、model-kernel |
| model-mapping | model-kernel、language-common |
| model-consistency | model-kernel、model-mapping |
| formal-semantic-ir | model-identity、必要的通用领域类型 |
| formalization-mapping | formal-semantic-ir、language-common |
| formal-obligation | formal-semantic-ir |
| formal-backend-common | formal-obligation、formal-semantic-ir |
| formal-backend-lean | formal-backend-common |
| formal-backend-smt | formal-backend-common |
| formal-backend-tla | formal-backend-common |
| formal-trust-core | formal-obligation、formal-evidence 抽象 |
| formal-diagnostics | formal-backend-common、formal-obligation |
| formal-evidence | 通用领域对象和执行记录接口 |
| verification-runtime | 后端接口、调度接口 |
| modlattice-application | Domain、Repository Port、Runtime Port |
| modlattice-mcp | modlattice-application |
| modlattice-cli | modlattice-application |

以上为逻辑依赖建议，最终需要通过 Cargo 依赖图和架构测试验证。

### 4.3 禁止的依赖

1. Model Kernel 不得依赖任何语言 Adapter。
2. Model Kernel 不得依赖数据库实现。
3. UML Adapter 不得依赖 BPMN Adapter。
4. BPMN Adapter 不得依赖 C4 Adapter。
5. FSIR 不得依赖 Lean、SMT 或 TLA+ 的专有结构。
6. Lean Adapter 不得依赖 SMT Adapter。
7. MCP 不得直接依赖 Repository 的具体实现。
8. CLI 不得直接操作 SQLite 表。
9. Agent 不得绕过 Application Service。
10. Evidence 不得依赖某个后端专有日志作为唯一证据来源。

---

## 5. 核心接口边界

### 5.1 Language Adapter

建议公共接口：

```rust
pub trait LanguageAdapter: Send + Sync {
    fn descriptor(&self) -> LanguageDescriptor;

    fn parse(
        &self,
        source: &[u8],
        options: &ParseOptions,
    ) -> Result<NativeModel, AdapterError>;

    fn project(
        &self,
        model: &NativeModel,
    ) -> Result<CanonicalProjection, AdapterError>;

    fn validate(
        &self,
        model: &NativeModel,
    ) -> Result<LanguageValidationReport, AdapterError>;
}
```

说明：

该接口仅作为边界示意。不同语言的 Native Model 应保留各自强类型结构，不应全部退化为无约束 JSON Value。

### 5.2 Model Repository

建议定义抽象接口：

```rust
pub trait ModelRepository: Send + Sync {
    fn create_asset(
        &self,
        asset: NewModelAsset,
    ) -> Result<ModelAsset, RepositoryError>;

    fn get_asset(
        &self,
        id: ModelId,
    ) -> Result<Option<ModelAsset>, RepositoryError>;

    fn create_revision(
        &self,
        revision: NewModelRevision,
    ) -> Result<ModelRevision, RepositoryError>;

    fn get_revision(
        &self,
        id: RevisionId,
    ) -> Result<Option<ModelRevision>, RepositoryError>;

    fn create_baseline(
        &self,
        baseline: NewModelBaseline,
    ) -> Result<ModelBaseline, RepositoryError>;
}
```

具体异步或同步签名应结合 Repository 事务和运行时设计统一确定，避免接口在不同 Crate 中不一致。

### 5.3 Formal Backend

建议公共执行契约：

```rust
pub trait FormalBackend: Send + Sync {
    fn descriptor(&self) -> BackendDescriptor;

    fn validate_capability(
        &self,
        request: &BackendRequest,
    ) -> Result<(), BackendError>;

    fn execute(
        &self,
        request: BackendRequest,
        context: ExecutionContext,
    ) -> BackendExecution;
}
```

其中 `BackendExecution` 可采用异步执行结果，以支持超时、取消和资源监控。

统一接口不应抹去 Lean Proof Term、SMT Model、TLA+ Counterexample Trace 的差异。

---

## 6. 领域对象与基础设施对象分离

### 6.1 领域对象

领域对象包括：

- ModelAsset；
- ModelElement；
- ModelRelationship；
- ModelRevision；
- ModelBaseline；
- MappingDefinition；
- ConsistencyRule；
- FormalSemanticModel；
- ProofObligation；
- TrustAssessment；
- EvidenceBundle。

### 6.2 基础设施对象

基础设施对象包括：

- SqliteConnection；
- FileStorage；
- DatabaseTransaction；
- ProcessHandle；
- BackendProcess；
- FileLock；
- CacheEntry；
- ExecutionWorker。

### 6.3 分离原则

领域对象不能暴露：

- SQL 查询语句；
- 数据库连接；
- 文件路径作为唯一身份；
- 操作系统进程句柄；
- Lean 进程内部对象；
- 求解器内部对象。

基础设施对象不能定义领域语义和业务裁决规则。

---

## 7. 错误处理规范

### 7.1 错误分类

统一错误应区分：

| 错误类型 | 说明 |
|---|---|
| DomainError | 领域规则错误 |
| IdentityError | 身份错误 |
| RepositoryError | 持久化错误 |
| AdapterError | 语言解析或转换错误 |
| MappingError | 映射执行错误 |
| ConsistencyError | 一致性验证执行错误 |
| FormalizationError | 形式化映射错误 |
| BackendError | 后端执行错误 |
| EvidenceError | 证据管理错误 |
| AuthorizationError | 权限错误 |
| ResourceError | 资源限制错误 |

### 7.2 错误与验证结论分离

必须严格区分：

- 系统执行错误；
- 模型不合法；
- 语义不一致；
- 形式化映射不完整；
- 命题被反驳；
- 求解器未知；
- 资源超时；
- 证据不可信。

例如：

Lean 进程退出异常不能转换为 DISPROVED。

SMT 求解器超时不能转换为 UNSAT。

TLC 无法加载模型不能转换为 PROPERTY_VIOLATION。

---

## 8. 序列化与版本兼容

### 8.1 序列化边界

- 领域对象采用明确的序列化 DTO。
- Native Model 保留原生文件内容。
- Canonical Projection 独立序列化。
- FSIR 独立序列化。
- 后端专有输入和输出独立保存。
- Evidence Manifest 使用明确版本。

### 8.2 Schema Version

所有可持久化的关键对象必须携带 Schema Version 或具有明确的版本解析规则。

### 8.3 向前兼容

遇到未知字段、未知类型或扩展内容时：

- 可安全保留的内容必须保留；
- 无法解释的内容必须标记；
- 不允许静默丢弃；
- 不允许未经迁移直接将未知版本解释成当前版本。

---

## 9. 测试工程结构

### 9.1 单元测试

每个 Crate 必须具有自己的单元测试。

测试内容：

- 类型约束；
- 状态转换；
- 身份规则；
- 领域不变量；
- 错误分类；
- 序列化和反序列化。

### 9.2 集成测试

`tests/` 目录用于跨 Crate 验证：

- Repository 与 Storage；
- Adapter 与 Model Kernel；
- Mapping 与 Consistency；
- FSIR 与 Formalization Mapping；
- Backend 与 Verification Runtime；
- Application 与 MCP。

### 9.3 架构测试

必须加入依赖边界检查，防止未来出现循环依赖和越层访问。

至少检查：

1. Kernel 不依赖 Adapter。
2. Domain 不依赖 Infrastructure。
3. Adapter 不互相依赖。
4. FSIR 不依赖后端实现。
5. MCP 不直接依赖存储实现。
6. CLI 不直接操作数据库。

### 9.4 Golden Tests

所有语言 Adapter 必须提供固定 Fixture。

测试结果至少记录：

- 输入 Hash；
- 解析结果；
- Projection；
- Semantic Coverage；
- Diagnostic；
- 预期差异；
- 测试版本。

---

## 10. 工程质量要求

### 10.1 编译质量

必须通过：

```bash
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

命令是否适用于具体 Workspace Feature 配置，需要在实施时确认。

### 10.2 依赖治理

- 禁止无必要的重复依赖；
- 禁止循环依赖；
- 禁止不受控制的 Git 依赖；
- 锁定工具链；
- 锁定依赖；
- 记录许可证；
- 记录安全漏洞；
- 对关键依赖升级执行回归测试。

### 10.3 API 稳定性

公共 Crate API 必须：

- 有明确语义；
- 有文档；
- 有错误类型；
- 有兼容性策略；
- 有测试；
- 避免暴露内部实现细节。

---

## 11. P0/P1/P2 实施优先级

### P0：首期工程骨架

- Workspace；
- model-kernel；
- model-identity；
- model-metamodel；
- model-storage；
- model-repository；
- model-validation；
- language-common；
- 基础测试工程；
- 架构依赖检查。

### P1：语言与形式化扩展

- UML Adapter；
- BPMN Adapter；
- C4 Adapter；
- Model Mapping；
- Model Consistency；
- FSIR；
- Formal Backend Common。

### P2：完整工程能力

- Lean、SMT、TLA+；
- Trust Assessment；
- Diagnostics；
- Evidence；
- Incremental Verification；
- Application；
- MCP；
- CLI；
- Golden Project 综合集成。

---

## 12. 验收标准

### 12.1 工程结构验收

- Workspace 能够正常解析；
- 核心 Crate 能够编译；
- 依赖关系符合规定；
- 无循环依赖；
- 公共依赖版本一致；
- 测试目录和 Fixture 结构明确。

### 12.2 模块边界验收

- Kernel 不包含语言专属语义；
- Adapter 不直接操作数据库；
- FSIR 不依赖特定后端；
- Application 负责用例协调；
- MCP 和 CLI 通过 Application 访问正式能力。

### 12.3 工程质量验收

- 编译成功；
- 单元测试通过；
- 架构测试通过；
- 格式检查通过；
- Clippy 检查通过；
- 依赖锁定文件存在。

以上条件必须通过真实执行结果确认。

---

## 13. ADR 候选

以下决策建议登记为候选：

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-001 | 多模型工程采用 Rust Cargo Workspace |
| ADR-MODEL-IMPL-002 | 统一模型内核与语言 Adapter 分离 |
| ADR-MODEL-IMPL-003 | 原生模型与 Canonical Projection 分离 |
| ADR-MODEL-IMPL-004 | FSIR 与具体形式化后端分离 |
| ADR-MODEL-IMPL-005 | Application 作为统一用例入口 |
| ADR-MODEL-IMPL-006 | MCP 与 CLI 复用 Application Service |
| ADR-MODEL-IMPL-007 | 领域对象与基础设施对象分离 |
| ADR-MODEL-IMPL-008 | 采用架构依赖测试约束模块边界 |

以上编号为候选编号，正式登记前应检查 ADR 注册表。

---

## 14. 交付物

1. Rust Workspace；
2. Workspace 依赖配置；
3. Crate 职责说明；
4. Crate 依赖关系图；
5. 核心接口定义；
6. 错误类型规范；
7. 测试工程结构；
8. 架构依赖检查；
9. 工程初始化脚本；
10. 构建与测试报告；
11. ADR 记录。

---

## 15. 下一步

下一份规范：

**MLT-MODEL-IMPL-03《多模型统一资产与原生语义对象实现规范》**

重点确定：

- ModelAsset；
- NativeModel；
- CanonicalProjection；
- ModelElement；
- ModelRelationship；
- Native Extension；
- Semantic Coverage；
- 原生内容与统一索引的关系；
- Rust 领域对象设计；
- 序列化和测试策略。

本规范的目标是让 Modlattice 真正拥有一个既能统一管理模型资产，又不破坏 UML、BPMN、C4 原生语义的模型内核。