# MDP3 证据：MODEL-P3 准入核验（MDP3-06）与 G3 解锁路线图

- execution_id：`EXEC-e9addb3-57303-205213`（沿用 MDP0/MDP1/MDP2 形制：HEAD + 生成进程号 + UTC 时刻合成，**不写入 RUN-LEDGER.md**）
- timestamp：`2026-12-22`
- 基线 commit：`e9addb3`（MODEL-P2[06/6]；`git remote -v` 为空 → **禁以 CI 名义宣称通过**）
- 本卡：`MDP3-06`（G3 准入核验，计划 §6 内唯一 `依赖=无` 的 P3 卡）；本阶段 **docs-only，零代码、零 crate、不动 MDP3-01~05**
- 唯一门禁：`python3 poc/scripts/xref-check.py` → 落盘前 **EXIT=0 / 检查 39 文件**；本轮收尾后仍 **EXIT=0 / 检查 39 文件**
- 扫描面声明：**本文件不在 `xref-check.py` 的引用扫描面内**（该脚本仅扫 `docs/plans/*.md` + ADR-025/026 的 `MLT-FV…§` 面，`modlattice/docs/implementation/*.md` 不在任何 glob 面）。故本文件引用一律以「文件路径 + 章节名 / 常量名 / 断言函数名」表达，有效性靠计划附录 B B1 本地自检兜底，**不宣称「门禁已校验」**。

## 0. 诚实门槛（最高优先）

> **本核验不等于 G3 已开闸；本核验不等于以 xref 绿代替验收。** MDP3-06 的交付物是「对 G3 两条件的可证伪取证 + 如实结论」，其结论当前为 **BLOCKED**。`xref EXIT=0 / 39 文件` 仅证明「未破坏既有报告集↔行集双向相等」，与 G3 是否开闸**无关**。严禁把「门禁绿 / check.sh 六步全绿 / A6 闭合」读成「阶段 8 VERIFIED / G3 已开」。

## 1. 环境指纹

| 项 | 值 |
|---|---|
| os / arch | Darwin 25.6.0 / arm64 |
| ncpu / mem | 8 / 17179869184 B |
| python | 3.14.3 |
| HEAD | e9addb3 |
| 计划文档 sha256（本轮开工基线） | `2e9f5daa7d2419310c4a2ce8154d1a833d95ab4e3f27459d013f7c99e1621ed1` |
| 状态基线 | NOT_STARTED=33 / IN_PROGRESS=1 / VERIFIED=30 / 待定=9 / CH-MODEL 现至 004 |

## 2. G3 精确开闸谓词（可复算布尔式）

```
G3_open := P0_closed ∧ P1_closed ∧ P2_closed ∧ Phase8_VERIFIED
  P0_closed       := ∀c∈{MDP0-01..MDP0-08}: status(c)=VERIFIED   // 现 FALSE：MDP0-07=IN_PROGRESS
  P1_closed       := ∀c∈{MDP1-01..MDP1-07}: status(c)=VERIFIED   // TRUE
  P2_closed       := ∀c∈{MDP2-01..MDP2-07}: status(c)=VERIFIED   // TRUE
  Phase8_VERIFIED := B11_done ∧ B12_VERIFIED ∧ M8_done           // 现 FALSE：三者皆未达
  B12_VERIFIED    := acceptance-manifest.verdict=PASSED
                     ∧ B12 对表九项「未闭合部分」列全空
                     ∧ 4 个 external:true job 在真实 runner 上 PASSED

求值：G3_open = FALSE → BLOCKED
```

## 3. 逐子条件四列取证表（取证方法 / 当前实测值 / 判定 / 判据红线）

