# MLT-ARCH-008：Prototype Registry 与工程原型运行时架构

**项目：** Modlattice  
**系列：** Architecture Refinement  
**文档编号：** MLT-ARCH-008  
**版本：** 1.0  
**状态：** Architecture Design  
**文档类型：** 技术架构规范

---

## 1. 设计目标

本规范定义 Modlattice 工程原型（Prototype）的资产模型、注册发现机制、版本管理、运行时装载、验证与执行环境。

Prototype 是 Modlattice 将规范化模型转化为可运行软件工程的核心工程资产。

它不是普通代码模板、脚手架命令或 Prompt 集合，而是具有明确工程能力、技术约束、模型适配规则、生成策略和验证标准的可版本化工程原型。

核心目标：

1. 建立统一 Prototype 资产定义。
2. 支持 Prototype 注册、发现、检查和版本管理。
3. 定义 Prototype 与模型体系之间的关联。
4. 为 Prototype Mapping 和 Generator 提供稳定输入。
5. 支持 Prototype 的完整性、安全性和兼容性验证。
6. 支持本地原型资产管理和未来远程原型仓库。
7. 确保工程生成基于正式 Prototype，而不是任意 Prompt。

核心原则：

- Prototype First-Class Asset：Prototype 是正式领域资产。
- Versioned Prototype：Prototype 必须版本化。
- Contract Driven：Prototype 必须声明工程契约。
- Model Compatible：Prototype 必须声明模型适配范围。
- Reproducible：Prototype 必须支持可复现装载和生成。
- Governed Execution：Prototype 的执行必须受到安全治理。

## 2. Prototype 的定位与边界

### 2.1 Prototype 定义

Prototype 是一组经过组织和验证的软件工程原型资产，用于将 Implementation Model 映射为具体工程结构、技术实现和可运行项目。

一个完整 Prototype 可以包含：

- 工程目录结构。
- 技术栈定义。
- 工程依赖清单。
- 工程文件模板。
- 代码生成规则。
- Prototype Mapping 定义。
- 构建与测试配置。
- 运行配置。
- 工程约束。
- 验证规则。
- 扩展点定义。
- 版本和兼容性信息。

### 2.2 Prototype 不是什么

Prototype 不等于：

| 概念 | 区别 |
|---|---|
| Code Snippet | 单段代码，不具备完整工程契约 |
| Prompt Template | 语言模型指令，不具备确定工程结构 |
| Scaffolding Script | 初始化脚本，不一定理解模型语义 |
| Project Template | 可以是 Prototype 的内容组成，但不足以表达完整能力 |
| Generator | 执行生成操作的引擎 |
| Mapping | 模型与工程结构之间的映射规则 |

Prototype 是工程原型资产的完整定义，Generator 是消费该资产并执行工程实例化的运行时。

### 2.3 Prototype 在主链中的位置

```text
Requirement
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
    +----------------------+
                           |
                           v
                    Prototype Registry
                           |
                           v
                    Prototype Runtime
                           |
                           v
                    Prototype Mapping
                           |
                           v
                    Generator
                           |
                           v
                    Project Instance
```

Prototype 不属于五层模型体系中的一个模型层。

它是工程实例化所依赖的独立工程资产。

## 3. 总体架构

### 3.1 逻辑结构

```text
                 Prototype Consumer
                         |
             +-----------+-----------+
             |                       |
       Agent / Workflow        Generator Runtime
             |                       |
             +-----------+-----------+
                         |
                  Prototype Service
                         |
                  Prototype Registry
                         |
             +-----------+-----------+
             |                       |
       Prototype Catalog       Version Resolver
             |                       |
             +-----------+-----------+
                         |
                  Prototype Runtime
                         |
        +----------------+----------------+
        |                |                |
   Manifest Loader   Asset Resolver   Contract Validator
        |                |                |
        +----------------+----------------+
                         |
                  Prototype Package
                         |
              Local / Remote Storage
```

### 3.2 核心组件

