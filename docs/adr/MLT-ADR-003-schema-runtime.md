# MLT-ADR-003：Schema 表达与模型运行时

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-003 |
| Title | Schema 表达与模型运行时 |
| Status | ACCEPTED（「类型系统统一」子项 DEFERRED） |
| 决策负责人 | 阶段 0 决策负责人 |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §8、MLT-ARCH-004、MLT-IMPL-08 §3、MLT-02-04 §4.1 |
| 关联 POC | POC-02 |

## Context

需确定模型如何以 JSON Schema 表达与校验、模型实例如何获得内容寻址的稳定身份、跨模型引用如何解析、Schema 版本演进如何保持历史语义不变，以及校验引擎选型是否应被固化。同时存在「类型系统三套并存」未决口径（R-4）。

## Decision Drivers

Schema 表达力、可定位校验错误、身份内容寻址、引擎可替换（避免焊死）、历史版本语义稳定、不越权裁决未决项。

## Considered Options

- JSON Schema + 通用校验器（`jsonschema` crate）经**可替换 trait** 封装：✅ 采纳（运行时机制）。
- 自研类型系统校验、直接把某引擎焊进领域：❌ 违反 R-009 与 ARCH-000 §7 约束 8。
- 立即统一三套类型系统口径：❌ 越权裁决未决项（R-4），本 ADR 不处理。

## Decision

- **Schema 表达与校验**：采用 JSON Schema（2020-12）表达模型结构；实例校验经 `SchemaValidator` trait 抽象，默认实现基于 `jsonschema` crate，**引擎可整体替换**（不焊死选型）。校验失败产出稳定分类（Validation）并携带可定位 `instance_path`。
- **身份**：Model 实例身份 `ModelId` 由规范化内容（键排序）的 SHA-256 哈希派生，**与名称/文件路径无关**（ARCH-015 §8.3）。
- **跨模型引用**：以内容寻址 `ModelId` + 元素 id 形式解析，缺失映射为 NotFound，不依赖路径/显示名。
- **版本语义稳定**：Model 绑定 `(schema_id, schema_version)`；运行时按绑定版本选择校验器，Schema 演进不追溯改变历史实例校验结果；未注册版本不猜测。
- **类型系统统一（子项 DEFERRED）**：MLT-04-03 规范视角 vs ARCH-004 运行时视角 vs 13-02 的统一问题**不在本 ADR 裁决**，仅以 ARCH-004 运行时视角为工作假设验证机制；子项状态 DEFERRED，留待正式架构裁决（登记 RISK-LEDGER R-4）。

## Rationale

POC-02 `cargo test -p poc02-model-schema` 17 项全过：同 Schema 多实例校验、可定位错误、内容哈希身份与键序无关、跨模型引用解析、版本绑定决定语义（同数据 v1 过 v2 败）、引擎经 trait 抽象可替换。基准 50k 元素校验 ~10.5ms，远低于 MLT-02-04 §4.1 P95≤2s（余量 >190×）。

大文档内存峰值已实测对比（非假定）：全量 DOM 峰值随规模线性增长（200k 元素 → 167 MiB，文本→DOM 放大 ≈12–18×），逐元素流式峰值与规模无关（稳定 ~9 MiB）且耗时再省 11–17%；两策略对同一非法元素的检出等价（三档均 `PASS`，全量 `instance_path=/elements/25000` vs 流式 `bad_at=25000`）。

## Consequences

- 阶段 1 正式 Schema 运行时沿用 `SchemaValidator` 抽象与内容寻址身份；`jsonschema` 具体版本（0.49.9）不冻结，可替换。
- 大文档路径可行采用**逐元素流式**策略（内存上限从 O(文档) 降到 O(单元素)），但等价前提是 schema 无跨元素约束（`uniqueItems`/`maxItems`/`contains`/跨元素 `if-then`）；阶段 1 若采用，必须先给出约束扫描与回退全量的机制。
- 因流式实为运行时侧拆分（单独编译 `elements.items` 子 schema 逐元素喂入），**替代校验引擎必须保留同等粒度的子 schema 编译与逐实例入口**——此为对可替换抽象的新增实测约束。
- 类型系统统一须由独立架构裁决决定，届时可能触发本 ADR 的子项 SUPERSEDED。
- **可逆性**：运行时机制部分半可逆（抽象隔离，引擎可换）；内容寻址身份格式为**难逆**（影响资产身份）。

## Risks

映射 RISK-LEDGER：R-001（模型复杂度，最小夹具 + 基准 + 流式/全量内存实测缓解）、R-009（焊死选型，trait 抽象缓解；但流式拆分对引擎提出了额外要求，见 Consequences）、R-4（类型系统未决，本 ADR 显式 DEFERRED 不裁决）。

## Validation Evidence

- 代码：`poc/poc02-model-schema/src/{schema_def,instance,runtime,reference,compat,binding}.rs`
- 测试：`tests/{schema_validation,identity_content,cross_reference,version_compat}.rs`（17 项）
- 基准：`benches/schema_validation.rs`（1k/10k/50k 校验延迟）
- 内存对比夹具：`poc/poc02-model-schema/examples/memprobe.rs`（floor/full/stream/parity 四模式）+ `poc/scripts/memprobe.sh`（每模式独立进程，避开 ru_maxrss 单调污染）
- 报告：`poc/reports/poc02-model-schema.md`
- commit：d1d5825（运行时机制主体证据）/ ea39e02（大文档内存夹具与实测补入）

## Related Documents

ADR-002（身份/错误）、ADR-004（Repository 存储本 ADR 产出实例）；ARCH-015 §8、ARCH-004。

## Supersedes / Superseded By

- Supersedes: 无
- Superseded By: 无（「类型系统统一」子项待裁决，可能后续补充新 ADR 承接）
