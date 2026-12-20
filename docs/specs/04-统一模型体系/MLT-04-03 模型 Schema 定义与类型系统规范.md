# MLT-04-03 模型 Schema 定义与类型系统规范

- **规范编号**：MLT-04-03
- **规范名称**：模型 Schema 定义与类型系统规范
- **所属系列**：MLT-04 统一模型体系规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice Model Schema 的声明结构、类型系统、类型组合、属性定义、约束表达和版本兼容机制。

核心目标：

1. 建立机器可读取、可验证的 Schema 定义。
2. 建立统一的基础类型系统。
3. 支持领域类型和模型元素类型扩展。
4. 支持类型组合、引用和受控继承。
5. 支持属性、关系和约束的声明。
6. 保证 Agent 能够依据 Schema 创建合法模型。
7. 为模型验证和工程生成提供稳定的类型基础。

## 2. Schema 设计原则

### 2.1 Schema First

任何正式模型必须基于已注册的 Schema。

### 2.2 Explicit Typing

元素、属性、关系和约束必须具有明确类型，不允许依赖隐式类型推断作为唯一依据。

### 2.3 Declarative Definition

Schema 采用声明式方式描述结构和约束。

Schema 定义不应依赖任意可执行代码才能被理解。

### 2.4 Composable

Schema 应支持类型组合和模块化复用。

### 2.5 Extensible

Schema 应支持受控扩展，不应要求每增加一种模型类型就修改核心元模型。

### 2.6 Versioned

Schema 必须具有明确版本，且历史版本必须可识别。

### 2.7 Agent Readable

Schema 必须能够被 Agent 发现、解释和用于结构化建模。

## 3. Schema 定义结构

一个正式 Model Schema 至少包含以下部分：

| 部分 | 说明 |
|---|---|
| Identity | Schema 身份 |
| Metadata | 名称、描述、维护者等 |
| Version | Schema 版本 |
| Namespace | 命名空间 |
| Element Types | 元素类型定义 |
| Data Types | 数据类型定义 |
| Relationship Types | 关系类型定义 |
| Constraints | 约束定义 |
| References | 外部 Schema 引用 |
| Extensions | 扩展声明 |
| Compatibility | 兼容性信息 |

### 3.1 Schema 身份

每个 Schema 必须具有稳定身份。

Schema ID 不得随名称或版本变化而改变。

### 3.2 命名空间

Schema 必须定义 Namespace，避免不同领域的类型名称冲突。

例如：

- `modlattice.requirement`
- `modlattice.domain`
- `modlattice.software`
- `modlattice.implementation`

具体命名空间应由正式 Schema 注册机制管理。

### 3.3 Schema 版本

Schema 版本采用语义化版本管理：

`MAJOR.MINOR.PATCH`

- MAJOR：存在不兼容变化。
- MINOR：增加向后兼容能力。
- PATCH：修复定义错误，不改变既有语义。

## 4. 类型系统总体结构

Schema 类型系统分为五个类别：

| 类型类别 | 说明 |
|---|---|
| Primitive Type | 基础数据类型 |
| Composite Type | 组合数据类型 |
| Element Type | 模型元素类型 |
| Relationship Type | 模型关系类型 |
| Constraint Type | 模型约束类型 |

类型系统必须支持明确的类型身份和命名空间。

## 5. 基础数据类型

### 5.1 Primitive Types

统一基础类型：

| 类型 | 说明 | 示例 |
|---|---|---|
| String | 字符串 | `"Order"` |
| Boolean | 布尔值 | `true` |
| Integer | 整数 | `100` |
| Decimal | 精确十进制数 | `99.95` |
| Date | 日期 | `2026-12-18` |
| DateTime | 带时区日期时间 | ISO 8601 |
| Duration | 时间长度 | `PT30S` |
| URI | 资源标识符 | URI |
| UUID | 通用唯一标识符 | UUID |
| Binary | 二进制内容引用 | 文件或资源引用 |

### 5.2 集合类型

支持：

- Array。
- Set。
- Map。

集合定义必须明确元素类型、键类型和基数约束。

### 5.3 枚举类型

Enum 用于定义有限的合法值集合。

例如：

`RequirementPriority = P0 | P1 | P2 | P3`

枚举值必须具有稳定标识，不得仅依赖展示名称。

## 6. Composite Type 组合类型

Composite Type 用于组合多个属性和类型。

支持：

- Object Type。
- Record Type。
- Union Type。
- Optional Type。
- Reference Type。

### 6.1 Object Type

Object Type 用于定义具有多个字段的结构化对象。

### 6.2 Record Type

Record Type 用于定义固定结构的记录。

### 6.3 Union Type

Union Type 用于表达多个可选类型之一。

必须能够明确识别实际采用的成员类型。

### 6.4 Optional Type

Optional Type 用于表达某个属性可以不存在。

Optional 不应与 Nullable 混淆：

- Optional：属性可以不提供。
- Nullable：属性可以显式设置为空值。

### 6.5 Reference Type

Reference Type 用于引用其他 Schema 类型或模型对象。

引用必须具有明确目标类型和解析规则。

