# MLT-07-02 模型结构验证与 Schema 约束执行规范

- **规范编号**：MLT-07-02
- **规范名称**：模型结构验证与 Schema 约束执行规范
- **所属系列**：MLT-07 模型验证与转换规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 对模型结构及其 Schema 约束进行验证的标准机制。

核心目标：

1. 验证 Model 是否符合绑定的 Model Schema。
2. 验证 Model Element 的类型、属性和数据结构。
3. 验证 Model Relationship 的类型、方向和基数。
4. 验证引用、模块和跨模型结构完整性。
5. 验证 Schema 组合、继承和扩展约束。
6. 建立统一结构错误分类和定位机制。
7. 为语义验证、模型转换和工程生成提供可信的结构基础。

## 2. 验证范围与边界

### 2.1 验证对象

- Model。
- Model Element。
- Model Relationship。
- Model Module。
- Model Package。
- Model Reference。
- Model Extension。
- Model Metadata。
- Model Serialization Document。

### 2.2 验证依据

结构验证以以下内容为依据：

- Model Schema。
- Meta-Model。
- Element Type。
- Relationship Type。
- Data Type。
- Model Constraint。
- Schema Reference。
- Schema Extension。
- Serialization Specification。

### 2.3 验证边界

本规范负责回答：

> 模型是否符合其声明的结构定义和类型约束？

不负责直接判断：

- 业务需求是否正确。
- 领域概念是否合理。
- 模型是否完整表达业务。
- 模型之间是否存在业务语义矛盾。
- 模型是否适合某个 Prototype。
- 模型是否能够成功生成工程。

上述问题分别由语义验证、一致性验证、完整性验证和可生成性验证处理。

## 3. 结构验证总体流程

```text
Serialized Model
       |
       v
Document Parsing
       |
       v
Basic Format Validation
       |
       v
Schema Resolution
       |
       v
Schema Compatibility Check
       |
       v
Model Structure Validation
       |
       +----------------------+
       |          |           |
       v          v           v
    Element   Relationship  Reference
   Validation  Validation  Validation
       |          |           |
       +----------+-----------+
                  |
                  v
          Constraint Execution
                  |
                  v
          Error Aggregation
                  |
                  v
        Structural Validation Report
```

### 3.1 验证阶段

| 阶段 | 验证内容 |
|---|---|
| Parsing | 输入文档是否可解析 |
| Format | 序列化结构是否符合标准 |
| Schema Resolution | 是否能够解析 Schema |
| Compatibility | Schema 版本是否兼容 |
| Element | 元素类型及属性是否合法 |
| Relationship | 关系结构是否合法 |
| Reference | 引用是否有效 |
| Constraint | 结构约束是否满足 |
| Aggregation | 生成统一验证结果 |

### 3.2 执行原则

- 按依赖顺序执行。
- 尽可能收集多个独立错误。
- 避免重复报告同一根因。
- 无法解析 Schema 时不得继续声称验证通过。
- 不修改输入模型。
- 保留验证上下文和错误定位信息。

## 4. 序列化文档验证

### 4.1 基础格式

首期标准 JSON 模型文档应包含：

- `$schema`
- `model`
- `elements`
- `relationships`
- `metadata`

### 4.2 文档解析

检查：

- JSON 语法。
- 顶层对象结构。
- 属性名称。
- 数据类型。
- 集合结构。
- 编码合法性。
- 重复键处理策略。

### 4.3 顶层结构验证

应检查必需节点是否存在，以及节点的数据类型是否符合序列化规范。

### 4.4 未知属性

对于 Schema 未声明的属性：

- 默认拒绝未经声明的正式属性。
- 允许通过明确声明的 Extension 机制扩展。
- 允许 Annotation 承载非正式描述信息。
- 不得将任意未知属性静默解释为正式模型语义。

### 4.5 空值与缺失值

必须区分：

- Missing。
- Null。
- Empty String。
- Empty Collection。
- Default Value。

缺失和显式空值不能被无条件视为等价。

