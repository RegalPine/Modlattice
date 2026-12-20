# MLT-ADR-024：类型系统完整语义、生成前置与 Ownership 口径统一

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-024 |
| Title | 类型系统完整语义、生成前置与 Ownership 口径统一 |
| Status | ACCEPTED |
| 关联实施批次 | B03（统一能力入口）、B05（类型全集，本记录）、B06（Ownership 三类与生成前置落地） |
| 决策负责人 | B05 实施团队 |
| 日期 | B05 完成时 |
| 关联规范 | MLT-04-03 §5.2／§6、MLT-ARCH-004 §5.2／§5.4／§5.6、MLT-IMPL-05 §5／§7.2、MLT-BASE-04 §10 |
| 关联 POC | 无（POC-02 仅覆盖 interim 十类口径，见 MLT-ADR-018） |

## Context

`MLT-ADR-018` 的 ACCEPTED 只覆盖「执行组件归属 + 类型系统 interim 边界」：P0 只承认
`PrimitiveType` 十类封闭词表，其余形态在 ADR-018 §Decision 3 与 RISK-LEDGER R-4 里登记为
**未覆盖缺口**。实施推进到 B05 时，缺口已经从三个方向变成实际矛盾：

1. `MLT-ARCH-004` §5.2／§5.4／§5.6 与 `MLT-04-03` §5.2／§6 已经规定 Number／Duration／
   Identifier／URI、List／Set／Map、Record／Union／Optional 与 Domain Type 的语义，而
   ADR-018 interim 只承认 `Base`／`Array`／`Named` 三形态可判定；后续实施把其余形态补成
   了 `TypeRef` 的类型形状，但**判定实现有两套**（schema 一份、能力运行时一份），同一声明
   因此可能得到两个结论。
2. `ExtendedType` 八类只是枚举：`model.validate.semantic` 在运行时用粗筛代替判定
   （Duration 只看 `P` 开头、Uri 只看含冒号、Identifier／DomainType 只看文本非空），
   同一份声明在 REST／CLI／MCP 三个入口可能得到不同结论，违反 IMPL-05 §2.4「领域引擎是
   语义权威」。
3. 项目里没有 `TypeRef → JSON Schema` 的投影代码，「结构层能表达类型全集」只是文档主张；
   外部提供的 `jsonSchema` 载体可以携带任意 `$ref`，包括网络与文件取值。
4. R-4 还捆绑了三件事：统一能力入口（B03 已交付）、生成前置检查、Ownership 三类。若不
   写清各自归属，B05 很容易被读成「R-4 已关闭」。

## Decision Drivers

- 单一判定权威：类型语义只能有一份实现，其余层委托或投影，不得各写一套近似规则。
- 向后兼容：已落盘契约的字节与 ADR-017 canonical v1 摘要不得因扩容而漂移。
- 可归因性：判定结论必须能回答「哪个引擎、哪版 Schema、哪条规则判的」（R-13 纪律的延伸）。
- 有界性：递归引用与问题集合必须有上限，超限要报问题而不是无限遍历。
- 交付诚实性：未落地的子项（生成前置执行、Ownership）只能记为归属批次，不能随文档关闭。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 扩容 `PrimitiveType` | 把八类扩展类型并入基础词表 | 只有一套枚举 | 破坏 ADR-018 已 ACCEPTED 的「十类封闭」结论；旧契约线形态与摘要受影响 |
| B 保留十类 + `TypeRef` 带参数变体 | `ExtendedType` 继续作对外标签，判定形态落在 `TypeRef` 13 变体 | 封闭词表不动，语义有结构参数可承载，旧三形态逐字不变 | 两套词表需纪律防止互相包含 |
| C 判定留在 runtime | 能力 Handler 继续自己判形态 | 不改 schema | 三入口口径分叉不可消除，粗筛放行不合法内容 |
| D 判定迁回 schema | `TypeResolver` 成为唯一领域引擎，Handler 只委托 | 一处实现、可单测、可归因 | 能力契约需新版本表达收紧语义 |
| E 用第三方 JSON Schema 库做投影与校验 | 直接生成/校验 2020-12 文档 | 省实现 | 语义权威外移，Set 去重／Identifier 规则／未知字段策略无处表达；且核心链不得引入 Schema 引擎（deps-check） |
| F 自建投影 + 内部 `$ref` 闸门 | `projection.rs` 产 `$defs`／组合关键字，`assert_internal_refs_only` 审查外部载体 | 保住领域语义，又能对外给结构约束 | 需显式记录已知不等价（`uniqueItems` vs canonical 判等） |

