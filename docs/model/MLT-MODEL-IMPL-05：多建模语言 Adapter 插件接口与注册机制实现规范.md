# MLT-MODEL-IMPL-05：多建模语言 Adapter 插件接口与注册机制实现规范

- **文档编号**：MLT-MODEL-IMPL-05
- **文档名称**：多建模语言 Adapter 插件接口与注册机制实现规范
- **所属项目**：Modlattice
- **所属系列**：MLT-MODEL-IMPL
- **版本**：1.0
- **状态**：待实施
- **前置规范**：MLT-MODEL-01～08、MLT-MODEL-POC-01～19、MLT-MODEL-IMPL-01～04

---

## 1. 建设目标

### 1.1 核心目标

建立统一、可扩展、可验证的多建模语言 Adapter 接入体系。

首期支持：

- UML；
- BPMN；
- C4。

后续扩展：

- SysML；
- ArchiMate；
- ER Model；
- DSL；
- 其他领域建模语言。

### 1.2 设计原则

1. Adapter 独立：每种语言拥有独立实现。
2. 契约统一：所有 Adapter 遵循统一接口。
3. 原生语义优先：原生语义不得被强制抹平。
4. 版本明确：语言、元模型、Adapter 和规则版本分别管理。
5. 能力声明：Adapter 必须声明支持范围。
6. 可诊断：解析和转换失败必须提供结构化诊断。
7. 可追溯：投影结果必须能够追溯原生元素。
8. 可测试：Adapter 必须提供独立测试和 Golden Fixture。
9. 可隔离：不可信输入和外部插件不得获得不受控执行权限。

### 1.3 非目标

本规范不负责：

- 具体语言元模型完整定义；
- UML、BPMN、C4 的全部解析实现；
- 跨语言语义映射；
- FSIR；
- 形式化证明后端；
- 插件市场和远程插件分发。

---

## 2. Adapter 体系总体架构

### 2.1 分层结构

```text
                 Application Layer
                        |
                        v
                 Adapter Registry
                        |
                        v
                  Adapter Resolver
                        |
                        v
                 Language Adapter
                        |
          +-------------+-------------+
          |             |             |
          v             v             v
        Parser      Projector     Validator
          |             |             |
          v             v             v
     Native Model  Canonical      Diagnostics
                   Projection
          |
          v
     Native Serializer
          |
          v
     Native Content
```

### 2.2 核心组件

| 组件 | 职责 |
|---|---|
| Adapter Descriptor | 声明语言和能力 |
| Adapter Registry | 注册和管理 Adapter |
| Adapter Resolver | 根据语言和版本选择实现 |
| LanguageAdapter | 统一适配接口 |
| Parser | 原生内容解析 |
| Serializer | 原生内容序列化 |
| Projector | 规范化投影 |
| Validator | 原生模型验证 |
| Diagnostic Engine | 解析和语义诊断 |
| Compatibility Resolver | 版本兼容判断 |
| Adapter Test Harness | Adapter 自动化测试 |

### 2.3 核心流程

```text
Native Input
    |
    v
Language Detection
    |
    v
Adapter Resolution
    |
    v
Version Compatibility Check
    |
    v
Parse
    |
    v
Native Model
    |
    +---- Native Validation
    |
    v
Canonical Projection
    |
    v
Projection Validation
    |
    v
Model Repository
```

解析失败不得自动跳过并生成看似完整的模型投影。

---

## 3. Adapter Descriptor

### 3.1 定义

Adapter Descriptor 是 Adapter 的正式能力声明。

### 3.2 必需字段

| 字段 | 类型 | 说明 |
|---|---|---|
| adapter_id | String | Adapter 唯一标识 |
| adapter_version | Version | Adapter 版本 |
| language_id | String | 建模语言标识 |
| language_versions | Range | 支持的语言版本 |
| metamodel_versions | Range | 支持的元模型版本 |
| input_formats | List | 输入格式 |
| output_formats | List | 输出格式 |
| capabilities | List | 能力集合 |
| supported_features | List | 支持的语言特性 |
| unsupported_features | List | 明确不支持的特性 |
| execution_mode | Enum | 执行模式 |
| status | Enum | Adapter 状态 |

