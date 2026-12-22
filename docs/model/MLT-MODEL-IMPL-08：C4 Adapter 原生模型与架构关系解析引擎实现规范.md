# MLT-MODEL-IMPL-08：C4 Adapter 原生模型与架构关系解析引擎实现规范

- **文档编号**：MLT-MODEL-IMPL-08
- **文档名称**：C4 Adapter 原生模型与架构关系解析引擎实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～07

---

## 1. 建设目标

### 1.1 核心目标

实现 Modlattice 的 C4 原生语言 Adapter，建立从架构描述文件到原生架构模型、规范化投影、架构关系图和视图模型的完整处理链。

核心能力：

1. C4 原生对象体系；
2. Structurizr DSL 解析；
3. C4 四层抽象模型；
4. Person、Software System、Container、Component；
5. Code Element 扩展支持；
6. Architecture Relationship；
7. Workspace 与 View；
8. C4 身份映射；
9. 架构结构验证；
10. 架构依赖图；
11. Canonical Projection；
12. DSL 序列化和差异分析。

### 1.2 首期支持范围

| C4 能力 | 优先级 |
|---|---|
| Person | P0 |
| Software System | P0 |
| Container | P0 |
| Component | P0 |
| Relationship | P0 |
| Workspace | P0 |
| System Context View | P0 |
| Container View | P0 |
| Component View | P1 |
| Dynamic View | P1 |
| Deployment View | P1 |
| Code View | P2 |
| Styles | P1 |
| Tags | P1 |
| Boundaries | P1 |
| Groups | P1 |
| Deployment Node | P2 |
| Custom Element | P2 |

首期以 C4 核心静态架构模型为重点，不代表完整支持所有 C4 相关扩展和工具格式。

### 1.3 输入格式

优先评估：

- Structurizr DSL；
- Structurizr JSON；
- C4-PlantUML；
- 其他 C4 兼容表达格式。

首期推荐 Structurizr DSL 作为主要输入格式。

其他格式应通过独立解析器或转换器接入，不应混入核心解析逻辑。

### 1.4 非目标

本规范不负责：

- 完整架构建模 IDE；
- 通用 UML 建模；
- 自动代码生成；
- 完整运行时服务拓扑发现；
- 云资源自动扫描；
- 生产级分布式追踪。

---

## 2. C4 Adapter 总体架构

### 2.1 模块结构

```text
modlattice-language-c4
    |
    +-- c4-descriptor
    |
    +-- c4-format-detection
    |
    +-- structurizr-parser
    |
    +-- c4-native-model
    |
    +-- c4-workspace
    |
    +-- c4-identity
    |
    +-- c4-relationship
    |
    +-- c4-view
    |
    +-- c4-validator
    |
    +-- c4-architecture-graph
    |
    +-- c4-projector
    |
    +-- c4-serializer
    |
    +-- c4-diff
```

### 2.2 数据处理流程

```text
Structurizr DSL / JSON
          |
          v
Format Detection
          |
          v
Version / Syntax Detection
          |
          v
Native Parsing
          |
          v
C4 Native Workspace
          |
          +---- Identity Resolution
          |
          +---- Structural Validation
          |
          +---- Relationship Resolution
          |
          v
Architecture Graph
          |
          +---- View Resolution
          |
          v
Canonical Projection
          |
          v
Model Repository
```

### 2.3 核心边界

必须区分：

- Workspace；
- Model；
- Element；
- Relationship；
- View；
- Style；
- Deployment Model。

View 是模型的视图定义，不是新的架构实体。

---

## 3. C4 元模型对象体系

### 3.1 Workspace

Workspace 是 C4 建模资产的顶层容器。

建议定义：

```rust
pub struct C4Workspace {
    pub identity: NativeElementIdentity,
    pub name: Option<String>,
    pub description: Option<String>,
    pub model: C4Model,
    pub views: C4Views,
    pub configuration: C4Configuration,
    pub extensions: Vec<C4Extension>,
}
```

Workspace 必须保存：

- Workspace Identity；
- Model；
- Views；
- Configuration；
- Styles；
- Documentation；
- Source Metadata；
- Extensions。

### 3.2 C4Model

C4Model 管理架构元素和关系。

```rust
pub struct C4Model {
    pub people: Vec<C4Person>,
    pub software_systems: Vec<C4SoftwareSystem>,
    pub relationships: Vec<C4Relationship>,
    pub deployment_nodes: Vec<C4DeploymentNode>,
    pub groups: Vec<C4Group>,
}
```