| 子条件 | 取证方法 | 当前实测值 | 判定 | 判据红线 |
|---|---|---|---|---|
| (a1) P0_closed | 读计划 §3 任务卡表 `MDP0-07` 状态列 + `MDP0-evidence.md §1`（逐卡表）+ §12.2 D1~D8 责任人列 | `MDP0-07`=**IN_PROGRESS**；§12.2 D1~D8 责任人 **8 格全「待定」** | **FALSE** | 结论非空 ≠ 责任人到位；判据「无『待定』」未正面达成不得判绿（§14） |
| (a2) P1_closed | 读计划 §4 六列状态 + `MDP1-evidence.md` 逐卡 | MDP1-01~07 全 VERIFIED | **TRUE** | G2 解除 ≠ G3 解除（计划 §4 Exit 明示 P3 仍受 G3） |
| (a3) P2_closed | 读计划 §5 六列状态 + `MDP2-evidence.md §3/§0` | MDP2-01~07 全 VERIFIED | **TRUE** | `xref EXIT=0` 不构成 P2 验收（MDP2 §0）；本处仅取「卡已 VERIFIED」这一事实 |
| (b1) B11_done | 读主计划 `Modlattice 分阶段实现计划.md` B11 行 + `B11-evidence.md` 顶部 | 「B11 整批仍未完成」；三切片已交付、主流程浏览器端到端回读与 Tauri 窗口缺 | **FALSE** | 「§A 三项已交付」≠「B11 整批 VERIFIED」 |
| (b2) B12_VERIFIED | 读 `B12-evidence.md` 顶部状态横幅 **+ 命令级实测**：只读跑 `python3 scripts/acceptance-manifest.py`（无 `--write`，不落 `steps.tsv`）；`external:true` 必需 job 取自 `scripts/acceptance-manifest.json` | 横幅「B12 整批**未开始**，M8 未达成」（仅 B12-0 治理对齐）；**命令实测** `总验收判定：BLOCKED / 退出码 2`，4 个 `external:true` job（linux-sandbox / tauri-native-window / node22-browser-baseline / remote-ci）**全部 `[BLOCKED]`**、核心 16 job `NOT_RECORDED`［原始输出:`_raw/mdp3-acceptance-verdict.txt`（gitignored，可复算）］ | **FALSE** | 本机核心六步全绿 ≠ 总验收 PASSED；B12-0 完成 ≠ B12 VERIFIED；`verdict=PASSED` 是 B12_VERIFIED 的硬前置，实测 BLOCKED 直接证伪［**2026-12-23 加注**：本行引的横幅原文与「核心 16 job `NOT_RECORDED`」均为当时现场；横幅措词已订正为「未达 VERIFIED」（`B12-evidence.md:1-6` 及其末节「横幅措词订正的现场」），现值复算为 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`／`ACC_EXIT=2`，无记录的 step 只剩 4 个外部项——**两句都不改本行 FALSE**］ |
| (b3) M8_done | 读 `M8-evidence.md` 顶部状态横幅 + 残余五项 | 「A6 已闭合 ≠ M8 已达成 ≠ B12 可判 VERIFIED」——仅 A6 出口判据闭合 | **FALSE** | 单出口项闭合不得聚合为里程碑达成 |

**证据路径可 ls 性**（判据字面要求）：`ls modlattice/docs/implementation/{B11,B12,M8,F7}-evidence.md` 全命中——即「阶段 8 相关证据路径」存在，但其内容**证明的是「未达 VERIFIED」**，非「已 VERIFIED」。故 MDP3-06 正向判据（「阶段 8 VERIFIED 的证据路径可 ls」中的 VERIFIED 语义）**不成立**。

**一处文档漂移登记**：主计划 B12 行措辞为「未达 VERIFIED，但已不再是未开始」，而 `B12-evidence.md` 横幅为「B12 整批未开始」——两者在「是否已开始」上口径不一，但**一致判定 B12 未达 VERIFIED**。准入结论以证据文件横幅为准（更保守），漂移本身不改判定。

> **该漂移已于 2026-12-23 消解（不回写本段原文）**：证据侧核实后确认主计划那句才是符合事实的——`B12-evidence.md` 已有 33 个 `## ` 节（含 A4～A7、B12-T1／T2／T3／T3b 与阶段 2 的 C1／C2／C4／C5／C6／C7／C8／C9，15 个提交号逐个以 `git cat-file -e` 核实存在），而「整批未开始」是 B12-0 当日的陈旧措词。现把该横幅与标题据实订正为「未达 VERIFIED」并附现场，两侧口径趋于一致；**准入结论不变**：`B12_VERIFIED` 仍 FALSE，且现在更直接地由 `verdict=BLOCKED`／`ACC_EXIT=2` 支撑，不再依赖一句误述。

## 4. 可证伪总结论

