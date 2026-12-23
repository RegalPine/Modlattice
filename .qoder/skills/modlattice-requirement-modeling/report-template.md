# 主报告 README.md 模板

````markdown
# <项目名> × Modlattice 建模与质量评价

## 1. 源需求画像
- 文档规模、模块地图（按标题层级）、Actor 清单
- 功能项数量级估算

## 2. 建模方法对齐（Modlattice Phase1）
import → extract → create → detect → clarify/decide → confirm → freeze
引用 taskflow 真实链路文件路径，说明本次对应产物。

## 3. requirement.spec 实例索引
| # | UUID 尾号 | 分类 | 标题 | 原文锚点 |
| --- | --- | --- | --- | --- |

分类覆盖矩阵（9 类主分类 × 是否覆盖；空类 = 缺口证据）。

## 4. 五层模型落点与成熟度
| 层 | 本次落点 | Modlattice 实现成熟度 |
| --- | --- | --- |
（Requirement / Domain / Software / Implementation / Project Instance；
Domain 层注明 model.schema.json 当前状态，如 DRAFT/blocked_on_spec）

## 5. 双重质量评价
### 5.1 源需求文档（七维：Clarity/Atomicity/Completeness/Consistency/Testability/Traceability/Source Fidelity）
每维：评级（强/中/弱）+ 依据（finding 引用 + 行号）。
### 5.2 Modlattice 契合度
优势（本需求压到哪条能力就强）/ 局限（哪层元模型未冻结导致无法落地），逐条给证据。

## 6. 结论与建议
- Modeling Readiness 判定 + blockers
- 若继续：补建模顺序（先解 BLOCKER，再扩分类覆盖，再下探 Domain 层）

## 7. 可复现说明
python3 scripts/validate.py .（相对路径按交付目录调整）
````

## findings.json 骨架

```json
{
  "document": "<源文档名>",
  "dimensions": ["AMBIGUITY", "COMPLETENESS", "CONFLICT", "VERIFIABILITY"],
  "findings": [
    {
      "id": "F-CMP-01",
      "dimension": "COMPLETENESS",
      "severity": "BLOCKER",
      "title": "...",
      "evidence": ["政策计算器.docx#L120"],
      "impact": "...",
      "recommendation": "..."
    }
  ],
  "readiness": "Ready With Conditions",
  "blockers": ["F-CMP-01"]
}
```
