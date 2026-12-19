# ADR 决策台账（index）

> 依据 `MLT-ARCH-015` §4.4（编号目录）与 §4.5（决策与证据台账）建立。**初值一律 PROPOSED**（§4.5：没有关联证据的项目保留为 PROPOSED）。批准时补录负责人、日期、实际证据位置、结论与受影响文档；未执行的 PoC 保持待验证。
>
> 证据位置中的 `报告路径@<sha>` 记法：`@` 后为该证据入库的 commit 短哈希（IMPL-01 §8.3 「测试证据关联 commit_id」要求）。阶段 0 全部证据入库于 `d1d5825`。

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
| MLT-ADR-009 | Workspace 与增量同步 | DEFERRED | POC-06 | - | - | poc/reports/poc06-workspace-exec-spike.md@d1d5825（仅 §12.2 十二项中 4 项；File Scanner/Diff/Sync Plan 零证据） | - |
| MLT-ADR-010 | Traceability 与 Evidence | ACCEPTED* | POC-03 | 阶段 0 | 2026-12-19 | poc/reports/poc03-repository-traceability.md@d1d5825 | - |
| MLT-ADR-011 | 身份、安全与执行隔离 | PROPOSED | POC-06 | - | - | poc/reports/poc06-workspace-exec-spike.md@d1d5825（边界机制已证；ARCH-012 §11.3 八项中 4 项零证据） | - |
| MLT-ADR-012 | Local 与 Server 部署结构 | PROPOSED | （阶段 7） | - | - | - | - |
| MLT-ADR-013 | REST、CLI 与 MCP 契约 | DEFERRED | POC-05 | - | - | poc/reports/poc05-agent-mcp-spike.md@d1d5825（仅错误/Schema 映射起点） | - |
| MLT-ADR-014 | 本地与服务端存储技术（SQLite/PostgreSQL） | ACCEPTED* | POC-03 | 阶段 0 | 2026-12-19 | poc/reports/poc03-repository-traceability.md@d1d5825 | - |
| MLT-ADR-015 | 执行隔离与 Worker 技术 | PROPOSED | POC-06 | - | - | poc/reports/poc06-workspace-exec-spike.md@d1d5825（六候选方向仅 1 项有实测） | - |

## 阶段 0 预期推进范围

- **可推进至 ACCEPTED**（有 PoC 代码+测试+报告+证据）：ADR-001、ADR-002、ADR-005（POC-01）；ADR-003（POC-02，其中「类型系统统一」子项保持 DEFERRED 待裁决，标记 `ACCEPTED*`）；ADR-004、ADR-010、ADR-014（POC-03，其中 ADR-010 的「追溯深度/证据治理」子项与 ADR-014 的 PostgreSQL 候选保持 DEFERRED，标记 `ACCEPTED*`）。
- **保持 PROPOSED / DEFERRED**（预研，无完整 PoC 证据）：ADR-007（PROPOSED，POC-04 未覆盖 Package/Registry）、ADR-008（DEFERRED，机制已证、选型未裁决）；ADR-006（PROPOSED，POC-05 仅覆盖 §11.2 的 Tools/Schema 方向/统一入口/错误映射 4 项，身份权限、高风险审批、执行记录零证据）、ADR-013（DEFERRED，REST/CLI 侧无代码证据）；ADR-009（DEFERRED，§12.2 十二项中 5/6/7/9/12 五项零证据）、ADR-011（PROPOSED，ARCH-012 §11.3 八项中命令白名单/环境变量过滤/网络限制/降权四项零证据，且内存隔离存在硬缺口 R-11）、ADR-015（PROPOSED，§5.5 六方向仅本地子进程与 macOS 沙箱有实测，容器/远程 Worker/受限网络零实测）**三均严禁 ACCEPTED**；ADR-012（阶段 7）。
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
| MLT-ADR-013 | `MLT-ADR-013-rest-cli-mcp-contract.md` | 已建，DEFERRED（REST/CLI 零证据，仅登记错误/Schema 映射起点） |
| MLT-ADR-009 | `MLT-ADR-009-workspace-incremental-sync.md` | 已建，DEFERRED（Ownership/Journal 机制已证；Scanner/Diff/Sync Plan/Provider/租户隔离未验） |
| MLT-ADR-011 | `MLT-ADR-011-identity-security-isolation.md` | 已建，PROPOSED（路径守卫与超时取消已证；rlimit 内存维度实测被内核拒收 → R-11） |
| MLT-ADR-015 | `MLT-ADR-015-execution-isolation-worker.md` | 已建，PROPOSED（六候选方向仅 1 项有实测；难逆决策，证据强度不足） |

> 未被任何 PoC 触达且无任何可记证据的编号（012）仍为 ARCH-015 §4.4 预留目录，**阶段 0 不预建空壳记录**；对应预研 spike 完成后按 `template.md` 建档并保持 PROPOSED/DEFERRED。已建档的 006/007/008/009/011/013/015 均携带实质内容（实测候选对比 + 待验证问题清单），非空壳。
>
> `ACCEPTED*` = 主体 ACCEPTED，但存在显式标注的 DEFERRED 子项（未越权裁决）。
