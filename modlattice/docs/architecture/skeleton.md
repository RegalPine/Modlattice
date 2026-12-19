# 工程骨架与架构边界（F1）

把 MLT-IMPL-02 §5.2 依赖矩阵与 §5.3 六条禁令**逐条冻结到可执行工件**上，是 F1 的唯一实质产出。
本文记录「规则 → 落点 → 违例后果」三者的对应关系，供后续子阶段和评审逐条核对。

## 1. 物理结构

```text
modlattice/
├── Cargo.toml                  # virtual workspace，无 root package
├── Cargo.lock                  # 入库，保证可复现
├── rust-toolchain.toml         # 1.99.1 + rustfmt + clippy
├── rustfmt.toml  clippy.toml   # max_width=100 / msrv=1.99.1
├── README.md  .gitignore
├── crates/                     # 8 个成员 crate
├── examples/                   # taskflow 入口（F7 加入 members，见 examples/README.md）
├── tests/                      # 仅挂载点说明（virtual workspace 不执行根 tests/）
├── scripts/{check.sh,deps-check.py,evidence.py}
└── docs/{architecture,decisions,implementation,testing}/
```

## 2. 依赖矩阵（IMPL-02 §5.2）

允许 ✓ / 禁止 ✗ / 无关 –：

| 依赖方 ↓ \ 被依赖 → | kernel | model | schema | repository | capability | application | runtime | storage-sqlite |
|---|---|---|---|---|---|---|---|---|
| **kernel** | – | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| **model** | ✓ | – | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| **schema** | ✓ | ✓* | – | ✗ | ✗ | ✗ | ✗ | ✗ |
| **repository** | ✓ | ✓ | ✗ | – | ✗ | ✗ | ✗ | ✗ |
| **capability** | ✓ | ✓* | ✗ | ✗ | – | ✗ | ✗ | ✗ |
| **application** | ✓ | ✓ | ✓ | ✓ | ✓ | – | ✗ | ✗ |
| **runtime** | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | – | ✓ |
| **storage-sqlite** | ✓ | ✓* | ✗ | ✓ | ✗ | ✗ | ✗ | – |

`✓*` 表示当前 F1 未声明该边，后续子阶段按需增加而不违反矩阵。
实际声明面（`python3 scripts/deps-check.py` 打印，F1 实测）：

```text
modlattice-kernel:          内部 — / 外部 [serde, serde_json, sha2, thiserror, time, unicode-normalization, uuid]
modlattice-model:           内部 [kernel] / 外部 [serde, serde_json]
modlattice-schema:          内部 [kernel] / 外部 [serde, serde_json]
modlattice-repository:      内部 [kernel, model] / 外部 [serde]
modlattice-capability:      内部 [kernel] / 外部 [serde, serde_json]
modlattice-application:     内部 [kernel, model, schema, repository, capability] / 外部 [serde]
modlattice-storage-sqlite:  内部 [kernel, repository] / 外部 —
modlattice-runtime:         内部 [全部 7 个] / 外部 [serde, serde_json]
```

## 3. 六条禁令 → 落点 → 违例后果

| # | 禁令（IMPL-02 §5.3） | 源码侧执行器 | 声明侧执行器 | 违例表现 |
|---|---|---|---|---|
| 1 | kernel 不依赖任何其它 `modlattice_*` | `kernel_depends_on_no_other_modlattice_crate` | 禁令 1 边表 | 测试 panic，指出具体引用行 |
| 2 | 领域 crate 不依赖基础设施实现 | `domain_crates_do_not_depend_on_infrastructure` | 禁令 2 + `FORBIDDEN_THIRDPARTY` | 抓 `use modlattice_storage_sqlite::` 或声明 rusqlite/tokio |
| 3 | 领域模块不直接依赖协议入口 | `domain_crates_do_not_depend_on_application_or_runtime` | 禁令 3 | 领域层反向依赖应用层即失败 |
| 4 | 不得通过 common 绕过领域边界 | crate 名集合（无 `modlattice-common`） | 禁令 4 + 成员清单 | 新建 common 并引用即被抓 |
| 5 | 入口层不复制领域业务规则 | `application_depends_on_neither_runtime_nor_sqlite` | 禁令 5 | application → runtime 的装配反向被阻断 |
| 6 | Port 与 Adapter 不混合定义 + 无循环依赖 | `repository_port_does_not_reference_the_sqlite_adapter`、`dependency_graph_is_acyclic` | 禁令 6 | repository 引用 adapter 或依赖图出现自环即失败 |

