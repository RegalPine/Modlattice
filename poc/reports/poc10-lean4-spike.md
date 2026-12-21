---
poc: POC-10
主题: 验证引擎可行性探针 · Lean4（全定理证明器）
结论状态: 已结论（因环境 No-Go / BLOCKED）
关联规范: [MLT-FV-005 §7.3, §8.4, MLT-FV-001 §6.6]
关联 ADR:
crate: poc/poc10-lean4-spike/
测试: poc/poc10-lean4-spike/tests/
commit: <提交后回填>
---

# POC-10 验证报告：Lean4 引擎可行性探针

## 1. 验证目标（回指 FV-005 §18 Lean4=P1）

以 throwaway 探针取得 Lean4 的真实编译成本与**公理审计能力**（`#print axioms`），验证「证成即
EXACT、无有界近似」的语义定位。**不构成正式接入、不绑选型**。经 `lean <file>.lean` 子进程驱动。

## 2. 环境与工具链指纹

- OS / arch：Darwin 26.7.3 arm64（Apple Silicon）
- 引擎安装：`elan`（brew `elan-init`）已就位，shim 二进制 `~/.elan/bin/lean` 在 PATH；
  但 **`lean` 工具链不可得** —— `elan toolchain list` = `no installed toolchains`，
  `elan toolchain install leanprover/lean4:v4.37.0` 反复以网络故障退出
  （`SSL connect error / Recv failure: Connection reset by peer`、`Timeout was reached
  Less than 10 bytes/sec transferred the last 30 seconds`）。FV-P1 硬约束**禁用 wget/curl 直下网络资源**。

## 3. 验证内容与方法

- 探针已实现完整能力：`lean_ok`（`theorem t : True := trivial`）/`lean_sorry`（`by sorry`）夹具、
  `parse_axioms` 解析 `axioms for <decl>: …` 与 `No axioms!`、`classify_axioms` 依 `CORE_AXIOMS`
  区分 Proven/HasSorry/Unregistered、`CORE_AXIOMS`=`propext/Classical.choice/Quot.sound/funext/ofReduceBool`。
- **真实就绪探测** `lean_ready()`：不只看 shim 二进制在否（elan 场景恒在），而须 `lean --version` **零退出**；
  工具链缺失时该命令触发懒下载并挂起 → 30s 外部超时强杀 → 判 `None`（BLOCKED），双路径不误入真实执行分支。
- 双路径设计：缺工具链 → `cargo test` 早返回跳过（门禁恒绿），driver 打印 BLOCKED。
- **本轮真实执行状态**：因工具链不可得，走环境缺件降级，未产生任何伪造的公理集/延迟。

## 4. 结果与证据

- `cargo test -p poc10-lean4-spike` → 集成测试 **SKIP**（`lean_ready()`=None），
  单元 `parse_axioms_standard_form`/`classify_axioms_rules`/`sorry_fixture_requests_axioms` 全绿。
- driver `cargo run` → 打印「环境缺件 … 已结论（因环境 No-Go / BLOCKED）」，无伪造数据。
- 原始日志：`modlattice/docs/implementation/_raw/fvp1-lean-probe.txt`（driver 输出）。

## 5. 结论（三轴分列，四值取一）

| 轴 | 取值 |
|---|---|
| 转换保真度（FV-005 §7.3） | 证成语义为 `EXACT`（无有界近似）；**本轨道无 mathlib**，可用引理受限，超出核心基座的构造须 `UNSUPPORTED`（本域无实测样本，取语义判定） |
| 引擎原生结果 | 未能取得真实 `#print axioms` 运行结果（环境 No-Go） |
| 计划门禁 | **因环境 No-Go / BLOCKED**（引擎可得性受阻，非能力否决） |

## 6. 已知限制（§14.1）

- **无真实性能数据**：只交付可运行的探针代码与公理审计逻辑，编译成本须工具链可得环境补采。
- 语义红线（设计已内置）：`sorryAx` 出现即「未证明」；核心公理之外的公理须登记方可采信；
  **无 mathlib 声明不得以 UNKNOWN 冒充能力**——本轨道**不支持 FV-001 §6.6 的 V3**（显式声明）。
- 就绪判定用 `lean --version` 零退出而非 shim 存在，避免 elan「有壳无工具链」假可用导致断言假红。
- 补齐工具链后无需改代码即可实跑（`lean_ready()` 自动转 Go 分支）。

## 7. 风险映射

R-2（结果误读）由「sorryAx=未证 / 非公理须登记」分类语义缓解；R-6（懒下载挂起）由 `lean_ready` 外部 30s 超时强杀缓解。

## 8. ADR 更新说明

FV-P1 不新增 ADR（不绑选型），`关联 ADR` 留空。

## 9. 下一阶段进入条件 / 后续验证计划

- 后续验证计划：在允许获取 Lean 工具链（elan 镜像稳定或代理）的环境重跑本探针，采集 `lean_ok`×21 编译延迟
  与 `#print axioms` 真实公理集，验证 V3 不支持边界与 mathlib 依赖面。
- 补采预算前，FV-P4/P5 **不得**将 Lean4 计入已验证引擎矩阵；本轨道**不支持 FV-001 §6.6 V3** 须随结论传递。