### 4.6 格式错误

文档无法解析时，应返回解析错误位置和错误原因。

不得在解析失败后使用不完整的数据继续正式验证。

## 5. Schema 解析与兼容性验证

### 5.1 Schema Resolution

必须能够解析模型声明的 Schema Reference。

解析结果应固定：

- Schema ID。
- Schema Version。
- Namespace。
- Schema Digest。
- Dependency References。

### 5.2 Schema 不存在

无法解析 Schema 时，验证状态应为 Error 或 Inconclusive。

不得默认使用其他版本 Schema 替代。

### 5.3 Schema 版本

模型应绑定明确 Schema 版本。

不得将最新 Schema 自动应用到历史模型并覆盖原有验证语义。

### 5.4 Schema 依赖

对于组合 Schema 和引用 Schema，应验证：

- 依赖是否存在。
- 依赖版本是否明确。
- 依赖关系是否有效。
- 是否存在禁止的循环引用。
- 依赖是否满足兼容性要求。

### 5.5 Schema 兼容性

至少检查：

- 版本是否存在。
- 依赖是否满足。
- 引用类型是否一致。
- 扩展是否有效。
- 继承关系是否合法。

兼容性判断应依据明确的兼容规则，不得仅根据版本号大小推断。

## 6. 模型身份与基础属性验证

### 6.1 Model Identity

检查：

- Model ID 是否存在。
- Model Type 是否有效。
- Namespace 是否符合规则。
- Schema Reference 是否有效。
- Model Version 是否符合版本规范。

### 6.2 Element Identity

检查：

- Element ID 是否存在。
- 同一模型内身份是否唯一。
- Element Type 是否已声明。
- Element Namespace 是否合法。

### 6.3 Relationship Identity

检查：

- Relationship ID 是否存在。
- 同一模型内关系身份是否唯一。
- Relationship Type 是否已声明。

### 6.4 标识符格式

标识符必须符合统一身份规则。

人类可读名称不得代替机器身份标识。

### 6.5 身份重复

出现重复身份时，应报告冲突对象及其位置。

不能通过自动重命名掩盖正式模型身份冲突。

## 7. 元素类型验证

### 7.1 Element Type Resolution

每个正式 Model Element 必须能够解析到有效 Element Type。

### 7.2 类型存在性

检查元素类型是否在绑定 Schema 中声明。

### 7.3 类型继承

对于支持继承的 Schema，应验证：

- 父类型存在。
- 继承链合法。
- 不存在非法循环继承。
- 子类型满足父类型约束。
- 类型继承规则符合 Schema 定义。

### 7.4 类型组合

如果 Element Type 采用组合方式构建，应检查组成类型是否有效。

### 7.5 类型兼容

不允许将无关类型之间的元素直接视为兼容。

类型替换必须有正式的兼容规则。

### 7.6 类型验证错误

建议错误编码：

- ST001：Element Type Missing。
- ST002：Unknown Element Type。
- ST003：Invalid Type Inheritance。
- ST004：Circular Type Inheritance。
- ST005：Incompatible Element Type。

## 8. 属性与数据类型验证

### 8.1 属性声明

检查属性是否属于 Element Type 声明的合法属性集合。

### 8.2 必填属性

对于 Required 属性，必须检查其存在性。

### 8.3 空值约束

检查 Nullable 规则。

不允许使用 Null 绕过必填属性约束。

### 8.4 基础类型

支持验证：

- String。
- Boolean。
- Integer。
- Decimal。
- Date。
- DateTime。
- Duration。
- URI。
- UUID。
- Binary。

### 8.5 集合类型

支持：

- Array。
- Set。
- Map。

检查：

- 集合结构。
- 元素类型。
- 元素数量。
- 集合唯一性。
- 键和值类型。

### 8.6 复合类型

支持：

- Object。
- Record。
- Union。
- Optional。
- Reference。

检查各组成部分是否符合 Schema 声明。

### 8.7 数值约束

检查：

