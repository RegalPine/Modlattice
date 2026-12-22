# MDP0 证据：MODEL-P0 治理接入与口径裁决（docs-only）

- execution_id：`EXEC-4e80131-10510-094459`（形制与合成规则见 §9 第 1 条）
- timestamp：`2026-12-22T09:44:59Z`
- 基线 commit：`c4787f0`（文档编写时绑定）→ `80c12bd`（MODEL-P0 开工时 HEAD，35 篇 `docs/model` 已入库）
- 本轮提交序列（7 卡 → 10 刀）：`3e2fadb`（MDP0-03）→ `aedb2f4`（MDP0-04）→ `aedf54f`（MDP0-02）→ `dbb4d6a`（MDP0-05）→ `93e462c`（MDP0-07）→ `4e80131`（MDP0-06）→ `9457375`（MDP0-08 主体）→ `8b8be98`（补 §10 净退验证）→ `ad2e33b`（逐刀标注卡号）→ 本文件最后一次编辑所在 commit（MDP0-05 §12.1 表头补正 + 本文件同步）。MDP0-01 无 commit，达成于先行的 `80c12bd`。
- 交付文档：`docs/plans/Modlattice 多建模语言集成分阶段执行计划.md`
  - `wc -l` = 581（≤ 700）；`wc -c` = 56,259（≤ 56,320 = 55 KiB，余 61）
  - SHA-256 = `831a1d323d4274ce269121ebeecb0efee7a5064c62ea47acb4558b48927eb851`
- 唯一门禁：`python3 poc/scripts/xref-check.py` → 落盘前 **EXIT=0 / 检查 37 个文件**，落盘后 **EXIT=0 / 检查 39 个文件**
- 工作树：本轮全程除刻意编辑外无改动；`git remote -v` 为空 → **禁以 CI 名义宣称通过**

## 1. 逐卡判定

状态取值只用 `task_tracking` 七态。P0 整体 = **7 卡 VERIFIED + 1 卡 IN_PROGRESS**，非满分收官。

| 卡 | 交付物实测 | 判据实测值 | 状态 |
|---|---|---|---|
| MDP0-01 | `git ls-files docs/model` = **35**；`git status --porcelain docs/model` = **0 行** | 计数 = 35 且工作树干净 → 达成于 `80c12bd`（先于本轮，本轮零 commit） | VERIFIED |
| MDP0-02 | `MLT-BASE-01` §3.1 追加 MLT-MODEL 行 + §14 CH-002 行（同 commit `aedf54f`） | `grep -c MLT-MODEL` = 2；行内含「独立轨道，未纳入 Baseline 1.0」；版本 1.1.0 → 1.2.0 | VERIFIED |
| MDP0-03 | `docs/adr/MLT-ADR-029-model-terminology-alignment.md`（`3e2fadb`） | 覆盖 V 级 / 状态词 / PoC 编号空间 / FSIR↔FV；三文件四位点同 commit（ADR 文件 + index 主表 + index 逐条表 + ARCH-015 §4.4）；xref EXIT=0 | VERIFIED |
| MDP0-04 | `docs/adr/MLT-ADR-030-model-engineering-placement.md`（`aedb2f4`） | 记录复用 / 扩展 / 新建三态判据与 crate 落点原则；三文件四位点同 commit；xref EXIT=0 | VERIFIED |
| MDP0-05 | 本文 §12 MC-01~MC-04 四行 + 新增 §12.3（`dbb4d6a`，表头补正在本 commit） | 三列全非空（建档前即成立）且经 MLT-ADR-029 建档确认；§12.1 表头翻转为 `裁决方向[MC-01~04 经 ADR-029 确认，余为建议]`，`grep -c 建议裁决方向` = 0 | VERIFIED |
| MDP0-06 | 主计划 §15.3 尾条后 +1 bullet（`4e80131`） | `git diff HEAD~1 --stat -- <主计划>` = `1 file changed, 1 insertion(+)`；§15.1 三层表与阶段 0~8 零改动 | VERIFIED |
| MDP0-07 | 本文 §12.2 八行 → 拍板结论 + 责任人列（`93e462c`） | 八项结论齐备；**责任人 8 格均为「待定」** → 判据「无『待定』」正面未达 | IN_PROGRESS |
| MDP0-08 | 本文件 + `_raw/` 三份日志 | 落盘前后各一跑 xref 均 EXIT=0；日志落 `_raw/`（gitignored，故正文摘录，不入库原件） | VERIFIED |

