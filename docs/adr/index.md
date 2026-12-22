# ADR 决策台账（index）

> 本文件是根 `docs/adr/` 与实施 `modlattice/docs/adr/` 两目录的唯一编号登记表；同一编号只能有一个主记录。实施补充须标记 `IMPLEMENTATION_SUPPLEMENT` 与有效所属 ADR。B02 按实测范围同步当前状态，以下历史阶段 0／1 说明不回写为当时已完成。
>
> 依据 `MLT-ARCH-015` §4.4（编号目录）与 §4.5（决策与证据台账）建立。**初值一律 PROPOSED**（§4.5：没有关联证据的项目保留为 PROPOSED）。批准时补录负责人、日期、实际证据位置、结论与受影响文档；未执行的 PoC 保持待验证。
>
> 证据位置中的 `报告路径@<sha>` 记法：`@` 后为该证据入库的 commit 短哈希（IMPL-01 §8.3 「测试证据关联 commit_id」要求）。阶段 0 全部证据入库于 `d1d5825`。
>
> 阶段 1 起证据文档与被测代码分两次提交（先 `feat(f{n})` 代码提交，后 `docs(f{n})` 证据入库），因此 `@` 后取**被测代码 commit**（与证据文档内的 `commit_id` 字段一致）；证据文档自身入库的 commit 记在该 ADR 的 Validation Evidence 小节。

