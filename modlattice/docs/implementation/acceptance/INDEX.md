# 门禁 steps 快照索引（tracked）

本表把 `docs/implementation/acceptance/` 下每一份 steps 快照对到「哪个 runner·哪轮运行·
哪个 commit」：新行由 `scripts/steps-snapshot.py` 写入快照时自动维护（同文件只替换自己那行），
早于该约定的两份快照人工补登并在 commit／执行身份列写明缺什么。`scripts/tests/test_steps_snapshot.py`
断言本表与目录里的文件一一对应；跨 runner 合并（`scripts/steps-merge.py`）只接受本目录里
符合 `steps-<host>-<UTC stamp>-<commit>.tsv` 命名的快照。

口径说明（避免把两件事混为一谈）：

- **「计数」列是该轮 `steps.tsv` 里各状态的行数**（一行 = 门禁记录的一个 job），不是总验收复算出的
  job 数；后者由 `python3 scripts/acceptance-manifest.py --steps <绝对路径>` 给出，本批各轮恒为
  `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`（见 `../../B12-evidence.md`）。
  **基线变更加注（2026-12-23）**：自快照 `steps-macos-arm64-20261223T105131Z-1d1c6cd.tsv` 起，
  `acceptance-manifest.json` 新增必需 job `fv-real-engine`（真引擎端到端取证，22 jobs → 23），本机
  三引擎在场故该轮复算为 `{PASSED: 43, BLOCKED: 6, EXEMPT: 8}`；上方原文是当时各轮现场读数，不回写。
- 全部行的 `runner` 都是本机 macOS arm64：**没有任何一份快照来自远端 CI**（仓库无 remote），
  因此本表不构成多环境聚合证据，也不改变 `linux-sandbox`／`node22-browser-baseline`／
  `tauri-native-window`／`remote-ci` 四项 BLOCKED 的事实。
- 最后一行（本轮）由新脚本自己产出，命名与身份校验由 `steps-snapshot.py` 现场执行。

