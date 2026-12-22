# 能力映射待评审清单（F6 产出，RISK-LEDGER R-3 处置）

> **状态变更（B05／MLT-ADR-023）**：本文件 §2 的两项待裁决已在 B05 给出结论并回写
> `MLT-BASE-03`（新增 CAP-MOD-13，`model.discover`→CAP-MOD-03，独立
> `schema.types.discover`→CAP-SCH-05）。§1／§2 的原文作为**阶段 1 历史处置**保留（包括
> 当时为何不映射的理由），现行结论只读 §6；不要把 §1 表格里的「待裁决」当成今天的口径。

对应 `docs/adr/RISK-LEDGER.md` §四 R-3 行的处置承诺：

> **不映射、不扩展 BASE-03 能力矩阵**：`model.revision.create`、`model.discover`
> 在阶段 1 登记为**实施专用能力**（与 `taskflow.*` 同路径注册），避免为跑通闭环
> 而静默改写权威能力目录；待评审映射表单独建档。

本文件曾是「单独建档」的待评审表。它现在同时承担两个职责：阶段 1 的**历史处置**（§1～§4）
与 B05 的**裁决结论**（§6）。前者不回写，否则就看不出现在矩阵上那几行是怎么来的。

- 上游依据：`MLT-IMPL-08` §7.1「与能力基线的映射」（本表逐行转录其"待裁决"标注）
- 治理依据：`docs/adr/RISK-LEDGER.md` §四 R-3；`MLT-ADR-016`（执行模型分层）
- 代码依据：`modlattice-capability` 的 `CapabilityProvenance` 与
  `CapabilityCategory::is_coherent_with`（见 §3）

## 1. 阶段 1 注册的能力集合

下列十项即计划 §F7「十项能力注册」的清单（逐字对齐 `MLT-IMPL-08` §7 的两张表），
由 `examples/taskflow` 在启动时实际注册；**权威验证入口是 F7 的
`docs/implementation/F7-evidence.md` 与 `GOLDEN-PROJECT-REPORT.md`**，本表只是映射口径。
本文件产出时（F6）能力侧仅提供定义与注册能力，尚无进程把这张表跑起来。

| Capability ID | 契约版本 | 分类 | 风险 | 来路（provenance） | 基线候选 | 状态 |
|---|---|---|---|---|---|---|
| `model.create` | 1.0.0 | Model | R1 | `Formal("CAP-MOD-01")` | CAP-MOD-01 创建模型 | 待评审确认 |
| `model.read` | 1.0.0 | Model | R0 | `Formal("CAP-MOD-02")` | CAP-MOD-02 获取模型 | 待评审确认 |
| `model.validate` | 1.0.0 | Model | R0 | `Formal("CAP-VAL-04")` | CAP-VAL-04 执行完整验证 | 待评审确认 |
| `model.revision.create` | 1.0.0 | Model | R1 | `ImplementationOnly` | **待裁决** | 实施专用，未进矩阵 |
| `model.discover` | 1.0.0 | Model | R0 | `ImplementationOnly` | **待裁决** | 实施专用，未进矩阵 |
| `taskflow.project.create` | 1.0.0 | Project | R1 | `ImplementationOnly` | 实施专用 | 明确不纳入矩阵 |
| `taskflow.project.get` | 1.0.0 | Project | R0 | `ImplementationOnly` | 实施专用 | 同上 |
| `taskflow.task.create` | 1.0.0 | Project | R1 | `ImplementationOnly` | 实施专用 | 同上 |
| `taskflow.task.update` | 1.0.0 | Project | R1 | `ImplementationOnly` | 实施专用 | 同上 |
| `taskflow.task.get` | 1.0.0 | Project | R0 | `ImplementationOnly` | 实施专用 | 同上 |

风险等级取自 `MLT-IMPL-08` §7 的初始建议表。§7 末句「风险等级是初始建议，最终执行
权限仍由统一授权机制决定」在本实现里是硬约束：风险等级只用于
`PolicyGate` 的档位选择（R2/R3 需显式授权记录），不构成放行凭据。

## 2. 两项待裁决语义（不擅自定名的理由）

`MLT-IMPL-08` §7.1 给的理由原样成立，阶段 1 不替评审做决定：

1. **`model.revision.create`**：修订创建与正式版本发布语义不同。
   `ModelRevision`（IMPL-04 §8，创建即不可变）与 `ModelVersion`（IMPL-04 §9，
   必须引用确定 `SourceRevisionId`）是两个对象，矩阵里 CAP-MOD-* 系列没有区分这一层。
   若把它映射成某个既有编号，等于宣称「修订=版本发布」，而这正是 IMPL-04 §14 要求分离的东西。
   **需要评审回答**：新增 `CAP-MOD-xx`（修订）还是让版本发布能力携带修订子步骤。
