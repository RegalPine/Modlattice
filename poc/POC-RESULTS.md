# PoC 结论登记表（POC-RESULTS）

> 阶段 0 全部 POC 的结论状态唯一视图。**「已结论」必须附验证报告路径 + commit 后方可置位**，且与 `docs/adr/index.md` 对应 ADR 同步推进为 ACCEPTED；缺证据一律保持「候选 / 待验证」，**严禁置为已结论**（ARCH-015 §4.2 / ARCH-000 §7 约束 8）。
>
> 三态 ↔ ADR 状态映射：`候选`↔PROPOSED / `待验证`↔DEFERRED / `已结论`↔ACCEPTED。

| PoC | 主题 | 深度 | 结论状态 | 验证报告 | 关联 ADR | 后续验证计划 |
|---|---|---|---|---|---|---|
| POC-01 | Domain Core（领域内核/错误/事件/边界） | 全深度 | 已结论 | `poc/reports/poc01-domain-core.md` | ADR-001/002/005（ACCEPTED） | 阶段 1 F2 正式实现 |
| POC-02 | Model & Schema Runtime | 全深度 | 已结论 | `poc/reports/poc02-model-schema.md` | ADR-003（ACCEPTED，类型系统统一子项 DEFERRED） | 流式解析/类型系统裁决留后续 |
| POC-03 | Repository & Traceability（SQLite 选型/T1-T2） | 全深度 | 已结论 | `poc/reports/poc03-repository-traceability.md` | ADR-004（ACCEPTED）、ADR-010/014（ACCEPTED*，子项 DEFERRED） | 多进程并发/掉电注入/PG 实跑留阶段 1、7 |
| POC-04 | Prototype & Generation | 预研 spike | 待验证 | `poc/reports/poc04-generation-spike.md` | ADR-007（PROPOSED）、ADR-008（DEFERRED） | 阶段 4 完整验证（Mapping/Planner/Journal/增量策略） |
| POC-05 | Agent & MCP | 预研 spike | 待验证 | `poc/reports/poc05-agent-mcp-spike.md` | ADR-006（PROPOSED）、ADR-013（DEFERRED） | 阶段 3 完整验证（§11.2 未验 6 项：Capability Registry/Resources/Prompts/身份权限/高风险审批/执行记录 + stdio与Streamable-HTTP 传输） |
| POC-06 | Workspace & Execution（工作区安全边界 + 执行控制与恢复） | 预研 spike | 待验证 | `poc/reports/poc06-workspace-exec-spike.md` | ADR-009（DEFERRED）、ADR-011/015（PROPOSED） | 阶段 5/6/7 完整验证（§12.2 未验 5 项：File Scanner/Diff Analyzer/Sync Plan/Execution Provider/服务端 Worker；另有 R-11 内存隔离需 Linux+Windows 平台矩阵复验） |
| POC-07 | 引擎可行性探针 · Z3（SMT） | throwaway 探针 | 已结论（Go） | `poc/reports/poc07-z3-spike.md` | 无 | FV-P4 前 Linux/Win 内存复验 + 增量 SMT/广谱夹具 |
| POC-08 | 引擎可行性探针 · Alloy（有界模型查找） | throwaway 探针 | 已结论（Go，限定有界语义） | `poc/reports/poc08-alloy-spike.md` | 无 | FV-P4 常驻 CLI 分离求解耗时 + 更大关系域 scope 曲线 |
| POC-09 | 引擎可行性探针 · TLA+/TLC（有限模型检查） | throwaway 探针 | 已结论（因环境 No-Go / BLOCKED） | `poc/reports/poc09-tlaplus-spike.md` | 无 | jar 可得环境重跑，采集状态空间八要素 + 反例轨迹重放 |
| POC-10 | 引擎可行性探针 · Lean4（定理证明） | throwaway 探针 | 已结论（因环境 No-Go / BLOCKED） | `poc/reports/poc10-lean4-spike.md` | 无 | 工具链可得环境重跑，采集 `#print axioms` 公理审计 + 编译延迟；声明不支持 FV-001 §6.6 V3 |

## 出口判据对照（分阶段计划 §3 / ARCH-015 §14.1）

- [x] POC-01~03 已有结论（源码+自动化测试+验证报告+性能证据+已知限制+风险+ADR 更新+阶段 1 进入条件）——七要素逐项对照见 `../docs/adr/M0-EXIT-REVIEW.md` §1（15 / 17 / 13 项测试全绿，三组均有 `benches/` 实测数据）。
- [x] POC-04~06 至少给出明确「待验证/候选」状态与后续验证计划——见 `M0-EXIT-REVIEW.md` §2（15 / 12 / 39 项全绿 + 各报告 §9 后续验证计划）。
- [x] 未验证方案未写成既成事实——预研关联的 ADR-006/007/008/009/011/013/015 全为 PROPOSED/DEFERRED，无一份 ACCEPTED；由 `python3 poc/scripts/xref-check.py` 自动拦截（已纳入 `poc/scripts/check.sh`）。
- [x] **证据闭环已完成**：阶段 0 全部产物（`.gitignore`、`README.md`、`docs/adr/`、`docs/plans/`、`poc/`，共 120 个文件）已于 commit `d1d5825` 入库，6 份报告与 14 份 ADR 的 commit 字段已回填为该哈希（回填本身在下一个 commit，不改变证据内容）。

> 每次 PoC 交付后更新本表与 `docs/adr/index.md`，保持双向一致；一致性由 `poc/scripts/xref-check.py` 校验。
>
> **commit 已回填**：POC-01~06 的报告与全部 ADR 的 `commit` 字段主值为 `d1d5825`（阶段 0 证据入库 commit）；计划明列但首轮缺失的两项证据已在后续实测 commit 补齐并在 commit 字段并列标注：`ea39e02`（POC-02 大文档流式 vs 全量内存峰值）、`5dc8ee9`（POC-01 事件发射吞吐基准）。`docs/adr/index.md` 的证据位置采用 `报告路径@d1d5825` 记法。本表与台账、报告、ADR 四处一致性仍由 `poc/scripts/xref-check.py` 逐项校验（含对 commit 字段与 `@sha` 记法的 git 历史存在性校验）。