> **G3 = 条件(a) ∧ 条件(b) = FALSE ∧ FALSE = FALSE → G3 未开闸（BLOCKED）。**
> 依计划 §2.1 / §15 可裁剪声明 / MDL-R-02：MODEL-P3~P7 在 G3 未开闸前整体不得启动。**MDP3-01~05 保持 NOT_STARTED，本轨道零代码零 crate。**

**本卡 MDP3-06 状态取 IN_PROGRESS 而非 VERIFIED**：核验动作已执行、结论已落（→ 不再 NOT_STARTED），但该卡正向判据「阶段 8 VERIFIED 证据可 ls」当前不可满足（→ 不得 VERIFIED）。置 VERIFIED 即暗示门已开，违 §14「结论不得超出证据范围」与「UNKNOWN 不得冒充能力」。故：
- **本轮交付后**：`MDP3-06 = IN_PROGRESS`（计划 §6）。
- **反证触发条件**（使本结论可被未来证据证伪）：当且仅当 ① `B12-evidence.md` 状态横幅改判 VERIFIED 且 `M8-evidence.md` 横幅撤除「未达成」声明、且 4 external job 有真实 runner 记录；② 计划 §12.2 D1~D8 无「待定」且 `MDP0-07=VERIFIED`——两条件同时满足时，§3 各子条件判定应翻 TRUE、本卡方翻 VERIFIED、`MDP3-01` 方可启动。

## 5. G3 解锁路线图

### B1 — MODEL 轨道内闭合 MDP0-07（条件(b) 唯一可自闭项）

> **硬阻塞（本轮未执行）**：需外部提供 8 个责任人（见 §6）。无此输入则 MDP0-07 保持 IN_PROGRESS、条件(b) 不可闭合——诚实优先于凑 VERIFIED。**闭合 MDP0-07 单独满足条件(b)，但条件(a) 属主计划轨道（见 B2），故 B1 完成 ≠ G3 开闸。**

步骤（拿到责任人后执行）：
1. **采集角色**：D1 / D2 / D5 / D6 / D7 / D8 → 治理或决策负责人（涉 §12.3 G1、MC-01/02/03/17、D7/D8 门禁变更单）；D3 / D4 → 架构或建模负责人（涉 `MLT-04-02 §13` 边界、`architecture.rs` / `deps-check.py` 落点、MC-06/07）。
2. **填格**：计划 §12.2「责任人」列 8 格（**结论 / 关联 / 关闭时点 / 拍板项 四列零改动**）。
3. **互指**（满足 MDP0-07 判据「与 MC 行关闭时点互指」）：D1↔MC-04、D2↔MC-01、D3↔MC-06、D4↔MC-07、D5↔MC-02、D6↔MC-03/MC-17、D7/D8↔无 MC（关闭时点 MODEL-P0）——使 §12.2「关联」列与 §12.1 对应 MC 行「关闭时点」双向对齐。
4. **翻状态**：计划 §3 `MDP0-07` `IN_PROGRESS → VERIFIED`（−3 B）；同步 `MDP0-evidence.md §1/§6`（清除「责任人待定」缺口行、重算其头部 SHA-256 与 wc）。
5. **变更记录**：附录 A 追加 `CH-MODEL-006` 或并入本轮 `CH-MODEL-005`（依责任人登记是否同刀）。
6. **预算对冲**：正文仅剩 3 B 余量（见 §7）。填名 + CH 行净增须以「压叙述型长句为指针句」对冲，**严禁削减任务卡判据/验收单元格**；定稿前 `wc -c ≤ 56,320` 实测。
7. **门禁两跑**：改动前后各跑 `xref-check.py`，两次 EXIT=0 且 39 计数不变（填名/翻状态不含 `MLT-FV…§` 模式）。
- **连带评估（非必做）**：§12.3 G1「条件闭合」前置=「决策负责人登记」（与 ADR-029/030 的「决策负责人=待定」同源，见 MDP0-evidence §6）。登记后须决定是否同步把 ADR-029/030 由 PROPOSED→ACCEPTED（触发计划 §13.1 三处同 commit：ADR 文件 + `docs/adr/index.md` + `MLT-ARCH-015 §4.4`）。若本轮只登记不转 ACCEPTED，则 G1 仍条件闭合，须在此如实写明。

