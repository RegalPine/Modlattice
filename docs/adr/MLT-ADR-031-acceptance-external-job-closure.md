# MLT-ADR-031：验收外部 job 记录路径补齐与分级闭合原则

> 承接主计划 `docs/plans/Modlattice 分阶段实现计划.md` §五 B12 实施项 7「CI 按真实环境划分」与实施项 8「必需 job／资产缺失使总验收 BLOCKED／FAILED」。本 ADR 处理实测确认的门禁**设计缺口**：`acceptance-manifest.json` 把 `tauri-native-window` 与 `remote-ci` 列为 `required:true, external:true`，但 `modlattice/scripts/check.sh` 对二者**无任何记录写入分支**——导致总验收在当前代码下数学上不可达 `PASSED`（不是「环境未跑」而是「没有把真跑结果写成结构化记录的入口」）。本文只给闭合原则与允许/禁止的处置边界，不改动判定语义、不降级任何必需项。

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-031 |
| Title | 验收外部 job 记录路径补齐与分级闭合原则 |
| Status | PROPOSED |
| 决策负责人 | 待定（主计划轨道，批准时补录） |
| 日期 | 2026-12-22 |
| 关联规范 | MLT-ARCH-015 §4.2/§4.3、MLT-IMPL-02 §11/§12、MLT-ADR-015、MLT-ADR-014 |
| 关联 POC | 无 |
| 关联实施批次 | B12（阶段 8 验收门禁治理，属主计划轨道） |

## Context

`modlattice/scripts/acceptance-manifest.py` 的判定谓词（实测 `:115-140`）为：必需 job 若在 `target/gate/steps.tsv` 无记录，则 `external‖conditional ⇒ BLOCKED`、否则 `NOT_RECORDED`；二者都不算通过。因此 `PASSED` 只能来自 check.sh 写入的**真实记录**（`record <job> PASSED <detail>`，由 `run_step` 依真实退出码产生）。

实测缺口（本 ADR 建档前复核）：

- check.sh 对 `linux-sandbox`（`:148-156`，非 Linux 显式记 BLOCKED）、`node22-browser-baseline`（`:158-167`，Node≠22 显式记 BLOCKED）、`taskflow-real-run`（`:169-173`）均有环境门控的记录入口；
- 但对 `tauri-native-window`、`remote-ci` **零记录分支**——即便将来具备图形会话或接入远端 CI，也没有把它们「真跑过」写成 PASSED 的合法入口，二者永远停在「无记录 ⇒ BLOCKED」。
- `p0-environment`（`:39-42`）在 `set -euo pipefail`（`:4`）下先跑 `python3 scripts/environment-check.py | tee …`；而 `environment-check.py`（`:85-87`）因 `tauri_native_window` 恒 `NOT_EXECUTED`、`node22` 版本不符等使总 status 非 PASSED → 进程返回非零 → 管道在 `record p0-environment` 之前中断整条门禁。即「启用完整 P0 环境预检」这个动作本身会把门禁跑崩，`p0-environment` 实际不可被判 PASSED。

这三点使「阶段 8 端到端 VERIFIED → 解锁 MODEL-P3 硬闸 G3」的关键路径 `acceptance-manifest.verdict=PASSED` 在当前门禁代码下不可达，须先修记录机制本身。

## Decision Drivers

