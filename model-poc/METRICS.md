# METRICS —— MODEL-P2 统计与计时口径卡（唯一真源）

> 本卡钉死 P2 全部数字的口径；`MDP2-evidence.md` 的分位读数 **由脚本从原始 jsonl 重算生成，人不手写**。违反任一条即判该读数不可用作基线。

## 1. 分位算法 = 最近秩（nearest-rank, ceiling）

复刻 `poc/poc-probe-common/src/lib.rs` 的 `quantile` 定义（`ceil(q·n)`，1-based，clamp 到 `[1,n]`；空样本→0.0），保证与既有 `poc/reports/poc07~poc10` 同口径可比：

```
P_q = sorted_samples[ clamp(ceil(q * n), 1, n ) - 1 ]   # q ∈ (0, 1]
```

- **不做线性插值**。若引用 criterion 的线性插值产物，只能取 median/CI，**不得**与本卡最近秩读数并列或互推（criterion rank=p/100×(n-1) 与最近秩数值不同）。
- 实现：`probes/stats.py::quantile`；单测 `probes/stats.py --selftest` 断言已知 order-statistic。

## 2. 最小样本量表（分位可算性）

| 分位 | 最小 n | 不足时的处置 |
|---|---|---|
| P50 | ≥ 5 | 低于则只报 min/max |
| P90 | ≥ 10 | 低于则标「无有效 P90」 |
| P95 | ≥ 20 | 低于则标「无有效 P95」 |
| P99 | ≥ 100 | **n<100 时 P99≡max 属退化**，一律印「P99(=max, n=<n>, 退化)」，禁作分位宣称 |

采集分档：进程内解析（毫秒级）取 **n=121 热 + n=21 冷**；跨进程/外部（秒级）不重跑、只转引既有 spike。

## 3. 冷 / 热严格分池（永不合并、永不互标）

- **冷（cold）**：每样本 `spawn` 独立子进程，测进程内首帧（无页缓存/无解析器复用/无 JIT 预热）；输出物文件名含 `os.getpid()` 防多进程碰撞。
- **热（hot）**：同进程第 2..n 次重复（进程已预热）。
- 两池分别报 P50/P90/P95/P99；缺哪档必须写明。引擎档（JVM 冷启动、Lean 冷编译）属「含冷启动」，**不得与进程内解析读数同池**。

## 4. 计时噪声纪律

- 串行采集，单样本重复取中位；**已知下限噪声**：子进程计时含 fork/exec 开销，<~2ms 的进程内差异视为不可分辨（探针口径不宣称毫秒级分位差）。
- 每档至少 2 个独立轮次并报轮间 P50 相对偏差；偏差 > 20% → 标「本机噪声，不可用作基线」。

## 5. 必填环境指纹（写入每个 jsonl 头部 + evidence 正文）

`machdep.cpu.brand_string` / `hw.ncpu` / `hw.memsize` / `sw_vers` / `python3 -V` / `rustc -V` / `git rev-parse HEAD` / 采集 profile（探针＝CPython 解释执行，非 release）/ 夹具 `seed`。依 `MLT-MODEL-POC-18` §实验记录要素。

## 6. 绝对阈值占位纪律

- 生产规模/并发/吞吐/固定时限一律留 **「待 MODEL-P2 基线回填」**；禁出现「支持 N 元素 / 并发 N / SLA」措辞（依 `MLT-MODEL-POC-18` §性能禁令、`MLT-MODEL-POC-19` §性能禁令）。
- 报告与 evidence 自检：`grep -nE "支持 ?[0-9]+|并发 ?[0-9]+|SLA|保证.*吞吐" model-poc/reports/*.md` 结果须为空。
