# 真引擎取证记录（Z3 / Alloy / Lean 端到端）

> 目的：为「真引擎是否可达」提供**逐字节可回读**的现场记录，替代此前散落在运行期目录
> （target/gate/、docs/implementation/_raw/ 均被 gitignore）里、干净检出无法复现的引用。
> 措辞红线：本文件全部读数为**本机实测**，仓库无 git remote，**绝不以 CI 名义宣称**。
> 状态词只用 `docs/fv/registries/state-registry.yaml` 既有命名空间。

## 1. 运行身份

| 项 | 值 |
|---|---|
| commit | `1d1c6cd` |
| execution_id | `EXEC-1d1c6cd-45348-091256`（已追加进 docs/implementation/RUN-LEDGER.md） |
| 命令 | `MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh` → **退出码 0** |
| steps | 18 行 = **16 PASSED + 2 BLOCKED**（`p0-environment`、`fv-bench`），无 FAILED |
| tracked 快照 | docs/implementation/acceptance/steps-macos-arm64-20261223T091900Z-1d1c6cd.tsv（计数 `{'PASSED': 16, 'BLOCKED': 2}`） |
| 独立复算 | `python3 scripts/acceptance-manifest.py` → `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`、`verdict=BLOCKED`、`EXIT=2` |
| `cargo test --workspace` | **2566 passed / 0 failed**（CI-evidence.md 本轮汇总列） |
| 工具链 | cargo 1.99.1 / rustc 1.99.1 / host `aarch64-apple-darwin` / Darwin 25.6.0 / node v24.13.0 |

## 2. 引擎指纹（实跑自报，禁抄录）

| 引擎 | 自报版本 | 二进制 SHA-256 |
|---|---|---|
| z3 | `Z3 version 5.5.0 - 64 bit` | `a53c6377a573ab4108cf935e890885ae6b93ccc142ea173509cbb0ed8de0730e` |
| lean | `Lean (version 4.37.1, arm64-apple-darwin24.6.0, commit 6be762c4…, Release)` | `9ac5804d83d8cdab9ac6ab8d17afdf7eecf2214f1522375ef8c066f5e3e4a015` |
| alloy | `6.2.0`（`alloy --version` 不被 CLI 接受，版本取自适配器 `describe()` 实跑自报） | `74e63a0afe5a7b6d42a043c46dfc5f0f3fe0cd0e27d4271be5454c282b98c9ec` |
| tla2tools | 不存在（`tlaplus not found`） | — |

## 3. 关键事实：真引擎端到端**默认门禁里就已经在跑**

上一轮评估曾记「真引擎取证未进常规门禁」。复核后更正为更精确的口径：

- `crates/modlattice-runtime/tests/fv_engine_wiring.rs::real_z3_end_to_end_gated` 与
  `fv_multi_engine_wiring.rs::{real_alloy_end_to_end_gated, real_lean_end_to_end_gated}`
  **不是 `#[ignore]`、也不要求开关才执行**——引擎可用时它们照常真跑子进程；
  `MODLATTICE_REQUIRE_Z3/LEAN/ALLOY=1` 只把「探测不到引擎」从**静默跳过**升级为 **panic 报红**。
- 因此本轮 `cargo test --workspace`（check.sh 第 3/9 步）自身就产出了三份台账：
  target/gate 下的 fv-z3.json、fv-alloy.json、fv-lean.json（mtime 落在门禁窗口内，非事后补跑）。
- 真正的缺口是**fail-closed 断言位默认关**：换一台没装 z3/lean/alloy 的机器，这三个用例
  会打印「跳过真跑」并**返回 ok**，steps.tsv 与总验收计数完全不变——即「真跑与否对验收不可见」。

## 4. 逐义务台账原文（本轮 real 引擎用例产出的 JSON，已全文复制入本文件）

### 4.1 Z3（SAT/UNSAT 双分支，红线：`SAT → SATISFIABLE`，绝不产 `PROVED`）

