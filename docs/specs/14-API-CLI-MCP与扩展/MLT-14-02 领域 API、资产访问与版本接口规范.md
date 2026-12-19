# MLT-14-02 领域 API、资产访问与版本接口规范

- **规范编号**：MLT-14-02
- **规范名称**：领域 API、资产访问与版本接口规范
- **所属系列**：MLT-14 API、CLI、MCP 与扩展规范
- **版本**：1.0.0
- **状态**：初始规范

---

## 1. 规范目的

本规范定义 Modlattice 核心领域资产的 API 资源体系、访问方式、生命周期操作、版本管理、基线管理、关系查询、追踪查询和跨领域协作接口。

核心目标：

1. 建立统一领域资源 API 体系。
2. 保证 API 资源与领域对象语义一致。
3. 支持正式资产的创建、查询、修改、发布和归档。
4. 支持 Revision、Version、Baseline 的独立管理。
5. 支持模型元素和关系的局部访问。
6. 支持 Requirement 到 Project 的端到端追踪。
7. 为 Web、CLI、MCP 和外部系统提供统一访问语义。

本规范遵循 MLT-14-01 的通用 API 契约，不重新定义分页、错误、认证、幂等和版本兼容规则。

## 2. 领域 API 总体架构

### 2.1 资源体系

```text
Modlattice API
     |
     +-- Requirement API
     |
     +-- Model API
     |     +-- Element API
     |     +-- Relationship API
     |     +-- Module API
     |     +-- Package API
     |
     +-- Schema API
     |
     +-- Mapping API
     |
     +-- Prototype API
     |
     +-- Project API
     |
     +-- Generation API
     |
     +-- Verification API
     |
     +-- Workflow API
     |
     +-- Governance API
     |
     +-- Traceability API
```

### 2.2 资源原则

正式领域资产必须具有：

- 稳定身份。
- 明确资源类型。
- 生命周期。
- 版本或修订语义。
- 访问权限。
- 变更记录。
- 可追踪引用。

### 2.3 API 与领域对象映射

API Resource 不要求与数据库表一一对应。

一个领域对象可以由多个 API 表示；多个内部对象也可以通过一个聚合 API 提供访问。

### 2.4 统一资源元数据

在适用情况下，资源响应应包含：

- id。
- type。
- name。
- status。
- createdAt。
- updatedAt。
- version。
- revision。
- links。

不适用的字段应省略，而不是人为制造无意义字段。

## 3. Requirement API

### 3.1 资源范围

Requirement API 管理：

- Requirement Source。
- Requirement。
- Acceptance Criterion。
- Requirement Issue。
- Clarification。
- Decision Record。
- Requirement Group。
- Requirement Baseline。
- Requirement Traceability。

### 3.2 Requirement Source

```text
/api/v1/requirement-sources
/api/v1/requirement-sources/{sourceId}
```

主要操作：

- 创建来源。
- 上传或引用文件。
- 查询来源元数据。
- 获取解析状态。
- 获取解析结果。
- 查询原文定位。
- 管理来源生命周期。

原始来源内容和解析结果应保持关联，但不得混为同一资源。

### 3.3 Requirement

```text
/api/v1/requirements
/api/v1/requirements/{requirementId}
```

支持：

- 创建需求。
- 查询需求。
- 更新草稿。
- 查询分类。
- 查询属性。
- 查询关联验收标准。
- 查询来源引用。
- 查询问题。
- 查询变更历史。
- 归档需求。

### 3.4 Acceptance Criterion

```text
/api/v1/requirements/{requirementId}/acceptance-criteria
/api/v1/acceptance-criteria/{criterionId}
```

Acceptance Criterion 具有独立身份，可以独立追踪和验证。

### 3.5 Requirement Issue

```text
/api/v1/requirements/{requirementId}/issues
/api/v1/requirement-issues/{issueId}
```

支持问题查询、确认、处理、解决、拒绝和重新打开。

问题状态转换必须遵循领域规则。

### 3.6 Clarification

```text
/api/v1/clarifications
/api/v1/clarifications/{clarificationId}
```

支持：

- 创建澄清项。
- 提交澄清问题。
- 提交回答。
- 记录决策。
- 关闭澄清项。

正式业务决策应通过 Decision Record 保留。

### 3.7 Requirement Baseline

