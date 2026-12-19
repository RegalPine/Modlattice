# MLT-15-04 Prototype、工程生成与扩展体系测试规范

- **规范编号**：MLT-15-04
- **规范名称**：Prototype、工程生成与扩展体系测试规范
- **所属系列**：MLT-15 测试、质量与交付规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 中 Prototype、Model Mapping、工程模板、Generation Engine、Project Instance 和 Extension System 的测试要求。

核心目标：

1. 验证 Prototype 定义和 Manifest 的正确性。
2. 验证 Prototype 与技术栈配置之间的一致性。
3. 验证模型到工程结构的映射正确性。
4. 验证模板解析、渲染和文件生成。
5. 验证工程生成的确定性与可复现性。
6. 验证生成结果的结构、语义和可执行性。
7. 验证增量生成和工程差异管理。
8. 验证用户代码、手工修改和受保护文件不会被意外覆盖。
9. 验证扩展机制的兼容性、隔离性和安全性。
10. 建立 Prototype 和 Generator 的自动化回归体系。

## 2. 测试范围与边界

### 2.1 测试对象

| 领域 | 测试对象 | 依据规范 |
|---|---|---|
| Prototype | Manifest、Technology Profile | MLT-08 |
| Prototype | Dependency、Extension Point | MLT-08 |
| Mapping | Model Mapping、Prototype Mapping | MLT-07、MLT-08 |
| Template | File Template、Configuration Template | MLT-08 |
| Generation | Generation Plan、Generation Engine | MLT-08 |
| Project | Project Structure、Generated Artifact | MLT-09 |
| Evolution | Incremental Generation、Change Set | MLT-09 |
| Extension | Extension Manifest、Registry、Runtime | MLT-14 |
| Verification | Build、Test、Runtime Verification | MLT-09 |
| Governance | Version、Permission、Audit | MLT-11 |

### 2.2 与其他规范的边界

- MLT-07：定义模型验证和转换规则；本篇测试这些能力在 Prototype 和工程生成场景中的正确性。
- MLT-08：定义 Prototype 和生成引擎的业务规则；本篇验证其实现。
- MLT-09：定义工程生命周期和增量演进；本篇测试生命周期和演进机制。
- MLT-14：定义扩展契约；本篇测试扩展实现、兼容性和运行行为。
- MLT-15-05：负责 CI、质量门禁和发布交付的整体流程。

## 3. 总体测试体系

### 3.1 测试分层

| 层级 | 测试类型 | 测试内容 |
|---|---|---|
| P1 | Prototype Unit Test | Manifest、配置和规则 |
| P2 | Mapping Test | 模型映射与语义转换 |
| P3 | Template Test | 模板解析和渲染 |
| P4 | Generator Component Test | 生成计划和文件生成 |
| P5 | Project Integration Test | 完整工程生成 |
| P6 | Build & Runtime Test | 构建、测试和运行 |
| P7 | Evolution Test | 增量生成和工程同步 |
| P8 | Extension Test | 扩展加载、执行和兼容性 |

### 3.2 测试类型

必须覆盖：

- Functional Test。
- Structural Test。
- Semantic Test。
- Determinism Test。
- Reproducibility Test。
- Compatibility Test。
- Regression Test。
- Security Test。
- Performance Test。
- Failure Recovery Test。

### 3.3 测试执行模式

支持：

- 单元测试。
- 组件测试。
- 集成测试。
- Golden Project 测试。
- 完整工程端到端测试。
- 多版本兼容性测试。
- 真实构建和运行测试。

## 4. Prototype Manifest 测试

### 4.1 Manifest 结构

测试 Manifest 是否包含必要定义：

- Prototype ID。
- Name。
- Version。
- Description。
- Technology Profile。
- Compatibility。
- Dependencies。
- Mapping References。
- Template References。
- Generation Rules。
- Extension Points。
- Validation Rules。
- Build Profile。
- Test Profile。
- Runtime Profile。

### 4.2 Schema 验证

测试：

