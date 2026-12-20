# ADR-006：MCP 协议适配层实施补充

| 字段 | 值 |
|---|---|
| 登记角色 | IMPLEMENTATION_SUPPLEMENT |
| 所属 ADR | MLT-ADR-006 |

本文件是历史阶段 3 实施补充，不是第二份 ADR-006 主记录。唯一编号和现行状态由根 `docs/adr/index.md` 与根 ADR-006 管理。B02 核查确认下文“已验收”的范围不能证明真实 stdio／Remote 交付；现行版本登记见 ADR-021，Embedded／Remote 均为 P0，见 ADR-022。以下保留原历史判断，不作为本轮新证据。

- **历史状态**：ACCEPTED
- **日期**：2024-12-20（阶段 3 验收后推进）
- **决策者**：架构评审

## 背景

外部 Agent 需要通过标准化协议访问 Modlattice 领域能力。Model Context Protocol (MCP) 是 Anthropic 提出的开放协议，定义了 Agent 与工具/资源之间的交互标准（ARCH-007）。

## 决策

1. **新增 `modlattice-mcp` crate** 作为唯一 MCP 协议适配层；
2. **MCP Gateway 七步组件链**：Protocol Handler → Identity → Resolve → Auth → Validate → Execute → Map；
3. **Tool Registry Adapter**：Capability → MCP Tool 映射，Tool name = capability_id；
4. **sync→async 桥接**：仅在协议边界使用 async（ADR-016 例外），核心链全同步；
5. **rmcp 3.16.0** 作为 MCP SDK（版本冻结，历史实施 ADR-019 现编号 ADR-021）；
6. **stdio 为 P0 传输**（历史实施 ADR-020 现编号 ADR-022）。

## 依据

- rmcp 是 Rust 生态中功能最完整的 MCP SDK，POC-05 已验证可编译可往返；
- 边缘层隔离确保 SDK 类型不泄漏到核心 crate（架构测试禁令 7）；
- 七步链每步可独立测试、替换和审计。

## 后果

### 正面

- 外部 Agent 可通过标准 MCP 客户端发现和调用领域能力；
- 协议适配与领域逻辑解耦，SDK 升级不影响核心链；
- 身份上下文、执行记录、结构化错误在每次调用中自动携带。

### 负面

- rmcp 版本冻结意味着不能自动获取上游修复（缓解：边缘层隔离 + 版本锁定）；
- sync→async 桥接引入额外线程开销（P0 单用户场景可忽略，调优属 CONS-012）。

### 中性

- stdio 传输限制了远程部署场景（Streamable-HTTP 留 P1）。

## 验收证据

- `modlattice-mcp` crate 72 项单元测试全部通过；
- TaskFlow 7 步 MCP 端到端链路验证通过（`mcp_golden_project.rs`）；
- ARCH-007 §14 的 12 项验收标准全部可判定。

## 关联

- ADR-016（执行模型分层）、ADR-021（原实施 ADR-019：rmcp 版本冻结）、ADR-022（原实施 ADR-020：stdio P0 传输）
- ARCH-007 §3~§14
