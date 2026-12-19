---
poc: POC-04
主题: Prototype & Generation 预研（模板引擎候选对比 + Manifest 解析 + Dry Run）
结论状态: 待验证（预研 spike，ARCH-015 §14.1 未达全条件；对应 ADR 严禁 ACCEPTED）
关联规范: [MLT-ARCH-015 §10, MLT-ARCH-009, MLT-IMPL-01 §4, MLT-ARCH-015 §15 R-003/R-006]
关联 ADR: [MLT-ADR-007（PROPOSED）, MLT-ADR-008（DEFERRED）]
crate: poc/poc04-generation-spike/
测试: poc/poc04-generation-spike/tests/
commit: d1d5825
---

# POC-04 验证报告：Prototype & Generation（预研 spike）

## 1. 验证目标（回指 ARCH-015 §10 / 计划 §C1）

**深度定位**：本组是**轻量预研**，不是出口必须项。只回答一个收窄问题——「模板引擎这一环节在 Rust 侧是否有可用、可确定性、可零副作用dry-run 的候选」，并留下候选对比与后续验证计划。**不实现生成引擎**（ARCH-015 §10.2 的 12 项中仅触达第 1/9 项的最小面，其余 10 项一律留给阶段 4）。

覆盖 ARCH-015 §10.2 的最小切片：

1. Template Engine（第 9 项）：三候选 API 可用性 + **确定性渲染**（同输入字节一致）；
2. Prototype Manifest（第 1 项，最小形状）：产出清单解析 + 所有权声明 + 越界目标拒绝；
3. §10.3 第 3 条 **Dry Run 不修改目标 Workspace**：以零副作用断言直接验收。

留给阶段 4 的 10 项（Prototype Package/Registry/Version/Compatibility Checker、Mapping Definition/Rule Runtime、Generation Planner、Artifact Writer、Generation Journal、增量生成与冲突处理）本组**未触碰**，故结论状态只能是「待验证」。

## 2. 环境与工具链指纹（可复现前提，ARCH-015 §2.3）

- OS / arch：macOS (darwin 25.6.0) / aarch64，Apple M1，16 GiB
- rustc / cargo：1.99.1（stable，`poc/rust-toolchain.toml` 锁定），edition 2024，resolver 3
- 关键依赖实测版本（`Cargo.lock`）：handlebars 6.4.4、minijinja 2.24.0（features `builtins`,`json`）、tera 1.20.1（间接 pest 2.9.7 / chrono 0.4.46 / rand 0.8.8）
- 复现命令：`bash poc/scripts/check.sh`（fmt → clippy `-D warnings` → test）、`cargo test -p poc04-generation-spike --release -- --ignored --nocapture`（吞吐粗测）、`bash poc/scripts/spikebuild.sh`（探针 crate 冷编译/体积/依赖节点）

## 3. 验证内容与方法

`src/lib.rs` 用 [`TemplateEngine`] trait 把三候选包成同一签名（`render(template, ctx) -> DomainResult<String>`），**刻意不在 spike 阶段固化选型**（呼应 R-009「抽象过早」与 ADR-008 保持 DEFERRED）：

| 关注点 | 做法 | 证据测试 |
|---|---|---|
| 上下文序稳定性 | `Context = serde_json::Map`（BTreeMap 键序），不用 `preserve_order` | `context_key_order_does_not_change_output` |
| 引擎无状态 | minijinja 每次新建 `Environment`；tera 用 `Tera::default()`（非 `Tera::new(glob)`，后者会扫盘）；handlebars 单例 `Handlebars<'static>` | `every_candidate_engine_renders_identical_bytes_across_repeats`（各 51 次重渲染） |
| 产物身份 | 复用 POC-03 端口层 `poc03_repo_port::sha256_hex`，贯穿模型/存储/生成同一摘要算法 | `artifact_identity_is_content_addressed_and_model_sensitive` |
| Manifest 校验 | `deny_unknown_fields` + 版本/空清单/越界目标四类拒绝，错误带 `outputs[i].target` 定位 | `manifest_*`（3 项） |
| 零副作用 | `dry_run` 签名不含任何路径参数，只返回内存 `PlannedOutput`；`Ownership::UserOwned` 直接跳过不渲染 | `dry_run_produces_plan_without_touching_the_filesystem`、`dry_run_plan_is_reproducible_and_user_owned_template_is_never_evaluated` |
| 模型驱动链路 | POC-02 `canonicalize` 后的模型作为上下文，键序不同的同语义模型 → 同摘要产物 | `semantically_equal_models_produce_byte_identical_artifacts` |

## 4. 结果与证据

### 4.1 测试运行

`bash poc/scripts/check.sh` → **门禁通过**（`cargo fmt --check` + `clippy --workspace --all-targets -D warnings` + `cargo test --workspace`）。

workspace 合计 **60 项通过 / 0 失败 / 1 忽略**（忽略项为吞吐粗测，需 `--release --ignored` 显式运行）。POC-04 占 **15 项**：