- 最小值。
- 最大值。
- 精度。
- 小数位数。
- 数值范围。

### 8.8 字符串约束

检查：

- 最小长度。
- 最大长度。
- Pattern。
- Enum。
- 格式约束。

### 8.9 默认值

如果 Schema 定义默认值，应区分：

- 验证时采用默认值解释。
- 模型实际保存默认值。
- 自动写入默认值。

默认情况下，验证器不得直接修改模型或静默写入默认值。

### 8.10 属性错误编码

- ST101：Required Property Missing。
- ST102：Unexpected Property。
- ST103：Invalid Property Type。
- ST104：Null Not Allowed。
- ST105：Value Out of Range。
- ST106：Invalid String Pattern。
- ST107：Collection Constraint Violation。
- ST108：Invalid Composite Value。

## 9. 关系结构验证

### 9.1 Relationship Type

每条正式关系必须绑定有效 Relationship Type。

### 9.2 Source 与 Target

检查：

- Source 是否存在。
- Target 是否存在。
- Source Type 是否允许。
- Target Type 是否允许。

### 9.3 方向验证

Relationship Direction 必须符合 Schema 声明。

不能仅通过关系名称推断方向。

### 9.4 基数验证

检查：

- One-to-One。
- One-to-Many。
- Many-to-One。
- Many-to-Many。

实际关系数量必须符合 Cardinality 约束。

### 9.5 关系属性

关系属性必须符合其 Relationship Type 声明。

### 9.6 自引用

如果 Schema 允许自引用，应按照规则执行。

不允许的自引用必须报告。

### 9.7 循环约束

对于禁止循环的关系类型，应检查关系图是否存在循环。

循环检测应以 Relationship Type 的 Cycle Policy 为依据。

不能将所有模型关系一概视为禁止循环。

### 9.8 关系错误编码

- ST201：Unknown Relationship Type。
- ST202：Source Element Missing。
- ST203：Target Element Missing。
- ST204：Invalid Source Type。
- ST205：Invalid Target Type。
- ST206：Invalid Relationship Direction。
- ST207：Cardinality Violation。
- ST208：Self Reference Not Allowed。
- ST209：Forbidden Relationship Cycle。
- ST210：Invalid Relationship Property。

## 10. 引用与依赖验证

### 10.1 Model Reference

每个正式引用必须能够解析到目标资产。

### 10.2 引用范围

检查引用是否符合：

- Model Scope。
- Module Scope。
- Package Scope。
- Project Scope。

### 10.3 跨模型引用

跨模型引用必须具有稳定身份和明确版本策略。

### 10.4 强引用

强引用目标不可用时，应根据引用定义判定为错误。

### 10.5 弱引用

弱引用目标不可用时，可以产生 Warning，但不能静默忽略。

### 10.6 依赖完整性

检查显式声明的模型依赖是否存在。

### 10.7 引用循环

引用循环和语义依赖循环应分别处理。

不能因为存在普通引用循环就认定模型存在依赖错误。

### 10.8 引用错误编码

- ST301：Reference Target Missing。
- ST302：Invalid Reference Version。
- ST303：Reference Scope Violation。
- ST304：Strong Reference Unresolved。
- ST305：Dependency Missing。
- ST306：Forbidden Reference Cycle。

## 11. 模块与组合结构验证

### 11.1 Module Identity

检查模块身份和命名空间。

### 11.2 Module Membership

检查元素是否具有明确模块归属。

### 11.3 Package Structure

检查 Model Package 的成员引用和版本声明。

### 11.4 Composition

检查模型组合是否合法。

### 11.5 Module Dependency

检查模块依赖关系是否满足约束。

### 11.6 跨模块关系

检查跨模块关系是否符合访问和引用规则。

### 11.7 版本固定

组合模型应检查成员模块是否绑定明确版本。

### 11.8 结构错误编码

- ST401：Invalid Module Identity。
- ST402：Invalid Module Membership。
- ST403：Invalid Package Reference。
- ST404：Invalid Composition。
- ST405：Invalid Module Dependency。
- ST406：Unpinned Module Version。