### B2 — 阶段 8 → VERIFIED 的残余清单（主计划轨道，本轨道仅指针登记）

> 条件(a) 属产品主链，**MODEL 轨道无权代做、不得据以提前排 MDP3-01~05**。以下逐条指向既有证据文件，不抄正文、不改主计划给任一项标 VERIFIED。

**实施项（本机可推进，owner=主计划）**：
- A7 残余①：REST 发布写侧端点 `POST /prototypes/{id}/publications`（现仅仓库端口 `publish_version`）［证据:`B11-evidence.md`「A7 残余」节］
- A7 残余②：包正文入内容寻址/受控内容接口（现 `package_ref` 为本地相对路径）［同上］
- A6 残余①：GP-E01~18 经 E2E 链调用 `EvidenceRepository::register` 入平台 `execution_evidence` 表［证据:`B12-evidence.md` 对表节、`M8-evidence.md` 残余］
- 测试夹具一次性目录唯一性收敛为共享夹具［证据:`B12-evidence.md`］
- B12-T1 残余：标签增量接入 phase4 渲染链后验「带新标签工程仍跑对旧 GT」［证据:`B12-evidence.md` T-1 残余］
- B11 §1：主流程浏览器端到端回读接线（workbench 读侧端点 Playwright）［证据:`B11-evidence.md` 顶部边界］

**环境阻塞项（B 组，本机不可闭合）**：`linux-sandbox`（bwrap，需 Linux runner）、`tauri-native-window`（需图形会话）、`node22-browser-baseline`（本机 Node v24）、`remote-ci`（无 git remote，从未运行）——四者均 `acceptance-manifest.json` 的 `external:true` 必需 job。

**关键路径（诚实红线）**：只要上述 4 个 external job 未被真实 runner 记录，`acceptance-manifest.py` 恒判 **BLOCKED（退出码 2）** → `B12_VERIFIED` 恒 FALSE → **G3 恒关**。**本轮已命令级实测坐实**（只读跑、无 `--write`）：verdict=BLOCKED / 退出码 2，`external:true` 四 job 全 `[BLOCKED]`（见 §3(b2)、`_raw/mdp3-acceptance-verdict.txt`）——故该关键路径为**实测事实而非推断**。开闸须二选一：(i) 在具备 Linux / 图形会话 / Node22 / remote 的环境真跑 `check.sh` 并落 `target/gate/steps.tsv`；或 (ii) 走一次**需 ADR 的门禁变更**把 external job 重分类（属 D7/D8 类门禁变更单）。两者皆回主计划轨道，**MODEL 轨道不得单方面开闸**。

## 6. 需用户拍板 / 提供的输入（执行前硬阻塞）

1. **D1~D8 的 8 个责任人姓名/角色**（B1 步骤 1~2 前置；无则 MDP0-07 维持 IN_PROGRESS，仅出路线图不翻状态）。
2. **ADR-029/030 是否随责任人登记同步转 ACCEPTED**（影响计划 §13.1 三处同 commit 联动）。
3. **是否授权跑写状态的验收链**：本轮**仅以只读方式**调 `acceptance-manifest.py`（无 `--write`，已验 `target/gate/steps.tsv` 未生成、`git status` 不变）取实时 verdict=BLOCKED 以强化 §3(b2)；**未跑 `check.sh`**（该链会写 `target/gate/steps.tsv`，属改状态动作，仍待授权）。只读取证不改结论。
4. **MDP3-06 状态取向**：本轮取 IN_PROGRESS（推荐）；`BLOCKED` 为语义等价替代（达 VERIFIED 被上游 G3 阻塞），两者皆不宣称 G3 已开。

## 7. 预算与纪律

