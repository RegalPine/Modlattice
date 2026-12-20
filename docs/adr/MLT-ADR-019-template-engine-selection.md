# MLT-ADR-019：Template Engine 选型

| 字段 | 值 |
|---|---|
| ADR ID | MLT-ADR-019 |
| Title | Template Engine 选型（minijinja） |
| Status | ACCEPTED |
| 决策负责人 | 阶段 4 实施团队 |
| 日期 | 阶段 4 完成时 |
| 关联规范 | MLT-ARCH-009 §5、MLT-08-03、ADR-008 |
| 取代 ADR | ADR-008 Decision 1/2 的引擎选型部分 |

## Context

ADR-008 在阶段 0 预研了三种模板引擎（minijinja、handlebars、tera），因当时缺乏 Mapping/生成引擎证据而 DEFERRED。阶段 4 完成了完整的 `modlattice-generation` crate，包含 `TemplateEngine` trait 抽象与 MiniJinja 适配器实现，现具备充分证据做出正式决策。

## Decision Drivers

- **确定性渲染**（ADR-008 Decision 1）：同输入字节一致输出。
- **引擎可替换**（ADR-008 Decision 2）：经 `TemplateEngine` trait 抽象。
- **依赖最薄**：minijinja 依赖树 9 节点，冷编译 7s/107MiB。
- **无状态渲染**：每次渲染独立上下文，不共享可变状态。
- **不转义**：生成代码不需要 HTML 转义，minijinja 默认不转义。
- **keep_trailing_newline**：需显式配置保留末尾换行。

## Decision

选择 **minijinja 2.x** 作为首期模板引擎。

### 理由

1. 依赖最薄（9 节点 vs handlebars 36 / tera 58），冷编译最快。
2. 默认不做 HTML 转义，适合代码生成场景。
3. Jinja 语法与模型驱动模板设计对齐。
4. 无状态渲染性能最优（1000 项 ~540µs）。
5. 经 `TemplateEngine` trait 抽象，未来可无痛替换。

### 约束

- `keep_trailing_newline = true` 必须显式配置。
- 不注册自定义过滤器（保持确定性）。
- 引擎实例无状态，不缓存渲染上下文。

## Consequences

- `modlattice-generation` 依赖 `minijinja 2`（features: builtins, json）。
- `TemplateEngine` trait 保持可替换性，切换引擎只需新增适配器。
- 首期不支持自定义 Jinja 过滤器（避免不确定性来源）。