## 12. Schema 约束执行

### 12.1 约束分类

支持 MLT-04-03 定义的约束：

- Required。
- Nullable。
- Range。
- Length。
- Pattern。
- Enum。
- Cardinality。
- Unique。
- Reference。
- Conditional。
- Cross-Element。
- Semantic。

### 12.2 结构约束范围

本规范重点执行：

- Required。
- Nullable。
- Range。
- Length。
- Pattern。
- Enum。
- Cardinality。
- Unique。
- Reference。

Conditional、Cross-Element 和 Semantic 约束可由后续语义验证机制扩展处理。

### 12.3 约束适用性

约束必须明确：

- 目标类型。
- 目标属性或关系。
- 执行条件。
- 约束版本。
- 失败级别。

### 12.4 约束冲突

当多个约束互相矛盾时，应报告 Schema 或规则定义问题。

不得通过任意选择其中一条规则生成虚假的通过结果。

### 12.5 约束执行失败

应区分：

- Constraint Violation。
- Constraint Evaluation Error。
- Unsupported Constraint。
- Missing Dependency。

## 13. Schema 扩展验证

### 13.1 Extension Declaration

扩展必须具有明确声明。

### 13.2 Namespace

扩展属性应使用受控命名空间，避免与核心属性冲突。

### 13.3 Extension Compatibility

检查扩展是否与基础 Schema 兼容。

### 13.4 Unknown Extension

未注册且不允许的扩展应产生结构错误。

### 13.5 Annotation

Annotation 用于描述、备注或辅助信息。

不得使用 Annotation 绕过正式类型和约束定义。

## 14. 结构错误定位与报告

### 14.1 错误定位

每条错误应尽可能提供：

- Model ID。
- Element ID。
- Relationship ID。
- Property Path。
- JSON Pointer。
- Schema Reference。
- Rule Reference。

### 14.2 JSON Pointer

对于 JSON 序列化模型，建议使用 JSON Pointer 标记具体位置。

例如：

`/elements/2/properties/name`

### 14.3 错误分类

结构验证错误统一采用 `ST` 前缀。

### 14.4 错误严重程度

| 等级 | 说明 |
|---|---|
| Critical | 模型整体结构无法安全解析 |
| Error | 违反正式结构约束 |
| Warning | 存在非阻断性结构风险 |
| Info | 提示性信息 |

### 14.5 错误去重

同一根因导致多个下游错误时，应支持根因聚合和关联展示。

例如，Schema 无法解析时，不应为每个模型元素重复产生无意义的 Unknown Type 错误。

### 14.6 错误输出

错误输出必须是结构化数据，便于：

- 人工审查。
- Agent 定位。
- 自动化修复建议。
- 质量门禁。
- 历史问题比较。

## 15. 结构验证性能与增量机制

### 15.1 性能目标

首期建议在明确的测试环境和负载条件下测量：

- 典型模型结构验证 P95 ≤ 2 秒。
- 中型模型验证支持稳定运行。
- 重复 Schema 解析支持缓存。
- 独立元素和关系检查支持并行执行。

上述指标为初始工程目标，不构成未经测试的性能承诺。

### 15.2 Schema 缓存

Schema 可以按不可变版本缓存。

缓存键必须包含 Schema ID 和 Version。

### 15.3 增量验证

模型局部变更后，可以仅验证受影响的：

- Elements。
- Relationships。
- References。
- Constraints。
- Dependent Modules。

### 15.4 全量回退

无法准确确定影响范围时，必须执行更大范围验证或全量验证。

### 15.5 结果缓存

验证结果缓存必须关联：

- Model Version。
- Schema Version。
- Rule Version。
- Validation Configuration。

任何相关版本变化都必须重新判断缓存有效性。

## 16. 自动修复边界

### 16.1 基本原则

结构验证默认只报告问题，不自动修改模型。

### 16.2 修复建议