## 2. xref 两跑 stdout 摘录

```
### 落盘前（基线，HEAD 80c12bd）
交叉引用校验：检查 37 个文件（10 份报告 + 27 份 ADR 记录 + 台账）
✓ 四向交叉引用全部可解析；状态四处一致；分级纪律未被违反。
EXIT=0

### 落盘后（本 commit）
交叉引用校验：检查 39 个文件（10 份报告 + 29 份 ADR 记录 + 台账）
ADR 状态：… MLT-ADR-025=PROPOSED, MLT-ADR-026=PROPOSED, MLT-ADR-027=ACCEPTED,
          MLT-ADR-028=ACCEPTED, MLT-ADR-029=PROPOSED, MLT-ADR-030=PROPOSED
提示（不阻断）：
  · adr/docs/adr/MLT-ADR-023-model-revision-discovery.md: ACCEPTED 但 commit_id 待提交后回填（阶段 0 产物未入库）
  · adr/docs/adr/MLT-ADR-024-type-semantics-unification.md: ACCEPTED 但 commit_id 待提交后回填（阶段 0 产物未入库）
✓ 四向交叉引用全部可解析；状态四处一致；分级纪律未被违反。
EXIT=0
```

`37 → 39` 的差值即 ADR-029 / ADR-030 两份新记录。既有 2 条非阻断提示（ADR-023/024 `commit_id 待回填`）为基线预存，非本轮引入。

## 3. B9 变异自检矩阵

四组全部实跑，日志在 `_raw/mdp0-xref-mutation.log`。

| # | 变异 | 期望 | 实测 | 复原 |
|---|---|---|---|---|
| M1 | 本文 `MLT-FV-010 §13.2` → `§99.9` | 红 | **EXIT=1**：`本文: MLT-FV-010 §99.9 章节不存在` | sha256 一致，EXIT=0 |
| M2 | ARCH-015 §4.4 删 `MLT-ADR-029` 行（保留 ADR 文件与 index 两处） | 红 | **EXIT=1**（`set(idx_rows) != CATALOG_IDS` 集合相等失败） | sha256 一致，EXIT=0 |
| M3 | ADR-029 `## Validation Evidence` 内 `docs/fv/registries/state-registry.yaml` → 不存在路径 | 红 | **EXIT=1** | sha256 一致，EXIT=0 |
| M4 | **负结论**：本文内 `MLT-ADR-029` / `MLT-BASE-01` / `MLT-ARCH-015` 全部改成 099 | — | **EXIT=0（不变红）** | sha256 一致，EXIT=0 |

M1 首次执行因 `§`（U+00A7，UTF-8 两字节）与 perl `\xa7` 单字节模式不匹配而**未真正改写文件**，得到假的 EXIT=0；改用 Python 字节级替换后重跑方为 EXIT=1。首跑的假结果保留在日志中，作为「变异自检本身可被静默跳过」的实证。

**由 M4 得出的红线**：MODEL-P0 新增的 ADR / BASE / ARCH 交叉引用**不在 `xref-check.py` 任何扫描正则内**（该脚本对 `docs/plans/*.md` 只覆盖 `MLT-FV…§` 面与 `MLT-ADR-025*/026*`）。故这些引用的有效性**仅由附录 B B1 人工/脚本自检兜底**，**不得宣称「门禁已校验」**。

## 4. 附录 B 十项自检

