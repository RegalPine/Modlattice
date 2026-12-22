# MPOC-01 · PoC 编号空间归并（MDP2-01）

- 对应卡：MDP2-01 · 结论：**PASS** · execution_id：见 `MDP2-evidence.md` 头部
- 语言决策 D-P2：Python 3 标准库；探针落点＝独立顶层 `model-poc/`（无 `Cargo.toml`）

## 归并结论

| 命名空间 | 落点 | 校验方 | 是否被 xref 扫 |
|---|---|---|---|
| `pocNN-*`（平台） | `poc/reports/` | `poc/scripts/xref-check.py` | 是（谓词 `poc` + 双数字） |
| `MPOC-nn`（MODEL-P2 探针） | `model-poc/reports/` | 本目录 `REPORTS.md` + 自建 runner | **否（大小写敏感被跳过）** |
| `MDP2-0x`（计划任务卡） | 计划 §5 | 计划附录 B | 非文件命名 |

三列语义不同、互不替代。命名权威：计划 L426/L448/L480 + ADR-029 决策段自身。

## 判据实测（四处不变复验）

- `python3 poc/scripts/xref-check.py` → EXIT=0 / 检查 **39** 个文件（本阶段前后均不变）。
- `ls poc/reports | grep -c '^poc[0-9][0-9]'` = **10**（未新增/未撞名）。
- `grep -c '^| POC-' poc/POC-RESULTS.md` = **10**（未加行）。
- `git ls-files docs/model` = **35**（未新建规范文件）。
- `ls poc/reports | grep -c '^poc1[1-9]'` = **0**（无偷建）。

## 如实登记的三处软缺口

1. `MLT-MODEL-POC-12 §3.2` 实测 **0 处 `MPOC`**——ADR-029 对该节「已保留 MPOC 空间」的引述与实文不符 → 已开规范修订请求；命名权威以计划/ADR-029 决策段自身为准。
2. D5 责任人栏「待定」（计划 L480）。
3. ADR-029 现 `PROPOSED`，G1 仅条件闭合。

## 已知限制

探针目录 `model-poc/` 不在两个 cargo workspace 内，对 `cargo fmt/clippy/test --workspace`、`deps-check.py`、`architecture.rs` 全部不可见——这是**刻意隔离**，非遗漏。
