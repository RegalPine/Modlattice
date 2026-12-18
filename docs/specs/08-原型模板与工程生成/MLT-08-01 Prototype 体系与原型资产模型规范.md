# MLT-08-01 Prototype 体系与原型资产模型规范

- **规范编号**：MLT-08-01
- **规范名称**：Prototype 体系与原型资产模型规范
- **所属系列**：MLT-08 原型模板与工程生成规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice Prototype 体系的核心概念、资产模型、分类体系、组成结构和生命周期。

Prototype 是 Modlattice 将标准化模型转化为可运行软件工程的关键资产。

本规范重点解决：

1. Prototype 的定义和产品边界。
2. Prototype 与 Model、Mapping、Generator 的关系。
3. Prototype 的分类与组织方式。
4. Prototype 的标准资产组成。
5. Prototype 的版本和依赖管理。
6. Prototype 的复用、组合和扩展机制。
7. Prototype 的验证、发布和退役机制。
8. Prototype 与工程生成流程的衔接。

## 2. Prototype 核心定义

### 2.1 Prototype

Prototype 是一种可版本化、可验证、可复用、可组合的软件工程原型资产。

它定义特定技术栈和工程目标下，如何将 Implementation Model 实例化为真实的软件项目。

Prototype 不只是代码模板，而是包含工程结构、依赖、配置、映射规则、生成规则、扩展点和验证规则的完整工程定义。

### 2.2 Prototype 的核心价值

Prototype 将软件工程中的重复性技术决策和工程结构标准化。

其核心价值包括：

- 统一工程结构。
- 复用技术实现模式。
- 降低工程初始化成本。
- 提高模型到代码的转换一致性。
- 提高生成结果可复现性。
- 建立可治理的技术栈资产。
- 支持工程规范持续演进。

### 2.3 Prototype 与普通模板的区别

| 维度 | 普通代码模板 | Modlattice Prototype |
|---|---|---|
| 核心对象 | 文件和代码片段 | 完整工程原型资产 |
| 输入 | 参数或变量 | 正式模型及配置 |
| 规则 | 模板替换 | 模型映射和生成规则 |
| 结构 | 文件级 | 工程级 |
| 依赖 | 简单依赖声明 | 依赖与兼容性管理 |
| 验证 | 模板可用性 | 模型兼容性和工程验证 |
| 版本 | 模板版本 | 完整资产版本 |
| 复用 | 文件复用 | 工程能力复用 |
| 追踪 | 模板来源 | 模型到工程的追踪关系 |

### 2.4 Prototype 的基本属性

每个 Prototype 必须具有：

- Prototype ID。
- Prototype Name。
- Prototype Version。
- Description。
- Category。
- Technology Profile。
- Supported Model Types。
- Model Mapping。
- Project Structure。
- Dependency Definitions。
- Generation Rules。
- Extension Points。
- Validation Rules。
- Compatibility Definition。
- Lifecycle Status。

## 3. Prototype 在 Modlattice 中的定位

### 3.1 核心工程链路

```text
Requirement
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
Prototype Selection
     |
     v
Prototype Mapping
     |
     v
Generation Engine
     |
     v
Project Instance
     |
     v
Build / Test / Verification
```

### 3.2 Prototype 的职责

Prototype 负责：

- 定义工程技术栈。
- 定义工程目录结构。
- 定义模型到工程的映射。
- 定义文件生成规则。
- 定义依赖和配置。
- 定义工程扩展点。
- 定义工程验证要求。
- 定义生成约束。

### 3.3 Prototype 不负责

Prototype 不负责：

- 需求理解。
- 业务需求管理。
- 领域模型的权威定义。
- 通用模型 Schema 管理。
- 模型语义验证的权威执行。
- Agent 工作流编排。
- 工程生成引擎本身的运行管理。

### 3.4 Prototype 与其他核心资产的边界

| 资产 | 主要职责 |
|---|---|
| Model Schema | 定义模型结构和类型 |
| Model | 表达正式模型内容 |
| Model Mapping | 不同模型之间的转换 |
| Prototype | 定义目标工程原型 |
| Prototype Mapping | 模型到工程的映射 |
| Generator | 执行工程生成 |
| Project Instance | 生成后的工程项目 |

### 3.5 Prototype 与 Generator

Prototype 定义生成什么以及如何生成。

Generator 负责解释 Prototype 并执行生成。

Generator 不应把某个具体技术栈的工程逻辑硬编码为核心引擎的固定能力。

## 4. Prototype 分类体系

### 4.1 按工程类型分类

