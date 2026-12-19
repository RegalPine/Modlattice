# 根 `tests/` 是挂载点说明，不是测试目录

**这是一个陷阱记录。** MLT-IMPL-01 §5.1 要求存在 `tests/architecture`、`tests/integration`、
`tests/golden-project` 三类测试。但本 workspace 是 **virtual workspace（无 root package）**，
根目录的 `tests/` 不属于任何 package，`cargo test --workspace` **不会执行**其中的任何文件。
把测试写在这里只会得到「全绿但零用例」的假证据。

因此根 `tests/` 只保留本说明，三类测试实际挂载到成员 crate：

| IMPL-01 §5.1 要求的目录 | 实际物理位置 | 归属 crate |
|---|---|---|
| `tests/architecture*` | `crates/modlattice-runtime/tests/architecture.rs` | modlattice-runtime |
| `tests/integration*` | `crates/modlattice-runtime/tests/integration.rs`（F6 落地，经三个应用服务走真实 SQLite） | modlattice-runtime |
|  | `crates/modlattice-runtime/tests/contract_validation.rs`（F6 落地，能力契约判定的引擎差分证据） | modlattice-runtime |
|  | `crates/modlattice-storage-sqlite/tests/*.rs`（F5 落地 PRAGMA/迁移/恢复，F6 增 `sqlite_capability_registry.rs`） | modlattice-storage-sqlite |
| `tests/golden-project*` | `examples/taskflow/tests/golden_project.rs`（F7 落地，GP-01~GP-10 + 3 条边界补强 = 14 例） | taskflow 示例 |
|  | `examples/taskflow/tests/domain_rules_beyond_schema.rs`（F7 落地，IMPL-08 §3.3 七条规则的差分层证据 = 10 例） | taskflow 示例 |
| 端口一致性 conformance | `crates/modlattice-repository/tests/conformance.rs`（F5 落地，供 adapter 复用） | modlattice-repository |

选 `modlattice-runtime` 作为 architecture 测试宿主的理由：它是唯一被允许看见全部 crate 的
装配层（IMPL-02 §5.2 依赖矩阵末行），架构断言所需的信息面最全，且不会因为测试而给
领域 crate 增加 dev-dependency。

新增测试文件时：**不要**在本目录创建 `.rs`。若确实需要一个跨 crate 的集成测试宿主，
放在 `crates/modlattice-runtime/tests/` 下，并同步更新本表的映射关系与
`docs/testing/README.md` 的六层落位表（`docs/architecture/skeleton.md` §6 只在新增**模块**时回写）。