| 测试文件 | 通过数 |
|---|---|
| `tests/determinism.rs` | 6 |
| `tests/manifest_dry_run.rs` | 6 |
| `tests/model_driven.rs` | 3 |
| `tests/perf_probe.rs` | 0（1 ignored，采集数据用） |

### 4.2 §10.3 已验条目的断言证据

- **确定性**：三候选各重复渲染 51 次，字节与 SHA-256 摘要完全一致；同一通用语法子集（纯插值）下三候选输出**互相相等**（`candidate_engines_agree_on_common_syntax_subset`）→ 换引擎不改变既有产物摘要。
- **Dry Run 不修改目标 Workspace**：以临时目录充当工程根，断言计划内每个 `target` 均不存在于磁盘、且目录条目数恒为 0（三候选各自成立）。
- **SAFE_UPDATE 方向的先手证据**：`UserOwned` 产出在**计划阶段**即被跳过，连模板都不求值（故意放非法 Jinja 块仍成功）→ R-006 的「所有权优先于渲染」机制在 API 形状上可表达。
- **同输入产生一致生成计划**：`dry_run` 两次结果 `PartialEq` 相等（幂等）。

### 4.3 候选差异实测（三项非预期发现）

| # | 实测发现 | 影响 | 处置 |
|---|---|---|---|
| 1 | **minijinja 默认剔除模板末尾换行**（沿用 Python Jinja 语义）：裸 `Environment` 渲染 `{{ name }}\n` 得 `task-service`，与 handlebars/tera 不一致 | 生成源码产物会丢行尾，破坏 POSIX 文本约定与 diff 稳定性 | 已在封装内 `set_keep_trailing_newline(true)`，并由 `minijinja_drops_trailing_newline_unless_configured` 双向锁死 |
| 2 | **handlebars 默认 HTML 转义**：`a<b && "q"` → `a&lt;b &amp;&amp; &quot;q&quot;`；而 **tera 的 autoescape 只在 `Tera::new(glob)` 按后缀生效**，`render_str`/`add_raw_template` 路径实测不转义 | 转义行为在候选间、甚至同候选的不同构造路径间不一致 | 已在 `HandlebarsEngine::default()` 注册 `no_escape`；`escaping_defaults_differ_and_must_be_pinned_per_candidate` 锁死三候选现状，tera 构造路径差异登记为阶段 4 待验证项 |
| 3 | **语法方言不通用**：`| length`、`{% for %}` 为 Jinja 系（minijinja/tera）能力，handlebars 需改写为 `{{#each}}`+helper | 模板库是**迁移锁定面**，比引擎本身更难替换 | 报告显式记录；阶段 4 若换引擎需评估模板改写成本 |

### 4.4 候选对比矩阵

| 维度 | minijinja 2.24.0 | handlebars 6.4.4 | tera 1.20.1 |
|---|---|---|---|
| 确定性渲染（51 次重复） | ✅ 字节一致 | ✅ 字节一致 | ✅ 字节一致 |
| 依赖节点（探针 crate，normal 边） | **9** | 36 | 58 |
| 冷编译 / target 体积（同一探针方法） | **7s / 107MiB** | 10s / 168MiB | 16s / 364MiB |
| 渲染 1000 项模板（release，200 次均值） | **540µs** | 1365µs | 1112µs |
| 渲染 10 项模板 | **8.6µs** | 34.5µs | 44.4µs |
| 无状态构造成本 | 每次新建 env，仍最快 | 单例可复用（`Handlebars<'static>`） | 每次 `Tera::default()` 需注册全套 builtin，最慢 |
| 默认转义行为 | 不转义 | 转义（需 `no_escape`） | 视构造路径而异（见 §4.3-2） |
| 行尾保留 | 需显式开启 | 保留 | 保留 |
| 语法系 | Jinja | Mustache | Jinja |
| 额外能力（本组未验） | 自定义 filter/test、`Value` 模型 | helper 注册、部分 Jinja-less | 文件源、i18n、`Tera` 缓存 |

> 吞吐数值为**量级对比**而非 SLA 承诺（绝对性能基线属 CONS-012，阶段 1+ 承接）；三候选在同一负载下 minijinja 最快约 2 倍，但 handlebars 单例复用可摊薄，故不作排名结论。

## 5. 选型结论 / 候选对比（状态：待验证）

