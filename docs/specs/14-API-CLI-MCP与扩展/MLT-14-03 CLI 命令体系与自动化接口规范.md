# MLT-14-03 CLI 命令体系与自动化接口规范

- **规范编号**：MLT-14-03
- **规范名称**：CLI 命令体系与自动化接口规范
- **所属系列**：MLT-14 API、CLI、MCP 与扩展规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice CLI 的产品定位、命令结构、参数规范、配置管理、身份认证、输出格式、自动化执行、脚本集成、Agent 使用、安全边界和扩展要求。

核心目标：

1. 为开发者提供统一的命令行工程入口。
2. 为 CI/CD 提供可自动化执行的接口。
3. 为 Agent 提供稳定、结构化、可发现的命令能力。
4. 支持本地工程与远程 Modlattice 服务协作。
5. 支持模型管理、验证、原型管理和工程生成。
6. 保证命令行为可预测、可组合、可审计。
7. 避免 CLI 重复实现领域业务规则。

CLI 必须复用正式 Application Use Case，不得直接绕过领域服务操作内部存储。

## 2. 产品定位

### 2.1 CLI 的定位

Modlattice CLI 是面向开发者、工程自动化系统和 AI Agent 的命令行客户端。

它负责：

- 本地工程发现。
- Modlattice 服务连接。
- 身份认证。
- 领域资源访问。
- 模型验证。
- Prototype 检索。
- 工程生成。
- 工程验证。
- 工作流执行。
- 自动化任务管理。

CLI 不是独立的建模引擎，也不是另一个 Generator。

### 2.2 使用角色

| 角色 | 主要用途 |
|---|---|
| Software Developer | 项目初始化、模型检查、工程生成 |
| Software Architect | 模型查询、验证、版本比较 |
| Engineering Lead | 工程基线、质量和发布管理 |
| CI/CD Runner | 自动验证、生成、构建和交付 |
| AI Agent | 通过命令执行受控领域操作 |
| Platform Administrator | 服务配置和环境管理 |

### 2.3 使用模式

支持三种模式：

1. Interactive Mode：人工交互。
2. Automation Mode：脚本和 CI/CD。
3. Agent Mode：AI Agent 调用。

三种模式共享命令和业务语义，仅交互行为和输出方式不同。

## 3. CLI 产品结构

### 3.1 命令名称

建议命令名称：

```bash
modlattice
```

允许在安装包中提供简短别名，但正式文档和脚本统一使用 `modlattice`。

### 3.2 命令体系

```text
modlattice
├── version
├── doctor
├── init
├── config
├── auth
├── context
├── project
├── requirement
├── model
├── schema
├── mapping
├── prototype
├── generate
├── artifact
├── verify
├── workflow
├── agent
├── approval
├── trace
├── baseline
└── completion
```

### 3.3 命令分组

| 分组 | 职责 |
|---|---|
| Core | 版本、诊断、初始化 |
| Configuration | 配置和上下文 |
| Identity | 认证和身份 |
| Requirement | 需求资产 |
| Model | 模型资产 |
| Schema | 模型 Schema |
| Mapping | 模型转换 |
| Prototype | 工程原型 |
| Engineering | 生成和工程资产 |
| Verification | 验证和质量 |
| Workflow | 工作流执行 |
| Agent | Agent 任务 |
| Governance | 审批和基线 |
| Traceability | 追踪和影响分析 |

## 4. 命令设计原则

### 4.1 一致性

相同资源类型应使用相同的命令组织方式。

### 4.2 可组合性

命令应支持管道、文件输入和结构化输出。

### 4.3 显式操作

命令必须清楚表达读取、修改、执行和删除等行为。

### 4.4 可预测性

相同参数和相同输入应具有明确、可解释的执行结果。

### 4.5 安全默认

具有副作用的操作必须明确授权和执行范围。

### 4.6 Agent Friendly

命令必须提供机器可读的帮助、参数定义和结果结构。

### 4.7 Local First

本地工程信息可以在离线环境中读取；需要远程服务的操作必须明确连接状态。

### 4.8 不隐藏副作用

CLI 不得把验证、发布、生成等高影响操作伪装成普通查询。

## 5. 命令语法规范

### 5.1 基本结构

```bash
modlattice <resource> <operation> [arguments] [options]
```

示例：

```bash
modlattice project list
modlattice model inspect mod_123
modlattice model validate mod_123
modlattice generate plan
modlattice generate run
```

