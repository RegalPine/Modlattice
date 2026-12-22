# MLT-ADR-030：MODEL 轨道工程落点与 crate 归并原则

> 承接 MLT-PLAN-MODEL-001 的 MDP0-04。本 ADR 冻结 MODEL 轨道（`docs/model/` 的 MLT-MODEL-01 §10 / MLT-MODEL-IMPL-01 §6 / MLT-MODEL-IMPL-02 §2.1~§2.2 三套规划）与现仓 23 crate 之间的落点判定原则：复用 / 扩展 / 新建三态判据、语言契约的模块落点（D4）、以及 crate 归并的准入门槛（硬闸 G2）。本文只给判据，不给具体落点表——落点表属 MODEL-P1 交付物（MDP1-02/03）。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-030 |
| Title | MODEL 轨道工程落点与 crate 归并原则 |
| Status | ACCEPTED |
| 决策负责人 | 项目负责人（MODEL 轨道单人身兼，2026-12-22 登记） |
| 日期 | 2026-12-22 |
| 关联规范 | MLT-ARCH-004、MLT-ARCH-011、MLT-IMPL-02 §5.3、MLT-MODEL-IMPL-02 §2.1、MLT-ADR-016、MLT-ADR-014 |
| 关联 POC | 无 |
| 关联实施批次 | MODEL-P0 |

## Context

`docs/model/` 内并存四套互不一致的工程结构规划（计划 §12.1 MC-07）：`MLT-MODEL-01` §10 的 17 模块、`MLT-MODEL-IMPL-01` §6 的清单、`MLT-MODEL-IMPL-02` §2.1~§2.2 的 26 crate，以及现仓 `modlattice/Cargo.toml` + `architecture.rs` 的 **23 crate**（实测：kernel / model / schema / requirement / repository / storage-sqlite / capability / prototype / generation / workspace / application / runtime / mcp / cli / rest / server / desktop / local / security / formal / formal-engine / traceability / adapter-common）。其中 `modlattice-formal` 与 `modlattice-traceability` 已由 FV 轨道交付并 VERIFIED，`application` / `mcp` / `cli` 亦已 VERIFIED。

冲突的实质是：若按 `MLT-MODEL-IMPL-02` 的 26 crate 直接建 crate，会与已存在 crate 重名或功能重叠（例如再建一套模型内核或验证后端），并同时触发三处架构双锁：`architecture.rs` 的 `CRATES` / `CURATED_API_CRATES` / `DOMAIN` / `INFRA` / `ADAPTERS` / `HOSTS` 常量数组长度断言，`deps-check.py` 的分组与禁令集合，以及 `Cargo.toml` members。此外 `MLT-MODEL-IMPL-02` §4.2 允许 `application → runtime`、`repository → 存储` 的依赖方向，与 `architecture.rs` 断言及 `deps-check.py` 禁令相反（MC-08）。

`MLT-MODEL-IMPL-02` §5 的元模型注册/生命周期还要求 5 项 `MLT-04-02` §13 明确「暂不要求」的能力（MC-06）。

## Decision Drivers

- 架构双锁成本：新建 crate 需 `Cargo.toml` + `architecture.rs` 常量 + `deps-check.py` 分组三处同 commit，任一遗漏即全红（计划 §13.1，MDL-R-04）。
- 已 VERIFIED 资产优先：现仓 23 crate 的既有语义与验收状态不可被新规划覆盖。
- 代码门禁为最终权威：文档规划的依赖方向与词表边界若与 `architecture.rs` / `deps-check.py` 冲突，一律以门禁为准（MC-08）。
- 准入前置：MODEL-P1 落点表未产出前不得新建任何 crate（硬闸 G2）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 按 26 crate 建齐 | 依 `MLT-MODEL-IMPL-02` §2.1~§2.2 新建缺失 crate | 与 MODEL 侧文档字面一致 | 撞已 VERIFIED crate 语义；三处双锁全改；违反 G2（落点表未出） |
| B 三态判据 + 落点表先行（选用） | 现仓为准，逐能力判「复用 / 扩展 / 新建」，新建一律待 MODEL-P1 落点表证明必要 | 零门禁改动起步，扩张有据可审 | 需维护落点表；MODEL 侧文档需登记规范修订请求 |
| C 独立 MODEL crate 空间 | MODEL 轨道另起一套 `modlattice-model-*` crate 前缀 | 完全解耦 | 制造第二套内核与第二套验证后端，正是 MC-09 要防的根因 |

