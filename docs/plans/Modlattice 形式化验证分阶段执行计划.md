# Modlattice 形式化验证分阶段执行计划

> 工作执行计划文档（非冻结规范）。本文件用于编排 Modlattice 形式化验证（MLT-FV）轨道的实施顺序、任务分解与验收锚点。FV 语义以 `docs/fv/` 下的 MLT-FV 规范为准，产品主链语义以 `docs/specs/` 下的 MLT / MLT-ARCH / MLT-IMPL 规范为准；本计划不新增、不改写、不重新解释任何 FV 定义，冲突时以规范为准；定义缺口回到规范修订流程。

| 项 | 值 |
|---|---|
| 文档编号 | MLT-PLAN-FV-001 |
| 版本 | 1.0.0 |
| 状态 | Working（非冻结规范） |
| 上游依据 | 见 §9.3 全表（25 份 MLT-FV 文档）+ §1.2 |
| 并列文档 | 《Modlattice 分阶段实现计划》（产品主链轨道） |
| 事实基线 commit | `f3a05f6`（本文"现状"断言均绑定该 commit，逐条复验见 CH-FV-002） |

## 1. 概述与使用方式

### 1.1 定位与覆盖范围

本计划覆盖 FV 轨道 **全链路**（六阶段名见 §2）。验证等级 V0~V4 的定义以 `MLT-FV-001` §6 为准；轨道终局是从已核实的「V0 底座存在但未接线」推进到 V1/V2 有真实引擎证据，V3 是否可达由 FV-P1 探针结论显式声明。覆盖对象：`docs/fv/` 25 份规范（28,720 行）承诺的工程落地路径；不覆盖产品主链阶段编排（见并列文档）与工作台 UI。

### 1.2 与 FV 规范及主计划的关系

| 关系 | 口径 |
|---|---|
| FV 规范（`docs/fv/`） | **定义权威**。状态、结果语义、契约字段、门禁判定的取值一律指向规范条款，本计划只给指针。 |
| 产品主链计划 | **产品主链**。FV 轨道不得改动 MVP 范围；两条暂缓条款见 §10 C6。 |
| 本计划 | **FV 轨道编排**。只管顺序、任务、交付物、验收映射，不定义新领域语义。 |
| 权威序 | 规范正文 > 本计划 > 各阶段执行记录。三层不得反向覆盖。 |

### 1.3 状态词表（三套划域，禁止互相替代）

| 用途 | 词表 | 权威源 |
|---|---|---|
| 阶段 / 任务跟踪 | NOT_STARTED / IN_DESIGN / IN_PROGRESS / IMPLEMENTED / TESTED / VERIFIED / BLOCKED | `MLT-IMPL-01` §9.2（沿用并列文档 §1.3，含两条铁律：IMPLEMENTED ≠ TESTED ≠ VERIFIED；不得以文件已创建等同功能完成） |
| 契约审计结论 | 六态 | `MLT-FV-ARCH-002` §13.2 |
| 门禁判定 | PASS / CONDITIONAL_PASS / FAIL / BLOCKED / NOT_EVALUATED / WAIVED | `MLT-FV-014` §7.3 |

FV 业务对象态一律带对象前缀书写（如 `Attempt=FAILED`），避免与上表任务状态同词异义；两套词表的关系由 §10 C1/C2 裁决。本文档自身状态用 `Working`，与 FV 规范的 `Draft / Frozen` 词汇刻意区分。

### 1.4 编号与命名约定

| 前缀 | 含义 | 分配规则 |
|---|---|---|
| `FVP{n}-nn` | 本计划任务卡 | 阶段内连续，只增不复用 |
| `FV-R-nn` | FV 轨道风险项 | 写入 `docs/adr/RISK-LEDGER.md` 新增「FV 承接登记」节 |
| `CH-FV-nnn` | 本文档变更记录 | 附录 A，追加不回写 |
| `FVM{n}` | FV 里程碑 | §13 固定六个 |
| `MLT-ADR-02n` | FV 主记录 ADR | 从 025 起取号（021/022 在 `modlattice/docs/adr/`、023/024 在根 `docs/adr/`，两处均已占用） |

**避让清单**（已占用，只引用不自增）：`REV-001~016`、`AC-001~022`（REVIEW-001）／`AC-001~030`（CORE-002）、`GAP` 11 项、`AUD-001~012`、`ART-001~013`、`C-001~024`、`ADR-FV-001~110`、`FV-IMPL-ADR-*`、`CORE-REVIEW-ADR-*`、`MLT-ADR-*`、`CAP-*`、`CONS-*`、`GP-*`、并列文档 `R-1~R-16`、`xref-check.py:442` 的 `R-001~R-010 + R-1~R-11` 期望集。

### 1.5 本文档的编辑纪律

1. 总长 ≤ 700 行 / ≤ 55 KB；单表格单元格 ≤ 120 字，超限一律外移至 `modlattice/docs/implementation/FVP{n}-evidence.md` 并留路径，**不得压缩判据**。
2. **零规范抄录**：枚举、字段表、状态集合一律写成指针句（形如「取值以 `MLT-FV-005` §8.1『限制』为准」），计划正文不得重述定义。
3. 每表 ≤ 8 列；表格是主要内容形态，禁止"背景/意义"散文段。
4. 状态词只用 §1.3 三套且划域，禁第四套。
5. 不新增编号空间：只允许 §1.4 五类。
6. 每阶段小节必含以下八个固定标签且顺序不变：`对应规范 → 目标 → 任务卡表 → 前置规范满足性核查 → 不做清单（指针式）→ Exit Criteria → 回滚点 → 证据文档路径`；阶段特有补充段只允许插在任务卡表与 Exit Criteria 之间并以粗体标签起头，不得新增编号空间。
7. 全文禁止以 CI 名义宣称通过：本仓库 `git remote -v` 为空、`.github/workflows/ci.yml` 从未激活，只允许写"本地 `check.sh` 通过 + commit_id + execution_id"。

## 2. 路线图总览

| 阶段 | 名称 | 主要规范来源 | 核心成果 | 出口判据（摘要） | 前置 |
|---|---|---|---|---|---|
| FV-P0 | 规范闭合与治理接入 | REVIEW-001 §12/§14/§16、CORE-REVIEW-002 §2/§14、ARCH-001 §11 | 25 份规范入库 + 三注册表 + ADR-025/026 + xref 纳入 FV | AC-001~022 逐条有判定；`grep MLT-FV docs/specs` 非空 | 无 |
| FV-P1 | 验证引擎可行性探针 | FV-005 §7.3/§8/§18、并列文档 §15.3 | poc07~poc10 四份带实测性能的报告 | 四份报告全部"已结论"且附 commit | FV-P0 立项依据 |
| FV-P2 | 机器契约资产化 | CORE-IMPL-001 §2.1/§4/§6/§7/§13、CORE-REVIEW-002 §4 | `modlattice-formal` crate 与 contracts 全集入库 | 全部 P0 契约 `$ref` 闭包可解析；check.sh 全绿 | FV-P0 的 C1~C5 闭合 |
| FV-P3 | 契约执行器、一致性测试与工程准入审计 | CORE-IMPL-001 §6~§11/§13.1/§16、CORE-002 §3/§14、ARCH-002 §11.2/§13.1/§14 | 五个纯函数执行器 + 首个工作区基准 + ART 审计报告 | ARCH-002 §13.1 十二条准入达 PASSED；选型冻结于 ADR-027 | FV-P2 |
| FV-P4 | 平台接线与首个真引擎（Z3） | FV-001 §4.2/§6.1~§6.2/§9.4、FV-005 §4/§6/§10/§11、ARCH-014 §8 | 两个 REST handler 走真实实现 + Z3 子进程端到端证据链 | V0/V1 属性产出带外部副作用的证据；七步门禁全绿 | FV-P3 PASSED + FV-P1 Z3=Go |
| FV-P5 | 多引擎、增量与治理度量 | FV-005 §12、FV-010 §7/§9.5/§13、FV-011 §14/§16、FV-012 §10.2/§12.2、FV-014 §7 | 三适配器 + 依赖图扩展 + 五元组缓存 + 四维指标 + VerificationGate | §9.3 每份规范 VERIFIED 或 DEFERRED(带理由)；进入冻结候选 | FV-P4 |

## 3. FV-P0 规范闭合与治理接入

**对应规范**（只给指针，取值一律以规范正文为准）：`MLT-FV-REVIEW-001` §12（REV-001~015，L554）、§13.1、§14（AC-001~022）、§15、§16；`MLT-FV-CORE-REVIEW-002` §2（11 项差距）、§14；`MLT-FV-ARCH-001` §11（AUD-001~012，L871）、§14（Phase 0 = 前置契约审计，L983）。

**目标**：把 FV 从"git untracked 的文档孤岛"变为受既有治理链约束的规范资产，并在写第一行契约代码前闭合全部权威口径冲突。本阶段 **docs-only，零代码**。

