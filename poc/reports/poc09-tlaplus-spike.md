---
poc: POC-09
主题: 验证引擎可行性探针 · TLA+/TLC（有限状态模型检查）
结论状态: 已结论（因环境 No-Go / BLOCKED）
关联规范: [MLT-FV-005 §7.3, §8.3]
关联 ADR:
crate: poc/poc09-tlaplus-spike/
测试: poc/poc09-tlaplus-spike/tests/
commit: b8c0121
---

# POC-09 验证报告：TLA+/TLC 引擎可行性探针

## 1. 验证目标（回指 FV-005 §18 TLA+=P1）

以 throwaway 探针取得 TLC 的真实成本与**状态空间八要素**（FV-008 §11.3），验证「有限检查完成 ≠
一般性质证明」的语义损失。**不构成正式接入**。经 `java -cp <tla2tools.jar> tlc2.TLC` 子进程驱动。

## 2. 环境与工具链指纹

- OS / arch：Darwin 26.7.3 arm64；JVM：`openjdk 21.0.13.1 LTS`（在位）
- 引擎：**`tla2tools.jar` 不可得** —— homebrew-core 无 `tla-plus`/`tla2tools` 公式（`brew search tla` 无匹配），
  本机未装 VS Code TLA+ 扩展（`find ~/.vscode/extensions` 无 jar），且 FV-P1 硬约束**禁用 wget/curl 下载网络资源**。

## 3. 验证内容与方法

- 探针已实现完整能力：`Counter` 有界计数 spec + `.cfg` 不变式、`tlc_java_args` 组装、
  `parse_stats` 解析 `states generated / distinct / left on queue / depth`（八要素可得项）、
  `classify` 区分 Completed/Counterexample/Deadlock/TooBig/Error。
- 双路径设计：缺 jar / 缺 java → `cargo test` 早返回跳过（门禁恒绿），driver 打印 BLOCKED。
- **本轮真实执行状态**：因 jar 不可得，走环境缺件降级，未产生任何伪造的 exit_code / 状态数。

## 4. 结果与证据

- `cargo test -p poc09-tlaplus-spike` → 集成测试 **SKIP**（缺 tla2tools.jar），单元分类/解析测试全绿。
- driver `cargo run` → 打印「环境缺件 … 已结论（因环境 No-Go / BLOCKED）」，无伪造数据。
- 原始日志：`modlattice/docs/implementation/_raw/fvp1-tlaplus-probe.txt`（driver 输出）。

## 5. 结论（三轴分列，四值取一）

| 轴 | 取值 |
|---|---|
| 转换保真度（FV-005 §7.3） | 有限状态检查对无限/一般性质为 `INCOMPLETE_TRANSLATION`；超限为 `UNSUPPORTED`（本域无实测样本，取语义判定） |
| 引擎原生结果 | 未能取得真实运行结果（环境 No-Go） |
| 计划门禁 | **因环境 No-Go / BLOCKED**（引擎可得性受阻，非能力否决） |

## 6. 已知限制（§14.1）

- **无真实性能数据**：本探针只交付可运行的探针代码与分类/取证逻辑，成本数据须在 jar 可得环境补采。
- 语义红线（设计已内置）：TLC 完成仅代表**该有限状态空间已穷举**（`-success`）；无限/一般性质未证明；
  超限一律 BOUNDED_PASS + 边界元数据（CORE-002 §5.4）；**绝不以超时/未完成冒充「无缺陷」**。
- jar 发现路径覆盖 VS Code 扩展缓存与 brew 落点；补齐 jar 后无需改代码即可实跑。

## 7. 风险映射

R-2（结果误读）由「完成≠证明」分类语义缓解；R-6（状态爆炸打满机器）由 driver 预设小 N 递增 + 外部超时强杀缓解（待实跑启用）。

## 8. ADR 更新说明

FV-P1 不新增 ADR（不绑选型），`关联 ADR` 留空。

## 9. 下一阶段进入条件 / 后续验证计划

- 后续验证计划（结清 FV-R-11 待取证项）：在允许获取 `tla2tools.jar` 的环境重跑本探针，采集状态数/深度/时间/内存四要素 + 反例轨迹重放（MCoutput 前缀一致性）。
- 补采预算前，FV-P4/P5 **不得**将 TLC 计入已验证引擎矩阵。