### 3.3 能力类型

建议定义：

- PARSE；
- SERIALIZE；
- PROJECT；
- VALIDATE；
- DIFF；
- IDENTITY_RESOLVE；
- ROUND_TRIP；
- SEMANTIC_EXTRACT。

### 3.4 支持范围

必须明确区分：

- FULL；
- PARTIAL；
- UNSUPPORTED；
- UNKNOWN。

例如，UML Adapter 首期支持 Class Diagram 和 State Machine，不意味着支持 UML 全部图类型。

### 3.5 Descriptor 示例

```json
{
  "adapter_id": "modlattice.uml.xmi",
  "adapter_version": "0.1.0",
  "language_id": "uml",
  "language_versions": ["2.x"],
  "input_formats": ["application/xmi+xml"],
  "capabilities": [
    "PARSE",
    "PROJECT",
    "VALIDATE"
  ],
  "supported_features": [
    "CLASS",
    "ATTRIBUTE",
    "OPERATION",
    "ASSOCIATION",
    "GENERALIZATION",
    "STATE_MACHINE"
  ],
  "unsupported_features": [
    "UNSUPPORTED_PROFILE_SEMANTICS"
  ]
}
```

该示例仅用于展示结构，不代表已经确定所有 UML 版本兼容范围。

---

## 4. LanguageAdapter 接口

### 4.1 核心 Trait

建议定义：

```rust
pub trait LanguageAdapter: Send + Sync {
    fn descriptor(&self) -> &AdapterDescriptor;

    fn detect(
        &self,
        input: &InputDescriptor,
    ) -> DetectionResult;

    fn parse(
        &self,
        input: &AdapterInput,
        context: &AdapterContext,
    ) -> Result<NativeModelHandle, AdapterError>;

    fn validate(
        &self,
        model: &NativeModelHandle,
        context: &AdapterContext,
    ) -> Result<LanguageValidationReport, AdapterError>;

    fn project(
        &self,
        model: &NativeModelHandle,
        context: &AdapterContext,
    ) -> Result<CanonicalProjection, AdapterError>;

    fn serialize(
        &self,
        model: &NativeModelHandle,
        context: &AdapterContext,
    ) -> Result<SerializedContent, AdapterError>;
}
```

### 4.2 接口约束

1. 不得通过全局可变状态共享模型数据。
2. 不得直接访问 Repository 数据库。
3. 不得直接创建正式 ModelAsset。
4. 不得绕过身份映射机制。
5. 不得静默丢弃未知原生元素。
6. 不得将解析成功等同于语义验证成功。
7. 不得将 Projection 生成成功等同于原生模型完整保真。

### 4.3 强类型 Native Model

首期建议采用强类型枚举或类型安全载荷。

```rust
pub enum BuiltinNativeModel {
    Uml(uml::UmlModel),
    Bpmn(bpmn::BpmnModel),
    C4(c4::C4Model),
}
```

对外部插件应使用稳定的类型注册和载荷接口，避免将所有原生对象退化成无约束 JSON。

具体采用 Rust Trait Object、注册类型加序列化载荷，还是进程间协议，应在插件隔离 PoC 中决定。

---

## 5. Parser Contract

### 5.1 输入对象

AdapterInput 应包含：

- ContentReference；
- MediaType；
- Encoding；
- Language Hint；
- Language Version Hint；
- Source Identifier；
- Parsing Options；
- Resource Budget。

### 5.2 解析结果

ParseResult 至少应包含：

