# MLT-ADR-020：Generation Journal 承载面

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-020 |
| Title | Generation Journal 承载面 |
| Status | ACCEPTED |
| 决策负责人 | 阶段 4 实施团队 |
| 日期 | 阶段 4 完成时 |
| 关联规范 | MLT-ARCH-009 §8、MLT-08-04 §12 |

## Context

Generation Journal 记录每次生成操作的文件级写入历史（操作 ID、路径、内容哈希、结果），用于中断恢复与审计追踪。需要决定其承载面（内存 vs 文件 vs 数据库）。

## Decision Drivers

- 首期简单性：不需要持久化即可满足 R1 复现级别。
- 中断恢复：Journal 需支持对账，但不要求跨进程。
- 依赖约束：generation crate 不依赖 SQLite。
- 可演进性：未来可替换为持久化实现。

## Decision

首期 Journal 承载面为**内存**（`Vec<JournalEntry>`），不持久化。

### 理由

1. generation crate 不依赖 SQLite（架构约束）。
2. 首期 R1 复现级别只需同进程内可比较，不要求跨会话。
3. `GenerationJournal` 结构已预留序列化接口（`JournalEntry` 可 `Debug + Clone`）。
4. 未来可通过端口 trait 抽象替换为 SQLite 实现。

## Consequences

- `GenerationJournal` 为内存 `Vec`，进程结束即丢失。
- 中断恢复依赖调用方在生成前快照 Journal。
- 未来如需持久化，新增 `JournalRepository` 端口 trait 即可。