- 必填字段。
- 字段类型。
- 字段格式。
- 枚举约束。
- 字段范围。
- 未知字段。
- 版本兼容性。
- 引用完整性。

### 4.3 Manifest 语义验证

结构合法不代表 Prototype 可执行。

还必须验证：

- 引用的 Mapping 存在。
- 引用的模板存在。
- 依赖定义完整。
- 技术栈配置一致。
- 生成规则可解析。
- 扩展点定义有效。
- 验证规则可执行。

### 4.4 Manifest 版本

测试：

- Prototype Version。
- Manifest Schema Version。
- Compatibility Range。
- Deprecated Definition。
- Breaking Change。
- Version Resolution。

### 4.5 Prototype Registry

测试：

- Prototype 注册。
- 查询。
- 版本检索。
- 状态变更。
- 禁用。
- 删除。
- 重复注册。
- 冲突检测。

### 4.6 Prototype 完整性

必须验证 Prototype 依赖资产完整、引用有效，不能将缺少关键模板或 Mapping 的 Prototype 标记为可用。

## 5. Technology Profile 测试

### 5.1 技术栈定义

验证：

- Language。
- Runtime。
- Framework。
- Build Tool。
- Package Manager。
- Dependency Version。
- Platform。
- Environment Requirement。

### 5.2 技术兼容性

测试：

- Language 与 Runtime 兼容。
- Framework 与 Runtime 兼容。
- Build Tool 与项目结构兼容。
- Dependency 版本冲突。
- 不支持的版本拒绝。
- 平台限制识别。

### 5.3 依赖解析

验证：

- 直接依赖。
- 间接依赖。
- 版本范围。
- 冲突版本。
- 可选依赖。
- 锁定文件。
- 依赖来源。

### 5.4 依赖可用性

测试：

- 依赖不存在。
- 仓库不可用。
- 版本无法解析。
- 下载失败。
- 校验失败。
- 依赖完整性异常。

### 5.5 技术栈升级

测试 Prototype 升级后的兼容性，包括：

- 运行时升级。
- Framework 升级。
- Build Tool 升级。
- Dependency 升级。
- 配置格式变化。

不得仅凭版本号升高就判定兼容。

## 6. Model Mapping 测试

### 6.1 Mapping 类型

分别测试：

- Model Mapping。
- Prototype Mapping。
- Field Mapping。
- Relationship Mapping。
- Constraint Mapping。
- Artifact Mapping。

### 6.2 Mapping Definition

测试：

- Source Model Type。
- Target Model Type。
- Source Element。
- Target Element。
- Mapping Rule。
- Transformation Rule。
- Condition。
- Cardinality。
- Version Constraint。

### 6.3 映射完整性

验证：

- 必需元素均有映射。
- 未知元素被识别。
- 必需关系未丢失。
- 约束得到正确处理。
- 不支持的模型元素得到明确错误。

### 6.4 映射正确性

使用固定模型输入和预期映射结果进行断言。

验证：

- 元素身份映射。
- 属性映射。
- 关系映射。
- 类型映射。
- 约束映射。
- 默认值处理。

### 6.5 语义保持

Mapping 不应静默丢弃关键语义。

如果目标工程技术栈无法表达某个模型约束，必须：

- 报告语义损失。
- 记录无法映射的元素。
- 提供明确降级策略。
- 在需要时阻止生成。

### 6.6 Mapping Determinism

相同输入、相同规则和相同配置必须产生一致映射结果。

### 6.7 Mapping Version Compatibility

测试：

- Source Model Version。
- Mapping Version。
- Target Profile Version。
- 不兼容组合。
- 兼容升级。
- 规则废弃。

## 7. 模板解析与渲染测试

### 7.1 Template Types

覆盖：

- Source File Template。
- Configuration Template。
- Build Template。
- Test Template。
- Documentation Template。
- Directory Template。

### 7.2 Template Parsing

测试：

- 语法正确。
- 变量引用。
- 条件表达式。
- 循环结构。
- 模板引用。
- 模板继承或组合。
- 非法语法。