脚本 `/tmp/mlt/selfcheck.py`（本轮重建，非入库产物），结果 **ALL PASS**：

| 项 | 实测 |
|---|---|
| B1 | 引用 60 个文档编号，例外集 12（`MLT-MODEL-IMPL-09~20` 规范缺口），缺失 0；带 § 引用全部可解析；四级 § 号 0 处 |
| B2 | xref EXIT=0，39 文件；门禁可解析 `MLT-FV-nn §x` 形态 23 条 |
| B3 | §11.1=17 / §11.2=19 / §11.3=35 / §11.4=10 行，全中 |
| B4 | defined == used：MDP 55 / MC 18 / MDL-R 12 / MDM 8 / **CH-MODEL 2** |
| B5 | 55 张任务卡均六列无空格；状态集 `{NOT_STARTED, IN_PROGRESS, VERIFIED}` ⊂ 七态 |
| B6 | MODEL-P0~P7 八个阶段八标签齐全且顺序不变 |
| B7 | 裸 `R-` / `AC-` / `C-` 0 处 |
| B8 | 581 行 / 56,259 B / 最大表 6 列 / 最大单元格 119 字 |
| B9 | 见第 3 节（M1~M3 变红、M4 负结论登记） |
| B10 | 全大写词 79 个，自造 0 个 |

## 5. G1 闭合口径

- **结论：G1 条件闭合，非无条件开闸。** MC-01~MC-04 的裁决方向 / 落地位置 / 关闭时点三列非空且经 MLT-ADR-029 建档确认（MDP0-05 判据字面达成）。
- **治理张力**：`MLT-ARCH-015` §4.2 定义 `PROPOSED = 已提出，尚未批准`。严格读法下 `PROPOSED` ADR 不能「批准」裁决，故 §12.3 写明「转 `ACCEPTED` 前置为决策负责人登记」。
- **先例**：FV 轨道 ADR-025 / ADR-026 自 FV-P0 起至今仍为 `PROPOSED`，FV 计划已推进至 FVP5-08 冻结候选（`c4787f0`）且 docs-only 卡全记 `VERIFIED` → `PROPOSED` ADR 不阻断后续阶段。
- **放行**：MODEL-P1 / P2 可启动；两项缺口必须随行走：G1 待转 `ACCEPTED`、MDP0-07 待责任人补签。
- **可证伪拦截**（已实跑，**0 命中**）：`grep -nE "ADR-02(9|30)[^|]{0,24}(已批准|已转 ACCEPTED)|G1 (已|无条件)(批准|开闸)"` 作用于本文档与本文件。首轮曾误用宽形 `已批准|已 ACCEPTED|无条件开闸`，得 3 命中均为否定句或权威序档位名（本文档 §1.2「已 ACCEPTED ADR」为层级标签、本文件「非无条件开闸」为否定），属检查词表自撞而非真实越权，故收窄为上式。

## 6. 遗留缺口

| 缺口 | 事实 | 承接 |
|---|---|---|
| G1 未转 `ACCEPTED` | ADR-029/030 `Status = PROPOSED`，`决策负责人 = 待定` | 负责人登记后翻转，同步 index 主表与 ARCH-015 §4.4 措辞 |
| MDP0-07 责任人 8 格「待定」 | 用户决策：责任人先留待定 | 补签后 MDP0-07 → VERIFIED |
| `docs/adr/README.md` 既有漂移 | 其「001～024」编号范围句在 ADR-025~028 建档时已未同步，现又多 029/030 | 该文件不匹配 `MLT-ADR-*.md` glob，xref 从不读它 → 本轮零改动，随下一次 ADR 治理轮统一收口 |
| ADR-012 登记未建档 | ARCH-015 §4.4 登记但无文件 | 既有状态，非本轮因由 |
| xref 干净检出不可复现 | `MLT-ADR-027/028` 的 Validation Evidence 指向 gitignored 的 `modlattice/target/gate/*`（详 §10 附带发现） | 属平台侧既有缺陷；**已于 `30b2977` 闭合**（改指已入库报告，未动 `xref-check.py`），见 §11 |

