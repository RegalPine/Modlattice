# Modlattice 多建模语言集成分阶段执行计划

> 工作执行计划文档（非冻结规范）。本文件把 `docs/model/` 下 35 篇 MLT-MODEL 规范（架构 01~08 / PoC 01~19 / IMPL 01~08）转成可执行的阶段编排、任务分解与验收锚点。MLT-MODEL 语义以 `docs/model/` 正文为准，产品主链语义以 `docs/specs/` 为准，形式化验证语义以 `docs/fv/` 为准；本计划不新增、不改写、不重新解释任何定义，冲突时以规范为准，定义缺口回到规范修订流程。

| 项 | 值 |
|---|---|
| 文档编号 | MLT-PLAN-MODEL-001 |
| 版本 | 1.0.0 |
| 状态 | Working（非冻结规范） |
| 上游依据 | `docs/model/` 35 篇 MLT-MODEL；主计划 §15；`MLT-PLAN-FV-001` |
| 并列文档 | 《Modlattice 分阶段实现计划》（产品主链）、《Modlattice 形式化验证分阶段执行计划》（FV 轨道） |
| 事实基线 commit | `c4787f0`（本文「现状」断言均绑定该 commit；`docs/model/` 35 篇在该 commit 为 git untracked，复验见 §1.6） |

## 1. 概述与使用方式

### 1.1 定位与覆盖范围

覆盖四项：多模型 PoC 验证阶段、工程实现阶段、与现有代码/规范对齐、与 `docs/fv` 轨道衔接。粒度任务级（单卡 0.5~2 人日）。不覆盖主计划阶段 0~8 编排、工作台 UI，以及 `docs/model` 缺失的 12 篇 IMPL 规范补写（登记为规范缺口）。

**核心结论**：`docs/model` 系治理孤岛（实证见 §1.6），且与主计划 §15.1/§15.3 正面冲突（L3 属演进期）。故本文双段：**MODEL-P0~P2 可立即执行（docs-only + ADR + throwaway PoC），MODEL-P3~P7 全挂「阶段 8 TaskFlow Golden Project VERIFIED」硬闸（G3）之后**。

### 1.2 与规范及两条并列计划的关系

| 关系 | 口径 |
|---|---|
| `docs/specs/`（MLT / MLT-ARCH / MLT-IMPL） | **定义权威**。元模型、建模扩展入口、错误模型、执行状态机、存储选型一律指向规范条款，本文只给指针。 |
| `docs/fv/`（MLT-FV） | **形式化验证定义权威**。等级、状态、契约、门禁判定取值一律指向 MLT-FV 条款。 |
| `docs/model/`（MLT-MODEL） | **设计输入，非基线权威**。孤岛、未纳入 Baseline 1.0，与平台规范冲突时一律让位。 |
| 主计划（产品主链） | **范围权威**。§15.1/§15.3 决定 L3 属演进期，本文不得把 L3 写进阶段 0~8 验收项。 |
| 本文 | **MODEL 轨道编排**。只管顺序、任务、交付物、验收映射，不定义新领域语义。 |
| 权威序 | 代码门禁断言 > 已 ACCEPTED ADR > `docs/specs/` > `docs/fv/` > `docs/model/` > 本文 > 执行记录。冲突时规范 > 计划；计划不得单方面改规范。 |

### 1.3 状态词表（三套划域，禁止互相替代）

| 用途 | 词表 | 权威源 |
|---|---|---|
| 阶段 / 任务跟踪 | 七态 | `MLT-IMPL-01` §9.2（`state-registry.yaml` 的 `task_tracking`） |
| 契约审计结论 | 六态 | MLT-FV-ARCH-002 §13.2（`contract_audit_status`） |
| 门禁判定 | 六态 | MLT-FV-014 §7.3（`gate_decision`） |

铁律：`IMPLEMENTED ≠ TESTED ≠ VERIFIED`；文件已创建 ≠ 功能完成。`MLT-MODEL-POC-19` §3.2 第四套七态与 `MLT-MODEL-POC-01` §2.4 第五套结果五值**不在本文使用**（§12 MC-03 / D6）。本文档自身状态用 `Working`。

本文引用 `UNKNOWN` / `UNSUPPORTED` 等领域对象态时，一律取自 `docs/fv/registries/state-registry.yaml` 既有 namespace（`fv_formal_property` / `fv_proof_obligation`），不新增词表。

### 1.4 编号与命名约定

| 前缀 | 含义 | 分配规则 |
|---|---|---|
| `MODEL-P0`~`MODEL-P7` | 阶段 | 固定八个，只增不改名 |
| `MDP{n}-{nn}` | 任务卡 | 阶段内连续，只增不复用 |
| `MC-{nn}` | 冲突裁决 | 本文内唯一，追加不回写 |
| `MDL-R-{nn}` | MODEL 轨道风险 | **必须非 `R-` 开头**（避开 `xref-check.py` 的 RISK-LEDGER 期望集与 ADR `## Risks` 扫描） |
| `MDM{n}` | 里程碑 | §15 固定八个 |
| `CH-MODEL-{nnn}` | 本文变更记录 | 附录 A，追加不回写 |
| `MLT-ADR-029` 起 | MODEL 主记录 ADR | 001~028 已占（012 登记未建档；021/022 在 `modlattice/docs/adr/`） |

**避让清单**（只引用不自增）：FV 轨道 `FV-P0~P5` / `FVP{n}-nn` / `FV-R-nn` / `CH-FV-nnn` / `FVM{n}` / `ADR-FV-*` / `FV-IMPL-ADR-*` / `CORE-REVIEW-ADR-*`；主计划 `阶段 0~8` / `P{n}-{m}` / `M0~M8` / 风险编号段（`R` 前缀整段避让）；平台 `POC-01~10`（`poc/reports/`）；裸 `R-` / `AC-` / `C-`；`MLT-PLAN-FV-001`。`MLT-MODEL-*` 规范编号只引用不自增（`MLT-MODEL-01` §11 未授权新增）。

### 1.5 本文档的编辑纪律

1. 总长 ≤ 700 行 / ≤ 55 KB；单单元格 ≤ 120 字；每表 ≤ 8 列。超限内容外移 `modlattice/docs/implementation/MDP{n}-evidence.md` 并留路径，**压缩只压叙述，不压验收判据**。
2. **零规范抄录**：枚举、字段表、状态集合一律写指针句；矩阵只留指针列。
3. 状态词只用 §1.3 三套；不新增编号空间；**不写死行号**（并发编辑会漂移），一律用「文件路径 + 章节号 / 常量名 / 断言函数名」。
4. 每阶段小节必含八个固定标签且顺序不变：`对应规范 → 目标 → 任务卡表 → 前置规范满足性核查 → 不做清单（指针式）→ Exit Criteria → 回滚点 → 证据文档路径`。
5. 任务卡统一六列，禁止增删：`编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态`；规范指针只放阶段级「对应规范」块。
6. FV § 引用只写 `§x` 或 `§x.y`（禁四级）且必须落在目标文档 `^#{2,3}` 数字章节集内——本文落 `docs/plans/` 即进入 `xref-check.py` 的 FV § 引用扫描面。**FV 文档编号与 `§` 之间不得插入反引号或其他字符**，否则门禁**静默不校验**（B9 已实证，见 MDL-R-12）。
7. 禁止以 CI 名义宣称通过：本仓库 `git remote -v` 为空，只允许写「本地 `check.sh` 通过 + commit_id + execution_id」。

### 1.6 事实基线与复验方式

| 断言 | 复验方式 |
|---|---|
| `docs/model/` 35 篇全部 untracked | `git status --porcelain docs/model`；`git ls-files docs/model` 计数为 0（`80c12bd` 后为 35） |
| MODEL 编号在 `docs/model/` 外零引用 | 全仓检索 `MLT-MODEL` |
| `MLT-BASE-01` §3.1 有 MLT-FV 行、无 MLT-MODEL 行 | 读该文档 §3.1 |
| 现仓 23 crate + `examples/taskflow` | `modlattice/Cargo.toml` members；`architecture.rs` 的 `CRATES` 常量 |
| 架构双锁与依赖禁令 | `architecture.rs`；`modlattice/scripts/deps-check.py` |
| FV 契约份数断言 | `modlattice/scripts/fv-contract-check.py` 的 Schema 份数常量 |
| 门禁基线绿 | `python3 poc/scripts/xref-check.py` 退出 0 |

## 2. 路线图总览

