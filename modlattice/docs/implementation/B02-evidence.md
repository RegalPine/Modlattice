# B02 治理、依赖双锁与实施环境预检证据

## 范围与当前结论

- 批次状态：IN_PROGRESS；环境总结果 BLOCKED，不表示完整 P0 完成。
- 本次实际预检时间：2026-12-20T07:10:26.307881+00:00，macOS-26.7.3-arm64。
- 基础 HEAD：`57de93d2a0ccef298915d980955bad66c6010ce9`；以下为未提交工作树结果，不声明外部 CI／远端部署。
- B01 已完成止血；其临时 fail-closed 的 P0 入口须由 B03～B12 替换。完整范围仍包含 Local／Server／PG／Web／Tauri／CLI／REST／Embedded 与 Remote MCP、真实生成／增量／恢复／M8。
- 本报告是实施证据，不修改缓存中的交付 Spec，也不回写历史 PoC／阶段 1 当时事实。补充原始门禁日志位于 `modlattice/target/gate/`（本地材料，不视为远端 CI）。

## r2 现行更新（2026-12-21）——以下正文保留当时事实，本节为现行口径

本文件是 B02 的**历史证据**，正文不回写。但其中四项已与当前实现不符，按事实逐项标注（B12-0 治理对齐项）：

1. **PostgreSQL 全栈已移除（SUPERSEDED）**：下文「同步 PostgreSQL 最小实施」整节、命令表中
   `cargo test -p modlattice-storage-postgres`、`cargo clippy -p modlattice-storage-postgres`、
   `cargo run -p modlattice-storage-postgres --example preflight` 三行，以及预检对账表的
   「PG 17／TLS／池耗尽」行均为历史归档。`environment-check.py` 已无 `postgres17_tls_pool` 检查项，
   **PG 不再参与环境总结果的 BLOCKED 构成**。决策见 ADR-014「存储收敛决策」与 RISK-LEDGER §R-2／R-9。
2. **双锁计数现行值**：workspace members **22**（21 个平台 crate ＋ `examples/taskflow`），
   `modlattice-runtime/tests/architecture.rs` 的 `CRATES` **21**、`INFRA` **9**（正文记的 23／22／10 为当时值）。
3. **`remote_mcp_lifecycle` 已不再写死 NOT_EXECUTED**：现由预检直接执行 B08 交付的
   `cargo test --locked -p modlattice-mcp --test remote_mcp_flow` 并按真实退出码报告；本轮实测
   **PASSED（2 passed／0 failed）**。预检总结果仍为 **BLOCKED**，构成变为
   `node22`（本机 v24.13.0）＋ `linux_bwrap_namespace_mount`（非 Linux）＋ `tauri_native_window`（无图形会话）三项。
4. **`tauri_native_window` 原因文本已更正**：B11 已交付 Desktop 原生装配与 `scripts/desktop-gate.py`
   真实编译门禁，旧原因「原生宿主尚未接入」失真；现表述为「编译门禁不能证明真实窗口已启动／连接／操作／退出」，
   状态仍诚实 `NOT_EXECUTED`。
5. **批次完成度**：本文末句「B03～B12 尚未完成」已被后续批次推翻——B03～B09 已交付，B10 作废，
   B11 三切片已交付但整批未完成，B12 未开始；权威现状见 RISK-LEDGER §现行实施事实。

## 已落地的治理与双锁

根 `docs/adr/index.md` 唯一登记双目录：根 ADR-019（模板引擎）／020（Journal）保留；实施目录原 019／020 重编号为 021（rmcp 冻结）／022（Embedded 与 Remote P0），正文、引用与历史映射同步。实施 006 明确为有主记录的 IMPLEMENTATION_SUPPLEMENT。023／024 仅预留，尚未建档，分别留 B05 处理能力映射／类型统一。

009／013 的 ACCEPTED 限于已测机制，历史 PoC DEFERRED 保留且独立关联后续证据；015 收回阶段 7 宽泛 ACCEPTED，当前 DEFERRED；020 内存 Journal 决策 SUPERSEDED，不表示 JSONL 生成接线完成。011／014／016／018 分开现行边界与历史裁决：可信身份、同步 PG、完整 P0 调度／取消、类型全集均未借历史证据冒称交付。