补充两条超出字面禁令、但由裁决派生的断言：

- `kernel_source_contains_no_infrastructure_identifiers`：kernel 源码 0 出现
  `rusqlite / sqlite / jsonschema / axum / reqwest / rmcp / tokio / async-trait /
  serde_json::from_reader / std::net::`（ADR-001 依赖纪律 + ADR-016 同步端口）。
- `runtime_does_not_host_schema_execution_components`：`modlattice-runtime/src/` 下不得出现
  `loader/parser/resolver/validation/serialization` 目录，且 lib 文档必须自称**纯装配层**
  ——这是 ADR-018 对 IMPL-05 §12 字面建议的实施层偏离，若不锁死会在 F4 被无声回退。
- `public_api_is_curated_at_crate_root`（IMPL-02 §15「公共 API 经过显式控制」）：八个 crate
  均须在 `lib.rs` 根部 `pub use` 重导出契约类型，测试经 crate 根路径取用而非模块内部路径。

## 4. 空壳禁令的处置

IMPL-02 §13 禁止「只有空 `lib.rs` 的占位 Crate」，而 F1 要一次建齐 8 个 crate。
处置办法不是少建，而是**每个 crate 在 F1 就携带真实、永久、可单测的规范冻结内容**：

| crate | F1 落地的真实内容 | 规范来源 |
|---|---|---|
| kernel | `error`：十一类 L1 分类 + 22 个 L2 稳定码 + `DomainError`/`DomainResult`/`to_external()` | MLT-14-01 §9.3 / ARCH-014 §8.3 / ADR-002 |
| model | `layer`：`ModelLayer` 四层级（与 `ModelType` 正交，Project Instance 不入内） | IMPL-04 §6 |
| schema | `validation`：`Severity` 三值 + `ValidationStatus` 四态 + `is_passed()` 不变式 | IMPL-05 §9.2 |
| repository | `state`：修订三态（仅 PREPARED 可提交）+ `recover()` 三分支 | ADR-004 §3/§5 |
| capability | `status`：执行状态十一态 + 迁移表 + 终态锁定 `ensure_transition()` | ARCH-014 §8.1 / ADR-010 |
| storage-sqlite | `pragma`：PRAGMA 基线与施加顺序（busy_timeout 先于 journal_mode） | ADR-004 §6 |
| application | `error`：`ApplicationError` 包络，保留领域分类 + 用例上下文 | ADR-005 |
| runtime | `config`：`RuntimeConfig` 数据目录布局与校验（`repo.db` + `content/`） | ADR-014 |

`architecture.rs` 的 `every_member_crate_carries_real_responsibility` 把这条纪律自动化：
每个 crate 必须有 `.rs` 源文件、`src/lib.rs` 必须同时含 `## 职责`、`## 非职责`、`pub mod `。
只写 `//!` 注释不设模块的 crate 无法通过。

## 5. 门禁与 CI

`scripts/check.sh` 六步（fmt → clippy `-D warnings` → test → check → doc → deps-check）是
CI 的唯一实现，`.github/workflows/ci.yml` 只调用它。
当前仓库 `git remote -v` 为空，workflow 已就位但**未激活**，可重复性由本地脚本保证——
该事实必须随每次验收一起记录，不得声称 CI 通过。