实际内部实现应允许跨层次元素统一查询，但不能因此丢失具体原生类型。

### 3.3 Person

Person 表示与软件系统交互的人或外部角色。

属性：

- Identity；
- Name；
- Description；
- Tags；
- Properties；
- Documentation。

不能仅凭名称将 Person 与组织、用户账户等其他领域对象视为同一实体。

### 3.4 Software System

SoftwareSystem 表示具有明确职责边界的软件系统。

属性：

- Identity；
- Name；
- Description；
- Location；
- Tags；
- Properties；
- Relationships；
- Documentation。

需要区分：

- 内部系统；
- 外部系统；
- 软件系统边界；
- 系统之间的关系。

### 3.5 Container

Container 是软件系统内部的可独立部署或运行单元。

属性：

- Identity；
- Name；
- Description；
- Technology；
- Parent SoftwareSystem；
- Tags；
- Properties；
- Relationships。

不能将 Container 简单等同于 Docker Container。

### 3.6 Component

Component 是 Container 内部的逻辑组件。

属性：

- Identity；
- Name；
- Description；
- Technology；
- Parent Container；
- Tags；
- Properties；
- Relationships。

### 3.7 Code Element

Code Element 是 C4 更细粒度的代码层抽象。

首期仅保留兼容扩展接口，不强制要求完整代码元素解析。

### 3.8 Element Type

建议定义：

```rust
pub enum C4Element {
    Person(C4Person),
    SoftwareSystem(C4SoftwareSystem),
    Container(C4Container),
    Component(C4Component),
    Code(C4CodeElement),
    DeploymentNode(C4DeploymentNode),
    Custom(C4CustomElement),
}
```

不同类型必须保留其原生层级和父级约束。

---

## 4. Architecture Relationship

### 4.1 定义

C4 Relationship 描述两个架构元素之间的关系。

必须保留：

- RelationshipId；
- SourceElementId；
- TargetElementId；
- Description；
- Technology；
- Tags；
- Properties；
- Direction；
- Source Location。

### 4.2 方向性

Relationship 必须明确源和目标。

不能仅存储无向边。

### 4.3 Relationship Scope

关系必须满足 C4 层级约束。

例如：

- Person → Software System；
- Software System → Software System；
- Software System → Container；
- Container → Container；
- Container → Component；
- Component → Component。

具体合法范围以选用的 C4 元模型及工具约束为准，不能简单假设所有组合都合法。

### 4.4 Relationship 语义

Description 和 Technology 必须分别保存。

例如：

```text
Web Application
    |
    | Uses REST API
    v
Order Service
```

不能将“REST API”仅作为关系名称而丢弃其技术属性。

### 4.5 关系验证

检查：

- 源元素存在；
- 目标元素存在；
- 方向合法；
- 关系身份唯一；
- 层级约束；
- 自引用；
- 无效父子关系。

---

## 5. C4 Workspace 与 View

### 5.1 Model 与 View 分离

C4 Model 保存架构事实。

C4 View 保存架构事实的可视化选择与表达方式。

同一模型可以存在多个 View。

### 5.2 View 类型

首期支持：

- System Context View；
- Container View；
- Component View；
- Dynamic View；
- Deployment View。

Code View 作为后续扩展。

### 5.3 View 对象

```rust
pub struct C4View {
    pub identity: NativeElementIdentity,
    pub key: String,
    pub name: Option<String>,
    pub view_type: C4ViewType,
    pub scope: Option<NativeElementId>,
    pub included_elements: Vec<NativeElementId>,
    pub included_relationships: Vec<NativeRelationshipId>,
    pub layout: Option<C4Layout>,
}
```

### 5.4 View 约束

- View 必须引用有效模型元素；
- View 不得创建新的架构实体；
- View 过滤不能改变模型事实；
- View 的布局不能影响架构关系；
- View Key 必须在 Workspace 范围内唯一。

### 5.5 Layout

布局信息独立保存：

- Element Position；
- Relationship Routing；
- Automatic Layout；
- Viewport；
- Dimensions；
- Rendering Metadata。

布局变化不应改变 Model Revision 的架构语义内容。

如果布局本身属于受管理资产，应使用独立视图内容修订或明确的资产修订策略。

---

## 6. Structurizr DSL 解析引擎

### 6.1 解析职责

解析引擎负责：

1. DSL 词法分析；
2. 语法分析；
3. 符号定义；
4. 元素身份分配；
5. 关系引用解析；
6. Workspace 构建；
7. View 解析；
8. Style 解析；
9. 扩展保留；
10. 结构化诊断。

### 6.2 解析流程

