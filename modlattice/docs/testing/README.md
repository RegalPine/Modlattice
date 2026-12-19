# 测试策略与约定（F1 定基线，F2~F7 逐层填充）

对应 MLT-IMPL-01 §5.1（六层测试）与 §8.3（证据字段）。物理落位受一个硬约束影响：
本 workspace 是 virtual workspace，**根 `tests/` 不会被 `cargo test --workspace` 执行**，
映射关系见 `../../tests/README.md`。

## 六层落位（截至 F7，阶段 1 已收尾）

| 层 | 位置 | 阶段 1 状态 |
|---|---|---|
| Unit | 各 crate `src` 内 `#[cfg(test)] mod tests` | F2~F7 持续累加（按 `F7-evidence.md` 的 `units` 套件计数）：kernel 42 / model 91 / schema 153 / repository 37 / capability 94 / storage-sqlite 17 / runtime 3 / application 2 / **taskflow 28（F7 新增：domain identity·project·task·rules、application services·assets·schemas、capabilities、error 六模块）** |
| Component | 各 crate `tests/` + `examples/taskflow/tests/` | **43 个顶层测试目标**（= `cargo test` 为每文件编一个测试二进制）：kernel 10 / model 9 / schema 11 / capability 3 / storage-sqlite 4 / runtime 3 / repository 1 / **taskflow 2（F7 新增：`golden_project.rs` 14 例与 `domain_rules_beyond_schema.rs` 10 例）**；另有 3 个辅助模块不计入目标（`model/tests/common/`、`schema/tests/common/`、`storage-sqlite/tests/support/`），故 `tests/` 下 `.rs` 文件总数为 46。**`modlattice-application` 无 `tests/` 目录**（仅 2 例内联）——它的三个服务在阶段 1 由 `runtime/tests/integration.rs`（12 例）与 `examples/taskflow` 的 GP 套件间接覆盖，未单列 crate 级 Component 用例，属已声明的覆盖偏差而非遗漏未记 |
| Integration | `crates/modlattice-storage-sqlite/tests/*.rs`、`crates/modlattice-runtime/tests/integration.rs`、`examples/taskflow/tests/golden_project.rs` | F5：`sqlite_repository.rs` 12 + `sqlite_recovery.rs` 7 + `conformance.rs` 10；F6：`sqlite_capability_registry.rs` 9 + `integration.rs` 12；**F7：GP 用例与 `main.rs` 均 `SqliteStore::open` 真实文件库（`repo.db` + `content/` 两位前缀目录）并回读 `executions`/`execution_evidence`/`validation_results`/`models`/`model_revisions`** |
| Contract | `crates/modlattice-schema/tests/`、`crates/modlattice-capability/tests/`、`examples/taskflow/{schemas,tests}` | F4：Schema 契约与引擎差分（`validator_engine_substitution`、`validation_engine_layers`）；F6：能力契约判定差分 `runtime/tests/contract_validation.rs` 4 例，`registry_conformance.rs` 六项 × 两后端共用同一批断言体；**F7：十项能力的输入/输出契约来自 `schemas/{project,task}.schema.json` 两份 SchemaContract（经生产加载器 + 闭合类型注册表断言），另加 10 例「领域规则不能仅靠 JSON Schema 表达」的差分层证据（含反空转对照，防差分本身空转）** |
| Architecture | `crates/modlattice-runtime/tests/architecture.rs` + `scripts/deps-check.py` | **F1 已就位并生效**，12 例（含词表隔离与「runtime 不得承载 Schema 执行组件」双向断言）；**F7 在 `deps-check.py` 加两条新禁令：任何核心 crate 不得反向依赖 `taskflow`（IMPL-08 §505）、`taskflow` 必须在 workspace members 内（防 GP 测试与门禁脱钩）** |
| Golden Project | `examples/taskflow/tests/golden_project.rs` + `tests/domain_rules_beyond_schema.rs` + `src/main.rs` | **F7 已填充**：IMPL-08 §11.3 GP-01~GP-10 十条逐条有断言 + 三条边界补强（GP-02b NotFound 不塌缩成空视图、GP-03b 一个项目承载多任务即 BASE-04 REQ-018、GP-09b 同键不同输入不静默复用）+ 一条六段主链完整性 = **14 例全 ok**；另有 `cargo run -p taskflow --bin taskflow-golden-project` 的真实进程 stdout 作为执行证据（非仅断言），报告见 `docs/implementation/GOLDEN-PROJECT-REPORT.md` |

