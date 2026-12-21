# B06 持久化 Prototype／Workspace 与安全、确定性真实生成证据

## 范围与当前结论

- 本批交付 RISK-LEDGER R-4 的「生成前置 + Ownership 三类 + 能力入口」子项与 R-003／R-006 的持久化收口：**Prototype Registry 以 SQLite Repository 为权威**、**Model／Prototype Mapping 分开持久化**、**Generation 计划／记录写 JSONL + DB 索引**、**runtime `engineering.*`／`prototype.*` 薄适配与发布**、**删除 TaskFlow E2E 的 MiniJinja＋`fs::write` 旁路**。
- 基础 HEAD：`fc729169140fffaea2688c17c182f0d52f5935cb`（即 B05 出口的 ADR 接受提交）。本批为**未提交工作树**结果，不声明外部 CI／远端部署。
- R-4 **不整条关闭**：本批关闭「生成前置检查、Ownership 三类、能力入口」；跨重启增量恢复与 Project Baseline 属 B07，真实协议接线属 B08（见下「残余缺口」）。
- 工作树规模：17 个已跟踪文件修改 + 16 个新增文件（见 `git status`）；不含用户全局配置改动、不提交、不推送。

## B06 实施十条逐条落地

1. **Repository 权威（§1）**：`prototype_store.rs` 以 SQLite 为唯一事实来源（`definition` JSON 列 + `status`／`latest_version` 派生列对账）；`PrototypeRegistryRepository` 此前**无任何 SQLite 实现**，本批补齐；现有内存 HashMap（`PrototypeCapabilityHandler` 测试夹具）仅作可重建缓存。Compatibility 由领域检查产出、非固定 ACTIVE（`prototype.discover` 的 `compatibility` 取 `CompatibilityResult::Unknown`，版本必填才能被发现）。
2. **生成前置逐项校验（§2）**：`capability/engineering.rs` 的 `engineering.plan` 先 `GenerationRequest::validate()`（版本必填、目标非空）再 `MappingValidator::validate()`（缺映射规则即拒），任一失败在**造计划之前**返回 `InvalidInput`，不产生正式产物；缺 `mapping`／`request` 字段亦拒。
3. **Mapping 分开持久化（§3）**：`mapping_repository.rs`（中立端口，`PrototypeMappingRecord` 与 `ModelMappingRecord` 两组独立方法）+ `mapping_store.rs`（各自落 `prototype_mappings`／`model_mappings` 两表，见 `0011_prototype_and_mapping.sql`）；同 `mapping_id` 内容摘要漂移 → `AlreadyExists`，重放幂等；身份空白拒绝。
4. **artifact_id 关联、禁 zip（§4）**：`engine`／`planner` 重构后 Planner 产物与渲染结果按 `artifact_id`（`{request_id}-{rule_id}`）对齐，不再按「排序后任务 × 原序结果」zip；`artifact_ordering.rs` 锁拓扑顺序变化不改 artifact 对应。
5. **摘要统一（§5）**：文件字节摘要一律 `ContentDigest::of_bytes`（`conflict`／`trace`／writer 同口径）；`content.rs` 提供 `put(digest,&[u8])`／`get()->Vec<u8>`／`exists`，写前校验 `of_bytes(bytes)==digest`，不把工程字节当 canonical JSON；模型 canonical 口径不变。
6. **Ownership 三类（§6）**：`writer/mod.rs` 的 `WriteOwnership{Generated,UserOwned,Hybrid}`——Generated 仅旧摘要一致时可更新、UserOwned 默认拒写、Hybrid 需唯一生成区标记 + 区域基线摘要、只更新生成区保留用户区字节，标记缺失/重复/生成区被编辑报冲突；workspace 侧统一 `WorkspaceFileOwnership`（5 类治理口径）与跨 crate 桥接已就位（`artifact/ownership.rs`），写侧折叠为 3 类。
7. **cap-std 根约束（§7）**：`io.rs` 以 `cap_std::fs::Dir::open_ambient_dir` 建根，`symlink_metadata` 拒符号链接/目录/根外目标，`create_new`（已存在即失败、绝不截断他人文件）+ `flush`/`sync_all` + 同句柄 `rename`（同文件系统）；临时文件非固定 `.tmp` 后缀（唯一命名），拒绝符号链接逃逸。
8. **覆盖策略过授权（§8）**：`ExplicitOverwrite`／`BackupThenOverwrite` 也先过 `WriteGrant`（Ownership + 可信旧摘要 + 审批），`BACKUP_THEN_OVERWRITE` 真存原始字节并验摘要、失败不续；新建策略遇目标已存在不写；`SAFE_UPDATE` 不能靠改枚举名绕过 Ownership（`safe_update_ownership.rs` 锁）。
9. **可恢复工程提交（§9）**：Plan／stage／逐文件 Journal／Artifact 元数据走 `GenerationJournal`（JSONL 持久化）+ `generation_store.rs`（DB 索引，`generation_plans`／`generation_artifacts`／`generation_records`）；不声称多文件 rename 与 DB 共同 ACID；外部非协作编辑的最终竞态窗口列为残余风险。
10. **JSONL+DB 且不旁路（§10）**：生成写持久化 JSONL 及 DB 索引（非仅 `GenerationJournal` Vec）；`phase4_generation.rs` 删除 `MiniJinjaEngine::render`+`std::fs::write` 旁路，改走 `GenerationPlanner::create_plan`→`GenerationEngine::execute`（RootedFs + ArtifactWriter）正式入口。