可以提供：

- 缺失属性补充建议。
- 类型修正建议。
- 无效引用修复建议。
- 关系结构修复建议。
- Schema 迁移建议。

### 16.3 自动修复操作

自动修复必须作为独立 Model Change 执行。

应保留：

- 原始模型版本。
- 修复建议。
- 修复执行主体。
- 修改内容。
- 修复后验证结果。

### 16.4 人工确认

涉及业务语义、身份变化或关系语义调整的修复，应要求适当人工确认。

## 17. MCP 能力要求

建议提供：

- `validate_model_structure`
- `validate_model_element_structure`
- `validate_model_relationships`
- `validate_model_references`
- `validate_model_schema_binding`
- `validate_model_constraints`
- `get_structural_validation_report`
- `get_structural_validation_errors`
- `get_structural_validation_rule`
- `suggest_structural_repairs`

MCP Tool 应返回结构化验证结果和错误定位信息，不应仅返回自然语言总结。

## 18. MVP 实施范围

首期必须支持：

- JSON 模型文档解析。
- Schema 版本解析。
- Model 身份验证。
- Element Type 验证。
- 属性必填和类型验证。
- 基础数据类型验证。
- Relationship Type 验证。
- Source 和 Target 验证。
- 基数验证。
- 引用完整性验证。
- 基础模块结构验证。
- Required、Nullable、Range、Length、Pattern、Enum、Unique、Reference 约束。
- 结构错误分类。
- JSON Pointer 定位。
- 全量结构验证。
- 基础增量验证。
- 结构验证报告。

暂缓：

- 高级复杂类型推导。
- 大规模分布式结构验证。
- 复杂约束自动求解。
- 自动结构重构。
- 高级跨组织 Schema 依赖治理。

## 19. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | 文档解析 | 能够识别非法 JSON 和结构错误 |
| AC-02 | Schema 解析 | 能够绑定明确 Schema 版本 |
| AC-03 | 身份验证 | 能够识别缺失和重复身份 |
| AC-04 | 类型验证 | 能够检查元素及关系类型 |
| AC-05 | 属性验证 | 能够检查属性存在性和数据类型 |
| AC-06 | 约束执行 | 能够执行基础 Schema 约束 |
| AC-07 | 关系验证 | 能够检查方向、基数和目标类型 |
| AC-08 | 引用验证 | 能够识别无效和缺失引用 |
| AC-09 | 模块验证 | 能够检查模块和组合结构 |
| AC-10 | 错误定位 | 能够返回对象身份和 JSON Pointer |
| AC-11 | 增量验证 | 支持基于变更范围的结构验证 |
| AC-12 | 结果报告 | 能够输出机器可读结构验证报告 |
| AC-13 | 非破坏性 | 验证过程不修改被验证模型 |
| AC-14 | 自动修复 | 修复操作独立执行并保留版本历史 |

## 20. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-07-02-D01 | 结构验证以绑定的 Model Schema 为权威依据。 |
| MLT-07-02-D02 | 历史模型必须使用其明确绑定的 Schema 版本进行验证。 |
| MLT-07-02-D03 | 结构验证覆盖文档、身份、类型、属性、关系、引用和约束。 |
| MLT-07-02-D04 | 未声明的正式属性默认拒绝，扩展必须显式声明。 |
| MLT-07-02-D05 | 缺失值、Null 和空集合必须严格区分。 |
| MLT-07-02-D06 | 关系验证必须遵循类型、方向和基数定义。 |
| MLT-07-02-D07 | 引用循环与语义依赖循环分别处理。 |
| MLT-07-02-D08 | 结构错误统一采用 ST 编码并支持精确定位。 |
| MLT-07-02-D09 | 增量验证必须具有可靠影响范围依据。 |
| MLT-07-02-D10 | 结构验证默认只读，自动修复必须形成独立变更。 |
| MLT-07-02-D11 | 验证结果必须绑定模型、Schema 和规则版本。 |

---

**规范结束**