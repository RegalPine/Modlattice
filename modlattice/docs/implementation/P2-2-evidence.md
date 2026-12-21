# P2-2 交付证据：需求采集与文档解析、识别 / 原子化 / 分类

> 计划文档：`docs/plans/Modlattice 分阶段实现计划.md` §5 P2-2 行
> 权威规范：MLT-05-01 §5~§7、MLT-05-02 §5~§7、IMPL-07 §12
> 结论：**VERIFIED**

## 1. 门禁三段（IMPL-01 §8.3）

| 门禁 | 结果 | 数据点 | 时间戳 |
|---|---|---|---|
| `cargo test --workspace` | ✅ 全绿 | 940 passed / 0 failed / 0 ignored（P2-1 基线 890，净增 50） | 2026-02-14 |
| `bash scripts/check.sh` 六项 | ✅ 全绿 | fmt / clippy(-D warnings) / test / check / doc / deps 均通过 | 2026-02-14 |
| `cargo doc --workspace --no-deps` | ✅ 零告警 | 无 broken intra-doc links | 2026-02-14 |

- 执行 ID：`cargo-test-$(date +%s)-p2-2`
- 关键 commit（工作树）：本次未提交，字段以最终 HEAD 回写。

## 2. 交付范围

### 2.1 领域模块（`modlattice-requirement`）

| 文件 | 行数 | 内容 |
|---|---|---|
| `src/source.rs` | 489 | `SourceKind` 四值（Markdown / PlainText / Csv / LlmAssisted）+ `SourceId` + `SourceLocator` + `RawRequirement` + `DocumentParser` trait + 三内置适配器 + `LlmParserStub`（显式拒绝）+ `extract_markers`（抽 `[FR-001]` 方括号标签）+ `dedup_by_digest`（按 `(sourceId, rawDigest)` 幂等去重）+ 7 单元测试 |
| `src/extraction.rs` | 331 | `RequirementDraft` + `ExtractionReport` + `RejectedRaw` + `RejectReason`（TooShort / NoVerb / Ambiguous）+ `ACTION_VERBS`（30+ 中英动词）+ `category_hint`（九类主分类关键词映射）+ `assist_tags_hint`（12 类辅助标签粗判）+ `atomize`（并按 `并且 / 同时应 / ；/ ; / and / AND` 拆分）+ `extract_one / extract_all` + `to_spec_input`（四段最小 Spec JSON）+ 7 单元测试 |
| `src/lib.rs` | +8 行 | 注册 `pub mod source; pub mod extraction;` 与 pub use 收口 |

### 2.2 Capability 装配（`modlattice-runtime`）

- `src/capability/requirement.rs` 追加：
  - `requirement.source.import`（`R1` / `requirement:source-import` / `ModelMutation` / `RequestKey`）
  - `requirement.structure.extract`（`R1` / `requirement:structure-extract` / `ModelMutation` / `RequestKey`）
- `RequirementModelingHandler::dispatch` 新增两分支：
  - `source.import` 按 `sourceKind` 分派至 `MarkdownParser / PlainTextParser / CsvParser / LlmParserStub`，产出后走 `dedup_by_digest`；
  - `structure.extract` 反序列化 `items` → `extract_all` → `{drafts, rejected, specInputs}` 三段输出。
- 单元测试 `catalogue_has_five_lines_matching_plan_matrix` 更新为 7 行断言（P2-1 五行 + P2-2 两行）。

### 2.3 测试

| 层次 | 文件 | 例数 | 关键断言 |
|---|---|---|---|
| Unit | `modlattice-requirement/src/source.rs` | 7 | 三 parser 切分 / marker 抽取 / CSV 列头拒绝 / LLM stub 拒绝 / dedup |
| Unit | `modlattice-requirement/src/extraction.rs` | 7 | 短文本 / 无动词 / Quality / Security 分类 / 原子化拆分 / specInput 四段 |
| Unit | `modlattice-runtime/src/capability/requirement.rs` | +1 | catalogue 7 行 |
| Integration | `modlattice-runtime/tests/requirement_source_e2e.rs` | 14 | 8 例 import（三源 + 幂等 + marker + LLM + 未知 kind + CSV 列头）+ 5 例 extract（分类 + 原子化 + 拒绝 + specInput + locator）+ 1 例装配契约（R1 / ModelMutation / RequestKey / definition 可构造） |
| Architecture | 无 P2-3 门禁新增（`clarification_items_do_not_leak_into_model_lifecycle` 归 P2-3） | 0 | — |

## 3. 与计划的口径差（显式登记）

