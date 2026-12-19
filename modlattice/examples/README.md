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

## F7 落地时的形状

```text
examples/taskflow/
├── Cargo.toml                         # 加入 [workspace] members，从 exclude 移除
├── schemas/{project.schema.json,task.schema.json}
├── src/{domain,application,capabilities,main.rs}
└── tests/golden_project.rs            # GP-01~GP-10 逐条断言
```

`main.rs` 必须跑完整场景序列并把 Execution Record / ValidationResult / Evidence 摘要
打到 stdout，作为「真实运行」证据，而不仅是测试断言。

## 本目录当前的校验

`scripts/deps-check.py` 只遍历 workspace 成员 crate，`exclude` 出的 crate 不参与六条禁令
检查——taskflow 作为最外层入口本就允许依赖 `modlattice-runtime`（IMPL-02 §5.2 反向禁令
只约束 `modlattice-application`）。F7 加入 members 后，该 crate 会一并进入依赖面打印，
但不会新增反向禁令。
