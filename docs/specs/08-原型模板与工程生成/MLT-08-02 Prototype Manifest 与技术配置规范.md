# MLT-08-02 Prototype Manifest 与技术配置规范

- **规范编号**：MLT-08-02
- **规范名称**：Prototype Manifest 与技术配置规范
- **所属系列**：MLT-08 原型模板与工程生成规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice Prototype Manifest 的标准结构、字段语义、技术配置、兼容性声明、依赖约束和版本解析规则。

核心目标：

1. 建立统一的 Prototype Manifest 格式。
2. 使 Prototype 能够被机器读取和解析。
3. 支持 Agent 发现和理解 Prototype 能力。
4. 支持 Generator 根据 Manifest 装载生成资产。
5. 建立技术栈和运行环境的标准表达。
6. 建立模型兼容性和版本约束。
7. 支持依赖解析、锁定和完整性检查。
8. 确保不同 Prototype Repository 之间具有一致的互操作能力。

## 2. Manifest 核心定义

### 2.1 Prototype Manifest

Prototype Manifest 是 Prototype 的机器可读正式描述文件。

它是 Prototype 资产包的入口，声明原型身份、版本、能力、技术栈、兼容性、依赖、资产入口和生成要求。

### 2.2 核心职责

Manifest 负责声明：

- Prototype Identity。
- Prototype Metadata。
- Prototype Version。
- Technology Profile。
- Model Compatibility。
- Asset References。
- Dependency Definitions。
- Generation Capabilities。
- Validation Requirements。
- Lifecycle Metadata。

### 2.3 非职责范围

Manifest 不负责：

- 实际模型内容。
- 具体代码生成算法实现。
- Generator 运行时状态。
- 项目运行时业务数据。
- Agent 推理过程。
- 动态修改已发布原型资产。

### 2.4 标准文件名

首期统一采用：

`prototype.yaml`

首期使用 YAML 作为人工维护友好的 Manifest 表达格式。

系统内部应解析为统一的结构化对象。

JSON 可以作为交换和 API 输出格式，但不得形成第二套独立语义。

## 3. Manifest 顶层结构

### 3.1 标准结构

```yaml
manifestVersion: "1.0"

prototype:
  id: "com.example.spring-boot-ddd"
  name: "Spring Boot DDD Application"
  version: "1.0.0"
  description: "Spring Boot application with DDD architecture"
  category: "backend-service"

publisher:
  id: "com.example"
  name: "Example Organization"

metadata:
  tags:
    - java
    - spring-boot
    - ddd
  license: "Apache-2.0"

technology:
  profile: "java-spring-boot"
  language:
    name: "Java"
    version: "21"
  runtime:
    name: "JDK"
    version: "21"
  frameworks:
    - name: "Spring Boot"
      version: "3.5.x"
  build:
    tool: "Maven"
    version: "3.9.x"

compatibility:
  modelLayers:
    - "implementation"
  schemaRequirements: []
  modelTypes: []

dependencies: []

assets:
  mappings: "mappings/"
  templates: "templates/"
  structures: "structures/"
  rules: "rules/"
  profiles: "profiles/"

generation:
  entrypoint: "generation/plan.yaml"
  capabilities:
    - "project-generation"
    - "incremental-generation"

validation:
  rules: "validation/"
  requiredChecks:
    - "manifest"
    - "dependencies"
    - "mapping"
    - "templates"

lifecycle:
  status: "draft"
```

以上为结构示例，正式字段约束以本规范定义为准。

### 3.2 顶层字段

| 字段 | 必需 | 说明 |
|---|---|---|
| manifestVersion | 是 | Manifest 格式版本 |
| prototype | 是 | 原型身份和基本信息 |
| publisher | 是 | 发布者信息 |
| metadata | 是 | 描述和标签 |
| technology | 是 | 技术栈配置 |
| compatibility | 是 | 模型兼容性 |
| dependencies | 否 | 原型依赖 |
| assets | 是 | 资产入口 |
| generation | 是 | 生成能力声明 |
| validation | 是 | 验证配置 |
| lifecycle | 是 | 生命周期信息 |

### 3.3 字段约束

Manifest 必须：

- 使用明确字段名称。
- 使用确定的数据类型。
- 拒绝未知的关键字段。
- 保留可扩展字段命名空间。
- 不允许通过隐式默认值改变工程语义。
- 支持 Schema 验证。