xref 不再以章节 split 下标假设结构完整；诊断缺／重复章节、双目录重号、无效 supplement 主记录、空实施报告、失效证据路径、台账与 ARCH-015 精确编号集合差异。同数量错编号不能通过，POC-04～06 历史分级不能被后续 ACCEPTED 覆盖。

声明侧覆盖所有 23 个 workspace 成员，检查 normal／dev／build／target 及依赖别名；源码侧覆盖 22 个平台 crate。协议不得绕过 application，repository 不反向依赖 adapter／generation／workspace，security／traceability 受限依赖；rmcp／schemars 仅 MCP 边缘，直接 Tokio 仅协议／宿主，同步驱动的传递 Tokio 不构成核心 async API。登记 runtime→generation／workspace／prototype 装配边。

## 同步 PostgreSQL 最小实施（历史归档：该 crate 已随存储收敛 SQLite-only 删除）

`PostgresPool::connect` 已替换假成功：真实建立池并执行 SELECT 1；强制 TLS Require，使用系统信任链／可选 CA，保持证书和主机名验证；DSN Debug 脱敏，错误保留驱动／池／TLS 原始原因。默认池 16、获取 2 秒、statement timeout 5 秒，普通业务最多 14，2 额度留控制操作。租约释放先归还连接再归还额度。

Cargo.lock 实际锁定：postgres 0.19.15、r2d2 0.8.10、r2d2_postgres 0.18.2、postgres-native-tls 0.5.3、native-tls 0.2.18；rmcp 精确 3.16.0，启用 transport-io／transport-streamable-http-server／transport-streamable-http-client-reqwest。

新增只读 `modlattice-storage-postgres/examples/preflight.rs`：环境传入 DSN／可选 CA，不写命令参数，校验 PG 17、pg_stat_ssl、SQL 超时、业务额度耗尽、控制连接、全池耗尽有界及释放回读。缺 DSN 非零退出。本机尚未连到 PG 17，不能将本节编译和负例作为真连库／TLS／池耗尽通过证据。

## 本次已执行命令与结果

命令从仓库根执行（cargo 均使用 `--manifest-path modlattice/Cargo.toml`，或脚本在 workspace 内执行）：

| 命令／范围 | 实际结果 | 证明边界 |
|---|---|---|
| `python3 -m unittest discover -s poc/scripts/tests -p 'test_*.py'` | 14 passed，退出 0 | 正向夹具、缺／重复章节、历史分级、重号、目录集合、无效／空实施证据与 supplement |
| `python3 -m unittest discover -s modlattice/scripts/tests -p 'test_*.py'` | 纳入本次完整核心门禁，退出 0（包括新增完整 CORE SDK 子测试） | evidence／deps／environment 脚本，不是产品验收 |
| `python3 modlattice/scripts/deps-check.py` | 23 成员全部通过，退出 0 | 声明侧直接边，不是第三方全部传递依赖实测 |
| `cargo test --locked -p modlattice-runtime --test architecture` | 34 passed，0 failed／ignored，退出 0 | 完整源码边界，不证明业务链完成 |
| `cargo test -p modlattice-storage-postgres` | 9 passed，0 failed／ignored，退出 0 | 5 池负例／配置测试＋4 原租户机制测试；未连 PG 17 |
| `cargo clippy --locked -p modlattice-storage-postgres --all-targets --all-features -- -D warnings` | 退出 0 | 同步池和预检 example 编译／lint |
| `cargo fmt --all` | 退出 0 | 格式化，不是业务验收 |
| `git diff --check` | 退出 0 | 空白检查，不是功能证据 |
| `python3 modlattice/scripts/environment-check.py` | BLOCKED，退出 1 | 真实环境缺口，不降级跳过后通过 |
| `cargo run --locked -p modlattice-storage-postgres --example preflight` | BLOCKED：未配置 DSN，退出 1 | 缺配置不会假成功，真连库仍未执行 |

