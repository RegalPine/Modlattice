# MPOC-02 · UML 解析保真与身份稳定（MDP2-02）

- 对应卡：MDP2-02 · 结论：**PASS** · 探针：`probes/parse_uml.py` + `probes/identity_stability.py`
- 复算命令：`cd model-poc/probes && python3 identity_stability.py`（起两个独立进程）

## 判据实测（UML）

| 判据 | 断言形式 | 实测 |
|---|---|---|
| 身份稳定（跨进程） | 两个独立 `python3` 进程各解析一次 → 两 `identities_digest` 逐字节相等 | **相等**（digest 前缀 `2655ea4787f2af27`） |
| 改名不改身份 | renamed 变体（同 `native_id`、改 `name`）digest == base | **相等**（身份=`(kind,native_id)`，不含 name） |
| 注入未知等值 | `detected_unknown_count == injected_count` | **5 == 5** |
| 每条可回源 | 每个未知带 `locator`（tag + id）+ native_id | **True** |
| 结构可还原 | identity 集合大小 == 元素数（无碰撞） | **75 == 75** |

未知项 ID（== manifest `unknown_ids.probe.uml`）：`UNK_0..UNK_4`。

## 已知限制（保真度 ≠ 语义损失）

- 本探针只解析自造可信夹具（XMI），故用 `xml.etree` 默认解析器；对**不可信外部 XMI** 存在 XXE/实体膨胀风险，正式 Adapter 须换 `defusedxml` 并禁 DTD——**留待 MODEL-P3**。
- 未覆盖 UML 完整元模型（仅 Class/Interface/Association/DataType/Enumeration/Package 六类 + 未知扩展点），非全量 XMI 保真。