| 阶段 | 名称 | 性质 | 核心成果 | 出口判据（摘要） | 前置 |
|---|---|---|---|---|---|
| MODEL-P0 | 治理接入与口径裁决 | docs-only，**可立即执行** | `docs/model` tracked + BASE 登记 + ADR-029/030 + MC 闭合 | MC-01~MC-04 全有裁决与落地位置；xref 退出 0 | 无 |
| MODEL-P1 | 落点判定与覆盖矩阵 | docs-only，**可立即执行** | 35×23 覆盖矩阵 + 三态落点表 + 12 份规范缺口清单 | 落点表无空格；「新建」候选四处改动面全列 | MODEL-P0 |
| MODEL-P2 | 多模型 PoC 探针与成本基线 | throwaway，**可立即执行** | 解析保真/身份稳定性探针 + 映射一致性探针 + S0~S2 成本基线 | 报告含 P50/P90/P95/P99 实采；无绝对阈值承诺 | MODEL-P0 |
| MODEL-P3 | 统一模型内核与元模型注册扩展 | 工程 | 语言/元模型标识 + 原生类型引用 + 元模型注册 | 模型身份不依赖文件名；元素身份不依赖显示名称 | **G3** |
| MODEL-P4 | 语言 Adapter 与原生语义保留 | 工程 | UML/BPMN/C4 Adapter 经 Modeling Extension 入口 | 未知元素零静默丢弃；Round-trip 保真可度量 | MODEL-P3 |
| MODEL-P5 | 跨模型映射与一致性 | 工程 | 映射/一致性经既有 capability 唯一入口 + 追溯落既有 crate | 注入冲突必被检出且可定位到元素身份 | MODEL-P4 |
| MODEL-P6 | FSIR 与 FV 衔接 | 工程 | 模型侧语义对象 + 形式化映射 + 覆盖/保真度 | 复用 `modlattice-formal` / `modlattice-formal-engine`，零第二套 | **G4** + MODEL-P5 |
| MODEL-P7 | 证据链、增量失效与综合验收冻结 | 工程 + 验收 | 证据治理、增量失效与缓存、A01~A17 定态、两级冻结 | A01~A17 逐项有判定；冻结清单齐备 | MODEL-P6 |

### 2.1 四道硬闸

| 闸 | 条件 | 阻断范围 |
|---|---|---|
| **G1** | `MC-01`（V 级）/ `MC-02`（PoC 编号空间）/ `MC-03`（状态词）/ `MC-04`（L3 范围）未闭合 | 不得进入 MODEL-P1 之后任何阶段 |
| **G2** | MODEL-P1 落点表未产出 | **不得新建任何 crate** |
| **G3** | 主计划**阶段 8 TaskFlow Golden Project 端到端 VERIFIED**（当前 B12 未达 VERIFIED）+ MODEL-P0/P1/P2 全闭合 | MODEL-P3~P7 全部不得启动 |
| **G4** | FSIR 与 FV 契约关系裁决完成（`MC-09`） | MODEL-P6 不得启动 |

### 2.2 依赖关系

`MODEL-P0 → MODEL-P1 → MODEL-P2 →（G3）→ MODEL-P3 → MODEL-P4 → MODEL-P5 →（G4）→ MODEL-P6 → MODEL-P7`。MODEL-P1 与 MODEL-P2 在 MODEL-P0 闭合后可并行；MODEL-P3 之后严格串行。

## 3. MODEL-P0 治理接入与口径裁决

**对应规范**：`MLT-MODEL-01` §7.1、§10、§11、§12；`MLT-MODEL-POC-01` §2.4、§3、§19；`MLT-MODEL-POC-19` §3.1、§3.2；`MLT-BASE-01` §3.1；主计划 §15.1/§15.3；`MLT-01-03-D14`。

**目标**：把 `docs/model` 从「git untracked 的文档孤岛」变为受既有治理链约束的规范资产，并在写第一行模型代码前闭合四项硬闸口径冲突。本阶段 **docs-only，零代码**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP0-01 | `docs/model` git 纳管与基线锚点 | `docs/model/` 35 篇 tracked | `git ls-files docs/model` 计数 = 35；`git status --porcelain docs/model` 为空 | 无 | VERIFIED |
| MDP0-02 | BASE 治理登记 | `MLT-BASE-01` §3.1 追加 MLT-MODEL 行 + 变更记录 | §3.1 含 MLT-MODEL 行且写明「独立轨道，未纳入 Baseline 1.0」；变更记录同 commit | MDP0-01 | VERIFIED |
| MDP0-03 | 口径对齐 ADR | `docs/adr/MLT-ADR-029-*.md` | 覆盖 V 级 / 状态词 / PoC 编号空间 / FSIR↔FV 契约关系；ADR 三处同 commit（明细见 §13.1）；xref 退出 0 | MDP0-01 | VERIFIED |
| MDP0-04 | 工程落点 ADR | `docs/adr/MLT-ADR-030-*.md` | 记录「复用 / 扩展 / 新建」三态判据与 crate 落点原则；三处同 commit；xref 退出 0 | MDP0-03 | VERIFIED |
| MDP0-05 | MC 硬闸闭合 | 本文 §12 MC-01~MC-04 四行 | 四行「裁决方向 + 落地位置 + 关闭时点」全非空且经 ADR-029 确认；缺一即 G1 未开 | MDP0-03 | VERIFIED |
| MDP0-06 | 主计划演进项登记 | 主计划 §15.3 尾条后新增一行指向本文档编号 | `git diff` 只增该行；§15.1 三层表与阶段 0~8 交付范围零改动 | MDP0-05 | VERIFIED |
| MDP0-07 | 拍板项结论登记 | 本文 §12 D1~D8 八行 | 八项各有结论与责任人，无「待定」；与 MC 行关闭时点互指 | MDP0-05 | VERIFIED |
| MDP0-08 | 门禁影响预检 | `modlattice/docs/implementation/MDP0-evidence.md` | 落盘前后各跑一次 `python3 poc/scripts/xref-check.py`，两次均退出 0 且日志入 `_raw/` | MDP0-02 | VERIFIED |

**前置规范满足性核查**：`MLT-BASE-01` §3.1、`MLT-ARCH-015` §4.4、`MLT-01-03-D14`、主计划 §15.1/§15.3 均已实读存在；ADR 001~028 已占（012 登记未建档），故新 ADR 从 029 起。

**不做清单**：不改 `docs/model` 任何正文（只做 git 纳管）；不新增 `MLT-MODEL-*` 编号；不改 `xref-check.py` 任何硬编码（纳入扫描根属门禁变更，见 D7）；不登记 `acceptance-manifest.json` 资产（D8）；不建 crate。

**Exit Criteria**：G1 四项全闭合；`docs/model` tracked 且 `MLT-BASE-01` 有 MLT-MODEL 行；ADR-029/030 三处同 commit；改动前后 xref 均退出 0。

**回滚点**：docs-only，`git revert` 即净退；无代码依赖方。

**证据文档路径**：`modlattice/docs/implementation/MDP0-evidence.md`（原始日志在 `_raw/`）。

## 4. MODEL-P1 落点判定与覆盖矩阵

**对应规范**：`MLT-MODEL-IMPL-01` §6、§13；`MLT-MODEL-IMPL-02` §2.1、§3.1~§3.17、§4.1~§4.3；`MLT-MODEL-01` §10、§10.1；`MLT-MODEL-POC-12` §3.1~§3.7；`MLT-04-02` §13。

**目标**：在允许新建任何 crate 之前，先把 35 篇规范与现仓 23 crate 的落点关系判死，产出「复用 / 扩展 / 新建」三态表与规范缺口清单。本阶段 **docs-only，零代码**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP1-01 | 35×23 覆盖矩阵 | `MDP1-evidence.md` 覆盖矩阵节 | 35 行 × 23 列无空格；每格取值限「复用 / 扩展 / 新建 / 不适用」 | MDP0-05 | VERIFIED |
| MDP1-02 | Crate 三态落点表 | 同上，映射 `MLT-MODEL-IMPL-02` §3.1~§3.17 | 17 个职责小节各有唯一落点；已存在的 `modlattice-formal` / `modlattice-traceability` 必须标「复用」 | MDP1-01 | VERIFIED |
| MDP1-03 | 新建候选改动面预登记 | 同上，新建候选清单 | 每个「新建」候选列全四处：`Cargo.toml` members、`architecture.rs` 的 `CRATES`、`deps-check.py` 分组与禁令、`CURATED_API_CRATES` 判定 | MDP1-02 | VERIFIED |
| MDP1-04 | 规范缺口登记 | 同上，规范缺口节（12 行） | IMPL-09~20 逐行标「规范缺口」并给承接阶段；`docs/model` **不新增任何文件** | MDP1-01 | VERIFIED |
| MDP1-05 | PoC 任务树已满足项指针表 | 同上，`MLT-MODEL-POC-12` §3.1~§3.7 七组 | P0-A~P0-G 七组各有「已满足 / 待补」判定与可 ls 的证据路径 | MDP1-01 | VERIFIED |
| MDP1-06 | 复用面红线核对表 | 同上，复用面节 | 本文 §13.2 复用面逐项标「已存在 + 落点 crate」或「缺口 + 承接阶段」；缺判即红 | MDP1-02 | VERIFIED |
| MDP1-07 | 依赖规则冲突预判 | 同上，`MLT-MODEL-IMPL-02` §4.2 与现仓禁令对照节 | 逐条对照 `deps-check.py` 禁令集合；冲突项全部指向 §12 MC-08，不得留「待议」 | MDP1-02 | VERIFIED |

**前置规范满足性核查**：IMPL-01 §13 实读 19 行（IMPL-02~20）、IMPL 实存 8 篇（缺 12）；IMPL-02 §3.1~§3.17 共 17 小节；`architecture.rs` 的 `CRATES` 实读 23 项。

**不做清单**：不补写 12 份缺失规范（走规范修订流程）；不建 crate（G2）；不改 `architecture.rs` / `deps-check.py` / `Cargo.toml`；不推翻 `MLT-04-02` §13 的「暂不要求」清单（D3）。

**Exit Criteria**：覆盖矩阵与落点表无空格；规范缺口 12 行齐备；复用面逐项有判；G2 解除（P3 仍受 G3 阻断）。

