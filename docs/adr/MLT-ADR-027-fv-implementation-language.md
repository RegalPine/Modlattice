# MLT-ADR-027：FV 实现语言与技术选型冻结

> 承接 `MLT-PLAN-FV-001` FVP3-11。本 ADR 在 FV-P3 工程准入审计（`modlattice/docs/implementation/FVP3-evidence.md`，结论 `PASSED_WITH_CONDITIONS`）落定**之后**冻结 FV 侧实现语言栈，关闭 `MLT-FV-CORE-IMPL-001 §15 FV-IMPL-ADR-008` / `MLT-FV-CORE-REVIEW-002 §14 CORE-REVIEW-ADR-008` 的「实现语言暂不冻结」在 FV 轨道内的未决项。取值一律指向规范正文与本仓门禁事实，本文不复述定义。依 ARCH-002:752「准入后才冻结选型」，本 ADR 时序严格晚于 FVP3-10。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-027 |
| Title | FV 实现语言与技术选型冻结 |
| Status | ACCEPTED |
| 决策负责人 | FV 轨道 |
| 日期 | 2026-12-22 |
| 关联规范 | MLT-FV-CORE-IMPL-001 §5/§15、MLT-FV-ARCH-002 §13、MLT-ADR-016、MLT-ADR-017、MLT-ADR-026 |
| 关联 POC | 无 |
| 关联实施批次 | FV-P3（FVP3-11） |

## Context

`MLT-FV-CORE-IMPL-001:254`「具体实现语言、运行时和持久化产品暂不冻结」与 `§15 FV-IMPL-ADR-008`、`MLT-FV-CORE-REVIEW-002 §14 CORE-REVIEW-ADR-008` 共同把技术选型标为未决。FV-P2/P3 已在 `crates/modlattice-formal` 落地契约资产与五个数据驱动执行器，`check.sh` 七步全绿、`deps-check.py` 通过、准入审计出 `PASSED_WITH_CONDITIONS`，选型已具备被冻结的工程事实。平台侧此前已由 `MLT-ADR-016`（核心链全同步 trait 执行模型）、`MLT-ADR-017`（规范化序列化 + `ContentDigest` 单一摘要口径）、`MLT-ADR-014/026`（存储 SQLite-only）确立既有技术栈；FV 若另立语言/运行时/摘要口径，将破模块化单体与依赖双锁。MLT-PLAN-FV-001 §5:151「JSON Schema 校验复用 `jsonschema`（全 workspace 仅 `modlattice-schema` 声明）」的措辞在 FVP3-01 起已不准确，需一并更正。

## Decision Drivers

- 准入时序硬闸：选型冻结必须晚于 FVP3-10 审计结论（ARCH-002:752）。
- 依赖面一致性：FV 是叶子 crate，不得引入 async 运行时 / DB 驱动 / 网络 / 求解器绑定（计划 §12 禁令）。
- 单一摘要口径：证据/幂等/审计只复用 `kernel::ContentDigest`（ADR-017），禁第二套。
- 零新依赖：jsonschema / serde_yaml 复用 workspace 既有版本，不新增顶层依赖节点。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 保持不冻结 | 延续 FV-IMPL-ADR-008 未决 | 灵活 | FV-P4/P5 无稳定地基，选型债滚存 |
| B 引入异步/多语栈 | FV 引擎用 tokio / 独立服务 | 面向并发 | 破 ADR-016 全同步核心链与 deps-check 禁令 |
| C Rust 全同步栈复用（选用） | FV 复用平台 Rust 全同步栈 + 既有依赖 + 单一摘要口径 | 过门禁、零新依赖、口径统一 | 需把 jsonschema/serde_yaml 提为 formal 生产依赖 |

## Decision

采 C，冻结如下（仅覆盖 FV 轨道的「实现语言/运行时/摘要」，不代表 FV-P4 引擎适配的最终形态）：

