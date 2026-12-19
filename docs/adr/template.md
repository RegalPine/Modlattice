# MLT-ADR-NNN：<决策标题>

> 本模板逐字段复刻 `MLT-ARCH-015` §4.1 ADR 结构。新建 ADR 时复制本文件为 `MLT-ADR-NNN-<短名>.md`，`NNN` **只能取自 ARCH-015 §4.4 的已登记编号**（见 `index.md`），不得另造。状态取值只能是 §4.2 的五态之一。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-NNN |
| Title | <决策标题> |
| Status | PROPOSED / ACCEPTED / REJECTED / DEFERRED / SUPERSEDED |
| 决策负责人 | <姓名/角色，缺证据时留空> |
| 日期 | <YYYY-MM-DD，批准时填写> |
| 关联规范 | <MLT-XX-YY §章节> |
| 关联 POC | <POC-0N / 无> |

## Context

<当前面临的问题、约束与背景。引用相关规范章节。>

## Decision Drivers

<驱动决策的因素：性能、可维护性、可逆性、依赖规模、跨平台、测试性、规范约束等。>

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| 选项 A | | | |
| 选项 B | | | |

## Decision

<最终选择的方案。若尚无 PoC 证据，状态须保持 PROPOSED，不得写为 ACCEPTED（ARCH-015 §4.2）。>

## Rationale

<为什么这样选，如何回应 Decision Drivers。>

## Consequences

<决策带来的影响、后续工作、需要更新的规范/模块/测试。>

- **可逆性**：可逆 / 半可逆 / 难逆（依据 ARCH-015 §2.4；影响领域模型、资产格式、Schema 语义、生成结果的基础决策须做更严格兼容性与迁移治理）。

## Risks

<该决策引入或残留的风险，映射到 `RISK-LEDGER.md` 的风险编号。>

## Validation Evidence

<PoC 源代码路径、自动化测试路径、验证报告路径、commit_id、性能/资源数据。重要决策必须有 PoC 证据或明确记录免验证理由（ARCH-015 §2.3 / §4.3）。>

## Related Documents

<受影响的规范、其他 ADR、实现模块、追踪关系。>

## Supersedes / Superseded By

- Supersedes: <MLT-ADR-XXX / 无>
- Superseded By: <MLT-ADR-XXX / 无>
