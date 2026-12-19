# MLT-ADR-008：Prototype Mapping 与 Generation Engine

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-008 |
| Title | Prototype Mapping 与 Generation Engine |
| Status | DEFERRED（预研 spike 已确认机制可行性，**引擎与 Mapping 契约未裁决**） |
| 决策负责人 | —（未批准，留阶段 4） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §10、MLT-ARCH-009、MLT-ARCH-008、MLT-IMPL-01 §4/§10.2 |
| 关联 POC | POC-04（预研 spike，非出口必须项） |

## Context

ARCH-015 §10 把「正式模型能否经 Prototype 与 Mapping 转化为可运行工程」列为最高风险 PoC，其 §10.2 列出 12 项验证内容，§10.4 提出核心问题：Modlattice 是否真正实现了模型驱动工程生成，而不是在模型外部再次调用 AI 直接编写项目代码。

阶段 0 按分级原则（IMPL-01 §10.2 / 计划 §C1）对 POC-04 只做**轻量预研**：证明模板引擎环节存在可用候选、Manifest 可解析、Dry Run 可零副作用，**不实现生成引擎**。因此本 ADR 只能记录已获得的机制证据与仍未裁决的选型，不得推进 ACCEPTED。

## Decision Drivers

生成结果可复现（同输入同产物字节）、模板库的迁移锁定面、依赖与构建成本、用户代码保护（R-006）、不越权裁决阶段 4 事项、不引入未验证既成事实（ARCH-000 §7 约束 8）。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| minijinja 2.24.0 | Jinja 系模板 | 依赖最薄（探针 crate 9 节点）、冷编译 7s/107MiB、无状态渲染最快（1000 项 ~540µs）、默认不做 HTML 转义 | 默认剔除模板末行换行（需显式 `keep_trailing_newline`）；生态较新 |
| handlebars 6.4.4 | Mustache 系模板 | 单例可复用、helper 生态成熟、无隐式文件源 | 依赖 36 节点/168MiB；默认 HTML 转义必须注册 `no_escape`；不支持 Jinja 过滤器语法 |
| tera 1.20.1 | Jinja 系模板 | 语法与 Jinja 对齐、生态成熟 | 依赖最重（58 节点/364MiB）、冷编译 16s、每渲染构造成本最高（~1112µs）；autoescape 仅在 `Tera::new(glob)` 生效，行为随构造路径变化 |
| 阶段 0 即定引擎 | 直接 ACCEPTED | 表面减少后续工作 | ❌ 无 Mapping/生成引擎证据，违反 §14.1 与 ARCH-015 §4.2，本 ADR 拒绝 |
| 不封装 trait，直接焊入某引擎 | — | 少一层抽象 | ❌ 违反 R-009，模板库将成为不可逆锁定面 |

## Decision

**本 ADR 不做引擎选型决策**，阶段 0 只固定以下三条已具备 spike 证据的机制性结论：

1. **确定性渲染是可实现要求**：模板上下文必须以**有序容器**（规范化键序）传入，且引擎实例不得携带跨渲染状态；三候选在该约束下均满足「同输入字节一致」。任何候选进入阶段 4 前必须先固化其**行尾保留**与**转义关闭**配置（POC-04 实测的三项非预期差异）。
2. **引擎必须经可替换抽象接入**：正式生成器不得直接依赖具体引擎类型，模板库的语法方言属于迁移锁定面，须在阶段 4 以模板规模证据重新评估。
3. **Dry Run 是生成器的强制前置形态**：生成计划必须能在完全不触碰目标 Workspace 的前提下产出（含内容摘要），且 `USER_OWNED` 产出在计划阶段即跳过、连模板都不求值。

**DEFERRED 子项（全部留阶段 4）**：模板引擎选型；Prototype Manifest 正式 schema 与版本兼容；Mapping Definition 与 Mapping Rule Runtime；Generation Planner 与增量策略（SAFE_UPDATE / SKIP / OVERWRITE）；Artifact Writer 与 Generation Journal；生成失败的记录与恢复；§10.4 核心问题（模型驱动 vs 外部 AI 直接写码）的正面回答。