### 5.2 命名

- 命令使用小写。
- 多词命令使用 kebab-case。
- 资源使用单数或复数应在整个 CLI 中保持统一。
- 推荐资源分组使用单数形式。
- 操作使用明确动词。

### 5.3 标准操作动词

| 动词 | 语义 |
|---|---|
| list | 列表查询 |
| get | 获取详情 |
| inspect | 详细检查 |
| create | 创建 |
| update | 修改 |
| delete | 删除或请求删除 |
| validate | 验证 |
| compare | 比较 |
| diff | 差异分析 |
| plan | 创建或查看执行计划 |
| run | 执行 |
| status | 查询状态 |
| cancel | 取消 |
| resume | 恢复 |
| publish | 发布 |
| approve | 审批 |
| export | 导出 |
| import | 导入 |

### 5.4 不推荐命令

不应使用含义不明确的动词，例如：

- process
- handle
- do
- execute-it
- auto

复杂操作应采用明确的资源和动作表达。

## 6. 全局参数

建议支持：

| 参数 | 说明 |
|---|---|
| `--help` | 显示帮助 |
| `--version` | 显示版本 |
| `--profile` | 指定配置 Profile |
| `--server` | 指定服务地址 |
| `--project` | 指定 Project |
| `--output` | 指定输出格式 |
| `--quiet` | 减少非必要输出 |
| `--verbose` | 输出详细信息 |
| `--no-color` | 禁用颜色 |
| `--timeout` | 请求超时时间 |
| `--request-id` | 指定请求关联标识 |

全局参数应避免过多重复。

`--server` 和 `--project` 等参数可以由配置文件和本地上下文提供默认值。

## 7. 命令帮助与自描述

### 7.1 Help

每个命令都必须支持：

```bash
modlattice model --help
modlattice model validate --help
```

### 7.2 Help 内容

至少包括：

- 命令说明。
- 参数说明。
- 必需参数。
- 可选参数。
- 默认值。
- 示例。
- 所需权限。
- 是否具有副作用。
- 输出格式。

### 7.3 机器可读帮助

提供机器可读的命令描述能力。

建议支持：

```bash
modlattice completion --describe
```

输出命令树、参数 Schema、权限要求、输出契约和副作用分类。

### 7.4 Agent 使用

Agent 不应仅依赖终端帮助文本猜测命令。

应优先读取机器可读命令描述，并检查当前 CLI 版本支持的能力。

## 8. 配置管理

### 8.1 配置层次

配置来源包括：

1. 内置默认值。
2. 系统级配置。
3. 用户级配置。
4. Profile 配置。
5. Project 配置。
6. 环境变量。
7. 命令行参数。

### 8.2 优先级

优先级从低到高：

```text
Default
  < System
  < User
  < Profile
  < Project
  < Environment
  < CLI Arguments
```

具体字段可以声明不允许被低信任级别覆盖。

### 8.3 配置文件

建议采用：

```text
~/.modlattice/
  config.yaml
  profiles/
  credentials/
  cache/
  logs/
```

项目级配置：

```text
.modlattice/
  project.yaml
  context.yaml
```

### 8.4 Profile

支持：

- local。
- development。
- staging。
- production。
- custom。

Profile 表示连接环境和配置集合，不代表权限等级。

### 8.5 配置命令

```bash
modlattice config list
modlattice config get server
modlattice config set server https://example.invalid
modlattice config use development
modlattice config validate
```

### 8.6 Secret

Secret 不得直接保存在普通配置文件中。

应使用操作系统凭据存储、受控 Secret Store 或短期凭证。

CLI 输出不得回显 Secret。

## 9. 身份认证

### 9.1 认证命令

```bash
modlattice auth login
modlattice auth status
modlattice auth logout
modlattice auth whoami
```

### 9.2 认证方式

根据 MLT-11-02 支持的身份体系实现：

- 浏览器交互认证。
- OIDC。
- 企业 SSO。
- 短期访问令牌。
- 受限 Service Credential。

### 9.3 令牌管理

- 优先使用短期凭证。
- 支持令牌撤销。
- 不在命令行参数中要求明文输入长期 Secret。
- 避免将令牌写入 Shell History。
- 不将凭证写入普通日志。

### 9.4 自动化认证

CI/CD 应使用独立 Service Principal。

Agent 调用 CLI 时应使用受限身份或正式委派凭证。

### 9.5 身份检查

命令执行前应检查：

