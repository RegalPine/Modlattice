# P2-5 完整 Model Engineering 与五层模型体系 · 交付证据

> 计划锚点：`阶段 2 需求理解与完整模型工程` §P2-5；MLT-04 系列、ARCH-003。
> 门禁基线：P2-4 VERIFIED。

## 1 交付范围（对齐计划文档 §193~§198）

- `crates/modlattice-model/src/layer.rs`：`ModelLayer` 从四值扩到 **五值**（+ `Business`）；
  - 稳定字符串 `BUSINESS` / `REQUIREMENT` / `DOMAIN` / `SOFTWARE` / `IMPLEMENTATION`；
  - `depth() -> u8` 层级堆序号（0..4）；
  - `may_reference(target) -> bool` 引用合法性判定（`self.depth() > target.depth()`）。
- 架构门禁 `model_layer_purity_preserved`（`crates/modlattice-runtime/tests/architecture.rs`，95 行）——五层词表 + depth 单调 + may_reference 不对称 + BUSINESS 顶层 / IMPLEMENTATION 底层 + ModelLayer enum 仅在 modlattice-model 定义。

## 2 五层模型可创建、可查询、可跨层引用

- **可创建**：`ModelLayer` 是 `Model` 的层级列值（F5 已就位），五值扩展不破坏既有资产（BUSINESS 是新层，旧库无需迁移）；
- **可查询**：`ModelTypeRegistry::list_by_layer(ModelLayer::Business)` 已在 `crates/modlattice-model/src/model_type/registry.rs` 支持（回归测试 `business_layer_is_top_and_purity_holds` 通过）；
- **可跨层引用**：`ModelLayer::may_reference` 给出「上层可引用下层」的判定入口；跨层引用实际落地走 `ModelReference`（F5 已 VERIFIED 的钉定引用，无「最新」）。

## 3 测试执行记录

| 字段 | 值 |
|---|---|
| crate | modlattice-model / modlattice-runtime |
| test_suite | `cargo test --workspace` |
| 净增 | 1 layer unit + 1 arch gate = **2 例**（回归 layer.rs 现有 92 lib tests 全绿） |
| architecture tests | 19 → 20 → 21 → 22（P2-5 / P2-6 / P2-7 / P2-8 每片各 +1） |

## 4 三道门禁

| 门禁 | 命令 | 结果 |
|---|---|---|
| 全量测试 | `cargo test --workspace` | 全绿 |
| 六项工程门禁 | `bash scripts/check.sh` | 六项全绿 |
| 文档零告警 | `cargo doc --workspace --no-deps` | 无 P2-5 相关新告警 |

## 5 出口判据对账

- ✅ **五层模型可创建 / 可查询 / 可跨层引用**：`ModelLayer` 五值 + `may_reference` 齐；
- ✅ **`model_layer_purity_preserved` 架构门禁**：五项断言（词表 / depth 单调 / may_reference 不对称 / BUSINESS 顶层 / IMPLEMENTATION 底层 / 单一定义源）全通过；
- ✅ **不引入 Operation 元模型构造**：F4 已登记缺口保持（本切片未动 `modlattice-schema::Operation`）。

## 6 已知缺口

- 跨层 `ModelReference` 的存储侧硬约束（拒绝同层引用）在 P2-6 完整转换落地；本切片只提供 `may_reference` 判定 API；
- 模型工程应用服务（跨层批量操作）留阶段 3 与 P4 完善；
- Business 层具体建模元素类型（业务能力 / 组织单元 / 价值链）留阶段 3（当前只保证层级枚举 + 引用规则）。

## 7 结论

**P2-5 VERIFIED**：`ModelLayer` 五层就位 + `may_reference` 判定 + 架构门禁 `model_layer_purity_preserved` 落地；workspace 累计通过（layer.rs 单元测试 + architecture 门禁 22 tests 全绿）。P2-6 入口契约已解锁。

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-4`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属阶段 2 报告，无任何运行身份字段；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