- 诚实红线：门禁结论只认外部真实副作用（真实退出码、真实环境标志），绝不为翻绿而放行或降级（ARCH-015 §4.3、MLT-ARCH-015 §4.4 尾句「缺 PG／Linux／Desktop 实测对应维度保持 BLOCKED，不把选型声明当验证」）。
- 设计缺口 vs 环境缺口的区分：tauri/remote 属**缺记录入口**（代码问题，可本机修），linux/node22 属**缺运行环境**（须换宿主/装版本）——两类处置手段不同，不得混为一谈。
- 可复算性：新增记录器必须可被任何具备条件的环境复跑，判定结果随真实条件变化，不写死。
- 最小改动：只增加 fail-closed 的记录入口与修正中断缺陷，不改 `acceptance-manifest.json` 的 job 集合、不改 `acceptance-manifest.py` 的判定映射。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A 删除/降级 external job | 把 tauri/remote 从 `required` 除去或置 `required:false` | 立即让总验收可达 PASSED | 语义永久缩水、历史可信度不可逆、与 ARCH-015 §4.4 尾句正面冲突；拒 |
| B 改判定脚本硬编码放行 | 修改 `acceptance-manifest.py` 使无记录也算过 | 改动面小 | 直接伪造 PASSED，触假绿红线；拒 |
| C 补真实记录器 + 修中断缺陷（选用） | 为 tauri/remote 增加与 linux-sandbox 同构的**环境门控**记录入口（缺前提记 BLOCKED、真跑成功才 PASSED）；修正 p0-environment 的 pipefail 中断 | 不降级、不伪造，把「不可达」变「可达但需真实条件」；缺口修复本身可本机验证 | 要真正记 PASSED 仍需相应环境（GUI 窗口 smoke、CI 运行标志），本 ADR 不消解环境依赖 |

## Decision

采 C，边界如下：

1. **remote-ci 记录器**：新增 `MODLATTICE_GATE_REMOTE_CI=1` 门控块，仅当处于真实 CI（`GITHUB_ACTIONS=true`）时 `record remote-ci PASSED "run=… repo=… head=…"`；非 CI 显式 `record remote-ci BLOCKED`。CI 真实运行本身即该 job 的语义证据，本机无 remote 时保持 BLOCKED，绝不冒充。
2. **tauri-native-window 记录器**：新增 `MODLATTICE_GATE_TAURI_WINDOW=1` 门控块。仅当具备真实窗口 smoke 用例（`crates/modlattice-desktop/tests/native_window_smoke.rs` 存在）、tauri CLI 可用且宿主为带图形会话的桌面时，走 `run_step` 真跑并按退出码记录；否则显式 `record tauri-native-window BLOCKED "…不以 feature 编译冒充真实窗口"`。本 ADR 记录「建 smoke harness」为剩余实施项，未落地前该项恒 BLOCKED（诚实）。
3. **p0-environment 缺陷修正**：把 environment-check.py 调用改为捕获退出码而不让 `pipefail` 中断整条门禁，再按其 JSON 的 `status` 字段三态记录（PASSED/FAILED/BLOCKED）；FAILED 仍由末尾 `acceptance-manifest.py` 收敛为总门禁失败，不在此处 `exit`。
4. **不触碰**：`acceptance-manifest.json` 的 job 集合与 `required/external/conditional` 标记、`acceptance-manifest.py` 的判定映射与退出码语义、`test_acceptance_manifest.py` 既有断言（本变更不改变默认无记录⇒BLOCKED 行为，remote-ci 仍应出现在 blockers 直到真跑）。
5. **口径不变**：`acceptance.verdict=PASSED` 只是 `B12_VERIFIED` 的必要非充分项（还需对表九项未闭合列全空 + 4 external job 真 runner PASSED）；G3 属主计划轨道，本 ADR 不构成对 G3 或 MDP3-01~05 的任何放行。

## Rationale

把「总验收不可达 PASSED」的根因拆成设计缺口与环境缺口两类，是因为二者的正确修法截然不同：设计缺口应现在就修好（增加 fail-closed 记录入口，使门禁具备表达真跑结果的能力），环境缺口则只能通过具备条件的 runner 闭合、不可在本机伪造。选择补记录器而非降级，是为了让「PASSED」始终绑定一个真实执行事实——remote-ci 的 CI 运行、tauri 的窗口 smoke 退出码——这与 ARCH-015「不把选型/编译声明当验证」的既有硬约束一致，也保住了下游所有 VERIFIED 声明的可信度。

## Consequences