补齐报告与 ADR-020 实施批次后，真实 xref 检查 27 份文件／21 个主 ADR 已退出 0；随后 `bash modlattice/scripts/check.sh` 完整复跑退出 0，fixtures／xref／fmt／Clippy `-D warnings`／workspace 测试／check／doc／deps 均通过当前脚本。该次测试日志生成 CI-evidence，execution_id=`EXEC-57de93d-84478-071904`，1733 条用例中 1732 passed、0 failed（其余不是已通过用例）。rustdoc 仍有 13 项断链警告；当前脚本尚未将这些警告提升为失败，不能据此宣布 B12 严格 rustdoc 门禁通过。

## 同次环境预检输出对账

`environment-check.py` 输出 schema_version=1，scope=B02_environment_not_P0_acceptance；每个实际命令保留退出码和原始 stdout＋stderr 字节 SHA-256。

| 检查 | 当前结果 | 原始输出摘要／未执行原因 |
|---|---|---|
| rustc | PASSED：1.99.1 | 55cd0529c005d3f62869ea6e2271bfa9d5196f56dc65a8be00a371af114a4a98 |
| cargo | PASSED：1.99.1 | 5ce50aa0f3c57dc4f4d374fbfb06ca9ca0d86dce8d7bdc81c582dd4827c17c47 |
| Node 22 | BLOCKED：当前 v24.13.0 | 3ebea09fcbed81499165f8bb4d650d8307e4a759136e5411b9a726504b8fc2ac |
| npm | PASSED：11.6.2 | 6652f34fa7bd3c33105c7b13666aee5fab7bc2918c24aea60d213e26f08cb468 |
| rmcp features compile | PASSED，cargo check --locked -p modlattice-mcp 退出 0 | 853b7eb549c2e23dbecae8a77a01ba7225d0d51b09f2c21f0f89b2f73f7eb406 |
| Remote MCP 生命周期 | （历史）NOT_EXECUTED → **现行 PASSED** | 当时记「B08 真握手／会话／授权／能力往返未接线」；B08 已交付 `remote_mcp_flow.rs`，预检现直接跑该用例（见文首 r2 更新第 3 条） |
| PG 17／TLS／池耗尽 | （历史）BLOCKED → **已从预检移除** | 预检项 `postgres17_tls_pool` 随 storage-postgres 删除；不保存或输出秘密的纪律保留 |
| Linux bwrap namespace／mount | BLOCKED | 当前不是 Linux，不能以 Local 受控进程替代 |
| Tauri CLI | PASSED：tauri-cli 2.12.3（仅工具检测） | becbccd11371a36c5a61c178a507599512189ee6fde281d1100488a11aa70f8f |
| Tauri 原生窗口 | （历史）NOT_EXECUTED，原因文本已更正 | 旧记「B11 原生宿主尚未接入」；现记「CLI 存在与 desktop feature 编译均不能证明真实窗口已启动／连接／操作／退出」（见 r2 更新第 4 条） |

## 门禁与剩余出口

`modlattice/scripts/check.sh` 纳入两组 fixtures 和真实 xref；显式 `MODLATTICE_REQUIRE_P0_ENV=1` 时要求环境预检，缺项／未执行非零退出。默认脚本仅本地核心门禁，最终提示明确不等于完整 P0。B12 必须独立取得前端、Linux Server／PG／隔离、三平台 Desktop／Local、全 GT／GP-E01～18／浏览器及重启恢复证据。

B02 仍需：PG 17 真连库、证书正反例与池耗尽实测；可复现 Node 22；原生 Tauri 窗口／Linux 环境预检。B03～B12 尚未完成；不将环境 BLOCKED、NOT_EXECUTED 或历史报告标为当前通过。未修改用户全局配置，未提交／推送／设置 remote／部署外部服务。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：留了基础 HEAD 与一次 evidence.py 输出的运行编号 `EXEC-57de93d-84478-071904`，但没有 `commit_id` 字段、也没有可与运行台账对账的执行记录。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `57de93d2a0ccef298915d980955bad66c6010ce9` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