| 组件 | 职责 |
|---|---|
| Prototype Registry | 原型资产注册与索引 |
| Prototype Catalog | 原型元数据管理 |
| Prototype Version Manager | 原型版本管理 |
| Prototype Discovery Service | 原型发现和筛选 |
| Prototype Resolver | 版本与依赖解析 |
| Prototype Loader | 原型装载 |
| Asset Resolver | 原型内部资产定位 |
| Contract Validator | 原型契约验证 |
| Compatibility Checker | 模型和环境兼容性检查 |
| Prototype Runtime | 原型运行时上下文 |
| Prototype Storage Adapter | 本地或远程存储适配 |

首期采用模块化单体内部组件，不要求将这些组件部署为独立服务。

## 4. Prototype 资产模型

### 4.1 Prototype Definition

Prototype Definition 是原型的正式身份与基本元数据。

建议字段：

```text
PrototypeDefinition
  prototype_id
  name
  description
  category
  owner
  status
  latest_version
  created_at
  updated_at
  tags
```

`prototype_id` 是稳定身份，不应依赖文件夹名称或展示名称。

### 4.2 Prototype Manifest

每个可发布 Prototype 必须具有 Manifest。

建议结构：

```yaml
prototype:
  id: prototype.react-web
  name: React Web Application
  version: 1.0.0
  description: React and TypeScript application prototype

  runtime:
    type: node
    version_constraint: ">=20"

  stack:
    frontend: react
    language: typescript
    bundler: vite
    ui: radix-ui

  model_compatibility:
    model_types:
      - software.application
      - software.ui
      - implementation.project

  mapping:
    manifest: mappings/

  assets:
    templates: templates/
    configs: configs/
    scripts: scripts/

  generation:
    entrypoint: generate.yaml
    output_mode: workspace

  verification:
    build: true
    test: true
```

上述内容是结构示例，不是首期必须冻结的具体 YAML 规范。

Manifest 格式需要在后续 Prototype Schema 中正式定义。

### 4.3 Prototype Package

Prototype Package 是一个可装载、可校验、可发布的原型资产包。

建议目录：

```text
prototype/
├── manifest.yaml
├── mappings/
│   ├── application.yaml
│   ├── ui.yaml
│   └── implementation.yaml
├── templates/
│   ├── project/
│   ├── source/
│   └── config/
├── assets/
├── scripts/
├── verification/
│   ├── build.yaml
│   └── test.yaml
├── dependencies/
└── README.md
```

目录结构属于建议基线，允许通过版本化规范扩展。

不能通过扫描目录猜测 Prototype 的业务语义。

正式语义必须来自 Manifest 和相关契约定义。

## 5. Prototype 分类体系

Prototype 应根据工程目标和实例化能力分类。

建议首期支持以下分类：

| 分类 | 说明 |
|---|---|
| Application Prototype | 完整应用工程 |
| Service Prototype | 后端服务工程 |
| Frontend Prototype | 前端应用工程 |
| Desktop Prototype | 桌面应用工程 |
| Library Prototype | 软件库工程 |
| Integration Prototype | 集成和适配工程 |

分类仅用于发现和组织，不代表固定技术栈。

一个 Prototype 可以同时声明多个适用场景，但必须明确其主要工程目标。

## 6. Prototype Registry

### 6.1 注册职责

Registry 负责：

- 注册 Prototype 身份。
- 保存 Prototype 元数据。
- 管理版本记录。
- 索引技术栈和适用范围。
- 查询可用 Prototype。
- 解析指定版本。
- 管理发布和弃用状态。
- 记录资产来源和完整性信息。

Registry 不负责：

- 解释模型语义。
- 执行模型转换。
- 生成工程文件。
- 执行构建和测试。
- 代替 Generator。

### 6.2 版本模型

Prototype Version 必须不可变。

建议记录：

```text
PrototypeVersion
  prototype_version_id
  prototype_id
  version
  manifest_ref
  package_ref
  package_hash
  compatibility
  release_status
  published_at
```

规则：

1. 已发布版本不可原位修改。
2. 修改已发布资产必须发布新版本。
3. Prototype Version 必须绑定确定的 Package。
4. Manifest 和 Package 必须属于同一版本。
5. 版本解析结果必须可追踪。
6. 版本撤回不应破坏历史生成记录。

