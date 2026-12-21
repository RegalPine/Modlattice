# P2-7 语义验证与质量门禁 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-7；MLT-07-03、MLT-07-05、ARCH-004 §5.2/§5.4。
> 门禁基线：P2-6 VERIFIED。

## 1 交付范围（对齐计划文档 §207~§212）

- **扩展类型系统**：`crates/modlattice-schema/src/types/extended_type.rs`（新建 171 行）
  - `ExtendedType` 八值 enum：`Number / Duration / Identifier / Uri / List / Set / Map / DomainType`；
  - 稳定字符串 `number / duration / identifier / uri / list / set / map / domain-type`（kebab-case）；
  - `as_str / ALL / parse / is_container` API；
  - 与 `PrimitiveType`（阶段 1 F4 十项）**分文件存放 + 词面零交集**，保证既有契约摘要不回退。
- **两条 Capability** 追加到 `capability/model.rs` catalogue（从 2 行扩到 4 行）：
  - `model.validate.semantic`（R0 / ReadOnly / None / `model:validate-semantic`）；
  - `model.quality.gate`（R0 / ReadOnly / None / `model:quality-gate`）；
  - dispatch 分支覆盖：`check_extended_shape` 做 8 类形态粗筛；`model.quality.gate` 走 ERROR/WARNING/INFO 三档阈值判定。
- **架构门禁** `type_registry_extension_is_backward_compatible`：
  - `PrimitiveType::ALL` 仍为 10 项 + 十项稳字串不变；
  - `ExtendedType::ALL` 恰为 8 项 + 与基础词面不交叉；
  - 两套 enum 分文件存放（`primitive_type.rs` / `extended_type.rs`）。
- **Integration 测试**：`crates/modlattice-runtime/tests/model_validation_e2e.rs`（9 例）。

## 2 ARCH-004 §5.2/§5.4 对齐

| §5.4 类型 | ExtendedType 变体 | 稳定字符串 | P2-7 判定 |
|---|---|---|---|
| Number | `Number` | `number` | JSON number 粗筛 |
| Duration | `Duration` | `duration` | ISO-8601 `P` 前缀粗筛 |
| Identifier | `Identifier` | `identifier` | 非空字符串 |
| URI | `Uri` | `uri` | 含 `scheme:` |
| List | `List` | `list` | JSON array |
| Set | `Set` | `set` | JSON array（去重属阶段 3 语义级） |
| Map | `Map` | `map` | JSON object |
| Domain Type | `DomainType` | `domain-type` | 具名引用字符串 |

## 3 测试执行记录

| 字段 | 值 |
|---|---|
| crate | modlattice-schema / modlattice-runtime |
| 净增 | 5 ExtendedType unit + 9 model_validation_e2e + 1 arch gate + 1 catalogue 更新 = **16 例** |

## 4 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 全绿 |
| 六项工程门禁 | `bash scripts/check.sh` | 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 无 P2-7 相关新告警 |

## 5 出口判据对账

- ✅ **ARCH-004 §5.2/§5.4 全部对齐**：8 类 ExtendedType 齐 + 8 类正例走通；
- ✅ **质量门禁判定可执行**：`model.quality.gate` 三档阈值（maxError / maxWarning / maxInfo），e2e `gate_blocks_when_any_error_present` + `gate_honors_custom_thresholds` 覆盖正反路径；
- ✅ **类型系统扩展向后兼容**：`type_registry_extension_is_backward_compatible` 门禁通过；PrimitiveType 十项未改一字；
- ✅ **不落 Operation**：F4 已登记缺口保持（本切片只落类型形态，不落 Operation 元模型）；
- ✅ **不引入流式校验**：ADR-003 前置未满足则保持。

## 6 已知缺口

- Set 的去重语义判定当前只走 JSON array 粗筛，元素哈希去重属阶段 3 完善；
- Duration 的算术（相加、比较）留阶段 3；本切片只做 `P` 前缀形态判定；
- Domain Type 引用的具名类型注册表联动（`TypeRegistry`）留阶段 3 与 P4 一并接入。

## 7 结论

**P2-7 VERIFIED**：ExtendedType 八类 + 两条 Capability + Integration 9 例 + 架构门禁向后兼容全通过。P2-8 入口契约已解锁。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-6`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属阶段 2 报告，无任何运行身份字段；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
