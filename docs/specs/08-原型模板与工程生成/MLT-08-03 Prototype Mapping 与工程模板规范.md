# MLT-08-03 Prototype Mapping 与工程模板规范

- **规范编号**：MLT-08-03
- **规范名称**：Prototype Mapping 与工程模板规范
- **所属系列**：MLT-08 原型模板与工程生成规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Prototype Mapping 和工程模板的标准结构、映射规则、模板表达、文件生成策略及其执行约束。

核心目标：

1. 建立 Implementation Model 到工程资产的标准映射机制。
2. 定义模型元素与工程模块、文件、代码结构之间的关系。
3. 建立声明式 Mapping 规则。
4. 定义工程文件模板的标准表达。
5. 支持条件生成、循环生成和组合生成。
6. 支持工程目录结构与文件路径动态解析。
7. 支持生成冲突检测和人工修改保护。
8. 确保映射和模板具有可追踪性及可验证性。

## 2. 核心概念与边界

### 2.1 Prototype Mapping

Prototype Mapping 是 Prototype 内定义的模型到工程映射资产。

它描述：

- 哪些模型元素参与生成。
- 模型元素映射到什么工程目标。
- 如何解析模型属性。
- 如何生成目录和文件。
- 如何选择文件模板。
- 如何处理模型关系。
- 如何记录生成来源。

### 2.2 Engineering Template

Engineering Template 是工程生成所使用的可复用文件内容定义。

它可以描述：

- 文件内容。
- 目录路径。
- 模型数据绑定。
- 条件逻辑。
- 循环逻辑。
- 组合逻辑。
- 文件生成策略。

### 2.3 Mapping 与 Template 的职责区别

| 对象 | 职责 |
|---|---|
| Prototype Mapping | 决定模型如何映射为工程目标 |
| Engineering Template | 决定工程文件内容如何生成 |
| Project Structure | 决定工程目录和资源组织 |
| Generation Rule | 决定生成顺序和执行条件 |
| Generator | 负责解析和执行上述定义 |

### 2.4 与 Model Mapping 的区别

Model Mapping 负责模型之间的转换。

Prototype Mapping 负责模型到工程资产的映射。

二者不得混为同一种映射语义。

### 2.5 输入与输出

输入：

- Implementation Model。
- Model Baseline。
- Prototype Version。
- Prototype Mapping。
- Template Assets。
- Generation Configuration。

输出：

- Engineering Artifact。
- Generated File。
- Mapping Trace。
- Generation Metadata。

## 3. Mapping 体系结构

### 3.1 总体结构

```text
Implementation Model
        |
        v
Model Element Selection
        |
        v
Prototype Mapping
        |
        +----------------+
        |                |
        v                v
Element Mapping    Relationship Mapping
        |                |
        +--------+-------+
                 |
                 v
         Engineering Target
                 |
                 v
         Template Resolution
                 |
                 v
          File Generation
                 |
                 v
         Generated Artifacts
                 |
                 v
          Mapping Trace
```

### 3.2 Mapping 组成

一个完整 Mapping 至少包括：

- Mapping Identity。
- Mapping Version。
- Input Model Constraints。
- Element Mapping Rules。
- Relationship Mapping Rules。
- Property Binding Rules。
- Path Resolution Rules。
- Template References。
- Condition Rules。
- Generation Strategy。
- Traceability Rules。

### 3.3 Mapping 粒度

支持：

- Element-level Mapping。
- Relationship-level Mapping。
- Module-level Mapping。
- Model-level Mapping。

### 3.4 映射确定性

相同模型版本、Mapping 版本和配置，应产生相同的映射决策。

依赖环境或外部信息的映射必须显式记录输入和版本。

## 4. 映射规则模型

### 4.1 Mapping Rule

Mapping Rule 是将一个或多个模型对象映射为工程目标的正式规则。

### 4.2 基本属性

每条规则至少包含：

- Rule ID。
- Rule Name。
- Input Selector。
- Target Type。
- Target Definition。
- Property Bindings。
- Template Reference。
- Conditions。
- Priority。
- Generation Strategy。

### 4.3 Input Selector

Input Selector 用于选择参与映射的模型对象。

支持：

- Element Type。
- Element Identity。
- Model Namespace。
- Model Module。
- Property Predicate。
- Relationship Predicate。

### 4.4 Target Type

首期支持：

- Project Module。
- Package。
- Directory。
- Source File。
- Configuration File。
- Documentation File。
- Test File。
- Resource File。
- Build Artifact Definition。

### 4.5 映射基数

支持：

