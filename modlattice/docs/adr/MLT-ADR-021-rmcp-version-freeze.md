# MLT-ADR-021：rmcp 版本冻结

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-021 |
| Title | rmcp 版本冻结 |
| Status | ACCEPTED |
| 关联实施批次 | B02、B08 |
| 历史编号 | 实施目录 ADR-019；根目录 ADR-019 是 Template Engine，不被替代 |

## Context
实施目录的 ADR-019 与根目录模板引擎记录重号。本记录按根 `docs/adr/index.md` 重新登记为 ADR-021，历史编号只供回读，不作为另一主记录。原文的 `=3.16.0` 声明在 B02 前未实际落实；B02 已将 workspace 声明与 Cargo.lock 统一。

## Decision Drivers
SDK 类型限制在 MCP 边缘、可重复编译、升级必须有当前证据。Transport 编译能力不等于业务接线完成。

## Considered Options
- 精确冻结 3.16.0：保持当前锁定 SDK 与测试接口，采用。
- 允许任意 3.x：声明与历史冻结承诺不一致，拒绝。
- 为 Remote 手写 JSON-RPC：产生第二协议栈，拒绝。

## Decision
`rmcp = { version = "=3.16.0", default-features = false }`。在 MCP crate 显式启用 `transport-io`、`transport-streamable-http-server` 和 `transport-streamable-http-client-reqwest`，不向领域、应用、仓储或宿主暴露 rmcp 类型。升级须由安全修复或明确治理触发并重跑边缘与契约测试。

## Rationale
B02 使用现有 Rust 1.99.1 实际执行 `cargo check -p modlattice-mcp`，三个 transport feature 与现有 Gateway 可编译。ACCEPTED 仅覆盖精确版本和 feature 编译面，不覆盖尚未交付的 stdio／Remote 认证、会话、任务和恢复。

## Consequences
- Cargo.lock 固定完整依赖图；不能只在文字中声称版本冻结。
- 新的 HTTP 依赖只位于 MCP 边缘，核心 Port 仍同步。
- **可逆性**：半可逆。SDK 升级仅涉及协议边缘，但须验证兼容性。

## Risks
SDK 快速迭代；Remote runtime 仍须 B08 真客户端往返及安全负例。不能用本次 check 代替三协议业务验收。

## Validation Evidence
- `modlattice/docs/implementation/B02-evidence.md`：实际命令、版本、编译范围与未验证项。
- `modlattice/Cargo.toml`、`modlattice/Cargo.lock`、`modlattice/crates/modlattice-mcp/Cargo.toml`。

## Related Documents
根 ADR-006、ADR-016、ADR-022；ARCH-007、ARCH-014。

## Supersedes / Superseded By
只修复实施目录历史 ADR-019 的登记编号；不替代根 ADR-019 的模板引擎决策。

## 历史记录（重编号前原文）
原 H1：ADR-019：rmcp 版本冻结。
- **状态**：ACCEPTED
- **日期**：2024-12-20
- **决策者**：架构评审

### 背景
`rmcp` 是 Modlattice MCP 适配层（`modlattice-mcp`）依赖的 Rust MCP SDK。该 crate 尚处于快速迭代期（当前 3.16.0），API 可能在次版本间变动。POC-05 已验证 3.16.0 可编译可往返。

### 决策
将 `rmcp` 冻结在 **3.16.0**（`Cargo.toml` 中 `rmcp = { version = "=3.16.0", ... }`），直到满足以下任一条件才允许升级：
1. 上游发布 4.0 稳定版且提供迁移指南；
2. 安全漏洞修复需要更高版本；
3. 架构评审显式批准。

### 依据
- `modlattice-mcp` 是全 workspace 唯一允许 `use rmcp::` 的 crate（架构测试禁令 7）；
- 版本冻结将 API 不稳定风险限制在边缘层，不扩散到核心 9 crate；
- POC-05 的 4/10 项验证已基于 3.16.0 完成，升级需重新验证。

### 后果
- 编译可复现性：`Cargo.lock` 中的 rmcp 版本不会随 `cargo update` 变动；
- 测试稳定性：已验证的 72 项 MCP 测试不会因上游 API 变化而失败。
- 不能自动获取上游 bug 修复和新特性；
- 升级时需手动验证全部 MCP 测试 + 架构测试。

### 关联
ADR-006（MCP 集成）、ADR-016（执行模型分层）；R-P3-001（rmcp API 不稳定风险缓解）。