2. **`model.discover`**：语义二义——是「模型搜索」（按类型/标签检索资产实例）还是
   「类型发现」（列出已注册 `ModelType`）。两者权限面与结果形态完全不同。
   阶段 1 的实现只走 `ModelRepository` 的分页查询，**不冒充**已解决该二义。
   **需要评审回答**：拆分两个能力，或限定 `model.discover` 只指前者。

## 3. 「不擅扩矩阵」是如何被代码锁住的

只写文档不算处置完成。这一条在 `modlattice-capability` 里是构造期硬约束：

```text
CapabilityCategory::is_coherent_with(id, category, provenance)
  ├─ 命名空间属 §3.3 八个核心分类（requirement/model/schema/mapping/
  │  prototype/engineering/project/system，含 core → System）
  │     → 要求 category 与命名空间一致（分类不得代替语义标识）
  └─ 命名空间不属核心分类（如 `taskflow`）
        → 要求 provenance 必须是 ImplementationOnly
```

于是两条越界路径在**登记期**就被拒，而不是留到评审会上被发现：

- 拿业务命名空间（`taskflow.*`）去声称自己是矩阵正式能力（`Formal("CAP-...")`）
  → `Validation` 错误，消息点名「RISK-LEDGER R-3：不得擅改 BASE-03 矩阵」。
  对应测试：`registry::tests::incoherent_namespace_category_provenance_triples_are_refused`。
- 核心命名空间配错分类（把 `schema.validate` 归入 Model 分类）
  → 同样在 `CapabilityDefinition::builder().build()` 期被拒。

也就是说：本表 §1 的「来路」列不是自由填写的标签，而是被 `CapabilityDefinition`
的构造校验反向担保的事实——`Formal` 只能出现在核心命名空间上，且必须携带
形如 `CAP-MOD-01` 的编号（`CapabilityMatrixRef::parse` 守形态）。

> 诚实说明：“按本表注册”这个动作发生在 F7；F6 只保证“不按本表注册会被拒”。
> 两者分属不同子阶段，不得把本表读成“已验证的注册清单”。

## 4. 评审通过前不得做的事

> 本节是阶段 1 的**约束原文**，适用于「§6 尚未给出结论」的时期。B05 已完成裁决，
> 第 1 条针对的那两行现在按 §6.1 回写矩阵；本节保留是为了说明「扩表为何要走 ADR」。

1. 不得把 §1 里两行「待裁决」改写为某个 CAP 编号，即使实现看起来够用。
2. 不得因 F7 闭环需要某项能力，就新增 `Formal` 来路的能力定义——
   新增一律先落 `ImplementationOnly`，再走本表补一行。
3. 不得把本表当作 `MLT-BASE-03` 的替代目录对外宣传（阶段 1 无对外协议面，ADR-016）。
4. 评审若裁决「修订创建并入既有能力」，须同步检查 `modlattice-model` 的
   Revision/Version 分离是否被侵蚀（IMPL-04 §14），而不是只改本表一行。

## 5. 评审完成后本文件的去向

映射一经评审确认，§1 表格的「基线候选」与「状态」两列回写进 `MLT-BASE-03`，
RISK-LEDGER R-3 才具备关闭条件（关闭需对应 ADR 推进至 ACCEPTED 且证据齐备）；
本文件保留为阶段 1 的决策留痕，不删除。

→ 上述去向已于 **B05 执行**：回写结果见 §6 与 `MLT-BASE-03` §5.1／§6.1；R-3 是否关闭
以 §6 末尾的核对清单为准，不得仅凭本文件已存在就记为关闭。

## 6. B05 裁决结果（现行口径）

### 6.1 三项映射结论

| 运行时能力 | 矩阵结论 | 形态 | 理由 |
|---|---|---|---|
| `model.revision.create` | **新增 CAP-MOD-13**（创建模型修订） | 能力 ID 不变 | §2.1 提的问题在矩阵里仍没有答案：CAP-MOD-10 是版本发布，需引用确定 `SourceRevisionId`。合并等于宣称「修订=版本发布」，因此选择**扩表而非归并** |
| `model.discover` | **对应已有 CAP-MOD-03**（搜索模型） | 能力 ID 不变 | §2.2 的二义按「限定为前者」裁决：它只做资产实例分页，携带类型字典的职责逐字删除 |
| `schema.types.discover` | **对应已有 CAP-SCH-05**（查询模型类型） | 新增独立能力 | 类型发现与资产搜索的权限面、顶层键与条目字段集互不包含（拆分而非加参数） |

三项共同回答 R-3：拆分能保留「两个问题有不同答案」的事实；若只在 `model.discover`
上加一个 `include_types` 参数，两个权限面会被同一个串覆盖，且返回形状只能靠
调用方约定区分。

