# 阶段 0 出口评审（M0）

> 依据阶段 0 实施方案 §D（出口评审与收口）与 `MLT-ARCH-015` §14.1「阶段退出条件」、`docs/plans/Modlattice 分阶段实现计划.md` §3/§13.2（M0）逐项核对。
> 本文件是「阶段 0 是否真完成」的收口结论，也是阶段 1 `modlattice/` 选型输入的**唯一权威清单**。
> 评审日期：2026-12-19（工具链指纹 rustc/cargo 1.99.1，Darwin 25.6.0 arm64）；证据入库 commit：`d1d5825`（后续两次补测：`ea39e02`、`5dc8ee9`）。

## 1. 出口判据逐项对照：POC-01~03（出口必须项，须齐备七要素）

| 要素 | POC-01 Domain Core | POC-02 Model & Schema Runtime | POC-03 Repository & Traceability |
|---|---|---|---|
| ① 源代码 | `poc01-domain-core`（error/identity/event/service，6 个源文件）+ `poc01-tracing-probe` | `poc02-model-schema`（schema_def/instance/runtime/reference/compat/binding，7 个） | 端口 + 三适配器 + testkit 共 5 crate（`poc03-repo-{port,rusqlite,sqlx,diesel,testkit}`） |
| ② 自动化测试 | **15 通过**（domain_rules 5 / application_service 3 / architecture 2 / error_taxonomy 2 / event_serde 2 / tracing_json 1） | **17 通过**（schema_validation 4 / identity_content 4 / cross_reference 4 / version_compat 5） | **13 通过**（conformance 4 / crash 4 / concurrency 3 / backup 1 + port 单测 1），同一套 conformance 跑遍三适配器 |
| ③ 验证报告 | `poc/reports/poc01-domain-core.md` | `poc/reports/poc02-model-schema.md` | `poc/reports/poc03-repository-traceability.md` |
| ④ 性能/基准证据 | `benches/`：validate 1k ≈ 72µs、10k ≈ 657–713µs；content_hash 1k ≈ 321µs；**事件发射吞吐**（`event_emit` 三档归因）：纯发射 ≈ 0.37µs/事件（≈2.7M/s）、含序列化 ≈ 0.57µs/事件，1k→10k 单位成本持平（线性），且较 POC-03 实测 DB 提交吞吐高约三个数量级 → Outbox 瓶颈在事务而非领域侧 | `benches/`：validate 10k ≈ 2.05ms、50k ≈ 10.5ms（近似线性，对 MLT-02-04 §4.1 P95≤2s 余量 >190×）；**流式 vs 全量内存峰值实测**（`examples/memprobe.rs` + `scripts/memprobe.sh`）：200k 元素全量 167MiB vs 流式 9MiB（规模无关），耗时再省 11–17%，且两策略检出等价（三档 PASS） | `benches/` + 实测：两阶段写入 ~0.26–0.33ms（余量 ≈3000×）；4 写者 ×25 提交 ≈1794 TPS，`SQLITE_BUSY` 上抛 0；busy_timeout 因果对照 39µs vs 328ms |
| ⑤ 已知限制 | 报告 §6 | 报告 §6（含类型系统三套口径不裁决） | 报告 §6（含掉电/`fsync` 失败、多进程并发未测） |
| ⑥ 风险映射 | 报告 §7 | 报告 §7 | 报告 §7 |
| ⑦ ADR 更新 | ADR-001/002/005 → ACCEPTED | ADR-003 → ACCEPTED（类型系统统一子项 DEFERRED） | ADR-004 → ACCEPTED；ADR-010/014 → ACCEPTED（子项 DEFERRED） |
| ⑧ 阶段 1 进入条件 | 报告 §9 | 报告 §9 | 报告 §9 |

**判定：POC-01~03 七要素齐备。** ARCH-015 §9.2 四项必验机制全部有真实证据：两阶段写入协议（含 T1 后 / T2 前两个 SIGKILL 注入点 + 按修订 ID+摘要幂等恢复）、乐观并发（`base_revision` 冲突识别率 100%）、内容哈希与 DB↔文件不一致检测、TraceRelationship 最小查询 + Execution Record + Evidence Registry + 备份恢复。

## 2. 出口判据逐项对照：POC-04~06（预研 spike，要求 = 明确状态 + 后续验证计划）