## Decision

采 B：

1. **三态判据**（MODEL-P1 落点表每一行必须归入其一，且判定顺序自上而下不可跳级）：
   - **复用**：现仓已有承载该能力的 crate，且其公开面能覆盖需求 → 一律选复用，**禁止**平行新建。已存在 crate 一律标「复用」。
   - **扩展**：能力属既有 crate 的职责边界内，但需新增模块 → 在该 crate 内加模块，不触发 `CRATES` / `CURATED_API_CRATES` / `Cargo.toml` members 的集合长度变更。
   - **新建**：仅当落点表能证明该能力既无法复用也无法扩展（跨域、依赖方向冲突、或会破坏现有词表隔离断言）时才成立，且必须四处同 commit（`Cargo.toml` members + `architecture.rs` 的 `CRATES` 与 `CURATED_API_CRATES` + `deps-check.py` 分组与禁令 + 落点表引用）。
2. （D4，语言契约落点）MODEL 侧多建模语言契约（UML / BPMN / C4 的原生模型与适配器接口）**优先作 `modlattice-model` 的新增 `language` 模块**（扩展态，实测该 crate 现有模块为 baseline / content / element / entity / error / identity / layer / lifecycle / model_type / naming / reference / revision / version，无 `language`）。仅当 MODEL-P1 落点表证明必要时才新建叶子 crate。
3. **扩展态并非零约束**：`architecture.rs` 对 `crates/modlattice-model` 有源码文本级词表越界断言——执行状态名的字符串字面量（`"{name}"`）不得出现在模型层源码，`modlattice-model` 与 `modlattice-capability` 不得引用 `RequirementStatus` 或 `modlattice_requirement::`。故 `language` 模块内不得嵌执行状态字面量、不得反向依赖需求域，否则门禁红。落点表须为每个扩展行标注该约束的核对结论。
4. （MC-07 归并原则）四套规划以现仓 23 crate + 三态表为唯一准；`MLT-MODEL-01` §10 的 17 模块与 `MLT-MODEL-IMPL-02` 的 26 crate 不直接落地，改为逐条映射到三态表；映射不到的行登记为规范修订请求，不补写代码占位。
5. （MC-08 依赖方向）依赖方向一律以 `architecture.rs` 断言与 `deps-check.py` 禁令为准；`MLT-MODEL-IMPL-02` §4.2 允许 `application → runtime`、`repository → 存储` 的表述登记为规范修订请求，本 ADR 不予采纳。
6. （MC-06 边界）不推翻 `MLT-04-02` §13「暂不要求」的 5 项；元模型注册与生命周期按 MVP 边界实现，超出部分在契约层显式返回 `UNSUPPORTED`（该取值取自 `state-registry.yaml` 既有 namespace），不得静默补全（D3 = 否）。
7. **本阶段不建任何 crate**：MODEL-P0 为 docs-only，`modlattice-apps-model-import` 等新建候选仅登记为 MODEL-P1 落点表输入项，受 G2 约束，本 ADR 不构成建 crate 授权。

## Rationale