### 7.3 Template Rendering

验证：

- 变量替换。
- 默认值。
- 条件分支。
- 集合迭代。
- 转义。
- 编码。
- 文件路径。
- 文件名生成。

### 7.4 Missing Variable

缺少必需变量时必须产生明确错误。

不得静默生成包含未解析占位符的正式工程文件。

### 7.5 Template Security

测试：

- 路径穿越。
- 非授权文件访问。
- 未授权命令执行。
- 恶意模板表达式。
- 无限循环。
- 资源耗尽。
- 不可信模板输入。

### 7.6 Template Composition

测试多个模板组合时的：

- 引用关系。
- 优先级。
- 命名冲突。
- 文件冲突。
- 变量覆盖。
- 组合顺序。

### 7.7 Golden Template

关键模板必须维护 Golden Output。

模板修改后应比较输出差异，并识别非预期变化。

## 8. Generation Plan 测试

### 8.1 Generation Plan

验证：

- Source Model。
- Model Version。
- Prototype。
- Prototype Version。
- Mapping Version。
- Generation Configuration。
- Target Directory。
- Output Scope。
- Generation Mode。

### 8.2 Plan Validation

测试：

- 模型有效性。
- Prototype 可用性。
- Mapping 完整性。
- 依赖解析。
- 目标路径。
- 权限。
- 文件冲突。
- 配置完整性。

### 8.3 Plan Determinism

相同输入资产和配置必须生成等价 Generation Plan。

### 8.4 Plan Preview

验证 Preview 能够准确展示：

- 新建文件。
- 更新文件。
- 删除候选文件。
- 保留文件。
- 冲突文件。
- 生成依赖。
- 预计执行步骤。

Preview 不得将未经授权的文件删除或覆盖伪装成普通更新。

### 8.5 Plan Approval

高风险生成操作必须测试审批流程，包括：

- 审批对象绑定。
- Plan Version。
- 审批过期。
- 审批撤销。
- Plan 变化后重新审批。

## 9. Generation Engine 测试

### 9.1 核心能力

测试：

- Generation Plan 读取。
- 模型加载。
- Prototype 加载。
- Mapping 执行。
- 模板渲染。
- 文件写入。
- 文件清单生成。
- 执行结果记录。

### 9.2 文件生成

验证：

- 路径正确。
- 内容正确。
- 编码正确。
- 文件权限合理。
- 目录结构正确。
- 文件数量符合预期。

### 9.3 路径安全

测试：

- 目标目录边界。
- 相对路径解析。
- 绝对路径限制。
- 路径穿越。
- 符号链接。
- 非法文件名。
- 保留系统目录。

### 9.4 原子性

对于支持事务式生成的操作，应验证：

- 失败时不产生半完成结果。
- 临时文件正确清理。
- 最终目录状态可识别。
- 失败结果可以恢复或安全重试。

对于无法提供完整文件系统原子性的操作，必须定义恢复策略。

### 9.5 生成失败

模拟：

- 磁盘空间不足。
- 文件写入失败。
- 模板错误。
- Mapping 错误。
- 依赖解析失败。
- 权限不足。
- 进程中断。

失败后不得将工程标记为成功生成。

## 10. Deterministic Generation 测试

### 10.1 核心原则

生成过程应尽可能具有确定性。

相同输入应产生相同逻辑工程结果。

### 10.2 固定输入

测试输入应固定：

- Model Version。
- Schema Version。
- Prototype Version。
- Mapping Version。
- Template Version。
- Generation Configuration。
- Dependency Lock。
- Generator Version。

### 10.3 输出比较

验证：

- 文件清单一致。
- 文件内容一致。
- 目录结构一致。
- 配置一致。
- 依赖锁定结果一致。

### 10.4 非确定性因素

对以下因素必须进行控制或显式记录：

- 时间戳。
- 随机 ID。
- 环境变量。
- 操作系统差异。
- 文件系统排序。
- 外部依赖版本。
- 工具链版本。