| ADR | 决策范围 | 状态 | 关联 POC | 负责人 | 日期 | 证据位置 | Superseded By |
|---|---|---|---|---|---|---|---|
| MLT-ADR-001 | 系统总体架构与模块化单体、依赖方向 | ACCEPTED | POC-01 | 阶段 0 | 2026-12-19 | poc/reports/poc01-domain-core.md@d1d5825 | - |
| MLT-ADR-002 | 核心领域模型与资产身份 | ACCEPTED | POC-01 | 阶段 0 | 2026-12-19 | poc/reports/poc01-domain-core.md@d1d5825 | - |
| MLT-ADR-003 | Schema 表达与运行时（类型系统统一子项 DEFERRED） | ACCEPTED* | POC-02 | 阶段 0 | 2026-12-19 | poc/reports/poc02-model-schema.md@d1d5825 | - |
| MLT-ADR-004 | 模型仓库与版本存储（含 SQLite 驱动选型） | ACCEPTED | POC-03 | 阶段 0 | 2026-12-19 | poc/reports/poc03-repository-traceability.md@d1d5825 | - |
| MLT-ADR-005 | Capability 与应用服务边界 | ACCEPTED | POC-01 | 阶段 0 | 2026-12-19 | poc/reports/poc01-domain-core.md@d1d5825 | - |
| MLT-ADR-006 | Agent 与 MCP 接入架构 | PROPOSED | POC-05 | - | - | poc/reports/poc05-agent-mcp-spike.md@d1d5825（仅 §11.2 十项中 4 项） | - |
| MLT-ADR-007 | Prototype Package 与 Registry | PROPOSED | POC-04 | - | - | poc/reports/poc04-generation-spike.md@d1d5825（仅旁证，主题未覆盖） | - |
| MLT-ADR-008 | Prototype Mapping 与 Generation Engine | DEFERRED | POC-04 | - | - | poc/reports/poc04-generation-spike.md@d1d5825 | - |
| MLT-ADR-009 | Workspace 与增量同步（真实 B07 集成未验收） | ACCEPTED* | POC-06／P5 | 阶段 5 | 阶段 5 | modlattice/docs/implementation/P5-evidence.md；历史 PoC DEFERRED | - |
| MLT-ADR-010 | Traceability 与 Evidence | ACCEPTED* | POC-03 | 阶段 0 | 2026-12-19 | poc/reports/poc03-repository-traceability.md@d1d5825 | - |
| MLT-ADR-011 | 身份、安全与执行隔离 | PROPOSED | POC-06 | - | - | poc/reports/poc06-workspace-exec-spike.md@d1d5825（边界机制已证；ARCH-012 §11.3 八项中 4 项零证据） | - |
| MLT-ADR-012 | Local 与 Server 部署结构 | PROPOSED | （阶段 7） | - | - | - | - |
| MLT-ADR-013 | 三契约统一方向（真实业务接线未完成） | ACCEPTED* | POC-05／B01 | 阶段 7／B02 | B02 | modlattice/docs/implementation/B02-evidence.md；历史 PoC DEFERRED | - |
| MLT-ADR-014 | 本地与服务端存储技术（SQLite/PostgreSQL） | ACCEPTED* | POC-03 | 阶段 0 | 2026-12-19 | poc/reports/poc03-repository-traceability.md@d1d5825 | - |
| MLT-ADR-015 | Linux＋bubblewrap Worker（实测 BLOCKED） | DEFERRED | POC-06／B02／B09 | B02 | B02 | modlattice/docs/implementation/B02-evidence.md；历史 PoC PROPOSED | - |
| MLT-ADR-016 | 执行模型：核心链全同步 trait 与 async 引入边界 | ACCEPTED | POC-01/03/06 | 阶段 1 F6 | 2026-12-19 | modlattice/docs/implementation/F6-evidence.md@ec85794（deps-check 无 async 运行时 + 无 runtime 脚手架下 6 线程真并发调用同步端口） | - |
| MLT-ADR-017 | 规范化序列化与内容摘要口径（难逆） | ACCEPTED | POC-01/02 | 阶段 1 F2 | 2026-12-19 | modlattice/docs/implementation/F2-evidence.md@3c4dcd7（属性测试 300×3 轮 + 4 条金标绝对锁定） | - |
| MLT-ADR-018 | Schema/Model 运行时执行组件归属与类型系统 interim 口径 | ACCEPTED | POC-02 | 阶段 1 F4 | 2026-12-19 | modlattice/docs/implementation/F4-evidence.md@60c4faf（归属双向门禁 + 十类封闭 + 未覆盖词表被拒） | - |
| MLT-ADR-019 | Template Engine：minijinja 适配器 | ACCEPTED | POC-04／P4 | 阶段 4 | 阶段 4 | modlattice/docs/implementation/P4-evidence.md | - |
| MLT-ADR-020 | 历史内存 Generation Journal | SUPERSEDED | P4／B02 | B02 | B02 | modlattice/docs/implementation/B02-evidence.md | ADR-009 |
| MLT-ADR-021 | rmcp 3.16.0 精确冻结与 transport feature 编译 | ACCEPTED | B02 | B02 | B02 | modlattice/docs/implementation/B02-evidence.md | - |
| MLT-ADR-022 | Embedded stdio＋Remote MCP P0 | DEFERRED | B02／B08 | B02 | B02 | modlattice/docs/implementation/B02-evidence.md（业务接线未完成） | - |
| MLT-ADR-023 | model.revision.create 独立（CAP-MOD-13）与实例／类型发现拆分（三协议接线待 B08） | ACCEPTED | B05 | B05 | B05 | modlattice/docs/implementation/B05-evidence.md | - |
| MLT-ADR-024 | 类型系统完整语义统一（生成前置与 Ownership 执行落地待 B06） | ACCEPTED | B05 | B05 | B05 | modlattice/docs/implementation/B05-evidence.md | - |
| MLT-ADR-025 | FV 与平台权威口径对齐（状态/结果/错误/编号命名空间） | PROPOSED | 无 | - | - | docs/fv/registries/state-registry.yaml；docs/fv/registries/interface-registry.yaml | - |
| MLT-ADR-026 | FV 工程落点（双叶子 crate）与存储 SQLite-only 收敛 | PROPOSED | 无 | - | - | docs/plans/Modlattice 形式化验证分阶段执行计划.md | - |
| MLT-ADR-027 | FV 实现语言与技术选型冻结（Rust 全同步栈复用；关闭 FV-IMPL-ADR-008 语言维度） | ACCEPTED | 无 | FV 轨道 | 2026-12-22 | modlattice/docs/implementation/FVP3-evidence.md@e8d2bed | - |
| MLT-ADR-028 | FV 引擎适配落点与进程端口倒置（叶子 crate + 依赖倒置 + Z3 安全边界，FV-P4 FVP4-04/05/06 建档） | ACCEPTED | POC-07 | FV 轨道 | 2026-12-22 | modlattice/docs/implementation/FVP4-evidence.md@a3d3b26 | - |
| MLT-ADR-029 | MODEL 轨道与平台/FV 权威口径对齐（V 级命名 / PoC 编号空间 / 状态词表 / L3 准入 / FSIR↔FV） | ACCEPTED | 无 | 项目负责人 | 2026-12-22 | modlattice/docs/implementation/MDP0-evidence.md | - |
| MLT-ADR-030 | MODEL 轨道工程落点与 crate 归并原则（复用/扩展/新建三态判据） | ACCEPTED | 无 | 项目负责人 | 2026-12-22 | modlattice/docs/implementation/MDP0-evidence.md | - |
| MLT-ADR-031 | 验收外部 job 记录路径补齐与分级闭合原则 | PROPOSED | 无 | - | - | docs/plans/Modlattice 分阶段实现计划.md §五 B12 | - |

