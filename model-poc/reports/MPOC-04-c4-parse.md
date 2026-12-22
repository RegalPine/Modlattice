# MPOC-04 · C4 (Structurizr) 解析保真与身份稳定（MDP2-02）

- 对应卡：MDP2-02 · 结论：**PASS** · 探针：`probes/parse_c4.py` + `probes/identity_stability.py`
- 复算命令：`cd model-poc/probes && python3 identity_stability.py`

## 判据实测（C4）

| 判据 | 实测 |
|---|---|
| 身份稳定（跨进程 digest 相等） | **相等**（digest 前缀 `47c5a9311ff5fb30`） |
| 改名不改身份 | **相等**（身份=`(kind,native_id)`，name/description 不入身份） |
| 注入未知等值 `detected == injected` | **5 == 5** |
| 每条未知可回源（`c4:customBlocks/<id>`） | **True** |
| 结构可还原 | **75 == 75**（15 Person + 15 System + 5 Custom + 40 Relationship） |

未知项 ID（== manifest `unknown_ids.probe.c4`）：`u0..u4`（`customBlocks`）。C4 走 JSON 无 XML 风险。

## 已知限制

- 只识别 Person/System/Container/Component/Relationship 五类 tag；`customBlocks` 一律计未知（未落地自定义语义）。
- 未校验 C4 模型层级一致性（Container⊂System 等），仅做身份抽取——层级一致性检测留待正式 Adapter 或 MDP2-03 扩展。
