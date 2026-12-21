---
poc: POC-08
主题: 验证引擎可行性探针 · Alloy（有界模型查找）
结论状态: 已结论（Go，限定有界语义）
关联规范: [MLT-FV-005 §7.3, §8.2]
关联 ADR:
crate: poc/poc08-alloy-spike/
测试: poc/poc08-alloy-spike/tests/
commit: <提交后回填>
---

# POC-08 验证报告：Alloy 引擎可行性探针

## 1. 验证目标（回指 FV-005 §18 Alloy=P1）

以 throwaway 探针取得 Alloy 的**真实运行成本与失效模式**，重点验证 scope–时间关系与
「无反例 ≠ 无界证明」的 BOUNDED_PASS 语义损失。**不构成正式接入、不引入求解器 crate**。
经 `java -jar <alloy>.jar exec -f <model>` 子进程驱动（复用 `poc/poc-probe-common/`）。

## 2. 环境与工具链指纹

- OS / arch：Darwin 26.7.3 arm64；JVM：`openjdk 21.0.13.1 LTS`
- 引擎：Alloy Analyzer 6.2.0（brew `alloy-analyzer`，jar `org.alloytools.alloy.dist-6.2.0.jar`）
- CLI 入口为 `exec -f`（**非** 旧版 `alloy4.cli.Main`）；scope 经模型内 `for N` 控制（本 build 不支持 `exactly`）。

## 3. 验证内容与方法

- 三类夹具（scope 写入证据）：`run {}`→SAT；`check AllTrue`（恒真）→UNSAT；`check Single for N`→N=1 无反例、N≥2 反例。
- scope 递增：`check Single for N`，N=2/4/6/8/10，采集墙钟延迟（含 JVM 冷启动）与峰值 RSS。
- **关键语义**：本 CLI 对 `check` 求解**否定**——`SAT` = 找到反例（断言无效），`UNSAT` = 无反例（有界内有效）；分类逐行取 `check`/`run` 裁决行，避免告警文本污染。

## 4. 结果与证据（实测性能段）

夹具判定：sat=Satisfied(exit0)、proven=NoCounterexample(exit0)、counter=Counterexample(exit0)。

- scope 延迟（n=5 小样本）：min≈3703 P50≈3742 P95≈4858 ms——**由 JVM 冷启动主导**，非纯搜索成本。
- 峰值 RSS：≈89–92 MiB（`/usr/bin/time -l` 内核记账）。
- 越界行为：`check Single for 1`→NoCounterexample；`check Single for 3`→Counterexample（**scope 决定结论**，实证有界语义）。
- 原始日志：`modlattice/docs/implementation/_raw/fvp1-alloy-probe.txt`。

## 5. 结论（三轴分列，四值取一）

| 轴 | 取值 |
|---|---|
| 转换保真度（FV-005 §7.3） | 有界模型查找对无界性质为 `SOUND_APPROXIMATION`；scope 未覆盖反例时降为 `INCOMPLETE_TRANSLATION` |
| 引擎原生结果 | 反例（带实例）/ 无反例(有界) / 可满足；均随 scope 变化 |
| 计划门禁 | **Go**，但仅限有界实例检查用途 |

## 6. 已知限制（§14.1）

- **有限 scope 无反例 ≠ 无界证明**：BOUNDED_PASS 须附 CORE-002 §5.4 八项边界元数据（红线）。
- 单次 `exec -f` 每次冷启 JVM（P50≈3.7s），非 Alloy 内核求解时间；若要分离须常驻进程（本探针不做）。
- 本 build `run` 不接受 `for exactly`；`true` 字面量不存在（用空体 `run`）。
- 内存为观测值非硬闸（Darwin，引 poc06 §4.4）。

## 7. 风险映射

R-2（引擎结果误读）由「SAT/UNSAT 反向语义」文档化 + 逐行分类缓解；R-6（资源）由 runner 超时强杀缓解。

## 8. ADR 更新说明

FV-P1 不新增 ADR（不绑选型），`关联 ADR` 留空。

## 9. 下一阶段进入条件 / 后续验证计划

- 进入 FV-P4 前置：JVM 冷启动成本已计入 `FVP1-evidence.md` 预算判定。
- 后续验证计划：常驻 CLI 分离求解耗时、更大关系域 scope 倍增曲线、反例轨迹最小化留 FV-P4。
