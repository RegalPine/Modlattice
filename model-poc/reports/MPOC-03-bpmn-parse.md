# MPOC-03 · BPMN 解析保真与身份稳定（MDP2-02）

- 对应卡：MDP2-02 · 结论：**PASS** · 探针：`probes/parse_bpmn.py` + `probes/identity_stability.py`
- 复算命令：`cd model-poc/probes && python3 identity_stability.py`

## 判据实测（BPMN）

| 判据 | 实测 |
|---|---|
| 身份稳定（跨进程 digest 相等） | **相等**（digest 前缀 `09d0d64d76fa0c0f`） |
| 改名不改身份 | **相等** |
| 注入未知等值 `detected == injected` | **5 == 5** |
| 每条未知可回源（tag + id） | **True** |
| 结构可还原 | **75 == 75**（30 任务 + 5 未知 + 40 sequenceFlow） |

未知项 ID（== manifest `unknown_ids.probe.bpmn`）：`BUNK_0..BUNK_4`（`customExtension` 元素）。

## 已知限制

- 仅覆盖流程骨架（startEvent/endEvent/task/userTask/serviceTask/网关/sequenceFlow）；未建模 BPMN 语义（令牌流、事件子流程、边界事件）。
- 忽略 `definitions` 容器外壳（不计入身份/未知）；对命名空间前缀按 local tag 归一，跨厂商 BPMN 变体差异留待正式 Adapter。
- `xml.etree` 默认解析器同上（可信夹具前提）。
