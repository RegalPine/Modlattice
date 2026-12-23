# MLT-ADR-013：REST、CLI 与 MCP 契约

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-013 |
| Title | REST、CLI 与 MCP 契约 |
| Status | ACCEPTED（统一错误／状态／契约方向；真实三协议业务接线未完成） |
| 历史 PoC 状态 | DEFERRED |
| 决策负责人 | 阶段 7 实施评审 |
| 日期 | 2026-12-20 |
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

### B02 现行范围
ACCEPTED 只覆盖既有错误／状态／契约方向及 B01 明确失败行为。未接线入口不得固定返回 ACCEPTED／SUCCEEDED；真实三协议同能力、可信身份、有界受理、取消、重启回读由 B03／B08 完成。Embedded stdio 和 Remote MCP 均为完整 P0，见 ADR-022。请求 actor_id／roles／tenant_id 不是可信身份；全局幂等键冲突必须先授权，跨租户不泄露详情。

### 阶段 7 历史裁决
**阶段 7 推进 ACCEPTED**。ARCH-014 已完整定义三契约统一适配架构，阶段 1 的 `modlattice-capability` 与 `modlattice-kernel` 已落地 17 码错误基线、11 态执行状态机、`CapabilityError` 三层正交错误模型，为三契约适配提供了充分代码证据。

### 已冻结决策

1. **错误映射三契约共用件**（已在 `modlattice-capability::error` 落地）：`CapabilityErrorKind` 九分类 → `code::` 17 码稳定映射 → 适配层负责投影到 HTTP 状态码 / CLI 退出码 / MCP 错误负载。映射点唯一，各协议不得自带。
2. **Schema 方向唯一**（ARCH-014 §3.1）：Capability Definition 的 `input_schema` / `output_schema` 是三契约的权威来源；REST 生成 JSON Schema → OpenAPI，CLI 生成 `--help`，MCP 生成 `inputSchema`，同源派生不得反向。
3. **REST 资源模型**（ARCH-014 §4）：按领域能力组织 API 资源（Requirement/Model/Schema/Prototype/Generation/Project/Verification/Execution），路径版本化 `/api/v1/...`，长操作 202 Accepted + 轮询。
4. **CLI 命令面**（ARCH-014 §5）：统一根命令 `modlattice`，命令分组体现领域能力；Embedded Mode 直连本地 Core Runtime 经 Capability Executor 执行；`--output human|json|markdown` 三模式；14 种退出码反映真实执行结果。
5. **Output Schema**：与 Input Schema 同源，由 Capability Definition 的 `output_schema` 派生，三契约共享。
6. **幂等键传递**：REST 通过 `Idempotency-Key` 请求头；CLI 通过 `--idempotency-key` 参数；MCP 通过 input 内的 `_idempotency_key` 字段。统一映射到 `CapabilityExecutionRequest`。
7. **身份注入**：REST 从 Authorization header / API key 提取；CLI 从安全存储凭据或环境变量提取；MCP 从传输层上下文提取。最终由适配层构建可信 `ExecutionContext`，客户端提供的身份字段不得直接作为可信上下文（ARCH-014 §3.3）。
8. **错误码稳定性**：17 码基线（`modlattice-kernel::error::code`）一经冻结不得删除或改义；新增码须经 ADR 登记；适配层可增加协议专用码但同一语义不得采用不同码。
9. **契约一致性测试**：同一 Capability 经 REST/CLI/MCP 三入口必须产生相同业务语义（ARCH-014 §7.2），由 `tests/tri_contract_consistency.rs` 断言。

   > **实测注（2026-12-23，主计划阶段 1 附带修正）**：本条冻结的是「三入口一致性必须由测试强制」这一决策本身，
   > 但仓内**从未存在**名为 `tests/tri_contract_consistency.rs` 的文件（`git log --all --name-only` 无该路径）。
   > 实际强制由 B08 交付的五个 tracked 用例分担：`modlattice/crates/modlattice-local/tests/cli_rest_parity.rs`、
   > `modlattice/crates/modlattice-local/tests/rest_genuine_flow.rs`、`modlattice/crates/modlattice-rest/tests/api_contract_flow.rs`、
   > `modlattice/crates/modlattice-mcp/tests/stdio_process_flow.rs`、`modlattice/crates/modlattice-mcp/tests/remote_mcp_flow.rs`
   > （按真实用例名登记于 `docs/adr/RISK-LEDGER.md` R-3，已 CLOSED）。原句按 §16「历史不回写」保留，
   > 该文件名已由 `modlattice/scripts/evidence-paths-check.py` 的 `stale-assertion` 豁免登记，
   > 且判定器强制该豁免逐条落到上面仍存在的 tracked 文件上。

### 原 DEFERRED 子项处置

| 子项 | 处置 |
|---|---|
| REST 资源模型与版本化策略 | ✅ 已冻结（第 3 条） |
| CLI 命令面与双模输出 | ✅ 已冻结（第 4 条） |
| Output Schema | ✅ 已冻结（第 5 条） |
| 幂等键表达 | ✅ 已冻结（第 6 条） |
| 身份与权限上下文注入 | ✅ 已冻结（第 7 条） |
| 错误码稳定性契约 | ✅ 已冻结（第 8 条） |
| 契约一致性测试套件 | ✅ 已冻结（第 9 条） |

## Rationale

POC-05 的 4 项 `tests/error_mapping.rs` 与 4 项 `tests/roundtrip.rs` 只覆盖 MCP 一条入口的输入侧与错误侧；REST 与 CLI 在阶段 0 无任何代码（IMPL-01 §10.2 明确 API/CLI 属后续阶段）。以单侧证据裁决三契约形态正是 ARCH-000 §7 约束 8 所禁止的「未验证方案写成既成事实」，故 DEFERRED 是唯一合规状态。

## Consequences

- 阶段 7 开始建设三契约适配层，以本记录的九条冻结决策为契约依据。
- REST/CLI/MCP 适配器必须引用 `modlattice-kernel::error::code` 的稳定码，不得自带字面量。
- 适配层只负责协议解析与结果序列化，领域业务规则统一经 `CapabilityExecutor` 执行。
- 三契约一致性由架构测试强制（`tests/tri_contract_consistency.rs`；实测落点见上文决策第 9 条的 2026-12-23 注）。
- **可逆性**：**可逆**。本 ADR 冻结的是契约方向与映射规则，具体框架选型（HTTP 框架、CLI 解析库）由独立 ADR 管理，不影响领域语义。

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

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 关联 B01 止血回归与 B02 完整依赖双锁。该报告不证明 REST／CLI／MCP 真业务已交付；POC-05 的历史 DEFERRED 不改写，B08 必须补真实协议往返。

## Related Documents

- 规范：MLT-ARCH-015 §5.3、§11.2/§11.3、§4.4；MLT-ARCH-014（三契约适配架构）；MLT-14-01 §9.3（L1 错误分类权威）；MLT-ARCH-014 §8.3（L2 错误码权威）；MLT-IMPL-01 §10.2。
- ADR：MLT-ADR-006（Agent 与 MCP 接入，PROPOSED）、MLT-ADR-002（错误分类与身份）、MLT-ADR-005（能力执行边界）、MLT-ADR-010（追溯与 Evidence）、MLT-ADR-012（Local/Server 部署结构）。
- 风险：RISK-LEDGER R-005 / R-004 / R-4（能力域口径）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（框架选型由独立 ADR 管理，本记录约束契约方向）