```text
DSL Input
    |
    v
Lexical Analysis
    |
    v
Syntax Analysis
    |
    v
Symbol Table Construction
    |
    v
Element Construction
    |
    v
Relationship Resolution
    |
    v
View Resolution
    |
    v
Style Resolution
    |
    v
Native Workspace
```

### 6.3 词法分析

必须识别：

- 关键字；
- 标识符；
- 字符串；
- 数值；
- 运算符；
- 注释；
- 引用；
- 块结构。

### 6.4 语法分析

必须明确：

- Element Definition；
- Relationship Definition；
- Group；
- Boundary；
- View Definition；
- Include / Exclude；
- Style；
- Property；
- Documentation；
- Deployment Definition。

不能使用简单字符串切割代替完整的结构解析。

### 6.5 符号表

符号表管理：

- Element Key；
- Element Type；
- Parent Scope；
- Definition Location；
- Reference Location；
- Resolution Status。

重复定义必须产生诊断。

### 6.6 DSL 扩展

遇到未知语法：

- 保留源文件；
- 记录位置；
- 输出 UNKNOWN_CONSTRUCT；
- 对受影响语义标记不完整；
- 不得静默忽略后宣称解析完整。

### 6.7 外部引用和 include

若 DSL 支持外部文件引用或 include：

- 必须限制允许访问的根目录；
- 检查路径穿越；
- 建立依赖清单；
- 记录每个文件的 Hash；
- 防止循环 include；
- 限制依赖深度；
- 明确是否允许网络资源。

默认不允许任意网络加载。

---

## 7. C4 身份管理

### 7.1 身份分离

必须区分：

- Workspace Identity；
- Model Element Identity；
- Relationship Identity；
- View Identity；
- DSL Key；
- Display Name。

DSL Key 不是 Modlattice 永久身份。

### 7.2 身份解析

优先使用：

1. 历史 NativeElementId 映射；
2. 稳定 DSL Key；
3. 历史结构关系；
4. 父级身份；
5. 类型和结构指纹；
6. 人工裁决。

### 7.3 名称变更

重命名不应自动改变内部身份。

### 7.4 DSL Key 变化

DSL Key 变化必须触发身份连续性分析。

不能因为新旧名称不同就创建新身份，也不能因为名称相同就自动复用旧身份。

### 7.5 View Identity

View 的身份独立于 Model Element。

删除或重建 View 不得删除其引用的架构实体。

---

## 8. Architecture Graph

### 8.1 定义

Architecture Graph 用于描述 C4 模型中的架构元素及其依赖关系。

### 8.2 图对象

```rust
pub struct ArchitectureGraph {
    pub workspace_id: ModelId,
    pub nodes: Vec<ArchitectureNode>,
    pub edges: Vec<ArchitectureEdge>,
}
```

### 8.3 节点类型

- PERSON；
- SOFTWARE_SYSTEM；
- CONTAINER；
- COMPONENT；
- CODE；
- DEPLOYMENT_NODE。

### 8.4 边类型

- USES；
- DEPENDS_ON；
- CALLS；
- CONTAINS；
- DEPLOYED_ON；
- INTERACTS_WITH。

注意：部分边类型是分析投影，不一定是 C4 原生关系类型。必须保留原生关系与派生关系的区别。

### 8.5 图分析

首期支持：

- 直接依赖查询；
- 反向依赖查询；
- 可达性；
- 依赖路径；
- 循环依赖检测；
- 层级约束；
- 影响范围分析。

### 8.6 循环依赖

发现循环依赖不应自动判定模型非法。

必须区分：

- 合法业务交互循环；
- 不合理架构依赖循环；
- 尚未配置治理规则的循环。

---

## 9. C4 Canonical Projection

### 9.1 映射规则

| C4 原生对象 | Canonical 类型 |
|---|---|
| Person | Actor |
| Software System | SoftwareSystem |
| Container | RuntimeComponent |
| Component | Component |
| Code Element | CodeElement |
| Relationship | ArchitectureRelationship |
| View | ModelView |
| Deployment Node | DeploymentNode |

### 9.2 Projection 约束

必须保留：

- 原生元素身份；
- 原生层级；
- 父级引用；
- 关系方向；
- Technology；
- Description；
- Tags；
- Properties；
- View Scope；
- Projection Rule Version。

### 9.3 不允许的简化

- 不得将 Software System 和 Container 混为一类；
- 不得将 Container 等同于容器化部署技术；
- 不得将 View 当作架构实体；
- 不得将 Relationship 转换为无向关系；
- 不得把所有架构关系统一解释成调用关系。