## 6. 后续子阶段的接线点

| 子阶段 | 在此骨架上新增 |
|---|---|
| F2 | `kernel/{identity,value,event,context}`；`value/canonical.rs` 落实 ADR-017 口径 |
| F3 | `model/{identity,content,revision,version,baseline,lifecycle}` |
| F4 | `schema/{definition,types,resolver,parser,validation,serialization}` 六模块 |
| F5 | `repository/ports` + `storage-sqlite/{adapter,content_store,migrations,backup}` + `rusqlite` 依赖 |
| F6 | `capability/{definition,identity,registry,discovery,handler,executor,execution,idempotency,error,status,permission}`（11 个模块，比初稿多 `identity`/`error`/`permission`，并把 `status` 从「十一态冻结内容」升为独立可断言模块）+ `runtime/capability/{handler_resolver,execution_coordinator,contract_validator}` + `application/capability/{registration,discovery,execution}_service` + `repository` 第 11 端口 `CapabilityRegistryRepository` + `storage-sqlite/registry_store` |
| F7 | `examples/taskflow` 从 `exclude` 移入 `members`，落地为**只依赖 `modlattice_*` 的独立 bin+lib crate**：`schemas/{project,task}.schema.json` 两份 SchemaContract + `src/{domain,application,capabilities}` 三层 + `src/{lib,schemas,support,error}.rs` + `tests/{golden_project,domain_rules_beyond_schema}.rs`（14 + 10 例）+ `deps-check.py` 两条新反向禁令 |

初稿（F1 时写下的本表）与落地实况的三处差异，已于 F6/F7 修正而非静默覆盖：

1. **`runtime` 多出第三个能力模块** `contract_validator.rs`。它是 ADR-018 预留的契约校验接入点（`ContractValidator` 端口 + `SchemaContractValidator` 委托 `modlattice-schema::JsonSchemaValidator`）：端口留在装配层、实现体仍属 schema，不违反 IMPL-02 §4.8（runtime 不得成为业务集中地）与 ADR-018 的归属裁决——该偏离由 §3 末尾的补充断言 `runtime_does_not_host_schema_execution_components` 双向守住（一面禁目录出现，一面要求它确实存在于 schema）。代价是 `serde_json` 成为 runtime 的正式外部依赖（端口签名即为 `&serde_json::Value`）。
2. **`capability` 侧新增两个文件同时引入了第 11 个仓储端口**。IMPL-07 §15 P0-11 要求能力注册表可持久化，而 §3 禁令 2/6 禁止 `capability` 直接碰 SQL、禁止 repository 反过来依赖 adapter，故注册表端口照 F5 惯例落在 `modlattice-repository`（签名只出领域类型）、adapter 落在 `storage-sqlite`；`modlattice-capability` 自身仍零基础设施依赖。
3. **F7 行原本只写「移入 members，附 GP-01~GP-10」，落地后需要三处补记**（详见 `examples/README.md`）：① 除 GP 套件外另建 `domain_rules_beyond_schema.rs`，因为「领域规则不能仅靠 JSON Schema 表达」本身是要被验证的目标，只写 GP 断言无法区分「规则真在工作」与「规则被结构层顺便拦住」；② 除 `main.rs` 外另有 `src/lib.rs`，因为 bin 的符号不被集成测试链接，夹具必须走库面；③ 移入 members 后 `deps-check.py` **新增两条反向断言**（核心 crate 不得依赖 `taskflow`；`taskflow` 必须在 members 内，否则 GP 测试会被静默跳过而门禁依旧全绿）——本文初稿曾断言「不会新增反向禁令」，已被 F7 实况推翻。

新增模块时必须同步三处：crate 的 `lib.rs` 职责表 + 本文 §4 的真实内容表 +
（若引入新第三方依赖）`Cargo.toml` 的 `[workspace.dependencies]` 与 `deps-check.py` 的禁词表。