### 6.3 生命周期

```text
DRAFT
  |
  v
VALIDATING
  |
  v
VALIDATED
  |
  v
PUBLISHED
  |
  v
DEPRECATED
  |
  v
RETIRED
```

状态定义：

| 状态 | 含义 |
|---|---|
| DRAFT | 正在开发 |
| VALIDATING | 正在执行验证 |
| VALIDATED | 验证通过 |
| PUBLISHED | 可以被正式使用 |
| DEPRECATED | 不建议新项目使用 |
| RETIRED | 停止使用 |

只有 PUBLISHED 状态的 Prototype Version 可以作为常规工程生成输入。

特殊历史重现任务可依据治理策略使用已弃用版本，但必须明确记录。

## 7. Prototype 发现与选择

### 7.1 发现输入

Prototype Discovery Service 应根据以下信息进行筛选：

- Implementation Model 类型。
- 软件架构类型。
- 目标运行环境。
- 编程语言。
- 技术栈。
- 目标平台。
- 工程能力要求。
- 依赖约束。
- Prototype 状态。
- 兼容性要求。

### 7.2 发现流程

```text
Receive Discovery Request
          |
Read Implementation Model
          |
Extract Technical Constraints
          |
Query Prototype Catalog
          |
Filter by Model Compatibility
          |
Filter by Runtime Compatibility
          |
Check Prototype Status
          |
Rank Suitable Candidates
          |
Return Candidate Descriptors
```

### 7.3 选择责任

Agent 可以根据业务需求、技术约束和候选原型信息提出 Prototype 选择建议。

Modlattice 必须负责检查：

- 原型是否存在。
- 版本是否明确。
- 原型是否已发布。
- 模型类型是否兼容。
- 技术约束是否满足。
- 必要的映射是否完整。

不能仅凭 Agent 的自然语言判断认定 Prototype 可用。

### 7.4 选择结果

建议结构：

```text
PrototypeSelection
  selection_id
  project_id
  implementation_model_ref
  prototype_id
  prototype_version
  compatibility_result
  mapping_ref
  selection_reason
  selected_by
  created_at
```

选择结果必须能够关联具体模型 Revision 或 Baseline。

## 8. Prototype Runtime

### 8.1 定位

Prototype Runtime 是 Prototype Package 的受控装载与运行环境。

它提供：

- Manifest 解析。
- Package 完整性检查。
- 内部资产定位。
- Prototype 依赖解析。
- 兼容性检查。
- 运行配置构建。
- 映射规则装载。
- 生成环境信息。

它不应直接执行不可信脚本。

### 8.2 装载流程

```text
Resolve Prototype Version
          |
Retrieve Prototype Package
          |
Verify Package Hash
          |
Parse Manifest
          |
Validate Manifest Schema
          |
Resolve Dependencies
          |
Check Runtime Compatibility
          |
Load Mapping Definitions
          |
Create Prototype Context
```

### 8.3 Prototype Context

建议包含：

```text
PrototypeContext
  prototype_id
  prototype_version
  package_ref
  package_hash
  manifest
  runtime_constraints
  mapping_definitions
  asset_resolver
  execution_policy
```

Prototype Context 是运行时对象，不是新的持久化领域资产。

### 8.4 运行时隔离

Prototype 中的脚本、命令和构建任务属于潜在不可信执行内容。

必须：

1. 在明确的执行环境中运行。
2. 限制文件访问范围。
3. 限制网络访问。
4. 限制进程权限。
5. 限制 CPU、内存和执行时间。
6. 记录命令及执行结果。
7. 对外部依赖进行来源和完整性检查。

首期可以采用受控本地进程执行，但必须将执行接口设计为可替换的 Runtime Adapter。

## 9. Prototype 契约与兼容性

### 9.1 基础契约

每个 Prototype 必须声明：

- 支持的模型类型。
- 支持的 Schema 或 Schema 版本范围。
- 技术栈和版本约束。
- 目标运行平台。
- 必需依赖。
- 生成入口。
- 输出结构。
- 验证方式。
- 不支持的能力。

### 9.2 兼容性维度

