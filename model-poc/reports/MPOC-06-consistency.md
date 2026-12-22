# MPOC-06 · 跨模型一致性探针（MDP2-03）

- 对应卡：MDP2-03 · 结论：**PASS** · 探针：`probes/consistency.py`
- 判据：`detected[k] == expected[k]`（100% = 对注入清单的召回）；漏检列假阴性并判 FAIL。

## 冲突召回矩阵（类型/基数/方向/悬空）

| 冲突类 | expected（注入） | detected（召回） | 召回 | 可定位反例（元素身份对） |
|---|---|---|---|---|
| 类型 type | 1 | 1 | ✅ | `L_type`：pair(`c_probe_1`,`c_probe_4`)，offending=`c_probe_4:Package`（generalization 要求 Class） |
| 基数 cardinality | 1 | 1 | ✅ | assoc `c_probe_6`：endpoints=3 > max=1，pair(`c_probe_6`,[`c_probe_1`,`c_probe_2`,`c_probe_5`]) |
| 方向 direction | 1 | 1 | ✅ | `L_dir`：自环 pair(`c_probe_3`,`c_probe_3`) |
| 悬空 dangling | 1 | 1 | ✅ | `L_dangling`：missing=`MISSING_X`，pair(`MISSING_X`,`c_probe_5`) |

每条反例带 native_id 级元素身份对（非仅报错），依 POC-07 冲突追踪到原始元素。

## 防假绿设计

- expected 来自 `manifest.injected_conflicts`（生成侧登记），detected 由检测器**独立重算**；两侧不符即 `detected != expected` → FAIL。
- 误报同样使等式破裂（detected > expected 亦判 FAIL），非只防漏检。

## 已知限制

- 四类冲突各注入 1 条，是「最小可判定」而非「广谱冲突面」；组合冲突（如同时类型+基数）未测。
- 冲突夹具是语言无关的统一模型（elements/links/cardinality），非从真实 UML/BPMN 语义派生——真实语言的冲突规则复杂度留待 MODEL-P3。
