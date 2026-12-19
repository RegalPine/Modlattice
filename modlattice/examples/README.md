# `examples/` 交付入口

阶段 1 的交付入口是 `examples/taskflow` —— 一个**独立 bin crate**，只依赖 `modlattice_*`
产品 crate（MLT-IMPL-08）。不建 `modlattice-cli` / `modlattice-server`：二者属 P1
（IMPL-02 §14），且不在 IMPL-08 §2.2 的阶段 1 范围内。

## 为什么 F1 不创建它

根 `Cargo.toml` 当前把 `examples/taskflow` 写在 `[workspace] exclude` 中。原因：
MLT-IMPL-02 §13 明令禁止「只有空 `lib.rs`/`main.rs` 的占位 Crate」，
而 taskflow 的真实内容（Project/Task 领域对象、Schema、七个应用用例、十项能力、
GP-01~GP-10 断言）在 F7 才存在。F1 建空壳会同时违反 §13 与「文件已创建 ≠ 功能完成」的
状态推进铁律。

## F7 已落地的形状（与实际目录一致，非计划图）

```text
examples/taskflow/
├── Cargo.toml                         # 已在 [workspace] members 内，exclude 已移除
├── schemas/{project,task}.schema.json # SchemaContract 契约文档（非裸 JSON Schema）
├── src/lib.rs                         # 供测试复用的库面
├── src/domain/{identity,project,task,rules}.rs
├── src/application/{services,assets,resolution}.rs
├── src/capabilities/mod.rs             # 十项 Definition/契约/Handler + TaskFlowRuntime
├── src/{schemas,error,support,main}.rs # main = bin `taskflow-golden-project`
└── tests/{golden_project,domain_rules_beyond_schema}.rs
```

与初稿的两处差异（已于 F7 修正而非静默覆盖）：

1. **不止 `tests/golden_project.rs` 一个测试文件**。IMPL-08 §3.3 的七条领域规则必须
   落在 Semantic/Reference 层，而“不能仅靠 JSON Schema 表达”是一个**本身需要被验证的目标**；
   只写 GP 断言无法区分「规则真在工作」与「规则被结构层顺便拦住了」，故另建
   `domain_rules_beyond_schema.rs` 10 例做差分 + 反空转对照。
2. **额外有 `src/lib.rs`**：GP 用例与差分用例需复用夹具与装载入口，全靠 `main.rs`
   不可达（bin 的符号不被集成测试链接）；不拆 lib 就只能把夹具拷到测试里重复一份。

`main.rs`（bin `taskflow-golden-project`）跑完整场景序列并把 Execution Record /
ValidationResult / Evidence 摘要打到 stdout，作为「真实运行」证据而不仅是测试断言：

```bash
cargo run -p taskflow --bin taskflow-golden-project /tmp/taskflow-golden
```

## 本目录现在的校验

`scripts/deps-check.py` 只遍历 workspace 成员 crate，F1~F6 期间 `taskflow` 被 `exclude`，
因此完全不进入检查面。F7 把它移入 `members` 后，除依赖面打印之外**确实新增了两条反向断言**
（本文初稿写的「不会新增反向禁令」已被 F7 推翻）：

1. **任何核心 crate 不得依赖 `taskflow`**（IMPL-08 §505「TaskFlow 业务类型不得进核心 crate」）。
   仅靠约定拦不住一个 `modlattice-model` 里新增的 `taskflow.*` 匹配分支，所以把
   「示例不污染核心」从注释升级为可跑门禁。taskflow 作为最外层入口仍允许依赖
   `modlattice-runtime`（IMPL-02 §5.2 的反向禁令只约束 `modlattice-application`）。
2. **`taskflow` 必须留在 `members` 内**。否则 `cargo test --workspace` 会静默跳过全部
   Golden Project 用例而门禁依旧全绿——这是 F1 把目录放进 `exclude` 时就埋下的脱钩风险。

示例 crate 的第三方依赖白名单仅 `serde`/`serde_json`/`thiserror`，由同一脚本校验。