## 历史编号映射与现行范围
- 根 ADR-019（Template Engine）和 ADR-020（Generation Journal）保持编号；实施目录原 ADR-019（rmcp）重编号 ADR-021，原 ADR-020（stdio）重编号 ADR-022。
- ADR-023／024 在全局查重后预留给 B05，不自动换号；B05 已携实现与测试证据推进至
  ACCEPTED，但各自的 ACCEPTED 范围受限：ADR-023 只覆盖能力映射与发现语义拆分（三协议
  投影接线属 B08）；ADR-024 只覆盖类型全集语义与兼容性口径（生成前置执行与 Ownership
  三类落地属 B06，因此**不等于 RISK-LEDGER R-4 已关闭**）。
- ADR-009／013 的 ACCEPTED 限于机制／契约方向，不代表完整增量或三协议业务已验收；ADR-015 收回阶段 7 未测有效隔离的宽泛 ACCEPTED，当前 DEFERRED。
- POC-04～06 保持原 PROPOSED／DEFERRED 分级；推进只能新增独立 `Implementation Evidence`，不改历史 PoC 报告。

## 阶段 0 预期推进范围（历史）

- **可推进至 ACCEPTED**（有 PoC 代码+测试+报告+证据）：ADR-001、ADR-002、ADR-005（POC-01）；ADR-003（POC-02，其中「类型系统统一」子项保持 DEFERRED 待裁决，标记 `ACCEPTED*`）；ADR-004、ADR-010、ADR-014（POC-03，其中 ADR-010 的「追溯深度/证据治理」子项与 ADR-014 的 PostgreSQL 候选保持 DEFERRED，标记 `ACCEPTED*`）。
- **保持 PROPOSED / DEFERRED**（预研，无完整 PoC 证据）：ADR-007（PROPOSED，POC-04 未覆盖 Package/Registry）、ADR-008（DEFERRED，机制已证、选型未裁决）；ADR-006（PROPOSED，POC-05 仅覆盖 §11.2 的 Tools/Schema 方向/统一入口/错误映射 4 项，身份权限、高风险审批、执行记录零证据）、ADR-013（DEFERRED，REST/CLI 侧无代码证据）；ADR-009（DEFERRED，§12.2 十二项中 5/6/7/9/12 五项零证据）、ADR-011（PROPOSED，ARCH-012 §11.3 八项中命令白名单/环境变量过滤/网络限制/降权四项零证据，且内存隔离存在硬缺口 R-11）、ADR-015（PROPOSED，§5.5 六方向仅本地子进程与 macOS 沙箱有实测，容器/远程 Worker/受限网络零实测）**三均严禁 ACCEPTED**；ADR-012（阶段 7）。
- **阶段 1 新增（编号扩容 016~018）**：ADR-016/017/018 均初值 PROPOSED，由阶段 1 子阶段证据推进（016 → F1/F6，017 → F2，018 → F1/F4）；推进至 ACCEPTED 时必须按 `template.md` 的 Validation Evidence 填入 `modlattice/` 侧可重复命令输出与 commit，并将本台账与「逐条 ADR 记录文件」表同步。
- **阶段 1 已推进**：**ADR-017 → ACCEPTED**（F2，`3c4dcd7` / `EXEC-3c4dcd7-11552-062544`，134 passed / 0 failed）。推进时新增了一条 ADR 初稿未预见、由 F2 实现补齐的派生结论（**NFC 归一后键重名必须拒绝**，否则一个摘要对应多个输入）与一处口径细化（`Timestamp` 由「约束输出精度」改为「**构造即截断**」），均已回写 ADR-017 正文。**ADR-018 → ACCEPTED**（F4，`60c4faf` / `EXEC-60c4faf-44702-103607`，539 passed / 0 failed）。推进时新增六条由 F4 实施后才能固定的口径（ADR-018 §Decision 6~11）：执行模块实际为 8 个而非 6 个、可扩展点实现名是 `PrimitiveType` + `TypeRef::Named` + `TypeRegistry` 而非初稿写的 `TypeKind`（`TypeDefinition::extension` 不存在）、**兼容性词表描述「哪个方向仍成立」**（「可选转必填」= `FORWARD` 而非 BREAKING）、**三生命周期词表并非字符串全互斥**（Schema 五态 ⊂ Model 六态，`FAILED` 三类型共用）、阶段 1 不引入流式校验、契约投影不含 `status`。**ADR-016 → ACCEPTED**（F6，`ec85794` / `EXEC-ec85794-07783-134958`，755 passed / 0 failed）。该决策进入实施后未出现需要改写选型的情形（同步端口全程撑住了 8 个 crate 的装配与 6 线程真并发用例），但新增两条实施后才可固定的口径：一是同步端口下的超时/取消只能做「未开始可取消 + Handler 自报上抛」（无法抢占已启动的调用），已写进 ADR-016 Validation Evidence 并保留 §18 第二项为 P1；二是契约校验也走同步 trait——`ContractValidator::validate` 为同步 `fn`，使 F6 能把 `modlattice-schema` 的引擎接进能力层而不需 async（ADR-018 预留接入点，见 R-13 影响面扩大）。
- **严禁**：将未验证的候选方案写为 ACCEPTED（ARCH-015 §4.2 / ARCH-000 §7 约束 8）。

