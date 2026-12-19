# Modlattice

本仓库当前处于 **阶段 0：工程准备与技术 PoC**（见 `docs/plans/Modlattice 分阶段实现计划.md` §3）。

## 目录结构

- `docs/specs/` — Modlattice 规范体系（MLT-01~15、MLT-BASE、MLT-ARCH、MLT-IMPL），业务与技术语义的唯一权威。
- `docs/reviews/` — 质量审查与整改报告。
- `docs/plans/` — 分阶段实现计划（执行编排文档）。
- `docs/adr/` — 架构决策记录（ADR）与风险台账，跨阶段持久账本（见 ARCH-015 §4）；含 `M0-EXIT-REVIEW.md` 阶段 0 出口评审（已 ACCEPTED / 仍 DEFERRED 清单）。
- `poc/` — 阶段 0 技术选型验证用的**独立 Cargo workspace**。

## 重要声明

- `poc/` 与阶段 1 的正式工程 `modlattice/`（规划见 MLT-IMPL-01 §5）**物理隔离**：PoC 代码是一次性验证脚手架，视为可弃，不进入产品依赖链。
- **PoC 结论在对应 ADR 标记为 `ACCEPTED` 之前，不代表技术选型已经冻结。** 未验证方案不得写成既成事实（MLT-ARCH-000 §7 约束 8）。
- 本 README 不描述产品功能，避免在验证完成前形成既成事实表述。
