# MLT-MODEL-POC-05：C4 Adapter PoC 技术方案

- **规范编号**：MLT-MODEL-POC-05
- **规范名称**：C4 Adapter PoC 技术方案
- **所属系列**：MLT-MODEL-POC
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-POC-01、02
- **关联规范**：MLT-MODEL-03、04、07

---

## 1. PoC 目标

实现 Modlattice 首个 C4 建模语言适配器，验证 C4 架构模型的解析、身份管理、结构提取、视图组织和语义映射能力。

核心目标：

1. 支持 C4 System Context、Container、Component、Code 四个主要抽象层级。
2. 识别 Person、Software System、Container、Component、Code Element。
3. 提取架构元素之间的关系。
4. 建立跨层级元素引用和追踪。
5. 区分模型资产、架构元素和视图。
6. 支持 C4 常见表达格式的导入。
7. 保留原生扩展和未支持信息。
8. 为 UML、ArchiMate 等语言建立映射接口。
9. 为架构一致性验证提供结构化数据。
10. 为后续架构模型形式化分析提供输入。

本次 PoC 不实现完整 C4 绘图编辑器，也不将 C4 视图直接等同于完整软件架构模型。

## 2. C4 建模范围

### 2.1 四层模型

| 层级 | 名称 | 描述 | 优先级 |
|---|---|---|---|
| L1 | System Context | 系统及其外部环境 | P0 |
| L2 | Container | 系统内部可部署或可运行单元 | P0 |
| L3 | Component | Container 内部的逻辑组件 | P0 |
| L4 | Code | 代码级结构表达 | P1 |

### 2.2 辅助概念

| 概念 | 职责 | 优先级 |
|---|---|---|
| Person | 人员或外部角色 | P0 |
| Software System | 软件系统 | P0 |
| Container | 部署或运行单元 | P0 |
| Component | 逻辑组件 | P0 |
| Code Element | 类、接口等代码结构 | P1 |
| Relationship | 架构依赖关系 | P0 |
| View | 架构视图 | P0 |
| Boundary | 系统边界 | P1 |
| Deployment Node | 部署节点 | P2 |
| Dynamic View | 动态交互视图 | P1 |
| Deployment View | 部署视图 | P2 |

### 2.3 核心原则

C4 的四层抽象不是强制的完整树形结构。

例如：

- 一个 Software System 可以包含多个 Container。
- 一个 Container 可以包含多个 Component。
- 一个 Component 可以关联多个 Code Element。
- 某些模型只描述 System Context。
- 某些架构模型可能没有 Code 层。

不得因为缺少某个层级而判定整个模型无效。

## 3. 输入格式与适配策略

### 3.1 输入格式候选

首期重点验证：

1. Structurizr DSL。
2. C4-PlantUML。
3. Modlattice 内部 C4 JSON 表达。

其中：

- Structurizr DSL 作为优先研究的结构化输入格式。
- C4-PlantUML 作为兼容性研究对象。
- 内部 JSON 作为标准化语义投影的持久化交换形式。

三者不能被视为完全等价的表达格式。

### 3.2 格式差异

| 格式 | 主要特征 | 主要风险 |
|---|---|---|
| Structurizr DSL | Workspace、Model、Views、Relationships | DSL 版本和扩展 |
| C4-PlantUML | 基于 PlantUML 宏表达 | 宏、布局与结构语义混合 |
| JSON | 结构化对象表达 | 需要明确 Schema 和语义约束 |

C4-PlantUML 解析不能仅依靠正则表达式。应验证语法结构、宏调用和扩展处理策略。

### 3.3 Adapter 检测

检测结果：

- STRUCTURIZR_DSL
- C4_PLANTUML
- MODLATTICE_C4_JSON
- UNKNOWN

无法确定格式时返回 UNKNOWN，不进行猜测性解析。

## 4. 总体架构

```text
              C4 Model Input
                    |
                    v
              Format Detector
                    |
                    v
              Format Adapter
                    |
          +---------+----------+
          |                    |
          v                    v
    Native Representation   Raw Content
          |
          v
     Semantic Extractor
          |
          v
    Canonical C4 Projection
          |
    +-----+------+-------+
    |            |       |
    v            v       v
 Identity     Validator  View Resolver
    |            |       |
    +------------+-------+
                 |
                 v
           Model Repository
                 |
                 v
         Cross-Model Mapping
```

## 5. C4 原生模型表示

### 5.1 NativeC4Workspace

```rust
pub struct NativeC4Workspace {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub source_format: C4SourceFormat,
    pub workspace_name: Option<String>,
    pub model: NativeC4Model,
    pub views: Vec<NativeC4View>,
    pub extensions: Vec<NativeExtension>,
}
```