- NativeModel；
- ParseDiagnostics；
- DetectedLanguage；
- DetectedVersion；
- AdapterVersion；
- Source Content Hash；
- Parse Completeness；
- Unsupported Features。

### 5.3 解析状态

建议：

- PARSED；
- PARTIALLY_PARSED；
- REJECTED；
- FAILED；
- UNSUPPORTED_VERSION；
- RESOURCE_LIMIT_EXCEEDED。

### 5.4 部分解析

允许部分解析，但必须：

1. 明确未解析的内容；
2. 保留原始输入；
3. 记录失败位置；
4. 标记不完整状态；
5. 禁止将不完整投影当作完整模型；
6. 对下游验证和生成设置阻断规则。

### 5.5 输入安全

- 限制输入大小；
- 限制解析时间；
- 限制嵌套深度；
- 防止 XML 外部实体攻击；
- 防止路径穿越；
- 防止资源耗尽；
- 禁止解析阶段执行外部命令。

---

## 6. Serializer Contract

### 6.1 职责

Serializer 将 NativeModel 转换回原生语言格式。

必须区分：

- 原始内容保留；
- 无修改内容的原样输出；
- 修改后模型重新序列化；
- 仅支持部分语义的输出。

### 6.2 Round-trip Fidelity

分为：

| 等级 | 说明 |
|---|---|
| BYTE_EXACT | 字节级一致 |
| SYNTACTIC | 语法结构保持 |
| STRUCTURAL | 原生结构保持 |
| SEMANTIC | 语义保持 |
| VISUAL | 视觉布局保持 |

不能因为 XML 可以重新生成就宣称 BYTE_EXACT。

### 6.3 序列化约束

1. 未修改原生内容优先保留原始字节。
2. 修改后序列化必须记录变更。
3. 未知扩展必须保留或明确报告无法保留。
4. 丢失布局信息必须显式报告。
5. 不能把 Projection 反向序列化冒充原生模型的无损恢复。

---

## 7. Canonical Projector Contract

### 7.1 职责

Projector 将原生模型中可识别的语义投影到 Canonical Model。

### 7.2 输出对象

CanonicalProjection 必须记录：

- ModelId；
- Source Revision；
- Source Content Hash；
- Adapter ID；
- Adapter Version；
- Projection Rule Version；
- Projection Elements；
- Projection Relationships；
- Semantic Coverage；
- Diagnostics。

### 7.3 投影规则

每条投影规则应定义：

- Rule ID；
- Rule Version；
- Native Source Type；
- Canonical Target Type；
- Mapping Logic；
- Preconditions；
- Postconditions；
- Coverage；
- Unsupported Cases。

### 7.4 多对一和一对多

允许：

- 一个 Native Element 对应多个 Projection Element；
- 多个 Native Element 对应一个 Projection Element。

但必须保留 Source Mapping 和语义解释。

### 7.5 投影质量

投影质量必须明确标记：

- EXACT；
- LOSSLESS；
- PARTIAL；
- ABSTRACTED；
- UNSUPPORTED；
- UNKNOWN。

投影结果不得默认标记为 EXACT。

---

## 8. Adapter Registry

### 8.1 定义

Adapter Registry 负责统一注册、发现、解析和管理语言 Adapter。

### 8.2 核心接口

```rust
pub trait AdapterRegistry: Send + Sync {
    fn register(
        &self,
        adapter: AdapterRegistration,
    ) -> Result<RegistrationId, RegistryError>;

    fn unregister(
        &self,
        adapter_id: &AdapterId,
    ) -> Result<(), RegistryError>;

    fn discover(
        &self,
        query: AdapterQuery,
    ) -> Result<Vec<AdapterDescriptor>, RegistryError>;

    fn resolve(
        &self,
        request: AdapterResolveRequest,
    ) -> Result<ResolvedAdapter, RegistryError>;
}
```

### 8.3 注册信息

AdapterRegistration 包含：