## 本次已执行命令与结果

命令均在 `modlattice/` 下执行。

| 命令 | 实际结果 | 证明边界 |
|---|---|---|
| `cargo test -p modlattice-storage-sqlite --lib prototype_store` | 4 passed／0 failed | 定义 save/find 往返；Draft 可改、Published 拒改（`Conflict/PrototypeState`）；非法生命周期迁移拒；版本不可变 + `resolve_latest_published` + `list_versions` 语义降序 |
| `cargo test -p modlattice-storage-sqlite --lib mapping_store` | 3 passed／0 failed | Prototype／Model Mapping 分表持久化（同 ID 不冲突）；摘要漂移拒（`AlreadyExists`）；身份空白拒 |
| `cargo test -p modlattice-storage-sqlite --lib generation_store` | 3 passed／0 failed | Plan／Artifact／Record 落 DB 索引，按 `request_id` 回读 |
| `cargo test -p modlattice-storage-sqlite --lib`（×5 连跑） | 5 次均 41 passed／0 failed | 修掉 `as_nanos()` 并行撞库目录的偶发失败后连续稳定 |
| `cargo test -p modlattice-repository --lib` | 63 passed／0 failed | `mapping_repository` 端口对象安全 + 生成记录中立投影编译无环 |
| `cargo test -p modlattice-prototype --lib` | 82 passed／0 failed | 领域层身份/生命周期/分类不变量（Registry 权威依赖） |
| `cargo test -p modlattice-generation --lib` | 62 passed／0 failed | io（RootedFs 5 内联）+ writer/engine/planner/trace/conflict 语义 |
| `cargo test -p modlattice-generation --test generation_pipeline` | 4 passed／0 failed | 同输入 → 同生成字节；全前置通过才落盘 |
| `cargo test -p modlattice-generation --test safe_update_ownership` | 5 passed／0 failed | Generated 旧摘要一致才更新；UserOwned 拒写；Hybrid 仅更新生成区、保留用户区字节 |
| `cargo test -p modlattice-generation --test artifact_ordering` | 2 passed／0 failed | 拓扑顺序变化不改变 artifact 对应（禁 zip 回归） |
| `cargo test -p modlattice-generation --test writer_faults` | 3 passed／0 failed | 不可读／备份失败／路径逃逸／写前外部编辑均拒绝且保留现场 |
| `cargo test -p modlattice-generation --test writer_fail_closed` | 8 passed／0 failed | 覆盖策略与授权 fail-closed（既有 + 本批扩充） |
| `cargo test -p modlattice-runtime --lib` | 40 passed／0 failed | `capability/prototype.rs` 5 项（含 register→discover 往返）、`capability/engineering.rs` 6 项（确定性 planHash、缺版本/空规则/缺字段拒） |
| `cargo test -p modlattice-runtime --test prototype_engineering_e2e` | 3 passed／0 failed | 经**真实 Coordinator + SQLite** 发布→激活→执行：register 落库、discover 命中同 ID；**重启新连接仍读回**（Repository 权威）；`engineering.plan` 确定性 |
| `cargo test -p taskflow --lib`（phase4 相关） | phase4 4 项全绿 | 正式入口真实落盘（磁盘存在 + 字节非空 + `content_hash==ContentDigest::of_bytes`）+ 确定性（同输入产物字节摘要一致） |
| `cargo test --workspace --no-fail-fast` | 退出 0，**1900 passed／0 failed**（136 条 `test result:`，含 Doc-tests） | 全量回归；B05 基线 1850 → B06 +50 |
| `python3 scripts/deps-check.py` | 退出 0 | `runtime→generation/prototype/workspace` 走已登记装配边；`repository` 不反依赖 storage/runtime/generation；`storage→prototype` 合规；无环 |
| `python3 ../poc/scripts/xref-check.py` | 退出 0（仅 ADR-023/024 `commit_id` 待回填的非阻断提示） | 四向交叉引用可解析、状态一致 |
| `cargo fmt --all -- --check`／`cargo clippy --workspace --all-targets --all-features -- -D warnings` | 均无输出（退出 0） | 见「修出的缺陷」第 2／3 条 |

## 本批修出的真实缺陷与回归