Workspace 是源格式中的组织概念，不应与 Modlattice Model Repository 中的 Workspace 混淆。

### 5.2 NativeC4Model

```rust
pub struct NativeC4Model {
    pub elements: Vec<NativeC4Element>,
    pub relationships: Vec<NativeC4Relationship>,
    pub boundaries: Vec<NativeC4Boundary>,
}
```

### 5.3 NativeC4Element

```rust
pub struct NativeC4Element {
    pub native_id: Option<String>,
    pub element_kind: C4ElementKind,
    pub name: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub parent_id: Option<String>,
    pub tags: Vec<String>,
    pub properties: Vec<NativeProperty>,
}
```

### 5.4 元素类型

```rust
pub enum C4ElementKind {
    Person,
    SoftwareSystem,
    Container,
    Component,
    CodeElement,
    DeploymentNode,
    InfrastructureNode,
    ExternalSystem,
    Unknown(String),
}
```

`Unknown` 用于保留无法识别的元素类型，不得直接丢弃。

### 5.5 NativeC4Relationship

```rust
pub struct NativeC4Relationship {
    pub native_id: Option<String>,
    pub source_id: String,
    pub target_id: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub interaction_kind: Option<String>,
    pub tags: Vec<String>,
}
```

Relationship 的方向必须明确保留：

\[
R=(Source,Target,Semantics)
\]

不能将有向依赖关系简单转换成无向连接。

## 6. Canonical C4 Semantic Projection

### 6.1 统一投影原则

Canonical C4 Projection 负责提供：

- 元素查询。
- 层级查询。
- 关系查询。
- 视图解析。
- 跨模型映射。
- 架构一致性检查。

投影保留 C4 原生抽象边界，不强制将所有对象转换为 UML Class 或 ArchiMate Application Component。

### 6.2 C4 Element

```rust
pub struct C4Element {
    pub element_id: ElementId,
    pub kind: C4ElementKind,
    pub name: String,
    pub description: Option<String>,
    pub technology: Option<String>,
    pub parent: Option<ElementId>,
    pub tags: Vec<String>,
}
```

### 6.3 C4 Relationship

```rust
pub struct C4Relationship {
    pub element_id: ElementId,
    pub source: ElementId,
    pub target: ElementId,
    pub description: Option<String>,
    pub technology: Option<String>,
}
```

### 6.4 C4 View

```rust
pub struct C4View {
    pub view_id: ElementId,
    pub view_kind: C4ViewKind,
    pub scope: Option<ElementId>,
    pub included_elements: Vec<ElementId>,
    pub included_relationships: Vec<ElementId>,
}
```

View 是模型元素的特定观察投影，不是独立的架构实体。

同一个 Software System 可以在多个视图中出现。

## 7. C4 四层结构管理

### 7.1 System Context

主要对象：

- Person。
- Software System。
- External Software System。
- Relationship。

重点验证：

- 系统边界。
- 系统外部参与者。
- 外部系统依赖。
- 关系方向。
- 系统上下文完整性。

### 7.2 Container

重点验证：

- Container 与所属 Software System 的关系。
- Container 名称与技术信息。
- Container 间依赖。
- Container 与外部系统关系。

Container 表示架构层面的运行或部署单元，不等同于 Docker Container。

### 7.3 Component

重点验证：

- Component 所属 Container。
- Component 间依赖。
- Component 与 Container 的关系。
- Component 与外部架构元素的关系。

Component 不应被强制等同于 UML Component。两者需要显式语义映射。

### 7.4 Code

重点验证：

- Code Element 身份。
- Code Element 类型。
- Component 到 Code Element 的关联。
- 代码结构与架构元素之间的追踪。

首期不要求解析所有编程语言源代码。

## 8. 视图与模型分离

### 8.1 View 分类

首期支持：

- SystemContextView
- ContainerView
- ComponentView
- DynamicView

其他视图作为扩展对象保留。

### 8.2 View 约束

每个视图必须记录：

- View ID。
- View 类型。
- Scope。
- 元素集合。
- 关系集合。
- 视图来源。
- 原生布局信息。

### 8.3 View 一致性

检查：

- View 引用的元素是否存在。
- View 引用的关系是否存在。
- View Scope 是否有效。
- 是否出现不符合视图层级的元素。
- 关系端点是否被正确处理。

视图不包含某个元素，不代表该元素在模型中不存在。

## 9. 架构关系分析

### 9.1 关系基本规则

对每条关系保存：

- Source。
- Target。
- Description。
- Technology。
- 原生关系类型。
- 关系来源。

### 9.2 关系验证

P0：

