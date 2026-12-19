# ADR-020：stdio 为 P0 传输层

- **状态**：ACCEPTED
- **日期**：2024-12-20
- **决策者**：架构评审

## 背景

MCP 协议支持多种传输层：stdio（标准输入/输出）、Streamable-HTTP（远程 HTTP+SSE）等。阶段 3 的 P0 场景是单用户本地开发，外部 Agent 与 Modlattice 运行在同一台机器上。

## 决策

**stdio 为 P0 传输层**：`modlattice-mcp` 的 `protocol/transport.rs` 模块优先实现 stdio 传输。Streamable-HTTP 和其他远程传输留 P1。

## 依据

- P0 场景为单用户本地：Agent 以子进程方式启动 Modlattice MCP Server，通过 stdin/stdout 通信；
- stdio 传输无需网络栈、TLS 证书、端口管理等基础设施，降低部署复杂度；
- rmcp SDK 对 stdio 传输有内建支持，实现成本低；
- 远程传输涉及认证、多租户、并发等复杂问题，属阶段 4+ 范围。

## 后果

### 正面

- 零配置部署：Agent 直接 spawn 子进程即可使用 MCP 能力；
- 无网络攻击面：不暴露端口，安全模型简化；
- 与 ADR-016 同步模型一致——stdio I/O 天然串行。

### 负面

- 不支持远程 Agent 连接（需升级到 Streamable-HTTP）；
- 不支持多 Agent 并发（stdio 是 1:1 连接）。

## 升级条件

当以下任一条件满足时，启动 Streamable-HTTP 传输实现：

1. 需要支持远程 Agent 连接；
2. 需要支持多 Agent 并发访问；
3. 需要集成到已有 HTTP 基础设施。

## 关联

- ADR-006（MCP 集成）、ADR-016（执行模型分层）
- ARCH-007 §11.1（传输适配）