| # | 计划口径 | 实际落地 | 影响 |
|---|---|---|---|
| D-2-1 | 文档解析适配器落 `modlattice-runtime/src/wiring/requirement.rs` | 落 `modlattice-runtime/src/capability/requirement.rs`（P2-1 已确认：`wiring/` 目录不存在） | 无 |
| D-2-2 | MLT-05-01 §5 建议的 CSV 完整 RFC-4180 转义 | P2-2 简易版：仅双引号包裹允许逗号；无引号转义（阶段 2 边界，复杂转义留 P2-7 类型系统） | 无阻塞；`CsvParser::parse` doc 已注明 |
| D-2-3 | MLT-05-02 §6.2 辅助标签 12 类 | 只落 8 类关键词命中（Performance / Reliability / Availability / Maintainability / Usability / Privacy / Compliance / Observability）；Scalability / Interoperability / Portability / Accessibility 无稳定关键词信号 → 由 P2-3 或阶段 3 LLM 补齐 | 无阻塞；已在 `assist_tags_hint` 注释中说明 |
| D-2-4 | LLM 类解析入口 | 通过 `LlmParserStub` 显式返回 `VALIDATION_FAILED` 并附「阶段 3 承接」文本；不新增 `ActorKind::AI_AGENT` 分派 | 无 |

## 4. 已知缺口（移交后续切片）

- **G-2-A** 文档内 marker 与 `RequirementCategory` 的正式对齐（`[NFR-PERF]` → `Quality` / `PERFORMANCE` 标签映射）留 P2-3 与 Requirement 生命周期对齐一并处理。
- **G-2-B** 自然语言语义抽取（模糊词正式判定 / 隐含主语补齐 / 多主体拆分）留 P2-3 + 阶段 3 Agent。
- **G-2-C** 真实 Markdown 嵌套列表 / 引用块 / 代码块解析（当前只按 `#` 标题 + 空行切段）留阶段 4 文档工程专项。
- **G-2-D** 幂等导入的落库层去重（跨会话 `imported_document.id + raw_digest` 索引）留 P2-8 端到端；本切片仅在 handler 层做 in-request dedup。

## 5. 出口判据对账

| 判据（计划 §177） | 状态 | 证据 |
|---|---|---|
| 结构化 Requirement 集合可批量入库 | ✅ Handler 输出 `specInputs` 数组可直接进入 P2-1 `requirement.model.create` 输入契约 | `extract_emits_spec_input_four_sections` |
| 每条保留原始来源引用 | ✅ `RequirementDraft.sourceLocator` = `{sourceId}#{position}`；`RawRequirement.locator` 内含 `rawDigest` | `extract_preserves_source_locator` |
| 幂等导入 | ✅ `dedup_by_digest` 按 `(sourceId, rawDigest)` 去重；LLM stub 显式拒绝避免虚假幂等 | `import_is_idempotent_on_source_and_digest` |

## 6. P2-3 入口清单

- 承接本切片输出的 `RequirementDraft` + `RejectedRaw`；
- 建立 `ClarificationItem` 领域对象与生命周期（MLT-05-04 / MLT-05-05）；
- 装配 `requirement.analysis.detect` / `open` / `resolve` 三条能力（P2-3 主交付）；
- 架构门禁：`clarification_items_do_not_leak_into_model_lifecycle`（禁止把澄清条目当作 `ModelStatus` 六态之一处理）。

## 7. 变更足迹（工作树）

```
新增：
  crates/modlattice-requirement/src/source.rs            489 行
  crates/modlattice-requirement/src/extraction.rs        331 行
  crates/modlattice-runtime/tests/requirement_source_e2e.rs 289 行
修改：
  crates/modlattice-requirement/src/lib.rs                 + 2 pub mod / + 2 pub use
  crates/modlattice-requirement/Cargo.toml                 + sha2
  crates/modlattice-runtime/src/capability/requirement.rs  + 2 spec + 2 dispatch 分支 + 1 helper
  crates/modlattice-mcp/src/identity/context.rs            修 2 clippy 遗留（P2-1 尾差）
  crates/modlattice-mcp/src/identity/mod.rs                修 1 rustdoc 遗留
```

## 归档豁免登记（2026-12-22，台账 B12-T3b）

- 豁免编号：`B12-T3b-EX-2`（登记于 `docs/adr/RISK-LEDGER.md` §B12-T3b）；
- 豁免理由：本文属阶段 2 报告，表格里只有 `2026-02-14` 这类早于仓库首提交的日期占位；仓库首个提交是 `635c1de`（2026-12-19），原始工作树已不可复原，
  在**不伪造绑定**的前提下无法补齐 `execution_id`／`commit_id`；
- 判定语义：`scripts/acceptance-manifest.py` 把本文判为 `EXEMPT`——它**不计入通过**，只是从
  M8 总验收的必需资产集合里除去；缺了本文里的豁免标记或台账里的编号，判定会直接变 FAILED；
- 本文保留作历史归档，其交付物的当前状态由绑定完整的后续批次重新覆盖（B01～B12、F1～F7、
  每轮 `CI-evidence.md` 与 `RUN-LEDGER.md`）；需要该时期细节时以那些批次为准。