- Source 必须存在。
- Target 必须存在。
- Source 和 Target 不能错误地指向不同模型。
- 关系身份唯一。
- 关系方向明确。

P1：

- 层级依赖约束。
- Container 间循环依赖。
- Component 间循环依赖。
- 外部系统边界检查。
- 关系覆盖率分析。

循环依赖不应仅凭图结构自动判定为架构错误，需要结合架构规则和上下文。

### 9.3 依赖图

\[
G=(V,E)
\]

其中：

- \(V\)：架构元素。
- \(E\)：有向架构关系。

支持：

- 入度与出度。
- 依赖链查询。
- 上游和下游影响分析。
- 循环依赖候选识别。
- 跨层级关系查询。

## 10. 身份管理与模型演化

### 10.1 Identity Strategy

优先级：

1. 原生稳定 ID。
2. 历史身份映射。
3. 结构差异匹配。
4. 人工确认。

不得以元素名称作为永久身份。

### 10.2 Identity Mapping

```rust
pub struct C4IdentityMapping {
    pub model_id: ModelId,
    pub revision_id: RevisionId,
    pub native_id: Option<String>,
    pub element_id: ElementId,
    pub identity_method: IdentityMethod,
    pub confidence: IdentityConfidence,
}
```

### 10.3 变化分析

测试：

- 修改元素名称。
- 修改技术描述。
- 修改所属 Container。
- 移动 Component。
- 删除关系。
- 新增关系。
- 删除 Software System。
- 调整视图。

必须区分：

- 模型语义变化。
- 视图变化。
- 描述信息变化。
- 身份变化。

## 11. 跨模型映射

### 11.1 C4 与 UML

| C4 | UML 候选映射 | 注意事项 |
|---|---|---|
| Software System | Component / Package | 抽象边界不同 |
| Container | Component / Node | 需要明确部署和结构语义 |
| Component | Component | 不能假定完全等价 |
| Code Element | Class / Interface | 需要代码级语义 |
| Relationship | Dependency / Association | 需区分关系含义 |

### 11.2 C4 与 ArchiMate

| C4 | ArchiMate 候选映射 |
|---|---|
| Person | Business Actor |
| Software System | Application Component |
| Container | Application Component / Node |
| Component | Application Component |
| Relationship | Serving / Flow / Access 等候选关系 |

映射必须由具体关系语义和架构上下文决定，不能只根据名称匹配。

### 11.3 映射保真度

- EXACT。
- LOSSLESS_WITH_EXTENSIONS。
- PARTIAL。
- LOSSY。
- UNSUPPORTED。
- UNKNOWN。

每次映射记录：

- 源模型修订。
- 目标模型修订。
- 映射规则版本。
- 元素对应关系。
- 未映射元素。
- 语义损失。
- 验证结果。

## 12. 架构一致性验证

### 12.1 P0 验证

- 元素身份唯一。
- 关系端点存在。
- 父子层级关系有效。
- View 引用有效。
- Software System 边界明确。
- 关系方向有效。

### 12.2 P1 验证

- Container 依赖循环。
- Component 依赖循环。
- 跨层级依赖。
- 架构关系覆盖率。
- 视图内容一致性。
- C4 与 UML 映射一致性。

### 12.3 结果

- VALID。
- INVALID。
- PARTIAL。
- UNKNOWN。
- UNSUPPORTED。

所有结果必须关联规则、模型修订和证据。

## 13. 格式解析与安全

### 13.1 Structurizr DSL

研究并实现：

- Workspace。
- Model。
- Person。
- SoftwareSystem。
- Container。
- Component。
- Relationship。
- Views。

解析应基于语法结构，不依赖简单文本匹配。

### 13.2 C4-PlantUML

研究并实现：

- 常用 C4 宏。
- 元素定义。
- 关系定义。
- 边界。
- 视图范围。

对无法解析的自定义宏保留原始表达和诊断信息。

### 13.3 安全要求

输入文件视为不可信内容。

测试：

- 超大文件。
- 深层嵌套。
- 循环引用。
- 非法字符。
- 恶意宏。
- DSL 解析资源消耗。
- 外部资源引用。
- 不可信扩展。

不能自动执行输入中的脚本、宏或外部命令。

## 14. Rust 模块设计

```text
crates/
  language-c4/
    src/
      lib.rs
      detector.rs
      source_format.rs
      native_model.rs
      identity.rs
      projection/
        mod.rs
        element.rs
        relationship.rs
        boundary.rs
        view.rs
      parser/
        mod.rs
        structurizr.rs
        plantuml.rs
        json.rs
      graph/
        mod.rs
        dependency.rs
        traversal.rs
      validator/
        mod.rs
        structural.rs
        hierarchy.rs
        relationship.rs
        view.rs
      mapping/
        mod.rs
        uml.rs
        archimate.rs
      serializer.rs
      diagnostics.rs
```