```text
/api/v1/requirements/{requirementId}/revisions
/api/v1/requirement-baselines
/api/v1/requirement-baselines/{baselineId}
```

Baseline 创建采用明确 Command。

已发布基线不可原地修改。

### 3.8 需求变更

需求变更应产生明确修订记录。

正式基线中的需求不能被静默覆盖。

## 4. Model API

### 4.1 资源范围

Model API 管理：

- Model。
- Model Element。
- Model Relationship。
- Model Module。
- Model Package。
- Model Composition。
- Model Revision。
- Model Version。
- Model Baseline。

### 4.2 Model

```text
/api/v1/models
/api/v1/models/{modelId}
```

主要操作：

- 创建 Model。
- 获取 Model。
- 更新 Model 草稿。
- 查询 Model 元数据。
- 查询 Schema 引用。
- 查询模块和包。
- 查询验证状态。
- 查询版本历史。
- 查询依赖和追踪关系。
- 归档 Model。

### 4.3 Model Content

模型主体支持完整和局部访问。

```text
GET /api/v1/models/{modelId}/content
GET /api/v1/models/{modelId}/elements
GET /api/v1/models/{modelId}/relationships
```

支持：

- 完整模型内容。
- 指定元素。
- 指定关系。
- 按元素类型查询。
- 按命名空间查询。
- 按模块查询。
- 分页读取。

大型模型不得默认返回所有元素和关系。

### 4.4 Model Element

```text
/api/v1/models/{modelId}/elements
/api/v1/models/{modelId}/elements/{elementId}
```

支持：

- 创建元素。
- 获取元素。
- 更新元素草稿。
- 查询属性。
- 查询关系。
- 查询来源。
- 查询验证问题。
- 查询追踪关系。

Element ID 在模型允许的生命周期和迁移范围内应保持稳定。

### 4.5 Model Relationship

```text
/api/v1/models/{modelId}/relationships
/api/v1/models/{modelId}/relationships/{relationshipId}
```

支持：

- 创建关系。
- 查询关系。
- 更新关系草稿。
- 查询源元素。
- 查询目标元素。
- 查询关系类型。
- 查询约束。

关系必须遵循对应 Schema 中的 Relationship Type 定义。

### 4.6 Model Module

```text
/api/v1/models/{modelId}/modules
/api/v1/model-modules/{moduleId}
```

支持模块创建、查询、修改、引用和组合管理。

模块与 Model 的身份边界遵循 MLT-04-06。

### 4.7 Model Package

```text
/api/v1/model-packages
/api/v1/model-packages/{packageId}
```

支持包创建、依赖声明、成员查询、版本引用和分发管理。

### 4.8 Model Composition

```text
/api/v1/model-compositions
/api/v1/model-compositions/{compositionId}
```

支持组合定义、成员版本固定、依赖检查和组合验证。

组合不能静默改变被引用模块的版本。

### 4.9 模型局部修改

支持批量变更请求：

```text
POST /api/v1/models/{modelId}/change-sets
```

Change Set 应包含：

- 目标 Model。
- 基于的 Revision。
- 变更操作。
- 变更原因。
- 预期影响。
- 请求身份。

Change Set 经过验证和并发检查后才能形成新 Revision。

不得将任意 JSON Merge 直接视为合法模型变更。

## 5. Schema API

### 5.1 资源范围

Schema API 管理：

- Meta-Model。
- Model Schema。
- Element Type。
- Relationship Type。
- Data Type。
- Constraint。
- Extension Definition。
- Schema Version。

### 5.2 Schema

```text
/api/v1/schemas
/api/v1/schemas/{schemaId}
```

支持：

- 创建 Schema 草稿。
- 获取 Schema。
- 查询定义。
- 更新草稿。
- 查询兼容性。
- 验证 Schema。
- 发布 Schema。
- 废弃 Schema。

### 5.3 Schema 子资源

```text
/api/v1/schemas/{schemaId}/element-types
/api/v1/schemas/{schemaId}/relationship-types
/api/v1/schemas/{schemaId}/data-types
/api/v1/schemas/{schemaId}/constraints
/api/v1/schemas/{schemaId}/extensions
```

### 5.4 Schema Validation

```text
POST /api/v1/schemas/{schemaId}/validation-runs
```

验证结果作为独立执行记录保存。

### 5.5 Schema Publication

```text
POST /api/v1/schemas/{schemaId}/publications
```

发布操作必须检查：