| 分类 | 说明 |
|---|---|
| Web Application | Web 应用 |
| Backend Service | 后端服务 |
| Frontend Application | 前端应用 |
| Desktop Application | 桌面应用 |
| Mobile Application | 移动应用 |
| CLI Application | 命令行应用 |
| Library / SDK | 类库和 SDK |
| MCP Server | MCP 服务 |
| Data Application | 数据应用 |
| Full-Stack Application | 全栈应用 |

### 4.2 按技术栈分类

例如：

- Java / Spring Boot。
- TypeScript / Node.js。
- React。
- Rust。
- Tauri。
- Python。
- Go。

技术栈分类用于检索和兼容性筛选，不替代 Technology Profile。

### 4.3 按工程架构分类

支持：

- Layered Architecture。
- Hexagonal Architecture。
- Clean Architecture。
- DDD Architecture。
- Modular Monolith。
- Microservices。
- Event-Driven Architecture。
- CQRS Architecture。

架构类型可以组合使用，但必须定义各自的职责边界。

### 4.4 按成熟度分类

- Experimental。
- Development。
- Stable。
- Deprecated。

### 4.5 按适用范围分类

- General Prototype。
- Domain Prototype。
- Organization Prototype。
- Project Prototype。

不同适用范围应具有明确的继承和覆盖规则。

## 5. Prototype 标准资产模型

### 5.1 资产组成

标准 Prototype 包含：

| 资产 | 职责 |
|---|---|
| Prototype Manifest | 原型元数据和入口定义 |
| Technology Profile | 技术栈和版本约束 |
| Model Compatibility | 支持的模型类型和 Schema |
| Prototype Mapping | 模型到工程结构的映射 |
| Project Structure | 工程目录和文件结构 |
| File Templates | 文件生成模板 |
| Dependency Definitions | 依赖定义 |
| Configuration Templates | 配置模板 |
| Generation Rules | 工程生成规则 |
| Extension Points | 扩展点 |
| Validation Rules | 原型验证规则 |
| Build Profile | 构建配置 |
| Test Profile | 测试配置 |
| Runtime Profile | 运行配置 |
| Documentation | 工程文档模板 |

### 5.2 Manifest

Prototype Manifest 是 Prototype 的正式入口和资产清单。

负责声明：

- 身份。
- 版本。
- 资产入口。
- 依赖关系。
- 技术栈。
- 兼容范围。
- 生成能力。
- 生命周期状态。

具体字段结构由 MLT-08-02 定义。

### 5.3 Technology Profile

Technology Profile 描述原型使用的技术环境。

例如：

- Programming Language。
- Runtime。
- Framework。
- Build Tool。
- Package Manager。
- Database。
- UI Framework。
- Deployment Environment。

技术版本必须明确约束或兼容范围。

### 5.4 Model Compatibility

声明 Prototype 可以接受哪些模型作为输入。

至少包含：

- Model Layer。
- Model Type。
- Schema Reference。
- Required Element Types。
- Required Relationship Types。
- Required Properties。
- Compatibility Constraints。

### 5.5 Prototype Mapping

Prototype Mapping 将模型语义映射为工程目标。

例如：

| 模型元素 | 工程目标 |
|---|---|
| Domain Entity | Entity Class |
| Repository Definition | Repository Interface |
| Application Service | Service Class |
| API Endpoint | REST Controller |
| Data Model | Database Schema |
| UI Component | React Component |

具体映射表达及规则执行方式由 MLT-08-03 定义。

### 5.6 Project Structure

定义生成工程的目录和文件组织方式。

例如：

```text
project/
├── src/
│   ├── domain/
│   ├── application/
│   ├── infrastructure/
│   └── interfaces/
├── tests/
├── config/
├── docs/
├── build/
└── README.md
```

以上仅为结构示例，实际目录必须由 Prototype 定义。

### 5.7 File Templates

定义文件的生成方式，包括：

- 文件路径。
- 文件类型。
- 内容模板。
- 模型数据绑定。
- 条件生成规则。
- 文件覆盖策略。

### 5.8 Dependency Definitions

定义工程依赖：

- Dependency ID。
- Package Name。
- Version Constraint。
- Scope。
- Optionality。
- Compatibility。
- Source Registry。

### 5.9 Generation Rules

定义：

- 生成条件。
- 生成顺序。
- 文件命名。
- 代码结构。
- 模型属性绑定。
- 条件分支。
- 生成约束。

### 5.10 Extension Points

定义允许项目扩展的位置。

扩展点不能任意改变 Prototype 的核心语义。

### 5.11 Validation Rules

验证 Prototype 自身的完整性、兼容性和生成条件。

### 5.12 Build / Test / Runtime Profile

分别定义工程构建、测试和运行所需的环境及执行要求。

## 6. Prototype 组合与复用

### 6.1 组合原则

Prototype 可以组合多个可复用的工程能力。

例如：

