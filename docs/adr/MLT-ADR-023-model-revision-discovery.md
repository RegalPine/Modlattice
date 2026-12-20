# MLT-ADR-023：独立 model.revision.create 与模型实例／类型发现语义

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-023 |
| Title | 独立 model.revision.create 与模型实例／类型发现语义 |
| Status | ACCEPTED |
| 关联实施批次 | B05（映射裁决）、B08（三协议接线） |
| 决策负责人 | B05 实施团队 |
| 日期 | B05 完成时 |
| 关联规范 | MLT-BASE-03 §5.1／§6.1／§18.8、MLT-IMPL-04 §9／§14、MLT-IMPL-08 §7.1 |
| 关联 POC | 无（本决策由实施与矩阵评审产生，不依赖预研 PoC） |

## Context

`MLT-IMPL-08` §7.1 把两项能力标为「与 BASE-03 映射待裁决」，F6 因此在
`modlattice/docs/decisions/capability-mapping.md` 登记为实施专用能力并按 RISK-LEDGER R-3
明确「不映射、不扩表」（RISK-LEDGER §四 R-3 行）。悬而未决的具体问题有三个：

1. `model.revision.create` 在既有模型上追加一条 `ModelRevision`。矩阵 CAP-MOD-10 是
   「模型版本管理」，而 `ModelVersion` 必须引用确定的 `SourceRevisionId`（MLT-IMPL-04 §9）；
   `ModelRevision` 创建即不可变（§8）。两者在 IMPL-04 §14 被要求分离。
2. `model.discover` 名字本身二义：既可能被读成「按类型/标签检索模型资产实例」，也可能
   被读成「列出已注册的 `ModelType`」。F6/F7 的实现只走前者（`ModelRepository` 分页）。
3. 三项外部投影（REST/CLI/MCP）在矩阵里用的是人读名（`GET /models`、`model search`、
   `search_models`），而运行时 Executor 只认点分 `CapabilityId` + 具体契约版本。若没有
   显式映射表，「Tool 名恰好像运行时 ID」会变成一条无人负责的隐性约定。

## Decision Drivers

- 语义诚实性：映射不能把一个能力同时说成两件事，也不能靠参数掩盖权限面差异。
- 契约不可变：已登记的 `(id, version)` 定义不得就地改字段（MLT-IMPL-05 §4.2 末段）。
- 历史可追：F6/F7 证据记录的是当时的实施专用状态，不得为「看起来更正式」回放历史。
- 可核对性：矩阵每一行必须能落到一个真实可调用入口，或显式标注为尚未接线。
- 依赖规模：不引入新依赖，裁决只改能力目录与映射文档。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 归并 | 把 `model.revision.create` 并入 CAP-MOD-10（版本管理） | 矩阵不扩容 | 宣称「修订=版本发布」，直接违反 IMPL-04 §14 的分离要求 |
| B 扩表 | 新增 CAP-MOD-13 专门承载修订创建 | 身份清晰，与既有 12 项无冲突 | 矩阵需要一次正式变更与台账同步 |
| C 参数化 | 给 `model.discover` 加 `include_types`／`mode` 参数承担类型发现 | 只有一条能力入口，看似省事 | 两个权限面被同一权限串覆盖，返回形状靠约定区分，无法用契约断言 |
| D 拆分 | 资产搜索保留 `model.discover`，类型发现新建 `schema.types.discover` | 权限、分类、返回形状各自可被测试锁定 | 能力数量 +1，需登记 CAP-SCH-05 映射 |
| E 沿用旧表 | 继续把三项留在 `ImplementationOnly`，等下一次评审 | 零改动 | R-3 永远 OPEN，对外契约无法核对 |

## Decision

**B + D，并保持运行时定义的来路字段不变。**

1. `model.revision.create` 是独立能力，正式映射为新增的 **CAP-MOD-13（创建模型修订）**；
   它与 CAP-MOD-10（版本发布）不得互相代称，也不得把版本发布当作修订创建的别名或子步骤。
2. `model.discover` 限定为**模型实例搜索**，映射到已有 **CAP-MOD-03**；其契约与实现中
   一切「列出已注册类型」的职责逐字移除。
3. 类型发现是独立能力 `schema.types.discover`，映射到已有 **CAP-SCH-05**，命名空间归
   `schema`、分类归 `Schema`、权限 `schema:types-discover`，与 CAP-MOD-03 的权限
   `model:discover`、顶层键（`items`/`total` vs `type_definitions`/`total`/`type_system`）
   和条目字段集互不包含。
4. 矩阵与运行时 ID 的对应关系显式登记（BASE-03 §5.1／§6.1），并新增治理规则 §18.8：
   Capability ID、REST 路径、CLI 命令名、MCP Tool 名、运行时点分 ID 属**独立命名空间**，
   映射必须写出来；契约版本不接受 `latest`，未登记的 `(id, version)` 直接拒绝。
5. 已登记的 `CapabilityDefinition.provenance` 保持 `ImplementationOnly`：正式映射落在矩阵
   与 `capability-mapping.md` §6，不就地改写既有定义体（理由见 Consequences）。

## Rationale

- 选 B 而非 A：CAP-MOD-10 的既有语义（版本发布需引用确定 `SourceRevisionId`）已经占用
  了「版本」这个词。归并等于用矩阵行号去否认领域模型的分离结论，代价是把一个已知缺陷
  写进基线。扩表是一次可回滚的目录变更（13 号未被占用，已核对 BASE-03 §5 全部 12 行）。