## 4. Prototype Identity

### 4.1 Prototype ID

Prototype ID 必须全局稳定且唯一。

建议使用反向域名形式：

`io.example.spring-boot-ddd`

### 4.2 Prototype Name

名称用于展示，不作为资产唯一标识。

### 4.3 Version

Prototype Version 使用明确版本号。

首期采用 Semantic Versioning 兼容原则：

- MAJOR：不兼容变化。
- MINOR：向后兼容的能力扩展。
- PATCH：向后兼容的问题修复。

### 4.4 Manifest Version 与 Prototype Version

两者必须分离：

- Manifest Version：Manifest 结构契约版本。
- Prototype Version：原型资产自身版本。

Manifest 升级不应自动导致 Prototype 业务版本升级。

### 4.5 Namespace

Prototype ID 应具有命名空间管理机制。

命名空间用于避免不同发布者之间的身份冲突。

### 4.6 Publisher

Publisher 应能够关联正式身份和发布权限。

显示名称不能替代发布者身份。

## 5. Metadata 描述规范

### 5.1 基本元数据

包括：

- Description。
- Tags。
- Category。
- License。
- Homepage。
- Documentation。
- Repository。
- Keywords。

### 5.2 分类

Category 应使用受控分类体系。

首期建议：

- backend-service
- frontend-application
- web-application
- desktop-application
- cli-application
- library
- sdk
- mcp-server
- data-application
- full-stack-application

### 5.3 标签

Tags 用于搜索和推荐，不直接决定兼容性。

### 5.4 License

必须明确原型资产的许可信息。

第三方代码模板、依赖和示例应遵守各自许可要求。

## 6. Technology Profile

### 6.1 定义

Technology Profile 用于描述 Prototype 所依赖的技术栈及版本约束。

### 6.2 技术分类

| 类型 | 示例 |
|---|---|
| Language | Java、Rust、TypeScript |
| Runtime | JVM、Node.js、Rust Toolchain |
| Framework | Spring Boot、React、Tauri |
| Build Tool | Maven、Gradle、Cargo、Vite |
| Package Manager | npm、pnpm、Cargo |
| Database | PostgreSQL、SQLite |
| UI Framework | Radix UI |
| Deployment | Docker、Kubernetes |

### 6.3 技术项结构

每个技术项至少包含：

- Name。
- Version Constraint。
- Role。
- Optionality。
- Compatibility Notes。

### 6.4 版本约束

支持：

- Exact Version。
- Minimum Version。
- Maximum Version。
- Compatible Range。
- Explicitly Excluded Version。

不允许使用含义不明确的自由文本作为唯一版本约束。

### 6.5 技术栈配置

一个 Prototype 可以引用一个主 Technology Profile，并允许附加受控技术配置。

### 6.6 技术栈冲突

组合 Prototype 时，如果技术版本约束不兼容，必须在生成前报告冲突。

不得静默选择其中一个版本。

### 6.7 环境要求

可以声明：

- Operating System。
- Architecture。
- Runtime Environment。
- Required Tools。
- Environment Variables。
- External Services。

敏感值不得直接写入 Manifest。

## 7. Model Compatibility

### 7.1 兼容性声明

Prototype 必须明确声明支持的模型类型及版本范围。

### 7.2 兼容性维度

包括：

- Model Layer。
- Model Type。
- Schema ID。
- Schema Version Constraint。
- Required Element Types。
- Required Relationship Types。
- Required Properties。
- Required Constraints。

### 7.3 Model Layer

首期支持：

- requirement
- domain
- software
- implementation

Project Instance 不属于普通模型输入层。

### 7.4 Schema Requirements

每项 Schema Requirement 应明确：

- Schema ID。
- Version Constraint。
- Required / Optional。
- Compatibility Mode。

### 7.5 兼容性等级

建议采用：

- Fully Compatible。
- Compatible With Constraints。
- Partially Compatible。
- Incompatible。
- Unknown。

Unknown 不得自动解释为兼容。

### 7.6 兼容性验证

Prototype 绑定前，应针对实际输入模型执行兼容性检查。

仅根据 Manifest 声明不能替代实际模型验证。

### 7.7 兼容性变化

Prototype 升级后必须重新评估兼容性。