### 9.4 投影覆盖

每项投影必须明确：

- EXACT；
- LOSSLESS；
- PARTIAL；
- ABSTRACTED；
- UNSUPPORTED；
- UNKNOWN。

---

## 10. C4 Validator

### 10.1 结构验证

检查：

- Workspace 完整性；
- Element Identity 唯一；
- DSL Key 唯一；
- 父级关系有效；
- Relationship 端点存在；
- View 引用有效；
- View Key 唯一；
- Deployment Node 结构合法。

### 10.2 架构语义验证

首期支持：

- 无效依赖；
- 非法层级引用；
- 自引用；
- 循环依赖；
- 无效 Container 归属；
- 无效 Component 归属；
- View 范围不一致；
- 未解析关系端点。

### 10.3 验证等级

- V0：DSL 语法；
- V1：结构；
- V2：架构语义；
- V3：依赖图分析；
- V4：形式化证明。

架构依赖图不存在循环，不代表架构设计一定正确。

---

## 11. C4 Serializer

### 11.1 序列化职责

- Workspace 输出；
- Model 输出；
- Element 输出；
- Relationship 输出；
- View 输出；
- Style 输出；
- DSL Key 输出；
- Extension 保留。

### 11.2 Round-trip

必须区分：

- 原始 DSL 原样保留；
- 语法级序列化；
- 结构级序列化；
- 语义级序列化；
- View 布局保留。

### 11.3 序列化约束

- 不得静默丢弃未知语法；
- 不得改变 Relationship 方向；
- 不得丢失 View Scope；
- 不得改变 Element Identity；
- 序列化结果必须重新解析验证。

---

## 12. C4 Diff 与架构影响分析

### 12.1 Diff 类型

- Workspace Changed；
- Element Added / Removed；
- Element Renamed；
- Element Moved；
- Relationship Added / Removed；
- Relationship Direction Changed；
- Technology Changed；
- Description Changed；
- View Changed；
- Deployment Changed。

### 12.2 语义影响

以下变化应触发依赖分析：

- Software System 边界变化；
- Container 增删；
- Component 重构；
- Relationship 方向变化；
- Technology 变化；
- Deployment Node 变化。

### 12.3 影响追踪

Diff 结果必须能够关联：

- Requirement；
- UML Component；
- BPMN Process；
- Architecture Mapping；
- FSIR；
- Proof Obligation；
- Prototype Mapping；
- Generated Artifact。

不能因为 C4 中某个元素改名就默认下游所有关联失效；应结合稳定身份和语义差异分析。

---

## 13. 工程实现结构

建议初期：

```text
crates/
  language-c4/
    src/
      adapter.rs
      descriptor.rs
      detection.rs

      dsl/
        lexer.rs
        parser.rs
        ast.rs
        symbol_table.rs
        resolver.rs
        diagnostics.rs

      native/
        workspace.rs
        model.rs
        element.rs
        person.rs
        software_system.rs
        container.rs
        component.rs
        relationship.rs
        deployment.rs
        group.rs
        extension.rs

      views/
        view.rs
        context.rs
        container.rs
        component.rs
        dynamic.rs
        deployment.rs
        layout.rs
        styles.rs

      identity/
        resolver.rs
        mapping.rs

      graph/
        architecture.rs
        dependency.rs
        traversal.rs
        cycle_detection.rs

      validation/
        structural.rs
        semantic.rs
        graph.rs

      projection/
        projector.rs
        rules.rs

      serialization/
        dsl_serializer.rs

      diff/
        structural.rs
        semantic.rs

      diagnostics.rs
      lib.rs

    tests/
      parser_tests.rs
      symbol_tests.rs
      identity_tests.rs
      relationship_tests.rs
      view_tests.rs
      graph_tests.rs
      projection_tests.rs
      serializer_tests.rs
      diff_tests.rs

    fixtures/
      valid/
      invalid/
      context/
      container/
      component/
      dynamic/
      deployment/
      extensions/
      large/
      regression/
```

---

## 14. 测试设计

### 14.1 Parser Tests

- Person；
- Software System；
- Container；
- Component；
- Relationship；
- Workspace；
- System Context View；
- Container View；
- Component View；
- Dynamic View；
- Deployment View；
- Styles；
- Tags；
- Groups；
- Boundaries；
- DSL include；
- 非法引用；
- 重复 Key；
- 未知语法。

### 14.2 Identity Tests