| 类型 | 说明 |
|---|---|
| One-to-One | 一个模型元素生成一个工程目标 |
| One-to-Many | 一个模型元素生成多个工程目标 |
| Many-to-One | 多个模型元素共同生成一个工程目标 |
| Many-to-Many | 多个模型元素映射为多个工程目标 |

### 4.6 规则优先级

当多条规则匹配同一个输入时，必须通过明确优先级或规则组合策略消除歧义。

不能依赖文件加载顺序决定规则选择。

### 4.7 默认规则

默认规则必须显式定义。

未匹配模型元素时，应根据 Mapping Policy：

- 标记为未映射。
- 允许忽略。
- 阻止生成。

核心模型元素不得被静默忽略。

## 5. 模型元素映射

### 5.1 元素类型映射

例如：

| Implementation Model | Engineering Target |
|---|---|
| Module | Project Module |
| Package | Package / Directory |
| Class | Source File |
| Interface | Interface File |
| Method | Method Declaration |
| Property | Field / Property |
| Enumeration | Enum Definition |
| Constant | Constant Declaration |
| API Operation | Endpoint Definition |
| Configuration | Configuration Entry |

具体映射必须由目标语言和 Prototype 定义。

### 5.2 命名映射

支持：

- Original Name。
- Normalized Name。
- Language-specific Name。
- File Name。
- Package Name。
- Namespace Name。

命名转换必须遵守目标语言规则。

### 5.3 属性绑定

模型属性可以映射到：

- 类型声明。
- 方法签名。
- 构造参数。
- 注解。
- 配置值。
- 文档内容。
- 文件路径。

### 5.4 类型映射

模型类型映射必须显式定义。

例如：

| 模型类型 | Java 示例 | TypeScript 示例 |
|---|---|---|
| String | String | string |
| Boolean | Boolean | boolean |
| Integer | Integer | number |
| Decimal | BigDecimal | number |
| DateTime | Instant | Date |
| UUID | UUID | string |
| Array | List<T> | T[] |

以上仅为示例，具体类型规则由 Technology Profile 和 Mapping 决定。

### 5.5 属性缺失

必需属性缺失时，应产生明确映射问题。

不得自动填充可能改变业务语义的默认值。

## 6. 关系映射

### 6.1 关系类型

支持映射：

- Association。
- Dependency。
- Inheritance。
- Composition。
- Aggregation。
- Realization。
- Reference。
- Ownership。

### 6.2 关系映射目标

关系可以映射为：

- Field Reference。
- Method Parameter。
- Interface Implementation。
- Dependency Injection。
- Module Dependency。
- Foreign Key。
- API Reference。
- Configuration Reference。

### 6.3 关系约束

关系映射必须考虑：

- Source。
- Target。
- Direction。
- Cardinality。
- Navigability。
- Ownership。
- Lifecycle。
- Constraint。

### 6.4 多对多关系

不能仅根据模型关系名称推断工程实现。

应由 Mapping 明确决定采用：

- 中间表。
- 集合引用。
- 关联对象。
- 服务调用。
- 事件关系。

### 6.5 循环关系

对于模型循环引用，Mapping 必须定义：

- 允许循环。
- 延迟解析。
- 双向引用。
- 依赖反转。
- 拒绝生成。

## 7. Engineering Template 规范

### 7.1 模板定义

Engineering Template 是可解析、可验证、可执行的工程文件内容定义。

### 7.2 模板类型

- Source Template。
- Configuration Template。
- Documentation Template。
- Test Template。
- Build Template。
- Resource Template。

### 7.3 模板文件结构

建议：

```text
templates/
├── source/
│   ├── entity.template
│   ├── repository.template
│   └── service.template
├── config/
│   └── application.template
├── tests/
│   └── entity-test.template
└── docs/
    └── README.template
```

### 7.4 模板元数据

每个模板应具有：

- Template ID。
- Template Version。
- Template Type。
- Target Language。
- Input Schema。
- Output Format。
- Required Variables。
- Optional Variables。
- Generation Conditions。

### 7.5 模板与语言

模板必须明确目标语言或内容格式。

不能把不同语言的语法混合在未定义的模板上下文中。

### 7.6 模板渲染

模板引擎应支持：

- 变量替换。
- 条件判断。
- 集合遍历。
- 模板组合。
- 局部引用。
- 空值处理。
- 转义处理。

### 7.7 表达能力限制

首期采用受限声明式模板表达。

不允许在模板解析阶段执行任意系统命令。

如需扩展逻辑，应通过受控 Generator Extension 实现。

## 8. 模板变量与上下文

### 8.1 标准上下文

模板上下文包括：

- Project Context。
- Model Context。
- Element Context。
- Relationship Context。
- Technology Context。
- Prototype Context。
- Generation Context。

### 8.2 变量来源