- Adapter Descriptor；
- Adapter Implementation；
- Package Metadata；
- Dependency Metadata；
- Signature Metadata；
- Registration Source；
- Trust Level。

### 8.4 注册约束

- Adapter ID 唯一；
- Adapter Version 明确；
- 语言版本范围明确；
- 依赖版本明确；
- 能力声明可验证；
- 注册和注销必须留痕；
- 同一 Adapter 不允许出现不受控的版本冲突。

### 8.5 注册状态

- DISCOVERED；
- VALIDATING；
- REGISTERED；
- DISABLED；
- REJECTED；
- DEPRECATED。

---

## 9. Adapter Resolver

### 9.1 职责

根据输入模型特征，选择合适的 Adapter。

### 9.2 选择依据

1. LanguageId；
2. Language Version；
3. Metamodel Version；
4. Input Format；
5. Required Capability；
6. Adapter Version；
7. Compatibility；
8. Trust Level。

### 9.3 解析策略

优先选择：

- 明确支持输入版本；
- 能力覆盖满足需求；
- 兼容性已验证；
- 当前处于 REGISTERED 状态；
- 信任级别满足安全要求。

### 9.4 多个候选

当多个 Adapter 均满足要求时：

- 使用显式优先级；
- 记录选择原因；
- 支持用户指定；
- 对结果差异执行兼容性检查。

不得随机选择 Adapter。

### 9.5 无匹配 Adapter

返回：

- UNSUPPORTED_LANGUAGE；
- UNSUPPORTED_VERSION；
- UNSUPPORTED_FORMAT；
- CAPABILITY_NOT_AVAILABLE；
- ADAPTER_CONFLICT。

禁止回退到不兼容 Adapter 并伪装解析成功。

---

## 10. Adapter 生命周期与版本治理

### 10.1 生命周期

```text
DISCOVERED
    |
    v
VALIDATING
    |
    v
REGISTERED
    |
    +----> DISABLED
    |
    +----> DEPRECATED
    |
    +----> REJECTED
```

### 10.2 版本维度

必须分开记录：

- Language Version；
- Metamodel Version；
- Adapter Version；
- Projection Rule Version；
- Serializer Version；
- Parser Version。

### 10.3 升级策略

Adapter 升级不得自动覆盖历史 Revision 的解析证据。

升级后必须：

1. 重新评估兼容性；
2. 运行 Golden Tests；
3. 比较旧、新解析结果；
4. 比较 Semantic Coverage；
5. 评估身份连续性；
6. 记录变更；
7. 视情况创建新 Revision 或 Projection。

### 10.4 兼容性矩阵

建议建立：

| Adapter | Language | Metamodel | Capability | 状态 |
|---|---|---|---|---|
| UML Adapter | UML | 指定版本 | Class/State Machine | 待验证 |
| BPMN Adapter | BPMN | 指定版本 | Process/Flow | 待验证 |
| C4 Adapter | C4 | 指定表达格式 | Context/Container/Component | 待验证 |

具体版本支持范围以实际 PoC 结果为准。

---

## 11. 内置 Adapter 设计

### 11.1 UML Adapter

建议 Package：

`modlattice-language-uml`

首期能力：

- XMI 解析；
- Class；
- Attribute；
- Operation；
- Parameter；
- Association；
- Generalization；
- Enumeration；
- State Machine；
- Transition；
- Guard；
- Event；
- Canonical Projection。

必须保留：

- XMI ID；
- Namespace；
- Profile；
- Stereotype；
- Extension；
- Diagram Information；
- Source Location。

UML 元模型版本和 XMI 交换格式版本必须分别管理。

### 11.2 BPMN Adapter

建议 Package：

`modlattice-language-bpmn`

首期能力：

- BPMN 2.0 XML；
- Definitions；
- Process；
- Participant；
- Lane；
- Task；
- Event；
- Gateway；
- SequenceFlow；
- MessageFlow；
- DataObject；
- ExtensionElements。

