# MDP2 证据：MODEL-P2 多模型 PoC 探针与成本基线（throwaway）

- execution_id：`EXEC-05e4e83-57303-121116`（沿用 MDP0/MDP1 形制：HEAD + 生成进程号 + UTC 时刻合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-22`
- 基线 commit：`05e4e83`（本轮开工 HEAD；P1 已入库；`git remote -v` 为空 → **禁以 CI 名义宣称通过**）
- 交付目录：`model-poc/`（独立顶层、**无 `Cargo.toml`**，对两 cargo workspace 不可见；净退＝`git rm -r model-poc`）
- 计划文档：`docs/plans/Modlattice 多建模语言集成分阶段执行计划.md` §5（MDP2-01~07）
- 唯一门禁：`python3 poc/scripts/xref-check.py` → 落盘前 **EXIT=0 / 检查 39 文件**；本阶段收尾后仍 **EXIT=0 / 检查 39 文件**
- 扫描面声明：**本文件不在 `xref-check.py` 的引用扫描面内**（该脚本仅扫 `docs/plans/*.md` + ADR-025/026 的 `MLT-FV…§` 面）。故本文件引用一律以「文件路径 + 章节名 / 常量名 / 断言函数名」表达，有效性靠附录 B B1 本地自检兜底，**不宣称「门禁已校验」**。

## 0. 诚实门槛（最高优先）

> **xref EXIT=0 不构成 P2 验收。** P2 验收 = `model-poc/probes/` 内自建 runner 的断言全 PASS + `evidence/running-log/*.jsonl` 重算一致。门禁绿仅证明「未破坏既有报告集↔行集双向相等」，与探针结论无关。装饰性判定/写死 passed 一律禁止；任何「计数非零/未崩溃」式弱判据已升级为「== 注入清单」的可证伪形式。

复算入口（全部实测 EXIT=0，原始输出见 `model-poc/evidence/_raw/probes-run.json`）：

```
cd model-poc && python3 probes/gen_fixtures.py            # 产夹具 + manifest
cd model-poc/probes && python3 stats.py --selftest        # 最近秩 8 例
cd model-poc/probes && python3 identity_stability.py      # 双进程身份 + 改名不变 + 未知==注入
cd model-poc/probes && python3 consistency.py             # 冲突召回矩阵 == 注入
cd model-poc/probes && python3 mapping.py                 # 保真度 vs 语义损失
cd model-poc/probes && python3 budget.py --selftest       # 确定性 BLOCKED + 12→3 映射
cd model-poc/probes && python3 timing.py                  # S0~S2 冷热分池采样本
cd model-poc/probes && python3 timing.py --recompute      # 从 jsonl 复算（drift=[]）
cd model-poc/probes && python3 selfcheck_blindspot.py     # 三断言盲区 canary
```

## 1. 环境指纹（绝对值可复现的前提）

| 项 | 值 |
|---|---|
| os / arch | Darwin 25.6.0 / arm64 |
| cpu / ncpu | arm / 8 |
| mem | 17179869184 B |
| python | 3.14.3 |
| rustc | 1.99.1 |
| HEAD | 05e4e83 |
| seed（夹具） | 20261222 |
| profile | debug（标准库探针，无编译产物） |
| 计划文档 sha256 | `82050ccfaf5779a257a0a69a979c0b7e3533ebeb7b02a15590242399ba241613` |

## 2. 归并（MDP2-01）

三命名空间语义不同、互不替代：`pocNN-*`（平台，xref 扫）/ `MPOC-nn`（本探针，落 `model-poc/reports/`，**不被 xref 扫**）/ `MDP2-0x`（计划任务卡）。命名权威＝计划 L426/L448/L480 + ADR-029 决策段自身。

四处不变复验（本阶段前后一致）：xref 39 文件不变；`ls poc/reports|grep -c '^poc[0-9][0-9]'`=10；`grep -c '^| POC-' poc/POC-RESULTS.md`=10；`git ls-files docs/model`=35；`ls poc/reports|grep -c '^poc1[1-9]'`=0。

**如实登记的三处软缺口**：(a) `MLT-MODEL-POC-12 §3.2` 实测 0 处 `MPOC`——ADR-029 对该节引述与实文不符，已开规范修订请求；(b) D5 责任人栏「待定」（计划 L480）；(c) ADR-029 现 PROPOSED、G1 仅条件闭合。

## 3. 探针判据（MDP2-02 / 03，可证伪）

| 卡 | 判据 | 实测 |
|---|---|---|
| MDP2-02 身份稳定 | 两个**独立进程**各解析一次 → digest 逐字节相等（禁同进程自等） | UML/BPMN/C4 全相等（`2655ea47`/`09d0d64d`/`47c5a931`） |
| MDP2-02 改名不变 | renamed 变体 digest == base | ✅ 三语言 |
| MDP2-02 零静默丢弃 | `detected_unknown == injected == 5` 且每条带 locator 可回源 | ✅ 三语言；unknown_ids == manifest |
| MDP2-03 映射 | 结构可还原（identity 集大小==元素数）+ 语义损失分列 | ✅ 75==75；丢 name/description 已枚举 |
| MDP2-03 一致性 | 四类冲突 `detected[k]==expected[k]==1`，反例带 native_id 对 | ✅ 类型/基数/方向/悬空 全命中 |

夹具生成物 gitignored（S2≈11 MB）；committed 侧只落 `fixtures/manifest.json`（seed + 规模表 + 注入 ID 清单）。

## 4. 统计口径（MDP2-04）

分位算法＝最近秩 `ceil(q·n)`（复刻 `poc/poc-probe-common/src/lib.rs::quantile`，`stats.py` 单测 8 例 PASS）。冷池 n=21 / 热池 n=50 严格分池、永不合并。

**绝对值可复算**：逐样本原始值落 `evidence/running-log/timing-<lang>-<size>-<mode>.jsonl`（每行含 `pid`+`ms`）；`timing-summary.json`（sha256 `7a45fa96b7404f5a`）由 `timing.py --recompute` **从 jsonl 重算**，drift=[]。manifest sha256 `f72d649424891ea3`。

最小样本量表（`METRICS.md §2`）：P50 n≥5 / P90 n≥10 / P95 n≥20 / **P99 n≥100**。本阶段所有 P99（n=21/50<100）**恒等于 max，属退化**，脚本显式打「(退化)」标，禁作分位宣称。

冷池 P50（ms，示相对趋势非 SLA）：UML 3.97/37.66/365.28（S0/S1/S2）、BPMN 3.42/25.37/248.0、C4 1.33/15.37/145.3。同规模 C4<BPMN<UML；耗时随元素数近线性。

## 5. 引擎复用（MDP2-06，转引不重跑）

**无任何求解器探针**。四引擎成本逐字转引 `poc/reports/poc07~poc10`：Z3 n=21 P50=29/P95=34ms；Alloy n=5 P50≈3742ms（**JVM 冷启动主导**）；Lean4 n=21 P50=2855/P95=10589ms（冷编译长尾，无 mathlib）；**TLA+ 因 `tla2tools.jar` 不可得 → 无任何性能数据**（显著标注，不以外推冒充）。

负断言实测：`grep -rniE "z3|alloy|tlc|tlaplus|lean" model-poc/probes` = 空（CLEAN）；`ls poc/reports|grep -c '^poc1[1-9]'` = 0。

## 6. 预算骨架与 12→3 映射（MDP2-05）

`ProbeBudget{timeout_ms,max_stdout_bytes,max_stderr_bytes}` 三字段逐字对齐 `formal-engine/src/process_port.rs::ResourceBudget`；`ProbeGate::try_acquire()` 满即 None=BLOCKED 不排队/不自旋、Drop 归还，对齐 `application/src/verification/budget.rs::EngineGate`（cap 默认 2）。确定性测试（禁 sleep）：占满 2 → 第 3 次 None 且队列恒 0 → release 后转 Accepted，全 PASS。

`MLT-MODEL-POC-18 §8.1` 12 维 → 现仓仅 **WallClockTimeout → `timeout_ms`** 可投影；BudgetId/ExecutionId 属标识（探针用 execution_id 承担）；CpuQuota/MemoryLimit/DiskLimit/NetworkPolicy/ProcessLimit/CpuTimeLimit/Priority/CancellationPolicy/BudgetStatus **现仓无实现/无实测 → 承接 MODEL-P7**。反向 `max_stdout_bytes`/`max_stderr_bytes` 有实现但 §8.1 无对应。§8.3 的 2GiB/60s 是**规范建议值非实测**（依 MC-13 以现仓为准）。

## 7. 门禁盲区自检（MDP2-07）

`selfcheck_blindspot.py` 用 `xref-check.py --repo <mktemp 副本>`（真实树零写入）跑三断言：C1 合法 `MPOC-99-decoy.md` → xref 仍 EXIT=0 且计数 39→39（盲区）；C2 逐字节相同改名 `poc99-decoy.md` → EXIT≠0「有报告无行」；C3 仅加 `| POC-98 |` 行 → EXIT≠0「有行无报告」。全对偶成立。防假绿：每断言前 assert 注入确变（文件数/sha256）。日志 `_raw/mdp2-blindspot-{green,red}.log`。自检**不入** `poc/scripts/tests/`（避 `check.sh:36` 纳门禁＝门禁变更，触 D7）。

## 8. 偏离声明（语言决策 D-P2）

`MLT-MODEL-POC-01 §4.1` 列 Rust 为核心语言候选——本阶段**偏离**改用 Python 3 标准库（零依赖/零编译/零 workspace 足迹/整块摘除最净，契合「不绑选型 / throwaway」）。故**探针口径 ≠ 产品实现口径**：绝对耗时仅示相对趋势，生产绝对阈值一律留「待 MODEL-P2 基线回填」占位。解析仅用 `xml.etree`（自造可信夹具前提）；不可信外部 XMI 的 XXE 加固留 MODEL-P3。

## 9. 落盘前后 xref 与净退

- 落盘前基线：EXIT=0 / 39 文件（见 §0）。
- 计划本体改动后复跑：EXIT=0 / 39 文件（不变）。
- **worktree 净退验证**：`git worktree add <tmp> HEAD` 后于副本 `git rm -r model-poc` → 复跑 xref 仍 EXIT=0 / 39 文件、树净（证 `model-poc/` 整块摘除对产品链零影响）。

## 10. 不做清单遵守

未建产品 crate；未引入求解器依赖；未做正式 Adapter；未重跑 poc07~10；未新建 cargo 工作区（含否决的 `modlattice-poc/`）；未改 `xref-check.py`/`POC-RESULTS.md`/两个 `Cargo.toml`/`Cargo.lock`/`docs/model/*`。
