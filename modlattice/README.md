# Modlattice 产品工作区

Modlattice 阶段 1（Implementation Foundation）的 Rust Cargo Workspace。本目录是**第一个可运行工程版本**
的唯一物理位置，与 `../poc/` 物理隔离：PoC 代码不晋升进产品链，只有 `poc/poc03-repo-port` 的端口
trait 形状按 MLT-ADR-004 §Consequences 被继承重写。

规范依据：`MLT-IMPL-02`（工程骨架）、`MLT-IMPL-01`（阶段总则与完成标准）、
`MLT-ARCH-001`（模块化单体与依赖方向）、`MLT-ADR-016/017/018`（阶段 1 新增裁决）。

## 工程事实

| 项 | 值 |
|---|---|
| Workspace 类型 | virtual workspace（无 root package） |
| 成员 | 9 个 workspace member = 8 个核心 crate（下表）+ `examples/taskflow`（阶段 1 交付入口） |
| edition / resolver | 2024 / 3 |
| rust-version（MSRV） | 1.99.1（见 `docs/decisions/toolchain.md`） |
| license | Apache-2.0 |
| 独立 Cargo.lock | 是（`Cargo.lock` 已入库，保证可复现） |
| 执行模型 | 全同步 trait + `Send + Sync`，不引 tokio（MLT-ADR-016） |
| 交付入口 | `examples/taskflow` 可执行示例 + 自动化测试（不建 cli / server crate） |

## Crate 与职责

| crate | 层 | 职责 | 规范 |
|---|---|---|---|
| `modlattice-kernel` | 领域内核 | 身份、值对象、错误、事件、ExecutionContext 的唯一定义处 | IMPL-03 / ARCH-003 |
| `modlattice-model` | 领域 | `Model` 身份、层级、内容、修订、版本、基线、生命周期 | IMPL-04 / ARCH-003 |
| `modlattice-schema` | 领域 | Schema 定义 **与** Loader/Parser/Resolver/Validation/Serialization 执行组件 | IMPL-05 / ARCH-004 / ADR-018 |
| `modlattice-repository` | 端口 | Repository Port + 两阶段写入状态机，签名中不出现 SQL | IMPL-06 / ARCH-005 |
| `modlattice-storage-sqlite` | 适配器 | rusqlite(bundled) Adapter、内容寻址存储、migration、备份 | IMPL-06 / ADR-004 / ADR-014 |
| `modlattice-capability` | 领域 | Capability 定义/注册/发现/执行端口 + 执行状态机十一态 | IMPL-07 / ARCH-006 / ARCH-014 §8.1 |
| `modlattice-application` | 应用 | 用例编排，**唯一能力入口** | IMPL-07 / ADR-005 |
| `modlattice-runtime` | 装配 | 纯装配层：运行配置与依赖接线，不承载业务语义 | IMPL-02 §4.8 / ADR-018 |

依赖方向矩阵、六条禁令及其机器化落点见 `docs/architecture/skeleton.md`。
不建 `modlattice-common`（无真实职责即空壳，IMPL-02 §13 明禁）；不建
`modlattice-cli` / `modlattice-server`（属 P1，且 IMPL-08 §2.2 不在阶段 1 范围）。

## 门禁

```bash
bash scripts/check.sh
```

六步全绿才算通过，顺序固定：

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
   （`-D warnings` 把 `[workspace.lints]` 的 warn 全部升级为阻断）
3. `cargo test --workspace`
4. `cargo check --workspace --all-targets`
5. `cargo doc --workspace --no-deps`
6. `python3 scripts/deps-check.py`

`scripts/check.sh` 是 CI 的**唯一事实来源**，`.github/workflows/ci.yml` 只调用它，不重复实现步骤。

> 离线环境（本机无 git remote 且外网不可达）加 `CARGO_NET_OFFLINE=true`：
> 全部依赖已在 `Cargo.lock` 固定且本地 registry 缓存命中，`cargo test --workspace` 无需联网。

## 测试证据

```bash
python3 scripts/evidence.py --f F1 --title "Cargo Workspace 与工程骨架"
```

生成 `docs/implementation/F{n}-evidence.md`，字段严格对齐 IMPL-01 §8.3
（`commit_id / crate / test_suite / execution_id / test_status / timestamp / 失败详情`）。
六层测试的落位与「测试内允许 unwrap/expect」约定见 `docs/testing/README.md`。

阶段 1 已收口于 F7：`cargo test --workspace` = **808 passed / 0 failed**（62 套件），逐阶段
证据为 `docs/implementation/F1~F7-evidence.md`；TaskFlow Golden Project 的交付报告（已执行
场景、未覆盖项、延期项、待 PoC 项）见 `docs/implementation/GOLDEN-PROJECT-REPORT.md`。

## 状态推进铁律

文件已创建 ≠ 功能完成。`IMPLEMENTED → TESTED → VERIFIED` 每级都要证据；未取得测试证据前
不得勾选验收项。子阶段状态记录在
`../docs/plans/Modlattice 分阶段实现计划.md` §4.1，按 IMPL-01 §9.2 七态推进。

## CI 现实约束（不得谎报）

本仓库 `git remote -v` 为空 → 不存在远端执行环境。`.github/workflows/ci.yml` 已就位但**未被激活**，
「CI 可重复」（IMPL-01 §7.1）由本地 `scripts/check.sh` 保证。任何验收文档在远端流水线真正跑通前
不得声称 CI 通过。