| 编号 | 任务 | 交付物（可 ls / grep 验证） | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP0-01 | FV 规范入库与编号纳入 | `docs/fv/` 25 份 tracked | `git ls-files docs/fv \| wc -l` = 25；`git status --porcelain docs/fv` 为空 | NOT_STARTED |
| FVP0-02 | 状态注册表 | `docs/fv/registries/state-registry.yaml` | 闭合 REV-002：每份规范声明的状态集合逐条登记且归属唯一 owner；缺 owner 即红 | NOT_STARTED |
| FVP0-03 | 接口注册表 | `docs/fv/registries/interface-registry.yaml` | 闭合 REV-013：跨规范接口同名不同签名被列出并指派归属 | NOT_STARTED |
| FVP0-04 | 假设与公理注册表 | `docs/fv/registries/assumption-registry.yaml` | 闭合 REV-014：每类假设有登记入口且与 FV-009 §10 条款互指 | NOT_STARTED |
| FVP0-05 | 冲突台账闭合 | 本文 §10 C1~C14 | 每行「裁决方向 + 落地位置」非空；14 行全有阶段归属 | NOT_STARTED |
| FVP0-06 | REV 处置矩阵 | 本文 §9.1（16 行） | 每行有处置类型且映射到 REVIEW-001 §14 某条 AC；无空单元格 | NOT_STARTED |
| FVP0-07 | FV 与平台权威口径 ADR | `docs/adr/MLT-ADR-025-fv-authority-alignment.md` | 含 xref 要求的 9 节；`docs/adr/index.md` 行 + ARCH-015 §4.4 编号目录同 commit 写入 | NOT_STARTED |
| FVP0-08 | FV 工程落点 ADR | `docs/adr/MLT-ADR-026-fv-engineering-placement.md` | 记录 §10 C4 的「逻辑模块划分」读法并显式覆盖 FV-IMPL-ADR-001；三处同 commit | NOT_STARTED |
| FVP0-09 | xref 门禁纳入 FV | `poc/scripts/xref-check.py` 改动 + 其 unittest | 扫描根由单一 `docs/specs/17-ARCH-架构细化` 扩为含 `docs/fv` 的列表；新增 FV 编号唯一性 + `ADR-FV-*` 无重号 + FV §引用可解析；**故意写坏一条 FV § 引用必须让脚本变红** | NOT_STARTED |
| FVP0-10 | BASE 治理登记 | BASE-01 §3.1 新增 MLT-FV 系列行；BASE-06 新增声明 | BASE-01 §3.1 系列清单含 FV 行；BASE-06 明确 FV 不在 Baseline 1.0 冻结范围、走独立冻结候选流程 | NOT_STARTED |
| FVP0-11 | 两条暂缓条款回指 | MLT-04-01:370、MLT-05-03:506 各加一行 + 版本递增 + 变更记录（形制照 MLT-IMPL-01 §14 CH-001） | 回指句写明"已由 MLT-FV 独立轨道承接，MVP 范围不变"；同一 commit 更新 `modlattice/crates/modlattice-requirement/src/condition.rs:15-17` 注释条款号 | NOT_STARTED |
| FVP0-12 | AC 判定表 | `modlattice/docs/implementation/FVP0-evidence.md` | AC-001~022 逐条有判定，取值限于 PASSED / NOT_APPLICABLE(带依据) / DEFERRED(带承接阶段)，不允许空 | NOT_STARTED |

**前置规范满足性核查**：REVIEW-001 §12/§14/§16、CORE-REVIEW-002 §2/§14、ARCH-001 §11/§14 均已 grep 核实存在（撞号核实见 C9）。

**不做清单**：不重写 FV-001~014 正文（REVIEW-001 §13.1）；不新增 MLT-FV 编号（§16）；不冻结实现语言/DB/中间件（CORE-IMPL-001 §15 FV-IMPL-ADR-008）；REV-015 登记为长期项而非关闭项——CORE-IMPL-001 §2.2:55 已将其列入暂不实现。

**Exit Criteria**：无未处置 P0；ARCH-001 §11 AUD-001~012 逐条有结论（允许 BLOCKED，不得空缺）；FV 编号空间归并完成（§9.4）；改动前后各跑一次 `python3 poc/scripts/xref-check.py` 与 `bash modlattice/scripts/check.sh`，两份日志落 `modlattice/docs/implementation/_raw/`。

**回滚点**：1~2 个 commit，`git revert` 即净退；无任何代码依赖方。

**证据文档路径**：`modlattice/docs/implementation/FVP0-evidence.md`（原始日志在 `_raw/`，经 `python3 modlattice/scripts/evidence.py --f FVP0` 生成）。

## 4. FV-P1 验证引擎可行性探针

**对应规范**：`MLT-FV-005` §7.3、§8.1~§8.4（四引擎集成方式与限制）、§9.1/§9.3、§18（AC 优先级标注即探针排序依据）；并列文档 §15.3 尾条「每项语言接入前应补充 ADR 与 PoC（复用阶段 0 机制）」。

**目标**：以一次性 throwaway PoC 取得四个引擎的真实运行成本与失效模式数据，为 FV-P4/P5 的预算、降级路线和 T 级上限提供证据，**不构成引擎正式接入、不绑选型**。

**立项制度依据**：`MLT-FV-CORE-IMPL-001` §15 FV-IMPL-ADR-009 规定"核心契约通过验收后再进入下一阶段架构设计"——探针属阶段 0 机制而非下一阶段架构设计，故不与 §2.2 暂不实现清单冲突。探针排序一律取自 FV-005 §18 的 AC 优先级标注，不做主观裁决。

| 编号 | 任务 | 交付物 | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP1-01 | Z3 探针（P0） | `poc/poc07-z3-spike/` + `poc/reports/poc07-z3-spike.md` | SMT-LIB2 输出经真实 z3 子进程执行；记录 exit_code / stdout 原文 / z3 版本；结论落 §7.3 四值之一 | NOT_STARTED |
| FVP1-02 | Alloy 探针（P1） | `poc/poc08-alloy-spike/` + `poc/reports/poc08-alloy-spike.md` | scope 写入证据；越界行为实测；结论注明 BOUNDED_PASS 语义损失 | NOT_STARTED |
| FVP1-03 | TLA+/TLC 探针（P1） | `poc/poc09-tlaplus-spike/` + `poc/reports/poc09-tlaplus-spike.md` | 反例轨迹可解析可重放；区分有限检查完成与无限性质证明；实测 `MLT-FV-008` 状态空间预算要素（待取证项） | NOT_STARTED |
| FVP1-04 | Lean 4 探针（P1） | `poc/poc10-lean4-spike/` + `poc/reports/poc10-lean4-spike.md` | 解析 `#print axioms` 并断言不含 `sorryAx` 与未登记公理 | NOT_STARTED |
| FVP1-05 | 门禁解锁 | `poc/scripts/xref-check.py:410` 改动 + `poc/scripts/tests/test_xref_check.py` 新用例 | 期望值由 `POC-RESULTS.md` 的 `\| POC-0n ` 行集合动态派生；**含一条变异用例**（故意增/删一份报告 → 脚本必须变红）；同 commit | NOT_STARTED |
| FVP1-06 | 结果登记 | `poc/POC-RESULTS.md` 追加 POC-07~10 四行 | 三态纪律 + 报告路径 + commit 齐全；缺路径与 commit 严禁置为"已结论" | NOT_STARTED |
| FVP1-07 | 预算校准与降级路线 | 四份报告 §结论 + `FVP1-evidence.md` 汇总 | 以 FV-005:603-604 默认 `timeout_seconds: 120` / `memory_limit_mb: 2048` 为起步预算给出过松/过紧判定；降级路线见本节 Exit | NOT_STARTED |

**每个探针的量化判据**：转换成功率、引擎畸形输出鲁棒性、超时/取消能否被强制、P50/P95 延迟与峰值 RSS、反例工件可解析与可重放。报告沿用 POC-01~03 七要素形制且**必含实测性能证据**；结论格直接决定 `MLT-FV-009` §5.1 的 T 级上限。

**前置规范满足性核查**：`poc/Cargo.toml` 现有 11 个成员（实测）证明独立 workspace 形制可用；`poc/reports` 现有 6 份报告与 `:410` 硬编码期望一致（实测），故 FVP1-05 是本阶段唯一必须改脚本处。

**不做清单**：不建产品 crate、不引入任何求解器 crate 依赖、不做正式适配器、不把探针结论当作选型（选型冻结在 FV-P3）。

**Exit Criteria**：四份报告全部"已结论"（No-Go 也算结论）且附 commit；xref-check 解锁后全绿。降级路线固定：Z3 唯一 P0、**不允许 No-Go 后跳过**，降级 = 收窄支持域并显式 `UNSUPPORTED`；Alloy 降为小边界实例检查 + FALLBACK 到 Z3 有界展开；TLA+ 超限一律 `BOUNDED_PASS` + 边界元数据（`CORE-002` §5.4）；Lean4 允许整体 No-Go，但须显式声明本轨道不支持 `MLT-FV-001` §6.6 的 V3 等级（禁止用 UNKNOWN 冒充能力）。

