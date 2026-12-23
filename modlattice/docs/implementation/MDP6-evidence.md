# MDP6 证据：MODEL-P6 FSIR 与 FV 衔接（MDP6-01~07）

- execution_id：`EXEC-fe76154-37450-P6`（沿用 MDP0~MDP5 形制：HEAD + 生成进程号 + 批次合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-23`
- 基线 commit：`fe76154`（P5 已提交，工作区起于干净树；`git remote -v` 为空 → **禁以 CI 名义宣称通过**；本文所有「绿」均为本机实测读数）
- 范围：MODEL-P6 七卡（MDP6-01~07）
- 落点：FSIR 语义对象落 `modlattice/crates/modlattice-model/src/formal_semantic/`；映射入口与义务产出落 `modlattice-runtime/src/capability/formal_fsir.rs`（独立 `fsir_catalogue()`，复刻 P5 `consistency_catalogue()` 的 OCP 先例）；求解执行一律汇入既有 `model.verify.formal`；追溯复用 `modlattice-repository::TraceRepository`（`TraceKind::ValidatedBy`）；**零新建 crate、零改 formal / formal-engine / Cargo.toml / deps-check.py**。
- 扫描面声明：本文件不在 `poc/scripts/xref-check.py` 的引用扫描面内（该脚本只扫 `docs/plans/*.md` + ADR-025/026 的 `MLT-FV…§` 面）。故本文件的 `MLT-*`/§ 号引用**不宣称「门禁已校验」**，有效性靠计划附录 B B1 本地自检兜底。

## 0. 诚实门槛（最高优先）

> **本轮把 MC-09 的终局落点裁决记为已闭合（G4 开），但阶段判据不等同于主计划 §14 验收 VERIFIED。**
> 承接 `MLT-ADR-029` 第 5 条（原则层已冻结）与第 64 行（「MODEL-P6 启动前必须先按 MC-09 闭合」）：本文件 §1 即为该闭合动作的落地记录。
> A08/A09（Lean/SMT）真跑判定绑定本机是否有 z3/lean 二进制；无环境一律诚实 `NOT_EXECUTED`，**不以自证式用例冒充 VERIFIED**。A10（TLA+）按 MC-10 预期 **BLOCKED**（维持平台 POC-09 结论不变）。
> `architecture 绿`／`deps-check 绿`／`xref EXIT=0` 只证明无门禁回归，**不构成** A07~A12 的功能 VERIFIED 证据。

## 1. G4 / MC-09 终局落点裁决（MDP6-07 准入节，先行）

**裁决双方原文**：`docs/model/MLT-MODEL-POC-13 §3.1`（FSIR 15 对象）与 §13（建议新建 10 个 crate）vs 现仓叶子纪律（`modlattice/scripts/deps-check.py:67-72`）+ ADR-030 落点原则 + 计划 §9 不做清单。

**裁决结论（四句，逐条可证伪）**：

1. **类型载体 vs 契约权威分离**：FSIR 语义对象是模型侧领域类型，落 `modlattice-model::formal_semantic`（仅依赖 `modlattice-kernel`）；FV 契约权威仍是 `modlattice-formal`。FV 已预置 `semantic-definition` / `semantic-context` / `coverage` / `adequacy` 四份 Schema 作对接锚点，**本阶段不转正、不加份数（19 份不变）**。
2. **衔接方向**：模型→FV **单向**——FSIR 产出证明义务输入（`obligations[]`），喂既有 `model.verify.formal` 能力（`capability/formal.rs:90/224/233` → `VerificationService` → `EngineProcess` → 四引擎适配）。**禁** `modlattice-model ↔ modlattice-formal` 新增依赖边；**禁**第二套引擎调用路径。桥接（JSON↔领域、义务产出）住 runtime 装配层。
3. **后端承接**：A08（Lean）/A09（SMT）由既有 `formal-engine/{lean,z3}.rs` 适配承接；A10（TLA+）维持平台 POC-09「因环境 No-Go / BLOCKED」结论不变（MC-10），缺 `tla2tools.jar` 经既有 `has_real_adapter()==false` → `UnavailableEngine` → 逐义务 `NOT_EXECUTED` → `GateDecision.Blocked`，**不以 UNKNOWN 冒充能力**。
4. **词表避让**：FSIR 三套新枚举（映射状态 / 语义覆盖 / 信任等级）的字面量已逐词对照执行十一态（ARCH-014 §8.1）与 FV 结论词去重——映射状态 §5.4 的 `REJECTED` 与执行态同名，改记 `MAP_REJECTED`；其余取值（`PROPOSED/VALIDATED/ACTIVE/PARTIAL/NEEDS_REVIEW/INVALID/STALE/SUPERSEDED`、`EXACT/LOSSLESS/ABSTRACTED/UNSUPPORTED/UNKNOWN`、`T0~T4`）与执行态、平台专有态、FV 结论词均无碰撞。信任等级与证明状态在类型层分列（§5.4 分离），互不赋值。

**落地位置（可 ls）**：本节 + `modlattice-model/src/formal_semantic/`（新增模块）+ `modlattice-runtime/src/capability/formal_fsir.rs`（新增入口）。formal / formal-engine 两 crate 零改动，见本文 §5 零改动核验。

**验证**：`python3 poc/scripts/xref-check.py` 退出 0（计划正文新增引用须落 FV 真实章节集，无反引号包裹）；`python3 modlattice/scripts/deps-check.py` 通过（叶子纪律无变化）。

## 2. 交付物清单

**新增（modlattice-model 领域类型，`src/formal_semantic/`，共 9 文件 / 1706 行）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `formal_semantic/mod.rs` | 60 | MDP6-01（模块出口 + 全量 re-export + 三纪律文档 + 词表隔离声明） |
| `formal_semantic/model.rs` | 416 | MDP6-01（FormalSemanticModel/SemanticContext/SemanticType/SemanticEntity/SemanticRelation/LogicalConstraint/FsirBuildStatus/SourceModelReference；身份用 kernel EntityId；含 compile_fail doctest 锁「不得从名称构造身份」） |
| `formal_semantic/assumption.rs` | 128 | MDP6-01（Assumption 默认 ASSUMPTION_PROPOSED + AssumptionStatus 四值 + Abstraction 五要素） |
| `formal_semantic/gap.rs` | 93 | MDP6-01（SemanticGap + GapCause 显式枚举成因，禁静默补全） |
| `formal_semantic/mapping.rs` | 228 | MDP6-02（FormalizationMapping + MappingStatus §5.4 九态，REJECTED→MAP_REJECTED 避让 + CoveragePolicy） |
| `formal_semantic/coverage.rs` | 152 | MDP6-02（SemanticCoverage §5.5 六值 + CoverageAssessment 按语义类别 + FormalizationFidelity §5.6 F0~F5，独立于 language::Fidelity） |
| `formal_semantic/backend.rs` | 181 | MDP6-04（FsirBackend + BackendSupport + BackendCapabilityMatrix §9 表 + semantic_category 词表；TLA+ Unsupported/无真适配） |
| `formal_semantic/trust.rs` | 219 | MDP6-05（TrustLevel FV-009 §5.1 T0~T4 带 TRUST_ 前缀 + ProofStatus 分离 + assess，未登记公理→Err） |
| `formal_semantic/diagnostics.rs` | 229 | MDP6-06（FormalizationFailureClass POC-15/19 §10.1 + classify 纯函数永不反驳 + DiagnosticVerdict 无反驳变体 + locate_source_element + MAX_RELATIONS_CHECK 有界护栏） |

**新增（runtime 执行层，1 文件 / 490 行）**

| 文件 | 行 | 承接卡 |
|---|---|---|
| `src/capability/formal_fsir.rs` | 490 | MDP6-01/02/03（独立 `fsir_catalogue()` OnceLock 两行表 + FsirHandler + run_fsir_build/run_formalization_map；产 obligations[] 喂既有 model.verify.formal，零第二套引擎路径；入口函数命名避开 apply_mapping_rules/derive_element） |

**新增（测试，6 文件 / 1495 行）**

| 文件 | 行 | 用例数 | 承接卡 |
|---|---|---|---|
| `modlattice-model/tests/fsir_core.rs` | 127 | 4 | MDP6-01（摘要稳定/身份不依赖名/缺口显式/has_gaps） |
| `modlattice-model/tests/fsir_mapping.rs` | 124 | 7 | MDP6-02（九态双射/MAP_REJECTED 避让/serde 回环/覆盖+保真锁定/正交共存/行为未表达仍不完整/空评定不完整） |
| `modlattice-model/tests/fsir_trust.rs` | 217 | 10 | MDP6-05/06（未登记公理 Err/未批准假设封顶 T1/T2~T4 上探/ERROR→T0/等级与证明分离/FV 结论词不泄/UNKNOWN+T2 合法/classify 永不反驳/timeout→INCONCLUSIVE/scale→BLOCKED/反例定位） |
| `modlattice-runtime/tests/model_fsir_e2e.rs` | 299 | 6 | MDP6-01/02/03（build 确定性/map 义务字段齐/map 确定性+排序/map 不内联执行引擎/ACTIVE 落 ValidatedBy/PROPOSED 不落边；含 RecordingTraces fake） |
| `modlattice-runtime/tests/fsir_tla_boundary.rs` | 121 | 3 | MDP6-04（temporal→gap+保留义务行/SMT 不误伤/BEHAVIOR+TRANSITION+CONCURRENCY→TLA Unsupported） |
| `modlattice-runtime/tests/fsir_diagnostics_e2e.rs` | 117 | 2 | MDP6-06（classify 永不产出反驳类/缺口带源引用） |

**修改（4 源码文件，+155 −3）**

| 文件 | 性质 |
|---|---|
| `modlattice-model/src/lib.rs` | +12（`pub mod formal_semantic;` + 类型/函数 re-export + 模块地图行） |
| `modlattice-runtime/src/capability/mod.rs` | +2（`pub mod formal_fsir;` + re-export FSIR_CAPABILITY_VERSION/FsirHandler/fsir_catalogue） |
| `modlattice-runtime/src/assembly.rs` | +16（import FsirHandler/fsir_catalogue + `for spec in fsir_catalogue()` 注册循环，注入 traces，仿 formal_catalogue 先例） |
| `modlattice-runtime/tests/architecture.rs` | +128（Step H 两断言：`fsir_capability_entry_snapshot_and_no_second_engine_path` + `fsir_vocabularies_stay_disjoint_from_execution_lifecycle_and_fv`） |

## 3. 逐卡判据 → 测试 → 实跑读数

### A07 FSIR 核心类型 + 身份/摘要纪律（MDP6-01）

- 判据：同输入两次摘要稳定；身份不依赖名称；缺口未登记即构造失败。
- 测试：`fsir_core.rs`（4）+ model.rs compile_fail doctest（`FormalSemanticModel::from_name` 不存在）。
- 实跑：`cargo test -p modlattice-model --test fsir_core` → **4 passed; 0 failed**；doctest 经 `cargo test --workspace` 计入绿。

### A08 Lean / SMT 义务产出接既有 model.verify.formal（MDP6-01/02/03）

- 判据：FSIR 只产 obligations[]（填 obligationId/querySemantics/logic/smt2Body/completeness/semanticTranslation/assumptionStatus/evidenceStatus/applicability），喂既有 `model.verify.formal`；绝不在 FSIR 内内联执行引擎；无 z3/lean 真跑一律诚实 NOT_EXECUTED，不冒充 VERIFIED。
- 测试：`model_fsir_e2e.rs`（6，含 map 不执行引擎断言 + ACTIVE 落 ValidatedBy + 确定性排序）；architecture `fsir_capability_entry_snapshot_and_no_second_engine_path`（零第二套路径标识扫描）。
- 实跑：`cargo test -p modlattice-runtime --test model_fsir_e2e` → **6 passed; 0 failed**；真跑求解受环境门控，本批不出 VERIFIED（诚实门槛 §0）。

### A09 形式化映射 / 覆盖 / 保真（MDP6-02）

- 判据：覆盖 ≠ 保真可共存；行为语义未表达→结构覆盖满仍判不完整；映射九态/覆盖六值/保真 F0~F5 词表锁。
- 测试：`fsir_mapping.rs`（7）+ architecture `fsir_vocabularies_stay_disjoint_from_execution_lifecycle_and_fv`（基数快照 9/6/6/5/4 + 三词表 disjoint）。
- 实跑：`cargo test -p modlattice-model --test fsir_mapping` → **7 passed; 0 failed**。

### A10 TLA+ 后端边界（MDP6-04）→ BLOCKED

- 判据：缺 jar/tlc → 逐义务 NOT_EXECUTED 保留行 + gate=BLOCKED；不以 UNKNOWN 冒充；POC-09 结论不变（MC-10）。
- 实现：`backend.rs` 对 `FsirBackend::TlaPlus` → `BackendSupport::Unsupported` + `has_real_adapter()==false`；map handler 对 BEHAVIOR/TRANSITION/TEMPORAL/CONCURRENCY 类约束产 SemanticGap(BackendLimitation，标注「BLOCKED 非 UNKNOWN 冒充」) 并**保留义务行**。不改 `formal-engine/tlaplus.rs` 与 `formal.rs:187 has_real_adapter()`。
- 测试：`fsir_tla_boundary.rs`（3）+ architecture 零改动核验。
- 实跑：`cargo test -p modlattice-runtime --test fsir_tla_boundary` → **3 passed; 0 failed**；既有 tlaplus 单测零修改通过。

### A11 信任评估（MDP6-05）

- 判据：未登记公理→Err；未批准假设→等级封顶不升；ERROR⇒T0；UNKNOWN+T2 合法；高信任不掩盖 UNSUPPORTED；等级与证明状态两字段分离、禁互相赋值。
- 实现：`trust.rs` TrustLevel（TRUST_ 前缀避让 FV 结论词）+ ProofStatus（PROOF_ 前缀）+ assess；定量可信度复用 `formal::metrics::CredibilityMetrics`（runtime 侧算，投影进 extensions，不进 decision_digest）。
- 测试：`fsir_trust.rs`（10，含 trust_level_and_proof_status_are_separate_vocabularies + FV 结论词不泄）。
- 实跑：`cargo test -p modlattice-model --test fsir_trust` → **10 passed; 0 failed**。

### A12 失败诊断 / 反例裁决（MDP6-06）

- 判据：超时/资源耗尽/状态空间爆炸等不得伪装为「命题错误/DISPROVED」，一律 INCONCLUSIVE/UNKNOWN/BLOCKED；反例回映射链定位到源元素引用；超限 BLOCKED 非 OOM。
- 实现：`diagnostics.rs` classify 纯函数（映射表驱动，无反驳变体）+ locate_source_element + MAX_RELATIONS_CHECK=10_000 护栏；复用 FormalizationMapping 源元素引用定位。
- 测试：`fsir_trust.rs`（classify 相关 4 例）+ `fsir_diagnostics_e2e.rs`（2）。
- 实跑：`cargo test -p modlattice-runtime --test fsir_diagnostics_e2e` → **2 passed; 0 failed**。

## 4. 门禁读数（本机实测，非 CI）

- 环境：Darwin / arm64；HEAD 基线 `fe76154`（P5）；工作区含本批改动未提交；`git remote -v` 为空。
- `bash modlattice/scripts/check.sh` → **退出码 0**；本地核心门禁通过行：“本地核心门禁通过：fixtures / xref / fmt / clippy / test / check / doc / deps / fv-contract / fv-gate”。
- `cargo test --workspace` → **0 条 `test result: FAILED`**（全绿）；`cargo test -p modlattice-runtime --test architecture` → **39 passed**（较 MDP5 基线 37 +2，即本批新增两断言）。
- FSIR 专项读数：`fsir_core` 4 / `fsir_mapping` 7 / `fsir_trust` 10（model）；`model_fsir_e2e` 6 / `fsir_tla_boundary` 3 / `fsir_diagnostics_e2e` 2（runtime）；model doctests 6 passed（含 compile_fail）。
- `python3 modlattice/scripts/deps-check.py` → ✓ 全通过；`python3 poc/scripts/xref-check.py` → ✓ 四向可解析、`EXIT=0`。
- **总验收判定 BLOCKED（预期内）**：环境门控项 remote-ci / tauri-native-window / linux-sandbox / fv-bench 本机不开启 → acceptance-manifest 记 BLOCKED（MLT-ADR-031 fail-closed 设计）。核心绿不等于总验收 PASSED；**绝不以 CI 名义宣称通过**（§1.5）。
- execution_id：`EXEC-fe76154-37450-P6`；commit_id：基线 `fe76154`（本批交付为待提交工作区变更，无 remote 不伪称已入库）。

## 5. 零第二套 / 零改动核验

- **零新建 crate / 零改 formal、formal-engine、Cargo.toml、deps-check.py**：`git status --porcelain` 对以上路径为空（下表 §5.1）。
- **FSIR 落点可 ls**：`modlattice-model/src/formal_semantic/`（9 文件）+ `modlattice-runtime/src/capability/formal_fsir.rs`（1 文件）。
- **零第二套引擎路径**：`formal_fsir.rs` 生产源码不含 `modlattice_formal`/`build_engine_for`/`EngineProcess::`/`WorkerEngineProcess`/`VerificationService::new`/`crate::verification`（architecture 断言扫描，§3 A08）；map handler 输出无验证结果字段（`model_fsir_e2e::map_does_not_execute_engine_itself` 佐证）。
- **零第二套摘要口径**：一律 `modlattice_kernel::canonical` + `ContentDigest::of_canonical`（ADR-017）；capability 侧用 `EntityId::from_content` 保证同输入同摘要。
- **零第二套追溯存储**：VALIDATED/ACTIVE 映射复用既有 `TraceRepository::link` + `TraceKind::ValidatedBy`（`link_trace`），repository/sqlite crate git diff = 0。
- **叶子纪律不变**：`python3 modlattice/scripts/deps-check.py` → ✓ 全通过（formal→kernel、formal-engine→kernel+formal 零变化）。

### §5.1 变更面（git status，排除 target/ 与门禁自动产物 CI-evidence.md/RUN-LEDGER.md）

```
 M modlattice/crates/modlattice-model/src/lib.rs
 M modlattice/crates/modlattice-runtime/src/assembly.rs
 M modlattice/crates/modlattice-runtime/src/capability/mod.rs
 M modlattice/crates/modlattice-runtime/tests/architecture.rs
 ?? modlattice/crates/modlattice-model/src/formal_semantic/
 ?? modlattice/crates/modlattice-model/tests/fsir_{core,mapping,trust}.rs
 ?? modlattice/crates/modlattice-runtime/src/capability/formal_fsir.rs
 ?? modlattice/crates/modlattice-runtime/tests/{model_fsir_e2e,fsir_tla_boundary,fsir_diagnostics_e2e}.rs
 ?? modlattice/docs/implementation/MDP6-evidence.md
```

（改动全部落 model/runtime，无 formal/formal-engine/Cargo.toml/deps-check.py。）

## 6. 阶段判定口径

本文件把 MDP6-01~07 判为「卡内正向判据正面达成」，**不等于**阶段 VERIFIED、不等于主计划 §14 验收 VERIFIED。§4 门禁读数只证明无门禁回归，**不构成** A07~A12 的功能 VERIFIED 证据；A08/A09 真跑判定绑定本机 z3/lean 环境，缺位一律 NOT_EXECUTED；A10（TLA+）按 MC-10 预期 BLOCKED。

## 7. 追加更正（2026-12-23，HEAD `1d1c6cd`；不回写 §0 历史行）

上面“A08/A09 真跑判定绑定本机是否有 z3/lean 二进制”在本机不成立：z3 5.5.0 / Lean 4.37.1 /
Alloy 6.2.0 均在 PATH，三个 `*_end_to_end_gated` 用例真跑子进程并产出逐义务台账（现场与原文
见 FV-REAL-ENGINE-EVIDENCE.md）。所以卡住 A08 的不是环境，而是两件事：

1. 开关 `MODLATTICE_REQUIRE_Z3/LEAN/ALLOY` 默认关 ⇒ 真跑与否对 steps 与总验收计数不可见；
2. 新增准入缺陷：`supported_query_semantics` 零消费点，Lean 被问 `MODEL_SATISFIABILITY` 不被拒，
   证成果被借用为 SMT 结论词 `UNSATISFIABLE`（夹具 `True := trivial` 另属恒真）。

因此 §0 的诚实门槛保留且只紧不松：A08 在本仓当前形态下既非“环境不可得”，也不能凭本轮
台账推 `VERIFIED`。
