# MLT-15-02 领域模型、Schema 与核心服务测试规范

- **规范编号**：MLT-15-02
- **规范名称**：领域模型、Schema 与核心服务测试规范
- **所属系列**：MLT-15 测试、质量与交付规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 核心领域模型、Schema、模型序列化、模型版本、模型转换及核心领域服务的测试要求。

核心目标：

1. 保证领域对象符合正式领域语义。
2. 保证模型结构符合 Schema 约束。
3. 保证模型序列化和反序列化具有语义一致性。
4. 保证模型身份、版本和基线管理正确。
5. 保证模型关系、引用和模块组合具有完整性。
6. 保证模型转换和 Mapping 不产生未声明的语义损失。
7. 保证 Repository、事务和并发控制可靠。
8. 建立可以持续运行的核心领域回归测试体系。

本规范关注核心服务实现是否正确，不重新定义模型 Schema、模型验证规则和领域对象本身的业务语义。

## 2. 测试范围

### 2.1 核心测试对象

| 测试领域 | 核心对象 | 依据规范 |
|---|---|---|
| Requirement | Requirement、Acceptance Criterion、Baseline | MLT-05 |
| Model | Model、Element、Relationship | MLT-03、MLT-04 |
| Schema | Meta-Model、Model Schema、Constraint | MLT-04 |
| Mapping | Model Mapping、Transformation | MLT-07 |
| Validation | Validation Rule、Execution、Result | MLT-07 |
| Prototype | Manifest、Compatibility、Mapping | MLT-08 |
| Project | Project、Workspace、Baseline | MLT-09 |
| Governance | Principal、Permission、Authorization | MLT-11 |
| Repository | Repository、Transaction、Concurrency | MLT-12 |

### 2.2 测试范围边界

本规范覆盖：

- 领域对象测试。
- 领域规则测试。
- Schema 引擎测试。
- 模型结构测试。
- 模型序列化测试。
- 模型关系和引用测试。
- 模型版本测试。
- 模型转换测试。
- Repository 测试。
- 数据迁移测试。
- 核心领域服务集成测试。

Agent Runtime、MCP、Workflow 和 Generator 的专项测试分别由 MLT-15-03、MLT-15-04 定义。

## 3. 核心领域测试架构

### 3.1 测试分层

核心领域测试采用五层结构：

| 层级 | 测试类型 | 主要对象 |
|---|---|---|
| D1 | Domain Unit Test | Entity、Value Object、Aggregate |
| D2 | Domain Component Test | Domain Service、Rule Engine |
| D3 | Persistence Integration Test | Repository、Database、Transaction |
| D4 | Domain Contract Test | Domain API、Schema Contract |
| D5 | Domain System Test | 跨领域服务和完整业务操作 |

### 3.2 测试隔离原则

Domain Unit Test 不应依赖：

- 真实数据库。
- 网络服务。
- LLM Provider。
- 外部 MCP Server。
- 实际工程目录。
- 非必要的操作系统资源。

需要验证真实基础设施行为时，应使用 Integration Test。

### 3.3 领域测试数据

测试数据应具有：

- 明确身份。
- 明确 Schema 版本。
- 明确模型版本。
- 可重复生成能力。
- 明确预期结果。
- 可清理和隔离能力。

### 3.4 测试资产组织

建议按照领域模块组织测试：

```text
tests/
  domain/
    requirement/
    model/
    schema/
    mapping/
    validation/
    prototype/
    project/
    governance/

  component/
    model-engine/
    schema-engine/
    transformation-engine/

  integration/
    persistence/
    transaction/
    repository/
    migration/

  contract/
    domain-api/
    schema-contract/

  fixtures/
    schemas/
    models/
    mappings/
    baselines/
```

该结构是逻辑组织建议，不要求所有测试必须放在同一个物理目录。

## 4. 领域对象测试

### 4.1 Entity 测试

Entity 测试验证：

- 稳定身份。
- 创建规则。
- 属性约束。
- 状态转换。
- 业务不变量。
- 对象相等性。
- 生命周期约束。

### 4.2 Value Object 测试

Value Object 应验证：

- 不可变性。
- 值相等性。
- 构造合法性。
- 边界条件。
- 序列化表达。
- 非法值拒绝。

### 4.3 Aggregate 测试

Aggregate 测试重点验证：

- Aggregate Root 对外提供的操作。
- 内部对象一致性。
- 跨对象业务不变量。
- 状态变化规则。
- 事务边界。
- 并发修改保护。