**回滚点**：docs-only，`git revert` 即净退。

**证据文档路径**：`modlattice/docs/implementation/MDP1-evidence.md`。

## 5. MODEL-P2 多模型 PoC 探针与成本基线

**对应规范**：`MLT-MODEL-POC-01` §2.4、§3、§5~§14、§15；`MLT-MODEL-POC-02`~`MLT-MODEL-POC-11`；`MLT-MODEL-POC-18` §3.4、§4.1、§8.1~§8.4、§9.1~§9.4、§13.1~§13.4；`MLT-MODEL-03` §8、§9；主计划 §15.3 尾条。

**目标**：以一次性 throwaway 探针取得多语言解析保真、身份稳定性、跨模型映射与一致性的真实失效模式与成本数据，为 MODEL-P3~P7 的预算与降级路线提供证据；**不构成语言正式接入、不绑选型、不建产品 crate**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP2-01 | PoC 编号空间归并（MC-02 / D5） | 探针命名方案 + `MDP2-evidence.md` 归并节 | MODEL 侧探针目录与报告前缀不与 `poc/reports/` 的 `pocNN-*` 撞名；xref 退出 0 且报告集与 `poc/POC-RESULTS.md` 行集仍双向相等 | MDP0-05 | VERIFIED |
| MDP2-02 | 解析保真与身份稳定性探针 | UML / BPMN / C4 三份探针 + 报告 | 同一输入两次解析元素身份完全一致；未知元素计数非零且逐条可追溯（零静默丢弃） | MDP2-01 | VERIFIED |
| MDP2-03 | 跨模型映射与一致性探针 | 映射/一致性探针 + 报告 | 注入冲突 100% 检出；反例可定位到元素身份；保真度与语义损失分开记录 | MDP2-01 | VERIFIED |
| MDP2-04 | S0~S2 数据集与统计口径 | 数据集 + `MDP2-evidence.md` 统计节 | 数据集规模落在 `MLT-MODEL-POC-18` §4.1 的 S0~S2；P50/P90/P95/P99 全部实采且样本量与分位算法写明 | MDP2-02 | VERIFIED |
| MDP2-05 | 多维资源预算与有界队列骨架 | 探针内预算/队列骨架 | 超额即 BLOCKED 不排队（与既有 `EngineGate` 语义一致）；预算字段可与 `modlattice-formal-engine` 的 `ResourceBudget` 映射 | MDP2-04 | VERIFIED |
| MDP2-06 | 复用既有引擎结论不重跑 | `MDP2-evidence.md` 引擎复用节 | 无新增求解器探针；四引擎成本一律引用 `poc/reports/poc07~poc10` 实测值并标注「TLA+ 无任何性能数据」 | MDP2-01 | VERIFIED |
| MDP2-07 | 探针未被门禁覆盖的自检 | 自检脚本 + 运行日志 | 自检能发现「非 `pocNN` 前缀报告被 xref 静默跳过」；**不得以 xref 绿代替探针验收** | MDP2-01 | VERIFIED |

**前置规范满足性核查**：`MLT-MODEL-POC-01` §3 表实读为 10 行；`MLT-MODEL-POC-18` §4.1 规模分级与 §13.4 禁令已实读；`poc/reports/poc07~poc10` 已实读（四引擎实测转引见 MDP2-evidence.md）。

**不做清单**：不建产品 crate；不引入求解器依赖；不做正式 Adapter；不重跑 `poc07~poc10`；不新建 `modlattice-poc/` 工作区（`MLT-MODEL-POC-01` §15 提议与既有 `poc/` 冲突，否决）；无实测不得宣称生产级规模/并发/吞吐（`MLT-MODEL-POC-18` §13.4、`MLT-MODEL-POC-19` §13.4）。

**Exit Criteria**：探针报告齐备且结论可证伪；成本基线含 P50/P90/P95/P99 实采；绝对阈值留「待 MODEL-P2 基线回填」占位；编号归并后 xref 仍退出 0。

**回滚点**：探针为独立目录，整块摘除即净退；主链零影响。

**证据文档路径**：`modlattice/docs/implementation/MDP2-evidence.md`。

## 6. MODEL-P3 统一模型内核与元模型注册扩展

**对应规范**：`MLT-MODEL-02` §4、§5.1~§5.5、§6.1~§6.4、§7.1~§7.3、§8.1~§8.4、§11.1~§11.3、§14.1~§14.5；`MLT-MODEL-IMPL-03`；`MLT-MODEL-IMPL-04`；`MLT-MODEL-POC-12` §3.2；`MLT-MODEL-POC-19` §3.1（A01）；`MLT-04-02` §13。

**目标**：在既有 `modlattice-model` / `modlattice-schema` / `modlattice-repository` 端口上扩展语言与元模型标识、原生类型引用与元模型注册，**不新建第二套模型内核**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP3-01 | 模型身份、修订、关系、基线（A01） | 模型资产与基线类型 + 单元测试 | 模型身份不依赖文件名；元素身份不依赖显示名称 | G3 | VERIFIED |
| MDP3-02 | 统一资产与原生语义对象（IMPL-03） | 原生内容容器 + 语义投影入口 | 原生内容与统一表示分离；投影不丢未知元素；序列化走 kernel canonical + `ContentDigest` | MDP3-01 | VERIFIED |
| MDP3-03 | 元素身份与版本关联（IMPL-04） | 身份映射与版本关联类型 + 测试 | 跨修订身份可追溯；身份映射冲突必须报错而非静默覆盖 | MDP3-01 | VERIFIED |
| MDP3-04 | 元模型注册扩展 | 语言标识 / 元模型标识 / 原生类型引用 + 注册表 | 元模型引用有效性校验存在；元模型版本可被模型引用；落点为既有 crate 端口扩展（D4） | MDP3-02 | VERIFIED |
| MDP3-05 | 架构双锁与依赖门禁 | `architecture.rs` / `deps-check.py` 改动（如需） | `cargo test -p modlattice-runtime --test architecture` 绿；`deps-check.py` 绿；新建 crate 则四处同 commit | MDP3-04 | VERIFIED |
| MDP3-06 | G3 准入核验 | `MDP3-evidence.md` 准入节 | 主计划阶段 8 TaskFlow Golden Project 端到端 VERIFIED 的证据路径可 ls；MODEL-P0/P1/P2 全闭合 | 无 | IN_PROGRESS |

**前置规范满足性核查**：`MLT-MODEL-02` §5.5/§6.3/§7.2/§11.1/§13 已实读；`MLT-04-02` §13「暂不要求」清单已实读（5 项）；`MLT-MODEL-02` §13 的 `async fn` 示例与 ADR-016 全同步口径冲突（MC-16）。

**不做清单**：不新建第二套模型内核；不引入异步运行时（ADR-016 全同步）；不推翻 `MLT-04-02` §13（D3）；不实现语言 Adapter（P4）；不触碰 FSIR（P6）。

**Exit Criteria**：A01 判据全部可证伪通过；双锁绿；本地 `check.sh` 通过并记录 commit_id + execution_id。

**回滚点**：模型内核扩展为纯类型与端口层，`git revert` 后回到基线。

**证据文档路径**：`modlattice/docs/implementation/MDP3-evidence.md`。

## 7. MODEL-P4 语言 Adapter 与原生语义保留

**对应规范**：`MLT-MODEL-03` §4.1~§4.3、§6、§7.1~§7.5、§8.1~§8.3、§9、§10、§11；`MLT-MODEL-IMPL-05` §3、§4.1~§4.3、§5、§6、§7、§8、§9、§13；`MLT-MODEL-IMPL-06`/`07`/`08`；`MLT-14-05` §9、`MLT-14-05-D05`；`MLT-MODEL-POC-19` §6.1~§6.4。

**目标**：经 `MLT-14-05` §9 的 Modeling Extension 正式入口接入 UML / BPMN / C4，保证原生语义保留与未知元素不丢失。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP4-01 | Adapter 契约与注册（IMPL-05） | 描述符 / 接口 / 注册表 / 解析器 | 注册与解析经 `MLT-14-05` §9 入口；不自建第二套插件体系（MC-05）；无匹配 Adapter 必须显式报错 | MDP3-04 | VERIFIED |
| MDP4-02 | UML Adapter（A02 / IMPL-06） | 解析器 + 原生模型 + 投影 + 测试 | XMI 解析后原生语义保留；结构提取可核对；身份跨两次解析稳定 | MDP4-01 | VERIFIED |
| MDP4-03 | BPMN Adapter（A03 / IMPL-07） | 同上 | 流程图构建与控制流分析可核对；未知元素零静默丢弃 | MDP4-01 | VERIFIED |
| MDP4-04 | C4 Adapter（A04 / IMPL-08） | 同上 | 架构元素解析、层级与依赖关系可核对；身份跨两次解析稳定 | MDP4-01 | VERIFIED |
| MDP4-05 | 解析保真与语义损失治理 | 保真度状态 + 诊断类型 + 测试 | 未知元素逐条进诊断而非丢弃；语义损失可枚举且带来源追踪 | MDP4-02 | VERIFIED |
| MDP4-06 | Round-trip 与隔离形态 | Round-trip 测试 + 隔离说明 | Round-trip 差异可枚举；隔离形态明确为同进程内置 | MDP4-05 | VERIFIED |
| MDP4-07 | 门禁判据 | `architecture.rs` / `deps-check.py` 改动（如需） | `cargo test -p modlattice-runtime --test architecture` 绿；`python3 modlattice/scripts/deps-check.py` 绿 | MDP4-06 | VERIFIED |

