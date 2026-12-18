

# MLT-IMPL-02 Rust Workspace 与工程骨架规范

- **项目名称**：Modlattice
- **规范编号**：MLT-IMPL-02
- **规范版本**：1.0
- **所属阶段**：Implementation Foundation
- **文档状态**：设计基线
- **上游规范**：MLT-IMPL-01、MLT-ARCH-001、MLT-ARCH-002、MLT-ARCH-003、MLT-ARCH-006

---

## 1. 目标与范围

本规范定义 Modlattice 初始 Rust 工程的 Workspace 组织方式、Crate 职责、依赖方向、工程配置及质量门禁。

目标是建立一个能够持续演进的工程骨架，为后续 Domain Kernel、Model Runtime、Repository 和 Capability 等模块提供稳定的代码组织基础。

本规范不负责：
- 定义完整领域对象及其业务行为。
- 实现 Schema 编译和模型运行时。
- 实现 SQLite Repository。
- 实现 REST、MCP、CLI 或桌面端完整功能。
- 冻结所有 Rust 依赖库及其版本。

这些内容由后续实施规范或技术 PoC 确定。

## 2. 工程组织原则

| 原则 | 约束 |
|---|---|
| Workspace First | 使用 Cargo Workspace 统一管理工程 |
| Domain Independence | 领域核心不得依赖具体基础设施 |
| Dependency Direction | 依赖只能指向稳定的下层抽象 |
| Explicit Boundaries | 每个 Crate 必须具有明确职责 |
| Minimal Decomposition | 不为拆分而拆分，避免空壳 Crate |
| Shared Contracts | 公共契约通过明确的领域接口暴露 |
| Reproducible Build | 统一工具链、依赖和构建配置 |
| Testable Architecture | 依赖边界必须能够通过测试检查 |

## 3. Cargo Workspace 组织

采用 Cargo Workspace 管理 Modlattice Rust 工程。

初始建议结构：

```text
modlattice/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── rustfmt.toml
├── clippy.toml
├── README.md
├── LICENSE
├── .gitignore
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
├── tests/
│   ├── architecture/
│   ├── integration/
│   └── golden-project/
├── examples/
│   └── taskflow/
├── docs/
│   ├── architecture/
│   ├── decisions/
│   ├── implementation/
│   └── testing/
└── scripts/
```

上述结构是初始候选基线。实际拆分必须服从模块职责和依赖关系，不要求所有候选 Crate 在第一阶段立即创建。

## 4. Crate 职责划分

| Crate | 核心职责 | 类型 |
|---|---|---|
| modlattice-kernel | 领域基础标识、领域基础抽象 | Library |
| modlattice-common | 非领域通用基础设施类型 | Library |
| modlattice-model | 模型对象、身份、修订和版本 | Library |
| modlattice-schema | Meta-Model、Schema、类型系统 | Library |
| modlattice-repository | Repository Port 和持久化契约 | Library |
| modlattice-capability | Capability 定义、注册和执行契约 | Library |
| modlattice-application | 应用服务和用例编排 | Library |
| modlattice-runtime | 核心运行时装配 | Library |
| modlattice-storage-sqlite | SQLite 持久化适配器 | Library |
| modlattice-cli | 命令行入口 | Binary |
| modlattice-server | 服务端入口 | Binary |

### 4.1 modlattice-kernel

领域内核是 Modlattice 领域基础概念的承载位置。

职责：
- 稳定领域标识类型。
- 领域基础值对象。
- 领域事件基础契约。
- 领域规则所需的基础抽象。

约束：
- 不依赖 SQLite、文件系统、网络协议。
- 不承担通用工具函数集合的职责。
- 不提前引入与当前领域无关的抽象框架。

### 4.2 modlattice-common

用于承载确实跨多个模块共享、但不属于领域本体的基础设施类型。

可包含：
- 通用时间和运行环境辅助类型。
- 通用错误辅助设施。
- 与具体领域无关的基础工具。

禁止：
- 将 Model、Schema、Prototype 等领域对象放入 common。
- 将所有公共类型无差别集中于 common。
- 以 common 作为跨模块依赖循环的临时解决方案。