- Schema 结构。
- 类型定义。
- 约束定义。
- 引用完整性。
- 兼容性策略。
- 发布权限。

### 5.6 Schema Version

Schema 正式版本不可原地修改。

模型引用 Schema 时必须固定明确版本。

## 6. Mapping API

### 6.1 资源范围

Mapping API 管理 Model Mapping 和 Model Transformation。

Prototype Mapping 由 Prototype API 管理。

两者必须保持语义隔离。

### 6.2 Model Mapping

```text
/api/v1/model-mappings
/api/v1/model-mappings/{mappingId}
```

支持：

- 创建 Mapping。
- 查询 Mapping。
- 修改 Mapping 草稿。
- 查询规则。
- 验证 Mapping。
- 查询兼容性。
- 发布 Mapping。

### 6.3 Mapping Rules

```text
/api/v1/model-mappings/{mappingId}/rules
/api/v1/model-mappings/{mappingId}/rules/{ruleId}
```

规则操作应保留 Rule Identity 和 Mapping Version。

### 6.4 Transformation

```text
POST /api/v1/model-mappings/{mappingId}/transformation-runs
```

执行请求固定：

- Source Model。
- Source Version。
- Mapping Version。
- Target Schema Version。
- Transformation Configuration。

### 6.5 Transformation Result

结果应包含：

- Execution ID。
- Target Model Reference。
- Source Reference。
- Mapping Reference。
- Validation Result。
- Transformation Trace。
- Loss Assessment。

转换失败不得静默产生有效目标模型。

## 7. Prototype API

### 7.1 资源范围

Prototype API 管理：

- Prototype。
- Manifest。
- Technology Profile。
- Model Compatibility。
- Prototype Mapping。
- Template。
- Dependency。
- Repository。
- Publication。

### 7.2 Prototype

```text
/api/v1/prototypes
/api/v1/prototypes/{prototypeId}
```

支持：

- 创建 Prototype。
- 获取 Prototype。
- 查询 Manifest。
- 查询技术配置。
- 查询兼容性。
- 查询依赖。
- 查询资产。
- 查询版本。
- 查询发布状态。

### 7.3 Prototype Manifest

```text
GET /api/v1/prototypes/{prototypeId}/manifest
POST /api/v1/prototypes/{prototypeId}/manifest-validations
```

Manifest 的正式格式遵循 MLT-08-02。

### 7.4 Prototype Mapping

```text
/api/v1/prototypes/{prototypeId}/mappings
/api/v1/prototypes/{prototypeId}/mappings/{mappingId}
```

支持规则查询、修改、验证和版本管理。

### 7.5 Templates

```text
/api/v1/prototypes/{prototypeId}/templates
/api/v1/prototypes/{prototypeId}/templates/{templateId}
```

模板内容可以通过对象引用或受控内容接口访问。

不应在普通列表响应中返回大量模板正文。

### 7.6 Compatibility

```text
POST /api/v1/prototypes/{prototypeId}/compatibility-checks
```

兼容性检查固定：

- Prototype Version。
- Model Version。
- Schema Version。
- Technology Profile。
- Required Capabilities。

### 7.7 Publication

```text
POST /api/v1/prototypes/{prototypeId}/publications
```

发布前必须通过正式验证和治理检查。

## 8. Project API

### 8.1 资源范围

Project API 管理：

- Project。
- Workspace。
- Project Model Reference。
- Project Prototype Binding。
- Project Artifact Reference。
- Project Version。
- Project Baseline。
- Release Baseline。

### 8.2 Project

```text
/api/v1/projects
/api/v1/projects/{projectId}
```

支持：

- 创建项目。
- 查询项目。
- 修改项目元数据。
- 查询项目状态。
- 查询成员。
- 查询模型引用。
- 查询 Prototype 绑定。
- 查询工作区。
- 查询工程生命周期。

### 8.3 Workspace

```text
/api/v1/projects/{projectId}/workspaces
/api/v1/workspaces/{workspaceId}
```

Workspace 是工程文件环境，不等同于 Project。

### 8.4 Model References

```text
/api/v1/projects/{projectId}/model-references
```

支持：

- Primary Model。
- Supporting Model。
- Reference Model。
- Derived Model。

引用必须固定版本或明确版本解析策略。

### 8.5 Prototype Binding

```text
/api/v1/projects/{projectId}/prototype-bindings
```

