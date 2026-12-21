# MLT-ADR-025：FV 与平台权威口径对齐

> 承接 `MLT-PLAN-FV-001` FVP0-07。本 ADR 冻结 FV 轨道与平台主链在状态机、结果语义、错误模型、编号命名空间上的权威口径裁决（计划 §10 C1/C2/C3/C8/C12/C13/C14），取值一律指向规范正文，本文不复述定义。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-025 |
| Title | FV 与平台权威口径对齐 |
| Status | PROPOSED |
| 决策负责人 | FV 轨道（待批准时补录） |
| 日期 | 2026-12-21 |
| 关联规范 | MLT-ARCH-014 §8.1、MLT-FV-CORE-001 §6.3、MLT-FV-CORE-002 §4.3/§4.4 |
| 关联 POC | 无 |
| 关联实施批次 | FV-P0 |

## Context

`MLT-FV-CORE-001`/`MLT-FV-CORE-002` 自建了 `execution_status`、VerificationTask/Attempt 状态机与错误码，与平台唯一权威 `MLT-ARCH-014 §8.1`（执行状态 11 态）、`§8.3`（L2 错误码）以及 `MLT-14-01 §9.3`（L1 错误分类）存在跨文档同名。若不在写第一行契约代码（FV-P2）前闭合，FV 会固化出第二套执行状态机与错误分类，触发计划 §10 C1/C2/C3 风险与 §14 FV-R-04。

## Decision Drivers

- 单一权威：执行状态与错误分类已有平台唯一来源，FV 不得另立。
- 可逆性与影响面：状态词表一旦写进 `contracts/state-machines/*.yaml`（FVP2-04）即为破坏性变更源。
- 门禁可校验：裁决结果必须被 `architecture.rs` disjoint 断言与 xref 机器检查消费。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 替换 | 把 FV 态并入平台 11 态 | 单一词表 | 丢失引擎尝试/任务编排语义，违反 ARCH-014:658 |
| B 分层并存（选用） | FV 态定位为业务对象态/引擎尝试维度，单向映射到平台 Execution | 保留双方语义，映射可控可断言 | 需维护映射表 |
| C 各立 | FV 独立执行状态机权威 | 解耦 | 多头定义，正是被否的根因 |

## Decision

采 B：
1. （C1）FV `execution_status` 定位为**引擎尝试维度**，非平台 Execution；映射 `TIMEOUT → TIMED_OUT`、`RESOURCE_EXHAUSTED`/`INTERRUPTED → FAILED(+detail)`。
2. （C2）VerificationTask/Attempt 态声明为**业务对象态**，与平台 11 态并存但仅**单向映射**；不并入 11 态，不据 FV 另立执行状态机（依据 `MLT-ARCH-014:658`）。
3. （C3）不新建错误分类层；FV 错误码降为 `MLT-ARCH-014 §8.3` 的 FV 扩展表；同义码改名 `PERMISSION_DENIED → AUTHORIZATION_DENIED`、`OBJECT_NOT_FOUND → RESOURCE_NOT_FOUND`，幂等冲突沿用 `REVISION_CONFLICT`。
4. （C8）追溯矩阵一律带文档前缀命名空间 `FV-REVIEW-AC-nnn` / `FV-CORE2-AC-nnn`；FV 侧 ID 不进 `MLT-BASE-03` CAP 空间。
5. （C12）引擎接入时序：FV-P1 为 throwaway 探针，FV-P4/P5 定位为「核心契约验收后的下一阶段」（FV-IMPL-ADR-009）。
6. （C13）增量验证以 `MLT-FV-010` 为主文档，`MLT-FV-013` 的基线比较与全量回退降为其细化章节；未裁决前不建 `DependencyGraph`。
7. （C14）`MLT-FV-001 §17` 规划表已按实际交付系列修订（见其 §20 变更记录）。
8. （§9.4）`MLT-FV-ARCH-001 §12`/`§ARCH-002 §15` 裸 `ADR-00n` 已重编号为 `FV-ARCH-ADR-0nn`；`ADR-FV-*` 为 FV 权威决策段。

落地清单见 `docs/fv/registries/state-registry.yaml`、`docs/fv/registries/interface-registry.yaml`。

## Rationale

分层并存既不剥夺平台执行状态机的唯一权威（ARCH-014 §8.1），又保留 FV 引擎尝试与任务编排的正交语义；单向映射 + 架构断言使「两套词表」在机器层面可被证伪，而非仅靠文档约定。命名空间前缀消除 AC 同名不同义带来的追溯污染。

## Consequences

- FV-P2 状态机 YAML 的状态取值必须与 `state-registry.yaml` 逐字一致，不一致即红（FVP2-04）。
- FVP3-07 `modlattice-runtime/tests/architecture.rs` 新增 FV 态与平台 Execution 11 态互不重叠断言。
- 错误码改名后旧码 grep 为 0（FVP2-07）。

- **可逆性**：半可逆。词表与映射一旦进入契约文件即成为破坏性变更源，回退需同步撤 `state-registry.yaml` 与架构断言。

## Risks

映射到 `docs/adr/RISK-LEDGER.md` FV 承接登记：FV-R-04（状态词表固化）、FV-R-07（探针被误读为已具备证明能力）。

## Validation Evidence

FV-P0 docs-only，免代码验证理由如下并附登记证据：
- `docs/fv/registries/state-registry.yaml`（本阶段交付，owner 逐条登记）
- `docs/fv/registries/interface-registry.yaml`（C3 改名登记）
- `docs/plans/` 下 MLT-PLAN-FV-001（§9.1 命名空间表头注、§10 C1~C14、§9.4）
- 机器校验待 FV-P2/FV-P3（FVP2-04 逐字一致、FVP3-07 disjoint 断言）落地后回填 commit_id。

## Related Documents

MLT-ADR-026（工程落点）、MLT-PLAN-FV-001、MLT-ARCH-014、MLT-FV-CORE-001、MLT-FV-CORE-002、MLT-FV-010、MLT-FV-013、MLT-FV-009。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