**前置规范满足性核查**：`MLT-14-05` §9.1~§9.7 与 `MLT-14-05-D05` 已实读；`docs/model` 对 `MLT-14-05` 零引用（MC-05）；`MLT-MODEL-03` §8.3 与 §9 已实读。

**不做清单**：不实现 SysML / ArchiMate / ER Adapter（主计划 §15.3 列为后续语言）；不做外部插件生态与进程外隔离（`MLT-MODEL-IMPL-05` §12.2 属 P2）；不做跨模型映射（P5）；不改 `MLT-14-05` 正文。

**Exit Criteria**：A02~A04 判据全部可证伪通过；未知元素零静默丢弃；Round-trip 保真可度量；双锁绿。

**回滚点**：Adapter 为独立模块，摘除后 `modlattice-model` 回到 MODEL-P3 状态；已入库模型资产按基线回退。

**证据文档路径**：`modlattice/docs/implementation/MDP4-evidence.md`。

## 8. MODEL-P5 跨模型映射与一致性

**对应规范**：`MLT-MODEL-04` §4.1~§4.3、§5、§6.1~§6.2、§8.1~§8.2、§9、§10.1~§10.2；`MLT-MODEL-07` §4、§5.1~§5.3、§6.1~§6.5、§12.1~§12.2；`MLT-MODEL-POC-06`；`MLT-MODEL-POC-07` §5.1~§5.5、§9；`MLT-MODEL-POC-19` §7.1、§7.3。

**目标**：把跨模型映射与一致性检查落到既有 capability 唯一入口与 `modlattice-traceability`，**不新建第二套映射引擎或追溯模型**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP5-01 | 映射定义与规则（A05） | 映射定义 / 规则类型 + 测试 | 映射种类与方向可区分；映射与生成边界不混淆（`MLT-MODEL-04` §2.4） | MDP4-07 | NOT_STARTED |
| MDP5-02 | 映射执行经既有 capability 入口 | `runtime/src/capability/model.rs` 侧入口 | 映射与派生只走既有 `model.mapping.apply` / `model.element.derive`；旁路入口存在即红 | MDP5-01 | NOT_STARTED |
| MDP5-03 | 一致性规则体系与检查层次（A06） | 规则类型 + C0~C4 层次实现 + 测试 | 五层检查各自可单独触发；注入冲突 100% 检出且定位到元素身份 | MDP5-02 | NOT_STARTED |
| MDP5-04 | 追溯落既有 crate | `modlattice-traceability` 侧记录 | 跨模型关系走既有追溯模型；不新建第二套关系存储 | MDP5-03 | NOT_STARTED |
| MDP5-05 | 映射冲突与裁决 | 冲突类型 + 裁决记录 + 测试 | 冲突不被静默覆盖；裁决记录含来源与责任；双向同步冲突可复现 | MDP5-03 | NOT_STARTED |
| MDP5-06 | 门禁判据 | `architecture.rs` / `deps-check.py` 改动（如需） | `cargo test -p modlattice-runtime --test architecture` 绿；`python3 modlattice/scripts/deps-check.py` 绿 | MDP5-05 | NOT_STARTED |

**前置规范满足性核查**：`MLT-MODEL-04` §4/§5/§6/§8/§9/§10 与 `MLT-MODEL-07` §4/§5/§6/§12 已实读；`model.mapping.apply` 与 `model.element.derive` 在现仓已存在（`runtime/src/capability/model.rs` 等处命中）。

**不做清单**：不新建映射引擎 crate；不实现 Hoare-style 规范与 Lean 形式化映射方向（`MLT-MODEL-04` §11.2/§11.3 属 P1/P2）；不做智能映射（§13 P2）；不接 FSIR（P6）。

**Exit Criteria**：A05/A06 判据全部可证伪通过；映射与派生零旁路入口；追溯零第二套；双锁绿。

**回滚点**：映射与一致性为独立模块，摘除后模型资产与追溯记录回到 MODEL-P4 状态。

**证据文档路径**：`modlattice/docs/implementation/MDP5-evidence.md`。

## 9. MODEL-P6 FSIR 与 FV 衔接

**对应规范**：`MLT-MODEL-POC-13` §2.3、§3.1~§3.6、§4.1~§4.6、§5.1~§5.6、§9.1~§9.2、§10.1~§10.3、§11.1~§11.4；`MLT-MODEL-05` §9.1~§9.5、§10.1~§10.3、§11.1~§11.3；`MLT-MODEL-06` §3、§5.1~§5.2；`MLT-MODEL-POC-14`；`MLT-MODEL-POC-15`；`MLT-MODEL-POC-19` §7.2、§8.1~§8.4、§9.1~§9.4、§10.1~§10.3；FV 侧 MLT-FV-001 §6.1~§6.5、MLT-FV-009 §5.1~§5.4、MLT-FV-011 §8.3、MLT-FV-012 §10.2。

**目标**：把模型侧语义对象接到**已交付**的 FV 资产（`modlattice-formal` 契约与状态机、`modlattice-formal-engine` 四引擎适配），产出形式化映射与覆盖/保真度，**不新建第二套形式化内核、后端或证据链**。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP6-01 | FSIR 核心类型与语义运行时（A07） | 模型侧语义对象 + 映射入口 | 语义对象与模型存储解耦；语义缺口显式登记而非静默补全 | G4 + MDP5-06 | NOT_STARTED |
| MDP6-02 | 形式化映射与覆盖/保真度 | 映射记录 + 覆盖率/保真度度量 | 覆盖率与保真度分开度量；覆盖口径对齐 MLT-FV-011 §8.3；映射状态可追溯 | MDP6-01 | NOT_STARTED |
| MDP6-03 | Lean / SMT 后端复用（A08 / A09） | 复用 `modlattice-formal-engine` 适配层 | 零新建求解器依赖；零新建后端 crate；引擎结果经既有 `EngineProcess` 端口执行 | MDP6-02 | NOT_STARTED |
| MDP6-04 | TLA+ 后端边界（A10） | 能力边界声明 + 降级路线 | 无 `tla2tools.jar` 环境必须显式 BLOCKED；**不得以 UNKNOWN 冒充能力**；平台 `POC-09` 结论不变 | MDP6-03 | NOT_STARTED |
| MDP6-05 | 健全性与信任评估（A11） | 健全性验收 + 信任等级记录 | 信任等级取值对齐 MLT-FV-009 §5.1；等级与证明状态分离（§5.4）；未登记公理必须报错 | MDP6-03 | NOT_STARTED |
| MDP6-06 | 失败诊断与反例裁决（A12） | 失败分类 + 反例追踪 + 裁决记录 | 超时/资源耗尽/状态空间爆炸产生可解释结果，**不得标记为命题错误**；反例可定位到元素身份 | MDP6-05 | NOT_STARTED |
| MDP6-07 | G4 准入核验 | `MDP6-evidence.md` 准入节 | `MC-09` 裁决完成且落地位置可 ls | 无 | NOT_STARTED |

**前置规范满足性核查**：`MLT-MODEL-POC-13` §2.3/§3.1/§3.3/§3.4/§3.6/§4.4/§4.6/§5.2/§5.4/§5.5/§5.6 已实读；FV 侧 MLT-FV-001 §6.1~§6.5、MLT-FV-009 §5.1~§5.4、MLT-FV-011 §8.3、MLT-FV-012 §10.2 已实读；`modlattice-formal`（19 份 Schema + 5 份状态机）与 `modlattice-formal-engine`（adapter / z3 / alloy / lean / tlaplus / probe / process_port）已在仓。

**不做清单**：不新建形式化内核 / 后端 / 证据链（MC-09）；不引入 `z3-solver` / `lean4` / `alloy` / `command-group` 等被禁第三方；不在两个 FV 叶子 crate 之外另立叶子 crate；不做证据链治理与增量失效（P7）；不改 `docs/fv` 正文。

**Exit Criteria**：A07~A12 判据全部可证伪通过（A10 允许且预期 BLOCKED）；复用面零第二套；双锁绿。

**回滚点**：FSIR 为模型侧独立模块，摘除后模型与 FV 轨道回到 MODEL-P5 / FV-P5 状态；已产出证明证据按失效规则作废。

**证据文档路径**：`modlattice/docs/implementation/MDP6-evidence.md`。

## 10. MODEL-P7 证据链、增量失效与综合验收冻结

**对应规范**：`MLT-MODEL-POC-16`；`MLT-MODEL-POC-17` §2.1~§2.3、§3.1~§3.4、§4.1~§4.3、§5.1~§5.4、§8.1~§8.5、§9.1~§9.4；`MLT-MODEL-POC-18` §10.1~§10.4、§11.4、§12.1~§12.3、§13.4；`MLT-MODEL-POC-19` §5.1~§5.4、§11.1~§11.3、§12.1~§12.3、§13.1~§13.4、§14.1~§14.3、§15.1~§15.3、§16.1~§16.3、§20.3；FV 侧 MLT-FV-010 §9.5、§13.2、§13.4、§13.5、MLT-FV-012 §12.2、MLT-FV-014 §7.3、MLT-FV-CORE-001 §6.3、§6.4。

