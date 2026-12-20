# Modlattice ADR 治理机制

本目录是 Modlattice 的**架构决策记录（Architecture Decision Record）与风险台账**，跨阶段持久存在。它是 `MLT-ARCH-015` §4「ADR 治理机制」的落地载体，也是阶段 0 任务 P0-0.1「建立 ADR 机制与决策登记流程」的交付物。

> 治理产物独立于 `poc/`：即使 PoC 脚手架被整体移除，ADR 与风险台账仍留存。

## 文件

- `template.md` — ADR 单条记录模板（逐字段复刻 ARCH-015 §4.1）。
- `index.md` — ADR 决策台账（编号目录 + 状态 + 关联 POC + 证据位置）。
- `RISK-LEDGER.md` — 技术风险与未决项台账（P0-0.8）。
- `M0-EXIT-REVIEW.md` — 阶段 0 出口评审（七要素逐项对照 + ACCEPTED/DEFERRED 清单 + M0 判定）。
- `MLT-ADR-NNN-*.md` — 各条具体决策记录。

## 编号规则（ARCH-015 §4.4）

统一使用 `MLT-ADR-NNN`。根 `docs/adr/index.md` 是根与实施两目录唯一登记表，编号须同步 ARCH-015 §4.4（001～024；023／024 为 B05 预留）。目录外新增编号先全局查重，再按变更治理回写规范与台账；已被不同主题占用时停止报告，不自动换号。xref 同时核对编号集合、重复编号和主记录路径，不能仅比较行数。

根 ADR-019／020 保留模板引擎／Journal 历史编号；实施 rmcp／stdio 记录分别重编号为 ADR-021／022。实施 ADR-006 仅为补充，须声明 `登记角色=IMPLEMENTATION_SUPPLEMENT` 和有效 `所属 ADR`，不允许第二份同编号主记录。

## 状态词表（ARCH-015 §4.2）

| 状态 | 含义 |
|---|---|
| PROPOSED | 已提出，尚未批准 |
| ACCEPTED | 已正式接受 |
| REJECTED | 已明确拒绝 |
| DEFERRED | 暂缓决策 |
| SUPERSEDED | 已被新决策替代 |

**硬性约束**：ADR 状态必须明确，不允许将候选方案直接写为 ACCEPTED（ARCH-015 §4.2）。无 PoC 证据者保持 PROPOSED；已排期未验证者标 DEFERRED。

## 与 PoC 结论状态的映射

`poc/POC-RESULTS.md` 的三态与历史 PoC 对应的 ADR 状态映射如下；后续实施可在主记录中显式登记 `历史 PoC 状态`，当前 ACCEPTED 不倒灌为历史已验证。推进须增加独立 `Implementation Evidence` 的真实报告与可回读证据，不能复用历史预研作为完整验收：

| PoC 结论状态 | ADR 状态 |
|---|---|
| 候选（有可行方向，未定） | PROPOSED |
| 待验证（已排期未做 / 证据不足） | DEFERRED |
| 已结论（有测试+报告证据） | ACCEPTED |

## 变更规则（ARCH-015 §4.3）

1. 已接受 ADR 不允许无记录地修改。
2. 架构方向发生变化时必须创建新 ADR。
3. 新 ADR 应引用被替代的旧 ADR（Supersedes / Superseded By）。
4. 领域语义、模型格式和资产身份发生变化时，必须分析历史资产兼容性。
5. ADR 必须关联受影响的规范和实现模块。
6. 重要决策必须经过相应 PoC，或明确记录免验证理由。
7. ACCEPTED 仅覆盖实现与实测范围；未执行的 PG、Linux sandbox、Remote／Desktop 维度标 BLOCKED，不能用静态骨架、feature 编译或测试总数代替实际交付。
8. 当前完整 P0 包含 Embedded stdio 和 Remote MCP；“远程留 P1”只作为旧阶段范围保留。

## 登记流程

1. 从 `index.md` 取对应编号，复制 `template.md` 为 `MLT-ADR-NNN-<短名>.md`。
2. 初值置 PROPOSED，填写 Context / Decision Drivers / Considered Options。
3. PoC 完成后，在 Validation Evidence 填入 `poc/` 代码路径、测试、报告路径、commit_id、性能数据。
4. 有充分证据且经决策负责人批准后，推进为 ACCEPTED 并在 `index.md` 补录负责人与日期；否则保持 PROPOSED/DEFERRED。
5. 涉及可逆性评估时，在 Consequences 标注「可逆 / 半可逆 / 难逆」（ARCH-015 §2.4）。
6. 台账与证据的一致性由 `poc/scripts/xref-check.py` 自动校验（已纳入 `poc/scripts/check.sh` 末步）：报告 front-matter ↔ ADR Validation Evidence ↔ 规范章节 ↔ crate/测试路径四向必须可解析，四处状态必须一致；`commit` / `commit_id` 与台账的 `报告路径@<sha>` 若为哈希，还须在 git 历史中真实存在（防止证据指向不存在的提交）。
