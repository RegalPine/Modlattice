# MODEL-P2 多模型 PoC 探针与成本基线（throwaway）

> 本目录是 **一次性 throwaway 探针**，用于取得 UML/BPMN/C4 解析保真、身份稳定性、跨模型映射/一致性的真实失效模式与 S0~S2 成本形状，为 MODEL-P3~P7 的预算与降级路线提供证据。
> **不构成语言正式接入、不绑选型、不建产品 crate、不引入求解器依赖、不重跑 `poc/reports/poc07~poc10`。**
> 净退方式：整块 `git rm -r model-poc` 即回到基线；对两个 cargo workspace 与 `xref-check.py` 零污染（本目录无 `Cargo.toml`、报告前缀为 `MPOC-`）。
> 唯一相关门禁读数为 `poc/scripts/xref-check.py` 的 EXIT=0 / 39 文件，但它 **不覆盖本目录探针**（详见下与 `MDP2-evidence.md`）——**不得以 xref 绿代替探针验收**。

## 编号对照（仅编号映射，两侧语义不同）

| MDP2 卡 | MODEL 探针报告 `MPOC-nn` | 探针脚本 | 平台同名报告（仅编号对照） |
|---|---|---|---|
| MDP2-01 | `MPOC-01` 归并结论 | — | 无（编号归并说明） |
| MDP2-02 | `MPOC-02` UML 解析保真 / 身份稳定 | `probes/parse_uml.py` | 平台 `poc/reports/poc02-*`（语义不同） |
| MDP2-02 | `MPOC-03` BPMN 解析保真 / 身份稳定 | `probes/parse_bpmn.py` | 平台 `poc/reports/poc03-*`（语义不同） |
| MDP2-02 | `MPOC-04` C4 解析保真 / 身份稳定 | `probes/parse_c4.py` | 平台 `poc/reports/poc04-*`（语义不同） |
| MDP2-03 | `MPOC-05` 跨模型映射探针 | `probes/mapping.py` | 平台 `poc/reports/poc05-*`（语义不同） |
| MDP2-03 | `MPOC-06` 跨模型一致性探针 | `probes/consistency.py` | 平台 `poc/reports/poc06-*`（语义不同） |
| MDP2-04 | `MPOC-07` S0~S2 数据集与统计口径 | `probes/gen_fixtures.py` / `probes/timing.py` | 无 |
| MDP2-05 | `MPOC-18` 多维资源预算与有界队列骨架 | `probes/budget.py` | 无 |
| MDP2-06 | 引擎复用（转引） | 无探针（禁重跑） | `poc/reports/poc07~poc10` |
| MDP2-07 | 门禁盲区自检 | `probes/selfcheck_blindspot.py` | 无 |

## 探针落点红线

- 报告一律落 `model-poc/reports/MPOC-*.md`，**绝不进 `poc/reports/`**；独立台账 `model-poc/REPORTS.md`，**绝不在 `poc/POC-RESULTS.md` 加行**。
- 本目录 **无 `Cargo.toml`**：仓库根亦无 workspace 清单，故 `cargo fmt/clippy/test --workspace`（分别在 `poc/`、`modlattice/` 下运行）、`deps-check.py`、`architecture.rs` 均看不见本目录。
- 语言＝Python 3 标准库（`xml.etree` / `json` / `statistics`），零第三方依赖、零编译。绝对耗时为 **探针口径**，≠ 产品实现口径，仅作相对趋势；生产绝对阈值一律留「待 MODEL-P2 基线回填」占位。

## 运行入口

```bash
cd model-poc
python3 probes/gen_fixtures.py                 # 生成 S0~S2 夹具 + 未知/冲突注入 manifest（gitignored 生成物）
python3 probes/stats.py --selftest             # 最近秩分位单测
python3 probes/identity_stability.py           # MDP2-02 双进程身份一致 + 零静默丢弃
python3 probes/mapping.py && python3 probes/consistency.py   # MDP2-03
python3 probes/timing.py                        # MDP2-04 冷热分池计时 → jsonl
python3 probes/budget.py --selftest            # MDP2-05 确定性 BLOCKED 测试
python3 probes/selfcheck_blindspot.py          # MDP2-07 门禁盲区三断言 canary
```