**目标**：完成证据链治理、增量失效与缓存、资源治理验收，并对 `MLT-MODEL-POC-19` §3.1 的 A01~A17 逐项定态，最后执行两级冻结。

**任务卡表**

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 依赖 | 状态 |
|---|---|---|---|---|---|
| MDP7-01 | 证据存储治理与复现等级（A13） | 证据记录 + 复现等级判定 | 证据完整性与内容完整性分开判定；复现等级可复跑验证；存储不突破 SQLite-only | MDP6-06 | NOT_STARTED |
| MDP7-02 | 增量影响分析与证明失效（A14） | 依赖图 + 影响传播 + 失效规则 | 变更必触发影响分析；不确定影响显式标记；失效传播可复现 | MDP7-01 | NOT_STARTED |
| MDP7-03 | 缓存验收 | 缓存键与命中规则实现 | 缓存键口径对齐 MLT-FV-010 §13.2；命中不等于结论自动有效（§13.4）；失效规则对齐 §13.5 | MDP7-02 | NOT_STARTED |
| MDP7-04 | 资源治理验收（A15） | 预算 / 调度 / 超时 / 取消验收 | 超额即 BLOCKED 不排队；取消与超时产生可解释结果；与 MLT-FV-012 §12.2 的对齐关系有裁决 | MDP7-03 | NOT_STARTED |
| MDP7-05 | Agent/MCP 验收（A16） | 工具执行链 + 权限 + 审计验收 | 工具调用经既有 capability 与 MCP 边缘；零新增入口；审计记录可追溯 | MDP7-04 | NOT_STARTED |
| MDP7-06 | Golden Project 端到端（A17） | 端到端验收报告 | 端到端可复跑；失败不被单项能力掩盖；综合结论与单项状态同时列出 | MDP7-05 | NOT_STARTED |
| MDP7-07 | A01~A17 定态与两级冻结 | 定态表 + 冻结清单 | A01~A17 逐项有判定且取值限 §1.3 三套词表；冻结清单、冻结声明与变更管理条款齐备 | MDP7-06 | NOT_STARTED |

**前置规范满足性核查**：`MLT-MODEL-POC-19` §3.1 表实读 17 行（A14/A15 为 P1，其余 P0）；§16.1~§16.3 与 §20.3 已实读；`MLT-MODEL-POC-17` §8.4 与 `MLT-MODEL-POC-07` §12.2 已实读；FV 侧 MLT-FV-010 §13.2/§13.4/§13.5、MLT-FV-012 §12.2、MLT-FV-014 §7.3、MLT-FV-CORE-001 §6.3/§6.4 已实读。

**不做清单**：不新建证据存储引擎；不新建资源治理 crate（`MLT-MODEL-POC-18` §14 建议的 14 个 crate 与 `deps-check.py` 叶子纪律冲突，否决）；不登记 `acceptance-manifest.json` 资产（D8）；不改 `docs/fv` 正文；无实测不得承诺规模/并发/吞吐。

**Exit Criteria**：A01~A17 逐项有判定；两级冻结清单齐备；本地 `check.sh` 通过并记录 commit_id + execution_id。

**回滚点**：冻结前可 `git revert`；冻结后须走 `MLT-MODEL-POC-19` §16.3 变更管理流程。

**证据文档路径**：`modlattice/docs/implementation/MDP7-evidence.md`。

## 11. 追踪矩阵

四张矩阵的**行集一律由脚本从源文档/目录实抽**，禁止手写常量；承接列必须指向本文已定义的 `MDPx-yy`；矩阵只留指针列，正文定义一律回源文档。

### 11.1 `MLT-MODEL-POC-19` §3.1 综合验收清单（A01~A17，17 行）

| 编号 | 技术领域 | 优先级 | 承接 | 预期判定 |
|---|---|---|---|---|
| A01 | Model Kernel | P0 | MODEL-P3 / MDP3-01 | VERIFIED |
| A02 | UML Adapter | P0 | MODEL-P4 / MDP4-02 | VERIFIED |
| A03 | BPMN Adapter | P0 | MODEL-P4 / MDP4-03 | VERIFIED |
| A04 | C4 Adapter | P0 | MODEL-P4 / MDP4-04 | VERIFIED |
| A05 | Model Mapping | P0 | MODEL-P5 / MDP5-01 | 待 MODEL-P5 |
| A06 | Consistency | P0 | MODEL-P5 / MDP5-03 | 待 MODEL-P5 |
| A07 | FSIR | P0 | MODEL-P6 / MDP6-01 | 待 MODEL-P6 |
| A08 | Lean 4 | P0 | MODEL-P6 / MDP6-03 | 由 FV 已交付资产承接 |
| A09 | SMT | P0 | MODEL-P6 / MDP6-03 | 由 FV 已交付资产承接 |
| A10 | TLA+ | P0 | MODEL-P6 / MDP6-04 | **预期 BLOCKED**（MC-10） |
| A11 | Soundness | P0 | MODEL-P6 / MDP6-05 | 待 MODEL-P6 |
| A12 | Diagnostics | P0 | MODEL-P6 / MDP6-06 | 待 MODEL-P6 |
| A13 | Evidence | P0 | MODEL-P7 / MDP7-01 | 待 MODEL-P7 |
| A14 | Incremental | P1 | MODEL-P7 / MDP7-02 | 待 MODEL-P7 |
| A15 | Resource Governance | P1 | MODEL-P7 / MDP7-04 | 待 MODEL-P7 |
| A16 | Agent/MCP | P0 | MODEL-P7 / MDP7-05 | 待 MODEL-P7 |
| A17 | Golden Project | P0 | MODEL-P7 / MDP7-06 | 待 MODEL-P7 |

### 11.2 `MLT-MODEL-IMPL-01` §13 下一步实施计划（IMPL-02~20，19 行）

| 编号 | 规划文档名称 | 存在性 | 承接 |
|---|---|---|---|
| MLT-MODEL-IMPL-02 | 多模型统一内核工程结构与模块边界实现规范 | 存在 | MODEL-P1 / MDP1-02 |
| MLT-MODEL-IMPL-03 | 多模型统一资产与原生语义对象实现规范 | 存在 | MODEL-P3 / MDP3-02 |
| MLT-MODEL-IMPL-04 | 多模型身份、元素身份与版本关联实现规范 | 存在 | MODEL-P3 / MDP3-03 |
| MLT-MODEL-IMPL-05 | 多建模语言元模型注册与 Adapter 公共接口实现规范 | 存在（名称不符） | MODEL-P4 / MDP4-01 |
| MLT-MODEL-IMPL-06 | UML Adapter 工程实现规范 | 存在（名称不符） | MODEL-P4 / MDP4-02 |
| MLT-MODEL-IMPL-07 | BPMN Adapter 工程实现规范 | 存在（名称不符） | MODEL-P4 / MDP4-03 |
| MLT-MODEL-IMPL-08 | C4 Adapter 工程实现规范 | 存在（名称不符） | MODEL-P4 / MDP4-04 |
| MLT-MODEL-IMPL-09 | 跨模型映射引擎工程实现规范 | **缺失** | 规范缺口 → MODEL-P5 |
| MLT-MODEL-IMPL-10 | 跨模型一致性验证引擎工程实现规范 | **缺失** | 规范缺口 → MODEL-P5 |
| MLT-MODEL-IMPL-11 | FSIR 核心类型与语义运行时实现规范 | **缺失** | 规范缺口 → MODEL-P6 |
| MLT-MODEL-IMPL-12 | Lean 4 后端工程实现规范 | **缺失** | 规范缺口 → MODEL-P6（FV 承接） |
| MLT-MODEL-IMPL-13 | SMT 后端工程实现规范 | **缺失** | 规范缺口 → MODEL-P6（FV 承接） |
| MLT-MODEL-IMPL-14 | TLA+ 后端工程实现规范 | **缺失** | 规范缺口 → MODEL-P6（FV 承接） |
| MLT-MODEL-IMPL-15 | 形式化映射健全性与可信评估工程实现规范 | **缺失** | 规范缺口 → MODEL-P6 |
| MLT-MODEL-IMPL-16 | 形式化失败诊断与反例裁决工程实现规范 | **缺失** | 规范缺口 → MODEL-P6 |
| MLT-MODEL-IMPL-17 | 形式化验证证据链与复现工程实现规范 | **缺失** | 规范缺口 → MODEL-P7 |
| MLT-MODEL-IMPL-18 | 多模型增量同步与证明失效工程实现规范 | **缺失** | 规范缺口 → MODEL-P7 |
| MLT-MODEL-IMPL-19 | 多模型 Agent/MCP 工程集成实现规范 | **缺失** | 规范缺口 → MODEL-P7 |
| MLT-MODEL-IMPL-20 | TaskFlow 多模型形式化验证端到端工程验收规范 | **缺失** | 规范缺口 → MODEL-P7 |

> 规划名与实际文件名不符者 4 篇（IMPL-05~08，登记为规范修订请求，MC-11）；实际文件名以 `docs/model/` 为准，见 §11.3。

### 11.3 `docs/model/` 规范清单（35 篇）

> 行集由 `docs/model/` 目录实抽；每篇标题即文件名去掉编号前缀与 `.md` 后缀（编号 + 全角冒号 + 标题），本文不重复抄录。