不得通过绕过 Aggregate Root 的方式修改正式领域状态。

### 4.4 Domain Service 测试

Domain Service 应验证：

- 领域输入条件。
- 领域规则执行。
- 输出结果。
- 异常处理。
- 不变量保持。
- 不依赖基础设施的纯领域行为。

### 4.5 Domain Event 测试

测试应覆盖：

- 事件身份。
- 事件类型。
- 聚合来源。
- 发生时间。
- 事件版本。
- 事件载荷。
- 事件触发条件。
- 重复事件处理语义。

领域事件的产生必须与对应领域操作保持一致。

### 4.6 领域不变量测试

每个重要领域不变量必须有测试用例。

例如：

- Model ID 不得随名称变化而改变。
- 已发布正式版本不得原地修改。
- 正式 Baseline 不可变。
- Relationship 必须具有合法源和目标。
- 已撤销的授权不能继续用于新操作。
- 工程生成不能使用未经验证的 Prototype 版本。

## 5. Requirement Domain 测试

### 5.1 Requirement Identity

验证：

- Requirement ID 唯一。
- Requirement ID 不随文本修改而改变。
- 来源引用有效。
- 历史版本可追踪。

### 5.2 Requirement Classification

验证：

- 分类值合法。
- 主分类与辅助标签分离。
- 非法分类拒绝。
- 分类变化产生正确历史记录。

### 5.3 Acceptance Criterion

验证：

- 验收标准身份稳定。
- Given-When-Then 结构完整性。
- 条件表达有效。
- 需求与验收标准追踪关系正确。
- 验收标准变更不会静默覆盖历史基线。

### 5.4 Requirement Baseline

验证：

- Baseline 内容完整。
- Baseline 不可变。
- 基线固定明确需求版本。
- 基线差异能够正确识别。
- 新基线不修改旧基线。

### 5.5 Requirement Traceability

验证：

- 正向追踪。
- 反向追踪。
- 追踪关系删除。
- 追踪关系失效。
- 历史追踪记录保留。

下列场景对应 MLT-02-06 §4.4。场景编号用于测试设计追踪，执行后须关联实际用例和结果。

| 场景 ID | 验收项 | 条件与预期 |
|---|---|---|
| TRACE-01 | MLT-02-06 AC-01 | 修改需求文本后 ID 保持稳定，重复 ID 被拒绝 |
| TRACE-02 | MLT-02-06 AC-02 | 导入来源并创建需求后，可回查原始来源及版本 |
| TRACE-03 | MLT-02-06 AC-03、AC-04 | 建立需求与模型关系，正反向查询返回同一关系；关系失效后保留历史 |
| TRACE-04 | MLT-02-06 AC-05 | 从有效关系生成矩阵，缺失关系显示为未映射 |
| TRACE-05 | MLT-02-06 AC-06 | 固定基线与适用范围，部分映射不计为完整映射；空范围返回不适用 |
| TRACE-06 | MLT-02-06 AC-07、AC-08 | 修改需求版本后，列出直接和间接受影响的关系，并保留变更历史 |
| TRACE-07 | MLT-02-06 AC-09、AC-10 | 对受影响资产生成增量处理计划，验收状态关联对应版本和结果 |
| TRACE-08 | MLT-02-06 AC-12 | 报告关联实际执行记录；缺失证据时不得标记为已验证 |

## 6. Model Domain 测试

### 6.1 Model Identity

验证：

- Model ID 唯一。
- Model Identity 与 Model Version 分离。
- Model Rename 不改变身份。
- Model Copy 根据正式复制策略生成新身份。
- Model Reference 不发生错误指向。

### 6.2 Model Element

测试：

- Element ID 唯一。
- Element Type 有效。
- Element Property 符合 Schema。
- Element Namespace 正确。
- Element Metadata 合法。
- Element Extension 不破坏基础语义。

### 6.3 Model Relationship

测试：

- Relationship ID 唯一。
- Source Element 存在。
- Target Element 存在。
- Relationship Type 合法。
- 关系方向正确。
- 基数约束正确。
- 关系属性合法。
- 循环依赖规则正确。

### 6.4 Model Integrity

验证：

- 元素引用完整。
- 关系引用完整。
- 跨模块引用有效。
- Schema 绑定有效。
- 模型模块完整性正确。
- Model Package 依赖关系正确。