### 4.3 modlattice-model

负责模型资产的领域表达。

后续承载：
- Model Identity。
- Model Metadata。
- Model Revision。
- Model Version。
- Model Baseline。
- 模型生命周期和状态约束。

不负责：
- SQLite 读写。
- 模型文件管理。
- REST/MCP 协议。
- 工程文件生成。

### 4.4 modlattice-schema

负责模型结构和语义约束体系。

后续承载：
- Meta-Model。
- Schema Definition。
- Schema Identity 与 Version。
- 类型系统。
- 结构约束与语义约束。
- Schema Validation 契约。

不得将 Schema 简化为 JSON Schema 的直接封装。

### 4.5 modlattice-repository

定义领域资产持久化所需的 Repository Port。

负责：
- Repository 接口。
- 查询条件和分页契约。
- 持久化操作结果。
- 并发控制所需的抽象。

不负责具体 SQL 语句和数据库连接。

### 4.6 modlattice-capability

负责正式领域能力的定义和执行契约。

负责：
- Capability Definition。
- Capability Identity。
- Capability Registry 契约。
- Capability Executor 契约。
- 执行结果与状态表达。

不负责 MCP Tool 的协议细节。

### 4.7 modlattice-application

负责业务用例的组织与协调。

例如：
- 创建模型。
- 更新模型。
- 验证模型。
- 保存模型版本。
- 执行模型查询。

应用服务可以依赖领域模块和 Repository Port，但不得直接绑定 SQLite 实现。

### 4.8 modlattice-runtime

负责核心运行时组件装配和生命周期管理。

负责：
- 核心组件初始化。
- 应用服务装配。
- Capability 注册与执行环境构建。
- 运行时配置和依赖注入。

不得成为新的业务逻辑集中地。

### 4.9 modlattice-storage-sqlite

负责 SQLite 技术适配。

包括：
- 数据库连接管理。
- Schema Migration。
- Repository Adapter。
- 事务管理。
- 数据库错误映射。

该 Crate 是基础设施实现，不得反向成为领域模块的依赖。

### 4.10 modlattice-cli 与 modlattice-server

两者属于应用入口。

CLI 面向开发者和自动化脚本；Server 面向远程调用和团队协作。

二者应复用 Application Service 和 Runtime，不得各自实现一套领域规则。

## 5. Crate 依赖方向

### 5.1 依赖关系基线

```text
                  CLI / Server
                       |
                       v
                    Runtime
                       |
                       v
                  Application
                       |
             +---------+---------+
             |         |         |
             v         v         v
           Model     Schema   Capability
             |         |         |
             +---------+---------+
                       |
                       v
                     Kernel

       Repository Port
              ^
              |
       Storage SQLite
```

图示表达逻辑依赖方向，不代表所有 Crate 必须直接依赖 Kernel，也不代表 Repository 必须由 Model 或 Application 之外的所有模块引用。

### 5.2 依赖矩阵

| 调用方 | 允许依赖 | 禁止依赖 |
|---|---|---|
| kernel | 无领域下层依赖 | 所有上层模块 |
| common | 必要的基础库 | 领域业务模块 |
| model | kernel | SQLite、REST、MCP |
| schema | kernel、model（仅确有语义需要时） | SQLite、CLI |
| repository | kernel、model 的必要契约 | SQLite 实现 |
| capability | kernel、必要领域契约 | MCP 协议实现 |
| application | model、schema、repository、capability | SQLite Adapter |
| runtime | application、领域模块、基础设施适配器 | 无限制的业务反向依赖 |
| storage-sqlite | repository、必要领域类型 | application 的业务实现 |
| cli | runtime、application 的公开入口 | 领域内部实现细节 |
| server | runtime、application 的公开入口 | 领域内部实现细节 |

### 5.3 强制约束

1. 禁止循环依赖。
2. 禁止 Domain Crate 依赖 Infrastructure Crate。
3. 禁止领域模块直接依赖协议入口。
4. 禁止通过 common 绕过领域边界。
5. 禁止入口层复制领域业务规则。
6. 禁止 Repository Port 与具体 Adapter 混合定义。