必须保留：

- BPMN ID；
- Process Scope；
- Flow Semantics；
- Gateway Type；
- Event Definition；
- Boundary Event Association；
- BPMN DI；
- ExtensionElements。

BPMN DI 与流程执行语义必须分开处理。

### 11.3 C4 Adapter

建议 Package：

`modlattice-language-c4`

首期能力：

- System Context；
- Container；
- Component；
- Code；
- Person；
- Software System；
- Relationship；
- View；
- Boundary。

输入格式首期优先评估 Structurizr DSL。

必须保留：

- 元素身份；
- 关系方向；
- 层级；
- Workspace；
- View；
- Layout；
- Tags；
- Styles；
- DSL 扩展信息。

C4 结构投影不能取代原生架构关系语义。

---

## 12. 插件执行隔离

### 12.1 内置 Adapter

首期内置 Adapter 可以通过同进程 Rust Crate 实现。

但必须限制：

- 文件访问范围；
- 外部命令调用；
- 网络访问；
- 资源消耗；
- 错误传播；
- 全局状态。

### 12.2 外部 Adapter

外部插件不应默认获得宿主进程的全部权限。

建议未来支持：

- 独立进程；
- IPC；
- WASM Sandbox；
- 权限声明；
- 资源配额；
- 输入输出 Schema；
- 签名校验。

### 12.3 安全原则

- 最小权限；
- 默认拒绝；
- 输入不可信；
- 插件版本锁定；
- 执行记录审计；
- 资源超限终止；
- 插件崩溃不影响宿主核心数据。

首期不要求实现完整插件市场。

---

## 13. 统一诊断模型

### 13.1 AdapterDiagnostic

建议属性：

- DiagnosticId；
- AdapterId；
- Severity；
- ErrorCode；
- Message；
- SourceLocation；
- NativeElementId；
- RelatedElements；
- RecoveryHint；
- DiagnosticCategory。

### 13.2 Severity

- INFO；
- WARNING；
- ERROR；
- FATAL。

### 13.3 诊断分类

- SYNTAX_ERROR；
- VERSION_MISMATCH；
- UNSUPPORTED_FEATURE；
- UNKNOWN_ELEMENT；
- IDENTITY_CONFLICT；
- REFERENCE_ERROR；
- PROJECTION_ERROR；
- SERIALIZATION_ERROR；
- RESOURCE_LIMIT；
- SECURITY_VIOLATION。

### 13.4 诊断约束

诊断必须可以定位输入内容或原生元素。

WARNING 不得被误报为 ERROR。

不完整解析必须有明确的 Parse Completeness 标记。

---

## 14. 测试规范

### 14.1 Adapter Contract Tests

所有 Adapter 必须通过统一契约测试：

1. Descriptor 合法；
2. 输入格式检测；
3. 解析成功；
4. 无效输入处理；
5. 版本不兼容处理；
6. Native Model 完整性；
7. Projection 可追溯性；
8. 未知扩展处理；
9. 诊断定位；
10. 序列化测试。

### 14.2 Golden Fixtures

每种语言必须维护：

- 最小有效样例；
- 复杂结构样例；
- 扩展元素样例；
- 非法输入样例；
- 未知版本样例；
- 大规模样例；
- 回归样例。

### 14.3 Round-trip Tests

至少验证：

- 原始内容保留；
- 解析后重新序列化；
- 结构变化；
- 语义变化；
- 未知扩展保留；
- Projection 与 Native Model 关联。

### 14.4 Differential Tests

Adapter 升级时必须比较：

- 元素数量；
- 元素身份；
- 关系数量；
- 关系方向；
- 属性变化；
- 语义覆盖；
- 诊断差异。

### 14.5 故障注入

覆盖：

- 解析中断；
- 内存限制；
- 超时；
- 插件崩溃；
- 文件损坏；
- 版本冲突；
- 恶意 XML；
- 未知扩展；
- 身份冲突。