**回滚点**：poc 成员与报告整块摘除，主链零影响（poc 为独立 workspace）。

**证据文档路径**：`poc/reports/poc07~poc10.md`、`poc/POC-RESULTS.md`、`modlattice/docs/implementation/FVP1-evidence.md`。

## 5. FV-P2 机器契约资产化

**对应规范**：`MLT-FV-CORE-IMPL-001` §2.1、§4（目录树实测 19 Schema + 5 状态机 + 5 规则 + 1 registry，取作**逻辑清单**）、§6、§7、§13；`MLT-FV-CORE-IMPL-002~005` 各 Schema 小节；`MLT-FV-CORE-REVIEW-002` §4.2~§4.4、§9.1/§9.2。

**目标**：把 FV 契约从自然语言条款变为可被机器校验、可被门禁拒绝的资产，且 **只增不改**——不触碰任何既有生产文件（除 workspace `members` 与 `deps-check.py` 登记）。

**交付物落点（已定，勿再讨论）**：新 crate `modlattice/crates/modlattice-formal/`，契约资产落其下 `contracts/`（与 crate 同生命周期，可 `include_str!`）。依据 = `CORE-IMPL-001:237`「逻辑模块划分，不要求每个目录独立构建为软件包」+ `ARCH-001` §10.1 模块化单体；此结论写进 `MLT-ADR-026`：跨语言中立由 JSON Schema / YAML 格式本身保证，而非由独立目录保证。

| 编号 | 任务 | 交付物 | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP2-01 | crate 骨架与治理登记 | `crates/modlattice-formal/{Cargo.toml,src/lib.rs}` + `Cargo.toml` members + `deps-check.py` 同步 | 三处同 commit；`python3 scripts/deps-check.py` 绿（`:112-119` 双锁不改即整门禁红） | NOT_STARTED |
| FVP2-02 | 公共契约 Schema | `contracts/schemas/`（identity/version/reference/hash） | 每个 `$ref` 闭包可解析；字段命名符合 `CORE-REVIEW-002` §4.4 | NOT_STARTED |
| FVP2-03 | 核心对象 Schema | `contracts/schemas/`（其余 15 份，合计 19 份） | 七类对象合法样例通过；非法样例被拒且**拒因带字段路径**；未知字段被拒 | NOT_STARTED |
| FVP2-04 | 状态机与规则 | `contracts/state-machines/*.yaml`（5）、`contracts/rules/*.yaml`（5）、`contracts/registry.yaml` | 每份 YAML 可被 `serde_yaml` 解析；状态取值与 `state-registry.yaml`（FVP0-02）逐字一致，不一致即红 | NOT_STARTED |
| FVP2-05 | 正负例夹具 | `contracts/examples/` 每份 Schema 至少一正一负 | 负例覆盖 `CORE-IMPL-001` §7 要求的成对样例；夹具路径可 `ls` | NOT_STARTED |
| FVP2-06 | 溯源头 | 每份契约头部 `source_spec` + `source_clause` | 19+11 份全部非空；抽查三条 grep 原文，条款号必须真实存在且主题匹配（防装饰性引用） | NOT_STARTED |
| FVP2-07 | 冲突裁决落地 | C1/C2/C3 的词表与错误码改名进契约 | FV `execution_status` 定位声明写入 `state-registry.yaml`；`PERMISSION_DENIED→AUTHORIZATION_DENIED` 等改名后 grep 旧码为 0 | NOT_STARTED |

**零新依赖主张**：JSON Schema 校验复用 `jsonschema`（全 workspace 仅 `modlattice-schema` 声明）；YAML 复用 `serde_yaml`；哈希复用 `kernel::canonical` + `ContentDigest`（ADR-017，禁止第二套摘要口径）。

**前置规范满足性核查**：§10 的 C1~C5 必须在本阶段开工前闭合（硬闸）；`Cargo.toml:105-115` 的 `unsafe_code = forbid` + `missing_docs = warn`（由 `check.sh:28` 以 `-D warnings` 阻断）意味着每个 `pub` 项须带文档注释。

**不做清单**：不建语义解释器、不做引擎适配、不做完整证明工件检查器、不做分布式调度、不做生命周期 UI、不做生产级证据签名、不做完整覆盖率/充分性算法、不建数据库表——条目取自 `CORE-IMPL-001` §2.2:55-61 与 `CORE-REVIEW-002` §13:633-645。

**Exit Criteria**：全部 P0 契约文件入库且 `$ref` 闭包可解析；`cargo test --workspace` 用例数净增且 `check.sh` 六步全绿；`deps-check.py:24-31` 的 `DOMAIN/CORE/ALL` 集合与 `:41-67` 禁令表已登记新 crate（与 `Cargo.toml members`、`scripts/tests/test_deps_check.py` 同 commit）。

**回滚点**：从 `members` 摘除 + `deps-check.py` 回退；叶子 crate 无人引用，主项目编译不破。

**证据文档路径**：`modlattice/docs/implementation/FVP2-evidence.md`。

## 6. FV-P3 契约执行器、一致性测试与工程准入审计

**对应规范**：`MLT-FV-CORE-IMPL-001` §6~§11（六阶段）、§13 + §13.1（发布门槛 7 条）、§14、§16；`MLT-FV-CORE-002` §3、§4、§5.2~§5.5、§10、§14（C-001~C-024）；`MLT-FV-ARCH-002` §11.2（恰为 **20 项**边界测试，L523-548）、§13.1（**12 条**，L622-639）、§14（ART-001~013）。

**目标**：让契约可被执行、可被审计，并在接线之前完成工程准入判定；**技术选型在本阶段末冻结**。

| 编号 | 任务 | 交付物 | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP3-01 | Registry + Schema Validator | `modlattice-formal/src/{registry,validation}/` | 加载 FVP2 全部契约；未知契约 ID 报错；负例带字段路径 | NOT_STARTED |
| FVP3-02 | State Machine Engine | `src/state_machine/` | `CORE-002` §3 定义的元组逐项有实现映射；非法转换被拒且产诊断码 | NOT_STARTED |
| FVP3-03 | Result Semantic Engine | `src/result_semantics/` | `CORE-002` §5.2~§5.5 映射规则每条有测试；`CORE-IMPL-001` §8.3 七错误码各有一条负例 | NOT_STARTED |
| FVP3-04 | Aggregation Engine | `src/aggregation/` | `CORE-IMPL-001` §10.3 场景全过且 §10.4 确定性成立（同输入两次摘要相等） | NOT_STARTED |
| FVP3-05 | Contract Validator + Audit Events | `src/audit/` | 审计事件复用既有 ExecutionRecord / Evidence 形态，不新建事件模型（见 C11） | NOT_STARTED |
| FVP3-06 | 跨规范一致性测试 | `modlattice-formal/tests/consistency.rs` | ARCH-002 §11.2 二十项逐条有测试；C-001~C-024 逐条断言（重点负例见下） | NOT_STARTED |
| FVP3-07 | 词表隔离架构断言 | `modlattice-runtime/tests/architecture.rs` 新增用例 | FV 态与 Execution 11 态互不重叠被断言锁死（形制先例见下） | NOT_STARTED |
| FVP3-08 | 本轨道首个基准 | `crates/modlattice-formal/benches/contract_validation.rs`（criterion，同步） | 存在 `[[bench]]` 目标且 `cargo bench` 真跑；结清无 bench 挂账（见下） | NOT_STARTED |
| FVP3-09 | 契约门禁接入 | 新脚本 `modlattice/scripts/fv-contract-check.py` + `scripts/tests/test_fv_contract_check.py` + `check.sh` 第 7 步 | 入口仍是 `check.sh`（CI 矩阵自动继承，不产生第二门禁入口）；脚本检 `$ref` 闭包 / YAML 可解析 / 正负例夹具 / §9 矩阵完整性 / 状态词在词表内；同 commit | NOT_STARTED |
| FVP3-10 | 工程准入审计报告 | `FVP3-evidence.md` 内 ART-001~013 逐项 | ARCH-002 §14 十三项交付物齐；每项有证据路径；缺证据不得填结论 | NOT_STARTED |
| FVP3-11 | 技术选型冻结 | `docs/adr/MLT-ADR-027-fv-implementation-language.md` | 时序上严格晚于准入审计结论；三处同 commit 写入 | NOT_STARTED |

**任务卡判据明细（超限外移至此，不压缩）**：FVP3-06 三条重点负例 = §11.2 第 10 项 `TIMEOUT→DISPROVED`、第 11 项 `BOUNDED_PASS→PROVED`、第 17 项 QUORUM 用于多数投票，均须为非法；FVP3-07 沿用 `architecture.rs:557 lifecycle_and_execution_vocabularies_stay_disjoint` 与 `:446 schema_vocabularies_stay_separate_from_model_and_execution` 形制；FVP3-08 结清 `Cargo.toml:98-102` 记载的产品链无 `[[bench]]`（CONS-012 / R-6 的 FV 侧）。