### 6.5 Model Composition

测试：

- Module Reference。
- Module Dependency。
- Composition。
- Version Pinning。
- Circular Dependency Detection。
- Split。
- Merge。
- Composition Conflict。

### 6.6 Model Semantic Consistency

测试模型内部和跨模型语义一致性。

应覆盖：

- 同一模型中的不变量。
- 跨模块语义约束。
- 跨模型引用。
- 需求与模型追踪。
- 模型转换后的语义保持。

具体验证规则由 MLT-07 定义，本规范测试其实现结果。

### 6.7 模型层次覆盖

按 MLT-BASE-02 §4 区分五层，测试应记录各层及层间关系的覆盖情况。

| 层次 | 测试重点 | 关联测试 |
|---|---|---|
| L1 Requirement Model | 需求来源、验收标准与细化关系 | §5、§6.6 |
| L2 Domain Model | 领域元素、关系、规则与需求追踪 | §6.2、§6.3、§6.6 |
| L3 Software Model | 组件与接口对领域语义的保留 | §6.6、§10.5 |
| L4 Implementation Model | 技术映射、约束与转换可复现性 | §7、§10 |
| L5 Project Instance | 工程产物与模型来源的关联 | MLT-15-04 §11 |

每层应包含有效样例和违反约束的样例。跨层细化测试须验证来源关系，未实现层次应在报告中标记为未执行。

## 7. Schema Engine 测试

### 7.1 Schema Parser

测试：

- 合法 Schema 解析。
- 非法 Schema 拒绝。
- 必需字段缺失。
- 未知字段处理。
- 数据类型错误。
- Namespace 解析。
- Version 解析。
- Extension 解析。

### 7.2 Schema Registry

测试：

- Schema 注册。
- Schema 查询。
- Schema 发布。
- Schema 版本读取。
- Schema 废弃。
- Schema 历史版本访问。
- 重复身份冲突。

### 7.3 Type System

测试基本类型：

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

测试组合类型：

- Array。
- Set。
- Map。
- Object。
- Record。
- Union。
- Optional。
- Reference。

### 7.4 Type Validation

验证：

- 类型匹配。
- 类型不匹配。
- 空值处理。
- 数值范围。
- 字符串长度。
- Pattern。
- Enum。
- 集合约束。
- 组合类型约束。
- 类型继承。
- 类型组合。

### 7.5 Relationship Schema

测试：

- Source Type。
- Target Type。
- Direction。
- Cardinality。
- Relationship Properties。
- Cycle Policy。
- Relationship Constraint。

### 7.6 Constraint Engine

测试约束类型：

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

每类约束都应包含：

- 合法输入。
- 非法输入。
- 边界输入。
- 缺失输入。
- 类型错误。
- 错误定位。

### 7.7 Schema Compatibility

测试：

- 向后兼容。
- 向前兼容。
- 不兼容变更。
- 新增可选字段。
- 删除字段。
- 类型变化。
- 约束收紧。
- 关系类型变化。
- 扩展定义变化。

兼容性结论必须与具体 Schema 版本绑定。

## 8. Model Serialization 测试

### 8.1 序列化对象

测试对象包括：

- Model。
- Model Element。
- Model Relationship。
- Model Metadata。
- Model Reference。
- Model Extension。
- Model Module。
- Model Package。

### 8.2 JSON 表达

首期以 JSON 作为标准模型交换和序列化表达。

测试：

- 标准顶层结构。
- `$schema` 引用。
- Model Metadata。
- Elements。
- Relationships。
- 空集合。
- 可选字段。
- 扩展字段。
- 非法 JSON。

### 8.3 Round-trip Test

验证：

`Deserialize(Serialize(Model)) ≡ Model`

这里的等价表示领域语义等价，不要求对象内部缓存、运行时地址或非持久化临时字段完全一致。

### 8.4 Canonical Serialization

测试：

- 元素稳定排序。
- 关系稳定排序。
- 属性规范化。
- 日期和时间表达。
- 数值表达。
- Unicode。
- 空值处理。
- JSON Pointer 定位。
- 规范化输出一致性。

### 8.5 Deterministic Serialization

对于同一模型版本和相同序列化配置，规范化输出应保持一致。

不得依赖不稳定的集合遍历顺序。

### 8.6 Serialization Failure

测试：

- 非法类型。
- 未知引用。
- 缺失身份。
- 无效 Schema。
- 无法解析的扩展。
- 数据截断。
- 不支持的版本。