## 逐条 ADR 记录文件

| ADR | 记录文件 | 状态 |
|---|---|---|
| MLT-ADR-001 | `MLT-ADR-001-modular-monolith.md` | 已建，ACCEPTED |
| MLT-ADR-002 | `MLT-ADR-002-domain-identity-error-event.md` | 已建，ACCEPTED |
| MLT-ADR-003 | `MLT-ADR-003-schema-runtime.md` | 已建，ACCEPTED（类型系统统一子项 DEFERRED） |
| MLT-ADR-004 | `MLT-ADR-004-repository-storage.md` | 已建，ACCEPTED |
| MLT-ADR-005 | `MLT-ADR-005-capability-boundary.md` | 已建，ACCEPTED |
| MLT-ADR-010 | `MLT-ADR-010-traceability-evidence.md` | 已建，ACCEPTED（追溯深度与证据治理子项 DEFERRED） |
| MLT-ADR-014 | `MLT-ADR-014-storage-tech.md` | 已建，ACCEPTED（服务端存储子项 DEFERRED） |
| MLT-ADR-007 | `MLT-ADR-007-prototype-package-registry.md` | 已建，PROPOSED（POC-04 未覆盖该主题，仅登记待验证清单） |
| MLT-ADR-008 | `MLT-ADR-008-prototype-mapping-generation.md` | 已建，DEFERRED（机制可行性已证，引擎与 Mapping 契约未裁决） |
| MLT-ADR-006 | `MLT-ADR-006-agent-mcp-access.md` | 已建，PROPOSED（SDK 不入选型；已记三条机制结论 + 未验 6 项清单） |
| MLT-ADR-013 | `MLT-ADR-013-rest-cli-mcp-contract.md` | ACCEPTED（契约方向；业务接线仍未验收） |
| MLT-ADR-009 | `MLT-ADR-009-workspace-incremental-sync.md` | ACCEPTED（阶段 5 机制；B07 完整集成未验收） |
| MLT-ADR-011 | `MLT-ADR-011-identity-security-isolation.md` | 已建，PROPOSED（路径守卫与超时取消已证；rlimit 内存维度实测被内核拒收 → R-11） |
| MLT-ADR-015 | `MLT-ADR-015-execution-isolation-worker.md` | DEFERRED（Linux／bwrap／Worker 实测未完成） |
| MLT-ADR-016 | `MLT-ADR-016-execution-model-sync.md` | 已建，**ACCEPTED**（F6 证据复验；核心链全同步 + `Send + Sync` 边界已获声明侧与源码侧双门禁，并在无 runtime 脚手架下跑通 6 线程真并发；IMPL-07 §18 第二项「并发调度与取消」仍为 P1。半可逆） |
| MLT-ADR-017 | `MLT-ADR-017-canonical-serialization-digest.md` | 已建，**ACCEPTED**（F2 证据复验；键序/数值/Unicode/空值/时间五项口径 + Kernel 新增依赖审查均已实测；难逆） |
| MLT-ADR-018 | `MLT-ADR-018-schema-runtime-placement.md` | 已建，**ACCEPTED**（F4 证据复验；执行组件归 schema、runtime 仅装配均已获得双向门禁；类型系统 interim 十类 + 未覆盖清单已断言。半可逆） |
| MLT-ADR-019 | `MLT-ADR-019-template-engine-selection.md` | ACCEPTED（引擎适配范围） |
| MLT-ADR-020 | `MLT-ADR-020-generation-journal-storage.md` | SUPERSEDED（内存承载被 ADR-009 JSONL 方向替代） |
| MLT-ADR-021 | `modlattice/docs/adr/MLT-ADR-021-rmcp-version-freeze.md` | ACCEPTED（版本及 feature 编译） |
| MLT-ADR-022 | `modlattice/docs/adr/MLT-ADR-022-stdio-p0-transport.md` | DEFERRED（Embedded／Remote 真接线未完成） |
| MLT-ADR-023 | `MLT-ADR-023-model-revision-discovery.md` | 已建，**ACCEPTED**（B05：`model.revision.create`→新增 CAP-MOD-13、`model.discover`→CAP-MOD-03 仅实例搜索、类型发现拆为 `schema.types.discover`→CAP-SCH-05；矩阵 §5.1／§6.1 显式映射运行时 ID 与契约版本。已登记 Definition 的 `provenance` 没有原地改写。REST／CLI／MCP 接线待 B08。半可逆） |
| MLT-ADR-024 | `MLT-ADR-024-type-semantics-unification.md` | 已建，**ACCEPTED**（B05：十类 `PrimitiveType` 保留，`TypeRef` 13 变体的判定由 `TypeResolver` 唯一承担；运行时粗筛迁回 schema，`model.validate.semantic` 以 1.1.0 表达收紧；`projection.rs` 承 `TypeRef`→2020-12 投影与内部 `$ref` 闸门；旧线形态与 canonical 金标不变。生成前置与 Ownership 执行属 B06，不等于 R-4 关闭。难逆） |
| MLT-ADR-025 | `MLT-ADR-025-fv-authority-alignment.md` | 已建，PROPOSED（FV-P0 docs-only：C1/C2 状态机分层、C3 错误码改名、C8 命名空间、C12 引擎时序、C13 增量主文档、C14 §17 对齐、§9.4 编号归并的权威口径裁决；机器校验待 FV-P2/P3） |
| MLT-ADR-026 | `MLT-ADR-026-fv-engineering-placement.md` | 已建，PROPOSED（FV-P0 docs-only：C4 逻辑清单+双叶子 crate、C5 SQLite-only 收敛；覆盖 FV-IMPL-ADR-001 物理分离读法；crate 骨架待 FV-P2） |
| MLT-ADR-027 | `MLT-ADR-027-fv-implementation-language.md` | 已建，ACCEPTED（FV-P3 FVP3-11：准入审计 PASSED_WITH_CONDITIONS 后冻结 FV 实现语言=Rust 全同步栈；jsonschema/serde_yaml 提为 formal 生产依赖并更正计划 §5:151 措辞；摘要唯一复用 kernel::ContentDigest；SQLite-only 沿用；criterion 同步 baseline 不入自动门禁；关闭 FV-IMPL-ADR-008/CORE-REVIEW-ADR-008 语言维度。半可逆） |
| MLT-ADR-028 | `MLT-ADR-028-fv-engine-adapter-placement.md` | 已建，ACCEPTED（FV-P4 FVP4-04/05/06：formal-engine = FV 分组叶子（仅 kernel+formal+serde）零 FFI/零异步；双端口依赖倒置——高层 VerificationEngineAdapter + 低层 EngineProcess，runtime WorkerEngineProcess 实现并反向注入复用 run_approved_capturing；Z3 走独立 CommandPolicy 绝不进 default_for；classify 委托 formal::result_semantics（SAT 永不产 PROVED）；缺引擎 UnavailableEngine 诚实 NOT_EXECUTED 保留义务行；三入口同源注册唯一 model.verify.formal。半可逆） |
| MLT-ADR-029 | `MLT-ADR-029-model-terminology-alignment.md` | 已建，ACCEPTED（MODEL-P0 MDP0-03 docs-only：MC-01 验证层次改 `MDL-L0~L4`、MC-02 探针前缀改 `MPOC-nn`、MC-03 状态映射既有三套不新增 namespace、MC-04 L3 挂 G3 登记独立演进项，另固定 FSIR↔FV 零第二套内核原则与 D7/D8 本次否。2026-12-22 决策负责人登记后转 ACCEPTED。半可逆） |
| MLT-ADR-030 | `MLT-ADR-030-model-engineering-placement.md` | 已建，ACCEPTED（MODEL-P0 MDP0-04 docs-only：MC-07 四套 crate 规划归并为复用/扩展/新建三态判据（以现仓 23 crate 为准）、D4 语言契约优先作 `modlattice-model` 新增 `language` 模块、MC-08 依赖方向以代码门禁为准、MC-06/D3 超出部分显式 `UNSUPPORTED`；本阶段零 crate 且不构成建 crate 授权（受 G2）。2026-12-22 决策负责人登记后转 ACCEPTED。可逆） |
| MLT-ADR-031 | `MLT-ADR-031-acceptance-external-job-closure.md` | 已建，PROPOSED（主计划轨道 B12 验收门禁治理：为 `tauri-native-window`／`remote-ci` 补 fail-closed 环境门控记录入口 + 修 `p0-environment` 的 pipefail 中断缺陷；不改判定语义、不降级、不伪造，本机总验收仍 BLOCKED。真跑 PASSED 仍待 remote/CI、图形窗口 smoke、Linux runner、Node 22 环境。可逆） |