## Decision

**选 B、D、F，并把 R-4 的其余子项按批次归属写死。**

### Decision 1 — 十类封闭词表保留

`PrimitiveType` 仍是 ADR-018 的十类封闭集（string／integer／decimal／boolean／date／
datetime／object／array／enum／reference）。`ExtendedType` 八类（number／duration／
identifier／uri／list／set／map／domain-type）作为**对外标签与投影入口**保留，但不再是
判定的替代品。两套词表不得互相包含，这一点由架构门禁与对外投影测试双向锁定。

### Decision 2 — 类型全集的可声明形态

`TypeRef` 的 **13 个变体**是类型全集唯一的可声明形态，本裁决要的是把它们的**判定**
收敛到一处：保留 `Base`／`Array`／`Named` 的线字节逐字不变，其余十形——
`Number{min,max,integer_only}`、`Duration`、`Identifier{rule}`、`Uri{schemes}`、
`List{of,min_items,max_items}`、`Set{of,...}`、`Map{key,value}`、
`Record{fields,unknown_fields}`、`Union{branches,discriminator}`、
`Optional{of,nullable,absent_allowed}`——的结构参数与定义期约束按下表强制。要点：

- `DomainType` 不新增变体，它就是 `Named`，语义是「解析已注册定义**并执行其约束**」。
- `Record` 的字段与未知字段策略（`UnknownFieldPolicy`：`Reject`／`Allow`）都是**必填声明**
  （无 `serde(default)`）：不允许「没写就等于放行」；固定结构的默认口径是 `Reject`。
- `Union` 至少两个分支（单分支在定义阶段拒），且必须至少命中一个明确分支，
  同时报告未命中分支的原因（MLT-04-03 §6.3）。
- `Optional` 区分两轴：`nullable`（允许 null）与 `absent_allowed`（允许缺省），
  二者不得合并成一个开关（§6.4）。
- `Map` 的键类型若在 JSON object 承载下无法表示为字符串（如 `boolean`），**在定义阶段**
  即拒绝，而不是等到实例校验或退化成「把任意对象当 Map」。
- `Number` 的 `min ≤ max` 也是定义期约束：颠倒的边界不会让某个实例失败，而是让
  **任何**实例都失败，这种声明只能作为契约缺陷报，不能当判定结果报。

### Decision 3 — 判定唯一归属 schema，能力契约升版本表达收紧

`TypeResolver` 是类型语义的唯一领域引擎；运行时粗筛全部删除，Capability Handler 只做
委托与结果渲染。因此 `model.validate.semantic` 的契约版本 **1.0.0 → 1.1.0**：

- 名称与结果形状保持 1.0.0（`passed` / `issues[{ruleKey,severity,path,message}]`），
  只新增可追溯字段（`issues[].ruleId`、`issues[].code`、`engine`）与可选输入
  （`typeDeclarations`、`typeDefinitions`）。
- 1.0.0 不保留共存入口：粗筛会放行不合法内容，留一个「宽松版」等于给调用方一条绕过
  领域引擎的路。登记侧改用新版本，符合 IMPL-05 §4.2「改契约就注册新版本」。
- 所有协议必须解析**具体版本**，未登记的 `(id, version)` 直接拒绝（不回落最新、不静默代选）。

### Decision 4 — 集合与文本判定的具体口径

- `List` 有序可重复；`Set` 基于元素的**规范化值**去重，复用 ADR-017 canonical v1 口径，
  不为「看起来更像数学集合」另立等价关系（否则 `1` 与 `1.0` 在两层结论不同）。
- `Map` 按声明的键／值类型逐项验证；键的字符串可表示性是定义期约束。
- `Number` 校验有效数值与声明边界；边界值本身收口为 `NumberBound`（构造与反序列化两道
  拒 NaN／无穷，`Eq`／`Ord`／`PartialOrd`／`Hash` 四者口径互派生，`-0.0` 不产生第二种
  资产身份）；`Duration` 使用完整受支持 ISO-8601 语法（不是前缀猜测）。
