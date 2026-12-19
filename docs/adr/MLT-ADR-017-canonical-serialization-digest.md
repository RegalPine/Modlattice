# MLT-ADR-017：规范化序列化与内容摘要口径

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-017 |
| Title | 规范化序列化与内容摘要口径（含 Kernel 时间/身份依赖审查） |
| Status | ACCEPTED |
| 决策负责人 | 阶段 1 决策负责人（凭 F2 证据批准） |
| 日期 | 2026-12-19 |
| 关联规范 | MLT-ARCH-015 §4.4、MLT-IMPL-03 §5/§9、MLT-IMPL-04 §7、MLT-IMPL-05 §10、MLT-IMPL-06 §6、MLT-ADR-002、MLT-ADR-003 |
| 关联 POC | POC-01、POC-02（阶段 1 F2 属性测试复验） |

## Context

内容摘要（`ContentDigest`）与内容寻址身份（`ModelId::from_content`）横跨 F2/F3/F4/F5/F7 全链：Revision 完整性校验、Baseline 成员固定、幂等判定、Evidence 关联、`recover()` 续提交都以「同一逻辑内容必须得到同一摘要」为前提。ADR-002 已 ACCEPTED「内容寻址身份」，ADR-003 已 ACCEPTED「规范化序列化」这一机制存在，但**口径本身未定义**：

- POC-02 的 `poc/poc02-model-schema/src/instance.rs::canonicalize` 只实现了**对象键排序 + 数组保序**（`keys.sort()` 为字节序），其报告仅证得「同语义不同键序 → 同摘要」。
- **数值规则空缺**：`serde_json` 默认 `f64`，`1` / `1.0` / `1e0` 与 `-0.0`、`NaN`/`Infinity` 的处置未定义；`IMPL-05` §5.1 又要求 `Decimal` 类型。
- **Unicode 规则空缺**：NFC 与 NFD 形式的同一字符串字节不同 → 摘要不同 → 身份不同，而语义等价。
- **空值规则空缺**：`null` 字段是否参与摘要（保留 vs 剔除）直接影响「显式置空」与「字段缺失」是否可区分。
- **时间表示空缺**：`IMPL-03` §5 要求 `Timestamp` 值对象，但未规定序列化格式与精度，而不同精度/时区写法会产生不同摘要。

摘要口径一旦投产即成为历史资产的身份基础，事后修订等于批量重写既有 ID，属 `ARCH-015` §2.4 的**难逆**决策，必须在 F2 落笔前定案。

## Decision Drivers

- 确定性优先：同一逻辑内容在任意平台/任意时刻必须得到逐字节相同的规范化输出与同一 SHA-256。
- 可解释性：摘要口径必须能用文字向资产迁移方复述，不能依赖某库的未声明行为。
- 依赖纪律：Kernel 依赖白名单受 ADR-001/architecture 测试约束，新增依赖须逐个审查（POC-05 曾实测 `jsonschema` 默认 feature 带入 143 节点 TLS 面）。
- 与 ADR-004 的连贯：`ContentStore` 内容寻址、`model_revisions.content_digest`、Baseline 成员摘要均复用同一口径。
- 可测试性：必须以属性测试（而非仅示例断言）锁定，复用 POC-01 的 `identity_independent_of_element_insertion_order` 手法。

## Considered Options

| 选项 | 说明 | 优势 | 劣势 |
|---|---|---|---|
| A. 自实现规范化 JSON + SHA-256（采纳） | `kernel::value::canonical` 递归重写：键序/数值/Unicode/空值/转义五类规则显式编码 | 规则完全可见可测；零重量依赖；口径可版本化（`CANONICAL_VERSION` 常量入摘要域分隔） | 需自行保证与 `serde_json` 转义细节一致，须配属性测试兜底 |
| B. 直接沿用 POC-02 `canonicalize` 原样 | 仅键排序 | 零成本 | 数值/Unicode/空值三项口径仍空缺，难逆风险未消除 |
| C. 采用既有规范化标准（JCS RFC 8785 / Canonical JSON） | 引 `/jsoncanonicalizer` 类 crate 或直接实现 RFC 8785 | 标准化程度高 | RFC 8785 的数值规则要求 IEEE-754 最短十进制重写，与 `serde_json` f64 表示存在差异需转换层；且其**剔除 null**与「显式置空需可区分」的领域需求冲突，须偏离标准（比自实现更难解释） |
| D. 引入 `canonical-json`/`ObjectI` 类第三方实现 | 直接依赖 crate | 省事 | 阶段 0 未验证其确定性；Kernel 新增不透明依赖，违反 ADR-001 依赖纪律 |

## Decision

采用**选项 A：自实现、口径显式化**，落点 `modlattice-kernel/src/value/canonical.rs`，规则如下（记为 canonical 口径 **v1**，由 `CANONICAL_VERSION = 1` 常量标识，并作为内容寻址派生的域分隔前缀一部分）：