- check.sh 新增两个环境门控块 + 一处中断修正，属主计划轨道的门禁实施。
- 总验收在本机仍判 BLOCKED（缺 remote 运行 / 缺图形窗口 smoke / 缺 Linux / Node≠22），本 ADR 不改变本机结论，只移除「无论什么环境都无法翻绿」的死锁。
- 真正翻 PASSED 的前置转移为可登记的实施项：建 tauri native_window smoke harness、接入真实 remote/CI、备 Linux runner 与 Node 22。
- 若未来某环境确不可得，仍可按 D7/D8 流程另立「需 ADR 的门禁重分类」变更单，但那是**独立决策**，须逐 job 写明理由并保持可复算，本 ADR 不预授权降级。

- **可逆性**：可逆。本变更为 check.sh 追加 fail-closed 记录块与一处退出码处理，未删改任何判定语义与清单集合；撤除即净退，总验收回到「无记录⇒BLOCKED」。

## Risks

- R（假绿）：新增记录器若在无真实条件下被误开成 PASSED——由「仅真实环境标志/真实用例退出码才 PASSED，否则 BLOCKED」的 fail-closed 判定承接。
- R（越权放行 G3）：把「记录入口已修」误读成「总验收已过／G3 已开」——由第 5 条口径与主计划轨道约束承接；MODEL 轨道不得据此宣布 G3。
- R（规范冲突）：降级路径与 ARCH-015 §4.4 尾句冲突——本 ADR 明确不采降级，冲突面消解。

## 实施跟进（2026-12-23）

实施时发现同类缺口一处（不属上述四个 external job，但属同一「记录了却无人消费」形状）：

- **现象**：`modlattice/scripts/check.sh` 把 desktop Tauri feature 的单测记在 `desktop-feature-test` 键上，
  而 `acceptance-manifest.json` 无对应 job；`evaluate_jobs` 只按 job→step 映射取值，该结果因此完全不进
  总验收（`desktop-feature` 的 note 却已写着「编译/lint/单测」——声明覆盖面大于实际记录）。
- **采「并记录」而非「新增 job」**：clippy 与单测合并为**一条** `desktop-feature` 记录，任一步退出码非 0
  即记 FAILED 并中断门禁。理由：新增 job 会使同一 tracked steps 快照在新旧 manifest 下复算得不同计数
  （历史 42/6/8 的台账声明不再可复现），而合并保持 job 集合与计数不变——符合本 ADR 第 4 条「不触碰
  `acceptance-manifest.json` 的 job 集合」。
- **收紧而非放宽**：`PASSED` 的含义由「feature 编译/lint 已执行」变为「feature 编译/lint ＋单测均退出码 0」；
  未新增也未删减任何必需项。
- **同一条记录再收紧一次（对表 B12 实施项 6）**：`desktop-feature` 追加第三步文档检查
  （`RUSTDOCFLAGS="-D warnings" cargo doc --locked -p modlattice-desktop --features desktop --no-deps`），补上
  「`cargo doc --workspace` 只走默认 features，Tauri 树文档从不被 rustdoc 检」的残余缺口。此处只改
  `acceptance-manifest.json` 里该 job 的 **note 文本**（描述性字段），job 集合、`required`、判定语义与总验收
  计数均未变动；实测该树在 `-D warnings` 下干净（`DOC_EXIT=0`），故这一步是拦住未来退化而非放行存量。
- **防复发守卫**：`modlattice/scripts/tests/test_gate_step_keys.py` 把「每个记录键都要被 manifest 消费」
  固化为机器约束，并在 fixture 上自证该守卫能报红（含历史上那个孤儿键）。