**关键前置裁决**：C1/C2/C3 必须已闭合。FV 业务对象态（`CORE-001` §6.3、`CORE-002` §4.3/§4.4）与平台 Execution 11 态是**两个对象的词表**，裁决为分层而非替换（依据 `MLT-ARCH-014:618` 唯一权威与 `:658`），映射表挂 `state-registry.yaml`，由 FVP3-07 断言锁死。

**前置规范满足性核查**：CORE-IMPL-001 §13.1（L710）、§14（L722）、§16（L749）已核实存在；ARCH-002 §11.2/§13.1/§14 计数已实测；C10 已裁决为复用 `idempotency.rs`。

**测试来源纪律**：测试注释首行写「规范来源：文件 + 条款号 + 行号」，取自规范验收条款而非实现自证（`CORE-IMPL-001` §14 明令）。

**不做清单**：不做事件总线/消息中间件、不做 REST 路径设计、不接 API（`CORE-REVIEW-002` §13 第 2/3 项）。

**Exit Criteria**：ARCH-002 §13.1 十二条准入 + §13.2 判定为 PASSED 或 PASSED_WITH_CONDITIONS（后者的条件不得触及正确性边界）；`CORE-IMPL-001` §13.1 七条发布门槛全绿；`check.sh` 七步全绿；技术选型已冻结于 ADR-027。

**回滚点**：`fv-contract-check.py` 与 `check.sh` 第 7 步可单独 revert，附一条"摘除后六步仍全绿"的验证用例；执行器为叶子 crate，摘除不影响主链。

**证据文档路径**：`modlattice/docs/implementation/FVP3-evidence.md`（基准日志落 `modlattice/target/gate/bench.json`）。

## 7. FV-P4 平台接线与首个真引擎（Z3）

**对应规范**：`MLT-FV-001` §4.2（实测 L347-354）、§4.6、§6.1、§6.2、§7.5、§9.4；`MLT-FV-005` §4、§6.2~§6.4、§8.1、§9.1/§9.3、§10、§11.1~§11.3；`MLT-ARCH-014` §8.1~§8.3；`MLT-14-01` §9.3；ADR-013 / ADR-015 / ADR-016。

**目标**：把 FV 接入平台三条契约入口并跑通第一个真引擎端到端。**本阶段是 FV 轨道唯一改既有生产文件的阶段**，改动面为 FVP4-01~06 六处，FVP4-07 为证据要求。

| 编号 | 任务 | 交付物（改动面） | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP4-01 | REST 接线 | `modlattice-rest/src/controllers/models.rs:85-91` 与 `:94-99` 两函数体改为经 application 服务的真实实现 | 沿用既有 `ValidationResult{valid, diagnostics, execution_id}`（`:64-71`）**不改契约形状**；回滚只需还原两个函数体 | NOT_STARTED |
| FVP4-02 | 应用服务层 | `crates/modlattice-application/src/verification/` 新增模块 | 三入口共用同一服务；无 handler 内业务逻辑 | NOT_STARTED |
| FVP4-03 | 台账纪律移植 | `crates/modlattice-formal/src/tally.rs` | 移植 `modlattice-schema/src/validation/engine.rs:5-23` 两条推导规则；定位不到一律记未执行而非判通过 | NOT_STARTED |
| FVP4-04 | 首个真引擎适配器 | 新 crate `crates/modlattice-formal-engine/`（trait + `Z3Adapter`） | **零 FFI**：复用 `modlattice-runtime/src/worker/` 的受控子进程与 `command-group`；`deps-check.py` 禁令同步登记 | NOT_STARTED |
| FVP4-05 | 能力注册 | `modlattice/docs/decisions/capability-mapping.md` + BASE-03 分配 `CAP-FV-*` 编号段 | commit `f3a05f6` 时 `grep "CAP-" docs/fv` 为空（FV 接不进追踪链的根因）；改动后 FV 能力可被追溯查询命中 | NOT_STARTED |
| FVP4-06 | 三契约入口 | REST 端点 / CLI 子命令 / MCP tool 各一 | 三侧对同一请求的结论一致（同输入同判定），差异仅形态；不一致即红 | NOT_STARTED |
| FVP4-07 | 端到端证据链 | `FVP4-evidence.md` + 证据工件 | 真实 Z3 子进程 exit_code + stdout 原文 + 版本指纹入证据；输入快照 `content_digest` 落盘后回读一致 | NOT_STARTED |

**FVP4-03 规则明细**：`executed == 0 → NOT_EXECUTED`、`executed > 0 && skipped > 0 → PARTIAL`（原文以 `engine.rs:5-23` 为准）。

**验收判据（引擎专属红线，源自 `FV-005` §8.1「限制」原文）**：SAT 只产"存在满足解"，**不得产 `PROVED`**；`UNKNOWN` 必须映射为 `UNKNOWN`；缺 Z3 环境一律 `BLOCKED` / `NOT_EVALUATED` 且**保留在验收表中不得删行**；同一模型 Revision 两次调用产出摘要一致的结果与可回读证据。

**前置规范满足性核查**：FV-P3 准入审计为 PASSED 或 PASSED_WITH_CONDITIONS（条件不得触及正确性边界）；FV-P1 的 Z3 结论为 Go 或 SOUND_APPROXIMATION；C12 的"引擎接入时序"声明已写入 ADR-025。

**不做清单**：不做 Alloy / TLA+ / Lean 正式接入（留 FV-P5）、不做工作台 UI、不做覆盖率面板。

**Exit Criteria**：V0/V1 级属性端到端产出带外部副作用的证据链；`MLT-FV-009` §5.1 的 T1/T2 可达且由证据机器推导（禁止手填）；`check.sh` 七步全绿。

**回滚点**：两个 handler 改回 `unavailable()` + 摘能力注册 + 摘 `formal-engine`；`modlattice-formal` 仍为叶子 crate，编译不破。

**证据文档路径**：`modlattice/docs/implementation/FVP4-evidence.md`。

## 8. FV-P5 多引擎、增量与治理度量

**对应规范**：`MLT-FV-005` §12、§8.2~§8.4；`MLT-FV-010` §6.4、§7、§8.5、§9.5（R1 不得直接作新基线）、§13.2~§13.4、§20.1；`MLT-FV-008` §11；`MLT-FV-011` §8.3（含 :382 分母为零规则）、§14.3/§14.4、§16.3、§25.1；`MLT-FV-012` §10.2、§12.2 及 :845/:867/:871 三条禁令；`MLT-FV-009` §20；`MLT-FV-014` §7.2~§7.4。

**目标**：补齐第二、三、四引擎与增量复用能力，让四维指标从声明层变为有真实数据层，并把 FV 门禁并入既有合入条件。

| 编号 | 任务 | 交付物 | 验收判据（可证伪） | 状态 |
|---|---|---|---|---|
| FVP5-01 | 三适配器 | `modlattice-formal-engine/src/{alloy,tlaplus,lean}.rs` | 各自满足 §12 组合语义；冲突产 `CONFLICT` 且不用多数投票冒充证明 | VERIFIED（FVP5-evidence §1–4，含 Alloy/Lean 真跑台账 + TLA+ 诚实 NOT_EXECUTED + CONFLICT 负例；alloy 探测/分类修正 `bc5771e`） |
| FVP5-02 | 依赖图扩展 | 扩 `modlattice-traceability/src/impact.rs` 的 `ImpactType` 边类型 | **不建第二张依赖图**；新增边类型被既有 integrity / query 路径消费 | VERIFIED（`a9ebf29`；忠实读法=扩 FV `TraceKind` 传播边、零新 TraceKind/不加 ImpactType 变体，见 Findings F-3） |
| FVP5-03 | 语义指纹 | `SemanticFingerprint`（复用 `kernel::canonical` + `ContentDigest::of_canonical`） | 禁止 `of_value` 直取；同语义改动指纹不变、无关改动必变，两向各有测试 | VERIFIED（`cf07b57`；两向测试 + `canonical_discipline.rs` 源码扫描 allowlist，见 F-1） |
| FVP5-04 | 验证缓存 | `VerificationCacheEntry` | 键为 §13.2 五元组，缺一即判设计不合格；命中后过 §13.4 检查；改 `Engine_Version` 必须击穿缓存（场景 F 反向测试）；遵守 :818 禁令 | VERIFIED（`6749593`；CacheKey≠回执五元组 F-2，场景 F 击穿 + :818 + §13.4 七检各负例） |
| FVP5-05 | 四维指标采集 | `MetricsCollector`（覆盖率 / 充分性 / 可信度 / 风险） | 全部落到 FV-P3 已定的契约字段；空实现必须返回 `NOT_EXECUTED` 而非 `PASSED`；分母为零报 N/A（FV-011:382） | VERIFIED（`18dc986`；落 extensions、19 Schema 不变，空→NOT_EXECUTED/分母零→N/A 负例，可信度用既有四字段组合 F-5） |
| FVP5-06 | 门禁并入 | `VerificationGate` 作为 `MLT-IMPL-01` §8.2 关键质量门禁的附加判定源接入 `check.sh` | **不新建第二套门禁**；FV-014 §7.4 规则 5/6/8（FAIL 不得自动转 PASS、BLOCKED 不得视为通过、关键安全门禁不得由 Agent 自行豁免）各有自动化断言 | VERIFIED（`ed6ad70`；判定在 Rust + 自变异穷举，`fv-gate-check.py` 只审计不重判→非第二门禁） |
| FVP5-07 | 基准 diff 门禁 | `check.sh` 基准步 + baseline 比对 | 相对 `target/gate/bench.json` baseline 回退 > 10% 即红；禁止复用上期日志；一条"人为注入回退必须变红"的变异用例 | VERIFIED（`d88d63b`；tracked 基线 + median/CI 二次判据，+20%/+9%/缺项三态变异，conditional 步默认 BLOCKED） |
| FVP5-08 | 冻结候选 | FV 系列冻结候选材料 | 走 `MLT-BASE-06` §14 基线变更治理流程（实测 L490 起）；§9.3 全表无空缺 | VERIFIED（`modlattice/docs/implementation/FVP5-FREEZE-CANDIDATES.md` + `FVP5-evidence.md`；§9.3 25 行逐行 VERIFIED/DEFERRED 无空缺；FREEZE 因 `xref-check` docs/fv 编号命名不变量移出 `docs/fv/`，见 Findings F-7） |

