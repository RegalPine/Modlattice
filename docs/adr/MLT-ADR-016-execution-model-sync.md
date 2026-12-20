# MLT-ADR-016：执行模型——核心链全同步 trait 与 async 引入边界

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-016 |
| Title | 执行模型：核心链全同步 trait 与 async 引入边界 |
| Status | ACCEPTED |
| 决策负责人 | 阶段 1 决策负责人（凭 F6 证据批准） |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §4.4、MLT-IMPL-01 §5.2/§7.6、MLT-IMPL-02 §5/§14、MLT-IMPL-07 §5/§13、MLT-ARCH-006 §6 |
| 关联 POC | POC-01、POC-03、POC-06（阶段 1 F1/F6 复验） |

## Context

`MLT-IMPL-07` §5/§13 的 Capability Registry/Executor 示例签名使用 `async fn` + `#[async_trait]`；`MLT-IMPL-02` §5 的 crate 划分未声明执行模型；`MLT-ARCH-006` 亦未规定运行时形态。另一方面：

- POC-03 的 `poc/poc03-repo-port/src/lib.rs` 全部端口为**同步 trait**（`fn prepare(&mut self, ...) -> Result<RevisionId, DomainError>`），rusqlite(bundled) 亦为同步 API（ADR-004 主选结论）。
- POC-05 的 MCP 侧（`rmcp`）要求 async，但属**阶段 3** 协议边界。
- POC-06 已验证同步子进程 + 阻塞等待 + 超时取消可在无 async runtime 下真实工作。

因此阶段 1 面临执行模型选型：核心链（kernel/model/schema/repository/capability/application）是否引入 `tokio`。引入将使每个端口签名携带 `Send + Sync + 'async_trait` 盒装约束、并把 71→311 节点级的依赖面（ADR-004 依赖审查手法）带入领域内核；不引入则需为阶段 3 预留不破坏端口的适配位置。

## Decision Drivers

- 与 ADR-004 rusqlite 同步选型的连贯性（避免同步→异步包装扩散）。
- 领域内核零基础设施依赖（ADR-001 / IMPL-02 §5.2 依赖矩阵、architecture 测试强制）。
- 端口形状的长期稳定性：协议层 async 需求不得反向污染 Domain/Application 端口。
- 可测试性：同步断言无需 runtime 脚手架，Golden Project 用例可直接 `#[test]`。
- 可逆性：后续在边界引入 async 的成本低于把已铺开的 async 收敛回同步。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A. 核心链全同步 trait，async 仅在协议边界适配（采纳） | Domain/Application/Repository/Capability 端口一律同步 `fn`；阶段 3 的 MCP/REST Server 在其自身 crate 内用 runtime 适配（必要时 `spawn_blocking` 桥接） | 端口最简；rusqlite 零包装；kernel 依赖白名单可守；测试无 runtime 脚手架；与 POC-01/03/06 一致 | 若阶段 3 出现真正 IO 密集核心路径，需新增适配层（但端口不变） |
| B. 全链 async（引入 tokio 到 kernel 及以下） | 所有端口 `#[async_trait]` | 与 IMPL-07 示例形状逐字一致 | 依赖侵入领域内核；mock/测试成本上升；与 ADR-004 同步选型冲突；阶段 1 无任何并发 IO 需求 |
| C. 混合：core 同步 + 阶段 1 就建 async 适配 crate | 现在就写 adapter crate | 提前铺路 | 阶段 1 无消费者（IMPL-02 §14 将 cli/server 列 P1、IMPL-08 §2.2 不在范围），属空壳，违反 IMPL-02 §13 禁令 |

## Decision

### B02 现行完整 P0 边界（并发／取消尚待 B08／B09 验收）

核心领域、application、capability 与 Repository Port 保持同步 `fn`、对象安全、`Send + Sync`。Tokio／axum／rmcp 只在协议边缘和宿主入口；同步 PG 驱动内部的传递 Tokio 不构成核心直接 async API。声明侧审查全部 normal／dev／build／target 依赖及别名，源码侧覆盖完整交付成员。

并发调度与取消在本轮是 P0，不沿用阶段 1 的 P1 排除：admission 先于 `spawn_blocking`，业务／租户／载荷／排队预算有界，许可持至实际任务结束，查询／取消保留控制额度。同步从 PENDING、异步从持久化 ACCEPTED 开始且复用同一 execution_id；所有迁移遵守现有十一态及 CAS，取消只有进程树真正回收后才完成。B03／B08／B09 需补真实原子提交、持久受理和进程测试，不能因同步 trait 已验证而宣称这些能力完成。

### 阶段 1 历史裁决

**阶段 1 全链采用同步 trait，不引入 `tokio`/`async-std`/`futures` 运行时依赖**，具体口径：

1. `modlattice-kernel/-model/-schema/-repository/-storage-sqlite/-capability/-application/-runtime` 的公开端口一律同步 `fn`，trait 对象边界统一 `Send + Sync`（保证上层可跨线程移动，但不承诺 async）。
2. `MLT-IMPL-07` §5/§13 的 async 示例签名按**语义等价**转录为同步形状（`MLT-ADR-016` 记录该映射，语义、状态机、字段不变）：
   `trait CapabilityHandler: Send + Sync { fn capability_id(&self) -> &str; fn execute(&self, ctx: &ExecutionContext, input: CapabilityInput) -> Result<CapabilityOutput, CapabilityError>; }`；`CapabilityRegistry`（register/discover/resolve）与 `CapabilityExecutor`（execute）同为同步。