不能假定新版本自动继承旧版本的兼容结论。

## 8. Dependencies 依赖定义

### 8.1 依赖类型

支持：

- Prototype Dependency。
- Asset Dependency。
- Technology Dependency。
- External Tool Dependency。
- Generator Capability Dependency。

### 8.2 依赖结构

每项依赖至少包含：

- Dependency ID。
- Type。
- Target。
- Version Constraint。
- Optional。
- Scope。

### 8.3 依赖解析

依赖解析必须形成明确依赖图。

### 8.4 版本锁定

正式生成应固定实际解析出的依赖版本。

### 8.5 依赖锁文件

建议使用：

`prototype.lock`

锁文件应记录：

- Prototype ID。
- Prototype Version。
- Dependency ID。
- Resolved Version。
- Source Repository。
- Integrity Digest。

### 8.6 完整性校验

下载或装载资产时应检查内容完整性。

### 8.7 依赖循环

无法解析的循环依赖应导致验证失败。

### 8.8 依赖来源

应优先使用受信任的官方或组织仓库。

未知来源的依赖必须经过安全检查。

## 9. Assets 资产入口

### 9.1 资产清单

Manifest 必须明确声明 Prototype 的核心资产入口。

### 9.2 资产分类

包括：

- mappings
- templates
- structures
- rules
- profiles
- documentation
- scripts（受限）
- schemas

### 9.3 路径规则

资产路径必须：

- 相对于 Prototype 根目录。
- 不允许通过路径穿越访问资产包外部文件。
- 不允许未经授权访问本机敏感路径。
- 能够在不同操作系统上解析。

### 9.4 资产完整性

正式发布版本应具备资产完整性清单。

### 9.5 资产引用

Manifest 中的引用必须能够解析到实际存在的资产。

## 10. Generation 能力声明

### 10.1 定义

Generation 用于声明 Prototype 支持的工程生成能力。

### 10.2 能力分类

建议支持：

- project-generation
- incremental-generation
- project-structure-generation
- source-code-generation
- configuration-generation
- documentation-generation
- test-scaffolding
- build-configuration-generation

### 10.3 生成入口

Manifest 应声明生成规则的正式入口。

### 10.4 能力与实现分离

能力声明不代表相关能力已经正确实现。

实际可用性必须通过原型验证和生成测试确认。

### 10.5 生成约束

可以声明：

- Required Model Layer。
- Required Model Baseline。
- Required Mapping。
- Required Configuration。
- Required Generator Capability。

## 11. Validation 配置

### 11.1 验证声明

Manifest 必须声明 Prototype 自身需要执行的验证。

### 11.2 验证类别

包括：

- Manifest Validation。
- Asset Validation。
- Dependency Validation。
- Mapping Validation。
- Template Validation。
- Compatibility Validation。
- Generation Validation。
- Build Validation。
- Test Validation。

### 11.3 必需检查

正式发布时必须执行所有必需检查。

### 11.4 验证结果

验证结果应关联：

- Prototype ID。
- Prototype Version。
- Manifest Version。
- Validation Rule Set。
- Execution Environment。

### 11.5 验证失效

Manifest、模板、映射或依赖变化后，应重新执行相关验证。

## 12. Lifecycle 配置

### 12.1 生命周期状态

支持：

- Draft。
- Validated。
- Published。
- Deprecated。
- Retired。

### 12.2 生命周期信息

应记录：

- Status。
- Created At。
- Updated At。
- Published At。
- Deprecated At。
- Retired At。

### 12.3 状态控制

正式生命周期状态由 Prototype Repository 或治理服务管理。

Manifest 中的状态声明不能替代服务端权威状态。

### 12.4 版本发布

已发布版本不可原地修改。

## 13. 扩展字段与兼容性

### 13.1 Extension Namespace

允许通过命名空间扩展 Manifest。

例如：

```yaml
extensions:
  io.example.organization:
    codingStandard: "standard-01"
    internalProfile: "enterprise"
```

### 13.2 扩展规则

扩展必须：

- 使用唯一命名空间。
- 明确数据结构。
- 声明适用版本。
- 不改变标准字段语义。
- 不覆盖核心身份和安全字段。

### 13.3 未知扩展

无法识别的非关键扩展可以保留。

影响生成行为的未知扩展必须阻止相关生成操作。

### 13.4 兼容性策略