**前置规范满足性核查**：FV-P4 的 T 级证据已可机器推导；FV-P1 对 Alloy / TLA+ / Lean 的结论已登记（No-Go 亦为合法前置，触发降级而非停摆）。

**不做清单**：不做跨机器分布式验证调度、不做引擎版本自动升级、不为覆盖率数字新增独立指标口径。

**Exit Criteria**：§9.3 覆盖自检表中 25 份 FV 文档每份至少落一个阶段且状态为 VERIFIED 或显式 DEFERRED(带理由)；:845/:867/:871 三条禁令（见上「对应规范」）各有一条负向测试。

**可裁剪声明**：`MLT-FV-CORE-IMPL-001:692` 声明契约工程闭环不等于已具备真实数学证明能力——故 FV-P5 引擎部分整体不可行时，FV-P0~P4 的交付仍完全成立，唯一代价是覆盖率/充分性维度只有声明层无真实数据。

**回滚点**：FVP5-01~05 摘除后 FV-P4 能力不受影响；FVP5-06/07 可单独从 `check.sh` revert。

**证据文档路径**：`modlattice/docs/implementation/FVP5-evidence.md`。

## 9. 追踪矩阵

四张矩阵的行集**不得手写常量**：由 `fv-contract-check.py` 从规范正文动态实抽（仿 `xref-check.py:361-381` 从 ARCH-015 §4.4 动态抽取编号目录的做法）并与本表逐行比对，缺行或多行即红。关闭证据一律指向对应阶段的 `FVP{n}-evidence.md`（受 §1.5 每表 ≤8 列约束）。

### 9.1 REV → 承接阶段 / 任务 / 关闭判据

行集 = `MLT-FV-REVIEW-001` §12 的 REV-001~015（实测 L554-574）+ 本计划新增 REV-016。处置类型词表封闭为：规范修订 / 注册表建立 / 契约表达 / 测试断言 / DEFERRED。

**AC 命名空间（C8 落地）**：本表「关闭判据（AC）」列取值全部归属 `MLT-FV-REVIEW-001` §14 命名空间，等价书写为 `FV-REVIEW-AC-nnn`；`MLT-FV-CORE-002` §15 的 AC-001~030 属另一命名空间，等价 `FV-CORE2-AC-nnn`。两套同名不同义，跨文档追溯一律带前缀，禁止裸 `AC-nnn` 混用。

| REV | 问题（压缩，原文为准） | 涉及规范 | 处置类型 | 关闭判据（AC） | 承接阶段 / 任务 | 状态 |
|---|---|---|---|---|---|---|
| REV-001 | 核心元模型缺唯一规范来源 | FV-001~014 | 规范修订 | AC-002、AC-003 | FV-P0 / FVP0-02（owner 指派） | NOT_STARTED |
| REV-002 | 状态枚举重复与语义冲突 | FV-003~014 | 注册表建立 | AC-004、AC-005 | FV-P0 / FVP0-02 | NOT_STARTED |
| REV-003 | VerificationResult 无统一结构 | FV-004、005、009 | 契约表达 | AC-006、AC-007 | FV-P2 / FVP2-03；FV-P3 / FVP3-03 | NOT_STARTED |
| REV-004 | Baseline 与 Evidence 关联不完整 | FV-009、014 | 契约表达 | AC-007、AC-008 | FV-P2 / FVP2-03；FV-P5 / FVP5-04 | NOT_STARTED |
| REV-005 | 可信度与充分性被错误合并 | FV-009、011 | 契约表达 + 测试断言 | AC-009、AC-010 | FV-P5 / FVP5-05；FV-P3 / FVP3-06 | NOT_STARTED |
| REV-006 | 有界与无界证明未区分 | FV-004、005、008 | 契约表达 | AC-011 | FV-P2 / FVP2-02~03 | NOT_STARTED |
| REV-007 | 语义近似转换缺可靠性边界 | FV-002、005、007 | 测试断言 | AC-012 | FV-P1 / FVP1-01~04；FV-P3 / FVP3-06 | NOT_STARTED |
| REV-008 | 工程符合性未与形式化证明分离 | FV-007、010、014 | 契约表达 | AC-016 | FV-P3 / FVP3-03；FV-P4 / FVP4-01（两接口不合并） | NOT_STARTED |
| REV-009 | 增量验证未继承原始证明上下文 | FV-009、013 | 契约表达 | AC-015 | FV-P5 / FVP5-04（含 C13 合并裁决） | NOT_STARTED |
| REV-010 | 风险策略与验证覆盖未联动 | FV-011、012 | 契约表达 | AC-014 | FV-P5 / FVP5-05 | NOT_STARTED |
| REV-011 | 生命周期门禁重复定义技术规则 | FV-005、009、014 | 规范修订 | AC-020 | FV-P0 / FVP0-05；FV-P5 / FVP5-06 | NOT_STARTED |
| REV-012 | Agent 权限与审批角色不一致 | FV-012~014 | 契约表达 | AC-017、AC-018 | FV-P3 / FVP3-05；FV-P5 / FVP5-06 | NOT_STARTED |
| REV-013 | 验证接口命名与职责重叠 | FV-001~014 | 注册表建立 | AC-019 | FV-P0 / FVP0-03 | NOT_STARTED |
| REV-014 | 假设与公理缺统一登记与失效 | FV-002~014 | 注册表建立 | AC-013 | FV-P0 / FVP0-04 | NOT_STARTED |
| REV-015 | 形式化语义缺完整可执行规则 | FV-002、005 | DEFERRED | AC-012（部分，带依据） | 长期项；不关闭（CORE-IMPL-001 §2.2:55 已列暂不实现） | NOT_STARTED |
| REV-016 | FV-001 §17 规划的 FV-008~012 名称与实际文件逐条不符，且未规划 FV-013/014 | FV-001 | 规范修订 | AC-021、AC-022 | FV-P0 / FVP0-05（修订 §17 表对齐实际系列） | NOT_STARTED |

**AC 反向覆盖**：AC-001 / AC-021 / AC-022 无 REV 直接对应，分别由 FVP0-02~04（术语与归属）、FVP0-09（跨规范引用可解析）、FVP0-11 + 附录 A（版本与变更记录）承接。每条 AC 必须至少被一个 FVP 任务命中，否则本矩阵不合格。

### 9.2 GAP → 契约文件 / 规则 / 测试 / 阶段

行集 = `MLT-FV-CORE-REVIEW-002` §2 差距表（实测 L39-51）**逐行按原序**，不自增删。该表原文**无编号列**，GAP-01~11 是本计划施加的行序号而非规范编号（写进 ADR-025，防后续误认规范侧存在 GAP 编号空间）。契约与测试列取值必须与 FV-P2 交付物路径一一对应；领域列取源表原值，差距描述以源表「主要差距」列为准。

