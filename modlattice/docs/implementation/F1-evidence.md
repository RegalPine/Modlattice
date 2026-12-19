# F1 测试证据：Cargo Workspace 与工程骨架

- execution_id：`EXEC-44a52b6-39380-052334`
- commit_id：`44a52b6`
- timestamp：`2026-12-19T05:23:34Z`
- 工具链：`cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin`
- `cargo test --workspace` 汇总：34 passed / 0 failed

## 按 crate 汇总

| crate | test_suite | 用例数 | ok | FAILED | ignored | test_status |
|---|---|---:|---:|---:|---:|---|
| `modlattice-application` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-capability` | 全套件合计 | 6 | 6 | 0 | 0 | PASSED |
| `modlattice-kernel` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |
| `modlattice-model` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-repository` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |
| `modlattice-runtime` | 全套件合计 | 13 | 13 | 0 | 0 | PASSED |
| `modlattice-schema` | 全套件合计 | 2 | 2 | 0 | 0 | PASSED |
| `modlattice-storage-sqlite` | 全套件合计 | 3 | 3 | 0 | 0 | PASSED |

## 逐条用例

| commit_id | crate | test_suite | execution_id | test | test_status | timestamp | 失败详情 |
|---|---|---|---|---|---|---|---|
| `44a52b6` | `modlattice-application` | `units` | `EXEC-44a52b6-39380-052334` | `error::tests::category_and_code_pass_through_unchanged` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-application` | `units` | `EXEC-44a52b6-39380-052334` | `error::tests::display_keeps_stable_pair_and_adds_context` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `units` | `EXEC-44a52b6-39380-052334` | `status::tests::authorized_denied_never_becomes_handler_failure` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `units` | `EXEC-44a52b6-39380-052334` | `status::tests::rejected_terminal_lock_reports_conflict` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `units` | `EXEC-44a52b6-39380-052334` | `status::tests::status_vocabulary_is_reused_not_invented` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `units` | `EXEC-44a52b6-39380-052334` | `status::tests::terminal_states_have_no_successors` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `execution_status_contract` | `EXEC-44a52b6-39380-052334` | `public_vocabulary_exposes_exactly_eleven_states` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-capability` | `execution_status_contract` | `EXEC-44a52b6-39380-052334` | `illegal_transition_carries_locatable_code` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-kernel` | `units` | `EXEC-44a52b6-39380-052334` | `error::tests::category_vocabulary_is_reused_not_invented` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-kernel` | `units` | `EXEC-44a52b6-39380-052334` | `error::tests::external_projection_ignores_human_text` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-kernel` | `units` | `EXEC-44a52b6-39380-052334` | `error::tests::stable_codes_do_not_collide` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-model` | `units` | `EXEC-44a52b6-39380-052334` | `layer::tests::layer_serde_round_trip_is_stable` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-model` | `units` | `EXEC-44a52b6-39380-052334` | `layer::tests::layer_vocabulary_is_four_and_stable` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-repository` | `units` | `EXEC-44a52b6-39380-052334` | `state::tests::only_prepared_can_commit` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-repository` | `units` | `EXEC-44a52b6-39380-052334` | `state::tests::rejected_revision_is_terminal` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-repository` | `units` | `EXEC-44a52b6-39380-052334` | `state::tests::state_vocabulary_is_stable` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `units` | `EXEC-44a52b6-39380-052334` | `config::tests::data_layout_follows_adr014` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `units` | `EXEC-44a52b6-39380-052334` | `config::tests::empty_data_dir_is_rejected` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `units` | `EXEC-44a52b6-39380-052334` | `config::tests::zero_busy_timeout_is_rejected_before_any_connection_attempt` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `public_api_is_curated_at_crate_root` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `application_depends_on_neither_runtime_nor_sqlite` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `runtime_does_not_host_schema_execution_components` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `kernel_depends_on_no_other_modlattice_crate` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `every_member_crate_carries_real_responsibility` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `kernel_source_contains_no_infrastructure_identifiers` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `repository_port_does_not_reference_the_sqlite_adapter` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `domain_crates_do_not_depend_on_infrastructure` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `domain_crates_do_not_depend_on_application_or_runtime` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-runtime` | `architecture` | `EXEC-44a52b6-39380-052334` | `dependency_graph_is_acyclic` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-schema` | `units` | `EXEC-44a52b6-39380-052334` | `validation::tests::not_executed_is_never_reported_as_passed` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-schema` | `units` | `EXEC-44a52b6-39380-052334` | `validation::tests::status_vocabulary_is_stable` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-storage-sqlite` | `units` | `EXEC-44a52b6-39380-052334` | `pragma::tests::already_matching_pragmas_are_skipped` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-storage-sqlite` | `units` | `EXEC-44a52b6-39380-052334` | `pragma::tests::busy_timeout_is_issued_before_journal_mode` | OK | 2026-12-19T05:23:34Z | — |
| `44a52b6` | `modlattice-storage-sqlite` | `units` | `EXEC-44a52b6-39380-052334` | `pragma::tests::synchronous_off_is_only_available_via_the_test_baseline` | OK | 2026-12-19T05:23:34Z | — |

## F1 出口对账 · MLT-IMPL-01 §7.1 六条

| # | 验收条 | 证据（实际执行命令与结果） | 结论 |
|---|---|---|---|
| 1 | Workspace 可以完整构建 | `cargo check --workspace --all-targets` → `Finished dev profile ... in 0.32s`（8 crate 全部 Checking） | 通过 |
| 2 | 所有初始 Crate 可以独立编译 | 逐包 `cargo check -p modlattice-<crate>`：kernel / model / schema / repository / storage-sqlite / capability / application / runtime **8/8** 各自 `Finished` | 通过 |
| 3 | `cargo fmt --check` 通过 | `check.sh` 第 1 步 `cargo fmt --all -- --check` 无 diff 输出、退出码 0 | 通过 |
| 4 | `cargo clippy` 基础检查通过 | `check.sh` 第 2 步 `cargo clippy --workspace --all-targets --all-features -- -D warnings` → `Finished`；比 §7.1 的「基础检查」更严（warn 全阻断） | 通过（口径加严） |
| 5 | `cargo test` 能够执行 | `cargo test --workspace` → **34 passed / 0 failed**，覆盖 8 个 crate + 2 个集成测试目标 | 通过 |
| 6 | CI 能够重复执行相同检查 | `.github/workflows/ci.yml` 的 check 作业只调用 `bash scripts/check.sh`（六步同源），矩阵 `ubuntu/macos/windows-latest` | **脚本层通过；远端未激活**（见下） |

> **第 6 条的诚实标注**：`git remote -v` 输出为空 → 本仓库无远端，workflow 从未被任何执行器运行过。
> 因此只能声明「CI 定义与本地门禁同源、可重复执行（本地 `check.sh` 六步全绿，退出码 0）」，
> **不得**声明 CI 通过。该缺口同时记录在 `docs/architecture/skeleton.md` §5 与
> `docs/decisions/toolchain.md` §7，并保留三平台矩阵声明以便接入远端后立即生效。

## F1 出口对账 · MLT-IMPL-02 §15 十二条

| # | 验收条 | 证据 | 结论 |
|---|---|---|---|
| 1 | Cargo Workspace 能够正常解析 | `cargo metadata --no-deps --format-version 1` → `packages: 8 / members: 8`；根 `Cargo.toml` 无 `[package]`（virtual workspace 成立） | 通过 |
| 2 | 工程目录与职责定义一致 | 磁盘结构与 `docs/architecture/skeleton.md` §1 逐项一致；根 `tests/` 与 `examples/` 各留 README 说明「为何不放测试 / 为何暂不建 bin crate」 | 通过 |
| 3 | 所有实际创建的 Crate 均具有明确职责 | 测试 `every_member_crate_carries_real_responsibility`：8 crate 均须有 `.rs` 源文件，`lib.rs` 同时含 `## 职责`、`## 非职责`、`pub mod ` → ok | 通过 |
| 4 | 不存在循环依赖 | 测试 `dependency_graph_is_acyclic`（传递闭包自环检测）→ ok；`deps-check.py` 同侧再校 | 通过 |
| 5 | 领域模块不依赖基础设施实现 | 测试 `domain_crates_do_not_depend_on_infrastructure`、`domain_crates_do_not_depend_on_application_or_runtime`、`kernel_source_contains_no_infrastructure_identifiers`（10 个被禁标识 0 命中）+ `deps-check.py` 的 `FORBIDDEN_THIRDPARTY` → 全 ok | 通过 |
| 6 | 公共 API 经过显式控制 | 测试 `public_api_is_curated_at_crate_root`：8 crate 的 `lib.rs` 各含 1–2 条根部 `pub use`，且契约类型可经 crate 根路径编译期取用 → ok | 通过 |
| 7 | rustfmt 检查通过 | 同 §7.1 第 3 条 | 通过 |
| 8 | Clippy 检查通过 | 同 §7.1 第 4 条（`-D warnings`） | 通过 |
| 9 | Workspace 编译通过 | `cargo build --workspace` 等价物 `cargo check --workspace --all-targets` + `cargo test --workspace` 链接并运行全部测试二进制 | 通过 |
| 10 | 基础单元测试通过 | 22 个内联单测（kernel 3 / model 2 / schema 2 / repository 3 / capability 4 / storage-sqlite 3 / application 2 / runtime 3）+ 12 个组件级断言（`architecture.rs` 10 + `execution_status_contract.rs` 2）= 34 passed / 0 failed | 通过 |
| 11 | 工具链与 MSRV 决策有记录 | `docs/decisions/toolchain.md`：实测 `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / `cargo 1.99.1 (5f94df478 2026-08-27)` / host `aarch64-apple-darwin` / LLVM 23.1.1；MSRV 三条判定依据 + 升降级触发条件 | 通过 |
| 12 | 工程初始化结果具备可复现性 | `Cargo.lock`（54 条目）入库；`rust-toolchain.toml` 固定 channel 与组件；`CARGO_NET_OFFLINE=true` 下六步门禁全绿（本机外网不可达仍通过）；`.gitignore` 排除 `target` 与 SQLite 运行期伴生文件 | 通过 |

## 结构事实

- 成员 crate：8 个 —— `modlattice-kernel / -model / -schema / -repository / -storage-sqlite / -capability / -application / -runtime`。
- **未创建**：`modlattice-common`（IMPL-02 §13 空壳禁令）、`modlattice-cli`、`modlattice-server`（属 P1，且 IMPL-08 §2.2 不在阶段 1 范围）。
- `examples/taskflow` 位于 `[workspace] exclude`，携真实内容时（F7）移入 members；理由见 `examples/README.md`。
- 依赖面（`cargo tree -e normal --workspace`）：8 成员 + 34 个唯一第三方包，**无 async 运行时 / DB / 协议 SDK**。
- 已声明但暂未接线的依赖：`jsonschema`（F4 接入）、`rusqlite`（F5 接入）、`criterion`（阶段 1 不接线）——只在
  `[workspace.dependencies]` 定义版本，未进入任何 crate 的 `[dependencies]`，因此不构成可引用面。
  其中 `criterion` 是计划 §F1 统一清单列出、但阶段 1 没有 `[[bench]]` 目标的那一项（IMPL-01 §8 的六层测试
  不含基准层），故仅按清单锁定版本并对齐 `poc/Cargo.toml` 的 `0.5`，待 CONS-012 性能基准落地时随首个
  `[[bench]]` 接线（RISK-LEDGER R-6 已登记该承接项）。实测该条不被任何成员继承 → 不进入解析图：
  `cargo check --workspace --offline` 通过，且 `Cargo.lock` 的 sha256 在加入前后一致
  （`789fb2a7…3838a36834d`），因此对本阶段测试数字零影响。

## 已知缺口（不在 F1 关闭）

1. 远端 CI 未激活 → 三平台矩阵实际未跑过；Linux/Windows 上 `rusqlite(bundled)` 编译与
   `content/` 的 `tmp→rename` 原子性待 F5 前验证。
2. `rust-toolchain.toml` 固定精确版本 `1.99.1`，若协作者机器无该 toolchain 需 `rustup toolchain install`。
3. 根 `tests/` 的挂载点映射靠文档 + 测试宿主约束，没有工具能阻止有人在根目录新建 `tests/*.rs`
   并误以为它会被执行（已在 `tests/README.md` 顶部标注为陷阱）。
4. 基准层未建立：阶段 1 无 `[[bench]]`，`criterion` 按清单统一版本但未接线（见上方结构事实）。因此
   POC-02 的规模实测结论（50k 元素 ≈ 10.5ms、余量 >190×）属**外部 PoC 证据**，未在 `modlattice/` 产品链
   内复现；正式基准随 CONS-012 承接（计划 §14 R-6），不得在阶段 1 宣称性能已达基线。