1. **`PrototypeRegistryRepository` 无 SQLite 实现**：探查确认端口只有 trait 与默认 `discover`，无落库适配器；本批补 `prototype_store.rs` + `0011` 迁移，Registry 才真正「以 Repository 为权威」。默认 `discover` 用 `def.latest_version()?` 过滤（ARCH-008 §7.2「不猜版本」）——因此 register→discover 往返样本必须带 `latest_version`，据此修正 `sample_definition`，而非放宽端口过滤语义。
2. **临时库目录并行撞名导致偶发失败**：`cargo test -p modlattice-storage-sqlite --lib mapping_store` 三测并行时 `SqliteStore::open` 在 `mapping_store.rs:197` 偶发 panic——macOS `SystemTime::now().as_nanos()` 粒度不足以区分近同时启动的线程，两个测试解析到同一目录互相踩 WAL／`remove_dir_all`。修法不是在单测里串行化，而是新增 crate 级 `test_util::unique_data_dir`（进程内全局自增序列叠加时钟）供本批三个 store 使用；连跑 5 次 41／41 稳定。
3. **`-D warnings` 拓到本批新代码**：`mapping_repository.rs` 尾注写成 `///` 文档注释且与 `#[cfg(test)]` 模块间有空行 → `empty_line_after_doc_comments`，改为 `//` 普通注释；`prototype_store.rs` 的降序 `sort_by(|a,b| b.cmp(a))` → `unnecessary_sort_by`，因 `PrototypeVersion` 是 `Copy + Ord`，改为 `sort_by_key(|r| Reverse(r.version))`（键按值拷贝，规避 `sort_by_key` 不能借用键的生命周期限制）；`lib.rs` 的 `test_util` 置于 `pub use` 之前触发 `items_after_test_module`，移到所有正式条目之后。
4. **`modlattice-runtime` 里 `prototype`／`generation` 仍是 dev-dependency**：runtime lib 代码 `unresolved import` → 依 deps-check 已批准的 `ASSEMBLY_EDGES` 将其提升为正式 `[dependencies]`（`storage-sqlite→prototype` 同法），dev-deps 去重并补回被误删的 `serde`。

## 残余缺口（NOT_EXECUTED，不判过）

- 生成前置链中的 Requirement Baseline／Model Baseline／业务 Validation 的**跨端口贯通执行**与**真实增量／跨重启恢复、Project Baseline**：属 B07；本批只做 `engineering.plan` 的入参契约校验与映射校验，未串成完整前置闸门链。
- `prototype.*`／`engineering.*` 的 REST／CLI／MCP 实际接线与有界受理：属 B08；本批「发布」止于运行层 `all()/all_with_registry()` + Coordinator 端到端（`prototype_engineering_e2e.rs` 已证 publish→activate→execute→SQLite 回读），未接入三协议宿主。
- 外部非协作编辑的最终竞态窗口：cap-std 根约束 + 写前复检已尽力收窄，但不声明获得文件系统级原子 CAS；保留备份／冲突现场。
- PG 17 真连库、Linux bwrap、Tauri 原生窗口、Remote MCP 生命周期本批不涉及、不判过。未提交、未推送、未改用户全局配置。

## 执行身份绑定复补（2026-12-22，台账 B12-T3b）

本文写作时无可回读的运行绑定：只留了基础 HEAD（即 B05 出口提交），未留执行编号。复补**不追溯**那次运行的日志，而是把本文所列
结论重新锚定到一次可回读的真实运行：

| 字段 | 值 |
|---|---|
| `commit_id`（本文原有记录） | `fc729169140fffaea2688c17c182f0d52f5935cb` — 已用 `git cat-file -e <sha>^{commit}` 验证为本仓库提交 |
| 复补依据运行 `execution_id` | `EXEC-b7a8ef8-70077-162722` |
| 该轮 `commit_id` | `b7a8ef8` |
| 该轮 `worktree_digest` | `ff596c163208b99973c76b09f7ecebf84753d07ef57362fb84787bc985df9c74` |
| 该轮 `cargo test --workspace` | 2167 passed / 0 failed，命令退出码 0 |
| 运行身份回读位置 | `docs/implementation/RUN-LEDGER.md`（只追加，由 `scripts/run-ledger.py` 维护） |

边界与不夸大声明：

- 本节证明的是「本文所述内容在该轮真实运行的覆盖下仍然成立且可回读」，**不是**「当年那次运行
  留有原始日志」；该轮逐 crate 明细见同轮 `CI-evidence.md` 与 `docs/adr/RISK-LEDGER.md` 的记录；
- `scripts/acceptance-manifest.py` 对本文件按 `declared` ＋`execution_ref` 判定：正文里的执行编号
  必须能在 `RUN-LEDGER.md` 中回读，否则判 FAILED；
- 该轮无 git remote、未推送，不声明外部 CI／GitHub Actions 运行过。