三态判据把「文档画了几层结构」这个问题从命名之争转换为成本与证据之争：复用与扩展都在既有双锁集合内，改动面为零；只有新建需要四处同 commit，从而让每一次 crate 扩张都留下可审计的证据链。把语言契约放进 `modlattice-model` 的模块层，既符合它作为模型资产一部分的域归属，也避免为一个接口新建叶子 crate 后又要并入 `DOMAIN` 分组。显式记录「扩展态仍有文本级断言」是必要的——否则落点表会把「不动集合数组」误读成「无门禁风险」，而模型层词表越界恰是已 VERIFIED 的既有断言。

## Consequences

- MODEL-P1 的 MDP1-02/03 必须产出落点表，每行含三态归类与第 3 条约束的核对结论；落点表未产出即 G2 未开，不得新建 crate。
- 新建 crate 的申请必须引用本 ADR 的判据编号，并给出「为何复用不可行 + 为何扩展不可行」两条否证。
- `MLT-MODEL-IMPL-02` §2.1~§2.2 与 §4.2、`MLT-MODEL-01` §10 的偏差登记为规范修订请求，走 §12 台账只追加不回写。
- `language` 模块的公开面若需进 `CURATED_API_CRATES` 的策展清单，属既有 crate 的内容扩展，不改常量数组长度。
- MC-06 的 `UNSUPPORTED` 显式返回必须在 MODEL-P1 的契约测试中可证伪（不得以 `unwrap`/默认值掩盖）。

- **可逆性**：可逆。本 ADR 只给判据与登记，未新增 crate、未改 `Cargo.toml` / `architecture.rs` / `deps-check.py` 任何一处；撤除即净退。

## Risks

映射到计划 §17 风险台账（MODEL 轨道自建编号空间，与根 `docs/adr/RISK-LEDGER.md` 的 R 编号段隔离）：

- MDL-R-04：新建 crate 触发架构双锁全红——由第 1 条新建态的四处同 commit 判据与 G2 承接。
- MDL-R-03：重复建设形式化能力——由第 4 条归并原则与「已存在 crate 一律标复用」承接。
- MDL-R-09：越权补写 12 份缺失规范——由第 4 条改走规范修订请求承接。
- MDL-R-11：正文写死行号导致断言漂移——本 ADR 的模块清单与 crate 清单均标注为实测快照，后续须实跑复验。

## Validation Evidence

MODEL-P0 docs-only，免代码验证理由如下并附登记证据（本阶段零 crate、零 Cargo 改动）：

- `modlattice/crates/` 下现仓 23 crate 实测清单（本 ADR 第 1 条复用集合的权威来源）。
- `modlattice/crates/modlattice-model/src/` 模块清单实测无 `language`，坐实第 2 条的扩展态判定（MDP0-04 判据「三态判据与 crate 落点原则」）。
- `modlattice/crates/modlattice-runtime/tests/architecture.rs` 内 `CURATED_API_CRATES`（15，含 `modlattice-model`）与模型层词表越界断言，为本 ADR 第 1、3 条的机器依据。
- `modlattice/scripts/deps-check.py` 为第 1 条新建态「四处同 commit」中依赖分组一侧的判定点（本 ADR 不改动它）。
- `docs/model/` 下 35 篇为 MC-06 / MC-07 / MC-08 冲突来源；`docs/plans/` 下 MLT-PLAN-MODEL-001 §12.1 为裁决登记处。
- 机器校验：本 ADR 建档前后各实跑一次 `python3 poc/scripts/xref-check.py`，两次均退出 0；明细见 `modlattice/docs/implementation/MDP0-evidence.md`（MDP0-08 已建并入库）。

## Related Documents

MLT-ADR-029（MODEL 轨道口径对齐，G1 侧）、MLT-ADR-026（FV 工程落点，本 ADR 的同构先例）、MLT-ADR-016（执行模型全同步）、MLT-ADR-014（存储 SQLite-only）、MLT-ADR-015（执行隔离 Worker）、MLT-PLAN-MODEL-001、MLT-IMPL-02、MLT-04-02、`docs/model/` 35 篇。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