| 项 | 结论状态 | 深度证据 | 后续验证计划落点 | 关联 ADR 状态（**严禁 ACCEPTED**） |
|---|---|---|---|---|
| POC-04 Prototype & Generation | 待验证 | 15 通过 / 1 忽略：三引擎各 51 次重复渲染字节+SHA-256 一致、Manifest 解析、Dry Run 零副作用 | 报告 §9（阶段 4：Mapping 契约/Planner/增量策略） | ADR-007 **PROPOSED**、ADR-008 **DEFERRED** |
| POC-05 Agent & MCP | 待验证 | 12 通过 / 2 忽略：`tools/list` 与领域投影逐项相等、`tools/call` 与直接领域调用逐字节相等、11 类错误映射完备、边界断言 4 项 | 报告 §9（阶段 3：§11.2 未验 6 项 + 传输选型） | ADR-006 **PROPOSED**、ADR-013 **DEFERRED** |
| POC-06 Workspace & Execution | 待验证 | 39 通过 / 4 忽略，§5.5 四类负面全部落实为断言（路径逃逸/符号链接/任务中断/资源耗尽 ×12 条） | 报告 §9（6 项：平台矩阵、受限网络、`pre_exec` 回传、进程树、Scanner/Diff/Plan、所有权裁决承接） | ADR-009 **DEFERRED**、ADR-011/015 **PROPOSED** |

**判定：三组预研均未产出选型结论，状态与缺口显式登记。** 全 workspace 累计 **111 通过 / 0 失败 / 7 忽略**（11 个 crate，`bash poc/scripts/check.sh` 门禁通过：fmt + `clippy --all-targets -D warnings` + test + 交叉引用校验）。

## 3. 交叉引用校验（§D1 第四项）

四向可解析性由可重跑脚本 `poc/scripts/xref-check.py` 检查，并已纳入 `check.sh` 末步。校验内容：

1. 报告 front-matter 六字段齐备（poc / 结论状态 / 关联规范 / 关联 ADR / crate / 测试 / commit），且 crate、测试目录、正文提到的 `src|tests|benches/*.rs` 真实存在（支持 `poc03-repo-*` 通配与 `{a,b}.rs` 花括号展开）。
2. `MLT-ARCH-NNN §N.N` 引用能在 `docs/specs/17-ARCH-架构细化/` 对应文件的真实标题中解析。
3. ADR 记录符合 `template.md` 十段结构、Status 属 ARCH-015 §4.2 五态、Consequences 用 §2.4 词表标注可逆性、Validation Evidence 路径可解析；ACCEPTED 者必须指向 `poc/reports/*.md`。
4. 四处一致：`index.md` 台账 ↔ ADR 记录文件 ↔ `poc/POC-RESULTS.md` ↔ `poc/reports/README.md`；预研 POC 关联 ADR 若为 ACCEPTED 即失败。
5. 风险编号：RISK-LEDGER 覆盖 §15 R-001~R-010 + 计划 §14 R-1~R-6 + 阶段 0 新增 R-7~R-11；各 ADR `## Risks` 引用的编号必须在台账存在。

**实测结果：检查 20 个文件（6 报告 + 14 ADR 记录 + 台账），0 项失败。** commit_id 已回填至证据入库 commit `d1d5825`，无遗留提示。

> 收口过程中由该脚本抓到并修复的两处真实缺陷：① `xref-check.py` 早期用 `os.path.relpath(相对输入, REPO)` 做仓库相对化，该调用会按**当前 CWD** 解析——因此从仓库根调用时全绿、而 `check.sh`（`cd poc` 后调用）却报 77 项假失败；已改为纯字符串前缀剥离 + `normpath`，现从仓库根 / `poc/` / `/tmp` 三种 CWD 运行结果一致（0 失败），且末次 `bash poc/scripts/check.sh` 全链（fmt + clippy + test + xref）退出码 0。② 报告 `commit` 字段早期只接受单一哈希，与补测后的「主证据 / 补测证据」并列记法冲突而误报「既非哈希也非待回填」；已改为抽出字段内**全部**哈希逐个校验 git 历史存在性，并用假哈希 `deadbeef` 做负向测试证实仍会拦截。

## 4. 阶段 1 选型输入清单

### 4.1 已 ACCEPTED（可作为阶段 1 既定输入继承）

| ADR | 结论要点 | 关键证据 |
|---|---|---|
| MLT-ADR-001 | 模块化单体 + 单向依赖方向；工具链指纹 `edition=2024` / `resolver=3` 经实测确认可用（R-7 关闭） | POC-01 `architecture.rs` 清单+源码双锁断言 |
| MLT-ADR-002 | 内容/UUID 驱动的身份 newtype、`DomainError` 稳定分类（对齐 MLT-14-01 §9.3 十一类）、纯数据可序列化 `DomainEvent`；结构化日志取 `tracing` | POC-01 15 项 + bench 数据（含 `event_emit` 事件发射吞吐）；tracing probe 1 项 |
| MLT-ADR-003 | Schema 运行时经可替换 `SchemaValidator` trait 封装（引擎 `jsonschema`），内容哈希与名称/路径无关 | POC-02 17 项；50k 元素 10.5ms；大文档流式 9MiB vs 全量 167MiB（`ea39e02`） |
| MLT-ADR-004 | **SQLite 驱动主选 rusqlite**；Repository 端口不暴露 SQL/事务对象；两阶段写入协议成立 | POC-03 13 项（三适配器同测）+ 崩溃注入；依赖 71 vs 311/80 节点、冷编译 9s vs 17s/16s |
| MLT-ADR-005 | Capability 与应用服务边界：领域能力经统一 Port 组合，内存桩即可证明不依赖 DB | POC-01 `application_service` 3 项 |
| MLT-ADR-010 | 追溯关系建模（`traces` 边表 + Requirement→Model→Artifact 两跳）+ Evidence Registry；执行状态复用 ARCH-014 §8.1 十一态 | POC-03 `cross_reference` 4 项、三适配器全绿 |
| MLT-ADR-014 | 本地存储技术定档 SQLite/WAL；PG 差异点逐条预登记 | POC-03 PRAGMA 矩阵 bench + `backup` |

