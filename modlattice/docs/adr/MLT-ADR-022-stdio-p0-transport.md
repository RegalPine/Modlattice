# MLT-ADR-022：Embedded stdio 与 Remote MCP P0 传输

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-022 |
| Title | Embedded stdio 与 Remote Streamable HTTP |
| Status | DEFERRED |
| 关联实施批次 | B02、B08 |
| 历史编号 | 实施目录 ADR-020；根 ADR-020 是 Generation Journal，不被替代 |

## Context
实施目录原 ADR-020 与根目录 Journal 决策重号，现登记为 ADR-022。完整 P0 同时交付 Embedded stdio 与 Remote MCP，历史“远程留 P1”范围不适用于本轮。当前 stdio 临时拒绝尚未退出；Remote 未完成可信业务接线，故不宣称 ACCEPTED。

## Decision Drivers
统一能力、可信身份与资源授权、协议生命周期、stdout 纯 JSON-RPC、同步核心的有界桥接。

## Considered Options
- Embedded stdio＋Remote Streamable HTTP：用户确认的完整 P0，采用。
- 只做 stdio：不符合 Server／远端 Agent 交付范围，拒绝。
- 手写 HTTP JSON-RPC：与 rmcp 重复，拒绝。

## Decision
Embedded stdio 服务提供 initialize、tools、resources、prompts、call，诊断仅 stderr，EOF／取消／shutdown 有生命周期收尾。Remote 使用 ADR-021 锁定 rmcp 的 Streamable HTTP，复用同一可信身份、授权、幂等与有界调度入口；要求 Origin 校验、会话绑定主体、TLS 或可信 TLS 终止，换 Token 不能复用其他主体会话。实现未完成前状态 DEFERRED，不以 get_info 或 feature 编译成功替代运行。

## Rationale
B02 已验证 SDK 的 transport feature 可编译；业务往返、认证、会话和关闭仍待 B08。历史 POC-05 的局部映射证据不扩展为完整传输证据。

## Consequences
两个传输共享 application，MCP 类型不进入核心；错误与业务验证结果保持正交。**可逆性**：半可逆，线上契约需要版本化兼容。

## Risks
会话身份混用、无限 spawn_blocking、掉线释放活动任务许可、stdout 日志污染均须负例。当前未完成时保持明确失败。

## Validation Evidence
`modlattice/docs/implementation/B02-evidence.md` 记录 feature 编译及 B08 未验证项；最终需真实 stdio 子进程与 Remote 客户端完成同一能力、回读同一事实。

## Related Documents
ADR-006、ADR-013、ADR-016、ADR-021；ARCH-007、ARCH-014。

## Supersedes / Superseded By
修复实施目录 ADR-020 的编号；本轮替代其“Remote 留 P1”范围，不替代根 ADR-020。

## 历史记录（重编号前原文）
原 H1：ADR-020：stdio 为 P0 传输层。
- **状态**：ACCEPTED
- **日期**：2024-12-20
- **决策者**：架构评审

### 背景
MCP 协议支持多种传输层：stdio（标准输入/输出）、Streamable-HTTP（远程 HTTP+SSE）等。阶段 3 的 P0 场景是单用户本地开发，外部 Agent 与 Modlattice 运行在同一台机器上。

### 决策
**stdio 为 P0 传输层**：`modlattice-mcp` 的 `protocol/transport.rs` 模块优先实现 stdio 传输。Streamable-HTTP 和其他远程传输留 P1。

### 依据
- P0 场景为单用户本地：Agent 以子进程方式启动 Modlattice MCP Server，通过 stdin/stdout 通信；
- stdio 传输无需网络栈、TLS 证书、端口管理等基础设施，降低部署复杂度；
- rmcp SDK 对 stdio 传输有内建支持，实现成本低；
- 远程传输涉及认证、多租户、并发等复杂问题，属阶段 4+ 范围。

### 后果
- 零配置部署：Agent 直接 spawn 子进程即可使用 MCP 能力；
- 无网络攻击面：不暴露端口，安全模型简化；
- 与 ADR-016 同步模型一致——stdio I/O 天然串行。
- 不支持远程 Agent 连接（需升级到 Streamable-HTTP）；
- 不支持多 Agent 并发（stdio 是 1:1 连接）。

### 升级条件
当以下任一条件满足时，启动 Streamable-HTTP 传输实现：
1. 需要支持远程 Agent 连接；
2. 需要支持多 Agent 并发访问；
3. 需要集成到已有 HTTP 基础设施。

### 关联
ADR-006（MCP 集成）、ADR-016（执行模型分层）；ARCH-007 §11.1（传输适配）。