| GAP | 领域 | 声明优先级 | 契约文件 | 状态机 / 规则文件 | 测试 | 承接 / 状态 |
|---|---|---|---|---|---|---|
| GAP-01 | 对象元模型 | P0 | `contracts/schemas/*.schema.json`（19 份） | — | FVP2-05 正负例夹具 | FV-P2 / NOT_STARTED |
| GAP-02 | 对象身份 | P0 | `identity.schema.json` | — | FVP3-06 | FV-P2 / NOT_STARTED |
| GAP-03 | 对象版本 | P0 | `version.schema.json` | — | FVP3-06 | FV-P2 / NOT_STARTED |
| GAP-04 | 状态机 | P0 | — | `state-machines/*.yaml`（5 份） | FVP3-02 | FV-P2~P3 / NOT_STARTED |
| GAP-05 | 结果语义 | P0 | `verification-result.schema.json` | `rules/*.yaml`（5 份） | FVP3-03 | FV-P3 / NOT_STARTED |
| GAP-06 | 结果聚合 | P0 | `aggregation-result.schema.json` | `rules/` | FVP3-04 | FV-P3 / NOT_STARTED |
| GAP-07 | 证据模型 | P1 | `proof-evidence.schema.json` | — | FVP4-07 | FV-P2 / FV-P4 / NOT_STARTED |
| GAP-08 | 基线适用性 | P1 | `baseline.schema.json` | `rules/` | FVP5-04 | FV-P5 / NOT_STARTED |
| GAP-09 | 事件模型 | P0 | `contracts/schemas/`（事件） | — | FVP3-05 | FV-P3 / NOT_STARTED |
| GAP-10 | API 契约 | P1 | 复用 REST/MCP/CLI 三契约 | — | FVP4-06 | FV-P4 / NOT_STARTED |
| GAP-11 | 自动化测试 | P0 | — | — | FVP3-06 + FVP3-09 | FV-P3 / NOT_STARTED |

### 9.3 MLT-FV 文档承诺覆盖自检

行集 = `docs/fv/` 全部 25 份（14 份领域规范 + 11 份 CORE/ARCH/REVIEW），由脚本从目录动态实抽；「承接阶段」为空即红项，使"某规范无人承接"可自动检出。

| 文档 | 主题（原标题为准） | 承接阶段 | 判定 |
|---|---|---|---|
| MLT-FV-001 | 形式化验证总体架构 | FV-P0（§17 修订）、FV-P4（接线） | VERIFIED（V0→V1/V2 接线达成，V3 按 FVP1 显式声明不支持） |
| MLT-FV-002 | 形式化语义 | FV-P2（契约）、FV-P5（语义覆盖口径）；可执行规则 DEFERRED | DEFERRED（语义覆盖口径/契约承接 VERIFIED；可执行规则本轨道未落地，带理由挂账） |
| MLT-FV-003 | 形式化属性 | FV-P2（`formal-property.schema.json` + 状态机） | VERIFIED |
| MLT-FV-004 | 证明义务管理 | FV-P2、FV-P3（`proof-obligation` 状态机） | VERIFIED |
| MLT-FV-005 | 验证引擎集成 | FV-P1（探针）、FV-P4（Z3）、FV-P5（多引擎） | VERIFIED（Z3/Alloy/Lean 真跑台账；TLA+ 诚实 NOT_EXECUTED） |
| MLT-FV-006 | 模型一致性证明 | FV-P4（属性类端到端）、FV-P5（引擎组合） | VERIFIED（多引擎 CONFLICT 复用聚合真源） |
| MLT-FV-007 | 模型精化与转换证明 | FV-P5（转换性质 + 依赖图边类型） | DEFERRED（依赖图边承接 VERIFIED；精化/转换证明的数学能力未达，诚实上限 T2，见 FREEZE §3） |
| MLT-FV-008 | 模型行为与时序性质验证 | FV-P1（TLC 探针）、FV-P5（行为适配器 + 状态空间预算） | DEFERRED（本机无 tlc + 无限性质有界语义；行为适配器留后续，FVP1 No-Go 合法前置） |
| MLT-FV-009 | 验证结果可信度与证据治理 | FV-P3（T 级字段）、FV-P4（证据链）、FV-P5（AC 否定式禁令） | VERIFIED（T1/T2 由工件机器推导；T3/T4 显式 DEFERRED 见 §8 可信层次） |
| MLT-FV-010 | 增量形式化验证与变更影响分析 | FV-P5（依赖图、缓存、指纹）；C13 主文档 | VERIFIED（CacheKey 五元组 + 场景 F 击穿 + :818） |
| MLT-FV-011 | 覆盖率与验证充分性 | FV-P5（FVP5-05 + 场景 H 防护） | VERIFIED（四维度量，空→NOT_EXECUTED/分母零→N/A） |
| MLT-FV-012 | 风险分析与验证策略 | FV-P5（深度等级、预算、剩余风险） | VERIFIED（:845/:867/:871 三禁令各负例） |
| MLT-FV-013 | 增量分析与变更影响（与 FV-010 重复） | FV-P0（C13 合并裁决）、FV-P5（细化章节承接） | DEFERRED（与 FV-010 重复，合并裁决已落 FVP0；实质承接并入 FV-010，本行不重复计 VERIFIED） |
| MLT-FV-014 | 生命周期与治理 | FV-P5（FVP5-06/08 门禁与冻结候选） | VERIFIED（gate 规则 5/6/8 + 冻结候选清单） |
| MLT-FV-REVIEW-001 | 体系一致性审查 | FV-P0（§9.1 全表承接） | VERIFIED |
| MLT-FV-CORE-001 | 统一元模型与核心契约 | FV-P2（Schema 全集） | VERIFIED |
| MLT-FV-CORE-002 | 统一状态机与结果语义 | FV-P2（状态机 YAML）、FV-P3（执行器） | VERIFIED |
| MLT-FV-CORE-IMPL-001 | 核心契约工程化实施方案 | FV-P2 / FV-P3（本轨道骨架来源） | VERIFIED |
| MLT-FV-CORE-IMPL-002 | 公共契约与 FormalProperty Schema | FV-P2 / FVP2-02~03 | VERIFIED |
| MLT-FV-CORE-IMPL-003 | 证明义务与验证执行对象 Schema | FV-P2 / FVP2-03 | VERIFIED |
| MLT-FV-CORE-IMPL-004 | 验证结果与证明证据 Schema | FV-P2 / FVP2-03；FV-P4 / FVP4-07 | VERIFIED |
| MLT-FV-CORE-IMPL-005 | 结果聚合与核心契约注册 | FV-P2 / FVP2-04（registry）；FV-P3 / FVP3-04 | VERIFIED |
| MLT-FV-CORE-REVIEW-002 | 机器可读契约可实现性评估 | FV-P0（§9.2）、FV-P2（§4/§9 约束） | VERIFIED |
| MLT-FV-ARCH-001 | 机器契约工程架构设计 | FV-P0（§11 审计）、FV-P2（落点裁决） | VERIFIED |
| MLT-FV-ARCH-002 | 机器契约审计与一致性验证 | FV-P3（§11.2 测试 + §13.1 准入 + ART） | VERIFIED |

### 9.4 决策编号归并表

| 编号空间 | 实测规模 | 归属权威 | 归并动作 | 落地任务 |
|---|---|---|---|---|
| ARCH-001 §12 / ARCH-002 §15 裸 `ADR-00n` | 与根 `docs/adr/MLT-ADR-001` 撞号 | 重编号后归 FV 系列 | 统一改为 `FV-ARCH-ADR-0nn`，正文与引用同 commit 替换 | FVP0-05 / FVP0-07 |
| `ADR-FV-*` | 实测 110 个、连续无重复 | FV 系列权威决策段 | 登记进 `docs/adr/index.md` 附表，纳入 xref 唯一性检查 | FVP0-09 |
| `FV-IMPL-ADR-001~009` | CORE-IMPL-001 §15 | 实现层决策 | 001（物理分离）被 ADR-026 覆盖改写读法；009（时序）作为 FV-P1 立项依据 | FVP0-08 |
| `CORE-REVIEW-ADR-001~008` | CORE-REVIEW-002 §14 | 契约层决策 | 原样承接，008（选型不冻结）由 ADR-027 在 FV-P3 末关闭 | FVP3-11 |
| 根 `docs/adr/` + `modlattice/docs/adr/` | 双目录，021/022 与 023/024 分处两侧 | 平台 ADR 权威 | FV 新 ADR 从 025 起连续取号，三处（ADR 文件 / index.md / ARCH-015 §4.4）原子同步 | FVP0-07/08、FVP3-11 |

## 10. 权威口径冲突与裁决

