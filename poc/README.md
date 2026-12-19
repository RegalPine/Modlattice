# Modlattice 阶段 0 PoC Workspace

阶段 0「工程准备与技术 PoC」（分阶段实现计划 §3 / ARCH-015 §6~§12）的独立验证 workspace。

## 定位与隔离政策

- 本 workspace 与阶段 1 的正式工程 `modlattice/`（MLT-IMPL-01 §5）**物理隔离**：独立 `Cargo.lock`，独立成员集。
- PoC 代码是一次性验证脚手架，**视为可弃**，不进入产品依赖链。
- **PoC 选型在对应 ADR（`../docs/adr/`）标记 ACCEPTED 之前，不晋升到 `modlattice/`。** 这是唯一晋升门禁（ARCH-015 §2.4 / §4.2）。
- 未验证方案不得写成既成事实（ARCH-000 §7 约束 8）。

## 运行方式

```bash
cd poc
cargo test --workspace          # 全部单元/集成/契约测试
cargo bench -p poc01-domain-core # criterion 基准（POC-01~03）
bash scripts/memprobe.sh 200000 # POC-02 大文档流式 vs 全量内存峰值
./scripts/check.sh              # 本地轻量门禁：fmt --check + clippy + test + 交叉引用校验
```

## 工具链（本身为 PoC 结论，见 RISK-LEDGER R-7）

- 实测：`rustc 1.99.1` / `cargo 1.99.1`（2026-10 稳定）。
- `resolver = "3"`、`edition = "2024"`（镜像 MLT-IMPL-02 约定）。
- 最终 Edition/MSRV 结论在 `reports/poc01-domain-core.md` 记录，并纳入 ADR-001。

## 目录

- `POC-RESULTS.md` — 各组结论状态唯一视图（候选/待验证/已结论）。
- `reports/` — 各组验证报告（`_template.md` 含 ARCH-015 §14.1 七要素）。
- `scripts/` — `check.sh`（本地门禁）、`xref-check.py`（台账/证据四向一致性校验）、`memprobe.sh`（POC-02 内存峰值对比）、`coldbuild.sh` / `mcpbuild.sh` / `spikebuild.sh`（依赖重量与冷编译实测）。
- `poc01-*` ~ `poc06-*` — 六组 PoC 代码 crate（11 个）。

## 分组 → crate → ADR

| PoC | crate | ADR |
|---|---|---|
| POC-01 Domain Core | `poc01-domain-core` / `poc01-tracing-probe` | ADR-001/002/005 |
| POC-02 Model & Schema Runtime | `poc02-model-schema` | ADR-003 |
| POC-03 Repository & Traceability | `poc03-repo-port` + `poc03-repo-rusqlite` + `poc03-repo-sqlx` + `poc03-repo-diesel` + `poc03-repo-testkit` | ADR-004/010/014 |
| POC-04 Generation 预研 | `poc04-generation-spike` | ADR-007/008 |
| POC-05 Agent & MCP 预研 | `poc05-agent-mcp-spike` | ADR-006/013 |
| POC-06 Workspace & Execution 预研 | `poc06-workspace-exec-spike` | ADR-009/011/015 |