| 文档编号 | 承接阶段 |
|---|---|
| MLT-MODEL-01 | MODEL-P0 |
| MLT-MODEL-02 | MODEL-P3 |
| MLT-MODEL-03 | MODEL-P4 |
| MLT-MODEL-04 | MODEL-P5 |
| MLT-MODEL-05 | MODEL-P6 |
| MLT-MODEL-06 | MODEL-P6 |
| MLT-MODEL-07 | MODEL-P5 |
| MLT-MODEL-08 | MODEL-P7 |
| MLT-MODEL-IMPL-01 | MODEL-P1 |
| MLT-MODEL-IMPL-02 | MODEL-P1 |
| MLT-MODEL-IMPL-03 | MODEL-P3 |
| MLT-MODEL-IMPL-04 | MODEL-P3 |
| MLT-MODEL-IMPL-05 | MODEL-P4 |
| MLT-MODEL-IMPL-06 | MODEL-P4 |
| MLT-MODEL-IMPL-07 | MODEL-P4 |
| MLT-MODEL-IMPL-08 | MODEL-P4 |
| MLT-MODEL-POC-01 | MODEL-P2 |
| MLT-MODEL-POC-02 | MODEL-P2 |
| MLT-MODEL-POC-03 | MODEL-P2 |
| MLT-MODEL-POC-04 | MODEL-P2 |
| MLT-MODEL-POC-05 | MODEL-P2 |
| MLT-MODEL-POC-06 | MODEL-P2 |
| MLT-MODEL-POC-07 | MODEL-P2 |
| MLT-MODEL-POC-08 | MODEL-P2 |
| MLT-MODEL-POC-09 | MODEL-P2 |
| MLT-MODEL-POC-10 | MODEL-P2 |
| MLT-MODEL-POC-11 | MODEL-P2 |
| MLT-MODEL-POC-12 | MODEL-P2 |
| MLT-MODEL-POC-13 | MODEL-P6 |
| MLT-MODEL-POC-14 | MODEL-P6 |
| MLT-MODEL-POC-15 | MODEL-P6 |
| MLT-MODEL-POC-16 | MODEL-P7 |
| MLT-MODEL-POC-17 | MODEL-P7 |
| MLT-MODEL-POC-18 | MODEL-P2 |
| MLT-MODEL-POC-19 | MODEL-P7 |

### 11.4 `MLT-MODEL-POC-01` §3 PoC 总体分组（PoC-01~10，10 行）

> 归并动作统一为：MODEL 侧探针改前缀 `MPOC-nn`（D5），平台报告集不动；下表「平台同名报告」仅作编号对照，两者语义不同。

| 编号 | PoC 名称 | 优先级 | 平台同名报告（语义不同） |
|---|---|---|---|
| POC-01 | 统一模型内核 | P0 | `poc01-domain-core.md` |
| POC-02 | UML Adapter | P0 | `poc02-model-schema.md` |
| POC-03 | BPMN Adapter | P0 | `poc03-repository-traceability.md` |
| POC-04 | C4 Adapter | P0 | `poc04-generation-spike.md` |
| POC-05 | 跨模型映射 | P0 | `poc05-agent-mcp-spike.md` |
| POC-06 | 跨模型一致性 | P0 | `poc06-workspace-exec-spike.md` |
| POC-07 | Lean 4 后端 | P0 | `poc07-z3-spike.md` |
| POC-08 | SMT/TLA+ 后端 | P1 | `poc08-alloy-spike.md` |
| POC-09 | Agent/MCP 集成 | P1 | `poc09-tlaplus-spike.md` |
| POC-10 | 综合 Golden Project | P0 | `poc10-lean4-spike.md` |

## 12. 冲突台账与拍板结论

### 12.1 冲突台账（MC-01~MC-18）

| 编号 | 冲突双方原文位置 | 裁决方向[MC-01~04 经 ADR-029 确认，余为建议] | 落地位置 | 关闭时点 |
|---|---|---|---|---|
| MC-01 | `MLT-MODEL-01` §7.1（验证层次 V0~V4）vs MLT-FV-001 §6（验证等级 V0~V4）——**同名异义** | MODEL 侧改用 `MDL-L0~L4` 或映射到 `MLT-07-01` 六类；禁与 FV 的 V0~V4 同名，防污染 FV 已 VERIFIED 证据 | ADR-029 | MODEL-P0（**G1**） |
| MC-02 | 五套 PoC 编号空间与优先级冲突[注1] | MODEL 侧探针改前缀 `MPOC-nn`；平台报告集不动（xref 报告集 ↔ `POC-RESULTS.md` 双向相等）；优先级以 `MLT-MODEL-POC-19` §3.1 为准并登记规范修订请求 | ADR-029 + MODEL-P2 命名 | MODEL-P0（**G1**） |
| MC-03 | `MLT-MODEL-POC-19` §3.2 七态 + `MLT-MODEL-POC-01` §2.4 五值 vs `state-registry.yaml` 三套 | 不新增第四/第五套；MODEL 侧状态映射到既有三套；是否新增 namespace 交 D6 | ADR-029 + `state-registry.yaml`（若 D6 选是） | MODEL-P0（**G1**） |
| MC-04 | 主计划 §15.1/§15.3（L3 属演进期，不入阶段 0~8；触发点为阶段 8 VERIFIED 之后）vs `docs/model` 按首期交付编排；依据 `MLT-01-03-D14` | **最高优先**：MODEL-P3~P7 全部挂在 G3 之后；不改主计划 §15.3 定位，只登记为独立演进项 | 本文 §2.1 G3 + 主计划 §15.3 尾条 | MODEL-P0（**G1**） |
| MC-05 | `MLT-MODEL-03` / `MLT-MODEL-IMPL-05` 自建 Adapter 插件体系 vs `MLT-14-05` §9 + `MLT-14-05-D05`（正式入口）；`docs/model` 对其零引用 | 语言接入一律经 `MLT-14-05` §9 入口；不自建第二套插件体系 | MODEL-P4 任务卡 | MODEL-P4 |
| MC-06 | `MLT-MODEL-02` §5（元模型注册/生命周期）vs `MLT-04-02` §13「暂不要求」5 项 | 不推翻 `MLT-04-02` §13；按 MVP 边界实现，超出部分显式 `UNSUPPORTED`；是否推翻交 D3 | ADR-030 | MODEL-P1 |
| MC-07 | 四套 crate 规划互相冲突[注2] | 以现仓 23 crate + 三态表为准；已存在 crate 一律标「复用」；语言契约优先作 `modlattice-model` 的模块（D4） | MODEL-P1 落点表 + ADR-030 | MODEL-P1（**G2**） |
| MC-08 | `MLT-MODEL-IMPL-02` §4.2（允许 application → runtime、repository → 存储）vs `architecture.rs` 断言 + `deps-check.py` 禁令 | 一律以代码门禁为准；`MLT-MODEL-IMPL-02` §4.2 登记为规范修订请求 | MODEL-P1 依赖预判节 | MODEL-P1 |
| MC-09 | 形式化后端重复建设[注3] | 复用 FV 已交付资产，零新建内核/后端/证据链；A08~A13 预期由 FV 承接 | MODEL-P6 任务卡 | MODEL-P6（**G4**） |
| MC-10 | `MLT-MODEL-POC-19` §3.1 A10（TLA+）标 P0 vs 平台 `POC-RESULTS.md` POC-09「已结论（因环境 No-Go / BLOCKED）」、`tla2tools.jar` 不可得、无性能数据 | A10 预期判定 BLOCKED；不得以 UNKNOWN 冒充能力；不承诺 TLA+ 接入时点 | MODEL-P6 MDP6-04 | MODEL-P6 |
| MC-11 | `MLT-MODEL-IMPL-01` §13 规划 IMPL-02~20 共 19 篇 vs 实际仅 IMPL-01~08（缺 12 篇） | 只登记为规范缺口，不补写；缺口清单逐行给承接阶段 | MODEL-P1 MDP1-04 + §11.2 | MODEL-P1 |
| MC-12 | `MLT-MODEL-POC-01` §19 只规划 12 篇且 POC-12 标题错标 vs 实际 19 篇 | 登记为规范修订请求；本文以目录实抽为准 | §11.3 | MODEL-P1 |
| MC-13 | 预算模型三套：`MLT-MODEL-POC-18` §8.1（12 字段）+ §8.2（6 档）/ MLT-FV-012 §12.2（11 字段）/ 现仓 `ResourceBudget` + `EngineBudget` | 平台实现以现仓 `ResourceBudget` + `EngineBudget` 为准；MODEL 侧预算映射到该口径，多维字段走扩展而非新建模型 | MODEL-P2 MDP2-05 + MODEL-P7 MDP7-04 | MODEL-P2 |
| MC-14 | 缓存键三套：`modlattice-formal` 的 `CacheKey`（五元组 + 三项其他依赖）/ `MLT-MODEL-POC-17` §8.4（八项）/ `MLT-MODEL-POC-07` §12.2（五项） | 缓存键以 MLT-FV-010 §13.2 与现仓实现为准；MODEL 侧一致性缓存键单独命名，不得与证明缓存键混用 | MODEL-P7 MDP7-03 | MODEL-P7 |
| MC-15 | 规模上限缺口：各 IMPL / POC 性能规模止于 10,000 vs `MLT-MODEL-POC-18` §4.1 的 S3/S4 | S0~S2 为 PoC 规模；S3/S4 留「待 MODEL-P2 基线回填」占位，无实测不得承诺 | MODEL-P2 MDP2-04 | MODEL-P2 |
| MC-16 | `MLT-MODEL-02` §13 核心接口示例含 `async fn` vs ADR-016 全同步端口 + `deps-check.py` 禁 `tokio` / `futures` | 一律同步；异步示例登记为规范修订请求 | MODEL-P3 | MODEL-P3 |
| MC-17 | 验收结论词表：`MLT-MODEL-POC-19` §15.3 五值 vs `state-registry.yaml` 的 `gate_decision` 六值 | 综合结论与门禁判定分离；门禁判定一律用 MLT-FV-014 §7.3；是否新增 namespace 交 D6 | MODEL-P7 MDP7-07 | MODEL-P7 |
| MC-18 | 序列化/摘要与存储口径：`MLT-MODEL-IMPL-02` §8.1（各自独立序列化）vs ADR-017 单一 canonical + `ContentDigest`、ADR-014 SQLite-only | 一律走 kernel canonical + `ContentDigest`；存储 SQLite-only；独立序列化登记为规范修订请求 | MODEL-P3 MDP3-02 | MODEL-P3 |