- 当前 Principal。
- 当前 Organization。
- 当前 Project。
- 所需 Permission。
- Credential 有效期。

## 10. Project 与本地上下文

### 10.1 初始化

```bash
modlattice init
```

用于初始化本地 Modlattice 工程上下文。

### 10.2 Project 命令

```bash
modlattice project list
modlattice project get prj_123
modlattice project create
modlattice project inspect
modlattice project status
```

### 10.3 本地上下文

在工程目录中执行命令时，可以自动发现 `.modlattice/project.yaml`。

### 10.4 上下文解析

上下文来源必须明确。

CLI 应允许用户查看最终解析结果：

```bash
modlattice context show
```

### 10.5 上下文冲突

如果当前目录、命令参数和 Profile 指向不同 Project，CLI 应明确报告冲突，不得静默选择错误项目。

### 10.6 离线模式

本地上下文读取和本地文件检查可以离线执行。

远程资源访问必须明确报告服务不可用。

## 11. Requirement 命令

### 11.1 命令结构

```bash
modlattice requirement list
modlattice requirement get <id>
modlattice requirement inspect <id>
modlattice requirement create
modlattice requirement update <id>
modlattice requirement validate <id>
modlattice requirement baseline create
```

### 11.2 文档导入

```bash
modlattice requirement import ./requirements.md
```

导入应保留来源信息和解析记录。

### 11.3 需求分析

```bash
modlattice requirement analyze <id>
modlattice requirement clarify <id>
```

分析建议与正式需求修改必须区分。

### 11.4 自动化要求

支持通过文件输入、参数或标准输入提供结构化数据。

不得要求自动化环境依赖交互式编辑器。

## 12. Model 命令

### 12.1 命令结构

```bash
modlattice model list
modlattice model get <id>
modlattice model inspect <id>
modlattice model create
modlattice model validate <id>
modlattice model diff <source> <target>
modlattice model export <id>
modlattice model import <file>
```

### 12.2 元素访问

```bash
modlattice model element list <model-id>
modlattice model element get <model-id> <element-id>
modlattice model element inspect <model-id> <element-id>
```

### 12.3 关系访问

```bash
modlattice model relationship list <model-id>
modlattice model relationship inspect <model-id> <relationship-id>
```

### 12.4 模型修改

支持结构化 Change Set：

```bash
modlattice model change create <model-id> --file changes.json
modlattice model change validate <change-id>
modlattice model change apply <change-id>
```

正式应用前必须执行权限、并发和领域验证。

### 12.5 模型输出

支持：

- JSON。
- YAML（仅在正式支持对应模型表达后启用）。
- 人类可读摘要。

JSON 是首期标准模型交换表达。

## 13. Schema 与 Mapping 命令

### 13.1 Schema

```bash
modlattice schema list
modlattice schema get <id>
modlattice schema inspect <id>
modlattice schema validate <id>
modlattice schema publish <id>
```

### 13.2 Mapping

```bash
modlattice mapping list
modlattice mapping inspect <id>
modlattice mapping validate <id>
modlattice mapping transform <id>
modlattice mapping trace <id>
```

### 13.3 转换预览

转换前应支持计划或预览。

正式执行必须固定源模型、Mapping 和目标 Schema 版本。

## 14. Prototype 命令

### 14.1 命令结构

```bash
modlattice prototype list
modlattice prototype search
modlattice prototype get <id>
modlattice prototype inspect <id>
modlattice prototype validate <id>
modlattice prototype compatibility check
modlattice prototype publish <id>
```

### 14.2 Prototype 来源

支持内置、官方、组织、项目和本地仓库。

### 14.3 依赖解析

```bash
modlattice prototype dependencies resolve <id>
modlattice prototype lock
```

依赖解析结果必须固定版本和来源。

### 14.4 安全

不可信 Prototype 不得因为被下载或安装就获得执行权限。

发布和执行必须遵循 Prototype 验证与沙箱治理。

## 15. 工程生成命令

### 15.1 命令结构

```bash
modlattice generate plan
modlattice generate preview
modlattice generate run
modlattice generate status <run-id>
modlattice generate diff <run-id>
modlattice generate cancel <run-id>
modlattice generate resume <run-id>
```

### 15.2 计划

`generate plan` 必须解析：

- Project。
- Model。
- Prototype。
- Mapping。
- Generator。
- Configuration。
- 文件所有权。
- 冲突策略。

### 15.3 预览

`generate preview` 展示计划中的文件创建、修改、删除和冲突。