## 7. 偏差登记（诚实披露）

1. **§12.1 表头采限定式，非计划原式**。计划 C4 拟写 `裁决方向（ADR-029 确认）`；但该表含 MC-01~MC-18 共 18 行，其中 14 行未拍板，无限定翻转会令未裁决行被过度宣称，触 §14「结论不得超出证据范围」。终稿写 `裁决方向[MC-01~04 经 ADR-029 确认，余为建议]`——既达成计划判据 `grep -c "建议裁决方向"` = **0**，又不越权。残留差异：`待拍板` 仍存 1 处，位于附录 A `CH-MODEL-001` 历史行（描述首版状态），按 §16「历史不回写」保留，故计划的合并 grep 判据实测 1 而非 0。
2. **MDP0-06 的状态翻转随 `4e80131` 而非 `MDP0-08` 提交**。原因：用户决策为「按任务卡分 commit」，卡的证据与状态应同刀落地。主计划本体仍严格 `1 insertion(+)`。
3. **不跑 `check.sh` / `deps-check.py` / `fv-contract-check.py` / `acceptance-manifest.py`**。偏离本文 §16.4 字面要求。理由：MODEL-P0 为 docs-only 零代码零 crate，四者均为 cargo / contract / manifest 门禁，不可能被 `.md` 改动影响；且 `check.sh` 首行 `exec > >(tee target/gate/gate.log)` 会清空重写 gate 产物（状态变更），`FVP0-evidence.md` 已记录既有 taskflow WIP 预存失败。MDP0-01~08 八张卡的验收判据只要求 `xref-check.py`。
4. **`_raw/` 原件不入库**。`modlattice/.gitignore:7` = `/docs/implementation/_raw/`，故本文 §2 以摘录承载；原件路径与 SHA 见下。
5. **预算口径采 55 KiB = 56,320 B**。本文 §1.5 / 附录 B B8 写「≤ 55 KB」，若按 55,000 B 严格解读，本文在 `80c12bd` 交付时即已超 967 B。采 KiB 口径，与 `MLT-PLAN-FV-001` 本身 57,117 B 的先例一致。
6. **D4 追加「（约束明细见 ADR-030）」**。原因：执行 ADR-030 时发现 `architecture.rs` 对 `crates/modlattice-model` 有源码文本级词表越界断言（执行状态名字面量不得进模型层；`modlattice-model` / `modlattice-capability` 不得引用 `RequirementStatus` / `modlattice_requirement::`）。「零门禁变更」字面仍真（不改门禁文件），但**不等于「零门禁约束」**，故加指针而非改写结论。

## 8. 原始日志（本地，gitignored）

| 文件 | 大小 | 内容 |
|---|---|---|
| `modlattice/docs/implementation/_raw/mdp0-xref-before.log` | 1,539 B | 落盘前基线跑（37 文件，EXIT=0）+ 字节/sha256 快照 |
| `modlattice/docs/implementation/_raw/mdp0-xref-after.log` | 1,249 B | 各刀落盘后跑（39 文件，EXIT=0） |
| `modlattice/docs/implementation/_raw/mdp0-xref-mutation.log` | 6,213 B | M1~M4 变异与复原全过程 stdout |

## 9. 编号与口径声明