一个文件可同时属于多层（如 `registry_conformance.rs` 既是 Component 又是 Contract，
`sqlite_capability_registry.rs` 既是 Integration 又是 IMPL-07 §15 P0-11 的第 11 端口证据），
上表按**主要意图**归类，不追求互斥；各子阶段的逐条落点表在 `docs/implementation/F{n}-evidence.md`。
`modlattice-repository/tests/conformance.rs` 计 0 例属正常：用例体是 `pub fn`，执行发生在
adapter 侧（`storage-sqlite/tests/conformance.rs` 10 例），原因是禁令 6 不允许 repository 依赖 adapter。

## 架构校验的双锁

两条路径互补，缺一会有盲区：

1. **源码引用侧**（`architecture.rs`）扫各 crate `src/`、`tests/`、`benches/`、`examples/` 下
   全部 `.rs`，抽取 `use modlattice_*::` 引用与基础设施标识。它能抓到 feature 开关与
   `dev-dependencies` 造成的「声明面 ≠ 使用面」差异。手法继承
   `poc/poc01-domain-core/tests/architecture.rs`（不引图算法库，手写传递闭包）。
2. **声明侧**（`deps-check.py`）读 `cargo metadata --no-deps`。它能抓到「声明了但暂未使用」
   的越界依赖，以及源码扫描看不到的第三方禁词（async 运行时、DB、协议 SDK）。

## unwrap / expect 的例外约定

`[workspace.lints.clippy]` 把 `unwrap_used`、`expect_used`、`dbg_macro`、`todo` 设为 warn，
`scripts/check.sh` 的 `-- -D warnings` 使它们全部阻断。这是**生产代码**口径。

测试代码需要断言 panic 路径与解包，因此按仓内既有惯例（`poc/**/tests/*.rs` 首行）显式放行，
且**必须写全两项**——只放行 `unwrap_used` 会让 `.expect_err()` 撞上 `expect_used`：

- 独立测试文件：首行 `#![allow(clippy::unwrap_used, clippy::expect_used)]`
- crate 内联 `mod tests`：块首 `#![allow(clippy::unwrap_used, clippy::expect_used)]` + 一行说明理由

禁止在 `src` 的非测试部分加这两个 allow；确需处理 `Option`/`Result` 时返回 `DomainError`。
同理禁止 `#[allow(clippy::todo)]` 掩盖未完成实现——那会让「文件已创建 ≠ 功能完成」的
状态铁律失去技术拦截。

## 证据生成

```bash
python3 scripts/evidence.py --f F2 --title "Domain Kernel 与基础领域类型"
python3 scripts/evidence.py --f F2 --log /tmp/raw.log   # 复用已捕获的输出
```

- 解析 `cargo test --workspace` 的**文本**输出而非 JSON：JSON 需 `-Z unstable-options`（nightly），
  与 stable 基线冲突（见 `docs/decisions/toolchain.md` §2）。
- 输出 `docs/implementation/F{n}-evidence.md`，表头字段严格等于 IMPL-01 §8.3：
  `commit_id / crate / test_suite / execution_id / test_status / timestamp / 失败详情`。
- `execution_id` 形如 `EXEC-<commit>-<pid><时刻>`，同一次运行内所有用例共享，用于把
  测试结论与构建产物对齐。
- 解析不到任何用例时**拒绝生成**空证据文件（退出码 1），避免「有报告无测试」的假证据。
- 有 FAILED 时退出码为 1，并把 panic 反向回溯块（`---- <name> stdout ----`）截断后写入
  失败详情列。

## 状态推进

| 状态 | 需要什么才准写 |
|---|---|
| IMPLEMENTED | 代码存在且 `cargo check --workspace` 通过 |
| TESTED | 对应测试真实执行并通过，`F{n}-evidence.md` 已生成 |
| VERIFIED | 在 TESTED 之上，验收条款逐条对账（IMPL-01 §7~§11 + IMPL-02 §15 等），且门禁六步全绿 |

未取得测试证据前不得勾选验收项；`bash scripts/check.sh` 未全绿不得把状态推到 TESTED。