失败时不得静默丢失模型语义。

## 9. Model Version 与 Baseline 测试

### 9.1 Revision

验证：

- Revision 创建。
- Revision 递增。
- Revision 历史。
- Revision 比较。
- 并发修改。
- Revision 恢复。

### 9.2 Version

验证：

- 正式版本创建。
- Version 发布。
- Version 不可变。
- Version 引用。
- 版本兼容性检查。
- 正式版本历史读取。

### 9.3 Baseline

验证：

- Baseline 创建。
- Baseline 内容固定。
- Baseline 不可变。
- Baseline 比较。
- Baseline 恢复。
- Baseline 追踪关系。

### 9.4 Change Set

测试：

- 元素新增。
- 元素修改。
- 元素删除。
- 关系变化。
- 属性变化。
- Schema 变化。
- 冲突检测。
- 合并。
- 合并失败。

### 9.5 并发控制

必须测试：

- 同一版本并发更新。
- 不同版本并发更新。
- 乐观锁冲突。
- 重复提交。
- 过期版本提交。
- 并发基线创建。

并发冲突不能通过静默覆盖解决。

### 9.6 历史恢复

恢复历史版本应产生新的 Revision 或正式恢复记录。

不得删除或覆盖原有历史。

## 10. Mapping 与 Transformation 测试

### 10.1 Mapping Definition

测试：

- Mapping Identity。
- Mapping Version。
- Source Schema。
- Target Schema。
- Rule Definition。
- Selector。
- Mapping Condition。
- Mapping Priority。

### 10.2 Transformation Rule

测试：

- Element Mapping。
- Relationship Mapping。
- Property Mapping。
- Type Conversion。
- Rename。
- Split。
- Merge。
- Refinement。
- Projection。
- Derivation。

### 10.3 Mapping Cardinality

验证：

- One-to-One。
- One-to-Many。
- Many-to-One。
- Many-to-Many。

### 10.4 Transformation Result

验证：

- 目标模型结构。
- 目标 Schema 合法性。
- 目标关系完整性。
- 目标元素身份。
- 追踪关系。
- 转换错误定位。

### 10.5 Semantic Preservation

测试信息损失分类：

- No Loss。
- Representational Loss。
- Structural Loss。
- Semantic Loss。
- Constraint Loss。
- Traceability Loss。

任何信息损失都必须能够识别和记录。

### 10.6 Transformation Determinism

相同源模型、Mapping 版本和目标 Schema 版本，应产生语义一致的结果。

### 10.7 Transformation Failure

测试：

- 输入不兼容。
- 规则冲突。
- 循环引用。
- 目标类型缺失。
- 属性转换失败。
- 目标约束失败。
- 执行中断。
- 部分结果处理。

默认不得修改源模型。

## 11. Validation Engine 测试

### 11.1 验证规则注册

测试：

- Rule ID。
- Rule Version。
- Rule Set。
- Rule Scope。
- Rule Severity。
- Rule Activation。
- Rule Deprecation。

### 11.2 验证执行

测试：

- 单规则执行。
- 多规则执行。
- 规则优先级。
- 规则依赖。
- 规则冲突。
- 规则执行失败。
- 执行取消。
- 执行超时。

### 11.3 Validation Result

测试结果状态：

- Passed。
- Failed。
- Warning。
- Skipped。
- Error。
- Inconclusive。

### 11.4 Issue 定位

测试：

- Model ID。
- Element ID。
- Relationship ID。
- JSON Pointer。
- Rule ID。
- Severity。
- Evidence。

### 11.5 Quality Gate

测试：

- Passed。
- Passed With Exceptions。
- Blocked。
- Not Evaluated。

### 11.6 结果失效

模型、Schema 或规则版本变化后，旧验证结果不得错误地标记为当前版本的有效结果。

历史验证报告仍必须可查询。

## 12. Repository 与 Persistence 测试

### 12.1 Repository Contract

Repository 应测试：

- Save。
- Find。
- Update。
- Delete（适用时）。
- Query。
- Pagination。
- Version Retrieval。
- Transactional Behavior。

### 12.2 Repository Contract Test

不同存储实现应遵循相同领域契约。

同一套 Repository Contract Test 应能够用于验证不同存储 Adapter。

### 12.3 数据一致性

验证：

- 唯一约束。
- 外键和引用完整性。
- 事务原子性。
- 并发写入。
- 数据恢复。
- 历史版本保留。