- 选 D 而非 C：C 的省事是假象。`include_types` 让同一次调用可能需要两种权限，实际实现
  只有两条路——要么放宽资产搜索的权限面，要么在参数为真时偷偷做越权检查；两者都不可核对。
  拆分后「不混用」成为可断言的硬事实（字段集互斥 + 权限串不同 + 数据源不同）。
- 保持 `ImplementationOnly`（Decision 5）：契约不可变原则下，改来路等于改已登记定义；
  同时 F7 证据记录的是当时状态。把「正式」落在矩阵，比把标签改成 `Formal` 更接近事实——
  因为对外可核对的是矩阵编号与运行时 ID 的对应关系，不是内部字段。
- 回应 Decision Drivers 的「可核对性」：§5.1／§6.1 每行都带契约版本与登记处，且矩阵
  状态最多读到 Implemented，明确 REST/CLI/MCP 业务接线属 B08。

## Consequences

- BASE-03 需要一次正式变更：§5 新增 CAP-MOD-13 行与两条能力约束，新增 §5.1／§6.1
  映射小节、§18.8 治理规则与设计决策 D13～D15；§17 状态说明补上「运行时入口已
  Implemented 但不升 Tested/Released」的边界。
- `capability-mapping.md` §1／§2 转为历史处置，新增 §6 记录现行裁决与 R-3 核对清单。
- 运行时侧：`examples/taskflow` 新增第 11 项能力 `schema.types.discover`（契约版本 1.0.0），
  `model.discover` 只做资产分页搜索；`MLT-IMPL-08` §7.1 的两处「待裁决」标注回写为结论。
- 三协议投影（REST `GET /model-types`、CLI `schema types`、MCP `list_model_types`）在 B08
  接线前不得宣称已实现；当前 REST 模型端点仍返回 `503`。
- **可逆性**：半可逆。矩阵行号与能力 ID 一经对外引用即成契约；回滚需要同时撤销
  CAP-MOD-13 行、§5.1／§6.1 映射与 `schema.types.discover` 登记，并把 §7.1 标注改回待裁决。
  运行时定义体未被改写，因此不涉及资产格式与已落盘摘要的迁移。

## Risks

- **R-3**：本 ADR 关闭「正式映射」子项；三协议投影的真实接线仍留在 B08，RISK-LEDGER 中
  R-3 的关闭条件以 `capability-mapping.md` §6.3 清单逐项核对为准，不因建档即关闭。
- 残余风险 1：`provenance` 仍为 `ImplementationOnly`，工具若只读该字段会看不到正式映射。
  处置：矩阵 §5.1／§6.1 是唯一权威，且在 `examples/taskflow/src/capabilities/mod.rs`
  模块文档写明这一取舍，避免后续实现者「顺手」改成 `Formal` 造成原地篡改。
- 残余风险 2：两个 discover 的形状互斥靠测试锁定，未来给任一侧加字段可能重新趋同。
  处置：互斥断言写在 `type_discovery_vs_model_discovery.rs`，加字段会直接失败而不是静默通过。

## Validation Evidence

- `modlattice/docs/implementation/B05-evidence.md`：B05 出口证据（命令、测试计数、门禁结果）。
- `modlattice/examples/taskflow/tests/type_discovery_vs_model_discovery.rs`：7 项断言覆盖
  Decision 2／3／4——权限与分类分离、顶层键与条目字段集互斥、类型字典携带钉定 Schema
  与引擎戳、层级过滤为精确词表、字典与资产数量解耦、未登记类型不伪装成空页。
- `modlattice/examples/taskflow/src/capabilities/mod.rs`：11 项能力登记表与两个 discover 的
  契约（`items` vs `type_definitions`/`type_system`），断言 `catalogue().len() == 11`。
- `modlattice/examples/taskflow/src/application/services.rs`：`discover_models`（资产分页）
  与 `discover_model_types`（类型字典）两条互不重叠的查询路径。
- `modlattice/crates/modlattice-model/src/model_type/registry.rs`：`list_all` 与
  `list_by_layer` 的区分（字典不是层级过滤的别名）。
- `modlattice/crates/modlattice-runtime/src/capability/model.rs`：`model.validate.semantic`
  走新版本 1.1.0 而非原地改 1.0.0，实证 Decision 5 的契约不可变取舍。
- `docs/specs/16-BASE-规范基线治理/`（MLT-BASE-03 §5.1／§6.1／§18.8／§19 D13～D15）。
- commit_id：待提交后回填（B05 证据与被测代码分两次入库，`@` 后取被测代码 commit）。

## Related Documents

MLT-BASE-03 §5／§6／§17／§18／§19；MLT-IMPL-08 §7.1；MLT-IMPL-04 §8／§9／§14；
MLT-IMPL-05 §4.2／§6.2；MLT-ARCH-004 §5（类型语义归属，见 MLT-ADR-024）；
MLT-ADR-018（类型系统 interim 口径，其「正式统一」子项由 ADR-024 承接）；
`modlattice/docs/decisions/capability-mapping.md` §1／§2／§6；RISK-LEDGER R-3。

## Supersedes / Superseded By

- Supersedes: 无。`capability-mapping.md` §1／§2 的阶段 1 处置保留为历史记录，不改写。
- Superseded By: 无。