> 未被任何 PoC 触达且无任何可记证据的编号（012）仍为 ARCH-015 §4.4 预留目录，**阶段 0 不预建空壳记录**；对应预研 spike 完成后按 `template.md` 建档并保持 PROPOSED/DEFERRED。已建档的 006/007/008/009/011/013/015 均携带实质内容（实测候选对比 + 待验证问题清单），非空壳。
>
> 编号 016~018 为阶段 1 经变更治理新增（已回写 ARCH-015 §4.4），同样携带实测候选对比与未覆盖清单；**未拿到 `modlattice/` 侧可重复证据前不得当作已批准决策**。截至 F6：016（F6）、017（F2）、018（F4）均已凭证据推进 ACCEPTED，阶段 1 新增三项无遗留 PROPOSED。注意 ADR-018 的 ACCEPTED 只覆盖「组件归属 + 类型系统 interim 边界」，**不等于 RISK-LEDGER R-4 已关闭**（正式统一裁决仍属阶段 2）；ADR-016 的 ACCEPTED 只覆盖「执行模型形态」，**不等于 IMPL-07 §18 的并发调度与取消已验证**（协作式取消仍为 P1）。
>
> `ACCEPTED*` = 主体 ACCEPTED，但存在显式标注的 DEFERRED 子项（未越权裁决）。