### 12.4 Transaction

测试：

- 正常提交。
- 事务回滚。
- 中途异常。
- 嵌套或组合事务（如实现支持）。
- 并发事务。
- 事务超时。

### 12.5 Outbox

如使用 Transactional Outbox，应测试：

- 领域操作与事件记录原子性。
- 重复投递。
- 消费失败。
- 消费者幂等。
- 事件顺序约束。
- 失败重试。

### 12.6 Pagination

测试：

- 空结果。
- 第一页。
- 最后一页。
- 越界页码。
- 排序稳定性。
- 并发数据变化。
- 游标失效。

### 12.7 Storage Adapter

SQLite 和 PostgreSQL 等不同实现应分别进行集成测试。

不能只因为它们实现相同接口就认为行为完全一致。

## 13. 数据迁移与兼容性测试

### 13.1 Migration Test

验证：

- 新建数据库。
- 连续版本升级。
- 数据迁移。
- 迁移失败。
- 迁移回滚（适用时）。
- 历史数据完整性。
- 重复执行保护。

### 13.2 Schema Migration

测试：

- 新 Schema 版本。
- 旧模型读取。
- 模型迁移。
- 迁移后验证。
- 迁移失败恢复。
- 迁移追踪。

### 13.3 Platform Upgrade

测试平台升级时：

- 核心资产可读取。
- 历史模型可解析。
- 历史基线可访问。
- Prototype 引用可解析。
- 依赖版本可识别。
- 不兼容资产能够明确报告。

### 13.4 Migration Safety

数据迁移不得静默删除或改变重要领域语义。

无法安全自动迁移时，应要求人工处理。

## 14. 属性测试与模糊测试

### 14.1 Property-Based Testing

适用于：

- Schema Type Validation。
- Serialization。
- Model Relationship。
- Version Comparison。
- Mapping。
- Normalization。
- Identity Generation。

### 14.2 属性定义

属性测试应声明通用不变量。

例如：

- 序列化和反序列化保持语义。
- 规范化具有幂等性。
- 合法引用始终能够解析。
- 不合法类型始终被拒绝。
- 历史基线内容不可变化。

### 14.3 Fuzz Testing

重点覆盖：

- JSON Parser。
- Schema Parser。
- Manifest Parser。
- Model Import。
- Mapping Expression。
- Reference Resolver。

### 14.4 安全要求

模糊测试必须限制资源消耗，避免测试输入导致无限循环或不可控内存分配。

### 14.5 Failure Corpus

重要失败输入应保存为回归测试样本。

## 15. 测试数据与参考模型

### 15.1 Golden Model

建立标准模型测试集，覆盖：

- 最小合法模型。
- 完整领域模型。
- 多模块模型。
- 多层关系模型。
- 复杂约束模型。
- 历史版本模型。
- 非法模型。
- 边界模型。

### 15.2 Golden Schema

建立标准 Schema 集：

- 基础类型。
- 复合类型。
- 关系类型。
- 复杂约束。
- 扩展定义。
- 兼容性变化。

### 15.3 Golden Mapping

建立标准转换样本：

- 简单映射。
- 多对多映射。
- 结构转换。
- 语义损失。
- 目标约束失败。
- 循环依赖。

### 15.4 Golden Result

参考结果必须固定版本。

更新参考结果时必须说明原因，不能为了让测试通过而随意覆盖。

### 15.5 Fixture Governance

测试样本应具备来源、版本、用途和适用范围。

## 16. 缺陷与回归策略

### 16.1 缺陷分类

核心领域缺陷可以按以下类型分类：

- Domain Invariant Defect。
- Schema Validation Defect。
- Serialization Defect。
- Identity Defect。
- Versioning Defect。
- Relationship Integrity Defect。
- Mapping Defect。
- Persistence Defect。
- Transaction Defect。
- Migration Defect。
- Compatibility Defect。

### 16.2 回归要求

每个已确认缺陷应尽可能增加回归测试。

### 16.3 核心回归集

建议建立：

- Domain Regression Suite。
- Schema Regression Suite。
- Serialization Regression Suite。
- Versioning Regression Suite。
- Mapping Regression Suite。
- Persistence Regression Suite。
- Migration Regression Suite。

### 16.4 回归执行范围

根据变更影响执行：

- 局部回归。
- 模块回归。
- 跨模块回归。
- 完整核心回归。