- `Uri` 用 `iri-string 0.7` 做 RFC 3986 URI-reference 校验；`Identifier` 按声明的
  `IdentifierRule`（UUID／ULID／业务编码含前缀与长度界）校验，**不以非空文本代替**；
  复用工作区已有 `uuid`，不重造解析器。
- 递归深度默认 64（`DEFAULT_MAX_DEPTH`），问题集合上限默认 1000（`DEFAULT_MAX_ISSUES`），
  超限返回明确规则问题（`rule.schema.type.depth`），不无限遍历引用环。

### Decision 5 — JSON Schema 投影保真与外部引用闸门

`crate::projection` 提供 `TypeRef → JSON Schema 2020-12` 投影：具名类型进 `$defs`，
`Named` 投影为内部片段引用 `#/$defs/<key>`，组合形态用 `anyOf`／`propertyNames`／
`additionalProperties`／`required`，格式用 `format`（`date`／`date-time`／`duration`／
`uuid`／`uri-reference`），不伪造无法保证的正则。**禁止网络与任意文件的外部 `$ref`**：
`assert_internal_refs_only` 同时用于审查投影产物与外部提供的 `jsonSchema` 载体。
投影保留已知的**不等价事实**：JSON Schema `uniqueItems` 按 JSON 值判重，与领域引擎的
canonical 判等在 `1`/`1.0` 上结论不同，因此 `set` 投影附
`x-modlattice-unique-on: canonical-value` 注记，而不是声称两层等价。

判定与证据必须携带版本戳：`ValidationResult.engine` 为 `EngineStamp`（方言、引擎版本、
规则清单 13 条 `rule.schema.*` 及其版本），投影侧另有 `PROJECTION_ENGINE` 与
`PROJECTION_VERSION`，便于回溯「是谁、按哪版规则判的」。

### Decision 6 — 兼容性与 canonical 口径

新增字段一律「可选 + `serde(default)` + 空值跳过」，`Base`／`Array`／`Named` 的线形态
逐字不变，因此已落盘契约的字节与 canonical 摘要不变（金标由
`tests/canonical_serialization.rs` 与 `tests/type_compatibility_corpus.rs` 锁定）。
**若某次改动确实需要改变旧摘要，停止兼容路线并走 `CANONICAL_VERSION` 递增的迁移治理，
不得更新金标掩盖漂移**（ADR-017／R-12 同律）。

### Decision 7 — R-4 其余子项的归属

本记录只裁决类型全集（B05）。其余三项归属固定，不因本文 ACCEPTED 而视为已关闭：

- 统一能力入口：由 B03 交付（场景能力经 Executor，Handler 不返回自造 JSON）。
- 生成前置检查：口径遵循 MLT-BASE-04 §10／MLT-ARCH-009，**执行落地在 B06**。
- Ownership 三类（Generated／UserOwned／Hybrid）：遵循 Workspace 为权威，**实现与磁盘
  断言在 B06**。
- 测试分层：沿用现有质量规范，不新增第五套「通过」定义。

## Rationale

- 排除 A：并入基础词表会推翻一条已 ACCEPTED 且被门禁依赖的结论（十类封闭），收益只是
  少一个枚举，代价是历史决策作废。
- 排除 C：粗筛的问题不是「不够严」，而是**判定者不在语义权威处**，因此无法保证三入口
  一致；修修补补会让每条规则出现两份实现。
- 排除 E：把语义交给通用引擎等于放弃 Set 去重、Identifier 规则、未知字段策略这些领域
  约束，且核心链禁止引入 Schema 引擎（deps-check 明列）。
- Decision 4 把 Set 去重锚在 canonical 值上，是为了让「同一逻辑内容」在摘要、存储与
  校验三层只有一个答案；这是 R-12／R-14 反复付出的教训（多口径 = 身份漂移）。
- Decision 6 的「不更新金标」纪律比兼容性本身更重要：金标一旦可改，回归就失去否决权。

## Consequences

- `modlattice-schema` 成为类型语义唯一实现处，新增依赖 `iri-string 0.7`（工作区级声明，
  仅 schema 使用）；`modlattice-runtime` 侧删除自写形态规则。
