# MPOC-18 · 多维资源预算与有界队列骨架（MDP2-05）

- 对应卡：MDP2-05 · 结论：**PASS** · 探针：`probes/budget.py --selftest`
- 镜像语义而非复制产品码；零耦合（不 import 产品码/不拉求解器子进程）。

## 骨架与产品对齐

| 探针结构 | 逐字对齐对象 | 关键语义 |
|---|---|---|
| `ProbeBudget{timeout_ms,max_stdout_bytes,max_stderr_bytes}` | `formal-engine/src/process_port.rs::ResourceBudget` | 三字段名/型逐字一致 |
| `ProbeGate::try_acquire()` | `application/src/verification/budget.rs::EngineGate` | 满即 `None`=BLOCKED，**不排队、不自旋** |
| `ProbePermit.release()` / `__exit__` | `EnginePermit::Drop` | 归还槽位 |
| 档位 LIGHT/STANDARD | `budget.rs` | 15000/120000ms、64/256KiB |

## 确定性 BLOCKED 测试（禁 sleep 竞态）

| 断言 | 实测 |
|---|---|
| 占满 2 → 第 3 次 `try_acquire` 返回 None | ✅ third_blocked |
| 期间队列长度恒 0（不排队） | ✅ queue_stays_empty |
| `release` 1 个后再取 → Accepted | ✅ reacquire_accepted |
| `BoundedQueue` cap 满后 enqueue 拒入 | ✅ bounded_queue_rejects |

## POC-18 §8.1 十二维 → 现仓可投影字段映射

| §8.1 维度 | 现仓投影 | 处置 |
|---|---|---|
| WallClockTimeout | `timeout_ms` | **PROJECTED**（有实现） |
| BudgetId / ExecutionId | 无 ResourceBudget 内字段 | 探针用 execution_id 承担（PARTIAL） |
| CpuQuota/MemoryLimit/DiskLimit/NetworkPolicy/ProcessLimit/CpuTimeLimit/Priority/CancellationPolicy/BudgetStatus | **现仓无实现** | 无实测 → **承接 MODEL-P7** |
| （反向）max_stdout_bytes / max_stderr_bytes | 有实现、§8.1 无对应 | 输出前缀上界，非 12 维 |

依 MC-13：以现仓为准，不臆造不可投影字段；§8.3 的 2GiB/60s 等是**规范建议值非实测**。

## 已知限制

- 单线程骨架，无真实并发争用（真并发配额/取消留 MODEL-P7）；`ProbeGate` 非线程安全，仅演示语义。