- **可以给出的结论（机制层，非选型层）**：Rust 侧存在满足「确定性渲染 + Manifest 驱动 + 零副作用 Dry Run」的成熟候选，ARCH-015 §10.3 第 1/3 条在 spike 规模上**可实现的**，生成链路不存在技术阻塞。
- **不可以给出的结论**：选哪个模板引擎。三候选均满足核心机制要求，差异集中在**语法方言锁定**与**依赖/构建成本**，而这两者的权重取决于阶段 4 的模板库规模与 Mapping 表达力需求，当前无证据支撑裁决 → `MLT-ADR-008` 保持 **DEFERRED**，`MLT-ADR-007`（Prototype Package/Registry）本组**完全未触碰**，保持 **PROPOSED**。
- **倾向性参考（不作为决策）**：依赖与构建成本、无状态渲染吞吐三项 minijinja 明显占优（9 节点 / 7s / 540µs），且为唯一天然贴近「模板即产物文本」语义（无 HTML 转义陷阱）的候选；若阶段 4 需要 helper 生态则 handlebars 更成熟。
- **§10.4 核心问题（模型驱动 vs 外部 AI 直接写码）**：本组只验证了「Model → 规范化上下文 → 确定性字节产物」这一半（`tests/model_driven.rs`）。**另一半未验证**：工程结构/代码内容是否**充分**由 Model+Prototype+Mapping+Generator 解释、AI 参与生成的可控性与可复现性。该问题必须留阶段 4（生成引擎落地）与阶段 8（Golden Project 端到端）回答，**本 spike 不构成任何一侧的通过证据**。

## 6. 已知限制（§14.1）

1. 未实现 Generation Planner/Artifact Writer/Generation Journal/增量冲突处理，因此 §10.3 的「生成失败可记录并恢复」「每个 Artifact 可追踪到模型+Mapping+Prototype」「生成工程能实际构建测试」**均未验证**。
2. Manifest 是本 spike 自定义的 4 字段最小形状，**不是** ARCH-009 的正式 Prototype Manifest；字段名与 schema 须经阶段 4 对齐后可能变更。
3. `target` 越界拒绝目前只做前缀/`..` 字符串检查，未走 POC-06 的 `canonicalize`+前缀校验路径，符号链接逃逸未覆盖。
4. 吞吐数据来自单线程 `Instant` 粗测（非 criterion），未测大模板（>10k 行）、并发渲染与内存峰值；minijinja/tera 的每渲染新建实例策略在阶段 4 可能改为带缓存 env，届时数据需重采。
5. 未验证引擎的**错误定位粒度**（行/列、模板名）与部分渲染失败时的回滚语义。
6. 未评估模板的**版本化与兼容性**（Prototype Version × 模板变更 → 产物漂移），R-003 未收口。
7. 探针 crate 用 edition 2021（与 poc workspace 的 2024 不同），仅影响构建耗时口径，不影响依赖节点计数结论。

## 7. 风险映射（对应 RISK-LEDGER 编号）

| 风险 | 本组证据 | 残留 |
|---|---|---|
| R-003 模型与工程映射不稳定 | 证明「同输入 → 同产物字节」在引擎层可保证（确定性下限成立） | Mapping 契约本身未定义，风险**未缓解**，仍待 ADR-008 |
| R-006 增量生成覆盖用户代码 | 给出 Ownership 先行、`UserOwned` 不求值不写盘的可表达性 | Diff/SAFE_UPDATE/OVERWRITE 策略未实现，留阶段 4 |
| R-009 技术抽象过早 | 用可替换 trait 封装三候选、**不冻结选型**，即为缓解手段本身 | 若阶段 4 证明只需单引擎，trait 层应删除 |
| R-001 模型体系过度复杂 | Manifest 仅 4 字段，未扩张模型体系 | — |
| R-010 Golden Project 只停留在文档 | 未触及（本组不产出可构建工程） | 留阶段 8 |

## 8. ADR 更新说明

- `docs/adr/MLT-ADR-007-prototype-package-registry.md`：新建，状态 **DEFERRED**（本组无 Prototype Package/Registry 证据，仅登记后续验证计划）。
- `docs/adr/MLT-ADR-008-prototype-mapping-generation.md`：新建，状态 **DEFERRED**；Validation Evidence 段引用本报告与 15 项测试，明确「机制可行性已确认、引擎选型未裁决」，并禁止在阶段 4 之前推进 ACCEPTED。
- `docs/adr/index.md`、`poc/POC-RESULTS.md`：POC-04 行状态保持 **待验证**（对应 `DEFERRED`），不置为已结论。

## 9. 下一阶段进入条件 / 后续验证计划（§14.1）

阶段 4 启动 POC-04 完整验证的前置条件：

1. ARCH-009 的 Generation Planner / Mapping Rule Runtime 契约已定义（本组未验证的最大缺口）；
2. 类型系统三套并存（R-4）已裁决 —— Mapping 表达力依赖类型系统口径；
3. POC-06 的路径规范化与 Workspace 所有权结论可用（Artifact Writer 依赖）；
4. POC-03 的 Generation Journal 承载面（Outbox / Execution Record / Evidence Registry）已就绪。

后续验证计划（阶段 4）：Manifest 正式 schema + 版本兼容；Mapping → Artifact 的可解释性输出；带 Journal 的生成失败恢复；增量生成三策略（SAFE_UPDATE / SKIP / OVERWRITE）与用户修改保护；生成产物进入真实 `cargo build`/测试的端到端闭环；模板库规模增长后的引擎缓存与并发渲染重测。