1. **实现语言/运行时 = Rust 全同步栈**：FV 契约执行器复用平台既有 Rust 同步执行模型（`MLT-ADR-016`），本阶段不引入 tokio / async / 进程 / 网络依赖。
2. **校验栈生产化**：`modlattice-formal` 将 `jsonschema`（0.49，`default-features=false`）与 `serde_yaml`（0.9）从 dev-dependency 提升为 production-dependency（FVP3-01 执行器进 `src/`），复用 workspace 版本、`Cargo.lock` 零新增节点（经 `deps-check.py` 核实 formal 禁第三方集不含二者）。**更正** MLT-PLAN-FV-001 §5:151「全 workspace 仅 `modlattice-schema` 声明 jsonschema」措辞：自 FVP3-01 起 `modlattice-formal` 亦声明，二者共享 workspace 版本、非第二真源。
3. **摘要口径唯一**：`schema_hash` 重算、事件 `content_digest`、幂等键、聚合确定性摘要一律只用 `modlattice_kernel::ContentDigest` + `canonical`（`MLT-ADR-017`）；禁止任何第二套哈希/摘要实现。
4. **存储沿用 SQLite-only**：延续 `MLT-ADR-014/026`，FV 不引入 PG 驱动或第二套存储；本阶段执行器为纯函数、不落库（FV 对象仓储属 FV-P4）。
5. **基准栈**：性能基准用 `criterion` 同步 harness（`harness=false`），仅作 FV-P3 baseline（`target/gate/bench.json`），不接入 `check.sh` 自动门禁（基准 diff 属 FV-P5）。
6. **关闭未决项**：本 ADR 关闭 `FV-IMPL-ADR-008` / `CORE-REVIEW-ADR-008` 中「实现语言」维度；数据库沿用 SQLite-only（已由 ADR-014/026 冻结）；消息中间件在 FV 进程内纯函数阶段无需求，保持不引入（破例须走 ADR 变更）。

## Rationale

FVP3 已以真实门禁与审计事实确立 FV 工程地基稳定，冻结语言栈能消除 FV-P4/P5 的选型不确定性，同时严格贴合平台既有全同步/单摘要/SQLite-only 决策，避免形成与主链漂移的第二套栈或第二真源。

## Consequences

- FV-P4 引擎适配（`modlattice-formal-engine`）须在此冻结栈之上进行，引入求解器绑定须另立 ADR 并同步 deps-check 禁令。
- 更正记录进本 ADR，不回写 MLT-PLAN-FV-001 §5 正文（计划 §12⑥「零抄录/不回写」纪律）；MLT-PLAN-FV-001 §13 台账承接行 `CORE-REVIEW-ADR-008 → 由 ADR-027 关闭` 自此有了落点。
- 三处同 commit 登记：本文件 + `docs/adr/index.md`（台账行 + 逐条记录文件表）+ `docs/specs/17-ARCH-架构细化/MLT-ARCH-015…md §4.4`（编号目录），由 `poc/scripts/xref-check.py` 集合相等门禁锁定。

- **可逆性**：半可逆。语言栈冻结本身可逆（撤本 ADR 即回到 FV-IMPL-ADR-008 未决态），但 `jsonschema`/`serde_yaml` 提为 formal 生产依赖及三处台账登记需同步回退。

## Risks

映射 `docs/adr/RISK-LEDGER.md` FV 承接登记：FV-R-03（异步求解器绑定破坏全同步模型——本 ADR 以「不引入 async」正面约束）、FV-R-08（FV 与主链争抢提交序列）。

## Validation Evidence

选型冻结建立在 FV-P3 真实门禁与审计之上（本地 `check.sh` 七步全绿，非以 CI 名义宣称）：
- `modlattice/docs/implementation/FVP3-evidence.md`（FVP3-10 工程准入审计，结论 `PASSED_WITH_CONDITIONS`，execution_id `EXEC-a78785f-07506-004048`；FVP3-08 criterion 同步基准 baseline 数值亦逐项固化于该报告。运行期原始产物 target/gate/bench.json 不入版本库，故不作门禁路径）
- `modlattice/scripts/deps-check.py`（formal 生产引入 jsonschema/serde_yaml 后门禁零改动，RC=0）
- commit_id：`e8d2bed`（FVP3-evidence 入库 commit，@后取该证据 commit）。

## Related Documents

MLT-ADR-016（全同步执行模型）、MLT-ADR-017（单一摘要口径）、MLT-ADR-014/026（存储 SQLite-only）、MLT-FV-CORE-IMPL-001 §5/§15、MLT-FV-CORE-REVIEW-002 §14、MLT-FV-ARCH-002 §13、MLT-PLAN-FV-001 FVP3-11。

## Supersedes / Superseded By

- Supersedes: 关闭 MLT-FV-CORE-IMPL-001 §15 FV-IMPL-ADR-008 与 MLT-FV-CORE-REVIEW-002 §14 CORE-REVIEW-ADR-008 的「实现语言暂不冻结」未决项（FV 轨道内）
- Superseded By: 无