```text
Spring Boot Application Prototype
        |
        +-- DDD Module
        |
        +-- REST API Module
        |
        +-- Persistence Module
        |
        +-- Security Module
        |
        +-- Observability Module
```

### 6.2 组合类型

- Composition。
- Extension。
- Dependency。
- Overlay。
- Profile Selection。

### 6.3 Composition

将多个 Prototype 模块组合成完整工程原型。

### 6.4 Extension

在不破坏原型核心约束的前提下增加工程能力。

### 6.5 Overlay

允许项目级配置覆盖部分非核心原型配置。

### 6.6 冲突处理

多个模块定义相同工程资源时，必须明确：

- 优先级。
- 合并策略。
- 覆盖策略。
- 冲突处理规则。

不得通过未定义的加载顺序决定最终工程内容。

### 6.7 依赖循环

Prototype 依赖图必须经过验证。

默认禁止无法解析的循环依赖。

## 7. Prototype 版本管理

### 7.1 版本身份

Prototype 必须具有独立身份和版本。

### 7.2 版本内容

版本应固定：

- Manifest。
- Technology Profile。
- Mapping。
- Templates。
- Dependencies。
- Generation Rules。
- Extension Points。
- Validation Rules。

### 7.3 版本不可变

正式发布的 Prototype Version 不允许原地修改。

### 7.4 版本兼容性

需要评估：

- Model Schema Compatibility。
- Model Type Compatibility。
- Mapping Compatibility。
- Dependency Compatibility。
- Generated Project Compatibility。

### 7.5 版本升级

升级必须产生新版本，并记录变化内容。

### 7.6 旧版本支持

已有 Project Instance 应能够追踪其原始 Prototype 版本。

不能因 Prototype 升级而隐式改变历史工程的生成依据。

## 8. Prototype 生命周期

### 8.1 生命周期状态

```text
Draft
  |
  v
Validated
  |
  v
Published
  |
  v
Deprecated
  |
  v
Retired
```

### 8.2 Draft

原型开发和编辑阶段。

### 8.3 Validated

完成结构、依赖、映射和基础生成验证。

### 8.4 Published

正式发布，可供工程生成使用。

### 8.5 Deprecated

不再推荐新项目使用，但允许已有项目继续引用。

### 8.6 Retired

正式退役，不允许新项目绑定。

历史项目仍可读取其历史资产信息。

### 8.7 发布准入

发布前必须完成：

- Manifest 验证。
- 技术依赖验证。
- Mapping 验证。
- 模板验证。
- 扩展点验证。
- 工程生成测试。
- 构建验证。
- 基础测试。

## 9. Prototype 仓库与资产分发

### 9.1 Prototype Repository

Prototype Repository 用于管理和分发正式原型资产。

### 9.2 仓库类型

- Built-in Repository。
- Official Repository。
- Organization Repository。
- Project Repository。
- Local Repository。

### 9.3 资产来源

每个 Prototype 应记录：

- Publisher。
- Source Repository。
- License。
- Provenance。
- Signature（如适用）。

### 9.4 依赖解析

Prototype 依赖必须能够解析到明确版本。

### 9.5 本地缓存

支持本地缓存已发布的 Prototype 版本。

缓存不能改变正式资产内容。

### 9.6 离线使用

应支持使用已缓存的 Prototype 在离线环境下进行生成，但必须检查其依赖是否完整。

## 10. Prototype 与 Project Instance

### 10.1 Project Instance

Project Instance 是 Prototype 实例化产生的软件工程项目。

### 10.2 来源关系

每个正式生成的 Project Instance 应能够追踪：

- Prototype ID。
- Prototype Version。
- Source Model。
- Source Model Version。
- Model Baseline。
- Mapping Version。
- Generation Configuration。
- Generator Version。

### 10.3 工程独立性

生成后的工程可以独立开发和维护。

Prototype 后续升级不得自动覆盖已有工程。

### 10.4 工程再生成

重新生成时必须分析：

- 原始模型变化。
- Prototype 变化。
- 人工修改。
- 文件覆盖策略。
- 生成差异。

### 10.5 工程所有权

Project Instance 应明确区分：

- Generated Artifact。
- User-owned Artifact。
- Shared Artifact。
- Configuration Artifact。

避免将用户手工维护的代码误认为可安全覆盖的生成产物。

## 11. 安全与可信性

### 11.1 不可信 Prototype

第三方 Prototype 默认视为不可信资产。

### 11.2 执行隔离

模板处理、脚本执行和构建操作应采用适当隔离。

### 11.3 依赖安全

必须支持依赖来源、版本和完整性检查。

### 11.4 权限控制

Prototype 发布、修改、删除和共享必须受权限管理。

### 11.5 供应链治理