- 元素重命名；
- DSL Key 修改；
- 元素移动；
- 父级变化；
- 关系端点变化；
- View 重建；
- 多候选身份匹配；
- 身份冲突。

### 14.3 Graph Tests

- 直接依赖；
- 间接依赖；
- 反向依赖；
- 可达性；
- 循环依赖；
- 跨层依赖；
- 影响分析。

### 14.4 Golden Project

以 TaskFlow 为基础构建：

```text
Person
  |
  v
TaskFlow Web Application
  |
  v
TaskFlow Backend
  |
  +----> Task Service
  |
  +----> Project Service
  |
  +----> SQLite Database
```

需要进一步明确：

- System Context；
- Container；
- Component；
- Relationship；
- Technology；
- View。

测试重点：

1. C4 模型结构；
2. 依赖方向；
3. View 引用；
4. 架构图生成；
5. 与 UML Component 的追踪关系；
6. 与 BPMN Process 的业务流程关联。

### 14.5 Performance Tests

规模：

- 100 Elements；
- 1,000 Elements；
- 10,000 Elements；
- 大量 Relationship；
- 多 View；
- 多文件 DSL。

必须记录真实执行环境、耗时、内存和输入规模。

---

## 15. P0/P1/P2 实施优先级

### P0

- C4 Descriptor；
- Structurizr DSL 基础解析；
- Workspace；
- Person；
- Software System；
- Container；
- Component；
- Relationship；
- Identity Resolver；
- System Context View；
- Container View；
- Structural Validator；
- Architecture Graph；
- Canonical Projection；
- Golden Fixtures。

### P1

- Component View；
- Dynamic View；
- Deployment View；
- Styles；
- Tags；
- Groups；
- Boundaries；
- 高级 DSL 引用；
- Serializer；
- Semantic Diff；
- 依赖影响分析。

### P2

- Code View；
- Code Element；
- Deployment Node 高级语义；
- C4-PlantUML；
- 其他 DSL 格式；
- 高级架构治理规则；
- 大规模增量解析。

---

## 16. 验收标准

### 16.1 原生解析

- Structurizr DSL 支持范围内输入可解析；
- 元素定义和引用关系准确；
- Workspace 和 View 正确分离；
- 未知语法有明确诊断。

### 16.2 身份和关系

- DSL Key 与内部身份分离；
- 重命名保持身份；
- 关系方向正确；
- 父级约束正确；
- View 不创建新的架构实体。

### 16.3 架构分析

- 依赖图正确；
- 可达性结果正确；
- 循环依赖可检测；
- 派生关系与原生关系分离；
- 影响分析可追溯。

### 16.4 工程质量

- Adapter Contract Tests 通过；
- Golden Fixtures 通过；
- Parser 和 Serializer 测试通过；
- 身份连续性测试通过；
- 性能数据有真实证据。

---

## 17. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-049 | C4 Native Model 独立于 Canonical Projection |
| ADR-MODEL-IMPL-050 | Structurizr DSL 作为首期主要输入格式 |
| ADR-MODEL-IMPL-051 | C4 Workspace、Model、View 分离 |
| ADR-MODEL-IMPL-052 | DSL Key 与内部身份分离 |
| ADR-MODEL-IMPL-053 | Architecture Relationship 保留方向 |
| ADR-MODEL-IMPL-054 | View 不创建架构实体 |
| ADR-MODEL-IMPL-055 | Architecture Graph 与原生模型分离 |
| ADR-MODEL-IMPL-056 | 派生架构关系必须保留来源 |

以上为候选 ADR，正式登记前应核对已有 ADR 注册表。

---

## 18. 交付物

1. C4 Native Model 类型体系；
2. Structurizr DSL Parser；
3. DSL AST；
4. Symbol Table；
5. Relationship Resolver；
6. C4 Identity Resolver；
7. View Manager；
8. Architecture Graph；
9. C4 Structural Validator；
10. C4 Canonical Projector；
11. C4 Serializer；
12. C4 Diff；
13. Golden Fixtures；
14. 自动化测试报告；
15. 性能测试报告；
16. ADR 记录。

---

## 19. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-09《跨建模语言统一查询、关系索引与模型导航实现规范》**

重点解决三种语言接入之后的共同问题：

- 多语言统一查询接口；
- Native Model 与 Canonical Projection 联合检索；
- 跨模型元素导航；
- 关系索引；
- 语义查询；
- 模型依赖图；
- 来源追踪；
- 查询权限与版本一致性；
- Agent/MCP 查询能力。

本阶段完成后，Modlattice 将从三个独立语言 Adapter 进入统一多模型工程运行时建设阶段。