影响范围无法可靠确定时，应扩大测试范围。

## 17. 测试质量门禁

### 17.1 Domain Gate

必须满足：

- 核心领域单元测试通过。
- 领域不变量测试通过。
- 关键业务规则测试通过。
- 不存在未处理的 Critical 缺陷。

### 17.2 Schema Gate

必须满足：

- Schema Parser 测试通过。
- 类型系统测试通过。
- 核心约束测试通过。
- Schema Compatibility 测试通过。

### 17.3 Model Gate

必须满足：

- 模型身份测试通过。
- 关系完整性测试通过。
- 序列化回归通过。
- 版本和基线测试通过。

### 17.4 Transformation Gate

必须满足：

- Mapping Contract 测试通过。
- 转换结果验证通过。
- 语义损失得到明确记录。
- 追踪关系完整。

### 17.5 Persistence Gate

必须满足：

- Repository Contract 测试通过。
- 事务测试通过。
- 并发控制测试通过。
- 数据迁移测试通过。

### 17.6 Gate 结果

沿用 MLT-15-01 的统一结果：

- Passed。
- Passed With Exceptions。
- Blocked。
- Not Evaluated。

## 18. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Domain Entity Test | 核心领域实体具有测试 |
| AC-02 | Value Object Test | 值对象具有合法性和不可变性测试 |
| AC-03 | Aggregate Test | 聚合不变量受到验证 |
| AC-04 | Domain Event Test | 领域事件行为正确 |
| AC-05 | Requirement Test | 需求对象和基线受到测试 |
| AC-06 | Model Test | Model、Element、Relationship 受到测试 |
| AC-07 | Schema Parser Test | Schema 解析受到测试 |
| AC-08 | Type System Test | 基础类型和组合类型受到测试 |
| AC-09 | Constraint Test | Schema 约束受到测试 |
| AC-10 | Serialization Test | 序列化和反序列化语义一致 |
| AC-11 | Canonicalization Test | 规范化输出具有确定性 |
| AC-12 | Versioning Test | Revision、Version、Baseline 行为正确 |
| AC-13 | Concurrency Test | 并发修改和冲突检测正确 |
| AC-14 | Mapping Test | 映射规则受到完整测试 |
| AC-15 | Transformation Test | 模型转换结果正确 |
| AC-16 | Semantic Loss Test | 信息损失能够识别 |
| AC-17 | Validation Engine Test | 验证规则执行正确 |
| AC-18 | Repository Test | 存储适配器符合领域契约 |
| AC-19 | Transaction Test | 事务一致性得到验证 |
| AC-20 | Migration Test | 数据迁移和历史兼容性得到验证 |
| AC-21 | Property Test | 核心逻辑支持属性测试 |
| AC-22 | Fuzz Test | 关键解析入口支持模糊测试 |
| AC-23 | Golden Dataset | 建立标准模型和 Schema 测试集 |
| AC-24 | Regression Suite | 建立核心领域回归测试集 |
| AC-25 | Quality Gate | 核心领域质量门禁可以自动执行 |

## 19. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-15-02-D01 | 核心领域采用分层测试策略。 |
| MLT-15-02-D02 | Domain Unit Test 不依赖真实外部基础设施。 |
| MLT-15-02-D03 | 领域不变量必须具有自动化测试。 |
| MLT-15-02-D04 | Schema Parser、Type System 和 Constraint Engine 分别测试。 |
| MLT-15-02-D05 | 模型序列化必须具有 Round-trip 测试。 |
| MLT-15-02-D06 | 规范化序列化必须具有确定性。 |
| MLT-15-02-D07 | Model Identity、Revision、Version 和 Baseline 分别测试。 |
| MLT-15-02-D08 | 历史版本和正式基线不得被测试或迁移过程静默覆盖。 |
| MLT-15-02-D09 | Mapping 和 Transformation 必须测试语义保持和信息损失。 |
| MLT-15-02-D10 | Repository Adapter 必须通过统一契约测试。 |
| MLT-15-02-D11 | 事务、并发和迁移必须具有集成测试。 |
| MLT-15-02-D12 | 核心解析入口应支持属性测试和模糊测试。 |
| MLT-15-02-D13 | 标准测试样本应版本化并保持可追踪。 |
| MLT-15-02-D14 | 已确认的核心缺陷应转化为回归测试。 |
| MLT-15-02-D15 | 核心领域测试门禁必须能够自动执行。 |

---

**规范结束**