建议支持：

- 资产完整性校验。
- 发布者身份验证。
- 版本签名。
- 依赖清单。
- 漏洞检查。
- 变更审计。

## 12. Prototype 发现与选择

### 12.1 发现条件

支持根据以下条件搜索：

- 工程类型。
- 技术栈。
- 架构类型。
- 模型类型。
- Schema 兼容性。
- 项目需求。
- 原型成熟度。

### 12.2 选择依据

Prototype 选择必须综合考虑：

- 模型兼容性。
- 技术栈约束。
- 项目目标。
- 工程架构。
- 依赖环境。
- 组织技术标准。

### 12.3 Agent 推荐

Agent 可以根据需求推荐 Prototype。

但正式绑定前必须执行兼容性验证，并根据治理策略获得必要确认。

### 12.4 不兼容处理

不兼容 Prototype 不得仅因为名称或技术栈相似就被强制绑定。

## 13. MCP 能力要求

建议提供：

- `discover_prototypes`
- `get_prototype`
- `get_prototype_manifest`
- `get_prototype_compatibility`
- `validate_prototype`
- `validate_prototype_dependencies`
- `list_prototype_versions`
- `compare_prototype_versions`
- `get_prototype_composition`
- `check_prototype_readiness`
- `select_prototype`
- `get_prototype_lifecycle`

正式发布、退役和删除操作必须受到权限与审批机制约束。

## 14. MVP 实施范围

首期必须支持：

- Prototype 独立资产模型。
- Prototype Manifest。
- Technology Profile。
- Model Compatibility。
- Prototype Mapping 引用。
- Project Structure。
- File Templates。
- Dependency Definitions。
- Generation Rules。
- Extension Points。
- Validation Rules。
- Prototype 版本管理。
- Prototype 生命周期。
- 本地和官方 Prototype Repository。
- Prototype 与 Project Instance 追踪。

暂缓：

- 大规模公共原型市场。
- 自动化跨技术栈组合优化。
- 高级多层 Overlay 冲突求解。
- 分布式原型仓库联邦。
- 自动化供应链风险评分。

## 15. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Prototype 定义 | 能够创建独立 Prototype 资产 |
| AC-02 | Manifest | 支持标准入口和资产清单 |
| AC-03 | 技术配置 | 支持 Technology Profile |
| AC-04 | 模型兼容性 | 支持模型类型和 Schema 约束 |
| AC-05 | 映射引用 | 支持独立 Prototype Mapping |
| AC-06 | 工程结构 | 支持项目目录和文件定义 |
| AC-07 | 依赖管理 | 支持依赖及版本约束 |
| AC-08 | 扩展机制 | 支持受控 Extension Points |
| AC-09 | 组合复用 | 支持 Prototype Composition |
| AC-10 | 版本管理 | 正式版本不可原地修改 |
| AC-11 | 生命周期 | 支持完整生命周期管理 |
| AC-12 | 发布验证 | 支持发布前完整性和生成验证 |
| AC-13 | 仓库管理 | 支持原型发现和版本解析 |
| AC-14 | 工程追踪 | Project Instance 能够追踪 Prototype 版本 |
| AC-15 | 安全治理 | 支持来源、权限和执行隔离要求 |

## 16. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-08-01-D01 | Prototype 是可版本化、可验证、可复用的软件工程原型资产。 |
| MLT-08-01-D02 | Prototype 不等同于代码模板集合。 |
| MLT-08-01-D03 | Prototype 定义工程生成依据，Generator 负责执行生成。 |
| MLT-08-01-D04 | Model Mapping 与 Prototype Mapping 严格区分。 |
| MLT-08-01-D05 | Prototype 必须明确模型兼容性和技术栈约束。 |
| MLT-08-01-D06 | Prototype 由 Manifest、Technology Profile、Mapping、Templates、Dependencies、Rules 和 Profiles 等资产组成。 |
| MLT-08-01-D07 | Prototype 支持组合、扩展、依赖和受控覆盖。 |
| MLT-08-01-D08 | 正式发布的 Prototype Version 不可原地修改。 |
| MLT-08-01-D09 | Prototype 发布前必须通过原型验证和工程生成测试。 |
| MLT-08-01-D10 | Project Instance 必须追踪源模型、Prototype 和 Generator 版本。 |
| MLT-08-01-D11 | Prototype 升级不得自动覆盖已有工程。 |
| MLT-08-01-D12 | 第三方 Prototype 默认视为不可信资产。 |
| MLT-08-01-D13 | Agent 可以推荐 Prototype，但正式绑定必须经过兼容性验证。 |
| MLT-08-01-D14 | Prototype 是模型到工程之间的标准化工程实例化载体。 |

---

**规范结束**