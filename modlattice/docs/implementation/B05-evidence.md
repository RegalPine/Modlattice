# B05 R-3 正式能力映射与 R-4 类型系统完整语义证据

## 范围与当前结论

- 本批交付两件事：**R-3 的能力映射与发现语义**由 MLT-ADR-023 裁决落定，**R-4 的类型全集语义**由 MLT-ADR-024 裁决并实现；两份 ADR 均为 ACCEPTED，且 ACCEPTED 只覆盖本批实测范围。
- R-3 **不整条关闭**：关闭条件（计划 §七）是「矩阵／契约／注册／三协议一致」，本批完成前三项，REST／CLI／MCP 的实际接线属 B08。
- R-4 **不整条关闭**：本批只关闭「类型全集」子项；生成前置执行落地与 Ownership 三类属 B06，见 ADR-024 §Decision 7。
- 基础 HEAD：`361a657a68694daefb3dbf36431a9162b94e66d1`；以下均为未提交工作树结果（35 个文件已暂存 + `examples/taskflow/tests/mcp_golden_project.rs` 未暂存），不声明外部 CI／远端部署。
- `docs/adr/RISK-LEDGER.md` §六 的 R-3／R-4 行按上述边界改写，未回写阶段 1 的 F4／F6 历史处置（当时「不映射、不扩写矩阵」与「interim 口径」照此保留）。

## B05 治理逐条落地

1. **BASE-03 矩阵**：§5 新增 `CAP-MOD-13 创建模型修订`（`ModelCommandService` / `POST /models/{id}/revisions` / `model revision create` / `create_model_revision`）；新增 §5.1（CAP-MOD-01／02／03／13 与 CAP-VAL-04 → 运行时点分 ID 与契约版本的显式映射）与 §6.1（CAP-SCH-05 → `schema.types.discover`）；§17 补状态说明；新增 §18.8 命名空间分离（Capability ID、REST 路径、CLI 命令名、MCP Tool 名、运行时点分 ID 属独立命名空间，拒绝 `latest`）；§19 新增 D13／D14／D15。
2. **capability-mapping.md**：新增 §6——6.1 三项映射结论、6.2「已登记 Definition 不原地改写 `provenance`」的两条硬约束（契约不可变 IMPL-05 §4.2 ＋ 历史可追）、6.3 R-3 关闭前核对清单（4 项已勾，剩 1 项三协议接线留给 B08）。
3. **新增 ADR**：`docs/adr/MLT-ADR-023-model-revision-discovery.md`（Decision 1～5，半可逆）、`docs/adr/MLT-ADR-024-type-semantics-unification.md`（Decision 1～7，难逆）；`docs/adr/index.md` 台账状态 PROPOSED→ACCEPTED 并补「逐条 ADR 记录文件」两行；ARCH-015 §4.4 两行去「B05 预留」。
4. **规范同步**：MLT-IMPL-08 §7.1.1（三项裁决 + 约束表）、MLT-IMPL-05 §2.4／§5.1.1／§7.2／§9.2、MLT-04-03 §6.6／§14、MLT-ARCH-004 §5.7／§7.1。
5. **代码注释与登记口径回写**：`examples/taskflow/src/capabilities/mod.rs`（能力 description 回写 CAP-MOD-13／CAP-MOD-03／CAP-SCH-05 与 ADR 小节）、`modlattice-capability/src/identity.rs`（B05 后口径：矩阵已收录但 `provenance` 仍 `ImplementationOnly`，不得据此判「矩阵未收录」也不得为好看改标签）、同一文件的 `discover_models` 文档。

## B05 实施十条逐条落地