### 6.6 实现口径（B05／MLT-ADR-024）

§5.2 与 §6 的形态已在 `modlattice-schema` 获得**可声明、可判定**的实现（此前仅登记为未覆盖
缺口）。逐条对应关系：

| 本节要求 | 实现固定口径 |
|---|---|
| §5.2「集合定义必须明确元素类型、键类型和基数约束」 | `List`／`Set` 必须携带元素类型与基数上下界；`Map` 必须同时声明键与值类型 |
| §5.2 Set 去重 | 按元素的 **canonical 规范化值**判等（MLT-ADR-017 v1），不另立第二套等价关系；与 JSON Schema `uniqueItems` 的差异在投影中显式注记 |
| §5.2 Map 键类型 | 键在 JSON object 承载下无法表示为字符串时，**定义阶段即拒**，不把任意对象当 Map |
| §5.2 Number 边界 | `min`／`max` 只收有限值（NaN／无穷不进契约）；`min > max` 这种「任何实例都不命中」的声明属契约缺陷，**定义阶段即拒** |
| §6.2 Record 固定结构 | 字段声明与未知字段策略均为必填；策略只有 `Reject`／`Allow`，不允许缺省即放行 |
| §6.3 Union「必须能明确识别实际采用的成员类型」 | 至少两个分支；判定要求至少命中一个明确分支，并报告未命中分支的原因 |
| §6.4 Optional ≠ Nullable | 两个开关各自显式声明（可缺省 / 可为 null），不得合并 |
| §6.5 Reference 解析 | 领域类型（Domain Type）不另设形态：它就是具名引用，语义为「解析已注册定义并执行其约束」；未注册引用一律报未注册而非默许通过 |

约束性口径：引用递归深度与问题条数必有上限（默认 64 / 1000），超限返回明确问题，
不得无限遍历引用环或将截断后结果记为通过（MLT-IMPL-05 §7.2）。

## 7. Element Type 元素类型定义

### 7.1 基本结构

Element Type 至少定义：

- Type ID。
- Name。
- Namespace。
- Description。
- Properties。
- Relationships。
- Constraints。
- Base Type。
- Extension Policy。

### 7.2 属性声明

每个属性必须声明：

| 属性 | 说明 |
|---|---|
| name | 属性名称 |
| type | 数据类型 |
| required | 是否必需 |
| nullable | 是否允许空值 |
| default | 默认值 |
| description | 属性说明 |
| constraints | 属性约束 |
| readOnly | 是否只读 |

### 7.3 类型继承

支持受控的单继承。

子类型可以：

- 增加属性。
- 增加约束。
- 收紧部分约束。
- 扩展允许的关系。

子类型不得：

- 删除父类型必需属性。
- 改变父类型已有属性的基本类型。
- 放宽父类型已经明确规定的安全约束。
- 改变父类型的核心语义。

### 7.4 类型组合

优先采用组合方式复用公共结构。

继承仅在存在明确的类型层次关系时使用。

不得为了减少重复定义而建立没有领域意义的复杂继承树。

## 8. Relationship Type 关系类型定义

每个 Relationship Type 必须声明：

- Relationship Type ID。
- Name。
- Namespace。
- Source Type。
- Target Type。
- Direction。
- Cardinality。
- Properties。
- Constraints。
- Cycle Policy。

### 8.1 方向

支持：

- Directed。
- Undirected。

### 8.2 基数

支持：

- One-to-One。
- One-to-Many。
- Many-to-One。
- Many-to-Many。

### 8.3 循环策略

关系必须声明是否允许循环。

例如：

- contains 通常禁止循环。
- depends-on 通常要求执行依赖图无循环。
- references 可以在明确语义下允许循环。

### 8.4 关系属性

关系可以具有独立属性。

例如：

一个 Module depends-on 另一个 Module 时，可以记录：

- dependencyScope。
- dependencyReason。
- optional。
- versionConstraint。

## 9. Constraint Type 约束类型

Schema 必须支持以下约束类别：

| 约束类型 | 说明 |
|---|---|
| Required | 必需字段 |
| Nullable | 空值限制 |
| Range | 数值范围 |
| Length | 字符串长度 |
| Pattern | 格式匹配 |
| Enum | 允许值 |
| Cardinality | 关系数量 |
| Unique | 唯一性 |
| Reference | 引用有效性 |
| Conditional | 条件约束 |
| Cross-Element | 跨元素约束 |
| Semantic | 语义约束 |

### 9.1 声明式约束

约束必须能够被验证引擎读取。

优先使用结构化表达，不允许将任意自然语言描述视为可执行约束。

### 9.2 条件约束

条件约束可以表达：

当某个属性满足条件时，另一个属性或关系必须满足指定规则。

### 9.3 语义约束

复杂语义约束可以关联专门的验证器。

验证器必须声明输入、输出、执行权限和适用范围。

Schema 本身不应嵌入不受控制的任意脚本。

## 10. Schema 引用与组合

### 10.1 Schema Reference

Schema 可以引用其他正式 Schema。

引用必须明确：

- Schema ID。
- Schema Version。
- 引用类型。
- 兼容性要求。