- **计划文档字节账**：本轮开工基线 `583 行 / 56,317 B`（cap ≤700 行 / ≤56,320 B，口径先例 MDP0-evidence §7.5）→ **余 3 B**。§6 MDP3-06 `NOT_STARTED→IN_PROGRESS` 逐字符等长（11→11，0 B）；附录 A 追加 `CH-MODEL-005` 净增须以 §1/§5 叙述型长句压缩对冲至 ≤56,320。**压缩只压叙述、不压验收判据**（计划 §1.5 第 1 条）。
- **本文件不进 xref 扫描面**：`MDP3-evidence.md` 落 `modlattice/docs/implementation/`，xref 文件计数恒 39；计划正文本轮改动只动状态列 + 附录 A，不新增任何 `MLT-FV…§` 引用（避免误入 FV § 面变红，计划 §1.5 第 6 条 / MDL-R-12）。
- **附录 B B4**：`CH-MODEL-005` 定义于附录 A，定义行即计入 used（先例 MDP1-evidence §8），defined==used 不破。
- **不做清单遵守**：未新建 crate/代码；未改 `Modlattice 分阶段实现计划.md`、`B11/B12/M8-evidence.md`、`RISK-LEDGER.md`、`poc/scripts/xref-check.py`、`modlattice/scripts/*`、两个 `Cargo.toml`、`docs/model/*`；未实现 MDP3-01~05；未代主计划给阶段 8 任一项标 VERIFIED；未以门禁绿宣称 G3 开闸。

## 8. 落盘前后 xref 与净退

- 落盘前基线：`xref EXIT=0 / 39 文件`（见文首）。
- 本轮计划本体改动（§6 翻卡 + 附录 A + 对冲压缩）后复跑：`xref EXIT=0 / 39 文件`（不变，实测记录于 §8 运行日志）。
- **净退方式**：本轮全部改动＝`modlattice/docs/implementation/MDP3-evidence.md`（新增，`git rm` 即净退）＋计划文档单刀（`git revert` 即回退）。净退后：`MDP3-evidence.md` 不存在、`grep 'MDP3-06' 计划` 状态回 NOT_STARTED、`grep CH-MODEL-005 计划` 空、xref 仍 EXIT=0 / 39 文件。每刀独立可退，对 MODEL-P0/P1/P2 已入库链零影响。

## 9. 复核更新（同日晚些：闭合 MDP0-07 后的 G3 重估）

> 本节为 §2~§4 取证（绑定开工基线 `e9addb3`）之后的**追加复核**，不回写原快照——原 §3 各实测值在其取证时点为真。当前状态基线计划 sha256 已推进至 `30648aa9…`。

**变化事实**（依计划 §5 B1 路线图执行，非本轨道外的动作）：
- §12.2 D1~D8 责任人 8 格由「待定」补签为「项目负责人」（单人项目：治理上「责任人」指对决策签字的 owner，非编制人数，8 格同一人为合法登记）。
- 计划 §3 `MDP0-07` `IN_PROGRESS → VERIFIED`（正向判据「无『待定』+ 结论齐备 + 与 MC 行关闭时点互指」正面达成）；§3 P0 八卡现全 VERIFIED。
- MLT-ADR-029/030 由 `PROPOSED → ACCEPTED`（四处同 commit：ADR 文件 + `docs/adr/index.md` 主表/逐条表 + `MLT-ARCH-015` §4.4）；计划 §12.3 G1 由「条件闭合」升级为「已闭合」。
- 附录 A 追加 `CH-MODEL-006`。

**G3 谓词重估**（对照 §2）：
- 条件(b) `P0_closed ∧ P1_closed ∧ P2_closed`：P0 现全 VERIFIED → 条件(b) = **TRUE**（原 FALSE）。
- 条件(a) `Phase8_VERIFIED`（B11_done ∧ B12_VERIFIED ∧ M8_done）：**仍 FALSE** —— `acceptance-manifest.py` 只读实测 verdict=BLOCKED/退出码 2（§3(b2)），4 个 `external:true` job 无真实 runner 记录，B12/M8 横幅未撤。
- 求值：`G3_open = 条件(a) ∧ 条件(b) = FALSE ∧ TRUE = FALSE` → **G3 仍 BLOCKED，结论不变**。

**§5 B1 状态**：由「硬阻塞·本轮未执行」→ **已闭合**。印证 B1 关键论断——「闭合 MDP0-07 单独满足条件(b)，但条件(a) 属主计划轨道，故 **B1 完成 ≠ G3 开闸**」。现余 T7（主计划把阶段 8 推到 VERIFIED，含 4 external job 真 runner / 需 ADR 的门禁重分类）+ T8（G3 复验翻 OPEN 后 MDP3-06 方 VERIFIED、MDP3-01 才可启动）。