绑定记录应包含：

- Prototype ID。
- Prototype Version。
- Model Reference。
- Compatibility Result。
- Binding Configuration。

Prototype 更新不能自动改变已绑定项目的版本。

### 8.6 Project Version

```text
/api/v1/projects/{projectId}/versions
/api/v1/projects/{projectId}/versions/{versionId}
```

Project Version 绑定明确工程基线。

### 8.7 Project Baseline

```text
/api/v1/projects/{projectId}/baselines
/api/v1/project-baselines/{baselineId}
```

基线创建必须固定工程文件状态、相关模型版本、Prototype 和生成记录。

### 8.8 Release Baseline

```text
/api/v1/projects/{projectId}/releases
/api/v1/releases/{releaseId}
```

发布操作需要满足工程验证、质量门禁和授权审批。

## 9. Generation API

### 9.1 资源范围

Generation API 管理：

- Generation Request。
- Generation Plan。
- Generation Task。
- Generation Run。
- Generated Artifact。
- Generation Baseline。
- Generation Diff。

### 9.2 Generation Request

```text
POST /api/v1/projects/{projectId}/generation-requests
```

请求必须明确：

- Project。
- Model Reference。
- Prototype Reference。
- Generation Mode。
- Configuration。
- Required Validation。

### 9.3 Generation Plan

```text
GET /api/v1/generation-plans/{planId}
POST /api/v1/generation-plans/{planId}/approvals
```

生成计划必须包含输入版本、任务依赖、文件操作和冲突策略。

### 9.4 Generation Run

```text
GET /api/v1/generation-runs/{runId}
POST /api/v1/generation-runs/{runId}/cancellations
```

具体暂停和恢复能力根据任务类型支持。

### 9.5 Artifact API

```text
/api/v1/projects/{projectId}/artifacts
/api/v1/artifacts/{artifactId}
```

支持：

- 查询文件元数据。
- 查询所有权。
- 查询生成来源。
- 查询内容摘要。
- 获取受控内容。
- 查询变更历史。
- 查询映射追踪。

### 9.6 Generation Diff

```text
GET /api/v1/generation-runs/{runId}/diff
```

差异类型遵循 MLT-08-05。

### 9.7 用户文件保护

任何会覆盖、删除或合并用户文件的操作，都必须遵循所有权和冲突策略。

## 10. Verification API

### 10.1 资源范围

Verification API 管理工程符合性确认资源：

- Verification Plan。
- Verification Campaign。
- Verification Run。
- Verification Issue。
- Verification Report。
- Quality Gate。
- Evidence。

### 10.2 Model Validation

```text
POST /api/v1/models/{modelId}/validation-runs
```

### 10.3 Engineering Verification

```text
POST /api/v1/projects/{projectId}/verification-runs
```

### 10.4 Verification Result

```text
GET /api/v1/verification-runs/{runId}
GET /api/v1/verification-runs/{runId}/reports
```

### 10.5 Issues

```text
/api/v1/verification-issues
/api/v1/verification-issues/{issueId}
```

### 10.6 Quality Gate

```text
GET /api/v1/quality-gates/{gateId}
```

门禁结果必须关联具体资产版本、规则版本和验证证据。

### 10.7 Evidence

Evidence 应具有稳定身份和来源引用。

敏感证据只能通过授权访问。

## 11. Workflow 与 Agent API

### 11.1 Workflow

```text
/api/v1/workflows
/api/v1/workflows/{workflowId}
/api/v1/workflow-runs
/api/v1/workflow-runs/{runId}
```

支持 Workflow Definition 和 Workflow Instance 分离管理。

### 11.2 Workflow Commands

```text
POST /api/v1/workflow-runs/{runId}/pause
POST /api/v1/workflow-runs/{runId}/resume
POST /api/v1/workflow-runs/{runId}/cancel
```

命令是否可执行由当前状态和权限决定。

### 11.3 Agent

```text
/api/v1/agents
/api/v1/agents/{agentId}
/api/v1/agent-executions
/api/v1/agent-executions/{executionId}
```

### 11.4 Agent Execution

支持：

- 查询执行。
- 查询任务。
- 查询上下文摘要。
- 查询 Tool 调用记录。
- 查询执行结果。
- 查询审批状态。
- 取消执行。

敏感上下文内容不得默认暴露给所有查询者。

## 12. Governance API

### 12.1 资源范围