## 6. Workspace Cargo 配置

根目录 `Cargo.toml` 负责统一管理 Workspace 成员、公共包元数据和公共依赖。

建议初始形式：

```toml
[workspace]
resolver = "3"
members = [
    "crates/modlattice-kernel",
    "crates/modlattice-model",
    "crates/modlattice-schema",
    "crates/modlattice-repository",
    "crates/modlattice-capability",
    "crates/modlattice-application",
    "crates/modlattice-runtime",
    "crates/modlattice-storage-sqlite",
    "crates/modlattice-cli",
]

[workspace.package]
version = "0.1.0"
license = "Apache-2.0"
edition = "2024"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
```

说明：
- 上述版本和配置仅作为结构示例，不构成已经完成兼容性验证的依赖冻结。
- `resolver`、Edition 和 MSRV 应通过工具链 PoC 最终确认。
- `modlattice-common` 和 `modlattice-server` 可根据实际需要加入。
- 不要求每个 Crate 引入全部 Workspace Dependencies。

成员 Crate 应通过 Workspace 继承统一配置，避免重复声明和版本漂移。

## 7. Rust 工具链与版本策略

以下内容必须在正式工程初始化时形成明确记录：

| 项目 | 规则 |
|---|---|
| Rust Edition | 统一设置，不允许成员 Crate 自行漂移 |
| MSRV | 明确最低支持版本 |
| Toolchain | 通过 rust-toolchain.toml 管理 |
| Cargo Resolver | 全 Workspace 统一 |
| 依赖版本 | 统一评估和升级 |
| Cargo.lock | 应用工程提交并纳入版本控制 |

具体 Edition、MSRV 和工具链版本在技术验证后冻结，不以未经验证的版本猜测作为正式决策。

## 8. Library 与 Binary 约束

### Library Crate

- 通过 `lib.rs` 暴露受控公共 API。
- 内部实现优先使用 `pub(crate)`。
- 不得为了方便调用而大量使用 `pub`。
- 不得依赖具体运行入口。
- 应支持独立单元测试。

### Binary Crate

- 仅负责启动、配置、适配和装配。
- 不承载领域规则。
- 不直接操作领域内部数据结构。
- 通过 Runtime 或 Application Service 执行业务用例。

Binary 应尽量保持轻量。

## 9. 模块可见性与公共 API

采用显式公共 API 策略：

```rust
mod model_identity;
mod model_metadata;

pub use model_identity::ModelId;
pub use model_metadata::ModelMetadata;
```

约束：
1. 内部模块默认私有。
2. 仅稳定且确有跨 Crate 使用价值的类型进入公共 API。
3. 不允许直接暴露内部存储结构。
4. 不允许将实现细节作为长期公共契约。
5. 公共 API 变更必须评估兼容性影响。

在初期 `0.x` 阶段允许必要调整，但仍需维护变更记录。

## 10. 横切技术能力治理

### 10.1 错误处理

- 领域错误与基础设施错误分离。
- 应用层负责必要的错误转换。
- 对外接口使用统一错误语义。
- 不允许通过字符串拼接代替结构化错误。

### 10.2 序列化

- 优先使用 Serde。
- JSON 作为首期主要交换格式。
- 序列化格式不等于领域模型定义。
- 不允许将数据库行结构直接当作领域对象。

### 10.3 日志与追踪

- 日志应支持结构化字段。
- 执行过程应关联 Execution ID 和 Correlation ID。
- 敏感凭据和访问令牌不得进入日志。
- 追踪实现不得侵入领域模型。

### 10.4 配置

- 区分领域配置、运行时配置和部署配置。
- 默认值必须明确。
- 关键配置应支持校验。
- 不允许将环境变量直接散布在领域模块中。

## 11. 测试与质量门禁

工程必须建立以下质量门禁：