| 维度 | 检查内容 |
|---|---|
| Model Compatibility | 模型类型是否支持 |
| Schema Compatibility | Schema 版本是否支持 |
| Runtime Compatibility | 运行环境是否满足 |
| Dependency Compatibility | 依赖版本是否冲突 |
| Mapping Compatibility | 映射规则是否完整 |
| Platform Compatibility | 目标平台是否支持 |

### 9.3 兼容性结果

建议统一结果：

- COMPATIBLE
- COMPATIBLE_WITH_WARNINGS
- INCOMPATIBLE
- UNKNOWN

UNKNOWN 不能自动等同于 COMPATIBLE。

对于关键生成约束，UNKNOWN 应阻止正式生成，除非明确的治理策略允许并记录风险接受。

## 10. Prototype 依赖管理

Prototype 可以依赖：

- 其他 Prototype。
- 共享模板资产。
- 生成规则包。
- 构建工具。
- 运行时组件。
- 外部软件依赖。

依赖声明必须具有版本约束。

Prototype Resolver 负责解析依赖并形成确定的依赖集合。

首期不要求支持任意复杂的依赖求解器，但必须拒绝：

- 循环依赖。
- 无法解析的强制依赖。
- 不兼容版本。
- 未授权的外部依赖来源。

工程生成前应记录实际解析出的依赖版本。

## 11. Prototype 验证

### 11.1 验证层次

| 验证类型 | 内容 |
|---|---|
| Manifest Validation | Manifest 结构合法 |
| Package Validation | 包结构和文件完整 |
| Integrity Validation | 内容哈希正确 |
| Dependency Validation | 依赖可解析 |
| Compatibility Validation | 模型和环境兼容 |
| Mapping Validation | 映射规则有效 |
| Generation Smoke Test | 能够执行基本生成 |
| Build/Test Validation | 生成工程能够构建和测试 |

### 11.2 发布条件

Prototype 发布前必须满足：

1. Manifest 校验通过。
2. Package 完整性校验通过。
3. 强制依赖可以解析。
4. 模型兼容性声明有效。
5. Mapping 引用完整。
6. 必要生成测试通过。
7. 发布版本与 Package Hash 绑定。

验证报告必须保留，不能只保存一个简单的 `valid=true`。

## 12. 与 Generator 的协作

### 12.1 职责边界

| Prototype Runtime | Generator Runtime |
|---|---|
| 装载原型 | 执行生成 |
| 解析 Manifest | 解释生成计划 |
| 提供模板资产 | 生成工程文件 |
| 提供 Mapping 定义 | 执行 Mapping |
| 检查原型兼容性 | 检查生成前置条件 |
| 提供运行配置 | 管理生成过程 |

### 12.2 输入输出

Prototype Runtime 输出：

- Prototype Context。
- 确定的 Package Version。
- Mapping Definitions。
- Template Assets。
- Runtime Constraints。
- Dependency Resolution Result。

Generator Runtime 消费这些输入并创建 Project Instance。

### 12.3 生成可复现性

生成记录必须保存：

- prototype_id。
- prototype_version。
- package_hash。
- manifest_version。
- mapping_version。
- generator_version。
- runtime_version。
- dependency_lock。
- input_baseline_id。

若依赖内容或生成器版本无法确定，则应明确标记生成结果的可复现性限制。

## 13. 本地与远程 Prototype 存储

### 13.1 Local Registry

首期优先支持本地 Prototype Registry。

适用于：

- 内置原型。
- 用户自定义原型。
- 项目私有原型。
- 本地开发和验证。

本地 Registry 通过元数据数据库与文件系统管理资产。

### 13.2 Remote Registry

后续可支持远程原型仓库。

适用于：

- 团队共享原型。
- 组织级标准原型。
- 官方发布原型。
- 第三方扩展原型。

远程仓库需要额外支持：

- 身份认证。
- 访问权限。
- 版本发布。
- Package 下载。
- 完整性校验。
- 来源可信度。
- 缓存与离线使用。

本地和远程 Registry 必须使用一致的 Prototype Definition 和 Manifest 契约。

## 14. P0 / P1 实施范围