| 编号 | 冲突双方（原文位置） | 裁决方向 | 落地位置 | 关闭时点 |
|---|---|---|---|---|
| C1 | `CORE-001` §6.3（L471-483）↔ `MLT-ARCH-014` §8.1（L618 唯一权威、L681） | FV `execution_status` 定位为**引擎尝试维度**，非平台 Execution；`TIMEOUT→TIMED_OUT`、`RESOURCE_EXHAUSTED`/`INTERRUPTED→FAILED`+detail | `state-registry.yaml` + `architecture.rs` disjoint 断言（FVP3-07） | FV-P2 前（硬闸） |
| C2 | `CORE-002` §4.3/§4.4 自建 VerificationTask/Attempt 态 ↔ 同上 | 声明为业务对象态，允许并存但**单向映射**；不并入 11 态，也不据 FV 另立执行状态机（依据 ARCH-014:658） | 同 C1 + `MLT-ADR-025` | FV-P2 前 |
| C3 | `CORE-IMPL-001` §8.3（7 码）+ §9.3（8 码）↔ `MLT-14-01` §9.3（L1 权威）↔ ARCH-014 §8.3（L2） | 不新建分类层；FV 码降为 L2 的 FV 扩展表；同义码改名（明细见下） | ARCH-014 §8.3 增补行 + `interface-registry.yaml` | FV-P2 前 |
| C4 | `CORE-IMPL-001` §4 独立工程 + FV-IMPL-ADR-001 ↔ `deps-check.py:112-119` 双锁与单 workspace 纪律 | 采 :237「逻辑模块划分」口径：目录树保留为逻辑清单，物理落 `crates/modlattice-formal` + `crates/modlattice-formal-engine` | `MLT-ADR-026` | FV-P2 前 |
| C5 | `CORE-IMPL-001` §5:254 语言/运行时/持久化暂不冻结 + ADR-008 ↔ 平台已 Rust + SQLite-only（`deps-check.py:167-169` 全面禁 PG 驱动） | 「不冻结」= 不要求多语言实现，而非允许 FV 引入第二套存储；FV 复用 SQLite-only 与全同步栈，破例须走 ADR 变更 | `MLT-ADR-026` + deps-check 禁令 | FV-P2 前 |
| C6 | MLT-04-01:370、MLT-05-03:506 两条暂缓 ↔ FV 全轨道推进 | FV 为独立演进轨道，**不改 MVP 范围**；MLT-04-01:373"必须完成至少一条端到端转换链"不受影响 | 两条暂缓回指行 + `condition.rs:15-17` 注释同 commit | FV-P0 内 |
| C7 | 两套 ADR 目录 ↔ `xref-check.py:380-381` 对 `docs/adr/index.md` 与 ARCH-015 §4.4 做集合相等判定 | FV 新 ADR 从 025 起取号，主记录三处同 commit 写入 | §9.4 末行 | FV-P0 内 |
| C8 | REVIEW-001 §14 `AC-001~022` ↔ CORE-002 §15 `AC-001~030`（同名不同义，实测） | 追溯矩阵一律带文档前缀命名空间（`FV-REVIEW-AC-001` / `FV-CORE2-AC-001`）；FV 侧 ID 不进 BASE-03 CAP 空间 | §9.1 表头注 + BASE-03 | FV-P0 内 |
| C9 | ARCH-001 §12 / ARCH-002 §15 使用裸 `ADR-001~` ↔ 根 `MLT-ADR-001` ↔ FV `ADR-FV-001~110` | 必须重编号归并（见 §9.4） | FVP0-05 / FVP0-09 | FV-P0 内 |
| C10 | `CORE-IMPL-001` §8.2/§8.4 幂等 ↔ 既有 `modlattice-capability/src/idempotency.rs` | 复用既有幂等键机制，不建第二套 | FVP3-05 | FV-P3 前 |
| C11 | `CORE-002` §10.5 事件一致性 + CORE-REVIEW-002 §8 ↔ 既有 Outbox 已知缺口 | FV 审计事件先落既有 ExecutionRecord/Evidence + Outbox；投递器缺口沿用主项目已登记状态，**不在 FV 轨道静默补齐或另建** | FVP3-05 / FVP4-07 | FV-P4 内 |
| C12 | `CORE-REVIEW-002` §13 第 4 项"具体验证引擎实现不在本阶段" ↔ 本轨道含 FV-P4/P5 | FV-P1 显式声明为 throwaway 探针；FV-P4/P5 定位为"核心契约验收后的下一阶段"（FV-IMPL-ADR-009），进入条件 = 前序 Exit 达成 | FVP1 立项段 + ADR-025 | FV-P4 前 |
| C13 | `MLT-FV-013:160` 把 FV-010 描述为"处理工程符合性验证变化"，而 FV-010 实际标题为《增量形式化验证与变更影响分析》；两者 §4.1 组件高度重叠 | **合并裁决**：以 FV-010 为主，FV-013 的基线比较与全量回退降为其细化章节；否则 FV-P5 会拿到两套不一致的依赖图定义 | `MLT-ADR-025` + FVP0-05 | FV-P0 内 |
| C14 | `MLT-FV-001:1028-1039` §17 规划的 FV-008~012 名称与实际交付文件标题逐条不符，且未规划 FV-013/014 | 登记为 REV-016，FV-P0 修订 FV-001 §17 表对齐实际系列 | §9.1 末行 + FVP0-05 | FV-P0 内 |

**C3 改名明细**：`PERMISSION_DENIED → AUTHORIZATION_DENIED`、`OBJECT_NOT_FOUND → RESOURCE_NOT_FOUND`；幂等冲突沿用已裁决的 `REVISION_CONFLICT`。

## 11. 治理与门禁落点

FV 轨道**不新增门禁入口**，改动全落在既有治理链上；下表为 FV-P0~P5 执行期的改动清单（非本文档动作）。

| 对象 | 改动 | 阶段 | 必需 |
|---|---|---|---|
| `poc/scripts/xref-check.py` | 扫描根加入 `docs/fv`；新增 FV 编号唯一性 + `ADR-FV-*` 无重号 + FV §引用可解析；`:410` 报告数期望改动态派生 | FV-P0 / FV-P1 | 必需 |
| `modlattice/scripts/deps-check.py` | `:24-31` 新增 FV 组并入 `ALL`；`:41-67` 与 `:82-96` 同步新增 FV 禁令（明细见下） | FV-P2 | 必需（`:112-119` 不改即整门禁红） |
| `modlattice/scripts/check.sh` | 新增第 7 步 `python3 scripts/fv-contract-check.py`；FV-P5 增基准 diff 步 | FV-P3 / FV-P5 | 必需 |
| `modlattice/scripts/evidence.py` | **不动**，直接 `--f FVP{n}` 调用（`:246` 已参数化） | — | 否 |
| 新脚本 `modlattice/scripts/fv-contract-check.py` + unittest | `$ref` 闭包 / YAML 可解析 / 正负例夹具 / §9 矩阵行集与单元格非空 / 状态词在词表内 | FV-P3 | 必需 |
| `docs/specs/16-BASE-规范基线治理/MLT-BASE-01 …一致性审查与基线治理报告.md` §3.1 | 系列清单追加 MLT-FV 行 | FV-P0 | 必需 |
| 同目录 `MLT-BASE-06 …Baseline 1.0 冻结声明.md` | 声明 FV 不在 1.0 冻结范围、走独立冻结候选流程（实测该文件零提及 MLT-ARCH / IMPL / FV） | FV-P0 | 必需 |
| 同目录 `MLT-BASE-03 …映射追踪矩阵.md` | 分配 `CAP-FV-*` 编号段 | FV-P4 | 必需 |
| `docs/adr/index.md` + `docs/adr/MLT-ADR-02N-*.md` + `MLT-ARCH-015` §4.4 | 三处原子同步（否则撞 `:380-381` 集合相等判定） | FV-P0 / P3 / P4 各一批 | 必需 |
| `docs/adr/RISK-LEDGER.md` | 新增「FV 承接登记」节；风险号一律 `FV-R-nn`（`:442` 只断言期望集 ⊆ 台账，新 `R-nn` 不会被任何检查拦下，防撞号只能靠前缀） | FV-P0 | 必需 |
| `poc/POC-RESULTS.md` + `poc/reports/README.md` | 追加 POC-07~10 四行（三态纪律 + 报告路径 + commit）；index 表同步加行，否则破三向一致 | FV-P1 | 必需 |
| `docs/plans/Modlattice 分阶段实现计划.md` | 仅在其 §2 总览表加一行交叉引用（1 行只增） | FV-P5 | 可选 |

**复用面红线（禁止新建第二套）**：摘要口径（`kernel::canonical` + `ContentDigest`）、执行状态、错误分类、追溯模型（须复用 `modlattice-traceability`，其 `coverage.rs:13-24` 已内置"无执行记录 ≠ Verified"）、能力入口（Capability Registry / Executor）、门禁入口、长任务恢复（`workspace/src/journal/`）、幂等键（`capability/src/idempotency.rs`）、PoC 报告目录。

**必须新建**：`contracts/**`（Schema + 状态机 + 规则）、FV 对象仓储端口与表（沿用 SQLite-only）、结果映射 / 聚合纯函数执行器、引擎子进程适配器、四维指标采集器。

## 12. 可证伪验收纪律（反装饰性通过）

每条任务卡的「验收判据」必须同时满足 ①②③，④~⑦ 按适用性叠加。