```json
{"engine":{"program":"z3","version":"5.5.0","source":"实跑自报，禁抄录"},
 "raw_run":{"command":["z3","-smt2","fv-model.smt2"],"exit_code":0,"stdout":"sat\n",
            "stdout_digest":"d9dbf94b05b8314af9ca7f2034e92685c33447917605a7243b1099c693a12e5e",
            "truncated":false},
 "obligations":[{"obligationId":"obl-a","querySemantics":"MODEL_SATISFIABILITY","native":"SAT","logicalResult":"SATISFIABLE","mappingRuleId":"model-sat-to-satisfiable"},
                {"obligationId":"obl-b","querySemantics":"MODEL_SATISFIABILITY","native":"UNSAT","logicalResult":"UNSATISFIABLE","mappingRuleId":"model-unsat-to-unsatisfiable"}],
 "decision_digest":"8550aca856ed7d7700e0d1ad0040e51af41f2f5a9b838af8d2c75c14bb4b623b",
 "decision_digest_repeat_equal":"8550aca856ed7d7700e0d1ad0040e51af41f2f5a9b838af8d2c75c14bb4b623b",
 "tally_status":"PASSED","mutation":{"obl_a_after":"UNSATISFIABLE"}}
```

`decision_digest_repeat_equal` 两值相等 = 同输入重跑摘要一致（可复现性判据）。
`mutation.obl_a_after=UNSATISFIABLE` = 改了断言后结论真的变，排除恒真判定。

### 4.2 Alloy（6.2.0）

```json
{"engine":{"program":"alloy","version":"6.2.0"},
 "obligations":[{"obligationId":"obl-a","native":"UNSAT","logicalResult":"UNSATISFIABLE"},
                {"obligationId":"obl-b","native":"SAT","logicalResult":"SATISFIABLE"}],
 "decision_digest":"b19a339c63349f3ef172b093b5ca803c77d53548a17bca7defc3317f44f28d31",
 "stdout_digest":"ae502a1620eb08ced06fa0ded27d44c4d56b4ad1453e3b72cbd12fa102494145",
 "tally_status":"PASSED"}
```

### 4.3 Lean（4.37.1）—— **本批发现的语义借用，见 §5**

```json
{"engine":{"program":"lean","version":"4.37.1"},
 "obligations":[{"obligationId":"obl-a","querySemantics":"MODEL_SATISFIABILITY","native":"UNSAT","logicalResult":"UNSATISFIABLE","mappingRuleId":"model-unsat-to-unsatisfiable"},
                {"obligationId":"obl-b","querySemantics":"MODEL_SATISFIABILITY","native":"UNSAT","logicalResult":"UNSATISFIABLE","mappingRuleId":"model-unsat-to-unsatisfiable"}],
 "decision_digest":"374a85da95eb1967715c448170e9786728fbaa1c1e848533d060581efb9c73ac",
 "stdout_digest":"2116c78cb8e66143458217e494253fb50c7b1740a2fed7b7e3f375cbfa14f372",
 "tally_status":"PASSED"}
```

用例输入是 `theorem t : True := trivial` + `#print axioms t`（两条同形）。

## 5. 登记缺陷：引擎声明的支持语义集没有被任何调用点强制

**现象**：`EngineDescriptor::supported_query_semantics` 在四个适配器里都被认真填值
（lean 只声明 `THEOREM_PROVEN` + `PROPERTY_SATISFIABILITY`），但全仓检索该标识符只有
**写入点、零消费点**（唯一非定义命中是 modlattice-formal/tests/result_semantics.rs 第 126 行的用例名，判的是映射规则本身，不是引擎准入）。

**后果（可复现）**：把 `querySemantics=MODEL_SATISFIABILITY` 的请求发给 Lean，
不被拒绝，而是被 `classify_lean` 归一为 `NativeVerdict::Unsat`
（`crates/modlattice-formal-engine/src/lean.rs:58-69`：公理集 ⊆ 核心公理 ⇒ `Unsat`，注释写明「映射 Unsat = 无失效」），
再经 `model-unsat-to-unsatisfiable` 规则渲染成 `UNSATISFIABLE` 入台账——见 §4.3。
即**同一份台账里 Z3 的 `UNSATISFIABLE`（模型无解）与 Lean 的 `UNSATISFIABLE`（定理在可信基座上证成）含义不同且不可区分**。

**加重项**：该 Lean 用例的定理是 `True := trivial`，无论断言什么必然证成，
所以它证明的是「进程链路与公理审计通路可用」，**不是**「SMT 语义下的可满足性判定能力」。

