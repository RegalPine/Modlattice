# MLT-ADR-009：Workspace 与增量同步

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-009 |
| Title | Workspace 与增量同步 |
| Status | DEFERRED（POC-06 预研 spike 只覆盖 ARCH-015 §12.2 十二项中的 4 项，其余 8 项零证据，**不得推进 ACCEPTED**） |
| 决策负责人 | —（未批准，留阶段 5） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §12/§5.5、MLT-ARCH-010 §12、MLT-ARCH-009、MLT-ARCH-011 §8.1、MLT-IMPL-01 §10.2 |
| 关联 POC | POC-06（预研 spike，非出口必须项） |

## Context

ARCH-015 §12.1 要求验证「Modlattice 能否安全地操作真实工程目录，并完成可恢复的生成、构建和测试任务」，§12.2 把验证内容拆成 12 项：Workspace Root 管理、路径规范化、符号链接处理、Artifact Ownership、File Scanner、Diff Analyzer、Synchronization Plan、SAFE_UPDATE、Execution Provider、超时和取消、失败恢复、服务端隔离 Worker。§12.3 给出 8 条验收标准。ARCH-010 §12 则规定了恢复侧的语义：§12.2 Workspace Journal 字段、§12.3 恢复策略（含 NEEDS_RECOVERY）、§12.4 恢复边界（**不得无条件回滚**用户现场）。

本 ADR 覆盖的是「增量同步」这一整条链路：从扫描真实目录、与模型/生成产物做差异分析、产出 Synchronization Plan、按 SAFE_UPDATE 策略落盘、并用 Journal 支撑中断恢复。这条链路同时是 R-006（增量生成覆盖用户代码 → 工程资产丢失）的正面解法。

阶段 0 按分级原则（计划 §C3 / IMPL-01 §10.2）对 POC-06 只做**轻量 spike**：证明安全边界与执行控制的机制在纯 Rust + POSIX 接口上可用，**不实现同步治理**（阶段 5 主体交付），也不评估多租户隔离（阶段 6/7）。

## Decision Drivers

用户资产不可丢失（R-006 后果最重）、中断后必须可识别而非静默损坏（ARCH-010 §12.3/§12.4）、安全边界须在类型层不可绕过而不只写在文档、跨平台可移植性（macOS/Linux/Windows 语义差异）、不过早固化 Plan 数据结构（R-009 抽象过早）、不越权裁决阶段 5 事项、不引入未验证既成事实（ARCH-000 §7 约束 8）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| Ownership 决策 + 写前摘要核对（spike 采用） | `ownership::plan_write` 产出 Create/Overwrite/SkipUnchanged/Blocked 四值计划；`guard_external_edit` 以基线摘要核对磁盘现场 | 实测：`Blocked` 优先于 `SkipUnchanged`，用户归属目标即使内容相同也不写（磁盘字节不变）；外部编辑被检出后守卫拦住 Overwrite，现场保留 | 归属只有 `Generated/UserOwned` 两值；摘要口径为 SHA-256 自定，未与 ARCH-010 对齐；无 Diff 语义（只判"是否变过"，不判"变成什么"） |
| Journal 追加式审计（spike 采用） | JSONL 只追加，`classify_recovery` 按 operation_id 取最后一条判定孤儿，撕裂行数计入 `NEEDS_RECOVERY` | 真实 `abort()` 崩溃注入证得：残片被计数且**不吞掉后续记录**；未闭合操作可阻断破坏性操作 | 无 fsync、无并发写锁、无容量轮转；「最后一条为准」是本 spike 自定口径，正式口径须阶段 5 与 ARCH-010 §12.3 对齐 |
| 完整 File Scanner + Diff Analyzer + Sync Plan 先行 | 阶段 0 即实现扫描/差异/计划三层 | 表面覆盖 §12.2 第 5/6/7 项 | ❌ 属阶段 5 主体交付；无真实工程负载可跑（Golden Project 未建，R-010）；会产出无证据支撑的 Plan schema → 触发 R-009。本 ADR 拒绝 |
| 中断后自动回滚 | Journal 存在即撤销已写文件 | 表面"更安全" | ❌ 直接违反 ARCH-010 §12.4「不无条件回滚」；用户手改与生成写入混杂时回滚即二次损坏。本 ADR 排除 |
| 阶段 0 即定同步策略与 Plan 契约 | 直接 ACCEPTED | 减少后续返工 | ❌ §12.2 十二项中 5/6/7/9/12 五项零证据，§12.3 第 7 条（租户隔离）完全未碰，违反 §14.1 与 §4.2。本 ADR 拒绝 |

