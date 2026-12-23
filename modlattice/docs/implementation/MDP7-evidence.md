# MDP7 证据：MODEL-P7 证据链、增量失效与综合验收冻结（MDP7-01~07）

- execution_id：`EXEC-fe76154-51220-P7`（沿用 MDP0~MDP6 形制：HEAD + 生成进程号 + 批次合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-23`
- 基线 commit：`fe76154`（P5 已提交；**P6 全部改动仍在工作区未提交**，P7 起于脏树并叠加其上；`git remote -v` 为空 → **禁以 CI 名义宣称通过**；本文所有「绿」均为本机实测读数）
- 范围：MODEL-P7 七卡（MDP7-01~07），承接主计划 §10（执行计划 `:302-328`）
- 落点：model 侧新增纯类型/纯函数落 `modlattice/crates/modlattice-model/src/formal_semantic/`（`evidence.rs` / `incremental.rs` / `consistency_cache.rs`，仅依赖 `modlattice-kernel`）；增量能力唯一入口落 `modlattice-runtime/src/capability/incremental.rs`（独立 `incremental_catalogue()` 一行表 + `IncrementalHandler`，复刻 P5/P6 OCP 先例，经 `assembly.rs` 同一条 `ensure_active` 注册链）；证据持久化复用 runtime `SqliteEvidenceLedger`、资源治理复用 `EngineGate`/`EngineBudget`/`ResourceBudget`/`CancelToken`、Agent/MCP 审计复用既有 capability 入口 + MCP record/approval；**零新建 crate、零改 formal / formal-engine / Cargo.toml / deps-check.py、零扩 FV Schema（19 份不变）**。
- 扫描面声明：本文件不在 `poc/scripts/xref-check.py` 的引用扫描面内（该脚本只扫 `docs/plans/*.md` + ADR 的 `MLT-FV…§` 面）。故本文 `MLT-*`/§ 号引用**不宣称「门禁已校验」**，有效性靠计划附录 B B1 本地自检兜底。

## 0. 诚实门槛（最高优先）

> **本轮把 §10 MDP7-01~07 的落点与判据落地为可证伪的代码与测试，但阶段判据不等同于主计划 §14/§15 验收 VERIFIED，亦不等同于 G3 闭合。**
> 承接 P3~P6 既有处理姿态：P7 名义挂 G3（主计划 §15 阶段 8 VERIFIED，当前 B12 未达），本批按**用户裁决放行推进**——落点/复用/词表/零第二套等**代码门禁**本机全绿，但 A13~A17 的**真跑 / 端到端**判定绑定环境（z3/lean/tlc、remote-ci、tauri、linux-sandbox、fv-bench），缺位一律诚实 `NOT_EXECUTED`，A10 维持 `BLOCKED`，**绝不自证假绿、绝不以 CI 名义宣称通过**（§1.5）。
> `architecture 绿`／`deps-check 绿`／`xref EXIT=0`／`check.sh 退出 0` 只证明**无门禁回归**，**不构成** A13~A17 的功能 VERIFIED 证据。P7 主体是「验收 + 治理 + 冻结」，其证据来自**复用已 VERIFIED 资产的行为锁定**，而非新建功能。

## 1. 落点与复用裁决（MDP7 准入节）

**裁决双方原文**：`MLT-MODEL-POC-16`（证据/复现，§8.3 复现等级 R0~R4）、`MLT-MODEL-POC-17`（增量失效/一致性缓存，§8.3 规则表 + §8.4 键成分）、`MLT-MODEL-POC-18 §14`（建议新建 14 crate）vs 现仓叶子纪律（`modlattice/scripts/deps-check.py`）+ §13.2 复用面红线 + 计划 §12 MC-14 裁决 + 主计划 §14 三闸。

**裁决结论（逐条可证伪）**：

1. **叶子纪律锁死落点**：`modlattice-model/Cargo.toml` 只依赖 `modlattice-kernel`。故 model 侧 P7 新增一律**纯类型/纯函数**（`evidence.rs` 复现等级、`incremental.rs` 失效规则、`consistency_cache.rs` 一致性键），**绝不 import traceability / formal**。所有 `ImpactAnalyzer` / `SqliteEvidenceLedger` / `invalidate_relationship` / `EngineGate` 的装配一律落 **runtime capability 入口**（`capability/incremental.rs`）。architecture 断言扫描 model 全源不含 `modlattice_traceability`/`ImpactAnalyzer::new` 坐实此点。
2. **零第二套图算法**：影响**传播**复用既有 `modlattice-traceability::impact::ImpactAnalyzer::analyze(root_ref)`（有界 BFS：`max_depth=10`/`max_nodes=1_000`，达上限记 `capped` 警告**非静默丢边**；`ImpactType::Unknown` 承接「不确定影响」；已消费 FV 追溯边 `ValidatedBy/VerifiedBy/Supersedes`）。**零新建图算法、零新 `TraceKind`、不加 `ImpactType` 变体**。model 侧只把「已算出的 depth + uncertain」归一为 `InvalidationDecision`。
3. **零第二套引擎路径**：`capability/incremental.rs` 只做治理编排（分析 + 落失效），绝不解引用求解执行结构；architecture 断言扫其源码无 `modlattice_formal`/`build_engine_for`/`EngineProcess::`/`WorkerEngineProcess`/`VerificationService::new`/`crate::verification`。求解仍汇入既有 `model.verify.formal`（上方已注册，零改动）。
4. **证据/复现存储不新建**：持久化复用 runtime `capability::execution_coordinator::SqliteEvidenceLedger`（SQLite-only，`impl EvidenceLedger::record`）；内容完整性口径 = `ContentDigest::of_canonical`（ADR-017 唯一摘要）。**否决 POC-18 §14 新建证据存储/资源治理 crate**（违 §13.2 复用面红线 + 叶子纪律 + G2）。
5. **缓存键单独命名（MC-14）**：MODEL 一致性缓存键新建独立类型 `ConsistencyCacheKey`（model 层 newtype），与 formal `cache::CacheKey`（证明键）**同口径不同名不互转**——键成分也不同（一致性键含 Obligation/FSIR/Mapping/Assumption/Abstraction Hash + Backend + Config + Trust Policy Version）。model 无 formal 依赖边，天然分处两 crate、类型不混用（防 FVP5-F-2「改一侧维度击穿另一侧假绿」）。
6. **词表避让**：`ReproductionGrade` 的 `as_str` 全带 `REPRO_` 前缀；`ChangeClass` 取 `*_CHANGED`；`InvalidationDecision` **不含 FV `INVALIDATED`**，`Indeterminate` 带 `IMP_` 前缀区别诊断侧 `INDETERMINATE`。三套新枚举逐词对照执行 11 态 + 模型生命周期 6 态 + FV 六结论词 disjoint（architecture 断言从类型层取词非字面量对照）。model tests 禁现任何执行态/FV 结论带引号字面量（`lifecycle_and_execution_vocabularies_stay_disjoint` 扫 model 全源含 tests）。
7. **不新增编号空间 / 不扩 Schema**：P7 不新增 `MLT-MODEL-*`/`MLT-FV-*` 编号；不登记 `acceptance-manifest.json`（D8）；不改 `docs/fv` 正文；不扩 FV Schema（19 份不变，复用已预置 4 份 + `metrics`）；不向 `state-registry.yaml` 新增 namespace（D6，P7 判定值映射既有三套 + `gate_decision`/`contract_audit`）。
8. **本批不改 EngineBudget 硬编码档位**：分档调优属后续性能批次；P7 仅验收「超额 `try_acquire→None`=BLOCKED 不排队」并记档位移交（见 §4 / `resource_governance_e2e`）。

**落地位置（可 ls）**：`modlattice-model/src/formal_semantic/{evidence,incremental,consistency_cache}.rs` + `modlattice-runtime/src/capability/incremental.rs`。formal / formal-engine 两 crate 零改动，见 §5。

## 2. 交付物清单

**新增（modlattice-model 领域类型，`src/formal_semantic/`）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `formal_semantic/evidence.rs` | 141 | MDP7-01（A13）（`ReproductionGrade` R0~R4 带 `REPRO_` 前缀 + `ALL` 词表锁；`EvidenceAssessment` 两完整性分离 `is_evidence_complete`/`is_content_complete`；`assess_reproduction` 纯函数逐级判等、缺证据不升、同输入稳定；文档注记与 `TrustLevel::T4` 不复用分列） |
| `formal_semantic/incremental.rs` | 201 | MDP7-02（A14）（`MAX_IMPACT_REFS=1_000` 有界护栏 + `impact_refs_truncated`；`ChangeClass` 六值 `*_CHANGED`；`InvalidationDecision` 五值不含 `INVALIDATED`，`Indeterminate`→`IMP_INDETERMINATE`，`triggers_invalidation`；`invalidation_rule(change,depth,uncertain)` 纯函数，uncertain 优先落 Indeterminate 禁默认静默；零图遍历、零 import traceability） |
| `formal_semantic/consistency_cache.rs` | 123 | MDP7-03（MC-14）（`ConsistencyCacheKey` 独立 newtype + `ConsistencyCacheKeyInput` §8.4 八成分 + `compute` 走 canonical+ContentDigest；缺分量/配置 Null→`Err(MissingComponent)` 禁空分量成键；`ConsistencyCacheKeyError` Display+Error；与 formal `CacheKey` 同口径不同名不互转） |

**新增（runtime 执行层，1 文件）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `src/capability/incremental.rs` | 299 | MDP7-02（`incremental_catalogue()` OnceLock 恰 1 行 `model.incremental.analyze`，R0/ReadOnly，复用 `ModelCapabilitySpec`，handler_id 派生 `model.handler.*` 不同形；`IncrementalHandler::with_traces` + `run_impact_analyze` 三段编排：ImpactAnalyzer 取受影响集 → invalidation_rule 映射 → invalidate_relationship 落失效（保留历史），Indeterminate 显式入报告不静默，超限 BLOCKED 非 OOM，输出 `{affected,invalidations,indeterminate,blocked,impactDigest,warnings}` 按 asset_ref 稳定序 + canonical 摘要；入口命名避开 apply_mapping_rules/derive_element） |

**新增（测试，5 文件）**

| 文件 | 行 | 用例数 | 承接卡 |
|---|---|---|---|
| `modlattice-model/tests/evidence_repro.rs` | 127 | 6 | MDP7-01（两完整性独立轴/缺证据或内容封顶 R0/阶梯严格单调/Ord 即声明序/可复跑确定性/REPRO_ 词表锁 5 档唯一） |
| `modlattice-model/tests/incremental_rules.rs` | 151 | 9 | MDP7-02（变更必触发非静默 UNCHANGED/uncertain 全类落 Indeterminate/假设抽象→FullRevalidate/约束→ObligationRerun/深层保守升级/护栏边界 1000 vs 1001/确定性/五值词表锁含触发集/六值 *_CHANGED 锁） |
| `modlattice-model/tests/consistency_cache_key.rs` | 144 | 6 | MDP7-03（同输入同键/逐分量变异击穿/canonical 键序无关/缺分量 Err/Null 配置 Err/hex 稳定） |
| `modlattice-runtime/tests/model_incremental_e2e.rs` | 290 | 5 | MDP7-02（变更→ImpactAnalyzer→invalidate 落边且保留历史/两份同构新鲜图 impactDigest 一致=可复现/达节点上限 BLOCKED 记 capped 非静默丢边/缺追溯端口报错/未知变更类别拒绝；含状态感知 GraphTraces fake） |
| `modlattice-runtime/tests/resource_governance_e2e.rs` | 141 | 8 | MDP7-04（A15）（超额 try_acquire 即时 None 不排队/Drop 归还可再获/cap 不击穿/取消→Inconclusive+Cancelled 非反驳/超时→Inconclusive/资源耗尽→Inconclusive/verdict 属不可反驳族/档位 120s/15s 不变回归护栏/投影 ResourceBudget 一致/缺后端诚实 Unknown） |

**修改（4 源码文件）**

| 文件 | 性质 |
|---|---|
| `modlattice-model/src/formal_semantic/mod.rs` | +3 pub mod（evidence/incremental/consistency_cache）+ 对应 pub use + 词表隔离文档更新（MDP7 段） |
| `modlattice-model/src/lib.rs` | 追加 MDP7 类型/函数 re-export + 模块地图行（`MLT-MODEL-POC-16/17` → ReproductionGrade/ChangeClass/InvalidationDecision/ConsistencyCacheKey） |
| `modlattice-runtime/src/capability/mod.rs` | +`pub mod incremental;` + re-export INCREMENTAL_CAPABILITY_VERSION/IncrementalHandler/incremental_catalogue |
| `modlattice-runtime/src/assembly.rs` | +import IncrementalHandler/incremental_catalogue + `for spec in incremental_catalogue()` 注册循环，注入 `self.repositories.traces()`，仿 fsir_catalogue 先例 |
| `modlattice-runtime/tests/architecture.rs` | +3 断言：`evidence_incremental_and_consistency_vocabularies_stay_disjoint` + `incremental_capability_entry_snapshot_and_no_second_engine_path` + `consistency_cache_key_separately_named_from_proof_cache_key`（计数 39→42） |

## 3. 逐卡判据 → 测试 → 实跑读数（A13~A17）

### A13 证据治理与复现等级（MDP7-01）

- 判据：证据完整性与内容完整性**分开判定**（不得一布尔概括）；复现等级可复跑（同输入稳定）；缺证据不升、digest 不符降级；存储不突破 SQLite-only（复用 SqliteEvidenceLedger）。
- 测试：`evidence_repro.rs`（6）+ architecture `evidence_incremental_and_consistency_vocabularies_stay_disjoint`（REPRO_ 词表 disjoint + 基数 5）。
- 实现/复用：`assess_reproduction` 纯函数落 model；持久化复用既有 `SqliteEvidenceLedger`（零新建证据引擎）；内容完整性口径 `ContentDigest::of_canonical`；复现等级与 `TrustLevel::T4` 关系写文档注记（不复用、分列）。
- 实跑：`cargo test -p modlattice-model --test evidence_repro` → **6 passed; 0 failed**。

### A14 增量失效规则与影响分析（MDP7-02）

- 判据：变更必触发影响分析；不确定影响显式标记（禁默认静默）；失效传播可复现；超限 BLOCKED 非 OOM；绝不再建第二套图算法。
- 测试：`incremental_rules.rs`（9，model 纯规则）+ `model_incremental_e2e.rs`（5，runtime 编排）+ architecture `incremental_capability_entry_snapshot_and_no_second_engine_path`（1 行快照 + handler_id 不同形 + 零引擎路径 + model 零 traceability import）。
- 实现/复用：`invalidation_rule` 纯函数（uncertain→Indeterminate 优先）落 model；影响遍历复用 `traceability::ImpactAnalyzer`；失效经 `TraceRepository::invalidate_relationship`（保留历史）。
- 实跑：`cargo test -p modlattice-model --test incremental_rules` → **9 passed; 0 failed**；`cargo test -p modlattice-runtime --test model_incremental_e2e` → **5 passed; 0 failed**。

### MDP7-03 一致性缓存键单独命名（MC-14）

- 判据：MODEL 一致性键单独命名不与证明键混用；同输入同键；缺分量即不合格（Err）；改一侧维度不击穿另一侧。
- 测试：`consistency_cache_key.rs`（6）+ architecture `consistency_cache_key_separately_named_from_proof_cache_key`（model 零 formal 依赖 + ConsistencyCacheKey 独立存在 + 证明键 CacheKey 仍住 formal）。
- 实跑：`cargo test -p modlattice-model --test consistency_cache_key` → **6 passed; 0 failed**。

### A15 资源治理验收（MDP7-04）→ 纯验收复用既有 VERIFIED 资产

- 判据：超额 `EngineGate::try_acquire→None`=BLOCKED 不排队（队列长度不增长）；`Drop` 归还后可再获；超时/取消产可解释结果（复用 `diagnostics::classify` 证「超时/取消→INCONCLUSIVE/UNKNOWN，绝非反驳/DISPROVED」）；**不改 `EngineBudget::STANDARD` 硬编码**。
- 测试：`resource_governance_e2e.rs`（8）。真跑求解缺 z3/lean → `NOT_EXECUTED`（本文件不驱动真实引擎进程，仅验治理语义；缺环境以 backend_unavailable→Unknown 诚实呈现）。
- 实跑：`cargo test -p modlattice-runtime --test resource_governance_e2e` → **8 passed; 0 failed**。分档调优移交后续性能批次。

### A16 Agent/MCP 验收（MDP7-05）→ 纯验收，零新增入口

- 判据：复用既有 capability 入口 + MCP 边缘证「零新增入口」：Tool 总数快照锁 + `McpToolCallRecord::from_execution`（携 execution_id/correlation）审计可回放 + `AllowedWithAudit`/`requires_approval`/`ApprovalGate` 权限链。工具经 `tool/categories/engineering.rs` → gateway → 既有 capability（P7 唯一新入口 `model.incremental.analyze` 亦经同一 capability 注册链，非 MCP 旁路）。
- 核验：`incremental_capability_entry_snapshot_and_no_second_engine_path` 锁增量入口 = 单一 capability 登记表 1 行（非新 MCP/REST 入口）；既有 `architecture.rs` MCP 断言（`mcp_crate_does_not_access_storage_directly` 等）零回归。**不新建 MCP/REST 入口**。端到端真跑无环境 → `NOT_EXECUTED`。
- 定态：A16 代码门禁正面达成（零新增入口），端到端 Agent 真跑环境门控 → `NOT_EXECUTED`。

### A17 Golden Project 端到端（MDP7-06）+ 定态与冻结（MDP7-07）→ 纯文档

- 见 §3.1（端到端串联）+ §7（A01~A17 定态表）+ §8（两级冻结清单）。缺环境综合端到端诚实 `NOT_EXECUTED`（失败不被单项掩盖）。

### §3.1 Golden Project 端到端串联（复用 P3~P6+P7 全链）

链：建模（三语言 Adapter，MDP3/4）→ 映射 → 一致性（MDP5 `consistency_catalogue`）→ FSIR + 义务产出（MDP6 `fsir_catalogue`）→ obligations 汇入既有 `model.verify.formal` → gate（`GateDecision`）→ 证据/复现登记（`SqliteEvidenceLedger` + A13 复现等级）→ 增量失效（MDP7 `model.incremental.analyze`）→ 一致性缓存键（MDP7 `ConsistencyCacheKey`）。**综合结论与 A01~A17 单项状态并列呈现**（§7），失败不被单项掩盖。真跑端到端绑定 z3/lean/tlc + CI 环境，本机缺位一律 `NOT_EXECUTED`；A10 维持 `BLOCKED`。此链各段代码门禁本机全绿（见 §4），但「跑通一个真实模型的完整证据闭环」属环境门控项，本批诚实标注不自证。

## 4. 门禁读数（本机实测，非 CI）

- 环境：Darwin / arm64；HEAD 基线 `fe76154`（P5）；工作区含 P6+P7 改动未提交；`git remote -v` 为空。
- `bash modlattice/scripts/check.sh` → **退出码 0**；本地核心门禁通过行：fmt / clippy（`-D warnings`）/ test / check / doc / deps / fv-contract / fv-gate（九段）。
- `cargo test --workspace` → **0 条 `test result: FAILED`**（全绿）；`cargo test -p modlattice-runtime --test architecture` → **42 passed**（较 MDP6 基线 39 +3，即本批新增三断言）。
- P7 专项读数：`evidence_repro` 6 / `incremental_rules` 9 / `consistency_cache_key` 6（model）；`model_incremental_e2e` 5 / `resource_governance_e2e` 8（runtime）；合计新增 34 条 P7 用例。
- `python3 modlattice/scripts/deps-check.py` → ✓ 全通过（叶子纪律无变化，model→kernel only）；`python3 poc/scripts/xref-check.py` → ✓ 四向可解析、`EXIT=0`。
- `cargo doc -D warnings` → 无 broken/redundant intra-doc link（修复 model 三处冗余显式链接目标）。
- **总验收判定 BLOCKED（预期内）**：环境门控项 remote-ci / tauri-native-window / linux-sandbox / fv-bench 本机不开启 → acceptance-manifest 记 BLOCKED（MLT-ADR-031 fail-closed）。核心绿不等于总验收 PASSED；**绝不以 CI 名义宣称通过**（§1.5）。
- execution_id：`EXEC-fe76154-51220-P7`；commit_id：基线 `fe76154`（本批交付为待提交工作区变更，无 remote 不伪称已入库）。

## 5. 零第二套 / 零改动核验

- **零新建 crate / 零改 formal、formal-engine、Cargo.toml、deps-check.py**：`git status --short -- modlattice/crates/modlattice-formal modlattice/crates/modlattice-formal-engine modlattice/Cargo.toml modlattice/scripts/deps-check.py` → **空**（下表 §5.1）。
- **零第二套图算法**：`capability/incremental.rs` 复用 `ImpactAnalyzer::new(...).analyze(...)`；architecture 断言扫 **model 全源**无 `modlattice_traceability`/`ImpactAnalyzer::new`（影响遍历只在 runtime 入口发生）。
- **零第二套引擎路径**：`capability/incremental.rs` 生产源码不含 6 个求解执行标识（architecture 扫描）；增量分析是治理编排非证明执行。
- **零第二套摘要口径**：`ConsistencyCacheKey::compute` 与 handler `impactDigest` 一律 `modlattice_kernel::canonical::serialize` + `ContentDigest::of_canonical`（ADR-017），禁 `of_bytes` 直取。
- **零第二套缓存键类型**：`ConsistencyCacheKey`（model）与 `CacheKey`（formal）分处两 crate、无转换、键成分不同（MC-14）。
- **零第二套失效路径**：失效复用 `TraceRepository::invalidate_relationship`（置 `Invalidated` 保留历史，非物理删）；`model_incremental_e2e` 断言失效后边数不变（历史留存）。
- **叶子纪律不变**：`python3 modlattice/scripts/deps-check.py` → ✓ 全通过。

### §5.1 变更面（git status，排除门禁自动产物 CI-evidence.md/RUN-LEDGER.md）

```
 M modlattice/crates/modlattice-model/src/lib.rs
 M modlattice/crates/modlattice-runtime/src/assembly.rs
 M modlattice/crates/modlattice-runtime/src/capability/mod.rs
 M modlattice/crates/modlattice-runtime/tests/architecture.rs
 M "docs/plans/Modlattice 多建模语言集成分阶段执行计划.md"          （附录 A 仅追加 CH-MODEL-009 一行）
?? modlattice/crates/modlattice-model/src/formal_semantic/          （P6 基线整个目录未入库 → git 折叠为单一未跟踪目录；P7 在其中追加 evidence/incremental/consistency_cache 三文件并更新 mod.rs）
?? modlattice/crates/modlattice-model/tests/{evidence_repro,incremental_rules,consistency_cache_key}.rs
?? modlattice/crates/modlattice-runtime/src/capability/incremental.rs
?? modlattice/crates/modlattice-runtime/tests/{model_incremental_e2e,resource_governance_e2e}.rs
?? modlattice/docs/implementation/MDP7-evidence.md
```

（`git status --short` 实测：`formal_semantic/` 因 P6 基线未提交整体呈 `??` 未跟踪目录（P7 三新文件 + mod.rs 皆在其中）；`lib.rs`/`assembly.rs`/`capability/mod.rs`/`architecture.rs`/计划文档为 P5 已入库文件的 ` M` 修改。改动全部落 model/runtime + 计划附录 A 一行 + 本 evidence 文档，无 formal/formal-engine/Cargo.toml/deps-check.py——后者 `git status` 实测为空。）

## 6. MDP7-05 权限/审计链复用核验（A16 支撑）

| 复用资产 | 位置 | P7 用法 |
|---|---|---|
| `McpToolCallRecord::from_execution` | `modlattice-mcp/src/record/mod.rs:48` | 审计可回放（execution_id/correlation）——增量能力经同一 capability 执行链自动同源，无需新审计入口 |
| `AllowedWithAudit` / `requires_approval` | `modlattice-mcp/src/authorization/policy.rs:19/58` | 权限判定链复用，P7 零改 |
| `ApprovalGate` | `modlattice-mcp/src/approval/gate.rs` | 高危审批门复用；增量能力 R0/ReadOnly 不触发额外审批 |
| `engineering.rs` → gateway → capability | `modlattice-mcp/src/tool/categories/` | 工具经既有 capability 入口，零新增 MCP 工具 |

> A16 端到端 Agent 真跑无环境 → `NOT_EXECUTED`；本批只证「零新增入口 + 审计链可复用」的代码门禁正面达成。

## 7. A01~A17 定态表（MDP7-07）

判定取值严格限 §1.3 三套权威词表（`task_tracking` 七态 / `contract_audit_status` 六态 / `gate_decision` 六态）+ 环境门控 `NOT_EXECUTED`（`gate_decision::NOT_EVALUATED` 语义位）。**`IMPLEMENTED ≠ TESTED ≠ VERIFIED`；门禁绿 ≠ 功能 VERIFIED。**

| 项 | 主题 | 承接 | task_tracking | gate_decision | 依据 |
|---|---|---|---|---|---|
| A01 | 身份稳定 | BASE | VERIFIED | PASS | 历史已 VERIFIED（P0/P1） |
| A02 | 内容摘要单一口径 | BASE | VERIFIED | PASS | canonical/ContentDigest（ADR-017）已锁 |
| A03 | 修订不可变 | BASE | VERIFIED | PASS | 历史 VERIFIED |
| A04 | 生命周期状态机 | BASE | VERIFIED | PASS | 历史 VERIFIED |
| A05 | 语言接入（三 Adapter） | MDP3/4 | VERIFIED | PASS | CH-MODEL-007 |
| A06 | 建模→能力入口 | MDP3/4 | VERIFIED | PASS | CH-MODEL-007 |
| A07 | FSIR 核心类型 + 身份/摘要纪律 | MDP6-01 | TESTED | PASS | MDP6-evidence（本机绿，未独立 VERIFIED） |
| A08 | Lean / SMT 义务产出真跑 | MDP6-02/03 | IMPLEMENTED | NOT_EVALUED | 缺 z3/lean → NOT_EXECUTED（P6 判定延续） |
| A09 | 形式化映射/覆盖/保真 | MDP6-02 | TESTED | PASS | 纯函数本机绿 |
| A10 | TLA+ 后端边界 | MDP6-04 | BLOCKED | BLOCKED | MC-10，POC-09 结论不变 |
| A11 | 信任评估 | MDP6-05 | TESTED | PASS | fsir_trust 本机绿 |
| A12 | 失败诊断/反例裁决 | MDP6-06 | TESTED | PASS | classify 永不反驳 |
| A13 | 证据治理与复现等级 | MDP7-01 | TESTED | PASS | evidence_repro 6 + architecture；持久化复用 SqliteEvidenceLedger |
| A14 | 增量失效规则与影响分析 | MDP7-02 | TESTED | PASS | incremental_rules 9 + model_incremental_e2e 5 + architecture |
| A15 | 资源治理（超额 BLOCKED 不排队） | MDP7-04 | TESTED | PASS | resource_governance_e2e 8；真跑求解 NOT_EXECUTED |
| A16 | Agent/MCP 审计链零新增入口 | MDP7-05 | IMPLEMENTED | NOT_EVALUED | 入口复用代码门禁达成；端到端 Agent 真跑无环境 |
| A17 | Golden Project 端到端 | MDP7-06 | BLOCKED | NOT_EVALUED | 全链代码门禁绿；综合端到端真跑绑定环境缺位 → NOT_EXECUTED |

**综合结论**：P7 七卡**卡内正向判据（落点/复用/词表/零第二套/有界护栏/确定性）本机代码门禁全绿**（check.sh 退出 0，architecture 42 passed）；**不声明阶段 VERIFIED、不声明 G3 闭合**。环境门控项 A08/A16/A17 诚实 `NOT_EXECUTED`（`NOT_EVALUATED`），A10 维持 `BLOCKED`。失败不被单项掩盖。

## 8. 两级冻结清单（MDP7-07，对齐 POC-19 §16.1~16.3，仿 FVP5-FREEZE-CANDIDATES.md）

> 冻结是**候选声明**，非验收 VERIFIED 替代。设计基线与技术验证基线两级分列；禁覆盖历史基线。

### §8.1 设计基线冻结（Design Baseline Freeze）

| 冻结记录 | 取值 |
|---|---|
| Baseline ID | `BL-MODEL-P7-DESIGN-001` |
| Commit | `fe76154`（P5；P6+P7 工作区待提交，入库后回填 commit_id） |
| Spec | `MLT-MODEL-POC-16 §8.3` / `MLT-MODEL-POC-17 §8.3/§8.4` / 主计划 §10 MDP7-01~07 |
| Model | `modlattice-model::formal_semantic`（FSIR + MDP7 evidence/incremental/consistency_cache） |
| Adapter | 三语言 Adapter（MDP3/4，内置 model 层）不变 |
| FSIR | FSIR 15 对象词表（P6）+ ReproductionGrade/ChangeClass/InvalidationDecision/ConsistencyCacheKey（P7） |
| Backend | `BackendCapabilityMatrix`（SMT/LEAN 有适配，TLA+ Unsupported 无真适配）不变 |
| Env | Darwin/arm64；无 z3/lean/tlc 真跑环境 |
| Test | 42 architecture + P7 新增 34 用例 + 全 workspace 绿 |
| Evidence | 本 `MDP7-evidence.md` + `MDP6-evidence.md` + A01~A17 定态表 |
| Repro | execution_id `EXEC-fe76154-51220-P7`（复现锚点，SQLite-only 台账形制） |
| Approval | 用户裁决放行推进（G3 环境门控项按 P3~P6 同处理姿态） |

### §8.2 技术验证基线冻结（Technical Verification Baseline Freeze）

| 冻结记录 | 取值 |
|---|---|
| Baseline ID | `BL-MODEL-P7-TECHVER-001` |
| 冻结范围 | 代码门禁面（落点/复用/词表 disjoint/零第二套/有界护栏/确定性）+ 本机 check.sh 退出 0 读数 |
| 不含 | 环境门控真跑（A08/A15真跑/A16端到端/A17综合端到端）+ G3 闭合 + 阶段 VERIFIED |
| 门控缺口登记 | A08/A16/A17 → `NOT_EXECUTED`；A10 → `BLOCKED`（MC-10） |

### §8.3 冻结声明与变更管理条款（POC-19 §16.3 八步）

- **冻结声明**：以上两级基线记录 P7 交付的设计口径与本机可复现门禁读数；`fe76154` 为可追溯 commit 锚点（P6+P7 入库后转正）。
- **变更管理八步**（后续变更须遵）：① 提出变更请求 → ② 影响分析（复用 `model.incremental.analyze`）→ ③ 判定受影响基线 → ④ 评审（词表/落点/零第二套门禁）→ ⑤ 批准（用户/责任人）→ ⑥ 实施 + 全门禁重跑 → ⑦ 新基线登记（新 Baseline ID，**禁覆盖历史**）→ ⑧ 归档旧基线与证据。
- **禁覆盖历史基线**：任何回写既有 Baseline ID 记录的操作一律拒；变更只追加新基线。
- **禁以冻结冒充 VERIFIED**：本清单是「设计 + 技术验证基线」的候选记录，不改变 §0 诚实门槛——环境门控项仍 `NOT_EXECUTED`。

## 9. 阶段判定口径

本文件把 MDP7-01~07 判为「卡内正向判据正面达成（代码门禁 + 复用面 + 零第二套）」，**不等于**阶段 VERIFIED、不等于主计划 §14/§15 验收 VERIFIED、不等于 G3 闭合。§4 门禁读数只证明无门禁回归，**不构成** A13~A17 的功能 VERIFIED 证据；真跑/端到端绑定 z3/lean/tlc + CI 环境，缺位一律 NOT_EXECUTED；A10 按 MC-10 预期 BLOCKED。两级冻结清单（§8）是候选声明，非验收替代。

## 10. 追加更正（2026-12-23，HEAD `1d1c6cd` 现场复测；不回写 §0／§7 历史行）

取证现场：FV-REAL-ENGINE-EVIDENCE.md（同 commit，含引擎指纹、逐义务台账原文与运行身份）。

1. **本文件与 MDP6-evidence.md §0 的「缺 z3/lean → NOT_EXECUTED」措辞在本机不成立**。
   实测：z3 5.5.0 / Lean 4.37.1 / Alloy 6.2.0 均在 PATH，`real_z3_end_to_end_gated`、
   `real_alloy_end_to_end_gated`、`real_lean_end_to_end_gated` 三个用例真跑子进程并产出逐义务台账。
   准确口径为：**用例不依赖开关即会真跑，开关 `MODLATTICE_REQUIRE_*` 只把「探测不到引擎」从静默跳过
   改为 panic 报红**——即真跑对验收不可见，而不是真跑不可达。§7 表 A08 的「依据」栏按此重读。
2. **但 A08 不得因此推 `VERIFIED`，反而新增一项准入缺陷登记**：
   `EngineDescriptor::supported_query_semantics` 全仓零消费点，导致 Lean（只声明
   `THEOREM_PROVEN`/`PROPERTY_SATISFIABILITY`）被问 `MODEL_SATISFIABILITY` 时不被拒，
   而定理证成被 `classify_lean` 归一为 `Unsat`、再渲染成台账里的 `UNSATISFIABLE`；
   加上夹具是 `True := trivial`（必然证成），该台账既跨引擎语义不可比、又不构成能力证据。
   详见 FV-REAL-ENGINE-EVIDENCE.md §5。修前 A08 维持 `IMPLEMENTED`／`NOT_EVALUATED`。
3. **主链判定不受影响**：本轮在 `1d1c6cd` 复跑
   `MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
   **退出码 0**、steps 18 行 = 16 PASSED + 2 BLOCKED、`acceptance-manifest.py` 仍
   `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／`verdict=BLOCKED`。因此 G3 仍为 FALSE、
   本批「不声明阶段 VERIFIED、不声明 G3 闭合」的结论不变。