### 6.2 不原地改写已登记定义

BASE-03 映射只进矩阵与本表；运行时 `CapabilityDefinition` 的 `provenance` **仍为
`ImplementationOnly`**。这不是遗漏，而是两个硬约束叠加的结果：

1. 契约不可变：已登记的 `(id, version)` 定义不可就地改字段（§4.2 末段），将来要改
   契约就注册新版本（B05 对 `model.validate.semantic` 正是这么做的：1.0.0→1.1.0）。
2. 历史可追：F6／F7 的证据与 `F7-evidence.md` 台账记录的是当时「实施专用、未进矩阵」
   的事实；把它们改写成 `Formal(...)` 会回放历史。

因此对外可核对的正式映射落在 `MLT-BASE-03` §5.1／§6.1（矩阵编号 ↔ 运行时点分 ID ↔
契约版本），而不是某个字段位上的标签。

### 6.3 R-3 关闭前的核对项

- [x] `MLT-BASE-03` 新增 CAP-MOD-13，且写明与 CAP-MOD-10 不得合用（§5 能力约束）。
- [x] `MLT-BASE-03` §5.1／§6.1 显式登记运行时 ID 与契约版本，不假定 Tool 名即运行时 ID。
- [x] 两个 discover 入口的权限／返回形状分离由测试锁定：
      `modlattice/examples/taskflow/tests/type_discovery_vs_model_discovery.rs`。
- [x] `MLT-ADR-023` 建档并推进 ACCEPTED，台账与主记录状态一致。
- [ ] 三协议投影的真实接线（REST `GET /model-types`、CLI `schema types`、MCP
      `list_model_types`）属 B08；在那之前矩阵状态不得读到 Released。

---

## 7. FV-P4 承接（model.verify.formal ↔ CAP-FV-01）

> 本节登记 FV 轨道首个真引擎（Z3）能力入口与平台能力矩阵的对应关系，权威落点由
> `MLT-ADR-028` 冻结、矩阵侧明细见 `MLT-BASE-03 §12 Formal Verification（CAP-FV）`。

### 7.1 映射结论

| 运行时能力 | 矩阵结论 | 形态 | 理由 |
|---|---|---|---|
| `model.verify.formal` | **对应新增 CAP-FV-01**（形式化验证判定） | 唯一新增能力 | R0 / `CapabilityCategory::Model` / `ExecutionMode::Synchronous` / 契约 `1.0.0`；**不新增 `CapabilityCategory` 变体**（穷尽匹配面不变） |
| `/models/{id}/baseline` 读侧 | **对应新增 CAP-FV-02**（证据/基线检索） | 读服务转调 | 经 `VerificationService::model_baseline` + 既有读侧 `AssetQueryPort`；非能力入口故不投影为 MCP Tool |

### 7.2 三入口同源（不新建第二条链）

REST/CLI/MCP **共用** `state.execution()` → `CapabilityExecutionService`：注册**一条**
能力 `model.verify.formal` 即同时得到 REST 端点、CLI（`rest_client.rs` 走 HTTP 客户端）
与 MCP tool（`from_descriptors` 自动投影），三侧同 `VerificationService` → 同判定，
差异仅形态。**不新增 AppState 字段、不新建第二条服务链、不新建 `check.sh` 步骤。**

### 7.3 `/validate` 与 FV 结论不合并（REV-008）

`ValidationResult{valid,diagnostics,execution_id}` 形状**一字不改**；`valid` = 无 ERROR
级诊断（工程/契约符合性），**绝不等于 PROVED**。Z3 结论（SATISFIABLE/UNSATISFIABLE/
UNKNOWN/TIMEOUT）与 T 级只出现在 `diagnostics` 行与能力输出/证据工件中，不折叠进
`valid`。FV 能力是**独立入口**，不并入 `/validate` 语义。

### 7.4 核对项

- [x] `MLT-ADR-028` 建档并推进 ACCEPTED；`index.md`（台账行 + 逐条记录文件表）与
      `MLT-ARCH-015 §4.4` 三处同 commit，`xref-check.py` 集合相等绿。
- [x] `MLT-BASE-03` 能力域表新增 `Formal Verification | CAP-FV` + CAP-FV-01/02 明细；
      `docs/fv/` 仍 `grep "CAP-"` 为空（历史根因不复发）。
- [x] 未装配态仍诚实 503 由 `routes.rs` `every_unassembled_endpoint_fails_without_synthetic_success` 锁定。
- [x] 三入口一致性与真跑证据由 `crates/modlattice-runtime/tests/fv_engine_wiring.rs` +
      `modlattice/target/gate/fv-z3.json` 锁定（完整链见 `FVP4-evidence.md`，FVP4-07）。