- **自测（本 ADR 两个记录器入口的 fail-closed 卡口）**：`modlattice/scripts/tests/test_gate_recorders.py`（6 例）
  把 `check.sh` 里 `remote-ci`／`tauri-native-window` 那两小段 bash 抽出来**交给真实 bash 执行**，断言
  「开关不开⇒零记录、开而无真实前提⇒BLOCKED、`GITHUB_ACTIONS=true`⇒PASSED 且带 `run=/repo=/head=`」；
  配套变异注入：把 BLOCKED 改成 PASSED、以及在开关判定前抢记 PASSED 均报红（第三个变异在初版只截
  `if…fi` 时能溜，据此把抽取区间放宽到整小节并补全文扫描）。`test_acceptance_manifest.py` +2 例凑成
  正反一对：有真实 PASSED 记录的 external job 能把判定翻绿（否则本 ADR 的「补记录器」白做），而单宿主
  绿不得替未跑的平台说话。实测 `Ran 131 tests / OK`；`EXEC-446218f-19546-204658` 那轮 17 步无 FAILED。
- **一条前提实测更正**：路线图基线里写的「本机无 tauri CLI」不成立——复跑记录器前提时实测
  `command -v cargo-tauri` 有值（`~/.cargo/bin/cargo-tauri`）。故第 2 条列出的三个条件里，当前真实缺的只有
  「`native_window_smoke.rs` 存在」（本 ADR 已登记为剩余实施项）与「图形会话真跑」两项，**不是缺工具**；
  harness 落地前 `tauri-native-window` 仍诚实记 BLOCKED。
- **实测**：`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → `CHECK_SH_EXIT=0`；steps 由 18 行降为
  17 行（16 PASSED + 1 BLOCKED，无 FAILED、无孤儿键）；`cargo test --workspace` 仍 2400 passed；快照
  `modlattice/docs/implementation/acceptance/steps-macos-arm64-20261222T201841Z-e93d1dd.tsv` 独立复算得同一
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}` 且 `ACC_EXIT=2`；运行身份 `EXEC-e93d1dd-80619-201325`。
- **可逆性**：仍可逆——撤除即把单测拆回独立步骤，但会重新引入一个不被消费的键（守卫用例会据此报红）。

### 追加（同日第二轮）：记录器有实现但无触发入口——「能算但没人触发」

上一节关掉的是「记录了却无人消费」；本轮实测发现同一门禁里还留着一个**反向形状**的缺口：

- **残余缺口**：`MODLATTICE_GATE_REMOTE_CI`／`MODLATTICE_GATE_TAURI_WINDOW` 两个开关在全仓只出现于
  `modlattice/scripts/check.sh` 与其自测 `test_gate_recorders.py`，`.github/workflows/ci.yml` **从不设置**它们。
  于是即使真 runner 具备条件（Actions 自带 `GITHUB_ACTIONS=true`、macOS job 有图形会话），那两条记录仍是
  `NOT_RECORDED`→BLOCKED：本 ADR「让总验收在数学上可达」的目标实际未被解除，只是把判定器修好了而没人按下开关。
- **修法（入口 + 可审计的触发面）**：`ci.yml` 增设**开关消费矩阵**注释块，把 9 个 `MODLATTICE_(GATE|REQUIRE)_*`
  开关逐条登记为 `job: <名>`／`no-runner:`／`internal:`（6/2/1），并给 `check` job 设 `MODLATTICE_GATE_REMOTE_CI: "1"`、
  给 `desktop-native` job 增设 `MODLATTICE_GATE_TAURI_WINDOW: "1"`。两个 `no-runner` 项是**故意不设入口**：
  `MODLATTICE_REQUIRE_P0_ENV` 在本机真跑预检实测 `status=BLOCKED`／退出码 1（`node22` BLOCKED、`linux_bwrap_namespace_mount`
  BLOCKED、`tauri_native_window` NOT_EXECUTED）；且在 `cargo` 存在但未装 `cargo-tauri` 的 runner 上，子探针跑的是
  `cargo tauri --version`——实测缺子命令时退出码 101，`environment-check.py:31` 据此记 **FAILED**（而非 `:27` 的
  「工具不可用 → BLOCKED」，那条只在 `cargo` 本体缺失时命中），于是开它会先把核心门禁压红而不是翻绿；
  `MODLATTICE_GATE_FV_BENCH` 因基准三轮实测不可复现（见 `B12-evidence.md`）——理由写在矩阵里，
  由测试断言「非 job 类开关不得出现在任何 job env 且理由文本 ≥20 字符」。