### 15.4 执行

正式执行必须满足：

- 输入版本固定。
- Prototype 兼容性通过。
- Mapping 验证通过。
- 执行权限有效。
- 质量门禁满足。
- 文件保护策略明确。

### 15.5 执行状态

CLI 必须支持查询远程执行状态。

网络中断不应被解释为任务失败。

### 15.6 结果

执行结果至少包含：

- Run ID。
- Project ID。
- 输入资产版本。
- 生成结果。
- 文件变化摘要。
- 验证状态。
- 错误和警告。
- 追踪引用。

## 16. 工程验证命令

### 16.1 命令结构

```bash
modlattice verify plan
modlattice verify run
modlattice verify status <run-id>
modlattice verify report <run-id>
modlattice verify evidence <run-id>
```

### 16.2 验证类型

工程验证支持工程结构验证、构建、测试、运行验证和安全验证。模型验证通过 `modlattice model validate <id>` 执行，结果按 MLT-BASE-02 §5.4 与工程验证分别解释。

### 16.3 结果区分

必须区分：

- Model Validation。
- Engineering Verification。
- Build Result。
- Test Result。
- Quality Gate Result。

不得用一个笼统的 Success 取代不同验证结果。

## 17. Workflow 与 Agent 命令

### 17.1 Workflow

```bash
modlattice workflow list
modlattice workflow inspect <id>
modlattice workflow run <id>
modlattice workflow status <run-id>
modlattice workflow cancel <run-id>
modlattice workflow resume <run-id>
```

### 17.2 Agent

```bash
modlattice agent list
modlattice agent inspect <id>
modlattice agent task list
modlattice agent task inspect <task-id>
modlattice agent execution status <execution-id>
```

### 17.3 Agent 任务

Agent 任务启动必须明确目标、输入资产、上下文和权限范围。

### 17.4 人工审批

```bash
modlattice approval list
modlattice approval inspect <id>
modlattice approval approve <id>
modlattice approval reject <id>
```

审批命令必须显示操作目标、资产版本、风险、执行影响和审批主体。

### 17.5 Agent 安全边界

CLI 不是 Agent 权限提升通道。

Agent 使用 CLI 时必须受到与 MCP 和 HTTP API 相同的授权和审计约束。

## 18. 输出格式

### 18.1 输出模式

支持：

- Human：面向人工。
- JSON：面向自动化和 Agent。
- YAML：适用于明确支持的配置和数据场景。
- Table：面向终端列表展示。

### 18.2 默认输出

交互式终端默认使用 Human 或 Table。

非交互式环境应尽可能采用可预测输出；自动化任务应显式指定 JSON。

### 18.3 JSON 输出

示例：

```json
{
  "success": true,
  "data": {
    "id": "mod_123",
    "status": "validated"
  },
  "meta": {
    "requestId": "req_123"
  }
}
```

### 18.4 输出稳定性

机器可读字段名称、类型和语义应受版本治理。

不能因为美化终端展示而改变 JSON 契约。

### 18.5 标准输出与错误输出

- 标准输出：命令主要结果。
- 标准错误：错误、诊断和非结果性提示。

JSON 模式下不得把非结构化提示混入标准输出。

### 18.6 敏感字段

凭证、Secret 和敏感上下文不得默认输出。

## 19. 退出码规范

CLI 必须使用稳定退出码。

| 退出码 | 含义 |
|---|---|
| 0 | 成功 |
| 1 | 通用执行失败 |
| 2 | 命令或参数错误 |
| 3 | 认证失败 |
| 4 | 授权失败 |
| 5 | 资源不存在 |
| 6 | 资源或版本冲突 |
| 7 | 验证失败 |
| 8 | 外部依赖失败 |
| 9 | 执行超时 |
| 10 | 用户取消 |
| 11 | 服务不可用 |
| 12 | 需要人工审批 |
| 13 | 结果不确定或状态未知 |

具体实现可以保留内部细分错误码，但公开退出码语义必须稳定。

退出码不能替代结构化错误详情。

## 20. 自动化与 CI/CD 集成

### 20.1 自动化原则

CLI 必须支持无交互执行。

### 20.2 禁止交互

支持：

```bash
modlattice generate run --yes
```

但 `--yes` 只确认命令明确声明的普通操作，不能自动批准高风险授权或越权操作。

### 20.3 输入

支持：

- 命令行参数。
- JSON 文件。
- 标准输入。
- 环境变量。
- 远程资源引用。

