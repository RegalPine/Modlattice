# MLT-ADR-029：MODEL 轨道与平台/FV 权威口径对齐

> 承接 MLT-PLAN-MODEL-001 的 MDP0-03。本 ADR 冻结 MODEL 轨道（`docs/model/` 35 篇）与平台主链、FV 轨道在验证层次命名、PoC 编号空间、状态词表、L3 外部建模语言准入范围与 FSIR↔FV 契约关系上的权威口径裁决（计划 §12.1 MC-01~MC-04，硬闸 G1），取值一律指向规范正文与本仓库既有资产，本文不复述定义。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-029 |
| Title | MODEL 轨道与平台/FV 权威口径对齐 |
| Status | ACCEPTED |
| 决策负责人 | 项目负责人（MODEL 轨道单人身兼，2026-12-22 登记） |
| 日期 | 2026-12-22 |
| 关联规范 | MLT-MODEL-01 §7.1/§10、MLT-MODEL-POC-19 §3.1、MLT-MODEL-POC-12 §3.2、MLT-BASE-01 §3.1、MLT-ARCH-015 §4.4 |
| 关联 POC | 无 |
| 关联实施批次 | MODEL-P0 |

## Context

`docs/model/` 35 篇（MLT-MODEL-01~08、MLT-MODEL-IMPL-01~08、MLT-MODEL-POC-01~19）在入库前从未进入任何治理门禁的扫描面，与已 VERIFIED 的平台/FV 主链存在四处正面同名冲突：

1. **验证层次同名异义**：`MLT-MODEL-01` §7.1 自建 V0~V4 验证层次，与 FV 轨道已交付并 VERIFIED 的验证等级 V0~V4 完全同名，语义不同。若并存，MODEL 侧引用会污染 FV 已入库的证据链。
2. **PoC 编号空间多头**：五套 PoC 编号来源并存（`MLT-MODEL-01` §12 / `MLT-MODEL-POC-01` §3 与 §5~§14 / 同文 §19 / `docs/model/` 实际 19 篇 / 平台 `poc/reports` 的 `poc01`~`poc10`），且 `MLT-MODEL-POC-12` §3.2 已为 MODEL 侧探针保留 `MPOC-*` 编号空间。
3. **状态词表第四套风险**：`MLT-MODEL-POC-19` §3.2 七态与 `MLT-MODEL-POC-01` §2.4 五值，与 `docs/fv/registries/state-registry.yaml` 已登记的三套划域词表（`task_tracking` / `contract_audit_status` / `gate_decision`）重叠。
4. **L3 准入范围冲突**：主计划 §15.1/§15.3 把 UML/BPMN/C4 等外部建模语言定位为演进期（L3 归属阶段写作「核心闭环达成后」，触发点为阶段 8 VERIFIED 之后），而 `docs/model/` 按首期交付编排。

若不在写第一行模型代码前闭合，MODEL 轨道会固化出第二套验证层次、第二套 PoC 报告空间、第四套状态词表与第二套形式化内核，且 `docs/model` 一旦进入 `poc/reports` 命名空间会直接撞 xref 的报告集 ↔ POC-RESULTS 双向相等判定。

## Decision Drivers

- 单一权威：验证层次、PoC 报告集、状态词表在平台与 FV 轨道均已各有唯一来源，MODEL 作为后到轨道不得另立。
- 门禁可校验性：裁决结果必须落在 `xref-check.py` 与 `state-registry.yaml` 能被机器消费的位置，而不是只靠文档约定。
- 既有资产不可逆污染：FV 轨道已 VERIFIED 的证据链一旦被同名异义引用，回退需重跑引擎真跑，成本远高于改名。
- 影响面收敛：MODEL-P0 为 docs-only，任何需要改门禁脚本或新建 namespace 的选项都属门禁变更，须单列审批。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 复用平台/FV 词表 | MODEL 侧直接沿用 V0~V4 与平台 PoC 编号 | 零新词表 | 同名异义不可判别，直接污染 FV 已 VERIFIED 证据；报告前缀撞 `pocNN` 门禁 |
| B 命名空间隔离 + 单向映射（选用） | MODEL 侧改用 `MDL-L0~L4` / `MPOC-nn`，状态映射到既有三套，不新增 namespace | 双方语义保留、可被 xref 与 registry 机器判别、零门禁变更 | 需维护映射表与规范修订请求 |
| C 各立权威 | MODEL 自设第四套状态词表与独立验证等级 | 解耦 | 多头定义，正是本次要闭合的根因 |