Governance API 管理：

- Organization。
- Membership。
- Project Membership。
- Role。
- Permission。
- Delegation Grant。
- Approval。
- Policy。
- Authorization Decision。

### 12.2 组织与成员

```text
/api/v1/organizations
/api/v1/organizations/{organizationId}/members
```

### 12.3 项目成员

```text
/api/v1/projects/{projectId}/members
```

### 12.4 Delegation

```text
/api/v1/delegation-grants
/api/v1/delegation-grants/{grantId}
```

### 12.5 Approval

```text
/api/v1/approvals
/api/v1/approvals/{approvalId}
```

审批记录必须绑定具体操作、资产版本、风险等级和审批主体。

### 12.6 Authorization

授权判定可以通过内部服务接口使用，但不应把任意用户可调用的权限检查接口作为授权依据。

最终业务操作仍必须在服务端执行授权。

## 13. Traceability API

### 13.1 目的

Traceability API 提供跨领域资产关系查询。

核心追踪链路：

```text
Requirement
    |
    v
Acceptance Criterion
    |
    v
Model Element
    |
    v
Model Mapping
    |
    v
Prototype Mapping
    |
    v
Generated Artifact
    |
    v
Test Case
    |
    v
Verification Evidence
    |
    v
Release Baseline
```

### 13.2 追踪入口

```text
GET /api/v1/traceability
GET /api/v1/requirements/{requirementId}/traceability
GET /api/v1/models/{modelId}/traceability
GET /api/v1/projects/{projectId}/traceability
```

### 13.3 追踪查询类型

- Forward Traceability。
- Backward Traceability。
- Cross-Domain Traceability。
- Impact Traceability。
- Coverage Analysis。

### 13.4 关系类型

查询结果应区分：

- Formal Relationship。
- Derived Relationship。
- Inferred Relationship。

推断关系不能自动转为正式追踪关系。

### 13.5 影响分析

```text
POST /api/v1/impact-analyses
GET /api/v1/impact-analyses/{analysisId}
```

影响分析必须固定源变更集、分析规则版本和分析结果。

### 13.6 覆盖率

支持需求覆盖、模型覆盖、生成覆盖、测试覆盖和交付覆盖。

覆盖率必须明确分母、分子和计算规则。

## 14. 跨领域查询与聚合 API

### 14.1 目的

工作台需要跨领域聚合数据，但不能要求客户端执行大量低效请求。

### 14.2 聚合接口

可提供：

- Project Overview。
- Requirement Summary。
- Model Summary。
- Generation Summary。
- Verification Summary。
- Agent Task Summary。
- Approval Inbox。

### 14.3 聚合原则

聚合 API 属于查询层。

不得将多个领域对象合并成一个新的、语义不明确的正式资产。

### 14.4 一致性

聚合结果应提供数据更新时间或必要的版本引用。

对强一致性操作仍应访问对应权威领域接口。

## 15. 资源关系与链接

### 15.1 Resource Link

API 可以返回相关资源链接或引用。

### 15.2 关系查询

资源详情不应无限嵌套所有关联对象。

应提供独立关系查询接口和受控展开参数。

### 15.3 Reference

引用必须包含足够的资源身份信息。

对需要固定版本的引用，必须包含明确版本。

### 15.4 跨项目引用

跨项目引用必须经过权限检查和明确的共享治理。

不能因为存在资源 ID 就允许访问。

## 16. 资产访问与内容传输

### 16.1 访问方式

根据资产类型采用：

- JSON API。
- Binary Download。
- Streaming。
- Resource Reference。
- Paginated Content。

### 16.2 大型内容

大型 Model、文档、工程文件和日志应支持分段访问。

### 16.3 文件下载

下载接口必须执行资源授权和文件访问边界检查。

### 16.4 上传

上传接口应检查：

- 文件大小。
- 文件类型。
- 内容格式。
- 恶意内容。
- 路径和名称。
- 所属项目。
- 存储配额。

### 16.5 临时访问链接

如果使用临时下载链接，必须限制有效期、访问范围和用途。

## 17. API 契约与领域一致性

### 17.1 领域对象映射

API Schema 应与领域对象保持语义一致，但不要求直接暴露 Domain Entity。

### 17.2 输入转换

API 输入转换为 Command 或 Query。

业务规则由 Application 和 Domain 层执行。

### 17.3 输出转换

