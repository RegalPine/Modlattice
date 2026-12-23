---
name: modlattice-requirement-modeling
description: 用 Modlattice 规范体系对真实需求文档（docx/pdf/md）做需求建模：requirement.spec 实例、四维度 findings、质量评价报告。当用户要求"对需求文档建模"、"用 Modlattice 建模"、"评价需求质量"、"dogfooding"时使用此技能。
---

# Modlattice 需求建模

对一份真实需求文档执行 Modlattice Phase1 式建模并输出质量评价。产出一个交付目录，含：
`requirement-specs.json`、`findings.json`、`README.md`（主报告），以及可复现校验。

建模过程**优先使用 `modlattice` MCP 服务**（stdio，二进制 `modlattice-local mcp-stdio`，
33 个工具）真实执行链路，手工 JSON 仅在 MCP 不可用时作为降级方案。

## 前置：读取权威契约（建模前必读，勿凭记忆）

| 文件 | 用途 |
| --- | --- |
| `modlattice/crates/modlattice-requirement/schemas/requirement.schema.json` | requirement.spec 的 JSON Schema 硬契约（必填段、枚举、additionalProperties=false） |
| `docs/specs/05-*/MLT-05-02*` | 需求识别/原子化/九类主分类（BR/UR/FR/QR/CR/DR/IR/SR/OR）/七维质量 |
| `docs/specs/05-*/MLT-05-07*` | 五层模型体系、Modeling Readiness、映射类型 |
| `modlattice/examples/taskflow/src/e2e/phase1_requirement.rs` | 真实链路参照：import→extract→create→detect→clarify/decide→confirm→freeze |

## 工作流

```
进度清单：
- [ ] 1. 提取需求文本（保留行号锚点）
- [ ] 2. 全貌梳理（模块地图 + Actor 识别）
- [ ] 3. 编写 requirement.spec 实例（代表性与分类覆盖优先）
- [ ] 4. 编写四维度 findings + readiness 判定
- [ ] 5. 运行 validate.py 直至全部通过
- [ ] 6. 撰写主报告 README.md（五层落点 + 双重质量评价）
```

**1. 提取文本**：docx 无现成工具时按 ZIP 处理：`unzip -o file.docx -d /tmp/x`，用 Python
标准库 `xml.etree` 解析 `word/document.xml`（w:p 段落 / w:tbl 表格 / pStyle 标题），输出带
`L<行号>` 锚点的纯文本。pdf 优先文本层提取，扫描件才用 OCR。

**2. 全貌梳理**：按文档标题层级列模块地图，估算功能项规模；识别 Actor 类别
（SYSTEM/USER/ROLE/EXTERNAL_SERVICE/DEVICE/DATA_SOURCE，见 schema 枚举）。

**2.5 MCP 驱动链路（推荐主路径）**：按 Phase1 顺序调用 `modlattice` MCP 工具，
让服务端做真实的存储/检测/冻结，本地产物作为其可读化导出：

| 步骤 | MCP 工具 | 说明 |
| --- | --- | --- |
| 导入源文档 | `requirement.source.import` | 服务端登记需求来源 |
| 结构抽取 | `requirement.structure.extract` | 获得候选需求元素 |
| 建需求模型 | `requirement.model.create` / `requirement.element.add` / `requirement.element.update` | 逐条落入 spec 元素 |
| 四维度检测 | `requirement.analysis.detect` | AMBIGUITY/COMPLETENESS/CONFLICT/VERIFIABILITY |
| 记录与澄清 | `requirement.finding.record` / `requirement.clarification.open` / `requirement.clarification.resolve` | findings 与澄清闭环 |
| 确认与冻结 | `requirement.model.update`(confirm) → `requirement.baseline.freeze` | 读回用 `requirement.model.read` |

注意事项：
- 服务端数据目录为 `~/.modlattice`（可用 env `MODLATTICE_DATA_DIR` 覆盖）；
  历史上曾因相对 cwd 在只读目录启动失败，若报 "Read-only file system" 先检查
  二进制是否为修复后版本（`modlattice-local version` + 启动是否落盘 ~/.modlattice）。
- 调用前先用 MCP 工具 schema 确认真实参数，勿凭工具名猜字段。
- 冻结后以 `requirement.model.read` 回读结果核对交付目录内的 JSON 实例。

**3. spec 实例**：
- 超大文档（>100 功能项）不穷举，选 8–12 条代表性需求，尽量覆盖 9 类主分类；
  空分类本身就是缺口证据，在报告中指出。
- 每条必填七段：identity/category/statement/actors/behavior/acceptanceCriteria/traceability。
- traceability.sourceReferences 形如 `原文档名#L650`，必须真实可回溯。
- 原文缺数字时诚实写 `value:"TBD"` 并把该 AC 的 status 设为 `BLOCKED`；
  **waiver 只允许出现在 status=WAIVED 的 AC 上**（MLT-05-03 §11.3 双向绑定）。
- UUID 建议用可识别的占位段（如 `0180f2c0-0000-7000-8000-0000000000XX`）便于索引。

**4. findings**：四维度 AMBIGUITY / COMPLETENESS / CONFLICT / VERIFIABILITY，每条含
id、dimension、severity（BLOCKER/MAJOR/MINOR）、evidence（行号引用）、recommendation。
末尾给 Modeling Readiness 判定（Not Ready / Ready With Conditions / Ready / Approved）
与 blockers 列表。

**5. 校验**：运行 `python3 scripts/validate.py <交付目录>`，直读仓库权威 schema 复检
必填段/枚举/基数/waiver 双向绑定/sourceReferences。全部通过才可交付。

**6. 主报告**结构见 [report-template.md](report-template.md)：源需求画像 → 方法对齐 →
实例索引与分类覆盖矩阵 → 五层模型落点与成熟度 → 双重质量评价（源文档七维评级 +
Modlattice 契合度优劣势）→ 结论与补建模顺序。

## 纪律

- No Silent Completion：不臆造原文没有的数字/规则；缺口转为 findings，不静默填补。
- 只在新目录内写文件，不改动仓库其他内容。
- 校验脚本必须离线可跑（仅 Python 标准库）。