| 快照文件 | runner | commit | execution_id | 计数 | 备注 |
|---|---|---|---|---|---|
| steps-macos-arm64-20261222T143434Z.tsv | macos-arm64 | `abacd60`（文件名缺 commit，早于命名约定） | `EXEC-abacd60-80449-142845` | BLOCKED=1, PASSED=17 | 阶段 2 C2：golden 真链首过（`MODLATTICE_GATE_TASKFLOW_REAL_RUN=1`），现场见 B12-evidence.md:1041-1050 |
| steps-macos-arm64-20261222T151951Z-C5.tsv | macos-arm64 | `28ea7f5`（文件名写成 `-C5`，非 commit） | `EXEC-28ea7f5-26610-151658` | BLOCKED=1, PASSED=17 | 阶段 2 C4/C5：包正文入 CAS ＋ 显式真跑测试，现场见 B12-evidence.md:1092-1096 |
| steps-macos-arm64-20261222T182836Z-df4d32d.tsv | macos-arm64 | `df4d32d` | `EXEC-df4d32d-82004-182836` | BLOCKED=1, PASSED=17 | 阶段 2：fv-bench 三轮实测不可复现后的还原轮（`fv-bench` 记 BLOCKED） |
| steps-macos-arm64-20261222T190536Z-7805886.tsv | macos-arm64 | `7805886` | `EXEC-7805886-22392-190536` | BLOCKED=1, PASSED=17 | 阶段 2 C7：渲染链模型化真跑取证轮 |
| steps-macos-arm64-20261222T200601Z-31ab877.tsv | macos-arm64 | `31ab877` | `EXEC-31ab877-63627-195217` | BLOCKED=1, PASSED=17 | 阶段 2 C8 生成段读侧：脚本定稿后复跑 ＋ 默认门禁复跑（18 行那批） |
| steps-macos-arm64-20261222T201841Z-e93d1dd.tsv | macos-arm64 | `e93d1dd` | `EXEC-e93d1dd-80619-201325` | BLOCKED=1, PASSED=16 | 阶段 1 附带修正：`desktop-feature-test` 孤儿键并入后 steps 由 18 降 17 行 |
| steps-macos-arm64-20261222T203137Z-ce112a7.tsv | macos-arm64 | `ce112a7` | `EXEC-ce112a7-93591-202449` | BLOCKED=1, PASSED=16 | 阶段 1：`desktop-feature` 链追加 Tauri 树 rustdoc 的复跑轮 |
| steps-macos-arm64-20261222T204207Z-f210c04.tsv | macos-arm64 | `f210c04` | `EXEC-f210c04-08600-203802` | BLOCKED=1, PASSED=16 | B12 对表项 6/8 消列轮（含 rustdoc 入门禁后的首轮干净门禁） |
| steps-macos-arm64-20261222T212241Z-446218f.tsv | macos-arm64 | `446218f` | `EXEC-446218f-19546-204658` | BLOCKED=1, PASSED=16 | 阶段 1「同步改自测」：记录器 fail-closed 用例入库轮 |
| steps-macos-arm64-20261222T230927Z-a83dbc6.tsv | macos-arm64 | `a83dbc6` | `EXEC-a83dbc6-49849-230632` | BLOCKED=1, PASSED=16 | 开 MODLATTICE_GATE_TASKFLOW_REAL_RUN（不开 FV_BENCH）；本轮加 ci.yml 开关消费矩阵 + steps 快照/合并工具 + 38 例守卫 |
| steps-macos-arm64-20261223T004112Z-1c39a18.tsv | macos-arm64 | `1c39a18` | `EXEC-1c39a18-85244-003852` | BLOCKED=2, PASSED=16 | 开 MODLATTICE_REQUIRE_P0_ENV=1＋TASKFLOW_REAL_RUN=1；本轮把 p0 记录器与写死探针改真实判定（steps 18 行，总验收计数不变） |
| steps-macos-arm64-20261223T011123Z-5d30d7e.tsv | macos-arm64 | `5d30d7e` | `EXEC-5d30d7e-38602-010635` | BLOCKED=2, PASSED=16 | — |
| steps-macos-arm64-20261223T012431Z-f11d613.tsv | macos-arm64 | `f11d613` | `EXEC-f11d613-59069-012048` | BLOCKED=2, PASSED=16 | — |
| steps-macos-arm64-20261223T015733Z-cb53075.tsv | macos-arm64 | `cb53075` | `EXEC-cb53075-11904-015538` | BLOCKED=2, PASSED=16 | 定稿轮：harness 落地后本机干净门禁（开 P0_ENV/TASKFLOW_REAL_RUN，未开 TAURI_WINDOW，故 tauri-native-window 无记录） |
| steps-macos-arm64-20261223T023331Z-8e7c043.tsv | macos-arm64 | `8e7c043` | `EXEC-8e7c043-60580-022806` | BLOCKED=2, PASSED=16 | — |
| steps-macos-arm64-20261223T091900Z-1d1c6cd.tsv | macos-arm64 | `1d1c6cd` | `EXEC-1d1c6cd-45348-091256` | BLOCKED=2, PASSED=16 | HEAD 1d1c6cd 复跑：开 MODLATTICE_REQUIRE_P0_ENV=1＋MODLATTICE_GATE_TASKFLOW_REAL_RUN=1，未开 TAURI_WINDOW/FV_BENCH/LINUX_SANDBOX/NODE22/REMOTE_CI |
| steps-macos-arm64-20261223T105131Z-1d1c6cd.tsv | macos-arm64 | `1d1c6cd` | `EXEC-1d1c6cd-63726-104721` | BLOCKED=2, PASSED=17 | 本批：check.sh 新增 fv-real-engine 常规取证步（三引擎台账本轮重写判定），必需 job 22→23，计数基线由 {42,6,8} 变 {43,6,8} |