## Rationale

POC-04 `poc/poc04-generation-spike` 15 项测试全绿（`bash poc/scripts/check.sh` 门禁通过，workspace 60 项）：确定性（三候选各 51 次重复渲染字节+SHA-256 一致）、通用语法子集下三候选输出互相相等、`UserOwned` 不求值不写盘、同语义不同键序模型产出同摘要产物、四类非法 Manifest 被拒且错误可定位。机制可行性成立但覆盖面仅为 §10.2 的 12 项中 2 项，任何选型结论都缺乏 Mapping 与端到端构建证据支撑，故只能 DEFERRED。

## Consequences

- 阶段 1 不引入任何模板引擎依赖；`poc/poc04-generation-spike` 作为可弃预研不晋升 `modlattice/`。
- 阶段 4 启动时须先补做：正式 Manifest schema、Mapping → Artifact 可解释性、Journal 承载（复用 POC-03 的 Outbox/Execution Record/Evidence Registry）、生成产物真实构建闭环，然后方可将本 ADR 推进 ACCEPTED。
- POC-04 的 `TemplateEngine` 抽象与 Manifest 形状是**试探性**的，阶段 4 允许推翻（含删除该 trait，见 R-009）。
- **可逆性**：**可逆**。本 ADR 未冻结任何依赖，PoC 代码物理隔离且可整体移除；Manifest 字段与 trait 形状尚未进入任何正式资产格式。

## Risks

- **R-003**（模型与工程映射不稳定）：仅「引擎层确定性」得到证据，Mapping 契约未定义 → 风险**未缓解**。
- **R-006**（增量生成覆盖用户代码）：Ownership 先行表达，但 Diff/SAFE_UPDATE 未实现 → 部分缓解方向已确立。
- **R-009**（技术抽象过早）：trait 层若无必要应删除，避免为未定选型养抽象。
- **R-010**（Golden Project 只停留在文档）：本组不产出可构建工程，端到端验证仍完全悬空。

## Validation Evidence

- 源代码：`poc/poc04-generation-spike/src/lib.rs`（`TemplateEngine` trait + 三候选适配器 + `Manifest` + `dry_run`）。
- 自动化测试：`poc/poc04-generation-spike/tests/determinism.rs`（6）、`tests/manifest_dry_run.rs`（6）、`tests/model_driven.rs`（3）、`tests/perf_probe.rs`（1，`#[ignore]` 显式运行）。
- 复现命令：`bash poc/scripts/check.sh`、`cargo test -p poc04-generation-spike --release -- --ignored --nocapture`、`bash poc/scripts/spikebuild.sh`。
- 验证报告：`poc/reports/poc04-generation-spike.md`（含候选对比矩阵与三项实测差异）。
- commit_id：d1d5825。
- 免验证理由：**不适用**（本 ADR 未 ACCEPTED，DEFERRED 本身即为「证据不足以裁决」的显式记录）。

## Related Documents

- 规范：MLT-ARCH-015 §10（PoC 目标/内容/验收/核心问题）、MLT-ARCH-009（生成引擎架构）、MLT-ARCH-008（Prototype Registry）、MLT-IMPL-01 §4（待 PoC 清单）与 §10.2（阶段边界）。
- ADR：MLT-ADR-007（Prototype Package 与 Registry，DEFERRED）、MLT-ADR-003（模型规范化上下文来源）、MLT-ADR-004（内容摘要与 Journal 承载面）、MLT-ADR-010（Artifact 追溯与 Evidence）。
- 风险：RISK-LEDGER R-003 / R-006 / R-009 / R-010 / R-4（类型系统未裁决 → Mapping 表达力前置依赖）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（阶段 4 正式生成引擎 ADR 批准时，本记录须更新状态并补录证据，而非另造编号）