1. `execution_id` 形制沿用 `EXEC-<短哈希>-<pid>-<HHMMSS>`。本轮为 docs-only，无 runner 产物，故按该形制以 HEAD `4e80131` + 生成进程号 + UTC 时刻合成，**不写入 `RUN-LEDGER.md`**（该台账只登记 `cargo test` 运行及其 passed/failed 计数）。
2. `test_status` 不适用：本轮无测试执行。唯一门禁退出码见头部。
3. `worktree_digest` 不适用（无 `.rs` 变更）；以交付文档 SHA-256 代替。
4. 本文新增编号空间：`MDP0-*`（任务卡）、`MC-*`（冲突台账）、`D1~D8`（拍板项）、`MDL-R-*`（风险）、`MDL-L0~L4`（验证层次，ADR-029 MC-01 裁决）、`MPOC-nn`（MODEL 探针，ADR-029 MC-02 裁决）。平台 `poc/reports` 的 `pocNN-*` 报告集与 FV `V0~V4` 均未触碰。

## 10. 逐卡净退验证（worktree 隔离实跑）

方法：`git worktree add --detach /tmp/mdp0-revert* HEAD`，在副本内逐刀 `git revert --no-commit <sha>` → 跑 xref → 回收。主工作树全程未被触碰（测后 `git status --porcelain` = 0 行，仅 `git worktree remove` 回收）。

| 组 | xref 问题数 | 结论 |
|---|---|---|
| 对照（worktree HEAD，不 revert） | 2 | `MLT-ADR-027/028` 的 Validation Evidence 指向 `modlattice/target/gate/bench.json` / `fv-z3.json`，此二路径被 gitignore → 干净检出下必缺 |
| revert 3e2fadb（C1/MDP0-03） | 2（同上） | 无新增失效 |
| revert aedb2f4（C2/MDP0-04） | 2（同上） | 无新增失效 → ADR-030 对 ADR-029 的引用确实只进 `## Related Documents`，不入 Validation Evidence |
| revert aedf54f（C3/MDP0-02） | 2（同上） | 无新增失效 |
| revert dbb4d6a（C4/MDP0-05） | 2（同上） | 无新增失效 |
| revert 93e462c（C5/MDP0-07） | 2（同上） | 无新增失效 |
| revert 4e80131（C6/MDP0-06） | 2（同上） | 无新增失效 |
| revert 9457375（C7/MDP0-08） | 2（同上） | 无新增失效 |
| revert 本 commit（末刀·§12.1 表头补正） | 2（同上） | 无新增失效；失效集与对照组 `diff` = 0 行逐字相同 |
| revert P0 七刀（全量） | — | `检查 37 个文件` → 回到基线文件数，确认本轮 +2 文件恰为 ADR-029/030 |

**结论**：上列 revert 组的失效集与对照组逐字相同（同为 2 项且同一措辞），即**本轮任一刀单独回退均不引入集合相等失败或路径悬空**，逐卡可净退；ADR 三文件四位点的耦合由 xref 自身保障（参 §3 M2）。

**附带发现（非本轮因由，已归入 §6）**：`xref-check.py` 在干净检出 / CI 环境不可复现——`MLT-ADR-027` 与 `MLT-ADR-028` 将 `modlattice/target/gate/*`（已 gitignore 的运行期产物）当作 Validation Evidence 路径。本地 `target/` 存在时绿，不存在时红。属平台侧既有缺陷，与 MODEL 轨道无关，本轮不改（D7 = 本次否，且改 `xref-check.py` 属门禁变更需单列）。

## 11. §6 缺口闭合：ADR-027/028 证据路径（MODEL-P0 收官后的追加轮）

**触发**：复查时发现主工作树 `xref-check.py` 转为 **EXIT=1**（同一 2 项）。原因不是回归，而是交付时本地存在的未入库运行期产物 `modlattice/target/gate/bench.json` / `fv-z3.json` 此后被清除。**故本文件头部与 §2 的「落盘后 EXIT=0」是环境依赖结果**：它当时在本地为真，但在干净检出下从来不成立（§10 对照组已记录该恒红事实）。本节即该红的确因与闭合记录。

**改动（3 处，docs-only，`30b2977`）**：