- **防复发守卫**：`modlattice/scripts/tests/test_ci_workflow_switches.py`（10 例）解析 `ci.yml` 原文与 YAML 结构，
  断言脚本消费集与矩阵登记集**双向相等**（漏登记与拼写漂移都报红）、`job:` 声明的 job 等于实际设该 env 的 job、
  以及每个跑 `check.sh` 的 job 都必须带 `python3 scripts/steps-snapshot.py` 步骤且 artifact 收
  `modlattice/docs/implementation/acceptance/`。
- **阶段 3「聚合」工具落地**：新增 `modlattice/scripts/steps-snapshot.py`（命名即身份
  `steps-<host>-<UTC stamp>-<commit>.tsv`；commit 在 `RUN-LEDGER.md` 无行、steps 为空或同键互斥状态均拒绝入档；
  同名异内容无 `--force` 拒绝覆盖；自动维护 `modlattice/docs/implementation/acceptance/INDEX.md` 同一文件只占一行）
  与 `modlattice/scripts/steps-merge.py`（针对 `acceptance-manifest.py::parse_steps` 同键**静默取末条**的陷阱：
  合并产物每 key 单条且 detail 带 `host=/commit=`，同键异状态判为冲突→退出 2 且**不落盘**，`--resolve` 必须配
  `--note` 且裁决状态属于候选集，execution_id 查不到写 `exec=?` 而不编造）。两脚本对命名的理解由
  `test_steps_merge.py::test_names_emitted_by_snapshot_script_are_parseable` 交叉锁死（该用例首轮即抓到
  `host_id()` 产 `linux-x86_64` 而被合并器判非法的漂移）。