| 门禁 | 检查内容 |
|---|---|
| Format | rustfmt 格式检查 |
| Lint | Clippy 静态检查 |
| Build | Workspace 编译 |
| Unit Test | Crate 单元测试 |
| Integration Test | 跨 Crate 集成测试 |
| Architecture Test | 依赖方向和模块边界 |
| Serialization Test | 关键对象序列化兼容性 |
| Documentation | 公共 API 文档检查 |

建议统一命令：

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo check --workspace
cargo doc --workspace --no-deps
```

实际 CI 应根据目标平台、Feature 和构建模式配置。

## 12. 架构依赖测试

必须建立架构约束检查，重点验证：

- kernel 不依赖其他领域 Crate。
- model 不依赖 SQLite。
- schema 不依赖协议入口。
- application 不依赖具体存储 Adapter。
- capability 不依赖 MCP SDK。
- storage-sqlite 不反向依赖 application。
- CLI 和 Server 不复制领域逻辑。

依赖检查可以采用 Cargo 元数据分析、自动化脚本或架构测试实现。

检查失败应阻止合并。

## 13. 初始工程骨架

初始阶段只创建有实际职责的 Crate。

建议 P0 创建：

```text
crates/
├── modlattice-kernel/
├── modlattice-model/
├── modlattice-schema/
├── modlattice-repository/
├── modlattice-application/
└── modlattice-runtime/
```

根据实际实现需要，再逐步引入：
- modlattice-capability
- modlattice-storage-sqlite
- modlattice-cli
- modlattice-server
- modlattice-common

每个 Crate 至少应具备：
- Cargo.toml。
- lib.rs 或 main.rs。
- 清晰的模块边界。
- 最小有效测试。
- README 或文档中的职责说明。

禁止创建只有空 `lib.rs`、没有实际职责的占位 Crate 来制造工程完整性的假象。

## 14. 实施优先级

### P0：必须完成

1. 建立 Cargo Workspace。
2. 统一工具链和基础配置。
3. 建立核心领域 Crate。
4. 建立依赖方向约束。
5. 建立基础测试与 CI 门禁。
6. 验证 Workspace 可构建。

### P1：逐步完成

1. 引入 SQLite Adapter。
2. 引入 Capability Crate。
3. 引入 CLI。
4. 引入 Server。
5. 增加自动化架构依赖检查。
6. 建立多平台构建验证。

## 15. 验收标准

本规范的工程验收至少满足：

- [ ] Cargo Workspace 能够正常解析。
- [ ] 工程目录与职责定义一致。
- [ ] 所有实际创建的 Crate 均具有明确职责。
- [ ] 不存在循环依赖。
- [ ] 领域模块不依赖基础设施实现。
- [ ] 公共 API 经过显式控制。
- [ ] rustfmt 检查通过。
- [ ] Clippy 检查通过。
- [ ] Workspace 编译通过。
- [ ] 基础单元测试通过。
- [ ] 工具链与 MSRV 决策有记录。
- [ ] 工程初始化结果具备可复现性。

验收结论必须附带实际构建、测试和依赖检查证据。仅完成目录创建不能视为通过。

## 16. 与下一规范的衔接

下一份规范：

**MLT-IMPL-03《Domain Kernel 与基础领域类型实现规范》**

重点定义：
- Modlattice 领域内核的边界。
- 核心领域标识体系。
- Model、Schema、Prototype、Project 等对象的身份基础。
- 领域错误和领域事件的基础表达。
- ExecutionContext 与领域核心的关系。
- Rust 类型设计与序列化边界。
- 稳定身份、值对象与实体的区分。
- Kernel 公共 API 和测试要求。

MLT-IMPL-03 必须以本规范确立的 Workspace 与依赖边界为基础，不得重新定义或破坏已经确定的工程组织原则。

---

**本规范结论：** Modlattice 采用 Cargo Workspace 组织 Rust 工程，以领域内核和领域模块为中心，通过 Repository Port 隔离持久化实现，通过 Runtime 装配应用能力，并将 CLI、Server、MCP 等作为外部接入方式。工程拆分遵循真实职责，不以 Crate 数量衡量架构质量。