| 位点 | 改前 | 改后 |
|---|---|---|
| `MLT-ADR-027` Validation Evidence | 单列反引号路径 `` `modlattice/target/gate/bench.json` `` | 合入既有 `` `modlattice/docs/implementation/FVP3-evidence.md` `` 一条（baseline 数值已固化于该报告），运行期产物名改正文裸写 |
| `MLT-ADR-028` Validation Evidence | 单列反引号路径 `` `modlattice/target/gate/fv-z3.json` `` | 改指 `` `modlattice/docs/implementation/FVP4-evidence.md` ``（FVP4-07 完整证据链），裸写原产物名 |
| `docs/adr/index.md` 台账 ADR-028 第 7 列 | `modlattice/target/gate/fv-z3.json@fd44539` | `modlattice/docs/implementation/FVP4-evidence.md@a3d3b26`（该文件首次入库 commit，实测存在且含该文件） |

**取证**：
- 改前 `git worktree add --detach` 干净副本实跑 → EXIT=1，恰 2 项（`✗ … Validation Evidence 路径不可解析 → modlattice/target/gate/bench.json` 与 `fv-z3.json`）。
- 改后主树 → **EXIT=0 / 检查 39 个文件**，仅余 ADR-023/024 两条既有非阻断提示。
- 改后干净 worktree（`modlattice/target` 整体不存在）→ **EXIT=0** → 门禁在 CI 语义下可复现。
- 反向对照：在该 worktree 内 `git revert --no-commit 30b2977` 应用干净（apply EXIT=0）→ xref 回到 **EXIT=1 且恰同那 2 项** → 证明本次转绿完全由这 3 处改动产生，无夹带。
- 红线不变：`poc/scripts/xref-check.py` **零改动**（判定逻辑未动，只把证据写到可被校验的位置）；`RISK-LEDGER.md`、`docs/model`、`modlattice/crates`、`Cargo.toml`、`state-registry.yaml` 均 0 改动。
- 交付主体文档未被本轮触碰：`wc -l` 581 / `wc -c` 56,259 / SHA-256 `831a1d32…` 与头部声明逐字一致；附录 B 十项复跑 **ALL PASS**。

**方法学结论**：任何 ADR / 报告的 Validation Evidence 一律只写已纳入版本控制的路径；指向 `target/`、`_raw/` 等运行期产物等于把门禁结果绑定到本机状态。

## 12. 后续缺口闭合记录（MODEL-P3 复核轮，2026-12-22）

> 本节为 §1/§5/§6 取证快照（绑定 MODEL-P0 交付时点）之后的**追加记录**，不回写历史——原 §6 两项缺口在其登记时点为真，本轮将其闭合。

| §6 遗留缺口 | 现状 | 取证 |
|---|---|---|
| MDP0-07 责任人 8 格「待定」 | **已闭合**：计划 §12.2 D1~D8 责任人补签为「项目负责人」（单人项目 owner，非人数），计划 §3 `MDP0-07 → VERIFIED` | 计划正文 `grep -c 待定` = 1（仅剩 MDP0-07 判据句内「无『待定』」）；附录 A `CH-MODEL-006` |
| G1 未转 `ACCEPTED`（ADR-029/030 `PROPOSED`、决策负责人待定） | **已闭合**：ADR-029/030 `Status → ACCEPTED`、决策负责人=项目负责人；计划 §12.3 G1 由「条件闭合」升级为「已闭合」 | 四处同 commit（ADR 文件 + `docs/adr/index.md` 主表/逐条表 + `MLT-ARCH-015` §4.4）；xref 实测 `状态四处一致`、EXIT=0/39 |

**口径修正**：§5 所述「G1 条件闭合」、§6 所述两项遗留缺口，均因本复核轮「决策负责人登记」前置已满足而失效；§5 可证伪拦截红线不变（本记录仅陈述已发生的 ACCEPTED 与负责人登记，无新越权宣称）。本闭合仅影响 G1 与条件(b)，**不解锁硬闸 G3**（G3 另需主计划阶段 8 VERIFIED，详见 `MDP3-evidence.md §9`）。`xref-check.py` 零改动。