### 20.4 输出

支持：

- JSON 结果。
- 稳定退出码。
- 执行 ID。
- 结构化错误。
- 机器可读报告。

### 20.5 CI/CD 示例

```bash
modlattice auth status
modlattice model validate "$MODEL_ID" --output json
modlattice generate plan --output json
modlattice generate run --output json
modlattice verify run --output json
```

### 20.6 执行中断

CI Runner 中断不应自动取消远程执行。

任务是否继续、取消或恢复必须根据明确策略处理。

### 20.7 环境隔离

不同环境应使用独立 Profile、凭证和资源引用。

Production 操作应有额外的审批和风险策略。

## 21. Agent 与 Skill 集成

### 21.1 Agent 调用定位

CLI 可以作为 Agent 使用 Modlattice 能力的本地接口之一。

但不应要求所有 Agent 必须通过 CLI 访问领域能力。

MCP 仍然是标准化 Agent Tool 接入方式。

### 21.2 Agent 调用约束

Agent 调用 CLI 必须：

- 使用明确命令。
- 指定必要资源。
- 优先使用 JSON 输出。
- 检查命令返回状态。
- 保存执行 ID。
- 验证执行结果。
- 处理人工审批。
- 不将超时等同于失败。

### 21.3 命令发现

Agent 应能够读取：

- CLI 版本。
- 命令清单。
- 参数 Schema。
- 输出 Schema。
- 权限要求。
- 副作用分类。
- 兼容性信息。

### 21.4 Skill

可以为常见任务提供 Skill，例如：

- Requirement Analysis。
- Model Validation。
- Prototype Selection。
- Project Generation。
- Engineering Verification。

Skill 是操作指导和工作流知识，不是权限授予机制。

### 21.5 CLI 与 MCP 边界

CLI 适合本地终端、脚本和工程环境。

MCP 适合 Agent Runtime 通过标准协议发现和调用 Tool。

两者复用 Application Use Case，但不要求底层通信协议相同。

## 22. 本地文件与工程环境

### 22.1 文件操作

CLI 可以访问用户明确指定的本地文件。

### 22.2 路径安全

必须检查：

- 路径穿越。
- 符号链接逃逸。
- 绝对路径访问。
- 工作区边界。
- 文件覆盖。
- 文件删除范围。

### 22.3 工程目录

CLI 应明确区分：

- Project Root。
- Workspace Root。
- Generation Staging。
- Generated Artifact。
- User-Owned Artifact。

### 22.4 用户修改保护

不能默认覆盖人工修改的文件。

必须使用所有权和差异检查策略。

### 22.5 离线能力

可离线执行的能力包括：

- CLI 诊断。
- 本地项目检查。
- 本地模型文件格式检查。
- 缓存资源读取。
- 本地 Prototype Manifest 检查。

正式资产发布和远程工程生成仍须连接服务。

## 23. 日志、诊断与可观测性

### 23.1 日志级别

支持：

- ERROR。
- WARN。
- INFO。
- DEBUG。
- TRACE。

### 23.2 日志输出

默认不输出敏感信息。

DEBUG 和 TRACE 也必须执行 Secret 脱敏。

### 23.3 诊断

```bash
modlattice doctor
```

诊断内容包括：

- CLI 版本。
- 操作系统和运行环境。
- 配置有效性。
- 服务连接。
- 认证状态。
- 本地工程结构。
- 依赖工具可用性。

### 23.4 诊断报告

诊断报告应支持 JSON 导出。

### 23.5 执行关联

CLI 请求应保留 Request ID、Trace ID 和 Execution ID。

## 24. CLI 更新与兼容性

### 24.1 版本

CLI 使用独立的版本号。

### 24.2 兼容性

CLI 版本与服务端 API 版本分别管理。

### 24.3 版本检查

CLI 应检查服务端支持的 API 能力和版本范围。

### 24.4 更新

CLI 更新必须验证来源和完整性。

### 24.5 配置迁移

配置格式升级必须提供迁移机制，不能静默丢失用户配置。

### 24.6 弃用

命令弃用应提供：

- Deprecated 提示。
- 替代命令。
- 迁移说明。
- 计划移除版本。

## 25. 扩展与插件

### 25.1 扩展原则

CLI 允许增加领域命令和集成命令，但必须遵循统一命令契约。

### 25.2 扩展来源

- Built-in Commands。
- Official Extensions。
- Organization Extensions。
- Local Extensions。

