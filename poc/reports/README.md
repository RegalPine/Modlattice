# PoC 验证报告索引

每组 PoC 一份验证报告，严格套用 `_template.md` 的 ARCH-015 §14.1 七要素。本索引是「阶段 0 是否真完成」的权威视图之一，须与 `../POC-RESULTS.md`、`../../docs/adr/index.md` 三向一致。

| 报告 | PoC | 结论状态 | 关联 ADR |
|---|---|---|---|
| `poc01-domain-core.md` | POC-01 | 已结论 | ADR-001/002/005（ACCEPTED） |
| `poc02-model-schema.md` | POC-02 | 已结论（类型系统统一子项 DEFERRED） | ADR-003（ACCEPTED*） |
| `poc03-repository-traceability.md` | POC-03 | 已结论（PG 与追溯深度子项 DEFERRED） | ADR-004（ACCEPTED）、ADR-010/014（ACCEPTED*） |
| `poc04-generation-spike.md` | POC-04 | 待验证（预研） | ADR-007（PROPOSED）/ADR-008（DEFERRED）（严禁 ACCEPTED） |
| `poc05-agent-mcp-spike.md` | POC-05 | 待验证（预研） | ADR-006（PROPOSED）/ADR-013（DEFERRED）（严禁 ACCEPTED） |
| `poc06-workspace-exec-spike.md` | POC-06 | 待验证（预研） | ADR-009（DEFERRED）/ADR-011/015（PROPOSED）（严禁 ACCEPTED） |
| `poc07-z3-spike.md` | POC-07 | 已结论（Go） | 无（FV-P1 不新增 ADR） |
| `poc08-alloy-spike.md` | POC-08 | 已结论（Go，限定有界语义） | 无（FV-P1 不新增 ADR） |
| `poc09-tlaplus-spike.md` | POC-09 | 已结论（因环境 No-Go / BLOCKED） | 无（FV-P1 不新增 ADR） |
| `poc10-lean4-spike.md` | POC-10 | 已结论（因环境 No-Go / BLOCKED） | 无（FV-P1 不新增 ADR） |

> POC-01~03 属出口必须项，须齐备七要素；POC-04~06 属预研，允许未达全条件，但必须写「已知限制 + 后续验证计划」且不得写成既成事实。
>
> 阶段 0 收口结论（七要素逐项矩阵、ACCEPTED/DEFERRED 清单、M0 判定）见 `../../docs/adr/M0-EXIT-REVIEW.md`；一致性由 `../scripts/xref-check.py` 自动校验并纳入 `../scripts/check.sh` 门禁。