## Decision

采 B：

1. （MC-01，V 级命名）MODEL 侧验证层次改名 `MDL-L0~L4`，**禁止与 FV 的 `V0~V4` 同名**；如需对齐 FV 语义，只允许写 `MDL-Ln → Vn` 的单向映射，不得反向引用。落点在 `docs/model/` 的规范修订请求，MODEL-P1 之前不改 `MLT-MODEL-01` 正文。对应 D2。
2. （MC-02，PoC 编号空间）MODEL 侧探针一律用前缀 `MPOC-nn`（与 `MLT-MODEL-POC-12` §3.2 的保留空间一致）；平台 `poc/reports` 的 `pocNN-*` 报告集**不动**——该集合与 `POC-RESULTS.md` 受 xref 双向相等硬判定，任何新增或改名都会令门禁变红。优先级冲突（`MLT-MODEL-POC-01` §3 标 POC-08/09 为 P1 vs `MLT-MODEL-POC-19` §3.1 标 A08~A13 为 P0）以 `MLT-MODEL-POC-19` §3.1 为准，并登记为规范修订请求。对应 D5。
3. （MC-03，状态词表）MODEL 侧状态**映射到 `state-registry.yaml` 既有三套**（`task_tracking` 七态 / `contract_audit_status` 六值 / `gate_decision` 六值），**不新增第四套，也不新增 namespace**（D6 = 否）。`UNKNOWN` / `UNSUPPORTED` 等领域对象态一律取自该文件既有 namespace。状态词登记动作本身属 MODEL-P1 之后，不在本阶段执行。
4. （MC-04，L3 准入范围）**最高优先**：MODEL-P3~P7 全部挂在硬闸 G3 之后（准入条件 = 主计划阶段 8 TaskFlow Golden Project 端到端 VERIFIED + MODEL-P0/P1/P2 全闭合）。**不改主计划 §15.1 三层表与 §15.3 演进期定位**，只在 §15.3 尾追加一行登记 MODEL 轨道为独立演进项（MDP0-06）。对应 D1。
5. （FSIR↔FV 契约关系，原则裁决）形式化验证能力**复用已交付资产** `modlattice-formal`（19 Schema + 5 状态机）与 `modlattice-formal-engine`（z3 / alloy / lean / tlaplus / probe / adapter / process_port），MODEL 侧**零新建内核、零新建后端、零新建证据链**；FSIR 定位为**模型侧语义对象与映射入口**，与 FV 契约的关系为「FSIR 产出 → FV 内核消费」的单向衔接。终局裁决待 MODEL-P6 准入（硬闸 G4）时按 MC-09 闭合，本 ADR 只固定上述原则以免提前建内核。
6. （门禁与验收面）`docs/model/` **本次不纳入** `xref-check.py` 扫描根（D7 = 否，收益为引用可校验、风险为 35 篇历史引用大面积变红），列为独立门禁变更单；MODEL-P0 **不登记** `acceptance-manifest.json` 资产（D8 = 否，现 22 jobs / 34 assets 全必需，新登记缺 `execution_id` / `commit_id` 会判 FAILED/BLOCKED）。

落地清单：本文与 MLT-ADR-030 建档 + `docs/adr/index.md` 编号行与逐条记录表 + `MLT-ARCH-015` §4.4 编号目录三处同 commit（计划 §13.1）；`MLT-BASE-01` §3.1 追加 MLT-MODEL 行（MDP0-02）。

## Rationale

命名空间隔离 + 单向映射既不剥夺平台 PoC 报告集与 FV 验证等级的既有权威，又保留 MODEL 轨道自己的层次划分与探针编排；关键是这三处改名全部落在**不受门禁硬判定的一侧**（`MDL-L*`、`MPOC-*` 不撞 `pocNN` 前缀、不撞 `V*` 同名），因此可以在 docs-only 阶段零风险闭合，而把需要动门禁的两项（扫描根纳入、manifest 登记）显式推迟为独立变更单。L3 范围裁决把「编排顺序冲突」降格为「演进项登记」，避免以计划名义改写主链已 VERIFIED 的交付范围。

