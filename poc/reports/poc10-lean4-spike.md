---
poc: POC-10
主题: 验证引擎可行性探针 · Lean4（全定理证明器）
结论状态: 已结论（Go，无 mathlib 限定）
关联规范: [MLT-FV-005 §7.3, §8.4, MLT-FV-001 §6.6]
关联 ADR:
crate: poc/poc10-lean4-spike/
测试: poc/poc10-lean4-spike/tests/
commit: e08fbf1
---

# POC-10 验证报告：Lean4 引擎可行性探针

## 1. 验证目标（回指 FV-005 §18 Lean4=P1）

以 throwaway 探针取得 Lean4 的真实编译成本与**公理审计能力**（`#print axioms`），验证「证成即
EXACT、无有界近似」的语义定位。**不构成正式接入、不绑选型**。经 `lean <file>.lean` 子进程驱动。

## 2. 环境与工具链指纹

- OS / arch：Darwin 26.7.3 arm64（Apple Silicon）
- 引擎：`Lean (version 4.37.1, arm64-apple-darwin24.6.0, commit 6be762c…, Release)`
  （brew `elan-init` 装 elan → `elan toolchain install leanprover/lean4:v4.37.1`，工具链下载**首轮因网络
  反复失败/挂起，续跑后落定**；就绪判定见 §3，非仅凭 shim 存在即判可用）。
- 采集：`poc/poc-probe-common/` 统一 runner；stdout 截断 ≤64KiB，峰值 RSS 取内核记账。

## 3. 验证内容与方法

- 夹具：`lean_ok`（`theorem t : True := trivial`，预期 Proven）、`lean_sorry`（`theorem u : 1 = 2 := by sorry`，预期 HasSorry）。
- `parse_axioms` 兼容两形制：现代 `'decl' depends on axioms: [ … ]` / `'decl' does not depend on any axioms`，
  与早期 `axioms for <decl>: …`；`classify_axioms` 依 `CORE_AXIOMS`（`propext/Classical.choice/Quot.sound/funext/ofReduceBool`）
  区分 Proven / HasSorry / Unregistered。
- **真实就绪探测** `lean_ready()`：须 `lean --version` **零退出**（非仅 shim 在 PATH），规避 elan「有壳无工具链」假可用致断言假红。
- 轻档延迟：`lean_ok` ×21，最近秩 P50/P95（**首次编译含库缓存冷启动，样本间方差大**）。

## 4. 结果与证据（实测性能段）

夹具判定（派生结论 / exit / peak RSS）：ok=Proven/0/**234528KiB(≈229MiB)**、sorry=HasSorry/0/**236912KiB(≈231MiB)**。

- 轻档延迟（n=21，单文件冷编译）：min=1405 P50=**2855** P95=**10589** max=**27940** ms（**冷编译长尾显著**，禁 SLA 措辞）。
- 公理审计：`sorry` 命中 `sorryAx` → HasSorry（未证）；`trivial` 不依赖任何公理 → Proven；分类只认 `#print axioms` 行，编译告警（`declaration uses 'sorry'`）不污染判定。
- 原始日志：`modlattice/docs/implementation/_raw/fvp1-lean-probe.txt`。

## 5. 结论（三轴分列，四值取一）

| 轴 | 取值 |
|---|---|
| 转换保真度（FV-005 §7.3） | 证成语义 `EXACT`（无有界近似）；**本轨道无 mathlib**，可用引理受限，超出核心基座且未登记的构造须 `UNSUPPORTED` |
| 引擎原生结果 | `#print axioms` 公理集可解析并派生（sorryAx / 核心公理 / 需登记三类均覆盖） |
| 计划门禁 | **Go（无 mathlib 限定）** |

## 6. 已知限制（§14.1）

- 语义红线（实测内置）：`sorryAx` 出现即「未证明」；核心公理之外公理须登记方可采信；
  **无 mathlib 声明不得以 UNKNOWN 冒充能力**——本轨道**不支持 FV-001 §6.6 V3**（显式声明）。
- 冷编译长尾：首个 `lean` 调用触发库缓存构建，延迟 max/P50≈10×；正式接入须区分「缓存预热后」与「冷启动」两档预算。
- RSS≈229–231MiB 为**观测值非硬闸**：Darwin 无 `/proc`、`RLIMIT_AS` 不可内核强制（引 poc06 §4.4）。
- 仅覆盖核心基座极小定理；`by` 策略、结构递归、`#print axioms` 跨模块依赖留 FV-P4 评估。

## 7. 风险映射

R-2（结果误读）由「sorryAx=未证 / 非公理须登记」分类语义 + 只认 axioms 行缓解；R-6（懒下载挂起 / 冷编译长尾）由 `lean_ready` 零退出判定 + 外部超时强杀缓解。

## 8. ADR 更新说明

FV-P1 不新增 ADR（不绑选型），`关联 ADR` 留空。

## 9. 下一阶段进入条件 / 后续验证计划

- 进入 FV-P4 前置：本冷/热编译延迟与 RSS 已登记为 §9.1 起步预算证据；Lean 计入已验证引擎矩阵（限无 mathlib 域）。
- 后续验证计划：补 mathlib 后重估可用引理面与 V3 支持边界；区分缓存预热/冷启动两档预算；多声明跨模块 `#print axioms` 广谱夹具。