1. CAP-MOD-13 独立、`model.discover`＝CAP-MOD-03 仅实例搜索、`schema.types.discover`＝CAP-SCH-05；现有能力 ID 与历史 `ImplementationOnly` 记录保留（见上第 2 条）。
2. 版本解析：`crates/modlattice-capability/src/registry.rs:95`（§3.4 不回落「最新」）与 `handler_resolver.rs:159/167`（精确命中，不回落其它版本）**本批核对已满足，未改动**；矩阵侧显式映射见 BASE-03 §5.1／§6.1／§18.8。
3. `PrimitiveType` 十类封闭保留（`type_system_p0.rs::the_uncovered_type_vocabularies_are_rejected_not_approximated` 仍绿，它锁的是基础词表而非扩展形态）；`TypeRef` 13 变体的判定迁回 `crates/modlattice-schema/src/resolver/type_resolver.rs`，`crates/modlattice-runtime/src/capability/model.rs` 删除 `check_extended_shape` 粗筛并改为委托，`model.validate.semantic` 契约 1.0.0→1.1.0（`MODEL_CAPABILITY_VERSION`／`SEMANTIC_VALIDATE_CONTRACT_VERSION`）。
4. Record 字段与 `UnknownFieldPolicy`、Union 分支数、Optional 两轴（`nullable`／`absent_allowed`）都是定义期强制声明；Map 键不可字符串表示时在定义阶段拒；`Number` 的 `min > max` 也在 `check_declaration` 阶段拒（`type_definition.rs` 与集合基数、业务编码长度同口径，`type_semantics_complete.rs::declaration_invariants_are_enforced_when_a_type_is_built` 锁住一正两负）。
5. List 有序可重复、Set 按 ADR-017 canonical 值去重（`1` 与 `1.0` 不去重，判等与摘要同源）、Map 键／值逐项验证。
6. Number 边界（`NumberBound` 拒 NaN／无穷）、Duration 完整 ISO-8601、Uri 走 `iri_string::types::UriReferenceStr`（`type_resolver.rs:1159`）、Identifier 按 `IdentifierRule`（UUID／ULID／业务编码）。
7. `iri-string 0.7` 此前已登记，本批只追加 `uuid`（复用工作区已有 crate，不重造解析器）；`DEFAULT_MAX_DEPTH=64`、`DEFAULT_MAX_ISSUES=1000`，超限报 `rule.schema.type.depth` 与截断而非无限遍历。
8. 新增 `crates/modlattice-schema/src/projection.rs`（465 行）：`$defs`／`anyOf`／`propertyNames`／`additionalProperties`／`required`／`format`，`assert_internal_refs_only` 同时审查投影产物与外部载体，`x-modlattice-unique-on: canonical-value` 记录 `uniqueItems` 与 canonical 判等的不等价事实；`ValidationResult.engine` 为 `EngineStamp`（13 条 `rule.schema.*` 实取，不另写清单）。
9. 旧三形态线字节与 canonical 摘要不变：`type_compatibility_corpus.rs`（12 passed）＋ `canonical_serialization.rs` 新增绝对值金标（见下）。
10. R-4 其余子项按 ADR-024 §Decision 7 记归属批次，不在本批宣称关闭。

## 本次已执行命令与结果