**既有防线不覆盖此点**：`fv_multi_engine` 的 `semantic_mismatch_refuses_merge_and_produces_no_unified_conclusion`
只在**聚合阶段**拦跨引擎语义不可比，不拦**单引擎被问到自身未声明支持的语义**。

**建议修法（本批未动代码）**：在 `VerificationService` 派发前加准入
`query_semantics ∈ descriptor.supported_query_semantics`，否则该义务落
`NOT_EXECUTED`/`UnavailableEngine`（沿用既有词表，不新增状态）；并给 lean 用例补
`THEOREM_PROVEN` 语义的正例，使 Lean 台账不再借用 SMT 结论词。
属可信性问题而非崩溃性问题，故不推翻任何既有 VERIFIED 判定，但**A08（Lean/SMT 义务产出真跑）在修好前不得推 VERIFIED**。

## 6. 对既有判定文本的两处更正（只追加，不回写历史行）

1. `MDP6-evidence.md §0` 与 `MDP7-evidence.md §7` 的 A08 依据「缺 z3/lean → NOT_EXECUTED」
   在**本机不成立**：z3 5.5.0 / lean 4.37.1 / alloy 6.2.0 均在 PATH，三个 gated 用例真跑通过。
   准确表述应为「**未开 `MODLATTICE_REQUIRE_*` 断言位 ⇒ 真跑对验收不可见**」。
2. 同处对早期 z3 台账的引用指向 gitignored 的 `_raw` 目录；本文件 §4 已把等价内容复制入 tracked 位置。

## 7. 本批未做（诚实边界）

- ~~未改 `scripts/check.sh` / `scripts/acceptance-manifest.json`~~：**已在本轮同一会话内落地**，
  见下面 §8；加 `fv-real-engine` 必需 job 后总验收基线由 `{42,6,8}` 变 §8 登记的实测值。
- 未跑 `MODLATTICE_GATE_FV_BENCH / LINUX_SANDBOX / NODE22_BROWSER / REMOTE_CI / TAURI_WINDOW`：
  前两项本机无环境，TAURI_WINDOW 需弹用户桌面窗口许可，REMOTE_CI 因无 remote 无从满足。
- 未提交任何改动；§8 落地后的工作树清单以该节末行为准，commit 时机由用户决定。

## 8. 常规取证落地（紧接 §7 第 1 条，用户裁决「把真引擎纳入常规取证」）

改动面四个文件，不改任何判定语义、不新增状态词：

| 文件 | 改动 | 作用 |
| --- | --- | --- |
| `modlattice/scripts/check.sh` | 新增 `fv-real-engine` 记录步（在 `9/9 fv-bench` 之后、环境专项之前） | 每轮**无条件**写一行 steps，判定只认本轮台账 |
| `modlattice/scripts/acceptance-manifest.json` | 新增 1 个 `required: true` job（**不是** conditional） | 该步本就该有记录；没记录 = `NOT_RECORDED`，引擎缺位 = `BLOCKED` |
| `.github/workflows/ci.yml` | 开关消费矩阵 +4 行：`MODLATTICE_GATE_FV_ENGINES` = `no-runner`，三个 `MODLATTICE_REQUIRE_*` = `internal` | 矩阵对表守卫不许留未登记开关，也不许设死开关 |
| `modlattice/scripts/tests/test_gate_recorders.py` | +6 条行为用例；`fv-real-engine` 纳入 `unguarded_passed_records` 前提对表 | 记录器自身必须可被证伪 |

三态判定（fail-closed）：

1. 本轮 `target/gate/fv-{z3,lean,alloy}.json` 三份均非空 → `PASSED`，明细带引擎清单；
2. 缺任一份（引擎未装／`health_check` 不可用／只有上期残留）→ `BLOCKED`，明细**同时**列
   「已取证」与「缺」；跳过不得记 `PASSED`；
3. 用例退出码非 0 → `FAILED` 并中断门禁：引擎在场却跑挂是真缺陷，不许降级成「环境不具备」。

三处实现约束是实测踩出来的，不是风格选择：