- **实测**：`Ran 169 tests / OK`（基线 131，本轮 +10 开关守卫 +16 快照 +12 合并）；
  `MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **`CHECK_SH_EXIT=0`**，17 行 = 16 PASSED +
  `fv-bench` BLOCKED、无 FAILED，`cargo test --workspace` 2400 passed，运行身份 `EXEC-a83dbc6-49849-230632`；
  本轮快照 `modlattice/docs/implementation/acceptance/steps-macos-arm64-20261222T230927Z-a83dbc6.tsv` 是
  **由 `steps-snapshot.py` 自己产出**（身份反查与命名校验现场执行），`acceptance-manifest.py --steps <绝对路径>`
  独立复算仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`ACC_EXIT=2`、`OPEN_LEGACY` 0 次。
- **边界（不把静态可达冒充远端实测）**：本批**没有任何一份证据来自 GitHub Actions**——仓库无 remote、未推送，
  `yaml.safe_load` 解析通过只证明 workflow 文件语义合法，不证明那些 job 真跑绿。因此 `remote-ci`／
  `tauri-native-window`／`linux-sandbox`／`node22-browser-baseline` 四项**仍为 BLOCKED**，本 ADR 的分级闭合口径不变；
  本轮改的是「等外部 runner 就位时无需再改门禁」，而非「外部条件已满足」。
- **可逆性**：两个新 env 均可逐行删除，删后对应记录回到 `NOT_RECORDED`（守卫用例会因消费矩阵仍登记该开关而报红，
  提醒同步改矩阵）；两个新脚本不在 `check.sh` 主链上，仅由 CI 步骤与自测调用，撤除不影响现有门禁退出码。

### 追加（同日第三轮）：第 3 条只做了代码，而预检里还藏着一个「写死到永不可翻绿」

本轮把本 ADR 第 3 条（p0-environment 缺陷修正）从「已改代码」推到「已执行验证」，并发现同一行计划要求的
另一半（`environment-check.py:85-87` 写死项改真实探测）**实际未做**：

- **实施状态更正**：第 3 条的 pipefail 修正确有其文，但行为从未被跑过；现补
  `modlattice/scripts/tests/test_gate_recorders.py::P0EnvironmentRecorderTests`（7 例）——把该小节抽出来交给
  真实 bash 执行，只桩 `environment-check.py`，逐态断言「不开零记录／非零退出不点断门禁（＋哨兵行）／
  FAILED 不降级／全绿才 PASSED／读不到 JSON 记 UNKNOWN 不冒充通过」。其中「自称 PASSED 却退出码非 0」
  一例首轮即红：旧写法只看 JSON，不看退出码 → 已在 `check.sh` 补上两者交叉印证（矛盾时记 FAILED）。
- **新发现的设计缺口**：`tauri_native_window` 曾被**无条件 append NOT_EXECUTED**，与图形会话是否存在无关 →
  预检自身没有 PASSED 分支，`p0-environment` 即使在具备 harness ＋真窗口的机器上也不可能翻绿。这与上一节
  「记录器有实现但无触发入口」同族（只是位置在预检）。现改为 `tauri_window_probe()`：harness／CLI／图形会话
  三层前提逐项实查并在 `reason` 里点名缺哪一项；前提齐备但未开 `MODLATTICE_GATE_TAURI_WINDOW` 仍记
  NOT_EXECUTED 且**不调任何命令**（预检无权擅自弹用户桌面窗口）；开了才真跑与 `check.sh` 记录器逐字对齐的
  smoke 命令并按退出码报告。配套 `test_environment_check.py::TauriWindowProbeTests`（9 例，含 16 组合全扇扫
  「PASSED 必伴随真实调用」）；变异负控：把探针改回写死 NOT_EXECUTED → `overall_status` 那条用例报红。
- **一条推测被实测推翻**：上一节曾写「缺 tauri CLI 记 BLOCKED 而非 FAILED」。错：子探针跑的是
  `cargo tauri --version`，子命令缺失时实测退出码 **101** → 按 `environment-check.py:31` 记 **FAILED**；
  `:27` 的「工具不可用→BLOCKED」只在 `cargo` 本体缺失时命中。开关矩阵与本 ADR 的描述已按实测回改。
- **实测**：`MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` →
  **`CHECK_SH_EXIT=0`**；steps 18 行 = 16 PASSED ＋ 2 BLOCKED（`p0-environment`、`fv-bench`）且无 FAILED，
  `p0-environment` 行带真实回读的 `status=BLOCKED`；`Ran 185 tests / OK`；快照
  `modlattice/docs/implementation/acceptance/steps-macos-arm64-20261223T004112Z-1c39a18.tsv`（身份
  `EXEC-1c39a18-85244-003852`）独立复算仍 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`ACC_EXIT=2`。即开不开
  P0 开关不改总验收计数（conditional job 无记录与记录 BLOCKED 同样落 BLOCKED），本批未压红也未伪造。
- **边界与可逆性**：`p0-environment` 仍 BLOCKED（node22／bwrap／真窗口三项真实缺）；本批只消除「任何环境都
  不可能翻绿」的写死，不声称任何外部条件已满足；未建 `native_window_smoke.rs`（← 该句已被同日第四轮推翻：
  harness 当时确实一行未写，现已入库，见下节）、未弹过窗口（需用户许可）；
  要回退只需把探针改回直接 append 并删守卫，但那会重新造成预检无 PASSED 路径（用例会据此报红）。

### 追加（同日第四轮）：harness 已落地；上一轮「缺 tauri CLI → 101／FAILED」在现树上不再成立

- **实施状态更正（本 ADR 第 4 项缺口）**：`crates/modlattice-desktop/tests/native_window_smoke.rs` 与
  `src/smoke.rs` 装配已入库（`f85c264`）。此前它不是「写了未跑」而是**完全没写** ——
  `crates/modlattice-desktop/tests/` 目录都不存在（`ls` 报 No such file or directory）。真窗口链五步
  （created／sized／visible／title／closed）由 `--native-window-smoke` 旗标触发，在主线程装配 app、
  后台线程观测并按结果给退出码；macOS 的 NSWindow 事件循环必须在主线程跑，故不能把这套装配搬进
  `#[test]`，用例只跑真子进程并按 `SMOKE` 协议行＋退出码判定。