- `model.validate.semantic` 契约 1.1.0 要求下游按登记表推导版本：`examples/taskflow`
  的 `CoreHost` 与 `taskflow_scene_e2e` 改为从能力登记表取版本，不再写死 `1.0.0`。
- 对外投影面 `schema.types.discover` 必须携带类型系统词表与引擎戳（MLT-ADR-023 §Decision 3）。
- 类型全集的可测性由三个新测试文件承担（每类类型合法／非法／嵌套／边界，含引用不存在、
  引用环、Set 重复、Map 值错、Optional 两轴混淆、Union 无匹配的定位断言）。
- **可逆性**：难逆。本记录固定的是资产声明形态与 canonical 兼容性口径；若回滚，必须
  同时处理 `TypeRef` 已扩容变体的存量声明、`EngineStamp` 字段以及 1.1.0 契约的下游引用，
  并按 ADR-017 走 `CANONICAL_VERSION` 迁移治理，而不是删除变体。

## Risks

- **R-4**：类型全集子项由本记录关闭；生成前置与 Ownership 的**执行落地**仍属 B06，统一
  能力入口已由 B03 交付。因此 RISK-LEDGER 的 R-4 只在 B06 交付后整体关闭，本 ADR 的
  ACCEPTED 仅覆盖本记录声明的范围。
- **R-13**：引擎戳进入 `ValidationResult` 提高了可归因性，但仍未做跨版本引擎一致性回归，
  该缺口保留在 R-13，不因本记录收敛。
- 残余风险：`iri-string` 与 `uuid` 的判定边界（如非 ASCII 输入走 IRI 还是 URI）由有界规则
  固定，升级依赖时须重跑 `type_compatibility_corpus.rs`；漂移只能走版本迁移。

## Validation Evidence

- `modlattice/docs/implementation/B05-evidence.md`：B05 出口证据（命令、测试计数、门禁、未执行项）。
- `modlattice/crates/modlattice-schema/tests/type_semantics_complete.rs`：Decision 2／3／4 的
  类型全集正负例（含嵌套、边界、引用环、深度上限、Optional 两轴、Union 分支报告，以及
  定义期不变式：基数上下界、业务编码长度、`Number` 边界颠倒）。
- `modlattice/crates/modlattice-schema/tests/type_compatibility_corpus.rs`：Decision 6 的兼容性
  语料（旧线形态、可选字段缺省、摘要不变）。
- `modlattice/crates/modlattice-schema/tests/schema_projection_fidelity.rs`：Decision 5 的投影
  保真与 `$ref` 闸门（含 `uniqueItems` 不等价注记）。
- `modlattice/crates/modlattice-schema/tests/canonical_serialization.rs`：金标绝对值锁定。
- `modlattice/crates/modlattice-schema/src/resolver/type_resolver.rs`、
  `modlattice/crates/modlattice-schema/src/projection.rs`：判定与投影实现落点。
- `modlattice/crates/modlattice-runtime/tests/model_validation_e2e.rs`：委托链与粗筛删除后的
  能力侧回归（12 passed）。
- `modlattice/examples/taskflow/tests/type_discovery_vs_model_discovery.rs`：引擎戳与词表在
  对外发现面的落点。
- commit_id：待提交后回填（与 B05 证据文档分两次入库）。

## Related Documents

MLT-ADR-018（interim 口径，其 DEFERRED 的「类型系统统一」子项由本记录承接裁决）；
MLT-ADR-017（canonical v1 摘要，Decision 4／6 的判等基准）；MLT-ADR-003（引擎抽象）；
MLT-ADR-023（能力入口与映射）；MLT-04-03 §5／§6；MLT-ARCH-004 §5；MLT-IMPL-05 §5／§7.2；
`modlattice/docs/architecture`（能力边界）、RISK-LEDGER R-4／R-12／R-13／R-14。

## Supersedes / Superseded By

- Supersedes: 无编号替代。仅推进 MLT-ADR-018 §Decision 3 标注为「待裁决」的类型系统统一
  子项（ADR-003 的同名 DEFERRED 子项一并落定）；ADR-018 的组件归属结论与十类封闭词表
  保持不变，不被本文替代。
- Superseded By: 无。