### 4.2 仍 DEFERRED / PROPOSED（阶段 1 **不得**当作既成事实）

| ADR | 状态 | 未裁决原因 | 承接阶段 |
|---|---|---|---|
| MLT-ADR-006 | PROPOSED | §11.2 十项仅 4 项有证据；身份权限、高风险审批、执行记录零证据；SDK 不入选型 | 阶段 3 |
| MLT-ADR-007 | PROPOSED | POC-04 未触达 Prototype Package 与 Registry 主题 | 阶段 4/8 |
| MLT-ADR-008 | DEFERRED | 引擎层确定性已证，Mapping 契约与「模型驱动 vs 外部 AI 直接写码」核心问题未验 | 阶段 4 |
| MLT-ADR-009 | DEFERRED | §12.2 十二项中 File Scanner / Diff Analyzer / Sync Plan / Execution Provider / 服务端 Worker 五项零证据 | 阶段 5 |
| MLT-ADR-011 | PROPOSED | ARCH-012 §11.3 八项中命令白名单 / 环境变量过滤 / 网络限制 / 降权四项零证据；内存隔离存在硬缺口（R-11） | 阶段 1 + 5 |
| MLT-ADR-012 | PROPOSED（未建档） | 阶段 0 无任何证据，按「不预建空壳记录」政策保持预留 | 阶段 7 |
| MLT-ADR-013 | DEFERRED | REST/CLI 侧无代码证据，仅登记错误/Schema 映射起点 | 阶段 3/5 |
| MLT-ADR-015 | PROPOSED | §5.5 六方向仅「本地子进程」与「macOS 沙箱」有实测；容器/远程 Worker/受限网络零实测；决策本身**难逆**，证据强度不匹配 | 阶段 1 + 6/7 |

另有子项 DEFERRED 但主体 ACCEPTED（标记 `ACCEPTED*`）：ADR-003 的类型系统统一（R-4）、ADR-010 的追溯深度与证据治理（R-5）、ADR-014 的服务端存储（PG 实跑，R-9）。

## 5. 遗留项与进入阶段 1 的前置条件

1. **commit_id 回填（已关闭）**：阶段 0 全部产物（`.gitignore`、`README.md`、`docs/adr/`、`docs/plans/`、`poc/`，共 120 个文件，`poc/target/` 已由 `.gitignore` 排除）已于 commit **`d1d5825`** 入库（上一 commit 为 `e4fefb0`）。6 份报告与 14 份 ADR 的 commit 字段、`docs/adr/index.md` 的 `报告路径@d1d5825` 记法均已回填，§A3 规则「置『已结论』必须附验证报告路径 + commit」正式满足。回填自身产出的下一个 commit 只改元数据、不改证据内容，因此所有报告 front-matter 的测试/基准数值仍与 `d1d5825` 的代码一致（可由 `git show d1d5825` 复核）。收口后又补一次实测 commit **`ea39e02`**：补做计划 §B2 明列但首轮仅登记为「留后续」的「大文档流式 vs 全量内存峰值」证据（新增 `poc/poc02-model-schema/examples/memprobe.rs` 与 `poc/scripts/memprobe.sh`，实测数据已入 poc02 报告 §4 与 ADR-003），**未改变任何技术结论**。再补一次实测 commit **`5dc8ee9`**：补做计划 §B1 明列但首轮缺失的「事件发射吞吐」基准（新增 `event_emit` 三档归因，实测数据已入 poc01 报告 §4 与 ADR-002），同样**未改变任何技术结论**；`ea39e02` 与 `5dc8ee9` 两次补测后，门禁仍为 111 通过 / 0 失败 / 7 忽略。
2. **R-11（本阶段新增）**：Darwin 25.6.0/arm64 上 `setrlimit` 的 RLIMIT_AS/DATA/RSS 全部 `rc=-1 errno=22(EINVAL)`（内核直接拒收，非"设了不生效"），唯一替代是父侧 `proc_pid_rusage` 看门狗且 overshoot 显著（阈值 64MiB → 峰值中位 211MiB）→ 阶段 1 **禁止**采纳以 `RLIMIT_AS` 为前提的内存隔离设计，须先做 Linux/Windows 平台矩阵复验。
3. **R-2 收口情况**：tracing ✅、SQLite 驱动 ✅ rusqlite、Tauri 保持候选、PostgreSQL 保持 DEFERRED。
4. **未裁决口径不得被静默择一**：类型系统三套（R-4 / ARCH-004 §7.3）、执行状态第四套（R-1 / ARCH-011 §7.3）、文件所有权、能力域、测试分层——阶段 0 一律仅登记并引用 interim 权威。
5. **阶段 0 未做（刻意）**：不建 CI（仅本地 `poc/scripts/check.sh`）、不造 `modlattice/`、不引入阶段 1+ 产品件（无生成引擎 / MCP Server 产品件 / 同步治理 / 多租户隔离）。