### 10.5 Canonical Output

可采用规范化输出比较：

- 统一文本编码。
- 统一换行符。
- 稳定排序。
- 规范化路径。
- 固定生成元数据格式。

规范化不得改变源文件真实语义。

### 10.6 Reproducibility

应支持根据历史 Generation Record 重新构建生成条件，并验证结果一致性。

## 11. Generated Project 测试

### 11.1 Project Structure

验证：

- 项目目录。
- 模块目录。
- 源代码目录。
- 配置目录。
- 测试目录。
- 构建文件。
- 文档文件。

### 11.2 Artifact Integrity

每个生成文件应能够关联：

- Project ID。
- Generation ID。
- Prototype ID。
- Prototype Version。
- Model Reference。
- Mapping Reference。
- Template Reference。

### 11.3 Source Code Validation

测试：

- 语法合法。
- 类型正确。
- 必需声明存在。
- 引用有效。
- 命名符合规则。
- 模块依赖正确。

### 11.4 Configuration Validation

验证：

- 配置格式。
- 必需参数。
- 默认值。
- 环境变量引用。
- Secret 引用。
- 配置版本。

### 11.5 Dependency Validation

验证：

- 依赖声明完整。
- 版本约束有效。
- 锁定文件存在。
- 冲突可识别。
- 不存在未声明的关键依赖。

### 11.6 Build Test

真实执行对应技术栈的构建工具。

测试：

- 依赖解析。
- 编译。
- 打包。
- 资源处理。
- 构建失败报告。

### 11.7 Runtime Test

对声明支持运行验证的 Prototype，执行：

- 启动。
- 健康检查。
- 核心入口。
- 关键 API 或功能。
- 正常关闭。

### 11.8 Test Project

生成工程必须能够执行其声明的测试配置。

不能仅凭文件生成成功就判定工程交付成功。

### 11.9 Project Baseline 测试

| 场景 | 预期 |
|---|---|
| 创建工程基线 | 固定工程修订、生成记录及适用的模型和原型版本 |
| 创建后继续修改工程 | 已有基线内容和摘要保持不变 |
| 比较两个基线 | 能定位新增、删除和变更的资产 |
| 恢复或重放基线 | 按声明的恢复策略执行，缺失输入时报告不可恢复原因 |
| 基线引用失效 | 明确报告缺失引用，不将结果标记为验证通过 |

测试报告须关联基线 ID、输入版本及执行证据。

## 12. Incremental Generation 测试

### 12.1 测试目标

验证模型变化后，Generation Engine 能够正确识别工程变化，并在保护人工代码的前提下更新工程。

### 12.2 Change Detection

测试：

- 新增模型元素。
- 修改模型属性。
- 删除模型元素。
- 修改关系。
- 修改约束。
- 修改 Mapping。
- 修改 Prototype。
- 修改模板。

### 12.3 Impact Analysis

验证影响分析能够识别：

- 新增文件。
- 修改文件。
- 删除候选文件。
- 依赖文件。
- 关联模块。
- 不受影响文件。

### 12.4 File Ownership

文件必须明确归属类型：

- Fully Generated。
- Generated With User Extension。
- User Managed。
- External Managed。
- Protected。

### 12.5 Update Strategy

根据文件归属采取不同更新策略：

| 文件类型 | 默认策略 |
|---|---|
| Fully Generated | 可按策略更新 |
| Generated With User Extension | 合并或冲突处理 |
| User Managed | 不自动覆盖 |
| External Managed | 按外部管理规则处理 |
| Protected | 禁止自动覆盖 |

### 12.6 User Modification Protection

测试：

- 手工修改生成文件。
- 修改用户管理文件。
- 修改受保护文件。
- 修改扩展区域。
- 删除生成文件。
- 重命名生成文件。

检测到人工修改时，不得在没有明确策略或授权的情况下静默覆盖。

### 12.7 Conflict Detection

验证：