- **判据用「清空后台账非空」而非 mtime 比较**：本机 `/bin/bash` 是 3.2.57，`[[ f -nt marker ]]`
  只比整秒，同一秒内重写的台账会被误判成上期残留 → 制造新的**假灰**（与本批要消除的假红对称）。
  清空动作与 `check.sh` 开头的 `: > target/gate/fv-gate.json` 是同一条「禁复用上期产物」纪律。
- **开关注入用字符串词拆分而非数组**：bash 3.2 在 `set -u` 下展开空数组 `"${arr[@]}"` 直接报
  unbound variable，会把整条门禁点断。
- **核心编号 `1/9…9/9` 不动**：`FVP5-evidence.md`、`FVP5-FREEZE-CANDIDATES.md` 的措辞红线写着
  「本地 `check.sh` 九步全绿」，把新步插进核心编号会让既有证据文本与门禁口径失配；按
  `desktop-feature`／环境专项的先例放在编号之外，仍每轮记录。

守卫确实咬得住（变异实测，跑完即还原）：

| 变异 | 结果 |
| --- | --- |
| 删掉 `for engine in …; do : > "target/gate/fv-${engine}.json"; done` | `test_previous_run_ledgers_are_truncated_not_reused` FAILED |
| 把 BLOCKED 分支短路成 `elif false` | 2 条用例 FAILED（缺引擎与上期残留都被放成 PASSED） |

复现命令（本机 HEAD `1d1c6cd` + 本批改动）：

```
cd modlattice && bash scripts/check.sh        # 默认即产出 fv-real-engine 行，无需任何开关
grep -E '^fv-real-engine\b' target/gate/steps.tsv
MODLATTICE_GATE_FV_ENGINES=1 bash scripts/check.sh   # 额外注入三个 REQUIRE 位（声称有引擎却没装即报红）
python3 -m unittest scripts.tests.test_gate_recorders
```

本机读数：

| 项 | 值 |
| --- | --- |
| 单步实跑（开关关／开各一轮） | 均 `fv-real-engine PASSED z3/lean/alloy 三引擎端到端本轮均真跑并重写台账 [z3,lean,alloy]` |
| 完整门禁（`MODLATTICE_REQUIRE_P0_ENV=1 MODLATTICE_GATE_TASKFLOW_REAL_RUN=1 bash scripts/check.sh`） | 跑到末尾无 FAILED；`cargo test --workspace` 2566 passed / 0 failed |
| steps | 19 行 = 17 PASSED + 2 BLOCKED（上一轮 18 行 = 16 + 2）；两项 BLOCKED 与上一轮同，仍是 `p0-environment` 与 `fv-bench` |
| 总验收 | `python3 scripts/acceptance-manifest.py` → 合计 `{PASSED: 43, BLOCKED: 6, EXEMPT: 8}`、`verdict=BLOCKED`、退出码 2 |
| tracked 快照 | `docs/implementation/acceptance/steps-macos-arm64-20261223T105131Z-1d1c6cd.tsv`（`EXEC-1d1c6cd-63726-104721`） |
| 守卫与治理 | `scripts/tests` 241 例 OK（上轮 235，本批 +6）；`xref-check.py` EXIT=0；`evidence-paths-check.py` EXIT=0（77 份文档 / 1003 路径声称 / 豁免 45 条） |

注：上一轮曾预测基线会变 `{42,7,8}`，实测为 `{43,6,8}`——本机三引擎在场，新 job 直接记 PASSED；
`{42,7,8}` 只会在缺引擎的机器上出现（该 job 落 BLOCKED）。两者都不是“通过”，总验收仍 BLOCKED。

**基线变更声明**：自本批起 `acceptance-manifest.json` 的必需 job 由 22 增至 23，总验收计数不再等于
既有文档里反复出现的 `{PASSED: 42, BLOCKED: 6, EXEMPT: 8}`。那些数字是**各自那轮的现场读数**，
按只追加纪律不回写（先例：`MDP4-evidence.md` 的「一处计数漂移登记」）；后续复算请以本轮实测为准。

本批改动文件清单（未提交）：`modlattice/scripts/check.sh`、`modlattice/scripts/acceptance-manifest.json`、
`.github/workflows/ci.yml`、`modlattice/scripts/tests/test_gate_recorders.py`，以及本节所在的
`modlattice/docs/implementation/FV-REAL-ENGINE-EVIDENCE.md`。
