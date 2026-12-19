# 测试策略与约定（F1 定基线，F2~F7 逐层填充）

对应 MLT-IMPL-01 §5.1（六层测试）与 §8.3（证据字段）。物理落位受一个硬约束影响：
本 workspace 是 virtual workspace，**根 `tests/` 不会被 `cargo test --workspace` 执行**，
映射关系见 `../../tests/README.md`。

## 六层落位

| 层 | 位置 | 阶段 1 状态 |
|---|---|---|
| Unit | 各 crate `src` 内 `#[cfg(test)] mod tests` | F1 已有（词表冻结、状态机不变式、PRAGMA 顺序、配置校验） |
| Component | 各 crate `tests/` | F1 已有 2 个：`modlattice-capability/tests/execution_status_contract.rs`、`modlattice-runtime/tests/architecture.rs` |
| Integration | `crates/modlattice-runtime/tests/integration.rs`、`crates/modlattice-storage-sqlite/tests/*.rs` | F5/F6 |
| Contract | `crates/modlattice-schema/tests/`、`crates/modlattice-capability/tests/` | F4/F6 |
| Architecture | `crates/modlattice-runtime/tests/architecture.rs` + `scripts/deps-check.py` | **F1 已就位并生效** |
| Golden Project | `examples/taskflow/tests/golden_project.rs`（GP-01~GP-10） | F7 |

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
