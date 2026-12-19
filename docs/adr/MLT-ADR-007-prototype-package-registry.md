# MLT-ADR-007：Prototype Package 与 Registry

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-007 |
| Title | Prototype Package 与 Registry |
| Status | PROPOSED（阶段 0 **无 PoC 证据**，仅登记待验证范围） |
| 决策负责人 | —（未批准，留阶段 4） |
| 日期 | —（未批准） |
| 关联规范 | MLT-ARCH-015 §10.2（第 2~5 项）、MLT-ARCH-008 |
| 关联 POC | POC-04（预研 spike，**未覆盖本 ADR 主题**） |

## Context

ARCH-015 §10.2 把 Prototype Package / Prototype Registry / Prototype Version / Prototype Compatibility Checker 列为 POC-04 的第 2~5 项验证内容；MLT-ARCH-008 给出 Prototype Registry 的架构位置。阶段 0 的 POC-04 按分级原则只做**轻量 spike**，范围收窄到「模板引擎候选 + Manifest 最小解析 + Dry Run」，**未实现也未评估** Package 打包格式、Registry 存取、Version 语义与 Compatibility Checker。

## Decision Drivers

不过度设计（IMPL-01 §5.1）、不在无证据时冻结资产格式、Prototype 版本与模型 Schema 版本的耦合面、Registry 与既有 Repository/Revision 机制的复用可能。

## Considered Options

| 选项 | 说明 | 阶段 0 证据 |
|---|---|---|
| 复用 POC-03 仓库机制承载 Prototype 包（内容寻址 + Revision/Version） | Package = 内容寻址归档，Registry = 一类 Repository | ❌ 未验证（POC-03 只覆盖 Model/Revision/Version/Baseline 与 Trace/Evidence/Execution） |
| 独立 Prototype Package 格式与 Registry 服务 | 自有版本与解析层 | ❌ 未验证 |
| 阶段 0 即定格式 | — | ❌ 拒绝：违反 ARCH-015 §4.2（无 PoC 证据不得 ACCEPTED）与 §2.4 可逆性要求 |

## Decision

**本 ADR 在阶段 0 不做任何决策**，状态保持 PROPOSED，仅登记必须由阶段 4 回答的问题清单：

1. Prototype Package 的构成边界（模板集、Mapping 定义、Manifest、依赖声明）与打包格式；
2. Package 身份是否复用 POC-02/POC-03 已验证的**内容寻址**（若是，须复用 `sha256_hex` 摘要口径）；
3. Registry 复用模型仓库的 Revision/Version/Baseline 语义，还是另建一套（关系到 ADR-004 端口的扩张面）；
4. Prototype Version 与模型 Schema Version、生成引擎版本的三元兼容判定；
5. Compatibility Checker 的失败分类是否落进 ADR-002 的既有 `ErrorCategory`（预期 Compatibility / Conflict 足够，不得新增分类）。

## Rationale

POC-04 唯一可迁移的旁证是：Manifest 的 `outputs[].ownership` 与 `target` 字段可以在计划阶段表达「谁拥有哪个文件」，说明 Package 元数据无需新增运行时概念即可承载所有权维度（见 `poc/poc04-generation-spike/tests/manifest_dry_run.rs`）。除此之外**无任何证据**，故本 ADR 只能 PROPOSED。

## Consequences

- 阶段 1（F1~F3）不得引入 Prototype Package 格式或 Registry 依赖。
- 阶段 4 出实证后按本文件补录证据并推进状态，**不另造 ADR 编号**（ARCH-015 §4.4）。
- **可逆性**：待定（该 ADR 一旦 ACCEPTED 将定义资产格式，预期为**难逆**，须走严格兼容性治理，ARCH-015 §2.4）。

## Risks

- **R-003**（模型与工程映射不稳定）：Package/Version 语义缺位是 Mapping 不稳定的上游原因。
- **R-001**（模型体系过度复杂）：若 Package 另建一套身份/版本机制，将直接放大该风险 → 阶段 4 优先评估复用面。
- **R-009**（技术抽象过早）：本 ADR 保持 PROPOSED 本身就是缓解手段（不为未定形态养抽象）。

## Validation Evidence

- 阶段 0 证据：**无**。POC-04 预研范围为模板引擎/Manifest/Dry Run，未触达 Package 与 Registry。
- 旁证（不构成结论）：`poc/poc04-generation-spike/src/lib.rs`（`Manifest`/`Ownership` 最小形状）、`poc/reports/poc04-generation-spike.md` §6 已知限制第 2 条。
- commit_id：d1d5825。
- 免验证理由：**不适用**（未 ACCEPTED）。

## Related Documents

- 规范：MLT-ARCH-015 §10.2/§10.3、MLT-ARCH-008（Prototype Registry 架构）、MLT-ARCH-005（仓库/版本可复用面）。
- ADR：MLT-ADR-008（映射与生成引擎，DEFERRED）、MLT-ADR-003（内容寻址身份）、MLT-ADR-004（Revision/Version/Baseline 存储）。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无