> [注1] 来源五套：`MLT-MODEL-01` §12 / `MLT-MODEL-POC-01` §3+§5~§14 / 同文 §19（见 MC-12）/ `docs/model/` 实际 19 篇 / 平台 `poc/reports`。优先级冲突：`MLT-MODEL-POC-01` §3 标 POC-08/09 为 P1，`MLT-MODEL-POC-19` §3.1 标 A08~A13 为 P0。
>
> [注2] 来源四套：`MLT-MODEL-01` §10（17 模块，含已存在的 `modlattice-formal` / `modlattice-traceability`）/ `MLT-MODEL-IMPL-01` §6 / `MLT-MODEL-IMPL-02` §2.1~§2.2（26 crate，含已 VERIFIED 的 `application` / `mcp` / `cli`）/ 现仓 `architecture.rs` 的 23 crate。
>
> [注3] 来源：`MLT-MODEL-IMPL-01` §4.5/§4.6（后端与调度）、`MLT-MODEL-POC-12` §3.5、`MLT-MODEL-POC-19` §3.1 A08~A13；已交付侧为 `modlattice-formal`（19 Schema + 5 状态机）与 `modlattice-formal-engine`（四引擎适配 + probe / adapter / process_port）。

### 12.2 拍板结论（D1~D8）

| 编号 | 拍板项 | 拍板结论 | 关联 | 关闭时点 | 责任人 |
|---|---|---|---|---|---|
| D1 | L3 外部建模语言范围 | **登记为独立演进项**，不改主计划 §15.3 演进期定位 | MC-04 | MODEL-P0 | 项目负责人 |
| D2 | V 级命名 | MODEL 侧改用 `MDL-L0~L4` 或映射到 `MLT-07-01` 六类，禁与 FV 的 V0~V4 同名 | MC-01 | MODEL-P0 | 项目负责人 |
| D3 | 是否推翻 `MLT-04-02` §13「暂不要求」 | **否**；超出部分显式 `UNSUPPORTED` | MC-06 | MODEL-P1 | 项目负责人 |
| D4 | 语言契约落点 | 作 `modlattice-model` 的 `language` 模块（零门禁变更）；仅在落点表证明必要时才新建叶子 crate（约束明细见 ADR-030） | MC-07 | MODEL-P1 | 项目负责人 |
| D5 | MODEL 侧 PoC 前缀 | 改 `MPOC-nn`，与平台 `poc/reports` 的 `pocNN-*` 隔离 | MC-02 | MODEL-P0 | 项目负责人 |
| D6 | 是否向 `state-registry.yaml` 新增 namespace | **否**；MODEL 侧状态映射到既有三套 | MC-03 / MC-17 | MODEL-P0 | 项目负责人 |
| D7 | 是否把 `docs/model` 纳入 `xref-check.py` 扫描根 | **本次否**；列为独立门禁变更单（收益/风险见 ADR-029 第 6 条） | — | MODEL-P0 | 项目负责人 |
| D8 | 是否登记 `acceptance-manifest.json` 资产 | **否**；22 jobs / 34 assets 全必需，新登记缺 `execution_id` / `commit_id` 会判 FAILED/BLOCKED | — | MODEL-P0 | 项目负责人 |

### 12.3 G1 闭合声明

> MC-01~MC-04 经 MLT-ADR-029 确认；该 ADR 已于 2026-12-22 转 `ACCEPTED`、决策负责人已登记，故 **G1 已闭合**。§2.1「不得进入 MODEL-P1 之后」按 §2.2 依赖链门 MODEL-P1 启动（现 P1/P2 已 VERIFIED）。其余 MC 行未拍板；D3/D4 已在 P0 定、落地 MODEL-P1。

## 13. 治理与门禁落点

### 13.1 改动清单

| 改动 | 必须同 commit 的位置 | 触发条件 |
|---|---|---|
| 新增 ADR（029 起） | ADR 文件 + `docs/adr/index.md`（编号行 + 逐条记录表）+ `MLT-ARCH-015` §4.4 | MODEL-P0 MDP0-03/04 |
| 新增 crate | `Cargo.toml` members + `architecture.rs` 的 `CRATES` / `CURATED_API_CRATES` + `deps-check.py` 分组与禁令[注4] | 任何新建 crate（受 G2 约束） |
| 新增 FV Schema | `modlattice-formal/contracts/schemas/` + `fv-contract-check.py` 的 Schema 份数常量 + `registry.yaml` + 正负例 | MODEL-P6 若扩展契约 |
| 交付本文档 | 无需改 `xref-check.py`；落 `docs/plans/` 即自动进入 FV § 引用扫描面 | 本文档交付 |
| 门禁表述 | 禁以 CI 名义宣称通过；只写「本地 `check.sh` 通过 + commit_id + execution_id」 | 全文 |

> [注4] 入 curated 的 crate 另须 `lib.rs` 含 `## 职责` / `## 非职责` / `pub mod` / `pub use` 四段（`architecture.rs` 的 curated 断言）。

### 13.2 复用面红线（禁新建第二套）

摘要口径（kernel canonical + `ContentDigest`，ADR-017）｜执行状态机与错误模型两层（`MLT-ARCH-014` §8.1/§8.3 + `MLT-14-01` §9.3）｜追溯模型（`modlattice-traceability`）｜能力入口（capability registry + `runtime/src/capability/*`）｜门禁入口（`modlattice/scripts/check.sh`）｜长任务恢复（`workspace/src/journal`）｜幂等键（`capability/src/idempotency.rs`）｜求解器子进程（`EngineProcess` + `runtime/src/worker/*`）｜存储 SQLite-only（ADR-014）｜FV 契约 / 状态机 / 证据链 / 四引擎适配（`modlattice-formal` + `modlattice-formal-engine`）｜状态词（`docs/fv/registries/state-registry.yaml`）。

## 14. 可证伪验收纪律

继承 FV 轨道七道可证伪闸（详见 FV 轨道同名七闸），并追加三条 MODEL 专用闸：

1. **身份稳定性闸**：模型身份不依赖文件名、元素身份不依赖显示名称；改文件名/显示名后身份不变，否则判红。
2. **零静默丢弃闸**：解析、投影、映射、形式化映射任一环节的未知元素必须进诊断并可追溯，丢弃即判红。
3. **零第二套闸**：§13.2 复用面任一项出现第二套实现即判红；新建 crate 必须先有 MODEL-P1 落点表（G2）。

**性能与规模禁令**：无实测不得宣称生产级规模 / 并发 / 吞吐（`MLT-MODEL-POC-18` §13.4、`MLT-MODEL-POC-19` §13.4）；绝对阈值留「待 MODEL-P2 基线回填」占位。

## 15. 里程碑与硬闸

| 里程碑 | 名称 | 对应阶段 | 依赖 | 硬闸 |
|---|---|---|---|---|
| MDM1 | 治理接入完成 | MODEL-P0 | 无 | G1 开闸 |
| MDM2 | 落点判死 | MODEL-P1 | MDM1 | G2 开闸 |
| MDM3 | 成本基线成立 | MODEL-P2 | MDM1 | — |
| MDM4 | 模型内核可用 | MODEL-P3 | MDM2 + MDM3 | **G3** |
| MDM5 | 三语言接入 | MODEL-P4 | MDM4 | — |
| MDM6 | 映射与一致性可用 | MODEL-P5 | MDM5 | — |
| MDM7 | FSIR 接通 FV | MODEL-P6 | MDM6 | **G4** |
| MDM8 | 综合验收冻结 | MODEL-P7 | MDM7 | — |

**可裁剪声明**：MODEL-P0~P2 为可立即执行的最小闭环，裁剪任一项都会使 G1/G2/G3 失去判据；MODEL-P3~P7 在 G3 未开闸前**整体不可启动**，不得以「先做一点」名义提前排期。

## 16. 使用说明

1. 按 §2.2 依赖顺序推进；MODEL-P1 与 MODEL-P2 可并行。
2. 每阶段开工前先读该阶段「对应规范」块列出的章节，再读 §12 相关 MC 行的裁决方向。
3. 任务卡状态只用 §1.3 第一套七态；交付即更新状态并落证据到 `modlattice/docs/implementation/MDP{n}-evidence.md`。
4. 每次改动后实跑 `python3 poc/scripts/xref-check.py`（必须退出 0）与 `bash modlattice/scripts/check.sh`（本地，禁以 CI 名义宣称）。
5. 本文断言与代码/规范冲突时以代码门禁断言与规范为准，并回到 §12 追加冲突行（只追加不回写）。
6. 本文为 Working 文档，不冻结；冻结走 `MLT-MODEL-POC-19` §16 的两级冻结流程。
7. 风险按 §17 `MDL-R-*` 逐条跟踪；新增风险只追加新编号，不复用旧号。