**MDP3-06 状态不变**：其正向判据「阶段 8 VERIFIED 证据可 ls」中的 VERIFIED 语义仍未满足（条件(a) FALSE），故 MDP3-06 保持 **IN_PROGRESS**；MDP3-01~05 保持 NOT_STARTED。本轨道仍零代码、零 crate。

## 10. 追加节（后续轮）：MODEL-P3 前置实现取证（MDP3-01~05）

> 本节为 §2~§9 之后**追加**的独立取证，不回写上文——§9 末句「MDP3-01~05 保持 NOT_STARTED，本轨道仍零代码、零 crate」在其取证时点为真；现由本节据实更新为「已实现并按实测翻状态」。**§2~§4 的 G3 谓词求值不因本节改变**：G3 仍 **BLOCKED**（条件(a) `Phase8_VERIFIED` 仍 FALSE，见 §9）。

### 10.0 启动依据与诚实门槛（最高优先）

- **启动依据 = 用户裁决，非门禁状态**。计划 §6 表 `MDP3-01` 依赖列写 `G3`，而 G3 本轮复算仍 FALSE（§9）→ 该依赖在治理上**未闭合**。用户明确裁决「无视硬闸，直接排 P4」，故本前置按裁决推进，属**已登记的治理例外**，不得读成「G3 已开」。
- 本节只按实测记录：卡内正向判据达成 → 状态列 `NOT_STARTED → VERIFIED`；**MDP3-06 保持 IN_PROGRESS**，其 VERIFIED 语义仍被条件(a) 阻塞。`IMPLEMENTED ≠ TESTED ≠ VERIFIED` 的区分见 §10.6。
- 基线 commit `8bbbbcb`；execution_id `EXEC-8bbbbcb-37450-035249`（与 `MDP4-evidence.md` 同轮同次，形制沿用 §文首）。**仓库无 remote → 禁以 CI 名义宣称**。

### 10.1 逐卡取证（交付物可 ls / 判据可证伪）

| 卡 | 交付物（实测路径 + 行数） | 判据 | 取证方法 | 判定 |
|---|---|---|---|---|
| MDP3-01 | `crates/modlattice-model/tests/a01_identity_stability.rs`（141 行 / 4 tests） | 模型身份不依赖文件名；元素身份不依赖显示名 | `renaming_the_asset_neither_moves_model_id_element_id_nor_the_digest`（改文件名 / `ModelName` / `display_name` 后 `ModelId`+`ElementId`+摘要三者恒等）、`element_identity_is_independent_of_display_name`、`element_identity_is_traceable_across_revisions`（跨修订可追溯） | VERIFIED |
| MDP3-02 | `src/content/native.rs`（152 行）+ `src/content/mod.rs` 追加 `pub mod native;` | 原生内容与统一表示分离；投影不丢未知；序列化走 kernel canonical + `ContentDigest` | `NativeContentReference { media_type, content_digest, byte_len }` 与 `ModelContent` 并列而非替代；摘要由 `of_bytes`/`from_digest` 经**既有** `content/content_digest.rs::ContentDigest` 产生，未新建第二套 digest——`digest_matches_the_single_kernel_digest_of_the_same_bytes` 直接断言与 kernel 对同一字节的摘要相等；另 `media_type_rejects_whitespace` 守稳定键语法；共 2 单测 | VERIFIED |
| MDP3-03 | `src/element/identity_mapping.rs`（243 行）+ `src/element/mod.rs` 挂载 | 跨修订身份可追溯；冲突报错而非静默覆盖 | `NativeElementIdentity { element_id, model_id, native_id: Option<String>, origin }` + `IdentityMapping::register` 对同一 `native_id` → 不同 `ElementId` 返回 `Err`（`conflicting_native_mapping_is_rejected_not_overwritten`）；无稳定原生 ID 走 `assigned()` 标 uncertain 而非伪造（`empty_native_id_is_marked_uncertain_not_fabricated`）；两次解析同原生键得同身份（`same_native_key_yields_same_identity_across_parses`）、跨模型串写拒接（`cross_model_registration_is_rejected`）；4 单测 | VERIFIED |
| MDP3-04 | `src/language/identity.rs`（313 行）+ `src/language/metamodel.rs`（239 行）+ `src/lib.rs` 追加 `pub mod language;` | 元模型引用有效性校验存在；版本可被模型引用；落点为既有 crate 端口扩展（D4） | `LanguageId` / `MetamodelId` / `MetamodelReference { metamodel_id, version }` / `NativeTypeReference { language_id, metamodel, type_id }` 全为**新类型**；`MetamodelRegistry` 组合复用 `model_type/registry.rs::ModelTypeRegistry` 语义（点分稳定键 + 冲突不覆盖 + 未登记报错，沿用其 (L1,L2) 配对，见文件注 L5/L8/L83），未另建注册表；证伪断言 `same_key_reregistration_is_conflict_not_silent_overwrite`、`unregistered_reference_is_incompatible_asset_not_defaulted`（未登记不默认放行）、`different_version_is_a_distinct_entry`、`listing_is_order_independent`（确定性口径）共 4 单测；身份类型侧 `language_id_and_metamodel_id_follow_the_dotted_key_grammar` 等 3 单测 | VERIFIED |
| MDP3-05 | 零改动：`git diff HEAD -- scripts/deps-check.py crates/modlattice-runtime/tests/architecture.rs` = **0 行** | architecture 测试绿；deps-check 绿；新建 crate 则四处同 commit | 前置条件「新建 crate」未发生 → 四处同 commit 不适用；实跑读数记于 `MDP4-evidence.md §5`（同轮取证）：`--test architecture` **37 passed**、`deps-check.py` 绿 | VERIFIED |