1. **结构**：对象键按 **UTF-8 字节序**升序排列（与 Rust `str` 的 `Ord` 一致）；数组保持原序（数组有序是领域语义，不做排序）；标量原样输出。
2. **数值**：
   - 整数一律 `i64`/`u64` 十进制原样，**禁止**前导零与 `+` 号；
   - 浮点仅接受有限值，输出使用 Rust 最短往返表示（`{:?}` 语义），`-0.0` 归一为 `0.0`；**`NaN`/`Infinity` 在验证层即拒**（`INVALID_VALUE`），不进入 canonical 层；
   - `Decimal`（`IMPL-05` §5.1）**以字符串承载**并保留精确标度，canonical 层按字符串处理，不做数值等价归一（`1.50` 与 `1.5` 摘要不同，视为不同精确度）；
   - 明确后果并写入文档：**同一逻辑值的不同数值表示会产生不同摘要**，因此整数语义禁止用 `f64` 表达（由 Schema 类型约束保证）。
3. **Unicode**：键与字符串值在参与摘要前做 **NFC 归一**；归一后仍不同则视为不同内容。输出转义采用 `serde_json` 最小转义集（`"` `\` 与控制字符），非 ASCII **原样 UTF-8 输出**不转义，`\u` 兜底码点转义使用小写十六进制。
4. **空值**：`null` **保留**（显式置空与字段缺失是不同语义，必须可区分）；空对象 `{}`、空数组 `[]`、空字符串 `""` 各自原样保留，不做剔除或折叠。
5. **摘要**：`ContentDigest` = SHA-256(canonical v1 输出的 UTF-8 字节)，**小写十六进制**，长度固定 64；类型封装为 newtype，禁止裸 `String` 传递。
6. **内容寻址身份**：`EntityId::from_content(namespace, canonical_bytes)` 的输入域分隔固定为 `namespace ‖ "v" ‖ CANONICAL_VERSION ‖ canonical_bytes`，取 SHA-256 前 16 字节并置 UUID version 5 / RFC 4122 variant（沿用 POC-01 已实测算法），使口径升级不会静默撞既有 ID。
7. **`Timestamp`**：内部为 `time::OffsetDateTime` 且**构造即归一 UTC + 截断到微秒**；canonical 输出为 RFC 3339，固定 `Z` 后缀与**恰好 6 位小数**（尾零不裁剪）。
   - F2 实测结论：仅约束**输出**精度不够。若内部保留亚微秒位，会出现「canonical 文本相等但值不等」，
     直接击穿 `HashSet<Timestamp>` 去重、幂等键与仓库「写文本再读回」的相等性判定；因此归一必须发生在**构造**时刻。
     丢弃的精度不可恢复，阶段 1 无亚微秒场景（需保留纳秒的值不得进领域层）。
8. **Kernel 依赖审查结论**（承接 `ARCH-015` §4.3 第 6 条与 ADR-001 白名单纪律）：在 POC-01 白名单（`serde`/`serde_json`/`uuid`/`thiserror`/`sha2`）之上批准新增两项，其余一律禁止进入 `modlattice-kernel`：
   - `time`（纯 Rust、无 unsafe、无传递依赖膨胀）—— 选它而非 `chrono` 的理由：`chrono` 的 `NaiveDateTime` 允许未归一时区状态、且 `TimeZoned` 已弃用，容易把口径漏洞写进领域层；`time` 的 `OffsetDateTime`/`UtcDateTime` 类型区分使「未归一」在编译期不可表达。
   - `unicode-normalization`（纯 Rust、无 unsafe，传递依赖仅 `tinyvec`）—— 规则 3 的 NFC 归一是关闭「语义等价但字节不同 → 身份不同」这一难逆缺口的唯一低成本手段；`std` 无 NFC 能力，自实现字符表不可接受。
   - 两项均已计入 F1 的 `[workspace.dependencies]` 与 `scripts/deps-check.py` 白名单，architecture 测试断言 Kernel 不出现 DB/协议/UI/Agent/async-runtime 依赖。

## Rationale

规则 1–4 把 POC-02 未覆盖的三类不确定性（数值、Unicode、空值）逐项显式化，使「确定性」从一条示例断言升级为可复述的口径；选项 C 被排除的确切原因是其 `null` 剔除规则与领域需求正面冲突——一旦偏离标准，就同时失去标准化的好处与自实现的清晰度。规则 6 把口径版本号写进身份派生输入，使未来口径演进（v2）不会与既有资产 ID 空间碰撞，这是对「难逆」属性唯一可行的工程缓释。规则 8 的两项新增依赖各带一条被拒替代方案，避免白名单在 F3~F6 中被无声扩大。

## Consequences

- F2 必须交付 `canonical::serialize(&Value) -> String` + 属性测试（键序无关、Unicode NFC 等价、数值表示敏感、`null` 保留、跨平台字节一致），对应 `IMPL-03` §12 第 7 项「`ContentDigest` 确定性」。
- F3 的「元素插入顺序无关身份」测试、F5 的 `content_digest` 列与 `recover()` 幂等判定、F7 的五类 Evidence 摘要全部复用本口径，不得各建一套。
- `modlattice-kernel/Cargo.toml` 依赖集固定为六项（`serde`/`serde_json`/`uuid`/`thiserror`/`sha2`/`time`）+ `unicode-normalization`，`scripts/deps-check.py` 逐项校验。
- 后续若引入 JCS 兼容需求（对外互操作），须以新 ADR 处理，且必须提供 v1→v2 的资产迁移方案，不得原地改口径。
- **可逆性**：难逆。口径变化会改变全部既有 `ContentDigest` 与内容寻址 `ModelId`，等于资产身份重写；因此本 ADR 在阶段 1 落地前必须定案，且以 `CANONICAL_VERSION` 域分隔为唯一演进通道。

## Risks

- 自实现与 `serde_json` 转义细节若存在偏差，可能产生「同输入不同输出」的隐性缺陷 → 以属性测试 + 固定语料金标（golden fixture 摘要硬编码）双重兜底。
- `Decimal` 以字符串承载使精度语义依赖 Schema 类型约束，若 Schema 侧放行 `f64` 则缺口的表现是摘要不稳定 → 由 F4 的类型系统 P0 十类（`IMPL-05` §5.1）+ 验证规则拦截。
- 映射 `RISK-LEDGER.md` **R-001**（模型过度复杂）：本口径刻意不做数值/字符串等价归一，避免规则膨胀。
- 映射 **R-4**（类型系统多套口径）：`Decimal` 的承载形式属 interim 口径的一部分，正式统一留阶段 2 裁决。
- **NFC 口径依赖 `unicode-normalization` 内置 Unicode 版本**：升级该依赖可能改变罕见组合序列的归一结果，
  进而改变摘要 → 升级时必须重跑 `golden_corpus_locks_the_v1_wording` 与 `golden_content_identity_is_reproducible`；
  若出现漂移，只能走 `CANONICAL_VERSION` 递增（域分隔已预留）而不是就地改期望值。

## Validation Evidence

- 基线代码：`poc/poc02-model-schema/src/instance.rs`（`canonicalize`/`canonical_json`/`content_hash` 现状）、`poc/poc01-domain-core/src/identity.rs`（`from_content` 算法）
- 基线报告：`poc/reports/poc02-model-schema.md`（同语义不同键序 → 同摘要）、`poc/reports/poc01-domain-core.md`（插入顺序无关身份）
- 台账：`docs/adr/index.md`
- 阶段 1 复验（F2 已完成）：
  - 属性测试：`modlattice/crates/modlattice-kernel/tests/canonical_digest.rs::property_key_order_never_changes_digest_or_identity`
    （固定种子 xorshift64*，300 轮 × shift 1..3 乱序对象键）、
    `property_digest_matches_canonical_bytes_and_is_stable`（200 轮双入口等价）→ ok。
  - 固定语料金标：`golden_corpus_locks_the_v1_wording` 四条（混合键序 + `-0.0` 归一 + 数组保序 +
    `null` 保留 + 非 ASCII 原样 / Schema 描述典型形态 / 大整数与最短往返 / 空容器不折叠）——
    canonical 串按本 ADR 规则人工推导，SHA-256 与派生 UUID 期望值由独立实现（Python
    `hashlib` + `uuid`）算出并绝对锁定；`golden_content_identity_is_reproducible` 额外锁定
    `ffc96667-b758-5a8e-9a86-2e0cee3f9aef` 这一域分隔后的内容寻址身份。
  - Unicode：`nfc_equivalent_strings_cannot_be_distinguished_after_normalization`（规则 3）→ ok，
    包含本 ADR 未预见而实现时补齐的派生结论：**归一后键重名必须拒绝**（否则一个摘要对应多个输入，
    不可逆），报 `Validation / INVALID_VALUE` 并带冲突键路径。
  - 时间口径：`tests/timestamp_consistency.rs` 7 例 + `src/value/timestamp.rs` 内联 4 例 → ok。
  - 可重复命令：`cd modlattice && bash scripts/check.sh`（六项全绿）、
    `cargo test -p modlattice-kernel --offline`（42 单测 + 59 集成 + 2 compile_fail doc）。
- 证据文档：`modlattice/docs/implementation/F2-evidence.md`（execution_id `EXEC-3c4dcd7-11552-062544`，
  134 passed / 0 failed）。
- commit：`3c4dcd7` feat(f2): Domain Kernel 与基础领域类型（阶段 1 子阶段 F2）。

## Related Documents

ADR-002（内容寻址身份与 newtype）、ADR-003（Schema 表达与运行时）、ADR-004（`ContentStore` 与 `content_digest`）、ADR-014（存储技术）；MLT-IMPL-03 §5/§9、MLT-IMPL-06 §6。

## Supersedes / Superseded By

- Supersedes: 无（细化 ADR-002 / ADR-003 的未定义口径，不替代其结论）
- Superseded By: 无
