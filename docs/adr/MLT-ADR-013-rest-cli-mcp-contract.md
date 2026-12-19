# MLT-ADR-013：REST、CLI 与 MCP 契约

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-013 |
| Title | REST、CLI 与 MCP 契约 |
| Status | DEFERRED（阶段 0 无 REST/CLI 代码证据；仅 MCP 侧得到局部机制证据，**不得推进 ACCEPTED**） |
| 决策负责人 | —（未批准，留阶段 3） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §5.3/§11.2、MLT-ARCH-014（统一 API/CLI/MCP 适配架构）、MLT-14-01、MLT-IMPL-01 §4/§10.2 |
| 关联 POC | POC-05（仅触达 §11.2 第 6/10 项的错误侧） |

## Context

ARCH-015 §4.4 把 MLT-ADR-013 的决策范围列为「REST、CLI 与 MCP 契约」，对应 MLT-ARCH-014 的三契约统一适配层：同一领域能力须经 REST、CLI、MCP 三条入口暴露，且口径（参数 Schema、错误码、分页/流式、幂等、身份上下文）必须一致，否则入口之间能力漂移（与计划 §14 R-4「能力域口径多套并存」同源，且使 R-005「MCP 工具设计失控」失去可比较的基准）。

阶段 0 的分级原则（IMPL-01 §10.2 / 计划 §C2）不允许实现任何 API/CLI 产品件，POC-05 也只覆盖 §11.2 十项中的 4 项。因此本 ADR 在阶段 0 **不具备裁决条件**：REST 与 CLI 侧零代码证据，MCP 侧仅有输入 Schema 映射与错误映射的局部证据（Output Schema、身份上下文、审批、执行记录均未触碰）。

登记本记录的目的仅是：把已获得的、可复用的契约起点固定下来，避免阶段 3 从零发现契约漂移点。

## Decision Drivers

三契约能力口径一致性（计划 §14 R-4）、工具面可比较且不膨胀（R-005）、错误码可追溯到 L1 分类与 L2 码、Schema 单一来源、不越权裁决阶段 3 事项、不引入未验证既成事实（ARCH-000 §7 约束 8）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| 契约由领域类型单向前派生（OpenAPI / JSON Schema / CLI help 同源） | 以领域参数类型与返回类型为唯一真源 | 与 POC-05 实测的「领域类型 → JSON Schema」方向一致，漂移面最小 | 需要阶段 3 验证三方向生成都可行（尤其 CLI 的人机工程无法纯派生） |
| 先写线上契约（OpenAPI/MCP 描述）再反向生成领域类型 | 契约先行，便于外部协作 | ❌ 与 ARCH-015 §5.3「不得把 SDK 内部结构当领域模型」冲突，且使线上 JSON 直接成为领域模型成为可能 | — |
| 三契约各自独立实现 | 短期最快 | ❌ 必然漂移，R-4（能力域口径）与 R-005（工具面失控）同时命中 | — |
| 阶段 0 即裁决契约形态 | 直接 ACCEPTED | 表面减少后续工作 | ❌ REST/CLI 零证据，违反 §14.1 与 §4.2，本 ADR 拒绝 |

## Decision

**本 ADR 不做契约决策**，阶段 0 仅登记两条已具证据的起点与一份 DEFERRED 清单：

1. **错误映射可作为三契约共用件**：POC-05 已在 `poc/poc05-agent-mcp-spike/src/edge.rs::to_error_data` 落地「11 类 L1 分类 → 协议错误码」的**唯一映射点**，并把领域 `code`/`category`/`path` 随错误负载返回。该映射与具体协议解耦（同表可映射为 HTTP 状态码与 CLI 退出码），是阶段 3 三契约错误统一的可复用起点。
2. **Schema 方向唯一**：POC-05 证明「领域参数类型 → JSON Schema → 线上声明」在 Rust 侧可自动化，且 `tools/list` 声明与领域投影可被断言逐项相等。此约束应同样作用于 REST/CLI 侧（同源派生），但**尚未验证**。