## Decision

**本 ADR 不做同步策略与 Plan 契约选型**，阶段 0 只固定以下三条已具备 spike 证据的机制性结论：

1. **归属决策必须先于渲染与写盘，且"拒绝写"是一种正常结果而非异常**：`Blocked` 的优先级高于 `SkipUnchanged` 与 `Overwrite`，即使用户归属文件内容与待写产物逐字节相同也不写盘。增量生成的安全底座是"宁可不写"，而不是"写了再回滚"。
2. **一致性判定必须以磁盘现场为准，不以内存快照为准**：写前核对基线摘要，不一致时报 `CONFLICT_ERROR / WORKSPACE_STATE_MISMATCH` 并拒绝写入，**不猜测哪一侧正确**（ARCH-010 §12.4）。
3. **审计链必须能容忍自身被崩溃截断**：Journal 采用只追加 + 行边界修复（末尾无换行时先补分隔符），使撕裂记录只损失一条而不污染后续记录；`torn_lines > 0` 或存在未闭合操作即置 `NEEDS_RECOVERY`，并在该状态下**阻断一切破坏性操作**（§12.3 第 6 条的"可识别"部分达成，"可恢复"部分未做）。

**DEFERRED 未裁决子项（全部留阶段 5）**：File Scanner 的扫描范围与忽略规则（`.gitignore` 语义、符号链接、二进制/大文件）；Diff Analyzer 的差异粒度（文本行 / AST / 区域标记）；Synchronization Plan 的数据结构与幂等键；SAFE_UPDATE 的完整策略分支与用户交互形态；Ownership 的归属口径（R-4 多套并行口径**未裁决**，第三种归属如 `Hybrid`/区域式标记未评估）；Execution Provider 抽象；服务端隔离 Worker 与租户资产隔离（§12.3 第 7 条）；自动恢复策略本体（本 spike 只做识别与阻断）。

## Rationale

POC-06 `poc/poc06-workspace-exec-spike` 39 项测试全绿（另有 4 项 `#[ignore]` 粗测），`bash poc/scripts/check.sh` 门禁通过，全 workspace 111 通过 / 0 失败 / 7 忽略。与本 ADR 直接相关的证据：`ownership.rs` 5 项（含 `user_owned_targets_are_blocked_even_when_content_is_identical`、`stale_disk_snapshot_is_refused_instead_of_guessing`、`external_edit_guard_keeps_the_scene_instead_of_rolling_back`）；`journal_recovery.rs` 7 项（含 `a_real_crash_leaves_a_countable_torn_record_and_later_appends_survive_it`、`untrusted_text_in_paths_cannot_forge_journal_lines`）。

机制结论成立，但 §12.2 第 5/6/7/9/12 项**零证据**，§12.3 第 7 条（服务端租户执行资产互不可见）不在阶段 0 范围，第 6 条只达成"识别"未达成"恢复"。故状态定为 **DEFERRED**：既非候选方案，也未裁决，仅登记已证机制与明确缺口。

## Consequences

- 阶段 1 不引入 Workspace 同步模块；`poc/poc06-workspace-exec-spike` 作为可弃预研不晋升 `modlattice/`，`Ownership` 两值枚举与 `plan_write` 不得被当作产品契约继承。
- 「先决策后写盘」「以磁盘现场为准」「Journal 只追加且自身可容忍截断」三条机制约束，建议阶段 1 起即以架构测试形式纳入门禁（与 POC-01/POC-05 同法），而非留待人工评审。
- 阶段 5 启动时须先补齐 §12.2 未验 5 项，并在真实 TaskFlow 工程上跑通扫描→差异→计划→落盘全链路，再评估是否推进；同时把 `classify_recovery` 的"最后一条为准"口径与 ARCH-010 §12.3 对齐后固定。
- 本 ADR 与 MLT-ADR-011（安全与隔离边界）、MLT-ADR-015（执行隔离与 Worker）耦合：Ownership/路径守卫属边界侧，Execution Provider 属隔离侧，三者不同步冻结会造成"计划能产出但无法安全执行"的断层。
- 深层新路径的父目录创建在 spike 中由测试夹具代劳（`apply_plan` 内 `create_dir_all`），正式实现的目录生命周期管理属阶段 5 职责，已登记报告 §6 第 1 条。
- **可逆性**：**可逆**。未冻结 Scanner/Diff/Plan 任何数据结构与归属口径；Journal 格式虽已写入文件，但为追加式 JSONL 且未产生跨版本消费方，重定义成本限于单模块；PoC 代码物理隔离于 `poc/`。