- 模型变化与人工修改冲突。
- 模板变化与人工修改冲突。
- Prototype 升级冲突。
- 文件删除冲突。
- 路径冲突。

### 12.8 Conflict Resolution

支持：

- Accept Generated。
- Keep User Changes。
- Manual Merge。
- Skip File。
- Abort Generation。

必须记录冲突解决结果。

### 12.9 Incremental Consistency

增量生成后，应验证：

- 文件内容与目标模型一致。
- 未修改文件保持稳定。
- 用户代码未丢失。
- 工程结构完整。
- 构建和测试通过。

### 12.10 Idempotency

对同一模型版本和生成配置重复执行增量生成，不应持续产生无意义文件差异。

## 13. Prototype Compatibility 测试

### 13.1 Compatibility Matrix

建立：

- Prototype Version。
- Schema Version。
- Model Version。
- Mapping Version。
- Generator Version。
- Runtime Version。

之间的兼容性矩阵。

### 13.2 Compatibility Test

验证：

- 当前版本组合。
- 历史兼容组合。
- 不兼容组合。
- Deprecated 组合。
- 升级路径。

### 13.3 Cross-Platform

针对声明支持的平台验证：

- 文件路径。
- 编码。
- 构建工具。
- 运行环境。
- 文件权限。
- 平台依赖。

### 13.4 Cross-Technology

不同技术栈 Prototype 必须分别维护测试套件。

例如：

- Spring Boot API。
- React Web。
- Rust CLI。
- Rust + Tauri Desktop。
- MCP Server。

不应以某一种技术栈的测试通过代表所有 Prototype 兼容。

## 14. Extension System 测试

### 14.1 Extension Manifest

测试：

- Extension ID。
- Version。
- Extension Type。
- Compatibility。
- Dependencies。
- Entry Point。
- Permission Declaration。
- Configuration Schema。

### 14.2 Extension Registry

测试：

- 注册。
- 查询。
- 安装。
- 启用。
- 禁用。
- 卸载。
- 升级。
- 版本冲突。

### 14.3 Extension Lifecycle

验证：

- Install。
- Validate。
- Enable。
- Execute。
- Disable。
- Upgrade。
- Uninstall。

安装不得自动等同于启用。

### 14.4 Extension Contract

分别测试：

- Schema Extension。
- Modeling Extension。
- Mapping Extension。
- Prototype Extension。
- Generator Extension。
- Validation Extension。
- MCP Extension。
- Integration Extension。
- UI Extension。
- Workflow Extension。

### 14.5 Compatibility

测试：

- Core Version Compatibility。
- Extension API Compatibility。
- Schema Compatibility。
- Dependency Compatibility。
- Extension Upgrade。
- Extension Rollback。

### 14.6 Isolation

验证扩展不能：

- 未经授权修改核心领域数据。
- 绕过核心验证。
- 直接修改其他扩展私有状态。
- 访问未授权文件。
- 获取未授权 Secret。

### 14.7 Failure Isolation

扩展崩溃不得无条件导致核心系统崩溃。

测试：

- Extension Timeout。
- Extension Crash。
- Invalid Output。
- Resource Exhaustion。
- Dependency Failure。
- Disable Recovery。

### 14.8 Untrusted Extension

默认将第三方可执行扩展视为不可信组件。

验证：

- 权限声明。
- 授权执行。
- 沙箱隔离。
- 资源配额。
- 操作审计。
- 禁用和撤销。

### 14.9 Extension Conflict

测试：

- 相同扩展 ID。
- 版本冲突。
- 扩展点冲突。
- 依赖冲突。
- 注册名称冲突。
- 执行优先级冲突。

### 14.10 Extension Regression

扩展升级后必须运行：

- Extension Contract Test。
- Core Compatibility Test。
- Security Test。
- Integration Test。
- Regression Test。

## 15. Golden Project 与测试数据集

### 15.1 Golden Project

建立标准生成工程集合。

建议首期覆盖：