变量只能来自：

- 正式模型属性。
- Prototype Manifest。
- Generation Configuration。
- 经过授权的环境配置。
- 受控 Generator Context。

### 8.3 变量类型

变量必须具有明确类型。

### 8.4 必需变量

缺少必需变量时必须报告错误。

### 8.5 可选变量

可选变量应明确默认处理方式。

不得将空字符串和缺失值视为同一语义。

### 8.6 敏感变量

密码、令牌、密钥等敏感变量不得直接写入普通模板输出或生成日志。

应使用受控 Secret Reference。

## 9. 条件生成与集合生成

### 9.1 条件生成

支持根据模型属性和生成配置决定是否创建工程目标。

例如：

- 仅为标记为 persistent 的 Entity 生成持久化映射。
- 仅为启用 API 的 Service 生成接口。
- 仅为启用测试配置的模块生成测试文件。

### 9.2 条件表达式

条件必须使用受限、可验证的表达式。

支持：

- Equals。
- Not Equals。
- Greater Than。
- Less Than。
- In。
- Exists。
- And。
- Or。
- Not。

### 9.3 禁止动态代码

条件表达式不得执行任意脚本或访问未授权系统资源。

### 9.4 集合生成

支持遍历：

- Model Elements。
- Model Relationships。
- Model Modules。
- Model Properties。
- Declared Collections。

### 9.5 集合顺序

生成顺序必须稳定。

需要排序时，应定义明确排序键。

不能依赖非确定性的集合遍历顺序。

## 10. 工程路径与文件组织

### 10.1 Path Mapping

Path Mapping 将模型身份和属性转换为工程文件路径。

### 10.2 路径规则

必须支持：

- Project Root。
- Module Path。
- Package Path。
- File Name。
- File Extension。
- Relative Path。

### 10.3 命名策略

支持：

- PascalCase。
- camelCase。
- snake_case。
- kebab-case。
- UPPER_SNAKE_CASE。

具体规则由目标语言和 Prototype 决定。

### 10.4 路径安全

必须防止：

- 路径穿越。
- 非法文件名。
- 非预期绝对路径。
- 生成目录逃逸。
- 文件名冲突。

### 10.5 文件冲突

多个规则生成相同文件路径时，必须执行冲突检查。

未经显式定义，不允许后写入内容静默覆盖先前内容。

## 11. 多模型元素组合生成

### 11.1 组合场景

多个模型元素可以共同生成：

- 一个聚合代码文件。
- 一个模块定义。
- 一个配置文件。
- 一个 API 文档。
- 一个数据库 Schema。

### 11.2 组合规则

必须明确：

- 输入元素范围。
- 元素选择顺序。
- 属性合并策略。
- 冲突处理策略。
- 生成模板。
- 追踪关系。

### 11.3 信息完整性

组合生成不能丢失重要模型语义。

如果无法保留某些关系或约束，应产生明确的映射警告或错误。

### 11.4 聚合文件

聚合文件必须保留多个输入元素到同一输出文件的追踪关系。

## 12. Mapping 追踪

### 12.1 Mapping Trace

每个生成目标应尽可能记录其来源模型元素。

### 12.2 追踪字段

包括：

- Model ID。
- Model Version。
- Element ID。
- Relationship ID。
- Mapping ID。
- Mapping Rule ID。
- Template ID。
- Generated Artifact ID。
- Output Path。

### 12.3 追踪方向

支持：

- Model-to-Artifact。
- Artifact-to-Model。
- Mapping-to-Artifact。

### 12.4 追踪完整性

对于关键生成文件，应要求来源追踪完整。

纯静态辅助文件可以按规则标记为无直接模型来源。

### 12.5 追踪用途

追踪信息用于：

- 工程差异分析。
- 模型变更影响分析。
- 增量生成。
- 问题定位。
- 工程审计。

## 13. 人工扩展与生成边界

### 13.1 扩展方式

支持：

- Prototype Extension。
- Project Extension。
- Custom Mapping。
- Custom Template。
- Generator Extension。

### 13.2 扩展优先级

扩展规则必须明确其优先级和适用范围。

### 13.3 核心映射保护

扩展不得静默改变核心模型语义。

### 13.4 用户代码保护

必须明确哪些文件属于：

- Generated。
- User-owned。
- Shared。
- Configuration-managed。

### 13.5 人工修改

人工修改生成文件后，应能够识别文件差异。

后续重新生成必须根据覆盖策略处理人工修改。

### 13.6 覆盖策略

支持：

- Reject：拒绝覆盖。
- Replace：允许覆盖。
- Merge：使用明确合并策略。
- Preserve：保留用户修改。
- Review：进入人工审查。