Manifest 解析器必须区分：

- 支持的标准字段。
- 可忽略的非关键扩展。
- 必须识别的关键扩展。
- 不兼容的 Manifest 版本。

## 14. 安全要求

Manifest 和其引用资产均视为不可信输入。

必须：

1. 验证文件路径。
2. 校验资产完整性。
3. 验证依赖来源。
4. 禁止在解析阶段执行脚本。
5. 对脚本执行设置独立权限。
6. 避免敏感信息进入 Manifest。
7. 限制外部资源自动下载。
8. 对未知扩展执行安全策略。
9. 记录 Manifest 解析和资产装载审计信息。

## 15. MCP 能力要求

建议提供：

- `get_manifest_schema`
- `validate_prototype_manifest`
- `parse_prototype_manifest`
- `get_prototype_technology_profile`
- `get_prototype_model_compatibility`
- `resolve_prototype_dependencies`
- `get_prototype_lock`
- `validate_prototype_assets`
- `get_prototype_generation_capabilities`
- `get_prototype_manifest_version`

MCP Tool 负责调用正式领域服务，不直接绕过 Repository 的资产治理。

## 16. MVP 实施范围

首期必须支持：

- YAML Manifest。
- Manifest Schema。
- Prototype Identity。
- Metadata。
- Technology Profile。
- Model Compatibility。
- Dependency Definitions。
- Asset References。
- Generation Capabilities。
- Validation Requirements。
- Lifecycle Metadata。
- Manifest 解析和验证。
- 依赖解析和锁定。
- 资产完整性检查。
- 扩展字段命名空间。

暂缓：

- 多 Manifest 格式协商。
- 高级技术栈自动推导。
- 跨仓库依赖优化。
- 自动化技术升级建议。
- 动态运行时依赖发现。

## 17. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Manifest 格式 | 支持标准 YAML Manifest |
| AC-02 | Schema 验证 | 能够检查字段、类型和必需项 |
| AC-03 | 身份管理 | Prototype ID 稳定且唯一 |
| AC-04 | 版本分离 | Manifest Version 与 Prototype Version 独立 |
| AC-05 | 技术配置 | 支持技术栈及版本约束 |
| AC-06 | 模型兼容性 | 支持 Schema 和模型类型约束 |
| AC-07 | 依赖解析 | 能够解析依赖图 |
| AC-08 | 依赖锁定 | 支持锁定实际依赖版本 |
| AC-09 | 资产引用 | 能够解析并验证资产路径 |
| AC-10 | 生成能力 | 能够声明生成能力和入口 |
| AC-11 | 生命周期 | 支持正式生命周期状态 |
| AC-12 | 扩展机制 | 支持命名空间扩展 |
| AC-13 | 安全解析 | 不执行 Manifest 中的任意代码 |
| AC-14 | 兼容性 | 能够识别不兼容 Manifest 和扩展 |
| AC-15 | MCP 接入 | Agent 能够发现和读取 Manifest 信息 |

## 18. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-08-02-D01 | Prototype Manifest 是 Prototype 的正式机器可读入口。 |
| MLT-08-02-D02 | 首期采用 YAML 作为标准 Manifest 文件格式。 |
| MLT-08-02-D03 | Manifest Version 与 Prototype Version 必须独立管理。 |
| MLT-08-02-D04 | Prototype ID 必须稳定且全局唯一。 |
| MLT-08-02-D05 | Technology Profile 必须明确技术版本约束。 |
| MLT-08-02-D06 | Model Compatibility 必须明确声明支持的模型和 Schema。 |
| MLT-08-02-D07 | Unknown Compatibility 不得视为兼容。 |
| MLT-08-02-D08 | 正式生成必须固定实际依赖版本。 |
| MLT-08-02-D09 | 资产路径必须限制在 Prototype 资产边界内。 |
| MLT-08-02-D10 | 生成能力声明不能替代实际生成验证。 |
| MLT-08-02-D11 | Manifest 中的生命周期状态不能替代 Repository 权威状态。 |
| MLT-08-02-D12 | 扩展必须具有命名空间和明确兼容性规则。 |
| MLT-08-02-D13 | Manifest 解析过程不得执行任意脚本。 |
| MLT-08-02-D14 | 正式发布的 Prototype 版本及其资产必须保持不可变。 |

---

**规范结束**