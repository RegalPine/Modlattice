# B01 假成功止血与可信门禁 证据（补档索引）

> **本文件的性质必须先说清**：B01 当时**没有**独立的实施报告。它的结论分散在
> `F1-evidence.md`～`F7-evidence.md`、`CI-evidence.md`、`GOLDEN-PROJECT-REPORT.md` 与
> `docs/adr/RISK-LEDGER.md` §现行实施事实之中。本文件是 **2026-12-21T08:41Z 在 HEAD `d905637`
> 上按 B12-0（治理对齐，计划 §十一 A1）补建的可追溯索引**，只做两件事：
> ①把既有结论与其落点文件、提交、用例名对齐；②对当时用于止血的门禁在今天的复跑结果。
> **它不是新的验收证据，不新增任何结论，也不回写历史报告当时的措辞。**

## 范围与当前结论

- 批次目标（计划 §五 B01）：止住「假成功／危险写盘／证据吞错」三类问题，并让门禁本身可信。
- 落地提交：`361a657`（该批的写入、脚本与测试在同一次提交进入历史；B01～B05 未逐批分提交）。
  计划 §五 B01「修改」清单中的入口在本索引写入点 `d905637` 全部存在。
- **结论**：B01 的止血目标已达成且**至今仍被真实用例守住**（见「今日复跑」）。
  B01 当时刻意留下的「临时 fail-closed 的 P0 入口」**已被后续批次替换**：
  REST／CLI／stdio／Remote MCP 的真实接线由 B08 交付，真实 Build/Test 由 B09 的 `LocalWorker` 交付，
  因此「临时拒绝」不再构成现行缺口。仍未闭合的缺口以计划 §十一 A 组为准。
- 本批不关闭任何风险条目：它只把「不能假绿」的纪律固化成可复跑门禁（R-010 因此为 MITIGATED，非 CLOSED）。

## 止血的五个面与落点对齐

| # | B01 要求（计划 §五 B01 实施 1～5） | 现行落点 | 守它的用例／门禁 |
|---|---|---|---|
| 1 | 未接入真实服务的入口不得返回固定 ACCEPTED／SUCCEEDED／VERIFIED／frozen | `crates/modlattice-rest/src/**`（无 `NOT_IMPLEMENTED`／`Unsupported` 占位残留，`grep` 为空）、`crates/modlattice-runtime/src/capability/taskflow_scene.rs`（Requirement／Baseline 场景已由 B04 改为真实资产链，`delegatesTo`／`frozen` 投影不再是业务出口） | `crates/modlattice-runtime/tests/taskflow_scene_e2e.rs`、`crates/modlattice-rest/tests/api_contract_flow.rs`（B04／B08 承接） |
| 2 | `AlwaysCreateNew` 冲突立即返回且不写盘；读取／备份／rename 失败不被吞；无可靠旧摘要时 SAFE_UPDATE 拒绝覆盖 | `crates/modlattice-generation/src/writer/mod.rs` | `crates/modlattice-generation/tests/writer_fail_closed.rs` **8 例**：`always_create_new_rejects_existing_target_and_preserves_bytes`、`safe_update_requires_trusted_ownership_and_old_digest`、`safe_update_cannot_bypass_ownership_by_renaming_the_variant`、`unreadable_directory_target_is_not_treated_as_empty`、`backup_preserves_non_utf8_bytes_before_overwrite`、`new_file_uses_byte_sha256`、`dangling_symlink_is_not_a_new_file`、`concurrent_create_has_exactly_one_winner` |
| 3 | E2E 依赖失败短路：下游标 `NOT_EXECUTED` 而非继续产成功证据；GP-E18 纳入流程；删除「>=17 即完成」判定 | `examples/taskflow/src/e2e/mod.rs:170`、`:196`（两处 `"status": "NOT_EXECUTED"` 短路）；`mod.rs:380`「增量演进尚未完成，拒绝 GP-E18 成功证据」；`e2e/traceability.rs:32`「无真实需求资产入库，追踪阶段拒绝伪造 GP-E17」 | `examples/taskflow/src/bin/taskflow-golden-project-e2e.rs` 真实进程退出码；`scripts/evidence.py:212` `validate_log` |
| 4 | `evidence.py` 保留命令退出码、标准化状态大小写、区分同名测试的包／目标／套件、从同一次日志解析而非重跑造证据 | `scripts/evidence.py:90`（保留 `proc.returncode`）、`:212–216`（`exit_code != 0` 直接记为问题）、`:253`（给了 `--log` 却没给 `--exit-code` 即拒绝） | `scripts/tests/test_evidence.py` **13 个 fixture 用例** |
| 5 | CI 删除测试失败吞错与必需 artifact 缺失忽略；失败日志仍上传但 job 必须失败 | `.github/workflows/ci.yml`（`grep` 无 `continue-on-error`／`\| true`／`allow_failure`，命中数为 0）；唯一事实来源为 `scripts/check.sh:43–52`——用 `PIPESTATUS` 同时判 cargo 与 tee 的退出码，非零即 `exit 1` | `scripts/check.sh` 自身；`scripts/tests/` fixtures |

## 今日复跑（写本索引时真实执行，非引用历史数字）

工作目录 `modlattice/`，工具链 rustc／cargo 1.99.1：

| 命令 | 实际结果 |
|---|---|
| `cargo test --locked -p modlattice-generation --test writer_fail_closed` | **8 passed / 0 failed / 0 ignored**，退出 0 |
| `python3 -m unittest scripts.tests.test_evidence -v` | **13 个 fixture 用例全过**，退出 0 |
| `grep -c "continue-on-error\|| true\|allow_failure" ../.github/workflows/ci.yml` | **0 命中** |
| `grep -rn "NOT_IMPLEMENTED\|Unsupported" crates/modlattice-rest/src/` | **0 命中**（临时拒绝入口已被后续批次替换） |

## 诚实边界

- 本文件证明的是**「假成功路径已被门禁阻断」这一纪律仍然成立**，不证明完整 P0 已交付：
  M8 主体（全 GT／GP-E01～18／跨平台／真实浏览器与原生窗口）仍未达成，见计划 §十、§十一。
- 「>=17 即完成」这类**证据计数式判定**在现行 `scripts/evidence.py` 与 `examples/taskflow/src/e2e/**`
  中已检索不到（`grep` 无命中）；十八份 GP-E 证据的**逐项内容验证**属 B12-4，尚未做（计划 §十一 A6）。
- B01 未产生独立报告这一事实本身已作为治理缺口登记在计划 §四 批次表与 §五 B12 第 0 项；
  本索引即为该缺口的处置件，**不追溯声称 B01 当时已写过本报告**。

## 相关证据

- `modlattice/docs/implementation/F1-evidence.md`～`F7-evidence.md`（阶段 1 逐子阶段结论与 `commit_id`／`execution_id`）
- `modlattice/docs/implementation/CI-evidence.md`（`scripts/check.sh` 同次测试日志生成的门禁证据）
- `modlattice/docs/implementation/GOLDEN-PROJECT-REPORT.md`（TaskFlow Golden Project 真实运行报告）
- `docs/adr/RISK-LEDGER.md` §现行实施事实（B01「已完成止血」的权威登记处）