1. Spring Boot REST API。
2. Spring Boot DDD。
3. React + TypeScript Web Application。
4. Rust CLI。
5. Rust + Tauri Desktop。
6. MCP Server。
7. Full-stack Web Application。

### 15.2 Golden Project 内容

每个 Golden Project 应包含：

- Requirement Fixture。
- Model Fixture。
- Schema Fixture。
- Mapping Fixture。
- Prototype。
- Expected File Tree。
- Expected Artifact。
- Build Profile。
- Test Profile。
- Runtime Profile。

### 15.3 Golden Output

维护关键文件的预期输出。

输出变化必须能够关联到模型、模板、Mapping 或 Generator 的具体变化。

### 15.4 Regression Corpus

测试数据集应包含：

- 正常模型。
- 边界模型。
- 非法模型。
- 大规模模型。
- 多模块模型。
- 高复杂度关系模型。
- 冲突模型。
- 历史兼容模型。

### 15.5 Fixture Version

所有测试 Fixture 应版本化，并能够追踪其来源。

## 16. Performance 与可靠性测试

### 16.1 Performance

测试：

- Prototype Loading。
- Mapping Execution。
- Template Rendering。
- Generation Planning。
- File Generation。
- Incremental Diff。
- Extension Loading。

### 16.2 Scalability

测试：

- 大型模型。
- 大量模型元素。
- 大量模板。
- 大型项目目录。
- 多 Prototype 并发生成。
- 多扩展同时加载。

### 16.3 Reliability

测试：

- 磁盘空间不足。
- 文件锁竞争。
- 进程中断。
- 依赖服务不可用。
- 扩展异常。
- 构建失败。
- 生成恢复。

### 16.4 Resource Control

验证：

- 内存限制。
- CPU 使用限制。
- 文件数量限制。
- 文件大小限制。
- 执行时间限制。
- 并发生成限制。

### 16.5 Performance Baseline

性能指标应通过真实基准测试建立。

不设置缺乏测量依据的统一性能承诺。

## 17. 测试报告与质量证据

### 17.1 Generation Test Report

至少包含：

- Generation ID。
- Project ID。
- Model Version。
- Prototype Version。
- Mapping Version。
- Generator Version。
- Test Environment。
- File Result。
- Build Result。
- Test Result。
- Runtime Result。
- Failure Details。

### 17.2 Extension Test Report

至少包含：

- Extension ID。
- Extension Version。
- Core Version。
- Contract Result。
- Compatibility Result。
- Security Result。
- Integration Result。

### 17.3 Reproducibility Evidence

应保留：

- 输入资产引用。
- 版本清单。
- 生成配置。
- 依赖锁定信息。
- 生成文件清单。
- 测试结果。
- 失败和差异记录。

### 17.4 Evidence Integrity

测试报告必须绑定实际执行版本，不得将历史测试结果错误关联到新版本。

## 18. 质量门禁

### 18.1 Prototype Gate

必须验证：

- Manifest 合法。
- 依赖完整。
- Mapping 有效。
- 模板可解析。
- 兼容性声明有效。

### 18.2 Generator Gate

必须验证：

- Generation Plan 正确。
- 模板渲染成功。
- 文件路径安全。
- 输出结构正确。
- 确定性满足声明。

### 18.3 Project Gate

必须验证：

- 工程结构正确。
- 关键文件完整。
- 构建通过。
- 声明的测试通过。
- 运行验证通过或明确标记未执行。

### 18.4 Incremental Gate

必须验证：

- 变更检测正确。
- 人工修改受到保护。
- 冲突可识别。
- 增量结果一致。
- 无非预期文件删除。

### 18.5 Extension Gate

必须验证：

- 扩展契约通过。
- 兼容性通过。
- 权限边界有效。
- 隔离机制有效。
- 扩展失败不破坏核心服务。

### 18.6 Blocking Conditions

以下情况必须阻断：

- Prototype Manifest 不合法。
- 必需 Mapping 缺失。
- 关键模型语义被静默丢弃。
- 生成路径越界。
- 用户文件未经授权被覆盖。
- 生成结果无法构建且构建被声明为必需。
- 扩展越权访问核心资源。
- 生成结果与其记录的版本不一致。