## Consequences

- MODEL-P1~P7 的任务卡与证据文档中，验证层次只允许出现 `MDL-L0~L4`；`docs/model/` 正文的 `V0~V4` 保留为待修订原状，由 MODEL-P1 之后的规范修订流程处理。
- MODEL-P2 的探针产物命名一律 `MPOC-nn`，且**不得**落 `poc/reports/pocNN-*`；`MLT-MODEL-POC-12` §3.2 的 `MPOC-*` 保留空间据此坐实。
- MODEL-P1 之后如需状态登记，必须复用 `state-registry.yaml` 既有 namespace；申请新增 namespace 需另立 ADR。
- MODEL-P6 启动前必须先按 MC-09 闭合 FSIR↔FV 契约关系；在此之前任何「新建证明内核」的任务卡都视为越闸。
- G1 由 MC-01~MC-04 四行裁决闭合构成，**已闭合**：本 ADR 已于 2026-12-22 转 `ACCEPTED` 且决策负责人已登记（满足原「转 ACCEPTED 前置为决策负责人登记」条件）。

- **可逆性**：半可逆。改名与映射目前只落在文档与 ADR 层，撤除即净退；一旦 MODEL-P1 之后写进 `state-registry.yaml` namespace 或 `contracts/` 契约文件，即成为破坏性变更源，回退需同步撤登记与断言。

## Risks

映射到计划 §17 风险台账（MODEL 轨道自建编号空间，与根 `docs/adr/RISK-LEDGER.md` 的 R 编号段隔离，不复用不追加）：

- MDL-R-01：本文与 MLT-PLAN-MODEL-001 落 `docs/plans/` 即进入 FV § 引用扫描面，写错一条即令门禁变红。
- MDL-R-02：越过 G3 直接排工程阶段。
- MDL-R-03：重复建设形式化能力（本 ADR 第 5 条即为该风险的预防措施）。
- MDL-R-05：新增 ADR 触发 `MLT-ARCH-015` §4.4 编号集合相等失败（第 13 条判定），由三处同 commit 纪律承接。
- MDL-R-12：FV § 引用被反引号包裹时门禁静默不校验，属假绿源。

## Validation Evidence

MODEL-P0 docs-only，免代码验证理由如下并附登记证据（本阶段零 crate、零契约、零代码）：

- `docs/model/` 于 commit 80c12bd 纳入 git 跟踪，`git ls-files` 计数 = 35，`git status --porcelain` 为空（MDP0-01 判据）。
- `docs/plans/` 下 MLT-PLAN-MODEL-001 §12.1 MC-01~MC-04 四行的「裁决方向 + 落地位置 + 关闭时点」全非空且落地位置指向本 ADR（MDP0-05 判据）。
- `docs/fv/registries/state-registry.yaml`（MC-03 映射目标三套词表的实际权威源，本 ADR 不改动它）。
- `poc/scripts/xref-check.py`：报告集 ↔ POC-RESULTS 双向相等与 ADR 集合相等判定的实现位置，本 ADR 的 MC-02 依据（`pocNN-*` 命名空间不可占用）。
- `poc/reports/` 与 `modlattice/crates/`：MC-02 与 FSIR↔FV 复用面所指的现仓既有资产。
- 机器校验：本 ADR 建档前后各实跑一次 `python3 poc/scripts/xref-check.py`，两次均退出 0；明细见 `modlattice/docs/implementation/MDP0-evidence.md`（MDP0-08 已建并入库）。
- `MLT-ARCH-015` §4.2 定义 PROPOSED 为「已提出、尚未批准」；本 ADR 于 2026-12-22 决策负责人登记后转 ACCEPTED（批准口径由「建档确认」升级为「负责人签字确认」）。

## Related Documents

MLT-ADR-030（MODEL 轨道工程落点）、MLT-ADR-025（FV 与平台权威口径对齐，本 ADR 的同构先例）、MLT-ADR-024（类型语义统一）、MLT-ADR-016（执行模型全同步）、MLT-ADR-014（存储 SQLite-only）、MLT-PLAN-MODEL-001、MLT-PLAN-FV-001、MLT-BASE-01、MLT-ARCH-015、`docs/model/` 35 篇。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