## 6. M0 判定

- 分阶段计划 §13.2 M0 条件 = 「POC-01~03 有结论 + ADR 机制建立」。
- POC-01~03 七要素齐备且 ADR-001/002/003/004/005/010/014 已 ACCEPTED（子项显式 DEFERRED）→ **条件 1 达成**。
- ADR 机制已建立：`docs/adr/`（README 流程规范 + template + index 台账 + 14 份记录，编号严格取自 ARCH-015 §4.4，未另造）+ `RISK-LEDGER.md`（R-001~R-010 / R-1~R-6 / R-7~R-11）+ 可重跑的 `xref-check.py` 一致性校验 → **条件 2 达成**。
- 出口判据四条（`poc/POC-RESULTS.md`）全部满足并勾选（含证据闭环）；另按计划 §A~§D 每条显式要求做了 66 项断言的完成度复算（见 §7），发现的三处缺口已全部关闭。

**结论：M0 达成，阶段 0 完成（含证据闭环），可进入阶段 1。** 出口判据四条（`poc/POC-RESULTS.md`）已全部勾选；§5 第 1 条的 commit 回填已关闭，不再有任何形式遗留。阶段 1 的选型输入以 §4.1 为准，§4.2 的 8 项在对应阶段补做 PoC 前不得晋升；进入阶段 1 时须同时带走 §5 第 2 条（R-11 禁用 `RLIMIT_AS` 前提设计）与第 4 条（四套未裁决口径仅登记）。

## 7. 附录：完成度自查（逐条断言复算）

出口判据勾选后，又按计划 §A1~§D2 的**每一条显式要求**重写了一轮机器可复算的断言（非引用前序会话结论），共 **66 项断言全部成立**。覆盖面：

| 面 | 断言内容 | 结果 |
|---|---|---|
| §A1~§A4 | `.gitignore` 四类条目与 `git check-ignore` 实际生效、根 README 声明、template 十五字段（ARCH-015 §4.1 全字段 + 可逆性）、README 编号/五态/变更规则、index 15 项台账、POC-RESULTS 六行三态、RISK-LEDGER R-001~010 + R-1~R-11、workspace `resolver=3`/`edition=2024`/11 members、四个工具链配置文件、报告模板必填段 | 全部成立 |
| §B1~§B3 | 计划明列的每个源文件/测试文件/基准文件逐个存在（含 poc02 `examples/memprobe.rs`、poc03 三适配器 + testkit）、领域核心 `[dependencies]` 段无 DB/协议/UI 关键字、三组必验机制与两组补测证据（内存峰值、事件发射吞吐）均已写入报告正文 | 全部成立 |
| §C1~§C3 | 三组 spike 报告含各自必验点（确定性渲染/Manifest/Dry Run、§5.3 SDK 边界约束、§5.5 四类负面场景）与「后续验证计划」；ADR-006/007/008/009/011/013/015 均为 PROPOSED/DEFERRED，**无一份 ACCEPTED** | 全部成立 |
| 红线 | 无 `.github/`（不建 CI）、无 `modlattice/`、无根 `Cargo.lock`（poc 独立 lock）、ADR 文件仅 14 份且编号严格落在 001~015（ADR-012 按政策未建档） | 全部成立 |

自查发现的三处缺口已全部关闭，不影响 §1~§6 的技术结论：

1. 计划 §B1 明列的「事件发射吞吐」基准首轮缺失 → 补做于 `5dc8ee9`（§5 第 1 条）。
2. 计划 §B2 明列的「大文档流式 vs 全量内存峰值」首轮仅登记为「留后续」→ 补做于 `ea39e02`。
3. `docs/adr/README.md` 的编号范围写法与计划 §A2 引用的 ARCH-015 §4.4 原记法不一致 → 收紧于 `4dbbcdb`（纯治理文案）。

