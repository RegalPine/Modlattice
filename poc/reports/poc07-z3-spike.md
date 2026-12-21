---
poc: POC-07
主题: 验证引擎可行性探针 · Z3（SMT 求解器）
结论状态: 已结论（Go）
关联规范: [MLT-FV-005 §7.3, §8.1, §9.1]
关联 ADR:
crate: poc/poc07-z3-spike/
测试: poc/poc07-z3-spike/tests/
commit: <提交后回填>
---

# POC-07 验证报告：Z3 引擎可行性探针

## 1. 验证目标（回指 FV-005 §18 AC 优先级 Z3=P0）

FV-P1 唯一目标是以一次性 throwaway 探针取得 Z3 的**真实运行成本与失效模式**，为 FV-P4/P5 的
预算、降级路线与 T 级上限提供证据；**不构成正式接入、不绑选型、不引入任何求解器 crate**。
本探针以 `std::process` 子进程调用系统 `z3`（`z3 -smt2 <file>`），复用 `poc/poc-probe-common/` 的
受控 runner（超时强杀 + `/usr/bin/time -l` 峰值 RSS）。

## 2. 环境与工具链指纹

- OS / arch：Darwin 26.7.3 arm64（Apple Silicon）
- 引擎：`Z3 version 5.5.0 - 64 bit`（brew 安装）
- 采集：`poc/poc-probe-common/` 统一 runner；stdout 截断 ≤64KiB，峰值 RSS 取内核记账

## 3. 验证内容与方法

- 四类整数/布尔域夹具：SAT（`QF_LIA` 单约束）、UNSAT（矛盾约束）、UNKNOWN（非线性量词 `ALL`）、畸形输入。
- 轻档延迟：SAT 小集 ×21，最近秩 P50/P95。
- 超线性拐点：鸽巢 PHP（holes 8/12/16/20，UNSAT 族），外部 30s 超时。
- 超时双路：外部 harness 1.2s SIGTERM/SIGKILL vs `z3 -T:1`。
- 分类只认 stdout 独占一行的 `sat/unsat/unknown`（`classify`），stderr 报错文本不污染判定。

## 4. 结果与证据（实测性能段）

夹具判定（exit / peak RSS）：sat=Sat/35184KiB、unsat=Unsat/29088KiB、unknown=Unknown/78960KiB、malformed=Error(exit1)/5056KiB。

- 轻档延迟（n=21）：min=26 P50=**29** P95=**34** max=35 ms；峰值 RSS P50≈35MiB。
- PHP 梯度（超线性拐点）：holes=8 → Unsat **1180ms**；holes=12/16/20 → **Timeout**（30s 上限，RSS 无 time 输出=强杀观测缺口）。
- 超时强制：外部 1.2s → `timed_out=true signal=SIGTERM(15)` → **取消可强制：是**；`z3 -T:1` → classify=Error（引擎自限，`-T` 命中时不打印纯 unknown 行）。
- 畸形输入：exit=1 → Error（解析器不 panic）。
- 原始日志：`modlattice/docs/implementation/_raw/fvp1-z3-probe.txt`。

## 5. 结论（三轴分列，四值取一）

| 轴 | 取值 |
|---|---|
| 转换保真度（FV-005 §7.3） | 整数/布尔域编码 `EXACT`；PHP 类硬 UNSAT 实例落超时/未知时为 `INCOMPLETE_TRANSLATION` |
| 引擎原生结果 | SAT / UNSAT / UNKNOWN 三值均可产出，unknown 有专门处理路径 |
| 计划门禁 | **Go**（Z3 为 FV-005 §18 唯一 P0 引擎） |

## 6. 已知限制（§14.1）

- **UNSAT ≠ 原始属性已证明**：UNSAT 仅指该 SMT2 编码不可满足，编码忠实性须另证（红线）。
- 120s/2048MB 起步预算（FV-005 §9.1）对**轻档充裕**；但组合爆炸类 UNSAT（PHP≥12）即便 120s 也可能不足，须收窄支持域或改用中间引理，**不得把超时负例误当 UNSAT 正证**。
- Darwin 无 `/proc`、`RLIMIT_AS` 不可内核强制内存上限（引 poc06 §4.4）：本探针内存为**观测值非硬闸**；被强杀样本 time 无 RSS 输出，记为观测缺口。
- 单文件冷调用，未覆盖增量求解 / push-pop。

## 7. 风险映射

对应 RISK-LEDGER：R-2（引擎结果误读）由「UNSAT≠证明」红线 + classify 只认 stdout 判定词缓解；
R-6（资源耗尽）由 runner SIGTERM→SIGKILL 强制取消 + 输出截断缓解。

## 8. ADR 更新说明

FV-P1 **不新增 ADR**（§4 不做清单：探针不构成正式接入、不绑选型），`关联 ADR` 留空。

## 9. 下一阶段进入条件 / 后续验证计划

- 进入 FV-P4 前置：本预算判定（P50/P95/RSS）已在 `FVP1-evidence.md` 登记为 §9.1 起步预算的证据。
- 后续验证计划：Linux/Windows 平台矩阵复验内存强制；增量 SMT、量化 NFCAM 域、bit-vector 广谱夹具留 FV-P4 正式接入前评估。