## 19. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Manifest Test | Prototype Manifest 自动验证 |
| AC-02 | Prototype Registry Test | Prototype 注册和版本管理受到验证 |
| AC-03 | Technology Profile Test | 技术栈兼容性受到验证 |
| AC-04 | Dependency Test | 依赖解析和冲突受到验证 |
| AC-05 | Mapping Test | Model Mapping 和 Prototype Mapping 正确性受到验证 |
| AC-06 | Semantic Preservation | 关键模型语义损失能够识别 |
| AC-07 | Template Test | 模板解析和渲染受到验证 |
| AC-08 | Template Security | 模板安全边界受到验证 |
| AC-09 | Generation Plan Test | 生成计划能够独立验证 |
| AC-10 | Generator Test | 文件生成行为受到自动化测试 |
| AC-11 | Path Security | 生成路径安全受到验证 |
| AC-12 | Determinism Test | 生成确定性得到验证 |
| AC-13 | Reproducibility Test | 历史生成条件能够复现 |
| AC-14 | Structure Test | 工程结构和文件完整性受到验证 |
| AC-15 | Build Test | 声明支持的构建流程可自动验证 |
| AC-16 | Runtime Test | 声明支持的运行验证可以执行 |
| AC-17 | Incremental Test | 增量生成正确性受到验证 |
| AC-18 | User Code Protection | 人工代码和受保护文件不会被静默覆盖 |
| AC-19 | Conflict Test | 文件冲突可以识别和处理 |
| AC-20 | Compatibility Matrix | Prototype 兼容性矩阵得到维护 |
| AC-21 | Extension Contract Test | 扩展契约受到自动化验证 |
| AC-22 | Extension Isolation Test | 扩展隔离和权限边界受到验证 |
| AC-23 | Extension Regression | 扩展升级能够触发回归 |
| AC-24 | Golden Project | 建立标准工程回归集合 |
| AC-25 | Generation Evidence | 生成结果具有可追踪质量证据 |

## 20. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-15-04-D01 | Prototype 必须通过 Manifest 和语义完整性测试。 |
| MLT-15-04-D02 | Model Mapping 与 Prototype Mapping 分别测试。 |
| MLT-15-04-D03 | 关键模型语义不得被静默丢弃。 |
| MLT-15-04-D04 | 模板解析、渲染和执行必须分层测试。 |
| MLT-15-04-D05 | Generation Plan 必须能够独立验证。 |
| MLT-15-04-D06 | 工程生成必须测试路径安全和文件完整性。 |
| MLT-15-04-D07 | 相同版本输入应产生可解释、可复现的工程结果。 |
| MLT-15-04-D08 | 生成确定性测试必须控制外部依赖和环境因素。 |
| MLT-15-04-D09 | 工程生成成功不等于工程构建和运行成功。 |
| MLT-15-04-D10 | 工程验证必须区分 Build、Test 和 Runtime Result。 |
| MLT-15-04-D11 | 增量生成必须保护人工修改和用户管理文件。 |
| MLT-15-04-D12 | 文件冲突不得静默覆盖。 |
| MLT-15-04-D13 | Prototype 必须维护版本兼容性信息。 |
| MLT-15-04-D14 | 不同技术栈 Prototype 必须维护独立测试套件。 |
| MLT-15-04-D15 | 第三方可执行扩展默认不可信。 |
| MLT-15-04-D16 | 扩展安装不代表自动启用。 |
| MLT-15-04-D17 | 扩展升级必须执行兼容性和安全回归。 |
| MLT-15-04-D18 | Golden Project 作为工程生成回归的核心测试资产。 |
| MLT-15-04-D19 | 生成结果必须关联完整的输入版本和执行证据。 |
| MLT-15-04-D20 | 工程生成质量门禁必须阻止未授权覆盖和严重语义损失。 |

---

**规范结束**
