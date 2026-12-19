# 工具链与 MSRV 决策记录（F1）

对应 MLT-IMPL-02 §15 第 11 条「工具链与 MSRV 决策有记录」与 §324/§343
「工具链与 MSRV 须经实测确认，不以猜测版本设限」。本文件是记录，不是新的 ADR——
执行模型层裁决在 `docs/adr/MLT-ADR-016-execution-model-sync.md`，依赖层裁决在
`docs/adr/MLT-ADR-001*`（PoC 结论继承）与 `docs/adr/MLT-ADR-017-canonical-serialization-digest.md`。

## 1. 实测基线

| 项 | 实测值 | 采集命令 |
|---|---|---|
| rustc | `1.99.1 (58cf8f9c3 2026-10-13)` | `rustc -vV` |
| cargo | `1.99.1 (5f94df478 2026-08-27)` | `cargo --version` |
| host triple | `aarch64-apple-darwin` | `rustc -vV` 的 `host:` 行 |
| LLVM | `23.1.1` | `rustc -vV` |
| 平台 | macOS（arm64，单机开发环境） | — |

`rust-toolchain.toml` 固定 `channel = "1.99.1"` + 组件 `rustfmt`/`clippy` + `profile = "minimal"`。

## 2. 语言与解析器版本

- **edition = "2024"**：已 stable，无需 nightly。选它是因为 IMPL-02 §5 的 workspace 约定与
  ADR-001 的 PoC 实测基线一致，且 edition 2024 的 RPIT 捕获、`gen` 关键字保留等语义变化
  与阶段 3 才引入的协议边界 async 无关（阶段 1 核心链全同步，ADR-016）。
- **resolver = "3"**：cargo 的最新版依赖解析器，对 feature unification 更严格，
  能在 F4 引入 `jsonschema`（关 default-features）与 F5 引入 `rusqlite`（bundled）时
  提前暴露 feature 泄漏，而不是留到阶段 3 的多 crate 装配才炸。
- **不固定 nightly**：门禁链（fmt / clippy / test / check / doc / deps）全部可在 stable 复现。
  特别是 `scripts/evidence.py` 明确**不**使用 libtest 的 `--format json`——该输出仍需
  `-Z unstable-options`，为出证据引入 nightly 会破坏可复现性，故改为解析 stable 文本输出。

## 3. MSRV = 1.99.1 的判定依据

`[workspace.package] rust-version = "1.99.1"`，与 `rust-toolchain.toml` 同值。

判定不是「猜一个当前版本」，而是三条同时成立：

1. 该版本是 ADR-001 记录并实测通过的 PoC 基线，六个 PoC 全部在此工具链上构建；
2. `edition = "2024"` + `resolver = "3"` 的最低要求已被其覆盖；
3. `clippy.toml` 的 `msrv = "1.99.1"` 使 clippy 按此下限给出建议——升级 MSRV 必须同步改两处，
   否则会出现「lint 建议用了低于 MSRV 的 API」。

**升级触发条件**：任一直接依赖的 `rust-version` 超过 1.99.1，或需要 1.99.1 之外的语言特性。
**降级**不在阶段 1 计划内：`Cargo.lock` 已固定，降级只会造成 PoC 与产品链基线不一致。

## 4. 依赖版本策略

`[workspace.dependencies]` 是唯一版本声明处，成员 crate 一律 `{ workspace = true }`。

| crate | 版本口径 | 理由 / 风险 |
|---|---|---|
| serde | `1.0`（features: derive） | 契约层，稳定 |
| serde_json | `1.0` | `ModelContent.payload` 载体 |
| uuid | `1`（features: v4, v7, serde） | ADR-002 内容寻址 + 时间有序 ID |
| thiserror | `2` | 错误枚举派生 |
| sha2 | `0.10` | `ContentDigest`（ADR-017） |
| time | `0.3`（formatting, parsing, macros） | `Timestamp` 归一 UTC；**不用 chrono**——纯 Rust、无 unsafe，取舍见 ADR-017 §Decision 8 |
| unicode-normalization | `0.1` | canonical 键/串 NFC 归一（ADR-017） |
| jsonschema | `0.49`，**default-features = false** | ADR-003 不冻结引擎；关默认 feature 的依据是 POC-05 实测：默认带入整套 HTTP+TLS（143 节点 / 38s / 701MiB），关闭后 89 节点 / 16s / 401MiB |
| rusqlite | `0.32`（features: bundled） | ADR-004 主选，自带 SQLite 免系统依赖 |
| criterion | `0.5` | 计划 §F1 统一清单所列，但**阶段 1 无 `[[bench]]` 目标**（IMPL-01 §8 六层测试不含基准层），故仅按清单锁版本并对齐 `poc/Cargo.toml`，随 CONS-012 接线（RISK-LEDGER R-6 承接项）。criterion 是同步基准 harness，与 ADR-016 全同步模型一致，**不构成引入 tokio 的例外** |

**F1 已声明但未使用 jsonschema / rusqlite / criterion**：前两者在 F4 / F5 才接入，届时才加进对应 crate 的
`[dependencies]`；criterion 则整个阶段 1 都不接线（无基准层），接线时机属 CONS-012。三者的共同点是
只在 `[workspace.dependencies]` 定义版本、**不被任何成员继承 → 不进入解析图**（实测 `Cargo.lock` 的 sha256
不因它们存在而改变），因此均不构成可引用面。不在 F1 预声明进成员 crate，是为了让
`scripts/deps-check.py` 的「声明即使用」纪律成立——预接线会让禁令漏检一个尚未实现却已可引用的适配器。

实测依赖面（`cargo tree -e normal --workspace`）：8 个成员 crate + **34 个唯一第三方包**，
其中不含任何 async 运行时、DB、协议 SDK。`Cargo.lock` 共 54 条目，多出的部分为
target-conditional / 未激活可选条目（`cargo tree -i futures-util` 无引用路径，即未参与编译）。

## 5. Lint 基线

`[workspace.lints]`：

- `rust`: `missing_docs = "warn"`、`unsafe_code = "forbid"`
- `clippy`: `unwrap_used` / `expect_used` / `dbg_macro` / `todo` = `"warn"`
- `rustdoc`: `broken_intra_doc_links = "warn"`

由 `scripts/check.sh` 第 2 步的 `-- -D warnings` 统一升级为阻断，因此任何 warn 都等于编译失败。
唯一例外是测试代码里的 `unwrap`/`expect`，约定与理由见 `docs/testing/README.md`。

## 6. 离线可复现性

本机 `git remote -v` 为空且外网不可达（探测结论：`curl` 超时）。已验证：
`Cargo.lock` 齐备 + 本地 registry 缓存命中全部条目，因此
`cargo check/test/clippy/doc --workspace` 在 `CARGO_NET_OFFLINE=true` 下全绿，
门禁不需要网络。CI 恢复联网后无需改动 `check.sh`。

## 7. 三平台矩阵的状态

`.github/workflows/ci.yml` 声明了 `macos-latest` / `ubuntu-latest` / `windows-latest` 矩阵
（IMPL-01 §7.1「CI 可重复」）。但**截至本记录，仓库无远端，workflow 从未执行**，
因此 Linux/Windows 上的 `rusqlite(bundled)` 编译与 `content/` 目录 rename 原子性尚未验证。
该缺口已在 `docs/plans` §4.1 的 F1 状态与 `docs/implementation/F1-evidence.md` 中显式记录，
不得写成「三平台通过」。