**DEFERRED 子项（全部留阶段 3）**：REST 资源模型与版本化策略；CLI 命令面与人机/机器可读（`--json`）双模输出；三契约的 Output Schema 与分页/流式/长任务语义；幂等键与并发冲突（409 类）表达；身份与权限上下文在三契约的等价注入；错误码对外稳定性契约与演进规则；契约一致性测试套件设计（同一 Capability 三入口等价断言）。

## Rationale

POC-05 的 4 项 `tests/error_mapping.rs` 与 4 项 `tests/roundtrip.rs` 只覆盖 MCP 一条入口的输入侧与错误侧；REST 与 CLI 在阶段 0 无任何代码（IMPL-01 §10.2 明确 API/CLI 属后续阶段）。以单侧证据裁决三契约形态正是 ARCH-000 §7 约束 8 所禁止的「未验证方案写成既成事实」，故 DEFERRED 是唯一合规状态。

## Consequences

- 阶段 1 不产出任何 API/CLI/MCP 契约件；本记录仅约束后续设计不得反向把线上结构当领域模型。
- 阶段 3 设计三契约时须以本记录的 DEFERRED 清单为检查表，逐项给出证据后才可推进 ACCEPTED。
- 与 MLT-ADR-006（Agent 与 MCP 接入）耦合推进，避免 MCP 先行冻结导致 REST/CLI 追赶式变形。
- **可逆性**：**可逆**。本 ADR 未对任何契约形态作出承诺，仅登记机制起点；`to_error_data` 是 PoC 内部函数，未进入任何对外资产格式。

## Risks

- **R-005**（MCP 工具设计失控）：若 MCP 工具面与 REST 资源面不同源，工具数量膨胀将失去可比较基准；阶段 0 仅得到 MCP 侧 2 个工具的薄投影证据。
- **R-004**（Agent 越过领域边界）：契约层若无统一入口，MCP 与 REST 可能长出两套参数校验；本 ADR 通过「同源派生」方向予以约束但未证明。
- **R-4**（能力域/测试分层口径多套并存）：本 ADR 的主题本身就是该未决项的一部分，阶段 0 **仅登记不裁决**，契约真源待阶段 3 与 MLT-IMPL-07 口径对齐后确定。
- 追溯链：错误码跨边界留存已有证据（归 MLT-ADR-010 / POC-03 管辖），调用级执行记录仍悬空。

## Validation Evidence

- 已有部分证据：`poc/poc05-agent-mcp-spike/src/edge.rs`（`to_error_data` 唯一映射点）、`poc/poc05-agent-mcp-spike/tests/error_mapping.rs`（4 项）、`tests/roundtrip.rs`（4 项）。
- 验证报告：`poc/reports/poc05-agent-mcp-spike.md` §4.2、§4.3、§6（明确列出未验项）。
- 复现命令：`bash poc/scripts/check.sh`。
- commit_id：d1d5825。
- 免验证理由：**不适用**——本 ADR 保持 DEFERRED 正是因为 REST/CLI 侧证据缺失；批准时必须补录三契约一致性测试的实际证据位置。

## Related Documents

- 规范：MLT-ARCH-015 §5.3、§11.2/§11.3、§4.4；MLT-ARCH-014（三契约适配架构）；MLT-14-01 §9.3（L1 错误分类权威）；MLT-ARCH-014 §8.3（L2 错误码权威）；MLT-IMPL-01 §10.2。
- ADR：MLT-ADR-006（Agent 与 MCP 接入，PROPOSED）、MLT-ADR-002（错误分类与身份）、MLT-ADR-005（能力执行边界）、MLT-ADR-010（追溯与 Evidence）、MLT-ADR-012（Local/Server 部署结构）。
- 风险：RISK-LEDGER R-005 / R-004 / R-4（能力域口径）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 3 契约落地时更新本记录并补录证据，而非另造编号）