- **现树推翻上一轮的一条结论（就地加注，不静默删改）**：`:168-170` 写「`cargo tauri --version` 子命令
  缺失实测退出码 101 → FAILED」。本轮实测本机 `command -v cargo-tauri` 有值、`cargo tauri --version` 退
  **0**（`tauri-cli 2.12.3`），预检现场输出 `tauri_cli_detected PASSED` → 那个 101 分支只在缺 CLI 的宿主
  成立，本机 CLI 前提**已满足**，不得再据它认为真窗口仍卡在 CLI 上。`tauri_native_window` 的 `reason`
  也随之从「缺 harness／缺 CLI」变为「真窗口前提已齐但未开 `MODLATTICE_GATE_TAURI_WINDOW`」。
- **本批新引出的假绿通道与两处守卫缺陷（均拿变异注入实测）**：
  ① `#[ignore]` 用例漏了 `-- --ignored` 时 cargo 以「0 passed; 1 ignored」退 0 → `check.sh` 在退出码之外
     还须核到真实执行行，否则 `return 3`（变异 M2：去掉该校验 → 记录器把 0 executed 记成 PASSED，用例红）；
  ② 去掉 `WINDOW_SMOKE` 的 `--ignored`（变异 M1）→ 共存守卫
     `test_ignored_harness_and_explicit_ignore_flag_go_together` 红；
  ③ 去掉 harness 的 `#[ignore]`（变异 M3）**首轮未被抓到**：原断言只查 `#[ignore` 子串，而该文件的文档
     注释里就写着这个词 → 子串恒真、跳屏防御形同虚设。已改为锚「行首属性紧跟该用例 `fn`」，
     M3 重放后 2 例判红（`failures=2`）。
  另修一处既有缺陷：`test_gate_recorders.py` 的 `MODLATTICE_ROOT` 实为 `scripts/`，旧
  `MODLATTICE_ROOT / "crates/…"` 永不存在 → 旧 `host_ready` 恒假，「harness 已落库 ⇒ 必须真跑」那条
  分支从未被守卫覆盖过。
- **实测**：`cargo test -p modlattice-desktop --features desktop --test native_window_smoke` →
  `3 passed; 0 failed; 1 ignored`（退 0，**未弹任何窗口**）；`-- --ignored --list` → 1 test；带／不带
  desktop feature 的 `cargo check` 均退 0；`cargo clippy --all-targets -- -D warnings` 退 0；
  `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` → `Ran 213 tests / OK`；
  `python3 scripts/environment-check.py` → `tauri_cli_detected PASSED`、`tauri_native_window NOT_EXECUTED`、
  总状态仍 BLOCKED（ENV_EXIT=1）。
- **边界与可逆性**：本批**没有**跑 `-- --ignored`，未弹用户桌面窗口；`tauri-native-window` 仍只能由
  「用户显式许可 ＋ `MODLATTICE_GATE_TAURI_WINDOW=1`」翻绿，总验收计数不因本批改变。要回退只需删
  harness 与记录块的执行行校验，但那会重新造成「默认门禁在开发者桌面弹窗口」与「0 executed 冒充
  窗口验过」。

### 追加（同日第五轮）：聚合侧也是同型缺口——合并规则无人调，终判只能单轮算

- **残余缺口**：第二轮已把「每个跑 `check.sh` 的 job 必须快照」写成硬约束，但对表主计划阶段 3 下半句时发现：
  `modlattice/scripts/steps-merge.py` 在基线 `c97611e` 上只有 7 处注释／文档／自测引用，**零个执行入口**；
  `ci.yml` 无消费各 job artifact 的 job。`acceptance-manifest.py` 并不是无人跑（`check.sh:251` 每轮会
  对单宿主 steps 终判一次），而是**多 runner 那一份合并结果从来不会被产生**——所以本 ADR 追求的
  「总验收可达」在跨环境维度上仍不可判定。
