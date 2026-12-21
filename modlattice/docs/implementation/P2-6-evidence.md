# P2-6 Model Mapping 基础能力 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-6；MLT-07-04 主要章节、ARCH-006。
> 门禁基线：P2-5 VERIFIED。

## 1 交付范围（对齐计划文档 §200~§205）

- **新 capability 模块**：`crates/modlattice-runtime/src/capability/model.rs`（536 行）
  - `ModelCapabilitySpec` 结构 + `model_catalogue()` OnceLock 登记表；
  - `ModelMappingHandler` 实现 `CapabilityHandler`，dispatch 分支覆盖两条能力；
  - `apply_mapping_rules(source, rules)` 支持三种规则：`RENAME` / `FILTER` / `COPY`；
  - `derive_element(source, kind, params)` 支持三种派生：`RENAME` / `WRAP` / `PROJECT`；
  - 派生结果附 `_derivedFrom` 追溯元数据。
- **两条 Capability**：
  - `model.mapping.apply`（Category=Model / R1 / ModelMutation / RequestKey / `model:mapping-apply`）；
  - `model.element.derive`（同上，权限 `model:element-derive`）。
- **架构门禁** `mapping_is_capability_entry_only`（architecture.rs）：
  - 两条能力已登记；
  - 映射函数 `apply_mapping_rules` / `derive_element` 仅存在于 `capability/model.rs`；
  - 其他 crate（kernel / model / requirement / schema / application / capability）不得内嵌同名函数；
  - runtime 内部除本文件外不得直接调用两个函数名（防旁路）。
- **Integration 测试**：`crates/modlattice-runtime/tests/model_mapping_e2e.rs`（9 例）。

## 2 测试执行记录

| 字段 | 值 |
|---|---|
| crate | modlattice-runtime |
| test_suite | `cargo test --workspace` |
| 净增 | 9 model unit（`capability::model::tests::*`）+ 9 model_mapping_e2e + 1 arch gate = **19 例** |

## 3 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 全绿 |
| 六项工程门禁 | `bash scripts/check.sh` | 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 无 P2-6 相关新告警 |

## 4 出口判据对账

- ✅ **模型 → 模型映射可注册**：`model_catalogue()` OnceLock 登记 + 两条 `CapabilityDefinition` 均可 `build_clean`；
- ✅ **可执行**：e2e 覆盖 rename / filter / copy 三规则联合作用 + 空规则拒绝 + 未知 kind 拒绝；
- ✅ **可追溯**：派生结果附 `_derivedFrom.kind` + `_derivedFrom.source` 字段；
- ✅ **纯函数、幂等**：e2e `apply_is_pure_function_idempotent` 断言同输入同输出。

## 5 已知缺口

- 完整转换（MLT-07-04 §5~§9 双向映射、增量维护）留阶段 4；
- 图转换 DSL 明确**不引入**（计划文档 §204 边界）；
- 映射规则到 `ModelRevision` 的落库路径属装配 rootmain，本切片只做契约侧。

## 6 结论

**P2-6 VERIFIED**：两条 Capability + 架构门禁 + Integration 9 例全绿；模型映射必经 Capability 入口纪律经源码扫描锁定。P2-7 入口契约已解锁。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-5`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属阶段 2 报告，无任何运行身份字段；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