3. async 仅在**协议边界**（阶段 3 的 MCP/REST，阶段 7 的 Server）引入，且必须落在独立适配器 crate，不得使 `modlattice_*` 核心端口出现 `async fn`。
4. 本决策收口 `MLT-IMPL-07` §18 前两项待验证事项中的「执行模型形态」一项；「并发调度与取消」仍按 IMPL-07 保持 P1，阶段 1 只做「未开始可取消」与超时上抛留痕。

## Rationale

同步端口与 ADR-004 已 ACCEPTED 的 rusqlite 主选、POC-03 已实测的 trait 形状直接连贯（M0 评审 §4.1 允许继承的输入）；阶段 1 交付物（IMPL-08 TaskFlow 闭环）无并发 IO 需求，async 只会把运行时依赖推入领域内核并破坏 ADR-001 的依赖纪律。选项 C 因 `IMPL-02` §13 明禁空壳 crate 被排除。保留 `Send + Sync` 使阶段 3 可用 `spawn_blocking` 无损桥接，故该决策不削弱后续演进。

## Consequences

- 阶段 1 F1 的 `[workspace.dependencies]` **不含** tokio；`scripts/deps-check.py` 增加「核心 crate 不得依赖 async runtime」禁令。
- 阶段 3 协议适配器需自建 runtime 并处理同步端口桥接，属新增适配层而非端口改造。
- F6 的 `CapabilityExecutor` 流水线为同步串行（ACCEPTED → 解析版本 → 输入校验 → 幂等 → 授权 → Handler → 落库 → Evidence）。
- 协作式取消（`CANCEL_REQUESTED` 的中间态推进）在阶段 1 不落地，登记为 P1；十一态词表仍完整转录（ARCH-014 §8.1）。
- **可逆性**：半可逆。端口签名从同步改异步是机械但面宽的改动（所有实现与测试同步跟进），故必须在 F1 之前定案，不可中途切换。

## Risks

- 阶段 3 若发现协议层需流式/长连接语义，同步端口需引入回调或通道，可能侵蚀本决策 → 通过「async 限协议边界 + `Send + Sync` 边界」缓解，届时以新 ADR 记录。
- 映射 `RISK-LEDGER.md` **R-1**（执行状态第四套未裁决）：本决策不新增执行态，超时/取消一律映射到 ARCH-014 §8.1 既有态，纪律与 POC-03/POC-06 一致。
- 映射 **R-6**：性能基准属实施承接项，阶段 1 仅出相对基准。

## Validation Evidence

- 基线代码：`poc/poc03-repo-port/src/lib.rs`（同步端口形状 + 状态机，111 项 workspace 测试全绿的组成部分）
- 基线报告：`poc/reports/poc03-repository-traceability.md`、`poc/reports/poc01-domain-core.md`、`poc/reports/poc06-workspace-exec-spike.md`
- 阶段 1 复验（F6 已完成，commit `ec85794`，execution_id `EXEC-ec85794-07783-134958`，
  **755 passed / 0 failed**）：
   1. **声明侧无 async 运行时**：`modlattice/Cargo.toml` 的 `[workspace.dependencies]` 不含
     `tokio`/`async-std`/`futures`；`scripts/deps-check.py` 第 6 步逐 crate 扫第三方禁词，结论行
     「核心链无 async/DB/协议依赖」，8 个成员 crate 的外部依赖清单里没有任何运行时库。
   2. **源码侧双锁**：`modlattice-runtime/tests/architecture.rs::kernel_source_contains_no_infrastructure_identifiers`
     （禁词表含 `tokio`、`async-trait`）与 `domain_crates_do_not_depend_on_infrastructure` → ok。
   3. **同步端口形状确实可用且可跨线程移动**：`CapabilityHandler`/`CapabilityRegistry`/
     `CapabilityExecutor` 均为同步 `fn` + `Send + Sync`；`modlattice-runtime/tests/integration.rs` 的
     `concurrent_same_key_calls_produce_exactly_one_side_effect` 用 `std::thread` + `Arc<dyn …>`
     6 线程并发调用同一执行器（无 runtime 脚手架）→ ok，证明「不引 async 也能真实并发」这一
     前提成立，而非只是没有测到。
   4. **流水线为同步串行**：`executor.rs::success_walks_pending_authorized_running_and_records_evidence`
     断言状态轨迹顺序与证据落账；全同步链路 25 例跨 crate 用例跑真实 SQLite。
- 本决策收口 IMPL-07 §18 第一项「执行模型形态」；**第二项「并发调度与取消」仍为 P1**：
  阶段 1 只落地「未开始可取消」（`cancellation_before_start_is_recorded_as_rejected_not_cancelled`）
  与 Handler 自报超时上抛（`handler_reported_timeout_becomes_timed_out`），
  `CANCEL_REQUESTED` 的协作式中间态推进未实现（端口 `CancellationSignal` 已预留）。
- 台账：`docs/adr/index.md`、`modlattice/docs/implementation/F6-evidence.md`

## Implementation Evidence

`modlattice/docs/implementation/B02-evidence.md` 记录完整成员双锁和协议／同步驱动直接依赖边界；上方 F6 证据只证明当时同步执行机制，不覆盖完整 P0 调度／取消。

## Related Documents

ADR-001（模块化单体与依赖方向）、ADR-004（rusqlite 同步主选）、ADR-005（能力入口收敛）、ADR-010（执行 11 态）；MLT-IMPL-02、MLT-IMPL-07、MLT-ARCH-006。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