### 10.2 Schema Composition

支持：

- Import：导入外部定义。
- Include：包含定义。
- Extend：扩展已有定义。
- Reference：引用已有定义。

### 10.3 冲突处理

如果组合后的定义出现：

- 类型名称冲突。
- 属性名称冲突。
- 类型不兼容。
- 约束矛盾。
- 循环引用。

Schema 必须无法通过发布验证，直到冲突被解决。

## 11. Schema 兼容性

### 11.1 兼容性类型

| 类型 | 说明 |
|---|---|
| Backward Compatible | 新版本能够兼容旧版本模型 |
| Forward Compatible | 旧版本消费者能够处理新版本内容 |
| Breaking Change | 存在不兼容变化 |
| Unknown | 尚未完成兼容性判断 |

### 11.2 兼容性判断

Schema 更新必须检查：

- 类型删除。
- 属性删除。
- 必需属性新增。
- 属性类型变化。
- 枚举值删除。
- 关系类型变化。
- 基数收紧。
- 约束收紧。
- 继承关系变化。

### 11.3 迁移要求

不兼容版本必须提供明确迁移策略。

历史模型不得因 Schema 更新而自动改变解释方式。

## 12. Schema 发布生命周期

Schema 生命周期：

`Draft → Validated → Published → Deprecated → Retired`

### 12.1 Draft

允许编辑，不允许作为正式生产基线。

### 12.2 Validated

已通过结构、引用和约束检查。

### 12.3 Published

正式发布，可以供模型创建和验证使用。

### 12.4 Deprecated

不推荐新模型继续使用，但允许既有模型保持原版本引用。

### 12.5 Retired

不再支持新的模型创建和正常运行，需要遵循迁移政策。

## 13. Agent Schema 使用规范

Agent 必须能够：

1. 查询可用 Schema。
2. 查看 Schema 类型。
3. 获取属性定义。
4. 查询关系定义。
5. 获取约束说明。
6. 检查 Schema 兼容性。
7. 按 Schema 创建模型。
8. 获取结构化验证错误。
9. 处理模型迁移要求。

Schema 查询结果应提供机器可读结构和适合 Agent 理解的语义说明。

Agent 不得绕过 Schema 强行创建正式模型。

## 14. MVP 实施范围

MVP 至少支持：

- Schema Identity。
- Schema Version。
- Namespace。
- Primitive Types。
- Object Type。
- Enum Type。
- Array Type。
- Reference Type。
- Element Type。
- Relationship Type。
- Required、Nullable、Range、Pattern 和 Cardinality 等基础约束。
- Schema 引用。
- Schema 验证。
- 基本版本兼容性检查。

暂缓：

- 完整高级类型推导。
- 任意复杂泛型系统。
- 任意用户脚本约束。
- 通用形式化证明系统。
- 全功能跨语言类型编译器。

B05（MLT-ADR-024）对实施范围的影响：**上方「至少支持」清单已整体落地并向上扩展**——Set／Map／
Record／Union／Optional 与领域类型不再是暂缓项，而是带结构参数可声明、由类型解析层
判定的 P0 形态。下方「暂缓」五项仍成立：本项目只做声明与判定，不做类型推导、不做任意
用户脚本约束，也不引入泛型参数系统。

## 15. 核心验收标准

| 编号 | 验收项 | 验收要求 |
|---|---|---|
| AC-01 | Schema 结构 | 支持完整 Schema 定义 |
| AC-02 | 类型系统 | 支持基础及组合类型 |
| AC-03 | 元素类型 | 支持 Element Type 定义 |
| AC-04 | 继承组合 | 支持受控继承和组合 |
| AC-05 | 关系类型 | 支持关系方向和基数 |
| AC-06 | 约束表达 | 支持结构化约束 |
| AC-07 | Schema 引用 | 支持外部 Schema 引用 |
| AC-08 | 冲突检查 | 能识别定义冲突 |
| AC-09 | 兼容性 | 能识别主要 Breaking Change |
| AC-10 | 生命周期 | 支持 Schema 发布和废弃 |
| AC-11 | Agent 使用 | Agent 能读取并应用 Schema |
| AC-12 | 可验证性 | Schema 可以通过机器验证 |

## 16. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-04-03-D01 | Model Schema 采用声明式定义。 |
| MLT-04-03-D02 | Schema 必须具有稳定身份和独立版本。 |
| MLT-04-03-D03 | 统一类型系统分为基础、组合、元素、关系和约束类型。 |
| MLT-04-03-D04 | Element Type 支持受控单继承和组合。 |
| MLT-04-03-D05 | Relationship Type 必须定义源、目标、方向和基数。 |
| MLT-04-03-D06 | 约束必须具备机器可验证表达。 |
| MLT-04-03-D07 | Schema 引用必须固定身份及版本。 |
| MLT-04-03-D08 | Schema 发布必须经过结构和兼容性验证。 |
| MLT-04-03-D09 | 历史模型不得因 Schema 更新而静默改变语义。 |
| MLT-04-03-D10 | MVP 优先实现可执行、可验证、Agent 可读取的 Schema 能力。 |

---

**规范结束**