Parser、Projection、Validator、Mapping 必须保持职责分离。

## 15. 实验数据集

使用 Modlattice TaskFlow 项目构建 C4 示例。

### 15.1 System Context

- 用户。
- TaskFlow System。
- 外部通知服务。

### 15.2 Container

- Web Application。
- Backend API。
- Database。
- Agent Integration Service。

### 15.3 Component

Backend API：

- Project Management。
- Task Management。
- Model Validation。
- Authentication。

### 15.4 Code

候选：

- ProjectService。
- TaskService。
- ModelValidator。
- ProjectRepository。
- TaskRepository。

上述代码元素仅作为架构示例，不表示这些实现已经存在。

### 15.5 关系

- 用户使用 Web Application。
- Web Application 调用 Backend API。
- Backend API 访问 Database。
- Backend API 调用 Agent Integration Service。
- Task Management 使用 Project Management。
- Task Management 依赖 Model Validation。

建立对应的 Structurizr DSL 和内部 JSON 样例。

## 16. 自动化测试

### 16.1 解析测试

- [ ] 识别 Structurizr DSL。
- [ ] 解析 Workspace。
- [ ] 解析 Person。
- [ ] 解析 Software System。
- [ ] 解析 Container。
- [ ] 解析 Component。
- [ ] 解析 Relationship。
- [ ] 解析 Views。
- [ ] 处理未知元素。

### 16.2 结构测试

- [ ] 建立四层元素结构。
- [ ] 验证父子关系。
- [ ] 验证关系端点。
- [ ] 验证关系方向。
- [ ] 验证 View 引用。
- [ ] 识别孤立元素。

### 16.3 映射测试

- [ ] C4 Software System 映射到 UML 候选结构。
- [ ] C4 Container 映射到 UML 候选结构。
- [ ] C4 Component 映射到 UML Component。
- [ ] C4 与 ArchiMate 建立映射记录。
- [ ] 无法映射的语义明确报告。

### 16.4 演化测试

- [ ] 名称修改。
- [ ] 层级调整。
- [ ] 元素删除。
- [ ] 关系变化。
- [ ] View 调整。
- [ ] Revision 身份追踪。

## 17. 性能测试

测试规模：

- 100 个架构元素。
- 1,000 个架构元素。
- 10,000 个架构元素。

测量：

- DSL 解析耗时。
- 元素提取耗时。
- 关系构建耗时。
- View 解析耗时。
- 依赖图分析耗时。
- 身份映射耗时。
- 内存占用。

所有性能数据必须来自真实执行结果。

## 18. PoC 交付物

1. C4 Adapter Rust 实现。
2. Structurizr DSL Parser。
3. C4-PlantUML 兼容性实验。
4. Native C4 Model。
5. Canonical C4 Projection。
6. C4 Identity Mapping。
7. View Resolver。
8. Architecture Graph。
9. C4 Validator。
10. UML / ArchiMate Mapping Adapter。
11. TaskFlow C4 样例。
12. 自动化测试报告。
13. 性能报告。
14. PoC 结论与限制清单。

## 19. 验收标准

必须满足：

- 能解析规定范围的 C4 输入。
- 能保留原始模型内容。
- 能识别四层架构抽象。
- 能正确建立架构关系。
- 能独立管理视图。
- 能执行身份映射。
- 能执行基础架构一致性验证。
- 能提供跨模型映射输入。
- 能明确声明不支持的语义。
- 所有结论具有可重复的实验和测试证据。

## 20. 架构决策候选

| 决策编号 | 决策内容 |
|---|---|
| ADR-MODEL-POC-021 | C4 四层抽象独立保留 |
| ADR-MODEL-POC-022 | C4 Model 与 View 分离 |
| ADR-MODEL-POC-023 | Structurizr DSL 作为首期重点输入格式 |
| ADR-MODEL-POC-024 | C4 Relationship 保留方向与原生语义 |
| ADR-MODEL-POC-025 | C4 与 UML、ArchiMate 映射采用显式规则 |
| ADR-MODEL-POC-026 | 视图变化与架构语义变化分开追踪 |

以上决策均为候选，待 PoC 实验确认。

---

**本规范结论：**

C4 Adapter 的核心是建立可追踪的分层架构模型，而不是将架构图转换为普通节点和连线。

Modlattice 必须同时管理架构元素、层级关系、依赖关系和视图投影，并保留 C4 与 UML、ArchiMate 之间的语义差异。

只有在这些能力通过真实模型样例和自动化测试验证后，C4 才能成为正式的多建模语言资产。