## Risks

- **R-006**（增量生成覆盖用户代码 / 工程资产丢失）：本组给出**部分**缓解证据——归属优先级与写前摘要核对可阻止"无条件覆盖"，且由测试锁死；但 Diff 语义与 OVERWRITE 策略未定，真实生成负载（含多文件重命名/删除）下的行为**未测** → 风险**未缓解**，主体留阶段 5。
- **R-007**（数据库与文件不一致）：相邻缓解——Journal 记录 `intended_hash/previous_hash` 与操作轨迹可支撑事后检测；两阶段写入协议本体在 POC-03/ADR-004。
- **R-009**（技术抽象过早）：刻意**未建** `SyncPlan`/`ExecutionProvider` trait，只留最小函数式 API，避免在无真实负载情况下固化抽象。
- **R-010**（Golden Project 只停留在文档）：本组只验机制层，未执行任何真实构建/测试任务，故"完成可恢复的生成、构建和测试任务"这一 §12.1 目标只覆盖了一半。
- **R-1**（第四套执行状态）：遵守——恢复态一律复用 `poc03_repo_port::ExecutionStatus`（ARCH-014 §8.1 十一态），`NEEDS_RECOVERY` 未自造；ARCH-011 §7.3 第四套仅登记不并入。
- **R-4**（文件所有权口径多套并存）：仅登记不裁决，`ownership.rs` 头注释显式标注本枚举是 spike 口径。

## Validation Evidence

- 源代码：`poc/poc06-workspace-exec-spike/src/ownership.rs`（`Ownership` + `plan_write` + `guard_external_edit`）、`src/journal.rs`（`JournalEntry`/`Journal::append`/`read`/`classify_recovery`/`record_recovery`）。
- 自动化测试：`tests/ownership.rs`（5：归属优先级、快照不一致、外部编辑现场保留）、`tests/journal_recovery.rs`（7：真实崩溃撕裂注入、孤儿识别、恶意文本不可伪造记录行）。
- 复现命令：`bash poc/scripts/check.sh`、`cd poc && cargo test -p poc06-workspace-exec-spike --offline`、`cd poc && cargo test -p poc06-workspace-exec-spike --release --test perf_probe -- --ignored --nocapture`。
- 验证报告：`poc/reports/poc06-workspace-exec-spike.md`（§1 十二项覆盖表、§4.2 负面用例结果、§4.3 §12.3 验收判定、§6 九条已知限制、§9 六项后续验证计划）。
- commit_id：d1d5825。
- 免验证理由：**不适用**（本 ADR 为 DEFERRED，本身即"证据不足以裁决"的显式记录）。

## Related Documents

- 规范：MLT-ARCH-015 §12（验证目标/内容/验收）与 §5.5（执行隔离候选 + 强制负面场景）、MLT-ARCH-010 §12（Workspace Journal / 恢复策略 / 恢复边界）、MLT-ARCH-009（生成引擎，Ownership 的消费方）、MLT-ARCH-011 §8.1、MLT-ARCH-014 §8.1（执行状态权威）、MLT-IMPL-01 §10.2（阶段边界）。
- ADR：MLT-ADR-008（Prototype Mapping 与 Generation Engine，DEFERRED，Ownership 的上游）、MLT-ADR-011（安全与隔离边界）、MLT-ADR-015（执行隔离与 Worker）、MLT-ADR-004（两阶段写入协议）、MLT-ADR-010（追溯与 Evidence）。
- 风险：RISK-LEDGER R-006 / R-007 / R-009 / R-010 / R-1 / R-4 / R-11（本次新增）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 5 同步治理落地时，本记录须更新状态并补录证据，而非另造编号）