---

## 15. P0/P1/P2 实施优先级

### P0：内置 Adapter 基础契约

- LanguageAdapter Trait；
- AdapterDescriptor；
- Adapter Registry；
- Adapter Resolver；
- Parser Contract；
- Projector Contract；
- Diagnostic Model；
- UML、BPMN、C4 内置注册；
- Adapter Contract Tests。

### P1：高级兼容性

- Serializer；
- Round-trip Fidelity；
- Adapter Version Compatibility；
- Identity Migration；
- Differential Tests；
- Feature Coverage；
- Adapter Lifecycle。

### P2：外部插件生态

- 进程隔离；
- WASM Adapter；
- 插件签名；
- 插件包管理；
- 插件依赖治理；
- 远程插件分发；
- Adapter 市场。

---

## 16. 验收标准

### 16.1 接口验收

- 三种内置语言可以通过统一接口接入；
- Adapter 不依赖彼此；
- Adapter 不直接操作 Repository；
- Adapter Descriptor 能准确表达支持范围。

### 16.2 解析验收

- 支持范围内输入可以解析；
- 不支持内容有明确诊断；
- 部分解析不会冒充完整解析；
- 原生内容可以追溯。

### 16.3 投影验收

- Projection 可追溯原生元素；
- 语义覆盖明确；
- 规则版本明确；
- 未知语义不被静默丢弃。

### 16.4 生命周期验收

- Adapter 注册和注销可审计；
- 版本冲突可识别；
- 兼容性选择可解释；
- 升级不会破坏历史证据。

### 16.5 安全验收

- 不可信输入经过资源限制；
- 外部插件具备隔离方案；
- 插件崩溃不会破坏模型仓库；
- 权限边界有自动化测试。

所有验收结果必须由实际运行记录确认。

---

## 17. ADR 候选

| 编号 | 决策主题 |
|---|---|
| ADR-MODEL-IMPL-025 | 建立统一 LanguageAdapter 契约 |
| ADR-MODEL-IMPL-026 | Adapter Descriptor 显式声明能力 |
| ADR-MODEL-IMPL-027 | Adapter Registry 统一管理 |
| ADR-MODEL-IMPL-028 | Adapter Resolver 根据版本和能力选择实现 |
| ADR-MODEL-IMPL-029 | Native Model 保留语言专属强类型 |
| ADR-MODEL-IMPL-030 | Adapter 解析和投影分离 |
| ADR-MODEL-IMPL-031 | Adapter 版本与语言版本独立管理 |
| ADR-MODEL-IMPL-032 | 外部 Adapter 采用隔离执行策略 |

以上编号为候选 ADR，正式登记前应核对已有 ADR 注册表。

---

## 18. 交付物

1. LanguageAdapter Trait；
2. AdapterDescriptor；
3. Adapter Registry；
4. Adapter Resolver；
5. Parser Contract；
6. Serializer Contract；
7. Projector Contract；
8. Diagnostic Model；
9. Adapter Contract Test Harness；
10. UML Adapter 基础实现；
11. BPMN Adapter 基础实现；
12. C4 Adapter 基础实现；
13. Golden Fixtures；
14. 兼容性测试报告；
15. ADR 记录。

---

## 19. 下一阶段

下一份规范：

**MLT-MODEL-IMPL-06《UML Adapter 原生模型与 XMI 解析引擎实现规范》**

重点确定：

- UML 原生对象体系；
- XMI 解析流程；
- UML 元模型版本管理；
- XMI ID 与内部身份映射；
- Class、Association、State Machine 等核心元素；
- UML Profile、Stereotype 和 Extension 保留；
- UML Canonical Projection；
- XMI 序列化；
- UML Adapter 测试与验收。

之后依次进入 BPMN Adapter、C4 Adapter 和跨语言映射的工程实现。