领域结果转换为稳定 API DTO。

不能直接序列化内部数据库记录。

### 17.4 契约测试

必须验证：

- 请求 Schema。
- 响应 Schema。
- 领域不变量。
- 权限边界。
- 版本约束。
- 状态转换。
- 幂等语义。

### 17.5 兼容性

领域 Schema 变化不应自动导致所有 API 契约同步破坏。

需要明确 API DTO 与领域 Schema 的映射关系。

## 18. 实施优先级

### P0

- Requirement API。
- Model API。
- Schema API。
- Prototype API。
- Project API。
- Generation API。
- Verification API。
- 基础版本和基线接口。
- 基础 Traceability API。
- 统一身份、权限和错误契约。

### P1

- Mapping API 完整能力。
- Workflow API。
- Agent API。
- Governance API。
- Impact Analysis API。
- 高级资产差异查询。
- 大型模型局部访问。
- 聚合工作台 API。

### P2

- 高级跨项目追踪。
- 复杂依赖图查询。
- 企业级资产共享 API。
- 外部资产同步 API。
- 高级数据分析 API。

## 19. 验收标准

| 编号 | 验收项 | 要求 |
|---|---|---|
| AC-01 | Domain Resource | 核心领域资源具有统一 API |
| AC-02 | Stable Identity | 资源具有稳定身份 |
| AC-03 | Lifecycle | 生命周期操作受领域规则控制 |
| AC-04 | Requirement API | 支持需求和验收标准访问 |
| AC-05 | Model API | 支持模型及局部元素访问 |
| AC-06 | Schema API | 支持 Schema 生命周期管理 |
| AC-07 | Mapping API | 支持映射与转换管理 |
| AC-08 | Prototype API | 支持 Prototype 和 Manifest 管理 |
| AC-09 | Project API | 支持工程项目和工作区管理 |
| AC-10 | Generation API | 支持生成计划和执行访问 |
| AC-11 | Verification API | 支持验证和证据访问 |
| AC-12 | Version API | 支持 Revision、Version、Baseline 区分 |
| AC-13 | Concurrency | 支持并发修改保护 |
| AC-14 | Traceability | 支持跨领域追踪 |
| AC-15 | Impact Analysis | 支持变更影响分析 |
| AC-16 | Governance | 资产操作执行权限控制 |
| AC-17 | Large Content | 支持大型资产分段访问 |
| AC-18 | Ownership | 工程文件所有权可查询 |
| AC-19 | Contract Consistency | API 契约与领域语义一致 |
| AC-20 | Access Isolation | 跨组织和跨项目访问受到隔离 |

## 20. 设计决策

| 编号 | 决策 |
|---|---|
| MLT-14-02-D01 | 核心领域资产均通过正式资源 API 管理。 |
| MLT-14-02-D02 | API Resource 不要求与数据库表一一对应。 |
| MLT-14-02-D03 | Requirement、Model、Schema、Mapping、Prototype、Project 等领域资源保持独立。 |
| MLT-14-02-D04 | Model 支持完整内容与局部元素访问。 |
| MLT-14-02-D05 | Model Change Set 是正式模型变更入口之一。 |
| MLT-14-02-D06 | Schema 正式版本不可原地修改。 |
| MLT-14-02-D07 | Model Mapping 与 Prototype Mapping 分别管理。 |
| MLT-14-02-D08 | Prototype Binding 固定明确 Prototype 版本。 |
| MLT-14-02-D09 | Generation Request、Plan、Run 和 Artifact 分离。 |
| MLT-14-02-D10 | Model Validation 与 Engineering Verification 分别管理。 |
| MLT-14-02-D11 | Workflow Definition 与 Workflow Run 分离。 |
| MLT-14-02-D12 | Agent Definition 与 Agent Execution 分离。 |
| MLT-14-02-D13 | Requirement 到 Release 建立端到端追踪 API。 |
| MLT-14-02-D14 | 正式、派生和推断关系在 API 中明确区分。 |
| MLT-14-02-D15 | 聚合 API 只负责查询，不创造新的正式领域资产。 |
| MLT-14-02-D16 | 大型模型和文件采用局部、分页或流式访问。 |
| MLT-14-02-D17 | 所有跨领域访问仍通过正式 Application Use Case。 |
| MLT-14-02-D18 | 资产版本和权限检查在服务端执行。 |

---

**规范结束**