## 17. 风险与缓解

| 编号 | 风险 | 缓解 | 承接 |
|---|---|---|---|
| MDL-R-01 | 本文落 `docs/plans/` 即进入 FV § 引用扫描面，写错一条即令 `xref-check.py` 变红 | 只写二/三级 § 号；落笔前取目标章节集；定稿实跑 + B9 变异自检 | 附录 B B2 / B9 |
| MDL-R-02 | 越过 L3 闸直接排工程阶段 | G3 写进 §2.1 与 §15；MODEL-P3~P7 准入 = 阶段 8 VERIFIED | §2.1 G3 |
| MDL-R-03 | 重复建设形式化能力 | §13.2 复用面红线 + MC-09；A08~A13 预期由 FV 承接 | MODEL-P6 |
| MDL-R-04 | 新建 crate 触发架构双锁全红 | G2 先出落点表再建 crate；任务卡判据含四处同 commit | MODEL-P1 / MODEL-P3 |
| MDL-R-05 | 新增 ADR 触发编号集合相等失败 | 三处同 commit 清单写入 §13.1 与 MDP0-03 / MDP0-04 判据 | MODEL-P0 |
| MDL-R-06 | PoC 报告假绿（非 `pocNN` 前缀被 xref 静默跳过） | MDP2-07 显式登记未覆盖并补自检脚本；禁以门禁绿代替探针验收 | MODEL-P2 |
| MDL-R-07 | 占位实现 + 自证式 e2e 使门禁全绿 | §14 继承 FV 七道闸 + MODEL 三条追加闸；判据必须可证伪 | §14 |
| MDL-R-08 | 无实测即承诺规模 / 并发 / 吞吐 | 引用 `MLT-MODEL-POC-18` §13.4 与 `MLT-MODEL-POC-19` §13.4 禁令；绝对阈值留占位 | MODEL-P2 / MODEL-P7 |
| MDL-R-09 | 越权补定义 12 份缺失规范 | 只登记为规范缺口走修订流程；正文零规范抄录 | MODEL-P1 MDP1-04 |
| MDL-R-10 | 文档膨胀超预算 | §1.5 硬上限；超限外移 `MDP{n}-evidence.md`；矩阵只留指针列 | §1.5 / 附录 B B8 |
| MDL-R-11 | 并发编辑导致断言漂移 | 正文不写死行号；必须处标「需实跑核验」；头部绑定基线 commit | §1.6 |
| MDL-R-12 | FV § 引用的编号被反引号包裹时门禁静默不校验 | §1.5 第 6 条禁反引号包裹；B9 实证门禁可红 | §1.5 / 附录 B B9 |

## 附录 A 变更记录

| 编号 | 日期 | 变更 | 依据 |
|---|---|---|---|
| CH-MODEL-001 | 2026-12-21 | 首版：绑定事实基线 commit `c4787f0`，建立 MODEL-P0~P7 八阶段、四道硬闸、MC-01~MC-18 冲突台账、D1~D8 待拍板项与四张追踪矩阵 | `docs/model/` 35 篇 MLT-MODEL；主计划 §15；`MLT-PLAN-FV-001` |
| CH-MODEL-002 | 2026-12-22 | MODEL-P0 治理接入与 D1~D8 拍板落地（责任人待补），G1 条件闭合；逐卡判据实测见 MDP0-evidence.md | §3 / §12 / 附录 B |
| CH-MODEL-003 | 2026-12-22 | MODEL-P1 落点判定与覆盖矩阵产出，G2 解除；逐卡判据见 MDP1-evidence.md | §4 / §12 / 附录 B |
| CH-MODEL-004 | 2026-12-22 | MODEL-P2 探针与 S0~S2 成本基线交付，编号归并 MPOC-nn；判据见 MDP2-evidence.md | §5 / §12 / 附录 B |
| CH-MODEL-005 | 2026-12-22 | MODEL-P3 G3 准入核验：取证→BLOCKED；MDP3-06 IN_PROGRESS（01~05 未启）；见 MDP3-evidence.md | §6 / 附录 B |
| CH-MODEL-006 | 2026-12-22 | MODEL-P0 收口：D1~D8 责任人补签、MDP0-07→VERIFIED、ADR-029/030 转 ACCEPTED（四处同 commit）、G1 已闭合 | §3 / §12 / 附录 A |
| CH-MODEL-007 | 2026-12-23 | MDP3-01~05、MDP4-01~07 VERIFIED；三语言 Adapter 内置 modlattice-model + capability 入口；G3 仍 BLOCKED（用户裁决）；见 MDP4-evidence.md | §6 / §7 |
| CH-MODEL-008 | 2026-12-23 | MODEL-P6 准入与交付：G4/`MC-09` 终局落点裁决记录落 `MDP6-evidence.md` §1（可 ls：`modlattice-model/src/formal_semantic/` + `modlattice-runtime/src/capability/formal_fsir.rs`）；FSIR 类型落 model、映射入口落 runtime capability 产 obligations[] 喂既有 `model.verify.formal`（零新建内核/后端/证据链、零改 formal/formal-engine/Cargo.toml/deps-check.py、零扩 FV Schema 19 份不变）；A07~A12 逐卡判据见 `MDP6-evidence.md`；A10 TLA+ 维持 `BLOCKED`（`MC-10`，POC-09 结论不变）；本机 `check.sh` 退出 0 | §9 / §12.1（MC-09/MC-10）/ 附录 A |
| CH-MODEL-009 | 2026-12-23 | MODEL-P7 证据链、增量失效与综合验收冻结交付（MDP7-01~07）：model 侧新增纯类型/纯函数 `formal_semantic/{evidence,incremental,consistency_cache}.rs`（复现等级 R0~R4 两完整性分离、失效规则 uncertain→显式标注、`ConsistencyCacheKey` 单独命名 MC-14）；runtime 新增唯一入口 `capability/incremental.rs`（`incremental_catalogue()` 恰 1 行 `model.incremental.analyze`，复用 `traceability::ImpactAnalyzer` 有界 BFS + `TraceRepository::invalidate_relationship`，零第二套图算法/引擎路径，assembly 注册）；MDP7-04/05/06/07 纯验收/文档复用既有 VERIFIED 资产（SqliteEvidenceLedger/EngineGate/MCP 审计链），零新建 crate/零改 formal/formal-engine/Cargo.toml/deps-check.py；A13~A17 逐卡判据 + A01~A17 定态表 + 两级冻结清单见 `MDP7-evidence.md`；A08/A09/A15/A16/A17 环境门控诚实 `NOT_EXECUTED`、A10 维持 `BLOCKED`（`MC-10`）；architecture 追加三断言（词表 disjoint + 增量入口快照零二路径 + 一致性键单独命名，计数 39→42）；本机 `check.sh` 退出 0 | §10 / §12.1 / 附录 A |

## 附录 B 文档自检清单

| 编号 | 检查项 | 判据 |
|---|---|---|
| B1 | 引用悬空 | 除下注声明的待交付物与规范缺口外，`MLT-MODEL-*`/`MLT-FV-*`/`MLT-ADR-*` 引用文件必须存在；§ 号 ∈ 目标文档 `^#{2,3}` 章节集 |
| B2 | FV § 引用可解析 | `python3 poc/scripts/xref-check.py` 退出 0 |
| B3 | 矩阵行集一致 | §11.1 = 17 行、§11.2 = 19 行、§11.3 = 35 行、§11.4 = 10 行；缺行或多行即红 |
| B4 | 编号 defined == used | `MDP*` / `MC-*` / `MDL-R-*` / `MDM*` / `CH-MODEL-*` 定义集与引用集相等 |
| B5 | 任务卡六列齐全 | 每张任务卡六列无空格；状态取值 ∈ §1.3 第一套七态 |
| B6 | 八标签齐全 | 每阶段八标签齐全且顺序不变 |
| B7 | 无裸编号 | 全文无裸 `R-` / `AC-` / `C-` 编号 |
| B8 | 预算 | `wc -l` ≤ 700；`wc -c` ≤ 55 KB；每表 ≤ 8 列；单单元格 ≤ 120 字 |
| B9 | 变异自检 | 故意把一条 FV § 引用改成不存在的章节或文档 → `xref-check.py` **必须变红**；测完恢复并校验 sha256 一致。四级 § 号属门禁正则不可解析形态，靠 §1.5 纪律与 B1 自检拦截，不作变异用例 |
| B10 | 无自造词 | 全文无自造状态词、错误码、V 级标签（本文自建编号空间 `MDP*`/`MC-*`/`MDL-R-*`/`MDM*`/`CH-MODEL-*`/`MPOC-*`/`MDL-L*` 除外） |

> B1 例外（MODEL-P0 建档后余 12 项）：`MLT-MODEL-IMPL-09`~`MLT-MODEL-IMPL-20` 为 §11.2 已登记规范缺口（实际仅 IMPL-01~08）；`MLT-ADR-029` / `MLT-ADR-030` 已建档出集。