### 14.1 P0

| 能力 | 要求 |
|---|---|
| Prototype Definition | 原型基础元数据 |
| Prototype Manifest | 正式原型描述 |
| Prototype Package | 可装载资产包 |
| Prototype Registry | 本地注册和查询 |
| Version Management | 不可变版本 |
| Prototype Discovery | 按模型和技术约束发现 |
| Prototype Loader | 原型装载 |
| Package Integrity | 完整性校验 |
| Compatibility Checker | 基础兼容性检查 |
| Mapping Integration | 映射定义装载 |
| Prototype Validation | 发布前验证 |
| Local Storage | 本地资产存储 |

### 14.2 P1

- 远程 Registry。
- 组织级原型共享。
- 高级依赖求解。
- Prototype 市场。
- 第三方原型签名验证。
- 高级运行沙箱。
- 自动化原型升级建议。
- Prototype 组合与继承。
- 多平台运行时矩阵。
- 原型兼容性历史分析。

## 15. 验收标准

1. 能够创建和注册 Prototype。
2. Prototype 具有稳定身份。
3. 每个正式版本绑定确定 Package。
4. Manifest 能描述技术栈、模型兼容性和生成入口。
5. 能够根据 Implementation Model 发现候选 Prototype。
6. 能够解析明确的 Prototype Version。
7. Prototype Package 可以执行完整性校验。
8. 不兼容 Prototype 不得进入正常生成流程。
9. Prototype Mapping 能够从正式 Package 中装载。
10. 已发布 Prototype 不允许原位修改。
11. Prototype 脚本和命令受到执行环境约束。
12. 工程生成记录能够追溯 Prototype 版本和内容哈希。

### 15.1 Golden Project 验收

TaskFlow 案例至少验证：

- 注册一个 React + TypeScript + Vite 应用 Prototype。
- Manifest 声明技术栈和模型适用范围。
- Package 能够正确装载。
- Prototype 能够被发现和检查。
- 解析固定版本。
- 检查模型和 Schema 兼容性。
- 装载对应 Mapping。
- 完成基础生成冒烟测试。
- 修改 Prototype 后发布新版本，不覆盖旧版本。

这些属于待执行验收要求，不代表原型已完成真实运行验证。

## 16. 与后续架构文档的关系

| 文档 | 关系 |
|---|---|
| MLT-ARCH-004 | 使用 Schema 和类型系统定义 Prototype Manifest 契约 |
| MLT-ARCH-005 | 使用统一资产存储和版本管理机制 |
| MLT-ARCH-006 | 通过 Application Capability 对外提供原型能力 |
| MLT-ARCH-007 | 通过 Agent 和 MCP 发现、检查 Prototype |
| MLT-ARCH-009 | 为 Mapping 和 Generator 提供运行时输入 |
| MLT-ARCH-010 | 为 Project Workspace 提供工程初始化约束 |
| MLT-ARCH-011 | 为生成结果提供 Prototype 来源追踪 |
| MLT-ARCH-012 | 依赖权限、签名、审计和执行安全治理 |

## 17. 架构决策摘要

| 决策项 | 当前决策 |
|---|---|
| Prototype 定位 | 正式工程原型资产 |
| Prototype Identity | 独立 prototype_id |
| 原型描述 | Manifest |
| 原型分发 | Prototype Package |
| 版本管理 | 不可变 Prototype Version |
| 注册机制 | Prototype Registry |
| 装载机制 | Prototype Runtime |
| 发现机制 | 模型与技术约束驱动 |
| 兼容性 | 独立兼容性检查 |
| 映射规则 | 由 Prototype 声明并由运行时装载 |
| 首期存储 | 本地数据库 + 文件系统 |
| 远程仓库 | P1 |
| 脚本执行 | 受控 Runtime Adapter |

**最终架构原则：Prototype 是可版本化、可验证、可复用的工程原型资产。它将模型语义与具体工程实现连接起来，但不取代模型体系、Mapping 规则或 Generator。Modlattice 必须以正式 Prototype 契约作为工程实例化的基础，而不是依赖任意模板和 Prompt 临时拼装工程。**