命令在 `modlattice/` 下执行。

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-schema --test type_semantics_complete` | 21 passed／0 failed | 13 变体每类合法／非法／嵌套／边界；引用不存在、循环、Set 重复、Map 值错、Optional 两轴混淆、Union 无匹配均有 `rule.schema.*` 锚点与 `$.path` 定位；深度 64 与问题 1000 上限 |
| `cargo test -p modlattice-schema --test type_compatibility_corpus` | 12 passed／0 failed | 旧契约文本重解析字节与摘要不变、新词表作可选字段向后兼容、把新词表换成必填或替换字段在两个方向上都是破坏性变更、B05 前写入的验证行仍可反序列化 |
| `cargo test -p modlattice-schema --test schema_projection_fidelity` | 13 passed／0 failed | 投影可字节复现、悬空具名类型被拒而非投影成悬空 `$ref`、外部 `$ref` 在定义阶段拒、`uniqueItems` 注记、投影身份可归因 |
| `cargo test -p modlattice-schema --test canonical_serialization` | 12 passed／0 failed（B05 前 9） | 新增旧三形态**绝对值**金标（文本＋摘要 `300042858f4e…8578c94`，按 ADR-017 规则在本仓实现之外独立算出）、新词表摘要可复现且与键序无关、空可选参数跳过的边界（同时坐实「摘要不得从重序列化字节重算」） |
| `cargo test -p modlattice-schema --test validator_engine_substitution` | 7 passed／0 failed（B05 前 5） | 注入第二引擎后 `Duration`／`Set` 判定仍逐条来自领域引擎且两个引擎结论相同（判定归属不外移），合法形态在两个引擎下都无领域判定 |
| `cargo test -p modlattice-runtime --test model_validation_e2e` | 12 passed／0 failed | `model.validate.semantic` 委托 schema、契约版本按登记表推导（1.1.0）、粗筛删除后不产生「宽松放行」 |
| `cargo test -p modlattice-runtime --test taskflow_scene_e2e` | 15 passed／0 failed | B04 场景与基线正负例在契约版本改后仍全绿（无回归） |
| `cargo test -p taskflow --test type_discovery_vs_model_discovery` | 7 passed／0 failed | 两个 discover 的权限／分类／顶层键／条目字段互不重叠；层级过滤为精确词表且拒绝猜测；类型字典与资产数量解耦；未登记类型不伪装成空页 |
| `cargo test -p taskflow --test mcp_golden_project` | 7 passed／0 failed | MCP Tool 名集合逐项等于能力登记表（1:1 投影），`schema.types.discover` 单独可见 |
| `cargo test --workspace --no-fail-fast` | 退出 0，**1850 passed／0 failed／1 ignored**（128 条 `test result: ok`，含 23 个 Doc-tests 汇总） | 全量回归 |
| `python3 scripts/deps-check.py` | 退出 0 | `iri-string`／`uuid` 落在 schema 允许集，核心链无协议 SDK |
| `bash scripts/check.sh` | **退出 0**（门禁日志仅本机保留）：fixtures 31+14 例 OK、xref 「四向交叉引用全部可解析；状态四处一致」、fmt／clippy `-D warnings`／test／check／doc／deps 全过 | 本批出口的完整门禁；仍不等于完整 P0 验收（环境维度另记） |

## 本批修出的真实缺陷与回归

1. **能力数量常数假设扩散**：`mcp_golden_project.rs:112` 写死「10 项能力」，B05 新增第 11 项后失败。修法不是把 10 改成 11——同一事实锁两处只会漂移成两个互相矛盾的常数；改为与 `catalogue()` 1:1 的投影保真断言，具体项数仍锁在 `src/capabilities/mod.rs:1041` 的装配自检里（新增能力必须回矩阵登记）。
2. **测试夹具自撞幂等键**：层级过滤负例曾复用成功调用的 `b05-layer-domain`，得到的是 `Conflict／REVISION_CONFLICT`（幂等护栏）而不是契约拒绝——断言会测到另一条链路，形似通过实则没验证过滤词表；改为 `b05-layer-reject-{bad}`。
3. **文档引用不存在的符号**：`types/type_definition.rs:16` 指向 `crate::TypeSemanticsEngine`（全仓无定义）→ 改为 `crate::TypeResolver`，避免 rustdoc 断链与口径失真。
4. **`missing_docs` 告警**：`examples/taskflow/src/application/services.rs` 的 `TypeSpecSummary::to_json` 无文档，CI `-D warnings` 会失败 → 补齐（与同文件另两个 `to_json` 一致）。
5. **运行时粗筛会放行不合法内容**：HEAD 的 `crates/modlattice-runtime/src/capability/model.rs:580` `check_extended_shape` 只做前缀/包含探针——Duration 判 `starts_with('P')`、Uri 判 `contains(':')`、Identifier／DomainType 判「文本非空」。因此 `PT7D`、`PX`、`http://a b`、`REQ-001` 当时都被放行（前三者按 ADR-024 §Decision 4 均不合法，`REQ-001` 不是 UUID／ULID）。本批删除该函数并改为委托 `TypeResolver`，差异由 `type_semantics_complete.rs::extended_type_checks_reject_the_old_coarse_probe_passes`（每个旧探针都配一正一负两条断言）与 `validator_engine_substitution.rs` 新增用例钉住。
6. **`cargo test` 全绿但门禁不过**：本批首轮 `bash scripts/check.sh` 退出 101，clippy `-D warnings` 拓到 `TypeResolver`／`NumberBound` 的两处写法（`question_mark`、`derive_ord_xor_partial_ord`）。第二个不是风格问题：`NumberBound` derive `PartialOrd`（走 `f64::partial_cmp`）却手写 `Ord`，两者可以在同一对值上给出不同答案；改为手写 `PartialOrd` 由 `Ord` 派生，并修正 `Hash` 与 `Eq` 的一致性（`0.0 == -0.0` 但位模式不同，不归一会让相等的边界落进不同桶）。
7. **`Number` 的颠倒边界无人拦**：`check_declaration` 原本把 `TypeRef::Number { .. }` 归入空分支，而其文档注释声称「基数上下界颠倒」已在定义阶段拦下——事实只对 List／Set 与业务编码长度成立。现在 `min > max` 也在定义阶段拒（否则只能以「不满足下限／上限」在实例层反复报错，给不出「该类型不可能有合法值」的结论）。

## 残余缺口（NOT_EXECUTED，不判过）

- REST／CLI／MCP 三协议的实际接线与一致性比对：本批只完成矩阵侧的显式映射与契约版本登记，`crates/modlattice-rest`／`-cli`／`-mcp` 未改动，属 B08；因此 R-3 保持 OPEN。
- 生成前置检查的执行落地与 Ownership 三类（Generated／UserOwned／Hybrid）：属 B06；因此 R-4 保持 OPEN。
- `schema.types.discover` 与 `model.revision.create` 的 `provenance` 仍为 `ImplementationOnly`（取舍理由见 capability-mapping §6.2），不是遗漏。
- PG 17 真连库、Linux bwrap、可复现 Node 22、Tauri 原生窗口、Remote MCP 生命周期本批不涉及、不判过。未提交、未推送、未改用户全局配置。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD 与工作树规模，未留执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `361a657a68694daefb3dbf36431a9162b94e66d1` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
