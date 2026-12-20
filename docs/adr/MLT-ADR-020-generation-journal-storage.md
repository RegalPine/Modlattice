# MLT-ADR-020：Generation Journal 承载面

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-020 |
| Title | Generation Journal 承载面 |
| Status | SUPERSEDED |
| 历史实施状态 | ACCEPTED（阶段 4 内存 Journal，仅同进程） |
| 现行承接 | ADR-009 的 Workspace JSONL 主记录；B06／B07 实施 |
| 关联实施批次 | B02、B06、B07 |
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

## Considered Options

阶段 4 选择内存 Vec，文件与数据库承载均未交付跨重启恢复。完整 P0 不接受仅内存记录；现行选择 Workspace JSONL 为恢复主记录、数据库为可重建索引，不声称二者共同 ACID。

## Decision

本记录的内存承载决策已被 ADR-009 的持久化 Workspace Journal 方向替代。B06／B07 尚需真实接线、故障注入与重启恢复，SUPERSEDED 不表示新实现已完成。

### 历史阶段 4 决策
首期 Journal 承载面为**内存**（`Vec<JournalEntry>`），不持久化。

## Rationale

1. generation crate 不依赖 SQLite（架构约束）。
2. 首期 R1 复现级别只需同进程内可比较，不要求跨会话。
3. `GenerationJournal` 结构已预留序列化接口（`JournalEntry` 可 `Debug + Clone`）。
4. 未来可通过端口 trait 抽象替换为 SQLite 实现。

## Consequences

- `GenerationJournal` 为内存 `Vec`，进程结束即丢失。
- 中断恢复依赖调用方在生成前快照 Journal。
- 未来如需持久化，新增 `JournalRepository` 端口 trait 即可。
- **可逆性**：半可逆。内存记录无持久格式；持久化必须明确 operation_id、摘要、主记录／索引及恢复协议。

## Risks

上述 Consequences 前三条是阶段 4 历史判断，不能保证重启恢复。B06／B07 不能继续以内存 Vec 冒充正式 Journal，需保留用户编辑现场、识别孤立操作和损坏行。

## Validation Evidence

- `modlattice/docs/implementation/P4-evidence.md`：历史实现记录。
- `modlattice/docs/implementation/B02-evidence.md`：现行 supersession 与尚未交付项。
- `modlattice/crates/modlattice-workspace/src/journal/writer.rs`：现有 JSONL 落点，不作为完整生成接线证据。

## Related Documents

ADR-009、ARCH-010 §12；B06、B07；实施目录原 ADR-020（stdio）现编号 ADR-022。

## Supersedes / Superseded By

Superseded By：ADR-009 的 Workspace JSONL 主记录／数据库索引方向。只替代内存承载决策，保留根 ADR-020 的历史编号，不改写 P4 当时记录。