| 道闸 | 要求 | 仓内既有形制来源 |
|---|---|---|
| ① 外部进程与版本指纹 | 结论必须来自真实工具的一次调用，记录 `command / exit_code / output_sha256 / 工具版本`；缺工具 → `BLOCKED` 且不删行 | `environment-check.py:22-35` 的 probe 字段；`desktop-gate.py:5` |
| ② 双向对照 | 同一性质同时跑成立向与不成立向夹具，各自得到相反的原生输出 | `contracts/examples/` 正负例成对要求 |
| ③ 变异必翻转 | 对被测模型/属性施加一次语义破坏，结论必须翻转；不变则记 `DECORATIVE_PASS` 并使门禁红；**门禁自身也要变异**（明细见下） | `modlattice/examples/taskflow/tests/phase5_frontend_dimension.rs:258-289`（注入 + RAII 清理，panic 亦须删注入物） |
| ④ 自述字段不采信 | 任何 `passed: true` / `VERIFIED` / `status: PASSED` 若不能被同批原始输出反推即视为无效；空实现采集器必须返回 `NOT_EXECUTED` | `modlattice-schema/src/validation/engine.rs:5-23` 台账纪律 |
| ⑤ 哈希不自证 | 证据摘要须由独立实现交叉验证 | `kernel/src/value/content_digest.rs:164`（golden vectors 由 Python `hashlib` 独立算出） |
| ⑥ CI 表述红线 | 同 §1.5 纪律 7：只允许"本地 `check.sh` 通过 + commit_id + execution_id" | 并列文档同口径 |
| ⑦ 引擎专属断言 | 四条逐引擎禁令 + 一条多引擎禁令，见下方清单 | `MLT-FV-005` §8.1~§8.4 各段「限制」原文 |

**③ 的门禁自变异明细**：故意写坏一条 FV § 引用必须让 xref 变红；故意给 FV crate 加一条被禁依赖必须让 deps-check 变红；否则"全绿"不构成证据。

**⑦ 引擎专属断言清单**（取值以 `MLT-FV-005` §8 各段「限制」为准）：

- Z3：UNSAT 不得直接解释为原始属性已证明。
- Alloy：必须把 scope 写入证据并产 `BOUNDED_PASS`。
- TLA+/TLC：必须区分有限检查完成与无限性质证明，并保存反例轨迹。
- Lean 4：必须解析 `#print axioms` 并断言不含 `sorryAx` 与未登记公理。
- 多引擎冲突：必须产 `CONFLICT`，不得用多数投票冒充证明。

**deps-check 的 FV 禁令明细**：`formal* → 求解器绑定 / 进程库 / 网络` 禁止；`formal* → tokio` 禁止；`:82-96` 名单列入 `z3-solver`/`smtparse`/`lean4` 等。

## 13. 里程碑、依赖序列与并行关系

```
FV-P0[规范闭合+三注册表+治理接入] ─┬▶ FV-P2[契约资产] ─▶ FV-P3[执行器+准入审计→选型冻结] ─┬▶ FV-P4[接线+Z3 端到端] ─▶ FV-P5[多引擎+增量缓存+度量治理]
                                  │                                                        │
FV-P1[四引擎探针]（与 P0 并行，四探针彼此并行）──(Go/No-Go + 预算校准 + 降级路线)─────────────┘
```

| 里程碑 | 达成判据 | 依赖 |
|---|---|---|
| FVM1 | FV 规范 tracked 且被 `docs/specs` 引用（`grep -rn "MLT-FV" docs/specs` 由空变非空） | FVP0-01~12 |
| FVM2 | 四引擎探针全部已结论 | FVP1-01~07 |
| FVM3 | 19 Schema + 5 状态机 + 5 规则入库且 `$ref` 闭包可解析 | FVM1 的 C1~C5 |
| FVM4 | ARCH-002 §13.1 准入 PASSED 且 ADR-027 落档 | FVM3 |
| FVM5 | 真实 Z3 子进程端到端证据链可读回 | FVM2 + FVM4 |
| FVM6 | §9.3 全表 VERIFIED 或 DEFERRED(带理由)，FV 进入冻结候选 | FVM5 |

**与主项目的两个汇流点**：FV-P4 ↔ 主项目阶段 2 / 阶段 6（需求验证体系与追踪、安全、治理）；FV-P5 ↔ 主项目阶段 8（M8 Golden Project）。

**硬闸**：C1/C2/C3 未闭合不得进入 FV-P2 状态机产出；FV-P3 准入审计未通过不得进入 FV-P4；FV-P0 未完成入库与 xref 扩展不得启动任何后续阶段。

**可裁剪**：FV-P5 引擎部分整体不可行时，FV-P0~P4 交付仍成立（依据 `CORE-IMPL-001:692`），代价见 §8 可裁剪声明。

## 14. 风险与未决项

编号一律 `FV-R-nn`；对并列文档 §14 的 `R-1~R-16` 只引用不重述。

| 编号 | 风险 | 触发信号 | 缓解 | 承接 |
|---|---|---|---|---|
| FV-R-01 | FV 规范长期 untracked，所有引用校验失去 commit 锚点 | `git status --porcelain docs/fv` 非空 | FV-P0 首卡即入库 + xref 扩展同 commit | FVP0-01/09 |
| FV-R-02 | 新增第 7~10 份 PoC 报告触发 `:410` 硬编码，整条门禁链（含其后 cargo 步骤）红 | xref 报「报告数 != 6」 | 期望改动态派生 + 变异用例同 commit | FVP1-05 |
| FV-R-03 | FV 侧引入异步求解器绑定，破坏 ADR-016 全同步执行模型 | clippy / deps-check 红 | 求解器只走子进程（`FV-005` §8.1 原文许可），复用 `runtime/worker` | FVP4-04 |
| FV-R-04 | 状态词表在 C1/C2 未闭合时被固化进 `state-machines/*.yaml`，后期改动是破坏性的 | 契约 YAML 出现 `TIMEOUT` 等平台外状态 | FV-P2 前置硬闸 + FVP3-07 架构断言 | FVP2-07/3-07 |
| FV-R-05 | 覆盖率 / 充分性指标可被大量排除项制造虚高 | 排除项占比异常上升 | FV-011 §14.3/§14.4 与 §16.3 逐条有测试；场景 H 下 ADEQUATE 必须为假 | FVP5-05 |
| FV-R-06 | 缓存键退化到文件名 / PO ID / 版本号，跨引擎版本污染结论 | 改 `Engine_Version` 后仍命中 | §13.2 五元组缺一即不合格 + 场景 F 反向测试 | FVP5-04 |
| FV-R-07 | 探针与正式接入被误读为"已具备真实数学证明能力" | 文档出现"已支持/已完善" | §1.3 铁律「文件已创建 ≠ 功能完成」+ §12 道闸①④；引用 `CORE-IMPL-001:692` 原文声明 | 全阶段 |
| FV-R-08 | FV 与主链争抢同一提交序列导致门禁长期红 | `check.sh` 红但无 FV 结论变更 | FV-P0/P1 为 docs-only 与 poc-only；FV-P4 单列改既有文件的窗口 | 全阶段 |
| FV-R-09 | FV-010 与 FV-013 双份依赖图定义导致 FV-P5 无权威源 | 两份文档 §4.1 组件集出现差集 | C13 合并裁决先行，未裁决前不建 `DependencyGraph` | FVP0-05/5-02 |
| FV-R-10 | V3（定理证明）等级不可达但被 UNKNOWN 冒充 | FV-P1 Lean 探针 No-Go | 按 §4 Exit 显式声明本轨道不支持 V3；禁止 UNKNOWN 冒充能力 | FVP1-04/07 |
| FV-R-11 | 未决：`MLT-FV-008` 状态空间预算要素尚未经正文核验 | FV-P1 探针实测前 | FVP1-03 实测后回填；§8 只给指针不写数值 | FVP1-03 |

## 15. 使用说明

1. 开工顺序 = §13 依赖序列；每阶段以任务卡为最小工作单元，任务状态只写 §1.3 第一套词表。
2. 任何"已完成"表述必须同时给出：交付物路径、判据类别（§12 ①~⑦）、commit_id、execution_id；缺任一项按 NOT_STARTED 记。
3. 判据不满足时写 `BLOCKED` 并保留行，禁止删行或改词（禁止"已支持 / 已完善 / 基本满足"）。
4. 发现规范定义缺口：回到 `docs/fv/` 规范修订流程并在 §10 追加 C 行，不在本计划内补定义；新增 MLT-FV 编号被 REVIEW-001 §16 禁止。
5. 阶段顺序或裁决变更须走 `MLT-BASE-06` §14 流程并在附录 A 留 `CH-FV-nnn`，历史条目不回写。
6. 单元格内容超限一律外移至对应 `FVP{n}-evidence.md`，正文留路径指针。

## 附录 A. 变更记录（追加，不回写历史）

| 编号 | 日期 | 变更 | 依据 |
|---|---|---|---|
| CH-FV-001 | 2026-12-21 | 首次建立本文档；基线 commit `c1e73b8`；登记 REV-016 与 C13/C14 | 本文 §1~§14 |
| CH-FV-002 | 2026-12-21 | 基线 commit 前移至 `f3a05f6`；复验全部行锚点命中、`docs/fv` 仍 25 份 untracked、两项 grep 仍空、xref 全绿；更正 §11 中 `:442` 为单向包含 | `git diff c1e73b8 HEAD` 未触及被引文件 |