默认不得无提示覆盖用户维护的文件。

## 14. Mapping 验证

### 14.1 验证目标

验证 Mapping 的结构正确性、模型兼容性和生成可执行性。

### 14.2 验证类别

- Mapping Schema Validation。
- Input Selector Validation。
- Type Compatibility Validation。
- Property Binding Validation。
- Relationship Mapping Validation。
- Template Reference Validation。
- Path Validation。
- Conflict Validation。
- Traceability Validation。
- Generation Dry Run。

### 14.3 Dry Run

正式生成前应支持 Dry Run。

Dry Run 至少能够检查：

- 规则匹配。
- 输入完整性。
- 目标路径。
- 模板引用。
- 文件冲突。
- 变量绑定。
- 生成范围。

### 14.4 错误处理

Mapping 验证失败时，不得进入正式生成。

### 14.5 验证证据

应记录：

- Mapping Version。
- Model Version。
- Validation Rule Set。
- Validation Results。
- Execution Environment。

## 15. MCP 能力要求

建议提供：

- `get_prototype_mapping`
- `list_prototype_mapping_rules`
- `validate_prototype_mapping`
- `inspect_mapping_coverage`
- `resolve_mapping_targets`
- `preview_template_output`
- `validate_template`
- `evaluate_generation_conditions`
- `resolve_project_paths`
- `inspect_mapping_conflicts`
- `get_mapping_trace`
- `check_generated_file_ownership`

MCP Tool 只负责调用正式映射和模板服务，不应自行实现另一套映射语义。

## 16. MVP 实施范围

首期必须支持：

- 声明式 Prototype Mapping。
- Element Mapping。
- Relationship Mapping。
- Property Binding。
- 类型映射。
- 工程目录映射。
- 工程文件模板。
- 变量绑定。
- 条件生成。
- 集合遍历。
- 文件组合生成。
- 文件冲突检查。
- Mapping Trace。
- Dry Run。
- 用户文件保护。
- Mapping 和 Template 验证。

暂缓：

- 任意脚本模板执行。
- 高级代码 AST 合并。
- 跨语言自动映射推理。
- 复杂多层模板动态继承。
- 自动化代码重构。
- 高级语义级代码合并。

## 17. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Mapping 定义 | 支持声明式映射规则 |
| AC-02 | 元素映射 | 支持模型元素到工程目标 |
| AC-03 | 关系映射 | 支持模型关系到工程结构 |
| AC-04 | 属性绑定 | 支持模型属性绑定到模板变量 |
| AC-05 | 类型映射 | 支持目标语言类型转换 |
| AC-06 | 模板管理 | 支持标准工程模板 |
| AC-07 | 条件生成 | 支持受限条件表达式 |
| AC-08 | 集合生成 | 支持确定性集合遍历 |
| AC-09 | 路径解析 | 支持动态工程路径生成 |
| AC-10 | 文件冲突 | 能够识别重复生成目标 |
| AC-11 | 组合生成 | 支持多个模型元素共同生成文件 |
| AC-12 | 追踪 | 支持模型到工程文件的追踪 |
| AC-13 | 人工修改保护 | 能够识别并保护用户修改 |
| AC-14 | Dry Run | 正式生成前支持预检查 |
| AC-15 | 安全执行 | 不执行未授权任意脚本 |
| AC-16 | 验证 | Mapping 和 Template 可以独立验证 |

## 18. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-08-03-D01 | Prototype Mapping 是模型到工程资产的正式映射机制。 |
| MLT-08-03-D02 | Prototype Mapping 与 Model Mapping 保持语义分离。 |
| MLT-08-03-D03 | Mapping 必须具有稳定身份和版本。 |
| MLT-08-03-D04 | Mapping 规则采用明确输入选择器和目标定义。 |
| MLT-08-03-D05 | 模型类型、属性和关系映射必须显式定义。 |
| MLT-08-03-D06 | 工程模板采用受限声明式表达。 |
| MLT-08-03-D07 | 模板变量必须来自正式模型或受控上下文。 |
| MLT-08-03-D08 | 条件和集合生成必须保证可验证性和确定性。 |
| MLT-08-03-D09 | 工程路径必须进行安全校验。 |
| MLT-08-03-D10 | 多规则生成相同文件时必须执行冲突治理。 |
| MLT-08-03-D11 | 关键生成文件必须保留模型来源追踪。 |
| MLT-08-03-D12 | 用户修改的文件不得被默认静默覆盖。 |
| MLT-08-03-D13 | 正式生成前必须支持 Mapping 和 Template Dry Run。 |
| MLT-08-03-D14 | Mapping 和 Template 必须经过独立验证。 |

---

**规范结束**