### 25.3 扩展安全

第三方扩展默认不可信。

扩展不得自动获得 CLI 主进程全部权限。

### 25.4 命令冲突

扩展命令不得静默覆盖内置命令。

### 25.5 兼容性

扩展应声明：

- Extension ID。
- Version。
- CLI Compatibility。
- Required Capabilities。
- Permission Requirements。
- Entry Point。

## 26. 实施优先级

### P0

- CLI 基础框架。
- 版本和诊断。
- 配置与 Profile。
- 身份认证。
- Project 上下文。
- Requirement 基础命令。
- Model 基础命令。
- Schema 和 Prototype 查询。
- Model Validation。
- Generation Plan。
- JSON 输出。
- 稳定退出码。
- 无交互执行。

### P1

- Mapping 和 Transformation。
- Generation Run。
- Artifact 管理。
- Engineering Verification。
- Workflow 和 Agent 命令。
- 审批命令。
- CI/CD 集成。
- 命令自描述。
- 自动补全。
- 本地缓存和离线能力。

### P2

- 第三方命令扩展。
- 高级 Skill 集成。
- 多环境批量管理。
- 高级诊断和执行分析。
- 企业级 CLI 策略管理。

## 27. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Command Consistency | 命令组织统一 |
| AC-02 | Help | 所有命令支持帮助 |
| AC-03 | Machine Discovery | 支持机器可读命令描述 |
| AC-04 | Configuration | 支持多层配置 |
| AC-05 | Profile | 支持环境配置隔离 |
| AC-06 | Authentication | 支持安全认证 |
| AC-07 | Project Context | 支持本地工程上下文 |
| AC-08 | Domain Access | 支持核心领域命令 |
| AC-09 | Model Operations | 支持模型查询和验证 |
| AC-10 | Generation | 支持计划、预览和执行 |
| AC-11 | Verification | 支持工程验证 |
| AC-12 | Structured Output | 支持稳定 JSON 输出 |
| AC-13 | Exit Codes | 退出码语义稳定 |
| AC-14 | Non-interactive | 支持自动化无交互执行 |
| AC-15 | Agent Usability | 命令契约可供 Agent 读取 |
| AC-16 | Security | 执行授权和本地路径保护 |
| AC-17 | Auditability | 重要操作可追踪 |
| AC-18 | Resilience | 支持远程任务状态查询和恢复 |
| AC-19 | Compatibility | CLI 与服务端版本兼容 |
| AC-20 | Extension | 扩展命令受到治理 |

## 28. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-14-03-D01 | CLI 正式命令名称为 `modlattice`。 |
| MLT-14-03-D02 | CLI 是统一领域能力的命令行客户端，不是独立业务引擎。 |
| MLT-14-03-D03 | 命令采用资源分组和明确操作动词。 |
| MLT-14-03-D04 | Interactive、Automation 和 Agent 三种模式共享命令语义。 |
| MLT-14-03-D05 | 配置采用分层覆盖机制。 |
| MLT-14-03-D06 | Secret 不得保存在普通配置文件中。 |
| MLT-14-03-D07 | Project 上下文必须可检查、可解释。 |
| MLT-14-03-D08 | CLI 复用统一 Application Use Case。 |
| MLT-14-03-D09 | JSON 是自动化和 Agent 调用的首选输出格式。 |
| MLT-14-03-D10 | 标准输出与错误输出分离。 |
| MLT-14-03-D11 | CLI 必须提供稳定退出码。 |
| MLT-14-03-D12 | 长任务必须返回 Execution ID 并支持状态查询。 |
| MLT-14-03-D13 | `--yes` 不得绕过高风险审批。 |
| MLT-14-03-D14 | Agent 调用 CLI 不获得额外权限。 |
| MLT-14-03-D15 | CLI 与 MCP 复用领域能力，但保持接入协议独立。 |
| MLT-14-03-D16 | 本地文件操作必须执行路径和所有权保护。 |
| MLT-14-03-D17 | CLI 支持离线检查，但正式资产操作遵循服务端治理。 |
| MLT-14-03-D18 | 第三方扩展不得覆盖内置命令或继承全部主进程权限。 |
| MLT-14-03-D19 | CLI 技术实现语言和运行时以 MLT-13 技术选型及 PoC 结果为准。 |
| MLT-14-03-D20 | CLI 与 API 契约分别版本化，并明确兼容关系。 |

---

**规范结束**