- **修法**：新增 `modlattice/scripts/steps-aggregate.py`（收集 → 合并 → 终判 → 回读，退出码全透传；
  绝对路径强制、同产出目录同 host 取新、跨 commit 需书面理由、`--require-passed` 同时断言
  `verdict=PASSED` 与 `exit_code=0`）与 `ci.yml` 的 `gate-aggregate` job（`needs` 四个产记录 job、
  `if: always()`、pattern `gate-*` ＋ `evidence-*` 覆盖全部 record producer、无 `continue-on-error`、
  不预置 `--resolve`／`--mixed-commits-ok`）。
- **实现中被实测推翻的两处**：① 首版按**全局 host** 取新——CI 同一 OS 跑多个 job 且 `host_id()`
  由平台推导同名，会把别的 job 刚产的记录当陈旧丢弃（错的是一个与目标相反的方向：不是放宽而是误删
  证据），已改为「目录＋host」分组＋递归收集并补两条多 job 夹具用例；② 首版对命名不合的早期快照
  一律 raise，会使工具在真数据上直接不可用（tracked 目录里确实有规则建立前的文件），已改为
  「可见地排除」。
- **守卫与变异**：`test_steps_aggregate.py` 16 例（走真实子进程退出码）＋ `test_ci_workflow_switches.py`
  10 → 16 例；13 个变异（7 个改聚合脚本、6 个改 `ci.yml`）逐个命中对应用例，详见
  `modlattice/docs/implementation/B12-evidence.md` 「阶段 3 聚合的另一半」节。
- **实测**：真数据实跑 `AGGREGATE_EXIT=2`（18 keys、`verdict=BLOCKED`、`exit_code=2`，如实非零而非洗绿）；
  `Ran 235 tests / OK`（基线 213）。
- **边界与可逆性**：本批同样**没拿到任何 GitHub Actions 证据**（无 remote、未 push）；接线只保证
  「真 runner 就位时无需再改门禁」。删除 `gate-aggregate` job 与 `steps-aggregate.py` 即可回退，
  但会重新回到「谁都能手 cat 三份 steps 自称多环境已验」的状态。

## Validation Evidence

本 ADR 为门禁治理决策记录，PROPOSED 待实施证据齐备后由决策负责人推进；建档时机器校验如下：

- 缺口复核入口（本机可只读复算）：`modlattice/scripts/acceptance-manifest.py`（判定 `:115-140`）、`modlattice/scripts/acceptance-manifest.json`（`:30-33` 四 external job）、`modlattice/scripts/check.sh`（tauri/remote 无记录分支、`:39-42` p0 中断）、`modlattice/scripts/environment-check.py`（`:85-87` 写死项）。
  上述四项缺口的实施状态逐条见「实施跟进」四节：记录器已补且有真实消费入口、p0 中断已修并按三态记录、
  写死项已改为 `tauri_window_probe` 真实判定、`native_window_smoke.rs` harness 已入库（仅余真跑：需用户
  图形会话许可与显式开关）。
- 机器校验：本 ADR 建档后实跑 `python3 poc/scripts/xref-check.py` 须仍退出 0（PROPOSED 不触发 ACCEPTED 证据报告硬校验）。
- 关联登记：`docs/adr/RISK-LEDGER.md`（B12-T7b 条目）。

## Related Documents

MLT-ARCH-015（§4.2/§4.3/§4.4）、MLT-IMPL-02 §11/§12、MLT-ADR-015（Linux＋bwrap Worker，实测 BLOCKED 的同构先例）、MLT-ADR-014（存储口径）、MLT-ADR-029/030（MODEL 轨道 G3 侧对齐）、主计划 §五 B12、`modlattice/docs/implementation/B12-evidence.md`。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
