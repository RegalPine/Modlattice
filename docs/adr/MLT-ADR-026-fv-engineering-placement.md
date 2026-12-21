# MLT-ADR-026：FV 工程落点与存储收敛

> 承接 `MLT-PLAN-FV-001` FVP0-08。本 ADR 裁决 FV 机器契约资产的物理落点（计划 §10 C4/C5），并显式覆盖 `MLT-FV-CORE-IMPL-001 §15 FV-IMPL-ADR-001` 的「物理分离」读法。取值一律指向规范正文，本文不复述定义。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-026 |
| Title | FV 工程落点与存储收敛 |
| Status | PROPOSED |
| 决策负责人 | FV 轨道（待批准时补录） |
| 日期 | 2026-12-21 |
| 关联规范 | MLT-FV-CORE-IMPL-001 §4、MLT-ADR-001、MLT-ADR-014 |
| 关联 POC | 无 |
| 关联实施批次 | FV-P0 |

## Context

`MLT-FV-CORE-IMPL-001 §4` 给出的目录树（19 Schema + 5 状态机 + 5 规则 + 1 registry）与 `FV-IMPL-ADR-001` 主张物理独立工程；而平台既有 `deps-check.py` 双锁 + 单 workspace 纪律、`MLT-ARCH-001 §10.1` 模块化单体、以及存储层已收敛 SQLite-only（`deps-check.py` 全面禁 PG 驱动）要求 FV 不引入第二套工程与存储。二者若不裁决，FV-P2 建 crate 时会撞 §14 FV-R-03 与 deps-check 禁令。

## Decision Drivers

- 模块化单体一致性：FV 应是平台内叶子 crate，而非平行工程。
- 依赖门禁可过：新 crate 必须能在 `deps-check.py` 与 `Cargo.toml members` 下登记且不触发禁令。
- 跨语言中立：契约中立由 JSON Schema / YAML 格式本身保证，非由独立顶层目录保证。
- 存储单栈：FV 复用 SQLite-only 与全同步栈。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 独立工程 | 按 CORE-IMPL-001 §4 建物理独立仓库/工程 | 隔离彻底 | 破模块化单体与双锁，重复基建 |
| B 单 crate 混合 | 契约与引擎适配器同 crate | 文件少 | 引擎子进程依赖污染纯契约 crate 依赖面 |
| C 逻辑清单 + 双叶子 crate（选用） | §4 目录作逻辑清单，物理落 `modlattice-formal` + `modlattice-formal-engine` | 中立性由格式保证、依赖面隔离、可过门禁 | 需在 deps-check 登记两组禁令 |

## Decision

采 C：
1. （C4）采纳 `CORE-IMPL-001:237`「逻辑模块划分，不要求每个目录独立构建为软件包」口径：§4 目录树保留为逻辑清单；契约资产落 `crates/modlattice-formal/contracts/`（与 crate 同生命周期，可 `include_str!`）；引擎适配器另置叶子 crate `crates/modlattice-formal-engine/`（FV-P4）。跨语言中立由 JSON Schema / YAML 格式本身保证，而非由独立目录保证。本 ADR 显式覆盖 `FV-IMPL-ADR-001` 的物理分离读法（记录为「覆盖改写」，不删除该决策条目）。
2. （C5）「不冻结实现语言」= 不要求多语言实现，而非允许 FV 引入第二套存储；FV 复用 SQLite-only 与全同步栈（`deps-check.py` 全面禁 PG 驱动），破例须走 ADR 变更。
3. FV 求解器接入只走受控子进程（复用 `modlattice-runtime/src/worker/`），`formal*` 不引入求解器绑定/进程库/网络/tokio 依赖（禁令明细见计划 §12）。

## Rationale

双叶子 crate 让「纯函数契约」与「外部子进程引擎」的依赖面隔离，既满足 deps-check 对核心链无 async/DB/协议依赖的纪律，又不牺牲契约的跨语言中立；逻辑清单口径避免了为满足 §4 目录而分裂工程。

## Consequences

- FVP2-01 建 `crates/modlattice-formal`，须与 `Cargo.toml members` + `deps-check.py` 的 `DOMAIN/CORE/ALL` 集合 + 禁令表 + `scripts/tests/test_deps_check.py` 同 commit。
- FVP4-04 建 `modlattice-formal-engine`，deps-check 同步登记 FV 禁令。
- FV 不新建第二套存储表以外的口径（摘要/执行状态/错误分类复用既有）。

- **可逆性**：半可逆。落点结构变更影响 crate 依赖图与门禁登记表，回退需同步撤 `members` 与 `deps-check.py`。

## Risks

映射到 `docs/adr/RISK-LEDGER.md` FV 承接登记：FV-R-03（异步求解器绑定破坏全同步模型）、FV-R-08（FV 与主链争抢提交序列）。

## Validation Evidence

FV-P0 docs-only，落点决策的机器校验在后续阶段落地：
- `docs/plans/` 下 MLT-PLAN-FV-001（§5 FVP2-01、§7 FVP4-04、§11 deps-check 落点）
- `docs/adr/MLT-ADR-025-fv-authority-alignment.md`（同批口径对齐）
- crate 骨架 + deps-check 双锁通过待 FV-P2（FVP2-01）落地后回填 commit_id。

## Related Documents

MLT-ADR-025、MLT-ADR-001（模块化单体）、MLT-ADR-014（存储）、MLT-ADR-016（全同步执行模型）、MLT-FV-CORE-IMPL-001、MLT-PLAN-FV-001。

## Supersedes / Superseded By

- Supersedes: 覆盖 MLT-FV-CORE-IMPL-001 §15 FV-IMPL-ADR-001 的「物理分离」读法（记为覆盖改写，非删除）
- Superseded By: 无