### 10.2 词表红线与全同步复核（MDP3 侧）

- `PrimitiveType::ALL` = 10 / `ExtendedType::ALL` = 8 / `ModelLayer` **均未改**（`git diff` 不含这些文件；`type_registry_extension_is_backward_compatible`、`model_layer_purity_preserved` 随 architecture 37 passed 保持绿）。
- 语言 / 元模型语义一律由 §10.1 的新类型表达，未并入既有类型枚举（计划「Rejected Alternatives」第 3 条）。
- 全同步（ADR-016 / MC-16）：`native.rs` / `identity_mapping.rs` / `language/` 零 `async fn`、零 `tokio`/`futures`；新增第三方依赖仅 `quick-xml`（纯同步事件流，`modlattice/Cargo.toml` 的 `[workspace.dependencies]` +4 行、`modlattice-model/Cargo.toml` +2 行）——`members` / `CRATES` / `CURATED_API_CRATES` / deps-check 分组**零改动**（已逐条 diff 核实）。

### 10.3 已知偏差登记（不改判定）

- **xref 文件计数漂移**：文首「39 文件」为 §开工基线现场；本轮前置实现后复跑为 **EXIT=0 / 40 文件**（计划 §Test Plan 亦写 39）。计数由脚本按 glob 实抽、非本文手写常量，故属**基线推进而非门禁退化**；EXIT=0 不变。后续引用以 40 为准。

### 10.4 本节净退

本节仅追加于本文件（`MDP3-evidence.md`）；对应代码前置的净退方式与回滚面记于 `MDP4-evidence.md §7`。§2~§9 原文逐字未动。

### 10.5 与 MDP3-06 / G3 的关系（勿误读）

本节把 MDP3-01~05 翻为 VERIFIED，**只证明卡内判据达成**，不触及 §2 布尔式任何一项：`G3_open = 条件(a) ∧ 条件(b)`，条件(a) 仍 FALSE → **G3 仍关**。MDP3-06 仍 IN_PROGRESS，须待主计划把阶段 8 推到 VERIFIED（§5 T7）后按 T8 复验。

### 10.6 状态语义边界

| 层次 | 本节取值 | 依据 |
|---|---|---|
| 代码已落盘 | 是 | `git status` 可见 §10.1 全部新文件 |
| 已测 | 是 | `cargo test -p modlattice-model` 全绿（含 §10.1 各测试） |
| 已 VERIFIED | 仅 MDP3-01~05 的**卡内判据** | 上表逐条正向达成且有可复算取证 |
| 阶段 VERIFIED / G3 开闸 | **否** | MDP3-06 IN_PROGRESS；§2 求值 FALSE |
